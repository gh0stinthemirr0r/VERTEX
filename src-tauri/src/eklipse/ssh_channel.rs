//! EKLIPSE SSH Channel
//!
//! Command loop scheduler with priority queuing, automated polling,
//! and integration with the monitoring session.

use std::collections::BinaryHeap;
use std::sync::Arc;

use chrono::{DateTime, Utc};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use tokio::sync::{mpsc, broadcast};

use crate::error::{Error, Result};
use crate::ssh::{CommandOutput, SshConnection, ConnectionConfig, RusshConnection};

use super::types::*;
use super::telemetry::MonitorSession;

// ═══════════════════════════════════════════════════════════════════════════════
// COMMAND PRIORITY & SCHEDULING
// ═══════════════════════════════════════════════════════════════════════════════

/// Priority levels for SSH commands
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CommandPriority {
    /// Background collection, lowest priority
    Background = 0,
    /// Regular polling commands
    Normal = 1,
    /// User-initiated commands
    High = 2,
    /// Critical diagnostic commands
    Critical = 3,
    /// Emergency - immediate execution
    Emergency = 4,
}

impl Default for CommandPriority {
    fn default() -> Self {
        CommandPriority::Normal
    }
}

/// A scheduled SSH command
#[derive(Debug, Clone)]
pub struct ScheduledCommand {
    pub id: String,
    pub command: String,
    pub priority: CommandPriority,
    pub category: MetricCategory,
    pub scheduled_at: DateTime<Utc>,
    pub timeout_secs: u64,
    pub is_automated: bool,
    pub retry_count: u8,
}

impl ScheduledCommand {
    pub fn new(command: &str, category: MetricCategory) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            command: command.to_string(),
            priority: CommandPriority::Normal,
            category,
            scheduled_at: Utc::now(),
            timeout_secs: 30,
            is_automated: true,
            retry_count: 0,
        }
    }

    pub fn with_priority(mut self, priority: CommandPriority) -> Self {
        self.priority = priority;
        self
    }

    pub fn with_timeout(mut self, secs: u64) -> Self {
        self.timeout_secs = secs;
        self
    }

    pub fn user_command(mut self) -> Self {
        self.is_automated = false;
        self.priority = CommandPriority::High;
        self
    }
}

impl PartialEq for ScheduledCommand {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for ScheduledCommand {}

impl PartialOrd for ScheduledCommand {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for ScheduledCommand {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Higher priority first, then earlier scheduled time
        match self.priority.cmp(&other.priority) {
            std::cmp::Ordering::Equal => other.scheduled_at.cmp(&self.scheduled_at),
            ord => ord,
        }
    }
}

/// Command execution result
#[derive(Debug, Clone)]
pub struct CommandResult {
    pub command_id: String,
    pub command: String,
    pub output: CommandOutput,
    pub category: MetricCategory,
    pub executed_at: DateTime<Utc>,
    pub is_automated: bool,
}

// ═══════════════════════════════════════════════════════════════════════════════
// POLLING PROFILES
// ═══════════════════════════════════════════════════════════════════════════════

/// Polling loop types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PollingLoop {
    /// System identity (uptime, hostname, version) - slow
    Identity,
    /// Resource metrics (CPU, memory, sessions) - fast
    Resources,
    /// Global counters - medium
    Counters,
    /// Interface statistics - medium
    Interfaces,
    /// HA state synchronization - medium
    HaSync,
    /// System logs - fast
    Logs,
    /// Packet buffer protection - fast
    PacketBuffer,
    /// Session table statistics - fast
    Sessions,
    /// Throughput data - fast
    Throughput,
}

/// Polling configuration
#[derive(Debug, Clone)]
pub struct PollingConfig {
    /// System identity interval (seconds)
    pub identity_interval: u64,
    /// Fast loop interval (seconds)
    pub fast_interval: u64,
    /// Medium loop interval (seconds)
    pub medium_interval: u64,
    /// Slow loop interval (seconds)
    pub slow_interval: u64,
}

impl Default for PollingConfig {
    fn default() -> Self {
        Self {
            identity_interval: 300,  // 5 minutes
            fast_interval: 5,        // 5 seconds
            medium_interval: 30,     // 30 seconds
            slow_interval: 60,       // 1 minute
        }
    }
}

impl PollingConfig {
    pub fn aggressive() -> Self {
        Self {
            identity_interval: 120,
            fast_interval: 2,
            medium_interval: 10,
            slow_interval: 30,
        }
    }

    pub fn conservative() -> Self {
        Self {
            identity_interval: 600,
            fast_interval: 15,
            medium_interval: 60,
            slow_interval: 180,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// PAN-OS COMMANDS
// ═══════════════════════════════════════════════════════════════════════════════

/// Standard PAN-OS CLI commands for monitoring
pub mod panos_commands {
    /// System information
    pub const SHOW_SYSTEM_INFO: &str = "show system info";

    /// Resource utilization
    pub const SHOW_SYSTEM_RESOURCES: &str = "show system resources";

    /// Management plane CPU
    pub const SHOW_RUNNING_RESOURCE_MONITOR: &str = "show running resource-monitor";

    /// Session statistics
    pub const SHOW_SESSION_INFO: &str = "show session info";
    pub const SHOW_SESSION_ALL_FILTER_COUNT: &str = "show session all filter count yes";

    /// Packet buffer
    pub const SHOW_RUNNING_RESOURCE_MONITOR_INGRESS: &str = "show running resource-monitor ingress-backlogs";
    pub const SHOW_COUNTER_GLOBAL_FILTER_PACKET_BUFFER: &str = "show counter global filter packet-buffer yes";

    /// Global counters
    pub const SHOW_COUNTER_GLOBAL: &str = "show counter global";
    pub const SHOW_COUNTER_GLOBAL_FILTER_SEVERITY_DROP: &str = "show counter global filter severity drop";
    pub const SHOW_COUNTER_GLOBAL_FILTER_DELTA_YES: &str = "show counter global filter delta yes";

    /// HA status
    pub const SHOW_HIGH_AVAILABILITY_ALL: &str = "show high-availability all";
    pub const SHOW_HIGH_AVAILABILITY_STATE: &str = "show high-availability state";

    /// Interfaces
    pub const SHOW_INTERFACE_ALL: &str = "show interface all";
    pub const SHOW_INTERFACE_HARDWARE: &str = "show interface hardware";

    /// Routing
    pub const SHOW_ROUTING_SUMMARY: &str = "show routing summary";
    pub const SHOW_ROUTING_RESOURCE: &str = "show routing resource";

    /// Logs
    pub const SHOW_LOG_SYSTEM: &str = "show log system direction backward";
    pub const SHOW_LOG_CONFIG: &str = "show log config direction backward";

    /// GlobalProtect
    pub const SHOW_GLOBAL_PROTECT_GATEWAY_CURRENT_USER: &str = "show global-protect-gateway current-user";
    pub const SHOW_GLOBAL_PROTECT_GATEWAY_STATISTICS: &str = "show global-protect-gateway statistics";

    /// Threat
    pub const SHOW_THREAT_STATISTICS: &str = "show threat statistics";

    /// Management plane dataplane
    pub const DEBUG_DATAPLANE_POOL_STATISTICS: &str = "debug dataplane pool statistics";
}

// ═══════════════════════════════════════════════════════════════════════════════
// SSH CHANNEL
// ═══════════════════════════════════════════════════════════════════════════════

/// SSH channel state
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChannelState {
    Disconnected,
    Connecting,
    Connected,
    Reconnecting,
    Error,
}

/// SSH channel for EKLIPSE monitoring
pub struct SshChannel {
    /// Connection configuration
    config: ConnectionConfig,
    /// Active SSH connection
    connection: RwLock<Option<Arc<RusshConnection>>>,
    /// Channel state
    state: RwLock<ChannelState>,
    /// Command queue (priority heap)
    queue: RwLock<BinaryHeap<ScheduledCommand>>,
    /// Polling configuration
    polling_config: RwLock<PollingConfig>,
    /// Is polling active
    polling_active: RwLock<bool>,
    /// Command sender for async processing
    command_tx: mpsc::Sender<ScheduledCommand>,
    /// Result broadcast
    result_tx: broadcast::Sender<CommandResult>,
    /// Connection health metrics
    health: RwLock<SshChannelHealth>,
    /// Last error
    last_error: RwLock<Option<String>>,
}

/// Health snapshot for an SSH channel.
///
/// `Serialize`/`Deserialize` are required because this crosses the Tauri IPC
/// boundary as the return type of `eklipse_ssh_connect` and `eklipse_ssh_health`
/// (docs/06 A5.2) — without them those commands cannot be registered.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SshChannelHealth {
    pub connected: bool,
    pub last_command: Option<DateTime<Utc>>,
    pub latency_ms: Option<u64>,
    pub commands_executed: u64,
    pub errors: u64,
    pub reconnects: u64,
}

impl SshChannel {
    /// Create a new SSH channel
    pub fn new(config: ConnectionConfig) -> (Arc<Self>, mpsc::Receiver<ScheduledCommand>) {
        let (command_tx, command_rx) = mpsc::channel(100);
        let (result_tx, _) = broadcast::channel(100);

        let channel = Arc::new(Self {
            config,
            connection: RwLock::new(None),
            state: RwLock::new(ChannelState::Disconnected),
            queue: RwLock::new(BinaryHeap::new()),
            polling_config: RwLock::new(PollingConfig::default()),
            polling_active: RwLock::new(false),
            command_tx,
            result_tx,
            health: RwLock::new(SshChannelHealth::default()),
            last_error: RwLock::new(None),
        });

        (channel, command_rx)
    }

    /// Connect to the firewall
    pub async fn connect(&self) -> Result<()> {
        *self.state.write() = ChannelState::Connecting;

        match RusshConnection::connect(self.config.clone()).await {
            Ok(conn) => {
                *self.connection.write() = Some(Arc::new(conn));
                *self.state.write() = ChannelState::Connected;
                self.health.write().connected = true;
                *self.last_error.write() = None;
                Ok(())
            }
            Err(e) => {
                *self.state.write() = ChannelState::Error;
                self.health.write().connected = false;
                *self.last_error.write() = Some(e.to_string());
                Err(e)
            }
        }
    }

    /// Disconnect
    pub async fn disconnect(&self) -> Result<()> {
        // Bind before the await — see the note in `remove_channel`. Holding this
        // parking_lot guard across `close().await` makes the future non-`Send`
        // and can deadlock the connection lock while suspended.
        let conn = self.connection.write().take();
        if let Some(conn) = conn {
            conn.close().await?;
        }
        *self.state.write() = ChannelState::Disconnected;
        self.health.write().connected = false;
        *self.polling_active.write() = false;
        Ok(())
    }

    /// Check if connected
    pub fn is_connected(&self) -> bool {
        matches!(*self.state.read(), ChannelState::Connected)
    }

    /// Get channel state
    pub fn state(&self) -> ChannelState {
        *self.state.read()
    }

    /// Get health metrics
    pub fn health(&self) -> SshChannelHealth {
        self.health.read().clone()
    }

    /// Subscribe to command results
    pub fn subscribe(&self) -> broadcast::Receiver<CommandResult> {
        self.result_tx.subscribe()
    }

    /// Queue a command for execution
    pub fn queue_command(&self, command: ScheduledCommand) {
        self.queue.write().push(command);
    }

    /// Execute a command immediately (bypasses queue)
    pub async fn execute(&self, command: &str, timeout_secs: u64) -> Result<CommandOutput> {
        // Clone the Arc before awaiting to avoid holding lock across await
        let conn = {
            let conn_guard = self.connection.read();
            conn_guard.as_ref()
                .ok_or_else(|| Error::session("Not connected"))?
                .clone()
        };

        let start = std::time::Instant::now();
        let result = conn.execute_with_timeout(command, timeout_secs).await;
        let duration = start.elapsed().as_millis() as u64;

        // Update health
        {
            let mut health = self.health.write();
            health.last_command = Some(Utc::now());
            health.latency_ms = Some(duration);
            health.commands_executed += 1;
            if result.is_err() {
                health.errors += 1;
            }
        }

        result
    }

    /// Execute next command from queue
    pub async fn execute_next(&self) -> Option<CommandResult> {
        let cmd = self.queue.write().pop()?;

        match self.execute(&cmd.command, cmd.timeout_secs).await {
            Ok(output) => {
                let result = CommandResult {
                    command_id: cmd.id,
                    command: cmd.command,
                    output,
                    category: cmd.category,
                    executed_at: Utc::now(),
                    is_automated: cmd.is_automated,
                };

                // Broadcast result
                let _ = self.result_tx.send(result.clone());
                Some(result)
            }
            Err(e) => {
                // Handle error - maybe requeue with retry
                if cmd.retry_count < 3 {
                    let mut retry = cmd;
                    retry.retry_count += 1;
                    retry.scheduled_at = Utc::now();
                    self.queue.write().push(retry);
                }
                self.health.write().errors += 1;
                *self.last_error.write() = Some(e.to_string());
                None
            }
        }
    }

    /// Get queue size
    pub fn queue_size(&self) -> usize {
        self.queue.read().len()
    }

    /// Clear the queue
    pub fn clear_queue(&self) {
        self.queue.write().clear();
    }

    /// Set polling configuration
    pub fn set_polling_config(&self, config: PollingConfig) {
        *self.polling_config.write() = config;
    }

    /// Get polling configuration
    pub fn polling_config(&self) -> PollingConfig {
        self.polling_config.read().clone()
    }

    /// Start polling
    pub fn start_polling(&self) {
        *self.polling_active.write() = true;
    }

    /// Stop polling
    pub fn stop_polling(&self) {
        *self.polling_active.write() = false;
    }

    /// Check if polling is active
    pub fn is_polling(&self) -> bool {
        *self.polling_active.read()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// COMMAND LOOP SCHEDULER
// ═══════════════════════════════════════════════════════════════════════════════

/// Command loop scheduler that drives the SSH channel
///
/// Note: Due to russh's internal types not being Send-safe, the polling
/// loops should be driven from a single async context rather than spawned
/// as separate tasks. Use `poll_tick()` method to drive the scheduler.
pub struct CommandLoopScheduler {
    channel: Arc<SshChannel>,
    session: Arc<MonitorSession>,
    last_fast_poll: RwLock<std::time::Instant>,
    last_medium_poll: RwLock<std::time::Instant>,
    last_slow_poll: RwLock<std::time::Instant>,
}

impl CommandLoopScheduler {
    pub fn new(channel: Arc<SshChannel>, session: Arc<MonitorSession>) -> Self {
        let now = std::time::Instant::now();
        Self {
            channel,
            session,
            last_fast_poll: RwLock::new(now),
            last_medium_poll: RwLock::new(now),
            last_slow_poll: RwLock::new(now),
        }
    }

    /// Start polling (sets the flag, actual polling happens via poll_tick)
    pub fn start(&self) {
        self.channel.start_polling();
    }

    /// Stop polling
    pub fn stop(&self) {
        self.channel.stop_polling();
    }

    /// Queue commands based on elapsed time
    /// Call this periodically to drive the polling loops
    pub fn queue_scheduled_commands(&self) {
        if !self.channel.is_polling() || *self.session.is_paused.read() {
            return;
        }

        if !self.channel.is_connected() {
            return;
        }

        let now = std::time::Instant::now();
        let config = self.channel.polling_config();

        // Fast poll
        {
            let mut last = self.last_fast_poll.write();
            if now.duration_since(*last).as_secs() >= config.fast_interval {
                *last = now;
                self.queue_fast_commands();
            }
        }

        // Medium poll
        {
            let mut last = self.last_medium_poll.write();
            if now.duration_since(*last).as_secs() >= config.medium_interval {
                *last = now;
                self.queue_medium_commands();
            }
        }

        // Slow poll
        {
            let mut last = self.last_slow_poll.write();
            if now.duration_since(*last).as_secs() >= config.identity_interval {
                *last = now;
                self.queue_slow_commands();
            }
        }
    }

    fn queue_fast_commands(&self) {
        self.channel.queue_command(
            ScheduledCommand::new(panos_commands::SHOW_SYSTEM_RESOURCES, MetricCategory::System)
        );
        self.channel.queue_command(
            ScheduledCommand::new(panos_commands::SHOW_SESSION_INFO, MetricCategory::Sessions)
        );
        self.channel.queue_command(
            ScheduledCommand::new(
                panos_commands::SHOW_RUNNING_RESOURCE_MONITOR_INGRESS,
                MetricCategory::Buffers
            )
        );
    }

    fn queue_medium_commands(&self) {
        self.channel.queue_command(
            ScheduledCommand::new(
                panos_commands::SHOW_COUNTER_GLOBAL_FILTER_DELTA_YES,
                MetricCategory::Drops
            )
        );
        self.channel.queue_command(
            ScheduledCommand::new(panos_commands::SHOW_INTERFACE_ALL, MetricCategory::Interfaces)
        );
        self.channel.queue_command(
            ScheduledCommand::new(panos_commands::SHOW_HIGH_AVAILABILITY_STATE, MetricCategory::Ha)
        );
    }

    fn queue_slow_commands(&self) {
        self.channel.queue_command(
            ScheduledCommand::new(panos_commands::SHOW_SYSTEM_INFO, MetricCategory::System)
                .with_priority(CommandPriority::Background)
        );
        self.channel.queue_command(
            ScheduledCommand::new(panos_commands::SHOW_ROUTING_SUMMARY, MetricCategory::Routing)
                .with_priority(CommandPriority::Background)
        );
    }

    /// Process one command from the queue
    /// Returns true if a command was executed
    pub async fn process_one_command(&self) -> bool {
        if !self.channel.is_connected() {
            return false;
        }

        if let Some(result) = self.channel.execute_next().await {
            // Emit console output
            let console_output = ConsoleOutput {
                command: result.command.clone(),
                output: result.output.stdout.clone(),
                highlighted: String::new(),
                timestamp: result.executed_at,
                is_automated: result.is_automated,
            };
            self.session.emit_console(console_output);

            // Log if there was an error
            if !result.output.stderr.is_empty() || result.output.exit_code != 0 {
                self.session.emit_log(LogEntry {
                    id: uuid::Uuid::new_v4().to_string(),
                    timestamp: Utc::now(),
                    severity: AlertSeverity::Warning,
                    source: LogSource::Ssh,
                    message: format!(
                        "Command '{}' returned exit code {}",
                        result.command,
                        result.output.exit_code
                    ),
                    details: Some(result.output.stderr.clone()),
                    raw_output: Some(result.output.combined()),
                    related_metric: None,
                });
            }
            true
        } else {
            false
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// SSH SESSION MANAGER
// ═══════════════════════════════════════════════════════════════════════════════

use std::collections::HashMap;

/// Manages multiple SSH channels (one per device)
pub struct SshSessionManager {
    channels: RwLock<HashMap<String, Arc<SshChannel>>>,
    schedulers: RwLock<HashMap<String, Arc<CommandLoopScheduler>>>,
}

impl SshSessionManager {
    pub fn new() -> Self {
        Self {
            channels: RwLock::new(HashMap::new()),
            schedulers: RwLock::new(HashMap::new()),
        }
    }

    /// Create and connect a new SSH channel
    pub async fn create_channel(
        &self,
        device_id: &str,
        config: ConnectionConfig,
        session: Arc<MonitorSession>,
    ) -> Result<Arc<SshChannel>> {
        let (channel, _rx) = SshChannel::new(config);
        channel.connect().await?;

        // Store channel
        self.channels.write().insert(device_id.to_string(), channel.clone());

        // Create and store scheduler
        let scheduler = Arc::new(CommandLoopScheduler::new(channel.clone(), session));
        self.schedulers.write().insert(device_id.to_string(), scheduler.clone());

        // Start polling
        scheduler.start();

        Ok(channel)
    }

    /// Get an existing channel
    pub fn get_channel(&self, device_id: &str) -> Option<Arc<SshChannel>> {
        self.channels.read().get(device_id).cloned()
    }

    /// Disconnect and remove a channel
    pub async fn remove_channel(&self, device_id: &str) -> Result<()> {
        // Stop scheduler
        if let Some(scheduler) = self.schedulers.write().remove(device_id) {
            scheduler.stop();
        }

        // Disconnect and remove channel.
        //
        // The removed value MUST be bound to its own local first. Writing this as
        // `if let Some(c) = self.channels.write().remove(id)` keeps the
        // `parking_lot` write guard alive for the whole `if let` body — i.e.
        // across the `.await` below. That makes the future non-`Send` (so the
        // command cannot be registered with Tauri at all) and risks deadlocking
        // the lock while suspended, since parking_lot guards are not
        // await-safe.
        let channel = self.channels.write().remove(device_id);
        if let Some(channel) = channel {
            channel.disconnect().await?;
        }

        Ok(())
    }

    /// Get all device IDs
    pub fn device_ids(&self) -> Vec<String> {
        self.channels.read().keys().cloned().collect()
    }

    /// Send a user command to a specific device
    pub fn send_command(
        &self,
        device_id: &str,
        command: &str,
        category: MetricCategory,
    ) -> Result<()> {
        let channel = self.channels.read()
            .get(device_id)
            .cloned()
            .ok_or_else(|| Error::session("Device not connected"))?;

        let cmd = ScheduledCommand::new(command, category)
            .user_command();

        channel.queue_command(cmd);
        Ok(())
    }

    /// Execute a command immediately and return the result
    pub async fn execute_immediate(
        &self,
        device_id: &str,
        command: &str,
        timeout_secs: u64,
    ) -> Result<CommandOutput> {
        let channel = self.channels.read()
            .get(device_id)
            .cloned()
            .ok_or_else(|| Error::session("Device not connected"))?;

        channel.execute(command, timeout_secs).await
    }
}

impl Default for SshSessionManager {
    fn default() -> Self {
        Self::new()
    }
}
