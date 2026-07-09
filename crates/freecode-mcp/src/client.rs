use freecode_core::types::ToolDefinition;
use freecode_core::{FreeCodeError, Result};
use serde::{Deserialize, Serialize};
use serde_json::json;
use serde_json::Value;
use tracing::{debug, error, info, warn};

/// MCP (Model Context Protocol) client
/// Implements the MCP specification for connecting to MCP servers
pub struct McpClient {
    server_name: String,
    tools: Vec<ToolDefinition>,
    transport: Box<dyn super::transports::Transport>,
    request_id: std::sync::atomic::AtomicU64,
}

#[derive(Debug, Serialize, Deserialize)]
struct McpRequest {
    jsonrpc: String,
    id: u64,
    method: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    params: Option<Value>,
}

#[derive(Debug, Serialize, Deserialize)]
struct McpResponse {
    jsonrpc: String,
    id: Option<u64>,
    #[serde(flatten)]
    result: McpResult,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(untagged)]
enum McpResult {
    Success { result: Value },
    Error { error: McpError },
}

#[derive(Debug, Serialize, Deserialize)]
struct McpError {
    code: i32,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<Value>,
}

#[derive(Debug, Serialize, Deserialize)]
struct McpTool {
    name: String,
    description: String,
    input_schema: Value,
}

impl McpClient {
    pub fn new(server_name: impl Into<String>, transport: Box<dyn super::transports::Transport>) -> Self {
        Self {
            server_name: server_name.into(),
            tools: Vec::new(),
            transport,
            request_id: std::sync::atomic::AtomicU64::new(1),
        }
    }

    fn next_id(&self) -> u64 {
        self.request_id
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
    }

    /// Initialize the MCP connection
    pub async fn initialize(&mut self) -> Result<()> {
        info!("Initializing MCP client for '{}'", self.server_name);

        let request = McpRequest {
            jsonrpc: "2.0".to_string(),
            id: self.next_id(),
            method: "initialize".to_string(),
            params: Some(json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": {
                    "name": "freecode",
                    "version": env!("CARGO_PKG_VERSION")
                }
            })),
        };

        let response = self.send_request(request).await?;
        debug!("MCP initialize response: {:?}", response);

        // List available tools
        self.list_tools().await?;

        info!("MCP client initialized with {} tools", self.tools.len());
        Ok(())
    }

    /// List available tools from the MCP server
    async fn list_tools(&mut self) -> Result<()> {
        let request = McpRequest {
            jsonrpc: "2.0".to_string(),
            id: self.next_id(),
            method: "tools/list".to_string(),
            params: None,
        };

        let response = self.send_request(request).await?;

        if let McpResult::Success { result } = response.result {
            if let Some(tools) = result.get("tools").and_then(|t| t.as_array()) {
                self.tools = tools
                    .iter()
                    .filter_map(|t| {
                        Some(ToolDefinition {
                            name: t.get("name")?.as_str()?.to_string(),
                            description: t.get("description")?.as_str()?.to_string(),
                            parameters: t.get("inputSchema")?.clone(),
                        })
                    })
                    .collect();
            }
        }

        Ok(())
    }

    /// Execute a tool through the MCP server
    pub async fn call_tool(&mut self, name: &str, arguments: Value) -> Result<String> {
        debug!("Calling MCP tool '{}' with args: {:?}", name, arguments);

        let request = McpRequest {
            jsonrpc: "2.0".to_string(),
            id: self.next_id(),
            method: "tools/call".to_string(),
            params: Some(json!({
                "name": name,
                "arguments": arguments
            })),
        };

        let response = self.send_request(request).await?;

        match response.result {
            McpResult::Success { result } => {
                // Extract content from result
                if let Some(content) = result.get("content").and_then(|c| c.as_array()) {
                    let text: Vec<String> = content
                        .iter()
                        .filter_map(|item| {
                            if item.get("type")?.as_str()? == "text" {
                                item.get("text")?.as_str().map(|s| s.to_string())
                            } else {
                                None
                            }
                        })
                        .collect();
                    Ok(text.join("\n"))
                } else {
                    Ok(serde_json::to_string_pretty(&result).unwrap_or_default())
                }
            }
            McpResult::Error { error } => Err(FreeCodeError::Mcp(format!(
                "Tool '{}' failed: {} (code: {})",
                name, error.message, error.code
            ))),
        }
    }

    /// Get available tools as ToolDefinitions
    pub fn get_tools(&self) -> &[ToolDefinition] {
        &self.tools
    }

    /// Check if a specific tool is available
    pub fn has_tool(&self, name: &str) -> bool {
        self.tools.iter().any(|t| t.name == name)
    }

    /// Send a JSON-RPC request and get the response
    async fn send_request(&mut self, request: McpRequest) -> Result<McpResponse> {
        let request_json = serde_json::to_string(&request)
            .map_err(|e| FreeCodeError::Mcp(format!("Failed to serialize request: {}", e)))?;

        debug!("MCP request: {}", request_json);

        let response_json = self
            .transport
            .send(&request_json)
            .await
            .map_err(|e| FreeCodeError::Mcp(format!("Transport error: {}", e)))?;

        debug!("MCP response: {}", response_json);

        let response: McpResponse = serde_json::from_str(&response_json)
            .map_err(|e| FreeCodeError::Mcp(format!("Failed to parse response: {}", e)))?;

        Ok(response)
    }

    /// Shutdown the MCP connection
    pub async fn shutdown(&mut self) -> Result<()> {
        let request = McpRequest {
            jsonrpc: "2.0".to_string(),
            id: self.next_id(),
            method: "shutdown".to_string(),
            params: None,
        };

        match self.send_request(request).await {
            Ok(_) => {
                info!("MCP client '{}' shut down successfully", self.server_name);
                Ok(())
            }
            Err(e) => {
                warn!("MCP shutdown error: {}", e);
                Ok(()) // Graceful shutdown, ignore errors
            }
        }
    }
}

/// MCP server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServerConfig {
    pub name: String,
    #[serde(flatten)]
    pub transport: McpTransportConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "transport", rename_all = "lowercase")]
pub enum McpTransportConfig {
    Stdio {
        command: String,
        #[serde(default)]
        args: Vec<String>,
        #[serde(default)]
        env: std::collections::HashMap<String, String>,
    },
    Sse {
        url: String,
        #[serde(default)]
        headers: std::collections::HashMap<String, String>,
    },
}

/// Manager for multiple MCP servers
pub struct McpManager {
    clients: std::collections::HashMap<String, McpClient>,
}

impl McpManager {
    pub fn new() -> Self {
        Self {
            clients: std::collections::HashMap::new(),
        }
    }

    pub fn add_client(&mut self, name: impl Into<String>, client: McpClient) {
        self.clients.insert(name.into(), client);
    }

    pub fn get_client(&mut self, name: &str) -> Option<&mut McpClient> {
        self.clients.get_mut(name)
    }

    pub fn remove_client(&mut self, name: &str) -> Option<McpClient> {
        self.clients.remove(name)
    }

    pub fn list_servers(&self) -> Vec<&str> {
        self.clients.keys().map(|k| k.as_str()).collect()
    }

    pub fn all_tools(&self) -> Vec<ToolDefinition> {
        self.clients
            .values()
            .flat_map(|c| c.get_tools().to_vec())
            .collect()
    }
}

impl Default for McpManager {
    fn default() -> Self {
        Self::new()
    }
}
