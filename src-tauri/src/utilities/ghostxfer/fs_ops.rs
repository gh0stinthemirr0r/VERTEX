// GHOSTXFER - File System Operations Module

use serde::{Deserialize, Serialize};
use sha2::{Sha256, Digest};
use std::fs;
use std::io::Read;
use std::path::Path;
use walkdir::WalkDir;
use chrono::{DateTime, Utc};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub relative_path: String,
    pub is_dir: bool,
    pub size: u64,
    pub modified: Option<String>,
    pub hash: Option<String>,
    pub permissions: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectoryListing {
    pub path: String,
    pub entries: Vec<FileEntry>,
    pub total_files: usize,
    pub total_dirs: usize,
    pub total_size: u64,
}

impl FileEntry {
    pub fn from_path(path: &Path, base_path: &Path) -> Option<Self> {
        let metadata = fs::metadata(path).ok()?;
        let name = path.file_name()?.to_string_lossy().to_string();
        let relative_path = path.strip_prefix(base_path)
            .ok()?
            .to_string_lossy()
            .to_string();

        let modified = metadata.modified().ok().map(|t| {
            let datetime: DateTime<Utc> = t.into();
            datetime.format("%Y-%m-%d %H:%M:%S").to_string()
        });

        Some(FileEntry {
            name,
            path: path.to_string_lossy().to_string(),
            relative_path,
            is_dir: metadata.is_dir(),
            size: if metadata.is_dir() { 0 } else { metadata.len() },
            modified,
            hash: None,
            permissions: None,
        })
    }

    pub fn compute_hash(&mut self) -> Result<(), std::io::Error> {
        if self.is_dir {
            return Ok(());
        }

        let mut file = fs::File::open(&self.path)?;
        let mut hasher = Sha256::new();
        let mut buffer = [0u8; 65536];

        loop {
            let bytes_read = file.read(&mut buffer)?;
            if bytes_read == 0 {
                break;
            }
            hasher.update(&buffer[..bytes_read]);
        }

        self.hash = Some(hex::encode(hasher.finalize()));
        Ok(())
    }
}

pub fn list_directory_contents(path: &Path) -> Result<DirectoryListing, String> {
    if !path.exists() {
        return Err(format!("Path does not exist: {}", path.display()));
    }

    if !path.is_dir() {
        return Err(format!("Path is not a directory: {}", path.display()));
    }

    let mut entries = Vec::new();
    let mut total_files = 0;
    let mut total_dirs = 0;
    let mut total_size = 0u64;

    // Read immediate children only
    let read_dir = fs::read_dir(path)
        .map_err(|e| format!("Failed to read directory: {}", e))?;

    for entry in read_dir.flatten() {
        if let Some(file_entry) = FileEntry::from_path(&entry.path(), path) {
            if file_entry.is_dir {
                total_dirs += 1;
            } else {
                total_files += 1;
                total_size += file_entry.size;
            }
            entries.push(file_entry);
        }
    }

    // Sort: directories first, then by name
    entries.sort_by(|a, b| {
        match (a.is_dir, b.is_dir) {
            (true, false) => std::cmp::Ordering::Less,
            (false, true) => std::cmp::Ordering::Greater,
            _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        }
    });

    Ok(DirectoryListing {
        path: path.to_string_lossy().to_string(),
        entries,
        total_files,
        total_dirs,
        total_size,
    })
}

pub fn scan_directory_recursive(path: &Path) -> Result<Vec<FileEntry>, String> {
    if !path.exists() {
        return Err(format!("Path does not exist: {}", path.display()));
    }

    let mut entries = Vec::new();

    for entry in WalkDir::new(path)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        // Skip the root directory itself
        if entry.path() == path {
            continue;
        }

        if let Some(file_entry) = FileEntry::from_path(entry.path(), path) {
            entries.push(file_entry);
        }
    }

    Ok(entries)
}

pub fn format_size(size: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;
    const TB: u64 = GB * 1024;

    if size >= TB {
        format!("{:.2} TB", size as f64 / TB as f64)
    } else if size >= GB {
        format!("{:.2} GB", size as f64 / GB as f64)
    } else if size >= MB {
        format!("{:.2} MB", size as f64 / MB as f64)
    } else if size >= KB {
        format!("{:.2} KB", size as f64 / KB as f64)
    } else {
        format!("{} B", size)
    }
}

#[cfg(windows)]
pub fn get_available_drives() -> Vec<String> {
    let mut drives = Vec::new();
    for letter in b'A'..=b'Z' {
        let drive = format!("{}:\\", letter as char);
        if Path::new(&drive).exists() {
            drives.push(drive);
        }
    }
    drives
}

#[cfg(not(windows))]
pub fn get_available_drives() -> Vec<String> {
    vec!["/".to_string()]
}
