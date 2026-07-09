# Contributing to FreeCode

Thank you for your interest in contributing to FreeCode! This document provides guidelines and instructions for contributing.

## Code of Conduct

This project adheres to a code of conduct. By participating, you are expected to uphold this code:

- Be respectful and inclusive
- Welcome newcomers and help them learn
- Focus on constructive feedback
- Respect different viewpoints and experiences

## How to Contribute

### Reporting Bugs

1. Check if the bug has already been reported in [Issues](https://github.com/freecode-dev/freecode/issues)
2. If not, create a new issue using the bug report template
3. Include as much detail as possible (OS, version, steps to reproduce)

### Suggesting Features

1. Check if the feature has already been suggested
2. Create a new issue using the feature request template
3. Describe the feature and its use case clearly

### Contributing Code

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/my-feature`)
3. Make your changes
4. Add tests for your changes
5. Run the test suite (`cargo test --workspace`)
6. Ensure code formatting (`cargo fmt`)
7. Run clippy (`cargo clippy`)
8. Commit with clear messages
9. Push and create a Pull Request

## Development Setup

### Prerequisites

- Rust 1.82+ (install via [rustup](https://rustup.rs))
- Git

### Building

```bash
git clone https://github.com/freecode-dev/freecode.git
cd freecode
cargo build
```

### Testing

```bash
# Run all tests
cargo test --workspace

# Run tests for a specific crate
cargo test -p freecode-core

# Run with output
cargo test --workspace -- --nocapture

# Run benchmarks
cargo bench
```

### Code Style

- Follow the Rust style guidelines
- Run `cargo fmt` before committing
- Address all clippy warnings
- Write doc comments for public APIs
- Add examples in documentation where helpful

## Project Structure

```
FreeCode/
├── crates/           # Workspace crates
├── docs/             # Documentation
├── tests/            # Integration and E2E tests
├── scripts/          # Utility scripts
└── .github/          # GitHub templates and workflows
```

## Commit Messages

Use clear, descriptive commit messages:

- `feat: Add new provider support`
- `fix: Correct token counting in streaming`
- `docs: Update installation instructions`
- `refactor: Simplify error handling`
- `test: Add tests for git operations`
- `chore: Update dependencies`

## Pull Request Process

1. Update documentation if needed
2. Add an entry to CHANGELOG.md
3. Ensure CI passes
4. Request review from maintainers
5. Address review feedback
6. Squash commits if requested

## Adding a New AI Provider

1. Create a new file in `crates/freecode-ai/src/providers/`
2. Implement the `AiClient` trait
3. Register in `ProviderFactory`
4. Add default config in `FreeCodeConfig`
5. Add tests
6. Update documentation

## Adding a New Tool

1. Implement the `Tool` trait in `crates/freecode-tools/src/`
2. Register in `ToolRegistry` initialization
3. Add tests
4. Update documentation

## Questions?

Feel free to ask questions in:
- [GitHub Discussions](https://github.com/freecode-dev/freecode/discussions)
- [Discord](https://discord.gg/freecode)

Thank you for contributing!
