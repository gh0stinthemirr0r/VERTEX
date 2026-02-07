//! GhostAPI — REST API testing & development tool
//!
//! A Postman-like REST client: execute HTTP requests, store history, manage
//! environments with variables, and generate code snippets. History and
//! environments are persisted in SQLite. Drives the `/ghostsuite/ghostapi`
//! frontend.

use rusqlite::{params, Connection};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Instant;
use tauri::State;
use tokio::sync::RwLock;

#[derive(Default)]
pub struct GhostApiState {
    pub db: RwLock<Option<String>>,
    pub active_env: RwLock<Option<String>>,
}

fn db_path() -> Result<String, String> {
    let dir = dirs::data_dir().ok_or_else(|| "No data dir".to_string())?;
    let d = dir.join("VERTEX");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d.join("ghostapi.db").to_string_lossy().into_owned())
}

fn connect(path: &str) -> Result<Connection, String> {
    let conn = Connection::open(path).map_err(|e| e.to_string())?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS history (
            id INTEGER PRIMARY KEY AUTOINCREMENT, timestamp INTEGER NOT NULL,
            method TEXT, url TEXT, request_headers TEXT, request_body TEXT,
            status_code INTEGER, response_headers TEXT, response_body TEXT,
            duration_ms INTEGER, error TEXT
        );
        CREATE TABLE IF NOT EXISTS environments (
            id TEXT PRIMARY KEY, name TEXT NOT NULL, variables TEXT, is_active INTEGER DEFAULT 0
        );",
    ).map_err(|e| e.to_string())?;
    Ok(conn)
}

async fn ensure_db(state: &GhostApiState) -> Result<String, String> {
    let mut guard = state.db.write().await;
    if guard.is_none() { *guard = Some(db_path()?); }
    Ok(guard.clone().unwrap())
}

fn substitute_vars(text: &str, vars: &HashMap<String, String>) -> String {
    let mut result = text.to_string();
    for (k, v) in vars {
        result = result.replace(&format!("{{{{{}}}}}", k), v);
    }
    result
}

// ── Commands ───────────────────────────────────────────────────────────────

#[tauri::command]
pub async fn ghostapi_get_default_request() -> Result<Value, String> {
    Ok(json!({
        "method": "GET",
        "url": "https://httpbin.org/get",
        "headers": [],
        "body": "",
        "body_type": "none",
    }))
}

#[tauri::command]
pub async fn ghostapi_get_environments(state: State<'_, Arc<GhostApiState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let active = state.active_env.read().await.clone();
    let mut stmt = conn.prepare("SELECT id, name, variables FROM environments ORDER BY name").map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt.query_map([], |r| {
        let id: String = r.get(0)?;
        let name: String = r.get(1)?;
        let vars_str: String = r.get::<_, Option<String>>(2)?.unwrap_or_default();
        Ok(json!({
            "id": id, "name": name,
            "variables": serde_json::from_str::<Value>(&vars_str).unwrap_or(json!({})),
            "is_active": active.as_ref().map(|a| a == &id).unwrap_or(false),
        }))
    }).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(json!({ "environments": rows }))
}

#[tauri::command]
pub async fn ghostapi_set_active_environment(state: State<'_, Arc<GhostApiState>>, environment_id: Option<String>) -> Result<Value, String> {
    let mut active = state.active_env.write().await;
    *active = environment_id;
    Ok(json!({ "success": true }))
}

#[tauri::command]
pub async fn ghostapi_execute_request(
    state: State<'_, Arc<GhostApiState>>,
    method: String,
    url: String,
    headers: Option<Value>,
    body: Option<String>,
) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;

    // Resolve environment variables.
    let mut vars: HashMap<String, String> = HashMap::new();
    let active = state.active_env.read().await.clone();
    if let Some(env_id) = &active {
        if let Ok(row) = conn.query_row("SELECT variables FROM environments WHERE id=?1", params![env_id], |r| r.get::<_, Option<String>>(0)) {
            if let Ok(v) = serde_json::from_str::<HashMap<String, String>>(&row.unwrap_or_default()) {
                vars = v;
            }
        }
    }
    let final_url = substitute_vars(&url, &vars);
    let final_body = body.as_deref().map(|b| substitute_vars(b, &vars));

    // Build the request.
    let client = reqwest::Client::builder()
        .danger_accept_invalid_certs(true)
        .timeout(std::time::Duration::from_secs(30))
        .build().map_err(|e| e.to_string())?;

    let method_req = reqwest::Method::from_bytes(method.to_uppercase().as_bytes())
        .map_err(|e| e.to_string())?;
    let mut req = client.request(method_req, &final_url);
    if let Some(hdrs) = &headers {
        if let Some(arr) = hdrs.as_array() {
            for h in arr {
                let k = h.get("key").and_then(|v| v.as_str()).unwrap_or("");
                let v = h.get("value").and_then(|v| v.as_str()).unwrap_or("");
                if !k.is_empty() {
                    req = req.header(substitute_vars(k, &vars), substitute_vars(v, &vars));
                }
            }
        }
    }
    if let Some(b) = &final_body {
        if !b.is_empty() {
            req = req.body(b.to_string());
        }
    }

    let start = Instant::now();
    let result = req.send().await;
    let duration_ms = start.elapsed().as_millis() as i64;
    let now = chrono::Utc::now().timestamp_millis();

    let (status, resp_headers, resp_body, error) = match result {
        Ok(resp) => {
            let status = resp.status().as_u16() as i32;
            let rh: Vec<(String, String)> = resp.headers().iter()
                .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
                .collect();
            let body = resp.text().await.unwrap_or_default();
            let _ = conn.execute(
                "INSERT INTO history (timestamp, method, url, request_headers, request_body, status_code, response_headers, response_body, duration_ms, error)
                 VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,NULL)",
                params![now, method, final_url,
                    serde_json::to_string(&headers).unwrap_or_default(),
                    final_body, status,
                    serde_json::to_string(&rh).unwrap_or_default(),
                    &body, duration_ms],
            );
            (status, rh, body, None)
        }
        Err(e) => {
            let msg = e.to_string();
            let _ = conn.execute(
                "INSERT INTO history (timestamp, method, url, request_headers, request_body, status_code, response_headers, response_body, duration_ms, error)
                 VALUES (?1,?2,?3,?4,?5,NULL,NULL,NULL,?6,?7)",
                params![now, method, final_url,
                    serde_json::to_string(&headers).unwrap_or_default(),
                    final_body, duration_ms, &msg],
            );
            (0, Vec::new(), String::new(), Some(msg))
        }
    };

    Ok(json!({
        "status_code": status,
        "headers": resp_headers,
        "body": resp_body,
        "duration_ms": duration_ms,
        "error": error,
        "url": final_url,
    }))
}

#[tauri::command]
pub async fn ghostapi_get_history(state: State<'_, Arc<GhostApiState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    let mut stmt = conn.prepare("SELECT id, timestamp, method, url, status_code, duration_ms, error FROM history ORDER BY timestamp DESC LIMIT 100").map_err(|e| e.to_string())?;
    let rows: Vec<Value> = stmt.query_map([], |r| Ok(json!({
        "id": r.get::<_, i64>(0)?, "timestamp": r.get::<_, i64>(1)?,
        "method": r.get::<_, String>(2)?, "url": r.get::<_, String>(3)?,
        "status_code": r.get::<_, Option<i32>>(4)?, "duration_ms": r.get::<_, i64>(5)?,
        "error": r.get::<_, Option<String>>(6)?,
    }))).map_err(|e| e.to_string())?.filter_map(|r| r.ok()).collect();
    Ok(json!({ "history": rows }))
}

#[tauri::command]
pub async fn ghostapi_clear_history(state: State<'_, Arc<GhostApiState>>) -> Result<Value, String> {
    let path = ensure_db(&state).await?;
    let conn = connect(&path)?;
    conn.execute("DELETE FROM history", []).map_err(|e| e.to_string())?;
    Ok(json!({ "success": true }))
}

#[tauri::command]
pub async fn ghostapi_generate_code(method: String, url: String, headers: Option<Value>, body: Option<String>, language: Option<String>) -> Result<Value, String> {
    let lang = language.unwrap_or_else(|| "curl".to_string());
    let hdrs: Vec<(String, String)> = headers.as_ref().and_then(|h| h.as_array()).map(|arr| {
        arr.iter().filter_map(|h| {
            let k = h.get("key").and_then(|v| v.as_str())?;
            let v = h.get("value").and_then(|v| v.as_str())?;
            Some((k.to_string(), v.to_string()))
        }).collect()
    }).unwrap_or_default();

    let code = match lang.as_str() {
        "curl" => {
            let mut parts = vec![format!("curl -X {}", method.to_uppercase())];
            for (k, v) in &hdrs { parts.push(format!(" -H '{}: {}'", k, v)); }
            if let Some(b) = &body { if !b.is_empty() { parts.push(format!(" -d '{}'", b)); } }
            parts.push(format!(" '{}'", url));
            parts.join(" \\\n  ")
        }
        "python" => {
            let mut s = String::from("import requests\n\n");
            let hdr_map: Vec<String> = hdrs.iter().map(|(k,v)| format!("    '{}': '{}'", k, v)).collect();
            if hdr_map.is_empty() {
                s.push_str(&format!("resp = requests.{}('{}')\n", method.to_lowercase(), url));
            } else {
                s.push_str(&format!("headers = {{\n{}\n}}\n", hdr_map.join(",\n")));
                s.push_str(&format!("resp = requests.{}('{}', headers=headers)\n", method.to_lowercase(), url));
            }
            if let Some(b) = &body { if !b.is_empty() { s.push_str(&format!("data = '{}'\n", b)); } }
            s.push_str("print(resp.status_code)\nprint(resp.text)\n");
            s
        }
        _ => format!("# Code generation for {} not implemented\n# Method: {} URL: {}", lang, method, url),
    };

    Ok(json!({ "language": lang, "code": code }))
}
