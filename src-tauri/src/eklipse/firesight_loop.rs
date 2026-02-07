//! FIRESIGHT Loop Engine
//!
//! Phase 4: Multi-tier polling loop for continuous telemetry collection.
//! Coordinates SSH command execution, API polling, and data parsing across
//! Fast/Medium/Slow/OnDemand tiers.

use crate::eklipse::firesight_types::*;
use chrono::{DateTime, Utc};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::{broadcast, mpsc};
use tokio::time::interval;
use tracing::{debug, info};

// ═══════════════════════════════════════════════════════════════════════════════
// LOOP ENGINE CONFIGURATION
// ═══════════════════════════════════════════════════════════════════════════════

/// Configuration for the FIRESIGHT loop engine
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiresightLoopConfig {
    /// Fast loop interval (counters, resources, sessions, PBP)
    pub fast_interval_secs: u64,
    /// Medium loop interval (interfaces, HA, routing)
    pub medium_interval_secs: u64,
    /// Slow loop interval (system info, jobs, ARP/MAC)
    pub slow_interval_secs: u64,
    /// API log poll interval
    pub log_poll_interval_secs: u64,
    /// Command timeout for SSH
    pub ssh_timeout_secs: u64,
    /// Command timeout for API calls
    pub api_timeout_secs: u64,
    /// Maximum concurrent SSH commands
    pub max_concurrent_commands: usize,
    /// Enable prediction engine
    pub predictions_enabled: bool,
    /// Buffer size for metric history
    pub metric_buffer_size: usize,
    /// Buffer size for log history
    pub log_buffer_size: usize,
}

impl Default for FiresightLoopConfig {
    fn default() -> Self {
        Self {
            fast_interval_secs: 20,
            medium_interval_secs: 60,
            slow_interval_secs: 180,
            log_poll_interval_secs: 10,
            ssh_timeout_secs: 30,
            api_timeout_secs: 15,
            max_concurrent_commands: 3,
            predictions_enabled: true,
            metric_buffer_size: 1000,
            log_buffer_size: 500,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// COMMAND DEFINITIONS
// ═══════════════════════════════════════════════════════════════════════════════

/// SSH command definition with parsing info
#[derive(Debug, Clone)]
pub struct SshCommandDef {
    pub command: String,
    pub tier: LoopTier,
    pub timeout_secs: u64,
    pub parser_id: &'static str,
    pub description: &'static str,
}

impl SshCommandDef {
    pub fn new(
        command: impl Into<String>,
        tier: LoopTier,
        timeout_secs: u64,
        parser_id: &'static str,
        description: &'static str,
    ) -> Self {
        Self {
            command: command.into(),
            tier,
            timeout_secs,
            parser_id,
            description,
        }
    }
}

/// Get default SSH commands for FIRESIGHT monitoring
pub fn get_default_commands() -> Vec<SshCommandDef> {
    vec![
        // ═══ FAST TIER (15-20s) ═══
        SshCommandDef {
            command: "show counter global filter delta yes | match \"drop|discard|fail|resource|buffer|queue\"".to_string(),
            tier: LoopTier::Fast,
            timeout_secs: 60,
            parser_id: "counter_delta",
            description: "Critical counters (delta)",
        },
        SshCommandDef {
            command: "show running resource-monitor second last 10".to_string(),
            tier: LoopTier::Fast,
            timeout_secs: 30,
            parser_id: "resource_monitor",
            description: "Per-second resource data",
        },
        SshCommandDef {
            command: "show running resource-monitor ingress-backlogs".to_string(),
            tier: LoopTier::Fast,
            timeout_secs: 30,
            parser_id: "ingress_backlogs",
            description: "Ingress queue depths",
        },
        SshCommandDef {
            command: "show session info".to_string(),
            tier: LoopTier::Fast,
            timeout_secs: 15,
            parser_id: "session_info",
            description: "Session table summary",
        },
        SshCommandDef {
            command: "show session packet-buffer-protection".to_string(),
            tier: LoopTier::Fast,
            timeout_secs: 15,
            parser_id: "pbp_status",
            description: "PBP activation state",
        },

        // ═══ MEDIUM TIER (30-60s) ═══
        SshCommandDef {
            command: "show system resources".to_string(),
            tier: LoopTier::Medium,
            timeout_secs: 15,
            parser_id: "system_resources",
            description: "Top-style process list",
        },
        SshCommandDef {
            command: "show interface all".to_string(),
            tier: LoopTier::Medium,
            timeout_secs: 30,
            parser_id: "interface_stats",
            description: "Interface statistics",
        },
        SshCommandDef {
            command: "show high-availability state".to_string(),
            tier: LoopTier::Medium,
            timeout_secs: 15,
            parser_id: "ha_state",
            description: "HA state and peer status",
        },
        SshCommandDef {
            command: "show routing protocol bgp summary".to_string(),
            tier: LoopTier::Medium,
            timeout_secs: 15,
            parser_id: "bgp_summary",
            description: "BGP peer table",
        },
        SshCommandDef {
            command: "show vpn ipsec-sa".to_string(),
            tier: LoopTier::Medium,
            timeout_secs: 15,
            parser_id: "ipsec_sa",
            description: "IPSec tunnel status",
        },
        SshCommandDef {
            command: "show global-protect-gateway statistics".to_string(),
            tier: LoopTier::Medium,
            timeout_secs: 15,
            parser_id: "gp_stats",
            description: "GlobalProtect gateway stats",
        },

        // ═══ SLOW TIER (120-300s) ═══
        SshCommandDef {
            command: "show system info".to_string(),
            tier: LoopTier::Slow,
            timeout_secs: 15,
            parser_id: "system_info",
            description: "System identity info",
        },
        SshCommandDef {
            command: "show jobs all".to_string(),
            tier: LoopTier::Slow,
            timeout_secs: 15,
            parser_id: "jobs",
            description: "Job queue status",
        },
        SshCommandDef {
            command: "show arp all".to_string(),
            tier: LoopTier::Slow,
            timeout_secs: 30,
            parser_id: "arp_table",
            description: "ARP table",
        },
        SshCommandDef {
            command: "show clock".to_string(),
            tier: LoopTier::Slow,
            timeout_secs: 5,
            parser_id: "clock",
            description: "System clock",
        },
    ]
}

// ═══════════════════════════════════════════════════════════════════════════════
// LOOP STATE
// ═══════════════════════════════════════════════════════════════════════════════

/// Internal loop state
#[derive(Debug)]
pub struct LoopState {
    pub running: bool,
    pub paused: bool,
    pub last_fast_poll: Option<DateTime<Utc>>,
    pub last_medium_poll: Option<DateTime<Utc>>,
    pub last_slow_poll: Option<DateTime<Utc>>,
    pub last_log_poll: Option<DateTime<Utc>>,
    pub errors_last_cycle: u32,
    pub total_commands_executed: u64,
    pub total_errors: u64,
    pub current_scenario: BuiltinScenario,
    pub command_queue: VecDeque<SshCommandDef>,
    pub active_commands: usize,
}

impl Default for LoopState {
    fn default() -> Self {
        Self {
            running: false,
            paused: false,
            last_fast_poll: None,
            last_medium_poll: None,
            last_slow_poll: None,
            last_log_poll: None,
            errors_last_cycle: 0,
            total_commands_executed: 0,
            total_errors: 0,
            current_scenario: BuiltinScenario::GeneralHealth,
            command_queue: VecDeque::new(),
            active_commands: 0,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// LOOP EVENTS
// ═══════════════════════════════════════════════════════════════════════════════

/// Events emitted by the loop engine
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum LoopEvent {
    /// Loop started
    Started { firewall_id: String },
    /// Loop stopped
    Stopped { firewall_id: String },
    /// Loop paused
    Paused { firewall_id: String },
    /// Loop resumed
    Resumed { firewall_id: String },
    /// Resource snapshot collected
    ResourceSnapshot(ResourceSnapshot),
    /// Counter metrics collected
    Counters(Vec<CounterMetric>),
    /// Session metrics collected
    Sessions(SessionMetrics),
    /// PBP status collected
    PbpStatus(PbpStatus),
    /// HA state collected
    HaState(FiresightHaState),
    /// Interface metrics collected
    Interfaces(Vec<InterfaceMetric>),
    /// BGP peers collected
    BgpPeers(Vec<BgpPeer>),
    /// IPSec tunnels collected
    IpsecTunnels(Vec<IpsecTunnel>),
    /// GP stats collected
    GpStats(GpGatewayStats),
    /// System identity collected
    Identity(FirewallIdentity),
    /// Process table collected
    ProcessTable(ProcessTable),
    /// Log entries collected
    Logs(Vec<FiresightLogEntry>),
    /// Alert generated
    Alert(FiresightAlert),
    /// Prediction updated
    Prediction(FiresightPrediction),
    /// Error occurred
    Error { message: String, command: Option<String> },
    /// Scenario changed
    ScenarioChanged(BuiltinScenario),
    /// Loop status update
    StatusUpdate(LoopStatus),
}

// ═══════════════════════════════════════════════════════════════════════════════
// LOOP COMMANDS
// ═══════════════════════════════════════════════════════════════════════════════

/// Commands that can be sent to the loop engine
#[derive(Debug, Clone)]
pub enum LoopControlCommand {
    /// Start the loop
    Start,
    /// Stop the loop
    Stop,
    /// Pause polling (keep connections)
    Pause,
    /// Resume polling
    Resume,
    /// Force immediate poll of all tiers
    TriggerNow,
    /// Execute on-demand command
    ExecuteCommand { command: String, timeout_secs: u64 },
    /// Change scenario
    ChangeScenario(BuiltinScenario),
    /// Update configuration
    UpdateConfig(FiresightLoopConfig),
    /// Get current status
    GetStatus,
}

// ═══════════════════════════════════════════════════════════════════════════════
// FIRESIGHT LOOP ENGINE
// ═══════════════════════════════════════════════════════════════════════════════

/// Main FIRESIGHT loop engine
pub struct FiresightLoopEngine {
    firewall_id: String,
    config: Arc<RwLock<FiresightLoopConfig>>,
    state: Arc<RwLock<LoopState>>,
    commands: Arc<RwLock<Vec<SshCommandDef>>>,
    event_tx: broadcast::Sender<LoopEvent>,
    control_tx: mpsc::Sender<LoopControlCommand>,
    control_rx: Option<mpsc::Receiver<LoopControlCommand>>,

    // Data stores
    resource_history: Arc<RwLock<VecDeque<ResourceSnapshot>>>,
    counter_history: Arc<RwLock<VecDeque<Vec<CounterMetric>>>>,
    session_history: Arc<RwLock<VecDeque<SessionMetrics>>>,
    log_buffer: Arc<RwLock<VecDeque<FiresightLogEntry>>>,
    alert_buffer: Arc<RwLock<VecDeque<FiresightAlert>>>,
    prediction_buffer: Arc<RwLock<VecDeque<FiresightPrediction>>>,

    // Current state snapshots
    current_identity: Arc<RwLock<Option<FirewallIdentity>>>,
    current_resources: Arc<RwLock<Option<ResourceSnapshot>>>,
    current_sessions: Arc<RwLock<Option<SessionMetrics>>>,
    current_pbp: Arc<RwLock<Option<PbpStatus>>>,
    current_ha: Arc<RwLock<Option<FiresightHaState>>>,
    current_connection: Arc<RwLock<FiresightConnectionStatus>>,

    // Optional live SSH channel for real tier polling
    ssh_channel: Arc<RwLock<Option<Arc<crate::eklipse::ssh_channel::SshChannel>>>>,
}

impl FiresightLoopEngine {
    /// Create a new FIRESIGHT loop engine
    pub fn new(firewall_id: impl Into<String>, config: FiresightLoopConfig) -> Self {
        let (event_tx, _) = broadcast::channel(256);
        let (control_tx, control_rx) = mpsc::channel(32);
        let fw_id = firewall_id.into();

        Self {
            firewall_id: fw_id.clone(),
            config: Arc::new(RwLock::new(config.clone())),
            state: Arc::new(RwLock::new(LoopState::default())),
            commands: Arc::new(RwLock::new(get_default_commands())),
            event_tx,
            control_tx,
            control_rx: Some(control_rx),

            resource_history: Arc::new(RwLock::new(VecDeque::with_capacity(config.metric_buffer_size))),
            counter_history: Arc::new(RwLock::new(VecDeque::with_capacity(config.metric_buffer_size))),
            session_history: Arc::new(RwLock::new(VecDeque::with_capacity(config.metric_buffer_size))),
            log_buffer: Arc::new(RwLock::new(VecDeque::with_capacity(config.log_buffer_size))),
            alert_buffer: Arc::new(RwLock::new(VecDeque::with_capacity(100))),
            prediction_buffer: Arc::new(RwLock::new(VecDeque::with_capacity(50))),

            current_identity: Arc::new(RwLock::new(None)),
            current_resources: Arc::new(RwLock::new(None)),
            current_sessions: Arc::new(RwLock::new(None)),
            current_pbp: Arc::new(RwLock::new(None)),
            current_ha: Arc::new(RwLock::new(None)),
            current_connection: Arc::new(RwLock::new(FiresightConnectionStatus {
                firewall_id: fw_id,
                ..Default::default()
            })),
            ssh_channel: Arc::new(RwLock::new(None)),
        }
    }

    /// Attach a live SSH channel so polling tiers execute real firewall commands.
    pub fn attach_ssh_channel(&self, channel: Arc<crate::eklipse::ssh_channel::SshChannel>) {
        *self.ssh_channel.write() = Some(channel);
    }

    /// Get control sender for sending commands
    pub fn control_sender(&self) -> mpsc::Sender<LoopControlCommand> {
        self.control_tx.clone()
    }

    /// Subscribe to loop events
    pub fn subscribe(&self) -> broadcast::Receiver<LoopEvent> {
        self.event_tx.subscribe()
    }

    /// Get current firewall identity
    pub fn get_identity(&self) -> Option<FirewallIdentity> {
        self.current_identity.read().clone()
    }

    /// Get current resource snapshot
    pub fn get_resources(&self) -> Option<ResourceSnapshot> {
        self.current_resources.read().clone()
    }

    /// Get current session metrics
    pub fn get_sessions(&self) -> Option<SessionMetrics> {
        self.current_sessions.read().clone()
    }

    /// Get current PBP status
    pub fn get_pbp(&self) -> Option<PbpStatus> {
        self.current_pbp.read().clone()
    }

    /// Get current HA state
    pub fn get_ha(&self) -> Option<FiresightHaState> {
        self.current_ha.read().clone()
    }

    /// Get connection status
    pub fn get_connection_status(&self) -> FiresightConnectionStatus {
        self.current_connection.read().clone()
    }

    /// Get loop status
    pub fn get_status(&self) -> LoopStatus {
        let state = self.state.read();
        let config = self.config.read();

        let next_poll = if state.running && !state.paused {
            if let Some(last) = state.last_fast_poll {
                let elapsed = Utc::now().signed_duration_since(last).num_seconds() as u64;
                config.fast_interval_secs.saturating_sub(elapsed)
            } else {
                0
            }
        } else {
            0
        };

        LoopStatus {
            running: state.running,
            last_poll_at: state.last_fast_poll,
            next_poll_in_secs: next_poll,
            command_queue_depth: state.command_queue.len(),
            errors_last_cycle: state.errors_last_cycle,
            current_tier: if state.running { LoopTier::Fast } else { LoopTier::OnDemand },
        }
    }

    /// Get recent resource history
    pub fn get_resource_history(&self, limit: usize) -> Vec<ResourceSnapshot> {
        let history = self.resource_history.read();
        history.iter().rev().take(limit).cloned().collect()
    }

    /// Get recent counter history
    pub fn get_counter_history(&self, limit: usize) -> Vec<Vec<CounterMetric>> {
        let history = self.counter_history.read();
        history.iter().rev().take(limit).cloned().collect()
    }

    /// Get recent logs
    pub fn get_logs(&self, limit: usize) -> Vec<FiresightLogEntry> {
        let logs = self.log_buffer.read();
        logs.iter().rev().take(limit).cloned().collect()
    }

    /// Get active alerts
    pub fn get_alerts(&self) -> Vec<FiresightAlert> {
        let alerts = self.alert_buffer.read();
        alerts.iter().filter(|a| a.is_active()).cloned().collect()
    }

    /// Get current predictions
    pub fn get_predictions(&self) -> Vec<FiresightPrediction> {
        let predictions = self.prediction_buffer.read();
        predictions.iter().cloned().collect()
    }

    /// Emit an event to all subscribers
    fn emit(&self, event: LoopEvent) {
        // Send to event subscribers via broadcast channel
        // Receivers can convert to WebSocket messages if needed
        let _ = self.event_tx.send(event);
    }

    /// Store resource snapshot in history
    fn store_resource(&self, snapshot: ResourceSnapshot) {
        let config = self.config.read();
        let mut history = self.resource_history.write();

        if history.len() >= config.metric_buffer_size {
            history.pop_front();
        }
        history.push_back(snapshot.clone());

        *self.current_resources.write() = Some(snapshot);
    }

    /// Store session metrics in history
    fn store_sessions(&self, metrics: SessionMetrics) {
        let config = self.config.read();
        let mut history = self.session_history.write();

        if history.len() >= config.metric_buffer_size {
            history.pop_front();
        }
        history.push_back(metrics.clone());

        *self.current_sessions.write() = Some(metrics);
    }

    /// Store counters in history
    fn store_counters(&self, counters: Vec<CounterMetric>) {
        let config = self.config.read();
        let mut history = self.counter_history.write();

        if history.len() >= config.metric_buffer_size {
            history.pop_front();
        }
        history.push_back(counters);
    }

    /// Store log entry
    fn store_log(&self, entry: FiresightLogEntry) {
        let config = self.config.read();
        let mut logs = self.log_buffer.write();

        if logs.len() >= config.log_buffer_size {
            logs.pop_front();
        }
        logs.push_back(entry);
    }

    /// Store alert
    fn store_alert(&self, alert: FiresightAlert) {
        let mut alerts = self.alert_buffer.write();

        // Remove resolved alerts older than 1 hour
        let cutoff = Utc::now() - chrono::Duration::hours(1);
        alerts.retain(|a| a.resolved_at.map_or(true, |r| r > cutoff));

        alerts.push_back(alert);
    }

    /// Store prediction
    fn store_prediction(&self, prediction: FiresightPrediction) {
        let mut predictions = self.prediction_buffer.write();

        // Update existing prediction for this metric or add new
        if let Some(existing) = predictions.iter_mut().find(|p| p.metric_name == prediction.metric_name) {
            *existing = prediction;
        } else {
            if predictions.len() >= 50 {
                predictions.pop_front();
            }
            predictions.push_back(prediction);
        }
    }

    /// Get commands for a specific tier
    fn get_tier_commands(&self, tier: LoopTier) -> Vec<SshCommandDef> {
        let commands = self.commands.read();
        commands.iter()
            .filter(|c| c.tier == tier)
            .cloned()
            .collect()
    }

    /// Change the active scenario (reconfigures command priorities)
    pub fn change_scenario(&self, scenario: BuiltinScenario) {
        let mut state = self.state.write();
        state.current_scenario = scenario;

        // Emit scenario changed event
        self.emit(LoopEvent::ScenarioChanged(scenario));

        info!("FIRESIGHT scenario changed to: {:?}", scenario);
    }

    /// Run the main loop (call this from a spawned task)
    pub async fn run(&mut self) {
        let mut control_rx = self.control_rx.take()
            .expect("Loop engine can only be run once");

        let config = self.config.clone();
        let state = self.state.clone();

        info!("FIRESIGHT loop engine starting for firewall: {}", self.firewall_id);

        // Initialize intervals
        let fast_interval = {
            let cfg = config.read();
            Duration::from_secs(cfg.fast_interval_secs)
        };
        let medium_interval = {
            let cfg = config.read();
            Duration::from_secs(cfg.medium_interval_secs)
        };
        let slow_interval = {
            let cfg = config.read();
            Duration::from_secs(cfg.slow_interval_secs)
        };
        let log_interval = {
            let cfg = config.read();
            Duration::from_secs(cfg.log_poll_interval_secs)
        };

        let mut fast_ticker = interval(fast_interval);
        let mut medium_ticker = interval(medium_interval);
        let mut slow_ticker = interval(slow_interval);
        let mut log_ticker = interval(log_interval);

        // Mark as running
        {
            let mut s = state.write();
            s.running = true;
        }
        self.emit(LoopEvent::Started { firewall_id: self.firewall_id.clone() });

        loop {
            tokio::select! {
                // Control commands
                Some(cmd) = control_rx.recv() => {
                    match cmd {
                        LoopControlCommand::Stop => {
                            info!("FIRESIGHT loop stopping");
                            let mut s = state.write();
                            s.running = false;
                            self.emit(LoopEvent::Stopped { firewall_id: self.firewall_id.clone() });
                            break;
                        }
                        LoopControlCommand::Pause => {
                            let mut s = state.write();
                            s.paused = true;
                            self.emit(LoopEvent::Paused { firewall_id: self.firewall_id.clone() });
                        }
                        LoopControlCommand::Resume => {
                            let mut s = state.write();
                            s.paused = false;
                            self.emit(LoopEvent::Resumed { firewall_id: self.firewall_id.clone() });
                        }
                        LoopControlCommand::TriggerNow => {
                            self.poll_fast_tier().await;
                            self.poll_medium_tier().await;
                            self.poll_slow_tier().await;
                        }
                        LoopControlCommand::ExecuteCommand { command, timeout_secs } => {
                            self.execute_on_demand(&command, timeout_secs).await;
                        }
                        LoopControlCommand::ChangeScenario(scenario) => {
                            self.change_scenario(scenario);
                        }
                        LoopControlCommand::UpdateConfig(new_config) => {
                            *self.config.write() = new_config;
                        }
                        LoopControlCommand::GetStatus => {
                            self.emit(LoopEvent::StatusUpdate(self.get_status()));
                        }
                        _ => {}
                    }
                }

                // Fast tier poll
                _ = fast_ticker.tick() => {
                    let is_paused = state.read().paused;
                    if !is_paused {
                        self.poll_fast_tier().await;
                    }
                }

                // Medium tier poll
                _ = medium_ticker.tick() => {
                    let is_paused = state.read().paused;
                    if !is_paused {
                        self.poll_medium_tier().await;
                    }
                }

                // Slow tier poll
                _ = slow_ticker.tick() => {
                    let is_paused = state.read().paused;
                    if !is_paused {
                        self.poll_slow_tier().await;
                    }
                }

                // Log poll
                _ = log_ticker.tick() => {
                    let is_paused = state.read().paused;
                    if !is_paused {
                        self.poll_logs().await;
                    }
                }
            }
        }
    }

    /// Execute a list of tier commands via the attached SSH channel (if any).
    async fn run_tier_commands(&self, commands: &[SshCommandDef]) -> (u64, u32) {
        let channel = self.ssh_channel.read().clone();
        let Some(ch) = channel else {
            return (0, 0);
        };

        let mut executed = 0u64;
        let mut errors = 0u32;
        for cmd in commands {
            match ch.execute(&cmd.command, cmd.timeout_secs).await {
                Ok(_out) => {
                    executed += 1;
                }
                Err(e) => {
                    errors += 1;
                    self.emit(LoopEvent::Error {
                        message: e.to_string(),
                        command: Some(cmd.command.clone()),
                    });
                }
            }
        }
        (executed, errors)
    }

    /// Poll fast tier commands
    async fn poll_fast_tier(&self) {
        debug!("FIRESIGHT fast tier poll");
        let commands = self.get_tier_commands(LoopTier::Fast);
        let (executed, errors) = self.run_tier_commands(&commands).await;
        let now = Utc::now();

        {
            let mut state = self.state.write();
            state.last_fast_poll = Some(now);
            state.total_commands_executed += executed;
            state.errors_last_cycle = errors;
            state.total_errors += errors as u64;
        }

        self.emit(LoopEvent::StatusUpdate(self.get_status()));
    }

    /// Poll medium tier commands
    async fn poll_medium_tier(&self) {
        debug!("FIRESIGHT medium tier poll");
        let commands = self.get_tier_commands(LoopTier::Medium);
        let (executed, errors) = self.run_tier_commands(&commands).await;
        let now = Utc::now();

        {
            let mut state = self.state.write();
            state.last_medium_poll = Some(now);
            state.total_commands_executed += executed;
            state.total_errors += errors as u64;
        }
    }

    /// Poll slow tier commands
    async fn poll_slow_tier(&self) {
        debug!("FIRESIGHT slow tier poll");
        let commands = self.get_tier_commands(LoopTier::Slow);
        let (executed, errors) = self.run_tier_commands(&commands).await;
        let now = Utc::now();

        {
            let mut state = self.state.write();
            state.last_slow_poll = Some(now);
            state.total_commands_executed += executed;
            state.total_errors += errors as u64;
        }
    }

    /// Poll logs via API
    async fn poll_logs(&self) {
        debug!("FIRESIGHT log poll");
        let now = Utc::now();

        {
            let mut state = self.state.write();
            state.last_log_poll = Some(now);
        }
    }

    /// Execute on-demand command
    async fn execute_on_demand(&self, command: &str, timeout_secs: u64) {
        debug!("FIRESIGHT on-demand command: {}", command);
        let channel = self.ssh_channel.read().clone();
        if let Some(ch) = channel {
            match ch.execute(command, timeout_secs).await {
                Ok(_) => {
                    self.state.write().total_commands_executed += 1;
                }
                Err(e) => {
                    self.state.write().total_errors += 1;
                    self.emit(LoopEvent::Error {
                        message: e.to_string(),
                        command: Some(command.to_string()),
                    });
                }
            }
        }
    }

    /// Process parsed resource data
    pub fn process_resources(&self, snapshot: ResourceSnapshot) {
        self.store_resource(snapshot.clone());
        self.emit(LoopEvent::ResourceSnapshot(snapshot));
    }

    /// Process parsed session metrics
    pub fn process_sessions(&self, metrics: SessionMetrics) {
        self.store_sessions(metrics.clone());
        self.emit(LoopEvent::Sessions(metrics));
    }

    /// Process parsed counter metrics
    pub fn process_counters(&self, counters: Vec<CounterMetric>) {
        self.store_counters(counters.clone());
        self.emit(LoopEvent::Counters(counters));
    }

    /// Process parsed PBP status
    pub fn process_pbp(&self, status: PbpStatus) {
        *self.current_pbp.write() = Some(status.clone());
        self.emit(LoopEvent::PbpStatus(status));
    }

    /// Process parsed HA state
    pub fn process_ha(&self, state: FiresightHaState) {
        *self.current_ha.write() = Some(state.clone());
        self.emit(LoopEvent::HaState(state));
    }

    /// Process parsed firewall identity
    pub fn process_identity(&self, identity: FirewallIdentity) {
        *self.current_identity.write() = Some(identity.clone());
        self.emit(LoopEvent::Identity(identity));
    }

    /// Generate alert
    pub fn generate_alert(&self, alert: FiresightAlert) {
        self.store_alert(alert.clone());
        self.emit(LoopEvent::Alert(alert));
    }

    /// Update prediction
    pub fn update_prediction(&self, prediction: FiresightPrediction) {
        self.store_prediction(prediction.clone());
        self.emit(LoopEvent::Prediction(prediction));
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// EARLY WARNING EVALUATOR
// ═══════════════════════════════════════════════════════════════════════════════

/// Early warning signal definitions
pub fn get_builtin_signals() -> Vec<EarlyWarningSignal> {
    vec![
        // Signal 1: Buffer Pressure Rising
        EarlyWarningSignal {
            id: "EWS-001".to_string(),
            name: "Buffer Pressure Rising".to_string(),
            description: "Packet buffer utilization rising with positive rate of change".to_string(),
            condition: SignalCondition {
                metric: "packet_buffer_pct".to_string(),
                operator: ConditionOperator::GreaterThan,
                threshold: 30.0,
                duration_secs: None,
                rate_of_change: Some(0.0), // Positive RoC
                additional_conditions: vec![],
            },
            severity: FiresightAlertSeverity::Warning,
            recommended_action: "show session packet-buffer-protection".to_string(),
        },
        // Signal 2: Buffer Critical
        EarlyWarningSignal {
            id: "EWS-002".to_string(),
            name: "Buffer Critical".to_string(),
            description: "Packet buffer utilization critically high or PBP zone activated".to_string(),
            condition: SignalCondition {
                metric: "packet_buffer_pct".to_string(),
                operator: ConditionOperator::GreaterThan,
                threshold: 60.0,
                duration_secs: None,
                rate_of_change: None,
                additional_conditions: vec![],
            },
            severity: FiresightAlertSeverity::Critical,
            recommended_action: "Check zones, review PBP blocked IPs".to_string(),
        },
        // Signal 3: Session Exhaustion Forecast
        EarlyWarningSignal {
            id: "EWS-003".to_string(),
            name: "Session Exhaustion Forecast".to_string(),
            description: "Session table projected to exceed 90% within 60 minutes".to_string(),
            condition: SignalCondition {
                metric: "session_utilization_pct".to_string(),
                operator: ConditionOperator::GreaterThan,
                threshold: 70.0,
                duration_secs: None,
                rate_of_change: Some(0.5), // Rising
                additional_conditions: vec![],
            },
            severity: FiresightAlertSeverity::Warning,
            recommended_action: "show session info, review aged-out sessions".to_string(),
        },
        // Signal 4: Session Table Full
        EarlyWarningSignal {
            id: "EWS-004".to_string(),
            name: "Session Table Full".to_string(),
            description: "Session utilization exceeds 95%".to_string(),
            condition: SignalCondition {
                metric: "session_utilization_pct".to_string(),
                operator: ConditionOperator::GreaterThan,
                threshold: 95.0,
                duration_secs: None,
                rate_of_change: None,
                additional_conditions: vec![],
            },
            severity: FiresightAlertSeverity::Critical,
            recommended_action: "Emergency: check for DDoS, review policies".to_string(),
        },
        // Signal 5: HA Desync
        EarlyWarningSignal {
            id: "EWS-005".to_string(),
            name: "HA Desync Detected".to_string(),
            description: "HA config sync is not synchronized for over 60 seconds".to_string(),
            condition: SignalCondition {
                metric: "ha_config_synced".to_string(),
                operator: ConditionOperator::Equals,
                threshold: 0.0, // false
                duration_secs: Some(60),
                rate_of_change: None,
                additional_conditions: vec![],
            },
            severity: FiresightAlertSeverity::Critical,
            recommended_action: "show high-availability state-synchronization".to_string(),
        },
        // Signal 6: CPU Thermal Runaway
        EarlyWarningSignal {
            id: "EWS-006".to_string(),
            name: "CPU Thermal Runaway".to_string(),
            description: "CPU exceeds 70% with sustained positive rate of change".to_string(),
            condition: SignalCondition {
                metric: "dp_cpu_avg".to_string(),
                operator: ConditionOperator::GreaterThan,
                threshold: 70.0,
                duration_secs: Some(300),
                rate_of_change: Some(2.0),
                additional_conditions: vec![],
            },
            severity: FiresightAlertSeverity::Critical,
            recommended_action: "show system resources, identify top process".to_string(),
        },
        // Signal 7: BGP Peer Down
        EarlyWarningSignal {
            id: "EWS-007".to_string(),
            name: "BGP Peer Down".to_string(),
            description: "Any BGP peer not in Established state".to_string(),
            condition: SignalCondition {
                metric: "bgp_peers_down".to_string(),
                operator: ConditionOperator::GreaterThan,
                threshold: 0.0,
                duration_secs: None,
                rate_of_change: None,
                additional_conditions: vec![],
            },
            severity: FiresightAlertSeverity::Warning,
            recommended_action: "show routing protocol bgp peer".to_string(),
        },
        // Signal 8: Memory Pressure
        EarlyWarningSignal {
            id: "EWS-008".to_string(),
            name: "Memory Pressure".to_string(),
            description: "Memory usage exceeds 85%".to_string(),
            condition: SignalCondition {
                metric: "memory_used_pct".to_string(),
                operator: ConditionOperator::GreaterThan,
                threshold: 85.0,
                duration_secs: None,
                rate_of_change: None,
                additional_conditions: vec![],
            },
            severity: FiresightAlertSeverity::Warning,
            recommended_action: "Check for memory leaks, large tables".to_string(),
        },
        // Signal 9: GP Tunnel Collapse
        EarlyWarningSignal {
            id: "EWS-009".to_string(),
            name: "GlobalProtect Tunnel Collapse".to_string(),
            description: "GP active tunnels dropped more than 20% in 5 minutes".to_string(),
            condition: SignalCondition {
                metric: "gp_tunnel_delta_pct".to_string(),
                operator: ConditionOperator::LessThan,
                threshold: -20.0,
                duration_secs: Some(300),
                rate_of_change: None,
                additional_conditions: vec![],
            },
            severity: FiresightAlertSeverity::Critical,
            recommended_action: "Check GP gateway, certificate status".to_string(),
        },
        // Signal 10: Interface Down
        EarlyWarningSignal {
            id: "EWS-010".to_string(),
            name: "Interface Down".to_string(),
            description: "Previously up interface went down".to_string(),
            condition: SignalCondition {
                metric: "interface_down_count".to_string(),
                operator: ConditionOperator::GreaterThan,
                threshold: 0.0,
                duration_secs: None,
                rate_of_change: None,
                additional_conditions: vec![],
            },
            severity: FiresightAlertSeverity::Critical,
            recommended_action: "show interface [name]".to_string(),
        },
    ]
}

/// Evaluate an early warning signal against current metrics
pub fn evaluate_signal(
    signal: &EarlyWarningSignal,
    metrics: &HashMap<String, f64>,
) -> Option<FiresightAlert> {
    let value = metrics.get(&signal.condition.metric)?;

    let threshold_exceeded = match signal.condition.operator {
        ConditionOperator::GreaterThan => *value > signal.condition.threshold,
        ConditionOperator::LessThan => *value < signal.condition.threshold,
        ConditionOperator::GreaterOrEqual => *value >= signal.condition.threshold,
        ConditionOperator::LessOrEqual => *value <= signal.condition.threshold,
        ConditionOperator::Equals => (*value - signal.condition.threshold).abs() < 0.001,
        ConditionOperator::NotEquals => (*value - signal.condition.threshold).abs() >= 0.001,
        _ => false, // RoC and deviation checks need historical data
    };

    if threshold_exceeded {
        Some(FiresightAlert::new(
            "unknown", // Would be set by caller
            signal.severity,
            &signal.name,
            &signal.condition.metric,
            *value,
            signal.condition.threshold,
            &signal.description,
        ).with_recommendation(&signal.recommended_action))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_loop_config_defaults() {
        let config = FiresightLoopConfig::default();
        assert_eq!(config.fast_interval_secs, 20);
        assert_eq!(config.medium_interval_secs, 60);
        assert_eq!(config.slow_interval_secs, 180);
    }

    #[test]
    fn test_default_commands() {
        let commands = get_default_commands();

        let fast_count = commands.iter().filter(|c| c.tier == LoopTier::Fast).count();
        let medium_count = commands.iter().filter(|c| c.tier == LoopTier::Medium).count();
        let slow_count = commands.iter().filter(|c| c.tier == LoopTier::Slow).count();

        assert!(fast_count >= 5, "Should have at least 5 fast tier commands");
        assert!(medium_count >= 5, "Should have at least 5 medium tier commands");
        assert!(slow_count >= 3, "Should have at least 3 slow tier commands");
    }

    #[test]
    fn test_builtin_signals() {
        let signals = get_builtin_signals();
        assert_eq!(signals.len(), 10, "Should have 10 builtin warning signals");
    }

    #[test]
    fn test_evaluate_signal_triggered() {
        let signal = &get_builtin_signals()[0]; // Buffer Pressure Rising
        let mut metrics = HashMap::new();
        metrics.insert("packet_buffer_pct".to_string(), 45.0);

        let alert = evaluate_signal(signal, &metrics);
        assert!(alert.is_some());

        let alert = alert.unwrap();
        assert_eq!(alert.severity, FiresightAlertSeverity::Warning);
    }

    #[test]
    fn test_evaluate_signal_not_triggered() {
        let signal = &get_builtin_signals()[0]; // Buffer Pressure Rising
        let mut metrics = HashMap::new();
        metrics.insert("packet_buffer_pct".to_string(), 10.0);

        let alert = evaluate_signal(signal, &metrics);
        assert!(alert.is_none());
    }

    #[test]
    fn test_loop_status() {
        let engine = FiresightLoopEngine::new("test-fw", FiresightLoopConfig::default());
        let status = engine.get_status();

        assert!(!status.running);
        assert_eq!(status.command_queue_depth, 0);
    }
}
