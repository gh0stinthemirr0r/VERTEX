//! GhostIPAM — IP Address Management
//!
//! Manages subnets, VLANs, IP addresses, devices, racks, and locations in a
//! SQLite store. Provides allocation (find next available IP within a subnet)
//! and a subnet tree view. Drives the `/ghostsuite/ghostipam` frontend.

use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::net::Ipv4Addr;
use std::sync::Arc;
use tauri::State;
use tokio::sync::RwLock;

#[derive(Default)]
pub struct GhostIpamState {
    pub db: RwLock<Option<String>>,
}

fn db_path() -> Result<String, String> {
    let dir = dirs::data_dir().ok_or_else(|| "No data dir".to_string())?;
    let d = dir.join("VERTEX");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d.join("ghostipam.db").to_string_lossy().into_owned())
}

fn connect(path: &str) -> Result<Connection, String> {
    let conn = Connection::open(path).map_err(|e| e.to_string())?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS subnets (
            id TEXT PRIMARY KEY, name TEXT, cidr TEXT NOT NULL, vlan_id TEXT,
            location_id TEXT, description TEXT, created_at INTEGER
        );
        CREATE TABLE IF NOT EXISTS vlans (
            id TEXT PRIMARY KEY, vlan_id INTEGER NOT NULL, name TEXT NOT NULL,
            description TEXT, location_id TEXT
        );
        CREATE TABLE IF NOT EXISTS ip_addresses (
            id TEXT PRIMARY KEY, address TEXT NOT NULL UNIQUE, subnet_id TEXT,
            status TEXT DEFAULT 'available', hostname TEXT, device_id TEXT,
            mac TEXT, description TEXT, reserved INTEGER DEFAULT 0, assigned_at INTEGER
        );
        CREATE TABLE IF NOT EXISTS devices (
            id TEXT PRIMARY KEY, name TEXT NOT NULL, hostname TEXT, type TEXT,
            ip_address TEXT, location_id TEXT, rack_id TEXT, description TEXT
        );
        CREATE TABLE IF NOT EXISTS racks (
            id TEXT PRIMARY KEY, name TEXT NOT NULL, location_id TEXT, units INTEGER DEFAULT 42,
            description TEXT
        );
        CREATE TABLE IF NOT EXISTS locations (
            id TEXT PRIMARY KEY, name TEXT NOT NULL, parent_id TEXT, address TEXT, description TEXT
        );",
    ).map_err(|e| e.to_string())?;
    Ok(conn)
}

async fn ensure_db(state: &GhostIpamState) -> Result<String, String> {
    let mut guard = state.db.write().await;
    if guard.is_none() { *guard = Some(db_path()?); }
    Ok(guard.clone().unwrap())
}

// ── Stats ──────────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn ghostipam_get_stats(state: State<'_, Arc<GhostIpamState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let count = |table: &str| -> i64 {
        conn.query_row(&format!("SELECT COUNT(*) FROM {}", table), [], |r| r.get(0)).unwrap_or(0)
    };
    Ok(json!({
        "subnets": count("subnets"), "vlans": count("vlans"),
        "ip_addresses": count("ip_addresses"), "devices": count("devices"),
        "racks": count("racks"), "locations": count("locations"),
        "available_ips": count_filter(&conn, "ip_addresses", "status = 'available'"),
        "assigned_ips": count_filter(&conn, "ip_addresses", "status = 'assigned'"),
        "reserved_ips": count_filter(&conn, "ip_addresses", "reserved = 1"),
    }))
}

fn count_filter(conn: &Connection, table: &str, cond: &str) -> i64 {
    conn.query_row(&format!("SELECT COUNT(*) FROM {} WHERE {}", table, cond), [], |r| r.get(0)).unwrap_or(0)
}

// ── Subnets ────────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn ghostipam_get_subnet_tree(state: State<'_, Arc<GhostIpamState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let mut stmt = conn.prepare("SELECT id, name, cidr, vlan_id, location_id, description FROM subnets ORDER BY cidr").map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt.query_map([], |r| Ok(json!({
        "id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "cidr": r.get::<_, String>(2)?,
        "vlan_id": r.get::<_, Option<String>>(3)?, "location_id": r.get::<_, Option<String>>(4)?,
        "description": r.get::<_, Option<String>>(5)?,
    }))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(json!({ "subnets": rows }))
}

#[tauri::command]
pub async fn ghostipam_create_subnet(state: State<'_, Arc<GhostIpamState>>, name: String, cidr: String, vlan_id: Option<String>, location_id: Option<String>, description: Option<String>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let id = format!("subnet_{}", chrono::Utc::now().timestamp_millis());
    conn.execute("INSERT INTO subnets (id, name, cidr, vlan_id, location_id, description, created_at) VALUES (?1,?2,?3,?4,?5,?6,?7)",
        params![id, name, cidr, vlan_id, location_id, description, chrono::Utc::now().timestamp_millis()]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true, "id": id }))
}

#[tauri::command]
pub async fn ghostipam_delete_subnet(state: State<'_, Arc<GhostIpamState>>, id: String) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    conn.execute("DELETE FROM subnets WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM ip_addresses WHERE subnet_id=?1", params![id]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true }))
}

// ── IP allocation ──────────────────────────────────────────────────────────

#[tauri::command]
pub async fn ghostipam_find_next_available_ip(state: State<'_, Arc<GhostIpamState>>, subnet_id: String) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let cidr: String = conn.query_row("SELECT cidr FROM subnets WHERE id=?1", params![subnet_id], |r| r.get(0)).map_err(|_| "Subnet not found".to_string())?;

    // Parse the CIDR and walk hosts.
    let (network, prefix) = cidr.split_once('/').ok_or("Invalid CIDR")?;
    let prefix: u8 = prefix.parse().unwrap_or(24);
    let base: u32 = network.parse::<Ipv4Addr>().map(|a| u32::from(a)).map_err(|_| "Invalid network")?;
    let host_bits = 32 - prefix;
    let count = if host_bits >= 32 { 1000 } else { (1u64 << host_bits).min(1000) as u32 };

    for offset in 1..count {
        let candidate = Ipv4Addr::from(base + offset).to_string();
        let taken: bool = conn.query_row("SELECT 1 FROM ip_addresses WHERE address=?1", params![candidate], |_| Ok(true)).unwrap_or(false);
        if !taken {
            return Ok(json!({ "ip": candidate, "subnet_id": subnet_id }));
        }
    }
    Err("No available IPs in subnet".to_string())
}

#[tauri::command]
pub async fn ghostipam_create_ip_address(state: State<'_, Arc<GhostIpamState>>, address: String, subnet_id: Option<String>, hostname: Option<String>, status: Option<String>, description: Option<String>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let id = format!("ip_{}", chrono::Utc::now().timestamp_millis());
    conn.execute("INSERT INTO ip_addresses (id, address, subnet_id, status, hostname, description, assigned_at) VALUES (?1,?2,?3,?4,?5,?6,?7)",
        params![id, address, subnet_id, status.unwrap_or("assigned".into()), hostname, description, chrono::Utc::now().timestamp_millis()]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true, "id": id }))
}

#[tauri::command]
pub async fn ghostipam_delete_ip_address(state: State<'_, Arc<GhostIpamState>>, id: String) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    conn.execute("DELETE FROM ip_addresses WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true }))
}

// ── VLANs ──────────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn ghostipam_create_vlan(state: State<'_, Arc<GhostIpamState>>, vlan_id: i64, name: String, description: Option<String>, location_id: Option<String>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let id = format!("vlan_{}", vlan_id);
    conn.execute("INSERT OR REPLACE INTO vlans (id, vlan_id, name, description, location_id) VALUES (?1,?2,?3,?4,?5)",
        params![id, vlan_id, name, description, location_id]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true, "id": id }))
}

#[tauri::command]
pub async fn ghostipam_delete_vlan(state: State<'_, Arc<GhostIpamState>>, id: String) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    conn.execute("DELETE FROM vlans WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true }))
}

// ── Devices ────────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn ghostipam_create_device(state: State<'_, Arc<GhostIpamState>>, name: String, hostname: Option<String>, device_type: Option<String>, ip_address: Option<String>, location_id: Option<String>, rack_id: Option<String>, description: Option<String>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let id = format!("dev_{}", chrono::Utc::now().timestamp_millis());
    conn.execute("INSERT INTO devices (id, name, hostname, type, ip_address, location_id, rack_id, description) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
        params![id, name, hostname, device_type, ip_address, location_id, rack_id, description]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true, "id": id }))
}

#[tauri::command]
pub async fn ghostipam_delete_device(state: State<'_, Arc<GhostIpamState>>, id: String) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    conn.execute("DELETE FROM devices WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true }))
}

// ── Racks ──────────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn ghostipam_create_rack(state: State<'_, Arc<GhostIpamState>>, name: String, location_id: Option<String>, units: Option<i64>, description: Option<String>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let id = format!("rack_{}", chrono::Utc::now().timestamp_millis());
    conn.execute("INSERT INTO racks (id, name, location_id, units, description) VALUES (?1,?2,?3,?4,?5)",
        params![id, name, location_id, units.unwrap_or(42), description]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true, "id": id }))
}

#[tauri::command]
pub async fn ghostipam_delete_rack(state: State<'_, Arc<GhostIpamState>>, id: String) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    conn.execute("DELETE FROM racks WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true }))
}

// ── Locations ──────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn ghostipam_create_location(state: State<'_, Arc<GhostIpamState>>, name: String, parent_id: Option<String>, address: Option<String>, description: Option<String>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let id = format!("loc_{}", chrono::Utc::now().timestamp_millis());
    conn.execute("INSERT INTO locations (id, name, parent_id, address, description) VALUES (?1,?2,?3,?4,?5)",
        params![id, name, parent_id, address, description]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true, "id": id }))
}

#[tauri::command]
pub async fn ghostipam_delete_location(state: State<'_, Arc<GhostIpamState>>, id: String) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    conn.execute("DELETE FROM locations WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true }))
}

// ── Read side ──────────────────────────────────────────────────────────────
//
// The frontend (`src/lib/api/ghostsuite.ts`) binds these to `IpamSubnet`,
// `IpamVlan`, `IpamIpAddress`, `IpamDevice`, `IpamRack`, and `IpamLocation`,
// whose field names do not all match the SQLite column names — the queries
// below alias the columns to the shapes the UI expects. Each returns a bare
// array, matching the `Promise<T[]>` signatures on the TS side.
//
// Without these, GhostIPAM could write records but never display them
// (docs/06 A3.2).

#[tauri::command]
pub async fn ghostipam_list_subnets(state: State<'_, Arc<GhostIpamState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let mut stmt = conn
        .prepare("SELECT id, cidr, name, description, vlan_id, location_id FROM subnets ORDER BY cidr")
        .map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt
        .query_map([], |r| {
            Ok(json!({
                "id": r.get::<_, String>(0)?,
                "network": r.get::<_, String>(1)?,
                "name": r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                "description": r.get::<_, Option<String>>(3)?.unwrap_or_default(),
                "vlan_id": r.get::<_, Option<String>>(4)?,
                "location_id": r.get::<_, Option<String>>(5)?,
                // Not modelled in the schema yet; the UI expects the keys present.
                "gateway": "",
                "status": "active",
                "role": "",
            }))
        })
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();
    Ok(Value::Array(rows))
}

#[tauri::command]
pub async fn ghostipam_list_vlans(state: State<'_, Arc<GhostIpamState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let mut stmt = conn
        .prepare("SELECT id, vlan_id, name, description, location_id FROM vlans ORDER BY vlan_id")
        .map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt
        .query_map([], |r| {
            Ok(json!({
                "id": r.get::<_, String>(0)?,
                "vid": r.get::<_, i64>(1)?,
                "name": r.get::<_, String>(2)?,
                "description": r.get::<_, Option<String>>(3)?.unwrap_or_default(),
                "location_id": r.get::<_, Option<String>>(4)?,
                "status": "active",
            }))
        })
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();
    Ok(Value::Array(rows))
}

#[tauri::command]
pub async fn ghostipam_list_ips(
    state: State<'_, Arc<GhostIpamState>>,
    subnet_id: Option<String>,
) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let base = "SELECT id, address, subnet_id, status, hostname, description, device_id, mac, reserved FROM ip_addresses";
    let map_row = |r: &rusqlite::Row<'_>| -> rusqlite::Result<Value> {
        Ok(json!({
            "id": r.get::<_, String>(0)?,
            "address": r.get::<_, String>(1)?,
            "subnet_id": r.get::<_, Option<String>>(2)?.unwrap_or_default(),
            "status": r.get::<_, Option<String>>(3)?.unwrap_or_else(|| "available".into()),
            "dns_name": r.get::<_, Option<String>>(4)?.unwrap_or_default(),
            "description": r.get::<_, Option<String>>(5)?.unwrap_or_default(),
            "device_id": r.get::<_, Option<String>>(6)?,
            "mac": r.get::<_, Option<String>>(7)?,
            "reserved": r.get::<_, Option<i64>>(8)?.unwrap_or(0) != 0,
            "owner": "",
        }))
    };
    // `stmt` must outlive the iterator borrowed from it, so bind it before
    // collecting rather than returning the collection out of a match arm.
    let sql = match &subnet_id {
        Some(_) => format!("{} WHERE subnet_id = ?1 ORDER BY address", base),
        None => format!("{} ORDER BY address", base),
    };
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let rows: Vec<Value> = match &subnet_id {
        Some(sid) => stmt
            .query_map(params![sid], map_row)
            .map_err(|e| e.to_string())?
            .filter_map(|r| r.ok())
            .collect(),
        None => stmt
            .query_map([], map_row)
            .map_err(|e| e.to_string())?
            .filter_map(|r| r.ok())
            .collect(),
    };
    Ok(Value::Array(rows))
}

#[tauri::command]
pub async fn ghostipam_list_devices(state: State<'_, Arc<GhostIpamState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let mut stmt = conn
        .prepare("SELECT id, name, hostname, type, ip_address, location_id, rack_id, description FROM devices ORDER BY name")
        .map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt
        .query_map([], |r| {
            Ok(json!({
                "id": r.get::<_, String>(0)?,
                "name": r.get::<_, String>(1)?,
                "hostname": r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                "device_type": r.get::<_, Option<String>>(3)?.unwrap_or_default(),
                "primary_ip4": r.get::<_, Option<String>>(4)?.unwrap_or_default(),
                "location_id": r.get::<_, Option<String>>(5)?,
                "rack_id": r.get::<_, Option<String>>(6)?,
                "description": r.get::<_, Option<String>>(7)?.unwrap_or_default(),
                "role": "",
                "manufacturer": "",
                "model": "",
                "serial_number": "",
                "status": "active",
            }))
        })
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();
    Ok(Value::Array(rows))
}

#[tauri::command]
pub async fn ghostipam_list_racks(state: State<'_, Arc<GhostIpamState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let mut stmt = conn
        .prepare("SELECT id, name, location_id, units, description FROM racks ORDER BY name")
        .map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt
        .query_map([], |r| {
            Ok(json!({
                "id": r.get::<_, String>(0)?,
                "name": r.get::<_, String>(1)?,
                "location_id": r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                "height": r.get::<_, Option<i64>>(3)?.unwrap_or(42),
                "description": r.get::<_, Option<String>>(4)?.unwrap_or_default(),
                "status": "active",
                "role": "",
            }))
        })
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();
    Ok(Value::Array(rows))
}

#[tauri::command]
pub async fn ghostipam_list_locations(state: State<'_, Arc<GhostIpamState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let mut stmt = conn
        .prepare("SELECT id, name, parent_id, address, description FROM locations ORDER BY name")
        .map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt
        .query_map([], |r| {
            Ok(json!({
                "id": r.get::<_, String>(0)?,
                "name": r.get::<_, String>(1)?,
                "parent_id": r.get::<_, Option<String>>(2)?,
                "address": r.get::<_, Option<String>>(3)?.unwrap_or_default(),
                "description": r.get::<_, Option<String>>(4)?.unwrap_or_default(),
                "code": "",
                "location_type": "site",
            }))
        })
        .map_err(|e| e.to_string())?
        .filter_map(|r| r.ok())
        .collect();
    Ok(Value::Array(rows))
}
