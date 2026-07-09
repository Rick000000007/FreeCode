# FreeCode Plugin Examples

This directory contains example plugins demonstrating the FreeCode Plugin SDK.

## Creating a Plugin

Plugins extend FreeCode with custom tools, commands, and providers.

### Structure

```
my-plugin/
├── manifest.json      # Plugin metadata
├── src/               # Source code
│   └── lib.rs
└── Cargo.toml
```

### manifest.json

```json
{
    "name": "my-plugin",
    "version": "1.0.0",
    "description": "My awesome plugin",
    "author": "Your Name",
    "capabilities": ["tool_provider", "command_provider"],
    "hooks": ["pre-command", "post-response"],
    "permissions": ["file-read", "http-request"]
}
```

### Example Plugin (Rust)

```rust
use freecode_plugin::{Plugin, PluginContext, PluginManifest, PluginCapability};
use freecode_core::types::ToolDefinition;

pub struct MyPlugin {
    manifest: PluginManifest,
}

impl MyPlugin {
    pub fn new() -> Self {
        Self {
            manifest: PluginManifest {
                name: "my-plugin".to_string(),
                version: "1.0.0".to_string(),
                description: "Example plugin".to_string(),
                author: "Developer".to_string(),
                capabilities: vec![
                    PluginCapability::ToolProvider,
                    PluginCapability::CommandProvider,
                ],
                hooks: vec!["pre-command".to_string()],
                permissions: vec!["file-read".to_string()],
                config_schema: None,
                homepage: None,
                repository: None,
            },
        }
    }
}

impl Plugin for MyPlugin {
    fn manifest(&self) -> &PluginManifest {
        &self.manifest
    }

    fn initialize(&mut self, ctx: PluginContext) -> Result<(), String> {
        println!("Plugin initialized for: {:?}", ctx.workspace_root);
        Ok(())
    }

    fn shutdown(&mut self) -> Result<(), String> {
        println!("Plugin shutting down");
        Ok(())
    }

    fn tools(&self) -> Vec<ToolDefinition> {
        vec![
            ToolDefinition {
                name: "my_tool".to_string(),
                description: "An example tool".to_string(),
                parameters: serde_json::json!({
                    "type": "object",
                    "properties": {
                        "input": {
                            "type": "string",
                            "description": "Input to process"
                        }
                    }
                }),
            }
        ]
    }

    fn handle_command(&self, command: &str, args: &[String]) -> Result<String, String> {
        match command {
            "hello" => Ok("Hello from my plugin!".to_string()),
            _ => Err(format!("Unknown command: {}", command)),
        }
    }
}
```

### Installing a Plugin

```bash
# From a directory
freecode plugin install ./my-plugin

# From a git repository
freecode plugin install https://github.com/user/my-plugin
```

## Available Capabilities

- `tool_provider` - Provide custom tools for AI to use
- `command_provider` - Add custom slash commands
- `context_provider` - Inject context into conversations
- `renderer` - Custom output rendering
- `theme` - Custom color themes
- `provider` - Custom AI providers
- `hook` - Lifecycle hooks

## Lifecycle Hooks

- `pre-command` - Before processing a command
- `post-command` - After processing a command
- `pre-response` - Before sending AI response
- `post-response` - After receiving AI response
- `pre-tool` - Before executing a tool
- `post-tool` - After executing a tool
