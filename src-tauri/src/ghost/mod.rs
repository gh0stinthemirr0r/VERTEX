//! GHOST - SSH & Serial Terminal Manager
//!
//! A cyberpunk-themed terminal manager supporting both SSH connections with
//! compatibility profiles for legacy devices, and serial console connections
//! with comprehensive port configuration. Features encrypted credential storage
//! and session management.

pub mod commands;
pub mod crypto;
pub mod db;
pub mod logging;
pub mod serial;
pub mod ssh;

use db::GhostDatabase;
use once_cell::sync::OnceCell;
use std::sync::Arc;
use tokio::sync::RwLock;

/// GHOST Application State
#[derive(Debug)]
pub struct GhostState {
    /// Database for connections and settings
    pub db: GhostDatabase,
    /// SSH session manager
    pub ssh_manager: ssh::SshManager,
    /// Serial session manager
    pub serial_manager: serial::SerialManager,
}

static GHOST_STATE: OnceCell<Arc<RwLock<GhostState>>> = OnceCell::new();

/// Get the global GHOST state
pub fn get_ghost_state() -> &'static Arc<RwLock<GhostState>> {
    GHOST_STATE.get().expect("GhostState not initialized")
}

/// Initialize GHOST state
pub async fn initialize_ghost(app: &tauri::AppHandle) -> Result<(), String> {
    let db = GhostDatabase::new(app)
        .await
        .map_err(|e| format!("Failed to initialize GHOST database: {}", e))?;

    let ssh_manager = ssh::SshManager::new();
    let serial_manager = serial::SerialManager::new();

    let state = GhostState {
        db,
        ssh_manager,
        serial_manager,
    };

    GHOST_STATE
        .set(Arc::new(RwLock::new(state)))
        .map_err(|_| "Failed to set GHOST state".to_string())?;

    tracing::info!("GHOST SSH & Serial Terminal Manager initialized successfully");
    Ok(())
}

/// Check if GHOST is initialized
pub fn is_ghost_initialized() -> bool {
    GHOST_STATE.get().is_some()
}
