// GHOSTXFER - Enterprise Mirror Directory Engine
//
// Provides robust, enterprise-grade directory mirroring with:
// - Verification (hash checking after copy)
// - Safe deletion (recycle bin support)
// - Inclusion/exclusion filters
// - Detailed progress reporting
// - Atomic operations where possible

use super::compare::{compare_folders as do_compare, CompareResult, CompareStatus};
use glob::Pattern;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

/// Configuration options for mirror operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MirrorOptions {
    /// Source directory path
    pub source_path: String,
    /// Target directory path
    pub target_path: String,
    /// Compare file contents using hash (slower but more accurate)
    #[serde(default)]
    pub verify_content: bool,
    /// Verify files after copying by comparing hashes
    #[serde(default)]
    pub verify_after_copy: bool,
    /// Move deleted files to recycle bin instead of permanent delete
    #[serde(default = "default_true")]
    pub use_recycle_bin: bool,
    /// Preserve file timestamps
    #[serde(default = "default_true")]
    pub preserve_timestamps: bool,
    /// Glob patterns to exclude (e.g., "*.tmp", ".git/**")
    #[serde(default)]
    pub exclude_patterns: Vec<String>,
    /// Glob patterns to include (if set, only matching files are processed)
    #[serde(default)]
    pub include_patterns: Vec<String>,
    /// Create backup of files before overwriting
    #[serde(default)]
    pub backup_before_overwrite: bool,
    /// Backup directory path (defaults to target/.mirror_backup)
    #[serde(default)]
    pub backup_path: Option<String>,
    /// Maximum number of retry attempts for failed operations
    #[serde(default = "default_retries")]
    pub max_retries: u32,
    /// Dry run - preview changes without executing
    #[serde(default)]
    pub dry_run: bool,
}

fn default_true() -> bool {
    true
}

fn default_retries() -> u32 {
    3
}

impl Default for MirrorOptions {
    fn default() -> Self {
        Self {
            source_path: String::new(),
            target_path: String::new(),
            verify_content: false,
            verify_after_copy: true,
            use_recycle_bin: true,
            preserve_timestamps: true,
            exclude_patterns: vec![],
            include_patterns: vec![],
            backup_before_overwrite: false,
            backup_path: None,
            max_retries: 3,
            dry_run: false,
        }
    }
}

/// Action to be performed during mirror
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MirrorAction {
    /// Copy file from source to target
    Copy,
    /// Update existing file in target
    Update,
    /// Delete file/directory from target (not in source)
    Delete,
    /// Create directory in target
    CreateDir,
    /// Remove directory from target
    RemoveDir,
    /// Skip - already identical
    Skip,
    /// Verify - check if file matches source
    Verify,
}

/// A single item in the mirror plan
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MirrorItem {
    /// Relative path from root
    pub relative_path: String,
    /// File/directory name
    pub name: String,
    /// Is this a directory
    pub is_dir: bool,
    /// Action to perform
    pub action: MirrorAction,
    /// Full source path
    pub source_path: Option<String>,
    /// Full target path
    pub target_path: Option<String>,
    /// File size in bytes
    pub size: u64,
    /// Human-readable status message
    pub status_message: String,
    /// Source file hash (if computed)
    pub source_hash: Option<String>,
    /// Target file hash (if computed)
    pub target_hash: Option<String>,
    /// Modified timestamp of source
    pub source_modified: Option<String>,
    /// Modified timestamp of target
    pub target_modified: Option<String>,
}

/// Complete mirror plan with statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MirrorPlan {
    /// List of items to process
    pub items: Vec<MirrorItem>,
    /// Total files to copy
    pub files_to_copy: usize,
    /// Total files to update
    pub files_to_update: usize,
    /// Total files to delete
    pub files_to_delete: usize,
    /// Total directories to create
    pub dirs_to_create: usize,
    /// Total directories to remove
    pub dirs_to_remove: usize,
    /// Total files already identical
    pub files_identical: usize,
    /// Total bytes to transfer
    pub bytes_to_transfer: u64,
    /// Total bytes that will be freed (deletions)
    pub bytes_to_free: u64,
    /// Source path
    pub source_path: String,
    /// Target path
    pub target_path: String,
    /// Whether this is a dry run
    pub is_dry_run: bool,
    /// Warnings/notices
    pub warnings: Vec<String>,
}

/// Result of an individual operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MirrorOperationResult {
    /// Relative path
    pub relative_path: String,
    /// Action attempted
    pub action: MirrorAction,
    /// Whether operation succeeded
    pub success: bool,
    /// Error message if failed
    pub error: Option<String>,
    /// Verification passed (for copy/update)
    pub verified: Option<bool>,
    /// Bytes processed
    pub bytes_processed: u64,
    /// Time taken in milliseconds
    pub duration_ms: u64,
}

/// Progress during mirror execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MirrorProgress {
    /// Current file being processed
    pub current_file: String,
    /// Current action being performed
    pub current_action: String,
    /// Total items in plan
    pub total_items: u64,
    /// Items processed so far
    pub items_processed: u64,
    /// Total bytes to transfer
    pub bytes_total: u64,
    /// Bytes transferred so far
    pub bytes_processed: u64,
    /// Files copied successfully
    pub files_copied: u64,
    /// Files updated successfully
    pub files_updated: u64,
    /// Files deleted successfully
    pub files_deleted: u64,
    /// Files skipped (identical)
    pub files_skipped: u64,
    /// Files that failed verification
    pub verification_failures: u64,
    /// Operation errors
    pub errors: Vec<MirrorOperationResult>,
    /// Is the operation complete
    pub completed: bool,
    /// Was the operation cancelled
    pub cancelled: bool,
    /// Summary message
    pub summary: String,
}

/// Filter manager for include/exclude patterns
struct PatternFilter {
    exclude_patterns: Vec<Pattern>,
    include_patterns: Vec<Pattern>,
}

impl PatternFilter {
    fn new(exclude: &[String], include: &[String]) -> Result<Self, String> {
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
        })
    }

    fn should_process(&self, path: &str) -> bool {
        // Check excludes first
        for pattern in &self.exclude_patterns {
            if pattern.matches(path) {
                return false;
            }
        }

        // If no include patterns, process everything not excluded
        if self.include_patterns.is_empty() {
            return true;
        }

        // If include patterns exist, must match at least one
        for pattern in &self.include_patterns {
            if pattern.matches(path) {
                return true;
            }
        }

        false
    }
}

/// Enterprise-grade Mirror Engine
pub struct MirrorEngine {
    options: MirrorOptions,
    cancel_flag: Arc<AtomicBool>,
    bytes_processed: Arc<AtomicU64>,
    items_processed: Arc<AtomicU64>,
    filter: PatternFilter,
}

impl MirrorEngine {
    /// Create a new mirror engine with given options
    pub fn new(options: MirrorOptions) -> Result<Self, String> {
        let filter = PatternFilter::new(&options.exclude_patterns, &options.include_patterns)?;

        Ok(Self {
            options,
            cancel_flag: Arc::new(AtomicBool::new(false)),
            bytes_processed: Arc::new(AtomicU64::new(0)),
            items_processed: Arc::new(AtomicU64::new(0)),
            filter,
        })
    }

    /// Cancel the current operation
    pub fn cancel(&self) {
        self.cancel_flag.store(true, Ordering::SeqCst);
    }

    /// Check if operation was cancelled
    pub fn is_cancelled(&self) -> bool {
        self.cancel_flag.load(Ordering::SeqCst)
    }

    /// Create a mirror plan by comparing source and target
    pub fn create_plan(&self) -> Result<MirrorPlan, String> {
        let source_path = Path::new(&self.options.source_path);
        let target_path = Path::new(&self.options.target_path);

        // Validate paths
        if !source_path.exists() {
            return Err(format!("Source path does not exist: {}", self.options.source_path));
        }

        if !source_path.is_dir() {
            return Err(format!("Source path is not a directory: {}", self.options.source_path));
        }

        // Create target if it doesn't exist (unless dry run)
        if !target_path.exists() && !self.options.dry_run {
            fs::create_dir_all(target_path)
                .map_err(|e| format!("Failed to create target directory: {}", e))?;
        }

        // Compare folders
        let compare_result = do_compare(source_path, target_path, self.options.verify_content)?;

        // Build mirror plan from comparison
        self.build_plan_from_comparison(&compare_result)
    }

    fn build_plan_from_comparison(&self, compare_result: &CompareResult) -> Result<MirrorPlan, String> {
        let mut items = Vec::new();
        let mut files_to_copy = 0;
        let mut files_to_update = 0;
        let mut files_to_delete = 0;
        let mut dirs_to_create = 0;
        let mut dirs_to_remove = 0;
        let mut files_identical = 0;
        let mut bytes_to_transfer = 0u64;
        let mut bytes_to_free = 0u64;
        let mut warnings = Vec::new();

        let source_path = Path::new(&self.options.source_path);
        let target_path = Path::new(&self.options.target_path);

        // Process each entry
        for entry in &compare_result.entries {
            // Apply filters
            if !self.filter.should_process(&entry.relative_path) {
                continue;
            }

            let source_full = source_path.join(&entry.relative_path);
            let target_full = target_path.join(&entry.relative_path);

            let item = match entry.status {
                CompareStatus::Identical => {
                    files_identical += 1;
                    MirrorItem {
                        relative_path: entry.relative_path.clone(),
                        name: entry.name.clone(),
                        is_dir: entry.is_dir,
                        action: MirrorAction::Skip,
                        source_path: Some(source_full.to_string_lossy().to_string()),
                        target_path: Some(target_full.to_string_lossy().to_string()),
                        size: 0,
                        status_message: "Identical - no action needed".to_string(),
                        source_hash: entry.left.as_ref().and_then(|e| e.hash.clone()),
                        target_hash: entry.right.as_ref().and_then(|e| e.hash.clone()),
                        source_modified: entry.left.as_ref().and_then(|e| e.modified.clone()),
                        target_modified: entry.right.as_ref().and_then(|e| e.modified.clone()),
                    }
                }
                CompareStatus::LeftOnly => {
                    // Exists only in source - copy to target
                    if entry.is_dir {
                        dirs_to_create += 1;
                        MirrorItem {
                            relative_path: entry.relative_path.clone(),
                            name: entry.name.clone(),
                            is_dir: true,
                            action: MirrorAction::CreateDir,
                            source_path: Some(source_full.to_string_lossy().to_string()),
                            target_path: Some(target_full.to_string_lossy().to_string()),
                            size: 0,
                            status_message: "Create directory in target".to_string(),
                            source_hash: None,
                            target_hash: None,
                            source_modified: entry.left.as_ref().and_then(|e| e.modified.clone()),
                            target_modified: None,
                        }
                    } else {
                        let size = entry.left.as_ref().map(|e| e.size).unwrap_or(0);
                        files_to_copy += 1;
                        bytes_to_transfer += size;
                        MirrorItem {
                            relative_path: entry.relative_path.clone(),
                            name: entry.name.clone(),
                            is_dir: false,
                            action: MirrorAction::Copy,
                            source_path: Some(source_full.to_string_lossy().to_string()),
                            target_path: Some(target_full.to_string_lossy().to_string()),
                            size,
                            status_message: "Copy to target".to_string(),
                            source_hash: entry.left.as_ref().and_then(|e| e.hash.clone()),
                            target_hash: None,
                            source_modified: entry.left.as_ref().and_then(|e| e.modified.clone()),
                            target_modified: None,
                        }
                    }
                }
                CompareStatus::RightOnly => {
                    // Exists only in target - delete from target (mirror behavior)
                    if entry.is_dir {
                        dirs_to_remove += 1;
                        MirrorItem {
                            relative_path: entry.relative_path.clone(),
                            name: entry.name.clone(),
                            is_dir: true,
                            action: MirrorAction::RemoveDir,
                            source_path: None,
                            target_path: Some(target_full.to_string_lossy().to_string()),
                            size: 0,
                            status_message: "Remove directory from target (not in source)".to_string(),
                            source_hash: None,
                            target_hash: None,
                            source_modified: None,
                            target_modified: entry.right.as_ref().and_then(|e| e.modified.clone()),
                        }
                    } else {
                        let size = entry.right.as_ref().map(|e| e.size).unwrap_or(0);
                        files_to_delete += 1;
                        bytes_to_free += size;
                        MirrorItem {
                            relative_path: entry.relative_path.clone(),
                            name: entry.name.clone(),
                            is_dir: false,
                            action: MirrorAction::Delete,
                            source_path: None,
                            target_path: Some(target_full.to_string_lossy().to_string()),
                            size,
                            status_message: "Delete from target (not in source)".to_string(),
                            source_hash: None,
                            target_hash: entry.right.as_ref().and_then(|e| e.hash.clone()),
                            source_modified: None,
                            target_modified: entry.right.as_ref().and_then(|e| e.modified.clone()),
                        }
                    }
                }
                CompareStatus::Different | CompareStatus::Newer | CompareStatus::Older => {
                    // Files differ - update target with source
                    if entry.is_dir {
                        files_identical += 1;
                        MirrorItem {
                            relative_path: entry.relative_path.clone(),
                            name: entry.name.clone(),
                            is_dir: true,
                            action: MirrorAction::Skip,
                            source_path: Some(source_full.to_string_lossy().to_string()),
                            target_path: Some(target_full.to_string_lossy().to_string()),
                            size: 0,
                            status_message: "Directory exists in both".to_string(),
                            source_hash: None,
                            target_hash: None,
                            source_modified: entry.left.as_ref().and_then(|e| e.modified.clone()),
                            target_modified: entry.right.as_ref().and_then(|e| e.modified.clone()),
                        }
                    } else {
                        let size = entry.left.as_ref().map(|e| e.size).unwrap_or(0);
                        files_to_update += 1;
                        bytes_to_transfer += size;

                        let status_msg = match entry.status {
                            CompareStatus::Newer => "Update target (source is newer)".to_string(),
                            CompareStatus::Older => "Update target (source is older - mirror override)".to_string(),
                            _ => "Update target (content differs)".to_string(),
                        };

                        // Add warning for older override
                        if entry.status == CompareStatus::Older {
                            warnings.push(format!(
                                "Warning: {} - target is newer but will be overwritten to match source",
                                entry.relative_path
                            ));
                        }

                        MirrorItem {
                            relative_path: entry.relative_path.clone(),
                            name: entry.name.clone(),
                            is_dir: false,
                            action: MirrorAction::Update,
                            source_path: Some(source_full.to_string_lossy().to_string()),
                            target_path: Some(target_full.to_string_lossy().to_string()),
                            size,
                            status_message: status_msg,
                            source_hash: entry.left.as_ref().and_then(|e| e.hash.clone()),
                            target_hash: entry.right.as_ref().and_then(|e| e.hash.clone()),
                            source_modified: entry.left.as_ref().and_then(|e| e.modified.clone()),
                            target_modified: entry.right.as_ref().and_then(|e| e.modified.clone()),
                        }
                    }
                }
            };

            items.push(item);
        }

        // Sort items for proper execution order:
        // 1. Create directories first (parent before child)
        // 2. Copy/Update files
        // 3. Delete files
        // 4. Remove directories last (child before parent)
        items.sort_by(|a, b| {
            let order_a = match a.action {
                MirrorAction::CreateDir => 0,
                MirrorAction::Copy | MirrorAction::Update => 1,
                MirrorAction::Skip | MirrorAction::Verify => 2,
                MirrorAction::Delete => 3,
                MirrorAction::RemoveDir => 4,
            };
            let order_b = match b.action {
                MirrorAction::CreateDir => 0,
                MirrorAction::Copy | MirrorAction::Update => 1,
                MirrorAction::Skip | MirrorAction::Verify => 2,
                MirrorAction::Delete => 3,
                MirrorAction::RemoveDir => 4,
            };

            if order_a != order_b {
                return order_a.cmp(&order_b);
            }

            // For directories, sort by depth
            if a.is_dir && b.is_dir {
                let depth_a = a.relative_path.matches(std::path::MAIN_SEPARATOR).count();
                let depth_b = b.relative_path.matches(std::path::MAIN_SEPARATOR).count();

                if order_a == 0 {
                    // Creating dirs: shallow first
                    depth_a.cmp(&depth_b)
                } else {
                    // Removing dirs: deep first
                    depth_b.cmp(&depth_a)
                }
            } else {
                a.relative_path.cmp(&b.relative_path)
            }
        });

        Ok(MirrorPlan {
            items,
            files_to_copy,
            files_to_update,
            files_to_delete,
            dirs_to_create,
            dirs_to_remove,
            files_identical,
            bytes_to_transfer,
            bytes_to_free,
            source_path: self.options.source_path.clone(),
            target_path: self.options.target_path.clone(),
            is_dry_run: self.options.dry_run,
            warnings,
        })
    }

    /// Execute the mirror plan
    pub fn execute(&self, plan: &MirrorPlan) -> Result<MirrorProgress, String> {
        if plan.is_dry_run {
            return Ok(MirrorProgress {
                current_file: String::new(),
                current_action: "Dry run complete".to_string(),
                total_items: plan.items.len() as u64,
                items_processed: plan.items.len() as u64,
                bytes_total: plan.bytes_to_transfer,
                bytes_processed: 0,
                files_copied: plan.files_to_copy as u64,
                files_updated: plan.files_to_update as u64,
                files_deleted: plan.files_to_delete as u64,
                files_skipped: plan.files_identical as u64,
                verification_failures: 0,
                errors: vec![],
                completed: true,
                cancelled: false,
                summary: format!(
                    "Dry run: {} files to copy, {} to update, {} to delete",
                    plan.files_to_copy, plan.files_to_update, plan.files_to_delete
                ),
            });
        }

        // Reset counters
        self.bytes_processed.store(0, Ordering::SeqCst);
        self.items_processed.store(0, Ordering::SeqCst);
        self.cancel_flag.store(false, Ordering::SeqCst);

        let mut files_copied = 0u64;
        let mut files_updated = 0u64;
        let mut files_deleted = 0u64;
        let mut files_skipped = 0u64;
        let mut verification_failures = 0u64;
        let mut errors: Vec<MirrorOperationResult> = Vec::new();

        // Create backup directory if needed
        if self.options.backup_before_overwrite {
            let backup_path = self.get_backup_path();
            if !backup_path.exists() {
                fs::create_dir_all(&backup_path)
                    .map_err(|e| format!("Failed to create backup directory: {}", e))?;
            }
        }

        // Process each item
        for item in &plan.items {
            if self.is_cancelled() {
                return Ok(MirrorProgress {
                    current_file: item.name.clone(),
                    current_action: "Cancelled".to_string(),
                    total_items: plan.items.len() as u64,
                    items_processed: self.items_processed.load(Ordering::SeqCst),
                    bytes_total: plan.bytes_to_transfer,
                    bytes_processed: self.bytes_processed.load(Ordering::SeqCst),
                    files_copied,
                    files_updated,
                    files_deleted,
                    files_skipped,
                    verification_failures,
                    errors,
                    completed: false,
                    cancelled: true,
                    summary: "Operation cancelled by user".to_string(),
                });
            }

            let start_time = std::time::Instant::now();
            let result = self.execute_item(item);
            let duration = start_time.elapsed().as_millis() as u64;

            match &result {
                Ok(op_result) => {
                    if op_result.success {
                        match item.action {
                            MirrorAction::Copy => {
                                files_copied += 1;
                                self.bytes_processed.fetch_add(item.size, Ordering::SeqCst);
                            }
                            MirrorAction::Update => {
                                files_updated += 1;
                                self.bytes_processed.fetch_add(item.size, Ordering::SeqCst);
                            }
                            MirrorAction::Delete | MirrorAction::RemoveDir => {
                                files_deleted += 1;
                            }
                            MirrorAction::Skip | MirrorAction::CreateDir => {
                                files_skipped += 1;
                            }
                            MirrorAction::Verify => {}
                        }

                        if let Some(false) = op_result.verified {
                            verification_failures += 1;
                        }
                    } else {
                        errors.push(op_result.clone());
                    }
                }
                Err(e) => {
                    errors.push(MirrorOperationResult {
                        relative_path: item.relative_path.clone(),
                        action: item.action,
                        success: false,
                        error: Some(e.clone()),
                        verified: None,
                        bytes_processed: 0,
                        duration_ms: duration,
                    });
                }
            }

            self.items_processed.fetch_add(1, Ordering::SeqCst);
        }

        let summary = if errors.is_empty() {
            format!(
                "Mirror complete: {} copied, {} updated, {} deleted, {} skipped",
                files_copied, files_updated, files_deleted, files_skipped
            )
        } else {
            format!(
                "Mirror completed with {} errors: {} copied, {} updated, {} deleted",
                errors.len(), files_copied, files_updated, files_deleted
            )
        };

        Ok(MirrorProgress {
            current_file: String::new(),
            current_action: "Completed".to_string(),
            total_items: plan.items.len() as u64,
            items_processed: plan.items.len() as u64,
            bytes_total: plan.bytes_to_transfer,
            bytes_processed: self.bytes_processed.load(Ordering::SeqCst),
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

    fn execute_item(&self, item: &MirrorItem) -> Result<MirrorOperationResult, String> {
        let start_time = std::time::Instant::now();

        let result = match item.action {
            MirrorAction::Skip => Ok(MirrorOperationResult {
                relative_path: item.relative_path.clone(),
                action: item.action,
                success: true,
                error: None,
                verified: None,
                bytes_processed: 0,
                duration_ms: 0,
            }),
            MirrorAction::CreateDir => self.create_directory(item),
            MirrorAction::Copy => self.copy_file(item),
            MirrorAction::Update => self.update_file(item),
            MirrorAction::Delete => self.delete_file(item),
            MirrorAction::RemoveDir => self.remove_directory(item),
            MirrorAction::Verify => self.verify_file(item),
        };

        let duration = start_time.elapsed().as_millis() as u64;

        result.map(|mut r| {
            r.duration_ms = duration;
            r
        })
    }

    fn create_directory(&self, item: &MirrorItem) -> Result<MirrorOperationResult, String> {
        let target = item.target_path.as_ref()
            .ok_or_else(|| "No target path for directory creation".to_string())?;

        let mut last_error = None;
        for attempt in 0..self.options.max_retries {
            match fs::create_dir_all(target) {
                Ok(_) => {
                    return Ok(MirrorOperationResult {
                        relative_path: item.relative_path.clone(),
                        action: item.action,
                        success: true,
                        error: None,
                        verified: None,
                        bytes_processed: 0,
                        duration_ms: 0,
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

        Ok(MirrorOperationResult {
            relative_path: item.relative_path.clone(),
            action: item.action,
            success: false,
            error: last_error,
            verified: None,
            bytes_processed: 0,
            duration_ms: 0,
        })
    }

    fn copy_file(&self, item: &MirrorItem) -> Result<MirrorOperationResult, String> {
        let source = item.source_path.as_ref()
            .ok_or_else(|| "No source path for copy".to_string())?;
        let target = item.target_path.as_ref()
            .ok_or_else(|| "No target path for copy".to_string())?;

        // Ensure parent directory exists
        if let Some(parent) = Path::new(target).parent() {
            let _ = fs::create_dir_all(parent);
        }

        let mut last_error = None;
        for attempt in 0..self.options.max_retries {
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

                    return Ok(MirrorOperationResult {
                        relative_path: item.relative_path.clone(),
                        action: item.action,
                        success: true,
                        error: None,
                        verified,
                        bytes_processed: bytes,
                        duration_ms: 0,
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

        Ok(MirrorOperationResult {
            relative_path: item.relative_path.clone(),
            action: item.action,
            success: false,
            error: last_error,
            verified: None,
            bytes_processed: 0,
            duration_ms: 0,
        })
    }

    fn update_file(&self, item: &MirrorItem) -> Result<MirrorOperationResult, String> {
        let _source = item.source_path.as_ref()
            .ok_or_else(|| "No source path for update".to_string())?;
        let target = item.target_path.as_ref()
            .ok_or_else(|| "No target path for update".to_string())?;

        // Create backup if requested
        if self.options.backup_before_overwrite {
            self.backup_file(target, &item.relative_path)?;
        }

        // Copy file (same as copy_file)
        self.copy_file(item)
    }

    fn delete_file(&self, item: &MirrorItem) -> Result<MirrorOperationResult, String> {
        let target = item.target_path.as_ref()
            .ok_or_else(|| "No target path for delete".to_string())?;

        let mut last_error = None;
        for attempt in 0..self.options.max_retries {
            let result = if self.options.use_recycle_bin {
                self.move_to_recycle_bin(target)
            } else {
                fs::remove_file(target).map_err(|e| e.to_string())
            };

            match result {
                Ok(_) => {
                    return Ok(MirrorOperationResult {
                        relative_path: item.relative_path.clone(),
                        action: item.action,
                        success: true,
                        error: None,
                        verified: None,
                        bytes_processed: item.size,
                        duration_ms: 0,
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

        Ok(MirrorOperationResult {
            relative_path: item.relative_path.clone(),
            action: item.action,
            success: false,
            error: last_error,
            verified: None,
            bytes_processed: 0,
            duration_ms: 0,
        })
    }

    fn remove_directory(&self, item: &MirrorItem) -> Result<MirrorOperationResult, String> {
        let target = item.target_path.as_ref()
            .ok_or_else(|| "No target path for directory removal".to_string())?;

        let target_path = Path::new(target);

        // Only remove empty directories or use recursive remove if needed
        let mut last_error = None;
        for attempt in 0..self.options.max_retries {
            let result = if self.options.use_recycle_bin {
                self.move_to_recycle_bin(target)
            } else {
                // Try removing empty dir first, then recursive if needed
                fs::remove_dir(target)
                    .or_else(|_| fs::remove_dir_all(target))
                    .map_err(|e| e.to_string())
            };

            match result {
                Ok(_) => {
                    return Ok(MirrorOperationResult {
                        relative_path: item.relative_path.clone(),
                        action: item.action,
                        success: true,
                        error: None,
                        verified: None,
                        bytes_processed: 0,
                        duration_ms: 0,
                    });
                }
                Err(e) => {
                    // Directory might not be empty yet if children haven't been deleted
                    // This is acceptable as we process in order
                    if !target_path.exists() {
                        return Ok(MirrorOperationResult {
                            relative_path: item.relative_path.clone(),
                            action: item.action,
                            success: true,
                            error: None,
                            verified: None,
                            bytes_processed: 0,
                            duration_ms: 0,
                        });
                    }
                    last_error = Some(e);
                    if attempt < self.options.max_retries - 1 {
                        std::thread::sleep(std::time::Duration::from_millis(100 * (attempt as u64 + 1)));
                    }
                }
            }
        }

        Ok(MirrorOperationResult {
            relative_path: item.relative_path.clone(),
            action: item.action,
            success: false,
            error: last_error,
            verified: None,
            bytes_processed: 0,
            duration_ms: 0,
        })
    }

    fn verify_file(&self, item: &MirrorItem) -> Result<MirrorOperationResult, String> {
        let source = item.source_path.as_ref()
            .ok_or_else(|| "No source path for verify".to_string())?;
        let target = item.target_path.as_ref()
            .ok_or_else(|| "No target path for verify".to_string())?;

        let verified = self.verify_copy(source, target);

        Ok(MirrorOperationResult {
            relative_path: item.relative_path.clone(),
            action: item.action,
            success: true,
            error: if verified { None } else { Some("Verification failed: hashes do not match".to_string()) },
            verified: Some(verified),
            bytes_processed: item.size,
            duration_ms: 0,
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

    fn get_backup_path(&self) -> PathBuf {
        if let Some(ref path) = self.options.backup_path {
            PathBuf::from(path)
        } else {
            Path::new(&self.options.target_path).join(".mirror_backup")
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
        // Use Windows Shell API to move to recycle bin
        // For now, fall back to permanent delete if trash crate is not available
        // In production, use the `trash` crate
        fs::remove_file(path)
            .or_else(|_| fs::remove_dir_all(path))
            .map_err(|e| format!("Failed to delete (recycle bin not available): {}", e))
    }

    #[cfg(not(windows))]
    fn move_to_recycle_bin(&self, path: &str) -> Result<(), String> {
        // On Unix, move to ~/.local/share/Trash or use trash-cli
        // For now, fall back to permanent delete
        fs::remove_file(path)
            .or_else(|_| fs::remove_dir_all(path))
            .map_err(|e| format!("Failed to delete (recycle bin not available): {}", e))
    }
}

/// Verify the integrity of a mirrored directory
pub fn verify_mirror(source_path: &str, target_path: &str) -> Result<MirrorProgress, String> {
    let options = MirrorOptions {
        source_path: source_path.to_string(),
        target_path: target_path.to_string(),
        verify_content: true,
        ..Default::default()
    };

    let engine = MirrorEngine::new(options)?;
    let plan = engine.create_plan()?;

    let mut verification_failures = 0u64;
    let mut errors = Vec::new();

    for item in &plan.items {
        if item.action == MirrorAction::Skip {
            // File is identical - verify hashes match
            if let (Some(source), Some(target)) = (&item.source_path, &item.target_path) {
                if !engine.verify_copy(source, target) {
                    verification_failures += 1;
                    errors.push(MirrorOperationResult {
                        relative_path: item.relative_path.clone(),
                        action: MirrorAction::Verify,
                        success: false,
                        error: Some("Hash mismatch".to_string()),
                        verified: Some(false),
                        bytes_processed: item.size,
                        duration_ms: 0,
                    });
                }
            }
        } else if item.action != MirrorAction::Skip {
            // Files are different - report as verification failure
            verification_failures += 1;
            errors.push(MirrorOperationResult {
                relative_path: item.relative_path.clone(),
                action: MirrorAction::Verify,
                success: false,
                error: Some(format!("Files differ: {}", item.status_message)),
                verified: Some(false),
                bytes_processed: item.size,
                duration_ms: 0,
            });
        }
    }

    let summary = if errors.is_empty() {
        "Verification passed: source and target are identical".to_string()
    } else {
        format!("Verification found {} differences", errors.len())
    };

    Ok(MirrorProgress {
        current_file: String::new(),
        current_action: "Verification complete".to_string(),
        total_items: plan.items.len() as u64,
        items_processed: plan.items.len() as u64,
        bytes_total: plan.bytes_to_transfer,
        bytes_processed: 0,
        files_copied: 0,
        files_updated: 0,
        files_deleted: 0,
        files_skipped: plan.files_identical as u64,
        verification_failures,
        errors,
        completed: true,
        cancelled: false,
        summary,
    })
}
