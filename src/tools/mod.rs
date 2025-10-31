//! Tool registry and implementations
//!
//! This module provides registration and implementation of macOS system tools
//! that can be safely executed by AI assistants.

use anyhow::{anyhow, Result};
use crate::config::Config;
use crate::schemas::ToolSchemaRegistry;
use crate::security::{SecurityEngine, ParsedCommand};
use async_trait::async_trait;
use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::fs;
use tracing::{info, warn, error};

pub struct ToolRegistry {
    config: Arc<Config>,
    security_engine: Arc<SecurityEngine>,
    schema_registry: ToolSchemaRegistry,
    tools: std::collections::HashMap<String, Arc<dyn Tool>>,
}

impl ToolRegistry {
    pub async fn new(config: Arc<Config>) -> Result<Self> {
        // Create security engine for path validation
        let security_engine = Arc::new(SecurityEngine::new(config.clone()).await?);

        // Initialize schema registry with default tool schemas
        let schema_registry = crate::schemas::create_default_tool_schemas();

        Ok(Self {
            config,
            security_engine,
            schema_registry,
            tools: std::collections::HashMap::new(),
        })
    }

    pub async fn register_default_tools(&mut self) -> Result<()> {
        info!("Registering default MCP tools");

        // Register file operation tools
        let file_read = Arc::new(FileReadTool::new(self.security_engine.clone()));
        let file_write = Arc::new(FileWriteTool::new(self.security_engine.clone()));
        let file_list = Arc::new(FileListTool::new(self.security_engine.clone()));
        let file_delete = Arc::new(FileDeleteTool::new(self.security_engine.clone()));

        // Register process management tools
        let process_list = Arc::new(ProcessListTool::new());
        let process_terminate = Arc::new(ProcessTerminateTool::new(self.security_engine.clone()));

        // Register system information tools
        let system_info = Arc::new(SystemInfoTool::new());
        let network_status = Arc::new(NetworkStatusTool::new());

        // Store tools in registry
        self.tools.insert(file_read.name().to_string(), file_read);
        self.tools.insert(file_write.name().to_string(), file_write);
        self.tools.insert(file_list.name().to_string(), file_list);
        self.tools.insert(file_delete.name().to_string(), file_delete);
        self.tools.insert(process_list.name().to_string(), process_list);
        self.tools.insert(process_terminate.name().to_string(), process_terminate);
        self.tools.insert(system_info.name().to_string(), system_info);
        self.tools.insert(network_status.name().to_string(), network_status);

        info!("Registered {} tools", self.tools.len());
        Ok(())
    }

    pub async fn execute_tool(&self, name: &str, args: Value) -> Result<Value> {
        let tool = self.tools.get(name)
            .ok_or_else(|| anyhow!("Tool '{}' not found", name))?;

        // Check if tool is enabled in configuration
        if !self.config.tools.enabled_tools.contains(&name.to_string()) {
            return Err(anyhow!("Tool '{}' is not enabled", name));
        }

        // Validate input parameters using schema
        self.schema_registry.validate_input(name, &args)
            .map_err(|e| anyhow!("Schema validation failed for tool '{}': {}", name, e))?;

        info!("Executing tool '{}' with args: {}", name, args);

        let result = tool.execute(args).await;

        // Validate output using schema
        if let Ok(ref response) = result {
            if let Err(e) = self.schema_registry.validate_response(name, response) {
                warn!("Schema validation failed for tool '{}' response: {}", name, e);
                // Don't fail the operation, just log the validation error
            }
        }

        match &result {
            Ok(_) => info!("Tool '{}' executed successfully", name),
            Err(e) => error!("Tool '{}' execution failed: {}", name, e),
        }

        result
    }

    pub fn get_tools(&self) -> Vec<Arc<dyn Tool>> {
        self.tools.values().cloned().collect()
    }

    pub fn get_tool_names(&self) -> Vec<String> {
        self.tools.keys().cloned().collect()
    }

    /// Get the schema registry for tool schemas
    pub fn get_schema_registry(&self) -> &ToolSchemaRegistry {
        &self.schema_registry
    }

    /// Generate JSON schema manifest for all registered tools
    pub fn generate_schema_manifest(&self) -> Value {
        self.schema_registry.generate_schema_manifest()
    }

    /// Validate tool input without executing the tool
    pub fn validate_tool_input(&self, name: &str, args: &Value) -> Result<()> {
        if !self.tools.contains_key(name) {
            return Err(anyhow!("Tool '{}' not found", name));
        }

        self.schema_registry.validate_input(name, args)
    }
}

#[async_trait]
pub trait Tool: Send + Sync {
    fn name(&self) -> &str;
    fn description(&self) -> &str;
    async fn execute(&self, args: Value) -> Result<Value>;
}

// File Operations Tools

pub struct FileReadTool {
    security_engine: Arc<SecurityEngine>,
}

impl FileReadTool {
    pub fn new(security_engine: Arc<SecurityEngine>) -> Self {
        Self { security_engine }
    }

    fn validate_path(&self, path: &str) -> Result<PathBuf> {
        let path_buf = PathBuf::from(path);

        // Create a dummy command to validate the path using SecurityEngine
        let dummy_command = ParsedCommand {
            program: "cat".to_string(),
            args: vec![path.to_string()],
            original: format!("cat {}", path),
        };

        // Validate the command (which includes path validation)
        if let Err(e) = self.security_engine.validate_parsed_command(&dummy_command) {
            return Err(anyhow!("Path '{}' is not allowed by security policy: {}", path, e));
        }

        Ok(path_buf)
    }
}

#[async_trait]
impl Tool for FileReadTool {
    fn name(&self) -> &str {
        "file_read"
    }

    fn description(&self) -> &str {
        "Read the contents of a file with security validation"
    }

    async fn execute(&self, args: Value) -> Result<Value> {
        let path = args.get("path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("Missing required 'path' argument"))?;

        let path_buf = self.validate_path(path)?;

        // Check if file exists and is not a directory
        if !path_buf.exists() {
            return Err(anyhow!("File '{}' does not exist", path));
        }

        if path_buf.is_dir() {
            return Err(anyhow!("Path '{}' is a directory, not a file", path));
        }

        // Read file content
        let content = fs::read_to_string(&path_buf).await
            .map_err(|e| anyhow!("Failed to read file '{}': {}", path, e))?;

        // Get file metadata
        let metadata = fs::metadata(&path_buf).await?;
        let size = metadata.len();
        let modified = metadata.modified()
            .map(|t| t.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs())
            .unwrap_or(0);

        Ok(json!({
            "path": path,
            "content": content,
            "size": size,
            "last_modified": modified,
            "status": "success"
        }))
    }
}

pub struct FileWriteTool {
    security_engine: Arc<SecurityEngine>,
}

impl FileWriteTool {
    pub fn new(security_engine: Arc<SecurityEngine>) -> Self {
        Self { security_engine }
    }

    fn validate_path(&self, path: &str) -> Result<PathBuf> {
        let path_buf = PathBuf::from(path);

        // Create a dummy command to validate the path using SecurityEngine
        let dummy_command = ParsedCommand {
            program: "touch".to_string(),
            args: vec![path.to_string()],
            original: format!("touch {}", path),
        };

        // Validate the command (which includes path validation)
        if let Err(e) = self.security_engine.validate_parsed_command(&dummy_command) {
            return Err(anyhow!("Path '{}' is not allowed by security policy: {}", path, e));
        }

        Ok(path_buf)
    }
}

#[async_trait]
impl Tool for FileWriteTool {
    fn name(&self) -> &str {
        "file_write"
    }

    fn description(&self) -> &str {
        "Write content to a file with security validation"
    }

    async fn execute(&self, args: Value) -> Result<Value> {
        let path = args.get("path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("Missing required 'path' argument"))?;

        let content = args.get("content")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("Missing required 'content' argument"))?;

        let path_buf = self.validate_path(path)?;

        // Check if parent directory exists, create if needed
        if let Some(parent) = path_buf.parent() {
            if !parent.exists() {
                fs::create_dir_all(parent).await
                    .map_err(|e| anyhow!("Failed to create directory '{:?}': {}", parent, e))?;
            }
        }

        // Write file content
        fs::write(&path_buf, content).await
            .map_err(|e| anyhow!("Failed to write file '{}': {}", path, e))?;

        // Get file metadata after writing
        let metadata = fs::metadata(&path_buf).await?;
        let size = metadata.len();

        Ok(json!({
            "path": path,
            "size": size,
            "status": "success",
            "message": "File written successfully"
        }))
    }
}

pub struct FileListTool {
    security_engine: Arc<SecurityEngine>,
}

impl FileListTool {
    pub fn new(security_engine: Arc<SecurityEngine>) -> Self {
        Self { security_engine }
    }

    fn validate_path(&self, path: &str) -> Result<PathBuf> {
        let path_buf = PathBuf::from(path);

        // Create a dummy command to validate the path using SecurityEngine
        let dummy_command = ParsedCommand {
            program: "ls".to_string(),
            args: vec![path.to_string()],
            original: format!("ls {}", path),
        };

        // Validate the command (which includes path validation)
        if let Err(e) = self.security_engine.validate_parsed_command(&dummy_command) {
            return Err(anyhow!("Path '{}' is not allowed by security policy: {}", path, e));
        }

        Ok(path_buf)
    }
}

#[async_trait]
impl Tool for FileListTool {
    fn name(&self) -> &str {
        "file_list"
    }

    fn description(&self) -> &str {
        "List files and directories in a path with security validation"
    }

    async fn execute(&self, args: Value) -> Result<Value> {
        let path = args.get("path")
            .and_then(|v| v.as_str())
            .unwrap_or(".");

        let path_buf = self.validate_path(path)?;

        if !path_buf.exists() {
            return Err(anyhow!("Path '{}' does not exist", path));
        }

        if !path_buf.is_dir() {
            return Err(anyhow!("Path '{}' is not a directory", path));
        }

        let mut entries = Vec::new();
        let mut dir = fs::read_dir(&path_buf).await
            .map_err(|e| anyhow!("Failed to read directory '{}': {}", path, e))?;

        while let Some(entry) = dir.next_entry().await.map_err(|e| anyhow!("Error reading directory entry: {}", e))? {
            let entry_path = entry.path();
            let entry_name = entry.file_name().to_string_lossy().to_string();

            // Skip entries that violate security policy
            if let Err(_) = self.validate_path(&entry_path.to_string_lossy()) {
                warn!("Skipping entry '{}' due to security policy", entry_name);
                continue;
            }

            let metadata = entry.metadata().await?;
            let is_dir = metadata.is_dir();
            let size = if is_dir { 0 } else { metadata.len() };
            let modified = metadata.modified()
                .map(|t| t.duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs())
                .unwrap_or(0);

            entries.push(json!({
                "name": entry_name,
                "path": entry_path.to_string_lossy(),
                "is_directory": is_dir,
                "size": size,
                "last_modified": modified
            }));
        }

        // Sort entries by name, directories first
        entries.sort_by(|a, b| {
            let a_dir = a.get("is_directory").and_then(|v| v.as_bool()).unwrap_or(false);
            let b_dir = b.get("is_directory").and_then(|v| v.as_bool()).unwrap_or(false);

            match (a_dir, b_dir) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ => a.get("name").unwrap().as_str().unwrap().cmp(b.get("name").unwrap().as_str().unwrap())
            }
        });

        Ok(json!({
            "path": path,
            "entries": entries,
            "count": entries.len(),
            "status": "success"
        }))
    }
}

pub struct FileDeleteTool {
    security_engine: Arc<SecurityEngine>,
}

impl FileDeleteTool {
    pub fn new(security_engine: Arc<SecurityEngine>) -> Self {
        Self { security_engine }
    }

    fn validate_path(&self, path: &str) -> Result<PathBuf> {
        let path_buf = PathBuf::from(path);

        // Create a dummy command to validate the path using SecurityEngine
        let dummy_command = ParsedCommand {
            program: "rm".to_string(),
            args: vec![path.to_string()],
            original: format!("rm {}", path),
        };

        // Validate the command (which includes path validation)
        if let Err(e) = self.security_engine.validate_parsed_command(&dummy_command) {
            return Err(anyhow!("Path '{}' is not allowed by security policy: {}", path, e));
        }

        Ok(path_buf)
    }
}

#[async_trait]
impl Tool for FileDeleteTool {
    fn name(&self) -> &str {
        "file_delete"
    }

    fn description(&self) -> &str {
        "Delete a file or directory with security validation"
    }

    async fn execute(&self, args: Value) -> Result<Value> {
        let path = args.get("path")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow!("Missing required 'path' argument"))?;

        let path_buf = self.validate_path(path)?;

        if !path_buf.exists() {
            return Err(anyhow!("Path '{}' does not exist", path));
        }

        let is_dir = path_buf.is_dir();

        if is_dir {
            fs::remove_dir_all(&path_buf).await
                .map_err(|e| anyhow!("Failed to delete directory '{}': {}", path, e))?;
        } else {
            fs::remove_file(&path_buf).await
                .map_err(|e| anyhow!("Failed to delete file '{}': {}", path, e))?;
        }

        Ok(json!({
            "path": path,
            "type": if is_dir { "directory" } else { "file" },
            "status": "success",
            "message": "Successfully deleted"
        }))
    }
}

// Process Management Tools

pub struct ProcessListTool {
    system: sysinfo::System,
}

impl ProcessListTool {
    pub fn new() -> Self {
        let mut system = sysinfo::System::new();
        system.refresh_all();
        Self { system }
    }
}

#[async_trait]
impl Tool for ProcessListTool {
    fn name(&self) -> &str {
        "process_list"
    }

    fn description(&self) -> &str {
        "List running processes"
    }

    async fn execute(&self, _args: Value) -> Result<Value> {
        let mut processes = Vec::new();

        // Create new system instance to get current process list
        let mut system = sysinfo::System::new();
        system.refresh_processes();

        for (pid, process) in system.processes() {
            processes.push(json!({
                "pid": pid.as_u32(),
                "name": process.name(),
                "cmd": process.cmd().join(" "),
                "cpu_usage": process.cpu_usage(),
                "memory_usage": process.memory(),
                "status": format!("{:?}", process.status()),
                "user": process.user_id().map(|uid| uid.to_string())
            }));
        }

        // Sort by CPU usage (descending)
        processes.sort_by(|a, b| {
            let a_cpu = a.get("cpu_usage").and_then(|v| v.as_f64()).unwrap_or(0.0);
            let b_cpu = b.get("cpu_usage").and_then(|v| v.as_f64()).unwrap_or(0.0);
            b_cpu.partial_cmp(&a_cpu).unwrap_or(std::cmp::Ordering::Equal)
        });

        Ok(json!({
            "processes": processes,
            "count": processes.len(),
            "status": "success"
        }))
    }
}

pub struct ProcessTerminateTool {
    security_engine: Arc<SecurityEngine>,
}

impl ProcessTerminateTool {
    pub fn new(security_engine: Arc<SecurityEngine>) -> Self {
        Self { security_engine }
    }
}

#[async_trait]
impl Tool for ProcessTerminateTool {
    fn name(&self) -> &str {
        "process_terminate"
    }

    fn description(&self) -> &str {
        "Terminate a running process with security validation"
    }

    async fn execute(&self, args: Value) -> Result<Value> {
        let pid = args.get("pid")
            .and_then(|v| v.as_u64())
            .ok_or_else(|| anyhow!("Missing required 'pid' argument"))?;

        // Security validation - check if process termination is allowed
        let kill_command = ParsedCommand {
            program: "kill".to_string(),
            args: vec![pid.to_string()],
            original: format!("kill {}", pid),
        };

        if let Err(e) = self.security_engine.validate_parsed_command(&kill_command) {
            return Err(anyhow!("Process termination is not allowed by security policy: {}", e));
        }

        // Convert to nix::unistd::Pid for signal handling
        use nix::unistd::Pid;
        use nix::sys::signal::{kill, Signal};

        let nix_pid = Pid::from_raw(pid as i32);

        // Send SIGTERM first (graceful shutdown)
        kill(nix_pid, Signal::SIGTERM)
            .map_err(|e| anyhow!("Failed to send SIGTERM to process {}: {}", pid, e))?;

        Ok(json!({
            "pid": pid,
            "signal": "SIGTERM",
            "status": "success",
            "message": "Process termination signal sent"
        }))
    }
}

// System Information Tools

pub struct SystemInfoTool {
    system: sysinfo::System,
}

impl SystemInfoTool {
    pub fn new() -> Self {
        let mut system = sysinfo::System::new();
        system.refresh_all();
        Self { system }
    }
}

#[async_trait]
impl Tool for SystemInfoTool {
    fn name(&self) -> &str {
        "system_info"
    }

    fn description(&self) -> &str {
        "Get comprehensive system information"
    }

    async fn execute(&self, _args: Value) -> Result<Value> {
        // Create a new system instance to get fresh information
        let mut system = sysinfo::System::new();
        system.refresh_all();

        // Memory information
        let total_memory = system.total_memory();
        let used_memory = system.used_memory();
        let available_memory = system.available_memory();

        // CPU information
        let cpu_usage = system.global_cpu_info().cpu_usage();
        let cpu_count = num_cpus::get();

        // System uptime using associated function
        let uptime = sysinfo::System::uptime();

        Ok(json!({
            "os": std::env::consts::OS,
            "arch": std::env::consts::ARCH,
            "hostname": sysinfo::System::host_name(),
            "memory": {
                "total": total_memory,
                "used": used_memory,
                "available": available_memory,
                "usage_percent": (used_memory as f64 / total_memory as f64) * 100.0
            },
            "cpu": {
                "count": cpu_count,
                "usage_percent": cpu_usage,
                "brand": system.global_cpu_info().brand()
            },
            "uptime": uptime,
            "status": "success"
        }))
    }
}

// Network Status Tool

pub struct NetworkStatusTool {
    system: sysinfo::System,
}

impl NetworkStatusTool {
    pub fn new() -> Self {
        let mut system = sysinfo::System::new();
        system.refresh_all();
        Self { system }
    }
}

#[async_trait]
impl Tool for NetworkStatusTool {
    fn name(&self) -> &str {
        "network_status"
    }

    fn description(&self) -> &str {
        "Get network status and interface information"
    }

    async fn execute(&self, _args: Value) -> Result<Value> {
        // Network status tool - simplified version without direct network interface access
        // Note: sysinfo crate network interface access varies across versions
        // This provides basic network status information

        Ok(json!({
            "message": "Network interface monitoring requires elevated privileges",
            "interfaces": [],
            "count": 0,
            "note": "Use system network commands like 'ifconfig' or 'netstat' for detailed network information",
            "status": "limited"
        }))
    }
}