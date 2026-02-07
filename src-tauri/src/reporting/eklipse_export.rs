//! EKLIPSE Report Export
//!
//! HTML and LOG export functionality for EKLIPSE monitoring sessions.
//! Styled after PA-DIAG reports with cyberpunk aesthetics.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt::Write;

use crate::eklipse::types::{
    Alert, AlertSeverity, ConsoleOutput, LogEntry, PredictedOutcome,
    ResourceMetrics, SystemInfo,
};

// ═══════════════════════════════════════════════════════════════════════════════
// Export Configuration
// ═══════════════════════════════════════════════════════════════════════════════

/// Export format options
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EklipseExportFormat {
    Html,
    Log,
}

/// Export options for EKLIPSE reports
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EklipseExportOptions {
    /// Include metrics history
    pub include_metrics: bool,
    /// Include alerts
    pub include_alerts: bool,
    /// Include log entries
    pub include_logs: bool,
    /// Include console outputs
    pub include_console: bool,
    /// Include predictions
    pub include_predictions: bool,
    /// Time range start (optional)
    pub time_range_start: Option<DateTime<Utc>>,
    /// Time range end (optional)
    pub time_range_end: Option<DateTime<Utc>>,
    /// Maximum entries per section
    pub max_entries: Option<usize>,
}

impl Default for EklipseExportOptions {
    fn default() -> Self {
        Self {
            include_metrics: true,
            include_alerts: true,
            include_logs: true,
            include_console: true,
            include_predictions: true,
            time_range_start: None,
            time_range_end: None,
            max_entries: Some(1000),
        }
    }
}

/// Report metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EklipseReportMetadata {
    pub session_id: String,
    pub firewall_host: String,
    pub firewall_model: Option<String>,
    pub panos_version: Option<String>,
    pub session_start: DateTime<Utc>,
    pub session_duration_seconds: u64,
    pub generated_at: DateTime<Utc>,
}

/// Complete report context for EKLIPSE export
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EklipseReportContext {
    pub metadata: EklipseReportMetadata,
    pub system_info: Option<SystemInfo>,
    pub metrics_history: Vec<ResourceMetrics>,
    pub alerts: Vec<Alert>,
    pub log_entries: Vec<LogEntry>,
    pub predictions: Vec<PredictedOutcome>,
    pub console_outputs: Vec<ConsoleOutput>,
    pub config: EklipseExportOptions,
}

/// Export result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EklipseExportResult {
    pub format: String,
    pub filename: String,
    pub content: String,
    pub size_bytes: usize,
    pub generated_at: DateTime<Utc>,
}

// ═══════════════════════════════════════════════════════════════════════════════
// HTML Generator
// ═══════════════════════════════════════════════════════════════════════════════

/// Generate HTML report for EKLIPSE session
pub fn generate_eklipse_html(context: &EklipseReportContext) -> String {
    let mut html = String::new();

    // HTML head
    html.push_str(&generate_html_head(&context.metadata));

    // Body start
    html.push_str("<body>\n<div class=\"bg-grid\"></div>\n<div class=\"container\">\n");

    // Header
    html.push_str(&generate_html_header(&context.metadata, &context.system_info));

    // Stats grid
    html.push_str(&generate_stats_grid(context));

    // Health dial (if we have metrics)
    if !context.metrics_history.is_empty() {
        html.push_str(&generate_health_dial(context));
    }

    // Alerts section
    if context.config.include_alerts && !context.alerts.is_empty() {
        html.push_str(&generate_alerts_section(&context.alerts, context.config.max_entries));
    }

    // Predictions section
    if context.config.include_predictions && !context.predictions.is_empty() {
        html.push_str(&generate_predictions_section(&context.predictions));
    }

    // Console outputs section
    if context.config.include_console && !context.console_outputs.is_empty() {
        html.push_str(&generate_console_section(&context.console_outputs, context.config.max_entries));
    }

    // Metrics history section
    if context.config.include_metrics && !context.metrics_history.is_empty() {
        html.push_str(&generate_metrics_section(&context.metrics_history, context.config.max_entries));
    }

    // Footer
    html.push_str(&generate_html_footer(&context.metadata));

    // Close body
    html.push_str("</div>\n</body>\n</html>");

    html
}

fn generate_html_head(metadata: &EklipseReportMetadata) -> String {
    format!(r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>EKLIPSE Session Report - {}</title>
    <meta name="generator" content="EKLIPSE Report Generator">
    <link rel="preconnect" href="https://fonts.googleapis.com">
    <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
    <link href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&family=JetBrains+Mono:wght@400;500&family=Orbitron:wght@500;700&display=swap" rel="stylesheet">
    <style>
{}
    </style>
</head>
"#, html_escape(&metadata.firewall_host), generate_eklipse_css())
}

fn generate_eklipse_css() -> String {
    r#"
:root {
    --bg-void: #030308;
    --bg-deep: #0a0a12;
    --bg-surface: #12121c;
    --glass-bg: rgba(20, 20, 35, 0.6);
    --glass-border: rgba(255, 255, 255, 0.08);
    --accent-cyan: #00e5ff;
    --accent-violet: #b24dff;
    --accent-magenta: #ff00aa;
    --accent-green: #00ff9d;
    --status-excellent: #00ff9d;
    --status-good: #7cff00;
    --status-warning: #ff6d00;
    --status-critical: #ff1744;
    --text-primary: #ffffff;
    --text-secondary: rgba(255, 255, 255, 0.6);
    --text-muted: rgba(255, 255, 255, 0.4);
}

* {
    margin: 0;
    padding: 0;
    box-sizing: border-box;
}

body {
    font-family: 'Inter', system-ui, sans-serif;
    background: var(--bg-void);
    color: var(--text-primary);
    line-height: 1.6;
    min-height: 100vh;
}

.bg-grid {
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    bottom: 0;
    background-image:
        linear-gradient(rgba(0, 229, 255, 0.03) 1px, transparent 1px),
        linear-gradient(90deg, rgba(0, 229, 255, 0.03) 1px, transparent 1px);
    background-size: 50px 50px;
    pointer-events: none;
    z-index: -1;
}

.container {
    max-width: 1400px;
    margin: 0 auto;
    padding: 2rem;
}

/* Header */
.header {
    background: linear-gradient(135deg, rgba(0, 229, 255, 0.1) 0%, rgba(178, 77, 255, 0.1) 100%);
    border: 1px solid var(--glass-border);
    border-radius: 16px;
    padding: 2rem;
    margin-bottom: 2rem;
    backdrop-filter: blur(10px);
    position: relative;
    overflow: hidden;
}

.header::before {
    content: '';
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    height: 3px;
    background: linear-gradient(90deg, var(--accent-cyan), var(--accent-violet), var(--accent-magenta));
    animation: gradient-shift 3s ease infinite;
}

@keyframes gradient-shift {
    0%, 100% { background-position: 0% 50%; }
    50% { background-position: 100% 50%; }
}

.header-brand {
    display: flex;
    align-items: center;
    gap: 1rem;
    margin-bottom: 1rem;
}

.header-logo {
    font-family: 'Orbitron', sans-serif;
    font-size: 2rem;
    font-weight: 700;
    background: linear-gradient(90deg, var(--accent-cyan), var(--accent-violet));
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
}

.header-subtitle {
    color: var(--text-secondary);
    font-size: 1rem;
}

.header-meta {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(180px, 1fr));
    gap: 1rem;
    margin-top: 1.5rem;
    padding-top: 1.5rem;
    border-top: 1px solid var(--glass-border);
}

.meta-item {
    display: flex;
    flex-direction: column;
}

.meta-label {
    font-size: 0.7rem;
    text-transform: uppercase;
    letter-spacing: 0.1em;
    color: var(--text-muted);
    margin-bottom: 0.25rem;
}

.meta-value {
    font-weight: 600;
    color: var(--text-primary);
    font-family: 'JetBrains Mono', monospace;
}

/* Stats Grid */
.stats-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
    gap: 1rem;
    margin-bottom: 2rem;
}

.stat-tile {
    background: var(--glass-bg);
    border: 1px solid var(--glass-border);
    border-radius: 12px;
    padding: 1.5rem;
    text-align: center;
    transition: all 0.3s ease;
}

.stat-tile:hover {
    transform: translateY(-2px);
    box-shadow: 0 8px 30px rgba(0, 229, 255, 0.15);
    border-color: var(--accent-cyan);
}

.stat-value {
    font-size: 2.5rem;
    font-weight: 700;
    font-family: 'Orbitron', sans-serif;
}

.stat-value.excellent { color: var(--status-excellent); }
.stat-value.good { color: var(--status-good); }
.stat-value.warning { color: var(--status-warning); }
.stat-value.critical { color: var(--status-critical); }

.stat-label {
    font-size: 0.85rem;
    color: var(--text-secondary);
    margin-top: 0.5rem;
}

.stat-unit {
    font-size: 1rem;
    color: var(--text-muted);
}

/* Health Dial */
.health-dial-container {
    display: flex;
    justify-content: center;
    align-items: center;
    padding: 2rem;
    margin-bottom: 2rem;
}

.health-dial {
    position: relative;
    width: 200px;
    height: 200px;
}

.health-dial svg {
    transform: rotate(-90deg);
}

.health-dial circle {
    fill: none;
    stroke-width: 12;
}

.health-dial-bg {
    stroke: rgba(255, 255, 255, 0.1);
}

.health-dial-value {
    stroke-linecap: round;
    transition: stroke-dashoffset 1s ease-out;
}

.health-dial-text {
    position: absolute;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    text-align: center;
}

.health-dial-score {
    font-family: 'Orbitron', sans-serif;
    font-size: 3rem;
    font-weight: 700;
}

.health-dial-label {
    font-size: 0.85rem;
    color: var(--text-secondary);
}

/* Card styles */
.card {
    background: var(--glass-bg);
    border: 1px solid var(--glass-border);
    border-radius: 16px;
    padding: 1.5rem;
    margin-bottom: 1.5rem;
    backdrop-filter: blur(10px);
}

.card-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 1rem;
    padding-bottom: 1rem;
    border-bottom: 1px solid var(--glass-border);
}

.card-title {
    font-family: 'Orbitron', sans-serif;
    font-size: 1.25rem;
    font-weight: 600;
    color: var(--accent-cyan);
}

.card-count {
    font-size: 0.875rem;
    color: var(--text-muted);
}

/* Alert Timeline */
.alert-timeline {
    display: flex;
    flex-direction: column;
    gap: 1rem;
}

.alert-item {
    display: flex;
    align-items: flex-start;
    gap: 1rem;
    padding: 1rem;
    background: rgba(0, 0, 0, 0.2);
    border-radius: 8px;
    border-left: 3px solid var(--accent-cyan);
}

.alert-item.critical { border-left-color: var(--status-critical); }
.alert-item.warning { border-left-color: var(--status-warning); }
.alert-item.advisory { border-left-color: var(--accent-cyan); }

.alert-time {
    font-family: 'JetBrains Mono', monospace;
    font-size: 0.75rem;
    color: var(--text-muted);
    white-space: nowrap;
}

.alert-content {
    flex: 1;
}

.alert-title {
    font-weight: 600;
    margin-bottom: 0.25rem;
}

.alert-message {
    font-size: 0.9rem;
    color: var(--text-secondary);
}

.alert-badge {
    display: inline-block;
    padding: 0.25rem 0.75rem;
    border-radius: 100px;
    font-size: 0.7rem;
    font-weight: 600;
    text-transform: uppercase;
}

.alert-badge.critical {
    background: rgba(255, 23, 68, 0.2);
    color: var(--status-critical);
    border: 1px solid rgba(255, 23, 68, 0.3);
}

.alert-badge.warning {
    background: rgba(255, 109, 0, 0.2);
    color: var(--status-warning);
    border: 1px solid rgba(255, 109, 0, 0.3);
}

.alert-badge.advisory {
    background: rgba(0, 229, 255, 0.2);
    color: var(--accent-cyan);
    border: 1px solid rgba(0, 229, 255, 0.3);
}

/* Console Output */
.console-block {
    margin-bottom: 1rem;
}

.console-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: linear-gradient(135deg, rgba(0, 229, 255, 0.15) 0%, rgba(178, 77, 255, 0.1) 100%);
    border: 1px solid var(--glass-border);
    border-bottom: none;
    border-radius: 8px 8px 0 0;
    padding: 0.75rem 1rem;
}

.console-command {
    font-family: 'JetBrains Mono', monospace;
    font-size: 0.9rem;
    color: var(--accent-cyan);
}

.console-meta {
    font-size: 0.75rem;
    color: var(--text-muted);
}

.console-body {
    background: #0a0a12;
    border: 1px solid var(--glass-border);
    border-radius: 0 0 8px 8px;
    padding: 1rem;
    overflow-x: auto;
}

.console-body pre {
    margin: 0;
    font-family: 'JetBrains Mono', monospace;
    font-size: 0.85rem;
    line-height: 1.6;
    white-space: pre-wrap;
    word-wrap: break-word;
}

/* Predictions */
.prediction-card {
    background: rgba(0, 0, 0, 0.2);
    border-radius: 12px;
    padding: 1.5rem;
    margin-bottom: 1rem;
    border-left: 4px solid var(--accent-violet);
}

.prediction-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 1rem;
}

.prediction-name {
    font-weight: 600;
    font-size: 1.1rem;
}

.prediction-confidence {
    display: flex;
    align-items: center;
    gap: 0.5rem;
}

.confidence-bar {
    width: 100px;
    height: 6px;
    background: rgba(255, 255, 255, 0.1);
    border-radius: 3px;
    overflow: hidden;
}

.confidence-fill {
    height: 100%;
    background: linear-gradient(90deg, var(--accent-cyan), var(--accent-violet));
    border-radius: 3px;
}

.confidence-value {
    font-family: 'JetBrains Mono', monospace;
    font-size: 0.85rem;
    color: var(--accent-cyan);
}

.prediction-description {
    color: var(--text-secondary);
    margin-bottom: 1rem;
}

.prediction-actions {
    background: rgba(0, 229, 255, 0.05);
    border-radius: 8px;
    padding: 1rem;
}

.prediction-actions-title {
    font-size: 0.85rem;
    font-weight: 600;
    color: var(--accent-cyan);
    margin-bottom: 0.5rem;
}

.prediction-actions ol {
    margin-left: 1.25rem;
    font-size: 0.9rem;
    color: var(--text-secondary);
}

.prediction-actions li {
    margin-bottom: 0.25rem;
}

/* Metrics Table */
.metrics-table {
    width: 100%;
    border-collapse: collapse;
}

.metrics-table th {
    text-align: left;
    padding: 1rem;
    background: rgba(0, 229, 255, 0.1);
    border-bottom: 2px solid var(--glass-border);
    font-weight: 600;
    font-size: 0.8rem;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-secondary);
}

.metrics-table td {
    padding: 0.75rem 1rem;
    border-bottom: 1px solid var(--glass-border);
    font-family: 'JetBrains Mono', monospace;
    font-size: 0.85rem;
}

.metrics-table tr:hover {
    background: rgba(0, 229, 255, 0.05);
}

/* Footer */
.footer {
    margin-top: 3rem;
    padding-top: 2rem;
    border-top: 1px solid var(--glass-border);
    text-align: center;
    color: var(--text-muted);
    font-size: 0.85rem;
}

.footer-brand {
    font-family: 'Orbitron', sans-serif;
    color: var(--accent-cyan);
    margin-bottom: 0.5rem;
}

/* Print styles */
@media print {
    body { background: white; color: black; }
    .bg-grid { display: none; }
    .card { background: white; border: 1px solid #e5e7eb; }
}
"#.to_string()
}

fn generate_html_header(metadata: &EklipseReportMetadata, system_info: &Option<SystemInfo>) -> String {
    let mut html = String::from("<header class=\"header\">\n");

    html.push_str("  <div class=\"header-brand\">\n");
    html.push_str("    <span class=\"header-logo\">EKLIPSE</span>\n");
    html.push_str("    <span class=\"header-subtitle\">Monitoring Session Report</span>\n");
    html.push_str("  </div>\n");

    html.push_str("  <div class=\"header-meta\">\n");

    write!(html, r#"    <div class="meta-item">
      <span class="meta-label">Session ID</span>
      <span class="meta-value">{}</span>
    </div>
"#, html_escape(&metadata.session_id)).unwrap();

    write!(html, r#"    <div class="meta-item">
      <span class="meta-label">Firewall</span>
      <span class="meta-value">{}</span>
    </div>
"#, html_escape(&metadata.firewall_host)).unwrap();

    if let Some(ref model) = metadata.firewall_model {
        write!(html, r#"    <div class="meta-item">
      <span class="meta-label">Model</span>
      <span class="meta-value">{}</span>
    </div>
"#, html_escape(model)).unwrap();
    }

    if let Some(ref version) = metadata.panos_version {
        write!(html, r#"    <div class="meta-item">
      <span class="meta-label">PAN-OS</span>
      <span class="meta-value">{}</span>
    </div>
"#, html_escape(version)).unwrap();
    }

    write!(html, r#"    <div class="meta-item">
      <span class="meta-label">Session Start</span>
      <span class="meta-value">{}</span>
    </div>
"#, metadata.session_start.format("%Y-%m-%d %H:%M:%S UTC")).unwrap();

    let duration = format_duration_hms(metadata.session_duration_seconds);
    write!(html, r#"    <div class="meta-item">
      <span class="meta-label">Duration</span>
      <span class="meta-value">{}</span>
    </div>
"#, duration).unwrap();

    write!(html, r#"    <div class="meta-item">
      <span class="meta-label">Generated</span>
      <span class="meta-value">{}</span>
    </div>
"#, metadata.generated_at.format("%Y-%m-%d %H:%M:%S UTC")).unwrap();

    html.push_str("  </div>\n");
    html.push_str("</header>\n\n");
    html
}

fn generate_stats_grid(context: &EklipseReportContext) -> String {
    let mut html = String::from("<section class=\"stats-grid\">\n");

    // Get latest metrics if available
    if let Some(latest) = context.metrics_history.last() {
        // CPU Dataplane
        let cpu_class = get_status_class(latest.cpu_dataplane, 60.0, 80.0);
        write!(html, r#"  <div class="stat-tile">
    <div class="stat-value {}">{:.1}<span class="stat-unit">%</span></div>
    <div class="stat-label">CPU Dataplane</div>
  </div>
"#, cpu_class, latest.cpu_dataplane).unwrap();

        // Memory
        let mem_class = get_status_class(latest.memory_dataplane, 70.0, 85.0);
        write!(html, r#"  <div class="stat-tile">
    <div class="stat-value {}">{:.1}<span class="stat-unit">%</span></div>
    <div class="stat-label">Memory</div>
  </div>
"#, mem_class, latest.memory_dataplane).unwrap();

        // Sessions
        let session_pct = if latest.max_sessions > 0 {
            (latest.active_sessions as f64 / latest.max_sessions as f64) * 100.0
        } else {
            0.0
        };
        let session_class = get_status_class(session_pct, 70.0, 90.0);
        write!(html, r#"  <div class="stat-tile">
    <div class="stat-value {}">{}</div>
    <div class="stat-label">Active Sessions</div>
  </div>
"#, session_class, format_number(latest.active_sessions)).unwrap();

        // Packet Buffer
        let buffer_class = get_status_class(latest.packet_buffer_usage, 50.0, 75.0);
        write!(html, r#"  <div class="stat-tile">
    <div class="stat-value {}">{:.1}<span class="stat-unit">%</span></div>
    <div class="stat-label">Packet Buffer</div>
  </div>
"#, buffer_class, latest.packet_buffer_usage).unwrap();
    }

    // Alert counts
    let critical_count = context.alerts.iter().filter(|a| a.severity == AlertSeverity::Critical || a.severity == AlertSeverity::Emergency).count();
    let warning_count = context.alerts.iter().filter(|a| a.severity == AlertSeverity::Warning).count();

    let alert_class = if critical_count > 0 { "critical" } else if warning_count > 0 { "warning" } else { "excellent" };
    write!(html, r#"  <div class="stat-tile">
    <div class="stat-value {}">{}</div>
    <div class="stat-label">Total Alerts</div>
  </div>
"#, alert_class, context.alerts.len()).unwrap();

    // Predictions
    write!(html, r#"  <div class="stat-tile">
    <div class="stat-value">{}</div>
    <div class="stat-label">Predictions</div>
  </div>
"#, context.predictions.len()).unwrap();

    html.push_str("</section>\n\n");
    html
}

fn generate_health_dial(context: &EklipseReportContext) -> String {
    // Calculate health score based on latest metrics
    let score = if let Some(latest) = context.metrics_history.last() {
        let cpu_score = 100.0 - latest.cpu_dataplane;
        let mem_score = 100.0 - latest.memory_dataplane;
        let buffer_score = 100.0 - latest.packet_buffer_usage;
        let session_score = 100.0 - latest.session_utilization;
        (cpu_score + mem_score + buffer_score + session_score) / 4.0
    } else {
        100.0
    };

    let score_color = if score >= 80.0 {
        "var(--status-excellent)"
    } else if score >= 60.0 {
        "var(--status-good)"
    } else if score >= 40.0 {
        "var(--status-warning)"
    } else {
        "var(--status-critical)"
    };

    let radius = 80.0;
    let circumference = 2.0 * std::f64::consts::PI * radius;
    let offset = circumference - (score / 100.0) * circumference;

    format!(r#"<section class="card">
  <div class="card-header">
    <h2 class="card-title">System Health</h2>
  </div>
  <div class="health-dial-container">
    <div class="health-dial">
      <svg viewBox="0 0 200 200" width="200" height="200">
        <circle class="health-dial-bg" cx="100" cy="100" r="{radius}"/>
        <circle class="health-dial-value" cx="100" cy="100" r="{radius}"
                stroke="{score_color}"
                stroke-dasharray="{circumference}"
                stroke-dashoffset="{offset}"/>
      </svg>
      <div class="health-dial-text">
        <div class="health-dial-score" style="color: {score_color}">{score:.0}</div>
        <div class="health-dial-label">Health Score</div>
      </div>
    </div>
  </div>
</section>

"#,
        radius = radius,
        score_color = score_color,
        circumference = circumference,
        offset = offset,
        score = score
    )
}

fn generate_alerts_section(alerts: &[Alert], max_entries: Option<usize>) -> String {
    let mut html = String::from("<section class=\"card\">\n");
    html.push_str("  <div class=\"card-header\">\n");
    html.push_str("    <h2 class=\"card-title\">Alert Timeline</h2>\n");
    write!(html, "    <span class=\"card-count\">{} alerts</span>\n", alerts.len()).unwrap();
    html.push_str("  </div>\n");
    html.push_str("  <div class=\"alert-timeline\">\n");

    let limit = max_entries.unwrap_or(alerts.len()).min(alerts.len());
    for alert in alerts.iter().take(limit) {
        let severity_class = match alert.severity {
            AlertSeverity::Critical | AlertSeverity::Emergency => "critical",
            AlertSeverity::Warning => "warning",
            _ => "advisory",
        };

        write!(html, r#"    <div class="alert-item {}">
      <span class="alert-time">{}</span>
      <div class="alert-content">
        <div class="alert-title">{}</div>
        <div class="alert-message">{}</div>
      </div>
      <span class="alert-badge {}">{:?}</span>
    </div>
"#,
            severity_class,
            alert.timestamp.format("%H:%M:%S"),
            html_escape(&alert.title),
            html_escape(&alert.message),
            severity_class,
            alert.severity
        ).unwrap();
    }

    html.push_str("  </div>\n");
    html.push_str("</section>\n\n");
    html
}

fn generate_predictions_section(predictions: &[PredictedOutcome]) -> String {
    let mut html = String::from("<section class=\"card\">\n");
    html.push_str("  <div class=\"card-header\">\n");
    html.push_str("    <h2 class=\"card-title\">Predictions</h2>\n");
    write!(html, "    <span class=\"card-count\">{} active</span>\n", predictions.len()).unwrap();
    html.push_str("  </div>\n");

    for prediction in predictions {
        let confidence_pct = (prediction.confidence * 100.0) as u32;
        write!(html, r#"  <div class="prediction-card">
    <div class="prediction-header">
      <span class="prediction-name">{}</span>
      <div class="prediction-confidence">
        <div class="confidence-bar">
          <div class="confidence-fill" style="width: {}%"></div>
        </div>
        <span class="confidence-value">{}%</span>
      </div>
    </div>
    <p class="prediction-description">{}</p>
"#,
            html_escape(&prediction.scenario_name),
            confidence_pct,
            confidence_pct,
            html_escape(&prediction.description)
        ).unwrap();

        if !prediction.mitigation_steps.is_empty() {
            html.push_str("    <div class=\"prediction-actions\">\n");
            html.push_str("      <div class=\"prediction-actions-title\">Recommended Mitigations</div>\n");
            html.push_str("      <ol>\n");
            for step in &prediction.mitigation_steps {
                write!(html, "        <li>{}</li>\n", html_escape(step)).unwrap();
            }
            html.push_str("      </ol>\n");
            html.push_str("    </div>\n");
        }

        html.push_str("  </div>\n");
    }

    html.push_str("</section>\n\n");
    html
}

fn generate_console_section(console_outputs: &[ConsoleOutput], max_entries: Option<usize>) -> String {
    let mut html = String::from("<section class=\"card\">\n");
    html.push_str("  <div class=\"card-header\">\n");
    html.push_str("    <h2 class=\"card-title\">Console Output</h2>\n");
    write!(html, "    <span class=\"card-count\">{} commands</span>\n", console_outputs.len()).unwrap();
    html.push_str("  </div>\n");

    let limit = max_entries.unwrap_or(console_outputs.len()).min(console_outputs.len());
    for output in console_outputs.iter().take(limit) {
        write!(html, r#"  <div class="console-block">
    <div class="console-header">
      <code class="console-command">{}</code>
      <span class="console-meta">{}</span>
    </div>
    <div class="console-body">
      <pre>{}</pre>
    </div>
  </div>
"#,
            html_escape(&output.command),
            output.timestamp.format("%H:%M:%S"),
            html_escape(&output.output)
        ).unwrap();
    }

    html.push_str("</section>\n\n");
    html
}

fn generate_metrics_section(metrics: &[ResourceMetrics], max_entries: Option<usize>) -> String {
    let mut html = String::from("<section class=\"card\">\n");
    html.push_str("  <div class=\"card-header\">\n");
    html.push_str("    <h2 class=\"card-title\">Metrics History</h2>\n");
    write!(html, "    <span class=\"card-count\">{} samples</span>\n", metrics.len()).unwrap();
    html.push_str("  </div>\n");
    html.push_str("  <table class=\"metrics-table\">\n");
    html.push_str("    <thead>\n");
    html.push_str("      <tr>\n");
    html.push_str("        <th>Timestamp</th>\n");
    html.push_str("        <th>CPU MP</th>\n");
    html.push_str("        <th>CPU DP</th>\n");
    html.push_str("        <th>Memory</th>\n");
    html.push_str("        <th>Sessions</th>\n");
    html.push_str("        <th>Buffer</th>\n");
    html.push_str("      </tr>\n");
    html.push_str("    </thead>\n");
    html.push_str("    <tbody>\n");

    let limit = max_entries.unwrap_or(metrics.len()).min(metrics.len());
    for metric in metrics.iter().rev().take(limit) {
        write!(html, r#"      <tr>
        <td>{}</td>
        <td>{:.1}%</td>
        <td>{:.1}%</td>
        <td>{:.1}%</td>
        <td>{}</td>
        <td>{:.1}%</td>
      </tr>
"#,
            metric.timestamp.format("%H:%M:%S"),
            metric.cpu_management,
            metric.cpu_dataplane,
            metric.memory_dataplane,
            format_number(metric.active_sessions),
            metric.packet_buffer_usage
        ).unwrap();
    }

    html.push_str("    </tbody>\n");
    html.push_str("  </table>\n");
    html.push_str("</section>\n\n");
    html
}

fn generate_html_footer(metadata: &EklipseReportMetadata) -> String {
    format!(r#"<footer class="footer">
  <p class="footer-brand">EKLIPSE Monitoring Report</p>
  <p>Session: {} | Generated: {}</p>
  <p>© VERTEX Platform</p>
</footer>
"#,
        html_escape(&metadata.session_id),
        metadata.generated_at.format("%Y-%m-%d %H:%M:%S UTC")
    )
}

// ═══════════════════════════════════════════════════════════════════════════════
// LOG Generator
// ═══════════════════════════════════════════════════════════════════════════════

/// Generate LOG report for EKLIPSE session (PA-DIAG style)
pub fn generate_eklipse_log(context: &EklipseReportContext) -> String {
    let mut log = String::new();

    // Header
    log.push_str(&generate_log_header(&context.metadata));

    // Metric Summary
    if context.config.include_metrics && !context.metrics_history.is_empty() {
        log.push_str(&generate_log_metrics_summary(&context.metrics_history));
    }

    // Alerts
    if context.config.include_alerts && !context.alerts.is_empty() {
        log.push_str(&generate_log_alerts(&context.alerts, context.config.max_entries));
    }

    // Predictions
    if context.config.include_predictions && !context.predictions.is_empty() {
        log.push_str(&generate_log_predictions(&context.predictions));
    }

    // Console Output
    if context.config.include_console && !context.console_outputs.is_empty() {
        log.push_str(&generate_log_console(&context.console_outputs, context.config.max_entries));
    }

    // Footer
    log.push_str(&generate_log_footer(&context.metadata));

    log
}

fn generate_log_header(metadata: &EklipseReportMetadata) -> String {
    let duration = format_duration_hms(metadata.session_duration_seconds);

    format!(r#"════════════════════════════════════════════════════════════════════
 EKLIPSE MONITORING SESSION LOG
════════════════════════════════════════════════════════════════════

 Session ID:       {}
 Firewall Host:    {}
 Model:            {}
 PAN-OS Version:   {}
 Session Start:    {} UTC
 Session Duration: {}
 Report Generated: {} UTC

════════════════════════════════════════════════════════════════════

"#,
        metadata.session_id,
        metadata.firewall_host,
        metadata.firewall_model.as_deref().unwrap_or("N/A"),
        metadata.panos_version.as_deref().unwrap_or("N/A"),
        metadata.session_start.format("%Y-%m-%d %H:%M:%S"),
        duration,
        metadata.generated_at.format("%Y-%m-%d %H:%M:%S")
    )
}

fn generate_log_metrics_summary(metrics: &[ResourceMetrics]) -> String {
    let mut log = String::new();

    log.push_str("────────────────────────────────────────────────────────────────────\n");
    log.push_str(" METRIC SUMMARY\n");
    log.push_str("────────────────────────────────────────────────────────────────────\n\n");

    if let Some(latest) = metrics.last() {
        // Calculate peaks
        let peak_cpu_mp = metrics.iter().map(|m| m.cpu_management).fold(0.0f64, f64::max);
        let peak_cpu_dp = metrics.iter().map(|m| m.cpu_dataplane).fold(0.0f64, f64::max);
        let peak_memory = metrics.iter().map(|m| m.memory_dataplane).fold(0.0f64, f64::max);
        let peak_buffer = metrics.iter().map(|m| m.packet_buffer_usage).fold(0.0f64, f64::max);
        let peak_sessions = metrics.iter().map(|m| m.active_sessions).max().unwrap_or(0);

        write!(log, " CPU Management:   {:.1}%  (peak: {:.1}%)\n", latest.cpu_management, peak_cpu_mp).unwrap();
        write!(log, " CPU Dataplane:    {:.1}%  (peak: {:.1}%)\n", latest.cpu_dataplane, peak_cpu_dp).unwrap();
        write!(log, " Memory:           {:.1}%  (peak: {:.1}%)\n", latest.memory_dataplane, peak_memory).unwrap();
        write!(log, " Packet Buffer:    {:.1}%  (peak: {:.1}%)\n", latest.packet_buffer_usage, peak_buffer).unwrap();
        write!(log, " Sessions:         {} / {} ({}%)\n",
            format_number(latest.active_sessions),
            format_number(latest.max_sessions),
            if latest.max_sessions > 0 { (latest.active_sessions as f64 / latest.max_sessions as f64 * 100.0) as u32 } else { 0 }
        ).unwrap();
        write!(log, " Peak Sessions:    {}\n", format_number(peak_sessions)).unwrap();
        write!(log, " Sample Count:     {}\n", metrics.len()).unwrap();
    }

    log.push_str("\n");
    log
}

fn generate_log_alerts(alerts: &[Alert], max_entries: Option<usize>) -> String {
    let mut log = String::new();

    log.push_str("────────────────────────────────────────────────────────────────────\n");
    log.push_str(" ALERTS\n");
    log.push_str("────────────────────────────────────────────────────────────────────\n\n");

    let limit = max_entries.unwrap_or(alerts.len()).min(alerts.len());
    for alert in alerts.iter().take(limit) {
        let severity_str = match alert.severity {
            AlertSeverity::Emergency => "EMERGENCY",
            AlertSeverity::Critical => "CRITICAL",
            AlertSeverity::Warning => "WARNING",
            AlertSeverity::Advisory => "ADVISORY",
            AlertSeverity::Info => "INFO",
            AlertSeverity::Resolved => "RESOLVED",
        };

        write!(log, "┌──────────────────────────────────────────────────────────────────\n").unwrap();
        write!(log, "│ [{}] {}  {}\n", severity_str, alert.timestamp.format("%H:%M:%S"), alert.title).unwrap();
        write!(log, "├──────────────────────────────────────────────────────────────────\n").unwrap();
        write!(log, "│ Metric:    {}\n", alert.metric).unwrap();
        if let Some(val) = alert.current_value {
            write!(log, "│ Value:     {:.2}\n", val).unwrap();
        }
        if let Some(thresh) = alert.threshold {
            write!(log, "│ Threshold: {:.2}\n", thresh).unwrap();
        }
        write!(log, "│ Message:   {}\n", alert.message).unwrap();
        if let Some(ref action) = alert.recommended_action {
            write!(log, "│ Action:    {}\n", action).unwrap();
        }
        write!(log, "└──────────────────────────────────────────────────────────────────\n\n").unwrap();
    }

    log
}

fn generate_log_predictions(predictions: &[PredictedOutcome]) -> String {
    let mut log = String::new();

    log.push_str("────────────────────────────────────────────────────────────────────\n");
    log.push_str(" PREDICTIONS\n");
    log.push_str("────────────────────────────────────────────────────────────────────\n\n");

    for prediction in predictions {
        write!(log, "┌──────────────────────────────────────────────────────────────────\n").unwrap();
        write!(log, "│ {} [{}]\n", prediction.scenario_name, prediction.scenario_id).unwrap();
        write!(log, "├──────────────────────────────────────────────────────────────────\n").unwrap();
        write!(log, "│ Confidence: {:.0}%\n", prediction.confidence * 100.0).unwrap();
        if let Some(ref tti) = prediction.estimated_time_to_impact {
            write!(log, "│ Time to Impact: {}\n", tti).unwrap();
        }
        write!(log, "│ Description: {}\n", prediction.description).unwrap();
        if !prediction.mitigation_steps.is_empty() {
            write!(log, "│ Mitigations:\n").unwrap();
            for (i, step) in prediction.mitigation_steps.iter().enumerate() {
                write!(log, "│   {}. {}\n", i + 1, step).unwrap();
            }
        }
        write!(log, "└──────────────────────────────────────────────────────────────────\n\n").unwrap();
    }

    log
}

fn generate_log_console(console_outputs: &[ConsoleOutput], max_entries: Option<usize>) -> String {
    let mut log = String::new();

    log.push_str("────────────────────────────────────────────────────────────────────\n");
    log.push_str(" CONSOLE OUTPUT\n");
    log.push_str("────────────────────────────────────────────────────────────────────\n\n");

    let limit = max_entries.unwrap_or(console_outputs.len()).min(console_outputs.len());
    for output in console_outputs.iter().take(limit) {
        write!(log, "┌──────────────────────────────────────────────────────────────────\n").unwrap();
        write!(log, "│ COMMAND: {}\n", output.command).unwrap();
        write!(log, "│ TIME: {}  {}\n",
            output.timestamp.format("%H:%M:%S"),
            if output.is_automated { "(automated)" } else { "" }
        ).unwrap();
        write!(log, "├──────────────────────────────────────────────────────────────────\n").unwrap();
        write!(log, "│ OUTPUT:\n").unwrap();
        for line in output.output.lines() {
            write!(log, "│   {}\n", line).unwrap();
        }
        write!(log, "└──────────────────────────────────────────────────────────────────\n\n").unwrap();
    }

    log
}

fn generate_log_footer(metadata: &EklipseReportMetadata) -> String {
    format!(r#"════════════════════════════════════════════════════════════════════
 END OF EKLIPSE SESSION LOG
 Session: {}
 Generated: {} UTC
════════════════════════════════════════════════════════════════════
"#,
        metadata.session_id,
        metadata.generated_at.format("%Y-%m-%d %H:%M:%S")
    )
}

// ═══════════════════════════════════════════════════════════════════════════════
// Utility Functions
// ═══════════════════════════════════════════════════════════════════════════════

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn get_status_class(value: f64, warning_threshold: f64, critical_threshold: f64) -> &'static str {
    if value >= critical_threshold {
        "critical"
    } else if value >= warning_threshold {
        "warning"
    } else if value >= warning_threshold * 0.8 {
        "good"
    } else {
        "excellent"
    }
}

fn format_duration_hms(seconds: u64) -> String {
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

fn format_number(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1}M", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{:.1}K", n as f64 / 1_000.0)
    } else {
        n.to_string()
    }
}

/// Generate EKLIPSE export filename
pub fn generate_eklipse_filename(format: EklipseExportFormat, host: &str) -> String {
    let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
    let safe_host = host.replace(|c: char| !c.is_alphanumeric() && c != '-', "_");
    let ext = match format {
        EklipseExportFormat::Html => "html",
        EklipseExportFormat::Log => "log",
    };
    format!("eklipse_{}_{}.{}", safe_host, timestamp, ext)
}
