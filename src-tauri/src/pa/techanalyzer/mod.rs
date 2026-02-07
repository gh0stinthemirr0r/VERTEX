// ═══════════════════════════════════════════════════════════════════════════════
// Tech Analyzer - Palo Alto Tech Support File Analysis Engine
// CNTRL Platform Module - Enterprise-Grade Tech Support Analysis
// ═══════════════════════════════════════════════════════════════════════════════

pub mod models;
pub mod extractor;
pub mod parser;
pub mod cli_parser;
pub mod analyzer;
pub mod session;
pub mod reporter;
pub mod comparator;

use std::sync::Arc;
use std::collections::HashMap;
use tokio::sync::{RwLock, mpsc};

pub use models::*;
pub use extractor::*;
pub use parser::*;
pub use analyzer::*;
pub use session::*;
pub use reporter::*;
pub use comparator::*;

/// TechAnalyzerEngine - Core orchestrator for tech support file analysis
pub struct TechAnalyzerEngine {
    /// Active analysis sessions
    sessions: Arc<RwLock<HashMap<String, Arc<TechAnalysisSession>>>>,
    /// File extractor for .tgz processing
    extractor: Arc<TechFileExtractor>,
    /// File parser for configs and logs
    parser: Arc<TechFileParser>,
    /// Analyzer for finding detection and scoring
    analyzer: Arc<TechFileAnalyzer>,
    /// Report generator
    reporter: Arc<TechReportGenerator>,
    /// Comparator for diff analysis
    comparator: Arc<TechFileComparator>,
}

impl TechAnalyzerEngine {
    pub fn new() -> Self {
        Self {
            sessions: Arc::new(RwLock::new(HashMap::new())),
            extractor: Arc::new(TechFileExtractor::new()),
            parser: Arc::new(TechFileParser::new()),
            analyzer: Arc::new(TechFileAnalyzer::new()),
            reporter: Arc::new(TechReportGenerator::new()),
            comparator: Arc::new(TechFileComparator::new()),
        }
    }

    /// Create a new analysis session from an UPLOADED .tgz file
    /// The file will be DELETED after analysis completes
    pub async fn analyze_uploaded_tgz(
        &self,
        file_path: &str,
        event_tx: mpsc::Sender<AnalysisEvent>,
    ) -> Result<Arc<TechAnalysisSession>, TechAnalyzerError> {
        let session = Arc::new(TechAnalysisSession::new(
            TechSupportInputWithCleanup::uploaded(file_path.to_string()),
            event_tx,
            Arc::clone(&self.extractor),
            Arc::clone(&self.parser),
            Arc::clone(&self.analyzer),
        ));

        let session_id = session.id.clone();

        {
            let mut sessions = self.sessions.write().await;
            sessions.insert(session_id, Arc::clone(&session));
        }

        Ok(session)
    }

    /// Create a new analysis session from a server-side .tgz file path
    /// The source file will NOT be deleted (only extracted files are cleaned up)
    pub async fn analyze_tgz(
        &self,
        file_path: &str,
        event_tx: mpsc::Sender<AnalysisEvent>,
    ) -> Result<Arc<TechAnalysisSession>, TechAnalyzerError> {
        let session = Arc::new(TechAnalysisSession::new(
            TechSupportInputWithCleanup::from_path(TechSupportInput::TgzFile(file_path.to_string())),
            event_tx,
            Arc::clone(&self.extractor),
            Arc::clone(&self.parser),
            Arc::clone(&self.analyzer),
        ));

        let session_id = session.id.clone();

        {
            let mut sessions = self.sessions.write().await;
            sessions.insert(session_id, Arc::clone(&session));
        }

        Ok(session)
    }

    /// Create a new analysis session from an extracted directory
    /// The source directory will NOT be deleted
    pub async fn analyze_directory(
        &self,
        dir_path: &str,
        event_tx: mpsc::Sender<AnalysisEvent>,
    ) -> Result<Arc<TechAnalysisSession>, TechAnalyzerError> {
        let session = Arc::new(TechAnalysisSession::new(
            TechSupportInputWithCleanup::from_path(TechSupportInput::Directory(dir_path.to_string())),
            event_tx,
            Arc::clone(&self.extractor),
            Arc::clone(&self.parser),
            Arc::clone(&self.analyzer),
        ));

        let session_id = session.id.clone();

        {
            let mut sessions = self.sessions.write().await;
            sessions.insert(session_id, Arc::clone(&session));
        }

        Ok(session)
    }

    /// Get a session by ID
    pub async fn get_session(&self, session_id: &str) -> Option<Arc<TechAnalysisSession>> {
        let sessions = self.sessions.read().await;
        sessions.get(session_id).map(Arc::clone)
    }

    /// Remove a session
    pub async fn remove_session(&self, session_id: &str) -> bool {
        let mut sessions = self.sessions.write().await;
        sessions.remove(session_id).is_some()
    }

    /// List all sessions
    pub async fn list_sessions(&self) -> Vec<SessionSummary> {
        let sessions = self.sessions.read().await;
        sessions.values()
            .map(|s| SessionSummary {
                id: s.id.clone(),
                filename: s.input_filename(),
                status: s.status(),
                firewall_hostname: s.firewall_hostname(),
                created_at: s.created_at,
                score: s.score(),
            })
            .collect()
    }

    /// Generate report for a session
    pub async fn generate_report(
        &self,
        session_id: &str,
        format: ReportFormat,
    ) -> Result<Vec<u8>, TechAnalyzerError> {
        let session = self.get_session(session_id).await
            .ok_or(TechAnalyzerError::SessionNotFound(session_id.to_string()))?;

        let results = session.get_results().await
            .ok_or(TechAnalyzerError::AnalysisNotComplete)?;

        self.reporter.generate(&results, format)
    }

    /// Compare two sessions
    pub async fn compare_sessions(
        &self,
        baseline_id: &str,
        comparison_id: &str,
    ) -> Result<ComparisonResult, TechAnalyzerError> {
        let baseline = self.get_session(baseline_id).await
            .ok_or(TechAnalyzerError::SessionNotFound(baseline_id.to_string()))?;
        let comparison = self.get_session(comparison_id).await
            .ok_or(TechAnalyzerError::SessionNotFound(comparison_id.to_string()))?;

        let baseline_results = baseline.get_results().await
            .ok_or(TechAnalyzerError::AnalysisNotComplete)?;
        let comparison_results = comparison.get_results().await
            .ok_or(TechAnalyzerError::AnalysisNotComplete)?;

        Ok(self.comparator.compare(&baseline_results, &comparison_results))
    }

    pub fn version() -> &'static str {
        env!("CARGO_PKG_VERSION")
    }
}

impl Default for TechAnalyzerEngine {
    fn default() -> Self {
        Self::new()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Error Types
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone)]
pub enum TechAnalyzerError {
    SessionNotFound(String),
    ExtractionFailed(String),
    ParseError(String),
    AnalysisError(String),
    AnalysisNotComplete,
    ReportGenerationFailed(String),
    IoError(String),
    InvalidInput(String),
}

impl std::fmt::Display for TechAnalyzerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::SessionNotFound(id) => write!(f, "Session not found: {}", id),
            Self::ExtractionFailed(msg) => write!(f, "Extraction failed: {}", msg),
            Self::ParseError(msg) => write!(f, "Parse error: {}", msg),
            Self::AnalysisError(msg) => write!(f, "Analysis error: {}", msg),
            Self::AnalysisNotComplete => write!(f, "Analysis not yet complete"),
            Self::ReportGenerationFailed(msg) => write!(f, "Report generation failed: {}", msg),
            Self::IoError(msg) => write!(f, "I/O error: {}", msg),
            Self::InvalidInput(msg) => write!(f, "Invalid input: {}", msg),
        }
    }
}

impl std::error::Error for TechAnalyzerError {}

// ═══════════════════════════════════════════════════════════════════════════════
// TESTS
// ═══════════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_engine_creation() {
        let _engine = TechAnalyzerEngine::new();
        assert_eq!(TechAnalyzerEngine::version().is_empty(), false);
    }

    #[tokio::test]
    async fn test_list_sessions_empty() {
        let engine = TechAnalyzerEngine::new();
        let sessions = engine.list_sessions().await;
        assert!(sessions.is_empty());
    }
}
