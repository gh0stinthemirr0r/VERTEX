//! ═══════════════════════════════════════════════════════════════════════════════════════════════════
//! PA-DIAGNOSTICS - Tauri Commands V2
//! ═══════════════════════════════════════════════════════════════════════════════════════════════════
//!
//! Enterprise-grade analysis command handlers for Tauri frontend integration.
//! Exposes V2 analysis engine capabilities through async commands.

use super::analysis_engine_v2::{
    AnomalySeverity, EscalationUrgency, HealthStatus, SystemAnalysisResult,
};
use super::analysis_integration_v2::{
    generate_report, perform_comprehensive_analysis_v2, ReportFormat,
};
use super::diagnostics::DiagnosticSummary;
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::panic::catch_unwind;
use std::path::PathBuf;

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// RESPONSE STRUCTURES
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

/// V2 Analysis result wrapper for frontend consumption
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisResultV2 {
    pub success: bool,
    pub analysis: Option<SystemAnalysisResult>,
    pub error: Option<String>,
    pub execution_time_ms: u64,
}

/// V2 Analysis summary for quick display
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisSummaryV2 {
    pub overall_health_score: f64,
    pub health_status: String,
    pub total_metrics: usize,
    pub critical_metrics: usize,
    pub warning_metrics: usize,
    pub healthy_metrics: usize,
    pub total_anomalies: usize,
    pub critical_anomalies: usize,
    pub key_findings: Vec<String>,
    pub immediate_actions: Vec<String>,
    pub tac_escalation_recommended: bool,
    pub tac_urgency: String,
}

/// Export result for V2 analysis reports
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExportResultV2 {
    pub success: bool,
    pub path: String,
    pub format: String,
    pub file_size_bytes: u64,
    pub error: Option<String>,
}

/// Metric detail for frontend display
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricDetailV2 {
    pub name: String,
    pub display_name: String,
    pub category: String,
    pub unit: String,
    pub health_score: f64,
    pub health_status: String,
    pub current_value: f64,
    pub trend_direction: String,
    pub trend_strength: String,
    pub anomaly_count: usize,
    pub sparkline_data: Vec<f64>,
    pub key_insights: Vec<String>,
}

/// Correlation insight for frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelationInsightV2 {
    pub metric_a: String,
    pub metric_b: String,
    pub correlation_type: String,
    pub strength: f64,
    pub significance: String,
    pub implication: String,
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// HELPER FUNCTIONS
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

/// Get the logs directory
fn get_logs_dir() -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("logs")
}

/// Write to runtime log
fn write_runtime_log(message: &str) {
    use std::fs::{self, OpenOptions};
    use std::io::Write as IoWrite;

    let log_path = get_logs_dir().join("runtime.log");

    if let Some(parent) = log_path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
    {
        let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
        let _ = writeln!(file, "[{}] [V2] {}", timestamp, message);
    }
}

/// Convert internal health status to string
fn health_status_to_string(status: &HealthStatus) -> String {
    match status {
        HealthStatus::Excellent => "Excellent".to_string(),
        HealthStatus::Good => "Good".to_string(),
        HealthStatus::Fair => "Fair".to_string(),
        HealthStatus::Poor => "Poor".to_string(),
        HealthStatus::Critical => "Critical".to_string(),
    }
}

/// Convert escalation urgency to string
fn urgency_to_string(urgency: &EscalationUrgency) -> String {
    match urgency {
        EscalationUrgency::Immediate => "Immediate (P1)".to_string(),
        EscalationUrgency::Urgent => "Urgent (P2)".to_string(),
        EscalationUrgency::Normal => "Normal (P3)".to_string(),
        EscalationUrgency::None => "None".to_string(),
    }
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// TAURI COMMANDS
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

/// Run comprehensive V2 analysis on diagnostic data
/// 
/// This is the main entry point for enterprise-grade analysis.
/// Returns full SystemAnalysisResult with all metrics, correlations, and insights.
#[tauri::command]
pub async fn run_analysis_v2(summary: DiagnosticSummary) -> Result<AnalysisResultV2, String> {
    write_runtime_log("Starting V2 comprehensive analysis...");
    let start_time = std::time::Instant::now();

    // Run analysis with panic protection
    let result = catch_unwind(std::panic::AssertUnwindSafe(|| {
        perform_comprehensive_analysis_v2(&summary)
    }));

    let execution_time_ms = start_time.elapsed().as_millis() as u64;

    match result {
        Ok(analysis) => {
            write_runtime_log(&format!(
                "V2 Analysis complete in {}ms: {} metrics, health={:.1}",
                execution_time_ms,
                analysis.metrics.len(),
                analysis.system_health.overall_score
            ));

            Ok(AnalysisResultV2 {
                success: true,
                analysis: Some(analysis),
                error: None,
                execution_time_ms,
            })
        }
        Err(e) => {
            let error_msg = format!("Analysis panic: {:?}", e);
            write_runtime_log(&format!("V2 Analysis FAILED: {}", error_msg));

            Ok(AnalysisResultV2 {
                success: false,
                analysis: None,
                error: Some(error_msg),
                execution_time_ms,
            })
        }
    }
}

/// Get quick summary of V2 analysis
/// 
/// Lighter-weight than full analysis, suitable for dashboard display.
#[tauri::command]
pub async fn get_analysis_summary_v2(
    summary: DiagnosticSummary,
) -> Result<AnalysisSummaryV2, String> {
    write_runtime_log("Generating V2 analysis summary...");

    let result = catch_unwind(std::panic::AssertUnwindSafe(|| {
        perform_comprehensive_analysis_v2(&summary)
    }));

    match result {
        Ok(analysis) => {
            let critical_metrics = analysis
                .metrics
                .values()
                .filter(|m| matches!(m.health_score.status, HealthStatus::Critical))
                .count();

            let warning_metrics = analysis
                .metrics
                .values()
                .filter(|m| matches!(m.health_score.status, HealthStatus::Poor | HealthStatus::Fair))
                .count();

            let healthy_metrics = analysis
                .metrics
                .values()
                .filter(|m| {
                    matches!(
                        m.health_score.status,
                        HealthStatus::Excellent | HealthStatus::Good
                    )
                })
                .count();

            let critical_anomalies = analysis
                .metrics
                .values()
                .flat_map(|m| &m.anomaly_detection.anomalies)
                .filter(|a| matches!(a.severity, AnomalySeverity::Critical))
                .count();

            let total_anomalies: usize = analysis
                .metrics
                .values()
                .map(|m| m.anomaly_detection.anomalies.len())
                .sum();

            Ok(AnalysisSummaryV2 {
                overall_health_score: analysis.system_health.overall_score,
                health_status: health_status_to_string(&analysis.system_health.status),
                total_metrics: analysis.metrics.len(),
                critical_metrics,
                warning_metrics,
                healthy_metrics,
                total_anomalies,
                critical_anomalies,
                key_findings: analysis.executive_summary.key_findings.clone(),
                immediate_actions: analysis.executive_summary.immediate_actions.clone(),
                tac_escalation_recommended: analysis.tac_readiness.escalation_recommended,
                tac_urgency: urgency_to_string(&analysis.tac_readiness.urgency),
            })
        }
        Err(e) => Err(format!("Analysis failed: {:?}", e)),
    }
}

/// Export V2 analysis report to file
/// 
/// Supported formats: html, json, markdown, text, tac_bundle
#[tauri::command]
pub async fn export_analysis_v2(
    summary: DiagnosticSummary,
    format: String,
) -> Result<ExportResultV2, String> {
    write_runtime_log(&format!("Exporting V2 analysis in {} format...", format));

    let report_format = match format.to_lowercase().as_str() {
        "html" => ReportFormat::Html,
        "json" => ReportFormat::Json,
        "markdown" | "md" => ReportFormat::Markdown,
        "text" | "txt" => ReportFormat::Text,
        "tac" | "tac_bundle" => ReportFormat::TacBundle,
        _ => {
            return Ok(ExportResultV2 {
                success: false,
                path: String::new(),
                format,
                file_size_bytes: 0,
                error: Some("Unknown format. Use: html, json, markdown, text, or tac_bundle".to_string()),
            });
        }
    };

    // Run analysis
    let analysis = match catch_unwind(std::panic::AssertUnwindSafe(|| {
        perform_comprehensive_analysis_v2(&summary)
    })) {
        Ok(a) => a,
        Err(e) => {
            return Ok(ExportResultV2 {
                success: false,
                path: String::new(),
                format,
                file_size_bytes: 0,
                error: Some(format!("Analysis failed: {:?}", e)),
            });
        }
    };

    // Generate report content
    let content = generate_report(&analysis, report_format.clone());

    // Determine extension
    let ext = match report_format {
        ReportFormat::Html => "html",
        ReportFormat::Json => "json",
        ReportFormat::Markdown => "md",
        ReportFormat::Text => "txt",
        ReportFormat::TacBundle => "tac.txt",
        ReportFormat::Csv => "csv",
    };

    // Create output file
    let log_dir = get_logs_dir();
    let timestamp = Local::now().format("%Y%m%d_%H%M%S");
    let sanitized_host = summary
        .firewall_host
        .replace('.', "_")
        .replace(':', "_")
        .replace('/', "_");

    let filename = format!("PA_Analysis_V2_{}_{}.{}", sanitized_host, timestamp, ext);
    let filepath = log_dir.join(&filename);

    // Ensure directory exists
    if let Err(e) = std::fs::create_dir_all(&log_dir) {
        return Ok(ExportResultV2 {
            success: false,
            path: String::new(),
            format,
            file_size_bytes: 0,
            error: Some(format!("Failed to create log directory: {}", e)),
        });
    }

    // Write file
    let content_bytes = content.as_bytes();
    if let Err(e) = std::fs::write(&filepath, content_bytes) {
        return Ok(ExportResultV2 {
            success: false,
            path: String::new(),
            format,
            file_size_bytes: 0,
            error: Some(format!("Failed to write report: {}", e)),
        });
    }

    write_runtime_log(&format!(
        "V2 report exported to: {} ({} bytes)",
        filepath.display(),
        content_bytes.len()
    ));

    Ok(ExportResultV2 {
        success: true,
        path: filepath.to_string_lossy().to_string(),
        format,
        file_size_bytes: content_bytes.len() as u64,
        error: None,
    })
}

/// Export all V2 analysis report formats at once
#[tauri::command]
pub async fn export_all_analysis_v2(
    summary: DiagnosticSummary,
) -> Result<Vec<ExportResultV2>, String> {
    write_runtime_log("Exporting all V2 analysis formats...");

    let mut results = Vec::new();
    let formats = ["html", "json", "markdown", "text", "tac_bundle"];

    for format in formats {
        let result = export_analysis_v2(summary.clone(), format.to_string()).await?;
        results.push(result);
    }

    Ok(results)
}

/// Get detailed metric information for frontend
#[tauri::command]
pub async fn get_metric_details_v2(
    summary: DiagnosticSummary,
    metric_name: String,
) -> Result<Option<MetricDetailV2>, String> {
    let result = catch_unwind(std::panic::AssertUnwindSafe(|| {
        perform_comprehensive_analysis_v2(&summary)
    }));

    match result {
        Ok(analysis) => {
            if let Some(metric) = analysis.metrics.get(&metric_name) {
                let trend_direction = format!("{:?}", metric.trend_analysis.trend_direction);
                let trend_strength = if metric.trend_analysis.linear.r_squared > 0.8 {
                    "Strong"
                } else if metric.trend_analysis.linear.r_squared > 0.5 {
                    "Moderate"
                } else {
                    "Weak"
                }
                .to_string();

                let key_insights: Vec<String> = metric
                    .health_score
                    .risk_factors
                    .iter()
                    .map(|r| format!("[{:?}] {}", r.severity, r.description))
                    .collect();

                Ok(Some(MetricDetailV2 {
                    name: metric_name.clone(),
                    display_name: metric_name.replace('_', " ").to_uppercase(),
                    category: "General".to_string(),
                    unit: metric.unit.clone(),
                    health_score: metric.health_score.overall_score,
                    health_status: health_status_to_string(&metric.health_score.status),
                    current_value: metric.statistics.mean,
                    trend_direction,
                    trend_strength,
                    anomaly_count: metric.anomaly_detection.anomalies.len(),
                    sparkline_data: metric.sparkline.clone(),
                    key_insights,
                }))
            } else {
                Ok(None)
            }
        }
        Err(e) => Err(format!("Analysis failed: {:?}", e)),
    }
}

/// Get correlation insights for frontend display
#[tauri::command]
pub async fn get_correlations_v2(
    summary: DiagnosticSummary,
) -> Result<Vec<CorrelationInsightV2>, String> {
    let result = catch_unwind(std::panic::AssertUnwindSafe(|| {
        perform_comprehensive_analysis_v2(&summary)
    }));

    match result {
        Ok(analysis) => {
            let mut insights = Vec::new();

            for rel in &analysis.correlations.significant_relationships {
                insights.push(CorrelationInsightV2 {
                    metric_a: rel.metrics.0.clone(),
                    metric_b: rel.metrics.1.clone(),
                    correlation_type: "Significant".to_string(),
                    strength: rel.strength,
                    significance: if rel.strength.abs() > 0.8 {
                        "Highly Significant"
                    } else if rel.strength.abs() > 0.6 {
                        "Very Significant"
                    } else if rel.strength.abs() > 0.4 {
                        "Significant"
                    } else {
                        "Moderate"
                    }
                    .to_string(),
                    implication: rel.description.clone(),
                });
            }

            Ok(insights)
        }
        Err(e) => Err(format!("Analysis failed: {:?}", e)),
    }
}

/// Check if TAC escalation is recommended
#[tauri::command]
pub async fn check_tac_escalation_v2(summary: DiagnosticSummary) -> Result<bool, String> {
    let result = catch_unwind(std::panic::AssertUnwindSafe(|| {
        perform_comprehensive_analysis_v2(&summary)
    }));

    match result {
        Ok(analysis) => Ok(analysis.tac_readiness.escalation_recommended),
        Err(e) => Err(format!("Analysis failed: {:?}", e)),
    }
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// COMMAND REGISTRATION
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

/// Get all V2 commands for Tauri registration
///
/// Add to main.rs:
/// ```rust,ignore
/// .invoke_handler(tauri::generate_handler![
///     // ... existing commands ...
///     commands_v2::run_analysis_v2,
///     commands_v2::get_analysis_summary_v2,
///     commands_v2::export_analysis_v2,
///     commands_v2::export_all_analysis_v2,
///     commands_v2::get_metric_details_v2,
///     commands_v2::get_correlations_v2,
///     commands_v2::check_tac_escalation_v2,
/// ])
/// ```
#[allow(dead_code)] // Documentation helper function - lists available V2 commands
pub fn get_v2_command_names() -> Vec<&'static str> {
    vec![
        "run_analysis_v2",
        "get_analysis_summary_v2",
        "export_analysis_v2",
        "export_all_analysis_v2",
        "get_metric_details_v2",
        "get_correlations_v2",
        "check_tac_escalation_v2",
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_status_to_string() {
        assert_eq!(health_status_to_string(&HealthStatus::Excellent), "Excellent");
        assert_eq!(health_status_to_string(&HealthStatus::Critical), "Critical");
    }
}
