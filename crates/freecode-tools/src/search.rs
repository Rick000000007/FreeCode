use freecode_core::types::SearchResult;
use freecode_core::Result;
use regex::Regex;
use std::path::{Path, PathBuf};
use tracing::{debug, error, info};

/// Search files in the repository
pub struct SearchEngine;

impl SearchEngine {
    /// Search file contents using regex pattern
    pub fn search_contents(
        root: &Path,
        pattern: &str,
        file_glob: Option<&str>,
        max_results: usize,
    ) -> Result<Vec<SearchResult>> {
        let regex = Regex::new(pattern).map_err(|e| {
            freecode_core::FreeCodeError::Validation(format!("Invalid regex pattern: {}", e))
        })?;

        info!("Searching for pattern '{}' in {:?}", pattern, root);
        let mut results = Vec::new();
        Self::search_recursive(root, root, &regex, file_glob, max_results, &mut results)?;
        
        // Sort by relevance (file name match scores higher)
        results.sort_by(|a, b| b.score.partial_cmp(&a.score).unwrap());
        
        debug!("Found {} matches for pattern '{}'", results.len(), pattern);
        Ok(results)
    }

    /// Search for files by name pattern
    pub fn find_files(root: &Path, pattern: &str) -> Result<Vec<PathBuf>> {
        let regex = Regex::new(&regex::escape(pattern).replace("*", ".*").replace("?", "."))
            .map_err(|e| freecode_core::FreeCodeError::Validation(format!("Invalid pattern: {}", e)))?;

        let mut files = Vec::new();
        Self::find_files_recursive(root, &regex, &mut files)?;
        Ok(files)
    }

    /// Grep-like search across the repository
    pub fn grep(root: &Path, pattern: &str) -> Result<Vec<SearchResult>> {
        Self::search_contents(root, pattern, None, 100)
    }

    fn search_recursive(
        root: &Path,
        current: &Path,
        regex: &Regex,
        file_glob: Option<&str>,
        max_results: usize,
        results: &mut Vec<SearchResult>,
    ) -> Result<()> {
        if results.len() >= max_results {
            return Ok(());
        }

        let entries = std::fs::read_dir(current)?;
        
        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            
            if path.is_dir() {
                // Skip hidden directories and common non-source directories
                let name = path.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("");
                
                if name.starts_with('.') 
                    && name != ".github" 
                    && name != ".config" {
                    continue;
                }
                if name == "node_modules" 
                    || name == "target" 
                    || name == "vendor" 
                    || name == "dist" 
                    || name == "build" {
                    continue;
                }
                
                Self::search_recursive(root, &path, regex, file_glob, max_results, results)?;
            } else {
                // Check file glob filter
                if let Some(glob) = file_glob {
                    let file_name = path.file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("");
                    let glob_regex = Regex::new(
                        &regex::escape(glob).replace("*", ".*").replace("?", ".")
                    ).map_err(|e| freecode_core::FreeCodeError::Validation(format!("Invalid glob: {}", e)))?;
                    if !glob_regex.is_match(file_name) {
                        continue;
                    }
                }

                // Skip binary files and very large files
                let metadata = entry.metadata()?;
                if metadata.len() > 1024 * 1024 {
                    // Skip files larger than 1MB
                    continue;
                }
                if freecode_core::utils::is_binary_file(&path) {
                    continue;
                }

                // Search file contents
                if let Ok(content) = std::fs::read_to_string(&path) {
                    let relative = path.strip_prefix(root).unwrap_or(&path);
                    let relative_str = relative.to_string_lossy();
                    
                    for (line_num, line) in content.lines().enumerate() {
                        if results.len() >= max_results {
                            return Ok(());
                        }

                        if let Some(mat) = regex.find(line) {
                            let score = if regex.is_match(&relative_str) {
                                1.5 // Higher score if file name matches
                            } else {
                                1.0
                            };

                            results.push(SearchResult {
                                file_path: relative.to_path_buf(),
                                line_number: line_num + 1,
                                column: mat.start() + 1,
                                text: line.trim().to_string(),
                                score,
                            });
                        }
                    }
                }
            }
        }

        Ok(())
    }

    fn find_files_recursive(root: &Path, regex: &Regex, files: &mut Vec<PathBuf>) -> Result<()> {
        let entries = std::fs::read_dir(root)?;
        
        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            
            if path.is_dir() {
                let name = path.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("");
                
                if name.starts_with('.') || 
                   name == "node_modules" || 
                   name == "target" || 
                   name == "vendor" {
                    continue;
                }
                
                Self::find_files_recursive(&path, regex, files)?;
            } else {
                let file_name = path.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("");
                
                if regex.is_match(file_name) {
                    files.push(path.strip_prefix(root).unwrap_or(&path).to_path_buf());
                }
            }
        }
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::TempDir;

    #[test]
    fn test_search_contents() {
        let temp = TempDir::new().unwrap();
        let mut file = std::fs::File::create(temp.path().join("test.txt")).unwrap();
        writeln!(file, "Hello, FreeCode!").unwrap();
        writeln!(file, "This is a test file.").unwrap();
        writeln!(file, "FreeCode is awesome.").unwrap();

        let results = SearchEngine::search_contents(temp.path(), "FreeCode", None, 100).unwrap();
        assert_eq!(results.len(), 2);
        assert!(results.iter().any(|r| r.text.contains("Hello")));
        assert!(results.iter().any(|r| r.text.contains("awesome")));
    }

    #[test]
    fn test_find_files() {
        let temp = TempDir::new().unwrap();
        std::fs::File::create(temp.path().join("test.rs")).unwrap();
        std::fs::File::create(temp.path().join("main.rs")).unwrap();
        std::fs::File::create(temp.path().join("test.txt")).unwrap();

        let files = SearchEngine::find_files(temp.path(), "*.rs").unwrap();
        assert_eq!(files.len(), 2);
    }
}
