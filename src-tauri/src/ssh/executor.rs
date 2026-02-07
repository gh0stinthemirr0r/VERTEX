//! Command execution with retry and timeout handling

use std::sync::Arc;

use crate::error::{Error, Result};
use crate::ssh::connection::{CommandOutput, SshConnection};

/// Command executor with retry logic
pub struct CommandExecutor<C: SshConnection> {
    connection: Arc<C>,
    default_timeout_secs: u64,
    max_retries: u32,
    retry_delay_ms: u64,
}

impl<C: SshConnection> CommandExecutor<C> {
    /// Create a new executor
    pub fn new(connection: Arc<C>) -> Self {
        Self {
            connection,
            default_timeout_secs: 60,
            max_retries: 3,
            retry_delay_ms: 1000,
        }
    }

    /// Set default timeout
    pub fn with_timeout(mut self, timeout_secs: u64) -> Self {
        self.default_timeout_secs = timeout_secs;
        self
    }

    /// Set retry configuration
    pub fn with_retries(mut self, max_retries: u32, delay_ms: u64) -> Self {
        self.max_retries = max_retries;
        self.retry_delay_ms = delay_ms;
        self
    }

    /// Execute a command
    pub async fn execute(&self, command: &str) -> Result<CommandOutput> {
        self.execute_with_timeout(command, self.default_timeout_secs).await
    }

    /// Execute a command with custom timeout
    pub async fn execute_with_timeout(&self, command: &str, timeout_secs: u64) -> Result<CommandOutput> {
        let mut last_error = None;

        for attempt in 0..=self.max_retries {
            if attempt > 0 {
                tracing::warn!(
                    "Retrying command (attempt {}/{}): {}",
                    attempt + 1,
                    self.max_retries + 1,
                    command
                );
                tokio::time::sleep(std::time::Duration::from_millis(self.retry_delay_ms)).await;
            }

            match self.connection.execute_with_timeout(command, timeout_secs).await {
                Ok(output) => return Ok(output),
                Err(e) => {
                    if !e.is_recoverable() {
                        return Err(e);
                    }
                    last_error = Some(e);
                }
            }
        }

        Err(last_error.unwrap_or_else(|| Error::command("Unknown error")))
    }

    /// Execute multiple commands sequentially
    pub async fn execute_batch(&self, commands: &[&str]) -> Result<Vec<CommandOutput>> {
        let mut results = Vec::with_capacity(commands.len());

        for command in commands {
            let output = self.execute(command).await?;
            results.push(output);
        }

        Ok(results)
    }

    /// Check if connected
    pub async fn is_connected(&self) -> bool {
        self.connection.is_connected().await
    }
}

/// Batch command execution result
#[derive(Debug)]
pub struct BatchResult {
    pub outputs: Vec<CommandOutput>,
    pub failed_at: Option<usize>,
    pub total_duration_ms: u64,
}
