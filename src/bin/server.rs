//! macOS MCP Server Binary
//!
//! Entry point for the macOS MCP server application.

use anyhow::Result;
use clap::Parser;
use macos_mcp_server::{config::{Config, manager::ConfigManager}, McpServer};
use tracing::{info, error, warn};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[derive(Parser)]
#[command(name = "macos-mcp-server")]
#[command(about = "A secure MCP server for macOS command execution with AI assistant integration")]
#[command(version)]
struct Args {
    /// Configuration file path (if not specified, will search standard locations)
    #[arg(short, long)]
    config: Option<String>,

    /// Configuration directory path
    #[arg(long)]
    config_dir: Option<String>,

    /// Use default configuration (ignore config files)
    #[arg(long)]
    default_config: bool,

    /// Create default configuration files
    #[arg(long)]
    create_defaults: bool,

    /// Log level (trace, debug, info, warn, error)
    #[arg(short, long, default_value = "info")]
    log_level: String,

    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,

    /// Run in foreground (don't daemonize)
    #[arg(short, long)]
    foreground: bool,

    /// Run in stdio mode for MCP communication
    #[arg(long)]
    stdio: bool,

    /// Run as a system service
    #[arg(long)]
    service: bool,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // Initialize logging
    init_logging(&args.log_level, args.verbose)?;

    info!("Starting macOS MCP Server v{}", env!("CARGO_PKG_VERSION"));

    // Handle configuration loading and create defaults if requested
    if args.create_defaults {
        info!("Creating default configuration files");
        let manager = if let Some(ref config_dir) = args.config_dir {
            ConfigManager::new(config_dir)
        } else {
            ConfigManager::default()
        };
        manager.create_defaults().await?;
        info!("Default configuration files created successfully");
        return Ok(());
    }

    // Handle configuration loading based on arguments
    let server = if args.default_config {
        info!("Using default configuration");
        McpServer::new(Config::default()).await?
    } else if let Some(ref config_dir) = args.config_dir {
        info!("Loading configuration from directory: {}", config_dir);
        let (config, _) = ConfigManager::from_directory(config_dir).await?;
        McpServer::new(config).await?
    } else if let Some(ref config_path) = args.config {
        info!("Loading configuration from file: {}", config_path);
        let config = Config::load_with_fallback(config_path).await?;
        McpServer::new(config).await?
    } else {
        info!("Loading configuration from standard locations");
        McpServer::new_with_manager().await?
    };

    // Start the server
    if let Err(e) = server.start().await {
        error!("Server error: {}", e);
        return Err(e);
    }

    // Wait for shutdown signal
    tokio::signal::ctrl_c().await?;
    info!("Received shutdown signal");

    // Graceful shutdown
    server.shutdown().await?;

    Ok(())
}

/// Initialize the logging system with the specified level and verbosity
fn init_logging(level: &str, verbose: bool) -> Result<()> {
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| {
            let base_level = if verbose { "debug" } else { level };
            tracing_subscriber::EnvFilter::new(base_level)
        });

    tracing_subscriber::registry()
        .with(filter)
        .with(tracing_subscriber::fmt::layer().with_writer(std::io::stdout))
        .init();

    Ok(())
}