#!/bin/bash

# macOS MCP Server Uninstallation Script

set -euo pipefail

# Configuration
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

# Check what's installed
check_installation() {
    local components=()

    [ -f "$INSTALL_DIR/macos-mcp-server" ] && components+=("Server Binary")
    [ -f "$INSTALL_DIR/macmcp" ] && components+=("CLI Tool")
    [ -d "$CONFIG_DIR" ] && components+=("Configuration Files")
    [ -d "$DATA_DIR" ] && components+=("Data/Log Files")
    [ -f "$HOME/Library/LaunchAgents/$SERVICE_NAME.plist" ] && components+=("System Service")

    for config in "$HOME/.config/claude/claude_desktop_config.json" "$HOME/Library/Application Support/Claude/claude_desktop_config.json"; do
        [ -f "$config" ] && grep -q "macos-mcp-server" "$config" 2>/dev/null && components+=("Claude Code Integration")
    done

    echo "${components[@]}"
}

# Create backup before uninstallation
create_backup() {
    local backup_dir="$HOME/macmcp-backup-$(date +%Y%m%d-%H%M%S)"

    if [ "${1:-}" == "--backup" ] || [ "${2:-}" == "--backup" ]; then
        log_info "Creating backup in $backup_dir..."
        mkdir -p "$backup_dir"

        # Backup configuration
        [ -d "$CONFIG_DIR" ] && cp -r "$CONFIG_DIR" "$backup_dir/config" 2>/dev/null

        # Backup important data files (excluding logs)
        if [ -d "$DATA_DIR" ]; then
            mkdir -p "$backup_dir/data"
            find "$DATA_DIR" -type f ! -name "*.log" -exec cp {} "$backup_dir/data/" \; 2>/dev/null || true
        fi

        # Backup Claude configuration sections
        for config in "$HOME/.config/claude/claude_desktop_config.json" "$HOME/Library/Application Support/Claude/claude_desktop_config.json"; do
            if [ -f "$config" ] && grep -q "macos-mcp-server" "$config" 2>/dev/null; then
                # Extract just our configuration
                if command -v python3 >/dev/null 2>&1; then
                    python3 -c "
import json
import sys

try:
    with open('$config', 'r') as f:
        data = json.load(f)

    # Extract MCP server configurations
    mcp_config = data.get('mcpServers', {}).get('macos-mcp-server', None)
    if mcp_config:
        with open('$backup_dir/claude_config.json', 'w') as f:
            json.dump({'mcpServers': {'macos-mcp-server': mcp_config}}, f, indent=2)
except Exception as e:
    print(f'Error backing up Claude config: {e}', file=sys.stderr)
" 2>/dev/null || true
                fi
            fi
        done

        log_success "Backup created: $backup_dir"
        echo "You can restore from this backup if needed"
    fi
}

# Main uninstallation function
main() {
    echo "macOS MCP Server Uninstallation"
    echo "==============================="

    # Parse command line arguments
    local force_flag=false
    local backup_flag=false

    while [[ $# -gt 0 ]]; do
        case $1 in
            --force)
                force_flag=true
                shift
                ;;
            --backup)
                backup_flag=true
                shift
                ;;
            --help|-h)
                echo "Usage: $0 [--force] [--backup] [--help]"
                echo ""
                echo "Options:"
                echo "  --force    Skip confirmation prompts"
                echo "  --backup   Create backup of configuration and data"
                echo "  --help     Show this help message"
                exit 0
                ;;
            *)
                echo "Unknown option: $1"
                echo "Use --help for usage information"
                exit 1
                ;;
        esac
    done

    # Check what's installed
    local installed_components
    installed_components=$(check_installation)

    if [ -z "$installed_components" ]; then
        log_warning "macOS MCP Server installation not found"
        echo "Nothing to uninstall."
        exit 0
    fi

    echo "Found installed components:"
    for component in $installed_components; do
        echo "  - $component"
    done
    echo ""

    # Confirm uninstallation unless --force flag is used
    if [ "$force_flag" = false ]; then
        echo "This will remove macOS MCP Server and all its data."
        echo "This includes:"
        for component in $installed_components; do
            echo "  - $component"
        done
        echo ""
        echo "Options:"
        echo "  - Use --force to skip this confirmation"
        echo "  - Use --backup to create a backup before removal"
        echo ""
        read -p "Are you sure you want to continue? (y/N): " -n 1 -r
        echo

        if [[ ! $REPLY =~ ^[Yy]$ ]]; then
            echo "Uninstallation cancelled"
            exit 0
        fi
    fi

    # Create backup if requested
    if [ "$backup_flag" = true ]; then
        create_backup --backup
    fi

    log_info "Uninstalling macOS MCP Server..."

    # Stop server if running
    if pgrep -f "macos-mcp-server" >/dev/null 2>&1; then
        log_info "Stopping running server..."
        pkill -f "macos-mcp-server" || true
        sleep 2
    fi

    # Remove system service
    if [ -f "$HOME/Library/LaunchAgents/$SERVICE_NAME.plist" ]; then
        log_info "Removing system service..."
        launchctl unload "$HOME/Library/LaunchAgents/$SERVICE_NAME.plist" 2>/dev/null || true
        rm -f "$HOME/Library/LaunchAgents/$SERVICE_NAME.plist"
        log_success "System service removed"
    fi

    # Remove binaries
    if [ -f "$INSTALL_DIR/macos-mcp-server" ]; then
        rm -f "$INSTALL_DIR/macos-mcp-server"
        log_success "Server binary removed"
    fi

    if [ -f "$INSTALL_DIR/macmcp" ]; then
        rm -f "$INSTALL_DIR/macmcp"
        log_success "CLI binary removed"
    fi

    # Remove data directory
    if [ -d "$DATA_DIR" ]; then
        log_info "Removing data directory..."
        rm -rf "$DATA_DIR"
        log_success "Data directory removed"
    fi

    # Remove configuration directory
    if [ -d "$CONFIG_DIR" ]; then
        log_info "Removing configuration directory..."
        rm -rf "$CONFIG_DIR"
        log_success "Configuration directory removed"
    fi

    # Remove Claude Code integration
    log_info "Removing Claude Code integration..."

    claude_configs=(
        "$HOME/.config/claude/claude_desktop_config.json"
        "$HOME/Library/Application Support/Claude/claude_desktop_config.json"
    )

    for config in "${claude_configs[@]}"; do
        if [ -f "$config" ]; then
            # Create a temporary file without our configuration
            temp_config=$(mktemp)

            # Try to remove our configuration using sed (simple approach)
            if command -v sed >/dev/null 2>&1; then
                sed '/macos-mcp-server/,/}/d' "$config" > "$temp_config" 2>/dev/null || true

                # Check if the temp file is valid and not empty
                if [ -s "$temp_config" ]; then
                    mv "$temp_config" "$config"
                else
                    # If sed failed or removed everything, restore original
                    rm -f "$temp_config"
                    log_warning "Could not remove Claude Code configuration from $config"
                    log_warning "You may need to manually remove the macos-mcp-server section"
                fi
            else
                rm -f "$temp_config"
                log_warning "sed not available - could not remove Claude Code configuration"
                log_warning "Please manually remove the macos-mcp-server section from $config"
            fi
        fi
    done

    # Remove PATH from shell configurations
    log_info "Removing PATH configuration from shell..."

    shell_configs=(
        "$HOME/.zshrc"
        "$HOME/.bash_profile"
        "$HOME/.bashrc"
        "$HOME/.config/fish/config.fish"
    )

    for config in "${shell_configs[@]}"; do
        if [ -f "$config" ]; then
            # Create backup
            cp "$config" "$config.backup.$(date +%s)" 2>/dev/null || true

            # Remove our PATH addition
            if command -v sed >/dev/null 2>&1; then
                temp_config=$(mktemp)
                sed '/# macOS MCP Server/,+1d' "$config" > "$temp_config" 2>/dev/null || true

                if [ -s "$temp_config" ]; then
                    mv "$temp_config" "$config"
                    log_success "Removed PATH configuration from $(basename "$config")"
                else
                    rm -f "$temp_config"
                fi
            fi
        fi
    done

    echo ""
    log_success "Uninstallation completed successfully!"
    echo ""
    echo "Note:"
    echo "  - You may need to restart your shell or terminal"
    echo "  - You may need to restart Claude Code"
    echo "  - If you encounter any issues, check the backup files created"
    echo "  - Some Claude Code configuration may need manual cleanup"
    echo ""
    echo "Thank you for using macOS MCP Server!"
}

# Script entry point
if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
    main "$@"
fi