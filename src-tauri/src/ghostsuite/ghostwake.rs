//! GhostWake — Wake-on-LAN remote power management
//!
//! Sends UDP magic packets (6×0xFF + 16×MAC) to wake network devices. Device
//! inventory, groups, and wake history are persisted in SQLite under the app
//! data dir. Drives the `/ghostsuite/ghostwake` frontend.

use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::net::UdpSocket;
use std::sync::Arc;
use tauri::State;
use tokio::sync::RwLock;

#[derive(Default)]
pub struct GhostWakeState {
    pub db: RwLock<Option<String>>, // db path, lazily initialized
}

fn db_path() -> Result<String, String> {
    let dir = dirs::data_dir().ok_or_else(|| "No data dir".to_string())?;
    let d = dir.join("VERTEX");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d.join("ghostwake.db").to_string_lossy().into_owned())
}

fn connect(path: &str) -> Result<Connection, String> {
    let conn = Connection::open(path).map_err(|e| e.to_string())?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS devices (
            id TEXT PRIMARY KEY, name TEXT, mac TEXT NOT NULL, ip TEXT, port INTEGER DEFAULT 9,
            group_id TEXT, last_woken INTEGER, last_status TEXT
        );
        CREATE TABLE IF NOT EXISTS groups (
            id TEXT PRIMARY KEY, name TEXT NOT NULL, description TEXT
        );
        CREATE TABLE IF NOT EXISTS history (
            id INTEGER PRIMARY KEY AUTOINCREMENT, timestamp INTEGER NOT NULL,
            device_id TEXT, device_name TEXT, mac TEXT, success INTEGER, error TEXT
        );",
    ).map_err(|e| e.to_string())?;
    Ok(conn)
}

async fn ensure_db(state: &GhostWakeState) -> Result<String, String> {
    let mut guard = state.db.write().await;
    if guard.is_none() {
        *guard = Some(db_path()?);
    }
    Ok(guard.clone().unwrap())
}

fn parse_mac(mac: &str) -> Option<[u8; 6]> {
    let clean: String = mac.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if clean.len() != 12 { return None; }
    let mut out = [0u8; 6];
    for i in 0..6 {
        out[i] = u8::from_str_radix(&clean[i*2..i*2+2], 16).ok()?;
    }
    Some(out)
}

fn send_magic_packet(mac: &[u8; 6], ip: &str, port: u16) -> Result<(), String> {
    let mut packet = vec![0xFFu8; 6];
    packet.extend_from_slice(mac); // 16 repetitions
    packet.extend_from_slice(mac);
    packet.extend_from_slice(mac);
    packet.extend_from_slice(mac);
    packet.extend_from_slice(mac);
    packet.extend_from_slice(mac);
    packet.extend_from_slice(mac);
    packet.extend_from_slice(mac);
    packet.extend_from_slice(mac);
    packet.extend_from_slice(mac);
    packet.extend_from_slice(mac);
    packet.extend_from_slice(mac);
    packet.extend_from_slice(mac);
    packet.extend_from_slice(mac);
    packet.extend_from_slice(mac);
    packet.extend_from_slice(mac);

    let socket = UdpSocket::bind("0.0.0.0:0").map_err(|e| e.to_string())?;
    socket.set_broadcast(true).map_err(|e| e.to_string())?;
    let dest = format!("{}:{}", ip, port);
    socket.send_to(&packet, &dest).map_err(|e| e.to_string())?;
    Ok(())
}

// ── Commands ───────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn ghostwake_get_devices(state: State<'_, Arc<GhostWakeState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let mut stmt = conn.prepare("SELECT id, name, mac, ip, port, group_id, last_woken, last_status FROM devices ORDER BY name").map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt.query_map([], |r| Ok(json!({
        "id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "mac": r.get::<_, String>(2)?,
        "ip": r.get::<_, Option<String>>(3)?, "port": r.get::<_, i64>(4)?,
        "group_id": r.get::<_, Option<String>>(5)?, "last_woken": r.get::<_, Option<i64>>(6)?,
        "last_status": r.get::<_, Option<String>>(7)?,
    }))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(json!({ "devices": rows }))
}

#[tauri::command]
pub async fn ghostwake_add_device(state: State<'_, Arc<GhostWakeState>>, name: String, mac: String, ip: Option<String>, port: Option<u16>, group_id: Option<String>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let id = format!("wol_{}", chrono::Utc::now().timestamp_millis());
    conn.execute("INSERT INTO devices (id, name, mac, ip, port, group_id) VALUES (?1,?2,?3,?4,?5,?6)",
        params![id, name, mac, ip.unwrap_or("255.255.255.255".into()), port.unwrap_or(9), group_id]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true, "id": id }))
}

#[tauri::command]
pub async fn ghostwake_update_device(state: State<'_, Arc<GhostWakeState>>, id: String, name: String, mac: String, ip: Option<String>, port: Option<u16>, group_id: Option<String>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    conn.execute("UPDATE devices SET name=?2, mac=?3, ip=?4, port=?5, group_id=?6 WHERE id=?1",
        params![id, name, mac, ip, port, group_id]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true }))
}

#[tauri::command]
pub async fn ghostwake_delete_device(state: State<'_, Arc<GhostWakeState>>, id: String) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    conn.execute("DELETE FROM devices WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true }))
}

#[tauri::command]
pub async fn ghostwake_wake_device(state: State<'_, Arc<GhostWakeState>>, id: String) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let row = conn.query_row("SELECT name, mac, ip, port FROM devices WHERE id=?1", params![id], |r|
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, i64>(3)?))).map_err(|e| e.to_string())?;
    let (name, mac_str, ip, port) = row;
    let mac = parse_mac(&mac_str).ok_or_else(|| format!("Invalid MAC address: {}", mac_str))?;
    let now = chrono::Utc::now().timestamp_millis();
    let (success, err) = match send_magic_packet(&mac, &ip, port as u16) {
        Ok(_) => { let _ = conn.execute("UPDATE devices SET last_woken=?1, last_status='sent' WHERE id=?2", params![now, id]); (true, None) }
        Err(e) => { let _ = conn.execute("UPDATE devices SET last_status='failed' WHERE id=?1", params![id]); (false, Some(e)) }
    };
    let _ = conn.execute("INSERT INTO history (timestamp, device_id, device_name, mac, success, error) VALUES (?1,?2,?3,?4,?5,?6)",
        params![now, id, name, mac_str, success, err]);
    Ok(json!({ "success": success, "device": name, "error": err }))
}

#[tauri::command]
pub async fn ghostwake_wake_mac(state: State<'_, Arc<GhostWakeState>>, mac: String, ip: Option<String>, port: Option<u16>) -> Result<Value, String> {
    let parsed = parse_mac(&mac).ok_or_else(|| format!("Invalid MAC address: {}", mac))?;
    let dest_ip = ip.unwrap_or_else(|| "255.255.255.255".to_string());
    send_magic_packet(&parsed, &dest_ip, port.unwrap_or(9))?;
    Ok(json!({ "success": true, "mac": mac }))
}

#[tauri::command]
pub async fn ghostwake_wake_group(state: State<'_, Arc<GhostWakeState>>, group_id: String) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let mut stmt = conn.prepare("SELECT id FROM devices WHERE group_id=?1").map_err(|e| e.to_string())?;
    let ids: Vec<String> = stmt.query_map(params![group_id], |r| r.get::<_, String>(0)).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    drop(stmt);
    let mut results = Vec::new();
    for id in ids {
        // Re-resolve the device and wake it directly (avoid holding a guard across awaits).
        let res = wake_device_by_id(&path, &id)?;
        results.push(res);
    }
    Ok(json!({ "results": results, "count": results.len() }))
}

/// Core wake logic operating on a db path (no Tauri State, safe to call from anywhere).
fn wake_device_by_id(db_path: &str, id: &str) -> Result<Value, String> {
    let conn = connect(db_path)?;
    let row = conn.query_row("SELECT name, mac, ip, port FROM devices WHERE id=?1", params![id], |r|
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, i64>(3)?))).map_err(|e| e.to_string())?;
    let (name, mac_str, ip, port) = row;
    let mac = parse_mac(&mac_str).ok_or_else(|| format!("Invalid MAC address: {}", mac_str))?;
    let now = chrono::Utc::now().timestamp_millis();
    let (success, err) = match send_magic_packet(&mac, &ip, port as u16) {
        Ok(_) => { let _ = conn.execute("UPDATE devices SET last_woken=?1, last_status='sent' WHERE id=?2", params![now, id]); (true, None) }
        Err(e) => { let _ = conn.execute("UPDATE devices SET last_status='failed' WHERE id=?1", params![id]); (false, Some(e)) }
    };
    let _ = conn.execute("INSERT INTO history (timestamp, device_id, device_name, mac, success, error) VALUES (?1,?2,?3,?4,?5,?6)",
        params![now, id, name, mac_str, success, err]);
    Ok(json!({ "success": success, "device": name, "error": err }))
}

#[tauri::command]
pub async fn ghostwake_get_groups(state: State<'_, Arc<GhostWakeState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let mut stmt = conn.prepare("SELECT id, name, description FROM groups ORDER BY name").map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt.query_map([], |r| Ok(json!({"id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "description": r.get::<_, Option<String>>(2)?}))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(json!({ "groups": rows }))
}

#[tauri::command]
pub async fn ghostwake_add_group(state: State<'_, Arc<GhostWakeState>>, name: String, description: Option<String>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let id = format!("grp_{}", chrono::Utc::now().timestamp_millis());
    conn.execute("INSERT INTO groups (id, name, description) VALUES (?1,?2,?3)", params![id, name, description]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true, "id": id }))
}

#[tauri::command]
pub async fn ghostwake_delete_group(state: State<'_, Arc<GhostWakeState>>, id: String) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    conn.execute("DELETE FROM groups WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true }))
}

#[tauri::command]
pub async fn ghostwake_get_history(state: State<'_, Arc<GhostWakeState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let mut stmt = conn.prepare("SELECT id, timestamp, device_id, device_name, mac, success, error FROM history ORDER BY timestamp DESC LIMIT 200").map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt.query_map([], |r| Ok(json!({
        "id": r.get::<_, i64>(0)?, "timestamp": r.get::<_, i64>(1)?, "device_id": r.get::<_, String>(2)?,
        "device_name": r.get::<_, String>(3)?, "mac": r.get::<_, String>(4)?, "success": r.get::<_, bool>(5)?, "error": r.get::<_, Option<String>>(6)?,
    }))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(json!({ "history": rows }))
}

#[tauri::command]
pub async fn ghostwake_clear_history(state: State<'_, Arc<GhostWakeState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    conn.execute("DELETE FROM history", []).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true }))
}

#[tauri::command]
pub async fn ghostwake_check_all_status(state: State<'_, Arc<GhostWakeState>>) -> Result<Value, String> {
    // Lightweight status: returns device inventory with last-known status.
    ghostwake_get_devices(state).await
}
