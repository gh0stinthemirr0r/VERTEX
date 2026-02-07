//! OMNNIS Tauri Commands
//!
//! Tauri command handlers for the OMNNIS monitoring platform.

use crate::eklipse::omnnis::types::*;
use crate::eklipse::omnnis::session::SessionManager;
use std::sync::Arc;
use tauri::State;

/// OMNNIS application state
#[derive(Default)]
pub struct OmnnisState {
    pub session_manager: SessionManager,
}

impl OmnnisState {
    pub fn new() -> Self {
        Self {
            session_manager: SessionManager::new(),
        }
    }
}

/// OMNNIS command error type
#[derive(Debug, thiserror::Error)]
pub enum OmnnisError {
    #[error("Session not found: {0}")]
    SessionNotFound(String),
    #[error("Connection failed: {0}")]
    ConnectionFailed(String),
    #[error("API error: {0}")]
    ApiError(String),
    #[error("SSH error: {0}")]
    SshError(String),
    #[error("Invalid scenario: {0}")]
    InvalidScenario(String),
    #[error("Warning not found: {0}")]
    WarningNotFound(String),
    #[error("Internal error: {0}")]
    Internal(String),
}

impl serde::Serialize for OmnnisError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

/// Start a new OMNNIS monitoring session
#[tauri::command]
pub async fn omnnis_start_session(
    connection_id: String,
    host: String,
    display_name: String,
    scenario: Option<String>,
    state: State<'_, Arc<OmnnisState>>,
) -> Result<OmnnisSessionInfo, OmnnisError> {
    let target = FirewallTarget {
        connection_id,
        host,
        display_name,
        model: None,
        serial_number: None,
        pan_os_version: None,
    };

    let session = state.session_manager.create_session(target, scenario).await;
    let info = session.read().await.info();

    tracing::info!(
        session_id = %info.id,
        target = %info.firewall_target.display_name,
        "OMNNIS session started"
    );

    Ok(info)
}

/// Stop an OMNNIS monitoring session
#[tauri::command]
pub async fn omnnis_stop_session(
    session_id: String,
    state: State<'_, Arc<OmnnisState>>,
) -> Result<(), OmnnisError> {
    let session = state
        .session_manager
        .remove_session(&session_id)
        .await
        .ok_or_else(|| OmnnisError::SessionNotFound(session_id.clone()))?;

    tracing::info!(session_id = %session_id, "OMNNIS session stopped");
    Ok(())
}

/// Get session status
#[tauri::command]
pub async fn omnnis_get_session(
    session_id: String,
    state: State<'_, Arc<OmnnisState>>,
) -> Result<OmnnisSessionInfo, OmnnisError> {
    let session = state
        .session_manager
        .get_session(&session_id)
        .await
        .ok_or_else(|| OmnnisError::SessionNotFound(session_id))?;

    let guard = session.read().await;
    let info = guard.info();
    drop(guard);
    Ok(info)
}

/// List all active sessions
#[tauri::command]
pub async fn omnnis_list_sessions(
    state: State<'_, Arc<OmnnisState>>,
) -> Result<Vec<OmnnisSessionInfo>, OmnnisError> {
    Ok(state.session_manager.list_sessions().await)
}

/// Switch active scenario
#[tauri::command]
pub async fn omnnis_switch_scenario(
    session_id: String,
    scenario_id: String,
    state: State<'_, Arc<OmnnisState>>,
) -> Result<OmnnisSessionInfo, OmnnisError> {
    let session = state
        .session_manager
        .get_session(&session_id)
        .await
        .ok_or_else(|| OmnnisError::SessionNotFound(session_id))?;

    session.write().await.switch_scenario(scenario_id);
    let guard = session.read().await;
    let info = guard.info();
    drop(guard);
    Ok(info)
}

/// Get available scenarios
#[tauri::command]
pub async fn omnnis_list_scenarios() -> Result<Vec<OmnnisScenario>, OmnnisError> {
    Ok(get_builtin_scenarios())
}

/// Acknowledge a warning
#[tauri::command]
pub async fn omnnis_acknowledge_warning(
    session_id: String,
    warning_id: String,
    acknowledged_by: String,
    state: State<'_, Arc<OmnnisState>>,
) -> Result<bool, OmnnisError> {
    let session = state
        .session_manager
        .get_session(&session_id)
        .await
        .ok_or_else(|| OmnnisError::SessionNotFound(session_id))?;

    let result = session.write().await.acknowledge_warning(&warning_id, &acknowledged_by);
    Ok(result)
}

/// Resolve a warning
#[tauri::command]
pub async fn omnnis_resolve_warning(
    session_id: String,
    warning_id: String,
    state: State<'_, Arc<OmnnisState>>,
) -> Result<bool, OmnnisError> {
    let session = state
        .session_manager
        .get_session(&session_id)
        .await
        .ok_or_else(|| OmnnisError::SessionNotFound(session_id))?;

    let result = session.write().await.resolve_warning(&warning_id);
    Ok(result)
}

/// Get active warnings for a session
#[tauri::command]
pub async fn omnnis_get_warnings(
    session_id: String,
    state: State<'_, Arc<OmnnisState>>,
) -> Result<Vec<EarlyWarning>, OmnnisError> {
    let session = state
        .session_manager
        .get_session(&session_id)
        .await
        .ok_or_else(|| OmnnisError::SessionNotFound(session_id))?;

    let guard = session.read().await;
    let warnings = guard.warnings.clone();
    drop(guard);
    Ok(warnings)
}

/// Get quick commands for terminal
#[tauri::command]
pub async fn omnnis_get_quick_commands() -> Result<Vec<QuickCommand>, OmnnisError> {
    Ok(get_quick_commands())
}

/// Execute an SSH command via the focused GHOST SSH session
#[tauri::command]
pub async fn omnnis_exec_command(
    session_id: String,
    command: String,
    state: State<'_, Arc<OmnnisState>>,
) -> Result<ConsoleEntry, OmnnisError> {
    // Verify OMNIS session exists
    let _session = state
        .session_manager
        .get_session(&session_id)
        .await
        .ok_or_else(|| OmnnisError::SessionNotFound(session_id.clone()))?;

    // Get the focused GHOST SSH session info
    let focused_info = crate::ghost::ssh::get_focused_session_info()
        .ok_or_else(|| OmnnisError::SshError(
            "No focused GHOST SSH session. Open a terminal in GHOST and focus it for OMNIS to use.".to_string()
        ))?;

    // Get the GHOST state and execute through the focused session
    let ghost_state = crate::ghost::get_ghost_state().read().await;

    let focused_session = ghost_state
        .ssh_manager
        .get_session(&focused_info.session_id)
        .await
        .ok_or_else(|| OmnnisError::SshError(
            "Focused session no longer exists. Please focus another session.".to_string()
        ))?;

    // Mark OMNIS as active on the focused session
    crate::ghost::ssh::set_omnis_active(true);

    // Execute command through the focused session
    let start = std::time::Instant::now();
    let result = focused_session
        .execute_command(&command)
        .await
        .map_err(|e| {
            crate::ghost::ssh::set_omnis_active(false);
            OmnnisError::SshError(format!("Command execution failed: {}", e))
        })?;

    let duration_ms = start.elapsed().as_millis() as u64;

    // Mark OMNIS as inactive
    crate::ghost::ssh::set_omnis_active(false);

    let entry = ConsoleEntry {
        timestamp: chrono::Utc::now(),
        command: command.clone(),
        alias: command.split_whitespace().take(2).collect::<Vec<_>>().join("_"),
        raw_output: result,
        duration_ms,
        parsed_metrics: vec![],
        deltas: vec![],
        severity: EntrySeverity::Normal,
    };

    Ok(entry)
}

// ═══════════════════════════════════════════════════════════════════════════
// Built-in Scenarios
// ═══════════════════════════════════════════════════════════════════════════

fn get_builtin_scenarios() -> Vec<OmnnisScenario> {
    vec![
        OmnnisScenario {
            id: "general_health".to_string(),
            name: "General Health".to_string(),
            icon: "Activity".to_string(),
            description: "Overall firewall health monitoring with balanced coverage of all subsystems".to_string(),
            active_buckets: vec![0, 1, 2],
            dashboard_metrics: vec![
                DashboardMetricConfig {
                    name: "mp_cpu".to_string(),
                    label: "MP CPU".to_string(),
                    icon: "Cpu".to_string(),
                    source: DataSource::Api,
                    format: MetricFormat::Percent { decimals: 1 },
                    warning_threshold: Some(70.0),
                    critical_threshold: Some(85.0),
                    trend_enabled: true,
                },
                DashboardMetricConfig {
                    name: "session_count".to_string(),
                    label: "Sessions".to_string(),
                    icon: "Network".to_string(),
                    source: DataSource::Api,
                    format: MetricFormat::Number { decimals: 0 },
                    warning_threshold: None,
                    critical_threshold: None,
                    trend_enabled: true,
                },
                DashboardMetricConfig {
                    name: "memory_pct".to_string(),
                    label: "Memory".to_string(),
                    icon: "MemoryStick".to_string(),
                    source: DataSource::Api,
                    format: MetricFormat::Percent { decimals: 1 },
                    warning_threshold: Some(75.0),
                    critical_threshold: Some(90.0),
                    trend_enabled: true,
                },
            ],
            charts: vec![
                ChartConfig {
                    id: "cpu_chart".to_string(),
                    title: "CPU Utilization".to_string(),
                    chart_type: ChartType::Area,
                    series: vec![
                        ChartSeries {
                            id: "mp_cpu".to_string(),
                            metric_name: "mp_cpu".to_string(),
                            label: "Management Plane".to_string(),
                            color: "#00E5FF".to_string(),
                            fill: true,
                            show_points: false,
                        },
                    ],
                    time_range: TimeRange {
                        start: None,
                        end: None,
                        duration: Some(3600),
                    },
                    auto_scale: true,
                    show_predictions: true,
                    refresh_interval_ms: 5000,
                },
            ],
            default_layout: "grid-2x2".to_string(),
            counter_filters: vec!["drop".to_string(), "error".to_string()],
            quick_commands: vec![
                "show system info".to_string(),
                "show session info".to_string(),
                "show counter global filter delta yes".to_string(),
            ],
        },
        OmnnisScenario {
            id: "pbp_crisis".to_string(),
            name: "PBP Crisis Mode".to_string(),
            icon: "ShieldAlert".to_string(),
            description: "Packet Buffer Protection focus — for diagnosing buffer exhaustion and session drops".to_string(),
            active_buckets: vec![1],
            dashboard_metrics: vec![
                DashboardMetricConfig {
                    name: "pbp_active".to_string(),
                    label: "PBP Active".to_string(),
                    icon: "Shield".to_string(),
                    source: DataSource::Ssh,
                    format: MetricFormat::Boolean,
                    warning_threshold: None,
                    critical_threshold: None,
                    trend_enabled: false,
                },
                DashboardMetricConfig {
                    name: "blocked_ips".to_string(),
                    label: "Blocked IPs".to_string(),
                    icon: "Ban".to_string(),
                    source: DataSource::Ssh,
                    format: MetricFormat::Number { decimals: 0 },
                    warning_threshold: Some(1.0),
                    critical_threshold: Some(10.0),
                    trend_enabled: true,
                },
                DashboardMetricConfig {
                    name: "packet_buffer_pct".to_string(),
                    label: "Buffer Usage".to_string(),
                    icon: "Layers".to_string(),
                    source: DataSource::Api,
                    format: MetricFormat::Percent { decimals: 1 },
                    warning_threshold: Some(60.0),
                    critical_threshold: Some(80.0),
                    trend_enabled: true,
                },
            ],
            charts: vec![],
            default_layout: "grid-1x3".to_string(),
            counter_filters: vec!["pktbuf".to_string(), "pbp".to_string(), "buffer".to_string()],
            quick_commands: vec![
                "show session packet-buffer-protection".to_string(),
                "show counter global filter delta yes | match \"pktbuf|pbp|buffer\"".to_string(),
                "show running resource-monitor ingress-backlogs".to_string(),
            ],
        },
        OmnnisScenario {
            id: "performance_triage".to_string(),
            name: "Performance Triage".to_string(),
            icon: "Zap".to_string(),
            description: "CPU, memory, and throughput deep-dive for performance issues".to_string(),
            active_buckets: vec![1, 2],
            dashboard_metrics: vec![
                DashboardMetricConfig {
                    name: "dp_cpu_avg".to_string(),
                    label: "DP CPU Avg".to_string(),
                    icon: "Cpu".to_string(),
                    source: DataSource::Ssh,
                    format: MetricFormat::Percent { decimals: 1 },
                    warning_threshold: Some(60.0),
                    critical_threshold: Some(80.0),
                    trend_enabled: true,
                },
                DashboardMetricConfig {
                    name: "throughput_mbps".to_string(),
                    label: "Throughput".to_string(),
                    icon: "Activity".to_string(),
                    source: DataSource::Ssh,
                    format: MetricFormat::Rate { unit: "Mbps".to_string() },
                    warning_threshold: None,
                    critical_threshold: None,
                    trend_enabled: true,
                },
            ],
            charts: vec![],
            default_layout: "grid-2x2".to_string(),
            counter_filters: vec!["resource".to_string(), "queue".to_string()],
            quick_commands: vec![
                "show running resource-monitor second last 10".to_string(),
                "show system resources".to_string(),
            ],
        },
        OmnnisScenario {
            id: "ha_failover".to_string(),
            name: "HA Failover Analysis".to_string(),
            icon: "RefreshCw".to_string(),
            description: "High Availability state monitoring and failover diagnostics".to_string(),
            active_buckets: vec![0, 1],
            dashboard_metrics: vec![
                DashboardMetricConfig {
                    name: "ha_local_state".to_string(),
                    label: "Local State".to_string(),
                    icon: "Server".to_string(),
                    source: DataSource::Api,
                    format: MetricFormat::String,
                    warning_threshold: None,
                    critical_threshold: None,
                    trend_enabled: false,
                },
                DashboardMetricConfig {
                    name: "ha_peer_state".to_string(),
                    label: "Peer State".to_string(),
                    icon: "Server".to_string(),
                    source: DataSource::Api,
                    format: MetricFormat::String,
                    warning_threshold: None,
                    critical_threshold: None,
                    trend_enabled: false,
                },
                DashboardMetricConfig {
                    name: "config_synced".to_string(),
                    label: "Config Sync".to_string(),
                    icon: "CheckCircle".to_string(),
                    source: DataSource::Api,
                    format: MetricFormat::Boolean,
                    warning_threshold: None,
                    critical_threshold: None,
                    trend_enabled: false,
                },
            ],
            charts: vec![],
            default_layout: "grid-1x3".to_string(),
            counter_filters: vec!["ha".to_string(), "sync".to_string()],
            quick_commands: vec![
                "show high-availability state".to_string(),
                "show high-availability all".to_string(),
            ],
        },
        OmnnisScenario {
            id: "session_analysis".to_string(),
            name: "Session Analysis".to_string(),
            icon: "Network".to_string(),
            description: "Session table utilization, setup rates, and flow analysis".to_string(),
            active_buckets: vec![1, 2],
            dashboard_metrics: vec![
                DashboardMetricConfig {
                    name: "active_sessions".to_string(),
                    label: "Active Sessions".to_string(),
                    icon: "Network".to_string(),
                    source: DataSource::Api,
                    format: MetricFormat::Number { decimals: 0 },
                    warning_threshold: None,
                    critical_threshold: None,
                    trend_enabled: true,
                },
                DashboardMetricConfig {
                    name: "session_setup_rate".to_string(),
                    label: "Setup Rate".to_string(),
                    icon: "TrendingUp".to_string(),
                    source: DataSource::Api,
                    format: MetricFormat::Rate { unit: "/s".to_string() },
                    warning_threshold: None,
                    critical_threshold: None,
                    trend_enabled: true,
                },
                DashboardMetricConfig {
                    name: "session_utilization_pct".to_string(),
                    label: "Utilization".to_string(),
                    icon: "Gauge".to_string(),
                    source: DataSource::Api,
                    format: MetricFormat::Percent { decimals: 1 },
                    warning_threshold: Some(70.0),
                    critical_threshold: Some(90.0),
                    trend_enabled: true,
                },
            ],
            charts: vec![],
            default_layout: "grid-2x2".to_string(),
            counter_filters: vec!["session".to_string(), "flow".to_string()],
            quick_commands: vec![
                "show session info".to_string(),
                "show session meter".to_string(),
            ],
        },
    ]
}

/// Get OMNNIS command handlers
pub fn get_omnnis_handlers() -> Vec<&'static str> {
    vec![
        "omnnis_start_session",
        "omnnis_stop_session",
        "omnnis_get_session",
        "omnnis_list_sessions",
        "omnnis_switch_scenario",
        "omnnis_list_scenarios",
        "omnnis_acknowledge_warning",
        "omnnis_resolve_warning",
        "omnnis_get_warnings",
        "omnnis_get_quick_commands",
        "omnnis_exec_command",
        "omnnis_export_report",
    ]
}

// ═══════════════════════════════════════════════════════════════════════════
// Export Commands
// ═══════════════════════════════════════════════════════════════════════════

use crate::reporting::omnnis_export::{
    OmnnisExportFormat, OmnnisExportOptions, OmnnisExportResult,
    OmnnisReportContext, OmnnisReportMetadata,
    generate_omnnis_html, generate_omnnis_log, generate_omnnis_filename,
};

/// Export OMNNIS report in HTML or LOG format
#[tauri::command]
pub async fn omnnis_export_report(
    format: String,
    session_id: String,
    options: OmnnisExportOptions,
    state: State<'_, Arc<OmnnisState>>,
) -> Result<OmnnisExportResult, OmnnisError> {
    // Determine format
    let export_format = match format.to_lowercase().as_str() {
        "html" => OmnnisExportFormat::Html,
        "log" => OmnnisExportFormat::Log,
        _ => return Err(OmnnisError::Internal(format!("Unsupported export format: {}", format))),
    };

    // Get session
    let session = state
        .session_manager
        .get_session(&session_id)
        .await
        .ok_or_else(|| OmnnisError::SessionNotFound(session_id.clone()))?;

    let guard = session.read().await;
    let info = guard.info();
    let now = chrono::Utc::now();

    // Build metadata
    let metadata = OmnnisReportMetadata {
        session_id: info.id.clone(),
        firewall_host: info.firewall_target.host.clone(),
        firewall_display_name: info.firewall_target.display_name.clone(),
        firewall_model: info.firewall_target.model.clone(),
        panos_version: info.firewall_target.pan_os_version.clone(),
        active_scenario: info.active_scenario.clone(),
        session_start: info.started_at,
        session_duration_seconds: (now - info.started_at).num_seconds() as u64,
        generated_at: now,
    };

    // Build report context
    // Note: In production this would pull from the actual session stores
    let context = OmnnisReportContext {
        metadata,
        metrics: Vec::new(),
        warnings: Vec::new(),
        console_entries: Vec::new(),
        baselines: Vec::new(),
        trends: Vec::new(),
        config: options,
    };

    drop(guard);

    // Generate the report
    let content = match export_format {
        OmnnisExportFormat::Html => generate_omnnis_html(&context),
        OmnnisExportFormat::Log => generate_omnnis_log(&context),
    };

    let filename = generate_omnnis_filename(export_format, &context.metadata.firewall_display_name);
    let size_bytes = content.len();

    Ok(OmnnisExportResult {
        format: format.to_lowercase(),
        filename,
        content,
        size_bytes,
        generated_at: now,
    })
}
