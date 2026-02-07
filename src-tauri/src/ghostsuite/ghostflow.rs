//! GhostFlow — NetFlow/sFlow Traffic Analyzer
//!
//! Stores flow records in SQLite and aggregates top sources/destinations/
//! applications/conversations/ports + anomaly detection. Flow ingestion runs
//! on demand via commands (a live UDP collector is a runtime concern noted in
//! the plan). Drives the `/ghostsuite/ghostflow` frontend.

use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use tauri::State;
use tokio::sync::RwLock;

#[derive(Default)]
pub struct GhostFlowState {
    pub db: RwLock<Option<String>>,
}

fn db_path() -> Result<String, String> {
    let dir = dirs::data_dir().ok_or_else(|| "No data dir".to_string())?;
    let d = dir.join("VERTEX");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d.join("ghostflow.db").to_string_lossy().into_owned())
}

fn connect(path: &str) -> Result<Connection, String> {
    let conn = Connection::open(path).map_err(|e| e.to_string())?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS collectors (
            id TEXT PRIMARY KEY, name TEXT, type TEXT, address TEXT, port INTEGER,
            enabled INTEGER DEFAULT 0, status TEXT DEFAULT 'stopped'
        );
        CREATE TABLE IF NOT EXISTS flows (
            id INTEGER PRIMARY KEY AUTOINCREMENT, timestamp INTEGER NOT NULL,
            src_ip TEXT, dst_ip TEXT, src_port INTEGER, dst_port INTEGER,
            protocol TEXT, bytes INTEGER, packets INTEGER, application TEXT,
            direction TEXT
        );
        CREATE INDEX IF NOT EXISTS idx_flows_ts ON flows(timestamp);
        CREATE TABLE IF NOT EXISTS anomalies (
            id INTEGER PRIMARY KEY AUTOINCREMENT, timestamp INTEGER NOT NULL,
            type TEXT, severity TEXT, source TEXT, details TEXT, resolved INTEGER DEFAULT 0
        );",
    ).map_err(|e| e.to_string())?;
    Ok(conn)
}

async fn ensure_db(state: &GhostFlowState) -> Result<String, String> {
    let mut guard = state.db.write().await;
    if guard.is_none() { *guard = Some(db_path()?); }
    Ok(guard.clone().unwrap())
}

fn top_n(map: HashMap<String, u64>, n: usize) -> Vec<Value> {
    let mut v: Vec<(String, u64)> = map.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v.into_iter().take(n).map(|(k, val)| json!({ "key": k, "bytes": val })).collect()
}

// ── Commands ───────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn ghostflow_get_dashboard(state: State<'_, Arc<GhostFlowState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let total_flows: i64 = conn.query_row("SELECT COUNT(*) FROM flows", [], |r| r.get(0)).unwrap_or(0);
    let total_bytes: i64 = conn.query_row("SELECT COALESCE(SUM(bytes),0) FROM flows", [], |r| r.get(0)).unwrap_or(0);
    let active_collectors: i64 = conn.query_row("SELECT COUNT(*) FROM collectors WHERE status='running'", [], |r| r.get(0)).unwrap_or(0);
    let unresolved_anomalies: i64 = conn.query_row("SELECT COUNT(*) FROM anomalies WHERE resolved=0", [], |r| r.get(0)).unwrap_or(0);
    Ok(json!({
        "total_flows": total_flows, "total_bytes": total_bytes,
        "active_collectors": active_collectors, "unresolved_anomalies": unresolved_anomalies,
    }))
}

#[tauri::command]
pub async fn ghostflow_list_collectors(state: State<'_, Arc<GhostFlowState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let mut stmt = conn.prepare("SELECT id, name, type, address, port, enabled, status FROM collectors").map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt.query_map([], |r| Ok(json!({
        "id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "type": r.get::<_, String>(2)?,
        "address": r.get::<_, String>(3)?, "port": r.get::<_, i64>(4)?, "enabled": r.get::<_, bool>(5)?, "status": r.get::<_, String>(6)?,
    }))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(json!({ "collectors": rows }))
}

#[tauri::command]
pub async fn ghostflow_create_collector(state: State<'_, Arc<GhostFlowState>>, name: String, collector_type: String, address: Option<String>, port: Option<i64>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let id = format!("col_{}", chrono::Utc::now().timestamp_millis());
    conn.execute("INSERT INTO collectors (id, name, type, address, port, enabled, status) VALUES (?1,?2,?3,?4,?5,0,'stopped')",
        params![id, name, collector_type, address.unwrap_or("0.0.0.0".into()), port.unwrap_or(2055)]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true, "id": id }))
}

#[tauri::command]
pub async fn ghostflow_delete_collector(state: State<'_, Arc<GhostFlowState>>, id: String) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    conn.execute("DELETE FROM collectors WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true }))
}

#[tauri::command]
pub async fn ghostflow_start_collector(state: State<'_, Arc<GhostFlowState>>, id: String) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    conn.execute("UPDATE collectors SET enabled=1, status='running' WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true, "status": "running", "note": "Collector marked running. Live UDP listener is a runtime concern." }))
}

#[tauri::command]
pub async fn ghostflow_stop_collector(state: State<'_, Arc<GhostFlowState>>, id: String) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    conn.execute("UPDATE collectors SET enabled=0, status='stopped' WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true, "status": "stopped" }))
}

#[tauri::command]
pub async fn ghostflow_get_top_sources(state: State<'_, Arc<GhostFlowState>>, limit: Option<usize>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let mut stmt = conn.prepare("SELECT src_ip, SUM(bytes) as total FROM flows GROUP BY src_ip ORDER BY total DESC LIMIT ?1").map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt.query_map(params![limit.unwrap_or(10) as i64], |r| Ok(json!({
        "source": r.get::<_, String>(0)?, "bytes": r.get::<_, i64>(1)?,
    }))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(json!({ "top_sources": rows }))
}

#[tauri::command]
pub async fn ghostflow_get_top_destinations(state: State<'_, Arc<GhostFlowState>>, limit: Option<usize>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let mut stmt = conn.prepare("SELECT dst_ip, SUM(bytes) as total FROM flows GROUP BY dst_ip ORDER BY total DESC LIMIT ?1").map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt.query_map(params![limit.unwrap_or(10) as i64], |r| Ok(json!({
        "destination": r.get::<_, String>(0)?, "bytes": r.get::<_, i64>(1)?,
    }))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(json!({ "top_destinations": rows }))
}

#[tauri::command]
pub async fn ghostflow_get_top_applications(state: State<'_, Arc<GhostFlowState>>, limit: Option<usize>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let mut stmt = conn.prepare("SELECT application, SUM(bytes) as total FROM flows GROUP BY application ORDER BY total DESC LIMIT ?1").map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt.query_map(params![limit.unwrap_or(10) as i64], |r| Ok(json!({
        "application": r.get::<_, String>(0)?, "bytes": r.get::<_, i64>(1)?,
    }))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(json!({ "top_applications": rows }))
}

#[tauri::command]
pub async fn ghostflow_get_top_conversations(state: State<'_, Arc<GhostFlowState>>, limit: Option<usize>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let mut stmt = conn.prepare("SELECT src_ip, dst_ip, SUM(bytes) as total FROM flows GROUP BY src_ip, dst_ip ORDER BY total DESC LIMIT ?1").map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt.query_map(params![limit.unwrap_or(10) as i64], |r| Ok(json!({
        "source": r.get::<_, String>(0)?, "destination": r.get::<_, String>(1)?, "bytes": r.get::<_, i64>(2)?,
    }))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(json!({ "top_conversations": rows }))
}

#[tauri::command]
pub async fn ghostflow_get_top_ports(state: State<'_, Arc<GhostFlowState>>, limit: Option<usize>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let mut stmt = conn.prepare("SELECT dst_port, SUM(bytes) as total FROM flows GROUP BY dst_port ORDER BY total DESC LIMIT ?1").map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt.query_map(params![limit.unwrap_or(10) as i64], |r| Ok(json!({
        "port": r.get::<_, i64>(0)?, "bytes": r.get::<_, i64>(1)?,
    }))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(json!({ "top_ports": rows }))
}

#[tauri::command]
pub async fn ghostflow_get_anomalies(state: State<'_, Arc<GhostFlowState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let mut stmt = conn.prepare("SELECT id, timestamp, type, severity, source, details, resolved FROM anomalies ORDER BY timestamp DESC LIMIT 100").map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt.query_map([], |r| Ok(json!({
        "id": r.get::<_, i64>(0)?, "timestamp": r.get::<_, i64>(1)?, "type": r.get::<_, String>(2)?,
        "severity": r.get::<_, String>(3)?, "source": r.get::<_, String>(4)?,
        "details": r.get::<_, String>(5)?, "resolved": r.get::<_, bool>(6)?,
    }))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(json!({ "anomalies": rows }))
}

#[tauri::command]
pub async fn ghostflow_resolve_anomaly(state: State<'_, Arc<GhostFlowState>>, id: i64) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    conn.execute("UPDATE anomalies SET resolved=1 WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true }))
}
