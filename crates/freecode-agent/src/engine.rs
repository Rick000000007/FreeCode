use freecode_ai::client::{AiClient, CompletionOptions};
use freecode_ai::tools::BuiltInTools;
use freecode_core::context::ContextWindow;
use freecode_core::types::*;
use freecode_core::{FreeCodeError, Result};
use freecode_tools::executor::{ToolExecutor, ToolRegistry};

use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{debug, error, info, warn};

/// Autonomous agent engine that plans and executes multi-step tasks
pub struct AgentEngine {
    client: Arc<dyn AiClient>,
    tool_registry: Arc<ToolRegistry>,
    context: RwLock<ContextWindow>,
    max_iterations: usize,
    state: Arc<RwLock<super::state::AgentState>>,
}

impl AgentEngine {
    pub fn new(
        client: Arc<dyn AiClient>,
        tool_registry: Arc<ToolRegistry>,
        context_window: usize,
    ) -> Self {
        Self {
            client,
            tool_registry,
            context: RwLock::new(ContextWindow::new(context_window)),
            max_iterations: 25,
            state: Arc::new(RwLock::new(super::state::AgentState::new())),
        }
    }

    pub fn with_max_iterations(mut self, max: usize) -> Self {
        self.max_iterations = max;
        self
    }

    /// Run the agent with a user query
    pub async fn run(&self, query: &str, workspace_ctx: Option<String>) -> Result<AgentResult> {
        info!("Agent starting with query: {}", query);

        let mut state = self.state.write().await;
        state.reset();
        state.status = AgentStatus::Running;
        drop(state);

        let mut iteration = 0;
        let mut final_response = String::new();

        // Build system prompt
        let tools = self.tool_registry.get_tool_definitions().await;
        let system_prompt = self.build_system_prompt(&tools, workspace_ctx);

        // Build initial messages
        let mut messages = vec![Message {
            id: MessageId(freecode_core::utils::generate_short_id()),
            role: MessageRole::User,
            content: MessageContent::Text(query.to_string()),
            timestamp: chrono::Utc::now(),
            metadata: Default::default(),
            model: None,
            usage: None,
        }];

        while iteration < self.max_iterations {
            iteration += 1;
            debug!("Agent iteration {}", iteration);

            // Get completion from AI
            let options = CompletionOptions {
                model: self.client.model().to_string(),
                messages: messages.clone(),
                tools: Some(tools.clone()),
                system_prompt: Some(system_prompt.clone()),
                temperature: Some(0.3),
                max_tokens: Some(4096),
                stream: false,
                ..Default::default()
            };

            let response = match self.client.complete(options).await {
                Ok(resp) => resp,
                Err(e) => {
                    error!("AI completion failed: {}", e);
                    let mut state = self.state.write().await;
                    state.status = AgentStatus::Failed;
                    state.error = Some(e.user_message());
                    return Err(e);
                }
            };

            // Add assistant message to context
            let assistant_content = if response.tool_calls.is_empty() {
                MessageContent::Text(response.content.clone())
            } else {
                let mut parts = vec![];
                if !response.content.is_empty() {
                    parts.push(ContentPart::Text {
                        text: response.content.clone(),
                    });
                }
                for tc in &response.tool_calls {
                    parts.push(ContentPart::ToolUse {
                        id: tc.id.clone(),
                        name: tc.name.clone(),
                        input: tc.arguments.clone(),
                    });
                }
                MessageContent::Parts(parts)
            };

            messages.push(Message {
                id: MessageId(freecode_core::utils::generate_short_id()),
                role: MessageRole::Assistant,
                content: assistant_content,
                timestamp: chrono::Utc::now(),
                metadata: Default::default(),
                model: Some(self.client.model().to_string()),
                usage: response.usage.clone(),
            });

            // If no tool calls, we're done
            if response.tool_calls.is_empty() {
                final_response = response.content;
                break;
            }

            // Execute tool calls
            let executor = ToolExecutor::new(self.tool_registry.clone());
            let results = executor.execute_all(&response.tool_calls).await;

            // Add tool results to messages
            for result in &results {
                let content = if result.is_error {
                    format!("Error executing {}: {}", result.name, result.content)
                } else {
                    format!("Result of {}: {}", result.name, result.content)
                };

                messages.push(Message {
                    id: MessageId(freecode_core::utils::generate_short_id()),
                    role: MessageRole::Tool,
                    content: MessageContent::Parts(vec![ContentPart::ToolResult {
                        tool_use_id: result.tool_call_id.clone(),
                        content,
                        is_error: result.is_error,
                    }]),
                    timestamp: chrono::Utc::now(),
                    metadata: Default::default(),
                    model: None,
                    usage: None,
                });
            }

            // Update state
            {
                let mut state = self.state.write().await;
                state.iterations = iteration;
                state.tool_calls_executed += response.tool_calls.len();
            }
        }

        let mut state = self.state.write().await;
        state.status = AgentStatus::Completed;
        state.iterations = iteration;

        info!("Agent completed after {} iterations", iteration);

        Ok(AgentResult {
            response: final_response,
            iterations: iteration,
            tool_calls_executed: state.tool_calls_executed,
            status: AgentStatus::Completed,
        })
    }

    fn build_system_prompt(
        &self,
        tools: &[ToolDefinition],
        workspace_ctx: Option<String>,
    ) -> String {
        let mut prompt = String::from(
            "You are FreeCode Agent, an expert software engineering assistant. You can use tools to interact with the codebase.\n\n"
        );

        if let Some(ctx) = workspace_ctx {
            prompt.push_str(&format!("Workspace context:\n{}\n\n", ctx));
        }

        prompt.push_str("Available tools:\n");
        for tool in tools {
            prompt.push_str(&format!("- {}: {}\n", tool.name, tool.description));
        }

        prompt.push_str("\nWhen you need to use a tool, output a tool call. After receiving the result, continue with your analysis.\n");
        prompt.push_str("Think step by step and be thorough in your analysis.\n");
        prompt.push_str("Always prefer making targeted edits rather than rewriting entire files.\n");
        prompt.push_str("If you complete the task, provide a clear summary of what was done.\n");

        prompt
    }

    /// Get current agent status
    pub async fn status(&self) -> AgentStatus {
        let state = self.state.read().await;
        state.status.clone()
    }
}

/// Agent execution result
#[derive(Debug, Clone)]
pub struct AgentResult {
    pub response: String,
    pub iterations: usize,
    pub tool_calls_executed: usize,
    pub status: AgentStatus,
}

/// Agent execution status
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentStatus {
    Idle,
    Running,
    Completed,
    Failed,
    Cancelled,
}
