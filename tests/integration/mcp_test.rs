//! MCP protocol integration tests

use anyhow::Result;
use macos_mcp_server::{config::Config, McpServer};
use serde_json::json;

#[tokio::test]
async fn test_mcp_initialize() -> Result<()> {
    let config = Config::default();
    let server = McpServer::new(config).await?;

    // Initialize request
    let init_request = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": {
                "name": "test-client",
                "version": "1.0.0"
            }
        }
    });

    let response = server.handle_mcp_message(&init_request.to_string()).await?;
    assert!(response.is_some());

    let response_json: serde_json::Value = serde_json::from_str(&response.unwrap())?;
    assert_eq!(response_json["jsonrpc"], "2.0");
    assert_eq!(response_json["id"], 1);
    assert!(response_json["result"].is_some());
    assert!(response_json["error"].is_none());

    // Check server is initialized
    assert!(server.is_mcp_initialized().await);

    Ok(())
}

#[tokio::test]
async fn test_mcp_tools_list() -> Result<()> {
    let config = Config::default();
    let server = McpServer::new(config).await?;

    // First initialize
    let init_request = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2024-11-05",
            "capabilities": {}
        }
    });

    server.handle_mcp_message(&init_request.to_string()).await?;

    // Send initialized notification
    let init_notification = json!({
        "jsonrpc": "2.0",
        "method": "notifications/initialized"
    });

    server.handle_mcp_message(&init_notification.to_string()).await?;

    // List tools
    let tools_request = json!({
        "jsonrpc": "2.0",
        "id": 2,
        "method": "tools/list"
    });

    let response = server.handle_mcp_message(&tools_request.to_string()).await?;
    assert!(response.is_some());

    let response_json: serde_json::Value = serde_json::from_str(&response.unwrap())?;
    assert_eq!(response_json["jsonrpc"], "2.0");
    assert_eq!(response_json["id"], 2);
    assert!(response_json["result"]["tools"].is_array());

    Ok(())
}

#[tokio::test]
async fn test_invalid_method() -> Result<()> {
    let config = Config::default();
    let server = McpServer::new(config).await?;

    // Invalid method request
    let invalid_request = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "invalid_method",
        "params": {}
    });

    let response = server.handle_mcp_message(&invalid_request.to_string()).await?;
    assert!(response.is_some());

    let response_json: serde_json::Value = serde_json::from_str(&response.unwrap())?;
    assert!(response_json["error"].is_some());
    assert_eq!(response_json["error"]["code"], -32603); // Internal error

    Ok(())
}

#[tokio::test]
async fn test_parse_error() -> Result<()> {
    let config = Config::default();
    let server = McpServer::new(config).await?;

    // Invalid JSON
    let invalid_json = "{ invalid json }";

    let response = server.handle_mcp_message(invalid_json).await?;
    assert!(response.is_some());

    let response_json: serde_json::Value = serde_json::from_str(&response.unwrap())?;
    assert!(response_json["error"].is_some());

    Ok(())
}