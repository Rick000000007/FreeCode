mod app;
mod commands;
mod interactive;

use clap::{Parser, Subcommand};
use colored::Colorize;
use freecode_telemetry::crash_recovery;
use tracing::{error, info, warn};

/// FreeCode - Your AI Coding Assistant
#[derive(Parser)]
#[command(name = "freecode")]
#[command(about = "A universal AI-powered coding assistant for the terminal")]
#[command(version)]
#[command(propagate_version = true)]
struct Cli {
    /// Configuration file path
    #[arg(short, long, global = true)]
    config: Option<std::path::PathBuf>,

    /// AI provider to use
    #[arg(short, long, global = true, env = "FREECODE_PROVIDER")]
    provider: Option<String>,

    /// AI model to use
    #[arg(short, long, global = true, env = "FREECODE_MODEL")]
    model: Option<String>,

    /// API key for the provider
    #[arg(long, global = true, env = "FREECODE_API_KEY")]
    api_key: Option<String>,

    /// Base URL for the provider
    #[arg(long, global = true, env = "FREECODE_BASE_URL")]
    base_url: Option<String>,

    /// Log level
    #[arg(long, global = true, env = "FREECODE_LOG_LEVEL", default_value = "info")]
    log_level: String,

    /// Disable interactive features
    #[arg(long, global = true)]
    no_interactive: bool,

    /// Disable streaming responses
    #[arg(long, global = true)]
    no_stream: bool,

    /// Enable debug mode
    #[arg(long, global = true)]
    debug: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Start interactive chat mode
    Chat {
        /// Initial message to send
        message: Option<String>,
    },

    /// Start agent mode for autonomous task execution
    Agent {
        /// Task description
        task: String,
    },

    /// Send a single message and exit
    Ask {
        /// Message to send
        message: String,

        /// Output format
        #[arg(short, long, value_enum, default_value = "text")]
        format: OutputFormat,
    },

    /// List available AI models
    Models {
        /// Filter by provider
        #[arg(short, long)]
        provider: Option<String>,
    },

    /// Switch AI model
    Switch {
        /// Model to switch to (provider/model or just model)
        model: String,
    },

    /// Repository operations
    Repo {
        #[command(subcommand)]
        command: RepoCommands,
    },

    /// Git operations
    Git {
        #[command(subcommand)]
        command: GitCommands,
    },

    /// File operations
    File {
        #[command(subcommand)]
        command: FileCommands,
    },

    /// Configure FreeCode
    Config {
        #[command(subcommand)]
        command: Option<ConfigCommands>,
    },

    /// Manage MCP servers
    Mcp {
        #[command(subcommand)]
        command: McpCommands,
    },

    /// Plugin management
    Plugin {
        #[command(subcommand)]
        command: PluginCommands,
    },

    /// Check system status
    Status,

    /// Update FreeCode
    Update,

    /// Show help information
    Help,
}

#[derive(Subcommand)]
enum RepoCommands {
    /// Analyze repository structure
    Analyze,
    /// Search repository contents
    Search {
        /// Search pattern
        pattern: String,
    },
    /// Show repository health
    Health,
    /// Detect project info
    Info,
}

#[derive(Subcommand)]
enum GitCommands {
    /// Show git status
    Status,
    /// Show git diff
    Diff {
        /// Show staged changes
        #[arg(short, long)]
        staged: bool,
    },
    /// Show commit history
    Log {
        /// Number of commits
        #[arg(short, long, default_value = "10")]
        count: usize,
    },
    /// Stage files
    Add {
        /// Files to stage
        files: Vec<String>,
    },
    /// Commit changes
    Commit {
        /// Commit message (auto-generated if not provided)
        message: Option<String>,
    },
    /// Show branches
    Branches,
}

#[derive(Subcommand)]
enum FileCommands {
    /// Read a file
    Read {
        /// File path
        path: std::path::PathBuf,
        /// Start line
        #[arg(short, long)]
        offset: Option<usize>,
        /// Max lines
        #[arg(short, long)]
        limit: Option<usize>,
    },
    /// Edit a file
    Edit {
        /// File path
        path: std::path::PathBuf,
        /// Text to replace
        #[arg(short, long)]
        old: String,
        /// New text
        #[arg(short, long)]
        new: String,
    },
    /// List directory contents
    List {
        /// Directory path
        path: Option<std::path::PathBuf>,
        /// Recursive listing
        #[arg(short, long)]
        recursive: bool,
    },
}

#[derive(Subcommand)]
enum ConfigCommands {
    /// Show current configuration
    Show,
    /// Set a configuration value
    Set {
        /// Key path (e.g., ui.theme)
        key: String,
        /// Value
        value: String,
    },
    /// Get a configuration value
    Get {
        /// Key path
        key: String,
    },
    /// Reset configuration to defaults
    Reset,
    /// Open configuration in editor
    Edit,
}

#[derive(Subcommand)]
enum McpCommands {
    /// List MCP servers
    List,
    /// Add an MCP server
    Add {
        /// Server name
        name: String,
        /// Transport type (stdio or sse)
        #[arg(short, long, default_value = "stdio")]
        transport: String,
        /// Command or URL
        command: String,
    },
    /// Remove an MCP server
    Remove {
        /// Server name
        name: String,
    },
    /// Test MCP server connection
    Test {
        /// Server name
        name: String,
    },
}

#[derive(Subcommand)]
enum PluginCommands {
    /// List installed plugins
    List,
    /// Install a plugin
    Install {
        /// Plugin source (path, url, or name)
        source: String,
    },
    /// Remove a plugin
    Remove {
        /// Plugin name
        name: String,
    },
}

#[derive(Clone, Copy, Debug, clap::ValueEnum)]
enum OutputFormat {
    Text,
    Json,
    Markdown,
}

#[tokio::main]
async fn main() {
    // Install crash recovery hook
    crash_recovery::install_panic_hook();

    let cli = Cli::parse();

    // Initialize telemetry
    freecode_telemetry::init_telemetry(
        &cli.log_level,
        None,
        false,
    );

    info!("FreeCode starting...");

    // Check for previous crashes
    let crashes = crash_recovery::check_previous_crashes();
    if !crashes.is_empty() {
        eprintln!("{}", format!("⚠ Found {} previous crash reports in {}", 
            crashes.len(),
            freecode_core::config::FreeCodeConfig::data_dir()
                .map(|d| d.join("crashes").display().to_string())
                .unwrap_or_else(|| "~/.local/share/freecode/crashes".to_string())
        ).yellow());
    }

    // Load configuration
    let config = match freecode_core::config::FreeCodeConfig::load() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{}", format!("Warning: Failed to load config: {}", e).yellow());
            freecode_core::config::FreeCodeConfig::default()
        }
    };

    // Build the app
    let mut app = match app::App::new(config).await {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{}", format!("Error: {}", e.user_message()).red());
            std::process::exit(1);
        }
    };

    // Override config with CLI args
    if let Some(provider) = cli.provider {
        app.config.default_provider = provider;
    }
    if let Some(model) = &cli.model {
        if let Some(provider) = app.config.providers.get_mut(&app.config.default_provider) {
            provider.default_model = Some(model.clone());
        }
    }
    if let Some(api_key) = &cli.api_key {
        if let Some(provider) = app.config.providers.get_mut(&app.config.default_provider) {
            provider.api_key = Some(api_key.clone());
        }
    }
    if let Some(base_url) = &cli.base_url {
        if let Some(provider) = app.config.providers.get_mut(&app.config.default_provider) {
            provider.base_url = Some(base_url.clone());
        }
    }

    // Execute command
    let result = match cli.command {
        Some(Commands::Chat { message }) => {
            if cli.no_interactive {
                eprintln!("{}", "Error: --no-interactive cannot be used with chat mode".red());
                std::process::exit(1);
            }
            interactive::run_interactive(app, message).await
        }
        Some(Commands::Agent { task }) => {
            commands::run_agent(&mut app, &task).await
        }
        Some(Commands::Ask { message, format }) => {
            commands::ask(&mut app, &message, format).await
        }
        Some(Commands::Models { provider }) => {
            commands::list_models(&mut app, provider).await
        }
        Some(Commands::Switch { model }) => {
            commands::switch_model(&mut app, &model).await
        }
        Some(Commands::Repo { command }) => {
            commands::repo_command(&mut app, command).await
        }
        Some(Commands::Git { command }) => {
            commands::git_command(&mut app, command).await
        }
        Some(Commands::File { command }) => {
            commands::file_command(&mut app, command).await
        }
        Some(Commands::Config { command }) => {
            commands::config_command(&mut app, command).await
        }
        Some(Commands::Mcp { command }) => {
            commands::mcp_command(&mut app, command).await
        }
        Some(Commands::Plugin { command }) => {
            commands::plugin_command(&mut app, command).await
        }
        Some(Commands::Status) => {
            commands::show_status(&app).await
        }
        Some(Commands::Update) => {
            commands::update().await
        }
        Some(Commands::Help) | None => {
            if cli.no_interactive {
                print_help();
                Ok(())
            } else {
                interactive::run_interactive(app, None).await
            }
        }
    };

    if let Err(e) = result {
        eprintln!("{}", format!("✗ Error: {}", e.user_message()).red());
        std::process::exit(1);
    }
}

fn print_help() {
    println!("{}", freecode_ui::components::Components::welcome_banner(env!("CARGO_PKG_VERSION")));
    println!("{}", freecode_ui::components::Components::help());
}
