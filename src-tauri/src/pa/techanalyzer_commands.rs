//! Tech Analyzer Tauri Commands
//!
//! Tauri command handlers for Tech Analyzer functionality.

use crate::pa::techanalyzer::{
    TechAnalyzerEngine, TechSupportInput, AnalysisEvent, AnalysisStatus,
    ReportFormat, Severity, SessionSummary, TechFinding, TechAnalysisScore,
    ComparisonResult, TechAnalyzerError, TechSupportInputWithCleanup,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tauri::State;
use tokio::sync::{mpsc, RwLock};
use tracing::{debug, info, error};

// ============================================================================
// State Management
// ============================================================================

/// Shared state for Tech Analyzer
pub struct TechAnalyzerState {
    pub engine: Arc<RwLock<TechAnalyzerEngine>>,
}

impl Default for TechAnalyzerState {
    fn default() -> Self {
        Self::new()
    }
}

impl TechAnalyzerState {
    pub fn new() -> Self {
        Self {
            engine: Arc::new(RwLock::new(TechAnalyzerEngine::new())),
        }
    }
}

// ============================================================================
// Response Types
// ============================================================================

#[derive(Debug, Serialize)]
pub struct AnalysisStartResponse {
    pub session_id: String,
    pub status: String,
    pub message: String,
}

#[derive(Debug, Serialize)]
pub struct SessionListResponse {
    pub sessions: Vec<SessionSummary>,
    pub total: usize,
}

#[derive(Debug, Serialize)]
pub struct FindingsResponse {
    pub session_id: String,
    pub findings: Vec<TechFinding>,
    pub total: usize,
}

#[derive(Debug, Serialize)]
pub struct SessionResponse {
    pub session_id: String,
    pub filename: String,
    pub status: String,
    pub created_at: String,
    pub firewall_hostname: Option<String>,
    pub score: Option<u8>,
    pub findings_summary: FindingsSummary,
    pub results: Option<SessionResults>,
}

#[derive(Debug, Serialize)]
pub struct FindingsSummary {
    pub critical: usize,
    pub high: usize,
    pub medium: usize,
    pub low: usize,
    pub info: usize,
}

#[derive(Debug, Serialize)]
pub struct SessionResults {
    pub completed_at: Option<String>,
    pub score: Option<TechAnalysisScore>,
}

// ============================================================================
// Analysis Commands
// ============================================================================

/// Analyze a tech support file from a path (for file dialog selection)
#[tauri::command]
pub async fn techanalyzer_analyze_file(
    state: State<'_, Arc<TechAnalyzerState>>,
    file_path: String,
) -> Result<AnalysisStartResponse, String> {
    info!("Tech Analyzer: Starting analysis of file: {}", file_path);

    // Validate file extension
    if !file_path.ends_with(".tgz") && !file_path.ends_with(".tar.gz") {
        return Err("Invalid file type. Please select a .tgz or .tar.gz file.".to_string());
    }

    let (tx, _rx) = mpsc::channel::<AnalysisEvent>(100);

    let engine = state.engine.read().await;
    let session = engine
        .analyze_tgz(&file_path, tx)
        .await
        .map_err(|e| e.to_string())?;

    let session_id = session.id.clone();

    // Spawn background task to run analysis
    let session_clone = Arc::clone(&session);
    tokio::spawn(async move {
        if let Err(e) = session_clone.start().await {
            error!("Analysis failed for session {}: {}", session_clone.id, e);
        }
    });

    Ok(AnalysisStartResponse {
        session_id,
        status: "started".to_string(),
        message: "Analysis started successfully".to_string(),
    })
}

/// List all analysis sessions
#[tauri::command]
pub async fn techanalyzer_list_sessions(
    state: State<'_, Arc<TechAnalyzerState>>,
    limit: Option<usize>,
) -> Result<SessionListResponse, String> {
    debug!("Tech Analyzer: Listing sessions");

    let engine = state.engine.read().await;
    let mut sessions = engine.list_sessions().await;

    // Sort by created_at descending
    sessions.sort_by(|a, b| b.created_at.cmp(&a.created_at));

    // Apply limit if specified
    if let Some(limit) = limit {
        sessions.truncate(limit);
    }

    let total = sessions.len();

    Ok(SessionListResponse { sessions, total })
}

/// Get session details
#[tauri::command]
pub async fn techanalyzer_get_session(
    state: State<'_, Arc<TechAnalyzerState>>,
    session_id: String,
) -> Result<SessionResponse, String> {
    debug!("Tech Analyzer: Getting session {}", session_id);

    let engine = state.engine.read().await;
    let session = engine
        .get_session(&session_id)
        .await
        .ok_or_else(|| format!("Session not found: {}", session_id))?;

    let findings = session.get_findings(None).await;
    let findings_summary = FindingsSummary {
        critical: findings.iter().filter(|f| f.severity == Severity::Critical).count(),
        high: findings.iter().filter(|f| f.severity == Severity::High).count(),
        medium: findings.iter().filter(|f| f.severity == Severity::Medium).count(),
        low: findings.iter().filter(|f| f.severity == Severity::Low).count(),
        info: findings.iter().filter(|f| f.severity == Severity::Info).count(),
    };

    let results = session.get_results().await.map(|r| SessionResults {
        completed_at: r.completed_at.map(|dt| dt.to_rfc3339()),
        score: r.score.clone(),
    });

    Ok(SessionResponse {
        session_id: session.id.clone(),
        filename: session.input_filename(),
        status: format!("{:?}", session.status()),
        created_at: session.created_at.to_rfc3339(),
        firewall_hostname: session.firewall_hostname(),
        score: session.score(),
        findings_summary,
        results,
    })
}

/// Get findings for a session
#[tauri::command]
pub async fn techanalyzer_get_findings(
    state: State<'_, Arc<TechAnalyzerState>>,
    session_id: String,
    severity: Option<String>,
) -> Result<FindingsResponse, String> {
    debug!("Tech Analyzer: Getting findings for session {}", session_id);

    let engine = state.engine.read().await;
    let session = engine
        .get_session(&session_id)
        .await
        .ok_or_else(|| format!("Session not found: {}", session_id))?;

    // Convert severity string to enum
    let severity_filter = severity.and_then(|s| {
        match s.to_lowercase().as_str() {
            "critical" => Some(Severity::Critical),
            "high" => Some(Severity::High),
            "medium" => Some(Severity::Medium),
            "low" => Some(Severity::Low),
            "info" => Some(Severity::Info),
            _ => None,
        }
    });

    let findings = session.get_findings(severity_filter).await;
    let total = findings.len();

    Ok(FindingsResponse {
        session_id,
        findings,
        total,
    })
}

/// Delete a session
#[tauri::command]
pub async fn techanalyzer_delete_session(
    state: State<'_, Arc<TechAnalyzerState>>,
    session_id: String,
) -> Result<bool, String> {
    info!("Tech Analyzer: Deleting session {}", session_id);

    let engine = state.engine.read().await;
    let removed = engine.remove_session(&session_id).await;

    if removed {
        Ok(true)
    } else {
        Err(format!("Session not found: {}", session_id))
    }
}

/// Generate and download a report
#[tauri::command]
pub async fn techanalyzer_generate_report(
    state: State<'_, Arc<TechAnalyzerState>>,
    session_id: String,
    format: String,
    output_path: String,
) -> Result<String, String> {
    info!("Tech Analyzer: Generating {} report for session {}", format, session_id);

    let report_format = match format.to_lowercase().as_str() {
        "html" => ReportFormat::Html,
        "csv" => ReportFormat::Csv,
        "xlsx" => ReportFormat::Xlsx,
        "pdf" => ReportFormat::Pdf,
        _ => return Err(format!("Invalid report format: {}", format)),
    };

    let engine = state.engine.read().await;
    let report_data = engine
        .generate_report(&session_id, report_format)
        .await
        .map_err(|e| e.to_string())?;

    // Write to file
    std::fs::write(&output_path, &report_data)
        .map_err(|e| format!("Failed to write report: {}", e))?;

    Ok(output_path)
}

/// Compare two sessions
#[tauri::command]
pub async fn techanalyzer_compare_sessions(
    state: State<'_, Arc<TechAnalyzerState>>,
    baseline_id: String,
    comparison_id: String,
) -> Result<ComparisonResult, String> {
    info!("Tech Analyzer: Comparing sessions {} vs {}", baseline_id, comparison_id);

    let engine = state.engine.read().await;
    engine
        .compare_sessions(&baseline_id, &comparison_id)
        .await
        .map_err(|e| e.to_string())
}
