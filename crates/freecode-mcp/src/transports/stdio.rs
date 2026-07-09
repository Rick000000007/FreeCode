use super::Transport;
use freecode_core::{FreeCodeError, Result};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tracing::{debug, error, info, warn};

/// stdio transport for MCP servers
/// Communicates with a subprocess via stdin/stdout
pub struct StdioTransport {
    command: String,
    args: Vec<String>,
    child: Option<Child>,
    stdin: Option<ChildStdin>,
    stdout: Option<BufReader<ChildStdout>>,
}

impl StdioTransport {
    pub fn new(command: impl Into<String>, args: Vec<String>) -> Self {
        Self {
            command: command.into(),
            args,
            child: None,
            stdin: None,
            stdout: None,
        }
    }

    /// Start the subprocess
    pub async fn start(&mut self) -> Result<()> {
        info!("Starting stdio transport: {} {}", self.command, self.args.join(" "));

        let mut command = Command::new(&self.command);
        command
            .args(&self.args)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped());

        let mut child = command.spawn().map_err(|e| {
            FreeCodeError::Mcp(format!(
                "Failed to spawn process '{}': {}",
                self.command, e
            ))
        })?;

        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| FreeCodeError::Mcp("Failed to get stdin".to_string()))?;

        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| FreeCodeError::Mcp("Failed to get stdout".to_string()))?;

        self.stdin = Some(stdin);
        self.stdout = Some(BufReader::new(stdout));
        self.child = Some(child);

        info!("stdio transport started for '{}'", self.command);
        Ok(())
    }
}

#[async_trait::async_trait]
impl Transport for StdioTransport {
    async fn send(&mut self, message: &str) -> Result<String> {
        if self.stdin.is_none() {
            self.start().await?;
        }

        let stdin = self
            .stdin
            .as_mut()
            .ok_or_else(|| FreeCodeError::Mcp("Stdin not available".to_string()))?;

        let stdout = self
            .stdout
            .as_mut()
            .ok_or_else(|| FreeCodeError::Mcp("Stdout not available".to_string()))?;

        // Send message with newline
        let message_with_newline = format!("{}\n", message);
        stdin
            .write_all(message_with_newline.as_bytes())
            .await
            .map_err(|e| FreeCodeError::Mcp(format!("Failed to write to stdin: {}", e)))?;

        stdin
            .flush()
            .await
            .map_err(|e| FreeCodeError::Mcp(format!("Failed to flush stdin: {}", e)))?;

        debug!("Sent: {}", message);

        // Read response line
        let mut line = String::new();
        let bytes_read = stdout
            .read_line(&mut line)
            .await
            .map_err(|e| FreeCodeError::Mcp(format!("Failed to read from stdout: {}", e)))?;

        if bytes_read == 0 {
            return Err(FreeCodeError::Mcp("EOF from subprocess".to_string()));
        }

        debug!("Received: {}", line.trim());
        Ok(line.trim().to_string())
    }

    fn is_connected(&self) -> bool {
        self.child.is_some() && self.stdin.is_some() && self.stdout.is_some()
    }

    async fn close(&mut self) -> Result<()> {
        if let Some(mut child) = self.child.take() {
            // Send terminate signal
            let _ = child.start_kill();

            // Wait for process to exit with timeout
            match tokio::time::timeout(tokio::time::Duration::from_secs(5), child.wait()).await {
                Ok(Ok(status)) => {
                    info!("MCP subprocess exited with status: {}", status);
                }
                Ok(Err(e)) => {
                    warn!("Error waiting for subprocess: {}", e);
                }
                Err(_) => {
                    warn!("Timeout waiting for subprocess, killing");
                    let _ = child.start_kill();
                }
            }
        }

        self.stdin = None;
        self.stdout = None;
        Ok(())
    }
}

impl Drop for StdioTransport {
    fn drop(&mut self) {
        if self.child.is_some() {
            // Best effort cleanup
            let _ = std::process::Command::new("kill")
                .arg(self.child.as_ref().unwrap().id().unwrap_or(0).to_string())
                .output();
        }
    }
}
