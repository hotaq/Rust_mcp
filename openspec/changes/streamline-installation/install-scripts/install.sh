#!/bin/bash

# macOS MCP Server Installation Script
# Usage: curl -sSL https://install.macmcp.dev | sh

set -euo pipefail

# Configuration
REPO="macos-mcp-server"
OWNER="yourusername"  # TODO: Update with actual GitHub username
INSTALL_DIR="$HOME/.local/bin"
CONFIG_DIR="$HOME/.config/macmcp-server"
DATA_DIR="$HOME/.local/share/macmcp-server"
SERVICE_NAME="com.macmcp.server"

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Logging functions
log_info() {
    echo -e "${BLUE}[INFO]${NC} $1"
}

log_success() {
    echo -e "${GREEN}[SUCCESS]${NC} $1"
}

log_warning() {
    echo -e "${YELLOW}[WARNING]${NC} $1"
}

log_error() {
    echo -e "${RED}[ERROR]${NC} $1"
}

# Detect architecture
detect_architecture() {
    local arch=$(uname -m)
    case $arch in
        x86_64)
            echo "x86_64-apple-darwin"
            ;;
        arm64)
            echo "aarch64-apple-darwin"
            ;;
        *)
            log_error "Unsupported architecture: $arch"
            exit 1
            ;;
    esac
}

# Detect macOS version
detect_macos_version() {
    local version=$(sw_vers -productVersion)
    echo "$version"
}

# Check minimum macOS version (12.0)
check_macos_version() {
    local version=$(detect_macos_version)
    local major=$(echo "$version" | cut -d. -f1)

    if [ "$major" -lt 12 ]; then
        log_error "macOS 12.0 (Monterey) or later is required. Found: $version"
        exit 1
    fi
}

# Get latest release version
get_latest_version() {
    log_info "Fetching latest release information..."
    local api_url="https://api.github.com/repos/$OWNER/$REPO/releases/latest"

    if command -v curl >/dev/null 2>&1; then
        curl -s "$api_url" | grep '"tag_name":' | sed -E 's/.*"([^"]+)".*/\1/'
    elif command -v wget >/dev/null 2>&1; then
        wget -qO- "$api_url" | grep '"tag_name":' | sed -E 's/.*"([^"]+)".*/\1/'
    else
        log_error "Neither curl nor wget is available"
        exit 1
    fi
}

# Download and verify binary
download_binary() {
    local version="$1"
    local arch="$2"
    local binary_name="macos-mcp-server-$arch"
    local tarball="${binary_name}.tar.gz"
    local checksum_file="${tarball}.sha256"

    local download_url="https://github.com/$OWNER/$REPO/releases/download/$version/$tarball"
    local checksum_url="https://github.com/$OWNER/$REPO/releases/download/$version/$checksum_file"

    log_info "Downloading macOS MCP Server $version for $arch..."

    # Create temporary directory
    local temp_dir=$(mktemp -d)
    trap "rm -rf $temp_dir" EXIT

    # Download tarball
    if command -v curl >/dev/null 2>&1; then
        curl -L -o "$temp_dir/$tarball" "$download_url"
        curl -L -o "$temp_dir/$checksum_file" "$checksum_url"
    elif command -v wget >/dev/null 2>&1; then
        wget -O "$temp_dir/$tarball" "$download_url"
        wget -O "$temp_dir/$checksum_file" "$checksum_url"
    else
        log_error "Neither curl nor wget is available"
        exit 1
    fi

    # Verify checksum
    log_info "Verifying file integrity..."
    cd "$temp_dir"
    if command -v sha256sum >/dev/null 2>&1; then
        sha256sum -c "$checksum_file"
    elif command -v shasum >/dev/null 2>&1; then
        shasum -a 256 -c "$checksum_file"
    else
        log_warning "Cannot verify checksum - no checksum tool available"
    fi

    # Extract
    log_info "Extracting files..."
    tar -xzf "$tarball"

    # Move binary to installation directory
    mkdir -p "$INSTALL_DIR"
    mv "macos-mcp-server" "$INSTALL_DIR/"

    # Create CLI wrapper
    create_cli_wrapper

    log_success "Binary installed to $INSTALL_DIR"
}

# Create CLI wrapper
create_cli_wrapper() {
    local wrapper="$INSTALL_DIR/macmcp"
    cat > "$wrapper" << 'EOF'
#!/bin/bash

# macOS MCP Server CLI Wrapper

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SERVER_BIN="$SCRIPT_DIR/macos-mcp-server"
CONFIG_DIR="$HOME/.config/macmcp-server"
DATA_DIR="$HOME/.local/share/macmcp-server"

# Ensure directories exist
mkdir -p "$CONFIG_DIR" "$DATA_DIR"

# Function to show help
show_help() {
    cat << HELP
macOS MCP Server CLI

Usage: macmcp <command> [options]

Commands:
    setup           🚀 Complete setup: Install, start server, and configure Claude Code
    status          Show server status and connections
    start           Start the MCP server
    stop            Stop the MCP server
    restart         Restart the MCP server
    enable          Enable auto-start at login
    disable         Disable auto-start at login
    config          Configuration management
    claude          Claude Code integration
    doctor          Run diagnostic checks
    update          Check for and install updates
    logs            Show recent logs
    uninstall       Remove macOS MCP Server
    version         Show version information
    help            Show this help message

🎯 Quick Start:
    macmcp setup                    Complete setup in one command
    macmcp setup --no-claude        Setup without Claude Code integration
    macmcp setup --force            Force setup even if already installed

Configuration Management:
    macmcp config show              Show current configuration
    macmcp config set <key> <value> Set configuration value
    macmcp config edit             Edit configuration file

Claude Code Integration:
    macmcp claude setup             Set up Claude Code integration
    macmcp claude test              Test Claude Code connection
    macmcp claude status            Show Claude Code integration status

For more information, visit: https://github.com/yourusername/macos-mcp-server
HELP
}

# Function to detect shell
detect_shell() {
    if [ -n "${ZSH_VERSION:-}" ]; then
        echo "zsh"
    elif [ -n "${BASH_VERSION:-}" ]; then
        echo "bash"
    elif [ -n "${FISH_VERSION:-}" ]; then
        echo "fish"
    else
        echo "unknown"
    fi
}

# Function to get shell config file
get_shell_config() {
    local shell=$(detect_shell)
    case $shell in
        zsh)
            echo "$HOME/.zshrc"
            ;;
        bash)
            if [ -f "$HOME/.bash_profile" ]; then
                echo "$HOME/.bash_profile"
            else
                echo "$HOME/.bashrc"
            fi
            ;;
        fish)
            echo "$HOME/.config/fish/config.fish"
            ;;
        *)
            echo ""
            ;;
    esac
}

# Function to check if server is running
is_server_running() {
    pgrep -f "macos-mcp-server" >/dev/null 2>&1
}

# Function to start server
start_server() {
    if is_server_running; then
        echo "Server is already running"
        return 0
    fi

    echo "Starting macOS MCP Server..."
    nohup "$SERVER_BIN" --stdio --config-dir "$CONFIG_DIR" > "$DATA_DIR/logs/server.log" 2>&1 &

    # Wait a moment and check if it started
    sleep 2
    if is_server_running; then
        echo "Server started successfully"
    else
        echo "Failed to start server. Check logs: $DATA_DIR/logs/server.log"
        return 1
    fi
}

# Function to stop server
stop_server() {
    if ! is_server_running; then
        echo "Server is not running"
        return 0
    fi

    echo "Stopping macOS MCP Server..."
    pkill -f "macos-mcp-server"

    # Wait a moment and check if it stopped
    sleep 2
    if ! is_server_running; then
        echo "Server stopped successfully"
    else
        echo "Failed to stop server"
        return 1
    fi
}

# Function to show status
show_status() {
    echo "macOS MCP Server Status:"
    echo "=========================="

    if is_server_running; then
        echo "Status: Running"
        echo "PID: $(pgrep -f 'macos-mcp-server')"
    else
        echo "Status: Not running"
    fi

    echo "Binary: $SERVER_BIN"
    echo "Config: $CONFIG_DIR"
    echo "Data: $DATA_DIR"

    if [ -f "$CONFIG_DIR/config.toml" ]; then
        echo "Configuration: Present"
    else
        echo "Configuration: Not found (will use defaults)"
    fi
}

# Function to setup Claude Code integration
setup_claude() {
    echo "Setting up Claude Code integration..."

    # Detect Claude Code config directory
    local claude_config=""
    if [ -d "$HOME/.config/claude" ]; then
        claude_config="$HOME/.config/claude"
    elif [ -d "$HOME/Library/Application Support/Claude" ]; then
        claude_config="$HOME/Library/Application Support/Claude"
    else
        echo "Claude Code configuration directory not found"
        echo "Please install Claude Code first"
        return 1
    fi

    # Create MCP server configuration
    local mcp_config="$claude_config/claude_desktop_config.json"
    local temp_config=$(mktemp)

    # Read existing config or create new one
    if [ -f "$mcp_config" ]; then
        jq '.mcpServers."macos-mcp-server" = {
            "command": "'"$SERVER_BIN"'",
            "args": ["--stdio", "--config-dir", "'"$CONFIG_DIR"'"],
            "env": {
                "MACMCP_CONFIG_DIR": "'"$CONFIG_DIR"'"
            }
        }' "$mcp_config" > "$temp_config"
    else
        cat > "$temp_config" << JSON
{
    "mcpServers": {
        "macos-mcp-server": {
            "command": "$SERVER_BIN",
            "args": ["--stdio", "--config-dir", "$CONFIG_DIR"],
            "env": {
                "MACMCP_CONFIG_DIR": "$CONFIG_DIR"
            }
        }
    }
}
JSON
    fi

    # Replace the config file
    mv "$temp_config" "$mcp_config"

    echo "Claude Code integration configured"
    echo "Please restart Claude Code for changes to take effect"
}

# Function to run diagnostic checks
run_doctor() {
    echo "Running diagnostic checks..."
    echo "==========================="

    # Check binary
    if [ -f "$SERVER_BIN" ]; then
        echo "✓ Binary found at $SERVER_BIN"
        echo "  Version: $("$SERVER_BIN" --version 2>/dev/null || echo "Unknown")"
    else
        echo "✗ Binary not found"
    fi

    # Check directories
    if [ -d "$CONFIG_DIR" ]; then
        echo "✓ Configuration directory: $CONFIG_DIR"
    else
        echo "✗ Configuration directory not found"
    fi

    if [ -d "$DATA_DIR" ]; then
        echo "✓ Data directory: $DATA_DIR"
    else
        echo "✗ Data directory not found"
    fi

    # Check shell PATH
    if echo "$PATH" | grep -q "$INSTALL_DIR"; then
        echo "✓ Installation directory in PATH"
    else
        echo "✗ Installation directory not in PATH"
        local shell_config=$(get_shell_config)
        if [ -n "$shell_config" ]; then
            echo "  Add to $shell_config:"
            echo "  export PATH=\"\$PATH:$INSTALL_DIR\""
        fi
    fi

    # Check server status
    if is_server_running; then
        echo "✓ Server is running"
    else
        echo "✗ Server is not running"
    fi

    # Check Claude Code integration
    local claude_config=""
    if [ -d "$HOME/.config/claude" ]; then
        claude_config="$HOME/.config/claude/claude_desktop_config.json"
    elif [ -d "$HOME/Library/Application Support/Claude" ]; then
        claude_config="$HOME/Library/Application Support/Claude/claude_desktop_config.json"
    fi

    if [ -n "$claude_config" ] && [ -f "$claude_config" ]; then
        if jq -e '.mcpServers."macos-mcp-server"' "$claude_config" >/dev/null 2>&1; then
            echo "✓ Claude Code integration configured"
        else
            echo "✗ Claude Code integration not configured"
        fi
    else
        echo "✗ Claude Code not found"
    fi
}

# Function to uninstall
uninstall() {
    echo "This will remove macOS MCP Server and all its data."
    read -p "Are you sure? (y/N): " -n 1 -r
    echo

    if [[ ! $REPLY =~ ^[Yy]$ ]]; then
        echo "Uninstallation cancelled"
        return 0
    fi

    echo "Uninstalling macOS MCP Server..."

    # Stop server
    stop_server 2>/dev/null || true

    # Remove binaries
    rm -f "$INSTALL_DIR/macmcp-server"
    rm -f "$INSTALL_DIR/macmcp"

    # Remove data directory
    if [ -d "$DATA_DIR" ]; then
        rm -rf "$DATA_DIR"
    fi

    # Remove service
    launchctl unload "$HOME/Library/LaunchAgents/$SERVICE_NAME.plist" 2>/dev/null || true
    rm -f "$HOME/Library/LaunchAgents/$SERVICE_NAME.plist"

    # Remove Claude Code integration
    local claude_configs=(
        "$HOME/.config/claude/claude_desktop_config.json"
        "$HOME/Library/Application Support/Claude/claude_desktop_config.json"
    )

    for config in "${claude_configs[@]}"; do
        if [ -f "$config" ]; then
            local temp_config=$(mktemp)
            jq 'del(.mcpServers."macos-mcp-server")' "$config" > "$temp_config" 2>/dev/null || true
            if [ -s "$temp_config" ]; then
                mv "$temp_config" "$config"
            else
                rm -f "$temp_config"
            fi
        fi
    done

    echo "Uninstallation complete"
    echo "Note: You may need to restart your shell or Claude Code"
}

# Main command handling
case "${1:-}" in
    "setup")
        echo "🚀 Starting complete setup..."
        # Step 1: Start server
        start_server

        # Step 2: Setup Claude Code (unless --no-claude)
        if [ "${2:-}" != "--no-claude" ]; then
            setup_claude
        else
            echo "⏭️  Skipping Claude Code configuration"
        fi

        # Step 3: Run diagnostics
        echo ""
        echo "🔍 Running final verification..."
        run_doctor

        echo ""
        echo "🎉 Setup completed successfully!"
        echo ""
        echo "Next steps:"
        echo "1. Restart Claude Code if configured"
        echo "2. Try: macmcp status"
        echo "3. Try: macmcp doctor"
        ;;
    "status")
        show_status
        ;;
    "start")
        start_server
        ;;
    "stop")
        stop_server
        ;;
    "restart")
        stop_server
        sleep 1
        start_server
        ;;
    "config")
        case "${2:-}" in
            "show")
                if [ -f "$CONFIG_DIR/config.toml" ]; then
                    cat "$CONFIG_DIR/config.toml"
                else
                    echo "No configuration file found (using defaults)"
                fi
                ;;
            "set")
                if [ -z "${3:-}" ] || [ -z "${4:-}" ]; then
                    echo "Usage: macmcp config set <key> <value>"
                    exit 1
                fi
                mkdir -p "$CONFIG_DIR"
                if [ ! -f "$CONFIG_DIR/config.toml" ]; then
                    echo "# macOS MCP Server Configuration" > "$CONFIG_DIR/config.toml"
                fi
                # Simple implementation - in reality, this would need proper TOML parsing
                echo "$3 = \"$4\"" >> "$CONFIG_DIR/config.toml"
                echo "Configuration updated"
                ;;
            "edit")
                "${EDITOR:-nano}" "$CONFIG_DIR/config.toml"
                ;;
            *)
                echo "Usage: macmcp config {show|set|edit}"
                exit 1
                ;;
        esac
        ;;
    "claude")
        case "${2:-}" in
            "setup")
                setup_claude
                ;;
            "test")
                echo "Testing Claude Code integration..."
                # This would implement actual connection testing
                echo "Test functionality not yet implemented"
                ;;
            "status")
                local claude_config=""
                if [ -d "$HOME/.config/claude" ]; then
                    claude_config="$HOME/.config/claude/claude_desktop_config.json"
                elif [ -d "$HOME/Library/Application Support/Claude" ]; then
                    claude_config="$HOME/Library/Application Support/Claude/claude_desktop_config.json"
                fi

                if [ -n "$claude_config" ] && [ -f "$claude_config" ]; then
                    if jq -e '.mcpServers."macos-mcp-server"' "$claude_config" >/dev/null 2>&1; then
                        echo "✓ Claude Code integration is configured"
                        if is_server_running; then
                            echo "✓ Server is running"
                        else
                            echo "✗ Server is not running - run 'macmcp start'"
                        fi
                    else
                        echo "✗ Claude Code integration not configured"
                        echo "Run 'macmcp claude setup' to configure"
                    fi
                else
                    echo "✗ Claude Code not found"
                fi
                ;;
            *)
                echo "Usage: macmcp claude {setup|test|status}"
                exit 1
                ;;
        esac
        ;;
    "doctor")
        run_doctor
        ;;
    "logs")
        if [ -f "$DATA_DIR/logs/server.log" ]; then
            tail -n 50 "$DATA_DIR/logs/server.log"
        else
            echo "No log file found"
        fi
        ;;
    "uninstall")
        uninstall
        ;;
    "version")
        echo "macOS MCP Server"
        "$SERVER_BIN" --version 2>/dev/null || echo "Version: Unknown"
        ;;
    "help"|"--help"|"-h")
        show_help
        ;;
    "")
        show_help
        ;;
    *)
        echo "Unknown command: $1"
        echo "Run 'macmcp help' for usage information"
        exit 1
        ;;
esac
EOF

    chmod +x "$wrapper"
    log_success "CLI wrapper created: $wrapper"
}

# Update shell configuration
update_shell_config() {
    local shell_config=""

    # Detect shell and config file
    if [ -n "${ZSH_VERSION:-}" ] || [ -n "${BASH_VERSION:-}" ] || [ -n "${FISH_VERSION:-}" ]; then
        if [ -n "${ZSH_VERSION:-}" ]; then
            shell_config="$HOME/.zshrc"
        elif [ -n "${BASH_VERSION:-}" ]; then
            if [ -f "$HOME/.bash_profile" ]; then
                shell_config="$HOME/.bash_profile"
            else
                shell_config="$HOME/.bashrc"
            fi
        elif [ -n "${FISH_VERSION:-}" ]; then
            shell_config="$HOME/.config/fish/config.fish"
        fi
    else
        # Default to checking common files
        if [ -f "$HOME/.zshrc" ]; then
            shell_config="$HOME/.zshrc"
        elif [ -f "$HOME/.bash_profile" ]; then
            shell_config="$HOME/.bash_profile"
        elif [ -f "$HOME/.bashrc" ]; then
            shell_config="$HOME/.bashrc"
        else
            log_warning "Could not detect shell configuration file"
            return 1
        fi
    fi

    # Check if PATH already includes INSTALL_DIR
    if echo "$PATH" | grep -q "$INSTALL_DIR"; then
        log_info "Installation directory already in PATH"
        return 0
    fi

    # Add to shell configuration
    log_info "Adding $INSTALL_DIR to PATH in $shell_config"

    # Create backup
    if [ -f "$shell_config" ]; then
        cp "$shell_config" "$shell_config.backup.$(date +%s)"
    fi

    # Add PATH export
    {
        echo ""
        echo "# macOS MCP Server"
        echo "export PATH=\"\$PATH:$INSTALL_DIR\""
    } >> "$shell_config"

    log_success "Updated $shell_config"
    log_info "Run 'source $shell_config' or restart your shell to use the new PATH"
}

# Create directories
create_directories() {
    log_info "Creating directories..."
    mkdir -p "$CONFIG_DIR"
    mkdir -p "$DATA_DIR/logs"
    mkdir -p "$DATA_DIR/db"
    log_success "Directories created"
}

# Verify installation
verify_installation() {
    log_info "Verifying installation..."

    # Check binary
    if [ ! -f "$INSTALL_DIR/macos-mcp-server" ]; then
        log_error "Binary not found at $INSTALL_DIR/macos-mcp-server"
        return 1
    fi

    # Check CLI wrapper
    if [ ! -f "$INSTALL_DIR/macmcp" ]; then
        log_error "CLI wrapper not found at $INSTALL_DIR/macmcp"
        return 1
    fi

    # Test binary
    if ! "$INSTALL_DIR/macos-mcp-server" --version >/dev/null 2>&1; then
        log_error "Binary test failed"
        return 1
    fi

    log_success "Installation verified successfully"
}

# Main installation function
main() {
    echo "macOS MCP Server Installation"
    echo "============================="

    # Check prerequisites
    log_info "Checking prerequisites..."

    # Check if running on macOS
    if [ "$(uname)" != "Darwin" ]; then
        log_error "This installer is for macOS only"
        exit 1
    fi

    # Check macOS version
    check_macos_version

    # Check for required tools
    if ! command -v curl >/dev/null 2>&1 && ! command -v wget >/dev/null 2>&1; then
        log_error "Either curl or wget is required"
        exit 1
    fi

    # Check for jq (optional but recommended)
    if ! command -v jq >/dev/null 2>&1; then
        log_warning "jq is not installed - some features may not work properly"
        log_info "Install jq with: brew install jq"
    fi

    log_success "Prerequisites check passed"

    # Get version
    local version="${INSTALL_VERSION:-}"
    if [ -z "$version" ]; then
        version=$(get_latest_version)
        if [ -z "$version" ]; then
            log_error "Could not determine latest version"
            exit 1
        fi
    fi

    log_info "Installing version: $version"

    # Detect architecture
    local arch=$(detect_architecture)
    log_info "Detected architecture: $arch"

    # Create directories
    create_directories

    # Download and install binary
    download_binary "$version" "$arch"

    # Update shell configuration
    update_shell_config

    # Verify installation
    verify_installation

    # Setup Claude Code integration
    log_info "Setting up Claude Code integration..."
    if "$INSTALL_DIR/macmcp" claude setup; then
        log_success "Claude Code integration configured"
    else
        log_warning "Claude Code integration failed - run 'macmcp claude setup' manually"
    fi

    echo ""
    log_success "Installation completed successfully!"
    echo ""
    echo "Next steps:"
    echo "1. Run 'source $HOME/.zshrc' (or your shell config) or restart your shell"
    echo "2. Run 'macmcp start' to start the server"
    echo "3. Run 'macmcp status' to check server status"
    echo "4. Restart Claude Code to use the integration"
    echo ""
    echo "For help, run: macmcp help"
    echo "For diagnostics, run: macmcp doctor"
    echo ""
    echo "Uninstall with: macmcp uninstall"
}

# Script entry point
if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
    main "$@"
fi