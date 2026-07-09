use freecode_core::security::PermissionManager;
use freecode_core::{FreeCodeError, Result};
use std::process::Stdio;
use tokio::process::Command;
use tokio::time::{timeout, Duration};
use tracing::{debug, error, info, warn};

/// Shell command executor with security controls
pub struct ShellExecutor {
    cwd: std::path::PathBuf,
    permission_manager: PermissionManager,
    default_timeout: Duration,
}

impl ShellExecutor {
    pub fn new(cwd: impl Into<std::path::PathBuf>) -> Self {
        Self {
            cwd: cwd.into(),
            permission_manager: PermissionManager::new(),
            default_timeout: Duration::from_secs(60),
        }
    }

    pub fn with_timeout(mut self, seconds: u64) -> Self {
        self.default_timeout = Duration::from_secs(seconds);
        self
    }

    /// Execute a shell command
    pub async fn execute(&self, command: &str, cwd: Option<&str>, timeout_secs: Option<u64>) -> Result<String> {
        // Security check
        if !self.permission_manager.is_command_allowed(command) {
            warn!("Blocked shell command: {}", command);
            return Err(FreeCodeError::PermissionDenied {
                operation: format!("shell command: {}", command),
            });
        }

        let cwd = cwd.map(std::path::PathBuf::from)
            .unwrap_or_else(|| self.cwd.clone());

        let timeout_duration = timeout_secs
            .map(Duration::from_secs)
            .unwrap_or(self.default_timeout);

        info!("Executing command: {} in {:?} (timeout: {:?})", command, cwd, timeout_duration);
        debug!("Full command: {}", command);

        // Parse command for execution
        let output = self.run_command(command, &cwd, timeout_duration).await?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let status = output.status;

        let result = if !stderr.is_empty() {
            format!("STDOUT:\n{}\n\nSTDERR:\n{}", stdout, stderr)
        } else {
            stdout.to_string()
        };

        if !status.success() {
            let code = status.code().unwrap_or(-1);
            warn!("Command exited with code {}: {}", code, command);
            return Ok(format!("{}\n\n[Exit code: {}]", result, code));
        }

        info!("Command completed successfully: {}", command);
        Ok(result)
    }

    async fn run_command(
        &self,
        command: &str,
        cwd: &std::path::Path,
        timeout_duration: Duration,
    ) -> Result<std::process::Output> {
        let shell = std::env::var("SHELL").unwrap_or_else(|_| 
            if cfg!(target_os = "windows") {
                "cmd".to_string()
            } else {
                "/bin/sh".to_string()
            }
        );

        let mut cmd = if cfg!(target_os = "windows") {
            let mut c = Command::new("cmd");
            c.args(["/C", command]);
            c
        } else {
            let mut c = Command::new(&shell);
            c.arg("-c").arg(command);
            c
        };

        cmd.current_dir(cwd)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .stdin(Stdio::null());

        let output = timeout(timeout_duration, cmd.output())
            .await
            .map_err(|_| FreeCodeError::Timeout {
                duration_ms: timeout_duration.as_millis() as u64,
                operation: command.to_string(),
            })??;

        Ok(output)
    }

    /// Execute a command and stream output
    pub async fn execute_streaming(
        &self,
        command: &str,
        cwd: Option<&str>,
        timeout_secs: Option<u64>,
    ) -> Result<tokio::process::Child> {
        if !self.permission_manager.is_command_allowed(command) {
            return Err(FreeCodeError::PermissionDenied {
                operation: format!("shell command: {}", command),
            });
        }

        let cwd = cwd.map(std::path::PathBuf::from)
            .unwrap_or_else(|| self.cwd.clone());

        let shell = std::env::var("SHELL").unwrap_or_else(|_| 
            if cfg!(target_os = "windows") {
                "cmd".to_string()
            } else {
                "/bin/sh".to_string()
            }
        );

        let mut cmd = if cfg!(target_os = "windows") {
            let mut c = Command::new("cmd");
            c.args(["/C", command]);
            c
        } else {
            let mut c = Command::new(&shell);
            c.arg("-c").arg(command);
            c
        };

        let child = cmd
            .current_dir(cwd)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;

        Ok(child)
    }

    /// Check if a command exists on the system
    pub async fn command_exists(command: &str) -> bool {
        let check = if cfg!(target_os = "windows") {
            format!("where {}", command)
        } else {
            format!("which {}", command)
        };

        let shell = std::env::var("SHELL").unwrap_or_else(|_| "/bin/sh".to_string());
        
        let output = Command::new(&shell)
            .arg("-c")
            .arg(&check)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .await;

        matches!(output, Ok(status) if status.success())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_echo_command() {
        let executor = ShellExecutor::new(".");
        let result = executor.execute("echo 'Hello, FreeCode!'", None, Some(5)).await;
        assert!(result.is_ok());
        assert!(result.unwrap().contains("Hello, FreeCode!"));
    }

    #[tokio::test]
    async fn test_blocked_command() {
        let executor = ShellExecutor::new(".");
        let result = executor.execute("rm -rf /", None, Some(5)).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_timeout() {
        let executor = ShellExecutor::new(".").with_timeout(1);
        let result = executor.execute("sleep 10", None, None).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_command_exists() {
        assert!(ShellExecutor::command_exists("cargo").await);
        assert!(!ShellExecutor::command_exists("definitely_not_a_real_command").await);
    }
}
