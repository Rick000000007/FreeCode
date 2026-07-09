use freecode_core::security::{AuditLogger, PermissionManager};
use freecode_core::types::{ToolCall, ToolResult};
use freecode_core::{FreeCodeError, Result};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, error, info, warn};

/// A tool that can be executed
#[async_trait::async_trait]
pub trait Tool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    fn schema(&self) -> serde_json::Value;
    async fn execute(&self, args: serde_json::Value) -> Result<String>;
    fn is_destructive(&self) -> bool {
        false
    }
    fn requires_confirmation(&self) -> bool {
        false
    }
}

/// Registry of available tools
pub struct ToolRegistry {
    tools: RwLock<HashMap<String, Arc<dyn Tool>>>,
    permission_manager: PermissionManager,
}

impl ToolRegistry {
    pub fn new() -> Self {
        Self {
            tools: RwLock::new(HashMap::new()),
            permission_manager: PermissionManager::new(),
        }
    }

    /// Register a tool
    pub async fn register(&self, tool: Arc<dyn Tool>) {
        let name = tool.name().to_string();
        debug!("Registering tool: {}", name);
        let mut tools = self.tools.write().await;
        tools.insert(name, tool);
    }

    /// Unregister a tool
    pub async fn unregister(&self, name: &str) -> Option<Arc<dyn Tool>> {
        debug!("Unregistering tool: {}", name);
        let mut tools = self.tools.write().await;
        tools.remove(name)
    }

    /// Get a tool by name
    pub async fn get(&self, name: &str) -> Option<Arc<dyn Tool>> {
        let tools = self.tools.read().await;
        tools.get(name).cloned()
    }

    /// List all registered tools
    pub async fn list(&self) -> Vec<Arc<dyn Tool>> {
        let tools = self.tools.read().await;
        tools.values().cloned().collect()
    }

    /// Check if a tool is registered
    pub async fn has_tool(&self, name: &str) -> bool {
        let tools = self.tools.read().await;
        tools.contains_key(name)
    }

    /// Get tool definitions for AI function calling
    pub async fn get_tool_definitions(&self) -> Vec<freecode_core::types::ToolDefinition> {
        let tools = self.tools.read().await;
        tools
            .values()
            .map(|t| freecode_core::types::ToolDefinition {
                name: t.name().to_string(),
                description: t.description().to_string(),
                parameters: t.schema(),
            })
            .collect()
    }
}

impl Default for ToolRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Executes tool calls from AI models
pub struct ToolExecutor {
    registry: Arc<ToolRegistry>,
    permission_manager: PermissionManager,
}

impl ToolExecutor {
    pub fn new(registry: Arc<ToolRegistry>) -> Self {
        Self {
            registry,
            permission_manager: PermissionManager::new(),
        }
    }

    /// Execute a single tool call
    pub async fn execute(&self, tool_call: &ToolCall) -> Result<ToolResult> {
        let start = std::time::Instant::now();

        let tool = self
            .registry
            .get(&tool_call.name)
            .await
            .ok_or_else(|| FreeCodeError::ToolNotFound(tool_call.name.clone()))?;

        info!("Executing tool: {} with args: {}", tool_call.name, tool_call.arguments);

        // Check permissions for destructive operations
        if tool.is_destructive() && self.permission_manager.needs_confirmation(tool.name()) {
            warn!("Destructive tool '{}' requires confirmation", tool_call.name);
            // In interactive mode, would prompt user here
            // For now, we allow but log
        }

        // Execute the tool
        let result = match tool.execute(tool_call.arguments.clone()).await {
            Ok(output) => {
                let elapsed = start.elapsed().as_millis() as u64;
                AuditLogger::log_tool_execution(&tool_call.name, &tool_call.arguments.to_string(), &output);

                ToolResult {
                    tool_call_id: tool_call.id.clone(),
                    name: tool_call.name.clone(),
                    content: output,
                    is_error: false,
                    execution_time_ms: elapsed,
                }
            }
            Err(e) => {
                let elapsed = start.elapsed().as_millis() as u64;
                let error_msg = format!("Error: {}", e.user_message());
                error!("Tool '{}' failed: {}", tool_call.name, error_msg);

                ToolResult {
                    tool_call_id: tool_call.id.clone(),
                    name: tool_call.name.clone(),
                    content: error_msg,
                    is_error: true,
                    execution_time_ms: elapsed,
                }
            }
        };

        Ok(result)
    }

    /// Execute multiple tool calls in sequence
    pub async fn execute_all(&self, tool_calls: &[ToolCall]) -> Vec<ToolResult> {
        let mut results = Vec::new();
        for call in tool_calls {
            match self.execute(call).await {
                Ok(result) => results.push(result),
                Err(e) => results.push(ToolResult {
                    tool_call_id: call.id.clone(),
                    name: call.name.clone(),
                    content: format!("Execution error: {}", e.user_message()),
                    is_error: true,
                    execution_time_ms: 0,
                }),
            }
        }
        results
    }

    /// Execute tool calls in parallel where possible
    pub async fn execute_parallel(&self, tool_calls: &[ToolCall]) -> Vec<ToolResult> {
        let futures: Vec<_> = tool_calls.iter().map(|call| self.execute(call)).collect();
        let results = futures::future::join_all(futures).await;
        results.into_iter().map(|r| r.unwrap_or_else(|e| ToolResult {
            tool_call_id: "unknown".to_string(),
            name: "unknown".to_string(),
            content: format!("Fatal error: {}", e.user_message()),
            is_error: true,
            execution_time_ms: 0,
        })).collect()
    }
}
