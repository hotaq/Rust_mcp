//! Tool schema definitions and validation
//!
//! This module provides JSON schema definitions for MCP tools
//! and validation logic for tool parameters and responses.

use anyhow::{anyhow, Result};
use serde_json::{json, Value};
use std::collections::HashMap;
use tracing::{debug, warn};

/// Tool schema definition
#[derive(Debug, Clone)]
pub struct ToolSchema {
    pub name: String,
    pub description: String,
    pub parameters: Value,
    pub response: Value,
    pub examples: Vec<Value>,
}

impl ToolSchema {
    pub fn new(
        name: String,
        description: String,
        parameters: Value,
        response: Value,
        examples: Vec<Value>,
    ) -> Self {
        Self {
            name,
            description,
            parameters,
            response,
            examples,
        }
    }

    /// Generate JSON schema for this tool
    pub fn to_json_schema(&self) -> Value {
        json!({
            "name": self.name,
            "description": self.description,
            "inputSchema": {
                "type": "object",
                "properties": self.parameters,
                "required": self.get_required_parameters()
            },
            "responseSchema": self.response,
            "examples": self.examples
        })
    }

    /// Get list of required parameters from the schema
    fn get_required_parameters(&self) -> Vec<String> {
        let mut required = Vec::new();

        if let Some(properties) = self.parameters.as_object() {
            for (name, schema) in properties {
                if let Some(obj) = schema.as_object() {
                    if obj.get("required").and_then(|v| v.as_bool()).unwrap_or(false) {
                        required.push(name.clone());
                    }
                }
            }
        }

        required
    }

    /// Validate tool input parameters
    pub fn validate_input(&self, input: &Value) -> Result<()> {
        debug!("Validating input for tool '{}': {}", self.name, input);

        if let Some(expected_params) = self.parameters.as_object() {
            if let Some(input_obj) = input.as_object() {
                // Check for required parameters
                for (param_name, param_schema) in expected_params {
                    if let Some(schema_obj) = param_schema.as_object() {
                        let is_required = schema_obj.get("required")
                            .and_then(|v| v.as_bool())
                            .unwrap_or(false);

                        if is_required && !input_obj.contains_key(param_name) {
                            return Err(anyhow!(
                                "Missing required parameter '{}' for tool '{}'",
                                param_name, self.name
                            ));
                        }

                        // Validate parameter type and constraints
                        if let Some(param_value) = input_obj.get(param_name) {
                            self.validate_parameter(param_name, param_value, param_schema)?;
                        }
                    }
                }

                // Check for unknown parameters
                for param_name in input_obj.keys() {
                    if !expected_params.contains_key(param_name) {
                        warn!("Unknown parameter '{}' for tool '{}'", param_name, self.name);
                    }
                }
            } else {
                return Err(anyhow!("Input must be a JSON object for tool '{}'", self.name));
            }
        }

        debug!("Input validation successful for tool '{}'", self.name);
        Ok(())
    }

    /// Validate individual parameter
    fn validate_parameter(&self, name: &str, value: &Value, schema: &Value) -> Result<()> {
        if let Some(schema_obj) = schema.as_object() {
            // Type validation
            if let Some(expected_type) = schema_obj.get("type").and_then(|v| v.as_str()) {
                self.validate_type(name, value, expected_type)?;
            }

            // Pattern validation for strings
            if let Some(pattern) = schema_obj.get("pattern").and_then(|v| v.as_str()) {
                if let Some(value_str) = value.as_str() {
                    let regex = regex::Regex::new(pattern)
                        .map_err(|e| anyhow!("Invalid regex pattern '{}': {}", pattern, e))?;

                    if !regex.is_match(value_str) {
                        return Err(anyhow!(
                            "Parameter '{}' does not match required pattern '{}'",
                            name, pattern
                        ));
                    }
                }
            }

            // Enum validation
            if let Some(enum_values) = schema_obj.get("enum").and_then(|v| v.as_array()) {
                if !enum_values.contains(value) {
                    return Err(anyhow!(
                        "Parameter '{}' must be one of: {:?}",
                        name, enum_values
                    ));
                }
            }

            // Range validation for numbers
            if let Some(min_val) = schema_obj.get("minimum") {
                if let Some(num_val) = value.as_f64() {
                    if let Some(min_f64) = min_val.as_f64() {
                        if num_val < min_f64 {
                            return Err(anyhow!(
                                "Parameter '{}' must be >= {}, got {}",
                                name, min_f64, num_val
                            ));
                        }
                    }
                }
            }

            if let Some(max_val) = schema_obj.get("maximum") {
                if let Some(num_val) = value.as_f64() {
                    if let Some(max_f64) = max_val.as_f64() {
                        if num_val > max_f64 {
                            return Err(anyhow!(
                                "Parameter '{}' must be <= {}, got {}",
                                name, max_f64, num_val
                            ));
                        }
                    }
                }
            }

            // Length validation for strings and arrays
            if let Some(min_len) = schema_obj.get("minLength") {
                if let Some(value_str) = value.as_str() {
                    if let Some(min_usize) = min_len.as_u64() {
                        if value_str.len() < min_usize as usize {
                            return Err(anyhow!(
                                "Parameter '{}' must be at least {} characters long, got {}",
                                name, min_usize, value_str.len()
                            ));
                        }
                    }
                }
            }

            if let Some(max_len) = schema_obj.get("maxLength") {
                if let Some(value_str) = value.as_str() {
                    if let Some(max_usize) = max_len.as_u64() {
                        if value_str.len() > max_usize as usize {
                            return Err(anyhow!(
                                "Parameter '{}' must be at most {} characters long, got {}",
                                name, max_usize, value_str.len()
                            ));
                        }
                    }
                }
            }
        }

        Ok(())
    }

    /// Validate parameter type
    fn validate_type(&self, name: &str, value: &Value, expected_type: &str) -> Result<()> {
        let is_valid = match expected_type {
            "string" => value.is_string(),
            "number" => value.is_number(),
            "integer" => value.is_i64() || value.is_u64(),
            "boolean" => value.is_boolean(),
            "array" => value.is_array(),
            "object" => value.is_object(),
            _ => false,
        };

        if !is_valid {
            return Err(anyhow!(
                "Parameter '{}' must be of type '{}', got {:?}",
                name, expected_type, value
            ));
        }

        Ok(())
    }

    /// Validate tool response
    pub fn validate_response(&self, response: &Value) -> Result<()> {
        debug!("Validating response for tool '{}': {}", self.name, response);

        // Basic response validation - ensure it has a status field
        if let Some(obj) = response.as_object() {
            if !obj.contains_key("status") {
                return Err(anyhow!("Response missing required 'status' field"));
            }

            if let Some(status) = obj.get("status").and_then(|v| v.as_str()) {
                match status {
                    "success" | "error" | "partial" => {
                        // Valid status values
                    }
                    _ => {
                        return Err(anyhow!(
                            "Invalid status value '{}', must be 'success', 'error', or 'partial'",
                            status
                        ));
                    }
                }
            } else {
                return Err(anyhow!("Status field must be a string"));
            }
        } else {
            return Err(anyhow!("Response must be a JSON object"));
        }

        debug!("Response validation successful for tool '{}'", self.name);
        Ok(())
    }
}

/// Registry for tool schemas
pub struct ToolSchemaRegistry {
    schemas: HashMap<String, ToolSchema>,
}

impl ToolSchemaRegistry {
    pub fn new() -> Self {
        Self {
            schemas: HashMap::new(),
        }
    }

    /// Register a tool schema
    pub fn register(&mut self, schema: ToolSchema) -> Result<()> {
        let name = schema.name.clone();

        if self.schemas.contains_key(&name) {
            return Err(anyhow!("Tool schema '{}' already registered", name));
        }

        self.schemas.insert(name, schema);
        Ok(())
    }

    /// Get a tool schema by name
    pub fn get(&self, name: &str) -> Option<&ToolSchema> {
        self.schemas.get(name)
    }

    /// Get all tool schemas
    pub fn get_all(&self) -> Vec<&ToolSchema> {
        self.schemas.values().collect()
    }

    /// Validate input for a specific tool
    pub fn validate_input(&self, tool_name: &str, input: &Value) -> Result<()> {
        let schema = self.schemas.get(tool_name)
            .ok_or_else(|| anyhow!("No schema found for tool '{}'", tool_name))?;

        schema.validate_input(input)
    }

    /// Validate response for a specific tool
    pub fn validate_response(&self, tool_name: &str, response: &Value) -> Result<()> {
        let schema = self.schemas.get(tool_name)
            .ok_or_else(|| anyhow!("No schema found for tool '{}'", tool_name))?;

        schema.validate_response(response)
    }

    /// Generate all tool schemas as JSON
    pub fn generate_schema_manifest(&self) -> Value {
        let mut schemas = Vec::new();

        for (_, schema) in &self.schemas {
            schemas.push(schema.to_json_schema());
        }

        json!({
            "version": "1.0.0",
            "tools": schemas,
            "count": schemas.len()
        })
    }
}

/// Create default tool schemas
pub fn create_default_tool_schemas() -> ToolSchemaRegistry {
    let mut registry = ToolSchemaRegistry::new();

    // File Read Tool Schema
    let file_read_schema = ToolSchema::new(
        "file_read".to_string(),
        "Read the contents of a file with security validation".to_string(),
        json!({
            "path": {
                "type": "string",
                "description": "Path to the file to read",
                "required": true,
                "minLength": 1,
                "pattern": "^[^<>:\"|?*]+$"
            }
        }),
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string"},
                "content": {"type": "string"},
                "size": {"type": "integer"},
                "last_modified": {"type": "integer"},
                "status": {"type": "string", "enum": ["success", "error"]}
            },
            "required": ["path", "content", "size", "status"]
        }),
        vec![
            json!({
                "input": {"path": "/tmp/example.txt"},
                "output": {
                    "path": "/tmp/example.txt",
                    "content": "Hello, World!",
                    "size": 13,
                    "last_modified": 1640995200,
                    "status": "success"
                }
            })
        ],
    );
    registry.register(file_read_schema).unwrap();

    // File Write Tool Schema
    let file_write_schema = ToolSchema::new(
        "file_write".to_string(),
        "Write content to a file with security validation".to_string(),
        json!({
            "path": {
                "type": "string",
                "description": "Path to the file to write",
                "required": true,
                "minLength": 1,
                "pattern": "^[^<>:\"|?*]+$"
            },
            "content": {
                "type": "string",
                "description": "Content to write to the file",
                "required": true
            }
        }),
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string"},
                "size": {"type": "integer"},
                "status": {"type": "string", "enum": ["success", "error"]},
                "message": {"type": "string"}
            },
            "required": ["path", "size", "status"]
        }),
        vec![
            json!({
                "input": {
                    "path": "/tmp/output.txt",
                    "content": "Hello, World!"
                },
                "output": {
                    "path": "/tmp/output.txt",
                    "size": 13,
                    "status": "success",
                    "message": "File written successfully"
                }
            })
        ],
    );
    registry.register(file_write_schema).unwrap();

    // File List Tool Schema
    let file_list_schema = ToolSchema::new(
        "file_list".to_string(),
        "List files and directories in a path with security validation".to_string(),
        json!({
            "path": {
                "type": "string",
                "description": "Path to the directory to list",
                "required": false,
                "default": ".",
                "minLength": 1,
                "pattern": "^[^<>:\"|?*]+$"
            }
        }),
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string"},
                "entries": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "name": {"type": "string"},
                            "path": {"type": "string"},
                            "is_directory": {"type": "boolean"},
                            "size": {"type": "integer"},
                            "last_modified": {"type": "integer"}
                        },
                        "required": ["name", "path", "is_directory", "size"]
                    }
                },
                "count": {"type": "integer"},
                "status": {"type": "string", "enum": ["success", "error"]}
            },
            "required": ["path", "entries", "count", "status"]
        }),
        vec![
            json!({
                "input": {"path": "/tmp"},
                "output": {
                    "path": "/tmp",
                    "entries": [
                        {
                            "name": "example.txt",
                            "path": "/tmp/example.txt",
                            "is_directory": false,
                            "size": 13,
                            "last_modified": 1640995200
                        }
                    ],
                    "count": 1,
                    "status": "success"
                }
            })
        ],
    );
    registry.register(file_list_schema).unwrap();

    // File Delete Tool Schema
    let file_delete_schema = ToolSchema::new(
        "file_delete".to_string(),
        "Delete a file or directory with security validation".to_string(),
        json!({
            "path": {
                "type": "string",
                "description": "Path to the file or directory to delete",
                "required": true,
                "minLength": 1,
                "pattern": "^[^<>:\"|?*]+$"
            }
        }),
        json!({
            "type": "object",
            "properties": {
                "path": {"type": "string"},
                "type": {"type": "string", "enum": ["file", "directory"]},
                "status": {"type": "string", "enum": ["success", "error"]},
                "message": {"type": "string"}
            },
            "required": ["path", "type", "status"]
        }),
        vec![
            json!({
                "input": {"path": "/tmp/old_file.txt"},
                "output": {
                    "path": "/tmp/old_file.txt",
                    "type": "file",
                    "status": "success",
                    "message": "Successfully deleted"
                }
            })
        ],
    );
    registry.register(file_delete_schema).unwrap();

    // Process List Tool Schema
    let process_list_schema = ToolSchema::new(
        "process_list".to_string(),
        "List running processes".to_string(),
        json!({}),
        json!({
            "type": "object",
            "properties": {
                "processes": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "pid": {"type": "integer"},
                            "name": {"type": "string"},
                            "cmd": {"type": "string"},
                            "cpu_usage": {"type": "number"},
                            "memory_usage": {"type": "integer"},
                            "status": {"type": "string"},
                            "user": {"type": "string"}
                        },
                        "required": ["pid", "name", "cpu_usage", "memory_usage"]
                    }
                },
                "count": {"type": "integer"},
                "status": {"type": "string", "enum": ["success", "error"]}
            },
            "required": ["processes", "count", "status"]
        }),
        vec![
            json!({
                "input": {},
                "output": {
                    "processes": [
                        {
                            "pid": 1234,
                            "name": "chrome",
                            "cmd": "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
                            "cpu_usage": 15.2,
                            "memory_usage": 524288,
                            "status": "Running",
                            "user": "john"
                        }
                    ],
                    "count": 1,
                    "status": "success"
                }
            })
        ],
    );
    registry.register(process_list_schema).unwrap();

    // Process Terminate Tool Schema
    let process_terminate_schema = ToolSchema::new(
        "process_terminate".to_string(),
        "Terminate a running process with security validation".to_string(),
        json!({
            "pid": {
                "type": "integer",
                "description": "Process ID to terminate",
                "required": true,
                "minimum": 1
            }
        }),
        json!({
            "type": "object",
            "properties": {
                "pid": {"type": "integer"},
                "signal": {"type": "string"},
                "status": {"type": "string", "enum": ["success", "error"]},
                "message": {"type": "string"}
            },
            "required": ["pid", "signal", "status"]
        }),
        vec![
            json!({
                "input": {"pid": 1234},
                "output": {
                    "pid": 1234,
                    "signal": "SIGTERM",
                    "status": "success",
                    "message": "Process termination signal sent"
                }
            })
        ],
    );
    registry.register(process_terminate_schema).unwrap();

    // System Info Tool Schema
    let system_info_schema = ToolSchema::new(
        "system_info".to_string(),
        "Get comprehensive system information".to_string(),
        json!({}),
        json!({
            "type": "object",
            "properties": {
                "os": {"type": "string"},
                "arch": {"type": "string"},
                "hostname": {"type": "string"},
                "memory": {
                    "type": "object",
                    "properties": {
                        "total": {"type": "integer"},
                        "used": {"type": "integer"},
                        "available": {"type": "integer"},
                        "usage_percent": {"type": "number"}
                    },
                    "required": ["total", "used", "available", "usage_percent"]
                },
                "cpu": {
                    "type": "object",
                    "properties": {
                        "count": {"type": "integer"},
                        "usage_percent": {"type": "number"},
                        "brand": {"type": "string"}
                    },
                    "required": ["count", "usage_percent"]
                },
                "uptime": {"type": "integer"},
                "status": {"type": "string", "enum": ["success", "error"]}
            },
            "required": ["os", "memory", "cpu", "uptime", "status"]
        }),
        vec![
            json!({
                "input": {},
                "output": {
                    "os": "macos",
                    "arch": "x86_64",
                    "hostname": "MacBook-Pro.local",
                    "memory": {
                        "total": 17179869184_i64,
                        "used": 8589934592_i64,
                        "available": 8589934592_i64,
                        "usage_percent": 50.0
                    },
                    "cpu": {
                        "count": 8,
                        "usage_percent": 25.5,
                        "brand": "Intel(R) Core(TM) i7-8559U"
                    },
                    "uptime": 86400,
                    "status": "success"
                }
            })
        ],
    );
    registry.register(system_info_schema).unwrap();

    // Network Status Tool Schema
    let network_status_schema = ToolSchema::new(
        "network_status".to_string(),
        "Get network status and interface information".to_string(),
        json!({}),
        json!({
            "type": "object",
            "properties": {
                "interfaces": {
                    "type": "array",
                    "items": {
                        "type": "object",
                        "properties": {
                            "name": {"type": "string"},
                            "received": {"type": "integer"},
                            "transmitted": {"type": "integer"}
                        }
                    }
                },
                "count": {"type": "integer"},
                "message": {"type": "string"},
                "note": {"type": "string"},
                "status": {"type": "string", "enum": ["success", "limited", "error"]}
            },
            "required": ["interfaces", "count", "status"]
        }),
        vec![
            json!({
                "input": {},
                "output": {
                    "interfaces": [],
                    "count": 0,
                    "message": "Network interface monitoring requires elevated privileges",
                    "note": "Use system network commands like 'ifconfig' or 'netstat' for detailed network information",
                    "status": "limited"
                }
            })
        ],
    );
    registry.register(network_status_schema).unwrap();

    registry
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tool_schema_validation() {
        let registry = create_default_tool_schemas();

        // Test valid input for file_read
        let valid_input = json!({"path": "/tmp/test.txt"});
        assert!(registry.validate_input("file_read", &valid_input).is_ok());

        // Test invalid input (missing required parameter)
        let invalid_input = json!({});
        assert!(registry.validate_input("file_read", &invalid_input).is_err());

        // Test valid response
        let valid_response = json!({
            "path": "/tmp/test.txt",
            "content": "Hello, World!",
            "size": 13,
            "last_modified": 1640995200,
            "status": "success"
        });
        assert!(registry.validate_response("file_read", &valid_response).is_ok());

        // Test invalid response (missing status)
        let invalid_response = json!({
            "path": "/tmp/test.txt",
            "content": "Hello, World!",
            "size": 13
        });
        assert!(registry.validate_response("file_read", &invalid_response).is_err());
    }

    #[test]
    fn test_parameter_validation() {
        let schema = ToolSchema::new(
            "test".to_string(),
            "Test tool".to_string(),
            json!({
                "number_param": {
                    "type": "number",
                    "minimum": 0,
                    "maximum": 100
                },
                "string_param": {
                    "type": "string",
                    "minLength": 1,
                    "maxLength": 10
                }
            }),
            json!({}),
            vec![],
        );

        // Test valid parameters
        let valid_input = json!({
            "number_param": 50,
            "string_param": "hello"
        });
        assert!(schema.validate_input(&valid_input).is_ok());

        // Test invalid number (out of range)
        let invalid_number = json!({
            "number_param": 150,
            "string_param": "hello"
        });
        assert!(schema.validate_input(&invalid_number).is_err());

        // Test invalid string (too long)
        let invalid_string = json!({
            "number_param": 50,
            "string_param": "this_string_is_too_long"
        });
        assert!(schema.validate_input(&invalid_string).is_err());
    }
}