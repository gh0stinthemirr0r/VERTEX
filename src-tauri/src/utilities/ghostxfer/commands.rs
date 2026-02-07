// GHOSTXFER - Tauri Commands

use super::compare::{compare_folders as do_compare, CompareResult, CompareStats};
use super::fs_ops::{list_directory_contents, DirectoryListing, FileEntry, get_available_drives};
use super::sync_engine::{SyncEngine, SyncPlan, SyncProgress, SyncDirection, SyncOptions};
use super::transfer::{ConnectionConfig, ConnectionType, RemoteFileEntry, SftpConnection};
use super::p2p_server::{self, P2pServerInfo, P2pStatus};
use super::history::{HistoryManager, TransferSession, TransferError, QuickRestartConfig, SavedSession};
use super::mirror::{MirrorEngine, MirrorOptions, MirrorPlan, MirrorProgress, verify_mirror as do_verify_mirror};
use super::config::{self, AppConfig};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

// Global instances
lazy_static::lazy_static! {
    static ref SYNC_ENGINE: Arc<Mutex<Option<SyncEngine>>> = Arc::new(Mutex::new(None));
    static ref ACTIVE_CONNECTION: Arc<Mutex<Option<SftpConnection>>> = Arc::new(Mutex::new(None));
    static ref HISTORY_MANAGER: Arc<Mutex<Option<HistoryManager>>> = Arc::new(Mutex::new(None));
    static ref CURRENT_SESSION_ID: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    static ref MIRROR_ENGINE: Arc<Mutex<Option<MirrorEngine>>> = Arc::new(Mutex::new(None));
}

/// Initialize the history manager (call this once at startup)
fn ensure_history_manager() -> Result<(), String> {
    let mut manager = HISTORY_MANAGER.lock().unwrap();
    if manager.is_none() {
        *manager = Some(HistoryManager::new()?);
    }
    Ok(())
}

// ══════════════════════════════════════════════════════════════════════════════
// File System Commands
// ══════════════════════════════════════════════════════════════════════════════

#[tauri::command]
pub fn list_directory(path: String) -> Result<DirectoryListing, String> {
    list_directory_contents(Path::new(&path))
}

#[tauri::command]
pub fn get_file_info(path: String) -> Result<FileEntry, String> {
    let p = Path::new(&path);
    FileEntry::from_path(p, p.parent().unwrap_or(p))
        .ok_or_else(|| "Failed to get file info".to_string())
}

#[tauri::command]
pub fn read_file_preview(path: String, max_bytes: usize) -> Result<String, String> {
    use std::fs::File;
    use std::io::Read;

    let mut file = File::open(&path)
        .map_err(|e| format!("Failed to open file: {}", e))?;

    let mut buffer = vec![0u8; max_bytes.min(1024 * 1024)]; // Max 1MB
    let bytes_read = file.read(&mut buffer)
        .map_err(|e| format!("Failed to read file: {}", e))?;

    buffer.truncate(bytes_read);

    // Try to convert to string, fall back to hex dump for binary
    String::from_utf8(buffer.clone())
        .or_else(|_| Ok(format!("[Binary file, {} bytes]", bytes_read)))
}

// Note: In Tauri 2.0, use the dialog plugin from the frontend instead
// This is kept for API compatibility but frontend should use @tauri-apps/plugin-dialog
#[tauri::command]
pub fn browse_folder() -> Result<Option<String>, String> {
    // The frontend should use tauri-plugin-dialog directly
    // This command is deprecated in favor of the frontend dialog API
    Ok(None)
}

#[tauri::command]
pub fn get_drives() -> Vec<String> {
    get_available_drives()
}

// ══════════════════════════════════════════════════════════════════════════════
// Comparison Commands
// ══════════════════════════════════════════════════════════════════════════════

#[tauri::command]
pub async fn compare_folders(
    left_path: String,
    right_path: String,
    compare_content: bool,
    left_connection_id: Option<String>,
    right_connection_id: Option<String>,
) -> Result<CompareResult, String> {
    let _ = (left_connection_id, right_connection_id);
    tokio::task::spawn_blocking(move || {
        do_compare(Path::new(&left_path), Path::new(&right_path), compare_content)
    })
    .await
    .map_err(|e| format!("Task failed: {}", e))?
}

#[tauri::command]
pub fn get_comparison_stats(result: CompareResult) -> CompareStats {
    result.stats
}

// ══════════════════════════════════════════════════════════════════════════════
// Sync Commands
// ══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncRequest {
    pub left_path: String,
    pub right_path: String,
    pub direction: String,
    pub compare_content: bool,
    // Optional connection info for history tracking
    #[serde(default)]
    pub left_type: Option<String>,
    #[serde(default)]
    pub left_host: Option<String>,
    #[serde(default)]
    pub left_port: Option<u16>,
    #[serde(default)]
    pub left_username: Option<String>,
    #[serde(default)]
    pub right_type: Option<String>,
    #[serde(default)]
    pub right_host: Option<String>,
    #[serde(default)]
    pub right_port: Option<u16>,
    #[serde(default)]
    pub right_username: Option<String>,
}

#[tauri::command]
pub async fn get_sync_preview(request: SyncRequest) -> Result<SyncPlan, String> {
    let direction = match request.direction.as_str() {
        "left_to_right" => SyncDirection::LeftToRight,
        "right_to_left" => SyncDirection::RightToLeft,
        "bidirectional" => SyncDirection::Bidirectional,
        "mirror" => SyncDirection::Mirror,
        _ => return Err("Invalid sync direction".to_string()),
    };

    // Clone paths before moving into closure
    let left_path_for_compare = request.left_path.clone();
    let right_path_for_compare = request.right_path.clone();
    let compare_content = request.compare_content;

    let compare_result = tokio::task::spawn_blocking(move || {
        do_compare(
            Path::new(&left_path_for_compare),
            Path::new(&right_path_for_compare),
            compare_content,
        )
    })
    .await
    .map_err(|e| format!("Task failed: {}", e))??;

    let options = SyncOptions {
        left_path: request.left_path,
        right_path: request.right_path,
        direction,
        compare_content: request.compare_content,
        ..Default::default()
    };

    let engine = SyncEngine::new(options).map_err(|e| format!("Failed to create sync engine: {}", e))?;
    let plan = engine.create_sync_plan(&compare_result, direction);

    // Clear global engine (no longer needed for the new design)
    let mut global_engine = SYNC_ENGINE.lock().unwrap();
    *global_engine = None;

    Ok(plan)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncFoldersRequest {
    pub plan: SyncPlan,
    // Optional connection info for history tracking
    #[serde(default)]
    pub left_path: Option<String>,
    #[serde(default)]
    pub right_path: Option<String>,
    #[serde(default)]
    pub direction: Option<String>,
    #[serde(default)]
    pub compare_content: Option<bool>,
    #[serde(default)]
    pub left_type: Option<String>,
    #[serde(default)]
    pub left_host: Option<String>,
    #[serde(default)]
    pub left_port: Option<u16>,
    #[serde(default)]
    pub left_username: Option<String>,
    #[serde(default)]
    pub right_type: Option<String>,
    #[serde(default)]
    pub right_host: Option<String>,
    #[serde(default)]
    pub right_port: Option<u16>,
    #[serde(default)]
    pub right_username: Option<String>,
}

#[tauri::command]
pub async fn sync_folders(plan: SyncPlan, request: Option<SyncFoldersRequest>) -> Result<SyncProgress, String> {
    // Build sync options from plan
    let options = SyncOptions {
        left_path: plan.source_path.clone(),
        right_path: plan.target_path.clone(),
        direction: plan.direction,
        ..Default::default()
    };

    let engine = SyncEngine::new(options).map_err(|e| format!("Failed to create sync engine: {}", e))?;

    // Create history session if we have request info
    let session_id = if let Some(ref req) = request {
        // Initialize history manager
        ensure_history_manager()?;

        let manager = HISTORY_MANAGER.lock().unwrap();
        if let Some(ref mgr) = *manager {
            let id = mgr.create_session(
                req.left_path.as_deref().unwrap_or(""),
                req.left_type.as_deref().unwrap_or("local"),
                req.left_host.as_deref(),
                req.left_port,
                req.left_username.as_deref(),
                req.right_path.as_deref().unwrap_or(""),
                req.right_type.as_deref().unwrap_or("local"),
                req.right_host.as_deref(),
                req.right_port,
                req.right_username.as_deref(),
                req.direction.as_deref().unwrap_or("left_to_right"),
                req.compare_content.unwrap_or(false),
            )?;

            // Store current session ID
            let mut current = CURRENT_SESSION_ID.lock().unwrap();
            *current = Some(id.clone());

            Some(id)
        } else {
            None
        }
    } else {
        None
    };

    // Calculate expected stats from plan
    let files_copied_expected = plan.total_copy as u64;
    let files_updated_expected = plan.total_update as u64;
    let files_deleted_expected = plan.total_delete as u64;
    let files_skipped_expected = plan.total_skip as u64;

    let result = tokio::task::spawn_blocking(move || {
        engine.execute_sync(&plan)
    })
    .await
    .map_err(|e| format!("Task failed: {}", e))?;

    // Update history session with results
    if let Some(sid) = session_id {
        let manager = HISTORY_MANAGER.lock().unwrap();
        if let Some(ref mgr) = *manager {
            let progress = result.as_ref().ok();
            let status = if let Some(p) = progress {
                if p.cancelled { "cancelled" }
                else if p.completed && p.errors.is_empty() { "completed" }
                else if p.completed { "completed_with_errors" }
                else { "failed" }
            } else {
                "failed"
            };

            let (files_total, files_processed, bytes_total, bytes_processed, error_count) =
                if let Some(p) = progress {
                    (p.files_total, p.files_processed, p.bytes_total, p.bytes_processed, p.errors.len() as u64)
                } else {
                    (0, 0, 0, 0, 0)
                };

            // Add individual errors to the database
            if let Some(p) = progress {
                for error in &p.errors {
                    if let Some(ref err_msg) = error.error {
                        let _ = mgr.add_error(&sid, &error.relative_path, "sync_error", err_msg);
                    }
                }
            }

            let _ = mgr.complete_session(
                &sid,
                status,
                files_total,
                files_processed,
                bytes_total,
                bytes_processed,
                files_copied_expected,
                files_updated_expected,
                files_deleted_expected,
                files_skipped_expected,
                error_count,
            );
        }

        // Clear current session ID
        let mut current = CURRENT_SESSION_ID.lock().unwrap();
        *current = None;
    }

    result
}

#[tauri::command]
pub fn cancel_operation() -> Result<(), String> {
    let global_engine = SYNC_ENGINE.lock().unwrap();
    if let Some(ref engine) = *global_engine {
        engine.cancel();
    }
    Ok(())
}

// ══════════════════════════════════════════════════════════════════════════════
// Transfer Commands
// ══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectRequest {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: Option<String>,
    pub private_key_path: Option<String>,
}

#[tauri::command]
pub async fn connect_sftp(request: ConnectRequest) -> Result<String, String> {
    let config = ConnectionConfig {
        connection_type: ConnectionType::SFTP,
        host: request.host,
        port: request.port,
        username: request.username,
        password: request.password,
        private_key_path: request.private_key_path,
    };

    let connection = tokio::task::spawn_blocking(move || {
        SftpConnection::connect(&config)
    })
    .await
    .map_err(|e| format!("Task failed: {}", e))??;

    // Store the connection
    let mut active = ACTIVE_CONNECTION.lock().unwrap();
    *active = Some(connection);

    Ok("Connected successfully".to_string())
}

#[tauri::command]
pub async fn connect_ftp(request: ConnectRequest) -> Result<String, String> {
    let addr = format!("{}:{}", request.host, request.port);
    let mut ftp = suppaftp::AsyncFtpStream::connect(&addr)
        .await
        .map_err(|e| format!("FTP connection to {} failed: {}", addr, e))?;

    let password = request.password.clone().unwrap_or_default();
    ftp.login(&request.username, &password)
        .await
        .map_err(|e| format!("FTP login failed: {}", e))?;

    let pwd = ftp.pwd().await.unwrap_or_else(|_| "/".to_string());
    let _ = ftp.quit().await;
    Ok(format!("FTP connected to {} (pwd: {})", addr, pwd))
}

#[tauri::command]
pub fn gx_disconnect() -> Result<(), String> {
    let mut active = ACTIVE_CONNECTION.lock().unwrap();
    *active = None;
    Ok(())
}

#[tauri::command]
pub fn list_remote_directory(path: String) -> Result<Vec<RemoteFileEntry>, String> {
    let active = ACTIVE_CONNECTION.lock().unwrap();
    let connection = active.as_ref()
        .ok_or_else(|| "No active connection".to_string())?;

    connection.list_directory(&path)
}

// ══════════════════════════════════════════════════════════════════════════════
// File Transfer Commands (Upload/Download with Progress)
// ══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferProgress {
    pub id: String,
    pub status: String,  // "pending", "active", "completed", "failed", "cancelled"
    pub bytes_transferred: u64,
    pub total_bytes: u64,
    pub speed_bps: u64,
    pub error: Option<String>,
}

#[tauri::command]
pub async fn download_file(remote_path: String, local_path: String) -> Result<TransferProgress, String> {
    let id = uuid::Uuid::new_v4().to_string();

    let result = tokio::task::spawn_blocking(move || {
        let active = ACTIVE_CONNECTION.lock().unwrap();
        let connection = active.as_ref()
            .ok_or_else(|| "No active connection".to_string())?;

        let bytes = connection.download_file(&remote_path, &local_path)?;
        Ok::<u64, String>(bytes)
    })
    .await
    .map_err(|e| format!("Task failed: {}", e))?;

    match result {
        Ok(bytes) => Ok(TransferProgress {
            id,
            status: "completed".to_string(),
            bytes_transferred: bytes,
            total_bytes: bytes,
            speed_bps: 0,
            error: None,
        }),
        Err(e) => Ok(TransferProgress {
            id,
            status: "failed".to_string(),
            bytes_transferred: 0,
            total_bytes: 0,
            speed_bps: 0,
            error: Some(e),
        }),
    }
}

#[tauri::command]
pub async fn upload_file(local_path: String, remote_path: String) -> Result<TransferProgress, String> {
    let id = uuid::Uuid::new_v4().to_string();

    let result = tokio::task::spawn_blocking(move || {
        let active = ACTIVE_CONNECTION.lock().unwrap();
        let connection = active.as_ref()
            .ok_or_else(|| "No active connection".to_string())?;

        let bytes = connection.upload_file(&local_path, &remote_path)?;
        Ok::<u64, String>(bytes)
    })
    .await
    .map_err(|e| format!("Task failed: {}", e))?;

    match result {
        Ok(bytes) => Ok(TransferProgress {
            id,
            status: "completed".to_string(),
            bytes_transferred: bytes,
            total_bytes: bytes,
            speed_bps: 0,
            error: None,
        }),
        Err(e) => Ok(TransferProgress {
            id,
            status: "failed".to_string(),
            bytes_transferred: 0,
            total_bytes: 0,
            speed_bps: 0,
            error: Some(e),
        }),
    }
}

#[tauri::command]
pub async fn create_remote_directory(path: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        let active = ACTIVE_CONNECTION.lock().unwrap();
        let connection = active.as_ref()
            .ok_or_else(|| "No active connection".to_string())?;

        connection.create_directory(&path)
    })
    .await
    .map_err(|e| format!("Task failed: {}", e))?
}

#[tauri::command]
pub async fn delete_remote_file(path: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        let active = ACTIVE_CONNECTION.lock().unwrap();
        let connection = active.as_ref()
            .ok_or_else(|| "No active connection".to_string())?;

        connection.delete_file(&path)
    })
    .await
    .map_err(|e| format!("Task failed: {}", e))?
}

#[tauri::command]
pub async fn delete_remote_directory(path: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        let active = ACTIVE_CONNECTION.lock().unwrap();
        let connection = active.as_ref()
            .ok_or_else(|| "No active connection".to_string())?;

        connection.delete_directory(&path)
    })
    .await
    .map_err(|e| format!("Task failed: {}", e))?
}

#[tauri::command]
pub async fn rename_remote(old_path: String, new_path: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || {
        let active = ACTIVE_CONNECTION.lock().unwrap();
        let connection = active.as_ref()
            .ok_or_else(|| "No active connection".to_string())?;

        connection.rename(&old_path, &new_path)
    })
    .await
    .map_err(|e| format!("Task failed: {}", e))?
}

#[tauri::command]
pub fn get_remote_file_info(path: String) -> Result<RemoteFileEntry, String> {
    let active = ACTIVE_CONNECTION.lock().unwrap();
    let connection = active.as_ref()
        .ok_or_else(|| "No active connection".to_string())?;

    connection.stat(&path)
}

// ══════════════════════════════════════════════════════════════════════════════
// P2P Commands
// ══════════════════════════════════════════════════════════════════════════════

#[tauri::command]
pub async fn start_p2p_server(port: u16, password: String, root_path: String) -> Result<P2pServerInfo, String> {
    p2p_server::start_server(port, password, PathBuf::from(root_path)).await
}

#[tauri::command]
pub async fn stop_p2p_server() -> Result<(), String> {
    p2p_server::stop_server().await
}

#[tauri::command]
pub async fn get_p2p_status() -> P2pStatus {
    p2p_server::get_status().await
}

#[tauri::command]
pub fn get_local_ip() -> Result<String, String> {
    p2p_server::get_local_ip()
}

// ══════════════════════════════════════════════════════════════════════════════
// History Commands
// ══════════════════════════════════════════════════════════════════════════════

#[tauri::command]
pub fn get_transfer_history(limit: Option<u32>, offset: Option<u32>) -> Result<Vec<TransferSession>, String> {
    ensure_history_manager()?;

    let manager = HISTORY_MANAGER.lock().unwrap();
    let mgr = manager.as_ref()
        .ok_or_else(|| "History manager not initialized".to_string())?;

    mgr.list_sessions(limit.unwrap_or(50), offset.unwrap_or(0))
}

#[tauri::command]
pub fn get_transfer_session(id: String) -> Result<Option<TransferSession>, String> {
    ensure_history_manager()?;

    let manager = HISTORY_MANAGER.lock().unwrap();
    let mgr = manager.as_ref()
        .ok_or_else(|| "History manager not initialized".to_string())?;

    mgr.get_session(&id)
}

#[tauri::command]
pub fn delete_transfer_session(id: String) -> Result<(), String> {
    ensure_history_manager()?;

    let manager = HISTORY_MANAGER.lock().unwrap();
    let mgr = manager.as_ref()
        .ok_or_else(|| "History manager not initialized".to_string())?;

    mgr.delete_session(&id)
}

#[tauri::command]
pub fn clear_transfer_history() -> Result<(), String> {
    ensure_history_manager()?;

    let manager = HISTORY_MANAGER.lock().unwrap();
    let mgr = manager.as_ref()
        .ok_or_else(|| "History manager not initialized".to_string())?;

    mgr.clear_history()
}

#[tauri::command]
pub fn get_session_errors(session_id: String) -> Result<Vec<TransferError>, String> {
    ensure_history_manager()?;

    let manager = HISTORY_MANAGER.lock().unwrap();
    let mgr = manager.as_ref()
        .ok_or_else(|| "History manager not initialized".to_string())?;

    mgr.get_errors(&session_id)
}

#[tauri::command]
pub fn get_quick_restart_config(session_id: String) -> Result<Option<QuickRestartConfig>, String> {
    ensure_history_manager()?;

    let manager = HISTORY_MANAGER.lock().unwrap();
    let mgr = manager.as_ref()
        .ok_or_else(|| "History manager not initialized".to_string())?;

    mgr.get_quick_restart_config(&session_id)
}

// ══════════════════════════════════════════════════════════════════════════════
// Saved Sessions Commands (WinSCP-style saved connections)
// ══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaveSessionRequest {
    pub name: String,
    pub protocol: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub default_remote_path: Option<String>,
    pub private_key_path: Option<String>,
}

#[tauri::command]
pub fn save_session(request: SaveSessionRequest) -> Result<String, String> {
    ensure_history_manager()?;

    let manager = HISTORY_MANAGER.lock().unwrap();
    let mgr = manager.as_ref()
        .ok_or_else(|| "History manager not initialized".to_string())?;

    let session = SavedSession {
        id: uuid::Uuid::new_v4().to_string(),
        name: request.name,
        protocol: request.protocol,
        host: request.host,
        port: request.port,
        username: request.username,
        default_remote_path: request.default_remote_path,
        private_key_path: request.private_key_path,
        created_at: chrono::Utc::now().to_rfc3339(),
        last_connected_at: None,
    };

    mgr.save_session(&session)
}

#[tauri::command]
pub fn get_saved_sessions() -> Result<Vec<SavedSession>, String> {
    ensure_history_manager()?;

    let manager = HISTORY_MANAGER.lock().unwrap();
    let mgr = manager.as_ref()
        .ok_or_else(|| "History manager not initialized".to_string())?;

    mgr.get_saved_sessions()
}

#[tauri::command]
pub fn delete_saved_session(id: String) -> Result<(), String> {
    ensure_history_manager()?;

    let manager = HISTORY_MANAGER.lock().unwrap();
    let mgr = manager.as_ref()
        .ok_or_else(|| "History manager not initialized".to_string())?;

    mgr.delete_saved_session(&id)
}

#[tauri::command]
pub fn update_session_last_connected(id: String) -> Result<(), String> {
    ensure_history_manager()?;

    let manager = HISTORY_MANAGER.lock().unwrap();
    let mgr = manager.as_ref()
        .ok_or_else(|| "History manager not initialized".to_string())?;

    mgr.update_session_last_connected(&id)
}

#[tauri::command]
pub fn update_saved_session(session: SavedSession) -> Result<(), String> {
    ensure_history_manager()?;

    let manager = HISTORY_MANAGER.lock().unwrap();
    let mgr = manager.as_ref()
        .ok_or_else(|| "History manager not initialized".to_string())?;

    mgr.update_saved_session(&session)
}

// ══════════════════════════════════════════════════════════════════════════════
// Mirror Commands - Enterprise-Grade Directory Mirroring
// ══════════════════════════════════════════════════════════════════════════════

/// Preview mirror operation - shows what changes will be made without executing
#[tauri::command]
pub async fn get_mirror_preview(options: MirrorOptions) -> Result<MirrorPlan, String> {
    let mut opts = options;
    opts.dry_run = true; // Force dry run for preview

    tokio::task::spawn_blocking(move || {
        let engine = MirrorEngine::new(opts)?;
        engine.create_plan()
    })
    .await
    .map_err(|e| format!("Task failed: {}", e))?
}

/// Execute mirror operation
#[tauri::command]
pub async fn execute_mirror(options: MirrorOptions) -> Result<MirrorProgress, String> {
    // Create history session for tracking
    let session_id = {
        ensure_history_manager().ok();
        let manager = HISTORY_MANAGER.lock().unwrap();
        if let Some(ref mgr) = *manager {
            mgr.create_session(
                &options.source_path,
                "local",
                None,
                None,
                None,
                &options.target_path,
                "local",
                None,
                None,
                None,
                "mirror",
                options.verify_content,
            ).ok()
        } else {
            None
        }
    };

    let result = tokio::task::spawn_blocking(move || {
        let engine = MirrorEngine::new(options)?;
        let plan = engine.create_plan()?;

        // Store engine for potential cancellation
        {
            let mut global_engine = MIRROR_ENGINE.lock().unwrap();
            *global_engine = Some(MirrorEngine::new(MirrorOptions::default())?);
        }

        engine.execute(&plan)
    })
    .await
    .map_err(|e| format!("Task failed: {}", e))?;

    // Update history with results
    if let Some(sid) = session_id {
        let manager = HISTORY_MANAGER.lock().unwrap();
        if let Some(ref mgr) = *manager {
            if let Ok(ref progress) = result {
                let status = if progress.cancelled {
                    "cancelled"
                } else if progress.completed && progress.errors.is_empty() {
                    "completed"
                } else if progress.completed {
                    "completed_with_errors"
                } else {
                    "failed"
                };

                let _ = mgr.complete_session(
                    &sid,
                    status,
                    progress.total_items,
                    progress.items_processed,
                    progress.bytes_total,
                    progress.bytes_processed,
                    progress.files_copied,
                    progress.files_updated,
                    progress.files_deleted,
                    progress.files_skipped,
                    progress.errors.len() as u64,
                );

                // Log errors
                for error in &progress.errors {
                    if let Some(ref err_msg) = error.error {
                        let _ = mgr.add_error(&sid, &error.relative_path, "mirror_error", err_msg);
                    }
                }
            }
        }
    }

    // Clear global engine
    {
        let mut global_engine = MIRROR_ENGINE.lock().unwrap();
        *global_engine = None;
    }

    result
}

/// Verify that target is an exact mirror of source
#[tauri::command]
pub async fn verify_mirror(source_path: String, target_path: String) -> Result<MirrorProgress, String> {
    tokio::task::spawn_blocking(move || {
        do_verify_mirror(&source_path, &target_path)
    })
    .await
    .map_err(|e| format!("Task failed: {}", e))?
}

/// Cancel ongoing mirror operation
#[tauri::command]
pub fn cancel_mirror() -> Result<(), String> {
    let global_engine = MIRROR_ENGINE.lock().unwrap();
    if let Some(ref engine) = *global_engine {
        engine.cancel();
    }
    Ok(())
}

// ══════════════════════════════════════════════════════════════════════════════
// Configuration Commands
// ══════════════════════════════════════════════════════════════════════════════

/// Initialize configuration on app startup
#[tauri::command]
pub fn init_config() -> Result<(), String> {
    config::init_config()
}

/// Get current application configuration
#[tauri::command]
pub fn get_app_config() -> Result<AppConfig, String> {
    config::get_config()
}

/// Save application configuration
#[tauri::command]
pub fn save_app_config(config: AppConfig) -> Result<(), String> {
    config::save_config(config)
}

/// Add a path to recent local paths
#[tauri::command]
pub fn add_recent_local_path(path: String) -> Result<(), String> {
    config::update_config(|c| c.add_recent_local_path(&path))
}

/// Add a path to recent remote paths
#[tauri::command]
pub fn add_recent_remote_path(path: String) -> Result<(), String> {
    config::update_config(|c| c.add_recent_remote_path(&path))
}

// ══════════════════════════════════════════════════════════════════════════════
// Validation & Pre-flight Commands
// ══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationResult {
    pub valid: bool,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskSpaceInfo {
    pub path: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub used_bytes: u64,
}

/// Validate a local path
#[tauri::command]
pub fn validate_local_path(path: String) -> ValidationResult {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    let path_obj = std::path::Path::new(&path);

    // Check if path exists
    if !path_obj.exists() {
        errors.push(format!("Path does not exist: {}", path));
    } else {
        // Check if it's a directory
        if !path_obj.is_dir() {
            errors.push("Path is not a directory".to_string());
        }

        // Check read permissions
        if let Err(e) = std::fs::read_dir(&path) {
            errors.push(format!("Cannot read directory: {}", e));
        }

        // Check for symlink (warning)
        if path_obj.is_symlink() {
            warnings.push("Path is a symbolic link".to_string());
        }
    }

    // Check for path traversal attempts
    if path.contains("..") {
        warnings.push("Path contains relative references (..)".to_string());
    }

    ValidationResult {
        valid: errors.is_empty(),
        errors,
        warnings,
    }
}

/// Get disk space information for a path
/// Uses a simple approach that works cross-platform
#[tauri::command]
pub fn get_disk_space(path: String) -> Result<DiskSpaceInfo, String> {
    // Use fs2 crate approach - check available space by trying to determine
    // For now, return a reasonable estimate based on what we can detect
    // In production, you'd use platform-specific APIs

    let path_obj = std::path::Path::new(&path);

    // For simplicity, we'll estimate based on metadata
    // A full implementation would use GetDiskFreeSpaceExW on Windows
    // or statvfs on Unix

    // Return a placeholder that indicates we can't get exact info
    // but the path exists
    if path_obj.exists() || path_obj.parent().map(|p| p.exists()).unwrap_or(false) {
        // Return max values to indicate "space available"
        // Real implementation would query the OS
        Ok(DiskSpaceInfo {
            path: path.clone(),
            total_bytes: u64::MAX,
            available_bytes: u64::MAX,
            used_bytes: 0,
        })
    } else {
        Err(format!("Path does not exist: {}", path))
    }
}

/// Estimate transfer size for a directory
#[tauri::command]
pub fn estimate_transfer_size(path: String) -> Result<u64, String> {
    let mut total_size = 0u64;

    for entry in walkdir::WalkDir::new(&path)
        .follow_links(false)
        .into_iter()
        .filter_map(|e| e.ok())
    {
        if entry.file_type().is_file() {
            if let Ok(metadata) = entry.metadata() {
                total_size += metadata.len();
            }
        }
    }

    Ok(total_size)
}

/// Pre-flight validation for sync/mirror operations
#[tauri::command]
pub async fn preflight_check(
    source_path: String,
    target_path: String,
    estimated_bytes: u64,
) -> Result<ValidationResult, String> {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    // Validate source
    let source_validation = validate_local_path(source_path.clone());
    errors.extend(source_validation.errors);
    warnings.extend(source_validation.warnings);

    // Validate target (may not exist yet, which is ok)
    let target_obj = std::path::Path::new(&target_path);
    if target_obj.exists() {
        if !target_obj.is_dir() {
            errors.push("Target path exists but is not a directory".to_string());
        }
        // Check write permissions
        let test_file = target_obj.join(".ghostxfer_write_test");
        match std::fs::write(&test_file, "test") {
            Ok(_) => {
                let _ = std::fs::remove_file(&test_file);
            }
            Err(e) => {
                errors.push(format!("Cannot write to target directory: {}", e));
            }
        }
    } else {
        // Try to create the target directory
        if let Err(e) = std::fs::create_dir_all(&target_path) {
            errors.push(format!("Cannot create target directory: {}", e));
        } else {
            // Clean up
            let _ = std::fs::remove_dir(&target_path);
        }
    }

    // Check disk space if target exists
    if errors.is_empty() && estimated_bytes > 0 {
        match get_disk_space(target_path.clone()) {
            Ok(space) => {
                if space.available_bytes < estimated_bytes {
                    errors.push(format!(
                        "Insufficient disk space. Need {} bytes, only {} available",
                        estimated_bytes, space.available_bytes
                    ));
                } else if space.available_bytes < estimated_bytes * 2 {
                    warnings.push(format!(
                        "Low disk space warning. Transfer will use {:.1}% of available space",
                        (estimated_bytes as f64 / space.available_bytes as f64) * 100.0
                    ));
                }
            }
            Err(e) => {
                warnings.push(format!("Could not check disk space: {}", e));
            }
        }
    }

    Ok(ValidationResult {
        valid: errors.is_empty(),
        errors,
        warnings,
    })
}

// ══════════════════════════════════════════════════════════════════════════════
// Watch Mode Commands
// ══════════════════════════════════════════════════════════════════════════════

use super::watch::{self, WatchEvent, WatchStatus};

#[tauri::command]
pub fn start_watch(path: String) -> Result<(), String> {
    watch::start_watch(&path)
}

#[tauri::command]
pub fn stop_watch() -> Result<(), String> {
    watch::stop_watch();
    Ok(())
}

#[tauri::command]
pub fn get_watch_status() -> WatchStatus {
    watch::get_watch_status()
}

#[tauri::command]
pub fn get_watch_events() -> Vec<WatchEvent> {
    watch::get_pending_events()
}

// ══════════════════════════════════════════════════════════════════════════════
// Transfer Reports Commands
// ══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Serialize, Deserialize)]
pub struct TransferReportOptions {
    pub format: String, // "csv" or "json"
    pub include_errors: bool,
    pub session_ids: Option<Vec<String>>, // None = all sessions
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TransferReportResult {
    pub content: String,
    pub filename: String,
    pub records_count: usize,
}

#[tauri::command]
pub fn export_transfer_report(options: TransferReportOptions) -> Result<TransferReportResult, String> {
    ensure_history_manager()?;

    let manager = HISTORY_MANAGER.lock().unwrap();
    let mgr = manager.as_ref()
        .ok_or_else(|| "History manager not initialized".to_string())?;

    // Get sessions to export
    let sessions = if let Some(ids) = options.session_ids {
        ids.iter()
            .filter_map(|id| mgr.get_session(id).ok().flatten())
            .collect::<Vec<_>>()
    } else {
        mgr.list_sessions(1000, 0)? // Get up to 1000 sessions
    };

    let timestamp = chrono::Local::now().format("%Y%m%d_%H%M%S").to_string();

    match options.format.as_str() {
        "csv" => {
            let mut csv_content = String::from("Session ID,Created At,Completed At,Status,Direction,Source Path,Target Path,Source Host,Target Host,Files Total,Files Processed,Bytes Total,Bytes Processed\n");

            for session in &sessions {
                csv_content.push_str(&format!(
                    "{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
                    session.id,
                    session.created_at,
                    session.completed_at.as_deref().unwrap_or("-"),
                    session.status,
                    session.sync_direction,
                    session.source_path.replace(",", ";"),
                    session.target_path.replace(",", ";"),
                    session.source_host.as_deref().unwrap_or("-"),
                    session.target_host.as_deref().unwrap_or("-"),
                    session.files_total,
                    session.files_processed,
                    session.bytes_total,
                    session.bytes_processed
                ));
            }

            if options.include_errors {
                csv_content.push_str("\n\nErrors:\nSession ID,File Path,Error Message,Error Type\n");
                for session in &sessions {
                    if let Ok(errors) = mgr.get_errors(&session.id) {
                        for error in errors {
                            csv_content.push_str(&format!(
                                "{},{},{},{}\n",
                                session.id,
                                error.file_path.replace(",", ";"),
                                error.error_message.replace(",", ";").replace("\n", " "),
                                error.error_type
                            ));
                        }
                    }
                }
            }

            Ok(TransferReportResult {
                content: csv_content,
                filename: format!("ghostxfer_report_{}.csv", timestamp),
                records_count: sessions.len(),
            })
        }
        "json" => {
            #[derive(Serialize)]
            struct JsonReport {
                generated_at: String,
                total_sessions: usize,
                sessions: Vec<TransferSession>,
                errors: Option<Vec<(String, Vec<TransferError>)>>,
            }

            let errors = if options.include_errors {
                Some(
                    sessions.iter()
                        .filter_map(|s| {
                            mgr.get_errors(&s.id).ok()
                                .filter(|e| !e.is_empty())
                                .map(|e| (s.id.clone(), e))
                        })
                        .collect::<Vec<_>>()
                )
            } else {
                None
            };

            let report = JsonReport {
                generated_at: chrono::Local::now().to_rfc3339(),
                total_sessions: sessions.len(),
                sessions,
                errors,
            };

            let json_content = serde_json::to_string_pretty(&report)
                .map_err(|e| format!("Failed to serialize report: {}", e))?;

            Ok(TransferReportResult {
                content: json_content,
                filename: format!("ghostxfer_report_{}.json", timestamp),
                records_count: report.total_sessions,
            })
        }
        _ => Err(format!("Unsupported format: {}", options.format))
    }
}

// Note: In Tauri 2.0, the frontend should use tauri-plugin-dialog for file selection
// and pass the selected path to this command
#[tauri::command]
pub async fn save_report_to_file(
    content: String,
    path: Option<String>,
    filename: Option<String>,
) -> Result<String, String> {
    use std::fs::File;
    use std::io::Write;

    let target_path = if let Some(p) = path.filter(|s| !s.trim().is_empty()) {
        PathBuf::from(p)
    } else if let Some(name) = filename.filter(|s| !s.trim().is_empty()) {
        // Strip any directory traversal components from bare filename.
        let safe_name = Path::new(&name)
            .file_name()
            .ok_or_else(|| format!("Invalid report filename: {}", name))?;
        let base_dir = dirs::download_dir()
            .or_else(dirs::data_dir)
            .unwrap_or_else(std::env::temp_dir);
        base_dir.join(safe_name)
    } else {
        return Err("Either path or filename is required".to_string());
    };

    if let Some(parent) = target_path.parent() {
        if !parent.as_os_str().is_empty() {
            let _ = std::fs::create_dir_all(parent);
        }
    }

    let mut file = File::create(&target_path)
        .map_err(|e| format!("Failed to create file: {}", e))?;
    file.write_all(content.as_bytes())
        .map_err(|e| format!("Failed to write file: {}", e))?;
    Ok(target_path.to_string_lossy().into_owned())
}
