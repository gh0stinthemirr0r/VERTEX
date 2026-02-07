// ═══════════════════════════════════════════════════════════════════════════════
// Tech Analyzer Extractor - .tgz Extraction and File Discovery
// ═══════════════════════════════════════════════════════════════════════════════

use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use flate2::read::GzDecoder;
use tokio::sync::mpsc;

use super::models::*;
use super::TechAnalyzerError;

/// Tech Support File Extractor
pub struct TechFileExtractor {
    /// Maximum file size to extract (5GB default)
    max_file_size: u64,
    /// Temporary extraction directory base
    extraction_base: PathBuf,
}

impl TechFileExtractor {
    pub fn new() -> Self {
        let extraction_base = std::env::temp_dir().join("cntrl_techanalyzer");
        Self {
            max_file_size: 5 * 1024 * 1024 * 1024, // 5GB
            extraction_base,
        }
    }

    pub fn with_extraction_base(mut self, base: PathBuf) -> Self {
        self.extraction_base = base;
        self
    }

    /// Extract a .tgz file or scan an existing directory
    pub async fn process(
        &self,
        input: &TechSupportInput,
        event_tx: Option<mpsc::Sender<AnalysisEvent>>,
    ) -> Result<(String, DiscoveredFiles), TechAnalyzerError> {
        match input {
            TechSupportInput::TgzFile(path) => {
                self.extract_tgz(path, event_tx).await
            }
            TechSupportInput::Directory(path) => {
                self.scan_directory(path, event_tx).await
            }
        }
    }

    /// Extract a .tgz file to a temporary directory
    async fn extract_tgz(
        &self,
        tgz_path: &str,
        event_tx: Option<mpsc::Sender<AnalysisEvent>>,
    ) -> Result<(String, DiscoveredFiles), TechAnalyzerError> {
        let path = Path::new(tgz_path);

        if !path.exists() {
            return Err(TechAnalyzerError::InvalidInput(format!(
                "File not found: {}", tgz_path
            )));
        }

        let file_size = fs::metadata(path)
            .map_err(|e| TechAnalyzerError::IoError(e.to_string()))?
            .len();

        if file_size > self.max_file_size {
            return Err(TechAnalyzerError::InvalidInput(format!(
                "File too large: {} bytes (max: {} bytes)", file_size, self.max_file_size
            )));
        }

        // Create unique extraction directory
        let extract_id = uuid::Uuid::new_v4().to_string()[..8].to_string();
        let extract_dir = self.extraction_base.join(format!("tech_{}", extract_id));

        fs::create_dir_all(&extract_dir)
            .map_err(|e| TechAnalyzerError::IoError(format!("Failed to create extraction directory: {}", e)))?;

        // Open and decompress the file
        let file = File::open(path)
            .map_err(|e| TechAnalyzerError::IoError(format!("Failed to open file: {}", e)))?;

        let reader = BufReader::new(file);
        let decoder = GzDecoder::new(reader);

        // Use tar to extract - this is synchronous but we'll use spawn_blocking
        let extract_path = extract_dir.clone();
        let event_tx_clone = event_tx.clone();

        let result = tokio::task::spawn_blocking(move || {
            Self::extract_tar_archive(decoder, &extract_path, event_tx_clone)
        })
        .await
        .map_err(|e| TechAnalyzerError::ExtractionFailed(format!("Task join error: {}", e)))?;

        result?;

        // Send extraction completed event
        if let Some(tx) = &event_tx {
            let _ = tx.send(AnalysisEvent::ExtractionCompleted {
                file_count: 0, // Will be updated by scan
                total_size: 0,
            }).await;
        }

        // Scan the extracted directory
        let discovered = self.discover_files(&extract_dir)?;

        if let Some(tx) = &event_tx {
            let _ = tx.send(AnalysisEvent::ExtractionCompleted {
                file_count: discovered.total_files,
                total_size: discovered.total_size_bytes,
            }).await;
        }

        Ok((extract_dir.to_string_lossy().to_string(), discovered))
    }

    /// Extract tar archive contents
    fn extract_tar_archive<R: Read>(
        decoder: GzDecoder<R>,
        extract_path: &Path,
        event_tx: Option<mpsc::Sender<AnalysisEvent>>,
    ) -> Result<(), TechAnalyzerError> {
        let mut archive = tar::Archive::new(decoder);
        let mut files_extracted = 0;

        for entry in archive.entries()
            .map_err(|e| TechAnalyzerError::ExtractionFailed(format!("Failed to read archive entries: {}", e)))?
        {
            let mut entry = entry
                .map_err(|e| TechAnalyzerError::ExtractionFailed(format!("Failed to read entry: {}", e)))?;

            let path = entry.path()
                .map_err(|e| TechAnalyzerError::ExtractionFailed(format!("Invalid path: {}", e)))?
                .into_owned();

            let dest_path = extract_path.join(&path);

            // Create parent directories if needed
            if let Some(parent) = dest_path.parent() {
                if !parent.exists() {
                    fs::create_dir_all(parent)
                        .map_err(|e| TechAnalyzerError::IoError(format!("Failed to create directory: {}", e)))?;
                }
            }

            // Extract the entry
            if entry.header().entry_type().is_dir() {
                fs::create_dir_all(&dest_path)
                    .map_err(|e| TechAnalyzerError::IoError(format!("Failed to create directory: {}", e)))?;
            } else if entry.header().entry_type().is_file() {
                entry.unpack(&dest_path)
                    .map_err(|e| TechAnalyzerError::ExtractionFailed(format!("Failed to extract file: {}", e)))?;

                files_extracted += 1;

                // Send progress event periodically
                if files_extracted % 100 == 0 {
                    if let Some(ref tx) = event_tx {
                        let _ = tx.blocking_send(AnalysisEvent::ExtractionProgress {
                            percent: 0.0, // We don't know total yet
                            files_extracted,
                            current_file: path.to_string_lossy().to_string(),
                        });
                    }
                }
            }
        }

        Ok(())
    }

    /// Scan an existing directory for tech support files
    async fn scan_directory(
        &self,
        dir_path: &str,
        event_tx: Option<mpsc::Sender<AnalysisEvent>>,
    ) -> Result<(String, DiscoveredFiles), TechAnalyzerError> {
        let path = Path::new(dir_path);

        if !path.exists() {
            return Err(TechAnalyzerError::InvalidInput(format!(
                "Directory not found: {}", dir_path
            )));
        }

        if !path.is_dir() {
            return Err(TechAnalyzerError::InvalidInput(format!(
                "Not a directory: {}", dir_path
            )));
        }

        let discovered = self.discover_files(path)?;

        if let Some(tx) = &event_tx {
            let _ = tx.send(AnalysisEvent::ExtractionCompleted {
                file_count: discovered.total_files,
                total_size: discovered.total_size_bytes,
            }).await;
        }

        Ok((dir_path.to_string(), discovered))
    }

    /// Discover key files within the tech support directory
    fn discover_files(&self, root: &Path) -> Result<DiscoveredFiles, TechAnalyzerError> {
        let mut discovered = DiscoveredFiles {
            root_path: root.to_string_lossy().to_string(),
            running_config: None,
            sp_config_shared: None,
            sp_config_vsys: Vec::new(),
            platform_xml: None,
            system_logs: Vec::new(),
            mp_logs: Vec::new(),
            dp_logs: vec![Vec::new(), Vec::new(), Vec::new()],
            audit_logs: Vec::new(),
            certificate_files: Vec::new(),
            frr_config: None,
            ha_config: None,
            edl_files: Vec::new(),
            rule_hit_count: None,
            cli_output_file: None,
            cli_log_files: Vec::new(),
            reboot_log: None,
            syslog_files: Vec::new(),
            ehmon_log: None,
            panrepo_logs: Vec::new(),
            total_files: 0,
            total_size_bytes: 0,
        };

        // Check for key files
        let running_config = root.join(TechSupportPaths::RUNNING_CONFIG);
        if running_config.exists() {
            discovered.running_config = Some(running_config.to_string_lossy().to_string());
        }

        let sp_config_shared = root.join(TechSupportPaths::SP_CONFIG_SHARED);
        if sp_config_shared.exists() {
            discovered.sp_config_shared = Some(sp_config_shared.to_string_lossy().to_string());
        }

        let platform_xml = root.join(TechSupportPaths::PLATFORM_XML);
        if platform_xml.exists() {
            discovered.platform_xml = Some(platform_xml.to_string_lossy().to_string());
        }

        let frr_config = root.join(TechSupportPaths::FRR_CONFIG);
        if frr_config.exists() {
            discovered.frr_config = Some(frr_config.to_string_lossy().to_string());
        }

        let rule_hit_count = root.join(TechSupportPaths::RULE_HIT_COUNT);
        if rule_hit_count.exists() {
            discovered.rule_hit_count = Some(rule_hit_count.to_string_lossy().to_string());
        }

        // Find CLI output file (techsupport_*.txt) - this is the goldmine for analysis
        let cli_dir = root.join(TechSupportPaths::CLI_OUTPUT_DIR);
        if cli_dir.exists() {
            if let Ok(entries) = fs::read_dir(&cli_dir) {
                for entry in entries.filter_map(|e| e.ok()) {
                    let path = entry.path();
                    if path.is_file() {
                        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                            if name.starts_with("techsupport_") && name.ends_with(".txt") {
                                discovered.cli_output_file = Some(path.to_string_lossy().to_string());
                                tracing::info!("[Extractor] Found CLI output file: {}", name);
                            }
                        }
                    }
                }
            }
        }

        // Find CLI log files
        let cli_log_dir = root.join(TechSupportPaths::CLI_LOG_DIR);
        if cli_log_dir.exists() {
            discovered.cli_log_files = self.find_log_files_all(&cli_log_dir);
        }

        // Find reboot history log
        let reboot_log = root.join(TechSupportPaths::REBOOT_LOG);
        if reboot_log.exists() {
            discovered.reboot_log = Some(reboot_log.to_string_lossy().to_string());
            tracing::info!("[Extractor] Found reboot log");
        }

        // Find syslog files (including rotated ones)
        let syslog_dir = root.join("var/log");
        if syslog_dir.exists() {
            if let Ok(entries) = fs::read_dir(&syslog_dir) {
                for entry in entries.filter_map(|e| e.ok()) {
                    let path = entry.path();
                    if path.is_file() {
                        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                            if name.starts_with("syslog-system.log") {
                                discovered.syslog_files.push(path.to_string_lossy().to_string());
                            }
                        }
                    }
                }
            }
            if !discovered.syslog_files.is_empty() {
                tracing::info!("[Extractor] Found {} syslog files", discovered.syslog_files.len());
            }
        }

        // Find enhanced health monitoring log
        let ehmon_log = root.join(TechSupportPaths::EHMON_LOG);
        if ehmon_log.exists() {
            discovered.ehmon_log = Some(ehmon_log.to_string_lossy().to_string());
            tracing::info!("[Extractor] Found ehmon log");
        }

        // Find panrepo logs
        let panrepo_dir = root.join(TechSupportPaths::PANREPO_LOGS);
        if panrepo_dir.exists() {
            discovered.panrepo_logs = self.find_log_files_all(&panrepo_dir);
            if !discovered.panrepo_logs.is_empty() {
                tracing::info!("[Extractor] Found {} panrepo log files", discovered.panrepo_logs.len());
            }
        }

        // Scan log directories
        discovered.system_logs = self.find_log_files(root, TechSupportPaths::SYSTEM_LOGS);
        discovered.mp_logs = self.find_log_files(root, TechSupportPaths::MP_LOGS);
        discovered.dp_logs[0] = self.find_log_files(root, TechSupportPaths::DP0_LOGS);
        discovered.dp_logs[1] = self.find_log_files(root, TechSupportPaths::DP1_LOGS);
        discovered.dp_logs[2] = self.find_log_files(root, TechSupportPaths::DP2_LOGS);
        discovered.audit_logs = self.find_log_files(root, TechSupportPaths::AUDIT_LOGS);

        // Find EDL files
        let edl_dir = root.join("opt/pancfg/mgmt/devices/localhost.localdomain");
        if edl_dir.exists() {
            discovered.edl_files = self.find_files_by_extension(&edl_dir, &["ebl", "ubl", "dbl"]);
        }

        // Count total files and size
        let (count, size) = self.count_files_and_size(root);
        discovered.total_files = count;
        discovered.total_size_bytes = size;

        Ok(discovered)
    }

    /// Find log files in a directory
    fn find_log_files(&self, root: &Path, subpath: &str) -> Vec<String> {
        let log_dir = root.join(subpath);
        if !log_dir.exists() {
            return Vec::new();
        }

        let mut logs = Vec::new();
        if let Ok(entries) = fs::read_dir(&log_dir) {
            for entry in entries.filter_map(|e| e.ok()) {
                let path = entry.path();
                if path.is_file() {
                    if let Some(ext) = path.extension() {
                        if ext == "log" || ext == "txt" {
                            logs.push(path.to_string_lossy().to_string());
                        }
                    } else if path.file_name().map(|n| n.to_string_lossy().contains(".log")).unwrap_or(false) {
                        logs.push(path.to_string_lossy().to_string());
                    }
                }
            }
        }
        logs
    }

    /// Find all files in a directory (txt and xml)
    fn find_log_files_all(&self, dir: &Path) -> Vec<String> {
        let mut files = Vec::new();
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.filter_map(|e| e.ok()) {
                let path = entry.path();
                if path.is_file() {
                    if let Some(ext) = path.extension() {
                        if ext == "txt" || ext == "xml" || ext == "log" {
                            files.push(path.to_string_lossy().to_string());
                        }
                    }
                }
            }
        }
        files
    }

    /// Find files by extension
    fn find_files_by_extension(&self, dir: &Path, extensions: &[&str]) -> Vec<String> {
        let mut files = Vec::new();
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.filter_map(|e| e.ok()) {
                let path = entry.path();
                if path.is_file() {
                    if let Some(ext) = path.extension() {
                        if extensions.iter().any(|e| ext == *e) {
                            files.push(path.to_string_lossy().to_string());
                        }
                    }
                }
            }
        }
        files
    }

    /// Recursively count files and total size
    fn count_files_and_size(&self, dir: &Path) -> (usize, u64) {
        let mut count = 0;
        let mut size = 0u64;

        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.filter_map(|e| e.ok()) {
                let path = entry.path();
                if path.is_dir() {
                    let (c, s) = self.count_files_and_size(&path);
                    count += c;
                    size += s;
                } else if path.is_file() {
                    count += 1;
                    if let Ok(meta) = fs::metadata(&path) {
                        size += meta.len();
                    }
                }
            }
        }

        (count, size)
    }

    /// Clean up extracted files for a session
    pub fn cleanup(&self, extracted_path: &str) -> Result<(), TechAnalyzerError> {
        let path = Path::new(extracted_path);

        // Only delete if it's in our temp directory
        if path.starts_with(&self.extraction_base) && path.exists() {
            fs::remove_dir_all(path)
                .map_err(|e| TechAnalyzerError::IoError(format!("Failed to clean up: {}", e)))?;
        }

        Ok(())
    }
}

impl Default for TechFileExtractor {
    fn default() -> Self {
        Self::new()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// TESTS
// ═══════════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_extractor_creation() {
        let extractor = TechFileExtractor::new();
        assert!(extractor.extraction_base.to_string_lossy().contains("cntrl_techanalyzer"));
    }

    #[test]
    fn test_tech_support_paths() {
        assert!(TechSupportPaths::RUNNING_CONFIG.contains("running-config.xml"));
        assert!(TechSupportPaths::PLATFORM_XML.contains("platform.xml"));
    }
}
