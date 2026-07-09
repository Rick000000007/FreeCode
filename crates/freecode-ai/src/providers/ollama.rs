use freecode_core::config::ProviderConfig;
use freecode_core::types::*;
use freecode_core::{FreeCodeError, Result};

use crate::client::{AiClient, CompletionOptions, CompletionResponse};

use futures::stream::StreamExt;
use reqwest::header::{HeaderMap, HeaderValue, CONTENT_TYPE};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Ollama local AI provider
pub struct OllamaProvider {
    config: ProviderConfig,
    client: reqwest::Client,
    model: String,
}

#[derive(Debug, Serialize)]
struct OllamaRequest {
    model: String,
    messages: Vec<OllamaMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    tools: Option<Vec<OllamaTool>>,
    stream: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    options: Option<OllamaOptions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    system: Option<String>,
    #[serde(flatten)]
    extra: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Serialize)]
struct OllamaOptions {
    #[serde(skip_serializing_if = "Option::is_none")]
    temperature: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    num_predict: Option<usize>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct OllamaMessage {
    role: String,
    content: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    tool_calls: Option<Vec<OllamaToolCall>>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct OllamaTool {
    #[serde(rename = "type")]
    tool_type: String,
    function: OllamaFunction,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct OllamaFunction {
    name: String,
    description: String,
    parameters: serde_json::Value,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct OllamaToolCall {
    function: OllamaFunctionCall,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
struct OllamaFunctionCall {
    name: String,
    arguments: serde_json::Value,
}

#[derive(Debug, Deserialize)]
struct OllamaResponse {
    message: OllamaResponseMessage,
    #[serde(default)]
    prompt_eval_count: usize,
    #[serde(default)]
    eval_count: usize,
    #[serde(default)]
    done: bool,
    #[serde(default)]
    model: String,
}

#[derive(Debug, Deserialize)]
struct OllamaResponseMessage {
    role: String,
    content: String,
    #[serde(default)]
    tool_calls: Option<Vec<OllamaToolCall>>,
}

#[derive(Debug, Deserialize)]
struct OllamaStreamResponse {
    message: Option<OllamaResponseMessage>,
    #[serde(default)]
    done: bool,
    #[serde(default)]
    response: Option<String>,
    #[serde(default)]
    eval_count: usize,
    #[serde(default)]
    prompt_eval_count: usize,
    #[serde(default)]
    model: String,
}

#[derive(Debug, Deserialize)]
struct OllamaTag {
    name: String,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    size: Option<u64>,
    #[serde(default)]
    details: Option<OllamaTagDetails>,
}

#[derive(Debug, Deserialize)]
struct OllamaTagDetails {
    #[serde(default)]
    parameter_size: Option<String>,
    #[serde(default)]
    quantization_level: Option<String>,
    #[serde(default)]
    format: Option<String>,
    #[serde(default)]
    family: Option<String>,
}

#[derive(Debug, Deserialize)]
struct OllamaTagsResponse {
    models: Vec<OllamaTag>,
}

impl OllamaProvider {
    pub fn new(config: ProviderConfig) -> Result<Self> {
        let model = config
            .default_model
            .clone()
            .unwrap_or_else(|| "qwen3:latest".to_string());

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

        if let Some(api_key) = &self.config.api_key {
            headers.insert("Authorization", HeaderValue::from_str(&format!("Bearer {}", api_key))
                .map_err(|e| FreeCodeError::Internal(format!("Invalid header: {}", e)))?);
        }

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
            .unwrap_or_else(|| "http://localhost:11434".to_string())
    }

    fn convert_messages(&self, options: &CompletionOptions) -> (Vec<OllamaMessage>, Option<String>) {
        let mut messages = Vec::new();
        let mut system = options.system_prompt.clone();

        for msg in &options.messages {
            match msg.role {
                MessageRole::System => {
                    if system.is_none() {
                        system = Some(msg.content.as_text());
                    }
                }
                MessageRole::User => {
                    messages.push(OllamaMessage {
                        role: "user".to_string(),
                        content: msg.content.as_text(),
                        tool_calls: None,
                    });
                }
                MessageRole::Assistant => {
                    let mut tool_calls = None;
                    let content = if let MessageContent::Parts(parts) = &msg.content {
                        let mut text_parts = Vec::new();
                        let mut calls = Vec::new();

                        for part in parts {
                            match part {
                                ContentPart::Text { text } => text_parts.push(text.clone()),
                                ContentPart::ToolUse { id: _, name, input } => {
                                    calls.push(OllamaToolCall {
                                        function: OllamaFunctionCall {
                                            name: name.clone(),
                                            arguments: input.clone(),
                                        },
                                    });
                                }
                                ContentPart::ToolResult { .. } => {}
                                _ => {}
                            }
                        }

                        if !calls.is_empty() {
                            tool_calls = Some(calls);
                        }
                        text_parts.join("")
                    } else {
                        msg.content.as_text()
                    };

                    messages.push(OllamaMessage {
                        role: "assistant".to_string(),
                        content,
                        tool_calls,
                    });
                }
                MessageRole::Tool => {
                    messages.push(OllamaMessage {
                        role: "tool".to_string(),
                        content: msg.content.as_text(),
                        tool_calls: None,
                    });
                }
            }
        }

        (messages, system)
    }

    fn convert_tools(&self, tools: &[ToolDefinition]) -> Vec<OllamaTool> {
        tools
            .iter()
            .map(|t| OllamaTool {
                tool_type: "function".to_string(),
                function: OllamaFunction {
                    name: t.name.clone(),
                    description: t.description.clone(),
                    parameters: t.parameters.clone(),
                },
            })
            .collect()
    }
}

#[async_trait::async_trait]
impl AiClient for OllamaProvider {
    fn name(&self) -> &str {
        "ollama"
    }

    fn model(&self) -> &str {
        &self.model
    }

    fn set_model(&mut self, model: String) {
        self.model = model;
    }

    fn is_configured(&self) -> bool {
        // Ollama runs locally, no API key needed
        true
    }

    async fn complete(&self, options: CompletionOptions) -> Result<CompletionResponse> {
        let url = format!("{}/api/chat", self.base_url());
        let headers = self.build_headers()?;
        let (messages, system) = self.convert_messages(&options);

        let request = OllamaRequest {
            model: options.model.clone(),
            messages,
            tools: options.tools.as_ref().map(|t| self.convert_tools(t)),
            stream: false,
            options: Some(OllamaOptions {
                temperature: options.temperature,
                num_predict: options.max_tokens,
            }),
            system,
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

        let ollama_response: OllamaResponse = response.json().await.map_err(|e| {
            FreeCodeError::AiProvider {
                provider: self.name().to_string(),
                message: format!("Failed to parse response: {}", e),
            }
        })?;

        let tool_calls = ollama_response
            .message
            .tool_calls
            .map(|calls| {
                calls
                    .into_iter()
                    .map(|tc| ToolCall {
                        id: format!("call_{}", freecode_core::utils::generate_short_id()),
                        name: tc.function.name,
                        arguments: tc.function.arguments,
                    })
                    .collect()
            })
            .unwrap_or_default();

        Ok(CompletionResponse {
            content: ollama_response.message.content,
            tool_calls,
            usage: Some(TokenUsage {
                prompt_tokens: ollama_response.prompt_eval_count,
                completion_tokens: ollama_response.eval_count,
                total_tokens: ollama_response.prompt_eval_count + ollama_response.eval_count,
            }),
            finish_reason: if ollama_response.done {
                Some(FinishReason::Stop)
            } else {
                None
            },
            model: ollama_response.model,
        })
    }

    async fn stream(
        &self,
        options: CompletionOptions,
    ) -> Result<futures::stream::BoxStream<'static, Result<StreamChunk>>> {
        let url = format!("{}/api/chat", self.base_url());
        let headers = self.build_headers()?;
        let (messages, system) = self.convert_messages(&options);

        let request = OllamaRequest {
            model: options.model.clone(),
            messages,
            tools: options.tools.as_ref().map(|t| self.convert_tools(t)),
            stream: true,
            options: Some(OllamaOptions {
                temperature: options.temperature,
                num_predict: options.max_tokens,
            }),
            system,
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
                            .filter(|l| !l.trim().is_empty())
                            .filter_map(|line| {
                                serde_json::from_str::<OllamaStreamResponse>(line).ok()
                            })
                            .map(|resp| {
                                let content = resp
                                    .message
                                    .as_ref()
                                    .map(|m| m.content.clone())
                                    .or_else(|| resp.response)
                                    .unwrap_or_default();

                                Ok(StreamChunk {
                                    delta: content,
                                    tool_calls: vec![],
                                    finish_reason: if resp.done {
                                        Some(FinishReason::Stop)
                                    } else {
                                        None
                                    },
                                    usage: Some(TokenUsage {
                                        prompt_tokens: resp.prompt_eval_count,
                                        completion_tokens: resp.eval_count,
                                        total_tokens: resp.prompt_eval_count + resp.eval_count,
                                    }),
                                })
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
        let url = format!("{}/api/tags", self.base_url());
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
            return Ok(self.fallback_models());
        }

        let tags: OllamaTagsResponse = response.json().await.map_err(|e| {
            FreeCodeError::AiProvider {
                provider: self.name().to_string(),
                message: format!("Failed to parse model list: {}", e),
            }
        })?;

        Ok(tags
            .models
            .into_iter()
            .map(|t| {
                let family = t
                    .details
                    .as_ref()
                    .and_then(|d| d.family.clone())
                    .unwrap_or_default();
                let params = t
                    .details
                    .as_ref()
                    .and_then(|d| d.parameter_size.clone())
                    .unwrap_or_default();

                ModelInfo {
                    id: t.name.clone(),
                    name: format!("{} ({})", t.name, params).trim().to_string(),
                    provider: "ollama".to_string(),
                    context_window: if family.contains("qwen3") {
                        128_000
                    } else {
                        32_768
                    },
                    max_output_tokens: 4096,
                    capabilities: ModelCapabilities {
                        streaming: true,
                        tool_calling: family.contains("qwen")
                            || family.contains("llama3")
                            || family.contains("mistral"),
                        vision: family.contains("llava") || family.contains("bakllava"),
                        reasoning: false,
                        json_mode: true,
                        embeddings: false,
                        function_calling: true,
                        system_prompt: true,
                    },
                    pricing: Some(Pricing {
                        input_per_1m: 0.0,
                        output_per_1m: 0.0,
                    }),
                    description: Some(format!("Ollama local model - {} {}", family, params)),
                }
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
        let url = format!("{}/api/tags", self.base_url());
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
            embeddings: false,
            function_calling: true,
            system_prompt: true,
        }
    }
}

impl OllamaProvider {
    fn fallback_models(&self) -> Vec<ModelInfo> {
        vec![
            ModelInfo {
                id: "qwen3:latest".to_string(),
                name: "Qwen 3 (latest)".to_string(),
                provider: "ollama".to_string(),
                context_window: 128_000,
                max_output_tokens: 4096,
                capabilities: ModelCapabilities {
                    streaming: true,
                    tool_calling: true,
                    vision: false,
                    reasoning: true,
                    json_mode: true,
                    embeddings: false,
                    function_calling: true,
                    system_prompt: true,
                },
                pricing: Some(Pricing {
                    input_per_1m: 0.0,
                    output_per_1m: 0.0,
                }),
                description: Some("Alibaba Qwen 3 - excellent for coding".to_string()),
            },
            ModelInfo {
                id: "llama3.3:latest".to_string(),
                name: "Llama 3.3 (latest)".to_string(),
                provider: "ollama".to_string(),
                context_window: 128_000,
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
                pricing: Some(Pricing {
                    input_per_1m: 0.0,
                    output_per_1m: 0.0,
                }),
                description: Some("Meta Llama 3.3".to_string()),
            },
            ModelInfo {
                id: "deepseek-v3:latest".to_string(),
                name: "DeepSeek V3 (latest)".to_string(),
                provider: "ollama".to_string(),
                context_window: 64_000,
                max_output_tokens: 4096,
                capabilities: ModelCapabilities {
                    streaming: true,
                    tool_calling: true,
                    vision: false,
                    reasoning: true,
                    json_mode: true,
                    embeddings: false,
                    function_calling: true,
                    system_prompt: true,
                },
                pricing: Some(Pricing {
                    input_per_1m: 0.0,
                    output_per_1m: 0.0,
                }),
                description: Some("DeepSeek V3 - strong coding model".to_string()),
            },
            ModelInfo {
                id: "codestral:latest".to_string(),
                name: "Codestral (latest)".to_string(),
                provider: "ollama".to_string(),
                context_window: 32_000,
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
                pricing: Some(Pricing {
                    input_per_1m: 0.0,
                    output_per_1m: 0.0,
                }),
                description: Some("Mistral Codestral - specialized for code".to_string()),
            },
        ]
    }
}
