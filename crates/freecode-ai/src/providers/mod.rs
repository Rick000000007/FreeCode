use freecode_core::config::ProviderConfig;
use freecode_core::Result;

use super::client::AiClient;

pub mod anthropic;
pub mod ollama;
pub mod openai_compat;

pub use anthropic::AnthropicProvider;
pub use ollama::OllamaProvider;
pub use openai_compat::OpenAiCompatibleProvider;

/// Supported provider types
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderType {
    Anthropic,
    OpenAI,
    Gemini,
    Ollama,
    OpenRouter,
    LocalAI,
    LlamaCpp,
    VLLM,
    LMStudio,
    LiteLLM,
    KoboldCpp,
    Custom,
}

impl ProviderType {
    pub fn as_str(&self) -> &'static str {
        match self {
            ProviderType::Anthropic => "anthropic",
            ProviderType::OpenAI => "openai",
            ProviderType::Gemini => "gemini",
            ProviderType::Ollama => "ollama",
            ProviderType::OpenRouter => "openrouter",
            ProviderType::LocalAI => "localai",
            ProviderType::LlamaCpp => "llamacpp",
            ProviderType::VLLM => "vllm",
            ProviderType::LMStudio => "lmstudio",
            ProviderType::LiteLLM => "litellm",
            ProviderType::KoboldCpp => "koboldcpp",
            ProviderType::Custom => "custom",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "anthropic" | "claude" => Some(ProviderType::Anthropic),
            "openai" | "gpt" => Some(ProviderType::OpenAI),
            "gemini" | "google" => Some(ProviderType::Gemini),
            "ollama" => Some(ProviderType::Ollama),
            "openrouter" => Some(ProviderType::OpenRouter),
            "localai" => Some(ProviderType::LocalAI),
            "llamacpp" | "llama.cpp" => Some(ProviderType::LlamaCpp),
            "vllm" => Some(ProviderType::VLLM),
            "lmstudio" => Some(ProviderType::LMStudio),
            "litellm" => Some(ProviderType::LiteLLM),
            "koboldcpp" | "kobold.cpp" => Some(ProviderType::KoboldCpp),
            _ => Some(ProviderType::Custom),
        }
    }

    /// Check if this provider uses the OpenAI-compatible API format
    pub fn is_openai_compatible(&self) -> bool {
        matches!(
            self,
            ProviderType::OpenAI
                | ProviderType::OpenRouter
                | ProviderType::LocalAI
                | ProviderType::LlamaCpp
                | ProviderType::VLLM
                | ProviderType::LMStudio
                | ProviderType::LiteLLM
                | ProviderType::KoboldCpp
                | ProviderType::Custom
        )
    }

    /// Check if this provider uses Anthropic's API format
    pub fn is_anthropic_format(&self) -> bool {
        matches!(self, ProviderType::Anthropic)
    }

    /// Check if this provider uses Google's API format
    pub fn is_gemini_format(&self) -> bool {
        matches!(self, ProviderType::Gemini)
    }

    /// Check if this is a local/offline provider
    pub fn is_local(&self) -> bool {
        matches!(
            self,
            ProviderType::Ollama
                | ProviderType::LocalAI
                | ProviderType::LlamaCpp
                | ProviderType::LMStudio
                | ProviderType::KoboldCpp
        )
    }
}

impl std::fmt::Display for ProviderType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

/// Factory for creating provider instances
pub struct ProviderFactory;

impl ProviderFactory {
    /// Create a provider from configuration
    pub fn create(
        provider_type: ProviderType,
        config: ProviderConfig,
    ) -> Result<Box<dyn AiClient>> {
        match provider_type {
            ProviderType::Anthropic => Ok(Box::new(AnthropicProvider::new(config)?)),
            ProviderType::OpenAI
            | ProviderType::OpenRouter
            | ProviderType::LocalAI
            | ProviderType::LlamaCpp
            | ProviderType::VLLM
            | ProviderType::LMStudio
            | ProviderType::LiteLLM
            | ProviderType::KoboldCpp
            | ProviderType::Custom => {
                Ok(Box::new(OpenAiCompatibleProvider::new(config, provider_type)?))
            }
            ProviderType::Ollama => Ok(Box::new(OllamaProvider::new(config)?)),
            ProviderType::Gemini => {
                // Gemini uses OpenAI-compatible mode via their API
                Ok(Box::new(OpenAiCompatibleProvider::new(
                    config,
                    provider_type,
                )?))
            }
        }
    }

    /// Create a provider by name string
    pub fn create_by_name(name: &str, config: ProviderConfig) -> Result<Box<dyn AiClient>> {
        let provider_type = ProviderType::from_str(name)
            .ok_or_else(|| freecode_core::FreeCodeError::Config(format!("Unknown provider: {}", name)))?;
        Self::create(provider_type, config)
    }

    /// List all available provider types
    pub fn available_providers() -> Vec<ProviderType> {
        vec![
            ProviderType::Anthropic,
            ProviderType::OpenAI,
            ProviderType::Gemini,
            ProviderType::Ollama,
            ProviderType::OpenRouter,
            ProviderType::LocalAI,
            ProviderType::LlamaCpp,
            ProviderType::VLLM,
            ProviderType::LMStudio,
            ProviderType::LiteLLM,
            ProviderType::KoboldCpp,
        ]
    }
}
