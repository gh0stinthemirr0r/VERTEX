//! Diagnostic Logger Module
//!
//! Provides clean, formatted log file output for:
//! - Human-readable text logs (.log)
//! - Beautiful HTML reports (.html)
//! - PDF reports (.pdf)
//! - Machine-parseable JSON logs (.json)
//! - TAC-ready diagnostic bundles

use super::diagnostics::{CommandResult, DiagnosticSummary};
use chrono::Local;
use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;

/// Diagnostic logger for creating formatted log files
pub struct DiagnosticLogger {
    output_dir: PathBuf,
    session_id: String,
    firewall_host: String,
}

impl DiagnosticLogger {
    /// Get the default logs directory in user's Documents folder
    pub fn default_log_directory() -> PathBuf {
        if let Some(docs_dir) = dirs::document_dir() {
            docs_dir.join("VERTEX").join("PA-DIAG").join("Logs")
        } else if let Some(home_dir) = dirs::home_dir() {
            home_dir.join("VERTEX").join("PA-DIAG").join("Logs")
        } else {
            PathBuf::from("VERTEX/PA-DIAG/Logs")
        }
    }

    /// Get the logs directory
    fn get_logs_dir() -> PathBuf {
        Self::default_log_directory()
    }

    /// Create a new logger instance
    pub fn new(firewall_host: &str) -> Result<Self, String> {
        let output_dir = Self::get_logs_dir();

        // Create output directory
        fs::create_dir_all(&output_dir).map_err(|e| format!("Failed to create log directory: {}", e))?;

        // Sanitize hostname for filesystem (replace invalid chars)
        let safe_hostname: String = firewall_host
            .chars()
            .map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' })
            .collect();

        let timestamp = Local::now();
        let session_id = format!(
            "{}_{}_{}",
            safe_hostname,
            timestamp.format("%Y-%m-%d"),
            timestamp.format("%H-%M-%S")
        );

        Ok(Self {
            output_dir,
            session_id,
            firewall_host: firewall_host.to_string(),
        })
    }

    /// Get the output directory path
    #[allow(dead_code)] // Public API for programmatic access to log location
    pub fn get_output_dir(&self) -> &PathBuf {
        &self.output_dir
    }

    /// Get session ID
    #[allow(dead_code)] // Public API for external session correlation
    pub fn get_session_id(&self) -> &str {
        &self.session_id
    }

    /// Write a human-readable text log (.log format)
    pub fn write_text_log(&self, summary: &DiagnosticSummary) -> Result<String, String> {
        let filename = format!("PA_Diag_{}.log", self.session_id);
        let filepath = self.output_dir.join(&filename);

        let mut file =
            File::create(&filepath).map_err(|e| format!("Failed to create log file: {}", e))?;

        // Write header
        writeln!(file, "{}", "═".repeat(100)).ok();
        writeln!(file, " PALO ALTO FIREWALL DIAGNOSTIC COLLECTION LOG").ok();
        writeln!(file, " Enterprise PBP/Peak Congestion/CTD Analysis Tool").ok();
        writeln!(file, "{}", "═".repeat(100)).ok();
        writeln!(file).ok();
        writeln!(file, " Session ID:          {}", summary.session_id).ok();
        writeln!(file, " Firewall Host:       {}", summary.firewall_host).ok();
        writeln!(file, " Firewall Hostname:   {}", summary.firewall_hostname.as_deref().unwrap_or("Unknown")).ok();
        writeln!(file, " Username:            {}", summary.username).ok();
        writeln!(file, " Session Start:       {}", summary.session_start).ok();
        writeln!(file, " Session End:         {}", summary.session_end.as_deref().unwrap_or("In Progress")).ok();
        writeln!(file).ok();
        writeln!(file, "{}", "═".repeat(100)).ok();
        writeln!(file).ok();

        // Write baseline results
        if !summary.baseline_results.is_empty() {
            writeln!(file, "{}", "─".repeat(100)).ok();
            writeln!(file, " BASELINE DIAGNOSTICS").ok();
            writeln!(file, "{}", "─".repeat(100)).ok();
            writeln!(file).ok();

            for (idx, result) in summary.baseline_results.iter().enumerate() {
                self.write_command_result(&mut file, idx + 1, result, None)?;
            }
        }

        // Write loop results
        if !summary.loop_results.is_empty() {
            writeln!(file, "{}", "─".repeat(100)).ok();
            writeln!(file, " CONTINUOUS MONITORING LOOP RESULTS").ok();
            writeln!(file, " Total Iterations: {}", summary.loop_results.len()).ok();
            writeln!(file, "{}", "─".repeat(100)).ok();
            writeln!(file).ok();

            for (iteration, results) in summary.loop_results.iter().enumerate() {
                writeln!(file, "{}", "═".repeat(100)).ok();
                writeln!(file, " ITERATION {} of {}", iteration + 1, summary.loop_results.len()).ok();
                writeln!(file, "{}", "═".repeat(100)).ok();
                writeln!(file).ok();

                for (idx, result) in results.iter().enumerate() {
                    self.write_command_result(&mut file, idx + 1, result, Some(iteration + 1))?;
                }
            }
        }

        // Write summary
        writeln!(file).ok();
        writeln!(file, "{}", "═".repeat(100)).ok();
        writeln!(file, " COLLECTION SUMMARY").ok();
        writeln!(file, "{}", "═".repeat(100)).ok();
        writeln!(file).ok();
        writeln!(file, " Total Commands Executed:  {}", summary.total_commands).ok();
        writeln!(file, " Successful:               {}", summary.successful_commands).ok();
        writeln!(file, " Failed:                   {}", summary.failed_commands).ok();
        writeln!(file, " Total Iterations:         {}", summary.total_iterations).ok();
        writeln!(file).ok();

        // Key findings section for TAC
        writeln!(file, "{}", "─".repeat(100)).ok();
        writeln!(file, " KEY INDICATORS FOR TAC ANALYSIS").ok();
        writeln!(file, "{}", "─".repeat(100)).ok();
        writeln!(file).ok();
        writeln!(file, " PBP (Packet Buffer Protection):").ok();
        writeln!(file, "   - Check 'show session packet-buffer-protection' for activated sessions").ok();
        writeln!(file, "   - Look for 'pktbuf' and 'pbp' in global counters").ok();
        writeln!(file).ok();
        writeln!(file, " Peak Congestion:").ok();
        writeln!(file, "   - Check 'show running resource-monitor ingress-backlogs' for backlog growth").ok();
        writeln!(file, "   - Monitor 'debug dataplane pow performance all' for POW utilization").ok();
        writeln!(file, "   - Review counter deltas for drops and discards").ok();
        writeln!(file).ok();
        writeln!(file, " CTD (Critical Threat Detection):").ok();
        writeln!(file, "   - Review threat log entries for patterns").ok();
        writeln!(file, "   - Check WildFire and antivirus statistics").ok();
        writeln!(file).ok();
        writeln!(file, "{}", "═".repeat(100)).ok();
        writeln!(file, " END OF LOG").ok();
        writeln!(file, "{}", "═".repeat(100)).ok();

        Ok(filepath.to_string_lossy().to_string())
    }

    /// Write a single command result to the log file
    fn write_command_result(
        &self,
        file: &mut File,
        index: usize,
        result: &CommandResult,
        iteration: Option<usize>,
    ) -> Result<(), String> {
        let iteration_str = iteration
            .map(|i| format!(" [Iteration {}]", i))
            .unwrap_or_default();

        let status = if result.success { "SUCCESS" } else { "FAILED" };

        writeln!(file, "┌{}", "─".repeat(98)).ok();
        writeln!(file, "│ COMMAND [{}]{}: {}", index, iteration_str, result.name).ok();
        writeln!(file, "├{}", "─".repeat(98)).ok();
        writeln!(file, "│ Category:   {}", result.category).ok();
        writeln!(file, "│ Command:    {}", result.command).ok();
        writeln!(file, "│ Status:     {}", status).ok();
        writeln!(file, "│ Timestamp:  {}", result.timestamp).ok();
        writeln!(file, "│ Duration:   {} ms", result.duration_ms).ok();
        writeln!(file, "├{}", "─".repeat(98)).ok();

        if let Some(ref error) = result.error {
            writeln!(file, "│ ERROR: {}", error).ok();
        }

        writeln!(file, "│ OUTPUT:").ok();
        writeln!(file, "│").ok();

        for line in result.output.lines() {
            writeln!(file, "│   {}", line).ok();
        }

        if result.output.is_empty() {
            writeln!(file, "│   (no output)").ok();
        }

        writeln!(file, "│").ok();
        writeln!(file, "└{}", "─".repeat(98)).ok();
        writeln!(file).ok();

        Ok(())
    }

    /// Write a JSON log file
    pub fn write_json_log(&self, summary: &DiagnosticSummary) -> Result<String, String> {
        let filename = format!("PA_Diag_{}.json", self.session_id);
        let filepath = self.output_dir.join(&filename);

        let json = serde_json::to_string_pretty(summary)
            .map_err(|e| format!("Failed to serialize summary: {}", e))?;

        fs::write(&filepath, json).map_err(|e| format!("Failed to write JSON log: {}", e))?;

        Ok(filepath.to_string_lossy().to_string())
    }

    /// Write a beautiful HTML report
    pub fn write_html_report(&self, summary: &DiagnosticSummary) -> Result<String, String> {
        let filename = format!("PA_Diag_{}.html", self.session_id);
        let filepath = self.output_dir.join(&filename);

        let html = generate_html_report(summary, &self.firewall_host);

        fs::write(&filepath, html).map_err(|e| format!("Failed to write HTML report: {}", e))?;

        Ok(filepath.to_string_lossy().to_string())
    }

    /// Write a PDF report (HTML-based)
    pub fn write_pdf_report(&self, summary: &DiagnosticSummary) -> Result<String, String> {
        let filename = format!("PA_Diag_{}.pdf.html", self.session_id);
        let filepath = self.output_dir.join(&filename);

        // Generate print-optimized HTML for PDF
        let html = generate_pdf_html_report(summary, &self.firewall_host);

        fs::write(&filepath, html).map_err(|e| format!("Failed to write PDF report: {}", e))?;

        Ok(filepath.to_string_lossy().to_string())
    }

    /// Write a CSV export file for data analysis
    /// This creates a structured CSV with all command results for import into Excel/data tools
    pub fn write_csv_export(&self, summary: &DiagnosticSummary) -> Result<String, String> {
        let filename = format!("PA_Diag_{}.csv", self.session_id);
        let filepath = self.output_dir.join(&filename);

        let mut file =
            File::create(&filepath).map_err(|e| format!("Failed to create CSV file: {}", e))?;

        // Write CSV header
        writeln!(
            file,
            "Phase,Iteration,Index,CommandName,Category,Command,Status,DurationMs,Timestamp,OutputLineCount,OutputPreview,Error"
        )
        .map_err(|e| format!("Failed to write CSV header: {}", e))?;

        // Helper to escape CSV fields
        let escape_csv = |s: &str| -> String {
            if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
                format!("\"{}\"", s.replace('"', "\"\""))
            } else {
                s.to_string()
            }
        };

        // Write baseline results
        for (idx, result) in summary.baseline_results.iter().enumerate() {
            let status = if result.success { "SUCCESS" } else { "FAILED" };
            let output_lines = result.output.lines().count();
            let output_preview = result.output.lines().take(3).collect::<Vec<_>>().join(" | ");
            let error = result.error.as_deref().unwrap_or("");

            writeln!(
                file,
                "{},{},{},{},{},{},{},{},{},{},{},{}",
                "baseline",
                "",
                idx + 1,
                escape_csv(&result.name),
                escape_csv(&result.category),
                escape_csv(&result.command),
                status,
                result.duration_ms,
                escape_csv(&result.timestamp),
                output_lines,
                escape_csv(&output_preview),
                escape_csv(error)
            )
            .map_err(|e| format!("Failed to write CSV row: {}", e))?;
        }

        // Write loop results
        for (iteration, results) in summary.loop_results.iter().enumerate() {
            for (idx, result) in results.iter().enumerate() {
                let status = if result.success { "SUCCESS" } else { "FAILED" };
                let output_lines = result.output.lines().count();
                let output_preview = result.output.lines().take(3).collect::<Vec<_>>().join(" | ");
                let error = result.error.as_deref().unwrap_or("");

                writeln!(
                    file,
                    "{},{},{},{},{},{},{},{},{},{},{},{}",
                    "loop",
                    iteration + 1,
                    idx + 1,
                    escape_csv(&result.name),
                    escape_csv(&result.category),
                    escape_csv(&result.command),
                    status,
                    result.duration_ms,
                    escape_csv(&result.timestamp),
                    output_lines,
                    escape_csv(&output_preview),
                    escape_csv(error)
                )
                .map_err(|e| format!("Failed to write CSV row: {}", e))?;
            }
        }

        Ok(filepath.to_string_lossy().to_string())
    }
}

/// Generate a beautiful HTML report
fn generate_html_report(summary: &DiagnosticSummary, firewall_host: &str) -> String {
    let success_rate = if summary.total_commands > 0 {
        (summary.successful_commands as f64 / summary.total_commands as f64 * 100.0) as u32
    } else {
        0
    };

    let baseline_html = generate_command_sections(&summary.baseline_results, "Baseline Diagnostics");
    let loop_html = generate_loop_sections(&summary.loop_results, summary.loop_results.len() as u32);

    // Trend analysis is available via the V2 Analysis Engine
    let trend_html = String::new();

    format!(r##"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>PA-DIAG REPORT</title>
    <link rel="preconnect" href="https://fonts.googleapis.com">
    <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
    <link href="https://fonts.googleapis.com/css2?family=Inter:wght@300;400;500;600;700;800&family=JetBrains+Mono:wght@400;500;600&display=swap" rel="stylesheet">
    <style>
        :root {{
            --primary: #00f5ff;
            --primary-dark: #00b4d8;
            --primary-light: #67faff;
            --accent: #ff00ff;
            --accent-light: #ff66ff;
            --critical: #ff3366;
            --critical-bg: rgba(255, 51, 102, 0.1);
            --warning: #ffd700;
            --warning-bg: rgba(255, 215, 0, 0.1);
            --success: #00ff88;
            --success-bg: rgba(0, 255, 136, 0.1);
            --info: #00f5ff;
            --info-bg: rgba(0, 245, 255, 0.1);
            --bg-primary: #0a0e17;
            --bg-secondary: #111827;
            --bg-card: rgba(17, 24, 39, 0.95);
            --bg-elevated: rgba(30, 41, 59, 0.8);
            --text-primary: #f1f5f9;
            --text-secondary: #94a3b8;
            --text-muted: #64748b;
            --border: rgba(0, 245, 255, 0.15);
            --border-hover: rgba(0, 245, 255, 0.4);
            --glow: 0 0 20px rgba(0, 245, 255, 0.3);
        }}
        * {{ margin: 0; padding: 0; box-sizing: border-box; }}
        body {{
            font-family: 'Inter', 'Segoe UI', -apple-system, BlinkMacSystemFont, sans-serif;
            background: var(--bg-primary);
            color: var(--text-primary);
            min-height: 100vh;
            line-height: 1.6;
            -webkit-font-smoothing: antialiased;
        }}
        .ambient-bg {{
            position: fixed;
            inset: 0;
            z-index: -2;
            background:
                radial-gradient(ellipse 100% 80% at 10% -20%, rgba(0, 245, 255, 0.08) 0%, transparent 50%),
                radial-gradient(ellipse 80% 60% at 90% 100%, rgba(255, 0, 255, 0.06) 0%, transparent 50%),
                radial-gradient(ellipse 60% 40% at 50% 50%, rgba(0, 245, 255, 0.03) 0%, transparent 50%);
        }}
        .container {{ max-width: 1440px; margin: 0 auto; padding: 32px 24px; }}

        /* Header */
        .report-header {{
            background: var(--bg-card);
            border: 1px solid var(--border);
            border-radius: 20px;
            padding: 40px 48px;
            margin-bottom: 32px;
            position: relative;
            backdrop-filter: blur(20px);
            overflow: hidden;
        }}
        .report-header::before {{
            content: '';
            position: absolute;
            top: 0; left: 0; right: 0;
            height: 4px;
            background: linear-gradient(90deg, var(--primary), var(--accent), var(--primary-light), var(--accent-light), var(--primary));
            background-size: 200% auto;
            animation: gradientFlow 3s linear infinite;
        }}
        @keyframes gradientFlow {{
            0% {{ background-position: 0% center; }}
            100% {{ background-position: 200% center; }}
        }}
        .header-top {{
            display: flex;
            justify-content: space-between;
            align-items: flex-start;
            margin-bottom: 32px;
            flex-wrap: wrap;
            gap: 24px;
        }}
        .brand {{
            display: flex;
            align-items: center;
            gap: 16px;
        }}
        .logo {{
            width: 64px;
            height: 64px;
            background: linear-gradient(135deg, var(--primary), var(--accent));
            border-radius: 16px;
            display: flex;
            align-items: center;
            justify-content: center;
            box-shadow: var(--glow);
            position: relative;
        }}
        .logo::after {{
            content: '';
            position: absolute;
            inset: -2px;
            border-radius: 18px;
            background: linear-gradient(135deg, var(--primary), var(--accent));
            z-index: -1;
            opacity: 0.5;
            filter: blur(10px);
        }}
        .logo svg {{ width: 36px; height: 36px; fill: white; }}
        .brand-text h1 {{
            font-size: 1.5rem;
            font-weight: 800;
            background: linear-gradient(90deg, var(--primary), var(--accent), var(--primary-light));
            background-size: 200% auto;
            -webkit-background-clip: text;
            -webkit-text-fill-color: transparent;
            background-clip: text;
            animation: gradientFlow 3s linear infinite;
        }}
        .brand-text p {{ font-size: 0.875rem; color: var(--text-secondary); }}
        .report-meta {{
            text-align: right;
            display: flex;
            flex-direction: column;
            align-items: flex-end;
            gap: 8px;
        }}
        .meta-date {{ font-size: 0.875rem; color: var(--text-secondary); }}
        .meta-badge {{
            display: inline-flex;
            align-items: center;
            gap: 8px;
            padding: 8px 16px;
            background: var(--info-bg);
            border: 1px solid rgba(0, 245, 255, 0.25);
            border-radius: 8px;
            font-size: 0.875rem;
            font-weight: 500;
            color: var(--primary);
        }}
        .header-title {{
            text-align: center;
            margin-bottom: 32px;
        }}
        .header-title h2 {{
            font-size: 2.25rem;
            font-weight: 800;
            letter-spacing: -0.03em;
            color: var(--text-primary);
            margin-bottom: 8px;
        }}
        .header-title .subtitle {{
            font-size: 1.125rem;
            color: var(--text-secondary);
            font-weight: 400;
        }}
        .device-grid {{
            display: flex;
            justify-content: center;
            gap: 40px;
            flex-wrap: wrap;
            padding: 20px 32px;
            background: rgba(0, 0, 0, 0.3);
            border-radius: 12px;
            border: 1px solid var(--border);
        }}
        .device-item {{
            display: flex;
            flex-direction: column;
            align-items: center;
            gap: 6px;
        }}
        .device-item .label {{
            font-size: 0.6875rem;
            color: var(--text-muted);
            text-transform: uppercase;
            letter-spacing: 0.1em;
            font-weight: 600;
        }}
        .device-item .value {{
            font-family: 'JetBrains Mono', 'Consolas', monospace;
            font-size: 0.9375rem;
            color: var(--primary);
            font-weight: 500;
        }}

        /* Stats Grid */
        .stats-grid {{
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
            gap: 20px;
            margin-bottom: 32px;
        }}
        .stat-card {{
            background: var(--bg-card);
            border: 1px solid var(--border);
            border-radius: 16px;
            padding: 24px;
            text-align: center;
            backdrop-filter: blur(16px);
            transition: all 0.3s ease;
            position: relative;
            overflow: hidden;
        }}
        .stat-card:hover {{
            transform: translateY(-4px);
            border-color: var(--border-hover);
            box-shadow: var(--glow);
        }}
        .stat-card::before {{
            content: '';
            position: absolute;
            top: 0; left: 0; right: 0;
            height: 2px;
            background: linear-gradient(90deg, transparent, var(--primary), transparent);
        }}
        .stat-value {{
            font-family: 'JetBrains Mono', 'Consolas', monospace;
            font-size: 2.5rem;
            font-weight: 700;
            line-height: 1.2;
            margin-bottom: 8px;
        }}
        .stat-value.success {{ color: var(--success); text-shadow: 0 0 20px rgba(0, 255, 136, 0.4); }}
        .stat-value.warning {{ color: var(--warning); text-shadow: 0 0 20px rgba(255, 215, 0, 0.4); }}
        .stat-value.critical {{ color: var(--critical); text-shadow: 0 0 20px rgba(255, 51, 102, 0.4); }}
        .stat-value.info {{ color: var(--primary); text-shadow: 0 0 20px rgba(0, 245, 255, 0.4); }}
        .stat-label {{
            font-size: 0.75rem;
            color: var(--text-muted);
            text-transform: uppercase;
            letter-spacing: 0.08em;
            font-weight: 600;
        }}

        /* Cards */
        .card {{
            background: var(--bg-card);
            border: 1px solid var(--border);
            border-radius: 16px;
            padding: 28px;
            margin-bottom: 28px;
            backdrop-filter: blur(16px);
            transition: all 0.3s ease;
        }}
        .card:hover {{
            border-color: var(--border-hover);
            box-shadow: 0 12px 40px rgba(0, 0, 0, 0.3);
        }}
        .card-header {{
            display: flex;
            align-items: center;
            gap: 14px;
            margin-bottom: 24px;
            padding-bottom: 16px;
            border-bottom: 1px solid var(--border);
        }}
        .card-icon {{
            width: 42px;
            height: 42px;
            background: linear-gradient(135deg, rgba(0, 245, 255, 0.15), rgba(255, 0, 255, 0.1));
            border: 1px solid rgba(0, 245, 255, 0.25);
            border-radius: 10px;
            display: flex;
            align-items: center;
            justify-content: center;
        }}
        .card-icon svg {{ width: 20px; height: 20px; stroke: var(--primary); }}
        .card-title {{
            font-size: 1rem;
            font-weight: 700;
            color: var(--text-primary);
            letter-spacing: 0.04em;
            text-transform: uppercase;
        }}

        /* Command Results */
        .command-item {{
            background: rgba(0, 0, 0, 0.25);
            border: 1px solid var(--border);
            border-radius: 12px;
            margin-bottom: 16px;
            overflow: hidden;
            transition: all 0.2s ease;
        }}
        .command-item:hover {{
            border-color: var(--border-hover);
        }}
        .command-header {{
            display: flex;
            align-items: center;
            justify-content: space-between;
            padding: 16px 20px;
            background: rgba(0, 0, 0, 0.2);
            cursor: pointer;
        }}
        .command-header:hover {{
            background: rgba(0, 245, 255, 0.05);
        }}
        .command-info {{
            display: flex;
            align-items: center;
            gap: 12px;
        }}
        .command-index {{
            font-family: 'JetBrains Mono', monospace;
            font-size: 0.75rem;
            color: var(--primary);
            background: rgba(0, 245, 255, 0.1);
            padding: 4px 10px;
            border-radius: 6px;
            font-weight: 600;
        }}
        .command-name {{
            font-weight: 600;
            color: var(--text-primary);
        }}
        .command-category {{
            font-size: 0.75rem;
            color: var(--text-muted);
            background: rgba(255, 255, 255, 0.05);
            padding: 4px 10px;
            border-radius: 6px;
        }}
        .command-status {{
            display: flex;
            align-items: center;
            gap: 12px;
        }}
        .status-badge {{
            font-size: 0.6875rem;
            font-weight: 700;
            padding: 5px 12px;
            border-radius: 6px;
            text-transform: uppercase;
            letter-spacing: 0.05em;
        }}
        .status-badge.success {{
            background: var(--success-bg);
            color: var(--success);
            border: 1px solid rgba(0, 255, 136, 0.3);
        }}
        .status-badge.failed {{
            background: var(--critical-bg);
            color: var(--critical);
            border: 1px solid rgba(255, 51, 102, 0.3);
        }}
        .command-duration {{
            font-family: 'JetBrains Mono', monospace;
            font-size: 0.8125rem;
            color: var(--text-muted);
        }}
        .command-body {{
            padding: 20px;
            border-top: 1px solid var(--border);
        }}
        .command-meta {{
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(200px, 1fr));
            gap: 12px;
            margin-bottom: 16px;
        }}
        .meta-item {{
            font-size: 0.8125rem;
        }}
        .meta-item .label {{
            color: var(--text-muted);
            margin-right: 8px;
        }}
        .meta-item .value {{
            font-family: 'JetBrains Mono', monospace;
            color: var(--primary);
        }}
        .command-output {{
            background: rgba(0, 0, 0, 0.4);
            border: 1px solid var(--border);
            border-radius: 8px;
            padding: 16px 20px;
            font-family: 'JetBrains Mono', 'Consolas', monospace;
            font-size: 0.75rem;
            line-height: 1.8;
            overflow-x: auto;
            max-height: 400px;
            overflow-y: auto;
            white-space: pre-wrap;
            word-break: break-word;
        }}
        .command-output::-webkit-scrollbar {{
            width: 8px;
            height: 8px;
        }}
        .command-output::-webkit-scrollbar-track {{
            background: rgba(0, 0, 0, 0.3);
            border-radius: 4px;
        }}
        .command-output::-webkit-scrollbar-thumb {{
            background: var(--primary);
            border-radius: 4px;
            opacity: 0.5;
        }}

        /* Iteration Header */
        .iteration-header {{
            background: linear-gradient(90deg, rgba(0, 245, 255, 0.1), transparent);
            border: 1px solid var(--border);
            border-radius: 12px;
            padding: 16px 24px;
            margin: 24px 0 16px 0;
            display: flex;
            align-items: center;
            gap: 12px;
        }}
        .iteration-badge {{
            font-family: 'JetBrains Mono', monospace;
            font-size: 0.875rem;
            font-weight: 700;
            color: var(--accent);
            background: rgba(255, 0, 255, 0.15);
            padding: 6px 14px;
            border-radius: 8px;
            border: 1px solid rgba(255, 0, 255, 0.3);
        }}
        .iteration-title {{
            font-size: 1rem;
            font-weight: 600;
            color: var(--text-primary);
        }}

        /* TAC Section */
        .tac-section {{
            background: linear-gradient(135deg, rgba(255, 215, 0, 0.05), rgba(255, 0, 255, 0.05));
            border: 1px solid rgba(255, 215, 0, 0.2);
            border-radius: 16px;
            padding: 28px;
            margin-top: 32px;
        }}
        .tac-grid {{
            display: grid;
            grid-template-columns: repeat(auto-fit, minmax(300px, 1fr));
            gap: 20px;
            margin-top: 20px;
        }}
        .tac-item {{
            background: rgba(0, 0, 0, 0.3);
            border-radius: 10px;
            padding: 18px;
            border-left: 3px solid var(--primary);
        }}
        .tac-item h4 {{
            font-size: 0.875rem;
            font-weight: 600;
            color: var(--primary);
            margin-bottom: 8px;
        }}
        .tac-item p {{
            font-size: 0.8125rem;
            color: var(--text-secondary);
            line-height: 1.6;
        }}

        /* Footer */
        footer {{
            text-align: center;
            padding: 32px 24px;
            margin-top: 40px;
            border-top: 1px solid var(--border);
        }}
        footer p {{
            font-size: 0.875rem;
            color: var(--text-muted);
            margin: 6px 0;
        }}
        footer .brand {{
            background: linear-gradient(90deg, var(--primary), var(--accent));
            -webkit-background-clip: text;
            -webkit-text-fill-color: transparent;
            background-clip: text;
            font-weight: 700;
        }}

        @media print {{
            body {{ background: white; color: black; }}
            .ambient-bg {{ display: none; }}
            .card {{ border: 1px solid #ddd; box-shadow: none; page-break-inside: avoid; }}
            .command-output {{ max-height: none; }}
        }}
    </style>
</head>
<body>
    <div class="ambient-bg"></div>
    <div class="container">
        <header class="report-header">
            <div class="header-top">
                <div class="brand">
                    <div class="logo">
                        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <path d="M12 2L2 7l10 5 10-5-10-5z"/>
                            <path d="M2 17l10 5 10-5"/>
                            <path d="M2 12l10 5 10-5"/>
                        </svg>
                    </div>
                    <div class="brand-text">
                        <h1>PA-DIAG REPORT</h1>
                        <p>Enterprise Firewall Diagnostic Collector</p>
                    </div>
                </div>
                <div class="report-meta">
                    <span class="meta-date">Generated: {}</span>
                    <span class="meta-badge">
                        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                            <rect x="3" y="11" width="18" height="11" rx="2" ry="2"/>
                            <path d="M7 11V7a5 5 0 0 1 10 0v4"/>
                        </svg>
                        Session: {}
                    </span>
                </div>
            </div>
            <div class="header-title">
                <h2>Firewall Diagnostic Collection Report</h2>
                <p class="subtitle">PBP · Peak Congestion · CTD Analysis</p>
            </div>
            <div class="device-grid">
                <div class="device-item">
                    <span class="label">Firewall Host</span>
                    <span class="value">{}</span>
                </div>
                <div class="device-item">
                    <span class="label">Hostname</span>
                    <span class="value">{}</span>
                </div>
                <div class="device-item">
                    <span class="label">Username</span>
                    <span class="value">{}</span>
                </div>
                <div class="device-item">
                    <span class="label">Session Start</span>
                    <span class="value">{}</span>
                </div>
            </div>
        </header>

        <div class="stats-grid">
            <div class="stat-card">
                <div class="stat-value info">{}</div>
                <div class="stat-label">Total Commands</div>
            </div>
            <div class="stat-card">
                <div class="stat-value success">{}</div>
                <div class="stat-label">Successful</div>
            </div>
            <div class="stat-card">
                <div class="stat-value {}">{}</div>
                <div class="stat-label">Failed</div>
            </div>
            <div class="stat-card">
                <div class="stat-value info">{}</div>
                <div class="stat-label">Iterations</div>
            </div>
            <div class="stat-card">
                <div class="stat-value {}">{}</div>
                <div class="stat-label">Success Rate</div>
            </div>
        </div>

        {}

        {}

        {}

        <div class="tac-section">
            <div class="card-header" style="border-bottom: none; margin-bottom: 0; padding-bottom: 0;">
                <div class="card-icon">
                    <svg viewBox="0 0 24 24" fill="none" stroke-width="2">
                        <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/>
                        <polyline points="14 2 14 8 20 8"/>
                        <line x1="16" y1="13" x2="8" y2="13"/>
                        <line x1="16" y1="17" x2="8" y2="17"/>
                    </svg>
                </div>
                <h2 class="card-title">TAC Analysis Guide</h2>
            </div>
            <div class="tac-grid">
                <div class="tac-item">
                    <h4>PBP (Packet Buffer Protection)</h4>
                    <p>Check 'show session packet-buffer-protection' for activated sessions. Look for 'pktbuf' and 'pbp' patterns in global counters.</p>
                </div>
                <div class="tac-item">
                    <h4>Peak Congestion</h4>
                    <p>Review 'show running resource-monitor ingress-backlogs' for backlog growth. Monitor POW utilization and counter deltas.</p>
                </div>
                <div class="tac-item">
                    <h4>CTD Analysis</h4>
                    <p>Review threat log entries for patterns. Check WildFire and antivirus statistics for anomalies.</p>
                </div>
                <div class="tac-item">
                    <h4>pkt_inconsist Tracking</h4>
                    <p>Monitor growth rate: >1000/sec is CRITICAL, >100/sec is WARNING, >10/sec requires monitoring.</p>
                </div>
            </div>
        </div>

        <footer>
            <p><span class="brand">PA-DIAG REPORT</span></p>
            <p style="margin-top: 8px;">Enterprise Firewall Diagnostic Collector</p>
            <p style="margin-top: 12px; font-size: 0.8125rem;">Report generated: {}</p>
            <p style="margin-top: 16px; font-size: 0.875rem; color: var(--primary);">VERTEX Enterprise Network Analysis Suite</p>
        </footer>
    </div>

    <script>
        // Toggle command output visibility
        document.querySelectorAll('.command-header').forEach(header => {{
            header.addEventListener('click', () => {{
                const body = header.nextElementSibling;
                if (body && body.classList.contains('command-body')) {{
                    body.style.display = body.style.display === 'none' ? 'block' : 'none';
                }}
            }});
        }});
    </script>
</body>
</html>"##,
        Local::now().format("%B %d, %Y at %H:%M:%S"),
        summary.session_id,
        firewall_host,
        summary.firewall_hostname.as_deref().unwrap_or("Unknown"),
        summary.username,
        summary.session_start,
        summary.total_commands,
        summary.successful_commands,
        if summary.failed_commands > 0 { "critical" } else { "success" },
        summary.failed_commands,
        summary.total_iterations,
        if success_rate >= 90 { "success" } else if success_rate >= 70 { "warning" } else { "critical" },
        format!("{}%", success_rate),
        baseline_html,
        loop_html,
        trend_html,
        Local::now().format("%Y-%m-%d %H:%M:%S")
    )
}

/// Generate command sections HTML
fn generate_command_sections(results: &[CommandResult], section_title: &str) -> String {
    if results.is_empty() {
        return String::new();
    }

    let mut html = format!(r#"
        <div class="card">
            <div class="card-header">
                <div class="card-icon">
                    <svg viewBox="0 0 24 24" fill="none" stroke-width="2">
                        <polyline points="4 17 10 11 4 5"/>
                        <line x1="12" y1="19" x2="20" y2="19"/>
                    </svg>
                </div>
                <h2 class="card-title">{}</h2>
            </div>
    "#, section_title);

    for (idx, result) in results.iter().enumerate() {
        let status_class = if result.success { "success" } else { "failed" };
        let status_text = if result.success { "SUCCESS" } else { "FAILED" };
        let escaped_output = html_escape(&result.output);

        html.push_str(&format!(r#"
            <div class="command-item">
                <div class="command-header">
                    <div class="command-info">
                        <span class="command-index">#{}</span>
                        <span class="command-name">{}</span>
                        <span class="command-category">{}</span>
                    </div>
                    <div class="command-status">
                        <span class="status-badge {}">{}</span>
                        <span class="command-duration">{} ms</span>
                    </div>
                </div>
                <div class="command-body">
                    <div class="command-meta">
                        <div class="meta-item">
                            <span class="label">Command:</span>
                            <span class="value">{}</span>
                        </div>
                        <div class="meta-item">
                            <span class="label">Timestamp:</span>
                            <span class="value">{}</span>
                        </div>
                    </div>
                    <div class="command-output">{}</div>
                </div>
            </div>
        "#,
            idx + 1,
            html_escape(&result.name),
            html_escape(&result.category),
            status_class,
            status_text,
            result.duration_ms,
            html_escape(&result.command),
            result.timestamp,
            if escaped_output.is_empty() { "(no output)".to_string() } else { escaped_output }
        ));
    }

    html.push_str("</div>");
    html
}

/// Generate loop sections HTML
fn generate_loop_sections(loop_results: &[Vec<CommandResult>], _total_iterations: u32) -> String {
    if loop_results.is_empty() {
        return String::new();
    }

    let total_iterations = loop_results.len();

    let mut html = String::from(r#"
        <div class="card">
            <div class="card-header">
                <div class="card-icon">
                    <svg viewBox="0 0 24 24" fill="none" stroke-width="2">
                        <polyline points="23 4 23 10 17 10"/>
                        <polyline points="1 20 1 14 7 14"/>
                        <path d="M3.51 9a9 9 0 0 1 14.85-3.36L23 10M1 14l4.64 4.36A9 9 0 0 0 20.49 15"/>
                    </svg>
                </div>
                <h2 class="card-title">Continuous Monitoring Loop Results</h2>
            </div>
    "#);

    for (iteration, results) in loop_results.iter().enumerate() {
        html.push_str(&format!(r#"
            <div class="iteration-header">
                <span class="iteration-badge">Iteration {}</span>
                <span class="iteration-title">of {} total iterations</span>
            </div>
        "#, iteration + 1, total_iterations));

        for (idx, result) in results.iter().enumerate() {
            let status_class = if result.success { "success" } else { "failed" };
            let status_text = if result.success { "SUCCESS" } else { "FAILED" };
            let escaped_output = html_escape(&result.output);

            html.push_str(&format!(r#"
                <div class="command-item">
                    <div class="command-header">
                        <div class="command-info">
                            <span class="command-index">#{}</span>
                            <span class="command-name">{}</span>
                            <span class="command-category">{}</span>
                        </div>
                        <div class="command-status">
                            <span class="status-badge {}">{}</span>
                            <span class="command-duration">{} ms</span>
                        </div>
                    </div>
                    <div class="command-body" style="display: none;">
                        <div class="command-meta">
                            <div class="meta-item">
                                <span class="label">Command:</span>
                                <span class="value">{}</span>
                            </div>
                            <div class="meta-item">
                                <span class="label">Timestamp:</span>
                                <span class="value">{}</span>
                            </div>
                        </div>
                        <div class="command-output">{}</div>
                    </div>
                </div>
            "#,
                idx + 1,
                html_escape(&result.name),
                html_escape(&result.category),
                status_class,
                status_text,
                result.duration_ms,
                html_escape(&result.command),
                result.timestamp,
                if escaped_output.is_empty() { "(no output)".to_string() } else { escaped_output }
            ));
        }
    }

    html.push_str("</div>");
    html
}

/// Generate print-optimized HTML for PDF export
fn generate_pdf_html_report(summary: &DiagnosticSummary, firewall_host: &str) -> String {
    // Use the same HTML but with print-optimized styles
    let mut html = generate_html_report(summary, firewall_host);

    // Add print-specific styles
    let print_styles = r#"
    <style>
        @media print {
            * { -webkit-print-color-adjust: exact !important; print-color-adjust: exact !important; }
            body { background: #0a0e17 !important; }
            .ambient-bg { display: block !important; }
            .card, .stat-card, .command-item { break-inside: avoid; }
            .command-body { display: block !important; }
            .command-output { max-height: none !important; overflow: visible !important; }
        }
        @page {
            size: A4;
            margin: 1cm;
        }
    </style>
    "#;

    html = html.replace("</head>", &format!("{}</head>", print_styles));
    html
}

/// Escape HTML special characters
pub fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Format utilities for TAC-ready output
/// These utilities are provided for external use and future report enhancements
pub mod format {
    /// Format a duration in milliseconds to human-readable string
    #[allow(dead_code)]
    pub fn format_duration(ms: u64) -> String {
        if ms < 1000 {
            format!("{} ms", ms)
        } else if ms < 60000 {
            format!("{:.2} s", ms as f64 / 1000.0)
        } else {
            let minutes = ms / 60000;
            let seconds = (ms % 60000) / 1000;
            format!("{}m {}s", minutes, seconds)
        }
    }

    /// Truncate a string to a maximum length with ellipsis
    #[allow(dead_code)]
    pub fn truncate(s: &str, max_len: usize) -> String {
        if s.len() <= max_len {
            s.to_string()
        } else {
            format!("{}...", &s[..max_len - 3])
        }
    }

    /// Count lines in output
    #[allow(dead_code)]
    pub fn line_count(s: &str) -> usize {
        s.lines().count()
    }
}
