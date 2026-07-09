use crate::error::{FreeCodeError, Result};
use std::path::Path;

/// Generate a unique ID
pub fn generate_id() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("{:x}", now)
}

/// Generate a short ID (8 characters)
pub fn generate_short_id() -> String {
    generate_id()[..8].to_string()
}

/// Read file content with size limit
pub fn read_file_limited(path: &Path, max_bytes: usize) -> Result<String> {
    let metadata = std::fs::metadata(path).map_err(|e| FreeCodeError::Io(e))?;

    if metadata.len() > max_bytes as u64 {
        let mut file = std::fs::File::open(path)?;
        use std::io::Read;
        let mut buffer = vec![0u8; max_bytes];
        let bytes_read = file.read(&mut buffer).map_err(|e| FreeCodeError::Io(e))?;
        buffer.truncate(bytes_read);
        let content = String::from_utf8_lossy(&buffer);
        Ok(format!("{}\n\n[... File truncated at {} bytes ...]", content, max_bytes))
    } else {
        std::fs::read_to_string(path).map_err(|e| FreeCodeError::Io(e))
    }
}

/// Check if a file is binary
pub fn is_binary_file(path: &Path) -> bool {
    if let Ok(content) = std::fs::read(path) {
        // Check for null bytes in first 8KB
        let check_len = content.len().min(8192);
        content[..check_len].contains(&0)
    } else {
        false
    }
}

/// Get file language from extension
pub fn get_language_from_path(path: &Path) -> Option<String> {
    let ext = path.extension()?.to_str()?;
    let lang = match ext {
        "rs" => "rust",
        "py" | "pyw" => "python",
        "js" | "mjs" | "cjs" => "javascript",
        "ts" | "tsx" => "typescript",
        "jsx" => "jsx",
        "go" => "go",
        "java" => "java",
        "kt" | "kts" => "kotlin",
        "c" | "h" => "c",
        "cpp" | "cc" | "cxx" | "hpp" => "cpp",
        "cs" => "csharp",
        "rb" => "ruby",
        "php" => "php",
        "swift" => "swift",
        "scala" => "scala",
        "r" => "r",
        "m" | "mm" => "objc",
        "sh" | "bash" => "bash",
        "zsh" => "zsh",
        "fish" => "fish",
        "ps1" => "powershell",
        "lua" => "lua",
        "vim" => "vim",
        "ex" | "exs" => "elixir",
        "erl" | "hrl" => "erlang",
        "hs" => "haskell",
        "ml" | "mli" => "ocaml",
        "fs" | "fsx" => "fsharp",
        "dart" => "dart",
        "clj" | "cljs" => "clojure",
        "elm" => "elm",
        " purs" => "purescript",
        "sol" => "solidity",
        "vy" => "vyper",
        "sql" => "sql",
        "html" | "htm" => "html",
        "css" | "scss" | "sass" | "less" => "css",
        "json" => "json",
        "yaml" | "yml" => "yaml",
        "xml" => "xml",
        "toml" => "toml",
        "md" | "markdown" => "markdown",
        "dockerfile" => "dockerfile",
        "makefile" | "mk" => "makefile",
        "cmake" => "cmake",
        "gradle" => "gradle",
        "sbt" => "scala",
        _ => return None,
    };
    Some(lang.to_string())
}

/// Truncate text to a maximum length with ellipsis
pub fn truncate(text: &str, max_len: usize) -> String {
    if text.len() <= max_len {
        text.to_string()
    } else {
        format!("{}...", &text[..max_len.saturating_sub(3)])
    }
}

/// Format bytes to human-readable string
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit_idx = 0;
    while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
        size /= 1024.0;
        unit_idx += 1;
    }
    format!("{:.1} {}", size, UNITS[unit_idx])
}

/// Count lines in text
pub fn count_lines(text: &str) -> usize {
    text.lines().count()
}

/// Escape markdown special characters
pub fn escape_markdown(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('*', "\\*")
        .replace('_', "\\_")
        .replace('[', "\\[")
        .replace(']', "\\]")
        .replace('`', "\\`")
}

/// Parse a model identifier string into provider and model name
/// Format: "provider/model" or just "model" (uses default provider)
pub fn parse_model_ref(model_ref: &str, default_provider: &str) -> (String, String) {
    if let Some((provider, model)) = model_ref.split_once('/') {
        (provider.to_string(), model.to_string())
    } else {
        (default_provider.to_string(), model_ref.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_id() {
        let id1 = generate_id();
        let id2 = generate_id();
        assert_ne!(id1, id2);
        assert!(!id1.is_empty());
    }

    #[test]
    fn test_truncate() {
        assert_eq!(truncate("hello", 10), "hello");
        assert_eq!(truncate("hello world", 8), "hello...");
    }

    #[test]
    fn test_format_bytes() {
        assert_eq!(format_bytes(512), "512.0 B");
        assert_eq!(format_bytes(1024), "1.0 KB");
        assert_eq!(format_bytes(1024 * 1024), "1.0 MB");
    }

    #[test]
    fn test_parse_model_ref() {
        assert_eq!(
            parse_model_ref("openai/gpt-4", "anthropic"),
            ("openai".to_string(), "gpt-4".to_string())
        );
        assert_eq!(
            parse_model_ref("gpt-4", "anthropic"),
            ("anthropic".to_string(), "gpt-4".to_string())
        );
    }

    #[test]
    fn test_get_language_from_path() {
        use std::path::PathBuf;
        assert_eq!(
            get_language_from_path(&PathBuf::from("test.rs")),
            Some("rust".to_string())
        );
        assert_eq!(
            get_language_from_path(&PathBuf::from("test.py")),
            Some("python".to_string())
        );
        assert_eq!(
            get_language_from_path(&PathBuf::from("test.unknown")),
            None
        );
    }
}
