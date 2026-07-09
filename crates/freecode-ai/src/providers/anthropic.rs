use freecode_core::config::ProviderConfig;
use freecode_core::types::*;
use freecode_core::{FreeCodeError, Result};

use crate::client::{AiClient, CompletionOptions, CompletionResponse, ResponseFormat};

use futures::stream::StreamExt;
use reqwest::header::{HeaderMap, HeaderValue, CONTENT_TYPE};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;

/// Anthropic Claude API provider
pub struct AnthropicProvider {
    config: ProviderConfig,
    client: reqwest::Client,
    model: String,
}

#[derive(Debug, Serialize)]
struct AnthropicRequest {
    model: String,
    messages: Vec<AnthropicMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    system: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<Vec<AnthropicTool>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    stream: bool,
    #[serde(flatten)]
    extra: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct AnthropicMessage {
    role: String,
    content: Vec<AnthropicContent>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
#[serde(tag = "type", rename_all = "snake_case")]
enum AnthropicContent {
    Text { text: String },
    Image { source: AnthropicImageSource },
    ToolUse { id: String, name: String, input: serde_json::Value },
    ToolResult { tool_use_id: String, content: String, is_error: Option<bool> },
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct AnthropicImageSource {
    #[serde(rename = "type")]
    source_type: String,
    media_type: String,
    data: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct AnthropicTool {
    name: String,
    description: String,
    input_schema: serde_json::Value,
}

#[derive(Debug, Deserialize)]
struct AnthropicResponse {
    content: Vec<AnthropicContent>,
    #[serde(default)]
    usage: AnthropicUsage,
    model: String,
    stop_reason: Option<String>,
}

#[derive(Debug, Deserialize, Default)]
struct AnthropicUsage {
    input_tokens: usize,
    output_tokens: usize,
}

#[derive(Debug, Deserialize)]
struct AnthropicStreamEvent {
    #[serde(rename = "type")]
    event_type: String,
    #[serde(default)]
    content_block: Option<AnthropicContent>,
    #[serde(default)]
    delta: Option<AnthropicDelta>,
    #[serde(default)]
    usage: Option<AnthropicUsage>,
    #[serde(default)]
    content: Option<Vec<AnthropicContent>>,
}

#[derive(Debug, Deserialize, Default)]
struct AnthropicDelta {
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    partial_json: Option<String>,
    #[serde(default)]
    stop_reason: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AnthropicModel {
    id: String,
    #[serde(default)]
    display_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AnthropicModelsResponse {
    data: Vec<AnthropicModel>,
}

impl AnthropicProvider {
    pub fn new(config: ProviderConfig) -> Result<Self> {
        let model = config
            .default_model
            .clone()
            .unwrap_or_else(|| "claude-sonnet-4-20250514".to_string());

        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(config.timeout_seconds))
            .build()
            .map_err(|e| FreeCodeError::Internal(format!("Failed to build HTTP client: {}", e)))?;

        Ok(Self {
            config,
            client,
            model,
        })
    }

    fn build_headers(&self) -> Result<HeaderMap> {
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));
        headers.insert("anthropic-version", HeaderValue::from_static("2023-06-01"));
        headers.insert("x-api-key", HeaderValue::from_str(
            self.config.api_key.as_deref().unwrap_or("")
        ).map_err(|e| FreeCodeError::Authentication(format!("Invalid API key: {}", e)))?);

        for (key, value) in &self.config.extra_headers {
            let header_name = reqwest::header::HeaderName::from_bytes(key.as_bytes())
                .map_err(|e| FreeCodeError::Internal(format!("Invalid header: {}", e)))?;
            headers.insert(header_name, HeaderValue::from_str(value)
                .map_err(|e| FreeCodeError::Internal(format!("Invalid header value: {}", e)))?);
        }

        Ok(headers)
    }

    fn base_url(&self) -> String {
        self.config
            .base_url
            .clone()
            .unwrap_or_else(|| "https://api.anthropic.com".to_string())
    }

    fn convert_messages(&self, options: &CompletionOptions) -> (Vec<AnthropicMessage>, Option<String>) {
        let mut messages = Vec::new();
        let mut system = options.system_prompt.clone();

        for msg in &options.messages {
            let role = match msg.role {
                MessageRole::System => {
                    if system.is_none() {
                        system = Some(msg.content.as_text());
                    }
                    continue;
                }
                MessageRole::User => "user",
                MessageRole::Assistant => "assistant",
                MessageRole::Tool => "user",
            };

            let content = match &msg.content {
                MessageContent::Text(text) => vec![AnthropicContent::Text { text: text.clone() }],
                MessageContent::Parts(parts) => {
                    parts
                        .iter()
                        .map(|p| match p {
                            ContentPart::Text { text } => AnthropicContent::Text { text: text.clone() },
                            ContentPart::Image { source } => match source {
                                ImageSource::Base64 { media_type, data } => AnthropicContent::Image {
                                    source: AnthropicImageSource {
                                        source_type: "base64".to_string(),
                                        media_type: media_type.clone(),
                                        data: data.clone(),
                                    },
                                },
                                ImageSource::Url { url } => AnthropicContent::Text {
                                    text: format!("![Image]({})", url),
                                },
                                ImageSource::Path { path } => AnthropicContent::Text {
                                    text: format!("![Image]({})", path.display()),
                                },
                            },
                            ContentPart::ToolUse { id, name, input } => AnthropicContent::ToolUse {
                                id: id.clone(),
                                name: name.clone(),
                                input: input.clone(),
                            },
                            ContentPart::ToolResult { tool_use_id, content, is_error } => {
                                AnthropicContent::ToolResult {
                                    tool_use_id: tool_use_id.clone(),
                                    content: content.clone(),
                                    is_error: Some(*is_error),
                                }
                            }
                        })
                        .collect()
                }
            };

            messages.push(AnthropicMessage {
                role: role.to_string(),
                content,
            });
        }

        (messages, system)
    }

    fn convert_tools(&self, tools: &[ToolDefinition]) -> Vec<AnthropicTool> {
        tools
            .iter()
            .map(|t| AnthropicTool {
                name: t.name.clone(),
                description: t.description.clone(),
                input_schema: t.parameters.clone(),
            })
            .collect()
    }

    fn parse_response(&self, response: AnthropicResponse) -> Result<CompletionResponse> {
        let mut content_parts = Vec::new();
        let mut tool_calls = Vec::new();

        for block in response.content {
            match block {
                AnthropicContent::Text { text } => content_parts.push(text),
                AnthropicContent::ToolUse { id, name, input } => {
                    tool_calls.push(ToolCall {
                        id,
                        name,
                        arguments: input,
                    });
                }
                _ => {}
            }
        }

        let finish_reason = response.stop_reason.as_ref().and_then(|r| match r.as_str() {
            "end_turn" => Some(FinishReason::Stop),
            "max_tokens" => Some(FinishReason::Length),
            "tool_use" => Some(FinishReason::ToolCalls),
            "stop_sequence" => Some(FinishReason::Stop),
            _ => None,
        });

        Ok(CompletionResponse {
            content: content_parts.join(""),
            tool_calls,
            usage: Some(TokenUsage {
                prompt_tokens: response.usage.input_tokens,
                completion_tokens: response.usage.output_tokens,
                total_tokens: response.usage.input_tokens + response.usage.output_tokens,
            }),
            finish_reason,
            model: response.model,
        })
    }
}

#[async_trait::async_trait]
impl AiClient for AnthropicProvider {
    fn name(&self) -> &str {
        "anthropic"
    }

    fn model(&self) -> &str {
        &self.model
    }

    fn set_model(&mut self, model: String) {
        self.model = model;
    }

    fn is_configured(&self) -> bool {
        self.config.api_key.is_some()
    }

    async fn complete(&self, options: CompletionOptions) -> Result<CompletionResponse> {
        let url = format!("{}/v1/messages", self.base_url());
        let headers = self.build_headers()?;
        let (messages, system) = self.convert_messages(&options);

        let request = AnthropicRequest {
            model: options.model.clone(),
            messages,
            system,
            tools: options.tools.as_ref().map(|t| self.convert_tools(t)),
            max_tokens: options.max_tokens.or(Some(8192)),
            temperature: options.temperature,
            stream: false,
            extra: options.extra_params,
        };

        let response = self
            .client
            .post(&url)
            .headers(headers)
            .json(&request)
            .send()
            .await
            .map_err(|e| FreeCodeError::ApiRequest {
                status: 0,
                message: format!("Request failed: {}", e),
            })?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(FreeCodeError::ApiRequest {
                status: status.as_u16(),
                message: body,
            });
        }

        let anthropic_response: AnthropicResponse = response.json().await.map_err(|e| {
            FreeCodeError::AiProvider {
                provider: self.name().to_string(),
                message: format!("Failed to parse response: {}", e),
            }
        })?;

        self.parse_response(anthropic_response)
    }

    async fn stream(
        &self,
        options: CompletionOptions,
    ) -> Result<futures::stream::BoxStream<'static, Result<StreamChunk>>> {
        let url = format!("{}/v1/messages", self.base_url());
        let headers = self.build_headers()?;
        let (messages, system) = self.convert_messages(&options);

        let request = AnthropicRequest {
            model: options.model.clone(),
            messages,
            system,
            tools: options.tools.as_ref().map(|t| self.convert_tools(t)),
            max_tokens: options.max_tokens.or(Some(8192)),
            temperature: options.temperature,
            stream: true,
            extra: options.extra_params,
        };

        let response = self
            .client
            .post(&url)
            .headers(headers)
            .json(&request)
            .send()
            .await
            .map_err(|e| FreeCodeError::ApiRequest {
                status: 0,
                message: format!("Request failed: {}", e),
            })?;

        let status = response.status();
        if !status.is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(FreeCodeError::ApiRequest {
                status: status.as_u16(),
                message: body,
            });
        }

        let byte_stream = response.bytes_stream();
        let stream = byte_stream
            .filter_map(|result| async move {
                match result {
                    Ok(bytes) => {
                        let text = String::from_utf8_lossy(&bytes);
                        let events: Vec<_> = text
                            .lines()
                            .filter(|l| l.starts_with("data: "))
                            .filter_map(|l| {
                                let data = &l[6..];
                                serde_json::from_str::<AnthropicStreamEvent>(data).ok()
                            })
                            .collect();

                        let mut chunks = Vec::new();
                        let mut current_text = String::new();

                        for event in events {
                            match event.event_type.as_str() {
                                "content_block_delta" => {
                                    if let Some(delta) = event.delta {
                                        if let Some(text) = delta.text {
                                            current_text.push_str(&text);
                                        }
                                    }
                                }
                                "message_delta" => {
                                    let finish_reason = event.delta.and_then(|d| d.stop_reason).and_then(|r| match r.as_str() {
                                        "end_turn" => Some(FinishReason::Stop),
                                        "max_tokens" => Some(FinishReason::Length),
                                        "tool_use" => Some(FinishReason::ToolCalls),
                                        "stop_sequence" => Some(FinishReason::Stop),
                                        _ => None,
                                    });

                                    let usage = event.usage.map(|u| TokenUsage {
                                        prompt_tokens: u.input_tokens,
                                        completion_tokens: u.output_tokens,
                                        total_tokens: u.input_tokens + u.output_tokens,
                                    });

                                    chunks.push(Ok(StreamChunk {
                                        delta: std::mem::take(&mut current_text),
                                        tool_calls: vec![],
                                        finish_reason,
                                        usage,
                                    }));
                                }
                                _ => {}
                            }
                        }

                        if !current_text.is_empty() {
                            chunks.push(Ok(StreamChunk {
                                delta: current_text,
                                tool_calls: vec![],
                                finish_reason: None,
                                usage: None,
                            }));
                        }

                        Some(futures::stream::iter(chunks))
                    }
                    Err(e) => Some(futures::stream::iter(vec![Err(FreeCodeError::ApiRequest {
                        status: 0,
                        message: format!("Stream error: {}", e),
                    })])),
                }
            })
            .flatten()
            .boxed();

        Ok(stream)
    }

    async fn list_models(&self) -> Result<Vec<ModelInfo>> {
        let url = format!("{}/v1/models", self.base_url());
        let headers = self.build_headers()?;

        let response = self
            .client
            .get(&url)
            .headers(headers)
            .send()
            .await;

        match response {
            Ok(resp) if resp.status().is_success() => {
                let model_list: AnthropicModelsResponse = resp.json().await.map_err(|e| {
                    FreeCodeError::AiProvider {
                        provider: self.name().to_string(),
                        message: format!("Failed to parse model list: {}", e),
                    }
                })?;

                Ok(model_list
                    .data
                    .into_iter()
                    .map(|m| ModelInfo {
                        id: m.id.clone(),
                        name: m.display_name.unwrap_or_else(|| m.id.clone()),
                        provider: "anthropic".to_string(),
                        context_window: 200000,
                        max_output_tokens: 8192,
                        capabilities: ModelCapabilities {
                            streaming: true,
                            tool_calling: true,
                            vision: true,
                            reasoning: false,
                            json_mode: true,
                            embeddings: false,
                            function_calling: true,
                            system_prompt: true,
                        },
                        pricing: None,
                        description: None,
                    })
                    .collect())
            }
            _ => Ok(self.default_models()),
        }
    }

    async fn get_model_info(&self, model_id: &str) -> Result<ModelInfo> {
        let models = self.list_models().await?;
        models
            .into_iter()
            .find(|m| m.id == model_id)
            .ok_or_else(|| FreeCodeError::InvalidModel(model_id.to_string()))
    }

    async fn health_check(&self) -> Result<bool> {
        let url = format!("{}/v1/models", self.base_url());
        let headers = self.build_headers()?;

        match self
            .client
            .get(&url)
            .headers(headers)
            .timeout(std::time::Duration::from_secs(10))
            .send()
            .await
        {
            Ok(resp) => Ok(resp.status().is_success()),
            Err(_) => Ok(false),
        }
    }

    fn capabilities(&self) -> ModelCapabilities {
        ModelCapabilities {
            streaming: true,
            tool_calling: true,
            vision: true,
            reasoning: false,
            json_mode: true,
            embeddings: false,
            function_calling: true,
            system_prompt: true,
        }
    }
}

impl AnthropicProvider {
    fn default_models(&self) -> Vec<ModelInfo> {
        vec![
            ModelInfo {
                id: "claude-sonnet-4-20250514".to_string(),
                name: "Claude Sonnet 4".to_string(),
                provider: "anthropic".to_string(),
                context_window: 200000,
                max_output_tokens: 64000,
                capabilities: ModelCapabilities {
                    streaming: true,
                    tool_calling: true,
                    vision: true,
                    reasoning: true,
                    json_mode: true,
                    embeddings: false,
                    function_calling: true,
                    system_prompt: true,
                },
                pricing: Some(Pricing {
                    input_per_1m: 3.0,
                    output_per_1m: 15.0,
                }),
                description: Some("Balanced performance and speed".to_string()),
            },
            ModelInfo {
                id: "claude-opus-4-20250514".to_string(),
                name: "Claude Opus 4".to_string(),
                provider: "anthropic".to_string(),
                context_window: 200000,
                max_output_tokens: 64000,
                capabilities: ModelCapabilities {
                    streaming: true,
                    tool_calling: true,
                    vision: true,
                    reasoning: true,
                    json_mode: true,
                    embeddings: false,
                    function_calling: true,
                    system_prompt: true,
                },
                pricing: Some(Pricing {
                    input_per_1m: 15.0,
                    output_per_1m: 75.0,
                }),
                description: Some("Maximum capability for complex tasks".to_string()),
            },
            ModelInfo {
                id: "claude-haiku-4-20250514".to_string(),
                name: "Claude Haiku 4".to_string(),
                provider: "anthropic".to_string(),
                context_window: 200000,
                max_output_tokens: 8192,
                capabilities: ModelCapabilities {
                    streaming: true,
                    tool_calling: true,
                    vision: true,
                    reasoning: false,
                    json_mode: true,
                    embeddings: false,
                    function_calling: true,
                    system_prompt: true,
                },
                pricing: Some(Pricing {
                    input_per_1m: 0.25,
                    output_per_1m: 1.25,
                }),
                description: Some("Fastest responses for everyday tasks".to_string()),
            },
        ]
    }
}
