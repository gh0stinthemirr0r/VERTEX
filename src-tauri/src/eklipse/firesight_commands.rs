//! FIRESIGHT Tauri Commands
//!
//! Phase 4: IPC commands for frontend communication.
//! Exposes FIRESIGHT loop engine functionality to the Svelte frontend.

use crate::eklipse::firesight_loop::{FiresightLoopConfig, FiresightLoopEngine};
use crate::eklipse::firesight_types::*;
use chrono::{DateTime, Utc};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tauri::State;
use tracing::{debug, info, warn};

// ═══════════════════════════════════════════════════════════════════════════════
// STATE MANAGEMENT
// ═══════════════════════════════════════════════════════════════════════════════

/// Global FIRESIGHT state manager
pub struct FiresightState {
    /// Active loop engines by firewall ID
    engines: RwLock<HashMap<String, Arc<RwLock<FiresightLoopEngine>>>>,
    /// Built-in scenarios
    builtin_scenarios: Vec<FiresightScenario>,
    /// Custom scenarios (user-defined)
    custom_scenarios: RwLock<Vec<FiresightScenario>>,
    /// Configuration
    config: RwLock<FiresightLoopConfig>,
}

impl Default for FiresightState {
    fn default() -> Self {
        Self::new()
    }
}

impl FiresightState {
    pub fn new() -> Self {
        Self {
            engines: RwLock::new(HashMap::new()),
            builtin_scenarios: Self::create_builtin_scenarios(),
            custom_scenarios: RwLock::new(Vec::new()),
            config: RwLock::new(FiresightLoopConfig::default()),
        }
    }

    /// Create all built-in scenario definitions
    fn create_builtin_scenarios() -> Vec<FiresightScenario> {
        vec![
            FiresightScenario {
                id: "general_health".to_string(),
                name: "General Health".to_string(),
                icon: "🔍".to_string(),
                description: "Overall firewall wellness monitoring".to_string(),
                metrics: vec![
                    "cpu".to_string(),
                    "memory".to_string(),
                    "sessions".to_string(),
                    "pbp".to_string(),
                    "uptime".to_string(),
                ],
                ssh_commands: vec![],
                alert_overrides: HashMap::new(),
                log_keywords: vec!["error".to_string(), "warning".to_string()],
                is_builtin: true,
                layout: None,
            },
            FiresightScenario {
                id: "packet_buffer_crisis".to_string(),
                name: "Packet Buffer Crisis".to_string(),
                icon: "🔥".to_string(),
                description: "PBP investigation and buffer analysis".to_string(),
                metrics: vec![
                    "packet_buffer_pct".to_string(),
                    "ingress_backlogs".to_string(),
                    "pbp_zones".to_string(),
                    "blocked_ips".to_string(),
                ],
                ssh_commands: vec![
                    LoopCommand {
                        command: "show session packet-buffer-protection".to_string(),
                        tier: LoopTier::Fast,
                        timeout_secs: 15,
                        parser: "pbp_status".to_string(),
                        enabled: true,
                    },
                    LoopCommand {
                        command: "show running resource-monitor ingress-backlogs".to_string(),
                        tier: LoopTier::Fast,
                        timeout_secs: 30,
                        parser: "ingress_backlogs".to_string(),
                        enabled: true,
                    },
                ],
                alert_overrides: {
                    let mut m = HashMap::new();
                    m.insert("packet_buffer_pct".to_string(), 50.0);
                    m
                },
                log_keywords: vec!["pbp".to_string(), "buffer".to_string(), "drop".to_string()],
                is_builtin: true,
                layout: None,
            },
            FiresightScenario {
                id: "session_exhaustion".to_string(),
                name: "Session Exhaustion".to_string(),
                icon: "⚡".to_string(),
                description: "Session table pressure analysis".to_string(),
                metrics: vec![
                    "session_count".to_string(),
                    "session_utilization_pct".to_string(),
                    "cps".to_string(),
                    "tcp_halfopen".to_string(),
                    "aged_out".to_string(),
                ],
                ssh_commands: vec![],
                alert_overrides: {
                    let mut m = HashMap::new();
                    m.insert("session_utilization_pct".to_string(), 80.0);
                    m
                },
                log_keywords: vec!["session".to_string(), "exhausted".to_string()],
                is_builtin: true,
                layout: None,
            },
            FiresightScenario {
                id: "ha_failover".to_string(),
                name: "HA Failover".to_string(),
                icon: "🔄".to_string(),
                description: "HA pair monitoring and sync status".to_string(),
                metrics: vec![
                    "ha_local_state".to_string(),
                    "ha_peer_state".to_string(),
                    "config_synced".to_string(),
                    "running_sync".to_string(),
                ],
                ssh_commands: vec![],
                alert_overrides: HashMap::new(),
                log_keywords: vec!["ha".to_string(), "failover".to_string(), "sync".to_string()],
                is_builtin: true,
                layout: None,
            },
            FiresightScenario {
                id: "threat_storm".to_string(),
                name: "Threat Storm".to_string(),
                icon: "🛡️".to_string(),
                description: "Active attack investigation".to_string(),
                metrics: vec![
                    "threats_per_sec".to_string(),
                    "threat_categories".to_string(),
                    "top_attackers".to_string(),
                ],
                ssh_commands: vec![],
                alert_overrides: HashMap::new(),
                log_keywords: vec![
                    "threat".to_string(),
                    "virus".to_string(),
                    "spyware".to_string(),
                    "exploit".to_string(),
                ],
                is_builtin: true,
                layout: None,
            },
        ]
    }

    /// Get or create engine for a firewall
    pub fn get_or_create_engine(&self, firewall_id: &str) -> Arc<RwLock<FiresightLoopEngine>> {
        let mut engines = self.engines.write();
        engines
            .entry(firewall_id.to_string())
            .or_insert_with(|| {
                let config = self.config.read().clone();
                Arc::new(RwLock::new(FiresightLoopEngine::new(firewall_id, config)))
            })
            .clone()
    }

    /// Get existing engine for a firewall
    pub fn get_engine(&self, firewall_id: &str) -> Option<Arc<RwLock<FiresightLoopEngine>>> {
        self.engines.read().get(firewall_id).cloned()
    }

    /// Remove engine for a firewall
    pub fn remove_engine(&self, firewall_id: &str) {
        self.engines.write().remove(firewall_id);
    }

    /// Get all scenarios (builtin + custom)
    pub fn get_all_scenarios(&self) -> Vec<FiresightScenario> {
        let mut scenarios = self.builtin_scenarios.clone();
        scenarios.extend(self.custom_scenarios.read().iter().cloned());
        scenarios
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// RESPONSE TYPES
// ═══════════════════════════════════════════════════════════════════════════════

/// Standard response wrapper
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiresightResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
    pub timestamp: DateTime<Utc>,
}

impl<T> FiresightResponse<T> {
    pub fn ok(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
            timestamp: Utc::now(),
        }
    }

    pub fn err(message: impl Into<String>) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(message.into()),
            timestamp: Utc::now(),
        }
    }
}

/// Firewall list entry for the UI selector
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirewallListEntry {
    pub id: String,
    pub hostname: String,
    pub model: String,
    pub management_ip: String,
    pub ha_role: Option<HaRole>,
    pub monitoring_active: bool,
}

/// Full FIRESIGHT snapshot for the dashboard
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FiresightSnapshot {
    pub firewall_id: String,
    pub identity: Option<FirewallIdentity>,
    pub resources: Option<ResourceSnapshot>,
    pub sessions: Option<SessionMetrics>,
    pub pbp: Option<PbpStatus>,
    pub ha: Option<FiresightHaState>,
    pub connection: FiresightConnectionStatus,
    pub loop_status: LoopStatus,
    pub active_alerts: Vec<FiresightAlert>,
    pub predictions: Vec<FiresightPrediction>,
    pub timestamp: DateTime<Utc>,
}

// ═══════════════════════════════════════════════════════════════════════════════
// TAURI COMMANDS
// ═══════════════════════════════════════════════════════════════════════════════

/// Get list of available firewalls
#[tauri::command]
pub async fn firesight_get_firewalls(
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<Vec<FirewallListEntry>>, String> {
    debug!("FIRESIGHT: Getting firewall list");

    // In a real implementation, this would query the Connection Manager
    // For now, return engines that have been created
    let engines = state.engines.read();
    let entries: Vec<FirewallListEntry> = engines
        .iter()
        .map(|(id, engine)| {
            let eng = engine.read();
            let identity = eng.get_identity();
            FirewallListEntry {
                id: id.clone(),
                hostname: identity.as_ref().map(|i| i.hostname.clone()).unwrap_or_default(),
                model: identity.as_ref().map(|i| i.model.clone()).unwrap_or_default(),
                management_ip: identity
                    .as_ref()
                    .map(|i| i.management_ip.clone())
                    .unwrap_or_default(),
                ha_role: identity.and_then(|i| i.ha_role),
                monitoring_active: eng.get_status().running,
            }
        })
        .collect();

    Ok(FiresightResponse::ok(entries))
}

/// Get firewall identity
#[tauri::command]
pub async fn firesight_get_identity(
    firewall_id: String,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<FirewallIdentity>, String> {
    debug!("FIRESIGHT: Getting identity for {}", firewall_id);

    let engine = state.get_or_create_engine(&firewall_id);
    let identity = engine.read().get_identity();

    match identity {
        Some(id) => Ok(FiresightResponse::ok(id)),
        None => Ok(FiresightResponse::err("Identity not yet available")),
    }
}

/// Get full snapshot for dashboard
#[tauri::command]
pub async fn firesight_get_snapshot(
    firewall_id: String,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<FiresightSnapshot>, String> {
    debug!("FIRESIGHT: Getting snapshot for {}", firewall_id);

    let engine = state.get_or_create_engine(&firewall_id);
    let eng = engine.read();

    let snapshot = FiresightSnapshot {
        firewall_id: firewall_id.clone(),
        identity: eng.get_identity(),
        resources: eng.get_resources(),
        sessions: eng.get_sessions(),
        pbp: eng.get_pbp(),
        ha: eng.get_ha(),
        connection: eng.get_connection_status(),
        loop_status: eng.get_status(),
        active_alerts: eng.get_alerts(),
        predictions: eng.get_predictions(),
        timestamp: Utc::now(),
    };

    Ok(FiresightResponse::ok(snapshot))
}

/// Get resource snapshot
#[tauri::command]
pub async fn firesight_get_resources(
    firewall_id: String,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<ResourceSnapshot>, String> {
    debug!("FIRESIGHT: Getting resources for {}", firewall_id);

    let engine = state.get_or_create_engine(&firewall_id);
    let resources = engine.read().get_resources();

    match resources {
        Some(r) => Ok(FiresightResponse::ok(r)),
        None => Ok(FiresightResponse::err("Resources not yet available")),
    }
}

/// Get resource history
#[tauri::command]
pub async fn firesight_get_resource_history(
    firewall_id: String,
    limit: Option<usize>,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<Vec<ResourceSnapshot>>, String> {
    debug!("FIRESIGHT: Getting resource history for {}", firewall_id);

    let engine = state.get_or_create_engine(&firewall_id);
    let history = engine.read().get_resource_history(limit.unwrap_or(100));

    Ok(FiresightResponse::ok(history))
}

/// Get session metrics
#[tauri::command]
pub async fn firesight_get_sessions(
    firewall_id: String,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<SessionMetrics>, String> {
    debug!("FIRESIGHT: Getting sessions for {}", firewall_id);

    let engine = state.get_or_create_engine(&firewall_id);
    let sessions = engine.read().get_sessions();

    match sessions {
        Some(s) => Ok(FiresightResponse::ok(s)),
        None => Ok(FiresightResponse::err("Sessions not yet available")),
    }
}

/// Get PBP status
#[tauri::command]
pub async fn firesight_get_pbp(
    firewall_id: String,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<PbpStatus>, String> {
    debug!("FIRESIGHT: Getting PBP for {}", firewall_id);

    let engine = state.get_or_create_engine(&firewall_id);
    let pbp = engine.read().get_pbp();

    match pbp {
        Some(p) => Ok(FiresightResponse::ok(p)),
        None => Ok(FiresightResponse::err("PBP status not yet available")),
    }
}

/// Get HA state
#[tauri::command]
pub async fn firesight_get_ha(
    firewall_id: String,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<FiresightHaState>, String> {
    debug!("FIRESIGHT: Getting HA for {}", firewall_id);

    let engine = state.get_or_create_engine(&firewall_id);
    let ha = engine.read().get_ha();

    match ha {
        Some(h) => Ok(FiresightResponse::ok(h)),
        None => Ok(FiresightResponse::err("HA state not yet available")),
    }
}

/// Get active alerts
#[tauri::command]
pub async fn firesight_get_alerts(
    firewall_id: String,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<Vec<FiresightAlert>>, String> {
    debug!("FIRESIGHT: Getting alerts for {}", firewall_id);

    let engine = state.get_or_create_engine(&firewall_id);
    let alerts = engine.read().get_alerts();

    Ok(FiresightResponse::ok(alerts))
}

/// Acknowledge an alert
#[tauri::command]
pub async fn firesight_acknowledge_alert(
    firewall_id: String,
    alert_id: String,
    notes: Option<String>,
    _state: State<'_, FiresightState>,
) -> Result<FiresightResponse<bool>, String> {
    debug!(
        "FIRESIGHT: Acknowledging alert {} for {}",
        alert_id, firewall_id
    );

    // In real implementation, would update the alert in the engine
    // For now, just return success
    info!("Alert {} acknowledged with notes: {:?}", alert_id, notes);

    Ok(FiresightResponse::ok(true))
}

/// Get current predictions
#[tauri::command]
pub async fn firesight_get_predictions(
    firewall_id: String,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<Vec<FiresightPrediction>>, String> {
    debug!("FIRESIGHT: Getting predictions for {}", firewall_id);

    let engine = state.get_or_create_engine(&firewall_id);
    let predictions = engine.read().get_predictions();

    Ok(FiresightResponse::ok(predictions))
}

/// Get recent logs
#[tauri::command]
pub async fn firesight_get_logs(
    firewall_id: String,
    limit: Option<usize>,
    source: Option<LogSourceType>,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<Vec<FiresightLogEntry>>, String> {
    debug!("FIRESIGHT: Getting logs for {}", firewall_id);

    let engine = state.get_or_create_engine(&firewall_id);
    let mut logs = engine.read().get_logs(limit.unwrap_or(100));

    // Filter by source if specified
    if let Some(src) = source {
        logs.retain(|l| l.source == src);
    }

    Ok(FiresightResponse::ok(logs))
}

/// Get all scenarios
#[tauri::command]
pub async fn firesight_get_scenarios(
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<Vec<FiresightScenario>>, String> {
    debug!("FIRESIGHT: Getting scenarios");

    let scenarios = state.get_all_scenarios();
    Ok(FiresightResponse::ok(scenarios))
}

/// Create custom scenario
#[tauri::command]
pub async fn firesight_create_scenario(
    scenario: FiresightScenario,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<FiresightScenario>, String> {
    debug!("FIRESIGHT: Creating scenario {}", scenario.id);

    if scenario.is_builtin {
        return Ok(FiresightResponse::err("Cannot create builtin scenario"));
    }

    let mut scenarios = state.custom_scenarios.write();

    // Check for duplicate ID
    if scenarios.iter().any(|s| s.id == scenario.id) {
        return Ok(FiresightResponse::err("Scenario with this ID already exists"));
    }

    scenarios.push(scenario.clone());
    Ok(FiresightResponse::ok(scenario))
}

/// Update custom scenario
#[tauri::command]
pub async fn firesight_update_scenario(
    scenario: FiresightScenario,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<FiresightScenario>, String> {
    debug!("FIRESIGHT: Updating scenario {}", scenario.id);

    if scenario.is_builtin {
        return Ok(FiresightResponse::err("Cannot update builtin scenario"));
    }

    let mut scenarios = state.custom_scenarios.write();

    if let Some(existing) = scenarios.iter_mut().find(|s| s.id == scenario.id) {
        *existing = scenario.clone();
        Ok(FiresightResponse::ok(scenario))
    } else {
        Ok(FiresightResponse::err("Scenario not found"))
    }
}

/// Delete custom scenario
#[tauri::command]
pub async fn firesight_delete_scenario(
    scenario_id: String,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<bool>, String> {
    debug!("FIRESIGHT: Deleting scenario {}", scenario_id);

    // Check if builtin
    if state.builtin_scenarios.iter().any(|s| s.id == scenario_id) {
        return Ok(FiresightResponse::err("Cannot delete builtin scenario"));
    }

    let mut scenarios = state.custom_scenarios.write();
    let len_before = scenarios.len();
    scenarios.retain(|s| s.id != scenario_id);

    if scenarios.len() < len_before {
        Ok(FiresightResponse::ok(true))
    } else {
        Ok(FiresightResponse::err("Scenario not found"))
    }
}

/// Get loop status
#[tauri::command]
pub async fn firesight_get_loop_status(
    firewall_id: String,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<LoopStatus>, String> {
    debug!("FIRESIGHT: Getting loop status for {}", firewall_id);

    let engine = state.get_or_create_engine(&firewall_id);
    let status = engine.read().get_status();

    Ok(FiresightResponse::ok(status))
}

/// Start monitoring loop
#[tauri::command]
pub async fn firesight_start_loop(
    firewall_id: String,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<bool>, String> {
    info!("FIRESIGHT: Starting loop for {}", firewall_id);

    let _engine = state.get_or_create_engine(&firewall_id);

    // In a real implementation, would spawn the loop task
    // For now, just return success
    // let control_tx = _engine.read().control_sender();
    // control_tx.send(LoopControlCommand::Start).await.ok();

    Ok(FiresightResponse::ok(true))
}

/// Stop monitoring loop
#[tauri::command]
pub async fn firesight_stop_loop(
    firewall_id: String,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<bool>, String> {
    info!("FIRESIGHT: Stopping loop for {}", firewall_id);

    if let Some(_engine) = state.get_engine(&firewall_id) {
        // In real implementation, would send stop command
        // let control_tx = _engine.read().control_sender();
        // control_tx.send(LoopControlCommand::Stop).await.ok();
        Ok(FiresightResponse::ok(true))
    } else {
        Ok(FiresightResponse::err("Firewall not found"))
    }
}

/// Pause monitoring loop
#[tauri::command]
pub async fn firesight_pause_loop(
    firewall_id: String,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<bool>, String> {
    info!("FIRESIGHT: Pausing loop for {}", firewall_id);

    if let Some(_engine) = state.get_engine(&firewall_id) {
        Ok(FiresightResponse::ok(true))
    } else {
        Ok(FiresightResponse::err("Firewall not found"))
    }
}

/// Resume monitoring loop
#[tauri::command]
pub async fn firesight_resume_loop(
    firewall_id: String,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<bool>, String> {
    info!("FIRESIGHT: Resuming loop for {}", firewall_id);

    if let Some(_engine) = state.get_engine(&firewall_id) {
        Ok(FiresightResponse::ok(true))
    } else {
        Ok(FiresightResponse::err("Firewall not found"))
    }
}

/// Force immediate poll
#[tauri::command]
pub async fn firesight_trigger_poll(
    firewall_id: String,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<bool>, String> {
    info!("FIRESIGHT: Triggering poll for {}", firewall_id);

    if let Some(_engine) = state.get_engine(&firewall_id) {
        Ok(FiresightResponse::ok(true))
    } else {
        Ok(FiresightResponse::err("Firewall not found"))
    }
}

/// Change active scenario
#[tauri::command]
pub async fn firesight_change_scenario(
    firewall_id: String,
    scenario_id: String,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<bool>, String> {
    info!(
        "FIRESIGHT: Changing scenario for {} to {}",
        firewall_id, scenario_id
    );

    // Verify scenario exists
    let all_scenarios = state.get_all_scenarios();
    if !all_scenarios.iter().any(|s| s.id == scenario_id) {
        return Ok(FiresightResponse::err("Scenario not found"));
    }

    // Map scenario_id string to BuiltinScenario enum
    let builtin_scenario = match scenario_id.as_str() {
        "general_health" => BuiltinScenario::GeneralHealth,
        "packet_buffer_crisis" => BuiltinScenario::PacketBufferCrisis,
        "session_exhaustion" => BuiltinScenario::SessionExhaustion,
        "threat_storm" => BuiltinScenario::ThreatStorm,
        "ha_failover" => BuiltinScenario::HaFailover,
        "global_protect" => BuiltinScenario::GlobalProtect,
        "routing_vpn" => BuiltinScenario::RoutingVpn,
        "throughput_analysis" => BuiltinScenario::ThroughputAnalysis,
        "commit_jobs" => BuiltinScenario::CommitJobs,
        "resource_deep_dive" => BuiltinScenario::ResourceDeepDive,
        _ => {
            // Fallback for custom scenarios or unknown - use GeneralHealth
            warn!("Unknown scenario_id '{}', falling back to GeneralHealth", scenario_id);
            BuiltinScenario::GeneralHealth
        }
    };

    if let Some(engine) = state.get_engine(&firewall_id) {
        engine.read().change_scenario(builtin_scenario);
        Ok(FiresightResponse::ok(true))
    } else {
        Ok(FiresightResponse::err("Firewall not found"))
    }
}

/// Execute ad-hoc SSH command
#[tauri::command]
pub async fn firesight_execute_command(
    firewall_id: String,
    command: String,
    timeout_secs: Option<u64>,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<String>, String> {
    info!("FIRESIGHT: Executing command for {}: {}", firewall_id, command);

    // In real implementation, would execute via SSH channel
    // For now, return placeholder
    let _ = state.get_or_create_engine(&firewall_id);
    let _ = timeout_secs.unwrap_or(30);

    Ok(FiresightResponse::ok(format!(
        "Command '{}' executed (placeholder)",
        command
    )))
}

/// Update loop configuration
#[tauri::command]
pub async fn firesight_update_config(
    config: FiresightLoopConfig,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<FiresightLoopConfig>, String> {
    info!("FIRESIGHT: Updating configuration");

    *state.config.write() = config.clone();
    Ok(FiresightResponse::ok(config))
}

/// Get connection status
#[tauri::command]
pub async fn firesight_get_connection_status(
    firewall_id: String,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<FiresightConnectionStatus>, String> {
    debug!("FIRESIGHT: Getting connection status for {}", firewall_id);

    let engine = state.get_or_create_engine(&firewall_id);
    let status = engine.read().get_connection_status();

    Ok(FiresightResponse::ok(status))
}

/// Get counter metrics
#[tauri::command]
pub async fn firesight_get_counters(
    firewall_id: String,
    filter: Option<String>,
    state: State<'_, FiresightState>,
) -> Result<FiresightResponse<Vec<Vec<CounterMetric>>>, String> {
    debug!("FIRESIGHT: Getting counters for {}", firewall_id);

    let engine = state.get_or_create_engine(&firewall_id);
    let history = engine.read().get_counter_history(10);

    // In real implementation, would filter by keyword
    let _ = filter;

    Ok(FiresightResponse::ok(history))
}

// ═══════════════════════════════════════════════════════════════════════════════
// COMMAND HANDLER REGISTRATION
// ═══════════════════════════════════════════════════════════════════════════════

/// Get all FIRESIGHT command handlers for Tauri
pub fn get_firesight_handlers() -> Vec<&'static str> {
    vec![
        "firesight_get_firewalls",
        "firesight_get_identity",
        "firesight_get_snapshot",
        "firesight_get_resources",
        "firesight_get_resource_history",
        "firesight_get_sessions",
        "firesight_get_pbp",
        "firesight_get_ha",
        "firesight_get_alerts",
        "firesight_acknowledge_alert",
        "firesight_get_predictions",
        "firesight_get_logs",
        "firesight_get_scenarios",
        "firesight_create_scenario",
        "firesight_update_scenario",
        "firesight_delete_scenario",
        "firesight_get_loop_status",
        "firesight_start_loop",
        "firesight_stop_loop",
        "firesight_pause_loop",
        "firesight_resume_loop",
        "firesight_trigger_poll",
        "firesight_change_scenario",
        "firesight_execute_command",
        "firesight_update_config",
        "firesight_get_connection_status",
        "firesight_get_counters",
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_firesight_state_creation() {
        let state = FiresightState::new();
        assert!(!state.builtin_scenarios.is_empty());
    }

    #[test]
    fn test_builtin_scenarios() {
        let state = FiresightState::new();
        let scenarios = state.get_all_scenarios();

        assert!(scenarios.iter().any(|s| s.id == "general_health"));
        assert!(scenarios.iter().any(|s| s.id == "packet_buffer_crisis"));
        assert!(scenarios.iter().all(|s| s.is_builtin));
    }

    #[test]
    fn test_response_ok() {
        let response: FiresightResponse<String> = FiresightResponse::ok("test".to_string());
        assert!(response.success);
        assert!(response.data.is_some());
        assert!(response.error.is_none());
    }

    #[test]
    fn test_response_err() {
        let response: FiresightResponse<String> = FiresightResponse::err("error message");
        assert!(!response.success);
        assert!(response.data.is_none());
        assert!(response.error.is_some());
    }

    #[test]
    fn test_engine_creation() {
        let state = FiresightState::new();
        let engine1 = state.get_or_create_engine("fw-001");
        let engine2 = state.get_or_create_engine("fw-001");

        // Should return the same engine
        assert!(Arc::ptr_eq(&engine1, &engine2));
    }
}
