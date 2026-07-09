use freecode_core::{FreeCodeError, Result};
use std::path::Path;
use tracing::{debug, error, info};

/// Git operations for repository management
pub struct GitOps;

impl GitOps {
    /// Run a git command in the specified directory
    async fn git_cmd(args: &[&str], cwd: &Path) -> Result<String> {
        use tokio::process::Command;
        use tokio::time::{timeout, Duration};

        let output = timeout(Duration::from_secs(30), Command::new("git")
            .args(args)
            .current_dir(cwd)
            .output())
            .await
            .map_err(|_| FreeCodeError::Timeout {
                duration_ms: 30000,
                operation: format!("git {}", args.join(" ")),
            })??;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        if !output.status.success() && !stderr.is_empty() {
            return Err(FreeCodeError::Git(stderr.to_string()));
        }

        Ok(stdout.to_string())
    }

    /// Get git status
    pub async fn status(cwd: &Path) -> Result<String> {
        info!("Getting git status for {:?}", cwd);
        Self::git_cmd(&["status", "--short", "--branch"], cwd).await
    }

    /// Get detailed git status
    pub async fn status_verbose(cwd: &Path) -> Result<String> {
        Self::git_cmd(&["status"], cwd).await
    }

    /// Get git diff
    pub async fn diff(cwd: &Path, staged: bool, file: Option<&str>) -> Result<String> {
        let mut args = vec!["diff"];
        if staged {
            args.push("--staged");
        }
        if let Some(f) = file {
            args.push(f);
        }
        info!("Getting git diff for {:?}", cwd);
        Self::git_cmd(&args, cwd).await
    }

    /// Get git log
    pub async fn log(cwd: &Path, count: usize) -> Result<String> {
        let count_str = count.to_string();
        let args = vec!["log", "--oneline", "-n", &count_str];
        info!("Getting git log ({} commits) for {:?}", count, cwd);
        Self::git_cmd(&args, cwd).await
    }

    /// Get git log with full details
    pub async fn log_detailed(cwd: &Path, count: usize) -> Result<String> {
        let count_str = count.to_string();
        let args = vec![
            "log",
            "--format=%H|%an|%ae|%ad|%s",
            "--date=short",
            "-n",
            &count_str,
        ];
        Self::git_cmd(&args, cwd).await
    }

    /// Get current branch
    pub async fn current_branch(cwd: &Path) -> Result<String> {
        let output = Self::git_cmd(&["branch", "--show-current"], cwd).await?;
        Ok(output.trim().to_string())
    }

    /// List all branches
    pub async fn branches(cwd: &Path) -> Result<String> {
        Self::git_cmd(&["branch", "-a"], cwd).await
    }

    /// Get git blame for a file
    pub async fn blame(cwd: &Path, file: &str, line: Option<usize>) -> Result<String> {
        let mut args = vec!["blame", "-c", file];
        if let Some(l) = line {
            let line_str = format!("-L {},+20", l);
            args.insert(2, &line_str);
        }
        Self::git_cmd(&args, cwd).await
    }

    /// Check if directory is a git repository
    pub async fn is_repo(cwd: &Path) -> bool {
        Self::git_cmd(&["rev-parse", "--git-dir"], cwd).await.is_ok()
    }

    /// Get remote URL
    pub async fn remote_url(cwd: &Path, remote: &str) -> Result<String> {
        let output = Self::git_cmd(&["remote", "get-url", remote], cwd).await?;
        Ok(output.trim().to_string())
    }

    /// Stage files
    pub async fn add(cwd: &Path, files: &[&str]) -> Result<String> {
        let mut args = vec!["add"];
        args.extend(files);
        info!("Staging files: {:?}", files);
        Self::git_cmd(&args, cwd).await
    }

    /// Commit changes
    pub async fn commit(cwd: &Path, message: &str) -> Result<String> {
        info!("Committing with message: {}", message);
        Self::git_cmd(&["commit", "-m", message], cwd).await
    }

    /// Generate a commit message from staged changes using AI
    pub async fn suggest_commit_message(cwd: &Path) -> Result<String> {
        let diff = Self::diff(cwd, true, None).await?;
        
        if diff.trim().is_empty() {
            return Err(FreeCodeError::Git("No staged changes to generate commit message".to_string()));
        }

        // Simple heuristic-based commit message generation
        let mut parts = Vec::new();
        
        for line in diff.lines() {
            if line.starts_with("new file") {
                parts.push("add");
            } else if line.starts_with("deleted") {
                parts.push("remove");
            } else if line.starts_with("rename") {
                parts.push("rename");
            }
        }

        let files_changed: Vec<_> = diff.lines()
            .filter(|l| l.starts_with("diff --git"))
            .map(|l| {
                l.split_whitespace()
                    .nth(2)
                    .unwrap_or("")
                    .strip_prefix("a/")
                    .unwrap_or("")
            })
            .collect();

        let action = if parts.contains(&"add") && parts.contains(&"remove") {
            "refactor"
        } else if parts.contains(&"add") {
            "feat"
        } else if parts.contains(&"remove") {
            "remove"
        } else {
            "update"
        };

        let file_summary = if files_changed.len() == 1 {
            files_changed[0].to_string()
        } else {
            format!("{} files", files_changed.len())
        };

        Ok(format!("{}: {}", action, file_summary))
    }

    /// Get repository stats
    pub async fn repo_stats(cwd: &Path) -> Result<String> {
        let branch = Self::current_branch(cwd).await.unwrap_or_default();
        let commit_count = Self::git_cmd(&["rev-list", "--count", "HEAD"], cwd).await
            .unwrap_or_default()
            .trim()
            .to_string();
        let remote = Self::remote_url(cwd, "origin").await.unwrap_or_else(|_| "none".to_string());
        let last_commit = Self::log(cwd, 1).await.unwrap_or_default();

        Ok(format!(
            "Branch: {}\nCommits: {}\nRemote: {}\nLast commit: {}",
            branch, commit_count, remote, last_commit.trim()
        ))
    }

    /// Show a specific commit
    pub async fn show(cwd: &Path, commit: &str) -> Result<String> {
        Self::git_cmd(&["show", "--stat", commit], cwd).await
    }

    /// Get the list of files changed in the working tree
    pub async fn changed_files(cwd: &Path) -> Result<Vec<String>> {
        let output = Self::git_cmd(&["diff", "--name-only"], cwd).await?;
        let files: Vec<String> = output.lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
        Ok(files)
    }

    /// Get the list of staged files
    pub async fn staged_files(cwd: &Path) -> Result<Vec<String>> {
        let output = Self::git_cmd(&["diff", "--staged", "--name-only"], cwd).await?;
        let files: Vec<String> = output.lines()
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
        Ok(files)
    }
}
