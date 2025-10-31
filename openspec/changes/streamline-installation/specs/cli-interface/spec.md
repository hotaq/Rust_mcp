# cli-interface Specification

## ADDED Requirements

### Requirement: Unified CLI Interface
The system SHALL provide a unified command-line interface for all MCP server operations.

#### Scenario: Installation verification
- **WHEN** a user runs `macmcp --version`
- **THEN** the system SHALL display the current version and build information
- **AND** SHALL show installation status and health indicators
- **AND** SHALL provide update availability information
- **AND** SHALL display Claude Code integration status

#### Scenario: Status and health monitoring
- **WHEN** a user runs `macmcp status`
- **THEN** the system SHALL display server running status
- **AND** SHALL show active connections and client information
- **AND** SHALL provide performance metrics and resource usage
- **AND** SHALL indicate any configuration or security issues

### Requirement: Service Management Commands
The system SHALL provide comprehensive service management through CLI commands.

#### Scenario: Service control
- **WHEN** a user runs `macmcp start|stop|restart`
- **THEN** the system SHALL control the MCP server service appropriately
- **AND** SHALL provide clear feedback about the operation result
- **AND** SHALL handle service dependency management
- **AND** SHALL log service management operations

#### Scenario: Service configuration
- **WHEN** a user runs `macmcp enable|disable`
- **THEN** the system SHALL configure automatic startup behavior
- **AND** SHALL modify launchd configuration appropriately
- **AND** SHALL validate configuration changes
- **AND** SHALL provide clear feedback about the changes

### Requirement: Configuration Management CLI
The system SHALL provide command-line tools for configuration management.

#### Scenario: Configuration viewing
- **WHEN** a user runs `macmcp config show`
- **THEN** the system SHALL display current configuration in a readable format
- **AND** SHALL indicate which values are defaults vs custom
- **AND** SHALL show configuration file locations
- **AND** SHALL validate configuration and display any issues

#### Scenario: Configuration editing
- **WHEN** a user runs `macmcp config set <key> <value>`
- **THEN** the system SHALL update the configuration safely
- **AND** SHALL validate the new value before applying
- **AND** SHALL backup the original configuration
- **AND** SHALL reload the server if needed

### Requirement: Claude Code Integration Commands
The system SHALL provide specific commands for Claude Code integration management.

#### Scenario: Integration setup
- **WHEN** a user runs `macmcp claude setup`
- **THEN** the system SHALL configure Claude Code integration
- **AND** SHALL detect Claude Code installation paths
- **AND** SHALL create or update MCP server configuration
- **AND** SHALL test the connection and verify functionality

#### Scenario: Integration troubleshooting
- **WHEN** a user runs `macmcp claude test`
- **THEN** the system SHALL test Claude Code connectivity
- **AND** SHALL diagnose common connection issues
- **AND** SHALL provide specific troubleshooting steps
- **AND** SHALL offer to fix configuration problems automatically

### Requirement: Security Management CLI
The system SHALL provide command-line tools for security management.

#### Scenario: Security status
- **WHEN** a user runs `macmcp security status`
- **THEN** the system SHALL display current security configuration
- **AND** SHALL show permission states and authorizations
- **AND** SHALL indicate any security concerns or recommendations
- **AND** SHALL provide security audit summary information

#### Scenario: Permission management
- **WHEN** a user runs `macmcp security authorize <operation>`
- **THEN** the system SHALL request appropriate macOS permissions
- **AND** SHALL guide users through the authorization process
- **AND** SHALL verify the permission was granted successfully
- **AND** SHALL update security configuration accordingly

### Requirement: Logging and Diagnostics CLI
The system SHALL provide comprehensive logging and diagnostic capabilities.

#### Scenario: Log access
- **WHEN** a user runs `macmcp logs [options]`
- **THEN** the system SHALL display recent log entries
- **AND** SHALL support filtering by log level and component
- **AND** SHALL provide real-time log following capability
- **AND** SHALL format logs for readability

#### Scenario: Diagnostic information
- **WHEN** a user runs `macmcp doctor`
- **THEN** the system SHALL run comprehensive diagnostic checks
- **AND** SHALL verify installation integrity and permissions
- **AND** SHALL test network connectivity and port availability
- **AND** SHALL provide specific recommendations for any issues found

### Requirement: Update Management CLI
The system SHALL provide command-line tools for update management.

#### Scenario: Update checking
- **WHEN** a user runs `macmcp update check`
- **THEN** the system SHALL check for available updates
- **AND** SHALL display current and latest version information
- **AND** SHALL show changelog highlights for new versions
- **AND** SHALL indicate whether an update is recommended

#### Scenario: Update installation
- **WHEN** a user runs `macmcp update install`
- **THEN** the system SHALL download and install the latest version
- **AND** SHALL verify the update before applying
- **AND** SHALL preserve user configuration during the update
- **AND** SHALL provide clear feedback about the update process

### Requirement: Interactive Mode and Help
The system SHALL provide comprehensive help and interactive capabilities.

#### Scenario: Help system
- **WHEN** a user runs `macmcp help [command]`
- **THEN** the system SHALL display comprehensive help information
- **AND** SHALL provide usage examples for each command
- **AND** SHALL include common troubleshooting tips
- **AND** SHALL reference relevant documentation

#### Scenario: Interactive mode
- **WHEN** a user runs `macmcp interactive`
- **THEN** the system SHALL provide an interactive menu system
- **AND** SHALL guide users through common operations
- **AND** SHALL provide contextual help and suggestions
- **AND** SHALL allow exploration of available features

### Requirement: Shell Completion
The system SHALL provide shell completion capabilities for improved user experience.

#### Scenario: Command completion
- **WHEN** users type commands in supported shells
- **THEN** the system SHALL provide intelligent command completion
- **AND** SHALL include subcommands, options, and value suggestions
- **AND** SHALL provide contextual help for command options
- **AND** SHALL integrate seamlessly with shell completion frameworks

#### Scenario: Dynamic completion
- **WHEN** completing configuration values or file paths
- **THEN** the system SHALL provide contextually appropriate suggestions
- **AND** SHALL include available configuration options
- **AND** SHALL complete file paths with proper escaping
- **AND** SHALL validate suggestions in real-time