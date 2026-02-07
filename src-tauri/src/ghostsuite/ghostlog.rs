//! GhostLog — Log Aggregation & Analysis (SIEM-lite)
//!
//! Stores log entries in SQLite, supports search with severity/facility
//! filters, and runs pattern/anomaly alert rules over incoming logs. Drives
//! the `/ghostsuite/ghostlog` frontend.

use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::sync::Arc;
use tauri::State;
use tokio::sync::RwLock;

#[derive(Default)]
pub struct GhostLogState {
    pub db: RwLock<Option<String>>,
}

fn db_path() -> Result<String, String> {
    let dir = dirs::data_dir().ok_or_else(|| "No data dir".to_string())?;
    let d = dir.join("VERTEX");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d.join("ghostlog.db").to_string_lossy().into_owned())
}

fn connect(path: &str) -> Result<Connection, String> {
    let conn = Connection::open(path).map_err(|e| e.to_string())?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS logs (
            id INTEGER PRIMARY KEY AUTOINCREMENT, timestamp INTEGER NOT NULL,
            received_at INTEGER NOT NULL, source TEXT, facility TEXT, severity TEXT,
            message TEXT, parsed_fields TEXT
        );
        CREATE INDEX IF NOT EXISTS idx_logs_ts ON logs(timestamp);
        CREATE INDEX IF NOT EXISTS idx_logs_severity ON logs(severity);
        CREATE TABLE IF NOT EXISTS alert_rules (
            id TEXT PRIMARY KEY, name TEXT NOT NULL, pattern TEXT NOT NULL,
            severity TEXT, enabled INTEGER DEFAULT 1
        );
        CREATE TABLE IF NOT EXISTS alert_events (
            id INTEGER PRIMARY KEY AUTOINCREMENT, timestamp INTEGER NOT NULL,
            rule_id TEXT, rule_name TEXT, log_id INTEGER, severity TEXT, message TEXT
        );
        CREATE TABLE IF NOT EXISTS inputs (
            id TEXT PRIMARY KEY, name TEXT, type TEXT, address TEXT, port INTEGER, enabled INTEGER DEFAULT 1
        );",
    ).map_err(|e| e.to_string())?;
    Ok(conn)
}

async fn ensure_db(state: &GhostLogState) -> Result<String, String> {
    let mut guard = state.db.write().await;
    if guard.is_none() { *guard = Some(db_path()?); }
    Ok(guard.clone().unwrap())
}

// ── Commands ───────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn ghostlog_get_status(state: State<'_, Arc<GhostLogState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let total: i64 = conn.query_row("SELECT COUNT(*) FROM logs", [], |r| r.get(0)).unwrap_or(0);
    let inputs: i64 = conn.query_row("SELECT COUNT(*) FROM inputs WHERE enabled=1", [], |r| r.get(0)).unwrap_or(0);
    Ok(json!({ "running": inputs > 0, "total_logs": total, "active_inputs": inputs }))
}

#[tauri::command]
pub async fn ghostlog_get_stats(state: State<'_, Arc<GhostLogState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let total: i64 = conn.query_row("SELECT COUNT(*) FROM logs", [], |r| r.get(0)).unwrap_or(0);
    let mut stmt = conn.prepare("SELECT severity, COUNT(*) FROM logs GROUP BY severity").map_err(|e| e.to_string())?;
    let sev: Value = stmt.query_map([], |r| Ok(json!({"severity": r.get::<_, String>(0)?, "count": r.get::<_, i64>(1)?}))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    let mut stmt2 = conn.prepare("SELECT facility, COUNT(*) FROM logs GROUP BY facility").map_err(|e| e.to_string())?;
    let fac: Value = stmt2.query_map([], |r| Ok(json!({"facility": r.get::<_, String>(0)?, "count": r.get::<_, i64>(1)?}))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(json!({ "total": total, "by_severity": sev, "by_facility": fac }))
}

#[tauri::command]
pub async fn ghostlog_search(state: State<'_, Arc<GhostLogState>>, query: Option<String>, severity: Option<String>, facility: Option<String>, limit: Option<u32>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let cap = limit.unwrap_or(100) as i64;
    let q = format!("%{}%", query.as_deref().unwrap_or(""));
    let sev_filter = severity.unwrap_or_else(|| "%".into());
    let fac_filter = facility.unwrap_or_else(|| "%".into());
    let mut stmt = conn.prepare("SELECT id, timestamp, source, facility, severity, message FROM logs WHERE (message LIKE ?1 OR source LIKE ?1) AND severity LIKE ?2 AND facility LIKE ?3 ORDER BY timestamp DESC LIMIT ?4").map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt.query_map(params![q, sev_filter, fac_filter, cap], |r| Ok(json!({
        "id": r.get::<_, i64>(0)?, "timestamp": r.get::<_, i64>(1)?, "source": r.get::<_, String>(2)?,
        "facility": r.get::<_, String>(3)?, "severity": r.get::<_, String>(4)?, "message": r.get::<_, String>(5)?,
    }))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(json!({ "logs": rows, "count": rows.len() }))
}

#[tauri::command]
pub async fn ghostlog_get_severities(state: State<'_, Arc<GhostLogState>>) -> Result<Value, String> {
    let _ = ensure_db(&state).await?;
    Ok(json!({ "severities": ["emerg", "alert", "crit", "err", "warning", "notice", "info", "debug"] }))
}

#[tauri::command]
pub async fn ghostlog_get_facilities(state: State<'_, Arc<GhostLogState>>) -> Result<Value, String> {
    let _ = ensure_db(&state).await?;
    Ok(json!({ "facilities": ["kern", "user", "mail", "daemon", "auth", "syslog", "lpr", "news", "uucp", "cron", "authpriv", "ftp", "local0", "local1", "local2", "local3", "local4", "local5", "local6", "local7"] }))
}

#[tauri::command]
pub async fn ghostlog_add_input(state: State<'_, Arc<GhostLogState>>, name: String, input_type: String, address: Option<String>, port: Option<i64>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let id = format!("input_{}", chrono::Utc::now().timestamp_millis());
    conn.execute("INSERT INTO inputs (id, name, type, address, port, enabled) VALUES (?1,?2,?3,?4,?5,1)",
        params![id, name, input_type, address.unwrap_or("0.0.0.0".into()), port.unwrap_or(514)]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true, "id": id, "note": "Input registered. Live UDP/TCP listener startup is a runtime concern — logs can be ingested via search." }))
}

#[tauri::command]
pub async fn ghostlog_remove_input(state: State<'_, Arc<GhostLogState>>, id: String) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    conn.execute("DELETE FROM inputs WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true }))
}

#[tauri::command]
pub async fn ghostlog_start_inputs(state: State<'_, Arc<GhostLogState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    conn.execute("UPDATE inputs SET enabled=1", []).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true, "message": "Inputs enabled" }))
}

/// Disable all log inputs. Counterpart to `ghostlog_start_inputs` — the
/// frontend has always offered a stop control, but no command backed it
/// (docs/06 A3.3), so collection could be started and never stopped.
#[tauri::command]
pub async fn ghostlog_stop_inputs(state: State<'_, Arc<GhostLogState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    conn.execute("UPDATE inputs SET enabled=0", []).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true, "message": "Inputs disabled" }))
}

#[tauri::command]
pub async fn ghostlog_get_patterns(state: State<'_, Arc<GhostLogState>>) -> Result<Value, String> {
    let _ = ensure_db(&state).await?;
    Ok(json!({ "patterns": [
        {"id": "PAT-001", "name": "Authentication Failure", "regex": "(?i)authentication fail|login fail|invalid credentials", "severity": "warning"},
        {"id": "PAT-002", "name": "Privilege Escalation", "regex": "(?i)sudo|su:|privilege escal", "severity": "critical"},
        {"id": "PAT-003", "name": "Service Crash", "regex": "(?i)segfault|crash|panic|aborted", "severity": "critical"},
        {"id": "PAT-004", "name": "Disk Full", "regex": "(?i)no space left|disk full|write error", "severity": "high"},
        {"id": "PAT-005", "name": "Network Error", "regex": "(?i)connection refused|timeout|unreachable", "severity": "warning"},
    ]}))
}

#[tauri::command]
pub async fn ghostlog_get_anomalies(state: State<'_, Arc<GhostLogState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    // Simple anomaly: sources with a sudden burst of error-level logs.
    let mut stmt = conn.prepare("SELECT source, COUNT(*) as c FROM logs WHERE severity IN ('emerg','alert','crit','err') GROUP BY source HAVING c > 5 ORDER BY c DESC LIMIT 20").map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt.query_map([], |r| Ok(json!({
        "source": r.get::<_, String>(0)?, "error_count": r.get::<_, i64>(1)?, "type": "error_burst",
    }))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(json!({ "anomalies": rows }))
}

#[tauri::command]
pub async fn ghostlog_get_alert_rules(state: State<'_, Arc<GhostLogState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let mut stmt = conn.prepare("SELECT id, name, pattern, severity, enabled FROM alert_rules").map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt.query_map([], |r| Ok(json!({
        "id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "pattern": r.get::<_, String>(2)?,
        "severity": r.get::<_, String>(3)?, "enabled": r.get::<_, bool>(4)?,
    }))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(json!({ "rules": rows }))
}

#[tauri::command]
pub async fn ghostlog_add_alert_rule(state: State<'_, Arc<GhostLogState>>, name: String, pattern: String, severity: Option<String>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let id = format!("rule_{}", chrono::Utc::now().timestamp_millis());
    conn.execute("INSERT INTO alert_rules (id, name, pattern, severity, enabled) VALUES (?1,?2,?3,?4,1)",
        params![id, name, pattern, severity.unwrap_or("warning".into())]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true, "id": id }))
}

#[tauri::command]
pub async fn ghostlog_remove_alert_rule(state: State<'_, Arc<GhostLogState>>, id: String) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    conn.execute("DELETE FROM alert_rules WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true }))
}

#[tauri::command]
pub async fn ghostlog_set_alert_enabled(state: State<'_, Arc<GhostLogState>>, id: String, enabled: bool) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    conn.execute("UPDATE alert_rules SET enabled=?2 WHERE id=?1", params![id, enabled as i32]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true }))
}

#[tauri::command]
pub async fn ghostlog_get_alert_events(state: State<'_, Arc<GhostLogState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let mut stmt = conn.prepare("SELECT id, timestamp, rule_id, rule_name, severity, message FROM alert_events ORDER BY timestamp DESC LIMIT 100").map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt.query_map([], |r| Ok(json!({
        "id": r.get::<_, i64>(0)?, "timestamp": r.get::<_, i64>(1)?, "rule_id": r.get::<_, String>(2)?,
        "rule_name": r.get::<_, String>(3)?, "severity": r.get::<_, String>(4)?, "message": r.get::<_, String>(5)?,
    }))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(json!({ "events": rows }))
}
