# Security Policy

## Supported Versions

| Version | Supported          |
| ------- | ------------------ |
| 0.1.x   | :white_check_mark: |

## Reporting a Vulnerability

We take security seriously. If you discover a security vulnerability within FreeCode, please report it responsibly.

### How to Report

1. **Do not** open a public issue for security vulnerabilities
2. Email security reports to: security@freecode.dev
3. Include a detailed description of the vulnerability
4. Include steps to reproduce if possible
5. Include potential impact assessment

### Response Timeline

- **Acknowledgment**: Within 48 hours
- **Initial Assessment**: Within 7 days
- **Fix and Release**: Within 30 days (critical), 90 days (non-critical)

### Security Features

FreeCode implements the following security measures:

- **Secret Masking**: Automatic detection and masking of API keys, tokens, and passwords
- **Secure Credential Storage**: Platform-native keychain/keyring integration
- **Permission Prompts**: Interactive approval for destructive operations
- **Audit Logging**: Comprehensive logging of all tool executions
- **Sandboxed Execution**: Controlled shell command execution with allowlists
- **Safe File Operations**: Validation and backups before file modifications

### Security Best Practices

1. Keep your API keys in environment variables or secure credential storage
2. Review all suggested code changes before applying them
3. Use the permission system to control tool access
4. Regularly update to the latest version
5. Report any suspicious behavior immediately

## Security Architecture

See [docs/architecture/security.md](docs/architecture/security.md) for detailed security architecture documentation.
