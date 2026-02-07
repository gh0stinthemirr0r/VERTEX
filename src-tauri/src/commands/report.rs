//! Report generation commands

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tauri::State;

use crate::commands::session::AppState;
use crate::core::scoring::HealthScore;
use crate::reporting::{
    ReportConfig, ReportContext, ReportEngine, ReportFormat as EngineFormat, ReportMetadata,
};

/// Report format
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReportFormat {
    Pdf,
    Excel,
    Json,
    ServiceNow,
    Jira,
}

/// Report generation request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GenerateReportRequest {
    pub session_id: String,
    pub format: ReportFormat,
    pub include_evidence: bool,
    pub include_recommendations: bool,
}

/// Report generation result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportResult {
    pub format: ReportFormat,
    pub filename: String,
    pub size_bytes: usize,
    pub data: String, // Base64 encoded
}

/// Build a `ReportContext` from an active diagnostic session.
pub(crate) fn build_report_context(
    diag_session: &crate::core::session::DiagnosticSession,
    findings: Vec<crate::core::findings::Finding>,
) -> ReportContext {
    let health_score = Some(HealthScore::calculate(&findings));
    let metadata = ReportMetadata {
        title: "PA-TACENG Diagnostic Report".to_string(),
        subtitle: Some(format!("Target: {}", diag_session.firewall_host)),
        generated_at: chrono::Utc::now(),
        author: "VERTEX Analysis Engine".to_string(),
        organization: None,
        reference_id: diag_session.id.clone(),
        firewall_host: diag_session.firewall_host.clone(),
        firewall_model: diag_session
            .system_identity
            .as_ref()
            .and_then(|s| s.model.clone()),
        panos_version: diag_session
            .system_identity
            .as_ref()
            .and_then(|s| s.version.clone()),
        version: env!("CARGO_PKG_VERSION").to_string(),
        custom_fields: HashMap::new(),
    };

    ReportContext {
        metadata,
        session: Some(diag_session.clone()),
        analysis: None,
        health_score,
        findings,
        insights: Vec::new(),
        recommendations: Vec::new(),
        system_identity: diag_session.system_identity.clone(),
        command_outputs: HashMap::new(),
        config: ReportConfig::default(),
    }
}

/// Generate a real PDF report using `reporting::PdfReportGenerator`.
#[tauri::command]
pub async fn generate_pdf(
    state: State<'_, AppState>,
    session_id: String,
) -> std::result::Result<ReportResult, String> {
    let session = state
        .session_manager
        .get_session(&session_id)
        .ok_or_else(|| format!("Session {} not found", session_id))?;

    let diag_session = session.to_diagnostic_session();
    let findings = session.get_findings();
    let context = build_report_context(&diag_session, findings);

    let engine = ReportEngine::new();
    let output = engine
        .generate_safe(EngineFormat::Pdf, context)
        .map_err(|e| format!("PDF generation failed: {}", e))?;

    Ok(ReportResult {
        format: ReportFormat::Pdf,
        filename: format!("taceng_report_{}.pdf", session_id),
        size_bytes: output.size_bytes,
        data: BASE64.encode(&output.data),
    })
}

/// Generate a real Excel (XLSX) report using `reporting::ExcelReportGenerator`.
#[tauri::command]
pub async fn generate_excel(
    state: State<'_, AppState>,
    session_id: String,
) -> std::result::Result<ReportResult, String> {
    let session = state
        .session_manager
        .get_session(&session_id)
        .ok_or_else(|| format!("Session {} not found", session_id))?;

    let diag_session = session.to_diagnostic_session();
    let findings = session.get_findings();
    let context = build_report_context(&diag_session, findings);

    let engine = ReportEngine::new();
    let output = engine
        .generate_safe(EngineFormat::Excel, context)
        .map_err(|e| format!("Excel generation failed: {}", e))?;

    Ok(ReportResult {
        format: ReportFormat::Excel,
        filename: format!("taceng_report_{}.xlsx", session_id),
        size_bytes: output.size_bytes,
        data: BASE64.encode(&output.data),
    })
}

/// Export to JSON
#[tauri::command]
pub async fn export_json(
    state: State<'_, AppState>,
    session_id: String,
) -> std::result::Result<ReportResult, String> {
    let session = state
        .session_manager
        .get_session(&session_id)
        .ok_or_else(|| format!("Session {} not found", session_id))?;

    let diag_session = session.to_diagnostic_session();
    let json = serde_json::to_string_pretty(&diag_session).map_err(|e| e.to_string())?;
    let bytes = json.as_bytes();

    Ok(ReportResult {
        format: ReportFormat::Json,
        filename: format!("taceng_export_{}.json", session_id),
        size_bytes: bytes.len(),
        data: BASE64.encode(bytes),
    })
}

/// Generate ServiceNow format
#[tauri::command]
pub async fn export_servicenow(
    state: State<'_, AppState>,
    session_id: String,
) -> std::result::Result<ReportResult, String> {
    let session = state
        .session_manager
        .get_session(&session_id)
        .ok_or_else(|| format!("Session {} not found", session_id))?;

    let diag_session = session.to_diagnostic_session();
    let findings = session.get_findings();

    let incident = serde_json::json!({
        "short_description": format!("Firewall Diagnostic Report - {}", diag_session.firewall_host),
        "description": format!("Automated diagnostic report generated by PA-TACENG\n\nSession: {}\nFindings: {}", diag_session.id, findings.len()),
        "impact": if findings.iter().any(|f| f.severity == crate::core::session::Severity::Critical) { 1 } else { 3 },
        "urgency": if findings.iter().any(|f| f.severity == crate::core::session::Severity::Critical) { 1 } else { 3 },
        "category": "Network",
        "subcategory": "Firewall",
        "findings": findings.iter().map(|f| {
            serde_json::json!({
                "severity": format!("{:?}", f.severity),
                "title": f.title,
                "description": f.description,
                "recommendation": f.recommendation
            })
        }).collect::<Vec<_>>()
    });

    let json = serde_json::to_string_pretty(&incident).map_err(|e| e.to_string())?;
    let bytes = json.as_bytes();

    Ok(ReportResult {
        format: ReportFormat::ServiceNow,
        filename: format!("taceng_servicenow_{}.json", session_id),
        size_bytes: bytes.len(),
        data: BASE64.encode(bytes),
    })
}
