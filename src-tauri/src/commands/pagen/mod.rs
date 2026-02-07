//! PA-GEN - Palo Alto API Key Generator & Connection Manager
//!
//! Generates and manages API keys for Palo Alto Panorama and Firewall devices.
//! Supports connection management with default connection selection.
//! All data is persisted to disk automatically.
//!
//! ## Usage
//!
//! 1. Call `pagen_test_connectivity` to verify device is reachable
//! 2. Call `pagen_generate_key` to generate an API key from credentials
//! 3. Use `pagen_list_connections` to see saved connections
//! 4. Use `pagen_set_default` to set a connection as default
//! 5. Use `pagen_get_default` to retrieve the default connection's API key

pub mod types;
pub mod client;
pub mod vault;

pub use types::*;
use vault::{encrypt_api_key, get_decrypted_key, is_encrypted};

use client::PaloAltoClient;
use chrono::Utc;
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use tauri::Manager;
use tracing::{error, info, warn};
use uuid::Uuid;

// ═══════════════════════════════════════════════════════════════════════════════
// PERSISTENCE
// ═══════════════════════════════════════════════════════════════════════════════

const PAGEN_DATA_FILE: &str = "pagen_connections.json";

/// Persistent data structure saved to disk
#[derive(Debug, Clone, Serialize, Deserialize)]
struct PaGenPersistentData {
    version: String,
    /// Whether API keys are encrypted in this file
    #[serde(default)]
    encrypted: bool,
    connections: HashMap<String, SavedConnection>,
    groups: HashMap<String, ConnectionGroup>,
    default_id: Option<String>,
}

impl Default for PaGenPersistentData {
    fn default() -> Self {
        Self {
            version: "2.0".to_string(), // v2.0 includes encryption
            encrypted: true,
            connections: HashMap::new(),
            groups: HashMap::new(),
            default_id: None,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// STATE
// ═══════════════════════════════════════════════════════════════════════════════

/// State for PA-GEN connection management with automatic persistence
#[derive(Debug)]
pub struct PaGenState {
    connections: RwLock<HashMap<String, SavedConnection>>,
    groups: RwLock<HashMap<String, ConnectionGroup>>,
    default_id: RwLock<Option<String>>,
    data_dir: RwLock<Option<PathBuf>>,
}

impl Default for PaGenState {
    fn default() -> Self {
        Self {
            connections: RwLock::new(HashMap::new()),
            groups: RwLock::new(HashMap::new()),
            default_id: RwLock::new(None),
            data_dir: RwLock::new(None),
        }
    }
}

impl PaGenState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Initialize with app data directory and load persisted data
    pub fn initialize(&self, app_data_dir: PathBuf) -> Result<(), String> {
        // Store the data directory
        *self.data_dir.write() = Some(app_data_dir.clone());

        // Ensure directory exists
        if let Err(e) = fs::create_dir_all(&app_data_dir) {
            warn!("Failed to create app data directory: {}", e);
        }

        // Load persisted data
        let data_path = app_data_dir.join(PAGEN_DATA_FILE);
        if data_path.exists() {
            match fs::read_to_string(&data_path) {
                Ok(json) => {
                    match serde_json::from_str::<PaGenPersistentData>(&json) {
                        Ok(mut data) => {
                            // Decrypt API keys if they are encrypted
                            let mut needs_migration = false;
                            for conn in data.connections.values_mut() {
                                if data.encrypted || is_encrypted(&conn.api_key) {
                                    // Decrypt the API key for in-memory use
                                    match get_decrypted_key(&conn.api_key) {
                                        Ok(decrypted) => {
                                            conn.api_key = decrypted;
                                        }
                                        Err(e) => {
                                            error!("Failed to decrypt API key for {}: {}", conn.name, e);
                                            // Keep the encrypted key - will fail on use
                                        }
                                    }
                                } else {
                                    // Plaintext key from older version - mark for migration
                                    needs_migration = true;
                                }
                            }

                            *self.connections.write() = data.connections;
                            *self.groups.write() = data.groups;
                            *self.default_id.write() = data.default_id;
                            info!("Loaded {} connections and {} groups from disk (encrypted: {})",
                                self.connections.read().len(),
                                self.groups.read().len(),
                                data.encrypted
                            );

                            // If we had plaintext keys, re-save with encryption
                            if needs_migration {
                                info!("Migrating API keys to encrypted storage...");
                                self.save();
                            }
                        }
                        Err(e) => {
                            warn!("Failed to parse pagen data file: {}. Starting fresh.", e);
                        }
                    }
                }
                Err(e) => {
                    warn!("Failed to read pagen data file: {}. Starting fresh.", e);
                }
            }
        } else {
            info!("No existing pagen data file found. Starting fresh.");
        }

        Ok(())
    }

    /// Save current state to disk with encrypted API keys
    fn save(&self) {
        let data_dir = self.data_dir.read();
        let Some(ref dir) = *data_dir else {
            warn!("Cannot save: data directory not initialized");
            return;
        };

        // Clone connections and encrypt API keys for storage
        let mut encrypted_connections = self.connections.read().clone();
        for conn in encrypted_connections.values_mut() {
            // Encrypt the API key before saving
            match encrypt_api_key(&conn.api_key) {
                Ok(encrypted) => {
                    conn.api_key = encrypted.to_base64().to_string();
                }
                Err(e) => {
                    error!("Failed to encrypt API key for {}: {}", conn.name, e);
                    // Continue without encryption - better than losing the key
                }
            }
        }

        let data = PaGenPersistentData {
            version: "2.0".to_string(),
            encrypted: true,
            connections: encrypted_connections,
            groups: self.groups.read().clone(),
            default_id: self.default_id.read().clone(),
        };

        let data_path = dir.join(PAGEN_DATA_FILE);
        match serde_json::to_string_pretty(&data) {
            Ok(json) => {
                if let Err(e) = fs::write(&data_path, json) {
                    error!("Failed to write pagen data file: {}", e);
                } else {
                    info!("Saved {} connections to encrypted vault", data.connections.len());
                }
            }
            Err(e) => {
                error!("Failed to serialize pagen data: {}", e);
            }
        }
    }

    /// Get a connection by ID (for use by other modules)
    pub fn get_connection(&self, id: &str) -> Option<SavedConnection> {
        self.connections.read().get(id).cloned()
    }

    /// List all connection IDs
    pub fn list_connection_ids(&self) -> Vec<String> {
        self.connections.read().keys().cloned().collect()
    }
}

/// Initialize PA-GEN state with app data directory
#[tauri::command]
pub async fn pagen_initialize(
    app_handle: tauri::AppHandle,
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<(), String> {
    let app_data_dir = app_handle
        .path()
        .app_data_dir()
        .map_err(|e| format!("Failed to get app data directory: {}", e))?;

    state.initialize(app_data_dir)
}

// ═══════════════════════════════════════════════════════════════════════════════
// REQUEST TYPES
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Deserialize)]
pub struct TestConnectivityRequest {
    pub device_type: DeviceType,
    pub hostname: String,
    pub port: u16,
    pub use_https: bool,
    pub verify_ssl: bool,
    pub timeout_ms: Option<u64>,
}

// ═══════════════════════════════════════════════════════════════════════════════
// COMMANDS
// ═══════════════════════════════════════════════════════════════════════════════

/// Validate input parameters
#[tauri::command]
pub async fn pagen_validate_input(input: PaGenInput) -> ValidationResult {
    let mut errors = Vec::new();

    // Hostname validation
    if input.hostname.is_empty() {
        errors.push(ValidationError {
            field: "hostname".into(),
            message: "Hostname is required".into(),
        });
    } else if input.hostname.contains('/') {
        errors.push(ValidationError {
            field: "hostname".into(),
            message: "Hostname should not contain URL path".into(),
        });
    }

    // Port validation
    if input.port == 0 {
        errors.push(ValidationError {
            field: "port".into(),
            message: "Port must be between 1 and 65535".into(),
        });
    }

    // Username validation
    if input.username.is_empty() {
        errors.push(ValidationError {
            field: "username".into(),
            message: "Username is required".into(),
        });
    }

    // Password validation
    if input.password.is_empty() {
        errors.push(ValidationError {
            field: "password".into(),
            message: "Password is required".into(),
        });
    }

    // Connection name validation (if saving)
    if input.save_connection && input.connection_name.is_empty() {
        errors.push(ValidationError {
            field: "connection_name".into(),
            message: "Connection name is required when saving".into(),
        });
    }

    ValidationResult {
        valid: errors.is_empty(),
        errors,
    }
}

/// Test connectivity to a device
#[tauri::command]
pub async fn pagen_test_connectivity(
    request: TestConnectivityRequest,
) -> Result<ConnectivityResult, String> {
    info!(
        "Testing connectivity to {}:{} ({})",
        request.hostname,
        request.port,
        request.device_type.as_str()
    );

    let timeout_ms = request.timeout_ms.unwrap_or(10_000);

    let client = PaloAltoClient::new(
        &request.hostname,
        request.port,
        request.use_https,
        request.verify_ssl,
        timeout_ms,
        request.device_type,
    )
    .map_err(|e| e.to_string())?;

    client.test_connectivity().await.map_err(|e| e.to_string())
}

/// Generate API key from credentials
#[tauri::command]
pub async fn pagen_generate_key(
    input: PaGenInput,
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<PaGenResult, String> {
    info!(
        "Generating API key for {}@{} ({})",
        input.username,
        input.hostname,
        input.device_type.as_str()
    );

    // Validate input first
    let validation = pagen_validate_input(input.clone()).await;
    if !validation.valid {
        return Ok(PaGenResult::failure(PaGenError::validation_error(
            serde_json::to_string(&validation.errors).unwrap_or_default(),
        )));
    }

    // Create client
    let client = PaloAltoClient::new(
        &input.hostname,
        input.port,
        input.use_https,
        input.verify_ssl,
        input.timeout_ms,
        input.device_type,
    )
    .map_err(|e| e.to_string())?;

    // Generate API key
    let api_key = match client.generate_api_key(&input.username, &input.password).await {
        Ok(key) => key,
        Err(e) => {
            error!("API key generation failed: {}", e);
            return Ok(PaGenResult::failure(e));
        }
    };

    // Create client with API key for validation
    let auth_client = PaloAltoClient::with_api_key(
        &input.hostname,
        input.port,
        input.use_https,
        input.verify_ssl,
        api_key.clone(),
        input.timeout_ms,
        input.device_type,
    )
    .map_err(|e| e.to_string())?;

    // Get system info
    let mut device_info = match auth_client.get_system_info().await {
        Ok(info) => info,
        Err(e) => {
            error!("Failed to get system info: {}", e);
            return Ok(PaGenResult::failure(e));
        }
    };

    // Get admin role
    if let Ok(role) = auth_client.get_admin_role(&input.username).await {
        device_info.admin_role = Some(role);
    }

    let mut result = PaGenResult::success(api_key.clone(), device_info.clone());
    result.connection_url = format!(
        "{}://{}:{}",
        if input.use_https { "https" } else { "http" },
        input.hostname,
        input.port
    );
    result.verified_ssl = input.verify_ssl;
    result.generated_by = input.username.clone();

    // Save connection if requested
    if input.save_connection {
        let connection_id = Uuid::new_v4().to_string();
        let now = Utc::now();

        let connection = SavedConnection {
            id: connection_id.clone(),
            name: input.connection_name.clone(),
            device_type: input.device_type,
            hostname: input.hostname.clone(),
            port: input.port,
            use_https: input.use_https,
            verify_ssl: input.verify_ssl,
            ssl_mode: input.ssl_mode,
            cert_fingerprint: input.known_fingerprint.clone(),
            api_key: api_key.clone(),
            device_model: Some(device_info.model.clone()),
            device_serial: Some(device_info.serial.clone()),
            device_version: Some(device_info.sw_version.clone()),
            key_role: device_info.admin_role.clone(),
            is_default: input.set_as_default,
            is_valid: true,
            group_id: None,
            tags: Vec::new(),
            health_status: HealthStatus::Healthy,
            last_latency_ms: None,
            last_validated: Some(now),
            created_at: now,
            updated_at: now,
        };

        // Save to state
        {
            let mut connections = state.connections.write();

            // If setting as default, clear other defaults
            if input.set_as_default {
                for conn in connections.values_mut() {
                    conn.is_default = false;
                }
                *state.default_id.write() = Some(connection_id.clone());
            }

            connections.insert(connection_id.clone(), connection);
        }

        // Persist to disk
        state.save();

        result.saved = true;
        result.connection_id = Some(connection_id);
        result.set_as_default = input.set_as_default;

        info!("Saved connection as '{}'", input.connection_name);
    }

    Ok(result)
}

/// List saved connections
#[tauri::command]
pub async fn pagen_list_connections(
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<Vec<ConnectionSummary>, String> {
    let connections = state.connections.read();
    let summaries: Vec<ConnectionSummary> = connections
        .values()
        .map(ConnectionSummary::from)
        .collect();
    Ok(summaries)
}

/// Get a specific connection (with API key)
#[tauri::command]
pub async fn pagen_get_connection(
    id: String,
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<Option<SavedConnection>, String> {
    let connections = state.connections.read();
    Ok(connections.get(&id).cloned())
}

/// Delete a connection
#[tauri::command]
pub async fn pagen_delete_connection(
    id: String,
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<bool, String> {
    info!("Deleting connection: {}", id);

    let removed = {
        let mut connections = state.connections.write();
        let removed = connections.remove(&id).is_some();

        // Clear default if it was the deleted connection
        if removed {
            let mut default_id = state.default_id.write();
            if default_id.as_ref() == Some(&id) {
                *default_id = None;
            }
        }
        removed
    };

    if removed {
        state.save();
    }

    Ok(removed)
}

/// Set a connection as default
#[tauri::command]
pub async fn pagen_set_default(
    id: String,
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<bool, String> {
    info!("Setting default connection: {}", id);

    {
        let mut connections = state.connections.write();

        // Check if connection exists
        if !connections.contains_key(&id) {
            return Err("Connection not found".to_string());
        }

        // Clear existing default and set new one
        for conn in connections.values_mut() {
            conn.is_default = conn.id == id;
        }

        *state.default_id.write() = Some(id);
    }

    state.save();
    Ok(true)
}

/// Get the default connection
#[tauri::command]
pub async fn pagen_get_default(
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<Option<SavedConnection>, String> {
    let default_id = state.default_id.read().clone();

    if let Some(id) = default_id {
        let connections = state.connections.read();
        Ok(connections.get(&id).cloned())
    } else {
        Ok(None)
    }
}

/// Get the default connection's API key (for integration with other features)
#[tauri::command]
pub async fn pagen_get_default_api_key(
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<Option<String>, String> {
    let default_id = state.default_id.read().clone();

    if let Some(id) = default_id {
        let connections = state.connections.read();
        Ok(connections.get(&id).map(|c| c.api_key.clone()))
    } else {
        Ok(None)
    }
}

/// Validate a saved connection's API key
#[tauri::command]
pub async fn pagen_validate_connection(
    id: String,
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<bool, String> {
    info!("Validating connection: {}", id);

    let connection = {
        let connections = state.connections.read();
        connections.get(&id).cloned()
    };

    let connection = connection.ok_or("Connection not found")?;

    let client = PaloAltoClient::with_api_key(
        &connection.hostname,
        connection.port,
        connection.use_https,
        connection.verify_ssl,
        connection.api_key.clone(),
        30_000,
        connection.device_type,
    )
    .map_err(|e| e.to_string())?;

    let is_valid = client.validate_api_key().await.map_err(|e| e.to_string())?;

    // Update connection validity
    {
        let mut connections = state.connections.write();
        if let Some(conn) = connections.get_mut(&id) {
            conn.is_valid = is_valid;
            conn.last_validated = Some(Utc::now());
            conn.updated_at = Utc::now();
        }
    }

    state.save();
    Ok(is_valid)
}

/// Update a connection's name
#[tauri::command]
pub async fn pagen_update_connection(
    id: String,
    name: Option<String>,
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<bool, String> {
    let updated = {
        let mut connections = state.connections.write();

        if let Some(conn) = connections.get_mut(&id) {
            if let Some(new_name) = name {
                conn.name = new_name;
            }
            conn.updated_at = Utc::now();
            true
        } else {
            false
        }
    };

    if updated {
        state.save();
        Ok(true)
    } else {
        Err("Connection not found".to_string())
    }
}

/// Clear default connection
#[tauri::command]
pub async fn pagen_clear_default(
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<(), String> {
    {
        let mut connections = state.connections.write();
        for conn in connections.values_mut() {
            conn.is_default = false;
        }
        *state.default_id.write() = None;
    }
    state.save();
    Ok(())
}

// ═══════════════════════════════════════════════════════════════════════════════
// CONNECTION MANAGER - EXTENDED COMMANDS
// ═══════════════════════════════════════════════════════════════════════════════

/// Update connection settings (hostname, port, SSL mode, etc.)
#[tauri::command]
pub async fn pagen_update_connection_settings(
    id: String,
    settings: ConnectionSettingsUpdate,
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<bool, String> {
    info!("Updating connection settings: {}", id);

    let updated = {
        let mut connections = state.connections.write();

        if let Some(conn) = connections.get_mut(&id) {
            if let Some(name) = settings.name {
                conn.name = name;
            }
            if let Some(hostname) = settings.hostname {
                conn.hostname = hostname;
                // Mark as needing re-validation
                conn.is_valid = false;
                conn.health_status = HealthStatus::Unknown;
            }
            if let Some(port) = settings.port {
                conn.port = port;
                conn.is_valid = false;
                conn.health_status = HealthStatus::Unknown;
            }
            if let Some(use_https) = settings.use_https {
                conn.use_https = use_https;
                conn.verify_ssl = use_https; // Update verify_ssl to match
                conn.is_valid = false;
                conn.health_status = HealthStatus::Unknown;
            }
            if let Some(ssl_mode) = settings.ssl_mode {
                conn.ssl_mode = ssl_mode;
                conn.verify_ssl = matches!(ssl_mode, SslMode::Strict);
            }
            if let Some(device_type) = settings.device_type {
                conn.device_type = device_type;
            }
            if let Some(group_id) = settings.group_id {
                conn.group_id = group_id;
            }
            if let Some(tags) = settings.tags {
                conn.tags = tags;
            }
            conn.updated_at = Utc::now();
            true
        } else {
            false
        }
    };

    if updated {
        state.save();
        Ok(true)
    } else {
        Err("Connection not found".to_string())
    }
}

/// Clone/duplicate a connection
#[tauri::command]
pub async fn pagen_clone_connection(
    id: String,
    new_name: String,
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<String, String> {
    info!("Cloning connection: {} as '{}'", id, new_name);

    let source = {
        let connections = state.connections.read();
        connections.get(&id).cloned()
    };

    let source = source.ok_or("Connection not found")?;

    let new_id = Uuid::new_v4().to_string();
    let now = Utc::now();

    let cloned = SavedConnection {
        id: new_id.clone(),
        name: new_name,
        device_type: source.device_type,
        hostname: source.hostname,
        port: source.port,
        use_https: source.use_https,
        verify_ssl: source.verify_ssl,
        ssl_mode: source.ssl_mode,
        cert_fingerprint: source.cert_fingerprint,
        api_key: source.api_key,
        device_model: source.device_model,
        device_serial: source.device_serial,
        device_version: source.device_version,
        key_role: source.key_role,
        is_default: false, // Clones are never default
        is_valid: source.is_valid,
        group_id: source.group_id,
        tags: source.tags,
        health_status: source.health_status,
        last_latency_ms: source.last_latency_ms,
        last_validated: source.last_validated,
        created_at: now,
        updated_at: now,
    };

    {
        let mut connections = state.connections.write();
        connections.insert(new_id.clone(), cloned);
    }

    state.save();
    Ok(new_id)
}

/// Regenerate API key for an existing connection
#[tauri::command]
pub async fn pagen_regenerate_key(
    id: String,
    username: String,
    password: String,
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<bool, String> {
    info!("Regenerating API key for connection: {}", id);

    let connection = {
        let connections = state.connections.read();
        connections.get(&id).cloned()
    };

    let connection = connection.ok_or("Connection not found")?;

    // Create client and generate new key
    let client = PaloAltoClient::new(
        &connection.hostname,
        connection.port,
        connection.use_https,
        connection.verify_ssl,
        30_000,
        connection.device_type,
    )
    .map_err(|e| e.to_string())?;

    let new_api_key = client.generate_api_key(&username, &password)
        .await
        .map_err(|e| e.to_string())?;

    // Get updated device info
    let auth_client = PaloAltoClient::with_api_key(
        &connection.hostname,
        connection.port,
        connection.use_https,
        connection.verify_ssl,
        new_api_key.clone(),
        30_000,
        connection.device_type,
    )
    .map_err(|e| e.to_string())?;

    let device_info = auth_client.get_system_info().await.ok();
    let admin_role = auth_client.get_admin_role(&username).await.ok();

    // Update connection
    let now = Utc::now();
    {
        let mut connections = state.connections.write();
        if let Some(conn) = connections.get_mut(&id) {
            conn.api_key = new_api_key;
            conn.is_valid = true;
            conn.health_status = HealthStatus::Healthy;
            conn.last_validated = Some(now);
            conn.updated_at = now;

            if let Some(info) = device_info {
                conn.device_model = Some(info.model);
                conn.device_serial = Some(info.serial);
                conn.device_version = Some(info.sw_version);
            }
            if let Some(role) = admin_role {
                conn.key_role = Some(role);
            }
        }
    }

    state.save();
    info!("API key regenerated successfully");
    Ok(true)
}

/// Export all connections to JSON
#[tauri::command]
pub async fn pagen_export_connections(
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<String, String> {
    info!("Exporting connections");

    let connections: Vec<SavedConnection> = {
        let conns = state.connections.read();
        conns.values().cloned().collect()
    };

    let groups: Vec<ConnectionGroup> = {
        let grps = state.groups.read();
        grps.values().cloned().collect()
    };

    let export = ConnectionExport {
        version: "1.0".to_string(),
        exported_at: Utc::now(),
        connections,
        groups,
    };

    serde_json::to_string_pretty(&export)
        .map_err(|e| format!("Failed to serialize: {}", e))
}

/// Import connections from JSON
#[tauri::command]
pub async fn pagen_import_connections(
    json_data: String,
    merge: bool,
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<usize, String> {
    info!("Importing connections (merge: {})", merge);

    let import: ConnectionExport = serde_json::from_str(&json_data)
        .map_err(|e| format!("Failed to parse JSON: {}", e))?;

    let mut connections = state.connections.write();
    let mut groups = state.groups.write();

    // Clear existing if not merging
    if !merge {
        connections.clear();
        groups.clear();
        *state.default_id.write() = None;
    }

    // Import groups first
    for group in import.groups {
        if merge && groups.contains_key(&group.id) {
            continue; // Skip existing groups when merging
        }
        groups.insert(group.id.clone(), group);
    }

    // Import connections
    let mut imported_count = 0;
    let now = Utc::now();

    for mut conn in import.connections {
        if merge && connections.contains_key(&conn.id) {
            // Generate new ID for duplicates when merging
            conn.id = Uuid::new_v4().to_string();
            conn.name = format!("{} (imported)", conn.name);
        }

        // Reset validation status on import
        conn.is_valid = false;
        conn.health_status = HealthStatus::Unknown;
        conn.is_default = false; // Never import as default
        conn.updated_at = now;

        connections.insert(conn.id.clone(), conn);
        imported_count += 1;
    }

    // Release locks before saving
    drop(connections);
    drop(groups);

    state.save();
    info!("Imported {} connections", imported_count);
    Ok(imported_count)
}

/// Search/filter connections
#[tauri::command]
pub async fn pagen_search_connections(
    query: Option<String>,
    device_type: Option<DeviceType>,
    group_id: Option<String>,
    tags: Option<Vec<String>>,
    health_status: Option<HealthStatus>,
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<Vec<ConnectionSummary>, String> {
    let connections = state.connections.read();

    let results: Vec<ConnectionSummary> = connections
        .values()
        .filter(|conn| {
            // Text search
            if let Some(ref q) = query {
                let q_lower = q.to_lowercase();
                let matches = conn.name.to_lowercase().contains(&q_lower)
                    || conn.hostname.to_lowercase().contains(&q_lower)
                    || conn.device_model.as_ref().map_or(false, |m| m.to_lowercase().contains(&q_lower))
                    || conn.key_role.as_ref().map_or(false, |r| r.to_lowercase().contains(&q_lower));
                if !matches {
                    return false;
                }
            }

            // Device type filter
            if let Some(dt) = device_type {
                if conn.device_type != dt {
                    return false;
                }
            }

            // Group filter
            if let Some(ref gid) = group_id {
                if conn.group_id.as_ref() != Some(gid) {
                    return false;
                }
            }

            // Tags filter (connection must have ALL specified tags)
            if let Some(ref filter_tags) = tags {
                for tag in filter_tags {
                    if !conn.tags.contains(tag) {
                        return false;
                    }
                }
            }

            // Health status filter
            if let Some(hs) = health_status {
                if conn.health_status != hs {
                    return false;
                }
            }

            true
        })
        .map(ConnectionSummary::from)
        .collect();

    Ok(results)
}

/// Health check all connections
#[tauri::command]
pub async fn pagen_health_check_all(
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<Vec<ConnectionHealthResult>, String> {
    info!("Running health check on all connections");

    let connection_list: Vec<SavedConnection> = {
        let connections = state.connections.read();
        connections.values().cloned().collect()
    };

    let mut results = Vec::new();

    for conn in connection_list {
        let start = std::time::Instant::now();

        let client = match PaloAltoClient::with_api_key(
            &conn.hostname,
            conn.port,
            conn.use_https,
            conn.verify_ssl,
            conn.api_key.clone(),
            10_000, // Short timeout for health checks
            conn.device_type,
        ) {
            Ok(c) => c,
            Err(e) => {
                results.push(ConnectionHealthResult {
                    id: conn.id.clone(),
                    name: conn.name.clone(),
                    health_status: HealthStatus::Unreachable,
                    latency_ms: None,
                    error: Some(e.to_string()),
                    checked_at: Utc::now(),
                });

                // Update state
                let mut connections = state.connections.write();
                if let Some(c) = connections.get_mut(&conn.id) {
                    c.health_status = HealthStatus::Unreachable;
                    c.is_valid = false;
                    c.last_validated = Some(Utc::now());
                }
                continue;
            }
        };

        let is_valid = client.validate_api_key().await.unwrap_or(false);
        let latency = start.elapsed().as_millis() as u64;

        let health_status = if !is_valid {
            HealthStatus::Unhealthy
        } else if latency > 5000 {
            HealthStatus::Degraded
        } else {
            HealthStatus::Healthy
        };

        results.push(ConnectionHealthResult {
            id: conn.id.clone(),
            name: conn.name.clone(),
            health_status,
            latency_ms: Some(latency),
            error: None,
            checked_at: Utc::now(),
        });

        // Update state
        {
            let mut connections = state.connections.write();
            if let Some(c) = connections.get_mut(&conn.id) {
                c.health_status = health_status;
                c.is_valid = is_valid;
                c.last_latency_ms = Some(latency);
                c.last_validated = Some(Utc::now());
            }
        }
    }

    state.save();
    info!("Health check complete: {} connections checked", results.len());
    Ok(results)
}

// ═══════════════════════════════════════════════════════════════════════════════
// GROUP MANAGEMENT
// ═══════════════════════════════════════════════════════════════════════════════

/// List all groups
#[tauri::command]
pub async fn pagen_list_groups(
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<Vec<ConnectionGroup>, String> {
    let groups = state.groups.read();
    Ok(groups.values().cloned().collect())
}

/// Create a new group
#[tauri::command]
pub async fn pagen_create_group(
    name: String,
    description: Option<String>,
    color: Option<String>,
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<ConnectionGroup, String> {
    info!("Creating group: {}", name);

    let group = ConnectionGroup {
        id: Uuid::new_v4().to_string(),
        name,
        description,
        color,
        created_at: Utc::now(),
    };

    {
        let mut groups = state.groups.write();
        groups.insert(group.id.clone(), group.clone());
    }

    state.save();
    Ok(group)
}

/// Update a group
#[tauri::command]
pub async fn pagen_update_group(
    id: String,
    name: Option<String>,
    description: Option<String>,
    color: Option<String>,
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<bool, String> {
    let updated = {
        let mut groups = state.groups.write();

        if let Some(group) = groups.get_mut(&id) {
            if let Some(n) = name {
                group.name = n;
            }
            if let Some(d) = description {
                group.description = Some(d);
            }
            if let Some(c) = color {
                group.color = Some(c);
            }
            true
        } else {
            false
        }
    };

    if updated {
        state.save();
        Ok(true)
    } else {
        Err("Group not found".to_string())
    }
}

/// Delete a group
#[tauri::command]
pub async fn pagen_delete_group(
    id: String,
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<bool, String> {
    info!("Deleting group: {}", id);

    // Remove group
    let removed = {
        let mut groups = state.groups.write();
        groups.remove(&id).is_some()
    };

    if removed {
        // Clear group_id from all connections in this group
        {
            let mut connections = state.connections.write();
            for conn in connections.values_mut() {
                if conn.group_id.as_ref() == Some(&id) {
                    conn.group_id = None;
                }
            }
        }
        state.save();
    }

    Ok(removed)
}

/// Move connection to a group
#[tauri::command]
pub async fn pagen_move_to_group(
    connection_id: String,
    group_id: Option<String>,
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<bool, String> {
    // Verify group exists if specified
    if let Some(ref gid) = group_id {
        let groups = state.groups.read();
        if !groups.contains_key(gid) {
            return Err("Group not found".to_string());
        }
    }

    let updated = {
        let mut connections = state.connections.write();

        if let Some(conn) = connections.get_mut(&connection_id) {
            conn.group_id = group_id;
            conn.updated_at = Utc::now();
            true
        } else {
            false
        }
    };

    if updated {
        state.save();
        Ok(true)
    } else {
        Err("Connection not found".to_string())
    }
}

/// Add tags to a connection
#[tauri::command]
pub async fn pagen_add_tags(
    id: String,
    tags: Vec<String>,
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<bool, String> {
    let updated = {
        let mut connections = state.connections.write();

        if let Some(conn) = connections.get_mut(&id) {
            for tag in tags {
                if !conn.tags.contains(&tag) {
                    conn.tags.push(tag);
                }
            }
            conn.updated_at = Utc::now();
            true
        } else {
            false
        }
    };

    if updated {
        state.save();
        Ok(true)
    } else {
        Err("Connection not found".to_string())
    }
}

/// Remove tags from a connection
#[tauri::command]
pub async fn pagen_remove_tags(
    id: String,
    tags: Vec<String>,
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<bool, String> {
    let updated = {
        let mut connections = state.connections.write();

        if let Some(conn) = connections.get_mut(&id) {
            conn.tags.retain(|t| !tags.contains(t));
            conn.updated_at = Utc::now();
            true
        } else {
            false
        }
    };

    if updated {
        state.save();
        Ok(true)
    } else {
        Err("Connection not found".to_string())
    }
}

/// Get all unique tags across all connections
#[tauri::command]
pub async fn pagen_get_all_tags(
    state: tauri::State<'_, Arc<PaGenState>>,
) -> Result<Vec<String>, String> {
    let connections = state.connections.read();

    let mut all_tags: Vec<String> = connections
        .values()
        .flat_map(|c| c.tags.clone())
        .collect();

    all_tags.sort();
    all_tags.dedup();

    Ok(all_tags)
}

// ═══════════════════════════════════════════════════════════════════════════════
// VAULT PROTECTION COMMANDS
// ═══════════════════════════════════════════════════════════════════════════════

/// Enable vault protection using PIN/password hash
/// Re-encrypts all existing API keys with a key derived from the auth hash
#[tauri::command]
pub async fn vault_enable_protection(
    state: tauri::State<'_, Arc<PaGenState>>,
    auth_hash: String,
) -> Result<(), String> {
    info!("Enabling vault protection");

    // Get the current (unprotected) key
    let old_key = vault::get_machine_key();
    // Get the new protected key
    let new_key = vault::get_protected_key(&auth_hash);

    // Re-encrypt all connections
    {
        let mut connections = state.connections.write();
        for conn in connections.values_mut() {
            if is_encrypted(&conn.api_key) {
                // Re-encrypt from old key to new key
                conn.api_key = vault::reencrypt_key(&conn.api_key, &old_key, &new_key)?;
            } else {
                // Encrypt with new protected key
                let encrypted = vault::encrypt_with_key(&conn.api_key, &new_key)?;
                conn.api_key = encrypted.to_base64().to_string();
            }
            conn.updated_at = Utc::now();
        }
    }

    // Enable protection mode in vault
    vault::enable_protection(&auth_hash);

    // Save connections
    state.save();

    info!("Vault protection enabled, {} connections re-encrypted",
          state.connections.read().len());

    Ok(())
}

/// Disable vault protection
/// Re-encrypts all API keys with only machine-derived keys
#[tauri::command]
pub async fn vault_disable_protection(
    state: tauri::State<'_, Arc<PaGenState>>,
    auth_hash: String,
) -> Result<(), String> {
    info!("Disabling vault protection");

    if !vault::is_protection_enabled() {
        return Err("Vault protection is not enabled".to_string());
    }

    // Get the protected key (current)
    let old_key = vault::get_protected_key(&auth_hash);
    // Get the unprotected machine key
    let new_key = vault::get_machine_key();

    // Re-encrypt all connections
    {
        let mut connections = state.connections.write();
        for conn in connections.values_mut() {
            if is_encrypted(&conn.api_key) {
                // Re-encrypt from protected key to machine-only key
                conn.api_key = vault::reencrypt_key(&conn.api_key, &old_key, &new_key)?;
            }
            conn.updated_at = Utc::now();
        }
    }

    // Disable protection mode in vault
    vault::disable_protection();

    // Save connections
    state.save();

    info!("Vault protection disabled, {} connections re-encrypted",
          state.connections.read().len());

    Ok(())
}

/// Check if vault protection is currently enabled
#[tauri::command]
pub fn vault_get_protection_status() -> bool {
    vault::is_protection_enabled()
}

/// Initialize vault protection on app startup if it was previously enabled
/// Called after successful authentication to restore the auth hash
#[tauri::command]
pub fn vault_restore_protection(auth_hash: String) {
    vault::enable_protection(&auth_hash);
    info!("Vault protection restored after authentication");
}
