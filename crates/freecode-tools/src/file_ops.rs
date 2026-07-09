use freecode_core::security::AuditLogger;
use freecode_core::types::WorkspaceInfo;
use freecode_core::{FreeCodeError, Result};
use std::path::{Path, PathBuf};
use tracing::{debug, error, info, warn};

/// File operations tool for reading, writing, and editing files
pub struct FileOps {
    workspace_root: PathBuf,
    max_read_size: usize,
}

impl FileOps {
    pub fn new(workspace_root: impl Into<PathBuf>) -> Self {
        Self {
            workspace_root: workspace_root.into(),
            max_read_size: 1024 * 1024, // 1MB default
        }
    }

    pub fn with_max_size(mut self, size: usize) -> Self {
        self.max_read_size = size;
        self
    }

    fn resolve_path(&self, path: impl AsRef<Path>) -> Result<PathBuf> {
        let path = path.as_ref();
        let resolved = if path.is_absolute() {
            path.to_path_buf()
        } else {
            self.workspace_root.join(path)
        };

        // Security: prevent directory traversal
        let canonical = resolved.canonicalize().unwrap_or_else(|_| resolved.clone());
        let workspace_canonical = self.workspace_root.canonicalize().unwrap_or_else(|_| self.workspace_root.clone());
        
        if !canonical.starts_with(&workspace_canonical) && !canonical.starts_with(&workspace_canonical) {
            warn!("Path traversal attempt blocked: {:?}", path);
            return Err(FreeCodeError::Security(format!(
                "Path '{}' is outside workspace",
                path.display()
            )));
        }

        Ok(resolved)
    }

    /// Read a file's contents
    pub fn read_file(&self, path: impl AsRef<Path>, offset: Option<usize>, limit: Option<usize>) -> Result<String> {
        let path = self.resolve_path(path)?;

        if !path.exists() {
            return Err(FreeCodeError::FileNotFound { path });
        }

        if path.is_dir() {
            return Err(FreeCodeError::InvalidPath {
                path,
                reason: "Path is a directory, not a file".to_string(),
            });
        }

        let metadata = std::fs::metadata(&path)?;
        if metadata.len() > self.max_read_size as u64 {
            let content = freecode_core::utils::read_file_limited(&path, self.max_read_size)?;
            info!("Read file (truncated): {:?}", path);
            AuditLogger::log_file_operation("read", &path, true);
            return Ok(content);
        }

        let content = std::fs::read_to_string(&path).map_err(|e| {
            if freecode_core::utils::is_binary_file(&path) {
                FreeCodeError::InvalidPath {
                    path: path.clone(),
                    reason: "File appears to be binary".to_string(),
                }
            } else {
                FreeCodeError::Io(e)
            }
        })?;

        // Apply offset and limit
        let lines: Vec<&str> = content.lines().collect();
        let start = offset.unwrap_or(1).saturating_sub(1);
        let end = if let Some(l) = limit {
            (start + l).min(lines.len())
        } else {
            lines.len()
        };

        let selected = if start < lines.len() {
            lines[start..end].join("\n")
        } else {
            String::new()
        };

        info!("Read file: {:?} (lines {}-{})", path, start + 1, end);
        AuditLogger::log_file_operation("read", &path, true);
        Ok(selected)
    }

    /// Write content to a file
    pub fn write_file(&self, path: impl AsRef<Path>, content: &str) -> Result<()> {
        let path = self.resolve_path(path)?;

        // Create parent directories if needed
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }

        // Backup existing file
        if path.exists() {
            let backup = format!("{}.backup", path.display());
            std::fs::copy(&path, &backup)?;
            debug!("Created backup: {}", backup);
        }

        std::fs::write(&path, content)?;
        info!("Wrote file: {:?} ({} bytes)", path, content.len());
        AuditLogger::log_file_operation("write", &path, true);
        Ok(())
    }

    /// Edit a file by replacing old_string with new_string
    pub fn edit_file(&self, path: impl AsRef<Path>, old_string: &str, new_string: &str) -> Result<()> {
        let path = self.resolve_path(path)?;

        if !path.exists() {
            return Err(FreeCodeError::FileNotFound { path });
        }

        let content = std::fs::read_to_string(&path)?;

        // Create backup
        let backup = format!("{}.backup", path.display());
        std::fs::copy(&path, &backup)?;

        if !content.contains(old_string) {
            return Err(FreeCodeError::Validation(format!(
                "Could not find the text to replace in '{}'. The text must match exactly.",
                path.display()
            )));
        }

        let occurrences = content.matches(old_string).count();
        if occurrences > 1 {
            warn!("Multiple occurrences ({}) of edit target in {:?}", occurrences, path);
        }

        let new_content = content.replace(old_string, new_string);
        std::fs::write(&path, new_content)?;

        info!("Edited file: {:?}", path);
        AuditLogger::log_file_operation("edit", &path, true);
        Ok(())
    }

    /// List directory contents
    pub fn list_directory(&self, path: impl AsRef<Path>, recursive: bool) -> Result<Vec<String>> {
        let path = self.resolve_path(path)?;

        if !path.exists() {
            return Err(FreeCodeError::FileNotFound { path });
        }

        if !path.is_dir() {
            return Err(FreeCodeError::InvalidPath {
                path,
                reason: "Not a directory".to_string(),
            });
        }

        let mut entries = Vec::new();
        
        if recursive {
            self.list_recursive(&path, &path, &mut entries)?;
        } else {
            let dir = std::fs::read_dir(&path)?;
            for entry in dir {
                let entry = entry?;
                let metadata = entry.metadata()?;
                let prefix = if metadata.is_dir() { "📁" } else { "📄" };
                entries.push(format!(
                    "{} {} ({})",
                    prefix,
                    entry.file_name().to_string_lossy(),
                    freecode_core::utils::format_bytes(metadata.len())
                ));
            }
        }

        Ok(entries)
    }

    fn list_recursive(&self, root: &Path, current: &Path, entries: &mut Vec<String>) -> Result<()> {
        let dir = std::fs::read_dir(current)?;

        for entry in dir {
            let entry = entry?;
            let metadata = entry.metadata()?;
            let relative = entry.path().strip_prefix(root).unwrap_or(&entry.path());
            
            if metadata.is_dir() {
                entries.push(format!("📁 {}/", relative.display()));
                self.list_recursive(root, &entry.path(), entries)?;
            } else {
                entries.push(format!(
                    "📄 {} ({})",
                    relative.display(),
                    freecode_core::utils::format_bytes(metadata.len())
                ));
            }
        }
        Ok(())
    }

    /// Get file info
    pub fn file_info(&self, path: impl AsRef<Path>) -> Result<String> {
        let path = self.resolve_path(path)?;
        let metadata = std::fs::metadata(&path)?;
        let size = freecode_core::utils::format_bytes(metadata.len());
        let modified = metadata.modified()
            .map(|t| chrono::DateTime::<chrono::Local>::from(t).to_rfc3339())
            .unwrap_or_else(|_| "unknown".to_string());
        
        let lang = path.extension()
            .and_then(|e| e.to_str())
            .and_then(|ext| freecode_core::utils::get_language_from_path(&path));

        let mut info = format!(
            "File: {}\nSize: {}\nModified: {}\n",
            path.display(),
            size,
            modified
        );

        if let Some(lang) = lang {
            info.push_str(&format!("Language: {}\n", lang));
        }

        if metadata.is_file() {
            let lines = freecode_core::utils::count_lines(&std::fs::read_to_string(&path).unwrap_or_default());
            info.push_str(&format!("Lines: {}\n", lines));
        }

        Ok(info)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_read_write_file() {
        let temp = TempDir::new().unwrap();
        let ops = FileOps::new(temp.path());

        ops.write_file("test.txt", "Hello, World!").unwrap();
        let content = ops.read_file("test.txt", None, None).unwrap();
        assert_eq!(content, "Hello, World!");
    }

    #[test]
    fn test_edit_file() {
        let temp = TempDir::new().unwrap();
        let ops = FileOps::new(temp.path());

        ops.write_file("test.txt", "Hello, World!").unwrap();
        ops.edit_file("test.txt", "World", "FreeCode").unwrap();
        let content = ops.read_file("test.txt", None, None).unwrap();
        assert_eq!(content, "Hello, FreeCode!");
    }

    #[test]
    fn test_list_directory() {
        let temp = TempDir::new().unwrap();
        let ops = FileOps::new(temp.path());

        std::fs::create_dir(temp.path().join("subdir")).unwrap();
        ops.write_file("file1.txt", "content1").unwrap();
        ops.write_file("subdir/file2.txt", "content2").unwrap();

        let entries = ops.list_directory(".", false).unwrap();
        assert!(entries.len() >= 2);
    }

    #[test]
    fn test_security_path_traversal() {
        let temp = TempDir::new().unwrap();
        let ops = FileOps::new(temp.path().join("workspace"));

        // Try to access file outside workspace
        let result = ops.read_file("../outside.txt", None, None);
        assert!(result.is_err());
    }
}
