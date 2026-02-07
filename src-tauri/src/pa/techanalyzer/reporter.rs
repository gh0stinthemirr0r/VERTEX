// ═══════════════════════════════════════════════════════════════════════════════
// Tech Analyzer Reporter - Beautiful Multi-Format Report Generation
// CNTRL Platform - Enterprise Tech Support File Analysis
// ═══════════════════════════════════════════════════════════════════════════════

use chrono::Utc;
use serde_json;

use super::models::*;
use super::cli_parser::CliParsedData;
use super::TechAnalyzerError;

/// Tech Report Generator - Generates beautiful reports in multiple formats
pub struct TechReportGenerator {
    include_raw_data: bool,
}

impl TechReportGenerator {
    pub fn new() -> Self {
        Self {
            include_raw_data: false,
        }
    }

    pub fn with_raw_data(mut self, include: bool) -> Self {
        self.include_raw_data = include;
        self
    }

    /// Generate report in specified format
    pub fn generate(&self, results: &AnalysisResults, format: ReportFormat) -> Result<Vec<u8>, TechAnalyzerError> {
        match format {
            ReportFormat::Html => self.generate_html(results),
            ReportFormat::Csv => self.generate_csv(results),
            ReportFormat::Xlsx => self.generate_xlsx(results),
            ReportFormat::Pdf => self.generate_pdf(results),
        }
    }

    // ═══════════════════════════════════════════════════════════════════════════
    // BEAUTIFUL HTML REPORT
    // ═══════════════════════════════════════════════════════════════════════════

    fn generate_html(&self, results: &AnalysisResults) -> Result<Vec<u8>, TechAnalyzerError> {
        let summary = self.create_summary(results);
        let score = results.score.as_ref();
        let cli = &results.cli_data;

        let mut html = String::new();

        // Beautiful HTML with modern dark theme
        html.push_str(r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Tech Analyzer Report - CNTRL Platform</title>
    <style>
        @import url('https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&family=JetBrains+Mono&display=swap');

        :root {
            --bg-primary: #0a0f1a;
            --bg-secondary: #111827;
            --bg-card: #1a2332;
            --bg-card-hover: #1f2937;
            --border-subtle: rgba(255,255,255,0.08);
            --text-primary: #f9fafb;
            --text-secondary: #9ca3af;
            --text-muted: #6b7280;
            --neon-cyan: #00e5ff;
            --neon-violet: #8b5cf6;
            --neon-green: #00ff88;
            --neon-orange: #ff6b00;
            --neon-red: #ff0040;
            --neon-yellow: #ffcc00;
            --gradient-primary: linear-gradient(135deg, #00e5ff, #8b5cf6);
            --severity-critical: #ff0040;
            --severity-high: #ff6b00;
            --severity-medium: #ffcc00;
            --severity-low: #00d4ff;
            --severity-info: #00ff88;
        }

        * { margin: 0; padding: 0; box-sizing: border-box; }

        body {
            font-family: 'Inter', -apple-system, BlinkMacSystemFont, sans-serif;
            background: var(--bg-primary);
            color: var(--text-primary);
            line-height: 1.6;
            min-height: 100vh;
        }

        .container { max-width: 1400px; margin: 0 auto; padding: 2rem; }

        /* Header */
        .report-header {
            text-align: center;
            padding: 3rem 2rem;
            background: linear-gradient(180deg, rgba(0,229,255,0.1) 0%, transparent 100%);
            border-bottom: 1px solid var(--border-subtle);
            margin-bottom: 2rem;
        }

        .report-header h1 {
            font-size: 2.5rem;
            font-weight: 700;
            background: var(--gradient-primary);
            -webkit-background-clip: text;
            -webkit-text-fill-color: transparent;
            background-clip: text;
            margin-bottom: 0.5rem;
            letter-spacing: -0.02em;
        }

        .report-header .subtitle {
            color: var(--text-secondary);
            font-size: 1rem;
        }

        .report-header .meta {
            display: flex;
            justify-content: center;
            gap: 2rem;
            margin-top: 1.5rem;
            flex-wrap: wrap;
        }

        .report-header .meta-item {
            display: flex;
            align-items: center;
            gap: 0.5rem;
            color: var(--text-muted);
            font-size: 0.875rem;
        }

        .report-header .meta-item span {
            color: var(--text-primary);
        }

        /* Score Hero Section */
        .score-hero {
            display: grid;
            grid-template-columns: 300px 1fr;
            gap: 2rem;
            margin-bottom: 3rem;
            padding: 2rem;
            background: var(--bg-card);
            border: 1px solid var(--border-subtle);
            border-radius: 16px;
        }

        .score-main {
            display: flex;
            flex-direction: column;
            align-items: center;
            justify-content: center;
            text-align: center;
            padding: 2rem;
            background: linear-gradient(135deg, rgba(0,229,255,0.1), rgba(139,92,246,0.1));
            border-radius: 12px;
        }

        .score-main .grade {
            font-size: 5rem;
            font-weight: 700;
            line-height: 1;
        }

        .score-main .grade.grade-a { color: var(--neon-green); text-shadow: 0 0 40px rgba(0,255,136,0.4); }
        .score-main .grade.grade-b { color: var(--neon-cyan); text-shadow: 0 0 40px rgba(0,229,255,0.4); }
        .score-main .grade.grade-c { color: var(--neon-yellow); text-shadow: 0 0 40px rgba(255,204,0,0.4); }
        .score-main .grade.grade-d { color: var(--neon-orange); text-shadow: 0 0 40px rgba(255,107,0,0.4); }
        .score-main .grade.grade-f { color: var(--neon-red); text-shadow: 0 0 40px rgba(255,0,64,0.4); }

        .score-main .score-value {
            font-size: 1.5rem;
            font-weight: 600;
            color: var(--text-secondary);
            margin-top: 0.5rem;
        }

        .score-main .score-label {
            font-size: 0.875rem;
            color: var(--text-muted);
            text-transform: uppercase;
            letter-spacing: 0.1em;
            margin-top: 0.5rem;
        }

        .score-dimensions {
            display: grid;
            grid-template-columns: repeat(2, 1fr);
            gap: 1.5rem;
        }

        .score-dim {
            padding: 1.25rem;
            background: var(--bg-secondary);
            border-radius: 12px;
            border: 1px solid var(--border-subtle);
        }

        .score-dim .label {
            font-size: 0.75rem;
            color: var(--text-muted);
            text-transform: uppercase;
            letter-spacing: 0.05em;
            margin-bottom: 0.5rem;
        }

        .score-dim .value {
            font-size: 2rem;
            font-weight: 700;
            margin-bottom: 0.75rem;
        }

        .score-dim.health .value { color: var(--neon-green); }
        .score-dim.security .value { color: var(--neon-violet); }
        .score-dim.compliance .value { color: var(--neon-cyan); }
        .score-dim.utilization .value { color: var(--neon-orange); }

        .score-bar {
            height: 6px;
            background: rgba(255,255,255,0.1);
            border-radius: 3px;
            overflow: hidden;
        }

        .score-bar-fill {
            height: 100%;
            border-radius: 3px;
            transition: width 0.5s ease;
        }

        .score-dim.health .score-bar-fill { background: var(--neon-green); }
        .score-dim.security .score-bar-fill { background: var(--neon-violet); }
        .score-dim.compliance .score-bar-fill { background: var(--neon-cyan); }
        .score-dim.utilization .score-bar-fill { background: var(--neon-orange); }

        /* Device Info Cards */
        .info-grid {
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
            gap: 1.5rem;
            margin-bottom: 3rem;
        }

        .info-card {
            background: var(--bg-card);
            border: 1px solid var(--border-subtle);
            border-radius: 12px;
            padding: 1.5rem;
        }

        .info-card h3 {
            font-size: 0.8125rem;
            color: var(--neon-cyan);
            text-transform: uppercase;
            letter-spacing: 0.05em;
            margin-bottom: 1rem;
            padding-bottom: 0.75rem;
            border-bottom: 1px solid var(--border-subtle);
        }

        .info-row {
            display: flex;
            justify-content: space-between;
            padding: 0.5rem 0;
            border-bottom: 1px solid rgba(255,255,255,0.03);
        }

        .info-row:last-child { border-bottom: none; }

        .info-row .label {
            color: var(--text-muted);
            font-size: 0.875rem;
        }

        .info-row .value {
            color: var(--text-primary);
            font-weight: 500;
            font-family: 'JetBrains Mono', monospace;
            font-size: 0.875rem;
        }

        /* Findings Section */
        .section {
            margin-bottom: 3rem;
        }

        .section-header {
            display: flex;
            justify-content: space-between;
            align-items: center;
            margin-bottom: 1.5rem;
            padding-bottom: 1rem;
            border-bottom: 1px solid var(--border-subtle);
        }

        .section-header h2 {
            font-size: 1.25rem;
            font-weight: 600;
        }

        .findings-summary {
            display: flex;
            gap: 0.75rem;
        }

        .findings-badge {
            display: flex;
            align-items: center;
            gap: 0.375rem;
            padding: 0.375rem 0.75rem;
            border-radius: 20px;
            font-size: 0.75rem;
            font-weight: 600;
        }

        .findings-badge.critical { background: rgba(255,0,64,0.15); color: var(--severity-critical); }
        .findings-badge.high { background: rgba(255,107,0,0.15); color: var(--severity-high); }
        .findings-badge.medium { background: rgba(255,204,0,0.15); color: var(--severity-medium); }
        .findings-badge.low { background: rgba(0,212,255,0.15); color: var(--severity-low); }
        .findings-badge.info { background: rgba(0,255,136,0.15); color: var(--severity-info); }

        .finding {
            background: var(--bg-card);
            border: 1px solid var(--border-subtle);
            border-radius: 12px;
            padding: 1.5rem;
            margin-bottom: 1rem;
            border-left: 4px solid;
            transition: transform 0.2s, box-shadow 0.2s;
        }

        .finding:hover {
            transform: translateY(-2px);
            box-shadow: 0 4px 20px rgba(0,0,0,0.3);
        }

        .finding.critical { border-left-color: var(--severity-critical); }
        .finding.high { border-left-color: var(--severity-high); }
        .finding.medium { border-left-color: var(--severity-medium); }
        .finding.low { border-left-color: var(--severity-low); }
        .finding.info { border-left-color: var(--severity-info); }

        .finding-header {
            display: flex;
            justify-content: space-between;
            align-items: flex-start;
            margin-bottom: 0.75rem;
        }

        .finding-title {
            font-size: 1rem;
            font-weight: 600;
            flex: 1;
        }

        .severity-badge {
            padding: 0.25rem 0.625rem;
            border-radius: 4px;
            font-size: 0.6875rem;
            font-weight: 700;
            text-transform: uppercase;
            letter-spacing: 0.05em;
        }

        .severity-badge.critical { background: rgba(255,0,64,0.2); color: var(--severity-critical); }
        .severity-badge.high { background: rgba(255,107,0,0.2); color: var(--severity-high); }
        .severity-badge.medium { background: rgba(255,204,0,0.2); color: var(--severity-medium); }
        .severity-badge.low { background: rgba(0,212,255,0.2); color: var(--severity-low); }
        .severity-badge.info { background: rgba(0,255,136,0.2); color: var(--severity-info); }

        .finding-description {
            color: var(--text-secondary);
            font-size: 0.9375rem;
            margin-bottom: 1rem;
            line-height: 1.7;
        }

        .finding-meta {
            display: flex;
            gap: 1.5rem;
            flex-wrap: wrap;
        }

        .finding-meta-item {
            font-size: 0.8125rem;
        }

        .finding-meta-item .meta-label {
            color: var(--text-muted);
            margin-right: 0.375rem;
        }

        .finding-meta-item .meta-value {
            color: var(--text-primary);
        }

        .recommendation {
            margin-top: 1rem;
            padding: 1rem;
            background: rgba(0,229,255,0.05);
            border: 1px solid rgba(0,229,255,0.2);
            border-radius: 8px;
        }

        .recommendation-label {
            font-size: 0.75rem;
            color: var(--neon-cyan);
            text-transform: uppercase;
            letter-spacing: 0.05em;
            margin-bottom: 0.5rem;
        }

        .recommendation-text {
            color: var(--text-secondary);
            font-size: 0.875rem;
        }

        /* Resource Metrics */
        .metrics-grid {
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
            gap: 1rem;
        }

        .metric-card {
            background: var(--bg-card);
            border: 1px solid var(--border-subtle);
            border-radius: 12px;
            padding: 1.25rem;
        }

        .metric-card .metric-label {
            font-size: 0.75rem;
            color: var(--text-muted);
            text-transform: uppercase;
            letter-spacing: 0.05em;
            margin-bottom: 0.5rem;
        }

        .metric-card .metric-value {
            font-size: 1.75rem;
            font-weight: 700;
            margin-bottom: 0.5rem;
        }

        .metric-bar {
            height: 4px;
            background: rgba(255,255,255,0.1);
            border-radius: 2px;
            overflow: hidden;
        }

        .metric-bar-fill {
            height: 100%;
            border-radius: 2px;
        }

        .metric-bar-fill.healthy { background: var(--neon-green); }
        .metric-bar-fill.warning { background: var(--neon-yellow); }
        .metric-bar-fill.critical { background: var(--neon-red); }

        /* Table */
        .data-table {
            width: 100%;
            border-collapse: collapse;
            background: var(--bg-card);
            border-radius: 12px;
            overflow: hidden;
        }

        .data-table th {
            background: var(--bg-secondary);
            padding: 1rem;
            text-align: left;
            font-size: 0.75rem;
            color: var(--text-muted);
            text-transform: uppercase;
            letter-spacing: 0.05em;
            border-bottom: 1px solid var(--border-subtle);
        }

        .data-table td {
            padding: 1rem;
            border-bottom: 1px solid var(--border-subtle);
            font-size: 0.875rem;
        }

        .data-table tr:last-child td { border-bottom: none; }

        .data-table tr:hover { background: var(--bg-card-hover); }

        /* Footer */
        .report-footer {
            text-align: center;
            padding: 2rem;
            border-top: 1px solid var(--border-subtle);
            margin-top: 3rem;
        }

        .report-footer p {
            color: var(--text-muted);
            font-size: 0.875rem;
        }

        .report-footer .brand {
            background: var(--gradient-primary);
            -webkit-background-clip: text;
            -webkit-text-fill-color: transparent;
            background-clip: text;
            font-weight: 600;
        }

        @media print {
            body { background: white; color: black; }
            .finding, .info-card, .metric-card { border: 1px solid #ddd; }
        }

        @media (max-width: 768px) {
            .score-hero { grid-template-columns: 1fr; }
            .score-dimensions { grid-template-columns: 1fr; }
        }
    </style>
</head>
<body>
    <div class="container">
"#);

        // Header
        let generated_at = Utc::now().format("%Y-%m-%d %H:%M:%S UTC");
        let hostname = results.firewall_info.as_ref().map(|f| f.hostname.as_str()).unwrap_or("Unknown");
        let model = results.firewall_info.as_ref().map(|f| f.model.as_str()).unwrap_or("Unknown");

        html.push_str(&format!(r#"
        <header class="report-header">
            <h1>Tech Support Analysis Report</h1>
            <p class="subtitle">Comprehensive Firewall Health Assessment</p>
            <div class="meta">
                <div class="meta-item">📅 Generated: <span>{}</span></div>
                <div class="meta-item">🔥 Device: <span>{}</span></div>
                <div class="meta-item">📦 Model: <span>{}</span></div>
                <div class="meta-item">🆔 Session: <span>{}</span></div>
            </div>
        </header>
"#, generated_at, hostname, model, &results.session_id[..8]));

        // Score Hero Section
        if let Some(s) = score {
            let grade_class = match s.grade {
                HealthGrade::A => "grade-a",
                HealthGrade::B => "grade-b",
                HealthGrade::C => "grade-c",
                HealthGrade::D => "grade-d",
                HealthGrade::F => "grade-f",
            };

            html.push_str(&format!(r#"
        <section class="score-hero">
            <div class="score-main">
                <div class="grade {}">{:?}</div>
                <div class="score-value">{}/100</div>
                <div class="score-label">Overall Score</div>
            </div>
            <div class="score-dimensions">
                <div class="score-dim health">
                    <div class="label">Health</div>
                    <div class="value">{}</div>
                    <div class="score-bar"><div class="score-bar-fill" style="width: {}%"></div></div>
                </div>
                <div class="score-dim security">
                    <div class="label">Security</div>
                    <div class="value">{}</div>
                    <div class="score-bar"><div class="score-bar-fill" style="width: {}%"></div></div>
                </div>
                <div class="score-dim compliance">
                    <div class="label">Compliance</div>
                    <div class="value">{}</div>
                    <div class="score-bar"><div class="score-bar-fill" style="width: {}%"></div></div>
                </div>
                <div class="score-dim utilization">
                    <div class="label">Utilization</div>
                    <div class="value">{}</div>
                    <div class="score-bar"><div class="score-bar-fill" style="width: {}%"></div></div>
                </div>
            </div>
        </section>
"#, grade_class, s.grade, s.overall,
   s.health_score, s.health_score,
   s.security_score, s.security_score,
   s.compliance_score, s.compliance_score,
   s.utilization_score, s.utilization_score));
        }

        // Device Info Cards
        html.push_str(r#"
        <div class="info-grid">
"#);

        if let Some(ref fw) = results.firewall_info {
            html.push_str(&format!(r#"
            <div class="info-card">
                <h3>Device Information</h3>
                <div class="info-row"><span class="label">Hostname</span><span class="value">{}</span></div>
                <div class="info-row"><span class="label">Model</span><span class="value">{}</span></div>
                <div class="info-row"><span class="label">Serial</span><span class="value">{}</span></div>
                <div class="info-row"><span class="label">PAN-OS Version</span><span class="value">{}</span></div>
                <div class="info-row"><span class="label">App Version</span><span class="value">{}</span></div>
                <div class="info-row"><span class="label">Threat Version</span><span class="value">{}</span></div>
                <div class="info-row"><span class="label">Uptime</span><span class="value">{}</span></div>
            </div>
"#, fw.hostname, fw.model, fw.serial, fw.sw_version,
    fw.app_version.as_deref().unwrap_or("N/A"),
    fw.threat_version.as_deref().unwrap_or("N/A"),
    fw.uptime));
        }

        // CLI Data - HA Status
        if cli.ha_status.enabled {
            html.push_str(&format!(r#"
            <div class="info-card">
                <h3>High Availability</h3>
                <div class="info-row"><span class="label">Mode</span><span class="value">{}</span></div>
                <div class="info-row"><span class="label">Local State</span><span class="value">{}</span></div>
                <div class="info-row"><span class="label">Peer State</span><span class="value">{}</span></div>
                <div class="info-row"><span class="label">Peer Connected</span><span class="value">{}</span></div>
                <div class="info-row"><span class="label">Config Synced</span><span class="value">{}</span></div>
                <div class="info-row"><span class="label">HA1 Link</span><span class="value">{}</span></div>
                <div class="info-row"><span class="label">HA2 Link</span><span class="value">{}</span></div>
            </div>
"#, cli.ha_status.mode, cli.ha_status.local_state, cli.ha_status.peer_state,
    if cli.ha_status.peer_connected { "Yes" } else { "No" },
    if cli.ha_status.config_synced { "Yes" } else { "No" },
    if cli.ha_status.ha1_link_up { "Up" } else { "Down" },
    if cli.ha_status.ha2_link_up { "Up" } else { "Down" }));
        }

        // Session Stats
        html.push_str(&format!(r#"
            <div class="info-card">
                <h3>Session Statistics</h3>
                <div class="info-row"><span class="label">Active Sessions</span><span class="value">{}</span></div>
                <div class="info-row"><span class="label">Max Sessions</span><span class="value">{}</span></div>
                <div class="info-row"><span class="label">TCP Sessions</span><span class="value">{}</span></div>
                <div class="info-row"><span class="label">UDP Sessions</span><span class="value">{}</span></div>
                <div class="info-row"><span class="label">Connections/sec</span><span class="value">{}</span></div>
                <div class="info-row"><span class="label">Throughput</span><span class="value">{:.2} Mbps</span></div>
            </div>
"#, cli.session_stats.active_sessions, cli.session_stats.max_sessions,
    cli.session_stats.tcp_sessions, cli.session_stats.udp_sessions,
    cli.session_stats.connections_per_second,
    cli.session_stats.throughput_kbps as f64 / 1000.0));

        // Policy Stats
        html.push_str(&format!(r#"
            <div class="info-card">
                <h3>Security Policies</h3>
                <div class="info-row"><span class="label">Total Rules</span><span class="value">{}</span></div>
                <div class="info-row"><span class="label">Allow Rules</span><span class="value">{}</span></div>
                <div class="info-row"><span class="label">Deny Rules</span><span class="value">{}</span></div>
                <div class="info-row"><span class="label">Disabled Rules</span><span class="value">{}</span></div>
            </div>
"#, cli.policy_stats.total_rules, cli.policy_stats.allow_rules,
    cli.policy_stats.deny_rules, cli.policy_stats.disabled_rules));

        html.push_str(r#"
        </div>
"#);

        // Resource Metrics
        html.push_str(r#"
        <section class="section">
            <div class="section-header">
                <h2>Resource Utilization</h2>
            </div>
            <div class="metrics-grid">
"#);

        let cpu_class = if cli.resource_metrics.cpu_avg_percent > 90.0 { "critical" }
            else if cli.resource_metrics.cpu_avg_percent > 70.0 { "warning" } else { "healthy" };
        let mem_class = if cli.resource_metrics.memory_used_percent > 90.0 { "critical" }
            else if cli.resource_metrics.memory_used_percent > 75.0 { "warning" } else { "healthy" };
        let session_class = if cli.resource_metrics.session_util_avg > 85.0 { "critical" }
            else if cli.resource_metrics.session_util_avg > 70.0 { "warning" } else { "healthy" };
        let buffer_class = if cli.resource_metrics.packet_buffer_avg > 80.0 { "critical" }
            else if cli.resource_metrics.packet_buffer_avg > 50.0 { "warning" } else { "healthy" };

        html.push_str(&format!(r#"
                <div class="metric-card">
                    <div class="metric-label">CPU Average</div>
                    <div class="metric-value">{:.1}%</div>
                    <div class="metric-bar"><div class="metric-bar-fill {}" style="width: {}%"></div></div>
                </div>
                <div class="metric-card">
                    <div class="metric-label">Memory Used</div>
                    <div class="metric-value">{:.1}%</div>
                    <div class="metric-bar"><div class="metric-bar-fill {}" style="width: {}%"></div></div>
                </div>
                <div class="metric-card">
                    <div class="metric-label">Session Utilization</div>
                    <div class="metric-value">{:.1}%</div>
                    <div class="metric-bar"><div class="metric-bar-fill {}" style="width: {}%"></div></div>
                </div>
                <div class="metric-card">
                    <div class="metric-label">Packet Buffers</div>
                    <div class="metric-value">{:.1}%</div>
                    <div class="metric-bar"><div class="metric-bar-fill {}" style="width: {}%"></div></div>
                </div>
"#,
   cli.resource_metrics.cpu_avg_percent, cpu_class, cli.resource_metrics.cpu_avg_percent.min(100.0),
   cli.resource_metrics.memory_used_percent, mem_class, cli.resource_metrics.memory_used_percent.min(100.0),
   cli.resource_metrics.session_util_avg, session_class, cli.resource_metrics.session_util_avg.min(100.0),
   cli.resource_metrics.packet_buffer_avg, buffer_class, cli.resource_metrics.packet_buffer_avg.min(100.0)));

        html.push_str(r#"
            </div>
        </section>
"#);

        // Findings Section
        html.push_str(&format!(r#"
        <section class="section">
            <div class="section-header">
                <h2>Findings ({} total)</h2>
                <div class="findings-summary">
                    <span class="findings-badge critical">🔴 {}</span>
                    <span class="findings-badge high">🟠 {}</span>
                    <span class="findings-badge medium">🟡 {}</span>
                    <span class="findings-badge low">🔵 {}</span>
                    <span class="findings-badge info">🟢 {}</span>
                </div>
            </div>
"#, summary.total_findings, summary.critical_count, summary.high_count,
    summary.medium_count, summary.low_count, summary.info_count));

        // Output findings by severity
        for finding in &results.findings {
            let severity_class = match finding.severity {
                Severity::Critical => "critical",
                Severity::High => "high",
                Severity::Medium => "medium",
                Severity::Low => "low",
                Severity::Info => "info",
            };

            let category_name = format!("{:?}", finding.category).replace("_", " ");

            html.push_str(&format!(r#"
            <div class="finding {}">
                <div class="finding-header">
                    <div class="finding-title">{}</div>
                    <span class="severity-badge {}">{:?}</span>
                </div>
                <p class="finding-description">{}</p>
                <div class="finding-meta">
                    <div class="finding-meta-item"><span class="meta-label">Category:</span><span class="meta-value">{}</span></div>
                    <div class="finding-meta-item"><span class="meta-label">Type:</span><span class="meta-value">{:?}</span></div>
                </div>
"#, severity_class, finding.title, severity_class, finding.severity,
    finding.description, category_name, finding.finding_type));

            if let Some(ref rec) = finding.recommendation {
                if !rec.is_empty() {
                    html.push_str(&format!(r#"
                <div class="recommendation">
                    <div class="recommendation-label">Recommendation</div>
                    <p class="recommendation-text">{}</p>
                </div>
"#, rec));
                }
            }

            html.push_str(r#"
            </div>
"#);
        }

        html.push_str(r#"
        </section>
"#);

        // Footer
        html.push_str(&format!(r#"
        <footer class="report-footer">
            <p>Generated by <span class="brand">CNTRL Platform</span> Tech Analyzer</p>
            <p>Report ID: {} | {}</p>
        </footer>
    </div>
</body>
</html>
"#, uuid::Uuid::new_v4().to_string()[..8].to_string(), generated_at));

        Ok(html.into_bytes())
    }

    // ═══════════════════════════════════════════════════════════════════════════
    // CSV REPORT
    // ═══════════════════════════════════════════════════════════════════════════

    fn generate_csv(&self, results: &AnalysisResults) -> Result<Vec<u8>, TechAnalyzerError> {
        let mut csv = String::new();

        // Header row
        csv.push_str("Severity,Title,Description,Category,Finding Type,Recommendation,Source File,KB Articles\n");

        // Data rows
        for finding in &results.findings {
            let title = finding.title.replace("\"", "\"\"");
            let description = finding.description.replace("\"", "\"\"");
            let recommendation = finding.recommendation.as_deref().unwrap_or("").replace("\"", "\"\"");
            let source_file = finding.source_file.as_deref().unwrap_or("");
            let kb_articles = finding.kb_articles.join("; ");
            let category = format!("{:?}", finding.category);
            let finding_type = format!("{:?}", finding.finding_type);

            csv.push_str(&format!(
                "{:?},\"{}\",\"{}\",{},{},\"{}\",\"{}\",\"{}\"\n",
                finding.severity, title, description, category, finding_type,
                recommendation, source_file, kb_articles
            ));
        }

        Ok(csv.into_bytes())
    }

    // ═══════════════════════════════════════════════════════════════════════════
    // XLSX REPORT (using simple XML format for Excel)
    // ═══════════════════════════════════════════════════════════════════════════

    fn generate_xlsx(&self, results: &AnalysisResults) -> Result<Vec<u8>, TechAnalyzerError> {
        // Generate a simple HTML table that Excel can open
        let mut html = String::new();

        html.push_str(r#"<html xmlns:o="urn:schemas-microsoft-com:office:office" xmlns:x="urn:schemas-microsoft-com:office:excel">
<head>
<meta http-equiv="Content-Type" content="text/html; charset=UTF-8">
<style>
    table { border-collapse: collapse; }
    th, td { border: 1px solid #000; padding: 8px; }
    th { background-color: #1a2332; color: white; font-weight: bold; }
    .critical { background-color: #ffcccc; }
    .high { background-color: #ffe6cc; }
    .medium { background-color: #ffffcc; }
    .low { background-color: #cce6ff; }
    .info { background-color: #ccffcc; }
</style>
</head>
<body>
<h1>Tech Analyzer Report</h1>
"#);

        // Summary Section
        let summary = self.create_summary(results);
        html.push_str("<h2>Summary</h2>");
        html.push_str("<table>");
        html.push_str(&format!("<tr><th>Metric</th><th>Value</th></tr>"));

        if let Some(ref fw) = results.firewall_info {
            html.push_str(&format!("<tr><td>Hostname</td><td>{}</td></tr>", fw.hostname));
            html.push_str(&format!("<tr><td>Model</td><td>{}</td></tr>", fw.model));
            html.push_str(&format!("<tr><td>Serial</td><td>{}</td></tr>", fw.serial));
            html.push_str(&format!("<tr><td>PAN-OS Version</td><td>{}</td></tr>", fw.sw_version));
        }

        if let Some(ref score) = results.score {
            html.push_str(&format!("<tr><td>Overall Score</td><td>{} ({:?})</td></tr>", score.overall, score.grade));
            html.push_str(&format!("<tr><td>Health Score</td><td>{}</td></tr>", score.health_score));
            html.push_str(&format!("<tr><td>Security Score</td><td>{}</td></tr>", score.security_score));
            html.push_str(&format!("<tr><td>Compliance Score</td><td>{}</td></tr>", score.compliance_score));
            html.push_str(&format!("<tr><td>Utilization Score</td><td>{}</td></tr>", score.utilization_score));
        }

        html.push_str(&format!("<tr><td>Total Findings</td><td>{}</td></tr>", summary.total_findings));
        html.push_str(&format!("<tr><td>Critical</td><td>{}</td></tr>", summary.critical_count));
        html.push_str(&format!("<tr><td>High</td><td>{}</td></tr>", summary.high_count));
        html.push_str(&format!("<tr><td>Medium</td><td>{}</td></tr>", summary.medium_count));
        html.push_str(&format!("<tr><td>Low</td><td>{}</td></tr>", summary.low_count));
        html.push_str(&format!("<tr><td>Info</td><td>{}</td></tr>", summary.info_count));
        html.push_str("</table>");

        // Findings Table
        html.push_str("<h2>Findings</h2>");
        html.push_str("<table>");
        html.push_str("<tr><th>Severity</th><th>Title</th><th>Description</th><th>Category</th><th>Type</th><th>Recommendation</th></tr>");

        for finding in &results.findings {
            let severity_class = match finding.severity {
                Severity::Critical => "critical",
                Severity::High => "high",
                Severity::Medium => "medium",
                Severity::Low => "low",
                Severity::Info => "info",
            };
            let category = format!("{:?}", finding.category).replace("_", " ");
            let finding_type = format!("{:?}", finding.finding_type).replace("_", " ");
            let recommendation = finding.recommendation.as_deref().unwrap_or("N/A");

            html.push_str(&format!(
                "<tr class=\"{}\"><td>{:?}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>",
                severity_class, finding.severity, finding.title, finding.description,
                category, finding_type, recommendation
            ));
        }

        html.push_str("</table>");
        html.push_str("</body></html>");

        Ok(html.into_bytes())
    }

    // ═══════════════════════════════════════════════════════════════════════════
    // PDF REPORT (HTML-based, rendered by browser/wkhtmltopdf)
    // ═══════════════════════════════════════════════════════════════════════════

    fn generate_pdf(&self, results: &AnalysisResults) -> Result<Vec<u8>, TechAnalyzerError> {
        // For PDF, we generate a print-optimized HTML that can be printed to PDF
        let mut html = self.generate_html(results)?;
        let html_string = String::from_utf8_lossy(&html);

        // Add print-specific styles
        let print_styles = r#"
<style>
    @media print {
        body { background: white !important; color: black !important; font-size: 10pt; }
        .container { max-width: 100%; }
        .report-header { background: none; border-bottom: 2px solid #333; }
        .report-header h1 { color: #333 !important; -webkit-text-fill-color: #333 !important; }
        .score-hero, .info-card, .metric-card, .finding {
            background: white !important;
            border: 1px solid #ccc !important;
            page-break-inside: avoid;
        }
        .score-main { background: #f5f5f5 !important; }
        .score-main .grade { color: #333 !important; text-shadow: none !important; }
        .score-dim .value { color: #333 !important; }
        .neon-cyan, .text-primary { color: #333 !important; }
        .text-secondary, .text-muted { color: #666 !important; }
        .score-bar, .metric-bar { background: #ddd !important; }
        .finding.critical { border-left-color: #cc0033 !important; }
        .finding.high { border-left-color: #cc5500 !important; }
        .finding.medium { border-left-color: #ccaa00 !important; }
        .finding.low { border-left-color: #0088cc !important; }
        .finding.info { border-left-color: #00aa66 !important; }
        @page { margin: 1cm; }
    }
</style>
</head>
"#;

        let modified_html = html_string.replace("</head>", print_styles);
        Ok(modified_html.into_bytes())
    }

    /// Create analysis summary
    fn create_summary(&self, results: &AnalysisResults) -> AnalysisSummary {
        let mut summary = AnalysisSummary {
            total_findings: results.findings.len(),
            critical_count: 0,
            high_count: 0,
            medium_count: 0,
            low_count: 0,
            info_count: 0,
            files_analyzed: results.tech_file.file_count,
            duration_ms: results.completed_at
                .map(|end| (end - results.started_at).num_milliseconds() as u64)
                .unwrap_or(0),
        };

        for finding in &results.findings {
            match finding.severity {
                Severity::Critical => summary.critical_count += 1,
                Severity::High => summary.high_count += 1,
                Severity::Medium => summary.medium_count += 1,
                Severity::Low => summary.low_count += 1,
                Severity::Info => summary.info_count += 1,
            }
        }

        summary
    }
}

impl Default for TechReportGenerator {
    fn default() -> Self {
        Self::new()
    }
}

/// Report structure for JSON output
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TechReport {
    pub report_id: String,
    pub session_id: String,
    pub generated_at: chrono::DateTime<Utc>,
    pub firewall_info: Option<FirewallInfo>,
    pub analysis_summary: AnalysisSummary,
    pub score: Option<TechAnalysisScore>,
    pub findings: Vec<TechFinding>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub category_results: Option<std::collections::HashMap<AnalysisCategory, CategoryAnalysis>>,
}

/// Analysis summary
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AnalysisSummary {
    pub total_findings: usize,
    pub critical_count: usize,
    pub high_count: usize,
    pub medium_count: usize,
    pub low_count: usize,
    pub info_count: usize,
    pub files_analyzed: usize,
    pub duration_ms: u64,
}

// ═══════════════════════════════════════════════════════════════════════════════
// TESTS
// ═══════════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reporter_creation() {
        let reporter = TechReportGenerator::new();
        assert!(!reporter.include_raw_data);
    }
}
