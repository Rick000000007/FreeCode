use freecode_core::config::ProviderConfig;
use freecode_core::types::*;
use freecode_core::{FreeCodeError, Result};

use crate::client::{AiClient, CompletionOptions, CompletionResponse, ResponseFormat};
use crate::providers::ProviderType;

use futures::stream::{self, StreamExt};
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION, CONTENT_TYPE};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;

/// OpenAI-compatible API provider
/// Works with: OpenAI, OpenRouter, LocalAI, llama.cpp, vLLM, LM Studio, LiteLLM, KoboldCpp, and any OpenAI-compatible endpoint
pub struct OpenAiCompatibleProvider {
    config: ProviderConfig,
    provider_type: ProviderType,
    client: reqwest::Client,
    model: String,
}

#[derive(Debug, Serialize)]
struct OpenAIRequest {
    model: String,
    messages: Vec<OpenAIMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<Vec<OpenAITool>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_tokens: Option<usize>,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    response_format: Option<serde_json::Value>,
    #[serde(flatten)]
    extra: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct OpenAIMessage {
    role: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    content: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_calls: Option<Vec<OpenAIToolCall>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_call_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct OpenAITool {
    #[serde(rename = "type")]
    tool_type: String,
    function: OpenAIFunction,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct OpenAIFunction {
    name: String,
    description: String,
    parameters: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct OpenAIToolCall {
    id: String,
    #[serde(rename = "type")]
    call_type: String,
    function: OpenAIFunctionCall,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct OpenAIFunctionCall {
    name: String,
    arguments: String,
}

#[derive(Debug, Deserialize)]
struct OpenAIResponse {
    choices: Vec<OpenAIChoice>,
    usage: Option<OpenAIUsage>,
    model: String,
}

#[derive(Debug, Deserialize)]
struct OpenAIChoice {
    message: Option<OpenAIResponseMessage>,
    delta: Option<OpenAIDelta>,
    finish_reason: Option<String>,
    index: u32,
}

#[derive(Debug, Deserialize)]
struct OpenAIResponseMessage {
    role: Option<String>,
    content: Option<String>,
    tool_calls: Option<Vec<OpenAIToolCall>>,
}

#[derive(Debug, Deserialize)]
struct OpenAIDelta {
    role: Option<String>,
    content: Option<String>,
    tool_calls: Option<Vec<OpenAIToolCall>>,
}

#[derive(Debug, Deserialize)]
struct OpenAIUsage {
    prompt_tokens: usize,
    completion_tokens: usize,
    total_tokens: usize,
}

#[derive(Debug, Deserialize)]
struct OpenAIModelList {
    data: Vec<OpenAIModel>,
}

#[derive(Debug, Deserialize)]
struct OpenAIModel {
    id: String,
}

impl OpenAiCompatibleProvider {
    pub fn new(config: ProviderConfig, provider_type: ProviderType) -> Result<Self> {
        let model = config
            .default_model
            .clone()
            .unwrap_or_else(|| "gpt-4".to_string());

        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(config.timeout_seconds))
            .build()
            .map_err(|e| FreeCodeError::Internal(format!("Failed to build HTTP client: {}", e)))?;

        Ok(Self {
            config,
            provider_type,
            client,
            model,
        })
    }

    fn build_headers(&self) -> Result<HeaderMap> {
        let mut headers = HeaderMap::new();
        headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/json"));

        // Add API key if available
        if let Some(api_key) = &self.config.api_key {
            let auth_value = format!("Bearer {}", api_key);
            headers.insert(
                AUTHORIZATION,
                HeaderValue::from_str(&auth_value)
                    .map_err(|e| FreeCodeError::Internal(format!("Invalid API key: {}", e)))?,
            );
        }

        // Add extra headers from config
        for (key, value) in &self.config.extra_headers {
            let header_name = reqwest::header::HeaderName::from_bytes(key.as_bytes())
                .map_err(|e| FreeCodeError::Internal(format!("Invalid header name '{}': {}", key, e)))?;
            headers.insert(
                header_name,
                HeaderValue::from_str(value)
                    .map_err(|e| FreeCodeError::Internal(format!("Invalid header value '{}': {}", value, e)))?,
            );
        }

        Ok(headers)
    }

    fn base_url(&self) -> String {
        self.config
            .base_url
            .clone()
            .unwrap_or_else(|| "https://api.openai.com".to_string())
    }

    fn build_messages(&self, options: &CompletionOptions) -> Vec<OpenAIMessage> {
        let mut messages = Vec::new();

        // Add system message if provided
        if let Some(system) = &options.system_prompt {
            messages.push(OpenAIMessage {
                role: "system".to_string(),
                content: Some(system.clone()),
                tool_calls: None,
                tool_call_id: None,
                name: None,
            });
        }

        // Convert messages
        for msg in &options.messages {
            let role = match msg.role {
                MessageRole::System => "system",
                MessageRole::User => "user",
                MessageRole::Assistant => "assistant",
                MessageRole::Tool => "tool",
            };

            let mut openai_msg = OpenAIMessage {
                role: role.to_string(),
                content: Some(msg.content.as_text()),
                tool_calls: None,
                tool_call_id: None,
                name: None,
            };

            // Handle tool calls and results
            if let MessageContent::Parts(parts) = &msg.content {
                let mut tool_calls = Vec::new();
                let mut text_parts = Vec::new();

                for part in parts {
                    match part {
                        ContentPart::ToolUse { id, name, input } => {
                            tool_calls.push(OpenAIToolCall {
                                id: id.clone(),
                                call_type: "function".to_string(),
                                function: OpenAIFunctionCall {
                                    name: name.clone(),
                                    arguments: input.to_string(),
                                },
                            });
                        }
                        ContentPart::ToolResult {
                            tool_use_id,
                            content,
                            ..
                        } => {
                            openai_msg.tool_call_id = Some(tool_use_id.clone());
                            openai_msg.content = Some(content.clone());
                        }
                        ContentPart::Text { text } => {
                            text_parts.push(text.clone());
                        }
                        _ => {}
                    }
                }

                if !tool_calls.is_empty() {
                    openai_msg.tool_calls = Some(tool_calls);
                    openai_msg.content = if text_parts.is_empty() {
                        None
                    } else {
                        Some(text_parts.join(""))
                    };
                }
            }

            messages.push(openai_msg);
        }

        messages
    }

    fn convert_tools(&self, tools: &[ToolDefinition]) -> Vec<OpenAITool> {
        tools
            .iter()
            .map(|t| OpenAITool {
                tool_type: "function".to_string(),
                function: OpenAIFunction {
                    name: t.name.clone(),
                    description: t.description.clone(),
                    parameters: t.parameters.clone(),
                },
            })
            .collect()
    }

    fn parse_response(&self, response: OpenAIResponse) -> Result<CompletionResponse> {
        let choice = response
            .choices
            .into_iter()
            .next()
            .ok_or_else(|| FreeCodeError::AiProvider {
                provider: self.name().to_string(),
                message: "No choices in response".to_string(),
            })?;

        let message = choice.message.ok_or_else(|| FreeCodeError::AiProvider {
            provider: self.name().to_string(),
            message: "No message in choice".to_string(),
        })?;

        let content = message.content.unwrap_or_default();

        let tool_calls = message
            .tool_calls
            .map(|calls| {
                calls
                    .into_iter()
                    .map(|tc| {
                        let args = serde_json::from_str(&tc.function.arguments).unwrap_or_default();
                        ToolCall {
                            id: tc.id,
                            name: tc.function.name,
                            arguments: args,
                        }
                    })
                    .collect()
            })
            .unwrap_or_default();

        let finish_reason = choice.finish_reason.and_then(|r| match r.as_str() {
            "stop" => Some(FinishReason::Stop),
            "length" => Some(FinishReason::Length),
            "tool_calls" => Some(FinishReason::ToolCalls),
            "content_filter" => Some(FinishReason::ContentFilter),
            _ => None,
        });

        let usage = response.usage.map(|u| TokenUsage {
            prompt_tokens: u.prompt_tokens,
            completion_tokens: u.completion_tokens,
            total_tokens: u.total_tokens,
        });

        Ok(CompletionResponse {
            content,
            tool_calls,
            usage,
            finish_reason,
            model: response.model,
        })
    }
}

#[async_trait::async_trait]
impl AiClient for OpenAiCompatibleProvider {
    fn name(&self) -> &str {
        self.provider_type.as_str()
    }

    fn model(&self) -> &str {
        &self.model
    }

    fn set_model(&mut self, model: String) {
        self.model = model;
    }

    fn is_configured(&self) -> bool {
        // Local providers don't need API keys
        if self.provider_type.is_local() {
            return true;
        }
        self.config.api_key.is_some()
    }

    async fn complete(&self, options: CompletionOptions) -> Result<CompletionResponse> {
        let url = format!("{}/v1/chat/completions", self.base_url());
        let headers = self.build_headers()?;

        let request = OpenAIRequest {
            model: options.model.clone(),
            messages: self.build_messages(&options),
            tools: options.tools.as_ref().map(|t| self.convert_tools(t)),
            temperature: options.temperature,
            max_tokens: options.max_tokens,
            stream: false,
            response_format: match options.response_format {
                Some(ResponseFormat::Json) => Some(json!({"type": "json_object"})),
                Some(ResponseFormat::JsonSchema { schema }) => {
                    Some(json!({"type": "json_schema", "json_schema": schema}))
                }
                _ => None,
            },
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

        let openai_response: OpenAIResponse = response.json().await.map_err(|e| {
            FreeCodeError::AiProvider {
                provider: self.name().to_string(),
                message: format!("Failed to parse response: {}", e),
            }
        })?;

        self.parse_response(openai_response)
    }

    async fn stream(
        &self,
        options: CompletionOptions,
    ) -> Result<futures::stream::BoxStream<'static, Result<StreamChunk>>> {
        let url = format!("{}/v1/chat/completions", self.base_url());
        let headers = self.build_headers()?;

        let request = OpenAIRequest {
            model: options.model.clone(),
            messages: self.build_messages(&options),
            tools: options.tools.as_ref().map(|t| self.convert_tools(t)),
            temperature: options.temperature,
            max_tokens: options.max_tokens,
            stream: true,
            response_format: None,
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
                        let chunks: Vec<Result<StreamChunk>> = text
                            .lines()
                            .filter(|line| !line.trim().is_empty())
                            .filter_map(|line| {
                                if line.starts_with("data: ") {
                                    let data = &line[6..];
                                    if data == "[DONE]" {
                                        return None;
                                    }
                                    match serde_json::from_str::<OpenAIResponse>(data) {
                                        Ok(resp) => {
                                            if let Some(choice) = resp.choices.first() {
                                                if let Some(delta) = &choice.delta {
                                                    let chunk = StreamChunk {
                                                        delta: delta.content.clone().unwrap_or_default(),
                                                        tool_calls: delta
                                                            .tool_calls
                                                            .as_ref()
                                                            .map(|tcs| {
                                                                tcs.iter()
                                                                    .map(|tc| {
                                                                        let args = serde_json::from_str(&tc.function.arguments)
                                                                            .unwrap_or_default();
                                                                        ToolCall {
                                                                            id: tc.id.clone(),
                                                                            name: tc.function.name.clone(),
                                                                            arguments: args,
                                                                        }
                                                                    })
                                                                    .collect()
                                                            })
                                                            .unwrap_or_default(),
                                                        finish_reason: choice.finish_reason.as_ref().and_then(|r| match r.as_str() {
                                                            "stop" => Some(FinishReason::Stop),
                                                            "length" => Some(FinishReason::Length),
                                                            "tool_calls" => Some(FinishReason::ToolCalls),
                                                            "content_filter" => Some(FinishReason::ContentFilter),
                                                            _ => None,
                                                        }),
                                                        usage: resp.usage.as_ref().map(|u| TokenUsage {
                                                            prompt_tokens: u.prompt_tokens,
                                                            completion_tokens: u.completion_tokens,
                                                            total_tokens: u.total_tokens,
                                                        }),
                                                    };
                                                    Some(Ok(chunk))
                                                } else {
                                                    None
                                                }
                                            } else {
                                                None
                                            }
                                        }
                                        Err(_) => None,
                                    }
                                } else {
                                    None
                                }
                            })
                            .collect();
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
            .await
            .map_err(|e| FreeCodeError::ApiRequest {
                status: 0,
                message: format!("Failed to list models: {}", e),
            })?;

        if !response.status().is_success() {
            // If the endpoint doesn't exist, return default models
            return Ok(self.default_models());
        }

        let model_list: OpenAIModelList = response.json().await.map_err(|e| {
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
                name: m.id.clone(),
                provider: self.name().to_string(),
                context_window: 128000,
                max_output_tokens: 4096,
                capabilities: ModelCapabilities {
                    streaming: true,
                    tool_calling: true,
                    vision: false,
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
            vision: false,
            reasoning: false,
            json_mode: true,
            embeddings: true,
            function_calling: true,
            system_prompt: true,
        }
    }
}

impl OpenAiCompatibleProvider {
    fn default_models(&self) -> Vec<ModelInfo> {
        match self.provider_type {
            ProviderType::OpenAI => vec![
                ModelInfo {
                    id: "gpt-4.1".to_string(),
                    name: "GPT-4.1".to_string(),
                    provider: "openai".to_string(),
                    context_window: 1_047_576,
                    max_output_tokens: 32_768,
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
                        input_per_1m: 2.0,
                        output_per_1m: 8.0,
                    }),
                    description: Some("OpenAI's GPT-4.1 model".to_string()),
                },
                ModelInfo {
                    id: "gpt-4.1-mini".to_string(),
                    name: "GPT-4.1 Mini".to_string(),
                    provider: "openai".to_string(),
                    context_window: 1_047_576,
                    max_output_tokens: 32_768,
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
                        input_per_1m: 0.40,
                        output_per_1m: 1.60,
                    }),
                    description: Some("OpenAI's GPT-4.1 Mini model".to_string()),
                },
                ModelInfo {
                    id: "o3".to_string(),
                    name: "o3".to_string(),
                    provider: "openai".to_string(),
                    context_window: 200_000,
                    max_output_tokens: 100_000,
                    capabilities: ModelCapabilities {
                        streaming: false,
                        tool_calling: true,
                        vision: true,
                        reasoning: true,
                        json_mode: true,
                        embeddings: false,
                        function_calling: true,
                        system_prompt: true,
                    },
                    pricing: Some(Pricing {
                        input_per_1m: 10.0,
                        output_per_1m: 40.0,
                    }),
                    description: Some("OpenAI's o3 reasoning model".to_string()),
                },
            ],
            _ => vec![ModelInfo {
                id: self.model.clone(),
                name: self.model.clone(),
                provider: self.name().to_string(),
                context_window: 128000,
                max_output_tokens: 4096,
                capabilities: ModelCapabilities {
                    streaming: true,
                    tool_calling: true,
                    vision: false,
                    reasoning: false,
                    json_mode: true,
                    embeddings: false,
                    function_calling: true,
                    system_prompt: true,
                },
                pricing: None,
                description: None,
            }],
        }
    }
}
