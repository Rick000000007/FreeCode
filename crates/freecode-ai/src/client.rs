use freecode_core::types::*;
use freecode_core::Result;
use std::collections::HashMap;

/// Options for AI completion requests
#[derive(Debug, Clone)]
pub struct CompletionOptions {
    pub model: String,
    pub messages: Vec<Message>,
    pub tools: Option<Vec<ToolDefinition>>,
    pub temperature: Option<f32>,
    pub max_tokens: Option<usize>,
    pub stream: bool,
    pub system_prompt: Option<String>,
    pub response_format: Option<ResponseFormat>,
    pub timeout_seconds: u64,
    pub extra_params: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone)]
pub enum ResponseFormat {
    Text,
    Json,
    JsonSchema { schema: serde_json::Value },
}

impl Default for CompletionOptions {
    fn default() -> Self {
        Self {
            model: String::new(),
            messages: Vec::new(),
            tools: None,
            temperature: Some(0.7),
            max_tokens: None,
            stream: true,
            system_prompt: None,
            response_format: Some(ResponseFormat::Text),
            timeout_seconds: 120,
            extra_params: HashMap::new(),
        }
    }
}

/// Response from AI completion
#[derive(Debug, Clone)]
pub struct CompletionResponse {
    pub content: String,
    pub tool_calls: Vec<ToolCall>,
    pub usage: Option<TokenUsage>,
    pub finish_reason: Option<FinishReason>,
    pub model: String,
}

/// Core AI client trait that all providers implement
#[async_trait::async_trait]
pub trait AiClient: Send + Sync {
    /// Get the provider name
    fn name(&self) -> &str;

    /// Get the current model
    fn model(&self) -> &str;

    /// Set the model to use
    fn set_model(&mut self, model: String);

    /// Check if the client is properly configured
    fn is_configured(&self) -> bool;

    /// Send a completion request and get a full response
    async fn complete(&self, options: CompletionOptions) -> Result<CompletionResponse>;

    /// Send a completion request and stream the response
    async fn stream(
        &self,
        options: CompletionOptions,
    ) -> Result<futures::stream::BoxStream<'static, Result<StreamChunk>>>;

    /// List available models from this provider
    async fn list_models(&self) -> Result<Vec<ModelInfo>>;

    /// Get model information
    async fn get_model_info(&self, model_id: &str) -> Result<ModelInfo>;

    /// Check provider health/connectivity
    async fn health_check(&self) -> Result<bool>;

    /// Get provider capabilities
    fn capabilities(&self) -> ModelCapabilities;

    /// Count tokens in text (approximate)
    fn count_tokens(&self, text: &str) -> usize {
        // Rough estimate: ~4 characters per token
        (text.len() / 4).max(1)
    }

    /// Count tokens in messages
    fn count_message_tokens(&self, messages: &[Message]) -> usize {
        messages
            .iter()
            .map(|m| self.count_tokens(&m.content.as_text()) + 4) // +4 for message overhead
            .sum()
    }
}

/// Helper trait for building completion options
pub struct CompletionBuilder {
    options: CompletionOptions,
}

impl CompletionBuilder {
    pub fn new(model: impl Into<String>) -> Self {
        Self {
            options: CompletionOptions {
                model: model.into(),
                ..Default::default()
            },
        }
    }

    pub fn with_messages(mut self, messages: Vec<Message>) -> Self {
        self.options.messages = messages;
        self
    }

    pub fn with_tools(mut self, tools: Vec<ToolDefinition>) -> Self {
        self.options.tools = Some(tools);
        self
    }

    pub fn with_temperature(mut self, temp: f32) -> Self {
        self.options.temperature = Some(temp);
        self
    }

    pub fn with_max_tokens(mut self, tokens: usize) -> Self {
        self.options.max_tokens = Some(tokens);
        self
    }

    pub fn with_streaming(mut self, stream: bool) -> Self {
        self.options.stream = stream;
        self
    }

    pub fn with_system_prompt(mut self, prompt: impl Into<String>) -> Self {
        self.options.system_prompt = Some(prompt.into());
        self
    }

    pub fn build(self) -> CompletionOptions {
        self.options
    }
}
