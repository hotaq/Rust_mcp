//! Configuration management for the MCP server
//!
//! This module handles loading and managing server configuration,
//! including security policies, client settings, and operational parameters.

use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;
use regex;

/// Server configuration structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub server: ServerConfig,
    pub security: SecurityConfig,
    pub execution: ExecutionConfig,
    pub history: HistoryConfig,
    pub audit: AuditConfig,
    pub tools: ToolsConfig,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            server: ServerConfig::default(),
            security: SecurityConfig::default(),
            execution: ExecutionConfig::default(),
            history: HistoryConfig::default(),
            audit: AuditConfig::default(),
            tools: ToolsConfig::default(),
        }
    }
}

impl Config {
    /// Load configuration from a TOML file
    pub async fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let content = tokio::fs::read_to_string(path).await?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }

    /// Load configuration with fallback to default
    pub async fn load_with_fallback<P: AsRef<Path>>(path: P) -> Result<Self> {
        // Try to load from the specified path
        match Self::load_from_file(&path).await {
            Ok(config) => {
                tracing::info!("Loaded configuration from: {:?}", path.as_ref());
                Ok(config)
            }
            Err(e) => {
                tracing::warn!("Failed to load configuration from {:?}: {}, using defaults", path.as_ref(), e);
                tracing::info!("Using default configuration");
                Ok(Self::default())
            }
        }
    }

    /// Load configuration from environment variables
    pub fn from_env() -> Result<Self> {
        let mut config = Self::default();

        // Load security settings from environment
        if let Ok(val) = std::env::var("MCP_REQUIRE_AUTHORIZATION") {
            config.security.require_authorization = val.parse().unwrap_or(true);
        }

        if let Ok(val) = std::env::var("MCP_HIGH_RISK_REQUIRES_AUTH") {
            config.security.high_risk_requires_auth = val.parse().unwrap_or(true);
        }

        if let Ok(val) = std::env::var("MCP_CRITICAL_RISK_BLOCKED") {
            config.security.critical_risk_blocked = val.parse().unwrap_or(true);
        }

        // Load allowed directories from environment (comma-separated)
        if let Ok(dirs) = std::env::var("MCP_ALLOWED_DIRECTORIES") {
            config.security.allowed_directories = dirs
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        }

        // Load blocked commands from environment (comma-separated)
        if let Ok(cmds) = std::env::var("MCP_BLOCKED_COMMANDS") {
            config.security.blocked_commands = cmds
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
        }

        // Load timeout settings from environment
        if let Ok(timeout) = std::env::var("MCP_COMMAND_TIMEOUT") {
            if let Ok(seconds) = timeout.parse::<u64>() {
                config.execution.command_timeout_seconds = seconds;
            }
        }

        Ok(config)
    }

    /// Save configuration to a TOML file
    pub async fn save_to_file<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        let path_ref = path.as_ref().to_owned();
        let content = toml::to_string_pretty(self)?;
        tokio::fs::write(&path_ref, content).await?;
        tracing::info!("Configuration saved to: {:?}", path_ref);
        Ok(())
    }

    /// Load security policies from configuration file
    pub async fn load_security_policies<P: AsRef<Path>>(&mut self, path: P) -> Result<()> {
        let content = tokio::fs::read_to_string(&path).await?;
        let config: SecurityConfig = toml::from_str(&content)?;

        // Preserve server and execution settings
        let old_server = self.server.clone();
        let old_execution = self.execution.clone();

        // Update security configuration
        self.security = config;

        // Restore non-security settings that might be overridden
        self.server = old_server;
        self.execution = old_execution;

        tracing::info!("Loaded {} security policies from: {:?}",
                     self.security.command_policies.len(),
                     path.as_ref());
        Ok(())
    }

    /// Validate configuration settings
    pub fn validate(&self) -> Result<()> {
        // Validate server settings
        if self.server.max_clients == 0 {
            return Err(anyhow!("max_clients must be greater than 0"));
        }

        if self.server.timeout_seconds == 0 {
            return Err(anyhow!("timeout_seconds must be greater than 0"));
        }

        // Validate execution settings
        if self.execution.max_concurrent_commands == 0 {
            return Err(anyhow!("max_concurrent_commands must be greater than 0"));
        }

        if self.execution.command_timeout_seconds == 0 {
            return Err(anyhow!("command_timeout_seconds must be greater than 0"));
        }

        // Validate security settings
        if self.security.allowed_directories.is_empty() {
            return Err(anyhow!("At least one allowed directory must be specified"));
        }

        // Validate directory paths
        for dir in &self.security.allowed_directories {
            let path = std::path::Path::new(dir);
            if !path.exists() {
                tracing::warn!("Allowed directory does not exist: {:?}", path);
            }
        }

        // Validate command policies
        for (i, policy) in self.security.command_policies.iter().enumerate() {
            if let Err(e) = regex::Regex::new(&policy.pattern) {
                return Err(anyhow!("Invalid regex pattern in policy {}: '{}' - {}", i + 1, policy.pattern, e));
            }

            if policy.max_args == Some(0) {
                return Err(anyhow!("max_args in policy {} must be greater than 0", i + 1));
            }
        }

        tracing::info!("Configuration validation passed");
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub listen_address: String,
    pub max_clients: usize,
    pub timeout_seconds: u64,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            listen_address: "127.0.0.1:8080".to_string(),
            max_clients: 10,
            timeout_seconds: 30,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecurityConfig {
    pub enable_sandbox: bool,
    pub allowed_directories: Vec<String>,
    pub blocked_commands: Vec<String>,
    pub allowed_commands: Vec<String>,
    pub command_policies: Vec<CommandPolicy>,
    pub require_authorization: bool,
    pub high_risk_requires_auth: bool,
    pub critical_risk_blocked: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandPolicy {
    pub pattern: String,
    pub risk_level: String, // "low", "medium", "high", "critical"
    pub allowed: bool,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requires_auth: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_args: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_args: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub blocked_args: Option<Vec<String>>,
}

impl Default for SecurityConfig {
    fn default() -> Self {
        Self {
            enable_sandbox: true,
            allowed_directories: vec![
                "/tmp".to_string(),
                "/Users".to_string(),
            ],
            blocked_commands: vec![
                "rm".to_string(),
                "rmdir".to_string(),
                "dd".to_string(),
                "mkfs".to_string(),
                "format".to_string(),
                "fdisk".to_string(),
                "diskutil".to_string(),
                "shutdown".to_string(),
                "reboot".to_string(),
                "halt".to_string(),
                "poweroff".to_string(),
                "sudo".to_string(),
                "su".to_string(),
                "doas".to_string(),
                "crontab".to_string(),
                "launchctl".to_string(),
            ],
            allowed_commands: vec![
                "ls".to_string(),
                "pwd".to_string(),
                "echo".to_string(),
                "cat".to_string(),
                "head".to_string(),
                "tail".to_string(),
                "wc".to_string(),
                "grep".to_string(),
                "find".to_string(),
                "which".to_string(),
                "date".to_string(),
                "uptime".to_string(),
                "whoami".to_string(),
                "id".to_string(),
                "uname".to_string(),
                "df".to_string(),
                "du".to_string(),
                "ps".to_string(),
                "top".to_string(),
                "htop".to_string(),
            ],
            command_policies: vec![
                CommandPolicy {
                    pattern: "git.*".to_string(),
                    risk_level: "low".to_string(),
                    allowed: true,
                    description: "Git version control commands".to_string(),
                    requires_auth: Some(false),
                    max_args: Some(10),
                    allowed_args: None,
                    blocked_args: Some(vec!["--exec".to_string(), "!".to_string()]),
                },
                CommandPolicy {
                    pattern: "npm.*".to_string(),
                    risk_level: "medium".to_string(),
                    allowed: true,
                    description: "Node package manager commands".to_string(),
                    requires_auth: Some(true),
                    max_args: Some(8),
                    allowed_args: None,
                    blocked_args: Some(vec!["--global".to_string(), "-g".to_string()]),
                },
                CommandPolicy {
                    pattern: "pip.*".to_string(),
                    risk_level: "medium".to_string(),
                    allowed: true,
                    description: "Python package manager commands".to_string(),
                    requires_auth: Some(true),
                    max_args: Some(8),
                    allowed_args: None,
                    blocked_args: Some(vec!["--user".to_string()]),
                },
            ],
            require_authorization: true,
            high_risk_requires_auth: true,
            critical_risk_blocked: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionConfig {
    pub max_concurrent_commands: usize,
    pub command_timeout_seconds: u64,
    pub max_memory_mb: usize,
}

impl Default for ExecutionConfig {
    fn default() -> Self {
        Self {
            max_concurrent_commands: 5,
            command_timeout_seconds: 30,
            max_memory_mb: 100,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryConfig {
    pub enabled: bool,
    pub max_entries_per_client: usize,
    pub retention_days: u32,
}

impl Default for HistoryConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            max_entries_per_client: 1000,
            retention_days: 30,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditConfig {
    pub enabled: bool,
    pub log_file: String,
    pub log_level: String,
    pub include_command_output: bool,
}

impl Default for AuditConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            log_file: "logs/audit.log".to_string(),
            log_level: "info".to_string(),
            include_command_output: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolsConfig {
    pub enabled_tools: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_tools_directory: Option<String>,
}

impl Default for ToolsConfig {
    fn default() -> Self {
        Self {
            enabled_tools: vec![
                "file_read".to_string(),
                "file_write".to_string(),
                "file_list".to_string(),
                "process_list".to_string(),
                "system_info".to_string(),
            ],
            custom_tools_directory: None,
        }
    }
}

pub mod manager;