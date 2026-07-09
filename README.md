# FreeCode

A production-grade, universal AI-powered coding assistant CLI. FreeCode brings the power of modern AI models to your terminal with autonomous agent capabilities, intelligent tool use, and deep repository understanding.

[![CI](https://github.com/freecode-dev/freecode/actions/workflows/ci.yml/badge.svg)](https://github.com/freecode-dev/freecode/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Rust Version](https://img.shields.io/badge/rust-1.82%2B-blue.svg)](https://www.rust-lang.org)

## Features

- **Universal AI Support** - Works with OpenAI, Anthropic Claude, Google Gemini, Ollama, OpenRouter, and any OpenAI-compatible API
- **Autonomous Agent Mode** - Multi-step task execution with planning, reasoning, and tool orchestration
- **Rich Terminal UI** - Beautiful markdown rendering, syntax highlighting, and progress indicators
- **Streaming Responses** - Real-time token streaming for a smooth interactive experience
- **Tool Framework** - Built-in tools for file operations, shell execution, git management, and code search
- **Repository Intelligence** - Automatic language detection, architecture analysis, and project understanding
- **Full MCP Support** - Native Model Context Protocol client with stdio and SSE transports
- **Plugin SDK** - Extensible architecture for custom tools, providers, and commands
- **Cross-Platform** - Works on Linux, macOS, Windows, and Android (Termux)
- **Offline Capable** - Full functionality with local models via Ollama
- **Security First** - Secret masking, permission prompts, audit logging, and sandboxed execution

## Quick Start

### Installation

```bash
# Using cargo (recommended)
cargo install freecode

# From source
git clone https://github.com/freecode-dev/freecode.git
cd freecode
cargo build --release
```

### Configuration

Set your API key:

```bash
# For Anthropic (default)
export FREECODE_API_KEY="your-api-key"

# Or add to your shell config (~/.bashrc, ~/.zshrc, etc.)
echo 'export FREECODE_API_KEY="your-api-key"' >> ~/.bashrc
```

Or use the config file at `~/.config/freecode/config.toml`:

```toml
default_provider = "anthropic"

[providers.anthropic]
api_key = "your-api-key"
base_url = "https://api.anthropic.com"
default_model = "claude-sonnet-4-20250514"

[providers.openai]
api_key = "your-openai-key"
base_url = "https://api.openai.com"
default_model = "gpt-4.1"

[providers.ollama]
base_url = "http://localhost:11434"
default_model = "qwen3:latest"
```

### Usage

```bash
# Interactive chat mode
freecode

# Or with an initial message
freecode chat "Explain this codebase to me"

# Ask a single question
freecode ask "How do I implement a binary search tree in Rust?"

# Agent mode for complex tasks
freecode agent "Refactor the auth module to use JWT tokens"

# List available models
freecode models

# Switch models
freecode switch openai/gpt-4.1

# Git operations
freecode git status
freecode git diff --staged
freecode git commit  # Auto-generates commit message

# File operations
freecode file read src/main.rs
freecode file list --recursive

# Repository analysis
freecode repo analyze
freecode repo search "fn main"
```

### Interactive Commands

When in interactive mode, you can use slash commands:

| Command | Description |
|---------|-------------|
| `/help` | Show available commands |
| `/exit` | Exit FreeCode |
| `/clear` | Clear conversation history |
| `/model <name>` | Switch AI model |
| `/provider <name>` | Switch AI provider |
| `/models` | List available models |
| `/tools` | List available tools |
| `/agent` | Toggle agent mode |
| `/status` | Show session status |
| `/save <file>` | Save conversation |
| `/diff` | Show git diff |
| `/commit` | Generate and commit |

## Supported AI Providers

| Provider | Streaming | Tools | Vision | Local |
|----------|-----------|-------|--------|-------|
| Anthropic Claude | Yes | Yes | Yes | No |
| OpenAI | Yes | Yes | Yes | No |
| Google Gemini | Yes | Yes | Yes | No |
| Ollama | Yes | Yes | No | Yes |
| OpenRouter | Yes | Yes | Varies | No |
| LocalAI | Yes | Yes | No | Yes |
| vLLM | Yes | Yes | No | Yes |
| LM Studio | Yes | Yes | No | Yes |
| LiteLLM | Yes | Yes | Varies | No |
| KoboldCpp | Yes | No | No | Yes |
| MCP Servers | Yes | Yes | Varies | Varies |

## Supported Models

### Cloud Models
- Anthropic: Claude Sonnet 4, Claude Opus 4, Claude Haiku 4
- OpenAI: GPT-4.1, GPT-4.1 Mini, GPT-4.1 Nano, o3
- Google: Gemini 2.5 Flash, Gemini 2.5 Pro

### Local Models (via Ollama)
- Qwen 3, Qwen 2.5
- DeepSeek V3, DeepSeek R1
- Llama 3.3, Llama 3.2
- Mistral, Mixtral, Codestral
- Gemma 3
- Phi 4
- And any GGUF model

## Architecture

```
FreeCode/
├── crates/
│   ├── freecode/          # Main CLI binary
│   ├── freecode-core/     # Core types, config, errors, utils
│   ├── freecode-ai/       # AI provider abstraction
│   ├── freecode-agent/    # Autonomous agent engine
│   ├── freecode-tools/    # Tool framework and built-in tools
│   ├── freecode-repo/     # Repository intelligence
│   ├── freecode-ui/       # Terminal UI components
│   ├── freecode-mcp/      # MCP client implementation
│   ├── freecode-plugin/   # Plugin SDK
│   └── freecode-telemetry/# Logging and crash recovery
├── docs/                  # Documentation
├── plugins/              # Example plugins
├── tests/                # Test suites
└── scripts/              # Build and utility scripts
```

See [docs/architecture/README.md](docs/architecture/README.md) for detailed architecture documentation.

## Development

### Prerequisites

- Rust 1.82+ (install via [rustup](https://rustup.rs/))
- Git

### Building

```bash
# Debug build
cargo build

# Release build (optimized)
cargo build --release

# Run tests
cargo test --workspace

# Run with specific features
cargo run --features telemetry
```

### Project Structure

Each crate in the workspace is independently versioned and can be used standalone:

- **freecode-core**: Foundation types, error handling, configuration, security utilities
- **freecode-ai**: Provider abstraction layer with streaming support
- **freecode-agent**: Autonomous execution engine with planning
- **freecode-tools**: File operations, shell execution, git integration, search
- **freecode-repo**: Repository analysis and language detection
- **freecode-ui**: Markdown rendering, syntax highlighting, terminal components
- **freecode-mcp**: Full MCP client with stdio and SSE transports
- **freecode-plugin**: Plugin SDK for extensions
- **freecode-telemetry**: Structured logging and crash recovery

### Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Make your changes
4. Run tests (`cargo test --workspace`)
5. Commit your changes (`git commit -m 'Add amazing feature'`)
6. Push to the branch (`git push origin feature/amazing-feature`)
7. Open a Pull Request

See [CONTRIBUTING.md](CONTRIBUTING.md) for detailed guidelines.

## Security

FreeCode implements comprehensive security measures:

- **Secret Masking**: Automatic detection and masking of API keys, tokens, and passwords in all output
- **Permission System**: Interactive prompts for destructive operations
- **Path Validation**: Prevents directory traversal attacks
- **Audit Logging**: All tool executions are logged for accountability
- **Sandboxed Execution**: Shell commands are validated against allowlists
- **Safe Defaults**: Conservative defaults for all security-sensitive operations

See [SECURITY.md](SECURITY.md) for our security policy.

## Performance

- **Fast Startup**: Lazy loading of components and providers
- **Efficient Streaming**: Async token-by-token rendering
- **Context Window Management**: Automatic compression and summarization
- **Parallel Tool Execution**: Independent tools run concurrently
- **Minimal Memory**: Streaming responses don't buffer full content
- **Connection Pooling**: Reused HTTP connections for API calls

## License

FreeCode is licensed under the MIT License. See [LICENSE](LICENSE) for details.

## Acknowledgments

FreeCode is built with these amazing Rust crates:

- [tokio](https://tokio.rs/) - Async runtime
- [ratatui](https://github.com/ratatui-org/ratatui) - Terminal UI framework
- [crossterm](https://github.com/crossterm-rs/crossterm) - Cross-platform terminal control
- [clap](https://github.com/clap-rs/clap) - Command-line parser
- [reqwest](https://github.com/seanmonstar/reqwest) - HTTP client
- [serde](https://github.com/serde-rs/serde) - Serialization framework
- [syntect](https://github.com/trishume/syntect) - Syntax highlighting
- [pulldown-cmark](https://github.com/raphlinus/pulldown-cmark) - Markdown parsing

## Community

- [GitHub Discussions](https://github.com/freecode-dev/freecode/discussions)
- [Discord](https://discord.gg/freecode)
- [Twitter/X](https://twitter.com/freecodedev)

---

Made with ❤️ by the FreeCode contributors
