//! EKLIPSE Session Logger
//!
//! Comprehensive session logging for Eklipse monitoring sessions.
//! Generates both structured .log files and beautiful HTML reports.

use chrono::{DateTime, Local, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::info;

use super::firesight_types::FiresightAlert;
use super::omnnis::{ConsoleEntry, EarlyWarning};

/// Session log entry types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum SessionLogEntry {
    /// Session started
    SessionStart {
        timestamp: DateTime<Utc>,
        device_id: String,
        hostname: String,
        ip_address: String,
        scenario: String,
        panos_version: Option<String>,
        model: Option<String>,
    },
    /// Session ended
    SessionEnd {
        timestamp: DateTime<Utc>,
        device_id: String,
        duration_seconds: u64,
        total_alerts: u32,
        total_warnings: u32,
        total_commands: u32,
    },
    /// Metric collected
    MetricPoint {
        timestamp: DateTime<Utc>,
        category: String,
        metric_name: String,
        value: f64,
        unit: String,
        source: String,
    },
    /// Alert triggered
    Alert {
        timestamp: DateTime<Utc>,
        severity: String,
        title: String,
        message: String,
        metric: Option<String>,
        value: Option<f64>,
        threshold: Option<f64>,
    },
    /// Early warning
    Warning {
        timestamp: DateTime<Utc>,
        tier: String,
        title: String,
        message: String,
        metric: Option<String>,
        trend: Option<String>,
    },
    /// Command executed
    Command {
        timestamp: DateTime<Utc>,
        command: String,
        source: String,
        duration_ms: u64,
        success: bool,
        output_lines: u32,
    },
    /// Log entry from firewall
    FirewallLog {
        timestamp: DateTime<Utc>,
        source: String,
        severity: String,
        message: String,
        module: Option<String>,
    },
    /// Console output
    Console {
        timestamp: DateTime<Utc>,
        entry_type: String,
        content: String,
    },
    /// Scenario changed
    ScenarioChange {
        timestamp: DateTime<Utc>,
        from_scenario: String,
        to_scenario: String,
    },
    /// Connection status change
    ConnectionStatus {
        timestamp: DateTime<Utc>,
        channel: String,
        status: String,
        message: Option<String>,
    },
    /// Custom event
    Event {
        timestamp: DateTime<Utc>,
        category: String,
        name: String,
        details: HashMap<String, String>,
    },
}

/// Session logger configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionLoggerConfig {
    /// Enable session logging
    pub enabled: bool,
    /// Base directory for session logs
    pub log_directory: PathBuf,
    /// Generate HTML reports
    pub generate_html: bool,
    /// Generate structured log files
    pub generate_log: bool,
    /// Include metric points in logs (can be verbose)
    pub log_metrics: bool,
    /// Include command outputs
    pub log_commands: bool,
    /// Include firewall logs
    pub log_firewall_logs: bool,
    /// Include console entries
    pub log_console: bool,
    /// Log file rotation size in MB (0 = no rotation)
    pub max_log_size_mb: u32,
}

impl Default for SessionLoggerConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            log_directory: Self::default_log_directory(),
            generate_html: true,
            generate_log: true,
            log_metrics: true,
            log_commands: true,
            log_firewall_logs: true,
            log_console: true,
            max_log_size_mb: 50,
        }
    }
}

impl SessionLoggerConfig {
    /// Get the default log directory
    pub fn default_log_directory() -> PathBuf {
        if let Some(docs_dir) = dirs::document_dir() {
            docs_dir.join("VERTEX").join("Eklipse").join("Session Logs")
        } else if let Some(home_dir) = dirs::home_dir() {
            home_dir.join("VERTEX").join("Eklipse").join("Session Logs")
        } else {
            PathBuf::from("VERTEX/Eklipse/Session Logs")
        }
    }
}

/// Session statistics for reporting
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SessionStats {
    pub total_entries: u64,
    pub metric_points: u64,
    pub alerts_by_severity: HashMap<String, u32>,
    pub warnings_by_tier: HashMap<String, u32>,
    pub commands_executed: u32,
    pub commands_failed: u32,
    pub firewall_logs: u64,
    pub console_entries: u64,
    pub scenario_changes: u32,
    pub connection_events: u32,
}

/// Active session log state
struct ActiveSession {
    session_id: String,
    device_id: String,
    hostname: String,
    ip_address: String,
    scenario: String,
    panos_version: Option<String>,
    model: Option<String>,
    started_at: DateTime<Utc>,
    log_file: Option<BufWriter<File>>,
    log_path: PathBuf,
    html_path: PathBuf,
    entries: Vec<SessionLogEntry>,
    stats: SessionStats,
}

/// Session logger manager
pub struct SessionLogger {
    config: RwLock<SessionLoggerConfig>,
    sessions: RwLock<HashMap<String, ActiveSession>>,
}

impl SessionLogger {
    /// Create a new session logger
    pub fn new(config: SessionLoggerConfig) -> Self {
        Self {
            config: RwLock::new(config),
            sessions: RwLock::new(HashMap::new()),
        }
    }

    /// Create with default configuration
    pub fn with_defaults() -> Self {
        Self::new(SessionLoggerConfig::default())
    }

    /// Update configuration
    pub async fn set_config(&self, config: SessionLoggerConfig) {
        let mut cfg = self.config.write().await;
        *cfg = config;
    }

    /// Get current configuration
    pub async fn get_config(&self) -> SessionLoggerConfig {
        self.config.read().await.clone()
    }

    /// Ensure log directory exists
    async fn ensure_directory(&self) -> std::io::Result<()> {
        let config = self.config.read().await;
        fs::create_dir_all(&config.log_directory)
    }

    /// Start a new session log
    pub async fn start_session(
        &self,
        device_id: &str,
        hostname: &str,
        ip_address: &str,
        scenario: &str,
        panos_version: Option<String>,
        model: Option<String>,
    ) -> Result<String, String> {
        let config = self.config.read().await;
        if !config.enabled {
            return Err("Session logging is disabled".to_string());
        }

        self.ensure_directory().await.map_err(|e| e.to_string())?;

        let timestamp = Local::now();
        let date_str = timestamp.format("%Y-%m-%d").to_string();
        let time_str = timestamp.format("%H-%M-%S").to_string();

        // Create descriptive session ID: HOSTNAME_DATE_TIME
        // Sanitize hostname for filesystem (replace invalid chars)
        let safe_hostname: String = hostname
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
            .collect();

        let session_id = format!("{}_{}_{}", safe_hostname, date_str, time_str);

        // Create session subdirectory
        let session_dir = config.log_directory.join(&session_id);
        fs::create_dir_all(&session_dir).map_err(|e| e.to_string())?;

        // Create log file path with descriptive name: HOSTNAME_DATE_TIME.log
        let log_filename = format!("{}_{}_{}.log", safe_hostname, date_str, time_str);
        let log_path = session_dir.join(&log_filename);

        // Create HTML file path with descriptive name: HOSTNAME_DATE_TIME.html
        let html_filename = format!("{}_{}_{}.html", safe_hostname, date_str, time_str);
        let html_path = session_dir.join(&html_filename);

        // Open log file
        let log_file = if config.generate_log {
            let file = OpenOptions::new()
                .create(true)
                .write(true)
                .truncate(true)
                .open(&log_path)
                .map_err(|e| e.to_string())?;
            Some(BufWriter::new(file))
        } else {
            None
        };

        let start_entry = SessionLogEntry::SessionStart {
            timestamp: Utc::now(),
            device_id: device_id.to_string(),
            hostname: hostname.to_string(),
            ip_address: ip_address.to_string(),
            scenario: scenario.to_string(),
            panos_version: panos_version.clone(),
            model: model.clone(),
        };

        let mut session = ActiveSession {
            session_id: session_id.clone(),
            device_id: device_id.to_string(),
            hostname: hostname.to_string(),
            ip_address: ip_address.to_string(),
            scenario: scenario.to_string(),
            panos_version,
            model,
            started_at: Utc::now(),
            log_file,
            log_path,
            html_path,
            entries: vec![start_entry.clone()],
            stats: SessionStats::default(),
        };

        // Write initial log entry
        if let Some(ref mut file) = session.log_file {
            let _ = Self::write_log_entry(file, &start_entry);
        }

        let mut sessions = self.sessions.write().await;
        sessions.insert(device_id.to_string(), session);

        info!("Started session log: {}", session_id);
        Ok(session_id)
    }

    /// Write a log entry to file
    fn write_log_entry(file: &mut BufWriter<File>, entry: &SessionLogEntry) -> std::io::Result<()> {
        let timestamp = match entry {
            SessionLogEntry::SessionStart { timestamp, .. } => timestamp,
            SessionLogEntry::SessionEnd { timestamp, .. } => timestamp,
            SessionLogEntry::MetricPoint { timestamp, .. } => timestamp,
            SessionLogEntry::Alert { timestamp, .. } => timestamp,
            SessionLogEntry::Warning { timestamp, .. } => timestamp,
            SessionLogEntry::Command { timestamp, .. } => timestamp,
            SessionLogEntry::FirewallLog { timestamp, .. } => timestamp,
            SessionLogEntry::Console { timestamp, .. } => timestamp,
            SessionLogEntry::ScenarioChange { timestamp, .. } => timestamp,
            SessionLogEntry::ConnectionStatus { timestamp, .. } => timestamp,
            SessionLogEntry::Event { timestamp, .. } => timestamp,
        };

        let local_time: DateTime<Local> = DateTime::from(*timestamp);
        let time_str = local_time.format("%Y-%m-%d %H:%M:%S%.3f");

        let line = match entry {
            SessionLogEntry::SessionStart { device_id, hostname, ip_address, scenario, panos_version, model, .. } => {
                format!(
                    "[{}] SESSION START | Device: {} | Host: {} | IP: {} | Scenario: {} | PAN-OS: {} | Model: {}",
                    time_str, device_id, hostname, ip_address, scenario,
                    panos_version.as_deref().unwrap_or("Unknown"),
                    model.as_deref().unwrap_or("Unknown")
                )
            }
            SessionLogEntry::SessionEnd { device_id, duration_seconds, total_alerts, total_warnings, total_commands, .. } => {
                format!(
                    "[{}] SESSION END | Device: {} | Duration: {}s | Alerts: {} | Warnings: {} | Commands: {}",
                    time_str, device_id, duration_seconds, total_alerts, total_warnings, total_commands
                )
            }
            SessionLogEntry::MetricPoint { category, metric_name, value, unit, source, .. } => {
                format!(
                    "[{}] METRIC | {}/{} = {} {} ({})",
                    time_str, category, metric_name, value, unit, source
                )
            }
            SessionLogEntry::Alert { severity, title, message, metric, value, threshold, .. } => {
                let metric_info = match (metric, value, threshold) {
                    (Some(m), Some(v), Some(t)) => format!(" | Metric: {} = {} (threshold: {})", m, v, t),
                    (Some(m), Some(v), None) => format!(" | Metric: {} = {}", m, v),
                    _ => String::new(),
                };
                format!("[{}] ALERT [{}] {} - {}{}", time_str, severity.to_uppercase(), title, message, metric_info)
            }
            SessionLogEntry::Warning { tier, title, message, metric, trend, .. } => {
                let extra = match (metric, trend) {
                    (Some(m), Some(t)) => format!(" | Metric: {} | Trend: {}", m, t),
                    (Some(m), None) => format!(" | Metric: {}", m),
                    (None, Some(t)) => format!(" | Trend: {}", t),
                    _ => String::new(),
                };
                format!("[{}] WARNING [{}] {} - {}{}", time_str, tier.to_uppercase(), title, message, extra)
            }
            SessionLogEntry::Command { command, source, duration_ms, success, output_lines, .. } => {
                let status = if *success { "OK" } else { "FAIL" };
                format!(
                    "[{}] COMMAND [{}] ({}) {}ms | {} lines | {}",
                    time_str, status, source, duration_ms, output_lines, command
                )
            }
            SessionLogEntry::FirewallLog { source, severity, message, module, .. } => {
                let mod_str = module.as_deref().map(|m| format!("[{}] ", m)).unwrap_or_default();
                format!("[{}] FWLOG [{}] ({}) {}{}", time_str, severity.to_uppercase(), source, mod_str, message)
            }
            SessionLogEntry::Console { entry_type, content, .. } => {
                format!("[{}] CONSOLE [{}] {}", time_str, entry_type.to_uppercase(), content)
            }
            SessionLogEntry::ScenarioChange { from_scenario, to_scenario, .. } => {
                format!("[{}] SCENARIO CHANGE | {} -> {}", time_str, from_scenario, to_scenario)
            }
            SessionLogEntry::ConnectionStatus { channel, status, message, .. } => {
                let msg = message.as_deref().map(|m| format!(": {}", m)).unwrap_or_default();
                format!("[{}] CONNECTION | {} = {}{}", time_str, channel.to_uppercase(), status.to_uppercase(), msg)
            }
            SessionLogEntry::Event { category, name, details, .. } => {
                let details_str: Vec<String> = details.iter().map(|(k, v)| format!("{}={}", k, v)).collect();
                format!("[{}] EVENT [{}] {} | {}", time_str, category.to_uppercase(), name, details_str.join(" | "))
            }
        };

        writeln!(file, "{}", line)?;
        file.flush()
    }

    /// Log an entry
    pub async fn log(&self, device_id: &str, entry: SessionLogEntry) {
        let config = self.config.read().await;
        if !config.enabled {
            return;
        }

        // Check if we should log this type
        let should_log = match &entry {
            SessionLogEntry::MetricPoint { .. } => config.log_metrics,
            SessionLogEntry::Command { .. } => config.log_commands,
            SessionLogEntry::FirewallLog { .. } => config.log_firewall_logs,
            SessionLogEntry::Console { .. } => config.log_console,
            _ => true,
        };

        if !should_log {
            return;
        }

        drop(config);

        let mut sessions = self.sessions.write().await;
        if let Some(session) = sessions.get_mut(device_id) {
            // Update stats
            session.stats.total_entries += 1;
            match &entry {
                SessionLogEntry::MetricPoint { .. } => session.stats.metric_points += 1,
                SessionLogEntry::Alert { severity, .. } => {
                    *session.stats.alerts_by_severity.entry(severity.clone()).or_insert(0) += 1;
                }
                SessionLogEntry::Warning { tier, .. } => {
                    *session.stats.warnings_by_tier.entry(tier.clone()).or_insert(0) += 1;
                }
                SessionLogEntry::Command { success, .. } => {
                    session.stats.commands_executed += 1;
                    if !success {
                        session.stats.commands_failed += 1;
                    }
                }
                SessionLogEntry::FirewallLog { .. } => session.stats.firewall_logs += 1,
                SessionLogEntry::Console { .. } => session.stats.console_entries += 1,
                SessionLogEntry::ScenarioChange { .. } => session.stats.scenario_changes += 1,
                SessionLogEntry::ConnectionStatus { .. } => session.stats.connection_events += 1,
                _ => {}
            }

            // Write to log file
            if let Some(ref mut file) = session.log_file {
                let _ = Self::write_log_entry(file, &entry);
            }

            // Store entry for HTML generation
            session.entries.push(entry);
        }
    }

    /// Log an alert
    pub async fn log_alert(&self, device_id: &str, alert: &FiresightAlert) {
        let entry = SessionLogEntry::Alert {
            timestamp: Utc::now(),
            severity: format!("{:?}", alert.severity),
            title: alert.signal_name.clone(),
            message: alert.message.clone(),
            metric: Some(alert.metric_name.clone()),
            value: Some(alert.metric_value),
            threshold: Some(alert.threshold),
        };
        self.log(device_id, entry).await;
    }

    /// Log an early warning
    pub async fn log_warning(&self, device_id: &str, warning: &EarlyWarning) {
        let entry = SessionLogEntry::Warning {
            timestamp: Utc::now(),
            tier: format!("{:?}", warning.tier),
            title: warning.title.clone(),
            message: warning.description.clone(),
            metric: Some(warning.trigger_metric.name.clone()),
            trend: warning.time_to_impact.map(|t| format!("{}s to impact", t)),
        };
        self.log(device_id, entry).await;
    }

    /// Log a command execution
    pub async fn log_command(
        &self,
        device_id: &str,
        command: &str,
        source: &str,
        duration_ms: u64,
        success: bool,
        output_lines: u32,
    ) {
        let entry = SessionLogEntry::Command {
            timestamp: Utc::now(),
            command: command.to_string(),
            source: source.to_string(),
            duration_ms,
            success,
            output_lines,
        };
        self.log(device_id, entry).await;
    }

    /// Log a metric point
    pub async fn log_metric(
        &self,
        device_id: &str,
        category: &str,
        metric_name: &str,
        value: f64,
        unit: &str,
        source: &str,
    ) {
        let entry = SessionLogEntry::MetricPoint {
            timestamp: Utc::now(),
            category: category.to_string(),
            metric_name: metric_name.to_string(),
            value,
            unit: unit.to_string(),
            source: source.to_string(),
        };
        self.log(device_id, entry).await;
    }

    /// Log a console entry
    pub async fn log_console(&self, device_id: &str, console_entry: &ConsoleEntry) {
        let entry = SessionLogEntry::Console {
            timestamp: Utc::now(),
            entry_type: format!("{:?}", console_entry.severity),
            content: format!("{}: {}", console_entry.command, console_entry.alias),
        };
        self.log(device_id, entry).await;
    }

    /// Log a connection status change
    pub async fn log_connection(&self, device_id: &str, channel: &str, status: &str, message: Option<&str>) {
        let entry = SessionLogEntry::ConnectionStatus {
            timestamp: Utc::now(),
            channel: channel.to_string(),
            status: status.to_string(),
            message: message.map(|s| s.to_string()),
        };
        self.log(device_id, entry).await;
    }

    /// Log a scenario change
    pub async fn log_scenario_change(&self, device_id: &str, from: &str, to: &str) {
        let entry = SessionLogEntry::ScenarioChange {
            timestamp: Utc::now(),
            from_scenario: from.to_string(),
            to_scenario: to.to_string(),
        };
        self.log(device_id, entry).await;
    }

    /// End a session and generate HTML report
    pub async fn end_session(&self, device_id: &str) -> Result<(PathBuf, PathBuf), String> {
        let config = self.config.read().await;
        let generate_html = config.generate_html;
        drop(config);

        let mut sessions = self.sessions.write().await;
        if let Some(mut session) = sessions.remove(device_id) {
            let duration = (Utc::now() - session.started_at).num_seconds() as u64;

            // Calculate totals
            let total_alerts: u32 = session.stats.alerts_by_severity.values().sum();
            let total_warnings: u32 = session.stats.warnings_by_tier.values().sum();

            // Write end entry
            let end_entry = SessionLogEntry::SessionEnd {
                timestamp: Utc::now(),
                device_id: device_id.to_string(),
                duration_seconds: duration,
                total_alerts,
                total_warnings,
                total_commands: session.stats.commands_executed,
            };

            if let Some(ref mut file) = session.log_file {
                let _ = Self::write_log_entry(file, &end_entry);
            }
            session.entries.push(end_entry);

            // Flush and close log file
            if let Some(mut file) = session.log_file.take() {
                let _ = file.flush();
            }

            // Generate HTML report
            if generate_html {
                let html = Self::generate_html_report(&session);
                fs::write(&session.html_path, html).map_err(|e| e.to_string())?;
            }

            info!("Ended session log: {} (duration: {}s)", session.session_id, duration);
            Ok((session.log_path, session.html_path))
        } else {
            Err(format!("No active session for device: {}", device_id))
        }
    }

    /// Generate beautiful HTML report
    fn generate_html_report(session: &ActiveSession) -> String {
        let duration = (Utc::now() - session.started_at).num_seconds();
        let total_alerts: u32 = session.stats.alerts_by_severity.values().sum();
        let total_warnings: u32 = session.stats.warnings_by_tier.values().sum();

        let started_local: DateTime<Local> = DateTime::from(session.started_at);

        // Collect entries by type for the report
        let alerts: Vec<_> = session.entries.iter()
            .filter(|e| matches!(e, SessionLogEntry::Alert { .. }))
            .collect();
        let warnings: Vec<_> = session.entries.iter()
            .filter(|e| matches!(e, SessionLogEntry::Warning { .. }))
            .collect();
        let commands: Vec<_> = session.entries.iter()
            .filter(|e| matches!(e, SessionLogEntry::Command { .. }))
            .collect();

        format!(r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>EKLIPSE Session Report - {hostname}</title>
    <style>
        :root {{
            --bg-primary: #0a0e17;
            --bg-secondary: #111827;
            --bg-tertiary: #1f2937;
            --border-color: #374151;
            --text-primary: #f9fafb;
            --text-secondary: #9ca3af;
            --text-muted: #6b7280;
            --accent-cyan: #00f5ff;
            --accent-purple: #a855f7;
            --accent-pink: #ec4899;
            --accent-green: #10b981;
            --accent-yellow: #f59e0b;
            --accent-red: #ef4444;
            --accent-orange: #f97316;
            --glow-cyan: 0 0 20px rgba(0, 245, 255, 0.3);
            --glow-purple: 0 0 20px rgba(168, 85, 247, 0.3);
        }}

        * {{
            margin: 0;
            padding: 0;
            box-sizing: border-box;
        }}

        body {{
            font-family: 'Segoe UI', 'SF Pro Display', -apple-system, BlinkMacSystemFont, sans-serif;
            background: var(--bg-primary);
            color: var(--text-primary);
            line-height: 1.6;
            min-height: 100vh;
        }}

        .container {{
            max-width: 1400px;
            margin: 0 auto;
            padding: 2rem;
        }}

        /* Header */
        .header {{
            background: linear-gradient(135deg, var(--bg-secondary) 0%, var(--bg-tertiary) 100%);
            border: 1px solid var(--border-color);
            border-radius: 16px;
            padding: 2rem;
            margin-bottom: 2rem;
            position: relative;
            overflow: hidden;
        }}

        .header::before {{
            content: '';
            position: absolute;
            top: 0;
            left: 0;
            right: 0;
            height: 3px;
            background: linear-gradient(90deg, var(--accent-cyan), var(--accent-purple), var(--accent-pink));
        }}

        .header-top {{
            display: flex;
            align-items: center;
            justify-content: space-between;
            margin-bottom: 1.5rem;
        }}

        .logo {{
            display: flex;
            align-items: center;
            gap: 1rem;
        }}

        .logo-icon {{
            width: 48px;
            height: 48px;
            background: linear-gradient(135deg, var(--accent-cyan), var(--accent-purple));
            border-radius: 12px;
            display: flex;
            align-items: center;
            justify-content: center;
            font-size: 1.5rem;
            font-weight: bold;
            color: var(--bg-primary);
            box-shadow: var(--glow-cyan);
        }}

        .logo-text {{
            font-size: 1.75rem;
            font-weight: 700;
            background: linear-gradient(90deg, var(--accent-cyan), var(--accent-purple));
            -webkit-background-clip: text;
            -webkit-text-fill-color: transparent;
            background-clip: text;
        }}

        .session-badge {{
            background: var(--bg-tertiary);
            border: 1px solid var(--accent-purple);
            border-radius: 8px;
            padding: 0.5rem 1rem;
            font-family: 'Consolas', 'Monaco', monospace;
            font-size: 0.875rem;
            color: var(--accent-purple);
        }}

        .device-info {{
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
            gap: 1rem;
        }}

        .info-item {{
            background: var(--bg-primary);
            border: 1px solid var(--border-color);
            border-radius: 8px;
            padding: 1rem;
        }}

        .info-label {{
            font-size: 0.75rem;
            text-transform: uppercase;
            letter-spacing: 0.05em;
            color: var(--text-muted);
            margin-bottom: 0.25rem;
        }}

        .info-value {{
            font-size: 1rem;
            font-weight: 500;
            color: var(--text-primary);
        }}

        .info-value.highlight {{
            color: var(--accent-cyan);
        }}

        /* Stats Grid */
        .stats-grid {{
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
            gap: 1rem;
            margin-bottom: 2rem;
        }}

        .stat-card {{
            background: var(--bg-secondary);
            border: 1px solid var(--border-color);
            border-radius: 12px;
            padding: 1.5rem;
            text-align: center;
            transition: all 0.3s ease;
        }}

        .stat-card:hover {{
            border-color: var(--accent-cyan);
            box-shadow: var(--glow-cyan);
        }}

        .stat-value {{
            font-size: 2.5rem;
            font-weight: 700;
            margin-bottom: 0.25rem;
        }}

        .stat-value.cyan {{ color: var(--accent-cyan); }}
        .stat-value.purple {{ color: var(--accent-purple); }}
        .stat-value.green {{ color: var(--accent-green); }}
        .stat-value.yellow {{ color: var(--accent-yellow); }}
        .stat-value.red {{ color: var(--accent-red); }}
        .stat-value.orange {{ color: var(--accent-orange); }}

        .stat-label {{
            font-size: 0.875rem;
            color: var(--text-secondary);
            text-transform: uppercase;
            letter-spacing: 0.05em;
        }}

        /* Section */
        .section {{
            background: var(--bg-secondary);
            border: 1px solid var(--border-color);
            border-radius: 12px;
            margin-bottom: 1.5rem;
            overflow: hidden;
        }}

        .section-header {{
            display: flex;
            align-items: center;
            gap: 0.75rem;
            padding: 1rem 1.5rem;
            background: var(--bg-tertiary);
            border-bottom: 1px solid var(--border-color);
        }}

        .section-icon {{
            width: 32px;
            height: 32px;
            border-radius: 8px;
            display: flex;
            align-items: center;
            justify-content: center;
            font-size: 1rem;
        }}

        .section-icon.alerts {{ background: rgba(239, 68, 68, 0.2); color: var(--accent-red); }}
        .section-icon.warnings {{ background: rgba(245, 158, 11, 0.2); color: var(--accent-yellow); }}
        .section-icon.commands {{ background: rgba(168, 85, 247, 0.2); color: var(--accent-purple); }}
        .section-icon.timeline {{ background: rgba(0, 245, 255, 0.2); color: var(--accent-cyan); }}

        .section-title {{
            font-size: 1.125rem;
            font-weight: 600;
        }}

        .section-count {{
            margin-left: auto;
            background: var(--bg-primary);
            border: 1px solid var(--border-color);
            border-radius: 20px;
            padding: 0.25rem 0.75rem;
            font-size: 0.875rem;
            color: var(--text-secondary);
        }}

        .section-content {{
            padding: 1rem;
        }}

        /* Log Entry */
        .log-entry {{
            display: flex;
            gap: 1rem;
            padding: 0.75rem 1rem;
            border-radius: 8px;
            margin-bottom: 0.5rem;
            background: var(--bg-primary);
            border: 1px solid var(--border-color);
            transition: all 0.2s ease;
        }}

        .log-entry:hover {{
            border-color: var(--accent-cyan);
        }}

        .log-time {{
            font-family: 'Consolas', 'Monaco', monospace;
            font-size: 0.75rem;
            color: var(--text-muted);
            white-space: nowrap;
            min-width: 140px;
        }}

        .log-severity {{
            font-size: 0.75rem;
            font-weight: 600;
            text-transform: uppercase;
            padding: 0.125rem 0.5rem;
            border-radius: 4px;
            min-width: 80px;
            text-align: center;
        }}

        .severity-critical {{ background: rgba(239, 68, 68, 0.2); color: var(--accent-red); }}
        .severity-warning {{ background: rgba(245, 158, 11, 0.2); color: var(--accent-yellow); }}
        .severity-info {{ background: rgba(0, 245, 255, 0.2); color: var(--accent-cyan); }}
        .severity-success {{ background: rgba(16, 185, 129, 0.2); color: var(--accent-green); }}
        .severity-tier1 {{ background: rgba(59, 130, 246, 0.2); color: #3b82f6; }}
        .severity-tier2 {{ background: rgba(245, 158, 11, 0.2); color: var(--accent-yellow); }}
        .severity-tier3 {{ background: rgba(239, 68, 68, 0.2); color: var(--accent-red); }}

        .log-content {{
            flex: 1;
        }}

        .log-title {{
            font-weight: 500;
            margin-bottom: 0.25rem;
        }}

        .log-message {{
            font-size: 0.875rem;
            color: var(--text-secondary);
        }}

        .log-meta {{
            font-size: 0.75rem;
            color: var(--text-muted);
            margin-top: 0.25rem;
        }}

        /* Command Entry */
        .command-entry {{
            font-family: 'Consolas', 'Monaco', monospace;
            font-size: 0.875rem;
        }}

        .command-text {{
            color: var(--accent-cyan);
        }}

        .command-status {{
            display: inline-block;
            padding: 0.125rem 0.375rem;
            border-radius: 4px;
            font-size: 0.75rem;
            margin-left: 0.5rem;
        }}

        .command-status.success {{ background: rgba(16, 185, 129, 0.2); color: var(--accent-green); }}
        .command-status.failed {{ background: rgba(239, 68, 68, 0.2); color: var(--accent-red); }}

        /* Empty State */
        .empty-state {{
            text-align: center;
            padding: 2rem;
            color: var(--text-muted);
        }}

        .empty-state-icon {{
            font-size: 2rem;
            margin-bottom: 0.5rem;
        }}

        /* Footer */
        .footer {{
            text-align: center;
            padding: 2rem;
            color: var(--text-muted);
            font-size: 0.875rem;
        }}

        .footer a {{
            color: var(--accent-cyan);
            text-decoration: none;
        }}

        .footer a:hover {{
            text-decoration: underline;
        }}

        /* Print Styles */
        @media print {{
            body {{
                background: white;
                color: black;
            }}
            .section {{
                break-inside: avoid;
            }}
        }}
    </style>
</head>
<body>
    <div class="container">
        <header class="header">
            <div class="header-top">
                <div class="logo">
                    <div class="logo-icon">E</div>
                    <span class="logo-text">EKLIPSE</span>
                </div>
                <div class="session-badge">{session_id}</div>
            </div>
            <div class="device-info">
                <div class="info-item">
                    <div class="info-label">Hostname</div>
                    <div class="info-value highlight">{hostname}</div>
                </div>
                <div class="info-item">
                    <div class="info-label">IP Address</div>
                    <div class="info-value">{ip_address}</div>
                </div>
                <div class="info-item">
                    <div class="info-label">Scenario</div>
                    <div class="info-value">{scenario}</div>
                </div>
                <div class="info-item">
                    <div class="info-label">PAN-OS Version</div>
                    <div class="info-value">{panos_version}</div>
                </div>
                <div class="info-item">
                    <div class="info-label">Model</div>
                    <div class="info-value">{model}</div>
                </div>
                <div class="info-item">
                    <div class="info-label">Session Start</div>
                    <div class="info-value">{start_time}</div>
                </div>
                <div class="info-item">
                    <div class="info-label">Duration</div>
                    <div class="info-value highlight">{duration}</div>
                </div>
            </div>
        </header>

        <div class="stats-grid">
            <div class="stat-card">
                <div class="stat-value cyan">{total_entries}</div>
                <div class="stat-label">Total Entries</div>
            </div>
            <div class="stat-card">
                <div class="stat-value red">{total_alerts}</div>
                <div class="stat-label">Alerts</div>
            </div>
            <div class="stat-card">
                <div class="stat-value yellow">{total_warnings}</div>
                <div class="stat-label">Warnings</div>
            </div>
            <div class="stat-card">
                <div class="stat-value purple">{total_commands}</div>
                <div class="stat-label">Commands</div>
            </div>
            <div class="stat-card">
                <div class="stat-value green">{metric_points}</div>
                <div class="stat-label">Metrics</div>
            </div>
            <div class="stat-card">
                <div class="stat-value orange">{firewall_logs}</div>
                <div class="stat-label">FW Logs</div>
            </div>
        </div>

        {alerts_section}

        {warnings_section}

        {commands_section}

        <footer class="footer">
            <p>Generated by <strong>VERTEX EKLIPSE</strong> &bull; {generated_at}</p>
            <p>Session ID: {session_id}</p>
        </footer>
    </div>
</body>
</html>"#,
            hostname = session.hostname,
            session_id = session.session_id,
            ip_address = session.ip_address,
            scenario = session.scenario,
            panos_version = session.panos_version.as_deref().unwrap_or("Unknown"),
            model = session.model.as_deref().unwrap_or("Unknown"),
            start_time = started_local.format("%Y-%m-%d %H:%M:%S"),
            duration = Self::format_duration(duration),
            total_entries = session.stats.total_entries,
            total_alerts = total_alerts,
            total_warnings = total_warnings,
            total_commands = session.stats.commands_executed,
            metric_points = session.stats.metric_points,
            firewall_logs = session.stats.firewall_logs,
            alerts_section = Self::generate_alerts_section(&alerts),
            warnings_section = Self::generate_warnings_section(&warnings),
            commands_section = Self::generate_commands_section(&commands),
            generated_at = Local::now().format("%Y-%m-%d %H:%M:%S"),
        )
    }

    fn format_duration(seconds: i64) -> String {
        let hours = seconds / 3600;
        let minutes = (seconds % 3600) / 60;
        let secs = seconds % 60;

        if hours > 0 {
            format!("{}h {}m {}s", hours, minutes, secs)
        } else if minutes > 0 {
            format!("{}m {}s", minutes, secs)
        } else {
            format!("{}s", secs)
        }
    }

    fn generate_alerts_section(alerts: &[&SessionLogEntry]) -> String {
        if alerts.is_empty() {
            return r#"
        <div class="section">
            <div class="section-header">
                <div class="section-icon alerts">⚠</div>
                <h2 class="section-title">Alerts</h2>
                <span class="section-count">0</span>
            </div>
            <div class="section-content">
                <div class="empty-state">
                    <div class="empty-state-icon">✓</div>
                    <p>No alerts during this session</p>
                </div>
            </div>
        </div>"#.to_string();
        }

        let mut entries_html = String::new();
        for entry in alerts {
            if let SessionLogEntry::Alert { timestamp, severity, title, message, metric, value, threshold, .. } = entry {
                let local_time: DateTime<Local> = DateTime::from(*timestamp);
                let severity_class = match severity.to_lowercase().as_str() {
                    "critical" | "emergency" => "severity-critical",
                    "warning" | "advisory" => "severity-warning",
                    _ => "severity-info",
                };
                let meta = match (metric, value, threshold) {
                    (Some(m), Some(v), Some(t)) => format!("Metric: {} = {:.2} (threshold: {:.2})", m, v, t),
                    (Some(m), Some(v), None) => format!("Metric: {} = {:.2}", m, v),
                    _ => String::new(),
                };
                entries_html.push_str(&format!(r#"
                <div class="log-entry">
                    <div class="log-time">{}</div>
                    <div class="log-severity {}">{}</div>
                    <div class="log-content">
                        <div class="log-title">{}</div>
                        <div class="log-message">{}</div>
                        {}
                    </div>
                </div>"#,
                    local_time.format("%Y-%m-%d %H:%M:%S"),
                    severity_class,
                    severity.to_uppercase(),
                    title,
                    message,
                    if meta.is_empty() { String::new() } else { format!(r#"<div class="log-meta">{}</div>"#, meta) }
                ));
            }
        }

        format!(r#"
        <div class="section">
            <div class="section-header">
                <div class="section-icon alerts">⚠</div>
                <h2 class="section-title">Alerts</h2>
                <span class="section-count">{}</span>
            </div>
            <div class="section-content">
                {}
            </div>
        </div>"#, alerts.len(), entries_html)
    }

    fn generate_warnings_section(warnings: &[&SessionLogEntry]) -> String {
        if warnings.is_empty() {
            return r#"
        <div class="section">
            <div class="section-header">
                <div class="section-icon warnings">⚡</div>
                <h2 class="section-title">Early Warnings</h2>
                <span class="section-count">0</span>
            </div>
            <div class="section-content">
                <div class="empty-state">
                    <div class="empty-state-icon">✓</div>
                    <p>No early warnings during this session</p>
                </div>
            </div>
        </div>"#.to_string();
        }

        let mut entries_html = String::new();
        for entry in warnings {
            if let SessionLogEntry::Warning { timestamp, tier, title, message, metric, trend, .. } = entry {
                let local_time: DateTime<Local> = DateTime::from(*timestamp);
                let tier_class = match tier.to_lowercase().as_str() {
                    "tier1" | "advisory" => "severity-tier1",
                    "tier2" | "caution" => "severity-tier2",
                    "tier3" | "critical" => "severity-tier3",
                    _ => "severity-info",
                };
                let meta_parts: Vec<String> = [
                    metric.as_ref().map(|m| format!("Metric: {}", m)),
                    trend.as_ref().map(|t| format!("Trend: {}", t)),
                ].into_iter().flatten().collect();
                let meta = meta_parts.join(" | ");

                entries_html.push_str(&format!(r#"
                <div class="log-entry">
                    <div class="log-time">{}</div>
                    <div class="log-severity {}">{}</div>
                    <div class="log-content">
                        <div class="log-title">{}</div>
                        <div class="log-message">{}</div>
                        {}
                    </div>
                </div>"#,
                    local_time.format("%Y-%m-%d %H:%M:%S"),
                    tier_class,
                    tier.to_uppercase(),
                    title,
                    message,
                    if meta.is_empty() { String::new() } else { format!(r#"<div class="log-meta">{}</div>"#, meta) }
                ));
            }
        }

        format!(r#"
        <div class="section">
            <div class="section-header">
                <div class="section-icon warnings">⚡</div>
                <h2 class="section-title">Early Warnings</h2>
                <span class="section-count">{}</span>
            </div>
            <div class="section-content">
                {}
            </div>
        </div>"#, warnings.len(), entries_html)
    }

    fn generate_commands_section(commands: &[&SessionLogEntry]) -> String {
        if commands.is_empty() {
            return r#"
        <div class="section">
            <div class="section-header">
                <div class="section-icon commands">▶</div>
                <h2 class="section-title">Commands Executed</h2>
                <span class="section-count">0</span>
            </div>
            <div class="section-content">
                <div class="empty-state">
                    <div class="empty-state-icon">—</div>
                    <p>No commands executed during this session</p>
                </div>
            </div>
        </div>"#.to_string();
        }

        let mut entries_html = String::new();
        for entry in commands {
            if let SessionLogEntry::Command { timestamp, command, source, duration_ms, success, output_lines, .. } = entry {
                let local_time: DateTime<Local> = DateTime::from(*timestamp);
                let status_class = if *success { "success" } else { "failed" };
                let status_text = if *success { "OK" } else { "FAIL" };

                entries_html.push_str(&format!(r#"
                <div class="log-entry command-entry">
                    <div class="log-time">{}</div>
                    <div class="log-content">
                        <span class="command-text">{}</span>
                        <span class="command-status {}">{}</span>
                        <div class="log-meta">Source: {} | Duration: {}ms | Output: {} lines</div>
                    </div>
                </div>"#,
                    local_time.format("%Y-%m-%d %H:%M:%S"),
                    command,
                    status_class,
                    status_text,
                    source,
                    duration_ms,
                    output_lines
                ));
            }
        }

        format!(r#"
        <div class="section">
            <div class="section-header">
                <div class="section-icon commands">▶</div>
                <h2 class="section-title">Commands Executed</h2>
                <span class="section-count">{}</span>
            </div>
            <div class="section-content">
                {}
            </div>
        </div>"#, commands.len(), entries_html)
    }

    /// Get list of active sessions
    pub async fn get_active_sessions(&self) -> Vec<String> {
        self.sessions.read().await.keys().cloned().collect()
    }

    /// Check if a session is active
    pub async fn is_session_active(&self, device_id: &str) -> bool {
        self.sessions.read().await.contains_key(device_id)
    }

    /// Get session stats
    pub async fn get_session_stats(&self, device_id: &str) -> Option<SessionStats> {
        self.sessions.read().await.get(device_id).map(|s| s.stats.clone())
    }
}

// Global session logger instance
lazy_static::lazy_static! {
    pub static ref EKLIPSE_SESSION_LOGGER: Arc<SessionLogger> = Arc::new(SessionLogger::with_defaults());
}

/// Get the global session logger
pub fn session_logger() -> Arc<SessionLogger> {
    Arc::clone(&EKLIPSE_SESSION_LOGGER)
}
