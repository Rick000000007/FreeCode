use std::fmt;
use std::path::PathBuf;

/// Result type alias used throughout FreeCode
pub type Result<T> = std::result::Result<T, FreeCodeError>;

/// Comprehensive error type for FreeCode operations
#[derive(Debug, thiserror::Error)]
pub enum FreeCodeError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Configuration error: {0}")]
    Config(String),

    #[error("AI provider error: {provider} - {message}")]
    AiProvider { provider: String, message: String },

    #[error("API request failed: {status} - {message}")]
    ApiRequest { status: u16, message: String },

    #[error("Authentication failed: {0}")]
    Authentication(String),

    #[error("Invalid model: {0}")]
    InvalidModel(String),

    #[error("Tool execution failed: {tool} - {message}")]
    ToolExecution { tool: String, message: String },

    #[error("Tool not found: {0}")]
    ToolNotFound(String),

    #[error("Permission denied: {operation}")]
    PermissionDenied { operation: String },

    #[error("File not found: {path}")]
    FileNotFound { path: PathBuf },

    #[error("Invalid path: {path} - {reason}")]
    InvalidPath { path: PathBuf, reason: String },

    #[error("Git error: {0}")]
    Git(String),

    #[error("Repository analysis error: {0}")]
    RepoAnalysis(String),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Configuration parse error: {0}")]
    ConfigParse(#[from] toml::de::Error),

    #[error("Plugin error: {name} - {message}")]
    Plugin { name: String, message: String },

    #[error("MCP error: {0}")]
    Mcp(String),

    #[error("Session error: {0}")]
    Session(String),

    #[error("Memory error: {0}")]
    Memory(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Security error: {0}")]
    Security(String),

    #[error("User interrupted")]
    Interrupted,

    #[error("Timeout after {duration_ms}ms: {operation}")]
    Timeout { duration_ms: u64, operation: String },

    #[error("Rate limited. Retry after {retry_after}s")]
    RateLimited { retry_after: u64 },

    #[error("Context limit exceeded: {used} / {max} tokens")]
    ContextLimitExceeded { used: usize, max: usize },

    #[error("Unsupported operation: {0}")]
    Unsupported(String),

    #[error("Internal error: {0}")]
    Internal(String),

    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

impl FreeCodeError {
    /// Check if the error is retryable
    pub fn is_retryable(&self) -> bool {
        matches!(
            self,
            FreeCodeError::ApiRequest { .. }
                | FreeCodeError::RateLimited { .. }
                | FreeCodeError::Timeout { .. }
                | FreeCodeError::AiProvider { .. }
        )
    }

    /// Check if the error is a user interruption
    pub fn is_interrupted(&self) -> bool {
        matches!(self, FreeCodeError::Interrupted)
    }

    /// Check if the error is a permission issue
    pub fn is_permission_denied(&self) -> bool {
        matches!(self, FreeCodeError::PermissionDenied { .. })
    }

    /// Get a user-friendly error message
    pub fn user_message(&self) -> String {
        match self {
            FreeCodeError::Io(e) => format!("File system error: {}", e),
            FreeCodeError::Config(msg) => format!("Configuration issue: {}", msg),
            FreeCodeError::AiProvider { provider, message } => {
                format!("The AI provider '{}' encountered an error: {}", provider, message)
            }
            FreeCodeError::ApiRequest { status, message } => {
                format!("API request failed (HTTP {}): {}", status, message)
            }
            FreeCodeError::Authentication(msg) => format!("Authentication failed: {}", msg),
            FreeCodeError::InvalidModel(model) => format!("The model '{}' is not available", model),
            FreeCodeError::ToolExecution { tool, message } => {
                format!("Tool '{}' failed: {}", tool, message)
            }
            FreeCodeError::ToolNotFound(name) => format!("Unknown tool: {}", name),
            FreeCodeError::PermissionDenied { operation } => {
                format!("Permission denied for: {}", operation)
            }
            FreeCodeError::FileNotFound { path } => format!("File not found: {}", path.display()),
            FreeCodeError::InvalidPath { path, reason } => {
                format!("Invalid path '{}': {}", path.display(), reason)
            }
            FreeCodeError::Git(msg) => format!("Git error: {}", msg),
            FreeCodeError::RepoAnalysis(msg) => format!("Repository analysis failed: {}", msg),
            FreeCodeError::Serialization(e) => format!("Data parsing error: {}", e),
            FreeCodeError::ConfigParse(e) => format!("Config file error: {}", e),
            FreeCodeError::Plugin { name, message } => {
                format!("Plugin '{}' error: {}", name, message)
            }
            FreeCodeError::Mcp(msg) => format!("MCP error: {}", msg),
            FreeCodeError::Session(msg) => format!("Session error: {}", msg),
            FreeCodeError::Memory(msg) => format!("Memory error: {}", msg),
            FreeCodeError::Validation(msg) => format!("Validation failed: {}", msg),
            FreeCodeError::Security(msg) => format!("Security concern: {}", msg),
            FreeCodeError::Interrupted => "Operation cancelled by user".to_string(),
            FreeCodeError::Timeout { duration_ms, operation } => {
                format!("'{}' timed out after {}ms", operation, duration_ms)
            }
            FreeCodeError::RateLimited { retry_after } => {
                format!("Rate limited. Please wait {} seconds before retrying.", retry_after)
            }
            FreeCodeError::ContextLimitExceeded { used, max } => {
                format!("Context limit exceeded ({} / {} tokens). Try clearing context.", used, max)
            }
            FreeCodeError::Unsupported(op) => format!("'{}' is not supported yet", op),
            FreeCodeError::Internal(msg) => format!("Internal error: {}", msg),
            FreeCodeError::Other(e) => format!("An unexpected error occurred: {}", e),
        }
    }
}

/// Error severity levels for logging and user presentation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorSeverity {
    Debug,
    Info,
    Warning,
    Error,
    Critical,
}

impl FreeCodeError {
    /// Get the severity level of this error
    pub fn severity(&self) -> ErrorSeverity {
        match self {
            FreeCodeError::Interrupted => ErrorSeverity::Info,
            FreeCodeError::PermissionDenied { .. } => ErrorSeverity::Warning,
            FreeCodeError::RateLimited { .. } => ErrorSeverity::Warning,
            FreeCodeError::Timeout { .. } => ErrorSeverity::Warning,
            FreeCodeError::Validation { .. } => ErrorSeverity::Warning,
            FreeCodeError::ContextLimitExceeded { .. } => ErrorSeverity::Warning,
            FreeCodeError::Security { .. } => ErrorSeverity::Critical,
            FreeCodeError::Authentication { .. } => ErrorSeverity::Error,
            FreeCodeError::Internal { .. } => ErrorSeverity::Critical,
            _ => ErrorSeverity::Error,
        }
    }
}
