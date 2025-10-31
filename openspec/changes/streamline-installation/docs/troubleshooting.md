# Troubleshooting Guide

This guide helps resolve common issues with the macOS MCP Server installation and usage.

## 🔍 Installation Issues

### Installation Script Fails

#### Problem: `curl` or `wget` not found
```bash
Error: Neither curl nor wget is required
```

**Solution**: Install a download tool:
```bash
# Install with Homebrew
brew install curl

# Or install wget
brew install wget
```

#### Problem: Permission denied during installation
```bash
Error: Permission denied
```

**Solution**: Ensure you have write permissions for installation directories:
```bash
# Check permissions
ls -la ~/.local/bin

# Create directory if needed
mkdir -p ~/.local/bin
```

#### Problem: Architecture not supported
```bash
Error: Unsupported architecture: powerpc64
```

**Solution**: The MCP server only supports Apple Silicon and Intel Macs running macOS 12.0+.

#### Problem: GitHub API rate limit
```bash
Error: Could not check for updates: API rate limit exceeded
```

**Solution**: Wait a few minutes and try again, or download manually:
```bash
# Manual download
curl -L -O https://github.com/hotaq/Rust_mcp/releases/latest/download/macos-mcp-server-aarch64-apple-darwin.tar.gz
```

## 🤖 Claude Code Integration Issues

### Claude Code Doesn't Detect Server

#### Problem: Integration not working after installation
```bash
macmcp claude status
❌ Claude Code not found
```

**Solutions**:

1. **Check Claude Code installation**:
   ```bash
   ls -la ~/Library/Application\ Support/Claude
   ls -la ~/.config/claude
   ```

2. **Restart Claude Code** completely and check again

3. **Manual configuration**:
   ```bash
   macmcp claude setup
   ```

4. **Verify server is running**:
   ```bash
   macmcp status
   macmcp start  # if not running
   ```

### Connection Test Fails

#### Problem: Server not responding to Claude Code
```bash
macmcp claude test
❌ Server is not running - run 'macmcp start' first
```

**Solutions**:

1. **Start the server**:
   ```bash
   macmcp start
   ```

2. **Check server status**:
   ```bash
   macmcp status
   ```

3. **Check logs for errors**:
   ```bash
   macmcp logs
   ```

4. **Verify configuration**:
   ```bash
   macmcp config show
   ```

## ⚙️ Server Operation Issues

### Server Won't Start

#### Problem: Server fails to start
```bash
macmcp start
Failed to start server. Check logs: ~/.local/share/macmcp-server/logs/server.log
```

**Troubleshooting Steps**:

1. **Check log files**:
   ```bash
   macmcp logs --lines 50
   ```

2. **Run diagnostics**:
   ```bash
   macmcp doctor
   ```

3. **Check configuration**:
   ```bash
   macmcp config show
   ```

4. **Reset configuration**:
   ```bash
   macmcp config reset
   ```

### Server Stops Unexpectedly

#### Problem: Server crashes or stops running
```bash
# Server was running but now shows as not running
macmcp status
Status: Not running
```

**Solutions**:

1. **Check recent logs**:
   ```bash
   macmcp logs --lines 100
   ```

2. **Check system resources**:
   ```bash
   # Check memory usage
   top -o mem

   # Check disk space
   df -h
   ```

3. **Enable system service**:
   ```bash
   macmcp enable
   ```

## 🔐 Security Issues

### Permission Denied Errors

#### Problem: "Operation not permitted" errors
```bash
Error: Permission denied
```

**Solutions**:

1. **Check file permissions**:
   ```bash
   ls -la /path/to/file
   ```

2. **Check allowed directories**:
   ```bash
   macmcp config show
   ```

3. **Run with appropriate permissions**:
   ```bash
   # The server typically runs as the current user
   # If admin access is needed, configure authorization
   ```

### Command Blocked by Security Policy

#### Problem: Command is blocked
```bash
Error: Command 'rm' is not in whitelist
```

**Solutions**:

1. **Check security configuration**:
   ```bash
   macmcp config show
   ```

2. **Use allowed commands**:
   - File operations: `ls`, `cat`, `echo`, `touch`
   - Process management: `ps`, `top`, `htop`
   - System info: `uname`, `df`, `du`

3. **Modify security policy** (advanced users):
   ```bash
   macmcp config edit
   # Edit the security policy file
   ```

## 📊 Configuration Issues

### Invalid Configuration

#### Problem: Server fails to start with configuration errors
```bash
Error: Invalid configuration: line 5
```

**Solutions**:

1. **Validate configuration**:
   ```bash
   macmcp config show
   ```

2. **Reset to defaults**:
   ```bash
   macmcp config reset
   ```

3. **Check syntax**:
   ```bash
   # Validate TOML syntax
   python3 -c "import tomllib; tomllib.load(open('config.toml'))"
   ```

### Configuration Changes Not Applied

#### Problem: Changes to configuration don't take effect
```bash
macmcp config set key value
# Configuration updated but server still uses old settings
```

**Solutions**:

1. **Restart the server**:
   ```bash
   macmcp restart
   ```

2. **Check configuration file location**:
   ```bash
   ls -la ~/.config/macmcp-server/
   ```

3. **Verify configuration is being read**:
   ```bash
   macmcp config show
   ```

## 🔄 Update Issues

### Update Fails

#### Problem: Update installation fails
```bash
macmcp update install
Failed to download binary: 404 Not Found
```

**Solutions**:

1. **Check network connection**:
   ```bash
   curl -I https://github.com/hotaq/Rust_mcp
   ```

2. **Check repository name**:
   - Verify the repository URL is correct: `hotaq/Rust_mcp`

3. **Manual installation**:
   ```bash
   # Download latest release manually
   curl -L -O https://github.com/hotaq/Rust_mcp/releases/latest/download/macos-mcp-server-aarch64-apple-darwin.tar.gz
   tar -xzf macos-mcp-server-aarch64-apple-darwin.tar.gz
   sudo mv macos-mcp-server ~/.local/bin/
   ```

### Version Detection Issues

#### Problem: Version detection fails
```bash
macmcp update check
Current version: unknown
```

**Solutions**:

1. **Check binary exists**:
   ```bash
   ls -la ~/.local/bin/macos-mcp-server
   ```

2. **Verify binary works**:
   ```bash
   ~/.local/bin/macos-mcp-server --version
   ```

3. **Reinstall if needed**:
   ```bash
   macmcp uninstall
   curl -sSL https://install.macmcp.dev | sh
   ```

## 🧹 Diagnostic Tools

### Comprehensive Diagnostics

Run the built-in diagnostic tool to identify issues:
```bash
macmcp doctor
```

This will check:
- ✅ Binary installation and functionality
- ✅ CLI wrapper availability
- ✅ Directory structure and permissions
- ✅ PATH configuration
- ✅ Server running status
- ✅ Claude Code integration
- ✅ System dependencies

### Log Analysis

View detailed logs for troubleshooting:
```bash
# Show recent logs
macmcp logs

# Follow logs in real-time
macmcp logs --follow

# Show more lines
macmcp logs --lines 200
```

### Configuration Validation

Validate your configuration:
```bash
# Show current configuration
macmcp config show

# Check configuration syntax
macmcp config edit
```

## 🆘 Getting Help

### Built-in Help
```bash
# Show all available commands
macmcp help

# Get help for specific command
macmcp <command> --help

# Show version information
macmcp version
```

### Community Support

- **GitHub Issues**: https://github.com/hotaq/Rust_mcp/issues
- **Discussions**: https://github.com/hotaq/Rust_mcp/discussions
- **Documentation**: https://github.com/hotaq/Rust_mcp/docs

## 📋 Common Error Messages

| Error Message | Cause | Solution |
|---------------|--------|----------|
| `Permission denied` | Insufficient permissions | Check file/directory permissions |
| `Command not found` | Binary not in PATH | Restart shell or add to PATH |
| `Connection refused` | Server not running or wrong port | Start server with `macmcp start` |
| `Configuration error` | Invalid config syntax | Reset config or fix syntax |
| `API rate limit` | Too many GitHub API calls | Wait and retry or download manually |

## 🔧 Advanced Troubleshooting

### Manual Server Testing
Test the server directly without the CLI:
```bash
# Start server directly
~/.local/bin/macos-mcp-server --stdio --config-dir ~/.config/macmcp-server

# Test with simple JSON-RPC message
echo '{"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}}' | ~/.local/bin/macos-mcp-server --stdio
```

### Configuration Debugging
Enable debug logging:
```bash
# Start with debug logging
~/.local/bin/macos-mcp-server --log-level debug --foreground

# Set debug level in configuration
macmcp config set logging.level debug
```

### Network Debugging
Check network connectivity if issues occur:
```bash
# Test GitHub connectivity
curl -I https://api.github.com

# Test download speed
curl -o /dev/null https://github.com/hotaq/Rust_mcp/releases/latest/download/install.sh
```

## 📞 Reporting Issues

When reporting issues, please include:

1. **macOS Version**: `sw_vers -productVersion`
2. **Architecture**: `uname -m`
3. **MCP Server Version**: `macmcp version`
4. **Error Message**: Full error output
5. **Steps Taken**: What you tried before the error occurred
6. **Logs**: Relevant log output (`macmcp logs --lines 50`)

Example issue report:
```
macOS Version: 13.2.1
Architecture: arm64
MCP Server Version: v1.0.0
Error: "Command 'rm' is not in whitelist"
Steps Taken:
1. Ran `macmcp claude setup`
2. Tried to delete a file through Claude Code
3. Got the error message

Logs:
[timestamp] [ERROR] Command validation failed: Command 'rm' is in blocked list
```

This information helps developers diagnose and resolve issues more effectively.