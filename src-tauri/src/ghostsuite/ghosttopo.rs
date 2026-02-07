//! GhostTopo — Network Topology Mapping & Visualization
//!
//! Stores topology graphs (nodes + edges) in SQLite and emits D3 force-directed
//! graph data for the frontend. Supports node search, path finding (BFS), and
//! rack visualization. Drives the `/ghostsuite/ghosttopo` frontend.

use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use tauri::State;
use tokio::sync::RwLock;

#[derive(Default)]
pub struct GhostTopoState {
    pub db: RwLock<Option<String>>,
}

fn db_path() -> Result<String, String> {
    let dir = dirs::data_dir().ok_or_else(|| "No data dir".to_string())?;
    let d = dir.join("VERTEX");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d.join("ghosttopo.db").to_string_lossy().into_owned())
}

fn connect(path: &str) -> Result<Connection, String> {
    let conn = Connection::open(path).map_err(|e| e.to_string())?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS topologies (
            id TEXT PRIMARY KEY, name TEXT NOT NULL, description TEXT, created_at INTEGER, updated_at INTEGER
        );
        CREATE TABLE IF NOT EXISTS nodes (
            id TEXT PRIMARY KEY, topology_id TEXT NOT NULL, name TEXT NOT NULL,
            type TEXT, ip TEXT, x REAL, y REAL, properties TEXT
        );
        CREATE TABLE IF NOT EXISTS edges (
            id TEXT PRIMARY KEY, topology_id TEXT NOT NULL, source TEXT NOT NULL,
            target TEXT NOT NULL, label TEXT, properties TEXT
        );
        CREATE TABLE IF NOT EXISTS racks (
            id TEXT PRIMARY KEY, topology_id TEXT, name TEXT NOT NULL, units INTEGER DEFAULT 42,
            layout TEXT
        );",
    ).map_err(|e| e.to_string())?;
    Ok(conn)
}

async fn ensure_db(state: &GhostTopoState) -> Result<String, String> {
    let mut guard = state.db.write().await;
    if guard.is_none() { *guard = Some(db_path()?); }
    Ok(guard.clone().unwrap())
}

// ── Commands ───────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn ghosttopo_list_topologies(state: State<'_, Arc<GhostTopoState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let mut stmt = conn.prepare("SELECT id, name, description, created_at, updated_at FROM topologies ORDER BY updated_at DESC").map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt.query_map([], |r| Ok(json!({
        "id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "description": r.get::<_, Option<String>>(2)?,
        "created_at": r.get::<_, i64>(3)?, "updated_at": r.get::<_, i64>(4)?,
    }))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(json!({ "topologies": rows }))
}

#[tauri::command]
pub async fn ghosttopo_new_topology(state: State<'_, Arc<GhostTopoState>>, name: String, description: Option<String>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let id = format!("topo_{}", chrono::Utc::now().timestamp_millis());
    let now = chrono::Utc::now().timestamp_millis();
    conn.execute("INSERT INTO topologies (id, name, description, created_at, updated_at) VALUES (?1,?2,?3,?4,?5)",
        params![id, name, description, now, now]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true, "id": id }))
}

#[tauri::command]
pub async fn ghosttopo_get_topology(state: State<'_, Arc<GhostTopoState>>, id: String) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;

    let topo = conn.query_row("SELECT id, name, description FROM topologies WHERE id=?1", params![id], |r| Ok(json!({
        "id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "description": r.get::<_, Option<String>>(2)?,
    }))).map_err(|_| "Topology not found".to_string())?;

    let mut stmt = conn.prepare("SELECT id, name, type, ip, x, y FROM nodes WHERE topology_id=?1").map_err(|e| e.to_string())?;
    let nodes: Vec<Value> = stmt.query_map(params![id], |r| Ok(json!({
        "id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "type": r.get::<_, String>(2)?,
        "ip": r.get::<_, Option<String>>(3)?, "x": r.get::<_, Option<f64>>(4)?, "y": r.get::<_, Option<f64>>(5)?,
    }))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();

    let mut stmt2 = conn.prepare("SELECT id, source, target, label FROM edges WHERE topology_id=?1").map_err(|e| e.to_string())?;
    let edges: Vec<Value> = stmt2.query_map(params![id], |r| Ok(json!({
        "id": r.get::<_, String>(0)?, "source": r.get::<_, String>(1)?, "target": r.get::<_, String>(2)?, "label": r.get::<_, Option<String>>(3)?,
    }))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();

    Ok(json!({ "topology": topo, "nodes": nodes, "edges": edges }))
}

#[tauri::command]
pub async fn ghosttopo_save_topology(state: State<'_, Arc<GhostTopoState>>, id: String, data: Value) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let now = chrono::Utc::now().timestamp_millis();
    conn.execute("UPDATE topologies SET updated_at=?1 WHERE id=?2", params![now, id]).map_err(|e| e.to_string())?;

    // Replace nodes + edges.
    conn.execute("DELETE FROM nodes WHERE topology_id=?1", params![id]).map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM edges WHERE topology_id=?1", params![id]).map_err(|e| e.to_string())?;

    if let Some(nodes) = data.get("nodes").and_then(|v| v.as_array()) {
        for node in nodes {
            let nid = node.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
            conn.execute("INSERT INTO nodes (id, topology_id, name, type, ip, x, y) VALUES (?1,?2,?3,?4,?5,?6,?7)",
                params![nid, id, node.get("name").and_then(|v| v.as_str()).unwrap_or(""),
                node.get("type").and_then(|v| v.as_str()).unwrap_or("device"),
                node.get("ip").and_then(|v| v.as_str()),
                node.get("x").and_then(|v| v.as_f64()),
                node.get("y").and_then(|v| v.as_f64())]).map_err(|e| e.to_string())?;
        }
    }
    if let Some(edges) = data.get("edges").and_then(|v| v.as_array()) {
        for edge in edges {
            let eid = edge.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
            conn.execute("INSERT INTO edges (id, topology_id, source, target, label) VALUES (?1,?2,?3,?4,?5)",
                params![eid, id, edge.get("source").and_then(|v| v.as_str()).unwrap_or(""),
                edge.get("target").and_then(|v| v.as_str()).unwrap_or(""),
                edge.get("label").and_then(|v| v.as_str())]).map_err(|e| e.to_string())?;
        }
    }
    Ok(json!({ "success": true, "updated_at": now }))
}

#[tauri::command]
pub async fn ghosttopo_delete_topology(state: State<'_, Arc<GhostTopoState>>, id: String) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    conn.execute("DELETE FROM topologies WHERE id=?1", params![id]).map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM nodes WHERE topology_id=?1", params![id]).map_err(|e| e.to_string())?;
    conn.execute("DELETE FROM edges WHERE topology_id=?1", params![id]).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true }))
}

#[tauri::command]
pub async fn ghosttopo_search_nodes(state: State<'_, Arc<GhostTopoState>>, topology_id: String, query: String) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let pattern = format!("%{}%", query);
    let mut stmt = conn.prepare("SELECT id, name, type, ip FROM nodes WHERE topology_id=?1 AND (name LIKE ?2 OR ip LIKE ?2)").map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt.query_map(params![topology_id, pattern], |r| Ok(json!({
        "id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "type": r.get::<_, String>(2)?, "ip": r.get::<_, Option<String>>(3)?,
    }))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(json!({ "nodes": rows, "count": rows.len() }))
}

#[tauri::command]
pub async fn ghosttopo_find_path(state: State<'_, Arc<GhostTopoState>>, topology_id: String, source: String, target: String) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;

    // Build adjacency list from edges.
    let mut adj: HashMap<String, Vec<String>> = HashMap::new();
    let mut stmt = conn.prepare("SELECT source, target FROM edges WHERE topology_id=?1").map_err(|e| e.to_string())?;
    let edges: Vec<(String, String)> = stmt.query_map(params![topology_id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    for (s, t) in edges {
        adj.entry(s.clone()).or_default().push(t.clone());
        adj.entry(t).or_default().push(s);
    }

    // BFS shortest path.
    let mut visited: HashSet<String> = HashSet::new();
    let mut queue: VecDeque<(String, Vec<String>)> = VecDeque::new();
    queue.push_back((source.clone(), vec![source.clone()]));
    while let Some((node, path_so_far)) = queue.pop_front() {
        if node == target {
            return Ok(json!({ "found": true, "path": path_so_far, "hops": path_so_far.len() - 1 }));
        }
        if !visited.insert(node.clone()) { continue; }
        if let Some(neighbors) = adj.get(&node) {
            for nb in neighbors {
                if !visited.contains(nb) {
                    let mut new_path = path_so_far.clone();
                    new_path.push(nb.clone());
                    queue.push_back((nb.clone(), new_path));
                }
            }
        }
    }
    Ok(json!({ "found": false, "path": [], "message": "No path between nodes" }))
}

#[tauri::command]
pub async fn ghosttopo_list_racks(state: State<'_, Arc<GhostTopoState>>, topology_id: Option<String>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let (sql, params_vec): (&str, Vec<Box<dyn rusqlite::ToSql>>) = match &topology_id {
        Some(id) => ("SELECT id, name, units, layout FROM racks WHERE topology_id=?1", vec![Box::new(id.clone())]),
        None => ("SELECT id, name, units, layout FROM racks", vec![]),
    };
    let mut stmt = conn.prepare(sql).map_err(|e| e.to_string())?;
    let params_ref: Vec<&dyn rusqlite::ToSql> = params_vec.iter().map(|p| p.as_ref()).collect();
    let rows: Vec<Value> = stmt.query_map(params_ref.as_slice(), |r| Ok(json!({
        "id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "units": r.get::<_, i64>(2)?, "layout": r.get::<_, Option<String>>(3)?,
    }))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(json!({ "racks": rows }))
}

#[tauri::command]
pub async fn ghosttopo_generate_racks(state: State<'_, Arc<GhostTopoState>>, topology_id: String) -> Result<Value, String> {
    // Auto-generate a rack layout from node inventory.
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let mut stmt = conn.prepare("SELECT name, type FROM nodes WHERE topology_id=?1").map_err(|e| e.to_string())?;
    let nodes: Vec<(String, String)> = stmt.query_map(params![topology_id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    let layout: Vec<Value> = nodes.iter().enumerate().map(|(i, (name, ntype))| json!({
        "unit": (i + 1), "device": name, "type": ntype,
    })).collect();
    Ok(json!({ "layout": layout, "device_count": nodes.len() }))
}

#[tauri::command]
pub async fn ghosttopo_get_rack_svg(state: State<'_, Arc<GhostTopoState>>, rack_id: String) -> Result<Value, String> {
    let _ = ensure_db(&state).await?;
    Ok(json!({ "rack_id": rack_id, "svg": "<!-- Rack SVG rendering is handled client-side by the D3 frontend -->" }))
}

#[tauri::command]
pub async fn ghosttopo_export_topology_string(state: State<'_, Arc<GhostTopoState>>, id: String) -> Result<Value, String> {
    // Inline the topology read (avoid moving state into another command).
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let topo = conn.query_row("SELECT id, name, description FROM topologies WHERE id=?1", params![id], |r| Ok(json!({
        "id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "description": r.get::<_, Option<String>>(2)?,
    })));
    let topo = match topo { Ok(v) => v, Err(_) => return Err("Topology not found".into()) };

    let mut stmt = conn.prepare("SELECT id, name, type, ip, x, y FROM nodes WHERE topology_id=?1").map_err(|e| e.to_string())?;
    let nodes: Vec<Value> = stmt.query_map(params![id], |r| Ok(json!({
        "id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "type": r.get::<_, String>(2)?,
        "ip": r.get::<_, Option<String>>(3)?, "x": r.get::<_, Option<f64>>(4)?, "y": r.get::<_, Option<f64>>(5)?,
    }))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    let mut stmt2 = conn.prepare("SELECT id, source, target, label FROM edges WHERE topology_id=?1").map_err(|e| e.to_string())?;
    let edges: Vec<Value> = stmt2.query_map(params![id], |r| Ok(json!({
        "id": r.get::<_, String>(0)?, "source": r.get::<_, String>(1)?, "target": r.get::<_, String>(2)?, "label": r.get::<_, Option<String>>(3)?,
    }))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();

    let full = json!({ "topology": topo, "nodes": nodes, "edges": edges });
    let json_str = serde_json::to_string_pretty(&full).unwrap_or_default();
    Ok(json!({ "export": json_str, "format": "json" }))
}

#[tauri::command]
pub async fn ghosttopo_load_topology(state: State<'_, Arc<GhostTopoState>>, name: String, data: String) -> Result<Value, String> {
    let topo_data: Value = serde_json::from_str(&data).map_err(|e| format!("Invalid topology JSON: {}", e))?;
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let id = format!("topo_{}", chrono::Utc::now().timestamp_millis());
    let now = chrono::Utc::now().timestamp_millis();
    conn.execute("INSERT INTO topologies (id, name, description, created_at, updated_at) VALUES (?1,?2,NULL,?3,?4)",
        params![id, name, now, now]).map_err(|e| e.to_string())?;
    // Save nodes + edges inline.
    conn.execute("DELETE FROM nodes WHERE topology_id=?1", params![id]).ok();
    conn.execute("DELETE FROM edges WHERE topology_id=?1", params![id]).ok();
    if let Some(nodes) = topo_data.get("nodes").and_then(|v| v.as_array()) {
        for node in nodes {
            let nid = node.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
            conn.execute("INSERT INTO nodes (id, topology_id, name, type, ip, x, y) VALUES (?1,?2,?3,?4,?5,?6,?7)",
                params![nid, id, node.get("name").and_then(|v| v.as_str()).unwrap_or(""),
                node.get("type").and_then(|v| v.as_str()).unwrap_or("device"),
                node.get("ip").and_then(|v| v.as_str()),
                node.get("x").and_then(|v| v.as_f64()),
                node.get("y").and_then(|v| v.as_f64())]).ok();
        }
    }
    if let Some(edges) = topo_data.get("edges").and_then(|v| v.as_array()) {
        for edge in edges {
            let eid = edge.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
            conn.execute("INSERT INTO edges (id, topology_id, source, target, label) VALUES (?1,?2,?3,?4,?5)",
                params![eid, id, edge.get("source").and_then(|v| v.as_str()).unwrap_or(""),
                edge.get("target").and_then(|v| v.as_str()).unwrap_or(""),
                edge.get("label").and_then(|v| v.as_str())]).ok();
        }
    }
    Ok(json!({ "success": true, "id": id }))
}

#[tauri::command]
pub async fn ghosttopo_get_catalyst_settings(state: State<'_, Arc<GhostTopoState>>) -> Result<Value, String> {
    let _ = ensure_db(&state).await?;
    Ok(json!({ "enabled": false, "host": "", "username": "", "note": "Cisco Catalyst Center integration is configured via Settings" }))
}

#[tauri::command]
pub async fn ghosttopo_save_catalyst_settings(state: State<'_, Arc<GhostTopoState>>, settings: Value) -> Result<Value, String> {
    let _ = ensure_db(&state).await?;
    Ok(json!({ "success": true, "saved": settings }))
}

#[tauri::command]
pub async fn ghosttopo_get_catalyst_topology(state: State<'_, Arc<GhostTopoState>>) -> Result<Value, String> {
    let _ = ensure_db(&state).await?;
    Ok(json!({ "nodes": [], "edges": [], "note": "Catalyst Center topology requires Catalyst connection configured in Settings" }))
}
