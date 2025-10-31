# Streamline Installation and Distribution

## Problem Statement
The current macOS MCP server requires manual compilation and setup, creating barriers to adoption. Users need an installation experience similar to modern tools like `uvx`, `pipx`, or `brew` - a single command that just works. The primary target user is Claude Code in terminal environments, requiring seamless integration and zero-friction setup.

## Current State
- Manual Rust compilation required (`cargo build --release`)
- No pre-compiled binaries available
- Complex configuration setup
- No automatic PATH integration
- No system service integration
- Claude Code integration requires manual MCP server configuration

## Desired Outcome
- Single-command installation like `curl -sSL https://install.macmcp.dev | sh`
- Pre-compiled binaries for multiple macOS architectures
- Automatic PATH and shell integration
- Zero-configuration startup with sensible defaults
- Seamless Claude Code integration
- Optional system service/daemon mode
- Auto-update capability

## Success Criteria
- New users can install and run the MCP server with one command
- Claude Code can discover and connect to the server automatically
- Installation works on Apple Silicon and Intel Macs
- Security permissions are handled gracefully during installation
- Users can uninstall cleanly if needed

## Scope
This change focuses on:
1. Build and distribution pipeline for pre-compiled binaries
2. Installation script and shell integration
3. Claude Code auto-discovery and configuration
4. System service integration options
5. Update and maintenance mechanisms

Out of scope:
- Windows/Linux support (future scope)
- GUI installer (terminal-focused)
- Package manager submissions (brew, ports, etc.)

## Dependencies
- GitHub Actions for CI/CD and binary building
- GitHub Releases for binary distribution
- Installation script development
- Claude Code MCP integration patterns
- macOS code signing considerations

## Risk Mitigation
- Code signing for binary distribution
- Security audit of installation script
- Gradual rollout with testing
- Fallback to manual installation if automated fails
- Clear documentation for troubleshooting