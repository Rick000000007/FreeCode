use freecode_core::types::ToolDefinition;
use serde::{Deserialize, Serialize};

/// Plugin trait that all plugins must implement
pub trait Plugin: Send + Sync {
    /// Get plugin manifest
    fn manifest(&self) -> &PluginManifest;

    /// Initialize the plugin
    fn initialize(&mut self, ctx: PluginContext) -> Result<(), String>;

    /// Shutdown the plugin
    fn shutdown(&mut self) -> Result<(), String>;

    /// Get custom tools provided by this plugin
    fn tools(&self) -> Vec<ToolDefinition> {
        vec![]
    }

    /// Handle a custom command
    fn handle_command(&self, command: &str, args: &[String]) -> Result<String, String> {
        Err(format!("Command '{}' not supported", command))
    }
}

/// Plugin manifest with metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginManifest {
    pub name: String,
    pub version: String,
    pub description: String,
    pub author: String,
    pub capabilities: Vec<PluginCapability>,
    pub hooks: Vec<String>,
    pub permissions: Vec<String>,
    #[serde(default)]
    pub config_schema: Option<serde_json::Value>,
    #[serde(default)]
    pub homepage: Option<String>,
    #[serde(default)]
    pub repository: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum PluginCapability {
    #[serde(rename = "tool_provider")]
    ToolProvider,
    #[serde(rename = "command_provider")]
    CommandProvider,
    #[serde(rename = "context_provider")]
    ContextProvider,
    #[serde(rename = "renderer")]
    Renderer,
    #[serde(rename = "theme")]
    Theme,
    #[serde(rename = "provider")]
    Provider,
    #[serde(rename = "hook")]
    Hook,
}

/// Context provided to plugins during initialization
#[derive(Debug, Clone)]
pub struct PluginContext {
    pub workspace_root: std::path::PathBuf,
    pub config: serde_json::Value,
    pub api_version: String,
}

impl PluginContext {
    pub fn new(workspace_root: impl Into<std::path::PathBuf>) -> Self {
        Self {
            workspace_root: workspace_root.into(),
            config: serde_json::Value::Object(serde_json::Map::new()),
            api_version: "1.0".to_string(),
        }
    }

    pub fn with_config(mut self, config: serde_json::Value) -> Self {
        self.config = config;
        self
    }
}
