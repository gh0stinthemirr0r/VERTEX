//! OMNNIS Report Export
//!
//! HTML and LOG export functionality for OMNNIS monitoring sessions.
//! Styled after PA-DIAG reports with cyberpunk aesthetics.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt::Write;

// ═══════════════════════════════════════════════════════════════════════════════
// Export Configuration
// ═══════════════════════════════════════════════════════════════════════════════

/// Export format options
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OmnnisExportFormat {
    Html,
    Log,
}

/// Export options for OMNNIS reports
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OmnnisExportOptions {
    /// Include metrics history
    pub include_metrics: bool,
    /// Include warnings
    pub include_warnings: bool,
    /// Include console entries
    pub include_console: bool,
    /// Include baselines
    pub include_baselines: bool,
    /// Include trends
    pub include_trends: bool,
    /// Time range start (optional)
    pub time_range_start: Option<DateTime<Utc>>,
    /// Time range end (optional)
    pub time_range_end: Option<DateTime<Utc>>,
    /// Maximum entries per section
    pub max_entries: Option<usize>,
}

impl Default for OmnnisExportOptions {
    fn default() -> Self {
        Self {
            include_metrics: true,
            include_warnings: true,
            include_console: true,
            include_baselines: true,
            include_trends: true,
            time_range_start: None,
            time_range_end: None,
            max_entries: Some(1000),
        }
    }
}

/// Report metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OmnnisReportMetadata {
    pub session_id: String,
    pub firewall_host: String,
    pub firewall_display_name: String,
    pub firewall_model: Option<String>,
    pub panos_version: Option<String>,
    pub active_scenario: String,
    pub session_start: DateTime<Utc>,
    pub session_duration_seconds: u64,
    pub generated_at: DateTime<Utc>,
}

/// Warning tier for OMNNIS
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OmnnisWarningTier {
    Advisory,
    Warning,
    Critical,
    Emergency,
}

/// Warning entry for OMNNIS export
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OmnnisWarningEntry {
    pub id: String,
    pub tier: OmnnisWarningTier,
    pub title: String,
    pub description: String,
    pub category: String,
    pub trigger_metric: String,
    pub trigger_value: f64,
    pub threshold: Option<f64>,
    pub correlated_metrics: Vec<String>,
    pub recommended_actions: Vec<String>,
    pub raised_at: DateTime<Utc>,
    pub acknowledged: bool,
    pub acknowledged_by: Option<String>,
}

/// Console entry for OMNNIS export
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OmnnisConsoleEntry {
    pub timestamp: DateTime<Utc>,
    pub command: String,
    pub alias: String,
    pub raw_output: String,
    pub duration_ms: u64,
    pub severity: String,
}

/// Metric snapshot for OMNNIS export
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OmnnisMetricSnapshot {
    pub name: String,
    pub category: String,
    pub value: f64,
    pub unit: String,
    pub timestamp: DateTime<Utc>,
    pub trend: Option<String>,
    pub warning_level: Option<String>,
}

/// Baseline data for OMNNIS export
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OmnnisBaseline {
    pub metric_name: String,
    pub mean: f64,
    pub std_dev: f64,
    pub min: f64,
    pub max: f64,
    pub sample_count: usize,
}

/// Trend analysis for OMNNIS export
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OmnnisTrendAnalysis {
    pub metric_name: String,
    pub direction: String,
    pub rate_of_change: f64,
    pub predicted_threshold_breach: Option<DateTime<Utc>>,
    pub confidence: f64,
}

/// Complete report context for OMNNIS export
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OmnnisReportContext {
    pub metadata: OmnnisReportMetadata,
    pub metrics: Vec<OmnnisMetricSnapshot>,
    pub warnings: Vec<OmnnisWarningEntry>,
    pub console_entries: Vec<OmnnisConsoleEntry>,
    pub baselines: Vec<OmnnisBaseline>,
    pub trends: Vec<OmnnisTrendAnalysis>,
    pub config: OmnnisExportOptions,
}

/// Export result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OmnnisExportResult {
    pub format: String,
    pub filename: String,
    pub content: String,
    pub size_bytes: usize,
    pub generated_at: DateTime<Utc>,
}

// ═══════════════════════════════════════════════════════════════════════════════
// HTML Generator
// ═══════════════════════════════════════════════════════════════════════════════

/// Generate HTML report for OMNNIS session
pub fn generate_omnnis_html(context: &OmnnisReportContext) -> String {
    let mut html = String::new();

    // HTML head
    html.push_str(&generate_html_head(&context.metadata));

    // Body start
    html.push_str("<body>\n<div class=\"bg-grid\"></div>\n<div class=\"container\">\n");

    // Header
    html.push_str(&generate_html_header(&context.metadata));

    // Stats grid
    html.push_str(&generate_stats_grid(context));

    // Health dial (if we have metrics)
    if !context.metrics.is_empty() {
        html.push_str(&generate_health_dial(context));
    }

    // Warnings section
    if context.config.include_warnings && !context.warnings.is_empty() {
        html.push_str(&generate_warnings_section(&context.warnings, context.config.max_entries));
    }

    // Trends section
    if context.config.include_trends && !context.trends.is_empty() {
        html.push_str(&generate_trends_section(&context.trends));
    }

    // Baselines section
    if context.config.include_baselines && !context.baselines.is_empty() {
        html.push_str(&generate_baselines_section(&context.baselines));
    }

    // Console outputs section
    if context.config.include_console && !context.console_entries.is_empty() {
        html.push_str(&generate_console_section(&context.console_entries, context.config.max_entries));
    }

    // Metrics history section
    if context.config.include_metrics && !context.metrics.is_empty() {
        html.push_str(&generate_metrics_section(&context.metrics, context.config.max_entries));
    }

    // Footer
    html.push_str(&generate_html_footer(&context.metadata));

    // Close body
    html.push_str("</div>\n</body>\n</html>");

    html
}

fn generate_html_head(metadata: &OmnnisReportMetadata) -> String {
    format!(r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>OMNNIS Session Report - {}</title>
    <meta name="generator" content="OMNNIS Report Generator">
    <link rel="preconnect" href="https://fonts.googleapis.com">
    <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
    <link href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&family=JetBrains+Mono:wght@400;500&family=Orbitron:wght@500;700&display=swap" rel="stylesheet">
    <style>
{}
    </style>
</head>
"#, html_escape(&metadata.firewall_display_name), generate_omnnis_css())
}

fn generate_omnnis_css() -> String {
    r#"
:root {
    --bg-void: #030308;
    --bg-deep: #0a0a12;
    --bg-surface: #12121c;
    --glass-bg: rgba(20, 20, 35, 0.6);
    --glass-border: rgba(255, 255, 255, 0.08);
    --accent-cyan: #00e5ff;
    --accent-violet: #b388ff;
    --accent-magenta: #e040fb;
    --accent-green: #00e676;
    --status-excellent: #00ff9d;
    --status-good: #7cff00;
    --status-warning: #ffd740;
    --status-critical: #ff6e40;
    --status-emergency: #ff1744;
    --tier-advisory: #00e5ff;
    --tier-warning: #ffd740;
    --tier-critical: #ff6e40;
    --tier-emergency: #ff1744;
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
    background: linear-gradient(135deg, rgba(0, 229, 255, 0.1) 0%, rgba(179, 136, 255, 0.1) 50%, rgba(224, 64, 251, 0.1) 100%);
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
    background: linear-gradient(90deg, var(--accent-cyan), var(--accent-violet), var(--accent-magenta), var(--accent-violet), var(--accent-cyan));
    background-size: 300% 100%;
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
    background: linear-gradient(90deg, var(--accent-cyan), var(--accent-violet), var(--accent-magenta));
    background-size: 200% 100%;
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
    animation: brand-shimmer 12s linear infinite;
}

@keyframes brand-shimmer {
    0% { background-position: 100% 50%; }
    100% { background-position: -100% 50%; }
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

.scenario-badge {
    display: inline-block;
    padding: 0.25rem 0.75rem;
    background: rgba(179, 136, 255, 0.2);
    border: 1px solid rgba(179, 136, 255, 0.3);
    border-radius: 100px;
    font-size: 0.75rem;
    font-weight: 600;
    color: var(--accent-violet);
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
.stat-value.emergency { color: var(--status-emergency); }

.stat-label {
    font-size: 0.85rem;
    color: var(--text-secondary);
    margin-top: 0.5rem;
}

.stat-unit {
    font-size: 1rem;
    color: var(--text-muted);
}

.stat-trend {
    font-size: 0.75rem;
    margin-top: 0.25rem;
}

.stat-trend.rising { color: var(--status-critical); }
.stat-trend.falling { color: var(--status-excellent); }
.stat-trend.stable { color: var(--text-muted); }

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

/* Warning Timeline */
.warning-timeline {
    display: flex;
    flex-direction: column;
    gap: 1rem;
}

.warning-item {
    display: flex;
    align-items: flex-start;
    gap: 1rem;
    padding: 1rem;
    background: rgba(0, 0, 0, 0.2);
    border-radius: 8px;
    border-left: 3px solid var(--tier-advisory);
}

.warning-item.emergency { border-left-color: var(--tier-emergency); background: rgba(255, 23, 68, 0.05); }
.warning-item.critical { border-left-color: var(--tier-critical); background: rgba(255, 110, 64, 0.05); }
.warning-item.warning { border-left-color: var(--tier-warning); background: rgba(255, 215, 64, 0.05); }
.warning-item.advisory { border-left-color: var(--tier-advisory); }

.warning-time {
    font-family: 'JetBrains Mono', monospace;
    font-size: 0.75rem;
    color: var(--text-muted);
    white-space: nowrap;
}

.warning-content {
    flex: 1;
}

.warning-title {
    font-weight: 600;
    margin-bottom: 0.25rem;
}

.warning-description {
    font-size: 0.9rem;
    color: var(--text-secondary);
    margin-bottom: 0.5rem;
}

.warning-actions {
    font-size: 0.8rem;
    color: var(--accent-cyan);
}

.warning-badge {
    display: inline-block;
    padding: 0.25rem 0.75rem;
    border-radius: 100px;
    font-size: 0.7rem;
    font-weight: 600;
    text-transform: uppercase;
}

.warning-badge.emergency {
    background: rgba(255, 23, 68, 0.2);
    color: var(--tier-emergency);
    border: 1px solid rgba(255, 23, 68, 0.3);
}

.warning-badge.critical {
    background: rgba(255, 110, 64, 0.2);
    color: var(--tier-critical);
    border: 1px solid rgba(255, 110, 64, 0.3);
}

.warning-badge.warning {
    background: rgba(255, 215, 64, 0.2);
    color: var(--tier-warning);
    border: 1px solid rgba(255, 215, 64, 0.3);
}

.warning-badge.advisory {
    background: rgba(0, 229, 255, 0.2);
    color: var(--tier-advisory);
    border: 1px solid rgba(0, 229, 255, 0.3);
}

/* Trends */
.trend-card {
    background: rgba(0, 0, 0, 0.2);
    border-radius: 12px;
    padding: 1.5rem;
    margin-bottom: 1rem;
    border-left: 4px solid var(--accent-violet);
}

.trend-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 1rem;
}

.trend-name {
    font-weight: 600;
    font-size: 1.1rem;
}

.trend-direction {
    display: flex;
    align-items: center;
    gap: 0.5rem;
}

.trend-arrow {
    font-size: 1.5rem;
}

.trend-arrow.rising { color: var(--status-critical); }
.trend-arrow.falling { color: var(--status-excellent); }
.trend-arrow.stable { color: var(--text-muted); }
.trend-arrow.volatile { color: var(--status-warning); }

.trend-rate {
    font-family: 'JetBrains Mono', monospace;
    font-size: 0.85rem;
}

.trend-prediction {
    font-size: 0.9rem;
    color: var(--text-secondary);
}

.trend-confidence {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin-top: 0.5rem;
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

/* Baselines */
.baseline-grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(250px, 1fr));
    gap: 1rem;
}

.baseline-item {
    background: rgba(0, 0, 0, 0.2);
    border-radius: 8px;
    padding: 1rem;
}

.baseline-name {
    font-weight: 600;
    margin-bottom: 0.5rem;
    color: var(--accent-cyan);
}

.baseline-stats {
    display: grid;
    grid-template-columns: repeat(2, 1fr);
    gap: 0.5rem;
    font-size: 0.85rem;
}

.baseline-stat {
    display: flex;
    justify-content: space-between;
}

.baseline-stat-label {
    color: var(--text-muted);
}

.baseline-stat-value {
    font-family: 'JetBrains Mono', monospace;
}

/* Console Output */
.console-block {
    margin-bottom: 1rem;
}

.console-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    background: linear-gradient(135deg, rgba(0, 229, 255, 0.15) 0%, rgba(179, 136, 255, 0.1) 100%);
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
    background: linear-gradient(90deg, var(--accent-cyan), var(--accent-violet));
    -webkit-background-clip: text;
    -webkit-text-fill-color: transparent;
    background-clip: text;
    margin-bottom: 0.5rem;
}

/* Racing light animation */
.racing-light {
    position: fixed;
    bottom: 0;
    left: 0;
    right: 0;
    height: 3px;
    background: linear-gradient(90deg,
        transparent 0%,
        var(--accent-cyan) 15%,
        var(--accent-violet) 35%,
        var(--accent-magenta) 50%,
        var(--accent-violet) 65%,
        var(--accent-cyan) 85%,
        transparent 100%
    );
    background-size: 200% 100%;
    animation: racing 2.5s linear infinite;
    opacity: 0.8;
}

@keyframes racing {
    0% { background-position: 200% 0; }
    100% { background-position: -200% 0; }
}

/* Print styles */
@media print {
    body { background: white; color: black; }
    .bg-grid, .racing-light { display: none; }
    .card { background: white; border: 1px solid #e5e7eb; }
}
"#.to_string()
}

fn generate_html_header(metadata: &OmnnisReportMetadata) -> String {
    let mut html = String::from("<header class=\"header\">\n");

    html.push_str("  <div class=\"header-brand\">\n");
    html.push_str("    <span class=\"header-logo\">OMNNIS</span>\n");
    html.push_str("    <span class=\"header-subtitle\">Predictive Firewall Intelligence Report</span>\n");
    html.push_str("  </div>\n");

    html.push_str("  <div class=\"header-meta\">\n");

    write!(html, r#"    <div class="meta-item">
      <span class="meta-label">Session ID</span>
      <span class="meta-value">{}</span>
    </div>
"#, html_escape(&metadata.session_id)).unwrap();

    write!(html, r#"    <div class="meta-item">
      <span class="meta-label">Target</span>
      <span class="meta-value">{}</span>
    </div>
"#, html_escape(&metadata.firewall_display_name)).unwrap();

    write!(html, r#"    <div class="meta-item">
      <span class="meta-label">Host</span>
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
      <span class="meta-label">Active Scenario</span>
      <span class="scenario-badge">{}</span>
    </div>
"#, html_escape(&metadata.active_scenario)).unwrap();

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

fn generate_stats_grid(context: &OmnnisReportContext) -> String {
    let mut html = String::from("<section class=\"stats-grid\">\n");

    // Warning counts by tier
    let emergency_count = context.warnings.iter().filter(|w| w.tier == OmnnisWarningTier::Emergency).count();
    let critical_count = context.warnings.iter().filter(|w| w.tier == OmnnisWarningTier::Critical).count();
    let warning_count = context.warnings.iter().filter(|w| w.tier == OmnnisWarningTier::Warning).count();
    let advisory_count = context.warnings.iter().filter(|w| w.tier == OmnnisWarningTier::Advisory).count();

    // Emergency warnings
    let emergency_class = if emergency_count > 0 { "emergency" } else { "excellent" };
    write!(html, r#"  <div class="stat-tile">
    <div class="stat-value {}">{}</div>
    <div class="stat-label">Emergency Warnings</div>
  </div>
"#, emergency_class, emergency_count).unwrap();

    // Critical warnings
    let critical_class = if critical_count > 0 { "critical" } else { "excellent" };
    write!(html, r#"  <div class="stat-tile">
    <div class="stat-value {}">{}</div>
    <div class="stat-label">Critical Warnings</div>
  </div>
"#, critical_class, critical_count).unwrap();

    // Warning tier
    let warning_class = if warning_count > 0 { "warning" } else { "excellent" };
    write!(html, r#"  <div class="stat-tile">
    <div class="stat-value {}">{}</div>
    <div class="stat-label">Warnings</div>
  </div>
"#, warning_class, warning_count).unwrap();

    // Advisory tier
    write!(html, r#"  <div class="stat-tile">
    <div class="stat-value">{}</div>
    <div class="stat-label">Advisories</div>
  </div>
"#, advisory_count).unwrap();

    // Total metrics collected
    write!(html, r#"  <div class="stat-tile">
    <div class="stat-value">{}</div>
    <div class="stat-label">Metrics Collected</div>
  </div>
"#, context.metrics.len()).unwrap();

    // Console commands
    write!(html, r#"  <div class="stat-tile">
    <div class="stat-value">{}</div>
    <div class="stat-label">Commands Executed</div>
  </div>
"#, context.console_entries.len()).unwrap();

    // Active trends
    write!(html, r#"  <div class="stat-tile">
    <div class="stat-value">{}</div>
    <div class="stat-label">Active Trends</div>
  </div>
"#, context.trends.len()).unwrap();

    // Baselines
    write!(html, r#"  <div class="stat-tile">
    <div class="stat-value">{}</div>
    <div class="stat-label">Baselines</div>
  </div>
"#, context.baselines.len()).unwrap();

    html.push_str("</section>\n\n");
    html
}

fn generate_health_dial(context: &OmnnisReportContext) -> String {
    // Calculate health score based on warnings
    let emergency_weight = 40;
    let critical_weight = 25;
    let warning_weight = 10;
    let advisory_weight = 3;

    let emergency_count = context.warnings.iter().filter(|w| w.tier == OmnnisWarningTier::Emergency && !w.acknowledged).count();
    let critical_count = context.warnings.iter().filter(|w| w.tier == OmnnisWarningTier::Critical && !w.acknowledged).count();
    let warning_count = context.warnings.iter().filter(|w| w.tier == OmnnisWarningTier::Warning && !w.acknowledged).count();
    let advisory_count = context.warnings.iter().filter(|w| w.tier == OmnnisWarningTier::Advisory && !w.acknowledged).count();

    let penalty = (emergency_count * emergency_weight +
                   critical_count * critical_weight +
                   warning_count * warning_weight +
                   advisory_count * advisory_weight) as f64;

    let score = (100.0 - penalty).max(0.0);

    let score_color = if score >= 80.0 {
        "var(--status-excellent)"
    } else if score >= 60.0 {
        "var(--status-good)"
    } else if score >= 40.0 {
        "var(--status-warning)"
    } else if score >= 20.0 {
        "var(--status-critical)"
    } else {
        "var(--status-emergency)"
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

fn generate_warnings_section(warnings: &[OmnnisWarningEntry], max_entries: Option<usize>) -> String {
    let mut html = String::from("<section class=\"card\">\n");
    html.push_str("  <div class=\"card-header\">\n");
    html.push_str("    <h2 class=\"card-title\">Early Warning Timeline</h2>\n");
    write!(html, "    <span class=\"card-count\">{} warnings</span>\n", warnings.len()).unwrap();
    html.push_str("  </div>\n");
    html.push_str("  <div class=\"warning-timeline\">\n");

    let limit = max_entries.unwrap_or(warnings.len()).min(warnings.len());
    for warning in warnings.iter().take(limit) {
        let tier_class = match warning.tier {
            OmnnisWarningTier::Emergency => "emergency",
            OmnnisWarningTier::Critical => "critical",
            OmnnisWarningTier::Warning => "warning",
            OmnnisWarningTier::Advisory => "advisory",
        };

        let tier_str = match warning.tier {
            OmnnisWarningTier::Emergency => "EMERGENCY",
            OmnnisWarningTier::Critical => "CRITICAL",
            OmnnisWarningTier::Warning => "WARNING",
            OmnnisWarningTier::Advisory => "ADVISORY",
        };

        write!(html, r#"    <div class="warning-item {}">
      <span class="warning-time">{}</span>
      <div class="warning-content">
        <div class="warning-title">{}</div>
        <div class="warning-description">{}</div>
"#,
            tier_class,
            warning.raised_at.format("%H:%M:%S"),
            html_escape(&warning.title),
            html_escape(&warning.description)
        ).unwrap();

        if !warning.recommended_actions.is_empty() {
            write!(html, "        <div class=\"warning-actions\">Actions: {}</div>\n",
                html_escape(&warning.recommended_actions.join(", "))
            ).unwrap();
        }

        write!(html, r#"      </div>
      <span class="warning-badge {}">{}</span>
    </div>
"#, tier_class, tier_str).unwrap();
    }

    html.push_str("  </div>\n");
    html.push_str("</section>\n\n");
    html
}

fn generate_trends_section(trends: &[OmnnisTrendAnalysis]) -> String {
    let mut html = String::from("<section class=\"card\">\n");
    html.push_str("  <div class=\"card-header\">\n");
    html.push_str("    <h2 class=\"card-title\">Trend Analysis</h2>\n");
    write!(html, "    <span class=\"card-count\">{} active</span>\n", trends.len()).unwrap();
    html.push_str("  </div>\n");

    for trend in trends {
        let arrow = match trend.direction.as_str() {
            "rising" => ("↑", "rising"),
            "falling" => ("↓", "falling"),
            "volatile" => ("↕", "volatile"),
            _ => ("→", "stable"),
        };

        let confidence_pct = (trend.confidence * 100.0) as u32;

        write!(html, r#"  <div class="trend-card">
    <div class="trend-header">
      <span class="trend-name">{}</span>
      <div class="trend-direction">
        <span class="trend-arrow {}">{}</span>
        <span class="trend-rate">{:+.2}/min</span>
      </div>
    </div>
"#,
            html_escape(&trend.metric_name),
            arrow.1,
            arrow.0,
            trend.rate_of_change
        ).unwrap();

        if let Some(ref breach_time) = trend.predicted_threshold_breach {
            write!(html, "    <p class=\"trend-prediction\">Predicted threshold breach: {}</p>\n",
                breach_time.format("%Y-%m-%d %H:%M:%S UTC")
            ).unwrap();
        }

        write!(html, r#"    <div class="trend-confidence">
      <div class="confidence-bar">
        <div class="confidence-fill" style="width: {}%"></div>
      </div>
      <span class="confidence-value">{}% confidence</span>
    </div>
  </div>
"#, confidence_pct, confidence_pct).unwrap();
    }

    html.push_str("</section>\n\n");
    html
}

fn generate_baselines_section(baselines: &[OmnnisBaseline]) -> String {
    let mut html = String::from("<section class=\"card\">\n");
    html.push_str("  <div class=\"card-header\">\n");
    html.push_str("    <h2 class=\"card-title\">Baseline Analysis</h2>\n");
    write!(html, "    <span class=\"card-count\">{} metrics</span>\n", baselines.len()).unwrap();
    html.push_str("  </div>\n");
    html.push_str("  <div class=\"baseline-grid\">\n");

    for baseline in baselines {
        write!(html, r#"    <div class="baseline-item">
      <div class="baseline-name">{}</div>
      <div class="baseline-stats">
        <div class="baseline-stat">
          <span class="baseline-stat-label">Mean:</span>
          <span class="baseline-stat-value">{:.2}</span>
        </div>
        <div class="baseline-stat">
          <span class="baseline-stat-label">Std Dev:</span>
          <span class="baseline-stat-value">{:.2}</span>
        </div>
        <div class="baseline-stat">
          <span class="baseline-stat-label">Min:</span>
          <span class="baseline-stat-value">{:.2}</span>
        </div>
        <div class="baseline-stat">
          <span class="baseline-stat-label">Max:</span>
          <span class="baseline-stat-value">{:.2}</span>
        </div>
        <div class="baseline-stat">
          <span class="baseline-stat-label">Samples:</span>
          <span class="baseline-stat-value">{}</span>
        </div>
      </div>
    </div>
"#,
            html_escape(&baseline.metric_name),
            baseline.mean,
            baseline.std_dev,
            baseline.min,
            baseline.max,
            baseline.sample_count
        ).unwrap();
    }

    html.push_str("  </div>\n");
    html.push_str("</section>\n\n");
    html
}

fn generate_console_section(console_entries: &[OmnnisConsoleEntry], max_entries: Option<usize>) -> String {
    let mut html = String::from("<section class=\"card\">\n");
    html.push_str("  <div class=\"card-header\">\n");
    html.push_str("    <h2 class=\"card-title\">Console Output</h2>\n");
    write!(html, "    <span class=\"card-count\">{} commands</span>\n", console_entries.len()).unwrap();
    html.push_str("  </div>\n");

    let limit = max_entries.unwrap_or(console_entries.len()).min(console_entries.len());
    for entry in console_entries.iter().take(limit) {
        write!(html, r#"  <div class="console-block">
    <div class="console-header">
      <code class="console-command">{}</code>
      <span class="console-meta">{} | {}ms</span>
    </div>
    <div class="console-body">
      <pre>{}</pre>
    </div>
  </div>
"#,
            html_escape(&entry.command),
            entry.timestamp.format("%H:%M:%S"),
            entry.duration_ms,
            html_escape(&entry.raw_output)
        ).unwrap();
    }

    html.push_str("</section>\n\n");
    html
}

fn generate_metrics_section(metrics: &[OmnnisMetricSnapshot], max_entries: Option<usize>) -> String {
    let mut html = String::from("<section class=\"card\">\n");
    html.push_str("  <div class=\"card-header\">\n");
    html.push_str("    <h2 class=\"card-title\">Metrics History</h2>\n");
    write!(html, "    <span class=\"card-count\">{} samples</span>\n", metrics.len()).unwrap();
    html.push_str("  </div>\n");
    html.push_str("  <table class=\"metrics-table\">\n");
    html.push_str("    <thead>\n");
    html.push_str("      <tr>\n");
    html.push_str("        <th>Timestamp</th>\n");
    html.push_str("        <th>Metric</th>\n");
    html.push_str("        <th>Category</th>\n");
    html.push_str("        <th>Value</th>\n");
    html.push_str("        <th>Trend</th>\n");
    html.push_str("        <th>Status</th>\n");
    html.push_str("      </tr>\n");
    html.push_str("    </thead>\n");
    html.push_str("    <tbody>\n");

    let limit = max_entries.unwrap_or(metrics.len()).min(metrics.len());
    for metric in metrics.iter().rev().take(limit) {
        let trend_display = metric.trend.as_deref().unwrap_or("-");
        let status_display = metric.warning_level.as_deref().unwrap_or("normal");

        write!(html, r#"      <tr>
        <td>{}</td>
        <td>{}</td>
        <td>{}</td>
        <td>{:.2} {}</td>
        <td>{}</td>
        <td>{}</td>
      </tr>
"#,
            metric.timestamp.format("%H:%M:%S"),
            html_escape(&metric.name),
            html_escape(&metric.category),
            metric.value,
            html_escape(&metric.unit),
            trend_display,
            status_display
        ).unwrap();
    }

    html.push_str("    </tbody>\n");
    html.push_str("  </table>\n");
    html.push_str("</section>\n\n");
    html
}

fn generate_html_footer(metadata: &OmnnisReportMetadata) -> String {
    format!(r#"<footer class="footer">
  <p class="footer-brand">OMNNIS Predictive Intelligence Report</p>
  <p>Session: {} | Generated: {}</p>
  <p>© VERTEX Platform</p>
</footer>
<div class="racing-light"></div>
"#,
        html_escape(&metadata.session_id),
        metadata.generated_at.format("%Y-%m-%d %H:%M:%S UTC")
    )
}

// ═══════════════════════════════════════════════════════════════════════════════
// LOG Generator
// ═══════════════════════════════════════════════════════════════════════════════

/// Generate LOG report for OMNNIS session (PA-DIAG style)
pub fn generate_omnnis_log(context: &OmnnisReportContext) -> String {
    let mut log = String::new();

    // Header
    log.push_str(&generate_log_header(&context.metadata));

    // Warning Summary
    if context.config.include_warnings && !context.warnings.is_empty() {
        log.push_str(&generate_log_warnings(&context.warnings, context.config.max_entries));
    }

    // Trend Summary
    if context.config.include_trends && !context.trends.is_empty() {
        log.push_str(&generate_log_trends(&context.trends));
    }

    // Baseline Summary
    if context.config.include_baselines && !context.baselines.is_empty() {
        log.push_str(&generate_log_baselines(&context.baselines));
    }

    // Console Output
    if context.config.include_console && !context.console_entries.is_empty() {
        log.push_str(&generate_log_console(&context.console_entries, context.config.max_entries));
    }

    // Metrics Summary
    if context.config.include_metrics && !context.metrics.is_empty() {
        log.push_str(&generate_log_metrics(&context.metrics, context.config.max_entries));
    }

    // Footer
    log.push_str(&generate_log_footer(&context.metadata));

    log
}

fn generate_log_header(metadata: &OmnnisReportMetadata) -> String {
    let duration = format_duration_hms(metadata.session_duration_seconds);

    format!(r#"════════════════════════════════════════════════════════════════════
 OMNNIS PREDICTIVE INTELLIGENCE SESSION LOG
════════════════════════════════════════════════════════════════════

 Session ID:       {}
 Target:           {}
 Firewall Host:    {}
 Model:            {}
 PAN-OS Version:   {}
 Active Scenario:  {}
 Session Start:    {} UTC
 Session Duration: {}
 Report Generated: {} UTC

════════════════════════════════════════════════════════════════════

"#,
        metadata.session_id,
        metadata.firewall_display_name,
        metadata.firewall_host,
        metadata.firewall_model.as_deref().unwrap_or("N/A"),
        metadata.panos_version.as_deref().unwrap_or("N/A"),
        metadata.active_scenario,
        metadata.session_start.format("%Y-%m-%d %H:%M:%S"),
        duration,
        metadata.generated_at.format("%Y-%m-%d %H:%M:%S")
    )
}

fn generate_log_warnings(warnings: &[OmnnisWarningEntry], max_entries: Option<usize>) -> String {
    let mut log = String::new();

    log.push_str("────────────────────────────────────────────────────────────────────\n");
    log.push_str(" EARLY WARNINGS\n");
    log.push_str("────────────────────────────────────────────────────────────────────\n\n");

    // Summary counts
    let emergency_count = warnings.iter().filter(|w| w.tier == OmnnisWarningTier::Emergency).count();
    let critical_count = warnings.iter().filter(|w| w.tier == OmnnisWarningTier::Critical).count();
    let warning_count = warnings.iter().filter(|w| w.tier == OmnnisWarningTier::Warning).count();
    let advisory_count = warnings.iter().filter(|w| w.tier == OmnnisWarningTier::Advisory).count();

    write!(log, " Summary: {} Emergency | {} Critical | {} Warning | {} Advisory\n\n",
        emergency_count, critical_count, warning_count, advisory_count).unwrap();

    let limit = max_entries.unwrap_or(warnings.len()).min(warnings.len());
    for warning in warnings.iter().take(limit) {
        let tier_str = match warning.tier {
            OmnnisWarningTier::Emergency => "EMERGENCY",
            OmnnisWarningTier::Critical => "CRITICAL",
            OmnnisWarningTier::Warning => "WARNING",
            OmnnisWarningTier::Advisory => "ADVISORY",
        };

        write!(log, "┌──────────────────────────────────────────────────────────────────\n").unwrap();
        write!(log, "│ [{}] {}  {}\n", tier_str, warning.raised_at.format("%H:%M:%S"), warning.title).unwrap();
        write!(log, "├──────────────────────────────────────────────────────────────────\n").unwrap();
        write!(log, "│ Category:  {}\n", warning.category).unwrap();
        write!(log, "│ Trigger:   {} = {:.2}\n", warning.trigger_metric, warning.trigger_value).unwrap();
        if let Some(thresh) = warning.threshold {
            write!(log, "│ Threshold: {:.2}\n", thresh).unwrap();
        }
        write!(log, "│ Message:   {}\n", warning.description).unwrap();
        if !warning.correlated_metrics.is_empty() {
            write!(log, "│ Correlated: {}\n", warning.correlated_metrics.join(", ")).unwrap();
        }
        if !warning.recommended_actions.is_empty() {
            write!(log, "│ Actions:\n").unwrap();
            for (i, action) in warning.recommended_actions.iter().enumerate() {
                write!(log, "│   {}. {}\n", i + 1, action).unwrap();
            }
        }
        if warning.acknowledged {
            write!(log, "│ Status: Acknowledged by {}\n",
                warning.acknowledged_by.as_deref().unwrap_or("unknown")).unwrap();
        }
        write!(log, "└──────────────────────────────────────────────────────────────────\n\n").unwrap();
    }

    log
}

fn generate_log_trends(trends: &[OmnnisTrendAnalysis]) -> String {
    let mut log = String::new();

    log.push_str("────────────────────────────────────────────────────────────────────\n");
    log.push_str(" TREND ANALYSIS\n");
    log.push_str("────────────────────────────────────────────────────────────────────\n\n");

    for trend in trends {
        let direction_symbol = match trend.direction.as_str() {
            "rising" => "↑",
            "falling" => "↓",
            "volatile" => "↕",
            _ => "→",
        };

        write!(log, "┌──────────────────────────────────────────────────────────────────\n").unwrap();
        write!(log, "│ {} {} ({})\n", direction_symbol, trend.metric_name, trend.direction).unwrap();
        write!(log, "├──────────────────────────────────────────────────────────────────\n").unwrap();
        write!(log, "│ Rate of Change: {:+.4}/min\n", trend.rate_of_change).unwrap();
        write!(log, "│ Confidence:     {:.0}%\n", trend.confidence * 100.0).unwrap();
        if let Some(ref breach_time) = trend.predicted_threshold_breach {
            write!(log, "│ Predicted Breach: {} UTC\n", breach_time.format("%Y-%m-%d %H:%M:%S")).unwrap();
        }
        write!(log, "└──────────────────────────────────────────────────────────────────\n\n").unwrap();
    }

    log
}

fn generate_log_baselines(baselines: &[OmnnisBaseline]) -> String {
    let mut log = String::new();

    log.push_str("────────────────────────────────────────────────────────────────────\n");
    log.push_str(" BASELINE ANALYSIS\n");
    log.push_str("────────────────────────────────────────────────────────────────────\n\n");

    // Table header
    write!(log, " {:<25} {:>10} {:>10} {:>10} {:>10} {:>8}\n",
        "METRIC", "MEAN", "STD DEV", "MIN", "MAX", "SAMPLES").unwrap();
    log.push_str(" ─────────────────────────────────────────────────────────────────────\n");

    for baseline in baselines {
        write!(log, " {:<25} {:>10.2} {:>10.2} {:>10.2} {:>10.2} {:>8}\n",
            truncate_string(&baseline.metric_name, 25),
            baseline.mean,
            baseline.std_dev,
            baseline.min,
            baseline.max,
            baseline.sample_count
        ).unwrap();
    }

    log.push_str("\n");
    log
}

fn generate_log_console(console_entries: &[OmnnisConsoleEntry], max_entries: Option<usize>) -> String {
    let mut log = String::new();

    log.push_str("────────────────────────────────────────────────────────────────────\n");
    log.push_str(" CONSOLE OUTPUT\n");
    log.push_str("────────────────────────────────────────────────────────────────────\n\n");

    let limit = max_entries.unwrap_or(console_entries.len()).min(console_entries.len());
    for entry in console_entries.iter().take(limit) {
        write!(log, "┌──────────────────────────────────────────────────────────────────\n").unwrap();
        write!(log, "│ COMMAND: {}\n", entry.command).unwrap();
        write!(log, "│ TIME: {}  DURATION: {}ms  STATUS: {}\n",
            entry.timestamp.format("%H:%M:%S"),
            entry.duration_ms,
            entry.severity.to_uppercase()
        ).unwrap();
        write!(log, "├──────────────────────────────────────────────────────────────────\n").unwrap();
        write!(log, "│ OUTPUT:\n").unwrap();
        for line in entry.raw_output.lines() {
            write!(log, "│   {}\n", line).unwrap();
        }
        write!(log, "└──────────────────────────────────────────────────────────────────\n\n").unwrap();
    }

    log
}

fn generate_log_metrics(metrics: &[OmnnisMetricSnapshot], max_entries: Option<usize>) -> String {
    let mut log = String::new();

    log.push_str("────────────────────────────────────────────────────────────────────\n");
    log.push_str(" METRICS HISTORY\n");
    log.push_str("────────────────────────────────────────────────────────────────────\n\n");

    // Table header
    write!(log, " {:<10} {:<20} {:<12} {:>12} {:<8} {:<8}\n",
        "TIME", "METRIC", "CATEGORY", "VALUE", "TREND", "STATUS").unwrap();
    log.push_str(" ─────────────────────────────────────────────────────────────────────\n");

    let limit = max_entries.unwrap_or(metrics.len()).min(metrics.len());
    for metric in metrics.iter().rev().take(limit) {
        let trend_display = metric.trend.as_deref().unwrap_or("-");
        let status_display = metric.warning_level.as_deref().unwrap_or("normal");

        write!(log, " {:<10} {:<20} {:<12} {:>10.2} {} {:<8} {:<8}\n",
            metric.timestamp.format("%H:%M:%S"),
            truncate_string(&metric.name, 20),
            truncate_string(&metric.category, 12),
            metric.value,
            truncate_string(&metric.unit, 4),
            trend_display,
            status_display
        ).unwrap();
    }

    log.push_str("\n");
    log
}

fn generate_log_footer(metadata: &OmnnisReportMetadata) -> String {
    format!(r#"════════════════════════════════════════════════════════════════════
 END OF OMNNIS SESSION LOG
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

fn truncate_string(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        format!("{}…", &s[..max_len - 1])
    }
}

/// Generate OMNNIS export filename
pub fn generate_omnnis_filename(format: OmnnisExportFormat, host: &str) -> String {
    let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
    let safe_host = host.replace(|c: char| !c.is_alphanumeric() && c != '-', "_");
    let ext = match format {
        OmnnisExportFormat::Html => "html",
        OmnnisExportFormat::Log => "log",
    };
    format!("omnnis_{}_{}.{}", safe_host, timestamp, ext)
}
