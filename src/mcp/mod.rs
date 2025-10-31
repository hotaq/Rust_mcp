//! Model Context Protocol (MCP) implementation
//!
//! This module provides the core MCP protocol implementation including
//! JSON-RPC 2.0 message handling, tool registration, and client communication.

use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;

/// JSON-RPC 2.0 message identifier
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum JsonRpcId {
    Number(i64),
    String(String),
    Null,
}

/// JSON-RPC 2.0 request message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcRequest {
    pub jsonrpc: String,
    pub method: String,
    pub params: Option<Value>,
    pub id: JsonRpcId,
}

/// JSON-RPC 2.0 response message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcResponse {
    pub jsonrpc: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcError>,
    pub id: JsonRpcId,
}

/// JSON-RPC 2.0 error structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcError {
    pub code: i32,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

/// JSON-RPC 2.0 notification message (no response expected)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcNotification {
    pub jsonrpc: String,
    pub method: String,
    pub params: Option<Value>,
}

/// MCP protocol message (union of request, response, and notification)
#[derive(Debug, Clone)]
pub enum McpMessage {
    Request(JsonRpcRequest),
    Response(JsonRpcResponse),
    Notification(JsonRpcNotification),
}

/// MCP server capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerCapabilities {
    pub tools: ToolCapabilities,
    pub logging: Option<LoggingCapabilities>,
    pub resources: Option<ResourceCapabilities>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCapabilities {
    pub list_changed: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingCapabilities {
    pub level: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceCapabilities {
    pub subscribe: Option<bool>,
    pub list_changed: Option<bool>,
}

/// Initialize request parameters
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitializeParams {
    pub protocol_version: String,
    pub capabilities: ClientCapabilities,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub client_info: Option<ClientInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace: Option<TraceValue>,
}

/// Client capabilities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientCapabilities {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub experimental: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sampling: Option<Value>,
}

/// Client information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientInfo {
    pub name: String,
    pub version: String,
}

/// Trace value
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TraceValue {
    Off,
    Messages,
    Verbose,
}

/// Initialize response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitializeResult {
    pub protocol_version: String,
    pub capabilities: ServerCapabilities,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub server_info: Option<ServerInfo>,
}

/// Server information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerInfo {
    pub name: String,
    pub version: String,
}

/// MCP server implementation
pub struct McpProtocolHandler {
    tools: HashMap<String, ToolDefinition>,
    server_capabilities: ServerCapabilities,
    client_info: Option<ClientInfo>,
    initialized: bool,
}

impl McpProtocolHandler {
    pub fn new() -> Self {
        Self {
            tools: HashMap::new(),
            server_capabilities: ServerCapabilities {
                tools: ToolCapabilities {
                    list_changed: Some(true),
                },
                logging: Some(LoggingCapabilities {
                    level: Some("info".to_string()),
                }),
                resources: None,
            },
            client_info: None,
            initialized: false,
        }
    }

    /// Register a new tool
    pub fn register_tool(&mut self, tool: ToolDefinition) {
        self.tools.insert(tool.name.clone(), tool);
    }

    /// Get all registered tools
    pub fn get_tools(&self) -> Vec<ToolDefinition> {
        self.tools.values().cloned().collect()
    }

    /// Get a specific tool by name
    pub fn get_tool(&self, name: &str) -> Option<&ToolDefinition> {
        self.tools.get(name)
    }

    /// Parse a JSON string into an MCP message
    pub fn parse_message(&self, json: &str) -> Result<McpMessage> {
        let value: Value = serde_json::from_str(json)?;

        if let Some(_id) = value.get("id") {
            if value.get("method").is_some() {
                // Request message
                let request: JsonRpcRequest = serde_json::from_value(value)?;
                Ok(McpMessage::Request(request))
            } else {
                // Response message
                let response: JsonRpcResponse = serde_json::from_value(value)?;
                Ok(McpMessage::Response(response))
            }
        } else {
            // Notification message
            let notification: JsonRpcNotification = serde_json::from_value(value)?;
            Ok(McpMessage::Notification(notification))
        }
    }

    /// Serialize an MCP message to JSON
    pub fn serialize_message(&self, message: &McpMessage) -> Result<String> {
        let json = match message {
            McpMessage::Request(req) => serde_json::to_value(req)?,
            McpMessage::Response(resp) => serde_json::to_value(resp)?,
            McpMessage::Notification(notif) => serde_json::to_value(notif)?,
        };
        Ok(serde_json::to_string(&json)?)
    }

    /// Handle an incoming MCP message
    pub async fn handle_message(&mut self, message: McpMessage) -> Result<Option<McpMessage>> {
        match message {
            McpMessage::Request(request) => {
                let response = self.handle_request(request).await?;
                Ok(Some(McpMessage::Response(response)))
            }
            McpMessage::Notification(notification) => {
                self.handle_notification(notification).await?;
                Ok(None)
            }
            McpMessage::Response(_) => {
                // Server shouldn't receive responses
                Err(anyhow!("Unexpected response message received"))
            }
        }
    }

    /// Handle a JSON-RPC request
    async fn handle_request(&mut self, request: JsonRpcRequest) -> Result<JsonRpcResponse> {
        let result = match request.method.as_str() {
            "initialize" => self.handle_initialize(request.params).await,
            "tools/list" => self.handle_tools_list(request.params).await,
            "tools/call" => self.handle_tools_call(request.params).await,
            _ => Err(anyhow!("Unknown method: {}", request.method)),
        };

        match result {
            Ok(result_value) => Ok(JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                result: Some(result_value),
                error: None,
                id: request.id,
            }),
            Err(e) => Ok(JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                result: None,
                error: Some(JsonRpcError {
                    code: -32603, // Internal error
                    message: e.to_string(),
                    data: None,
                }),
                id: request.id,
            }),
        }
    }

    /// Handle a JSON-RPC notification
    async fn handle_notification(&mut self, notification: JsonRpcNotification) -> Result<()> {
        match notification.method.as_str() {
            "notifications/initialized" => {
                self.initialized = true;
            }
            "notifications/tools/list_changed" => {
                // Tool list changed notification
            }
            _ => {
                // Ignore unknown notifications
            }
        }
        Ok(())
    }

    /// Handle initialize request
    async fn handle_initialize(&mut self, params: Option<Value>) -> Result<Value> {
        if self.initialized {
            return Err(anyhow!("Server already initialized"));
        }

        let params = params.ok_or_else(|| anyhow!("Missing initialize parameters"))?;
        let init_params: InitializeParams = serde_json::from_value(params)
            .map_err(|e| anyhow!("Invalid initialize parameters: {}", e))?;

        self.client_info = init_params.client_info;

        let result = InitializeResult {
            protocol_version: "2024-11-05".to_string(),
            capabilities: self.server_capabilities.clone(),
            server_info: Some(ServerInfo {
                name: "macos-mcp-server".to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
            }),
        };

        Ok(serde_json::to_value(result)?)
    }

    /// Handle tools/list request
    async fn handle_tools_list(&self, _params: Option<Value>) -> Result<Value> {
        let tools: Vec<Value> = self.tools
            .values()
            .map(|tool| {
                serde_json::json!({
                    "name": tool.name,
                    "description": tool.description,
                    "inputSchema": tool.input_schema
                })
            })
            .collect();

        Ok(serde_json::json!({ "tools": tools }))
    }

    /// Handle tools/call request
    async fn handle_tools_call(&self, params: Option<Value>) -> Result<Value> {
        let params = params.ok_or_else(|| anyhow!("Missing tool call parameters"))?;
        let name = params
            .get("name")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("Missing tool name"))?;

        let arguments = params.get("arguments").cloned().unwrap_or(Value::Object(Default::default()));

        // This will be implemented when we have actual tool execution
        Err(anyhow!("Tool execution not yet implemented for: {}", name))
    }

    /// Check if the server is initialized
    pub fn is_initialized(&self) -> bool {
        self.initialized
    }

    /// Get client information if available
    pub fn get_client_info(&self) -> Option<&ClientInfo> {
        self.client_info.as_ref()
    }
}

impl Default for McpProtocolHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    pub name: String,
    pub description: String,
    pub input_schema: Value,
}

/// JSON-RPC error codes
pub mod error_codes {
    pub const PARSE_ERROR: i32 = -32700;
    pub const INVALID_REQUEST: i32 = -32600;
    pub const METHOD_NOT_FOUND: i32 = -32601;
    pub const INVALID_PARAMS: i32 = -32602;
    pub const INTERNAL_ERROR: i32 = -32603;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_request() {
        let json = r#"
        {
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2024-11-05",
                "capabilities": {}
            }
        }
        "#;

        let handler = McpProtocolHandler::new();
        let message = handler.parse_message(json).unwrap();

        match message {
            McpMessage::Request(req) => {
                assert_eq!(req.method, "initialize");
                assert_eq!(req.id, JsonRpcId::Number(1));
            }
            _ => panic!("Expected request message"),
        }
    }

    #[test]
    fn test_serialize_response() {
        let response = JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            result: Some(serde_json::json!({"status": "ok"})),
            error: None,
            id: JsonRpcId::Number(1),
        };

        let handler = McpProtocolHandler::new();
        let message = McpMessage::Response(response);
        let json = handler.serialize_message(&message).unwrap();

        let parsed: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed["jsonrpc"], "2.0");
        assert_eq!(parsed["id"], 1);
        assert_eq!(parsed["result"]["status"], "ok");
    }
}