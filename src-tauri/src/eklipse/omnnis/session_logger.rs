//! OMNNIS Session Logger
//!
//! Comprehensive session logging for OMNNIS predictive monitoring sessions.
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
use lazy_static::lazy_static;

use super::types::{
    ConsoleEntry, EarlyWarning, MetricSnapshot, ChannelStatus,
};

// ═══════════════════════════════════════════════════════════════════════════════
// LOG ENTRY TYPES
// ═══════════════════════════════════════════════════════════════════════════════

/// Session log entry types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum OmnnisLogEntry {
    /// Session started
    SessionStart {
        timestamp: DateTime<Utc>,
        session_id: String,
        firewall_host: String,
        display_name: String,
        scenario: String,
        panos_version: Option<String>,
        model: Option<String>,
    },
    /// Session ended
    SessionEnd {
        timestamp: DateTime<Utc>,
        session_id: String,
        duration_seconds: u64,
        total_warnings: u32,
        total_metrics: u64,
        total_commands: u32,
    },
    /// Metric collected
    MetricPoint {
        timestamp: DateTime<Utc>,
        category: String,
        metric_name: String,
        value: f64,
        unit: String,
        trend: Option<String>,
        warning_level: Option<String>,
    },
    /// Early warning raised
    EarlyWarning {
        timestamp: DateTime<Utc>,
        tier: String,
        title: String,
        description: String,
        category: String,
        trigger_metric: String,
        trigger_value: f64,
        time_to_impact: Option<u64>,
        recommended_actions: Vec<String>,
    },
    /// Warning acknowledged
    WarningAcknowledged {
        timestamp: DateTime<Utc>,
        warning_id: String,
        acknowledged_by: Option<String>,
    },
    /// Warning cleared
    WarningCleared {
        timestamp: DateTime<Utc>,
        warning_id: String,
        reason: String,
    },
    /// SSH command executed
    CommandExecuted {
        timestamp: DateTime<Utc>,
        command: String,
        alias: String,
        duration_ms: u64,
        output_lines: u32,
        metrics_parsed: u32,
        severity: String,
    },
    /// Console output
    ConsoleOutput {
        timestamp: DateTime<Utc>,
        command: String,
        alias: String,
        severity: String,
        metrics_count: u32,
        deltas_count: u32,
    },
    /// Scenario changed
    ScenarioChange {
        timestamp: DateTime<Utc>,
        from_scenario: String,
        to_scenario: String,
    },
    /// Channel status change
    ChannelStatus {
        timestamp: DateTime<Utc>,
        channel: String,
        status: String,
        message: Option<String>,
    },
    /// Loop started
    LoopStarted {
        timestamp: DateTime<Utc>,
        loop_id: String,
        loop_name: String,
        interval_ms: u64,
    },
    /// Loop stopped
    LoopStopped {
        timestamp: DateTime<Utc>,
        loop_id: String,
        iterations: u64,
        reason: String,
    },
    /// Baseline deviation detected
    BaselineDeviation {
        timestamp: DateTime<Utc>,
        metric_name: String,
        current_value: f64,
        baseline_value: f64,
        deviation_percent: f64,
    },
    /// Pattern matched
    PatternMatched {
        timestamp: DateTime<Utc>,
        pattern_name: String,
        pattern_category: String,
        matched_metrics: Vec<String>,
        confidence: f64,
    },
    /// Custom event
    Event {
        timestamp: DateTime<Utc>,
        category: String,
        name: String,
        details: HashMap<String, String>,
    },
}

// ═══════════════════════════════════════════════════════════════════════════════
// CONFIGURATION
// ═══════════════════════════════════════════════════════════════════════════════

/// Session logger configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OmnnisLoggerConfig {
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
    /// Include early warnings
    pub log_warnings: bool,
    /// Include console entries
    pub log_console: bool,
    /// Include baseline deviations
    pub log_baseline: bool,
    /// Include pattern matches
    pub log_patterns: bool,
    /// Log file rotation size in MB (0 = no rotation)
    pub max_log_size_mb: u32,
}

impl Default for OmnnisLoggerConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            log_directory: Self::default_log_directory(),
            generate_html: true,
            generate_log: true,
            log_metrics: true,
            log_commands: true,
            log_warnings: true,
            log_console: true,
            log_baseline: true,
            log_patterns: true,
            max_log_size_mb: 50,
        }
    }
}

impl OmnnisLoggerConfig {
    /// Get the default log directory
    pub fn default_log_directory() -> PathBuf {
        if let Some(docs_dir) = dirs::document_dir() {
            docs_dir.join("VERTEX").join("Omnnis").join("Session Logs")
        } else if let Some(home_dir) = dirs::home_dir() {
            home_dir.join("VERTEX").join("Omnnis").join("Session Logs")
        } else {
            PathBuf::from("VERTEX/Omnnis/Session Logs")
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// SESSION STATISTICS
// ═══════════════════════════════════════════════════════════════════════════════

/// Session statistics for reporting
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OmnnisSessionStats {
    pub total_entries: u64,
    pub metric_points: u64,
    pub warnings_by_tier: HashMap<String, u32>,
    pub warnings_acknowledged: u32,
    pub warnings_cleared: u32,
    pub commands_executed: u32,
    pub console_entries: u64,
    pub scenario_changes: u32,
    pub channel_events: u32,
    pub loops_started: u32,
    pub loops_stopped: u32,
    pub baseline_deviations: u32,
    pub patterns_matched: u32,
}

// ═══════════════════════════════════════════════════════════════════════════════
// ACTIVE SESSION
// ═══════════════════════════════════════════════════════════════════════════════

/// Active session log state
struct ActiveOmnnisSession {
    session_id: String,
    firewall_host: String,
    display_name: String,
    scenario: String,
    panos_version: Option<String>,
    model: Option<String>,
    started_at: DateTime<Utc>,
    log_file: Option<BufWriter<File>>,
    log_path: PathBuf,
    html_path: PathBuf,
    entries: Vec<OmnnisLogEntry>,
    stats: OmnnisSessionStats,
}

// ═══════════════════════════════════════════════════════════════════════════════
// SESSION LOGGER
// ═══════════════════════════════════════════════════════════════════════════════

/// OMNNIS Session logger manager
pub struct OmnnisSessionLogger {
    config: RwLock<OmnnisLoggerConfig>,
    sessions: RwLock<HashMap<String, ActiveOmnnisSession>>,
}

impl OmnnisSessionLogger {
    /// Create a new session logger
    pub fn new(config: OmnnisLoggerConfig) -> Self {
        Self {
            config: RwLock::new(config),
            sessions: RwLock::new(HashMap::new()),
        }
    }

    /// Create with default configuration
    pub fn with_defaults() -> Self {
        Self::new(OmnnisLoggerConfig::default())
    }

    /// Update configuration
    pub async fn set_config(&self, config: OmnnisLoggerConfig) {
        let mut cfg = self.config.write().await;
        *cfg = config;
    }

    /// Get current configuration
    pub async fn get_config(&self) -> OmnnisLoggerConfig {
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
        session_id: &str,
        firewall_host: &str,
        display_name: &str,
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
        let safe_hostname: String = display_name
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
            .collect();

        let log_session_id = format!("{}_{}_{}", safe_hostname, date_str, time_str);

        // Create session subdirectory
        let session_dir = config.log_directory.join(&log_session_id);
        fs::create_dir_all(&session_dir).map_err(|e| e.to_string())?;

        // Create log file path
        let log_filename = format!("{}_{}_{}.log", safe_hostname, date_str, time_str);
        let log_path = session_dir.join(&log_filename);

        // Create HTML file path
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

        let start_entry = OmnnisLogEntry::SessionStart {
            timestamp: Utc::now(),
            session_id: session_id.to_string(),
            firewall_host: firewall_host.to_string(),
            display_name: display_name.to_string(),
            scenario: scenario.to_string(),
            panos_version: panos_version.clone(),
            model: model.clone(),
        };

        let session = ActiveOmnnisSession {
            session_id: session_id.to_string(),
            firewall_host: firewall_host.to_string(),
            display_name: display_name.to_string(),
            scenario: scenario.to_string(),
            panos_version,
            model,
            started_at: Utc::now(),
            log_file,
            log_path,
            html_path,
            entries: vec![start_entry.clone()],
            stats: OmnnisSessionStats::default(),
        };

        // Write start entry
        let mut sessions = self.sessions.write().await;
        sessions.insert(session_id.to_string(), session);
        drop(sessions);

        self.write_log_entry(session_id, &start_entry).await;

        info!("Started OMNNIS session log: {} for {}", log_session_id, display_name);
        Ok(log_session_id)
    }

    /// Log an entry
    pub async fn log(&self, session_id: &str, entry: OmnnisLogEntry) {
        let config = self.config.read().await;

        // Check if this entry type should be logged
        let should_log = match &entry {
            OmnnisLogEntry::MetricPoint { .. } => config.log_metrics,
            OmnnisLogEntry::CommandExecuted { .. } => config.log_commands,
            OmnnisLogEntry::EarlyWarning { .. } |
            OmnnisLogEntry::WarningAcknowledged { .. } |
            OmnnisLogEntry::WarningCleared { .. } => config.log_warnings,
            OmnnisLogEntry::ConsoleOutput { .. } => config.log_console,
            OmnnisLogEntry::BaselineDeviation { .. } => config.log_baseline,
            OmnnisLogEntry::PatternMatched { .. } => config.log_patterns,
            _ => true, // Always log session events
        };

        if !should_log {
            return;
        }
        drop(config);

        // Update stats and store entry
        {
            let mut sessions = self.sessions.write().await;
            if let Some(session) = sessions.get_mut(session_id) {
                session.stats.total_entries += 1;

                match &entry {
                    OmnnisLogEntry::MetricPoint { .. } => {
                        session.stats.metric_points += 1;
                    }
                    OmnnisLogEntry::EarlyWarning { tier, .. } => {
                        *session.stats.warnings_by_tier.entry(tier.clone()).or_insert(0) += 1;
                    }
                    OmnnisLogEntry::WarningAcknowledged { .. } => {
                        session.stats.warnings_acknowledged += 1;
                    }
                    OmnnisLogEntry::WarningCleared { .. } => {
                        session.stats.warnings_cleared += 1;
                    }
                    OmnnisLogEntry::CommandExecuted { .. } => {
                        session.stats.commands_executed += 1;
                    }
                    OmnnisLogEntry::ConsoleOutput { .. } => {
                        session.stats.console_entries += 1;
                    }
                    OmnnisLogEntry::ScenarioChange { .. } => {
                        session.stats.scenario_changes += 1;
                    }
                    OmnnisLogEntry::ChannelStatus { .. } => {
                        session.stats.channel_events += 1;
                    }
                    OmnnisLogEntry::LoopStarted { .. } => {
                        session.stats.loops_started += 1;
                    }
                    OmnnisLogEntry::LoopStopped { .. } => {
                        session.stats.loops_stopped += 1;
                    }
                    OmnnisLogEntry::BaselineDeviation { .. } => {
                        session.stats.baseline_deviations += 1;
                    }
                    OmnnisLogEntry::PatternMatched { .. } => {
                        session.stats.patterns_matched += 1;
                    }
                    _ => {}
                }

                session.entries.push(entry.clone());
            }
        }

        self.write_log_entry(session_id, &entry).await;
    }

    /// Write entry to log file
    async fn write_log_entry(&self, session_id: &str, entry: &OmnnisLogEntry) {
        let mut sessions = self.sessions.write().await;
        if let Some(session) = sessions.get_mut(session_id) {
            if let Some(ref mut file) = session.log_file {
                let time_str = Local::now().format("%H:%M:%S%.3f").to_string();

                let line = match entry {
                    OmnnisLogEntry::SessionStart { session_id, firewall_host, display_name, scenario, panos_version, model, .. } => {
                        format!(
                            "[{}] SESSION START | ID: {} | Host: {} | Name: {} | Scenario: {} | PAN-OS: {} | Model: {}",
                            time_str, session_id, firewall_host, display_name, scenario,
                            panos_version.as_deref().unwrap_or("Unknown"),
                            model.as_deref().unwrap_or("Unknown")
                        )
                    }
                    OmnnisLogEntry::SessionEnd { session_id, duration_seconds, total_warnings, total_metrics, total_commands, .. } => {
                        format!(
                            "[{}] SESSION END | ID: {} | Duration: {}s | Warnings: {} | Metrics: {} | Commands: {}",
                            time_str, session_id, duration_seconds, total_warnings, total_metrics, total_commands
                        )
                    }
                    OmnnisLogEntry::MetricPoint { category, metric_name, value, unit, trend, warning_level, .. } => {
                        let trend_str = trend.as_deref().map(|t| format!(" [{}]", t)).unwrap_or_default();
                        let level_str = warning_level.as_deref().map(|l| format!(" ({})", l)).unwrap_or_default();
                        format!(
                            "[{}] METRIC | {}/{} = {} {}{}{}",
                            time_str, category, metric_name, value, unit, trend_str, level_str
                        )
                    }
                    OmnnisLogEntry::EarlyWarning { tier, title, description, category, trigger_metric, trigger_value, time_to_impact, .. } => {
                        let impact_str = time_to_impact.map(|t| format!(" | TTI: {}s", t)).unwrap_or_default();
                        format!(
                            "[{}] WARNING [{}] {} - {} | Category: {} | Trigger: {} = {}{}",
                            time_str, tier.to_uppercase(), title, description, category, trigger_metric, trigger_value, impact_str
                        )
                    }
                    OmnnisLogEntry::WarningAcknowledged { warning_id, acknowledged_by, .. } => {
                        let by_str = acknowledged_by.as_deref().map(|b| format!(" by {}", b)).unwrap_or_default();
                        format!("[{}] WARNING ACK | ID: {}{}", time_str, warning_id, by_str)
                    }
                    OmnnisLogEntry::WarningCleared { warning_id, reason, .. } => {
                        format!("[{}] WARNING CLEAR | ID: {} | Reason: {}", time_str, warning_id, reason)
                    }
                    OmnnisLogEntry::CommandExecuted { command, alias, duration_ms, output_lines, metrics_parsed, severity, .. } => {
                        format!(
                            "[{}] COMMAND [{}] ({}) {}ms | {} lines | {} metrics | {}",
                            time_str, severity.to_uppercase(), alias, duration_ms, output_lines, metrics_parsed, command
                        )
                    }
                    OmnnisLogEntry::ConsoleOutput { command, alias, severity, metrics_count, deltas_count, .. } => {
                        format!(
                            "[{}] CONSOLE [{}] {} ({}) | Metrics: {} | Deltas: {}",
                            time_str, severity.to_uppercase(), command, alias, metrics_count, deltas_count
                        )
                    }
                    OmnnisLogEntry::ScenarioChange { from_scenario, to_scenario, .. } => {
                        format!("[{}] SCENARIO CHANGE | {} -> {}", time_str, from_scenario, to_scenario)
                    }
                    OmnnisLogEntry::ChannelStatus { channel, status, message, .. } => {
                        let msg = message.as_deref().map(|m| format!(": {}", m)).unwrap_or_default();
                        format!("[{}] CHANNEL | {} = {}{}", time_str, channel.to_uppercase(), status.to_uppercase(), msg)
                    }
                    OmnnisLogEntry::LoopStarted { loop_id, loop_name, interval_ms, .. } => {
                        format!("[{}] LOOP START | {} ({}) | Interval: {}ms", time_str, loop_name, loop_id, interval_ms)
                    }
                    OmnnisLogEntry::LoopStopped { loop_id, iterations, reason, .. } => {
                        format!("[{}] LOOP STOP | {} | Iterations: {} | Reason: {}", time_str, loop_id, iterations, reason)
                    }
                    OmnnisLogEntry::BaselineDeviation { metric_name, current_value, baseline_value, deviation_percent, .. } => {
                        format!(
                            "[{}] BASELINE DEVIATION | {} | Current: {} | Baseline: {} | Deviation: {:.1}%",
                            time_str, metric_name, current_value, baseline_value, deviation_percent
                        )
                    }
                    OmnnisLogEntry::PatternMatched { pattern_name, pattern_category, confidence, matched_metrics, .. } => {
                        format!(
                            "[{}] PATTERN MATCH | {} [{}] | Confidence: {:.1}% | Metrics: {}",
                            time_str, pattern_name, pattern_category, confidence * 100.0, matched_metrics.join(", ")
                        )
                    }
                    OmnnisLogEntry::Event { category, name, details, .. } => {
                        let details_str: Vec<String> = details.iter().map(|(k, v)| format!("{}={}", k, v)).collect();
                        format!("[{}] EVENT [{}] {} | {}", time_str, category.to_uppercase(), name, details_str.join(" | "))
                    }
                };

                let _ = writeln!(file, "{}", line);
                let _ = file.flush();
            }
        }
    }

    /// End a session and generate final report
    pub async fn end_session(&self, session_id: &str) -> Result<(PathBuf, PathBuf), String> {
        let config = self.config.read().await;
        let generate_html = config.generate_html;
        drop(config);

        let mut sessions = self.sessions.write().await;
        if let Some(mut session) = sessions.remove(session_id) {
            let duration = (Utc::now() - session.started_at).num_seconds() as u64;

            // Add end entry
            let end_entry = OmnnisLogEntry::SessionEnd {
                timestamp: Utc::now(),
                session_id: session_id.to_string(),
                duration_seconds: duration,
                total_warnings: session.stats.warnings_by_tier.values().sum(),
                total_metrics: session.stats.metric_points,
                total_commands: session.stats.commands_executed,
            };
            session.entries.push(end_entry.clone());

            // Write end entry to log
            if let Some(ref mut file) = session.log_file {
                let time_str = Local::now().format("%H:%M:%S%.3f").to_string();
                let line = format!(
                    "[{}] SESSION END | ID: {} | Duration: {}s | Warnings: {} | Metrics: {} | Commands: {}",
                    time_str, session_id, duration,
                    session.stats.warnings_by_tier.values().sum::<u32>(),
                    session.stats.metric_points,
                    session.stats.commands_executed
                );
                let _ = writeln!(file, "{}", line);
                let _ = file.flush();
            }

            // Generate HTML report
            if generate_html {
                let html = Self::generate_html_report(&session);
                fs::write(&session.html_path, html).map_err(|e| e.to_string())?;
            }

            info!("Ended OMNNIS session log: {} (duration: {}s)", session.session_id, duration);
            Ok((session.log_path, session.html_path))
        } else {
            Err(format!("No active session: {}", session_id))
        }
    }

    /// Check if a session is actively logging
    pub async fn is_logging(&self, session_id: &str) -> bool {
        let sessions = self.sessions.read().await;
        sessions.contains_key(session_id)
    }

    /// Get session statistics
    pub async fn get_stats(&self, session_id: &str) -> Option<OmnnisSessionStats> {
        let sessions = self.sessions.read().await;
        sessions.get(session_id).map(|s| s.stats.clone())
    }

    /// Get list of active sessions
    pub async fn get_active_sessions(&self) -> Vec<String> {
        let sessions = self.sessions.read().await;
        sessions.keys().cloned().collect()
    }

    // ═══════════════════════════════════════════════════════════════════════════
    // CONVENIENCE LOGGING METHODS
    // ═══════════════════════════════════════════════════════════════════════════

    /// Log a metric point
    pub async fn log_metric(&self, session_id: &str, snapshot: &MetricSnapshot) {
        let trend_str = snapshot.trend.as_ref().map(|t| format!("{:?}", t));
        let level_str = snapshot.warning_level.as_ref().map(|l| format!("{:?}", l));

        let value = match &snapshot.value {
            super::types::MetricValue::Number(n) => *n,
            super::types::MetricValue::Integer(i) => *i as f64,
            _ => 0.0,
        };

        let entry = OmnnisLogEntry::MetricPoint {
            timestamp: Utc::now(),
            category: format!("{:?}", snapshot.category),
            metric_name: snapshot.name.clone(),
            value,
            unit: snapshot.unit.clone(),
            trend: trend_str,
            warning_level: level_str,
        };
        self.log(session_id, entry).await;
    }

    /// Log an early warning
    pub async fn log_warning(&self, session_id: &str, warning: &EarlyWarning) {
        let trigger_value = match &warning.trigger_metric.value {
            super::types::MetricValue::Number(n) => *n,
            super::types::MetricValue::Integer(i) => *i as f64,
            _ => 0.0,
        };

        let entry = OmnnisLogEntry::EarlyWarning {
            timestamp: Utc::now(),
            tier: format!("{:?}", warning.tier),
            title: warning.title.clone(),
            description: warning.description.clone(),
            category: format!("{:?}", warning.category),
            trigger_metric: warning.trigger_metric.name.clone(),
            trigger_value,
            time_to_impact: warning.time_to_impact,
            recommended_actions: warning.recommended_actions.clone(),
        };
        self.log(session_id, entry).await;
    }

    /// Log a console entry
    pub async fn log_console(&self, session_id: &str, console: &ConsoleEntry) {
        let entry = OmnnisLogEntry::ConsoleOutput {
            timestamp: Utc::now(),
            command: console.command.clone(),
            alias: console.alias.clone(),
            severity: format!("{:?}", console.severity),
            metrics_count: console.parsed_metrics.len() as u32,
            deltas_count: console.deltas.len() as u32,
        };
        self.log(session_id, entry).await;
    }

    /// Log a command execution
    pub async fn log_command(&self, session_id: &str, console: &ConsoleEntry) {
        let entry = OmnnisLogEntry::CommandExecuted {
            timestamp: Utc::now(),
            command: console.command.clone(),
            alias: console.alias.clone(),
            duration_ms: console.duration_ms,
            output_lines: console.raw_output.lines().count() as u32,
            metrics_parsed: console.parsed_metrics.len() as u32,
            severity: format!("{:?}", console.severity),
        };
        self.log(session_id, entry).await;
    }

    /// Log a channel status change
    pub async fn log_channel_status(&self, session_id: &str, channel: &str, status: ChannelStatus, message: Option<String>) {
        let entry = OmnnisLogEntry::ChannelStatus {
            timestamp: Utc::now(),
            channel: channel.to_string(),
            status: format!("{:?}", status),
            message,
        };
        self.log(session_id, entry).await;
    }

    /// Log a scenario change
    pub async fn log_scenario_change(&self, session_id: &str, from: &str, to: &str) {
        let entry = OmnnisLogEntry::ScenarioChange {
            timestamp: Utc::now(),
            from_scenario: from.to_string(),
            to_scenario: to.to_string(),
        };
        self.log(session_id, entry).await;
    }

    /// Log a loop start
    pub async fn log_loop_started(&self, session_id: &str, loop_id: &str, loop_name: &str, interval_ms: u64) {
        let entry = OmnnisLogEntry::LoopStarted {
            timestamp: Utc::now(),
            loop_id: loop_id.to_string(),
            loop_name: loop_name.to_string(),
            interval_ms,
        };
        self.log(session_id, entry).await;
    }

    /// Log a loop stop
    pub async fn log_loop_stopped(&self, session_id: &str, loop_id: &str, iterations: u64, reason: &str) {
        let entry = OmnnisLogEntry::LoopStopped {
            timestamp: Utc::now(),
            loop_id: loop_id.to_string(),
            iterations,
            reason: reason.to_string(),
        };
        self.log(session_id, entry).await;
    }

    /// Log a baseline deviation
    pub async fn log_baseline_deviation(&self, session_id: &str, metric_name: &str, current: f64, baseline: f64, deviation: f64) {
        let entry = OmnnisLogEntry::BaselineDeviation {
            timestamp: Utc::now(),
            metric_name: metric_name.to_string(),
            current_value: current,
            baseline_value: baseline,
            deviation_percent: deviation,
        };
        self.log(session_id, entry).await;
    }

    /// Log a pattern match
    pub async fn log_pattern_match(&self, session_id: &str, pattern_name: &str, category: &str, metrics: Vec<String>, confidence: f64) {
        let entry = OmnnisLogEntry::PatternMatched {
            timestamp: Utc::now(),
            pattern_name: pattern_name.to_string(),
            pattern_category: category.to_string(),
            matched_metrics: metrics,
            confidence,
        };
        self.log(session_id, entry).await;
    }

    // ═══════════════════════════════════════════════════════════════════════════
    // HTML REPORT GENERATION
    // ═══════════════════════════════════════════════════════════════════════════

    /// Generate HTML report for a session
    fn generate_html_report(session: &ActiveOmnnisSession) -> String {
        let duration = (Utc::now() - session.started_at).num_seconds() as u64;

        // Collect entries by type
        let warnings: Vec<_> = session.entries.iter()
            .filter(|e| matches!(e, OmnnisLogEntry::EarlyWarning { .. }))
            .collect();

        let commands: Vec<_> = session.entries.iter()
            .filter(|e| matches!(e, OmnnisLogEntry::CommandExecuted { .. }))
            .collect();

        let baseline_deviations: Vec<_> = session.entries.iter()
            .filter(|e| matches!(e, OmnnisLogEntry::BaselineDeviation { .. }))
            .collect();

        let pattern_matches: Vec<_> = session.entries.iter()
            .filter(|e| matches!(e, OmnnisLogEntry::PatternMatched { .. }))
            .collect();

        format!(r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>OMNNIS Session Report - {}</title>
    <style>
        :root {{
            --bg-primary: #0a0a0f;
            --bg-secondary: #12121a;
            --bg-card: #1a1a24;
            --border-color: rgba(138, 43, 226, 0.3);
            --text-primary: #e0e0e0;
            --text-secondary: #a0a0a0;
            --accent-purple: #8a2be2;
            --accent-violet: #9945ff;
            --accent-cyan: #00e5ff;
            --accent-magenta: #ff00ff;
            --warning-advisory: #00E5FF;
            --warning-warning: #FFD740;
            --warning-critical: #FF6E40;
            --warning-emergency: #FF1744;
            --success: #39ff14;
            --error: #ff4444;
        }}

        * {{
            margin: 0;
            padding: 0;
            box-sizing: border-box;
        }}

        body {{
            font-family: 'JetBrains Mono', 'Fira Code', 'Consolas', monospace;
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
            background: linear-gradient(135deg, rgba(138, 43, 226, 0.2), rgba(153, 69, 255, 0.1));
            border: 1px solid var(--border-color);
            border-radius: 12px;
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
            background: linear-gradient(90deg, var(--accent-purple), var(--accent-violet), var(--accent-cyan));
        }}

        .header-title {{
            display: flex;
            align-items: center;
            gap: 1rem;
            margin-bottom: 1rem;
        }}

        .header-title h1 {{
            font-size: 2rem;
            background: linear-gradient(135deg, var(--accent-purple), var(--accent-cyan));
            -webkit-background-clip: text;
            -webkit-text-fill-color: transparent;
            background-clip: text;
        }}

        .header-meta {{
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
            gap: 1rem;
        }}

        .meta-item {{
            background: rgba(0, 0, 0, 0.3);
            padding: 0.75rem 1rem;
            border-radius: 8px;
            border-left: 3px solid var(--accent-purple);
        }}

        .meta-label {{
            font-size: 0.75rem;
            color: var(--text-secondary);
            text-transform: uppercase;
            letter-spacing: 0.05em;
        }}

        .meta-value {{
            font-size: 1rem;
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
            background: var(--bg-card);
            border: 1px solid var(--border-color);
            border-radius: 8px;
            padding: 1.5rem;
            text-align: center;
            transition: transform 0.2s, box-shadow 0.2s;
        }}

        .stat-card:hover {{
            transform: translateY(-2px);
            box-shadow: 0 8px 25px rgba(138, 43, 226, 0.2);
        }}

        .stat-value {{
            font-size: 2.5rem;
            font-weight: bold;
            background: linear-gradient(135deg, var(--accent-purple), var(--accent-cyan));
            -webkit-background-clip: text;
            -webkit-text-fill-color: transparent;
            background-clip: text;
        }}

        .stat-label {{
            font-size: 0.85rem;
            color: var(--text-secondary);
            margin-top: 0.5rem;
        }}

        /* Sections */
        .section {{
            background: var(--bg-card);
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
            background: rgba(138, 43, 226, 0.1);
            border-bottom: 1px solid var(--border-color);
        }}

        .section-icon {{
            width: 32px;
            height: 32px;
            display: flex;
            align-items: center;
            justify-content: center;
            border-radius: 8px;
            font-size: 1.25rem;
        }}

        .section-icon.warnings {{ background: rgba(255, 215, 64, 0.2); }}
        .section-icon.commands {{ background: rgba(153, 69, 255, 0.2); }}
        .section-icon.baseline {{ background: rgba(0, 229, 255, 0.2); }}
        .section-icon.patterns {{ background: rgba(255, 0, 255, 0.2); }}

        .section-title {{
            font-size: 1.1rem;
            color: var(--text-primary);
        }}

        .section-content {{
            padding: 1.5rem;
        }}

        /* Log entries */
        .log-entry {{
            display: grid;
            grid-template-columns: 100px auto;
            gap: 1rem;
            padding: 0.75rem 1rem;
            border-radius: 6px;
            margin-bottom: 0.5rem;
            background: rgba(0, 0, 0, 0.2);
            border-left: 3px solid var(--accent-purple);
        }}

        .log-entry:hover {{
            background: rgba(138, 43, 226, 0.1);
        }}

        .log-time {{
            font-size: 0.85rem;
            color: var(--text-secondary);
            font-family: monospace;
        }}

        .log-content {{
            flex: 1;
        }}

        .log-title {{
            font-weight: bold;
            margin-bottom: 0.25rem;
        }}

        .log-message {{
            color: var(--text-secondary);
            font-size: 0.9rem;
        }}

        .log-meta {{
            font-size: 0.8rem;
            color: var(--accent-cyan);
            margin-top: 0.25rem;
        }}

        /* Severity colors */
        .severity-advisory {{ border-left-color: var(--warning-advisory); }}
        .severity-warning {{ border-left-color: var(--warning-warning); }}
        .severity-critical {{ border-left-color: var(--warning-critical); }}
        .severity-emergency {{ border-left-color: var(--warning-emergency); }}
        .severity-normal {{ border-left-color: var(--success); }}
        .severity-error {{ border-left-color: var(--error); }}

        .tier-badge {{
            display: inline-block;
            padding: 0.2rem 0.5rem;
            border-radius: 4px;
            font-size: 0.75rem;
            font-weight: bold;
            text-transform: uppercase;
        }}

        .tier-advisory {{ background: rgba(0, 229, 255, 0.2); color: var(--warning-advisory); }}
        .tier-warning {{ background: rgba(255, 215, 64, 0.2); color: var(--warning-warning); }}
        .tier-critical {{ background: rgba(255, 110, 64, 0.2); color: var(--warning-critical); }}
        .tier-emergency {{ background: rgba(255, 23, 68, 0.2); color: var(--warning-emergency); }}

        /* Command entries */
        .command-entry {{
            font-family: monospace;
        }}

        .command-text {{
            background: rgba(0, 0, 0, 0.4);
            padding: 0.5rem;
            border-radius: 4px;
            font-size: 0.85rem;
            color: var(--accent-cyan);
        }}

        /* Footer */
        .footer {{
            text-align: center;
            padding: 2rem;
            color: var(--text-secondary);
            font-size: 0.85rem;
            border-top: 1px solid var(--border-color);
            margin-top: 2rem;
        }}

        .footer-brand {{
            color: var(--accent-purple);
            font-weight: bold;
        }}

        /* Empty state */
        .empty-state {{
            text-align: center;
            padding: 2rem;
            color: var(--text-secondary);
        }}
    </style>
</head>
<body>
    <div class="container">
        <header class="header">
            <div class="header-title">
                <h1>OMNNIS Session Report</h1>
            </div>
            <div class="header-meta">
                <div class="meta-item">
                    <div class="meta-label">Firewall</div>
                    <div class="meta-value">{}</div>
                </div>
                <div class="meta-item">
                    <div class="meta-label">Host</div>
                    <div class="meta-value">{}</div>
                </div>
                <div class="meta-item">
                    <div class="meta-label">Scenario</div>
                    <div class="meta-value">{}</div>
                </div>
                <div class="meta-item">
                    <div class="meta-label">PAN-OS</div>
                    <div class="meta-value">{}</div>
                </div>
                <div class="meta-item">
                    <div class="meta-label">Model</div>
                    <div class="meta-value">{}</div>
                </div>
                <div class="meta-item">
                    <div class="meta-label">Duration</div>
                    <div class="meta-value">{}</div>
                </div>
            </div>
        </header>

        <div class="stats-grid">
            <div class="stat-card">
                <div class="stat-value">{}</div>
                <div class="stat-label">Total Entries</div>
            </div>
            <div class="stat-card">
                <div class="stat-value">{}</div>
                <div class="stat-label">Metric Points</div>
            </div>
            <div class="stat-card">
                <div class="stat-value">{}</div>
                <div class="stat-label">Warnings</div>
            </div>
            <div class="stat-card">
                <div class="stat-value">{}</div>
                <div class="stat-label">Commands</div>
            </div>
            <div class="stat-card">
                <div class="stat-value">{}</div>
                <div class="stat-label">Baseline Deviations</div>
            </div>
            <div class="stat-card">
                <div class="stat-value">{}</div>
                <div class="stat-label">Patterns Matched</div>
            </div>
        </div>

        {}

        {}

        {}

        {}

        <footer class="footer">
            <p>Generated by <span class="footer-brand">VERTEX OMNNIS</span> - Predictive Firewall Intelligence</p>
            <p>Report generated at {}</p>
        </footer>
    </div>
</body>
</html>"#,
            session.display_name,
            session.display_name,
            session.firewall_host,
            session.scenario,
            session.panos_version.as_deref().unwrap_or("Unknown"),
            session.model.as_deref().unwrap_or("Unknown"),
            Self::format_duration(duration),
            session.stats.total_entries,
            session.stats.metric_points,
            session.stats.warnings_by_tier.values().sum::<u32>(),
            session.stats.commands_executed,
            session.stats.baseline_deviations,
            session.stats.patterns_matched,
            Self::generate_warnings_section(&warnings),
            Self::generate_commands_section(&commands),
            Self::generate_baseline_section(&baseline_deviations),
            Self::generate_patterns_section(&pattern_matches),
            Local::now().format("%Y-%m-%d %H:%M:%S")
        )
    }

    fn format_duration(seconds: u64) -> String {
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

    fn generate_warnings_section(warnings: &[&OmnnisLogEntry]) -> String {
        if warnings.is_empty() {
            return String::new();
        }

        let mut entries_html = String::new();
        for entry in warnings {
            if let OmnnisLogEntry::EarlyWarning { timestamp, tier, title, description, category, trigger_metric, trigger_value, time_to_impact, .. } = entry {
                let time_str = timestamp.with_timezone(&Local).format("%H:%M:%S").to_string();
                let tier_class = match tier.to_lowercase().as_str() {
                    "advisory" => "tier-advisory",
                    "warning" => "tier-warning",
                    "critical" => "tier-critical",
                    "emergency" => "tier-emergency",
                    _ => "tier-warning",
                };
                let severity_class = match tier.to_lowercase().as_str() {
                    "advisory" => "severity-advisory",
                    "warning" => "severity-warning",
                    "critical" => "severity-critical",
                    "emergency" => "severity-emergency",
                    _ => "severity-warning",
                };
                let impact_str = time_to_impact.map(|t| format!(" | Time to Impact: {}s", t)).unwrap_or_default();

                entries_html.push_str(&format!(r#"
                <div class="log-entry {}">
                    <div class="log-time">{}</div>
                    <div class="log-content">
                        <div class="log-title">
                            <span class="tier-badge {}">{}</span> {}
                        </div>
                        <div class="log-message">{}</div>
                        <div class="log-meta">Category: {} | Trigger: {} = {}{}</div>
                    </div>
                </div>
                "#,
                    severity_class,
                    time_str,
                    tier_class,
                    tier.to_uppercase(),
                    title,
                    description,
                    category,
                    trigger_metric,
                    trigger_value,
                    impact_str
                ));
            }
        }

        format!(r#"
        <div class="section">
            <div class="section-header">
                <div class="section-icon warnings">&#x26A0;</div>
                <h2 class="section-title">Early Warnings ({} total)</h2>
            </div>
            <div class="section-content">
                {}
            </div>
        </div>
        "#, warnings.len(), entries_html)
    }

    fn generate_commands_section(commands: &[&OmnnisLogEntry]) -> String {
        if commands.is_empty() {
            return String::new();
        }

        let mut entries_html = String::new();
        for entry in commands.iter().take(50) {
            if let OmnnisLogEntry::CommandExecuted { timestamp, command, alias, duration_ms, output_lines, metrics_parsed, severity, .. } = entry {
                let time_str = timestamp.with_timezone(&Local).format("%H:%M:%S").to_string();
                let severity_class = match severity.to_lowercase().as_str() {
                    "normal" => "severity-normal",
                    "warning" => "severity-warning",
                    "error" => "severity-error",
                    _ => "severity-normal",
                };

                entries_html.push_str(&format!(r#"
                <div class="log-entry command-entry {}">
                    <div class="log-time">{}</div>
                    <div class="log-content">
                        <div class="log-title">{}</div>
                        <div class="command-text">{}</div>
                        <div class="log-meta">Duration: {}ms | Output: {} lines | Metrics: {}</div>
                    </div>
                </div>
                "#,
                    severity_class,
                    time_str,
                    alias,
                    command,
                    duration_ms,
                    output_lines,
                    metrics_parsed
                ));
            }
        }

        format!(r#"
        <div class="section">
            <div class="section-header">
                <div class="section-icon commands">&#x25B6;</div>
                <h2 class="section-title">Commands Executed ({} total)</h2>
            </div>
            <div class="section-content">
                {}
            </div>
        </div>
        "#, commands.len(), entries_html)
    }

    fn generate_baseline_section(deviations: &[&OmnnisLogEntry]) -> String {
        if deviations.is_empty() {
            return String::new();
        }

        let mut entries_html = String::new();
        for entry in deviations {
            if let OmnnisLogEntry::BaselineDeviation { timestamp, metric_name, current_value, baseline_value, deviation_percent, .. } = entry {
                let time_str = timestamp.with_timezone(&Local).format("%H:%M:%S").to_string();
                let severity_class = if *deviation_percent > 50.0 {
                    "severity-critical"
                } else if *deviation_percent > 25.0 {
                    "severity-warning"
                } else {
                    "severity-advisory"
                };

                entries_html.push_str(&format!(r#"
                <div class="log-entry {}">
                    <div class="log-time">{}</div>
                    <div class="log-content">
                        <div class="log-title">{}</div>
                        <div class="log-meta">Current: {} | Baseline: {} | Deviation: {:.1}%</div>
                    </div>
                </div>
                "#,
                    severity_class,
                    time_str,
                    metric_name,
                    current_value,
                    baseline_value,
                    deviation_percent
                ));
            }
        }

        format!(r#"
        <div class="section">
            <div class="section-header">
                <div class="section-icon baseline">&#x1F4C8;</div>
                <h2 class="section-title">Baseline Deviations ({} total)</h2>
            </div>
            <div class="section-content">
                {}
            </div>
        </div>
        "#, deviations.len(), entries_html)
    }

    fn generate_patterns_section(patterns: &[&OmnnisLogEntry]) -> String {
        if patterns.is_empty() {
            return String::new();
        }

        let mut entries_html = String::new();
        for entry in patterns {
            if let OmnnisLogEntry::PatternMatched { timestamp, pattern_name, pattern_category, matched_metrics, confidence, .. } = entry {
                let time_str = timestamp.with_timezone(&Local).format("%H:%M:%S").to_string();

                entries_html.push_str(&format!(r#"
                <div class="log-entry">
                    <div class="log-time">{}</div>
                    <div class="log-content">
                        <div class="log-title">{} <span style="color: var(--accent-cyan);">[{}]</span></div>
                        <div class="log-meta">Confidence: {:.1}% | Metrics: {}</div>
                    </div>
                </div>
                "#,
                    time_str,
                    pattern_name,
                    pattern_category,
                    confidence * 100.0,
                    matched_metrics.join(", ")
                ));
            }
        }

        format!(r#"
        <div class="section">
            <div class="section-header">
                <div class="section-icon patterns">&#x1F50D;</div>
                <h2 class="section-title">Pattern Matches ({} total)</h2>
            </div>
            <div class="section-content">
                {}
            </div>
        </div>
        "#, patterns.len(), entries_html)
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// GLOBAL INSTANCE
// ═══════════════════════════════════════════════════════════════════════════════

lazy_static! {
    pub static ref OMNNIS_SESSION_LOGGER: Arc<OmnnisSessionLogger> = Arc::new(OmnnisSessionLogger::with_defaults());
}

/// Get the global OMNNIS session logger instance
pub fn omnnis_session_logger() -> &'static Arc<OmnnisSessionLogger> {
    &OMNNIS_SESSION_LOGGER
}
