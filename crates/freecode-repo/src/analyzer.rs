use freecode_core::context::WorkspaceContext;
use freecode_core::types::{RepoHealth, WorkspaceInfo};
use freecode_core::Result;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tracing::{debug, info, warn};

/// Analyzes repository structure and provides intelligence
pub struct RepoAnalyzer {
    root: PathBuf,
}

impl RepoAnalyzer {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Analyze the repository and return comprehensive information
    pub async fn analyze(&self) -> Result<RepoHealth> {
        info!("Analyzing repository: {:?}", self.root);

        let mut health = RepoHealth {
            total_commits: 0,
            branches: Vec::new(),
            has_uncommitted_changes: false,
            has_unpushed_commits: false,
            recent_authors: Vec::new(),
            last_commit_date: None,
            file_count: 0,
            total_lines: 0,
        };

        // Git information
        if self.is_git_repo() {
            health.total_commits = self.count_commits().unwrap_or(0);
            health.branches = self.list_branches().unwrap_or_default();
            health.has_uncommitted_changes = self.has_uncommitted_changes().unwrap_or(false);
            health.has_unpushed_commits = self.has_unpushed_commits().unwrap_or(false);
            health.recent_authors = self.recent_authors(5).unwrap_or_default();
            health.last_commit_date = self.last_commit_date().ok().flatten();
        }

        // File statistics
        let (file_count, total_lines) = self.count_files_and_lines();
        health.file_count = file_count;
        health.total_lines = total_lines;

        info!(
            "Repository analysis complete: {} files, {} lines, {} commits",
            file_count, total_lines, health.total_commits
        );

        Ok(health)
    }

    /// Detect workspace context
    pub fn detect_workspace(&self) -> WorkspaceContext {
        let mut ctx = WorkspaceContext::default();

        // Detect programming language
        ctx.language = self.detect_primary_language();

        // Detect framework
        ctx.framework = self.detect_framework();

        // Detect dependencies
        ctx.dependencies = self.detect_dependencies();

        // Detect entry points
        ctx.entry_points = self.detect_entry_points();

        // Detect project type
        ctx.project_type = self.detect_project_type();

        ctx
    }

    /// Get workspace info
    pub fn workspace_info(&self) -> Result<WorkspaceInfo> {
        let name = self.root
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        let git_remote = self.get_git_remote().ok();
        let git_branch = self.get_git_branch().ok();
        let detected_language = self.detect_primary_language();
        let detected_framework = self.detect_framework();

        Ok(WorkspaceInfo {
            root: self.root.clone(),
            name,
            git_remote,
            git_branch,
            detected_language,
            detected_framework,
        })
    }

    fn is_git_repo(&self) -> bool {
        self.root.join(".git").exists()
    }

    fn count_commits(&self) -> Result<usize> {
        let output = std::process::Command::new("git")
            .args(["rev-list", "--count", "HEAD"])
            .current_dir(&self.root)
            .output()?;

        if output.status.success() {
            let count = String::from_utf8_lossy(&output.stdout)
                .trim()
                .parse()
                .unwrap_or(0);
            Ok(count)
        } else {
            Ok(0)
        }
    }

    fn list_branches(&self) -> Result<Vec<String>> {
        let output = std::process::Command::new("git")
            .args(["branch", "-a", "--format=%(refname:short)"])
            .current_dir(&self.root)
            .output()?;

        if output.status.success() {
            let branches: Vec<String> = String::from_utf8_lossy(&output.stdout)
                .lines()
                .map(|l| l.trim().to_string())
                .filter(|l| !l.is_empty())
                .collect();
            Ok(branches)
        } else {
            Ok(Vec::new())
        }
    }

    fn has_uncommitted_changes(&self) -> Result<bool> {
        let output = std::process::Command::new("git")
            .args(["status", "--porcelain"])
            .current_dir(&self.root)
            .output()?;

        Ok(output.status.success() && !output.stdout.is_empty())
    }

    fn has_unpushed_commits(&self) -> Result<bool> {
        let output = std::process::Command::new("git")
            .args(["log", "@{u}..HEAD", "--oneline"])
            .current_dir(&self.root)
            .output()?;

        Ok(output.status.success() && !output.stdout.is_empty())
    }

    fn recent_authors(&self, count: usize) -> Result<Vec<String>> {
        let count_str = count.to_string();
        let output = std::process::Command::new("git")
            .args(["log", "--format=%an", "-n", &count_str])
            .current_dir(&self.root)
            .output()?;

        if output.status.success() {
            let authors: Vec<String> = String::from_utf8_lossy(&output.stdout)
                .lines()
                .map(|l| l.trim().to_string())
                .collect::<std::collections::HashSet<_>>()
                .into_iter()
                .collect();
            Ok(authors)
        } else {
            Ok(Vec::new())
        }
    }

    fn last_commit_date(&self) -> Result<Option<chrono::DateTime<chrono::Utc>>> {
        let output = std::process::Command::new("git")
            .args(["log", "-1", "--format=%cI"])
            .current_dir(&self.root)
            .output()?;

        if output.status.success() {
            let date_str = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if date_str.is_empty() {
                return Ok(None);
            }
            let date = chrono::DateTime::parse_from_rfc3339(&date_str)
                .ok()
                .map(|d| d.with_timezone(&chrono::Utc));
            Ok(date)
        } else {
            Ok(None)
        }
    }

    fn count_files_and_lines(&self) -> (usize, usize) {
        let mut file_count = 0;
        let mut total_lines = 0;

        let walker = walkdir::WalkDir::new(&self.root)
            .max_depth(10)
            .into_iter()
            .filter_entry(|e| {
                let name = e.file_name().to_string_lossy();
                !name.starts_with('.') || name == ".github"
            });

        for entry in walker.filter_map(|e| e.ok()) {
            if entry.file_type().is_file() {
                let path = entry.path();
                if !freecode_core::utils::is_binary_file(path) {
                    if let Ok(content) = std::fs::read_to_string(path) {
                        file_count += 1;
                        total_lines += content.lines().count();
                    }
                }
            }
        }

        (file_count, total_lines)
    }

    fn detect_primary_language(&self) -> Option<String> {
        let mut language_counts: HashMap<String, usize> = HashMap::new();

        if let Ok(entries) = std::fs::read_dir(&self.root) {
            for entry in entries.filter_map(|e| e.ok()) {
                if entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
                    if let Some(lang) = freecode_core::utils::get_language_from_path(&entry.path()) {
                        *language_counts.entry(lang).or_insert(0) += 1;
                    }
                }
            }
        }

        // Also check subdirectories
        let src_dirs = vec!["src", "lib", "app", "source"];
        for dir in &src_dirs {
            let dir_path = self.root.join(dir);
            if dir_path.exists() {
                if let Ok(entries) = std::fs::read_dir(&dir_path) {
                    for entry in entries.filter_map(|e| e.ok()) {
                        if entry.file_type().map(|t| t.is_file()).unwrap_or(false) {
                            if let Some(lang) = freecode_core::utils::get_language_from_path(&entry.path()) {
                                *language_counts.entry(lang).or_insert(0) += 10; // Weight subdirectories higher
                            }
                        }
                    }
                }
            }
        }

        language_counts
            .into_iter()
            .max_by_key(|&(_, count)| count)
            .map(|(lang, _)| lang)
    }

    fn detect_framework(&self) -> Option<String> {
        let files_to_check = [
            ("Cargo.toml", "Rust (Cargo)"),
            ("package.json", "Node.js"),
            ("pyproject.toml", "Python"),
            ("setup.py", "Python"),
            ("requirements.txt", "Python"),
            ("Gemfile", "Ruby"),
            ("go.mod", "Go"),
            ("pom.xml", "Java (Maven)"),
            ("build.gradle", "Java (Gradle)"),
            ("composer.json", "PHP"),
            ("Dockerfile", "Docker"),
            ("docker-compose.yml", "Docker Compose"),
            ("Makefile", "Make"),
            ("CMakeLists.txt", "CMake"),
            (" meson.build", "Meson"),
            ("stack.yaml", "Haskell (Stack)"),
            ("package.yaml", "Haskell"),
            ("rebar.config", "Erlang"),
            ("mix.exs", "Elixir"),
        ];

        for (file, framework) in &files_to_check {
            if self.root.join(file).exists() {
                return Some(framework.to_string());
            }
        }

        // Check for framework-specific files in subdirectories
        if self.root.join("next.config.js").exists() || self.root.join("next.config.ts").exists() {
            return Some("Next.js".to_string());
        }
        if self.root.join("vue.config.js").exists() {
            return Some("Vue.js".to_string());
        }
        if self.root.join("angular.json").exists() {
            return Some("Angular".to_string());
        }
        if self.root.join("svelte.config.js").exists() {
            return Some("Svelte".to_string());
        }
        if self.root.join("astro.config.mjs").exists() {
            return Some("Astro".to_string());
        }
        if self.root.join("vite.config.ts").exists() || self.root.join("vite.config.js").exists() {
            return Some("Vite".to_string());
        }

        None
    }

    fn detect_dependencies(&self) -> Vec<String> {
        let mut deps = Vec::new();

        // Cargo.toml
        if let Ok(content) = std::fs::read_to_string(self.root.join("Cargo.toml")) {
            for line in content.lines() {
                if line.starts_with('[') && line.contains("dependencies") {
                    continue;
                }
                if let Some(pos) = line.find('=') {
                    let dep = line[..pos].trim().to_string();
                    if !dep.is_empty() && !dep.starts_with('[') {
                        deps.push(dep);
                    }
                }
            }
        }

        // package.json
        if let Ok(content) = std::fs::read_to_string(self.root.join("package.json")) {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&content) {
                for field in ["dependencies", "devDependencies"] {
                    if let Some(obj) = json.get(field).and_then(|v| v.as_object()) {
                        for key in obj.keys() {
                            if !deps.contains(key) {
                                deps.push(key.clone());
                            }
                        }
                    }
                }
            }
        }

        deps.truncate(20); // Limit to top 20
        deps
    }

    fn detect_entry_points(&self) -> Vec<String> {
        let mut entry_points = Vec::new();

        // Common entry points
        let candidates = [
            "src/main.rs",
            "src/lib.rs",
            "main.py",
            "index.js",
            "src/index.js",
            "src/main.ts",
            "src/main.tsx",
            "src/App.tsx",
            "src/App.vue",
            "cmd/main.go",
            "main.go",
            "Main.java",
            "src/main/java",
            "app.py",
            "server.py",
            "index.ts",
        ];

        for candidate in &candidates {
            let path = self.root.join(candidate);
            if path.exists() {
                entry_points.push(candidate.to_string());
            }
        }

        entry_points
    }

    fn detect_project_type(&self) -> Option<String> {
        if self.root.join("Cargo.toml").exists() {
            Some("Rust".to_string())
        } else if self.root.join("package.json").exists() {
            Some("JavaScript/TypeScript".to_string())
        } else if self.root.join("pyproject.toml").exists() || self.root.join("setup.py").exists() {
            Some("Python".to_string())
        } else if self.root.join("go.mod").exists() {
            Some("Go".to_string())
        } else if self.root.join("pom.xml").exists() || self.root.join("build.gradle").exists() {
            Some("Java".to_string())
        } else {
            None
        }
    }

    fn get_git_remote(&self) -> Result<String> {
        let output = std::process::Command::new("git")
            .args(["remote", "get-url", "origin"])
            .current_dir(&self.root)
            .output()?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            Err(freecode_core::FreeCodeError::Git("No remote configured".to_string()))
        }
    }

    fn get_git_branch(&self) -> Result<String> {
        let output = std::process::Command::new("git")
            .args(["branch", "--show-current"])
            .current_dir(&self.root)
            .output()?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
        } else {
            Err(freecode_core::FreeCodeError::Git("Not on a branch".to_string()))
        }
    }
}

// Simple directory walker since we're not adding walkdir dependency yet
mod walkdir {
    pub struct WalkDir {
        root: std::path::PathBuf,
        max_depth: usize,
    }

    impl WalkDir {
        pub fn new(root: impl Into<std::path::PathBuf>) -> Self {
            Self {
                root: root.into(),
                max_depth: usize::MAX,
            }
        }

        pub fn max_depth(mut self, depth: usize) -> Self {
            self.max_depth = depth;
            self
        }

        pub fn into_iter(self) -> WalkDirIterator {
            WalkDirIterator {
                stack: vec![(self.root.clone(), 0)],
                max_depth: self.max_depth,
                filter: None,
            }
        }
    }

    pub struct WalkDirIterator {
        stack: Vec<(std::path::PathBuf, usize)>,
        max_depth: usize,
        filter: Option<Box<dyn Fn(&DirEntry) -> bool>>,
    }

    impl WalkDirIterator {
        pub fn filter_entry<F>(mut self, f: F) -> Self
        where
            F: Fn(&DirEntry) -> bool + 'static,
        {
            self.filter = Some(Box::new(f));
            self
        }
    }

    impl Iterator for WalkDirIterator {
        type Item = Result<DirEntry, std::io::Error>;

        fn next(&mut self) -> Option<Self::Item> {
            loop {
                let (path, depth) = self.stack.pop()?;
                
                let metadata = match std::fs::metadata(&path) {
                    Ok(m) => m,
                    Err(e) => return Some(Err(e)),
                };

                let entry = DirEntry {
                    path,
                    metadata,
                    depth,
                };

                if let Some(ref filter) = self.filter {
                    if !filter(&entry) {
                        continue;
                    }
                }

                if entry.file_type().is_dir() && depth < self.max_depth {
                    if let Ok(entries) = std::fs::read_dir(&entry.path) {
                        for child in entries.filter_map(|e| e.ok()) {
                            self.stack.push((child.path(), depth + 1));
                        }
                    }
                }

                return Some(Ok(entry));
            }
        }
    }

    pub struct DirEntry {
        path: std::path::PathBuf,
        metadata: std::fs::Metadata,
        depth: usize,
    }

    impl DirEntry {
        pub fn path(&self) -> &std::path::Path {
            &self.path
        }

        pub fn file_name(&self) -> &std::ffi::OsStr {
            self.path.file_name().unwrap_or_default()
        }

        pub fn file_type(&self) -> &std::fs::Metadata {
            &self.metadata
        }

        pub fn metadata(&self) -> Result<std::fs::Metadata, std::io::Error> {
            Ok(self.metadata.clone())
        }
    }
}
