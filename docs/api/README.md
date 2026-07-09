# FreeCode API Documentation

## Overview

FreeCode is organized as a Rust workspace with multiple crates. Each crate provides a focused API for different aspects of the system.

## Crate APIs

### freecode-core

Core types and utilities used by all other crates.

```rust
use freecode_core::*;

// Error handling
let result: Result<String> = Ok("hello".to_string());

// Configuration
let config = config::FreeCodeConfig::load()?;

// Types
let msg = types::Message {
    id: types::MessageId("123".to_string()),
    role: types::MessageRole::User,
    content: types::MessageContent::Text("Hello".to_string()),
    timestamp: chrono::Utc::now(),
    metadata: Default::default(),
    model: None,
    usage: None,
};

// Context management
let mut ctx = context::ContextWindow::new(128000);
ctx.add_message(msg);

// Security
let masker = security::SecretMasker::new();
let safe = masker.mask("api_key=secret123");
```

### freecode-ai

AI provider abstraction for interacting with various LLM APIs.

```rust
use freecode_ai::*;

// Create a provider
let config = ProviderConfig { ... };
let client = providers::ProviderFactory::create(
    ProviderType::Anthropic,
    config
)?;

// Send a message
let options = CompletionOptions::new("claude-sonnet-4")
    .with_messages(vec![msg])
    .with_tools(tools)
    .build();

let response = client.complete(options).await?;

// Stream responses
let mut stream = client.stream(options).await?;
while let Some(chunk) = stream.next().await {
    print!("{}", chunk?.delta);
}
```

### freecode-agent

Autonomous agent engine for multi-step task execution.

```rust
use freecode_agent::*;

let engine = AgentEngine::new(client, tool_registry, 128000);
let result = engine.run("Refactor the auth module", None).await?;
println!("{}", result.response);
```

### freecode-tools

Tool framework and built-in tool implementations.

```rust
use freecode_tools::*;

// File operations
let file_ops = file_ops::FileOps::new("./workspace");
let content = file_ops.read_file("src/main.rs", None, None)?;
file_ops.write_file("new.txt", "Hello")?;

// Shell execution
let shell = shell::ShellExecutor::new(".");
let output = shell.execute("cargo test", None, Some(60)).await?;

// Git operations
let status = git_ops::GitOps::status(std::path::Path::new(".")).await?;

// Search
let results = search::SearchEngine::search_contents(path, "pattern", None, 50)?;
```

### freecode-repo

Repository analysis and intelligence.

```rust
use freecode_repo::*;

let analyzer = RepoAnalyzer::new("./my-project");
let health = analyzer.analyze().await?;
let ctx = analyzer.detect_workspace();
```

### freecode-ui

Terminal UI components.

```rust
use freecode_ui::*;

// Markdown rendering
let renderer = MarkdownRenderer::new();
let output = renderer.render("# Hello\n\nWorld", 80);

// Syntax highlighting
let highlighter = SyntaxHighlighter::new();
let code = highlighter.highlight("fn main() {}", "rust");

// Components
println!("{}", Components::welcome_banner("0.1.0"));
println!("{}", Components::section_header("Title"));
```

### freecode-mcp

MCP client for connecting to MCP servers.

```rust
use freecode_mcp::*;

// stdio transport
let transport = Box::new(StdioTransport::new(
    "npx",
    vec!["-y", "@modelcontextprotocol/server-filesystem", "/path/to/dir"]
));

let mut client = McpClient::new("filesystem", transport);
client.initialize().await?;

// List and call tools
for tool in client.get_tools() {
    println!("Tool: {}", tool.name);
}

let result = client.call_tool("read_file", json!({"path": "test.txt"})).await?;
```

### freecode-plugin

Plugin SDK for extending FreeCode.

```rust
use freecode_plugin::*;

// Create a plugin
struct MyPlugin {
    manifest: PluginManifest,
}

impl Plugin for MyPlugin {
    fn manifest(&self) -> &PluginManifest { &self.manifest }
    fn initialize(&mut self, ctx: PluginContext) -> Result<(), String> { Ok(()) }
    fn shutdown(&mut self) -> Result<(), String> { Ok(()) }
}

// Load plugins
let mut loader = PluginLoader::new();
loader.load_all(&PluginContext::new(".")).await?;
```
