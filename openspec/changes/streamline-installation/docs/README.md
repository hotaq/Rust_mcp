# macOS MCP Server

A secure Model Context Protocol (MCP) server for macOS that enables AI assistants like Claude Code to safely execute system commands with comprehensive security validation and audit capabilities.

## 🚀 Quick Start

### One-Command Installation and Setup
```bash
curl -sSL https://install.macmcp.dev | sh
```

### Complete Setup with Single Command
After installation, configure everything in one go:
```bash
macmcp setup                    # Complete setup: server + Claude Code
macmcp setup --no-claude        # Setup without Claude Code integration
macmcp setup --force            # Force setup even if already installed
```

### Manual Installation
```bash
# Download and run installer
curl -L -O https://github.com/hotaq/Rust_mcp/releases/latest/download/install.sh
chmod +x install.sh
./install.sh
```

## ✅ What It Does

The macOS MCP Server provides AI assistants with secure access to macOS system capabilities:

- **🔒 Secure Command Execution**: All commands pass through comprehensive security validation
- **📁 File Operations**: Read, write, list, and delete files with proper authorization
- **⚙️ Process Management**: Monitor and manage running processes safely
- **📊 System Information**: Access memory, disk, and CPU information
- **🔍 Network Status**: Basic network interface monitoring
- **📊 Audit Logging**: Complete audit trail of all operations

## 🤖 Claude Code Integration

### Automatic Setup
The installer automatically configures Claude Code integration:

1. **Detects Claude Code installation**
2. **Configures MCP server connection**
3. **Validates the connection**
4. **Provides status monitoring**

### Manual Setup
```bash
macmcp claude setup    # Set up Claude Code integration
macmcp claude status   # Check integration status
macmcp claude test     # Test connection
```

## 🎛️ Usage Examples

### Server Management
```bash
# Start the server
macmcp start

# Check server status
macmcp status

# View logs
macmcp logs

# Stop the server
macmcp stop

# Restart the server
macmcp restart
```

### Configuration
```bash
# Show current configuration
macmcp config show

# Set configuration value
macmcp config set key value

# Edit configuration file
macmcp config edit

# Reset to defaults
macmcp config reset
```

### Diagnostics
```bash
# Run comprehensive diagnostics
macmcp doctor

# Check for updates
macmcp update check

# Install updates
macmcp update install

# Show version
macmcp version
```

### System Service
```bash
# Enable auto-start at login
macmcp enable

# Disable auto-start
macmcp disable
```

## 🔒 Security Features

### Command Validation
- **Whitelist/Blacklist**: Only allowed commands can be executed
- **Argument Sanitization**: All inputs are validated and sanitized
- **Risk Assessment**: Commands are classified by risk level
- **Authorization**: High-risk operations require explicit approval

### File System Security
- **Directory Restrictions**: Access limited to approved directories
- **Path Traversal Prevention**: Blocks attempts to access parent directories
- **Permission Validation**: Respects macOS file permissions

### Audit Logging
- **Comprehensive Logging**: All operations are logged with full context
- **Security Events**: Security violations and blocked attempts are logged
- **Client Tracking**: Operations are tracked per client session

## 📋 System Requirements

- **macOS**: 12.0 (Monterey) or later
- **Architecture**: Apple Silicon (M1/M2) or Intel Mac
- **Tools**: curl or wget (for installation and updates)
- **Optional**: jq (for enhanced JSON operations)

## 🔧 Configuration

### Default Locations
- **Binary**: `~/.local/bin/macos-mcp-server`
- **CLI**: `~/.local/bin/macmcp`
- **Configuration**: `~/.config/macmcp-server/`
- **Data**: `~/.local/share/macmcp-server/`
- **Logs**: `~/.local/share/maccp-server/logs/`

### Configuration Options
```toml
# Security settings
[security]
enable_sandbox = true
allowed_directories = ["/tmp", "/Users"]
blocked_commands = ["rm", "sudo", "shutdown"]

# Server settings
[server]
listen_address = "127.0.0.1:8080"
max_concurrent_clients = 5
command_timeout_seconds = 30

# Logging settings
[logging]
level = "info"
file_path = "~/.local/share/macmcp-server/logs/server.log"
max_file_size = "10MB"
```

## 🚦 Available Tools

### File Operations
- `file_read` - Read file contents with security validation
- `file_write` - Write content to files
- `file_list` - List directory contents
- `file_delete` - Delete files and directories

### Process Management
- `process_list` - List running processes with resource usage
- `process_terminate` - Terminate processes with authorization

### System Information
- `system_info` - Get system information (memory, CPU, uptime)
- `network_status` - Network interface information

## 🔄 Updates

### Automatic Updates
```bash
# Check for updates
macmcp update check

# Install updates
macmcp update install
```

The update system:
- Checks GitHub releases for new versions
- Downloads and verifies updates
- Preserves user configuration
- Handles server restart automatically

## 🗑️ Uninstallation

### Clean Uninstall
```bash
macmcp uninstall
```

The uninstaller removes:
- All binaries and configuration files
- System service configuration
- Claude Code integration
- Log files and data
- PATH configuration changes

## 🆘 Troubleshooting

### Common Issues

#### Server Won't Start
```bash
macmcp doctor
```

#### Claude Code Integration Issues
```bash
macmcp claude status
macmcp claude test
```

#### Permission Issues
```bash
# Check if directory is allowed
ls -la /path/to/directory

# Check security configuration
macmcp config show
```

### Getting Help

```bash
# Show all available commands
macmcp help

# Get help for specific command
macmcp <command> --help

# Run diagnostics
macmcp doctor
```

## 📖 Documentation

- [Installation Guide](installation.md)
- [Configuration Guide](configuration.md)
- [Claude Code Integration](claude-integration.md)
- [Security Policy](security.md)
- [Troubleshooting](troubleshooting.md)
- [API Reference](api.md)

## 🤝 Contributing

We welcome contributions! Please see our [Contributing Guide](../CONTRIBUTING.md) for details.

### Development Setup
```bash
# Clone repository
git clone https://github.com/hotaq/Rust_mcp.git
cd Rust_mcp

# Install Rust dependencies
cargo build

# Run tests
cargo test

# Run in development mode
cargo run --bin macos-mcp-server --foreground
```

## 📄 License

This project is licensed under the MIT License - see the [LICENSE](../LICENSE) file for details.

## 🔗 Links

- **Repository**: https://github.com/hotaq/Rust_mcp
- **Issues**: https://github.com/hotaq/Rust_mcp/issues
- **Releases**: https://github.com/hotaq/Rust_mcp/releases
- **Documentation**: https://github.com/hotaq/Rust_mcp/docs

## 🙋‍♂️ Acknowledgments

- Built with ❤️ for the macOS and AI community
- Inspired by the Model Context Protocol specification
- Security patterns informed by macOS best practices
- CLI design inspired by modern developer tools