use freecode_core::types::ToolDefinition;
use serde_json::json;

/// Built-in tool definitions available to AI models
pub struct BuiltInTools;

impl BuiltInTools {
    /// Get all available tool definitions
    pub fn all() -> Vec<ToolDefinition> {
        vec![
            Self::read_file(),
            Self::write_file(),
            Self::edit_file(),
            Self::search_files(),
            Self::execute_command(),
            Self::list_directory(),
            Self::git_status(),
            Self::git_diff(),
            Self::read_git_log(),
            Self::http_request(),
        ]
    }

    pub fn read_file() -> ToolDefinition {
        ToolDefinition {
            name: "read_file".to_string(),
            description: "Read the contents of a file. Use this to examine code, configuration, or documentation.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "The relative or absolute path to the file to read"
                    },
                    "offset": {
                        "type": "integer",
                        "description": "Optional line offset to start reading from (1-based)",
                        "default": 1
                    },
                    "limit": {
                        "type": "integer",
                        "description": "Optional maximum number of lines to read",
                        "default": 200
                    }
                },
                "required": ["path"]
            }),
        }
    }

    pub fn write_file() -> ToolDefinition {
        ToolDefinition {
            name: "write_file".to_string(),
            description: "Write content to a file. Creates the file if it doesn't exist, overwrites if it does.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "The relative or absolute path to the file"
                    },
                    "content": {
                        "type": "string",
                        "description": "The content to write to the file"
                    }
                },
                "required": ["path", "content"]
            }),
        }
    }

    pub fn edit_file() -> ToolDefinition {
        ToolDefinition {
            name: "edit_file".to_string(),
            description: "Edit a file by replacing specific text. Use this for surgical changes.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "The path to the file to edit"
                    },
                    "old_string": {
                        "type": "string",
                        "description": "The exact text to replace (must match exactly)"
                    },
                    "new_string": {
                        "type": "string",
                        "description": "The new text to insert"
                    }
                },
                "required": ["path", "old_string", "new_string"]
            }),
        }
    }

    pub fn search_files() -> ToolDefinition {
        ToolDefinition {
            name: "search_files".to_string(),
            description: "Search for files and content within the repository using patterns.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "pattern": {
                        "type": "string",
                        "description": "Search pattern (regex or glob)"
                    },
                    "path": {
                        "type": "string",
                        "description": "Optional directory to search in",
                        "default": "."
                    },
                    "file_pattern": {
                        "type": "string",
                        "description": "Optional glob pattern to filter files (e.g., '*.rs')",
                        "default": "*"
                    }
                },
                "required": ["pattern"]
            }),
        }
    }

    pub fn execute_command() -> ToolDefinition {
        ToolDefinition {
            name: "execute_command".to_string(),
            description: "Execute a shell command. Use this to run tests, build, check git status, or other CLI operations.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "command": {
                        "type": "string",
                        "description": "The shell command to execute"
                    },
                    "cwd": {
                        "type": "string",
                        "description": "Optional working directory for the command",
                        "default": "."
                    },
                    "timeout": {
                        "type": "integer",
                        "description": "Timeout in seconds",
                        "default": 60
                    }
                },
                "required": ["command"]
            }),
        }
    }

    pub fn list_directory() -> ToolDefinition {
        ToolDefinition {
            name: "list_directory".to_string(),
            description: "List files and directories at a given path.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "path": {
                        "type": "string",
                        "description": "The directory path to list",
                        "default": "."
                    },
                    "recursive": {
                        "type": "boolean",
                        "description": "Whether to list recursively",
                        "default": false
                    }
                },
                "required": []
            }),
        }
    }

    pub fn git_status() -> ToolDefinition {
        ToolDefinition {
            name: "git_status".to_string(),
            description: "Get the current git status of the repository.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {},
                "required": []
            }),
        }
    }

    pub fn git_diff() -> ToolDefinition {
        ToolDefinition {
            name: "git_diff".to_string(),
            description: "Get the diff of changes in the repository.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "staged": {
                        "type": "boolean",
                        "description": "Show staged changes only",
                        "default": false
                    },
                    "file": {
                        "type": "string",
                        "description": "Optional specific file to diff"
                    }
                },
                "required": []
            }),
        }
    }

    pub fn read_git_log() -> ToolDefinition {
        ToolDefinition {
            name: "read_git_log".to_string(),
            description: "Read the git commit history.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "count": {
                        "type": "integer",
                        "description": "Number of commits to show",
                        "default": 10
                    }
                },
                "required": []
            }),
        }
    }

    pub fn http_request() -> ToolDefinition {
        ToolDefinition {
            name: "http_request".to_string(),
            description: "Make an HTTP request to fetch data from APIs or websites.".to_string(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "url": {
                        "type": "string",
                        "description": "The URL to request"
                    },
                    "method": {
                        "type": "string",
                        "description": "HTTP method",
                        "enum": ["GET", "POST", "PUT", "DELETE", "PATCH"],
                        "default": "GET"
                    },
                    "headers": {
                        "type": "object",
                        "description": "Optional HTTP headers",
                        "additionalProperties": { "type": "string" }
                    },
                    "body": {
                        "type": "string",
                        "description": "Optional request body"
                    }
                },
                "required": ["url"]
            }),
        }
    }
}
