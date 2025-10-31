# Installation and Distribution Design

## Architecture Overview

### Installation Flow
```
User runs: curl -sSL https://install.macmcp.dev | sh
    ↓
Download and execute installation script
    ↓
Detect macOS version and architecture
    ↓
Download appropriate binary from GitHub Releases
    ↓
Install to ~/.local/bin/macmcp-server
    ↓
Add to PATH (create/modify shell config)
    ↓
Configure Claude Code integration
    ↓
Start MCP server or install as service
    ↓
Verify installation and provide next steps
```

### Binary Distribution Strategy
- **GitHub Actions**: Automated builds for each commit/tag
- **Multi-architecture**: Universal binaries for Apple Silicon + Intel
- **Code Signing**: macOS Developer ID for trusted installation
- **Release Structure**: Versioned releases with checksums
- **CDN Distribution**: Fast global download via GitHub Releases

### Directory Structure
```
~/.local/share/macmcp-server/          # Installation directory
├── bin/                               # Executables
│   ├── macmcp-server                  # Main server binary
│   └── macmcp                         # CLI wrapper
├── config/                            # Configuration files
│   ├── default.toml                   # Default configuration
│   └── claude-code.json               # Claude Code integration
├── data/                              # Runtime data
│   ├── logs/                          # Log files
│   └── db/                            # SQLite database
└── services/                          # System service files
    └── com.macmcp.server.plist       # launchd service
```

## Security Considerations

### Installation Security
- **Script Verification**: SHA256 checksums for all downloads
- **Code Signing**: Developer ID signed binaries prevent tampering
- **Permission Model**: Minimal required permissions, explicit consent
- **Sandboxing**: Restricted file system access by default
- **Audit Trail**: Complete installation logging for security review

### Runtime Security
- **User Isolation**: Per-user installations, no system-wide changes
- **Network Restrictions**: No network access unless explicitly enabled
- **Command Validation**: Existing security model preserved
- **Privilege Escalation**: Explicit authorization prompts for admin operations

## Claude Code Integration

### Auto-Discovery Mechanism
1. **Standard Locations**: Check known paths for MCP server binaries
2. **Configuration Files**: Read Claude Code MCP configuration
3. **Environment Variables**: Support `MACMCP_SERVER_PATH` override
4. **Bonjour/mDNS**: Local network discovery (optional)
5. **Manual Registration**: Fallback to explicit configuration

### Configuration Strategy
```json
{
  "mcpServers": {
    "macos-mcp-server": {
      "command": "~/.local/bin/macmcp-server",
      "args": ["--stdio", "--auto-config"],
      "env": {
        "MACMCP_CONFIG_DIR": "~/.config/macmcp-server"
      }
    }
  }
}
```

## Update Mechanism

### Update Detection
- **Version Check**: Compare local vs latest release on startup
- **Notification**: Non-intrusive update notifications
- **Auto-Update**: Optional automatic background updates
- **Rollback**: Ability to revert to previous version

### Update Flow
```
Check for updates on startup (configurable frequency)
    ↓
If update available, notify user
    ↓
Download new binary in background
    ↓
Verify signature and checksum
    ↓
Stop running server
    ↓
Replace binary
    ↓
Restart server with new version
    ↓
Update configuration if needed
```

## Installation Script Design

### Script Features
- **Multi-shell Support**: Bash, Zsh, Fish compatibility
- **Error Handling**: Graceful failure with helpful messages
- **Rollback**: Automatic cleanup on installation failure
- **Interactive Mode**: Prompts for configuration options
- **Silent Mode**: Non-interactive installation for scripts

### Script Structure
```bash
#!/bin/bash
# 1. Environment detection and validation
# 2. Architecture and OS version detection
# 3. Download latest binary from GitHub releases
# 4. Verify checksum and signature
# 5. Install to user directory
# 6. Update shell configuration
# 7. Configure Claude Code integration
# 8. Start server or install service
# 9. Run post-installation verification
# 10. Provide usage instructions
```

## System Service Integration

### Launchd Service
```xml
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.macmcp.server</string>
    <key>ProgramArguments</key>
    <array>
        <string>/Users/user/.local/bin/macmcp-server</string>
        <string>--service</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
    <key>StandardOutPath</key>
    <string>/Users/user/.local/share/macmcp-server/logs/server.log</string>
    <key>StandardErrorPath</key>
    <string>/Users/user/.local/share/macmcp-server/logs/server.error.log</string>
</dict>
</plist>
```

## Configuration Management

### Default Configuration Strategy
- **Zero-config**: Works out of the box with secure defaults
- **Progressive Disclosure**: Advanced options available when needed
- **Environment Overrides**: Environment variables for customization
- **Profile Support**: Multiple configuration profiles for different use cases
- **Validation**: Configuration validation with helpful error messages

### Configuration Hierarchy
1. **Built-in Defaults**: Secure baseline configuration
2. **System Config**: `/etc/macmcp-server/config.toml` (admin)
3. **User Config**: `~/.config/macmcp-server/config.toml`
4. **Environment Variables**: `MACMCP_*` overrides
5. **Command Line Flags**: Runtime overrides

## Error Handling and Recovery

### Installation Error Recovery
- **Partial Installation Cleanup**: Remove incomplete installations
- **Rollback Capability**: Restore previous state on failure
- **Diagnostic Information**: Collect logs for troubleshooting
- **Alternative Methods**: Fallback to manual installation instructions

### Runtime Error Recovery
- **Graceful Degradation**: Continue operation with reduced functionality
- **Automatic Restart**: Restart server on crashes (service mode)
- **Configuration Repair**: Auto-fix common configuration issues
- **Fallback Modes**: Safe mode with limited functionality