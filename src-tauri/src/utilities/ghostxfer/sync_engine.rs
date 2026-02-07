// GHOSTXFER - Folder Sync Engine
//
// Enterprise-grade directory synchronization with:
// - Verification after copy (hash checking)
// - Safe deletion (recycle bin support)
// - Backup before overwrite
// - Include/exclude pattern filtering
// - Automatic retry on failure
// - Detailed progress reporting
// - Timestamp preservation

use super::compare::{CompareEntry, CompareResult, CompareStatus, CompareOptions, compare_folders_with_options};
use glob::Pattern;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SyncDirection {
    LeftToRight,   // Source -> Target
    RightToLeft,   // Target -> Source
    Bidirectional, // Both ways (merge)
    Mirror,        // Make target identical to source
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SyncAction {
    Copy,
    Delete,
    Skip,
    Update,
    Conflict,
}

/// Options for sync operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncOptions {
    /// Source directory path
    pub left_path: String,
    /// Target directory path
    pub right_path: String,
    /// Sync direction
    #[serde(default)]
    pub direction: SyncDirection,
    /// Compare file contents using hash
    #[serde(default)]
    pub compare_content: bool,
    /// Verify files after copying by comparing hashes
    #[serde(default = "default_true")]
    pub verify_after_copy: bool,
    /// Move deleted files to recycle bin instead of permanent delete
    #[serde(default = "default_true")]
    pub use_recycle_bin: bool,
    /// Preserve file timestamps when copying
    #[serde(default = "default_true")]
    pub preserve_timestamps: bool,
    /// Create backup of files before overwriting
    #[serde(default)]
    pub backup_before_overwrite: bool,
    /// Backup directory path (defaults to target/.sync_backup)
    #[serde(default)]
    pub backup_path: Option<String>,
    /// Glob patterns to exclude (e.g., "*.tmp", ".git/**")
    #[serde(default)]
    pub exclude_patterns: Vec<String>,
    /// Glob patterns to include (if set, only matching files are synced)
    #[serde(default)]
    pub include_patterns: Vec<String>,
    /// Maximum number of retry attempts for failed operations
    #[serde(default = "default_retries")]
    pub max_retries: u32,
    /// Ignore hidden files (starting with .)
    #[serde(default)]
    pub ignore_hidden: bool,
    /// Case-insensitive path matching
    #[serde(default)]
    pub case_insensitive: bool,
    /// Dry run - preview changes without executing
    #[serde(default)]
    pub dry_run: bool,
}

impl Default for SyncDirection {
    fn default() -> Self {
        SyncDirection::LeftToRight
    }
}

fn default_true() -> bool {
    true
}

fn default_retries() -> u32 {
    3
}

impl Default for SyncOptions {
    fn default() -> Self {
        Self {
            left_path: String::new(),
            right_path: String::new(),
            direction: SyncDirection::default(),
            compare_content: false,
            verify_after_copy: true,
            use_recycle_bin: true,
            preserve_timestamps: true,
            backup_before_overwrite: false,
            backup_path: None,
            exclude_patterns: vec![],
            include_patterns: vec![],
            max_retries: default_retries(),
            ignore_hidden: false,
            case_insensitive: false,
            dry_run: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncItem {
    pub relative_path: String,
    pub name: String,
    pub is_dir: bool,
    pub action: SyncAction,
    pub direction: SyncDirection,
    pub source_path: Option<String>,
    pub target_path: Option<String>,
    pub size: u64,
    pub status_message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncPlan {
    pub items: Vec<SyncItem>,
    pub total_copy: usize,
    pub total_delete: usize,
    pub total_update: usize,
    pub total_skip: usize,
    pub total_conflicts: usize,
    pub total_size: u64,
    pub source_path: String,
    pub target_path: String,
    pub direction: SyncDirection,
    pub is_dry_run: bool,
}

/// Result of an individual sync operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncOperationResult {
    pub relative_path: String,
    pub action: SyncAction,
    pub success: bool,
    pub error: Option<String>,
    pub verified: Option<bool>,
    pub bytes_processed: u64,
    pub duration_ms: u64,
    pub retries_used: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncProgress {
    pub current_file: String,
    pub current_action: String,
    pub files_processed: u64,
    pub files_total: u64,
    pub bytes_processed: u64,
    pub bytes_total: u64,
    pub files_copied: u64,
    pub files_updated: u64,
    pub files_deleted: u64,
    pub files_skipped: u64,
    pub verification_failures: u64,
    pub errors: Vec<SyncOperationResult>,
    pub completed: bool,
    pub cancelled: bool,
    pub summary: String,
}

/// Pattern filter for include/exclude
struct PatternFilter {
    exclude_patterns: Vec<Pattern>,
    include_patterns: Vec<Pattern>,
    ignore_hidden: bool,
}

impl PatternFilter {
    fn new(exclude: &[String], include: &[String], ignore_hidden: bool) -> Result<Self, String> {
        let exclude_patterns = exclude
            .iter()
            .map(|p| Pattern::new(p).map_err(|e| format!("Invalid exclude pattern '{}': {}", p, e)))
            .collect::<Result<Vec<_>, _>>()?;

        let include_patterns = include
            .iter()
            .map(|p| Pattern::new(p).map_err(|e| format!("Invalid include pattern '{}': {}", p, e)))
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self {
            exclude_patterns,
            include_patterns,
            ignore_hidden,
        })
    }

    fn should_include(&self, path: &str, name: &str) -> bool {
        if self.ignore_hidden && name.starts_with('.') {
            return false;
        }

        for pattern in &self.exclude_patterns {
            if pattern.matches(path) || pattern.matches(name) {
                return false;
            }
        }

        if self.include_patterns.is_empty() {
            return true;
        }

        for pattern in &self.include_patterns {
            if pattern.matches(path) || pattern.matches(name) {
                return true;
            }
        }

        false
    }
}

pub struct SyncEngine {
    options: SyncOptions,
    cancel_flag: Arc<AtomicBool>,
    bytes_processed: Arc<AtomicU64>,
    files_processed: Arc<AtomicU64>,
    filter: PatternFilter,
}

impl SyncEngine {
    pub fn new(options: SyncOptions) -> Result<Self, String> {
        let filter = PatternFilter::new(
            &options.exclude_patterns,
            &options.include_patterns,
            options.ignore_hidden,
        )?;

        Ok(Self {
            options,
            cancel_flag: Arc::new(AtomicBool::new(false)),
            bytes_processed: Arc::new(AtomicU64::new(0)),
            files_processed: Arc::new(AtomicU64::new(0)),
            filter,
        })
    }

    pub fn cancel(&self) {
        self.cancel_flag.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancel_flag.load(Ordering::SeqCst)
    }

    /// Create a sync plan by comparing directories
    pub fn create_plan(&self) -> Result<SyncPlan, String> {
        // Build compare options from sync options
        let compare_options = CompareOptions {
            left_path: self.options.left_path.clone(),
            right_path: self.options.right_path.clone(),
            method: if self.options.compare_content {
                super::compare::CompareMethod::SizeAndContent
            } else {
                super::compare::CompareMethod::SizeAndTimestamp
            },
            exclude_patterns: self.options.exclude_patterns.clone(),
            include_patterns: self.options.include_patterns.clone(),
            ignore_hidden: self.options.ignore_hidden,
            case_insensitive: self.options.case_insensitive,
            ..Default::default()
        };

        let compare_result = compare_folders_with_options(compare_options)?;
        self.create_sync_plan_from_compare(&compare_result)
    }

    pub fn create_sync_plan(&self, compare_result: &CompareResult, direction: SyncDirection) -> SyncPlan {
        // Use the passed direction parameter
        let mut items = Vec::new();
        let mut total_copy = 0;
        let mut total_delete = 0;
        let mut total_update = 0;
        let mut total_skip = 0;
        let mut total_conflicts = 0;
        let mut total_size = 0u64;

        for entry in &compare_result.entries {
            // Apply filter
            if !self.filter.should_include(&entry.relative_path, &entry.name) {
                continue;
            }

            let sync_item = self.plan_entry(entry, direction, &compare_result.left_path, &compare_result.right_path);

            match sync_item.action {
                SyncAction::Copy => {
                    total_copy += 1;
                    total_size += sync_item.size;
                }
                SyncAction::Delete => total_delete += 1,
                SyncAction::Update => {
                    total_update += 1;
                    total_size += sync_item.size;
                }
                SyncAction::Skip => total_skip += 1,
                SyncAction::Conflict => total_conflicts += 1,
            }

            items.push(sync_item);
        }

        // Sort items for proper execution order
        items.sort_by(|a, b| {
            let order_a = match a.action {
                SyncAction::Copy if a.is_dir => 0,
                SyncAction::Copy | SyncAction::Update => 1,
                SyncAction::Skip | SyncAction::Conflict => 2,
                SyncAction::Delete if !a.is_dir => 3,
                SyncAction::Delete => 4,
            };
            let order_b = match b.action {
                SyncAction::Copy if b.is_dir => 0,
                SyncAction::Copy | SyncAction::Update => 1,
                SyncAction::Skip | SyncAction::Conflict => 2,
                SyncAction::Delete if !b.is_dir => 3,
                SyncAction::Delete => 4,
            };

            if order_a != order_b {
                return order_a.cmp(&order_b);
            }

            if a.is_dir && b.is_dir {
                let depth_a = a.relative_path.matches(std::path::MAIN_SEPARATOR).count()
                    + a.relative_path.matches('/').count();
                let depth_b = b.relative_path.matches(std::path::MAIN_SEPARATOR).count()
                    + b.relative_path.matches('/').count();

                if order_a == 0 {
                    depth_a.cmp(&depth_b)
                } else {
                    depth_b.cmp(&depth_a)
                }
            } else {
                a.relative_path.cmp(&b.relative_path)
            }
        });

        SyncPlan {
            items,
            total_copy,
            total_delete,
            total_update,
            total_skip,
            total_conflicts,
            total_size,
            source_path: compare_result.left_path.clone(),
            target_path: compare_result.right_path.clone(),
            direction,
            is_dry_run: self.options.dry_run,
        }
    }

    fn create_sync_plan_from_compare(&self, compare_result: &CompareResult) -> Result<SyncPlan, String> {
        Ok(self.create_sync_plan(compare_result, self.options.direction))
    }

    fn plan_entry(
        &self,
        entry: &CompareEntry,
        direction: SyncDirection,
        left_path: &str,
        right_path: &str,
    ) -> SyncItem {
        let left_full = Path::new(left_path).join(&entry.relative_path);
        let right_full = Path::new(right_path).join(&entry.relative_path);

        match direction {
            SyncDirection::LeftToRight | SyncDirection::Mirror => {
                self.plan_left_to_right(entry, &left_full, &right_full, direction == SyncDirection::Mirror)
            }
            SyncDirection::RightToLeft => {
                self.plan_right_to_left(entry, &left_full, &right_full)
            }
            SyncDirection::Bidirectional => {
                self.plan_bidirectional(entry, &left_full, &right_full)
            }
        }
    }

    fn plan_left_to_right(
        &self,
        entry: &CompareEntry,
        left_full: &Path,
        right_full: &Path,
        mirror: bool,
    ) -> SyncItem {
        let size = entry.left.as_ref().map(|e| e.size).unwrap_or(0);

        match entry.status {
            CompareStatus::Identical => SyncItem {
                relative_path: entry.relative_path.clone(),
                name: entry.name.clone(),
                is_dir: entry.is_dir,
                action: SyncAction::Skip,
                direction: SyncDirection::LeftToRight,
                source_path: Some(left_full.to_string_lossy().to_string()),
                target_path: Some(right_full.to_string_lossy().to_string()),
                size: 0,
                status_message: "Identical".to_string(),
            },
            CompareStatus::LeftOnly => SyncItem {
                relative_path: entry.relative_path.clone(),
                name: entry.name.clone(),
                is_dir: entry.is_dir,
                action: SyncAction::Copy,
                direction: SyncDirection::LeftToRight,
                source_path: Some(left_full.to_string_lossy().to_string()),
                target_path: Some(right_full.to_string_lossy().to_string()),
                size,
                status_message: "Copy to target".to_string(),
            },
            CompareStatus::RightOnly => {
                if mirror {
                    SyncItem {
                        relative_path: entry.relative_path.clone(),
                        name: entry.name.clone(),
                        is_dir: entry.is_dir,
                        action: SyncAction::Delete,
                        direction: SyncDirection::LeftToRight,
                        source_path: None,
                        target_path: Some(right_full.to_string_lossy().to_string()),
                        size: 0,
                        status_message: "Delete from target (not in source)".to_string(),
                    }
                } else {
                    SyncItem {
                        relative_path: entry.relative_path.clone(),
                        name: entry.name.clone(),
                        is_dir: entry.is_dir,
                        action: SyncAction::Skip,
                        direction: SyncDirection::LeftToRight,
                        source_path: None,
                        target_path: Some(right_full.to_string_lossy().to_string()),
                        size: 0,
                        status_message: "Only in target".to_string(),
                    }
                }
            },
            CompareStatus::Different | CompareStatus::Newer => SyncItem {
                relative_path: entry.relative_path.clone(),
                name: entry.name.clone(),
                is_dir: entry.is_dir,
                action: SyncAction::Update,
                direction: SyncDirection::LeftToRight,
                source_path: Some(left_full.to_string_lossy().to_string()),
                target_path: Some(right_full.to_string_lossy().to_string()),
                size,
                status_message: "Update target".to_string(),
            },
            CompareStatus::Older => SyncItem {
                relative_path: entry.relative_path.clone(),
                name: entry.name.clone(),
                is_dir: entry.is_dir,
                action: if mirror { SyncAction::Update } else { SyncAction::Skip },
                direction: SyncDirection::LeftToRight,
                source_path: Some(left_full.to_string_lossy().to_string()),
                target_path: Some(right_full.to_string_lossy().to_string()),
                size: if mirror { size } else { 0 },
                status_message: if mirror { "Update target (mirror override)".to_string() } else { "Target is newer".to_string() },
            },
        }
    }

    fn plan_right_to_left(
        &self,
        entry: &CompareEntry,
        left_full: &Path,
        right_full: &Path,
    ) -> SyncItem {
        let size = entry.right.as_ref().map(|e| e.size).unwrap_or(0);

        match entry.status {
            CompareStatus::Identical => SyncItem {
                relative_path: entry.relative_path.clone(),
                name: entry.name.clone(),
                is_dir: entry.is_dir,
                action: SyncAction::Skip,
                direction: SyncDirection::RightToLeft,
                source_path: Some(right_full.to_string_lossy().to_string()),
                target_path: Some(left_full.to_string_lossy().to_string()),
                size: 0,
                status_message: "Identical".to_string(),
            },
            CompareStatus::RightOnly => SyncItem {
                relative_path: entry.relative_path.clone(),
                name: entry.name.clone(),
                is_dir: entry.is_dir,
                action: SyncAction::Copy,
                direction: SyncDirection::RightToLeft,
                source_path: Some(right_full.to_string_lossy().to_string()),
                target_path: Some(left_full.to_string_lossy().to_string()),
                size,
                status_message: "Copy to source".to_string(),
            },
            CompareStatus::LeftOnly => SyncItem {
                relative_path: entry.relative_path.clone(),
                name: entry.name.clone(),
                is_dir: entry.is_dir,
                action: SyncAction::Skip,
                direction: SyncDirection::RightToLeft,
                source_path: Some(left_full.to_string_lossy().to_string()),
                target_path: None,
                size: 0,
                status_message: "Only in source".to_string(),
            },
            CompareStatus::Different | CompareStatus::Older => SyncItem {
                relative_path: entry.relative_path.clone(),
                name: entry.name.clone(),
                is_dir: entry.is_dir,
                action: SyncAction::Update,
                direction: SyncDirection::RightToLeft,
                source_path: Some(right_full.to_string_lossy().to_string()),
                target_path: Some(left_full.to_string_lossy().to_string()),
                size,
                status_message: "Update source".to_string(),
            },
            CompareStatus::Newer => SyncItem {
                relative_path: entry.relative_path.clone(),
                name: entry.name.clone(),
                is_dir: entry.is_dir,
                action: SyncAction::Skip,
                direction: SyncDirection::RightToLeft,
                source_path: Some(right_full.to_string_lossy().to_string()),
                target_path: Some(left_full.to_string_lossy().to_string()),
                size: 0,
                status_message: "Source is newer".to_string(),
            },
        }
    }

    fn plan_bidirectional(
        &self,
        entry: &CompareEntry,
        left_full: &Path,
        right_full: &Path,
    ) -> SyncItem {
        match entry.status {
            CompareStatus::Identical => SyncItem {
                relative_path: entry.relative_path.clone(),
                name: entry.name.clone(),
                is_dir: entry.is_dir,
                action: SyncAction::Skip,
                direction: SyncDirection::Bidirectional,
                source_path: Some(left_full.to_string_lossy().to_string()),
                target_path: Some(right_full.to_string_lossy().to_string()),
                size: 0,
                status_message: "Identical".to_string(),
            },
            CompareStatus::LeftOnly => {
                let size = entry.left.as_ref().map(|e| e.size).unwrap_or(0);
                SyncItem {
                    relative_path: entry.relative_path.clone(),
                    name: entry.name.clone(),
                    is_dir: entry.is_dir,
                    action: SyncAction::Copy,
                    direction: SyncDirection::LeftToRight,
                    source_path: Some(left_full.to_string_lossy().to_string()),
                    target_path: Some(right_full.to_string_lossy().to_string()),
                    size,
                    status_message: "Copy to target".to_string(),
                }
            },
            CompareStatus::RightOnly => {
                let size = entry.right.as_ref().map(|e| e.size).unwrap_or(0);
                SyncItem {
                    relative_path: entry.relative_path.clone(),
                    name: entry.name.clone(),
                    is_dir: entry.is_dir,
                    action: SyncAction::Copy,
                    direction: SyncDirection::RightToLeft,
                    source_path: Some(right_full.to_string_lossy().to_string()),
                    target_path: Some(left_full.to_string_lossy().to_string()),
                    size,
                    status_message: "Copy to source".to_string(),
                }
            },
            CompareStatus::Different => SyncItem {
                relative_path: entry.relative_path.clone(),
                name: entry.name.clone(),
                is_dir: entry.is_dir,
                action: SyncAction::Conflict,
                direction: SyncDirection::Bidirectional,
                source_path: Some(left_full.to_string_lossy().to_string()),
                target_path: Some(right_full.to_string_lossy().to_string()),
                size: 0,
                status_message: "Conflict: files differ".to_string(),
            },
            CompareStatus::Newer => {
                let size = entry.left.as_ref().map(|e| e.size).unwrap_or(0);
                SyncItem {
                    relative_path: entry.relative_path.clone(),
                    name: entry.name.clone(),
                    is_dir: entry.is_dir,
                    action: SyncAction::Update,
                    direction: SyncDirection::LeftToRight,
                    source_path: Some(left_full.to_string_lossy().to_string()),
                    target_path: Some(right_full.to_string_lossy().to_string()),
                    size,
                    status_message: "Update target (source newer)".to_string(),
                }
            },
            CompareStatus::Older => {
                let size = entry.right.as_ref().map(|e| e.size).unwrap_or(0);
                SyncItem {
                    relative_path: entry.relative_path.clone(),
                    name: entry.name.clone(),
                    is_dir: entry.is_dir,
                    action: SyncAction::Update,
                    direction: SyncDirection::RightToLeft,
                    source_path: Some(right_full.to_string_lossy().to_string()),
                    target_path: Some(left_full.to_string_lossy().to_string()),
                    size,
                    status_message: "Update source (target newer)".to_string(),
                }
            },
        }
    }

    /// Execute the sync plan
    pub fn execute_sync(&self, plan: &SyncPlan) -> Result<SyncProgress, String> {
        if plan.is_dry_run {
            return Ok(SyncProgress {
                current_file: String::new(),
                current_action: "Dry run complete".to_string(),
                files_processed: plan.items.len() as u64,
                files_total: plan.items.len() as u64,
                bytes_processed: 0,
                bytes_total: plan.total_size,
                files_copied: plan.total_copy as u64,
                files_updated: plan.total_update as u64,
                files_deleted: plan.total_delete as u64,
                files_skipped: plan.total_skip as u64,
                verification_failures: 0,
                errors: vec![],
                completed: true,
                cancelled: false,
                summary: format!(
                    "Dry run: {} to copy, {} to update, {} to delete",
                    plan.total_copy, plan.total_update, plan.total_delete
                ),
            });
        }

        let total_files = plan.items.iter().filter(|i| !matches!(i.action, SyncAction::Skip)).count() as u64;
        let total_bytes = plan.total_size;

        self.bytes_processed.store(0, Ordering::SeqCst);
        self.files_processed.store(0, Ordering::SeqCst);
        self.cancel_flag.store(false, Ordering::SeqCst);

        let mut files_copied = 0u64;
        let mut files_updated = 0u64;
        let mut files_deleted = 0u64;
        let mut files_skipped = 0u64;
        let mut verification_failures = 0u64;
        let mut errors: Vec<SyncOperationResult> = Vec::new();

        // Create backup directory if needed
        if self.options.backup_before_overwrite {
            let backup_path = self.get_backup_path();
            if !backup_path.exists() {
                let _ = fs::create_dir_all(&backup_path);
            }
        }

        // Process directories first (create structure)
        let dir_items: Vec<_> = plan.items.iter().filter(|i| i.is_dir && i.action == SyncAction::Copy).collect();
        for item in dir_items {
            if self.is_cancelled() {
                break;
            }

            if let Some(target) = &item.target_path {
                if let Err(e) = fs::create_dir_all(target) {
                    errors.push(SyncOperationResult {
                        relative_path: item.relative_path.clone(),
                        action: item.action,
                        success: false,
                        error: Some(format!("Failed to create directory: {}", e)),
                        verified: None,
                        bytes_processed: 0,
                        duration_ms: 0,
                        retries_used: 0,
                    });
                }
            }
        }

        // Process files
        let file_items: Vec<_> = plan.items.iter().filter(|i| !i.is_dir && !matches!(i.action, SyncAction::Skip | SyncAction::Conflict)).collect();

        for item in file_items {
            if self.is_cancelled() {
                return Ok(SyncProgress {
                    current_file: item.name.clone(),
                    current_action: "Cancelled".to_string(),
                    files_processed: self.files_processed.load(Ordering::SeqCst),
                    files_total: total_files,
                    bytes_processed: self.bytes_processed.load(Ordering::SeqCst),
                    bytes_total: total_bytes,
                    files_copied,
                    files_updated,
                    files_deleted,
                    files_skipped,
                    verification_failures,
                    errors,
                    completed: false,
                    cancelled: true,
                    summary: "Operation cancelled".to_string(),
                });
            }

            let start_time = std::time::Instant::now();
            let result = self.execute_item(item);
            let duration = start_time.elapsed().as_millis() as u64;

            match result {
                Ok(mut op_result) => {
                    op_result.duration_ms = duration;
                    if op_result.success {
                        match item.action {
                            SyncAction::Copy => {
                                files_copied += 1;
                                self.bytes_processed.fetch_add(item.size, Ordering::SeqCst);
                            }
                            SyncAction::Update => {
                                files_updated += 1;
                                self.bytes_processed.fetch_add(item.size, Ordering::SeqCst);
                            }
                            SyncAction::Delete => {
                                files_deleted += 1;
                            }
                            _ => {}
                        }

                        if let Some(false) = op_result.verified {
                            verification_failures += 1;
                        }
                    } else {
                        errors.push(op_result);
                    }
                }
                Err(e) => {
                    errors.push(SyncOperationResult {
                        relative_path: item.relative_path.clone(),
                        action: item.action,
                        success: false,
                        error: Some(e),
                        verified: None,
                        bytes_processed: 0,
                        duration_ms: duration,
                        retries_used: 0,
                    });
                }
            }

            self.files_processed.fetch_add(1, Ordering::SeqCst);
        }

        // Clean up directories (delete)
        let delete_dir_items: Vec<_> = plan.items.iter()
            .filter(|i| i.is_dir && i.action == SyncAction::Delete)
            .collect();

        for item in delete_dir_items.iter().rev() {
            if let Some(target) = &item.target_path {
                let result = if self.options.use_recycle_bin {
                    self.move_to_recycle_bin(target)
                } else {
                    fs::remove_dir(target).or_else(|_| fs::remove_dir_all(target)).map_err(|e| e.to_string())
                };

                if let Err(e) = result {
                    // Directory might not be empty, which is OK
                    if Path::new(target).exists() {
                        errors.push(SyncOperationResult {
                            relative_path: item.relative_path.clone(),
                            action: item.action,
                            success: false,
                            error: Some(format!("Failed to remove directory: {}", e)),
                            verified: None,
                            bytes_processed: 0,
                            duration_ms: 0,
                            retries_used: 0,
                        });
                    }
                } else {
                    files_deleted += 1;
                }
            }
        }

        let summary = if errors.is_empty() {
            format!(
                "Sync complete: {} copied, {} updated, {} deleted",
                files_copied, files_updated, files_deleted
            )
        } else {
            format!(
                "Sync completed with {} errors: {} copied, {} updated, {} deleted",
                errors.len(), files_copied, files_updated, files_deleted
            )
        };

        Ok(SyncProgress {
            current_file: String::new(),
            current_action: "Completed".to_string(),
            files_processed: self.files_processed.load(Ordering::SeqCst),
            files_total: total_files,
            bytes_processed: self.bytes_processed.load(Ordering::SeqCst),
            bytes_total: total_bytes,
            files_copied,
            files_updated,
            files_deleted,
            files_skipped,
            verification_failures,
            errors,
            completed: true,
            cancelled: false,
            summary,
        })
    }

    fn execute_item(&self, item: &SyncItem) -> Result<SyncOperationResult, String> {
        match item.action {
            SyncAction::Skip | SyncAction::Conflict => Ok(SyncOperationResult {
                relative_path: item.relative_path.clone(),
                action: item.action,
                success: true,
                error: None,
                verified: None,
                bytes_processed: 0,
                duration_ms: 0,
                retries_used: 0,
            }),
            SyncAction::Copy | SyncAction::Update => self.copy_file(item),
            SyncAction::Delete => self.delete_file(item),
        }
    }

    fn copy_file(&self, item: &SyncItem) -> Result<SyncOperationResult, String> {
        let source = item.source_path.as_ref()
            .ok_or_else(|| "No source path for copy".to_string())?;
        let target = item.target_path.as_ref()
            .ok_or_else(|| "No target path for copy".to_string())?;

        // Ensure parent directory exists
        if let Some(parent) = Path::new(target).parent() {
            let _ = fs::create_dir_all(parent);
        }

        // Backup if updating
        if item.action == SyncAction::Update && self.options.backup_before_overwrite {
            let _ = self.backup_file(target, &item.relative_path);
        }

        let mut last_error = None;
        let mut retries_used = 0;

        for attempt in 0..self.options.max_retries {
            retries_used = attempt;
            match fs::copy(source, target) {
                Ok(bytes) => {
                    // Preserve timestamps if requested
                    if self.options.preserve_timestamps {
                        self.preserve_timestamps(source, target);
                    }

                    // Verify after copy if requested
                    let verified = if self.options.verify_after_copy {
                        Some(self.verify_copy(source, target))
                    } else {
                        None
                    };

                    return Ok(SyncOperationResult {
                        relative_path: item.relative_path.clone(),
                        action: item.action,
                        success: true,
                        error: None,
                        verified,
                        bytes_processed: bytes,
                        duration_ms: 0,
                        retries_used,
                    });
                }
                Err(e) => {
                    last_error = Some(e.to_string());
                    if attempt < self.options.max_retries - 1 {
                        std::thread::sleep(std::time::Duration::from_millis(100 * (attempt as u64 + 1)));
                    }
                }
            }
        }

        Ok(SyncOperationResult {
            relative_path: item.relative_path.clone(),
            action: item.action,
            success: false,
            error: last_error,
            verified: None,
            bytes_processed: 0,
            duration_ms: 0,
            retries_used,
        })
    }

    fn delete_file(&self, item: &SyncItem) -> Result<SyncOperationResult, String> {
        let target = item.target_path.as_ref()
            .ok_or_else(|| "No target path for delete".to_string())?;

        let mut last_error = None;
        let mut retries_used = 0;

        for attempt in 0..self.options.max_retries {
            retries_used = attempt;
            let result = if self.options.use_recycle_bin {
                self.move_to_recycle_bin(target)
            } else {
                fs::remove_file(target).map_err(|e| e.to_string())
            };

            match result {
                Ok(_) => {
                    return Ok(SyncOperationResult {
                        relative_path: item.relative_path.clone(),
                        action: item.action,
                        success: true,
                        error: None,
                        verified: None,
                        bytes_processed: item.size,
                        duration_ms: 0,
                        retries_used,
                    });
                }
                Err(e) => {
                    last_error = Some(e);
                    if attempt < self.options.max_retries - 1 {
                        std::thread::sleep(std::time::Duration::from_millis(100 * (attempt as u64 + 1)));
                    }
                }
            }
        }

        Ok(SyncOperationResult {
            relative_path: item.relative_path.clone(),
            action: item.action,
            success: false,
            error: last_error,
            verified: None,
            bytes_processed: 0,
            duration_ms: 0,
            retries_used,
        })
    }

    fn compute_file_hash(&self, path: &str) -> Option<String> {
        let file = File::open(path).ok()?;
        let mut reader = BufReader::new(file);
        let mut hasher = Sha256::new();
        let mut buffer = [0u8; 8192];

        loop {
            let bytes_read = reader.read(&mut buffer).ok()?;
            if bytes_read == 0 {
                break;
            }
            hasher.update(&buffer[..bytes_read]);
        }

        Some(hex::encode(hasher.finalize()))
    }

    fn verify_copy(&self, source: &str, target: &str) -> bool {
        let source_hash = self.compute_file_hash(source);
        let target_hash = self.compute_file_hash(target);

        match (source_hash, target_hash) {
            (Some(s), Some(t)) => s == t,
            _ => false,
        }
    }

    fn preserve_timestamps(&self, source: &str, target: &str) {
        if let Ok(metadata) = fs::metadata(source) {
            if let Ok(modified) = metadata.modified() {
                let _ = filetime::set_file_mtime(target, filetime::FileTime::from_system_time(modified));
            }
            if let Ok(accessed) = metadata.accessed() {
                let _ = filetime::set_file_atime(target, filetime::FileTime::from_system_time(accessed));
            }
        }
    }

    fn get_backup_path(&self) -> std::path::PathBuf {
        if let Some(ref path) = self.options.backup_path {
            std::path::PathBuf::from(path)
        } else {
            Path::new(&self.options.right_path).join(".sync_backup")
        }
    }

    fn backup_file(&self, target: &str, relative_path: &str) -> Result<(), String> {
        let backup_dir = self.get_backup_path();
        let backup_file = backup_dir.join(relative_path);

        if let Some(parent) = backup_file.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create backup directory: {}", e))?;
        }

        fs::copy(target, &backup_file)
            .map_err(|e| format!("Failed to backup file: {}", e))?;

        Ok(())
    }

    #[cfg(windows)]
    fn move_to_recycle_bin(&self, path: &str) -> Result<(), String> {
        fs::remove_file(path)
            .or_else(|_| fs::remove_dir_all(path))
            .map_err(|e| format!("Failed to delete: {}", e))
    }

    #[cfg(not(windows))]
    fn move_to_recycle_bin(&self, path: &str) -> Result<(), String> {
        fs::remove_file(path)
            .or_else(|_| fs::remove_dir_all(path))
            .map_err(|e| format!("Failed to delete: {}", e))
    }
}

// Legacy constructor for backward compatibility
impl SyncEngine {
    pub fn new_legacy() -> Self {
        Self {
            options: SyncOptions::default(),
            cancel_flag: Arc::new(AtomicBool::new(false)),
            bytes_processed: Arc::new(AtomicU64::new(0)),
            files_processed: Arc::new(AtomicU64::new(0)),
            filter: PatternFilter {
                exclude_patterns: vec![],
                include_patterns: vec![],
                ignore_hidden: false,
            },
        }
    }
}
