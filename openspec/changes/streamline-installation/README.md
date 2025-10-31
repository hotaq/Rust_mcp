# Streamline Installation and Distribution Proposal

## 🎯 Overview

This proposal aims to make the macOS MCP server as easy to install as modern tools like `uvx`, `pipx`, or `brew`, with Claude Code as the primary terminal agent integration target.

## 📋 Current State vs. Desired State

### Current State ❌
- Manual Rust compilation required
- No pre-compiled binaries
- Complex configuration setup
- Manual Claude Code integration
- No automatic startup or service management

### Desired State ✅
- Single command installation: `curl -sSL https://install.macmcp.dev | sh`
- Pre-compiled binaries for all Mac architectures
- Zero-configuration startup with secure defaults
- Automatic Claude Code integration
- Optional system service with auto-startup

## 🏗️ Key Features

### 1. One-Command Installation
```bash
curl -sSL https://install.macmcp.dev | sh
```
- Automatic architecture detection (Apple Silicon + Intel)
- Binary verification with checksums and code signing
- PATH integration and shell completion
- Claude Code auto-configuration

### 2. Unified CLI Interface
```bash
macmcp --version          # Version and status
macmcp status             # Server health and connections
macmcp claude setup       # Claude Code integration
macmcp start|stop|restart # Service management
macmcp config show        # Configuration management
macmcp doctor             # Diagnostic checks
macmcp update install     # Update management
```

### 3. Claude Code Integration
- Automatic discovery and configuration
- Connection testing and validation
- Tool registration and capability advertising
- Troubleshooting and error recovery

### 4. System Service Integration
- Optional launchd service for auto-startup
- Proper log rotation and maintenance
- Status monitoring and health checks
- Graceful service management

## 🔒 Security Considerations

- **Code Signing**: All binaries signed with macOS Developer ID
- **Checksum Verification**: SHA256 verification for all downloads
- **Minimal Permissions**: User-level installation, no system-wide changes
- **Security Defaults**: All security features enabled by default
- **Audit Trail**: Complete installation and operation logging

## 📊 Proposed Architecture

```
User runs installation script
    ↓
GitHub Releases → Pre-compiled binaries
    ↓
~/.local/bin/macmcp-server (main binary)
~/.local/bin/macmcp (CLI wrapper)
    ↓
Automatic Claude Code configuration
    ↓
Optional system service installation
    ↓
Zero-config startup with secure defaults
```

## 🚀 Implementation Plan

### Phase 1: Build & Distribution Infrastructure
- GitHub Actions for multi-architecture builds
- Automated releases with code signing
- Installation script development

### Phase 2: Claude Code Integration
- Auto-discovery mechanisms
- Configuration management
- Connection validation

### Phase 3: System Integration
- Service management
- Configuration wizard
- Update mechanisms

### Phase 4: Polish & Documentation
- Shell completion
- Interactive mode
- Comprehensive docs

## 📝 Success Criteria

- ✅ New users can install and run with one command
- ✅ Claude Code auto-discovers and connects seamlessly
- ✅ Works on both Apple Silicon and Intel Macs
- ✅ Security permissions handled gracefully
- ✅ Clean uninstallation available

## 🤔 Questions for Clarification

1. **Domain Name**: Do you have a preference for the installation domain (e.g., `install.macmcp.dev`, `get.macmcp.com`)?

2. **Code Signing**: Do you have access to an Apple Developer account for code signing certificates?

3. **Update Frequency**: How often should the system check for updates (daily, weekly, on-demand)?

4. **Default Behavior**: Should the server start automatically after installation, or require explicit user action?

5. **Package Managers**: Should we also target Homebrew or other package managers, or focus solely on the direct installation method?

## 📁 Next Steps

1. Review and approve the proposal
2. Set up GitHub Actions for automated builds
3. Develop the installation script
4. Implement Claude Code integration
5. Test across different macOS versions and architectures
6. Release version 1.0 with streamlined installation

---

**Proposal ID**: `streamline-installation`
**Status**: Ready for review and approval
**Files**: `proposal.md`, `design.md`, `tasks.md`, `specs/`, `README.md`