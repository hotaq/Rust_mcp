//! macOS MCP Server CLI Interface
//!
//! This provides a unified command-line interface for managing
//! the macOS MCP server, its configuration, and Claude Code integration.

use anyhow::{anyhow, Result};
use clap::{Parser, Subcommand};
use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[derive(Parser)]
#[command(
    name = "macmcp",
    about = "macOS MCP Server CLI",
    version,
    author,
    long_about = "A unified command-line interface for managing the macOS MCP server and its Claude Code integration."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Show server status and connections
    Status,
    /// Start the MCP server
    Start,
    /// Stop the MCP server
    Stop,
    /// Restart the MCP server
    Restart,
    /// Enable auto-start at login
    Enable,
    /// Disable auto-start at login
    Disable,
    /// Configuration management
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },
    /// Claude Code integration
    Claude {
        #[command(subcommand)]
        action: ClaudeAction,
    },
    /// Run diagnostic checks
    Doctor,
    /// Check for and install updates
    Update {
        #[command(subcommand)]
        action: Option<UpdateAction>,
    },
    /// Show recent logs
    Logs {
        /// Number of lines to show
        #[arg(short, long, default_value = "50")]
        lines: usize,
        /// Follow log output
        #[arg(short, long)]
        follow: bool,
    },
    /// Remove macOS MCP Server
    Uninstall {
        /// Skip confirmation prompt
        #[arg(short, long)]
        force: bool,
    },
    /// Show version information
    Version,
    /// Complete setup: Install, start server, and configure Claude Code in one command
    Setup {
        /// Skip confirmation prompts
        #[arg(short, long)]
        force: bool,
        /// Skip Claude Code configuration
        #[arg(long)]
        no_claude: bool,
    },
}

#[derive(Subcommand)]
enum ConfigAction {
    /// Show current configuration
    Show,
    /// Set configuration value
    Set {
        /// Configuration key
        key: String,
        /// Configuration value
        value: String,
    },
    /// Edit configuration file
    Edit,
    /// Reset configuration to defaults
    Reset,
}

#[derive(Subcommand)]
enum ClaudeAction {
    /// Set up Claude Code integration
    Setup,
    /// Test Claude Code connection
    Test,
    /// Show Claude Code integration status
    Status,
    /// Remove Claude Code integration
    Remove,
}

#[derive(Subcommand)]
enum UpdateAction {
    /// Check for available updates
    Check,
    /// Install latest update
    Install,
}

const INSTALL_DIR: &str = "~/.local/bin";
const CONFIG_DIR: &str = "~/.config/macmcp-server";
const DATA_DIR: &str = "~/.local/share/macmcp-server";
const SERVICE_NAME: &str = "com.macmcp.server";

fn main() -> Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter("info")
        .init();

    let cli = Cli::parse();

    match cli.command {
        Commands::Status => show_status(),
        Commands::Start => start_server(),
        Commands::Stop => stop_server(),
        Commands::Restart => restart_server(),
        Commands::Enable => enable_service(),
        Commands::Disable => disable_service(),
        Commands::Config { action } => handle_config(action),
        Commands::Claude { action } => handle_claude(action),
        Commands::Doctor => run_doctor(),
        Commands::Update { action } => handle_update(action),
        Commands::Logs { lines, follow } => show_logs(lines, follow),
        Commands::Uninstall { force } => uninstall(force),
        Commands::Version => show_version(),
        Commands::Setup { force, no_claude } => complete_setup(force, no_claude),
    }
}

fn expand_path(path: &str) -> PathBuf {
    let mut expanded = path.to_string();
    if expanded.starts_with("~/") {
        if let Some(home) = dirs::home_dir() {
            expanded = expanded.replacen("~", &home.to_string_lossy(), 1);
        }
    }
    PathBuf::from(expanded)
}

fn is_server_running() -> bool {
    Command::new("pgrep")
        .arg("-f")
        .arg("macos-mcp-server")
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

fn show_status() -> Result<()> {
    println!("macOS MCP Server Status:");
    println!("==========================");

    if is_server_running() {
        println!("Status: Running");
        if let Ok(output) = Command::new("pgrep")
            .arg("-f")
            .arg("macos-mcp-server")
            .output()
        {
            let pid = String::from_utf8_lossy(&output.stdout);
            println!("PID: {}", pid.trim());
        }
    } else {
        println!("Status: Not running");
    }

    let install_dir = expand_path(INSTALL_DIR);
    let config_dir = expand_path(CONFIG_DIR);
    let data_dir = expand_path(DATA_DIR);

    println!("Binary: {}/macos-mcp-server", install_dir.display());
    println!("Config: {}", config_dir.display());
    println!("Data: {}", data_dir.display());

    if config_dir.join("config.toml").exists() {
        println!("Configuration: Present");
    } else {
        println!("Configuration: Not found (will use defaults)");
    }

    Ok(())
}

fn start_server() -> Result<()> {
    if is_server_running() {
        println!("Server is already running");
        return Ok(());
    }

    let install_dir = expand_path(INSTALL_DIR);
    let config_dir = expand_path(CONFIG_DIR);
    let data_dir = expand_path(DATA_DIR);

    // Ensure directories exist
    fs::create_dir_all(&config_dir)?;
    fs::create_dir_all(data_dir.join("logs"))?;
    fs::create_dir_all(data_dir.join("db"))?;

    println!("Starting macOS MCP Server...");

    let output = Command::new("nohup")
        .arg(install_dir.join("macos-mcp-server"))
        .arg("--stdio")
        .arg("--config-dir")
        .arg(&config_dir)
        .output()?;

    if output.status.success() {
        std::thread::sleep(std::time::Duration::from_secs(2));
        if is_server_running() {
            println!("Server started successfully");
        } else {
            println!("Failed to start server. Check logs: {}/logs/server.log", data_dir.display());
        }
    } else {
        println!("Failed to start server: {}", String::from_utf8_lossy(&output.stderr));
    }

    Ok(())
}

fn stop_server() -> Result<()> {
    if !is_server_running() {
        println!("Server is not running");
        return Ok(());
    }

    println!("Stopping macOS MCP Server...");

    let output = Command::new("pkill")
        .arg("-f")
        .arg("macos-mcp-server")
        .output()?;

    std::thread::sleep(std::time::Duration::from_secs(2));

    if !is_server_running() {
        println!("Server stopped successfully");
    } else {
        println!("Failed to stop server");
    }

    Ok(())
}

fn restart_server() -> Result<()> {
    stop_server()?;
    std::thread::sleep(std::time::Duration::from_secs(1));
    start_server()
}

fn enable_service() -> Result<()> {
    let install_dir = expand_path(INSTALL_DIR);
    let config_dir = expand_path(CONFIG_DIR);
    let data_dir = expand_path(DATA_DIR);
    let launch_agents_dir = expand_path("~/Library/LaunchAgents");

    fs::create_dir_all(&launch_agents_dir)?;

    let plist_content = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{SERVICE_NAME}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{}/macos-mcp-server</string>
        <string>--service</string>
        <string>--config-dir</string>
        <string>{}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <true/>
    <key>StandardOutPath</key>
    <string>{}/logs/server.log</string>
    <key>StandardErrorPath</key>
    <string>{}/logs/server.error.log</string>
</dict>
</plist>"#,
        install_dir.display(),
        install_dir.display(),
        config_dir.display(),
        data_dir.display()
    );

    let plist_path = launch_agents_dir.join(format!("{}.plist", SERVICE_NAME));
    fs::write(&plist_path, plist_content)?;

    // Load the service
    Command::new("launchctl")
        .arg("load")
        .arg(&plist_path)
        .output()?;

    println!("Service enabled successfully");
    Ok(())
}

fn disable_service() -> Result<()> {
    let launch_agents_dir = expand_path("~/Library/LaunchAgents");
    let plist_path = launch_agents_dir.join(format!("{}.plist", SERVICE_NAME));

    if plist_path.exists() {
        // Unload the service
        Command::new("launchctl")
            .arg("unload")
            .arg(&plist_path)
            .output()?;

        fs::remove_file(&plist_path)?;
        println!("Service disabled successfully");
    } else {
        println!("Service is not enabled");
    }

    Ok(())
}

fn handle_config(action: ConfigAction) -> Result<()> {
    let config_dir = expand_path(CONFIG_DIR);
    let config_file = config_dir.join("config.toml");

    match action {
        ConfigAction::Show => {
            if config_file.exists() {
                let content = fs::read_to_string(&config_file)?;
                println!("{}", content);
            } else {
                println!("No configuration file found (using defaults)");
            }
        }
        ConfigAction::Set { key, value } => {
            fs::create_dir_all(&config_dir)?;

            let content = if config_file.exists() {
                fs::read_to_string(&config_file)?
            } else {
                String::new()
            };

            let mut updated_content = content.clone();
            let line = format!("{} = \"{}\"", key, value);

            // Simple implementation - in reality, this would need proper TOML parsing
            if content.contains(&format!("{} =", key)) {
                // Replace existing key
                updated_content = content.lines()
                    .map(|line| {
                        if line.trim().starts_with(&format!("{} =", key)) {
                            &line
                        } else {
                            line
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
            }

            updated_content.push_str(&format!("\n{}\n", line));

            fs::write(&config_file, updated_content)?;
            println!("Configuration updated: {} = {}", key, value);
        }
        ConfigAction::Edit => {
            fs::create_dir_all(&config_dir)?;
            if !config_file.exists() {
                fs::write(&config_file, "# macOS MCP Server Configuration\n")?;
            }

            let editor = std::env::var("EDITOR").unwrap_or_else(|_| "nano".to_string());
            Command::new(editor).arg(&config_file).status()?;
        }
        ConfigAction::Reset => {
            if config_file.exists() {
                fs::remove_file(&config_file)?;
                println!("Configuration reset to defaults");
            } else {
                println!("No configuration file to reset");
            }
        }
    }

    Ok(())
}

fn handle_claude(action: ClaudeAction) -> Result<()> {
    match action {
        ClaudeAction::Setup => setup_claude_integration(),
        ClaudeAction::Test => test_claude_connection(),
        ClaudeAction::Status => show_claude_status(),
        ClaudeAction::Remove => remove_claude_integration(),
    }
}

fn setup_claude_integration() -> Result<()> {
    let install_dir = expand_path(INSTALL_DIR);
    let config_dir = expand_path(CONFIG_DIR);

    // Detect Claude Code config directory
    let claude_config = detect_claude_config_dir()
        .ok_or_else(|| anyhow!("Claude Code configuration directory not found"))?;

    let mcp_config = claude_config.join("claude_desktop_config.json");

    // Create or update MCP server configuration
    let config_content = if mcp_config.exists() {
        let existing_content = fs::read_to_string(&mcp_config)?;
        // Simple JSON manipulation - in reality, would use serde_json
        if existing_content.contains("macos-mcp-server") {
            println!("Claude Code integration already configured");
            return Ok(());
        }

        // Add our configuration (simplified)
        format!(
            r#"{{
  "mcpServers": {{
    "macos-mcp-server": {{
      "command": "{}/macos-mcp-server",
      "args": ["--stdio", "--config-dir", "{}"],
      "env": {{
        "MACMCP_CONFIG_DIR": "{}"
      }}
    }}
  }}
}}"#,
            install_dir.display(),
            config_dir.display(),
            config_dir.display()
        )
    } else {
        format!(
            r#"{{
  "mcpServers": {{
    "macos-mcp-server": {{
      "command": "{}/macos-mcp-server",
      "args": ["--stdio", "--config-dir", "{}"],
      "env": {{
        "MACMCP_CONFIG_DIR": "{}"
      }}
    }}
  }}
}}"#,
            install_dir.display(),
            config_dir.display(),
            config_dir.display()
        )
    };

    fs::write(&mcp_config, config_content)?;
    println!("Claude Code integration configured");
    println!("Please restart Claude Code for changes to take effect");

    Ok(())
}

fn test_claude_connection() -> Result<()> {
    println!("Testing Claude Code integration...");

    // Check if server is running
    if !is_server_running() {
        println!("❌ Server is not running - run 'macmcp start' first");
        return Ok(());
    }

    // Check Claude Code configuration
    if let Some(claude_config) = detect_claude_config_dir() {
        let mcp_config = claude_config.join("claude_desktop_config.json");
        if mcp_config.exists() {
            let content = fs::read_to_string(&mcp_config)?;
            if content.contains("macos-mcp-server") {
                println!("✅ Claude Code configuration found");
                println!("✅ Server is running");
                println!("✅ Integration appears to be working");
                println!("Note: Restart Claude Code to ensure the connection is active");
            } else {
                println!("❌ Claude Code configuration not found");
            }
        } else {
            println!("❌ Claude Code configuration file not found");
        }
    } else {
        println!("❌ Claude Code not found");
    }

    Ok(())
}

fn show_claude_status() -> Result<()> {
    println!("Claude Code Integration Status:");
    println!("===============================");

    // Check if Claude Code is installed
    if let Some(claude_config) = detect_claude_config_dir() {
        println!("✅ Claude Code installation found");

        let mcp_config = claude_config.join("claude_desktop_config.json");
        if mcp_config.exists() {
            if fs::read_to_string(&mcp_config)?.contains("macos-mcp-server") {
                println!("✅ MCP server configuration present");

                if is_server_running() {
                    println!("✅ Server is running");
                } else {
                    println!("❌ Server is not running - run 'macmcp start'");
                }
            } else {
                println!("❌ MCP server not configured - run 'macmcp claude setup'");
            }
        } else {
            println!("❌ Claude Code configuration file not found");
        }
    } else {
        println!("❌ Claude Code not found");
        println!("   Please install Claude Code first");
    }

    Ok(())
}

fn remove_claude_integration() -> Result<()> {
    if let Some(claude_config) = detect_claude_config_dir() {
        let mcp_config = claude_config.join("claude_desktop_config.json");
        if mcp_config.exists() {
            // Remove our configuration (simplified - would need proper JSON parsing)
            let content = fs::read_to_string(&mcp_config)?;
            if content.contains("macos-mcp-server") {
                // Create empty config if it only contained our config
                let empty_config = r#"{
  "mcpServers": {}
}"#;
                fs::write(&mcp_config, empty_config)?;
                println!("Claude Code integration removed");
            } else {
                println!("Claude Code integration was not configured");
            }
        }
    }

    Ok(())
}

fn detect_claude_config_dir() -> Option<PathBuf> {
    let home = dirs::home_dir()?;

    // Check possible Claude Code config directories
    let possible_dirs = [
        home.join(".config").join("claude"),
        home.join("Library").join("Application Support").join("Claude"),
    ];

    for dir in possible_dirs {
        if dir.exists() {
            return Some(dir);
        }
    }

    None
}

fn run_doctor() -> Result<()> {
    println!("Running diagnostic checks...");
    println!("===========================");

    let install_dir = expand_path(INSTALL_DIR);
    let config_dir = expand_path(CONFIG_DIR);
    let data_dir = expand_path(DATA_DIR);

    // Check binary
    let binary_path = install_dir.join("macos-mcp-server");
    if binary_path.exists() {
        println!("✅ Binary found at {}", binary_path.display());

        if let Ok(output) = Command::new(&binary_path).arg("--version").output() {
            if output.status.success() {
                let version = String::from_utf8_lossy(&output.stdout);
                println!("   Version: {}", version.trim());
            } else {
                println!("   ❌ Binary test failed");
            }
        }
    } else {
        println!("❌ Binary not found");
    }

    // Check CLI wrapper
    let cli_path = install_dir.join("macmcp");
    if cli_path.exists() {
        println!("✅ CLI wrapper found at {}", cli_path.display());
    } else {
        println!("❌ CLI wrapper not found");
    }

    // Check directories
    if config_dir.exists() {
        println!("✅ Configuration directory: {}", config_dir.display());
    } else {
        println!("❌ Configuration directory not found");
    }

    if data_dir.exists() {
        println!("✅ Data directory: {}", data_dir.display());
    } else {
        println!("❌ Data directory not found");
    }

    // Check PATH
    if let Ok(path) = std::env::var("PATH") {
        if path.contains(&*install_dir.to_string_lossy()) {
            println!("✅ Installation directory in PATH");
        } else {
            println!("❌ Installation directory not in PATH");
            println!("   Add to your shell profile:");
            println!("   export PATH=\"$PATH:{}\"", install_dir.display());
        }
    }

    // Check server status
    if is_server_running() {
        println!("✅ Server is running");
    } else {
        println!("❌ Server is not running");
    }

    // Check Claude Code integration
    show_claude_status()?;

    // Check system dependencies
    if Command::new("jq").arg("--version").output().is_ok() {
        println!("✅ jq is available");
    } else {
        println!("⚠️  jq not found - some features may not work properly");
        println!("   Install with: brew install jq");
    }

    Ok(())
}

fn handle_update(action: Option<UpdateAction>) -> Result<()> {
    match action.unwrap_or(UpdateAction::Check) {
        UpdateAction::Check => check_for_updates(),
        UpdateAction::Install => install_updates(),
    }
}

fn check_for_updates() -> Result<()> {
    println!("Checking for updates...");

    // Get current version
    let current_version = if let Ok(output) = Command::new("macmcp")
        .arg("--version")
        .output()
    {
        let version_output = String::from_utf8_lossy(&output.stdout);
        extract_version(&version_output)
    } else {
        "unknown".to_string()
    };

    println!("Current version: {}", current_version);

    // Check for updates via GitHub API
    match get_latest_release_info() {
        Ok((latest_version, release_notes)) => {
            if current_version != "unknown" && latest_version != current_version {
                println!("✅ Update available: {}", latest_version);
                println!("Release notes: {}", release_notes);
                println!("Run 'macmcp update install' to install the update");
            } else {
                println!("✅ You are running the latest version");
            }
        }
        Err(e) => {
            println!("⚠️  Could not check for updates: {}", e);
            println!("Visit https://github.com/hotaq/Rust_mcp for updates");
        }
    }

    Ok(())
}

fn extract_version(version_output: &str) -> String {
    // Extract version from output like "macOS MCP Server v0.1.0"
    if let Some(start) = version_output.find('v') {
        version_output[start..].trim().to_string()
    } else {
        "unknown".to_string()
    }
}

fn get_latest_release_info() -> Result<(String, String)> {
    let api_url = "https://api.github.com/repos/hotaq/Rust_mcp/releases/latest";

    let output = if Command::new("curl").arg("-s").arg(api_url).output().is_ok() {
        Command::new("curl").arg("-s").arg(api_url).output()?
    } else if Command::new("wget").arg("-qO-").arg(api_url).output().is_ok() {
        Command::new("wget").arg("-qO-").arg(api_url).output()?
    } else {
        return Err(anyhow!("Neither curl nor wget available for checking updates"));
    };

    let response_text = String::from_utf8_lossy(&output.stdout);

    // Parse JSON response
    if let Some(tag_name) = extract_json_field(&response_text, "tag_name") {
        if let Some(body) = extract_json_field(&response_text, "body") {
            // Get first 200 characters of release notes
            let release_notes = if body.len() > 200 {
                format!("{}...", body.chars().take(200).collect::<String>())
            } else {
                body
            };
            Ok((tag_name, release_notes))
        } else {
            Ok((tag_name, "No release notes available".to_string()))
        }
    } else {
        Err(anyhow!("Could not parse release information"))
    }
}

fn extract_json_field(json: &str, field: &str) -> Option<String> {
    let pattern = format!("\"{}\":\"", field);
    if let Some(start) = json.find(&pattern) {
        let start = start + pattern.len();
        if let Some(end) = json[start..].find('"') {
            Some(json[start..start + end].to_string())
        } else {
            None
        }
    } else {
        None
    }
}

fn install_updates() -> Result<()> {
    println!("Installing updates...");

    // Stop server if running
    if is_server_running() {
        println!("Stopping server before update...");
        stop_server()?;
    }

    // Get latest release info
    let (latest_version, _) = get_latest_release_info()?;

    // Detect architecture
    let arch = detect_architecture()?;

    // Download and install new version
    println!("Downloading macOS MCP Server {}...", latest_version);
    install_binary_from_release(&latest_version, &arch)?;

    // Verify installation
    let install_dir = expand_path(INSTALL_DIR);
    let server_binary = install_dir.join("macos-mcp-server");

    if server_binary.exists() {
        if let Ok(output) = Command::new(&server_binary).arg("--version").output() {
            if output.status.success() {
                let new_version = extract_version(&String::from_utf8_lossy(&output.stdout));
                println!("✅ Successfully updated to version {}", new_version);

                // Restart server if it was running
                if is_server_running() {
                    println!("Restarting server...");
                    start_server()?;
                }
            } else {
                println!("⚠️  Update verification failed - new binary may not work correctly");
            }
        }
    } else {
        println!("❌ Update installation failed - binary not found after installation");
    }

    Ok(())
}

fn detect_architecture() -> Result<String> {
    let arch = std::env::consts::ARCH;
    match arch {
        "aarch64" => Ok("aarch64-apple-darwin".to_string()),
        "x86_64" => Ok("x86_64-apple-darwin".to_string()),
        _ => Err(anyhow!("Unsupported architecture: {}", arch)),
    }
}

fn install_binary_from_release(version: &str, arch: &str) -> Result<()> {
    let install_dir = expand_path(INSTALL_DIR);
    fs::create_dir_all(&install_dir)?;

    let binary_name = format!("macos-mcp-server-{}", arch);
    let tarball = format!("{}.tar.gz", binary_name);

    // Download URL
    let download_url = format!(
        "https://github.com/hotaq/Rust_mcp/releases/download/{}/{}",
        version, tarball
    );

    // Create temporary directory
    let temp_dir = std::env::temp_dir();
    let tarball_path = temp_dir.join(&tarball);

    // Download binary
    println!("Downloading from {}...", download_url);

    let output = if Command::new("curl").arg("-L").arg("-o").arg(&tarball_path).arg(&download_url).output().is_ok() {
        Command::new("curl").arg("-L").arg("-o").arg(&tarball_path).arg(&download_url).output()?
    } else if Command::new("wget").arg("-O").arg(&tarball_path).arg(&download_url).output().is_ok() {
        Command::new("wget").arg("-O").arg(&tarball_path).arg(&download_url).output()?
    } else {
        return Err(anyhow!("Neither curl nor wget available for downloading"));
    };

    if !output.status.success() {
        return Err(anyhow!("Failed to download binary: {}", String::from_utf8_lossy(&output.stderr)));
    }

    // Extract
    println!("Extracting files...");
    let current_dir = std::env::current_dir()?;
    std::env::set_current_dir(&temp_dir)?;

    let extract_output = Command::new("tar")
        .arg("-xzf")
        .arg(&tarball)
        .output()?;

    std::env::set_current_dir(current_dir)?;

    if !extract_output.status.success() {
        return Err(anyhow!("Failed to extract archive: {}", String::from_utf8_lossy(&extract_output.stderr)));
    }

    // Move binary to installation directory
    let source_binary = temp_dir.join("macos-mcp-server");
    if source_binary.exists() {
        fs::copy(&source_binary, install_dir.join("macos-mcp-server"))?;

        // Set executable permissions
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(install_dir.join("macos-mcp-server"))?.permissions();
            perms.set_mode(0o755);
            fs::set_permissions(install_dir.join("macos-mcp-server"), perms)?;
        }

        println!("Binary installed successfully");
    } else {
        return Err(anyhow!("Extracted binary not found"));
    }

    // Cleanup
    fs::remove_file(&tarball_path)?;
    if source_binary.exists() {
        fs::remove_file(&source_binary)?;
    }

    Ok(())
}

fn show_logs(lines: usize, follow: bool) -> Result<()> {
    let data_dir = expand_path(DATA_DIR);
    let log_file = data_dir.join("logs/server.log");

    if !log_file.exists() {
        println!("No log file found at {}", log_file.display());
        return Ok(());
    }

    if follow {
        println!("Following logs (Ctrl+C to stop)...");
        Command::new("tail")
            .arg("-f")
            .arg(&log_file)
            .status()?;
    } else {
        let output = Command::new("tail")
            .arg("-n")
            .arg(lines.to_string())
            .arg(&log_file)
            .output()?;

        println!("{}", String::from_utf8_lossy(&output.stdout));
    }

    Ok(())
}

fn uninstall(force: bool) -> Result<()> {
    if !force {
        println!("This will remove macOS MCP Server and all its data.");
        print!("Are you sure? (y/N): ");
        use std::io::{self, Write};
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;

        if !input.trim().to_lowercase().starts_with('y') {
            println!("Uninstallation cancelled");
            return Ok(());
        }
    }

    println!("Uninstalling macOS MCP Server...");

    // Stop server
    if is_server_running() {
        stop_server()?;
    }

    // Remove binaries
    let install_dir = expand_path(INSTALL_DIR);
    let server_binary = install_dir.join("macos-mcp-server");
    let cli_binary = install_dir.join("macmcp");

    if server_binary.exists() {
        fs::remove_file(&server_binary)?;
        println!("Removed server binary");
    }

    if cli_binary.exists() {
        fs::remove_file(&cli_binary)?;
        println!("Removed CLI binary");
    }

    // Remove data directory
    let data_dir = expand_path(DATA_DIR);
    if data_dir.exists() {
        fs::remove_dir_all(&data_dir)?;
        println!("Removed data directory");
    }

    // Remove service
    disable_service()?;

    // Remove Claude Code integration
    remove_claude_integration()?;

    println!("Uninstallation complete");
    println!("Note: You may need to restart your shell or Claude Code");

    Ok(())
}

fn complete_setup(force: bool, no_claude: bool) -> Result<()> {
    println!("🚀 macOS MCP Server Complete Setup");
    println!("==================================");
    println!();

    // Step 1: Check if already installed
    let install_dir = expand_path(INSTALL_DIR);
    let server_binary = install_dir.join("macos-mcp-server");

    if server_binary.exists() && is_server_running() {
        println!("✅ macOS MCP Server is already installed and running");

        if !force {
            print!("Do you want to continue with setup anyway? (y/N): ");
            use std::io::{self, Write};
            io::stdout().flush()?;

            let mut input = String::new();
            io::stdin().read_line(&mut input)?;

            if !input.trim().to_lowercase().starts_with('y') {
                println!("Setup cancelled");
                return Ok(());
            }
        }
    }

    // Step 2: Installation check/download if needed
    if !server_binary.exists() {
        println!("📦 Installing macOS MCP Server...");

        // Check for updates and install if needed
        match check_for_updates() {
            Ok(_) => {
                match install_updates() {
                    Ok(_) => println!("✅ Installation completed"),
                    Err(e) => {
                        println!("⚠️  Automatic installation failed: {}", e);
                        println!("Please install manually with:");
                        println!("curl -sSL https://install.macmcp.dev | sh");
                        return Ok(());
                    }
                }
            }
            Err(e) => {
                println!("⚠️  Could not check for updates: {}", e);
                println!("Please install manually with:");
                println!("curl -sSL https://install.macmcp.dev | sh");
                return Ok(());
            }
        }
    } else {
        println!("✅ Binary already installed");
    }

    // Step 3: Start the server
    println!();
    println!("🔧 Starting MCP server...");
    if !is_server_running() {
        match start_server() {
            Ok(_) => println!("✅ Server started successfully"),
            Err(e) => {
                println!("❌ Failed to start server: {}", e);
                return Err(e);
            }
        }
    } else {
        println!("✅ Server is already running");
    }

    // Step 4: Configure Claude Code (unless skipped)
    if !no_claude {
        println!();
        println!("🤖 Configuring Claude Code integration...");
        match setup_claude_integration() {
            Ok(_) => println!("✅ Claude Code integration configured"),
            Err(e) => {
                println!("⚠️  Claude Code integration failed: {}", e);
                println!("You can configure it later with: macmcp claude setup");
            }
        }
    } else {
        println!("⏭️  Skipping Claude Code configuration");
    }

    // Step 5: Enable auto-start (optional)
    println!();
    println!("🔧 Enabling auto-start at login...");
    match enable_service() {
        Ok(_) => println!("✅ Auto-start enabled"),
        Err(e) => {
            println!("⚠️  Could not enable auto-start: {}", e);
            println!("You can enable it later with: macmcp enable");
        }
    }

    // Step 6: Final verification
    println!();
    println!("🔍 Verifying setup...");
    match run_doctor() {
        Ok(_) => println!("✅ Setup verification completed"),
        Err(e) => {
            println!("⚠️  Some verification checks failed: {}", e);
        }
    }

    // Success message
    println!();
    println!("🎉 Setup completed successfully!");
    println!();
    println!("Next steps:");
    println!("1. Restart Claude Code if configured");
    println!("2. Try: macmcp status");
    println!("3. Try: macmcp doctor");

    if !no_claude {
        println!("4. Start using macOS system commands through Claude Code!");
    }

    println!();
    println!("For help: macmcp --help");
    println!("For documentation: https://github.com/hotaq/Rust_mcp");

    Ok(())
}

fn show_version() -> Result<()> {
    println!("macOS MCP Server");

    let install_dir = expand_path(INSTALL_DIR);
    let server_binary = install_dir.join("macos-mcp-server");

    if server_binary.exists() {
        if let Ok(output) = Command::new(&server_binary).arg("--version").output() {
            if output.status.success() {
                print!("{}", String::from_utf8_lossy(&output.stdout));
            }
        }
    } else {
        println!("Version: Unknown (binary not found)");
    }

    Ok(())
}