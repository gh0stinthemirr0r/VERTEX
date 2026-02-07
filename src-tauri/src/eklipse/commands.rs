//! EKLIPSE Tauri Commands
//!
//! IPC command handlers for the EKLIPSE frontend.

use super::api_collector::ApiCollector;
use super::ssh_channel::{SshSessionManager, SshChannelHealth, PollingConfig, panos_commands};
use super::syntax_highlighter::SyntaxHighlighter;
use super::telemetry::{TelemetryManager, MonitorSession};
use super::types::*;
use crate::commands::pagen::PaGenState;
use crate::ssh::{ConnectionConfig, AuthMethod, SecureString};
use std::sync::Arc;
use tauri::State;
use once_cell::sync::Lazy;
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};

// Global telemetry manager
static TELEMETRY_MANAGER: Lazy<TelemetryManager> = Lazy::new(TelemetryManager::new);

// Active API collectors
static COLLECTORS: Lazy<RwLock<std::collections::HashMap<String, Arc<ApiCollector>>>> =
    Lazy::new(|| RwLock::new(std::collections::HashMap::new()));

// SSH session manager
static SSH_MANAGER: Lazy<SshSessionManager> = Lazy::new(SshSessionManager::new);

// Monitor sessions (combines API + SSH)
static MONITOR_SESSIONS: Lazy<RwLock<std::collections::HashMap<String, Arc<MonitorSession>>>> =
    Lazy::new(|| RwLock::new(std::collections::HashMap::new()));

// Syntax highlighter (thread-safe singleton)
static HIGHLIGHTER: Lazy<SyntaxHighlighter> = Lazy::new(SyntaxHighlighter::new);

/// Get system information from a firewall
#[tauri::command]
pub async fn eklipse_get_system_info(
    connection_id: String,
    pagen_state: State<'_, Arc<PaGenState>>,
) -> Result<SystemInfo, String> {
    // Get connection from PA-GEN
    let connection = pagen_state
        .get_connection(&connection_id)
        .ok_or_else(|| "Connection not found".to_string())?;

    // Create collector
    let collector = ApiCollector::new(&connection.hostname, &connection.api_key, false)
        .map_err(|e| format!("Failed to create collector: {}", e))?;

    // Fetch system info
    let info = collector
        .get_system_info()
        .await
        .map_err(|e| format!("Failed to get system info: {}", e))?;

    // Store collector for reuse
    COLLECTORS.write().insert(connection_id, Arc::new(collector));

    Ok(info)
}

/// Poll metrics from a firewall
#[tauri::command]
pub async fn eklipse_poll_metrics(
    connection_id: String,
    pagen_state: State<'_, Arc<PaGenState>>,
) -> Result<ResourceMetrics, String> {
    // Check if we have an existing collector
    let collector = {
        let collectors = COLLECTORS.read();
        collectors.get(&connection_id).cloned()
    };

    let collector = match collector {
        Some(c) => c,
        None => {
            // Create new collector
            let connection = pagen_state
                .get_connection(&connection_id)
                .ok_or_else(|| "Connection not found".to_string())?;

            let new_collector = ApiCollector::new(&connection.hostname, &connection.api_key, false)
                .map_err(|e| format!("Failed to create collector: {}", e))?;

            let collector = Arc::new(new_collector);
            COLLECTORS.write().insert(connection_id.clone(), collector.clone());
            collector
        }
    };

    // Collect full snapshot
    let snapshot = collector
        .collect_snapshot()
        .await
        .map_err(|e| format!("Failed to collect snapshot: {}", e))?;

    // Update telemetry store
    let store = TELEMETRY_MANAGER.get_or_create_store(&connection_id);
    store.update_from_snapshot(&snapshot);

    Ok(snapshot.resources)
}

/// Get a full telemetry snapshot
#[tauri::command]
pub async fn eklipse_get_snapshot(
    connection_id: String,
    pagen_state: State<'_, Arc<PaGenState>>,
) -> Result<TelemetrySnapshot, String> {
    let collector = {
        let collectors = COLLECTORS.read();
        collectors.get(&connection_id).cloned()
    };

    let collector = match collector {
        Some(c) => c,
        None => {
            let connection = pagen_state
                .get_connection(&connection_id)
                .ok_or_else(|| "Connection not found".to_string())?;

            let new_collector = ApiCollector::new(&connection.hostname, &connection.api_key, false)
                .map_err(|e| format!("Failed to create collector: {}", e))?;

            let collector = Arc::new(new_collector);
            COLLECTORS.write().insert(connection_id.clone(), collector.clone());
            collector
        }
    };

    collector
        .collect_snapshot()
        .await
        .map_err(|e| format!("Failed to collect snapshot: {}", e))
}

/// Get current metrics from telemetry store (cached)
#[tauri::command]
pub async fn eklipse_get_current_metrics(
    connection_id: String,
) -> Result<ResourceMetrics, String> {
    let store = TELEMETRY_MANAGER
        .get_store(&connection_id)
        .ok_or_else(|| "No telemetry data for this connection".to_string())?;

    Ok(store.get_current_metrics())
}

/// Get alerts for a connection
#[tauri::command]
pub async fn eklipse_get_alerts(
    connection_id: String,
) -> Result<Vec<Alert>, String> {
    let store = TELEMETRY_MANAGER
        .get_store(&connection_id)
        .ok_or_else(|| "No telemetry data for this connection".to_string())?;

    Ok(store.get_alerts())
}

/// Acknowledge an alert
#[tauri::command]
pub async fn eklipse_acknowledge_alert(
    connection_id: String,
    alert_id: String,
) -> Result<(), String> {
    let store = TELEMETRY_MANAGER
        .get_store(&connection_id)
        .ok_or_else(|| "No telemetry data for this connection".to_string())?;

    let mut alerts = store.alerts.write();
    if let Some(alert) = alerts.iter_mut().find(|a| a.id == alert_id) {
        alert.acknowledged = true;
    }

    Ok(())
}

/// Disconnect and cleanup collector
#[tauri::command]
pub async fn eklipse_disconnect(
    connection_id: String,
) -> Result<(), String> {
    COLLECTORS.write().remove(&connection_id);
    Ok(())
}

/// List active monitoring sessions
#[tauri::command]
pub async fn eklipse_list_sessions() -> Result<Vec<String>, String> {
    Ok(TELEMETRY_MANAGER.list_devices())
}

// ═══════════════════════════════════════════════════════════════════════════════
// SSH CHANNEL COMMANDS
// ═══════════════════════════════════════════════════════════════════════════════

/// SSH connection request
#[derive(Debug, Clone, Deserialize)]
pub struct SshConnectRequest {
    pub device_id: String,
    pub device_name: String,
    pub host: String,
    pub port: Option<u16>,
    pub username: String,
    pub password: String,
}

/// Start an SSH monitoring session
#[tauri::command]
pub async fn eklipse_ssh_connect(request: SshConnectRequest) -> Result<SshChannelHealth, String> {
    // Create connection config
    let config = ConnectionConfig {
        host: request.host,
        port: request.port.unwrap_or(22),
        username: request.username,
        auth_method: AuthMethod::Password {
            password: SecureString::new(request.password),
        },
        connection_timeout_secs: 30,
        command_timeout_secs: 60,
        keepalive_interval_secs: 30,
        max_retries: 3,
        retry_delay_ms: 1000,
    };

    // Create monitor session
    let session = Arc::new(MonitorSession::new(
        &request.device_id,
        &request.device_name,
        MonitorConfig::default(),
    ));

    // Store session
    MONITOR_SESSIONS.write().insert(request.device_id.clone(), session.clone());

    // Create SSH channel
    SSH_MANAGER.create_channel(&request.device_id, config, session)
        .await
        .map_err(|e| format!("SSH connection failed: {}", e))?;

    // Get channel health
    let channel = SSH_MANAGER.get_channel(&request.device_id)
        .ok_or_else(|| "Channel not found after creation".to_string())?;

    Ok(channel.health())
}

/// Disconnect SSH session
#[tauri::command]
pub async fn eklipse_ssh_disconnect(device_id: String) -> Result<(), String> {
    SSH_MANAGER.remove_channel(&device_id)
        .await
        .map_err(|e| format!("Disconnect failed: {}", e))?;

    MONITOR_SESSIONS.write().remove(&device_id);
    Ok(())
}

/// Execute an SSH command
#[tauri::command]
pub async fn eklipse_ssh_execute(
    device_id: String,
    command: String,
    timeout_secs: Option<u64>,
) -> Result<SshCommandResult, String> {
    let timeout = timeout_secs.unwrap_or(30);

    let result = SSH_MANAGER.execute_immediate(&device_id, &command, timeout)
        .await
        .map_err(|e| format!("Command failed: {}", e))?;

    // Highlight the output
    let highlighted = HIGHLIGHTER.highlight_html(&result.stdout);

    Ok(SshCommandResult {
        command,
        stdout: result.stdout,
        stderr: result.stderr,
        highlighted,
        exit_code: result.exit_code,
        duration_ms: result.duration_ms,
    })
}

/// SSH command result
#[derive(Debug, Clone, Serialize)]
pub struct SshCommandResult {
    pub command: String,
    pub stdout: String,
    pub stderr: String,
    pub highlighted: String,
    pub exit_code: i32,
    pub duration_ms: u64,
}

/// Queue an SSH command (for polling loop)
#[tauri::command]
pub async fn eklipse_ssh_queue_command(
    device_id: String,
    command: String,
    category: String,
) -> Result<(), String> {
    let category = match category.as_str() {
        "cpu" => MetricCategory::Cpu,
        "memory" => MetricCategory::Memory,
        "sessions" => MetricCategory::Sessions,
        "buffers" => MetricCategory::Buffers,
        "throughput" => MetricCategory::Throughput,
        "drops" => MetricCategory::Drops,
        "threats" => MetricCategory::Threats,
        "ha" => MetricCategory::Ha,
        "globalprotect" => MetricCategory::GlobalProtect,
        "routing" => MetricCategory::Routing,
        "interfaces" => MetricCategory::Interfaces,
        "logging" => MetricCategory::Logging,
        "certificates" => MetricCategory::Certificates,
        _ => MetricCategory::System,
    };

    SSH_MANAGER.send_command(&device_id, &command, category)
        .map_err(|e| format!("Failed to queue command: {}", e))
}

/// Get SSH channel health
#[tauri::command]
pub async fn eklipse_ssh_health(device_id: String) -> Result<SshChannelHealth, String> {
    let channel = SSH_MANAGER.get_channel(&device_id)
        .ok_or_else(|| "SSH channel not found".to_string())?;

    Ok(channel.health())
}

/// Set SSH polling configuration
#[tauri::command]
pub async fn eklipse_ssh_set_polling(
    device_id: String,
    fast_interval: u64,
    medium_interval: u64,
    slow_interval: u64,
) -> Result<(), String> {
    let channel = SSH_MANAGER.get_channel(&device_id)
        .ok_or_else(|| "SSH channel not found".to_string())?;

    channel.set_polling_config(PollingConfig {
        identity_interval: 300,
        fast_interval,
        medium_interval,
        slow_interval,
    });

    Ok(())
}

/// Pause/resume SSH polling
#[tauri::command]
pub async fn eklipse_ssh_set_polling_active(
    device_id: String,
    active: bool,
) -> Result<(), String> {
    let channel = SSH_MANAGER.get_channel(&device_id)
        .ok_or_else(|| "SSH channel not found".to_string())?;

    if active {
        channel.start_polling();
    } else {
        channel.stop_polling();
    }

    Ok(())
}

/// List connected SSH devices
#[tauri::command]
pub async fn eklipse_ssh_list_devices() -> Result<Vec<String>, String> {
    Ok(SSH_MANAGER.device_ids())
}

// ═══════════════════════════════════════════════════════════════════════════════
// SYNTAX HIGHLIGHTING COMMANDS
// ═══════════════════════════════════════════════════════════════════════════════

/// Highlight PAN-OS CLI output
#[tauri::command]
pub fn eklipse_highlight_output(text: String) -> String {
    HIGHLIGHTER.highlight_html(&text)
}

/// Get CSS styles for syntax highlighting
#[tauri::command]
pub fn eklipse_highlight_styles() -> &'static str {
    SyntaxHighlighter::css_styles()
}

// ═══════════════════════════════════════════════════════════════════════════════
// MONITOR SESSION COMMANDS
// ═══════════════════════════════════════════════════════════════════════════════

/// Get monitor session info
#[tauri::command]
pub async fn eklipse_get_session_info(device_id: String) -> Result<MonitorSessionInfo, String> {
    let session = MONITOR_SESSIONS.read()
        .get(&device_id)
        .cloned()
        .ok_or_else(|| "Session not found".to_string())?;

    Ok(session.get_info())
}

/// Set active scenario
#[tauri::command]
pub async fn eklipse_set_scenario(device_id: String, scenario: String) -> Result<(), String> {
    let session = MONITOR_SESSIONS.read()
        .get(&device_id)
        .cloned()
        .ok_or_else(|| "Session not found".to_string())?;

    let scenario_id = match scenario.as_str() {
        "overview" => ScenarioId::Overview,
        "packet_buffer_crisis" => ScenarioId::PacketBufferCrisis,
        "session_capacity" => ScenarioId::SessionCapacity,
        "ha_health" => ScenarioId::HaHealth,
        "threat_investigation" => ScenarioId::ThreatInvestigation,
        "interface_diagnostics" => ScenarioId::InterfaceDiagnostics,
        "global_protect" => ScenarioId::GlobalProtect,
        "performance_baseline" => ScenarioId::PerformanceBaseline,
        "routing_stability" => ScenarioId::RoutingStability,
        "compliance_audit" => ScenarioId::ComplianceAudit,
        _ => ScenarioId::Custom,
    };

    session.set_scenario(scenario_id);
    Ok(())
}

/// Pause/resume session
#[tauri::command]
pub async fn eklipse_set_paused(device_id: String, paused: bool) -> Result<(), String> {
    let session = MONITOR_SESSIONS.read()
        .get(&device_id)
        .cloned()
        .ok_or_else(|| "Session not found".to_string())?;

    session.set_paused(paused);
    Ok(())
}

// ═══════════════════════════════════════════════════════════════════════════════
// PAN-OS QUICK COMMANDS
// ═══════════════════════════════════════════════════════════════════════════════

/// Quick SSH commands for common PAN-OS operations
#[derive(Debug, Clone, Serialize)]
pub struct QuickCommand {
    pub id: String,
    pub name: String,
    pub command: String,
    pub category: String,
    pub description: String,
}

// ═══════════════════════════════════════════════════════════════════════════════
// SCENARIO COMMANDS
// ═══════════════════════════════════════════════════════════════════════════════

/// Get all available scenarios
#[tauri::command]
pub fn eklipse_get_scenarios() -> Vec<super::scenarios::ScenarioSummary> {
    super::scenarios::get_scenario_summaries()
}

/// Get full scenario configuration
#[tauri::command]
pub fn eklipse_get_scenario_config(scenario: String) -> Result<super::scenarios::ScenarioConfig, String> {
    let scenario_id = match scenario.as_str() {
        "overview" => ScenarioId::Overview,
        "packet_buffer_crisis" => ScenarioId::PacketBufferCrisis,
        "session_capacity" => ScenarioId::SessionCapacity,
        "ha_health" => ScenarioId::HaHealth,
        "threat_investigation" => ScenarioId::ThreatInvestigation,
        "interface_diagnostics" => ScenarioId::InterfaceDiagnostics,
        "global_protect" => ScenarioId::GlobalProtect,
        "performance_baseline" => ScenarioId::PerformanceBaseline,
        "routing_stability" => ScenarioId::RoutingStability,
        "compliance_audit" => ScenarioId::ComplianceAudit,
        "custom" => ScenarioId::Custom,
        _ => return Err(format!("Unknown scenario: {}", scenario)),
    };

    super::scenarios::get_scenario(scenario_id)
        .ok_or_else(|| format!("Scenario not found: {}", scenario))
}

/// Apply a scenario to a monitor session
#[tauri::command]
pub async fn eklipse_apply_scenario(
    device_id: String,
    scenario: String,
) -> Result<(), String> {
    // Get scenario config
    let config = eklipse_get_scenario_config(scenario.clone())?;

    // Update session scenario
    let session = MONITOR_SESSIONS.read()
        .get(&device_id)
        .cloned()
        .ok_or_else(|| "Session not found".to_string())?;

    session.set_scenario(config.id);

    // Update SSH polling if connected
    if let Some(channel) = SSH_MANAGER.get_channel(&device_id) {
        let (fast, medium, slow) = config.polling_profile.intervals();
        channel.set_polling_config(PollingConfig {
            identity_interval: 300,
            fast_interval: fast,
            medium_interval: medium,
            slow_interval: slow,
        });
    }

    Ok(())
}

// ═══════════════════════════════════════════════════════════════════════════════
// PAN-OS QUICK COMMANDS
// ═══════════════════════════════════════════════════════════════════════════════

/// Get list of quick commands
#[tauri::command]
pub fn eklipse_get_quick_commands() -> Vec<QuickCommand> {
    vec![
        QuickCommand {
            id: "sys_info".into(),
            name: "System Info".into(),
            command: panos_commands::SHOW_SYSTEM_INFO.into(),
            category: "system".into(),
            description: "Show system information (hostname, version, uptime)".into(),
        },
        QuickCommand {
            id: "sys_resources".into(),
            name: "Resources".into(),
            command: panos_commands::SHOW_SYSTEM_RESOURCES.into(),
            category: "cpu".into(),
            description: "Show CPU and memory usage".into(),
        },
        QuickCommand {
            id: "session_info".into(),
            name: "Sessions".into(),
            command: panos_commands::SHOW_SESSION_INFO.into(),
            category: "sessions".into(),
            description: "Show session table statistics".into(),
        },
        QuickCommand {
            id: "ha_state".into(),
            name: "HA State".into(),
            command: panos_commands::SHOW_HIGH_AVAILABILITY_STATE.into(),
            category: "ha".into(),
            description: "Show high availability state".into(),
        },
        QuickCommand {
            id: "ha_all".into(),
            name: "HA Details".into(),
            command: panos_commands::SHOW_HIGH_AVAILABILITY_ALL.into(),
            category: "ha".into(),
            description: "Show full HA configuration and state".into(),
        },
        QuickCommand {
            id: "counters".into(),
            name: "Counters".into(),
            command: panos_commands::SHOW_COUNTER_GLOBAL.into(),
            category: "drops".into(),
            description: "Show global counters".into(),
        },
        QuickCommand {
            id: "counters_drops".into(),
            name: "Drop Counters".into(),
            command: panos_commands::SHOW_COUNTER_GLOBAL_FILTER_SEVERITY_DROP.into(),
            category: "drops".into(),
            description: "Show drop counters only".into(),
        },
        QuickCommand {
            id: "interfaces".into(),
            name: "Interfaces".into(),
            command: panos_commands::SHOW_INTERFACE_ALL.into(),
            category: "interfaces".into(),
            description: "Show all interface statistics".into(),
        },
        QuickCommand {
            id: "routing".into(),
            name: "Routing".into(),
            command: panos_commands::SHOW_ROUTING_SUMMARY.into(),
            category: "routing".into(),
            description: "Show routing table summary".into(),
        },
        QuickCommand {
            id: "gp_users".into(),
            name: "GP Users".into(),
            command: panos_commands::SHOW_GLOBAL_PROTECT_GATEWAY_CURRENT_USER.into(),
            category: "globalprotect".into(),
            description: "Show connected GlobalProtect users".into(),
        },
        QuickCommand {
            id: "gp_stats".into(),
            name: "GP Stats".into(),
            command: panos_commands::SHOW_GLOBAL_PROTECT_GATEWAY_STATISTICS.into(),
            category: "globalprotect".into(),
            description: "Show GlobalProtect gateway statistics".into(),
        },
        QuickCommand {
            id: "pbp".into(),
            name: "Packet Buffer".into(),
            command: panos_commands::SHOW_RUNNING_RESOURCE_MONITOR_INGRESS.into(),
            category: "buffers".into(),
            description: "Show packet buffer and PBP status".into(),
        },
        QuickCommand {
            id: "threats".into(),
            name: "Threats".into(),
            command: panos_commands::SHOW_THREAT_STATISTICS.into(),
            category: "threats".into(),
            description: "Show threat prevention statistics".into(),
        },
        QuickCommand {
            id: "logs_system".into(),
            name: "System Logs".into(),
            command: panos_commands::SHOW_LOG_SYSTEM.into(),
            category: "logging".into(),
            description: "Show recent system logs".into(),
        },
    ]
}

// ═══════════════════════════════════════════════════════════════════════════════
// EXPORT COMMANDS
// ═══════════════════════════════════════════════════════════════════════════════

use crate::reporting::eklipse_export::{
    EklipseExportFormat, EklipseExportOptions, EklipseExportResult,
    EklipseReportContext, EklipseReportMetadata,
    generate_eklipse_html, generate_eklipse_log, generate_eklipse_filename,
};

/// Export EKLIPSE report in HTML or LOG format
#[tauri::command]
pub async fn eklipse_export_report(
    format: String,
    options: EklipseExportOptions,
) -> Result<EklipseExportResult, String> {
    // Determine format
    let export_format = match format.to_lowercase().as_str() {
        "html" => EklipseExportFormat::Html,
        "log" => EklipseExportFormat::Log,
        _ => return Err(format!("Unsupported export format: {}", format)),
    };

    // Gather session data from all active sessions
    // For now, create a placeholder context - in production this would
    // aggregate data from the active EKLIPSE sessions
    let sessions = MONITOR_SESSIONS.read();

    // Get the first session for the report (or create empty context)
    let (session_id, session) = sessions.iter().next()
        .map(|(k, v)| (k.clone(), Some(v.clone())))
        .unwrap_or_else(|| ("no_session".to_string(), None));

    let now = chrono::Utc::now();

    // Build metadata
    let metadata = EklipseReportMetadata {
        session_id: session_id.clone(),
        firewall_host: session.as_ref()
            .map(|s| s.get_info().device_name.clone())
            .unwrap_or_else(|| "Unknown".to_string()),
        firewall_model: None,
        panos_version: None,
        session_start: session.as_ref()
            .map(|s| s.get_info().started_at)
            .unwrap_or(now),
        session_duration_seconds: session.as_ref()
            .map(|s| (now - s.get_info().started_at).num_seconds() as u64)
            .unwrap_or(0),
        generated_at: now,
    };

    // Build report context
    // In production, this would pull from telemetry stores
    let context = EklipseReportContext {
        metadata,
        system_info: None,
        metrics_history: Vec::new(),
        alerts: Vec::new(),
        log_entries: Vec::new(),
        predictions: Vec::new(),
        console_outputs: Vec::new(),
        config: options,
    };

    // Generate the report
    let content = match export_format {
        EklipseExportFormat::Html => generate_eklipse_html(&context),
        EklipseExportFormat::Log => generate_eklipse_log(&context),
    };

    let filename = generate_eklipse_filename(export_format, &context.metadata.firewall_host);
    let size_bytes = content.len();

    Ok(EklipseExportResult {
        format: format.to_lowercase(),
        filename,
        content,
        size_bytes,
        generated_at: now,
    })
}
