# FreeCode Architecture

## Overview

FreeCode is built as a Rust workspace with multiple specialized crates. This document describes the architecture, design decisions, and component interactions.

## Design Principles

1. **Modularity** - Each crate has a single, well-defined responsibility
2. **Extensibility** - Plugin SDK and provider abstraction allow easy extension
3. **Performance** - Async throughout, lazy loading, efficient streaming
4. **Security** - Defense in depth with multiple layers of protection
5. **Cross-Platform** - Minimal platform-specific code

## Crate Architecture

```
┌─────────────────────────────────────────┐
│           freecode (binary)             │
│  CLI parsing, command routing, main()   │
└─────────────────────────────────────────┘
                    │
    ┌───────────────┼───────────────┐
    ▼               ▼               ▼
┌─────────┐  ┌──────────┐  ┌───────────┐
│freecode-│  │freecode- │  │freecode-  │
│agent    │  │tools     │  │mcp        │
│(planning│  │(tool exec│  │(MCP client│
│& exec)  │  │& registry│  │& transport│
└────┬────┘  └────┬─────┘  └─────┬─────┘
     │            │              │
     └────────────┼──────────────┘
                  ▼
          ┌──────────────┐
          │ freecode-ai  │
          │ (providers,  │
          │  streaming)  │
          └──────┬───────┘
                 │
          ┌──────┴──────┐
          ▼             ▼
    ┌──────────┐  ┌──────────┐
    │freecode- │  │freecode- │
    │core      │  │repo      │
    │(types,   │  │(analysis │
    │ config)  │  │& detect) │
    └──────────┘  └──────────┘
         │
         ▼
    ┌──────────┐  ┌──────────┐
    │freecode- │  │freecode- │
    │ui        │  │telemetry │
    │(render)  │  │(logging) │
    └──────────┘  └──────────┘
```

## Data Flow

### Chat Message Flow

```
User Input
    │
    ▼
┌──────────────┐
│  CLI Parser  │
└──────┬───────┘
       │
       ▼
┌──────────────┐
│   App State  │
│  (conversation│
│   context)   │
└──────┬───────┘
       │
       ▼
┌──────────────┐
│  AI Provider │
│ (with tools) │
└──────┬───────┘
       │ Stream / Complete
       ▼
┌──────────────┐
│  Tool Calls  │
│  (if any)    │
└──────┬───────┘
       │
       ▼
┌──────────────┐
│ Tool Executor│
└──────┬───────┘
       │ Results
       ▼
┌──────────────┐
│   Response   │
│   Rendering  │
└──────┬───────┘
       │
       ▼
  Terminal Output
```

### Agent Execution Flow

```
User Task
    │
    ▼
┌──────────────┐
│   Planner    │
│  (decompose  │
│   task)      │
└──────┬───────┘
       │
       ▼
┌──────────────┐
│ Agent Engine │
│ (iteration   │
│  loop)       │
└──────┬───────┘
       │
  ┌────┴────┐
  ▼         ▼
AI Call  Tool Exec
  │         │
  └────┬────┘
       │
       ▼
  (repeat until done)
       │
       ▼
┌──────────────┐
│   Final      │
│   Result     │
└──────────────┘
```

## Provider Abstraction

The AI provider layer uses a trait-based abstraction that allows any OpenAI-compatible, Anthropic-compatible, or custom API to be integrated with minimal code.

### Adding a New Provider

1. Create a new provider struct implementing the `AiClient` trait
2. Register it in the `ProviderFactory`
3. Add configuration defaults in `FreeCodeConfig`

Example:

```rust
pub struct MyProvider {
    config: ProviderConfig,
    client: reqwest::Client,
}

#[async_trait::async_trait]
impl AiClient for MyProvider {
    fn name(&self) -> &str { "myprovider" }
    async fn complete(&self, options: CompletionOptions) -> Result<CompletionResponse> { ... }
    async fn stream(&self, options: CompletionOptions) -> Result<BoxStream<'static, Result<StreamChunk>>> { ... }
    async fn list_models(&self) -> Result<Vec<ModelInfo>> { ... }
}
```

## Security Architecture

### Layers

1. **Input Validation** - All paths are canonicalized and checked against workspace bounds
2. **Permission System** - Destructive operations require explicit approval
3. **Secret Masking** - Regex-based detection of API keys, tokens, passwords
4. **Audit Logging** - All tool executions logged with structured events
5. **Sandboxing** - Shell commands validated against allowlists/blocklists

### Secret Detection Patterns

- API keys (`api_key=...`)
- Bearer tokens (`Bearer ...`)
- Private keys (`-----BEGIN PRIVATE KEY-----`)
- Passwords in URLs (`user:pass@host`)
- GitHub tokens (`ghp_...`)
- AWS access keys (`AKIA...`)

## Context Management

FreeCode uses a sliding window approach for conversation context:

1. Messages are tracked with estimated token counts
2. When approaching the context limit, older messages are summarized
3. System prompts and recent messages are always preserved
4. Tool results are included in context for continuity

## Error Handling

All errors use the `FreeCodeError` type which provides:

- Structured error variants for each subsystem
- User-friendly error messages
- Retryable error detection
- Severity classification

## Testing Strategy

- **Unit tests** - Per-crate, test individual components
- **Integration tests** - Test crate interactions
- **E2E tests** - Full CLI workflows with mock providers
- **Benchmarks** - Performance-critical paths
