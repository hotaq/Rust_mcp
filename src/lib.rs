//! # macOS MCP Server
//!
//! A secure Model Context Protocol (MCP) server for macOS command execution with AI assistant integration.
//!
//! This server provides a secure bridge between AI assistants (Claude Code, Codex, Factory Droid)
//! and macOS system commands, featuring:
//! - Secure command execution with validation and authorization
//! - Command history and recall functionality
//! - Critical command editing and safety features
//! - Comprehensive audit logging
//! - Multi-client support with isolation
//!
//! ## Architecture
//!
//! The server is organized into several key modules:
//! - [`mcp`]: MCP protocol implementation and message handling
//! - [`security`]: Command validation, authorization, and security policies
//! - [`execution`]: Async command execution with process management
//! - [`history`]: Command history storage, search, and recall
//! - [`tools`]: Registered macOS system tools and their implementations
//! - [`client`]: Multi-client session management and authentication
//! - [`audit`]: Comprehensive logging and compliance reporting
//! - [`config`]: Configuration management and policy loading

pub mod audit;
pub mod authorization;
pub mod client;
pub mod config;
pub mod execution;
pub mod history;
pub mod mcp;
pub mod schemas;
pub mod security;
pub mod tools;

use anyhow::Result;
use std::sync::Arc;
use tracing::info;

/// Main server instance that coordinates all components
#[derive(Clone)]
pub struct McpServer {
    config: Arc<config::Config>,
    security_engine: Arc<security::SecurityEngine>,
    execution_engine: Arc<execution::ExecutionEngine>,
    history_manager: Arc<history::HistoryManager>,
    tool_registry: Arc<tokio::sync::Mutex<tools::ToolRegistry>>,
    client_manager: Arc<client::ClientManager>,
    audit_logger: Arc<audit::AuditLogger>,
    mcp_handler: Arc<tokio::sync::Mutex<mcp::McpProtocolHandler>>,
}

impl McpServer {
    /// Create a new MCP server instance with the given configuration
    pub async fn new(config: config::Config) -> Result<Self> {
        info!("Initializing macOS MCP server v{}", env!("CARGO_PKG_VERSION"));

        let config = Arc::new(config);

        // Initialize components in dependency order
        let audit_logger = Arc::new(audit::AuditLogger::new(config.clone()).await?);
        let security_engine = Arc::new(security::SecurityEngine::new(config.clone()).await?);
        let history_manager = Arc::new(history::HistoryManager::new(config.clone()).await?);
        let execution_engine = Arc::new(execution::ExecutionEngine::new(
            config.clone(),
            security_engine.clone(),
            audit_logger.clone(),
        ).await?);
        let tool_registry = Arc::new(tokio::sync::Mutex::new(tools::ToolRegistry::new(config.clone()).await?));
        let client_manager = Arc::new(client::ClientManager::new(config.clone()).await?);
        let mcp_handler = Arc::new(tokio::sync::Mutex::new(mcp::McpProtocolHandler::new()));

        Ok(Self {
            config,
            security_engine,
            execution_engine,
            history_manager,
            tool_registry,
            client_manager,
            audit_logger,
            mcp_handler,
        })
    }

    /// Create a new MCP server instance using ConfigManager for configuration loading
    pub async fn new_with_manager() -> Result<Self> {
        info!("Initializing macOS MCP server v{}", env!("CARGO_PKG_VERSION"));

        // Load configuration using ConfigManager from standard locations
        let (config, _config_manager) = config::manager::ConfigManager::load_standard_locations().await?;
        let config = Arc::new(config);

        // Initialize components in dependency order
        let audit_logger = Arc::new(audit::AuditLogger::new(config.clone()).await?);
        let security_engine = Arc::new(security::SecurityEngine::new(config.clone()).await?);
        let history_manager = Arc::new(history::HistoryManager::new(config.clone()).await?);
        let execution_engine = Arc::new(execution::ExecutionEngine::new(
            config.clone(),
            security_engine.clone(),
            audit_logger.clone(),
        ).await?);
        let tool_registry = Arc::new(tokio::sync::Mutex::new(tools::ToolRegistry::new(config.clone()).await?));
        let client_manager = Arc::new(client::ClientManager::new(config.clone()).await?);
        let mcp_handler = Arc::new(tokio::sync::Mutex::new(mcp::McpProtocolHandler::new()));

        Ok(Self {
            config,
            security_engine,
            execution_engine,
            history_manager,
            tool_registry,
            client_manager,
            audit_logger,
            mcp_handler,
        })
    }

    /// Start the server and begin accepting connections
    pub async fn start(&self) -> Result<()> {
        info!("Starting MCP server on {}", self.config.server.listen_address);

        // Initialize MCP protocol handler
        self.initialize_mcp_handler().await?;

        // Initialize tool registry with default tools
        self.tool_registry.lock().await.register_default_tools().await?;

        // Register tools with MCP handler
        self.register_tools_with_mcp().await?;

        // Start client manager
        self.client_manager.start().await?;

        info!("MCP server started successfully");

        // Keep the server running
        tokio::signal::ctrl_c().await?;
        info!("Received shutdown signal");

        Ok(())
    }

    /// Initialize MCP protocol handler with basic configuration
    async fn initialize_mcp_handler(&self) -> Result<()> {
        let _mcp_handler = self.mcp_handler.lock().await;

        // The MCP handler is already initialized with default capabilities
        info!("MCP protocol handler initialized");

        Ok(())
    }

    /// Register tools from tool registry with MCP handler
    async fn register_tools_with_mcp(&self) -> Result<()> {
        let tool_registry = self.tool_registry.lock().await;
        let tools = tool_registry.get_tools();

        let mut mcp_handler = self.mcp_handler.lock().await;
        for tool in &tools {
            let tool_def = mcp::ToolDefinition {
                name: tool.name().to_string(),
                description: tool.description().to_string(),
                input_schema: serde_json::json!({
                    "type": "object",
                    "properties": {},
                    "required": []
                }),
            };
            mcp_handler.register_tool(tool_def);
        }

        info!("Registered {} tools with MCP handler", tools.len());
        Ok(())
    }

    /// Handle an incoming MCP message
    pub async fn handle_mcp_message(&self, json_message: &str) -> Result<Option<String>> {
        let mut mcp_handler = self.mcp_handler.lock().await;

        // Parse the message
        let message = mcp_handler.parse_message(json_message)?;

        // Handle the message
        let response = mcp_handler.handle_message(message).await?;

        // Serialize response if present
        match response {
            Some(resp) => {
                let json_response = mcp_handler.serialize_message(&resp)?;
                Ok(Some(json_response))
            }
            None => Ok(None), // Notification, no response
        }
    }

    /// Check if MCP server is initialized
    pub async fn is_mcp_initialized(&self) -> bool {
        self.mcp_handler.lock().await.is_initialized()
    }

    /// Get connected client information
    pub async fn get_client_info(&self) -> Option<mcp::ClientInfo> {
        self.mcp_handler.lock().await.get_client_info().cloned()
    }

    /// Gracefully shutdown the server
    pub async fn shutdown(&self) -> Result<()> {
        info!("Shutting down MCP server");

        self.client_manager.shutdown().await?;
        self.audit_logger.flush().await?;

        info!("MCP server shutdown complete");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_server_creation() {
        let config = config::Config::default();
        let server = McpServer::new(config).await;
        assert!(server.is_ok());
    }
}