use crate::error::{FreeCodeError, Result};
use crate::types::{ProviderConfig, SessionConfig};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Global FreeCode configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FreeCodeConfig {
    /// Default AI provider
    #[serde(default = "default_provider")]
    pub default_provider: String,

    /// Provider configurations
    #[serde(default)]
    pub providers: HashMap<String, ProviderConfig>,

    /// Session settings
    #[serde(default)]
    pub session: SessionConfig,

    /// UI preferences
    #[serde(default)]
    pub ui: UiConfig,

    /// Security settings
    #[serde(default)]
    pub security: SecurityConfig,

    /// Tool permissions
    #[serde(default)]
    pub tool_permissions: HashMap<String, String>,

    /// Editor configuration
    #[serde(default)]
    pub editor: EditorConfig,

    /// Plugin settings
    #[serde(default)]
    pub plugins: PluginConfig,

    /// Logging configuration
    #[serde(default)]
    pub logging: LoggingConfig,

    /// Telemetry settings
    #[serde(default)]
    pub telemetry: TelemetryConfig,

    /// Feature flags
    #[serde(default)]
    pub features: FeatureFlags,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
    #[serde(default = "default_true")]
    pub syntax_highlighting: bool,
    #[serde(default = "default_true")]
    pub streaming: bool,
    #[serde(default = "default_true")]
    pub animations: bool,
    #[serde(default)]
    pub theme: String,
    #[serde(default = "default_max_width")]
    pub max_width: usize,
    #[serde(default = "default_true")]
    pub wrap_text: bool,
    #[serde(default = "default_true")]
    pub show_line_numbers: bool,
    #[serde(default = "default_true")]
    pub confirm_destructive: bool,
    #[serde(default)]
    pub custom_keybindings: HashMap<String, String>,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            syntax_highlighting: true,
            streaming: true,
            animations: true,
            theme: String::new(),
            max_width: 120,
            wrap_text: true,
            show_line_numbers: true,
            confirm_destructive: true,
            custom_keybindings: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    #[serde(default = "default_true")]
    pub mask_secrets: bool,
    #[serde(default = "default_true")]
    pub confirm_shell_commands: bool,
    #[serde(default = "default_true")]
    pub confirm_file_writes: bool,
    #[serde(default = "default_true")]
    pub audit_logging: bool,
    #[serde(default)]
    pub allowed_shell_commands: Vec<String>,
    #[serde(default)]
    pub blocked_shell_commands: Vec<String>,
    #[serde(default)]
    pub allowed_directories: Vec<PathBuf>,
    #[serde(default)]
    pub blocked_directories: Vec<PathBuf>,
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            mask_secrets: true,
            confirm_shell_commands: true,
            confirm_file_writes: true,
            audit_logging: true,
            allowed_shell_commands: vec![],
            blocked_shell_commands: vec![],
            allowed_directories: vec![],
            blocked_directories: vec![],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditorConfig {
    #[serde(default = "default_editor")]
    pub command: String,
    #[serde(default)]
    pub args: Vec<String>,
}

impl Default for EditorConfig {
    fn default() -> Self {
        Self {
            command: default_editor(),
            args: vec![],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub directories: Vec<PathBuf>,
    #[serde(default)]
    pub allow_unofficial: bool,
}

impl Default for PluginConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            directories: vec![],
            allow_unofficial: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    #[serde(default = "default_log_level")]
    pub level: String,
    #[serde(default)]
    pub file: Option<PathBuf>,
    #[serde(default = "default_true")]
    pub stdout: bool,
    #[serde(default)]
    pub format: LogFormat,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub enum LogFormat {
    #[default]
    Pretty,
    Json,
    Compact,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: default_log_level(),
            file: None,
            stdout: true,
            format: LogFormat::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub anonymize: bool,
}

impl Default for TelemetryConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            anonymize: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FeatureFlags {
    #[serde(default = "default_true")]
    pub agent_mode: bool,
    #[serde(default = "default_true")]
    pub mcp_support: bool,
    #[serde(default)]
    pub experimental_tools: bool,
    #[serde(default)]
    pub debug_mode: bool,
}

impl Default for FeatureFlags {
    fn default() -> Self {
        Self {
            agent_mode: true,
            mcp_support: true,
            experimental_tools: false,
            debug_mode: false,
        }
    }
}

impl Default for FreeCodeConfig {
    fn default() -> Self {
        Self {
            default_provider: default_provider(),
            providers: default_providers(),
            session: SessionConfig::default(),
            ui: UiConfig::default(),
            security: SecurityConfig::default(),
            tool_permissions: HashMap::new(),
            editor: EditorConfig::default(),
            plugins: PluginConfig::default(),
            logging: LoggingConfig::default(),
            telemetry: TelemetryConfig::default(),
            features: FeatureFlags::default(),
        }
    }
}

fn default_provider() -> String {
    "anthropic".to_string()
}

fn default_log_level() -> String {
    "info".to_string()
}

fn default_editor() -> String {
    std::env::var("EDITOR").unwrap_or_else(|_| "vim".to_string())
}

fn default_true() -> bool {
    true
}

fn default_max_width() -> usize {
    120
}

fn default_providers() -> HashMap<String, ProviderConfig> {
    let mut providers = HashMap::new();

    providers.insert(
        "anthropic".to_string(),
        ProviderConfig {
            name: "anthropic".to_string(),
            api_key: None,
            base_url: Some("https://api.anthropic.com".to_string()),
            default_model: Some("claude-sonnet-4-20250514".to_string()),
            timeout_seconds: 120,
            extra_headers: HashMap::new(),
            extra_params: HashMap::new(),
        },
    );

    providers.insert(
        "openai".to_string(),
        ProviderConfig {
            name: "openai".to_string(),
            api_key: None,
            base_url: Some("https://api.openai.com".to_string()),
            default_model: Some("gpt-4.1".to_string()),
            timeout_seconds: 120,
            extra_headers: HashMap::new(),
            extra_params: HashMap::new(),
        },
    );

    providers.insert(
        "gemini".to_string(),
        ProviderConfig {
            name: "gemini".to_string(),
            api_key: None,
            base_url: Some("https://generativelanguage.googleapis.com".to_string()),
            default_model: Some("gemini-2.5-flash".to_string()),
            timeout_seconds: 120,
            extra_headers: HashMap::new(),
            extra_params: HashMap::new(),
        },
    );

    providers.insert(
        "ollama".to_string(),
        ProviderConfig {
            name: "ollama".to_string(),
            api_key: None,
            base_url: Some("http://localhost:11434".to_string()),
            default_model: Some("qwen3:latest".to_string()),
            timeout_seconds: 300,
            extra_headers: HashMap::new(),
            extra_params: HashMap::new(),
        },
    );

    providers.insert(
        "openrouter".to_string(),
        ProviderConfig {
            name: "openrouter".to_string(),
            api_key: None,
            base_url: Some("https://openrouter.ai/api".to_string()),
            default_model: Some("anthropic/claude-sonnet-4".to_string()),
            timeout_seconds: 120,
            extra_headers: HashMap::new(),
            extra_params: HashMap::new(),
        },
    );

    providers
}

impl FreeCodeConfig {
    /// Load configuration from all sources (files, env, defaults)
    pub fn load() -> Result<Self> {
        let mut config = Self::default();

        // Load global config
        if let Some(global_path) = Self::global_config_path() {
            if global_path.exists() {
                config = config.merge_file(&global_path)?;
            }
        }

        // Load workspace config
        if let Some(workspace_path) = Self::workspace_config_path() {
            if workspace_path.exists() {
                config = config.merge_file(&workspace_path)?;
            }
        }

        // Load user config
        if let Some(user_path) = Self::user_config_path() {
            if user_path.exists() {
                config = config.merge_file(&user_path)?;
            }
        }

        // Apply environment variable overrides
        config = config.apply_env_overrides()?;

        Ok(config)
    }

    /// Load from a specific file path
    pub fn from_file(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| FreeCodeError::Config(format!("Failed to read config file: {}", e)))?;
        let config: FreeCodeConfig = toml::from_str(&content)
            .map_err(|e| FreeCodeError::Config(format!("Failed to parse config: {}", e)))?;
        Ok(config)
    }

    /// Save configuration to file
    pub fn save_to_file(&self, path: &Path) -> Result<()> {
        let content = toml::to_string_pretty(self)
            .map_err(|e| FreeCodeError::Config(format!("Failed to serialize config: {}", e)))?;
        std::fs::write(path, content)
            .map_err(|e| FreeCodeError::Config(format!("Failed to write config: {}", e)))?;
        Ok(())
    }

    /// Get the global configuration directory
    pub fn config_dir() -> Option<PathBuf> {
        dirs::config_dir().map(|d| d.join("freecode"))
    }

    /// Get the global config file path
    pub fn global_config_path() -> Option<PathBuf> {
        Self::config_dir().map(|d| d.join("config.toml"))
    }

    /// Get the workspace config file path
    pub fn workspace_config_path() -> Option<PathBuf> {
        std::env::current_dir().ok().map(|d| d.join(".freecode").join("config.toml"))
    }

    /// Get the user config file path
    pub fn user_config_path() -> Option<PathBuf> {
        dirs::home_dir().map(|d| d.join(".freecoderc"))
    }

    /// Get data directory for sessions, cache, etc.
    pub fn data_dir() -> Option<PathBuf> {
        dirs::data_dir().map(|d| d.join("freecode"))
    }

    /// Get cache directory
    pub fn cache_dir() -> Option<PathBuf> {
        dirs::cache_dir().map(|d| d.join("freecode"))
    }

    /// Ensure config and data directories exist
    pub fn ensure_directories() -> Result<()> {
        if let Some(dir) = Self::config_dir() {
            std::fs::create_dir_all(&dir)?;
        }
        if let Some(dir) = Self::data_dir() {
            std::fs::create_dir_all(&dir)?;
        }
        if let Some(dir) = Self::cache_dir() {
            std::fs::create_dir_all(&dir)?;
        }
        Ok(())
    }

    fn merge_file(mut self, path: &Path) -> Result<Self> {
        let file_config = Self::from_file(path)?;
        self.merge(file_config);
        Ok(self)
    }

    fn merge(&mut self, other: FreeCodeConfig) {
        if !other.default_provider.is_empty() {
            self.default_provider = other.default_provider;
        }
        for (name, provider) in other.providers {
            self.providers.insert(name, provider);
        }
        if !other.tool_permissions.is_empty() {
            self.tool_permissions.extend(other.tool_permissions);
        }
    }

    fn apply_env_overrides(mut self) -> Result<Self> {
        if let Ok(provider) = std::env::var("FREECODE_PROVIDER") {
            self.default_provider = provider;
        }
        if let Ok(model) = std::env::var("FREECODE_MODEL") {
            if let Some(provider) = self.providers.get_mut(&self.default_provider) {
                provider.default_model = Some(model);
            }
        }
        if let Ok(api_key) = std::env::var("FREECODE_API_KEY") {
            if let Some(provider) = self.providers.get_mut(&self.default_provider) {
                provider.api_key = Some(api_key);
            }
        }
        if let Ok(url) = std::env::var("FREECODE_BASE_URL") {
            if let Some(provider) = self.providers.get_mut(&self.default_provider) {
                provider.base_url = Some(url);
            }
        }
        if let Ok(level) = std::env::var("FREECODE_LOG_LEVEL") {
            self.logging.level = level;
        }
        Ok(self)
    }

    /// Get provider configuration by name
    pub fn get_provider(&self, name: &str) -> Result<ProviderConfig> {
        self.providers
            .get(name)
            .cloned()
            .ok_or_else(|| FreeCodeError::Config(format!("Provider '{}' not configured", name)))
    }

    /// Get the default provider configuration
    pub fn default_provider_config(&self) -> Result<ProviderConfig> {
        self.get_provider(&self.default_provider)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_config() {
        let config = FreeCodeConfig::default();
        assert_eq!(config.default_provider, "anthropic");
        assert!(!config.providers.is_empty());
    }

    #[test]
    fn test_config_serialization() {
        let config = FreeCodeConfig::default();
        let serialized = toml::to_string(&config).unwrap();
        let deserialized: FreeCodeConfig = toml::from_str(&serialized).unwrap();
        assert_eq!(config.default_provider, deserialized.default_provider);
    }
}
