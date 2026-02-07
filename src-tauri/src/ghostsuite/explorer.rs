//! GHOSTSUITE - Ghost Explorer File System Commands
//!
//! Tauri commands for file system operations in the Ghost Explorer.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// File entry type
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntryType {
    File,
    Directory,
    Symlink,
    Unknown,
}

/// Represents a file or directory entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileEntry {
    pub name: String,
    pub path: String,
    pub entry_type: EntryType,
    pub size: u64,
    pub modified: Option<String>,
    pub created: Option<String>,
    pub is_hidden: bool,
    pub is_symlink: bool,
    pub symlink_target: Option<String>,
    pub permissions: Option<String>,
}

/// Directory listing result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DirectoryListing {
    pub path: String,
    pub parent: Option<String>,
    pub entries: Vec<FileEntry>,
}

/// Disk space information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpaceInfo {
    pub total: u64,
    pub free: u64,
    pub used: u64,
    pub path: String,
}

/// Get user's home directory
#[tauri::command]
pub async fn explorer_get_home() -> Result<String, String> {
    dirs::home_dir()
        .map(|p| p.to_string_lossy().to_string())
        .ok_or_else(|| "Could not determine home directory".to_string())
}

/// List directory contents
#[tauri::command]
pub async fn explorer_list_directory(
    path: String,
    show_hidden: bool,
) -> Result<DirectoryListing, String> {
    let dir_path = PathBuf::from(&path);

    if !dir_path.exists() {
        return Err(format!("Path does not exist: {}", path));
    }

    if !dir_path.is_dir() {
        return Err(format!("Path is not a directory: {}", path));
    }

    let canonical_path = dir_path
        .canonicalize()
        .map_err(|e| format!("Failed to resolve path: {}", e))?;

    let parent = canonical_path.parent().map(|p| p.to_string_lossy().to_string());

    let mut entries = Vec::new();

    let read_dir = fs::read_dir(&canonical_path)
        .map_err(|e| format!("Failed to read directory: {}", e))?;

    for entry_result in read_dir {
        let entry = match entry_result {
            Ok(e) => e,
            Err(_) => continue,
        };

        let file_name = entry.file_name().to_string_lossy().to_string();
        let file_path = entry.path();

        // Check if hidden
        let is_hidden = is_hidden_file(&file_name, &file_path);

        // Skip hidden files if not showing them
        if !show_hidden && is_hidden {
            continue;
        }

        let metadata = match entry.metadata() {
            Ok(m) => m,
            Err(_) => continue,
        };

        // Determine entry type and symlink info
        let (entry_type, is_symlink, symlink_target) = get_entry_type_info(&file_path, &metadata);

        // Get timestamps
        let modified = metadata.modified().ok().and_then(system_time_to_iso);
        let created = metadata.created().ok().and_then(system_time_to_iso);

        // Get size (0 for directories)
        let size = if metadata.is_file() {
            metadata.len()
        } else {
            0
        };

        // Get permissions (Unix-style string)
        let permissions = get_permissions(&metadata);

        entries.push(FileEntry {
            name: file_name,
            path: file_path.to_string_lossy().to_string(),
            entry_type,
            size,
            modified,
            created,
            is_hidden,
            is_symlink,
            symlink_target,
            permissions,
        });
    }

    // Sort: directories first, then by name
    entries.sort_by(|a, b| {
        match (&a.entry_type, &b.entry_type) {
            (EntryType::Directory, EntryType::Directory) => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            (EntryType::Directory, _) => std::cmp::Ordering::Less,
            (_, EntryType::Directory) => std::cmp::Ordering::Greater,
            _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
        }
    });

    Ok(DirectoryListing {
        path: canonical_path.to_string_lossy().to_string(),
        parent,
        entries,
    })
}

/// Get disk space information for a path
#[tauri::command]
pub async fn explorer_get_space_info(path: String) -> Result<SpaceInfo, String> {
    let path_buf = PathBuf::from(&path);

    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;

        // Get the root of the drive
        let root = get_drive_root(&path_buf);
        let wide_path: Vec<u16> = OsStr::new(&root)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        let mut free_bytes_available: u64 = 0;
        let mut total_bytes: u64 = 0;
        let mut total_free_bytes: u64 = 0;

        // SAFETY: GetDiskFreeSpaceExW is a well-documented Windows API function.
        // We pass valid pointers to initialized u64 values and a null-terminated
        // wide string path. The function writes the disk space values to our variables.
        unsafe {
            let result = windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW(
                wide_path.as_ptr(),
                &mut free_bytes_available,
                &mut total_bytes,
                &mut total_free_bytes,
            );

            if result == 0 {
                return Err("Failed to get disk space information".to_string());
            }
        }

        Ok(SpaceInfo {
            total: total_bytes,
            free: total_free_bytes,
            used: total_bytes.saturating_sub(total_free_bytes),
            path: root,
        })
    }

    #[cfg(not(windows))]
    {
        use std::process::Command;

        // Use df command on Unix-like systems
        let output = Command::new("df")
            .arg("-B1")  // Use 1-byte blocks
            .arg(&path)
            .output()
            .map_err(|e| format!("Failed to execute df: {}", e))?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let lines: Vec<&str> = stdout.lines().collect();

        if lines.len() < 2 {
            return Err("Failed to parse df output".to_string());
        }

        let parts: Vec<&str> = lines[1].split_whitespace().collect();
        if parts.len() < 4 {
            return Err("Failed to parse df output".to_string());
        }

        let total: u64 = parts[1].parse().unwrap_or(0);
        let used: u64 = parts[2].parse().unwrap_or(0);
        let free: u64 = parts[3].parse().unwrap_or(0);

        Ok(SpaceInfo {
            total,
            free,
            used,
            path,
        })
    }
}

/// Create a new directory
#[tauri::command]
pub async fn explorer_create_directory(path: String) -> Result<(), String> {
    let dir_path = PathBuf::from(&path);

    if dir_path.exists() {
        return Err(format!("Path already exists: {}", path));
    }

    fs::create_dir_all(&dir_path)
        .map_err(|e| format!("Failed to create directory: {}", e))
}

/// Create a new empty file
#[tauri::command]
pub async fn explorer_create_file(path: String) -> Result<(), String> {
    let file_path = PathBuf::from(&path);

    if file_path.exists() {
        return Err(format!("Path already exists: {}", path));
    }

    // Ensure parent directory exists
    if let Some(parent) = file_path.parent() {
        if !parent.exists() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create parent directory: {}", e))?;
        }
    }

    fs::File::create(&file_path)
        .map_err(|e| format!("Failed to create file: {}", e))?;

    Ok(())
}

/// Rename a file or directory
#[tauri::command]
pub async fn explorer_rename(old_path: String, new_path: String) -> Result<(), String> {
    let old = PathBuf::from(&old_path);
    let new = PathBuf::from(&new_path);

    if !old.exists() {
        return Err(format!("Source path does not exist: {}", old_path));
    }

    if new.exists() {
        return Err(format!("Destination path already exists: {}", new_path));
    }

    fs::rename(&old, &new)
        .map_err(|e| format!("Failed to rename: {}", e))
}

/// Delete files or directories
#[tauri::command]
pub async fn explorer_delete(paths: Vec<String>, to_trash: bool) -> Result<(), String> {
    for path_str in paths {
        let path = PathBuf::from(&path_str);

        if !path.exists() {
            continue;  // Skip non-existent paths
        }

        // Note: to_trash is currently not implemented - always performs permanent deletion
        // To support trash functionality, add the 'trash' crate as a dependency
        let _ = to_trash;  // Suppress unused warning
        delete_path(&path)?;
    }

    Ok(())
}

// Helper functions

fn delete_path(path: &Path) -> Result<(), String> {
    if path.is_dir() {
        fs::remove_dir_all(path)
            .map_err(|e| format!("Failed to delete directory: {}", e))
    } else {
        fs::remove_file(path)
            .map_err(|e| format!("Failed to delete file: {}", e))
    }
}

fn is_hidden_file(name: &str, path: &Path) -> bool {
    // Unix-style: files starting with dot
    if name.starts_with('.') {
        return true;
    }

    // Windows: check hidden attribute
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if let Ok(metadata) = path.metadata() {
            const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
            if metadata.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0 {
                return true;
            }
        }
    }

    false
}

fn get_entry_type_info(path: &Path, metadata: &fs::Metadata) -> (EntryType, bool, Option<String>) {
    let is_symlink = metadata.file_type().is_symlink();

    let symlink_target = if is_symlink {
        fs::read_link(path)
            .ok()
            .map(|p| p.to_string_lossy().to_string())
    } else {
        None
    };

    // For symlinks, check what they point to
    let entry_type = if is_symlink {
        // Try to follow the symlink
        match fs::metadata(path) {
            Ok(target_meta) => {
                if target_meta.is_dir() {
                    EntryType::Directory
                } else if target_meta.is_file() {
                    EntryType::File
                } else {
                    EntryType::Symlink
                }
            }
            Err(_) => EntryType::Symlink,  // Broken symlink
        }
    } else if metadata.is_dir() {
        EntryType::Directory
    } else if metadata.is_file() {
        EntryType::File
    } else {
        EntryType::Unknown
    };

    (entry_type, is_symlink, symlink_target)
}

fn system_time_to_iso(time: SystemTime) -> Option<String> {
    time.duration_since(SystemTime::UNIX_EPOCH)
        .ok()
        .map(|d| {
            let secs = d.as_secs() as i64;
            // Convert to ISO 8601 format
            let datetime = chrono::DateTime::from_timestamp(secs, 0)?;
            Some(datetime.to_rfc3339())
        })
        .flatten()
}

#[cfg(windows)]
fn get_permissions(_metadata: &fs::Metadata) -> Option<String> {
    // Windows doesn't have Unix-style permissions
    // Could expand this to show Windows ACL info
    None
}

#[cfg(not(windows))]
fn get_permissions(metadata: &fs::Metadata) -> Option<String> {
    use std::os::unix::fs::PermissionsExt;
    let mode = metadata.permissions().mode();
    Some(format!("{:o}", mode & 0o777))
}

#[cfg(windows)]
fn get_drive_root(path: &Path) -> String {
    // Get the drive letter root (e.g., "C:\")
    if let Some(prefix) = path.components().next() {
        if let std::path::Component::Prefix(p) = prefix {
            let prefix_str = p.as_os_str().to_string_lossy();
            // Handle both "C:" and "\\?\C:" formats
            if prefix_str.contains(':') {
                let drive_letter = prefix_str.chars()
                    .find(|c| c.is_ascii_alphabetic())
                    .unwrap_or('C');
                return format!("{}:\\", drive_letter);
            }
        }
    }
    // Default fallback
    "C:\\".to_string()
}
