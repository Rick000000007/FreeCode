# FreeCode User Guide

## Installation

### Prerequisites

- Rust 1.82+ (for building from source)
- An API key from your preferred AI provider

### Install from crates.io

```bash
cargo install freecode
```

### Install from source

```bash
git clone https://github.com/freecode-dev/freecode.git
cd freecode
cargo build --release
sudo cp target/release/freecode /usr/local/bin/
```

## Configuration

### Quick Setup

Set your API key as an environment variable:

```bash
export FREECODE_API_KEY="your-api-key-here"
```

### Configuration File

Create `~/.config/freecode/config.toml`:

```toml
default_provider = "anthropic"

[providers.anthropic]
api_key = "sk-ant-..."
default_model = "claude-sonnet-4-20250514"

[session]
max_history = 1000
auto_save = true

[ui]
syntax_highlighting = true
streaming = true
theme = ""

[security]
confirm_shell_commands = true
confirm_file_writes = true
mask_secrets = true
```

### Using Ollama (Local Models)

```toml
default_provider = "ollama"

[providers.ollama]
base_url = "http://localhost:11434"
default_model = "qwen3:latest"
```

Start Ollama:
```bash
ollama run qwen3:latest
```

## Basic Usage

### Interactive Mode

```bash
freecode
```

This starts an interactive chat session. Type your messages and press Enter.

### Single Questions

```bash
freecode ask "How do I sort a vector in Rust?"
```

### Agent Mode

For complex multi-step tasks:

```bash
freecode agent "Add error handling to all API endpoints in src/api/"
```

### Model Switching

```bash
# List available models
freecode models

# Switch model
freecode switch openai/gpt-4.1
freecode switch anthropic/claude-opus-4
freecode switch ollama/deepseek-v3:latest
```

## Slash Commands

In interactive mode, use these commands:

| Command | Description |
|---------|-------------|
| `/help` | Show help |
| `/exit` | Quit FreeCode |
| `/clear` | Clear conversation |
| `/model <name>` | Switch model |
| `/provider <name>` | Switch provider |
| `/models` | List models |
| `/tools` | List tools |
| `/agent` | Toggle agent mode |
| `/status` | Show status |
| `/save <file>` | Save chat |
| `/diff` | Git diff |
| `/commit` | Auto-commit |

## Repository Operations

### Analysis

```bash
freecode repo analyze       # Full repository analysis
freecode repo info          # Project info
freecode repo health        # Repository health check
```

### Search

```bash
freecode repo search "pattern"     # Search files
freecode repo search "fn main"     # Find functions
```

## Git Operations

```bash
freecode git status         # Git status
freecode git diff           # Show diff
freecode git log -n 20      # Show commits
freecode git add file.txt   # Stage files
freecode git commit         # Auto-generate message and commit
freecode git branches       # List branches
```

## File Operations

```bash
freecode file read src/main.rs              # Read file
freecode file read src/main.rs -o 10 -l 20  # Read lines 10-30
freecode file edit path -o "old" -n "new"   # Edit file
freecode file list                          # List directory
freecode file list --recursive              # List recursively
```

## Tips and Tricks

### Using with Pipes

```bash
# Send file content to FreeCode
cat error.log | freecode ask "What does this error mean?"

# Get explanation of code
freecode ask "Explain this code: $(cat main.rs)"
```

### Multi-line Input

In interactive mode, paste multi-line code directly. FreeCode handles it automatically.

### Context Management

FreeCode automatically manages conversation context:

- Old messages are summarized when approaching token limits
- Repository context is automatically included
- Tool results are preserved in context

### Keyboard Shortcuts

- `Ctrl+C` - Cancel current operation
- `Ctrl+D` - Exit (EOF)
- `Tab` - Autocomplete commands
- `Up/Down` - Command history

## Troubleshooting

### Connection Issues

```bash
# Test provider connectivity
freecode status

# Check with verbose logging
RUST_LOG=debug freecode ask "test"
```

### Model Not Found

```bash
# List available models
freecode models --provider ollama

# Pull model in Ollama
ollama pull qwen3:latest
```

### High Token Usage

- Use `/clear` to reset context
- Be specific in your questions
- Use agent mode for complex multi-step tasks

## Advanced

### Custom Providers

Add any OpenAI-compatible API:

```toml
[providers.myprovider]
api_key = "key"
base_url = "https://api.example.com"
default_model = "model-name"
```

### MCP Servers

Configure MCP servers in config:

```toml
[[mcp.servers]]
name = "filesystem"
transport = "stdio"
command = "npx"
args = ["-y", "@modelcontextprotocol/server-filesystem", "/workspace"]
```

### Environment Variables

| Variable | Description |
|----------|-------------|
| `FREECODE_PROVIDER` | Default provider |
| `FREECODE_MODEL` | Default model |
| `FREECODE_API_KEY` | API key |
| `FREECODE_BASE_URL` | Provider base URL |
| `FREECODE_LOG_LEVEL` | Log level (debug/info/warn/error) |
| `RUST_LOG` | Rust logging |
| `EDITOR` | Editor for `/config edit` |
