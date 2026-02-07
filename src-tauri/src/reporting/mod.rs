//! PA-TACENG Report Generation
//!
//! Multi-format report generation for diagnostic sessions and scenario analyses.
//! Supports HTML, PDF, DOCX, Excel, CSV, and JSON export formats.
//!
//! # Architecture
//!
//! ```text
//! ┌─────────────────────────────────────────────────────────────────────────┐
//! │                         Report Engine                                   │
//! ├─────────────────────────────────────────────────────────────────────────┤
//! │                                                                         │
//! │  ┌─────────────┐   ┌──────────────────────────────────────────────┐    │
//! │  │   Report    │   │              Report Generators               │    │
//! │  │   Context   │──▶│                                              │    │
//! │  │             │   │  ┌────────┐ ┌────────┐ ┌────────┐ ┌───────┐  │    │
//! │  │ • Session   │   │  │  HTML  │ │  PDF   │ │  DOCX  │ │ Excel │  │    │
//! │  │ • Analysis  │   │  │        │ │        │ │        │ │ /CSV  │  │    │
//! │  │ • Findings  │   │  └────────┘ └────────┘ └────────┘ └───────┘  │    │
//! │  │ • Insights  │   │                                              │    │
//! │  │ • Config    │   │  ┌────────┐ ┌────────┐                       │    │
//! │  └─────────────┘   │  │  JSON  │ │  SNOW  │                       │    │
//! │                    │  │        │ │ /Jira  │                       │    │
//! │                    │  └────────┘ └────────┘                       │    │
//! │                    └──────────────────────────────────────────────┘    │
//! │                                                                         │
//! └─────────────────────────────────────────────────────────────────────────┘
//! ```

pub mod html;
pub mod pdf;
pub mod docx;
pub mod excel;
pub mod json;
pub mod eklipse_export;
pub mod omnnis_export;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

use crate::analysis::{AnalysisResult, Insight, Recommendation};
use crate::core::findings::Finding;
use crate::core::scoring::HealthScore;
use crate::core::session::{BucketType, DiagnosticSession, Severity, SystemIdentity};

// Re-exports
pub use html::HtmlReportGenerator;
pub use pdf::PdfReportGenerator;
pub use docx::DocxReportGenerator;
pub use excel::ExcelReportGenerator;
pub use json::JsonReportGenerator;

// ═══════════════════════════════════════════════════════════════════════════════
// Export Size Limits (DoS Prevention)
// ═══════════════════════════════════════════════════════════════════════════════

/// Maximum number of findings allowed in a single export
pub const MAX_EXPORT_FINDINGS: usize = 10_000;

/// Maximum number of command outputs allowed in a single export
pub const MAX_EXPORT_COMMANDS: usize = 1_000;

/// Maximum number of insights allowed in a single export
pub const MAX_EXPORT_INSIGHTS: usize = 5_000;

/// Maximum number of recommendations allowed in a single export
pub const MAX_EXPORT_RECOMMENDATIONS: usize = 1_000;

/// Maximum raw output size per command (bytes) - 1MB
pub const MAX_COMMAND_OUTPUT_SIZE: usize = 1_024 * 1_024;

/// Maximum total report size (bytes) - 100MB
pub const MAX_TOTAL_REPORT_SIZE: usize = 100 * 1_024 * 1_024;

// ═══════════════════════════════════════════════════════════════════════════════
// Report Format Types
// ═══════════════════════════════════════════════════════════════════════════════

/// Supported report formats
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ReportFormat {
    /// Interactive HTML report with syntax highlighting
    Html,
    /// PDF document (simple shapes for reliability)
    Pdf,
    /// Microsoft Word document
    Docx,
    /// Microsoft Excel spreadsheet
    Excel,
    /// CSV data export
    Csv,
    /// JSON data export
    Json,
    /// ServiceNow incident format
    ServiceNow,
    /// Jira issue format
    Jira,
}

impl ReportFormat {
    /// Get file extension for this format
    pub fn extension(&self) -> &'static str {
        match self {
            Self::Html => "html",
            Self::Pdf => "pdf",
            Self::Docx => "docx",
            Self::Excel => "xlsx",
            Self::Csv => "csv",
            Self::Json => "json",
            Self::ServiceNow => "json",
            Self::Jira => "json",
        }
    }
    
    /// Get MIME type for this format
    pub fn mime_type(&self) -> &'static str {
        match self {
            Self::Html => "text/html",
            Self::Pdf => "application/pdf",
            Self::Docx => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            Self::Excel => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
            Self::Csv => "text/csv",
            Self::Json => "application/json",
            Self::ServiceNow => "application/json",
            Self::Jira => "application/json",
        }
    }
    
    /// Get display name
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Html => "HTML Report",
            Self::Pdf => "PDF Document",
            Self::Docx => "Word Document",
            Self::Excel => "Excel Spreadsheet",
            Self::Csv => "CSV Export",
            Self::Json => "JSON Export",
            Self::ServiceNow => "ServiceNow Format",
            Self::Jira => "Jira Format",
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Report Context (Input)
// ═══════════════════════════════════════════════════════════════════════════════

/// Complete context for report generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportContext {
    /// Report metadata
    pub metadata: ReportMetadata,
    
    /// Diagnostic session data
    pub session: Option<DiagnosticSession>,
    
    /// Analysis results
    pub analysis: Option<AnalysisResult>,
    
    /// Health score
    pub health_score: Option<HealthScore>,
    
    /// All findings
    pub findings: Vec<Finding>,
    
    /// Generated insights
    pub insights: Vec<Insight>,
    
    /// Prioritized recommendations
    pub recommendations: Vec<Recommendation>,
    
    /// System identity information
    pub system_identity: Option<SystemIdentity>,
    
    /// Command outputs (command_id -> output)
    pub command_outputs: HashMap<String, CommandOutput>,
    
    /// Report configuration
    pub config: ReportConfig,
}

/// Report metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportMetadata {
    /// Report title
    pub title: String,
    
    /// Report subtitle (optional)
    pub subtitle: Option<String>,
    
    /// Generated timestamp
    pub generated_at: DateTime<Utc>,
    
    /// Report author/generator
    pub author: String,
    
    /// Organization name (optional)
    pub organization: Option<String>,
    
    /// Session/Analysis ID
    pub reference_id: String,
    
    /// Firewall hostname
    pub firewall_host: String,
    
    /// Firewall model (if known)
    pub firewall_model: Option<String>,
    
    /// PAN-OS version (if known)
    pub panos_version: Option<String>,
    
    /// Report version
    pub version: String,
    
    /// Custom fields
    pub custom_fields: HashMap<String, String>,
}

impl Default for ReportMetadata {
    fn default() -> Self {
        Self {
            title: "PA-TACENG Diagnostic Report".into(),
            subtitle: None,
            generated_at: Utc::now(),
            author: "PA-TACENG Analysis Engine".into(),
            organization: None,
            reference_id: String::new(),
            firewall_host: String::new(),
            firewall_model: None,
            panos_version: None,
            version: "1.0".into(),
            custom_fields: HashMap::new(),
        }
    }
}

/// Command output for inclusion in reports
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandOutput {
    /// Command ID
    pub command_id: String,
    
    /// The command executed
    pub command: String,
    
    /// Command description
    pub description: String,
    
    /// Associated bucket
    pub bucket: BucketType,
    
    /// Raw output
    pub raw_output: String,
    
    /// HTML-highlighted output (if available)
    pub highlighted_html: Option<String>,
    
    /// Execution timestamp
    pub executed_at: DateTime<Utc>,
    
    /// Duration in milliseconds
    pub duration_ms: u64,
    
    /// Whether execution succeeded
    pub success: bool,
    
    /// Finding count from this command
    pub finding_count: usize,
}

/// Report configuration options
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportConfig {
    /// Include executive summary
    pub include_executive_summary: bool,
    
    /// Include detailed findings
    pub include_findings: bool,
    
    /// Include insights
    pub include_insights: bool,
    
    /// Include recommendations
    pub include_recommendations: bool,
    
    /// Include command outputs
    pub include_command_outputs: bool,
    
    /// Include raw outputs (vs highlighted only)
    pub include_raw_outputs: bool,
    
    /// Include health score visualization
    pub include_health_score: bool,
    
    /// Minimum severity to include
    pub min_severity: Severity,
    
    /// Maximum findings to include (0 = unlimited)
    pub max_findings: usize,
    
    /// Maximum command outputs to include (0 = unlimited)
    pub max_command_outputs: usize,
    
    /// Theme name for HTML/PDF
    pub theme: ReportTheme,
    
    /// Include table of contents
    pub include_toc: bool,
    
    /// Include appendices
    pub include_appendices: bool,
    
    /// Page size for PDF/DOCX
    pub page_size: PageSize,
    
    /// Branding options
    pub branding: BrandingOptions,
}

impl Default for ReportConfig {
    fn default() -> Self {
        Self {
            include_executive_summary: true,
            include_findings: true,
            include_insights: true,
            include_recommendations: true,
            include_command_outputs: true,
            include_raw_outputs: false,
            include_health_score: true,
            min_severity: Severity::Info,
            max_findings: 0,
            max_command_outputs: 50,
            theme: ReportTheme::Cyberpunk,
            include_toc: true,
            include_appendices: true,
            page_size: PageSize::Letter,
            branding: BrandingOptions::default(),
        }
    }
}

impl ReportContext {
    /// Apply size limits to prevent DoS attacks during export
    /// Returns a new context with truncated data if limits are exceeded
    pub fn with_size_limits(mut self) -> Self {
        // Calculate effective limits (config limit or hard limit, whichever is smaller)
        let max_findings = if self.config.max_findings == 0 {
            MAX_EXPORT_FINDINGS
        } else {
            self.config.max_findings.min(MAX_EXPORT_FINDINGS)
        };

        let max_commands = if self.config.max_command_outputs == 0 {
            MAX_EXPORT_COMMANDS
        } else {
            self.config.max_command_outputs.min(MAX_EXPORT_COMMANDS)
        };

        // Truncate findings if over limit
        if self.findings.len() > max_findings {
            tracing::warn!(
                "Truncating findings from {} to {} (export limit)",
                self.findings.len(),
                max_findings
            );
            self.findings.truncate(max_findings);
        }

        // Truncate insights if over limit
        if self.insights.len() > MAX_EXPORT_INSIGHTS {
            tracing::warn!(
                "Truncating insights from {} to {} (export limit)",
                self.insights.len(),
                MAX_EXPORT_INSIGHTS
            );
            self.insights.truncate(MAX_EXPORT_INSIGHTS);
        }

        // Truncate recommendations if over limit
        if self.recommendations.len() > MAX_EXPORT_RECOMMENDATIONS {
            tracing::warn!(
                "Truncating recommendations from {} to {} (export limit)",
                self.recommendations.len(),
                MAX_EXPORT_RECOMMENDATIONS
            );
            self.recommendations.truncate(MAX_EXPORT_RECOMMENDATIONS);
        }

        // Truncate command outputs if over limit
        if self.command_outputs.len() > max_commands {
            tracing::warn!(
                "Truncating command outputs from {} to {} (export limit)",
                self.command_outputs.len(),
                max_commands
            );
            // Keep only the first N commands (by key order)
            let keys_to_keep: Vec<String> = self.command_outputs.keys()
                .take(max_commands)
                .cloned()
                .collect();
            self.command_outputs.retain(|k, _| keys_to_keep.contains(k));
        }

        // Truncate individual command outputs if too large
        for (_, output) in self.command_outputs.iter_mut() {
            if output.raw_output.len() > MAX_COMMAND_OUTPUT_SIZE {
                tracing::warn!(
                    "Truncating command output for '{}' from {} to {} bytes",
                    output.command,
                    output.raw_output.len(),
                    MAX_COMMAND_OUTPUT_SIZE
                );
                output.raw_output = output.raw_output.chars()
                    .take(MAX_COMMAND_OUTPUT_SIZE)
                    .collect();
                output.raw_output.push_str("\n... [truncated]");
            }

            // Also truncate highlighted HTML if present
            if let Some(ref mut html) = output.highlighted_html {
                if html.len() > MAX_COMMAND_OUTPUT_SIZE {
                    *html = html.chars()
                        .take(MAX_COMMAND_OUTPUT_SIZE)
                        .collect();
                    html.push_str("\n... [truncated]");
                }
            }
        }

        self
    }

    /// Validate that the context is within safe export limits
    /// Returns an error if the data is too large to export safely
    pub fn validate_export_size(&self) -> Result<(), ReportError> {
        if self.findings.len() > MAX_EXPORT_FINDINGS {
            return Err(ReportError {
                message: format!(
                    "Too many findings ({}) - max {} allowed",
                    self.findings.len(),
                    MAX_EXPORT_FINDINGS
                ),
                kind: ReportErrorKind::InvalidInput,
                source: None,
            });
        }

        if self.command_outputs.len() > MAX_EXPORT_COMMANDS {
            return Err(ReportError {
                message: format!(
                    "Too many command outputs ({}) - max {} allowed",
                    self.command_outputs.len(),
                    MAX_EXPORT_COMMANDS
                ),
                kind: ReportErrorKind::InvalidInput,
                source: None,
            });
        }

        // Check total raw output size
        let total_output_size: usize = self.command_outputs.values()
            .map(|o| o.raw_output.len())
            .sum();

        if total_output_size > MAX_TOTAL_REPORT_SIZE {
            return Err(ReportError {
                message: format!(
                    "Total output size ({} bytes) exceeds maximum ({} bytes)",
                    total_output_size,
                    MAX_TOTAL_REPORT_SIZE
                ),
                kind: ReportErrorKind::InvalidInput,
                source: None,
            });
        }

        Ok(())
    }
}

/// Report visual theme
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReportTheme {
    /// Cyberpunk neon theme (default)
    Cyberpunk,
    /// Professional dark theme
    Dark,
    /// Clean light theme
    Light,
    /// Minimal/print-friendly
    Minimal,
    /// Corporate blue theme
    Corporate,
}

/// Page size for documents
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PageSize {
    Letter,
    A4,
    Legal,
}

impl PageSize {
    /// Get dimensions in points (72 points per inch)
    pub fn dimensions(&self) -> (f64, f64) {
        match self {
            Self::Letter => (612.0, 792.0),   // 8.5 x 11 inches
            Self::A4 => (595.0, 842.0),       // 210 x 297 mm
            Self::Legal => (612.0, 1008.0),   // 8.5 x 14 inches
        }
    }
}

/// Branding options
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrandingOptions {
    /// Logo URL or base64 data
    pub logo: Option<String>,
    
    /// Primary brand color (hex)
    pub primary_color: String,
    
    /// Secondary brand color (hex)
    pub secondary_color: String,
    
    /// Accent color (hex)
    pub accent_color: String,
    
    /// Company name for footer
    pub company_name: Option<String>,
    
    /// Custom footer text
    pub footer_text: Option<String>,
    
    /// Confidentiality notice
    pub confidentiality_notice: Option<String>,
}

impl Default for BrandingOptions {
    fn default() -> Self {
        Self {
            logo: None,
            primary_color: "#06b6d4".into(),  // Cyan
            secondary_color: "#8b5cf6".into(), // Violet
            accent_color: "#f472b6".into(),    // Pink
            company_name: None,
            footer_text: None,
            confidentiality_notice: Some("CONFIDENTIAL - Internal Use Only".into()),
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Report Output
// ═══════════════════════════════════════════════════════════════════════════════

/// Generated report output
#[derive(Debug, Clone)]
pub struct ReportOutput {
    /// Report format
    pub format: ReportFormat,
    
    /// Filename (without path)
    pub filename: String,
    
    /// MIME type
    pub mime_type: String,
    
    /// Raw bytes of the report
    pub data: Vec<u8>,
    
    /// Generation timestamp
    pub generated_at: DateTime<Utc>,
    
    /// Size in bytes
    pub size_bytes: usize,
    
    /// Generation duration in milliseconds
    pub generation_ms: u64,
}

impl ReportOutput {
    /// Create a new report output
    pub fn new(format: ReportFormat, filename: String, data: Vec<u8>, generation_ms: u64) -> Self {
        let size_bytes = data.len();
        Self {
            format,
            filename,
            mime_type: format.mime_type().to_string(),
            data,
            generated_at: Utc::now(),
            size_bytes,
            generation_ms,
        }
    }
    
    /// Get data as string (for text formats)
    pub fn as_string(&self) -> Option<String> {
        String::from_utf8(self.data.clone()).ok()
    }
    
    /// Get data as base64
    pub fn as_base64(&self) -> String {
        base64_encode(&self.data)
    }
    
    /// Save to file
    pub fn save_to_file(&self, path: &Path) -> std::io::Result<()> {
        std::fs::write(path, &self.data)
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Report Generator Trait
// ═══════════════════════════════════════════════════════════════════════════════

/// Trait for report generators
pub trait ReportGenerator {
    /// Generate a report from the given context
    fn generate(&self, context: &ReportContext) -> Result<ReportOutput, ReportError>;
    
    /// Get the format this generator produces
    fn format(&self) -> ReportFormat;
    
    /// Get generator name
    fn name(&self) -> &'static str;
}

/// Report generation error
#[derive(Debug, Clone)]
pub struct ReportError {
    /// Error message
    pub message: String,
    
    /// Error kind
    pub kind: ReportErrorKind,
    
    /// Source location (if known)
    pub source: Option<String>,
}

impl std::fmt::Display for ReportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.kind, self.message)
    }
}

impl std::error::Error for ReportError {}

/// Types of report errors
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReportErrorKind {
    /// Invalid input data
    InvalidInput,
    /// Template rendering error
    TemplateError,
    /// File I/O error
    IoError,
    /// PDF generation error
    PdfError,
    /// Document generation error
    DocumentError,
    /// Serialization error
    SerializationError,
    /// Configuration error
    ConfigError,
}

impl std::fmt::Display for ReportErrorKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidInput => write!(f, "Invalid input"),
            Self::TemplateError => write!(f, "Template error"),
            Self::IoError => write!(f, "I/O error"),
            Self::PdfError => write!(f, "PDF generation error"),
            Self::DocumentError => write!(f, "Document generation error"),
            Self::SerializationError => write!(f, "Serialization error"),
            Self::ConfigError => write!(f, "Configuration error"),
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Report Engine (Orchestrator)
// ═══════════════════════════════════════════════════════════════════════════════

/// Main report generation engine
pub struct ReportEngine {
    /// Available generators
    generators: HashMap<ReportFormat, Box<dyn ReportGenerator + Send + Sync>>,
}

impl ReportEngine {
    /// Create a new report engine with all generators
    pub fn new() -> Self {
        let mut generators: HashMap<ReportFormat, Box<dyn ReportGenerator + Send + Sync>> = HashMap::new();

        generators.insert(ReportFormat::Html, Box::new(HtmlReportGenerator::new()));
        generators.insert(ReportFormat::Pdf, Box::new(PdfReportGenerator::new()));
        generators.insert(ReportFormat::Docx, Box::new(DocxReportGenerator::new()));
        generators.insert(ReportFormat::Excel, Box::new(ExcelReportGenerator::new()));
        generators.insert(ReportFormat::Csv, Box::new(ExcelReportGenerator::new())); // CSV uses same generator
        generators.insert(ReportFormat::Json, Box::new(JsonReportGenerator::new()));

        Self { generators }
    }

    /// Generate a report in the specified format
    /// Note: This does NOT apply size limits - use generate_safe for automatic limiting
    pub fn generate(&self, format: ReportFormat, context: &ReportContext) -> Result<ReportOutput, ReportError> {
        let generator = self.generators.get(&format).ok_or_else(|| ReportError {
            message: format!("No generator available for format {:?}", format),
            kind: ReportErrorKind::ConfigError,
            source: None,
        })?;

        generator.generate(context)
    }

    /// Generate a report with automatic size limiting (recommended for user-facing exports)
    /// This prevents DoS attacks by enforcing export limits and truncating large data
    pub fn generate_safe(&self, format: ReportFormat, context: ReportContext) -> Result<ReportOutput, ReportError> {
        // Apply size limits to prevent DoS
        let limited_context = context.with_size_limits();

        // Validate the result is still within bounds
        limited_context.validate_export_size()?;

        // Generate the report
        let output = self.generate(format, &limited_context)?;

        // Final safety check on output size
        if output.size_bytes > MAX_TOTAL_REPORT_SIZE {
            return Err(ReportError {
                message: format!(
                    "Generated report exceeds maximum size ({} bytes > {} bytes)",
                    output.size_bytes,
                    MAX_TOTAL_REPORT_SIZE
                ),
                kind: ReportErrorKind::InvalidInput,
                source: None,
            });
        }

        Ok(output)
    }

    /// Generate reports in multiple formats
    pub fn generate_multiple(
        &self,
        formats: &[ReportFormat],
        context: &ReportContext,
    ) -> Vec<Result<ReportOutput, ReportError>> {
        formats.iter()
            .map(|format| self.generate(*format, context))
            .collect()
    }

    /// Generate reports in multiple formats with automatic size limiting
    pub fn generate_multiple_safe(
        &self,
        formats: &[ReportFormat],
        context: ReportContext,
    ) -> Vec<Result<ReportOutput, ReportError>> {
        // Apply size limits once for all formats
        let limited_context = context.with_size_limits();

        // Validate before generating any reports
        if let Err(e) = limited_context.validate_export_size() {
            return formats.iter().map(|_| Err(e.clone())).collect();
        }

        formats.iter()
            .map(|format| {
                let output = self.generate(*format, &limited_context)?;
                if output.size_bytes > MAX_TOTAL_REPORT_SIZE {
                    Err(ReportError {
                        message: format!(
                            "Generated {:?} report exceeds maximum size",
                            format
                        ),
                        kind: ReportErrorKind::InvalidInput,
                        source: None,
                    })
                } else {
                    Ok(output)
                }
            })
            .collect()
    }

    /// Get available formats
    pub fn available_formats(&self) -> Vec<ReportFormat> {
        self.generators.keys().copied().collect()
    }
}

impl Default for ReportEngine {
    fn default() -> Self {
        Self::new()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Utility Functions
// ═══════════════════════════════════════════════════════════════════════════════

/// Simple base64 encoding
pub fn base64_encode(data: &[u8]) -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::new();
    
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = chunk.get(1).copied().unwrap_or(0) as usize;
        let b2 = chunk.get(2).copied().unwrap_or(0) as usize;
        
        result.push(CHARS[(b0 >> 2) & 0x3F] as char);
        result.push(CHARS[((b0 << 4) | (b1 >> 4)) & 0x3F] as char);
        
        if chunk.len() > 1 {
            result.push(CHARS[((b1 << 2) | (b2 >> 6)) & 0x3F] as char);
        } else {
            result.push('=');
        }
        
        if chunk.len() > 2 {
            result.push(CHARS[b2 & 0x3F] as char);
        } else {
            result.push('=');
        }
    }
    
    result
}

/// Format severity for display
pub fn format_severity(severity: Severity) -> (&'static str, &'static str) {
    match severity {
        Severity::Critical => ("Critical", "#ef4444"),
        Severity::High => ("High", "#f97316"),
        Severity::Medium => ("Medium", "#f59e0b"),
        Severity::Low => ("Low", "#22c55e"),
        Severity::Info => ("Info", "#3b82f6"),
    }
}

/// Format duration for display
pub fn format_duration(ms: u64) -> String {
    if ms < 1000 {
        format!("{}ms", ms)
    } else if ms < 60_000 {
        format!("{:.1}s", ms as f64 / 1000.0)
    } else if ms < 3_600_000 {
        format!("{:.1}m", ms as f64 / 60_000.0)
    } else {
        format!("{:.1}h", ms as f64 / 3_600_000.0)
    }
}

/// Format file size for display
pub fn format_size(bytes: usize) -> String {
    const KB: usize = 1024;
    const MB: usize = KB * 1024;
    const GB: usize = MB * 1024;
    
    if bytes >= GB {
        format!("{:.2} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.2} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.2} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}

/// Escape HTML special characters
pub fn html_escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Generate a unique report filename
pub fn generate_filename(prefix: &str, format: ReportFormat, host: &str) -> String {
    let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
    let safe_host = host.replace(|c: char| !c.is_alphanumeric() && c != '-', "_");
    format!("{}_{}_{}. {}", prefix, safe_host, timestamp, format.extension())
}
