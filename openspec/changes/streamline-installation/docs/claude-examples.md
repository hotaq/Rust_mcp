# Claude Code Integration Examples

This guide provides practical examples of using the macOS MCP Server with Claude Code for various development and system administration tasks.

## 🚀 Getting Started

After installation, the MCP server is automatically configured and ready to use with Claude Code. The server provides secure access to macOS system capabilities through the following tools:

- **File Operations**: `file_read`, `file_write`, `file_list`, `file_delete`
- **Process Management**: `process_list`, `process_terminate`
- **System Information**: `system_info`, `network_status`

## 📁 File Operations Examples

### Reading Configuration Files

```bash
# Ask Claude to read your shell configuration
"Read my .zshrc file and show me the current aliases"
```

Claude will use the `file_read` tool to access:
```json
{
  "tool": "file_read",
  "path": "/Users/yourname/.zshrc"
}
```

### Project File Management

```bash
# List files in a project directory
"Show me all Rust source files in the current project directory"

# Read multiple files
"Read the Cargo.toml and src/main.rs files to understand the project structure"

# Create new files
"Create a new Rust file called src/utils.rs with basic utility functions"
```

### Configuration Editing

```bash
# Update application settings
"Read the config.json file and update the database connection string to use PostgreSQL"
```

## ⚙️ Process Management Examples

### System Monitoring

```bash
# Check running processes
"Show me all running Node.js processes and their memory usage"

# Find specific processes
"Find any running Docker containers and show their resource usage"
```

### Development Environment Management

```bash
# Stop development servers
"Stop all running Python development servers on port 8000"

# Check for background processes
"Are there any background compilation processes running?"
```

## 📊 System Information Examples

### Resource Monitoring

```bash
# Check system resources
"Show me current memory usage and available disk space"

# Monitor system performance
"What's my CPU usage and how long has the system been running?"
```

### Network Status

```bash
# Check network interfaces
"Show me all active network interfaces and their IP addresses"

# Troubleshoot connectivity
"Check if there are any network issues with my Wi-Fi connection"
```

## 🛠️ Development Workflow Examples

### Project Setup

```bash
# Initialize a new project
"Create a new Rust project structure with src, tests, and docs directories"

# Set up configuration
"Create a .env file with database credentials template"
```

### Code Analysis

```bash
# Analyze codebase
"Read all .rs files in the src directory and summarize the project architecture"

# Find dependencies
"Check the Cargo.toml file and list all external dependencies"
```

### Build and Deployment

```bash
# Check build artifacts
"List all files in the target/debug directory to see build outputs"

# Clean up old builds
"Remove all target directories older than 30 days"
```

## 🔍 Debugging and Troubleshooting Examples

### Log Analysis

```bash
# Read application logs
"Show me the last 50 lines from the application log file"

# Find error patterns
"Search through all .log files in the logs directory for error messages"
```

### System Diagnostics

```bash
# Check system health
"Run a system diagnostic: show memory usage, disk space, and running processes"

# Identify resource issues
"Find processes using more than 1GB of memory"
```

## 📝 Productivity Examples

### Document Management

```bash
# Organize files
"List all files in the Documents directory and group them by file type"

# Clean up downloads
"Show me files in the Downloads directory larger than 100MB"
```

### Backup and Maintenance

```bash
# Create backup scripts
"Create a shell script that backs up important configuration files"

# System cleanup
"Find and list temporary files that can be safely deleted"
```

## 🔒 Security Examples

### Security Auditing

```bash
# Check file permissions
"Show me files in my home directory with world-writable permissions"

# Monitor process activity
"List all network-connected processes and their remote addresses"
```

### Access Control

```bash
# Verify secure configurations
"Check if SSH keys have proper permissions in the .ssh directory"

# Audit login sessions
"Show currently active user sessions and login times"
```

## 🎯 Advanced Usage Patterns

### Multi-step Workflows

```bash
# Complex project setup
"1. Read the package.json file to understand dependencies
2. Create a .env.example file based on the required environment variables
3. Generate a README.md with setup instructions
4. Create a basic gitignore file for this type of project"
```

### Automated Tasks

```bash
# Periodic maintenance
"Create a maintenance script that:
- Checks disk usage
- Cleans up temporary files
- Reports on system health
- Updates a status log file"
```

### Integration with External Tools

```bash
# Workflow automation
"Read the output.json file from the data processing pipeline and create a summary report"
```

## 🚨 Security Best Practices

### Allowed Operations

The MCP server enforces strict security policies:

```bash
# ✅ ALLOWED: Reading files in user directories
"Read the configuration file at ~/.config/myapp/config.toml"

# ✅ ALLOWED: Listing directory contents
"Show me files in the /tmp directory"

# ✅ ALLOWED: System information
"What's the current CPU usage and memory availability?"
```

### Restricted Operations

```bash
# ❌ BLOCKED: System-wide modifications
"Delete files in /System directory"  # Blocked by security policy

# ❌ BLOCKED: Privileged operations
"Install system packages with sudo"   # Blocked by security policy

# ❌ BLOCKED: Dangerous commands
"Format the disk with diskutil"       # Blocked by security policy
```

## 🔧 Configuration Examples

### Custom Security Settings

```bash
# Check current security configuration
"Show me the current security policy for the MCP server"

# Modify allowed directories (if permitted)
"Add /Users/yourname/projects to the allowed directories list"
```

### Server Management

```bash
# Check server status
"Is the MCP server running and properly configured?"

# Restart server if needed
"Restart the MCP server to apply new configuration"
```

## 📚 Learning Examples

### Explore System Capabilities

```bash
# Discover available tools
"What tools are available through the MCP server?"

# Understand tool capabilities
"Show me what the system_info tool can provide"
```

### Experiment Safely

```bash
# Test file operations
"Create a test file, write some content to it, then read it back to verify"

# Practice system monitoring
"Monitor system resources for 5 minutes and report any significant changes"
```

## 🆘 Troubleshooting Integration Issues

### Connection Problems

```bash
# Test MCP connection
"Test the connection to the MCP server"

# Check server logs
"Show me the recent logs from the MCP server to diagnose issues"
```

### Permission Issues

```bash
# Verify access rights
"Check if I have permission to read files in the current directory"

# Diagnose security blocks
"Why was my file operation blocked by the security policy?"
```

## 💡 Pro Tips

1. **Start Simple**: Begin with basic file operations before moving to complex workflows
2. **Be Specific**: Provide clear paths and filenames for file operations
3. **Check Permissions**: Verify you have access to target directories before operations
4. **Use System Info**: Check system resources before intensive operations
5. **Monitor Processes**: Keep track of long-running processes you start
6. **Read Logs**: Check server logs if operations fail unexpectedly

## 🔄 Workflow Integration

### Daily Development

```bash
# Morning setup routine
"1. Check system resources
2. List running development servers
3. Show recent project files
4. Check for any error logs"
```

### Project Maintenance

```bash
# Weekly cleanup
"1. Find large files in the project
2. List old log files
3. Check for unused dependencies
4. Create a maintenance report"
```

These examples demonstrate how the macOS MCP Server enables Claude Code to perform safe, useful system operations while maintaining strict security boundaries. The server enhances your development workflow without compromising system security.