// ═══════════════════════════════════════════════════════════════════════════════
// Tech Analyzer Session - Analysis Session Management
// ═══════════════════════════════════════════════════════════════════════════════

use std::sync::Arc;
use std::path::Path;
use chrono::{DateTime, Utc};
use tokio::sync::{RwLock, mpsc};
use tracing::{info, warn, error};

use super::models::*;
use super::extractor::TechFileExtractor;
use super::parser::TechFileParser;
use super::cli_parser::{CliOutputParser, CliParsedData};
use super::analyzer::TechFileAnalyzer;
use super::TechAnalyzerError;

/// Tech Analysis Session - Manages the lifecycle of a tech support file analysis
pub struct TechAnalysisSession {
    /// Unique session identifier
    pub id: String,
    /// Input source (file or directory) with cleanup settings
    input: TechSupportInputWithCleanup,
    /// Session creation timestamp
    pub created_at: DateTime<Utc>,
    /// Current analysis status
    status: Arc<RwLock<AnalysisStatus>>,
    /// Analysis results
    results: Arc<RwLock<Option<AnalysisResults>>>,
    /// Event channel for progress updates
    event_tx: mpsc::Sender<AnalysisEvent>,
    /// Extractor reference
    extractor: Arc<TechFileExtractor>,
    /// Parser reference
    parser: Arc<TechFileParser>,
    /// Analyzer reference
    analyzer: Arc<TechFileAnalyzer>,
    /// Extracted path for cleanup
    extracted_path: Arc<RwLock<Option<String>>>,
}

impl TechAnalysisSession {
    pub fn new(
        input: TechSupportInputWithCleanup,
        event_tx: mpsc::Sender<AnalysisEvent>,
        extractor: Arc<TechFileExtractor>,
        parser: Arc<TechFileParser>,
        analyzer: Arc<TechFileAnalyzer>,
    ) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            input,
            created_at: Utc::now(),
            status: Arc::new(RwLock::new(AnalysisStatus::Pending)),
            results: Arc::new(RwLock::new(None)),
            event_tx,
            extractor,
            parser,
            analyzer,
            extracted_path: Arc::new(RwLock::new(None)),
        }
    }

    /// Create session from raw TechSupportInput (for backwards compatibility)
    pub fn from_input(
        input: TechSupportInput,
        event_tx: mpsc::Sender<AnalysisEvent>,
        extractor: Arc<TechFileExtractor>,
        parser: Arc<TechFileParser>,
        analyzer: Arc<TechFileAnalyzer>,
    ) -> Self {
        Self::new(
            TechSupportInputWithCleanup::from_path(input),
            event_tx,
            extractor,
            parser,
            analyzer,
        )
    }

    /// Get input filename
    pub fn input_filename(&self) -> String {
        Path::new(self.input.path())
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| self.input.path().to_string())
    }

    /// Get current status
    pub fn status(&self) -> AnalysisStatus {
        // Use try_read to avoid blocking
        self.status.try_read()
            .map(|s| *s)
            .unwrap_or(AnalysisStatus::Pending)
    }

    /// Get firewall hostname if available
    pub fn firewall_hostname(&self) -> Option<String> {
        self.results.try_read()
            .ok()
            .and_then(|r| r.as_ref().and_then(|res| {
                res.firewall_info.as_ref().map(|f| f.hostname.clone())
            }))
    }

    /// Get overall score if available
    pub fn score(&self) -> Option<u8> {
        self.results.try_read()
            .ok()
            .and_then(|r| r.as_ref().and_then(|res| {
                res.score.as_ref().map(|s| s.overall)
            }))
    }

    /// Get analysis results
    pub async fn get_results(&self) -> Option<AnalysisResults> {
        let results = self.results.read().await;
        results.clone()
    }

    /// Start the analysis pipeline
    pub async fn start(&self) -> Result<(), TechAnalyzerError> {
        // Run analysis and ensure cleanup happens regardless of success/failure
        let result = self.run_analysis().await;

        // Perform cleanup after analysis (success or failure)
        self.cleanup().await;

        result
    }

    /// Internal analysis pipeline
    async fn run_analysis(&self) -> Result<(), TechAnalyzerError> {
        // Update status to extracting
        self.update_status(AnalysisStatus::Extracting).await;

        // Step 1: Extract/scan files
        let (extracted_path, discovered) = self.extractor
            .process(&self.input.input, Some(self.event_tx.clone()))
            .await?;

        // Store extracted path for cleanup
        {
            let mut path_lock = self.extracted_path.write().await;
            *path_lock = Some(extracted_path.clone());
        }

        // Step 2: Parse files (XML configs)
        self.update_status(AnalysisStatus::Parsing).await;
        let _ = self.event_tx.send(AnalysisEvent::ParsingProgress {
            percent: 0.0,
            current_category: AnalysisCategory::SystemConfiguration,
        }).await;

        let parsed_data = self.parser.parse_all(&discovered)?;

        // Step 2b: Parse CLI output file (the goldmine)
        let cli_data = if let Some(ref cli_file) = discovered.cli_output_file {
            info!("[TechAnalyzer] Parsing CLI output file: {}", cli_file);
            let cli_parser = CliOutputParser::new();
            match cli_parser.parse_cli_output(cli_file) {
                Ok(mut data) => {
                    info!("[TechAnalyzer] CLI parsing complete: hostname={}, model={}, {} rules",
                        data.system_info.hostname, data.system_info.model, data.security_rules.len());

                    // Step 2c: Parse separate CLI log files for system issues
                    if !discovered.cli_log_files.is_empty() {
                        info!("[TechAnalyzer] Parsing {} CLI log files for system issues",
                            discovered.cli_log_files.len());
                        cli_parser.parse_cli_log_files(&discovered.cli_log_files, &mut data);
                        info!("[TechAnalyzer] Found {} system issues after parsing log files",
                            data.system_issues.len());
                    }

                    // Step 2d: Parse reboot history
                    if let Some(ref reboot_log) = discovered.reboot_log {
                        info!("[TechAnalyzer] Parsing reboot history");
                        cli_parser.parse_reboot_log(reboot_log, &mut data);
                    }

                    // Step 2e: Parse syslog files
                    if !discovered.syslog_files.is_empty() {
                        info!("[TechAnalyzer] Parsing {} syslog files", discovered.syslog_files.len());
                        cli_parser.parse_syslog_files(&discovered.syslog_files, &mut data);
                    }

                    // Step 2f: Parse enhanced health monitoring log
                    if let Some(ref ehmon_log) = discovered.ehmon_log {
                        info!("[TechAnalyzer] Parsing ehmon log");
                        cli_parser.parse_ehmon_log(ehmon_log, &mut data);
                    }

                    // Step 2g: Parse panrepo logs for software update history
                    if !discovered.panrepo_logs.is_empty() {
                        info!("[TechAnalyzer] Parsing {} panrepo log files", discovered.panrepo_logs.len());
                        cli_parser.parse_panrepo_logs(&discovered.panrepo_logs, &mut data);
                    }

                    info!("[TechAnalyzer] Total system issues found: {}", data.system_issues.len());

                    Some(data)
                }
                Err(e) => {
                    warn!("[TechAnalyzer] CLI parsing failed: {}", e);
                    None
                }
            }
        } else {
            info!("[TechAnalyzer] No CLI output file found");
            None
        };

        // Extract firewall info (prefer CLI data which is richer)
        let firewall_info = if let Some(ref cli) = cli_data {
            Some(FirewallInfo {
                hostname: cli.system_info.hostname.clone(),
                serial: cli.system_info.serial.clone(),
                model: cli.system_info.model.clone(),
                sw_version: cli.system_info.sw_version.clone(),
                app_version: cli.system_info.app_version.clone(),
                threat_version: cli.system_info.threat_version.clone(),
                wildfire_version: cli.system_info.wildfire_version.clone(),
                url_filtering_version: cli.system_info.url_version.clone(),
                uptime: cli.system_info.uptime.clone(),
                system_mode: cli.system_info.operational_mode.clone(),
                multi_vsys: cli.system_info.multi_vsys,
                ha_enabled: cli.ha_status.enabled,
                ha_state: if cli.ha_status.enabled {
                    Some(cli.ha_status.local_state.clone())
                } else {
                    None
                },
            })
        } else {
            self.extract_firewall_info(&parsed_data)
        };

        // Create tech file info
        let tech_file = TechSupportFile {
            id: self.id.clone(),
            filename: self.input_filename(),
            file_path: self.input.path().to_string(),
            extracted_path: Some(extracted_path.clone()),
            file_size_bytes: 0,
            extracted_size_bytes: discovered.total_size_bytes,
            file_count: discovered.total_files,
            capture_timestamp: None,
            firewall_info: firewall_info.clone(),
            extraction_status: ExtractionStatus::Completed,
        };

        // Step 3: Analyze
        self.update_status(AnalysisStatus::Analyzing).await;

        // Run deep analysis with CLI data
        let findings = if let Some(ref cli) = cli_data {
            self.analyzer.analyze_with_cli(&parsed_data, cli)
        } else {
            self.analyzer.analyze(&parsed_data)
        };

        // Analyze each category
        let mut category_results = std::collections::HashMap::new();
        let all_categories = AnalysisCategory::all();

        for category in &all_categories {
            let _ = self.event_tx.send(AnalysisEvent::CategoryAnalysisStarted {
                category: *category,
            }).await;

            let category_findings: Vec<TechFinding> = findings.iter()
                .filter(|f| f.category == *category)
                .cloned()
                .collect();

            category_results.insert(*category, CategoryAnalysis {
                category: *category,
                status: AnalysisStatus::Completed,
                files_analyzed: vec![],
                findings: category_findings.clone(),
                metrics: vec![],
                duration_ms: 0,
            });

            let _ = self.event_tx.send(AnalysisEvent::CategoryAnalysisCompleted {
                category: *category,
                findings_count: category_findings.len(),
            }).await;
        }

        // Send finding events
        for finding in &findings {
            let _ = self.event_tx.send(AnalysisEvent::FindingDetected {
                finding: finding.clone(),
            }).await;
        }

        // Step 4: Calculate scores
        self.update_status(AnalysisStatus::Scoring).await;
        let _ = self.event_tx.send(AnalysisEvent::ScoringStarted).await;

        let score = self.analyzer.calculate_score(&findings, &parsed_data);

        // Create final results
        let results = AnalysisResults {
            session_id: self.id.clone(),
            tech_file,
            firewall_info,
            status: AnalysisStatus::Completed,
            started_at: self.created_at,
            completed_at: Some(Utc::now()),
            category_results,
            findings,
            score: Some(score.clone()),
            parsed_data,
            cli_data: cli_data.unwrap_or_default(),
            error_message: None,
        };

        // Store results
        {
            let mut results_lock = self.results.write().await;
            *results_lock = Some(results);
        }

        // Update final status
        self.update_status(AnalysisStatus::Completed).await;

        // Send completion event
        let _ = self.event_tx.send(AnalysisEvent::AnalysisCompleted {
            score,
        }).await;

        Ok(())
    }

    async fn update_status(&self, new_status: AnalysisStatus) {
        let old_status = {
            let mut status = self.status.write().await;
            let old = *status;
            *status = new_status;
            old
        };

        let _ = self.event_tx.send(AnalysisEvent::StateChanged {
            from: old_status,
            to: new_status,
        }).await;
    }

    fn extract_firewall_info(&self, data: &ParsedTechData) -> Option<FirewallInfo> {
        let running_config = data.running_config.as_ref()?;
        let platform = data.platform_info.as_ref();

        Some(FirewallInfo {
            hostname: running_config.hostname.clone(),
            serial: platform.map(|p| p.serial.clone()).unwrap_or_default(),
            model: platform.map(|p| p.model.clone()).unwrap_or_default(),
            sw_version: running_config.version.clone(),
            app_version: data.content_versions.as_ref().and_then(|c| c.app_version.clone()),
            threat_version: data.content_versions.as_ref().and_then(|c| c.threat_version.clone()),
            wildfire_version: data.content_versions.as_ref().and_then(|c| c.wildfire_version.clone()),
            url_filtering_version: data.content_versions.as_ref().and_then(|c| c.url_filtering_version.clone()),
            uptime: String::new(),
            system_mode: String::new(),
            multi_vsys: !running_config.vsys_list.is_empty(),
            ha_enabled: data.ha_state.as_ref().map(|h| h.enabled).unwrap_or(false),
            ha_state: data.ha_state.as_ref().map(|h| h.local_state.clone()),
        })
    }

    /// Get findings filtered by severity
    pub async fn get_findings(&self, severity_filter: Option<Severity>) -> Vec<TechFinding> {
        let results = self.results.read().await;
        match results.as_ref() {
            Some(r) => {
                match severity_filter {
                    Some(sev) => r.findings.iter()
                        .filter(|f| f.severity == sev)
                        .cloned()
                        .collect(),
                    None => r.findings.clone(),
                }
            }
            None => vec![],
        }
    }

    /// Get findings count by severity
    pub async fn get_findings_summary(&self) -> std::collections::HashMap<Severity, usize> {
        let results = self.results.read().await;
        let mut summary = std::collections::HashMap::new();

        summary.insert(Severity::Critical, 0);
        summary.insert(Severity::High, 0);
        summary.insert(Severity::Medium, 0);
        summary.insert(Severity::Low, 0);
        summary.insert(Severity::Info, 0);

        if let Some(r) = results.as_ref() {
            for finding in &r.findings {
                *summary.entry(finding.severity).or_insert(0) += 1;
            }
        }

        summary
    }

    /// Cleanup temporary files after analysis
    async fn cleanup(&self) {
        info!("[TechAnalyzer] Starting cleanup for session {}", self.id);

        // Cleanup source file if it was uploaded
        if self.input.cleanup_source {
            let source_path = self.input.path();
            info!("[TechAnalyzer] Deleting uploaded source file: {}", source_path);
            if let Err(e) = std::fs::remove_file(source_path) {
                warn!("[TechAnalyzer] Failed to delete source file {}: {}", source_path, e);
            } else {
                info!("[TechAnalyzer] Successfully deleted source file: {}", source_path);
            }
        }

        // Cleanup extracted directory
        if self.input.cleanup_extracted {
            let extracted_path = self.extracted_path.read().await;
            if let Some(ref path) = *extracted_path {
                info!("[TechAnalyzer] Deleting extracted directory: {}", path);
                if let Err(e) = std::fs::remove_dir_all(path) {
                    warn!("[TechAnalyzer] Failed to delete extracted directory {}: {}", path, e);
                } else {
                    info!("[TechAnalyzer] Successfully deleted extracted directory: {}", path);
                }
            }
        }

        info!("[TechAnalyzer] Cleanup completed for session {}", self.id);
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// TESTS
// ═══════════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_session_creation() {
        let (tx, _rx) = mpsc::channel(100);
        let session = TechAnalysisSession::new(
            TechSupportInputWithCleanup::from_path(TechSupportInput::Directory("/tmp/test".to_string())),
            tx,
            Arc::new(TechFileExtractor::new()),
            Arc::new(TechFileParser::new()),
            Arc::new(TechFileAnalyzer::new()),
        );

        assert!(!session.id.is_empty());
        assert_eq!(session.status(), AnalysisStatus::Pending);
    }

    #[tokio::test]
    async fn test_input_filename() {
        let (tx, _rx) = mpsc::channel(100);
        let session = TechAnalysisSession::new(
            TechSupportInputWithCleanup::uploaded("/path/to/techsupport.tgz".to_string()),
            tx,
            Arc::new(TechFileExtractor::new()),
            Arc::new(TechFileParser::new()),
            Arc::new(TechFileAnalyzer::new()),
        );

        assert_eq!(session.input_filename(), "techsupport.tgz");
    }

    #[test]
    fn test_cleanup_flags() {
        // Uploaded files should be cleaned up
        let uploaded = TechSupportInputWithCleanup::uploaded("/tmp/upload.tgz".to_string());
        assert!(uploaded.cleanup_source);
        assert!(uploaded.cleanup_extracted);

        // Server-side paths should NOT have source cleaned up
        let from_path = TechSupportInputWithCleanup::from_path(
            TechSupportInput::TgzFile("/server/path.tgz".to_string())
        );
        assert!(!from_path.cleanup_source);
        assert!(from_path.cleanup_extracted); // Extracted dir still gets cleaned
    }
}
