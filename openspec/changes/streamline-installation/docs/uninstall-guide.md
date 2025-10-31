# Uninstallation Guide

This guide provides comprehensive information about uninstalling the macOS MCP Server.

## 🗑️ Quick Uninstall

### Standard Uninstall
```bash
# Interactive uninstall with confirmation
macmcp uninstall

# Or run the uninstall script directly
curl -sSL https://raw.githubusercontent.com/hotaq/Rust_mcp/main/openspec/changes/streamline-installation/install-scripts/uninstall.sh | bash
```

### Automated Uninstall
```bash
# Skip confirmation prompts
macmcp uninstall --force

# Create backup before uninstalling
macmcp uninstall --backup

# Force uninstall with backup
macmcp uninstall --force --backup
```

## 📋 What Gets Removed

### Core Components
- **Server Binary**: `~/.local/bin/macos-mcp-server`
- **CLI Tool**: `~/.local/bin/macmcp`
- **Configuration Directory**: `~/.config/macmcp-server/`
- **Data Directory**: `~/.local/share/macmcp-server/`

### System Integration
- **Launch Service**: `~/Library/LaunchAgents/com.macmcp.server.plist`
- **PATH Configuration**: Shell configuration entries
- **Claude Code Integration**: MCP server configuration

### Runtime Artifacts
- **Log Files**: All server and operational logs
- **Database**: Server state and session data
- **Cache Files**: Temporary runtime data
- **PID Files**: Process identifier files

## 🔧 Uninstall Options

### Interactive Mode (Default)
```bash
macmcp uninstall
```
- Shows what components are installed
- Requests confirmation before proceeding
- Provides detailed progress information
- Shows post-uninstall instructions

### Force Mode
```bash
macmcp uninstall --force
```
- Skips all confirmation prompts
- Suitable for automated scripts
- Faster execution
- Still provides progress feedback

### Backup Mode
```bash
macmcp uninstall --backup
```
- Creates backup of configuration and important data
- Backup location: `~/macmcp-backup-YYYYMMDD-HHMMSS/`
- Preserves settings for potential restoration
- Includes Claude Code configuration

### Combined Options
```bash
macmcp uninstall --force --backup
```
- Automatic uninstall with backup creation
- Ideal for migration scenarios
- No user interaction required

## 📦 Backup Contents

When using `--backup`, the following items are preserved:

### Configuration Files
```bash
backup/
├── config/
│   ├── server.toml           # Server configuration
│   ├── security.toml         # Security policies
│   └── logging.toml          # Logging configuration
```

### Important Data
```bash
backup/
├── data/
│   ├── settings.json         # User preferences
│   ├── known_hosts.json      # Security settings
│   └── custom_rules.json     # Custom security rules
```

### Claude Code Integration
```bash
backup/
├── claude_config.json        # Claude Code MCP configuration
```

## 🔄 Restoration from Backup

### Manual Restoration
```bash
# Navigate to backup directory
cd ~/macmcp-backup-YYYYMMDD-HHMMSS

# Restore configuration
cp -r config/ ~/.config/macmcp-server/

# Restore data files
cp -r data/ ~/.local/share/macmcp-server/

# Restore Claude Code integration (if needed)
if [ -f claude_config.json ]; then
    # Manual merge required - see documentation
fi
```

### Automated Reinstallation
```bash
# After uninstalling with backup:
curl -sSL https://install.macmcp.dev | sh

# Then manually restore custom configurations from backup
```

## ⚠️ Important Notes

### Shell Restart Required
After uninstallation, you may need to:
```bash
# Restart your shell or run:
source ~/.zshrc  # or ~/.bash_profile
```

### Claude Code Restart
Claude Code must be restarted to remove MCP integration:
- Completely quit Claude Code
- Wait 10 seconds
- Restart Claude Code

### Permission Cleanup
In rare cases, you might need to manually clean up permissions:
```bash
# Remove any extended attributes
xattr -cr ~/.local/bin/ 2>/dev/null || true

# Reset file permissions if needed
chmod 755 ~/.local/bin/ 2>/dev/null || true
```

## 🔍 Troubleshooting

### Incomplete Uninstall
If some components remain:

```bash
# Check for remaining files
find ~ -name "*macmcp*" -type f 2>/dev/null

# Check for remaining processes
ps aux | grep macmcp

# Check for remaining services
launchctl list | grep macmcp
```

### Permission Denied Errors
```bash
# Use sudo for system-level cleanup (rarely needed)
sudo rm -f /Library/LaunchDaemons/com.macmcp.server.plist 2>/dev/null || true
```

### Claude Code Integration Remains
If MCP server still appears in Claude Code:

1. **Check Configuration Files**:
   ```bash
   # Look for remaining configuration
   grep -r "macos-mcp-server" ~/.config/claude/ 2>/dev/null || true
   grep -r "macos-mcp-server" ~/Library/Application\ Support/Claude/ 2>/dev/null || true
   ```

2. **Manual Cleanup**:
   ```bash
   # Edit Claude configuration files manually
   # Remove the macos-mcp-server section from mcpServers
   ```

3. **Claude Code Reset**:
   ```bash
   # Reset Claude Code configuration (last resort)
   # This will remove ALL MCP server configurations
   rm -f ~/.config/claude/claude_desktop_config.json
   rm -f ~/Library/Application\ Support/Claude/claude_desktop_config.json
   ```

## 📊 Uninstall Verification

### Verify Complete Removal
```bash
# Check binaries
ls -la ~/.local/bin/macmcp* 2>/dev/null && echo "Binaries found" || echo "Binaries removed"

# Check directories
ls -la ~/.config/macmcp-server 2>/dev/null && echo "Config found" || echo "Config removed"
ls -la ~/.local/share/macmcp-server 2>/dev/null && echo "Data found" || echo "Data removed"

# Check services
launchctl list | grep macmcp && echo "Service found" || echo "Service removed"

# Check processes
ps aux | grep macmcp && echo "Process found" || echo "Processes removed"
```

### Expected Output
After successful uninstallation, all verification commands should show "removed" status.

## 🗂️ Manual Cleanup (Advanced)

### Remove All Traces
```bash
# Remove all possible files
find ~ -name "*macmcp*" -type f -delete 2>/dev/null || true
find ~ -name "*macmcp*" -type d -delete 2>/dev/null || true

# Clean up shell history (optional)
sed -i '' '/macmcp/d' ~/.zsh_history 2>/dev/null || true
sed -i '' '/macmcp/d' ~/.bash_history 2>/dev/null || true

# Remove any remaining PATH entries
grep -v "macmcp" ~/.zshrc > ~/.zshrc.tmp && mv ~/.zshrc.tmp ~/.zshrc 2>/dev/null || true
```

## 💝 Feedback Collection

### Uninstall Survey
After uninstallation, you'll be invited to provide feedback:

```bash
# Anonymous feedback prompt
echo "Thank you for using macOS MCP Server!"
echo "Help us improve by sharing your experience:"
echo "https://forms.gle/example-feedback-form"
```

### Feedback Topics
- Reason for uninstallation
- Features used most/least
- Issues encountered
- Suggestions for improvement
- Alternative solutions adopted

### Privacy Protection
- All feedback is anonymous
- No personal data collected
- No system information transmitted
- Optional participation only

## 🆘 Getting Help

### Documentation Resources
- [Installation Guide](installation.md)
- [Troubleshooting Guide](troubleshooting.md)
- [Security Policy](security-policy.md)

### Community Support
- **GitHub Issues**: https://github.com/hotaq/Rust_mcp/issues
- **Discussions**: https://github.com/hotaq/Rust_mcp/discussions
- **Documentation**: https://github.com/hotaq/Rust_mcp/docs

### Report Issues
When reporting uninstallation issues, include:

1. **macOS Version**: `sw_vers -productVersion`
2. **Architecture**: `uname -m`
3. **Shell Type**: `echo $SHELL`
4. **Error Messages**: Full output from uninstall command
5. **Installation Method**: How it was originally installed

Example issue report:
```
macOS Version: 13.2.1
Architecture: arm64
Shell Type: /bin/zsh
Installation Method: curl install script
Error: "Permission denied when removing LaunchAgent"
```

## 📚 Additional Resources

### Alternative MCP Servers
If you're looking for alternatives:
- [Official MCP Server Directory](https://modelcontextprotocol.io/servers)
- [Community MCP Servers](https://github.com/topics/mcp-server)
- [MCP Server Development Guide](https://modelcontextprotocol.io/docs)

### Related Projects
- **Claude Code**: https://claude.ai/code
- **Model Context Protocol**: https://modelcontextprotocol.io
- **Rust MCP Ecosystem**: https://github.com/topics/rust-mcp

This uninstallation guide ensures clean removal of all macOS MCP Server components while providing options for data preservation and troubleshooting.