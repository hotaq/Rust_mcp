//! Basic integration tests for the MCP server

use anyhow::Result;
use macos_mcp_server::{config::Config, McpServer};

#[tokio::test]
async fn test_server_creation() -> Result<()> {
    let config = Config::default();
    let server = McpServer::new(config).await?;
    assert!(true, "Server created successfully");
    Ok(())
}

#[tokio::test]
async fn test_configuration_loading() -> Result<()> {
    let config = Config::default();
    assert_eq!(config.server.listen_address, "127.0.0.1:8080");
    assert_eq!(config.server.max_clients, 10);
    assert!(config.security.enable_sandbox);
    Ok(())
}