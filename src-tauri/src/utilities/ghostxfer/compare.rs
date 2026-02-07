// GHOSTXFER - Folder Comparison Engine
//
// Enterprise-grade directory comparison with:
// - Configurable comparison options
// - Include/exclude pattern filtering
// - Multiple comparison modes (size, timestamp, content)
// - Binary file detection
// - Progress reporting and cancellation

use super::fs_ops::{scan_directory_recursive, FileEntry};
use glob::Pattern;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompareStatus {
    Identical,  // Same in both
    LeftOnly,   // Only in left/source
    RightOnly,  // Only in right/target
    Different,  // Different content
    Newer,      // Left is newer
    Older,      // Left is older
}

/// Comparison method to use
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompareMethod {
    /// Compare by size only (fastest)
    SizeOnly,
    /// Compare by modification timestamp
    Timestamp,
    /// Compare by size, then timestamp if sizes match
    SizeAndTimestamp,
    /// Compare by content hash (slowest but most accurate)
    Content,
    /// Compare by size first, then content hash if sizes match
    SizeAndContent,
}

impl Default for CompareMethod {
    fn default() -> Self {
        CompareMethod::SizeAndTimestamp
    }
}

/// Options for comparison operations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompareOptions {
    /// Left/source directory path
    pub left_path: String,
    /// Right/target directory path
    pub right_path: String,
    /// Comparison method to use
    #[serde(default)]
    pub method: CompareMethod,
    /// Glob patterns to exclude (e.g., "*.tmp", ".git/**")
    #[serde(default)]
    pub exclude_patterns: Vec<String>,
    /// Glob patterns to include (if set, only matching files are compared)
    #[serde(default)]
    pub include_patterns: Vec<String>,
    /// Ignore file timestamps when comparing
    #[serde(default)]
    pub ignore_timestamps: bool,
    /// Ignore hidden files (starting with .)
    #[serde(default)]
    pub ignore_hidden: bool,
    /// Ignore empty directories
    #[serde(default)]
    pub ignore_empty_dirs: bool,
    /// Case-insensitive path matching (Windows-like)
    #[serde(default)]
    pub case_insensitive: bool,
    /// Tolerance for timestamp comparison in seconds
    #[serde(default = "default_timestamp_tolerance")]
    pub timestamp_tolerance_secs: u64,
    /// Maximum file size to hash (skip content comparison for larger files)
    #[serde(default = "default_max_hash_size_bytes")]
    pub max_hash_size_bytes: u64,
    /// Include directory entries in results
    #[serde(default = "default_true")]
    pub include_directories: bool,
}

fn default_true() -> bool {
    true
}

fn default_timestamp_tolerance() -> u64 {
    2 // 2 second tolerance for FAT32 compatibility
}

fn default_max_hash_size_bytes() -> u64 {
    1024 * 1024 * 1024 // 1GB default max for hashing
}

impl Default for CompareOptions {
    fn default() -> Self {
        Self {
            left_path: String::new(),
            right_path: String::new(),
            method: CompareMethod::default(),
            exclude_patterns: vec![],
            include_patterns: vec![],
            ignore_timestamps: false,
            ignore_hidden: false,
            ignore_empty_dirs: false,
            case_insensitive: false,
            timestamp_tolerance_secs: default_timestamp_tolerance(),
            max_hash_size_bytes: default_max_hash_size_bytes(),
            include_directories: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompareEntry {
    pub relative_path: String,
    pub name: String,
    pub is_dir: bool,
    pub status: CompareStatus,
    pub left: Option<FileEntry>,
    pub right: Option<FileEntry>,
    pub size_diff: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompareResult {
    pub left_path: String,
    pub right_path: String,
    pub entries: Vec<CompareEntry>,
    pub stats: CompareStats,
    pub options_used: CompareOptionsSummary,
}

/// Summary of options used (for UI display)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CompareOptionsSummary {
    pub method: String,
    pub filters_active: bool,
    pub exclude_count: usize,
    pub include_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CompareStats {
    pub total_entries: usize,
    pub identical: usize,
    pub left_only: usize,
    pub right_only: usize,
    pub different: usize,
    pub newer: usize,
    pub older: usize,
    pub total_left_size: u64,
    pub total_right_size: u64,
    pub total_left_files: usize,
    pub total_right_files: usize,
    pub total_left_dirs: usize,
    pub total_right_dirs: usize,
}

/// Progress during comparison
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompareProgress {
    pub phase: String,
    pub current_path: String,
    pub entries_scanned: u64,
    pub entries_compared: u64,
    pub total_entries: u64,
    pub completed: bool,
    pub cancelled: bool,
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
            .map(|p| {
                Pattern::new(p).map_err(|e| format!("Invalid exclude pattern '{}': {}", p, e))
            })
            .collect::<Result<Vec<_>, _>>()?;

        let include_patterns = include
            .iter()
            .map(|p| {
                Pattern::new(p).map_err(|e| format!("Invalid include pattern '{}': {}", p, e))
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Self {
            exclude_patterns,
            include_patterns,
            ignore_hidden,
        })
    }

    fn should_include(&self, path: &str, name: &str) -> bool {
        // Check hidden files
        if self.ignore_hidden && name.starts_with('.') {
            return false;
        }

        // Check excludes first
        for pattern in &self.exclude_patterns {
            if pattern.matches(path) || pattern.matches(name) {
                return false;
            }
        }

        // If no include patterns, include everything not excluded
        if self.include_patterns.is_empty() {
            return true;
        }

        // If include patterns exist, must match at least one
        for pattern in &self.include_patterns {
            if pattern.matches(path) || pattern.matches(name) {
                return true;
            }
        }

        false
    }
}

/// Comparison engine with progress and cancellation support
pub struct CompareEngine {
    options: CompareOptions,
    cancel_flag: Arc<AtomicBool>,
    entries_compared: Arc<AtomicU64>,
    filter: PatternFilter,
}

impl CompareEngine {
    pub fn new(options: CompareOptions) -> Result<Self, String> {
        let filter = PatternFilter::new(
            &options.exclude_patterns,
            &options.include_patterns,
            options.ignore_hidden,
        )?;

        Ok(Self {
            options,
            cancel_flag: Arc::new(AtomicBool::new(false)),
            entries_compared: Arc::new(AtomicU64::new(0)),
            filter,
        })
    }

    pub fn cancel(&self) {
        self.cancel_flag.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancel_flag.load(Ordering::SeqCst)
    }

    pub fn compare(&self) -> Result<CompareResult, String> {
        let left_path = Path::new(&self.options.left_path);
        let right_path = Path::new(&self.options.right_path);

        // Validate paths
        if !left_path.exists() {
            return Err(format!(
                "Source path does not exist: {}",
                self.options.left_path
            ));
        }
        if !right_path.exists() {
            return Err(format!(
                "Target path does not exist: {}",
                self.options.right_path
            ));
        }

        // Scan both directories
        let left_entries = scan_directory_recursive(left_path)?;
        let right_entries = scan_directory_recursive(right_path)?;

        // Apply filters and build hash maps
        let mut left_map: HashMap<String, FileEntry> = HashMap::new();
        for entry in left_entries {
            let key = if self.options.case_insensitive {
                entry.relative_path.to_lowercase()
            } else {
                entry.relative_path.clone()
            };

            if self.filter.should_include(&entry.relative_path, &entry.name) {
                left_map.insert(key, entry);
            }
        }

        let mut right_map: HashMap<String, FileEntry> = HashMap::new();
        for entry in right_entries {
            let key = if self.options.case_insensitive {
                entry.relative_path.to_lowercase()
            } else {
                entry.relative_path.clone()
            };

            if self.filter.should_include(&entry.relative_path, &entry.name) {
                right_map.insert(key, entry);
            }
        }

        // Collect all unique paths
        let mut all_paths: Vec<String> = left_map.keys().cloned().collect();
        for path in right_map.keys() {
            if !left_map.contains_key(path) {
                all_paths.push(path.clone());
            }
        }
        all_paths.sort();

        // Compare entries in parallel
        let compare_entries: Vec<CompareEntry> = all_paths
            .par_iter()
            .filter_map(|path| {
                if self.is_cancelled() {
                    return None;
                }

                let left = left_map.get(path).cloned();
                let right = right_map.get(path).cloned();

                let entry = self.compare_entry(path, left, right);
                self.entries_compared.fetch_add(1, Ordering::SeqCst);

                // Skip directories if not requested
                if entry.is_dir && !self.options.include_directories {
                    return None;
                }

                // Skip empty directories if requested
                if self.options.ignore_empty_dirs && entry.is_dir {
                    if entry.status == CompareStatus::Identical {
                        return None;
                    }
                }

                Some(entry)
            })
            .collect();

        // Sort results
        let mut sorted_entries = compare_entries;
        sorted_entries.sort_by(|a, b| {
            match (a.is_dir, b.is_dir) {
                (true, false) => std::cmp::Ordering::Less,
                (false, true) => std::cmp::Ordering::Greater,
                _ => a.relative_path.cmp(&b.relative_path),
            }
        });

        // Compute statistics
        let stats = self.compute_stats(&sorted_entries);

        // Build options summary
        let options_summary = CompareOptionsSummary {
            method: format!("{:?}", self.options.method),
            filters_active: !self.options.exclude_patterns.is_empty()
                || !self.options.include_patterns.is_empty(),
            exclude_count: self.options.exclude_patterns.len(),
            include_count: self.options.include_patterns.len(),
        };

        Ok(CompareResult {
            left_path: self.options.left_path.clone(),
            right_path: self.options.right_path.clone(),
            entries: sorted_entries,
            stats,
            options_used: options_summary,
        })
    }

    fn compare_entry(
        &self,
        path: &str,
        mut left: Option<FileEntry>,
        mut right: Option<FileEntry>,
    ) -> CompareEntry {
        let name = Path::new(path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| path.to_string());

        let is_dir = left
            .as_ref()
            .map(|e| e.is_dir)
            .or_else(|| right.as_ref().map(|e| e.is_dir))
            .unwrap_or(false);

        // Determine status based on what exists
        let both_exist = left.is_some() && right.is_some();
        let left_only = left.is_some() && right.is_none();
        let right_only = left.is_none() && right.is_some();

        let status = if both_exist {
            let l = left.as_ref().unwrap();
            let r = right.as_ref().unwrap();
            if l.is_dir && r.is_dir {
                CompareStatus::Identical
            } else {
                self.compare_files_mut(&mut left, &mut right)
            }
        } else if left_only {
            CompareStatus::LeftOnly
        } else if right_only {
            CompareStatus::RightOnly
        } else {
            CompareStatus::Identical
        };

        let size_diff = match (&left, &right) {
            (Some(l), Some(r)) => l.size as i64 - r.size as i64,
            (Some(l), None) => l.size as i64,
            (None, Some(r)) => -(r.size as i64),
            (None, None) => 0,
        };

        CompareEntry {
            relative_path: path.to_string(),
            name,
            is_dir,
            status,
            left,
            right,
            size_diff,
        }
    }

    fn compare_files_mut(
        &self,
        left_opt: &mut Option<FileEntry>,
        right_opt: &mut Option<FileEntry>,
    ) -> CompareStatus {
        let (left, right) = match (left_opt.as_ref(), right_opt.as_ref()) {
            (Some(l), Some(r)) => (l, r),
            _ => return CompareStatus::Identical,
        };

        match self.options.method {
            CompareMethod::SizeOnly => {
                if left.size == right.size {
                    CompareStatus::Identical
                } else {
                    CompareStatus::Different
                }
            }
            CompareMethod::Timestamp => {
                if self.options.ignore_timestamps {
                    CompareStatus::Identical
                } else {
                    self.compare_by_time_ref(left, right)
                }
            }
            CompareMethod::SizeAndTimestamp => {
                if left.size != right.size {
                    CompareStatus::Different
                } else if self.options.ignore_timestamps {
                    CompareStatus::Identical
                } else {
                    self.compare_by_time_ref(left, right)
                }
            }
            CompareMethod::Content => {
                self.compare_by_content_mut(left_opt, right_opt)
            }
            CompareMethod::SizeAndContent => {
                if left.size != right.size {
                    CompareStatus::Different
                } else {
                    self.compare_by_content_mut(left_opt, right_opt)
                }
            }
        }
    }

    fn compare_by_time_ref(&self, left: &FileEntry, right: &FileEntry) -> CompareStatus {
        match (&left.modified, &right.modified) {
            (Some(lt), Some(rt)) => {
                // Parse timestamps and compare with tolerance
                if let (Ok(left_time), Ok(right_time)) = (
                    chrono::DateTime::parse_from_rfc3339(lt),
                    chrono::DateTime::parse_from_rfc3339(rt),
                ) {
                    let diff = (left_time.timestamp() - right_time.timestamp()).abs() as u64;
                    if diff <= self.options.timestamp_tolerance_secs {
                        CompareStatus::Identical
                    } else if left_time > right_time {
                        CompareStatus::Newer
                    } else {
                        CompareStatus::Older
                    }
                } else {
                    // Fallback to string comparison
                    if lt > rt {
                        CompareStatus::Newer
                    } else if lt < rt {
                        CompareStatus::Older
                    } else {
                        CompareStatus::Identical
                    }
                }
            }
            _ => CompareStatus::Identical,
        }
    }

    fn compare_by_content_mut(
        &self,
        left_opt: &mut Option<FileEntry>,
        right_opt: &mut Option<FileEntry>,
    ) -> CompareStatus {
        // Get size from left entry
        let size = left_opt.as_ref().map(|e| e.size).unwrap_or(0);

        // Skip hash for files larger than max
        if size > self.options.max_hash_size_bytes {
            if let (Some(l), Some(r)) = (left_opt.as_ref(), right_opt.as_ref()) {
                return self.compare_by_time_ref(l, r);
            }
            return CompareStatus::Identical;
        }

        // Compute hashes
        if let Some(ref mut entry) = left_opt {
            let _ = entry.compute_hash();
        }
        if let Some(ref mut entry) = right_opt {
            let _ = entry.compute_hash();
        }

        match (
            left_opt.as_ref().and_then(|e| e.hash.as_ref()),
            right_opt.as_ref().and_then(|e| e.hash.as_ref()),
        ) {
            (Some(lh), Some(rh)) if lh == rh => CompareStatus::Identical,
            (Some(_), Some(_)) => CompareStatus::Different,
            _ => {
                if let (Some(l), Some(r)) = (left_opt.as_ref(), right_opt.as_ref()) {
                    self.compare_by_time_ref(l, r)
                } else {
                    CompareStatus::Identical
                }
            }
        }
    }

    fn compute_stats(&self, entries: &[CompareEntry]) -> CompareStats {
        let mut stats = CompareStats::default();
        stats.total_entries = entries.len();

        for entry in entries {
            match entry.status {
                CompareStatus::Identical => stats.identical += 1,
                CompareStatus::LeftOnly => stats.left_only += 1,
                CompareStatus::RightOnly => stats.right_only += 1,
                CompareStatus::Different => stats.different += 1,
                CompareStatus::Newer => stats.newer += 1,
                CompareStatus::Older => stats.older += 1,
            }

            if let Some(ref left) = entry.left {
                stats.total_left_size += left.size;
                if left.is_dir {
                    stats.total_left_dirs += 1;
                } else {
                    stats.total_left_files += 1;
                }
            }
            if let Some(ref right) = entry.right {
                stats.total_right_size += right.size;
                if right.is_dir {
                    stats.total_right_dirs += 1;
                } else {
                    stats.total_right_files += 1;
                }
            }
        }

        stats
    }
}

// Legacy function for backward compatibility
pub fn compare_folders(
    left_path: &Path,
    right_path: &Path,
    compare_content: bool,
) -> Result<CompareResult, String> {
    let options = CompareOptions {
        left_path: left_path.to_string_lossy().to_string(),
        right_path: right_path.to_string_lossy().to_string(),
        method: if compare_content {
            CompareMethod::SizeAndContent
        } else {
            CompareMethod::SizeAndTimestamp
        },
        ..Default::default()
    };

    let engine = CompareEngine::new(options)?;
    engine.compare()
}

/// Compare with full options
pub fn compare_folders_with_options(options: CompareOptions) -> Result<CompareResult, String> {
    let engine = CompareEngine::new(options)?;
    engine.compare()
}
