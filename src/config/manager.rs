//! Configuration management utilities
//!
//! This module provides utilities for loading, validating, and managing
//! configuration files and policies.

use anyhow::Result;
use std::path::{Path, PathBuf};
use super::Config;

pub struct ConfigManager {
    config_path: PathBuf,
    policies_path: Option<PathBuf>,
}

impl ConfigManager {
    /// Create a new configuration manager
    pub fn new<P: AsRef<Path>>(config_dir: P) -> Self {
        let config_path = config_dir.as_ref().join("config.toml");
        let policies_path = config_dir.as_ref().join("security_policies.toml");

        Self {
            config_path,
            policies_path: Some(policies_path),
        }
    }

    /// Load configuration from standard locations
    pub async fn load_standard_locations() -> Result<(Config, Self)> {
        let mut config = Config::default();
        let mut manager = Self::default();

        // Try multiple standard locations in order of preference
        let locations = vec![
            "./config.toml",                    // Current directory
            "~/.config/macos-mcp-server/config.toml",   // User config
            "/etc/macos-mcp-server/config.toml",       // System config
        ];

        for location in locations {
            let path = shellexpand(location);
            if path.exists() {
                tracing::info!("Found configuration at: {:?}", path);
                config = Config::load_with_fallback(&path).await?;
                manager = Self::new(path.parent().unwrap_or_else(|| Path::new(".")));
                break;
            }
        }

        // Try to load security policies if they exist
        if let Some(ref policies_path) = manager.policies_path {
            if policies_path.exists() {
                tracing::info!("Loading security policies from: {:?}", policies_path);
                if let Err(e) = config.load_security_policies(policies_path).await {
                    tracing::warn!("Failed to load security policies: {}", e);
                }
            }
        }

        // Validate the final configuration
        config.validate()?;

        Ok((config, manager))
    }

    /// Load configuration from specific directory
    pub async fn from_directory<P: AsRef<Path>>(config_dir: P) -> Result<(Config, Self)> {
        let manager = Self::new(&config_dir);
        let mut config = Config::load_with_fallback(&manager.config_path).await?;

        // Try to load security policies if they exist
        if let Some(ref policies_path) = manager.policies_path {
            if policies_path.exists() {
                tracing::info!("Loading security policies from: {:?}", policies_path);
                if let Err(e) = config.load_security_policies(policies_path).await {
                    tracing::warn!("Failed to load security policies: {}", e);
                }
            }
        }

        // Validate the final configuration
        config.validate()?;

        Ok((config, manager))
    }

    /// Save current configuration to files
    pub async fn save_config(&self, config: &Config) -> Result<()> {
        // Save main configuration
        config.save_to_file(&self.config_path).await?;

        // Save security policies to separate file if they exist
        if let Some(ref policies_path) = self.policies_path {
            let policies_dir = policies_path.parent().unwrap_or_else(|| Path::new("."));
            tokio::fs::create_dir_all(policies_dir).await?;

            let security_config = &config.security;
            let policies_content = toml::to_string_pretty(security_config)?;
            tokio::fs::write(policies_path, policies_content).await?;
            tracing::info!("Security policies saved to: {:?}", policies_path);
        }

        Ok(())
    }

    /// Get the configuration file path
    pub fn config_path(&self) -> &Path {
        &self.config_path
    }

    /// Get the security policies file path
    pub fn policies_path(&self) -> Option<&Path> {
        self.policies_path.as_deref()
    }

    /// Check if configuration files exist
    pub fn config_exists(&self) -> bool {
        self.config_path.exists()
    }

    /// Check if security policies file exists
    pub fn policies_exist(&self) -> bool {
        self.policies_path.as_ref().map_or(false, |p| p.exists())
    }

    /// Create default configuration files
    pub async fn create_defaults(&self) -> Result<()> {
        // Create directory if it doesn't exist
        if let Some(parent) = self.config_path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        // Copy default configuration if config doesn't exist
        if !self.config_exists() {
            let default_config = include_str!("../../config/default.toml");
            tokio::fs::write(&self.config_path, default_config).await?;
            tracing::info!("Created default configuration file: {:?}", self.config_path);
        }

        // Create security policies directory structure if needed
        if let Some(ref policies_path) = self.policies_path {
            let policies_dir = policies_path.parent().unwrap_or_else(|| Path::new("."));
            tokio::fs::create_dir_all(policies_dir).await?;

            if !self.policies_exist() {
                let config = Config::default();
                let security_config = &config.security;
                let policies_content = toml::to_string_pretty(security_config)?;
                tokio::fs::write(policies_path, policies_content).await?;
                tracing::info!("Created default security policies file: {:?}", policies_path);
            }
        }

        Ok(())
    }

    /// Reload configuration from files
    pub async fn reload(&self) -> Result<Config> {
        let config = Config::load_with_fallback(&self.config_path).await?;

        // Try to load security policies if they exist
        if let Some(ref policies_path) = self.policies_path {
            if policies_path.exists() {
                tracing::info!("Reloading security policies from: {:?}", policies_path);
                let mut config_copy = config.clone();
                if let Err(e) = config_copy.load_security_policies(policies_path).await {
                    tracing::warn!("Failed to reload security policies: {}", e);
                }
                return Ok(config_copy);
            }
        }

        config.validate()?;
        tracing::info!("Configuration reloaded successfully");
        Ok(config)
    }
}

impl Default for ConfigManager {
    fn default() -> Self {
        Self::new(".")
    }
}

/// Shell expansion utility function
fn shellexpand(input: &str) -> PathBuf {
    // Basic shell expansion for ~ (home directory)
    if let Some(stripped) = input.strip_prefix("~/") {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(format!("{}/{}", home, stripped));
        }
    }
    PathBuf::from(input)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;
    use tokio;

    #[tokio::test]
    async fn test_config_creation() {
        let temp_dir = TempDir::new().unwrap();
        let config_path = temp_dir.path().join("test_config.toml");

        let config = Config::default();
        config.save_to_file(&config_path).await.unwrap();

        let loaded_config = Config::load_from_file(&config_path).await.unwrap();
        assert_eq!(config.server.listen_address, loaded_config.server.listen_address);
    }

    #[tokio::test]
    async fn test_config_validation() {
        let mut config = Config::default();
        assert!(config.validate().is_ok());

        // Test invalid configuration
        config.server.max_clients = 0;
        assert!(config.validate().is_err());
    }

    #[tokio::test]
    async fn test_environment_config_loading() {
        std::env::set_var("MCP_REQUIRE_AUTHORIZATION", "false");
        std::env::set_var("MCP_BLOCKED_COMMANDS", "rm,pkill,killall");

        let config = Config::from_env().unwrap();
        assert!(!config.security.require_authorization);
        assert_eq!(config.security.blocked_commands, vec!["rm", "pkill", "killall"]);
    }

    #[tokio::test]
    async fn test_config_manager() {
        let temp_dir = TempDir::new().unwrap();
        let manager = ConfigManager::new(temp_dir.path());

        // Create default configuration
        manager.create_defaults().await.unwrap();
        assert!(manager.config_exists());

        // Load configuration
        let (config, _) = ConfigManager::from_directory(temp_dir.path()).await.unwrap();
        assert!(config.security.allowed_commands.len() > 0);

        // Test reload
        let reloaded_config = manager.reload().await.unwrap();
        assert_eq!(config.server.listen_address, reloaded_config.server.listen_address);
    }
}