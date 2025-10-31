## Why
Create a Rust-based Model Context Protocol (MCP) server that enables Claude Code and other AI assistants to safely execute macOS system commands. This provides AI assistants with controlled access to system-level operations while maintaining security boundaries and audit capabilities.

## What Changes
- Implement a new MCP server from scratch in Rust
- Add support for Claude Code, Codex, and Factory Droid integration
- Create secure command execution framework with validation and authorization
- Implement comprehensive audit logging for all operations
- Add tool registration for common macOS commands (file operations, process management, system info)
- **BREAKING**: This is a new project that will establish the core architecture

## Impact
- Affected specs: None yet (this is the foundational capability)
- Affected code: All new codebase - will create the entire MCP server implementation
- External dependencies: MCP SDK, Rust async runtime, macOS security frameworks