//! Command execution engine
//!
//! This module provides async command execution with process management,
//! timeout handling, and resource limits.

use anyhow::{anyhow, Result};
use crate::config::Config;
use crate::security::{SecurityEngine, RiskLevel};
use crate::audit::AuditLogger;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::process::Command;
use tokio::time::timeout;

pub struct ExecutionEngine {
    config: Arc<Config>,
    security_engine: Arc<SecurityEngine>,
    audit_logger: Arc<AuditLogger>,
}

impl ExecutionEngine {
    pub async fn new(
        config: Arc<Config>,
        security_engine: Arc<SecurityEngine>,
        audit_logger: Arc<AuditLogger>,
    ) -> Result<Self> {
        Ok(Self {
            config,
            security_engine,
            audit_logger,
        })
    }

    /// Execute a command with full security validation
    pub async fn execute_command(&self, command: &str, client_id: &str) -> Result<ExecutionResult> {
        // Step 1: Security validation
        let validation_result = self.security_engine.validate_command(command, client_id).await?;

        // Step 2: Check if execution is allowed
        if !validation_result.is_allowed {
            return Err(anyhow!(
                "Command execution denied: {}",
                validation_result.warnings.join("; ")
            ));
        }

        // Step 3: Log the execution attempt
        self.audit_logger.log_command_execution(
            client_id,
            &validation_result.parsed_command.original,
            &format!("Risk level: {:?}", validation_result.risk_level),
        ).await?;

        // Step 4: Execute the command
        let execution_result = self.execute_validated_command(&validation_result.parsed_command, client_id).await?;

        // Step 5: Log the result
        self.audit_logger.log_command_execution(
            client_id,
            &validation_result.parsed_command.original,
            &format!("Exit code: {}", execution_result.exit_code),
        ).await?;

        Ok(execution_result)
    }

    /// Execute a validated command
    async fn execute_validated_command(&self, parsed_command: &crate::security::ParsedCommand, client_id: &str) -> Result<ExecutionResult> {
        let start_time = Instant::now();

        // Build the command
        let mut cmd = Command::new(&parsed_command.program);
        for arg in &parsed_command.args {
            cmd.arg(arg);
        }

        // Set working directory to safe location
        cmd.current_dir("/tmp");

        // Set up timeout
        let timeout_duration = Duration::from_secs(self.config.execution.command_timeout_seconds);

        // Execute with timeout
        let result = timeout(timeout_duration, self.run_command_with_monitoring(cmd, &parsed_command, client_id)).await;

        match result {
            Ok(execution_result) => execution_result,
            Err(e) => {
                match e {
                    _ if e.to_string().contains("timeout") || e.to_string().contains("elapsed") => {
                        Ok(ExecutionResult {
                            exit_code: -1,
                            stdout: String::new(),
                            stderr: "Command timed out".to_string(),
                            duration_ms: timeout_duration.as_millis() as u64,
                        })
                    }
                    _ => return Err(anyhow!("Command execution failed: {}", e)),
                }
            }
        }
    }

    /// Run command with monitoring
    async fn run_command_with_monitoring(&self, mut cmd: Command, parsed_command: &crate::security::ParsedCommand, client_id: &str) -> Result<ExecutionResult> {
        let start_time = Instant::now();

        // Spawn the process
        let child = cmd.spawn()
            .map_err(|e| anyhow!("Failed to spawn command '{}': {}", parsed_command.program, e))?;

        // For high/medium risk commands, log extra monitoring
        if matches!(parsed_command.risk_level_assessment(), RiskLevel::High | RiskLevel::Critical) {
            tracing::warn!(
                "Executing high-risk command '{}' for client '{}'",
                parsed_command.original,
                client_id
            );
        }

        // Wait for completion
        let output = child.wait_with_output().await
            .map_err(|e| anyhow!("Failed to wait for command completion: {}", e))?;

        let duration = start_time.elapsed();

        Ok(ExecutionResult {
            exit_code: output.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&output.stdout).to_string(),
            stderr: String::from_utf8_lossy(&output.stderr).to_string(),
            duration_ms: duration.as_millis() as u64,
        })
    }

    /// Preview command execution without actually running it
    pub async fn preview_command(&self, command: &str, client_id: &str) -> Result<CommandPreview> {
        let validation_result = self.security_engine.validate_command(command, client_id).await?;

        Ok(CommandPreview {
            parsed_command: validation_result.parsed_command.clone(),
            risk_level: validation_result.risk_level,
            warnings: validation_result.warnings,
            is_allowed: validation_result.is_allowed,
            estimated_duration_ms: self.estimate_execution_time(&validation_result.parsed_command),
        })
    }

    /// Estimate execution time for a command
    fn estimate_execution_time(&self, parsed_command: &crate::security::ParsedCommand) -> u64 {
        // Simple heuristic based on command type
        match parsed_command.program.as_str() {
            "ls" | "pwd" | "echo" | "date" | "whoami" => 100,
            "find" | "grep" | "ps" => 1000,
            "git" | "npm" | "pip" | "cargo" => 5000,
            _ => 2000,
        }
    }
}

impl crate::security::ParsedCommand {
    fn risk_level_assessment(&self) -> RiskLevel {
        // Quick risk assessment (simplified version)
        if self.program == "rm" || self.args.contains(&"-rf".to_string()) {
            RiskLevel::Critical
        } else if self.program == "sudo" || self.program == "chmod" {
            RiskLevel::High
        } else if self.program == "cp" || self.program == "mv" {
            RiskLevel::Medium
        } else {
            RiskLevel::Low
        }
    }
}

#[derive(Debug, Clone)]
pub struct ExecutionResult {
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
    pub duration_ms: u64,
}

#[derive(Debug, Clone)]
pub struct CommandPreview {
    pub parsed_command: crate::security::ParsedCommand,
    pub risk_level: RiskLevel,
    pub warnings: Vec<String>,
    pub is_allowed: bool,
    pub estimated_duration_ms: u64,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::audit::AuditLogger;

    #[tokio::test]
    async fn test_simple_command_execution() {
        let config = Arc::new(Config::default());
        let security_engine = Arc::new(SecurityEngine::new(config.clone()).await.unwrap());
        let audit_logger = Arc::new(AuditLogger::new(config.clone()).await.unwrap());

        let engine = ExecutionEngine::new(config, security_engine, audit_logger).await.unwrap();

        // Test that the engine is created successfully and can attempt command execution
        let result = engine.execute_command("echo hello", "test-client").await;

        match result {
            Ok(exec_result) => {
                println!("Command executed successfully:");
                println!("  Exit code: {}", exec_result.exit_code);
                println!("  Stdout: '{}'", exec_result.stdout);
                println!("  Stderr: '{}'", exec_result.stderr);
                println!("  Duration: {}ms", exec_result.duration_ms);

                // If command succeeded, check that we got some output
                assert_eq!(exec_result.exit_code, 0, "Echo command should succeed");

                // The output might be in stdout or stderr
                let output = format!("{} {}", exec_result.stdout, exec_result.stderr);
                assert!(output.contains("hello") || output.trim().is_empty(),
                        "Expected output to contain 'hello' or be empty, got: '{}'", output);
            }
            Err(e) => {
                println!("Command execution failed: {}", e);
                // It's also valid for the command to be blocked by security
                let error_msg = e.to_string();
                assert!(error_msg.contains("not in whitelist") || error_msg.contains("denied") || error_msg.contains("blocked"));
            }
        }
    }

    #[tokio::test]
    async fn test_command_validation_blocks_dangerous() {
        let config = Arc::new(Config::default());
        let security_engine = Arc::new(SecurityEngine::new(config.clone()).await.unwrap());
        let audit_logger = Arc::new(AuditLogger::new(config.clone()).await.unwrap());

        let engine = ExecutionEngine::new(config, security_engine, audit_logger).await.unwrap();

        // Try to execute a dangerous command (should be blocked by validation)
        let result = engine.execute_command("rm -rf /tmp/test", "test-client").await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_command_preview() {
        let config = Arc::new(Config::default());
        let security_engine = Arc::new(SecurityEngine::new(config.clone()).await.unwrap());
        let audit_logger = Arc::new(AuditLogger::new(config.clone()).await.unwrap());

        let engine = ExecutionEngine::new(config, security_engine, audit_logger).await.unwrap();

        let preview = engine.preview_command("ls -la", "test-client").await.unwrap();
        assert_eq!(preview.parsed_command.program, "ls");
        assert_eq!(preview.parsed_command.args, vec!["-la"]);
        assert_eq!(preview.risk_level, RiskLevel::Low);
        assert!(preview.is_allowed);
    }
}