//! GhostVault — Encrypted Secrets Manager
//!
//! A real secrets manager backing the GhostVault frontend (`/ghostsuite/ghostvault`).
//! Secrets are persisted in a SQLite database under the app data dir, encrypted at
//! rest with AES-256-GCM keyed by an Argon2-derived master password. The vault is
//! locked until the user supplies the master password, which is held in memory
//! only for the session.
//!
//! Reuses the `GhostVault` crypto primitives from `ghost::crypto::vault`.

use crate::ghost::crypto::GhostVault;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::sync::Arc;
use tauri::State;
use tokio::sync::RwLock;

/// A single secret entry (as stored encrypted).
#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredSecret {
    id: String,
    name: String,
    secret_type: String,
    url: Option<String>,
    username: Option<String>,
    /// Encrypted (base64) payload containing the sensitive value + notes.
    encrypted_blob: String,
    favorite: bool,
    created_at: i64,
    updated_at: i64,
    access_count: i64,
    accessed_at: Option<i64>,
}

/// Audit log entry.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct AuditEntry {
    id: i64,
    timestamp: i64,
    action: String,
    target: String,
    success: bool,
    error: Option<String>,
}

/// Session-held vault state. The cipher is only present while unlocked.
#[derive(Default)]
pub struct VaultManagerState {
    /// The active GhostVault cipher (present only while unlocked).
    inner: RwLock<Option<VaultInner>>,
}

struct VaultInner {
    cipher: GhostVault,
    db_path: std::path::PathBuf,
    /// Argon2 hash of the master password (for verifying unlock).
    master_hash: String,
}

impl VaultManagerState {
    fn db_path() -> Result<std::path::PathBuf, String> {
        let dir = dirs::data_dir()
            .ok_or_else(|| "Could not determine app data directory".to_string())?;
        let vertex_dir = dir.join("VERTEX");
        std::fs::create_dir_all(&vertex_dir).map_err(|e| e.to_string())?;
        Ok(vertex_dir.join("ghostvault.db"))
    }

    fn connect(db_path: &std::path::Path) -> Result<Connection, String> {
        let conn = Connection::open(db_path).map_err(|e| e.to_string())?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS secrets (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                secret_type TEXT NOT NULL,
                url TEXT,
                username TEXT,
                encrypted_blob TEXT NOT NULL,
                favorite INTEGER DEFAULT 0,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,
                access_count INTEGER DEFAULT 0,
                accessed_at INTEGER
            );
            CREATE TABLE IF NOT EXISTS audit (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp INTEGER NOT NULL,
                action TEXT NOT NULL,
                target TEXT NOT NULL,
                success INTEGER NOT NULL,
                error TEXT
            );
            CREATE TABLE IF NOT EXISTS vault_meta (
                key TEXT PRIMARY KEY,
                value TEXT NOT NULL
            );",
        ).map_err(|e| e.to_string())?;
        Ok(conn)
    }

    fn audit(conn: &Connection, action: &str, target: &str, success: bool, error: Option<&str>) {
        let _ = conn.execute(
            "INSERT INTO audit (timestamp, action, target, success, error) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![chrono::Utc::now().timestamp_millis(), action, target, success as i32, error],
        );
    }
}

// ============================================================================
// Tauri commands
// ============================================================================

#[tauri::command]
pub async fn vault_status(state: State<'_, Arc<VaultManagerState>>) -> Result<Value, String> {
    let db_path = VaultManagerState::db_path()?;
    let exists = db_path.exists();
    let unlocked = state.inner.read().await.is_some();
    Ok(json!({
        "status": if !exists { "not_created" } else if unlocked { "unlocked" } else { "locked" },
        "last_activity": chrono::Utc::now().timestamp_millis(),
    }))
}

#[tauri::command]
pub async fn vault_create(
    state: State<'_, Arc<VaultManagerState>>,
    password: String,
) -> Result<Value, String> {
    if password.len() < 8 {
        return Err("Master password must be at least 8 characters".to_string());
    }
    let db_path = VaultManagerState::db_path()?;
    let conn = VaultManagerState::connect(&db_path)?;

    // Derive a verification hash (Argon2 via GhostVault's key derivation).
    let cipher = GhostVault::new(&password).map_err(|e| e.to_string())?;
    // Store a known plaintext encrypted — used to verify the password on unlock.
    let verifier = cipher.encrypt("VERTEX_VAULT_VERIFIER").map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT OR REPLACE INTO vault_meta (key, value) VALUES ('verifier', ?1)",
        params![verifier],
    ).map_err(|e| e.to_string())?;
    VaultManagerState::audit(&conn, "vault_create", "vault", true, None);

    let mut inner = state.inner.write().await;
    *inner = Some(VaultInner {
        cipher: GhostVault::new(&password).map_err(|e| e.to_string())?,
        db_path: db_path.clone(),
        master_hash: verifier,
    });

    Ok(json!({ "success": true, "status": "created" }))
}

#[tauri::command]
pub async fn vault_unlock(
    state: State<'_, Arc<VaultManagerState>>,
    password: String,
) -> Result<Value, String> {
    let db_path = VaultManagerState::db_path()?;
    if !db_path.exists() {
        return Err("Vault does not exist. Create it first.".to_string());
    }
    let conn = VaultManagerState::connect(&db_path)?;
    let stored: String = conn.query_row(
        "SELECT value FROM vault_meta WHERE key = 'verifier'",
        [],
        |row| row.get(0),
    ).map_err(|_| "Vault not initialized".to_string())?;

    let cipher = GhostVault::new(&password).map_err(|e| e.to_string())?;
    let verified = cipher.decrypt(&stored)
        .map(|p| p == "VERTEX_VAULT_VERIFIER")
        .unwrap_or(false);

    if !verified {
        VaultManagerState::audit(&conn, "vault_unlock", "vault", false, Some("Invalid password"));
        return Err("Invalid master password".to_string());
    }

    VaultManagerState::audit(&conn, "vault_unlock", "vault", true, None);
    let mut inner = state.inner.write().await;
    *inner = Some(VaultInner {
        cipher,
        db_path: db_path.clone(),
        master_hash: stored,
    });

    Ok(json!({ "success": true, "status": "unlocked" }))
}

#[tauri::command]
pub async fn vault_lock(state: State<'_, Arc<VaultManagerState>>) -> Result<Value, String> {
    let mut inner = state.inner.write().await;
    *inner = None;
    Ok(json!({ "success": true, "status": "locked" }))
}

#[tauri::command]
pub async fn vault_list_secrets(state: State<'_, Arc<VaultManagerState>>) -> Result<Value, String> {
    let guard = state.inner.read().await;
    let vault = guard.as_ref().ok_or("Vault is locked")?;
    let conn = VaultManagerState::connect(&vault.db_path)?;
    let mut stmt = conn.prepare(
        "SELECT id, name, secret_type, url, username, favorite, created_at, updated_at
         FROM secrets ORDER BY updated_at DESC"
    ).map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt.query_map([], |row| {
        Ok(json!({
            "id": row.get::<_, String>(0)?,
            "name": row.get::<_, String>(1)?,
            "secret_type": row.get::<_, String>(2)?,
            "url": row.get::<_, Option<String>>(3)?,
            "username": row.get::<_, Option<String>>(4)?,
            "favorite": row.get::<_, bool>(5)?,
            "created_at": row.get::<_, i64>(6)?,
            "updated_at": row.get::<_, i64>(7)?,
        }))
    }).map_err(|e| e.to_string())?
      .filter_map(|r| r.ok())
      .collect();

    Ok(json!({ "secrets": rows, "count": rows.len() }))
}

#[tauri::command]
pub async fn vault_add_secret(
    state: State<'_, Arc<VaultManagerState>>,
    name: String,
    secret_type: String,
    value: String,
    url: Option<String>,
    username: Option<String>,
    notes: Option<String>,
) -> Result<Value, String> {
    let guard = state.inner.read().await;
    let vault = guard.as_ref().ok_or("Vault is locked")?;

    // Encrypt the sensitive payload (value + notes).
    let payload = json!({ "value": value, "notes": notes.unwrap_or_default() });
    let encrypted = vault.cipher.encrypt(&payload.to_string()).map_err(|e| e.to_string())?;

    let id = format!("sec_{}", chrono::Utc::now().timestamp_millis());
    let now = chrono::Utc::now().timestamp_millis();
    let conn = VaultManagerState::connect(&vault.db_path)?;
    conn.execute(
        "INSERT INTO secrets (id, name, secret_type, url, username, encrypted_blob, favorite, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, 0, ?7, ?8)",
        params![id, name, secret_type, url, username, encrypted, now, now],
    ).map_err(|e| e.to_string())?;
    VaultManagerState::audit(&conn, "add_secret", &name, true, None);

    Ok(json!({ "success": true, "id": id, "name": name }))
}

#[tauri::command]
pub async fn vault_get_secret(
    state: State<'_, Arc<VaultManagerState>>,
    id: String,
) -> Result<Value, String> {
    let guard = state.inner.read().await;
    let vault = guard.as_ref().ok_or("Vault is locked")?;
    let conn = VaultManagerState::connect(&vault.db_path)?;

    let row = conn.query_row(
        "SELECT id, name, secret_type, url, username, encrypted_blob, favorite, created_at, updated_at, access_count
         FROM secrets WHERE id = ?1",
        params![id],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, bool>(6)?,
                row.get::<_, i64>(7)?,
                row.get::<_, i64>(8)?,
                row.get::<_, i64>(9)?,
            ))
        },
    );

    let (sid, name, stype, url, username, blob, favorite, created, updated, access) =
        row.map_err(|_| format!("Secret {} not found", id))?;

    // Decrypt the payload.
    let plaintext = vault.cipher.decrypt(&blob).map_err(|e| e.to_string())?;
    let payload: Value = serde_json::from_str(&plaintext).unwrap_or(json!({}));
    let secret_value = payload.get("value").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let secret_notes = payload.get("notes").and_then(|v| v.as_str()).map(String::from);

    // Bump access count + audit.
    let now = chrono::Utc::now().timestamp_millis();
    let _ = conn.execute(
        "UPDATE secrets SET access_count = access_count + 1, accessed_at = ?1 WHERE id = ?2",
        params![now, id],
    );
    VaultManagerState::audit(&conn, "get_secret", &name, true, None);

    Ok(json!({
        "id": sid,
        "name": name,
        "secret_type": stype,
        "url": url,
        "username": username,
        "value": secret_value,
        "notes": secret_notes,
        "favorite": favorite,
        "created_at": created,
        "modified_at": updated,
        "updated_at": updated,
        "access_count": access + 1,
        "accessed_at": now,
    }))
}

#[tauri::command]
pub async fn vault_delete_secret(
    state: State<'_, Arc<VaultManagerState>>,
    id: String,
) -> Result<Value, String> {
    let guard = state.inner.read().await;
    let vault = guard.as_ref().ok_or("Vault is locked")?;
    let conn = VaultManagerState::connect(&vault.db_path)?;
    conn.execute("DELETE FROM secrets WHERE id = ?1", params![id])
        .map_err(|e| e.to_string())?;
    VaultManagerState::audit(&conn, "delete_secret", &id, true, None);
    Ok(json!({ "success": true, "id": id }))
}

#[tauri::command]
pub async fn vault_search_secrets(
    state: State<'_, Arc<VaultManagerState>>,
    query: String,
) -> Result<Value, String> {
    let guard = state.inner.read().await;
    let vault = guard.as_ref().ok_or("Vault is locked")?;
    let conn = VaultManagerState::connect(&vault.db_path)?;
    let pattern = format!("%{}%", query);
    let mut stmt = conn.prepare(
        "SELECT id, name, secret_type, url, username, favorite, created_at, updated_at
         FROM secrets WHERE name LIKE ?1 OR username LIKE ?1 OR url LIKE ?1
         ORDER BY updated_at DESC"
    ).map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt.query_map(params![pattern], |row| {
        Ok(json!({
            "id": row.get::<_, String>(0)?,
            "name": row.get::<_, String>(1)?,
            "secret_type": row.get::<_, String>(2)?,
            "url": row.get::<_, Option<String>>(3)?,
            "username": row.get::<_, Option<String>>(4)?,
            "favorite": row.get::<_, bool>(5)?,
            "created_at": row.get::<_, i64>(6)?,
            "updated_at": row.get::<_, i64>(7)?,
        }))
    }).map_err(|e| e.to_string())?
      .filter_map(|r| r.ok())
      .collect();

    Ok(json!({ "secrets": rows, "count": rows.len(), "query": query }))
}

#[tauri::command]
pub async fn vault_get_audit_log(state: State<'_, Arc<VaultManagerState>>) -> Result<Value, String> {
    let db_path = VaultManagerState::db_path()?;
    let conn = VaultManagerState::connect(&db_path)?;
    let mut stmt = conn.prepare(
        "SELECT id, timestamp, action, target, success, error FROM audit ORDER BY timestamp DESC LIMIT 200"
    ).map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt.query_map([], |row| {
        Ok(json!({
            "id": row.get::<_, i64>(0)?,
            "timestamp": row.get::<_, i64>(1)?,
            "action": row.get::<_, String>(2)?,
            "target": row.get::<_, String>(3)?,
            "success": row.get::<_, bool>(4)?,
            "error": row.get::<_, Option<String>>(5)?,
        }))
    }).map_err(|e| e.to_string())?
      .filter_map(|r| r.ok())
      .collect();

    Ok(json!({ "entries": rows, "count": rows.len() }))
}
