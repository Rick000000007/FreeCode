use regex::Regex;
use std::collections::HashSet;

/// Masks secrets in text content
pub struct SecretMasker {
    patterns: Vec<Regex>,
}

impl Default for SecretMasker {
    fn default() -> Self {
        Self::new()
    }
}

impl SecretMasker {
    pub fn new() -> Self {
        let patterns = vec![
            // API keys
            Regex::new(r"(?i)(api[_-]?key[:\s=]+)[a-zA-Z0-9_\-]{16,}").unwrap(),
            // Bearer tokens
            Regex::new(r"(?i)(bearer\s+)[a-zA-Z0-9_\-\.]{20,}").unwrap(),
            // Private keys
            Regex::new(r"(?i)(-----BEGIN (RSA |EC |OPENSSH )?PRIVATE KEY-----)").unwrap(),
            // Passwords in URLs
            Regex::new(r"(?i)(://[^:]+:)[^@]+(@)").unwrap(),
            // GitHub tokens
            Regex::new(r"gh[pousr]_[A-Za-z0-9_]{36,}").unwrap(),
            // AWS keys
            Regex::new(r"AKIA[0-9A-Z]{16}").unwrap(),
            // Generic tokens
            Regex::new(r"(?i)(token[:\s=]+)[a-zA-Z0-9_\-]{20,}").unwrap(),
            // Connection strings with passwords
            Regex::new(r"(?i)(password[=:]*)[^;\s&]+").unwrap(),
        ];
        Self { patterns }
    }

    pub fn mask(&self, input: &str) -> String {
        let mut result = input.to_string();
        for pattern in &self.patterns {
            result = pattern.replace_all(&result, "${1}***${2}").to_string();
        }
        result
    }

    pub fn contains_secrets(&self, input: &str) -> bool {
        self.patterns.iter().any(|p| p.is_match(input))
    }
}

/// Permission manager for tool execution
#[derive(Debug, Clone)]
pub struct PermissionManager {
    allowed_commands: HashSet<String>,
    blocked_commands: HashSet<String>,
    allowed_directories: Vec<std::path::PathBuf>,
    blocked_directories: Vec<std::path::PathBuf>,
    confirm_destructive: bool,
}

impl PermissionManager {
    pub fn new() -> Self {
        Self {
            allowed_commands: HashSet::new(),
            blocked_commands: ["rm -rf /", "format", "mkfs", "dd"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
            allowed_directories: vec![],
            blocked_directories: vec![],
            confirm_destructive: true,
        }
    }

    pub fn is_command_allowed(&self, command: &str) -> bool {
        let cmd_lower = command.to_lowercase();
        if self.blocked_commands.iter().any(|b| cmd_lower.contains(b)) {
            return false;
        }
        if self.allowed_commands.is_empty() {
            return true;
        }
        self.allowed_commands
            .iter()
            .any(|a| cmd_lower.starts_with(a))
    }

    pub fn is_path_allowed(&self, path: &std::path::Path) -> bool {
        if !self.blocked_directories.is_empty() {
            if let Ok(canonical) = path.canonicalize() {
                for blocked in &self.blocked_directories {
                    if let Ok(blocked_canonical) = blocked.canonicalize() {
                        if canonical.starts_with(&blocked_canonical) {
                            return false;
                        }
                    }
                }
            }
        }
        true
    }

    pub fn needs_confirmation(&self, operation: &str) -> bool {
        if !self.confirm_destructive {
            return false;
        }
        let destructive = ["write", "delete", "edit", "remove", "rm", "mv", "cp"];
        destructive.iter().any(|d| operation.to_lowercase().contains(d))
    }
}

impl Default for PermissionManager {
    fn default() -> Self {
        Self::new()
    }
}

/// Audit logger for security events
#[derive(Debug, Clone)]
pub struct AuditLogger;

impl AuditLogger {
    pub fn log_tool_execution(tool: &str, args: &str, result: &str) {
        let masker = SecretMasker::new();
        let safe_args = masker.mask(args);
        let safe_result = masker.mask(result);
        tracing::info!(
            event = "tool_execution",
            tool = tool,
            args = safe_args,
            result = safe_result,
            timestamp = %chrono::Utc::now().to_rfc3339()
        );
    }

    pub fn log_file_operation(operation: &str, path: &std::path::Path, success: bool) {
        tracing::info!(
            event = "file_operation",
            operation = operation,
            path = %path.display(),
            success = success,
            timestamp = %chrono::Utc::now().to_rfc3339()
        );
    }

    pub fn log_permission_denied(operation: &str, reason: &str) {
        tracing::warn!(
            event = "permission_denied",
            operation = operation,
            reason = reason,
            timestamp = %chrono::Utc::now().to_rfc3339()
        );
    }

    pub fn log_auth_event(provider: &str, success: bool) {
        tracing::info!(
            event = "auth",
            provider = provider,
            success = success,
            timestamp = %chrono::Utc::now().to_rfc3339()
        );
    }
}
