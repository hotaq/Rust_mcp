# Project Context

## Purpose
The `rust_mcp` project is a Rust-based implementation of the Model Context Protocol (MCP) server for macOS command automation. The project aims to provide a secure, high-performance bridge between AI assistants and macOS system commands, enabling safe automation of system-level tasks while maintaining strict security boundaries and audit capabilities.

### Key Goals:
- Create a robust MCP server that exposes macOS-specific capabilities to AI assistants
- Implement comprehensive security controls for command execution
- Provide clear audit logging and monitoring for all operations
- Maintain compatibility with the MCP specification and Claude Desktop
- Optimize for performance and resource efficiency on macOS platforms

## Tech Stack
- **Rust**: Core implementation language for safety and performance
- **Tokio**: Asynchronous runtime for concurrent command handling
- **Serde**: JSON serialization/deserialization for MCP protocol messages
- **Clap**: Command-line argument parsing and configuration
- **Tracing**: Structured logging and observability
- **Security frameworks**: macOS-specific security frameworks (Security, Authorization Services)
- **MCP Protocol**: Model Context Protocol specification compliance

## Project Conventions

### Code Style
- Follow Rust standard formatting (`rustfmt`)
- Use `cargo clippy` for linting and code quality
- Prefer explicit error handling with `Result<T, E>` types
- Use snake_case for variables and functions, PascalCase for types
- Document all public APIs with comprehensive rustdoc comments
- Include comprehensive error messages with context
- Use `async/await` patterns consistently for I/O operations

### Architecture Patterns
- **Layered Architecture**: Clear separation between protocol handling, command execution, and security layers
- **Command Pattern**: Encapsulate system commands as executable objects with validation
- **Security-by-Design**: All operations must pass through security validation before execution
- **Event-Driven Logging**: Comprehensive audit trail for all operations
- **Resource Management**: Strict ownership and lifecycle management for system resources

### Testing Strategy
- **Unit Tests**: Comprehensive coverage of core logic and security validations
- **Integration Tests**: End-to-end testing of MCP protocol compliance
- **Security Tests**: Adversarial testing of security boundaries and input validation
- **Property-Based Testing**: Use `proptest` for edge case discovery
- **Mock System Commands**: Isolate tests from actual system operations where possible
- **Performance Benchmarks**: Validate latency and resource usage constraints

### Git Workflow
- **Main Branch**: `main` contains stable, production-ready code
- **Feature Branches**: Use `feature/` prefix for new capabilities
- **Commit Format**: Conventional commits with type(scope): description
- **Pull Requests**: Required for all changes, must include tests and documentation
- **Code Review**: All changes require at least one approval
- **Automated Checks**: CI pipeline must pass before merge

## Domain Context

### MCP Protocol Knowledge
AI assistants working on this project should understand:
- Model Context Protocol specification and message types
- Tool registration and capability discovery patterns
- Request/response lifecycle and error handling
- Security considerations for external tool integration

### macOS System Integration
- macOS security model and sandboxing requirements
- Authorization Services and permission handling
- Common system commands and their security implications
- File system permissions and access controls
- Process management and resource monitoring

### Security Requirements
- Command whitelist/blacklist management
- Input sanitization and validation patterns
- Audit logging and compliance requirements
- Privilege escalation controls and monitoring

## Important Constraints

### Security Constraints
- No arbitrary code execution without explicit validation
- All file operations must be scoped to approved directories
- Network access must be explicitly authorized and monitored
- Sensitive data must never appear in logs or error messages

### Performance Constraints
- Command execution timeout: 30 seconds maximum
- Memory usage: Under 100MB for typical operations
- Concurrent command limit: Maximum 5 simultaneous operations
- Response latency: Under 100ms for protocol operations

### Platform Constraints
- macOS 12.0 (Monterey) minimum requirement
- Apple Silicon (M1/M2) and Intel support
- No third-party runtime dependencies
- System integration via native macOS frameworks only

## External Dependencies

### System Dependencies
- macOS Authorization Services framework
- macOS Security framework
- Standard Unix command-line tools
- PowerShell for Windows compatibility (future scope)

### Protocol Dependencies
- Model Context Protocol specification
- JSON-RPC 2.0 for message transport
- WebSocket or stdio transport layer

### Development Dependencies
- Rust toolchain (stable channel)
- cargo for package management
- GitHub Actions for CI/CD
- CodeQL for security scanning
