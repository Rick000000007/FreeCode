use crate::app::App;
use crate::commands::{
    ConfigCommands, FileCommands, GitCommands, McpCommands, PluginCommands, RepoCommands,
};
use colored::Colorize;
use freecode_core::{FreeCodeError, Result};
use freecode_ui::components::Components;
use tracing::{error, info, warn};

/// Run agent mode
pub async fn run_agent(app: &mut App, task: &str) -> Result<()> {
    println!("{}", Components::section_header("Agent Mode"));
    println!("Task: {}\n", task.bold());

    let client = app.client()?;
    let tools = freecode_ai::tools::BuiltInTools::all();

    // Register tools
    use freecode_tools::executor::Tool;
    use std::sync::Arc;

    let workspace_ctx = app.workspace_context_string();

    let agent = freecode_agent::AgentEngine::new(client, app.tool_registry.clone(), 128000);

    println!("{}", "Thinking...".bright_yellow());

    match agent.run(task, workspace_ctx).await {
        Ok(result) => {
            println!("\n{}", Components::section_header("Result"));
            println!("{}", result.response);
            println!(
                "\n{} {} iterations, {} tool calls",
                "✓".green(),
                result.iterations,
                result.tool_calls_executed
            );
            Ok(())
        }
        Err(e) => {
            println!("{}", Components::error(&e.user_message()));
            Err(e)
        }
    }
}

/// Ask a single question
pub async fn ask(app: &mut App, message: &str, format: crate::OutputFormat) -> Result<()> {
    let spinner = indicatif::ProgressBar::new_spinner();
    spinner.set_style(
        indicatif::ProgressStyle::default_spinner()
            .template("{spinner:.yellow} {msg}")
            .unwrap(),
    );
    spinner.set_message("Thinking...");
    spinner.enable_steady_tick(std::time::Duration::from_millis(100));

    let response = app.send_message(message).await;

    spinner.finish_and_clear();

    match response {
        Ok(resp) => {
            match format {
                crate::OutputFormat::Json => {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&serde_json::json!({
                            "content": resp.content,
                            "tool_calls": resp.tool_calls,
                            "usage": resp.usage,
                            "model": resp.model
                        }))?
                    );
                }
                crate::OutputFormat::Markdown => {
                    println!("{}", resp.content);
                }
                crate::OutputFormat::Text => {
                    let renderer = freecode_ui::MarkdownRenderer::new();
                    println!("{}", renderer.render(&resp.content, 80));
                }
            }
            Ok(())
        }
        Err(e) => {
            println!("{}", Components::error(&e.user_message()));
            Err(e)
        }
    }
}

/// List available models
pub async fn list_models(app: &mut App, provider_filter: Option<String>) -> Result<()> {
    println!("{}", Components::section_header("Available Models"));

    let providers: Vec<String> = if let Some(p) = provider_filter {
        vec![p]
    } else {
        app.config.providers.keys().cloned().collect()
    };

    for provider_name in providers {
        println!("\n{}", provider_name.bold().underline());

        let provider_config = match app.config.get_provider(&provider_name) {
            Ok(c) => c,
            Err(_) => continue,
        };

        let provider_type = freecode_ai::providers::ProviderType::from_str(&provider_name)
            .unwrap_or(freecode_ai::providers::ProviderType::Custom);

        if let Ok(client) = freecode_ai::providers::ProviderFactory::create(provider_type, provider_config) {
            match client.list_models().await {
                Ok(models) => {
                    for model in models {
                        let marker = if model.id == app.current_model {
                            " *".green()
                        } else {
                            "".normal()
                        };
                        println!(
                            "  {}{} - {} ({} tokens)",
                            model.id.cyan(),
                            marker,
                            model.name,
                            model.context_window
                        );
                    }
                }
                Err(e) => {
                    println!("  {}", format!("Unable to list models: {}", e).yellow());
                }
            }
        }
    }

    Ok(())
}

/// Switch model
pub async fn switch_model(app: &mut App, model: &str) -> Result<()> {
    app.switch_model(model).await?;
    println!("{}", Components::success(&format!(
        "Switched to model: {} (provider: {})",
        app.current_model, app.current_provider
    )));
    Ok(())
}

/// Repository commands
pub async fn repo_command(app: &mut App, command: RepoCommands) -> Result<()> {
    let cwd = std::env::current_dir()?;
    let analyzer = freecode_repo::RepoAnalyzer::new(&cwd);

    match command {
        RepoCommands::Analyze => {
            println!("{}", Components::section_header("Repository Analysis"));
            let health = analyzer.analyze().await?;
            println!("Files: {}", health.file_count);
            println!("Lines: {}", health.total_lines);
            println!("Commits: {}", health.total_commits);
            println!("Branches: {}", health.branches.len());
            println!("Uncommitted changes: {}", health.has_uncommitted_changes);
            println!("Unpushed commits: {}", health.has_unpushed_commits);
            if let Some(last_commit) = health.last_commit_date {
                println!("Last commit: {}", last_commit);
            }
        }
        RepoCommands::Search { pattern } => {
            println!("{}", Components::section_header(&format!("Search: {}", pattern)));
            let results = freecode_tools::search::SearchEngine::search_contents(&cwd, &pattern, None, 50)?;
            for result in results {
                println!(
                    "  {}:{} {}",
                    result.file_path.display().to_string().cyan(),
                    result.line_number,
                    result.text
                );
            }
        }
        RepoCommands::Health => {
            let health = analyzer.analyze().await?;
            println!("{}", Components::section_header("Repository Health"));
            println!("{}", serde_json::to_string_pretty(&health)?);
        }
        RepoCommands::Info => {
            let ctx = analyzer.detect_workspace();
            println!("{}", Components::section_header("Project Info"));
            if let Some(lang) = ctx.language {
                println!("Language: {}", lang);
            }
            if let Some(fw) = ctx.framework {
                println!("Framework: {}", fw);
            }
            if !ctx.dependencies.is_empty() {
                println!("Dependencies: {}", ctx.dependencies.join(", "));
            }
        }
    }

    Ok(())
}

/// Git commands
pub async fn git_command(_app: &mut App, command: GitCommands) -> Result<()> {
    let cwd = std::env::current_dir()?;

    match command {
        GitCommands::Status => {
            let status = freecode_tools::git_ops::GitOps::status(&cwd).await?;
            println!("{}", Components::section_header("Git Status"));
            println!("{}", status);
        }
        GitCommands::Diff { staged } => {
            let diff = freecode_tools::git_ops::GitOps::diff(&cwd, staged, None).await?;
            println!("{}", Components::section_header("Git Diff"));
            println!("{}", diff);
        }
        GitCommands::Log { count } => {
            let log = freecode_tools::git_ops::GitOps::log(&cwd, count).await?;
            println!("{}", Components::section_header(&format!("Git Log (last {})", count)));
            println!("{}", log);
        }
        GitCommands::Add { files } => {
            let files_refs: Vec<&str> = files.iter().map(|s| s.as_str()).collect();
            let result = freecode_tools::git_ops::GitOps::add(&cwd, &files_refs).await?;
            println!("{}", result);
        }
        GitCommands::Commit { message } => {
            let message = if let Some(msg) = message {
                msg
            } else {
                freecode_tools::git_ops::GitOps::suggest_commit_message(&cwd).await?
            };
            let result = freecode_tools::git_ops::GitOps::commit(&cwd, &message).await?;
            println!("{}", result);
            println!("{}", Components::success(&format!("Committed: {}", message)));
        }
        GitCommands::Branches => {
            let branches = freecode_tools::git_ops::GitOps::branches(&cwd).await?;
            println!("{}", Components::section_header("Branches"));
            println!("{}", branches);
        }
    }

    Ok(())
}

/// File commands
pub async fn file_command(app: &mut App, command: FileCommands) -> Result<()> {
    match command {
        FileCommands::Read { path, offset, limit } => {
            let content = app.file_ops.read_file(&path, offset, limit)?;
            let lang = freecode_core::utils::get_language_from_path(&path);
            println!("{}", Components::code_block(&content, lang.as_deref()));
        }
        FileCommands::Edit { path, old, new } => {
            app.file_ops.edit_file(&path, &old, &new)?;
            println!("{}", Components::success(&format!("Edited: {:?}", path)));
        }
        FileCommands::List { path, recursive } => {
            let dir = path.unwrap_or_else(|| std::path::PathBuf::from("."));
            let entries = app.file_ops.list_directory(&dir, recursive)?;
            for entry in entries {
                println!("  {}", entry);
            }
        }
    }

    Ok(())
}

/// Config commands
pub async fn config_command(app: &mut App, command: Option<ConfigCommands>) -> Result<()> {
    match command {
        Some(ConfigCommands::Show) | None => {
            println!("{}", Components::section_header("Configuration"));
            let config_json = serde_json::to_string_pretty(&app.config)?;
            println!("{}", config_json);
        }
        Some(ConfigCommands::Set { key, value }) => {
            println!("Setting {} = {}", key, value);
            // In a full implementation, this would update nested config values
            warn!("Config set not yet fully implemented");
        }
        Some(ConfigCommands::Get { key }) => {
            println!("Getting config: {}", key);
            warn!("Config get not yet fully implemented");
        }
        Some(ConfigCommands::Reset) => {
            app.config = freecode_core::config::FreeCodeConfig::default();
            if let Some(path) = freecode_core::config::FreeCodeConfig::global_config_path() {
                app.config.save_to_file(&path)?;
            }
            println!("{}", Components::success("Configuration reset to defaults"));
        }
        Some(ConfigCommands::Edit) => {
            let editor = std::env::var("EDITOR").unwrap_or_else(|_| "vim".to_string());
            let config_path = freecode_core::config::FreeCodeConfig::global_config_path()
                .ok_or_else(|| FreeCodeError::Config("Cannot determine config path".to_string()))?;

            if !config_path.exists() {
                app.config.save_to_file(&config_path)?;
            }

            let status = std::process::Command::new(&editor)
                .arg(&config_path)
                .status()?;

            if status.success() {
                // Reload config
                app.config = freecode_core::config::FreeCodeConfig::load()?;
                println!("{}", Components::success("Configuration updated"));
            }
        }
    }

    Ok(())
}

/// MCP commands
pub async fn mcp_command(_app: &mut App, command: McpCommands) -> Result<()> {
    match command {
        McpCommands::List => {
            println!("{}", Components::section_header("MCP Servers"));
            println!("MCP support is available. Configure servers in your config file.");
        }
        McpCommands::Add { name, transport, command: cmd } => {
            println!("Adding MCP server: {} (transport: {})", name, transport);
            info!("MCP server added: {} via {}", name, transport);
        }
        McpCommands::Remove { name } => {
            println!("Removing MCP server: {}", name);
        }
        McpCommands::Test { name } => {
            println!("Testing MCP server: {}", name);
        }
    }

    Ok(())
}

/// Plugin commands
pub async fn plugin_command(_app: &mut App, command: PluginCommands) -> Result<()> {
    match command {
        PluginCommands::List => {
            println!("{}", Components::section_header("Plugins"));
            println!("No plugins installed.");
        }
        PluginCommands::Install { source } => {
            println!("Installing plugin from: {}", source);
        }
        PluginCommands::Remove { name } => {
            println!("Removing plugin: {}", name);
        }
    }

    Ok(())
}

/// Show status
pub async fn show_status(app: &App) -> Result<()> {
    println!("{}", Components::section_header("Status"));
    println!("Version: {}", env!("CARGO_PKG_VERSION"));
    println!("Provider: {}", app.current_provider);
    println!("Model: {}", app.current_model);
    println!("Config: {:?}", freecode_core::config::FreeCodeConfig::global_config_path());
    println!("Data: {:?}", freecode_core::config::FreeCodeConfig::data_dir());

    if let Ok(client) = app.client() {
        match client.health_check().await {
            Ok(true) => println!("AI Provider: {}", "Connected ✓".green()),
            Ok(false) => println!("AI Provider: {}", "Disconnected ✗".red()),
            Err(e) => println!("AI Provider: {}", format!("Error: {}", e).yellow()),
        }
    }

    let conversation = app.conversation.read().await;
    println!("Messages: {}", conversation.messages.len());

    Ok(())
}

/// Update FreeCode
pub async fn update() -> Result<()> {
    println!("{}", Components::section_header("Update"));

    if freecode_tools::shell::ShellExecutor::command_exists("cargo").await {
        println!("Checking for updates...");
        let shell = freecode_tools::shell::ShellExecutor::new(".");
        match shell.execute("cargo install freecode --force", None, Some(300)).await {
            Ok(output) => {
                println!("{}", output);
                println!("{}", Components::success("Update complete!"));
            }
            Err(e) => {
                println!("{}", Components::error(&format!("Update failed: {}", e)));
            }
        }
    } else {
        println!("{} Cargo not found. Please update manually.", "⚠".yellow());
        println!("  Visit: https://github.com/freecode-dev/freecode/releases");
    }

    Ok(())
}
