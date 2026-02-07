// GHOSTXFER - Transfer History Database Module

use chrono::Utc;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Mutex;
use uuid::Uuid;

// ══════════════════════════════════════════════════════════════════════════════
// Data Structures
// ══════════════════════════════════════════════════════════════════════════════

/// Saved connection session for quick reconnect (WinSCP-style)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SavedSession {
    pub id: String,
    pub name: String,
    pub protocol: String,  // 'sftp' or 'ftp'
    pub host: String,
    pub port: u16,
    pub username: String,
    pub default_remote_path: Option<String>,
    pub private_key_path: Option<String>,
    pub created_at: String,
    pub last_connected_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferSession {
    pub id: String,
    pub created_at: String,
    pub completed_at: Option<String>,

    // Source configuration
    pub source_path: String,
    pub source_type: String, // "local", "sftp", "ftp"
    pub source_host: Option<String>,
    pub source_port: Option<u16>,
    pub source_username: Option<String>,

    // Target configuration
    pub target_path: String,
    pub target_type: String,
    pub target_host: Option<String>,
    pub target_port: Option<u16>,
    pub target_username: Option<String>,

    // Sync settings
    pub sync_direction: String,
    pub compare_content: bool,

    // Results
    pub status: String, // "running", "completed", "failed", "cancelled"
    pub files_total: u64,
    pub files_processed: u64,
    pub bytes_total: u64,
    pub bytes_processed: u64,
    pub files_copied: u64,
    pub files_updated: u64,
    pub files_deleted: u64,
    pub files_skipped: u64,
    pub error_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TransferError {
    pub id: String,
    pub session_id: String,
    pub timestamp: String,
    pub file_path: String,
    pub error_type: String,
    pub error_message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickRestartConfig {
    pub source_path: String,
    pub source_type: String,
    pub source_host: Option<String>,
    pub source_port: Option<u16>,
    pub source_username: Option<String>,
    pub target_path: String,
    pub target_type: String,
    pub target_host: Option<String>,
    pub target_port: Option<u16>,
    pub target_username: Option<String>,
    pub sync_direction: String,
    pub compare_content: bool,
}

// ══════════════════════════════════════════════════════════════════════════════
// History Manager
// ══════════════════════════════════════════════════════════════════════════════

pub struct HistoryManager {
    conn: Mutex<Connection>,
}

impl HistoryManager {
    /// Create a new HistoryManager and initialize the database
    pub fn new() -> Result<Self, String> {
        let db_path = Self::get_database_path()?;

        // Ensure parent directory exists
        if let Some(parent) = db_path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create database directory: {}", e))?;
        }

        let conn = Connection::open(&db_path)
            .map_err(|e| format!("Failed to open database: {}", e))?;

        let manager = Self {
            conn: Mutex::new(conn),
        };

        manager.run_migrations()?;

        Ok(manager)
    }

    /// Get the database path in %APPDATA%\com.ghostxfer.app\ghostxfer_history.db
    fn get_database_path() -> Result<PathBuf, String> {
        let data_dir = dirs::data_dir()
            .ok_or_else(|| "Could not determine application data directory".to_string())?;

        Ok(data_dir.join("com.ghostxfer.app").join("ghostxfer_history.db"))
    }

    /// Run database migrations
    fn run_migrations(&self) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();

        conn.execute(
            "CREATE TABLE IF NOT EXISTS transfer_sessions (
                id TEXT PRIMARY KEY,
                created_at TEXT NOT NULL,
                completed_at TEXT,
                source_path TEXT NOT NULL,
                source_type TEXT NOT NULL,
                source_host TEXT,
                source_port INTEGER,
                source_username TEXT,
                target_path TEXT NOT NULL,
                target_type TEXT NOT NULL,
                target_host TEXT,
                target_port INTEGER,
                target_username TEXT,
                sync_direction TEXT NOT NULL,
                compare_content INTEGER NOT NULL DEFAULT 0,
                status TEXT NOT NULL DEFAULT 'running',
                files_total INTEGER NOT NULL DEFAULT 0,
                files_processed INTEGER NOT NULL DEFAULT 0,
                bytes_total INTEGER NOT NULL DEFAULT 0,
                bytes_processed INTEGER NOT NULL DEFAULT 0,
                files_copied INTEGER NOT NULL DEFAULT 0,
                files_updated INTEGER NOT NULL DEFAULT 0,
                files_deleted INTEGER NOT NULL DEFAULT 0,
                files_skipped INTEGER NOT NULL DEFAULT 0,
                error_count INTEGER NOT NULL DEFAULT 0
            )",
            [],
        ).map_err(|e| format!("Failed to create sessions table: {}", e))?;

        conn.execute(
            "CREATE TABLE IF NOT EXISTS transfer_errors (
                id TEXT PRIMARY KEY,
                session_id TEXT NOT NULL,
                timestamp TEXT NOT NULL,
                file_path TEXT NOT NULL,
                error_type TEXT NOT NULL,
                error_message TEXT NOT NULL,
                FOREIGN KEY (session_id) REFERENCES transfer_sessions(id) ON DELETE CASCADE
            )",
            [],
        ).map_err(|e| format!("Failed to create errors table: {}", e))?;

        // Create index for faster lookups
        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_sessions_created_at ON transfer_sessions(created_at DESC)",
            [],
        ).map_err(|e| format!("Failed to create index: {}", e))?;

        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_errors_session_id ON transfer_errors(session_id)",
            [],
        ).map_err(|e| format!("Failed to create errors index: {}", e))?;

        // Create saved_sessions table for WinSCP-style saved connections
        conn.execute(
            "CREATE TABLE IF NOT EXISTS saved_sessions (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                protocol TEXT NOT NULL,
                host TEXT NOT NULL,
                port INTEGER NOT NULL,
                username TEXT NOT NULL,
                default_remote_path TEXT,
                private_key_path TEXT,
                created_at TEXT NOT NULL,
                last_connected_at TEXT
            )",
            [],
        ).map_err(|e| format!("Failed to create saved_sessions table: {}", e))?;

        conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_saved_sessions_name ON saved_sessions(name)",
            [],
        ).map_err(|e| format!("Failed to create saved_sessions index: {}", e))?;

        Ok(())
    }

    /// Create a new transfer session
    pub fn create_session(
        &self,
        source_path: &str,
        source_type: &str,
        source_host: Option<&str>,
        source_port: Option<u16>,
        source_username: Option<&str>,
        target_path: &str,
        target_type: &str,
        target_host: Option<&str>,
        target_port: Option<u16>,
        target_username: Option<&str>,
        sync_direction: &str,
        compare_content: bool,
    ) -> Result<String, String> {
        let conn = self.conn.lock().unwrap();
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO transfer_sessions (
                id, created_at, source_path, source_type, source_host, source_port, source_username,
                target_path, target_type, target_host, target_port, target_username,
                sync_direction, compare_content, status
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
            params![
                id, now, source_path, source_type, source_host, source_port, source_username,
                target_path, target_type, target_host, target_port, target_username,
                sync_direction, compare_content as i32, "running"
            ],
        ).map_err(|e| format!("Failed to create session: {}", e))?;

        Ok(id)
    }

    /// Update a session's progress
    pub fn update_session(
        &self,
        session_id: &str,
        files_total: u64,
        files_processed: u64,
        bytes_total: u64,
        bytes_processed: u64,
        files_copied: u64,
        files_updated: u64,
        files_deleted: u64,
        files_skipped: u64,
    ) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();

        conn.execute(
            "UPDATE transfer_sessions SET
                files_total = ?1, files_processed = ?2,
                bytes_total = ?3, bytes_processed = ?4,
                files_copied = ?5, files_updated = ?6,
                files_deleted = ?7, files_skipped = ?8
            WHERE id = ?9",
            params![
                files_total, files_processed, bytes_total, bytes_processed,
                files_copied, files_updated, files_deleted, files_skipped,
                session_id
            ],
        ).map_err(|e| format!("Failed to update session: {}", e))?;

        Ok(())
    }

    /// Complete a session with final status
    pub fn complete_session(
        &self,
        session_id: &str,
        status: &str,
        files_total: u64,
        files_processed: u64,
        bytes_total: u64,
        bytes_processed: u64,
        files_copied: u64,
        files_updated: u64,
        files_deleted: u64,
        files_skipped: u64,
        error_count: u64,
    ) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();
        let now = Utc::now().to_rfc3339();

        conn.execute(
            "UPDATE transfer_sessions SET
                completed_at = ?1, status = ?2,
                files_total = ?3, files_processed = ?4,
                bytes_total = ?5, bytes_processed = ?6,
                files_copied = ?7, files_updated = ?8,
                files_deleted = ?9, files_skipped = ?10,
                error_count = ?11
            WHERE id = ?12",
            params![
                now, status, files_total, files_processed,
                bytes_total, bytes_processed, files_copied, files_updated,
                files_deleted, files_skipped, error_count, session_id
            ],
        ).map_err(|e| format!("Failed to complete session: {}", e))?;

        Ok(())
    }

    /// List transfer sessions with pagination
    pub fn list_sessions(&self, limit: u32, offset: u32) -> Result<Vec<TransferSession>, String> {
        let conn = self.conn.lock().unwrap();

        let mut stmt = conn.prepare(
            "SELECT id, created_at, completed_at,
                source_path, source_type, source_host, source_port, source_username,
                target_path, target_type, target_host, target_port, target_username,
                sync_direction, compare_content, status,
                files_total, files_processed, bytes_total, bytes_processed,
                files_copied, files_updated, files_deleted, files_skipped, error_count
            FROM transfer_sessions
            ORDER BY created_at DESC
            LIMIT ?1 OFFSET ?2"
        ).map_err(|e| format!("Failed to prepare statement: {}", e))?;

        let sessions = stmt.query_map(params![limit, offset], |row| {
            Ok(TransferSession {
                id: row.get(0)?,
                created_at: row.get(1)?,
                completed_at: row.get(2)?,
                source_path: row.get(3)?,
                source_type: row.get(4)?,
                source_host: row.get(5)?,
                source_port: row.get(6)?,
                source_username: row.get(7)?,
                target_path: row.get(8)?,
                target_type: row.get(9)?,
                target_host: row.get(10)?,
                target_port: row.get(11)?,
                target_username: row.get(12)?,
                sync_direction: row.get(13)?,
                compare_content: row.get::<_, i32>(14)? != 0,
                status: row.get(15)?,
                files_total: row.get::<_, i64>(16)? as u64,
                files_processed: row.get::<_, i64>(17)? as u64,
                bytes_total: row.get::<_, i64>(18)? as u64,
                bytes_processed: row.get::<_, i64>(19)? as u64,
                files_copied: row.get::<_, i64>(20)? as u64,
                files_updated: row.get::<_, i64>(21)? as u64,
                files_deleted: row.get::<_, i64>(22)? as u64,
                files_skipped: row.get::<_, i64>(23)? as u64,
                error_count: row.get::<_, i64>(24)? as u64,
            })
        }).map_err(|e| format!("Failed to query sessions: {}", e))?;

        sessions.collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("Failed to collect sessions: {}", e))
    }

    /// Get a single session by ID
    pub fn get_session(&self, session_id: &str) -> Result<Option<TransferSession>, String> {
        let conn = self.conn.lock().unwrap();

        let mut stmt = conn.prepare(
            "SELECT id, created_at, completed_at,
                source_path, source_type, source_host, source_port, source_username,
                target_path, target_type, target_host, target_port, target_username,
                sync_direction, compare_content, status,
                files_total, files_processed, bytes_total, bytes_processed,
                files_copied, files_updated, files_deleted, files_skipped, error_count
            FROM transfer_sessions
            WHERE id = ?1"
        ).map_err(|e| format!("Failed to prepare statement: {}", e))?;

        let session = stmt.query_row(params![session_id], |row| {
            Ok(TransferSession {
                id: row.get(0)?,
                created_at: row.get(1)?,
                completed_at: row.get(2)?,
                source_path: row.get(3)?,
                source_type: row.get(4)?,
                source_host: row.get(5)?,
                source_port: row.get(6)?,
                source_username: row.get(7)?,
                target_path: row.get(8)?,
                target_type: row.get(9)?,
                target_host: row.get(10)?,
                target_port: row.get(11)?,
                target_username: row.get(12)?,
                sync_direction: row.get(13)?,
                compare_content: row.get::<_, i32>(14)? != 0,
                status: row.get(15)?,
                files_total: row.get::<_, i64>(16)? as u64,
                files_processed: row.get::<_, i64>(17)? as u64,
                bytes_total: row.get::<_, i64>(18)? as u64,
                bytes_processed: row.get::<_, i64>(19)? as u64,
                files_copied: row.get::<_, i64>(20)? as u64,
                files_updated: row.get::<_, i64>(21)? as u64,
                files_deleted: row.get::<_, i64>(22)? as u64,
                files_skipped: row.get::<_, i64>(23)? as u64,
                error_count: row.get::<_, i64>(24)? as u64,
            })
        });

        match session {
            Ok(s) => Ok(Some(s)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(format!("Failed to get session: {}", e)),
        }
    }

    /// Delete a session by ID
    pub fn delete_session(&self, session_id: &str) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();

        // Delete associated errors first
        conn.execute(
            "DELETE FROM transfer_errors WHERE session_id = ?1",
            params![session_id],
        ).map_err(|e| format!("Failed to delete session errors: {}", e))?;

        conn.execute(
            "DELETE FROM transfer_sessions WHERE id = ?1",
            params![session_id],
        ).map_err(|e| format!("Failed to delete session: {}", e))?;

        Ok(())
    }

    /// Clear all history
    pub fn clear_history(&self) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();

        conn.execute("DELETE FROM transfer_errors", [])
            .map_err(|e| format!("Failed to clear errors: {}", e))?;

        conn.execute("DELETE FROM transfer_sessions", [])
            .map_err(|e| format!("Failed to clear sessions: {}", e))?;

        Ok(())
    }

    /// Add an error to a session
    pub fn add_error(
        &self,
        session_id: &str,
        file_path: &str,
        error_type: &str,
        error_message: &str,
    ) -> Result<String, String> {
        let conn = self.conn.lock().unwrap();
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO transfer_errors (id, session_id, timestamp, file_path, error_type, error_message)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id, session_id, now, file_path, error_type, error_message],
        ).map_err(|e| format!("Failed to add error: {}", e))?;

        // Update error count
        conn.execute(
            "UPDATE transfer_sessions SET error_count = error_count + 1 WHERE id = ?1",
            params![session_id],
        ).map_err(|e| format!("Failed to update error count: {}", e))?;

        Ok(id)
    }

    /// Get errors for a session
    pub fn get_errors(&self, session_id: &str) -> Result<Vec<TransferError>, String> {
        let conn = self.conn.lock().unwrap();

        let mut stmt = conn.prepare(
            "SELECT id, session_id, timestamp, file_path, error_type, error_message
            FROM transfer_errors
            WHERE session_id = ?1
            ORDER BY timestamp ASC"
        ).map_err(|e| format!("Failed to prepare statement: {}", e))?;

        let errors = stmt.query_map(params![session_id], |row| {
            Ok(TransferError {
                id: row.get(0)?,
                session_id: row.get(1)?,
                timestamp: row.get(2)?,
                file_path: row.get(3)?,
                error_type: row.get(4)?,
                error_message: row.get(5)?,
            })
        }).map_err(|e| format!("Failed to query errors: {}", e))?;

        errors.collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("Failed to collect errors: {}", e))
    }

    /// Get quick restart configuration for a session
    pub fn get_quick_restart_config(&self, session_id: &str) -> Result<Option<QuickRestartConfig>, String> {
        let session = self.get_session(session_id)?;

        Ok(session.map(|s| QuickRestartConfig {
            source_path: s.source_path,
            source_type: s.source_type,
            source_host: s.source_host,
            source_port: s.source_port,
            source_username: s.source_username,
            target_path: s.target_path,
            target_type: s.target_type,
            target_host: s.target_host,
            target_port: s.target_port,
            target_username: s.target_username,
            sync_direction: s.sync_direction,
            compare_content: s.compare_content,
        }))
    }

    // ══════════════════════════════════════════════════════════════════════════════
    // Saved Sessions (WinSCP-style saved connections)
    // ══════════════════════════════════════════════════════════════════════════════

    /// Save a new session
    pub fn save_session(&self, session: &SavedSession) -> Result<String, String> {
        let conn = self.conn.lock().unwrap();
        let now = Utc::now().to_rfc3339();

        conn.execute(
            "INSERT INTO saved_sessions (
                id, name, protocol, host, port, username,
                default_remote_path, private_key_path, created_at, last_connected_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                session.id, session.name, session.protocol, session.host,
                session.port, session.username, session.default_remote_path,
                session.private_key_path, now, Option::<String>::None
            ],
        ).map_err(|e| format!("Failed to save session: {}", e))?;

        Ok(session.id.clone())
    }

    /// Get all saved sessions
    pub fn get_saved_sessions(&self) -> Result<Vec<SavedSession>, String> {
        let conn = self.conn.lock().unwrap();

        let mut stmt = conn.prepare(
            "SELECT id, name, protocol, host, port, username,
                default_remote_path, private_key_path, created_at, last_connected_at
            FROM saved_sessions
            ORDER BY last_connected_at DESC NULLS LAST, name ASC"
        ).map_err(|e| format!("Failed to prepare statement: {}", e))?;

        let sessions = stmt.query_map([], |row| {
            Ok(SavedSession {
                id: row.get(0)?,
                name: row.get(1)?,
                protocol: row.get(2)?,
                host: row.get(3)?,
                port: row.get::<_, i32>(4)? as u16,
                username: row.get(5)?,
                default_remote_path: row.get(6)?,
                private_key_path: row.get(7)?,
                created_at: row.get(8)?,
                last_connected_at: row.get(9)?,
            })
        }).map_err(|e| format!("Failed to query saved sessions: {}", e))?;

        sessions.collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("Failed to collect saved sessions: {}", e))
    }

    /// Delete a saved session
    pub fn delete_saved_session(&self, session_id: &str) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();

        conn.execute(
            "DELETE FROM saved_sessions WHERE id = ?1",
            params![session_id],
        ).map_err(|e| format!("Failed to delete saved session: {}", e))?;

        Ok(())
    }

    /// Update last connected timestamp
    pub fn update_session_last_connected(&self, session_id: &str) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();
        let now = Utc::now().to_rfc3339();

        conn.execute(
            "UPDATE saved_sessions SET last_connected_at = ?1 WHERE id = ?2",
            params![now, session_id],
        ).map_err(|e| format!("Failed to update session last connected: {}", e))?;

        Ok(())
    }

    /// Update an existing saved session
    pub fn update_saved_session(&self, session: &SavedSession) -> Result<(), String> {
        let conn = self.conn.lock().unwrap();

        conn.execute(
            "UPDATE saved_sessions SET
                name = ?1, protocol = ?2, host = ?3, port = ?4,
                username = ?5, default_remote_path = ?6, private_key_path = ?7
            WHERE id = ?8",
            params![
                session.name, session.protocol, session.host, session.port,
                session.username, session.default_remote_path, session.private_key_path,
                session.id
            ],
        ).map_err(|e| format!("Failed to update saved session: {}", e))?;

        Ok(())
    }
}
