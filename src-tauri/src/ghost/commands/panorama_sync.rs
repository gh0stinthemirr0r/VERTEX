//! GHOST Panorama Sync Commands
//!
//! Commands to sync managed firewalls from Panorama into GHOST connections.

use crate::commands::panorama::PanoramaState;
use crate::ghost::crypto::GhostVault;
use crate::ghost::db::{GhostConnectionInput, GhostGroupInput};
use crate::ghost::get_ghost_state;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Default panorama servers
pub const PANORAMA_SERVERS: &[(&str, &str)] = &[];

/// Test lab devices
pub const TEST_LAB_DEVICES: &[(&str, &str, &str)] = &[];

/// Result of syncing firewalls from Panorama
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PanoramaSyncResult {
    pub group_id: String,
    pub group_name: String,
    pub firewalls_synced: u32,
    pub firewalls_updated: u32,
    pub firewalls_skipped: u32,
    pub panorama_connections_created: u32,
}

/// Initialize the Palo Alto group with Panorama servers
#[tauri::command]
pub async fn ghost_init_palo_alto_group() -> Result<PanoramaSyncResult, String> {
    // Ensure GHOST is initialized
    if !crate::ghost::is_ghost_initialized() {
        return Err("GHOST module not initialized. Please wait for initialization to complete.".to_string());
    }

    let state = get_ghost_state().read().await;
    let vault = GhostVault::with_machine_key()
        .map_err(|e| format!("Failed to create GhostVault: {}", e))?;

    // Check if "Palo Alto" group already exists
    let groups = state
        .db
        .get_ghost_connection_groups()
        .await
        .map_err(|e| e.to_string())?;

    let palo_alto_group = groups.iter().find(|g| g.name == "Palo Alto");

    let group_id = if let Some(group) = palo_alto_group {
        group.id.clone()
    } else {
        // Create the "Palo Alto" group
        let group = state
            .db
            .save_ghost_connection_group(GhostGroupInput {
                id: None,
                name: "Palo Alto".to_string(),
                parent_id: None,
                icon: Some("server".to_string()),
                color: Some("#ef4444".to_string()), // Red for Palo Alto
                sort_order: Some(0),
            })
            .await
            .map_err(|e| e.to_string())?;

        tracing::info!("Created 'Palo Alto' group with ID: {}", group.id);
        group.id
    };

    // Create connections for Panorama servers if they don't exist
    let connections = state
        .db
        .get_ghost_connections()
        .await
        .map_err(|e| e.to_string())?;

    let mut panorama_created = 0u32;

    for (name, host) in PANORAMA_SERVERS {
        let exists = connections.iter().any(|c| c.host == *host);
        if !exists {
            let input = GhostConnectionInput {
                id: None,
                name: name.to_string(),
                host: host.to_string(),
                port: Some(22),
                username: "admin".to_string(), // Default admin user
                auth_type: "password".to_string(),
                password: None,
                private_key_path: None,
                passphrase: None,
                group_id: Some(group_id.clone()),
                jump_host_id: None,
                startup_command: None,
                environment_vars: None,
                color_tag: Some("#f97316".to_string()), // Orange for Panorama
                notes: Some(format!("Panorama Management Server - {}", host)),
                algorithm_preferences: None,
                compat_profile: Some("modern_strict".to_string()),
                legacy_nxos_tagged: None,
                allow_legacy_fallback: None,
                refuse_legacy_crypto: None,
            };

            state
                .db
                .save_ghost_connection(input, &vault)
                .await
                .map_err(|e| e.to_string())?;

            panorama_created += 1;
            tracing::info!("Created Panorama connection: {}", host);
        }
    }

    Ok(PanoramaSyncResult {
        group_id,
        group_name: "Palo Alto".to_string(),
        firewalls_synced: 0,
        firewalls_updated: 0,
        firewalls_skipped: 0,
        panorama_connections_created: panorama_created,
    })
}

/// Sync managed firewalls from Panorama into GHOST connections
///
/// Fetches the list of managed firewalls from Panorama and creates/updates
/// connections in the "Palo Alto" group.
#[tauri::command]
pub async fn ghost_sync_panorama_firewalls(
    panorama_state: tauri::State<'_, Arc<PanoramaState>>,
    default_username: Option<String>,
) -> Result<PanoramaSyncResult, String> {
    // First ensure the Palo Alto group exists
    let init_result = ghost_init_palo_alto_group().await?;
    let group_id = init_result.group_id;

    // Verify Panorama is configured (the actual API call will use the config)
    let _config = panorama_state
        .get_config()
        .ok_or("Panorama not configured. Please connect via PA-GEN Connection Manager first.")?;

    // Fetch managed firewalls from Panorama
    let firewalls = crate::commands::panorama::get_managed_firewalls(
        panorama_state.clone(),
        Some(true), // Force refresh
    )
    .await?;

    let state = get_ghost_state().read().await;
    let vault = GhostVault::with_machine_key()
        .map_err(|e| format!("Failed to create GhostVault: {}", e))?;

    // Get existing connections
    let existing_connections = state
        .db
        .get_ghost_connections()
        .await
        .map_err(|e| e.to_string())?;

    let username = default_username.unwrap_or_else(|| "admin".to_string());
    let mut synced = 0u32;
    let mut updated = 0u32;
    let mut skipped = 0u32;

    for fw in firewalls {
        // Skip firewalls without IP address
        if fw.ip_address.is_empty() {
            skipped += 1;
            continue;
        }

        // Check if connection already exists (by hostname or IP)
        let existing = existing_connections.iter().find(|c| {
            c.host == fw.ip_address
                || c.host == fw.hostname
                || c.name == fw.hostname
        });

        // Determine color based on model
        let color = if fw.model.contains("5") {
            "#3b82f6" // Blue for 5000 series
        } else if fw.model.contains("8") {
            "#8b5cf6" // Purple for 800 series
        } else if fw.model.contains("4") {
            "#06b6d4" // Cyan for 400 series
        } else if fw.model.contains("2") || fw.model.contains("3") {
            "#10b981" // Green for 200/300 series
        } else {
            "#6366f1" // Indigo for others
        };

        // Build notes with device info
        let notes = format!(
            "Model: {}\nSerial: {}\nVersion: {}\nHA State: {}\nDevice Group: {}",
            fw.model,
            fw.serial,
            fw.sw_version,
            fw.ha_state.as_deref().unwrap_or("N/A"),
            fw.device_group.as_deref().unwrap_or("N/A")
        );

        if let Some(conn) = existing {
            // Update existing connection with latest info
            let input = GhostConnectionInput {
                id: Some(conn.id.clone()),
                name: fw.hostname.clone(),
                host: if fw.ip_address.is_empty() {
                    conn.host.clone()
                } else {
                    fw.ip_address.clone()
                },
                port: Some(conn.port),
                username: conn.username.clone(),
                auth_type: conn.auth_type.clone(),
                password: None, // Keep existing password
                private_key_path: conn.private_key_path.clone(),
                passphrase: None,
                group_id: Some(group_id.clone()),
                jump_host_id: conn.jump_host_id.clone(),
                startup_command: conn.startup_command.clone(),
                environment_vars: None,
                color_tag: Some(color.to_string()),
                notes: Some(notes),
                algorithm_preferences: None,
                compat_profile: conn.compat_profile.clone(),
                legacy_nxos_tagged: conn.legacy_nxos_tagged.map(|v| v != 0),
                allow_legacy_fallback: conn.allow_legacy_fallback.map(|v| v != 0),
                refuse_legacy_crypto: conn.refuse_legacy_crypto.map(|v| v != 0),
            };

            state
                .db
                .save_ghost_connection(input, &vault)
                .await
                .map_err(|e| e.to_string())?;

            updated += 1;
        } else {
            // Create new connection
            let input = GhostConnectionInput {
                id: None,
                name: fw.hostname.clone(),
                host: fw.ip_address.clone(),
                port: Some(22),
                username: username.clone(),
                auth_type: "password".to_string(),
                password: None,
                private_key_path: None,
                passphrase: None,
                group_id: Some(group_id.clone()),
                jump_host_id: None,
                startup_command: None,
                environment_vars: None,
                color_tag: Some(color.to_string()),
                notes: Some(notes),
                algorithm_preferences: None,
                compat_profile: Some("modern_strict".to_string()),
                legacy_nxos_tagged: None,
                allow_legacy_fallback: None,
                refuse_legacy_crypto: None,
            };

            state
                .db
                .save_ghost_connection(input, &vault)
                .await
                .map_err(|e| e.to_string())?;

            synced += 1;
        }
    }

    tracing::info!(
        "Panorama sync complete: {} synced, {} updated, {} skipped",
        synced,
        updated,
        skipped
    );

    Ok(PanoramaSyncResult {
        group_id,
        group_name: "Palo Alto".to_string(),
        firewalls_synced: synced,
        firewalls_updated: updated,
        firewalls_skipped: skipped,
        panorama_connections_created: init_result.panorama_connections_created,
    })
}

/// Get sync status - check if Panorama is configured
#[tauri::command]
pub async fn ghost_get_panorama_sync_status(
    panorama_state: tauri::State<'_, Arc<PanoramaState>>,
) -> Result<PanoramaSyncStatus, String> {
    let config = panorama_state.get_config();

    Ok(PanoramaSyncStatus {
        panorama_configured: config.is_some(),
        panorama_host: config.as_ref().map(|c| c.host.clone()),
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PanoramaSyncStatus {
    pub panorama_configured: bool,
    pub panorama_host: Option<String>,
}

/// Default connection groups for organization
pub const DEFAULT_GROUPS: &[(&str, &str, &str, i32)] = &[
    // (name, icon, color, sort_order)
    ("Panorama", "server", "#f97316", 0),       // Orange
    ("Datacenter", "building-2", "#3b82f6", 1), // Blue
    ("Edge", "globe", "#10b981", 2),            // Green
    ("Test", "flask-conical", "#ffcc00", 3),    // Yellow
];

/// Result of initializing default groups
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitGroupsResult {
    pub groups_created: u32,
    pub groups_existed: u32,
    pub test_devices_created: u32,
}

/// Initialize default connection groups
#[tauri::command]
pub async fn ghost_init_default_groups() -> Result<InitGroupsResult, String> {
    // Ensure GHOST is initialized
    if !crate::ghost::is_ghost_initialized() {
        return Err("GHOST module not initialized. Please wait for initialization to complete.".to_string());
    }

    let state = get_ghost_state().read().await;
    let vault = GhostVault::with_machine_key()
        .map_err(|e| format!("Failed to create GhostVault: {}", e))?;

    // Get existing groups
    let existing_groups = state
        .db
        .get_ghost_connection_groups()
        .await
        .map_err(|e| e.to_string())?;

    let mut groups_created = 0u32;
    let mut groups_existed = 0u32;
    let mut test_group_id: Option<String> = None;

    // Create default groups if they don't exist
    for (name, icon, color, sort_order) in DEFAULT_GROUPS {
        let exists = existing_groups.iter().find(|g| g.name == *name);

        if let Some(group) = exists {
            groups_existed += 1;
            if *name == "Test" {
                test_group_id = Some(group.id.clone());
            }
        } else {
            let group = state
                .db
                .save_ghost_connection_group(GhostGroupInput {
                    id: None,
                    name: name.to_string(),
                    parent_id: None,
                    icon: Some(icon.to_string()),
                    color: Some(color.to_string()),
                    sort_order: Some(*sort_order),
                })
                .await
                .map_err(|e| e.to_string())?;

            tracing::info!("Created '{}' group with ID: {}", name, group.id);
            groups_created += 1;

            if *name == "Test" {
                test_group_id = Some(group.id);
            }
        }
    }

    // Create test lab device connections if we have a Test group
    let mut test_devices_created = 0u32;
    if let Some(group_id) = test_group_id {
        let connections = state
            .db
            .get_ghost_connections()
            .await
            .map_err(|e| e.to_string())?;

        for (name, hostname, ip) in TEST_LAB_DEVICES {
            let exists = connections.iter().any(|c| c.host == *ip || c.host == *hostname);
            if !exists {
                let input = GhostConnectionInput {
                    id: None,
                    name: name.to_string(),
                    host: ip.to_string(),
                    port: Some(22),
                    username: "admin".to_string(),
                    auth_type: "password".to_string(),
                    password: None,
                    private_key_path: None,
                    passphrase: None,
                    group_id: Some(group_id.clone()),
                    jump_host_id: None,
                    startup_command: None,
                    environment_vars: None,
                    color_tag: Some("#ffcc00".to_string()), // Yellow for test devices
                    notes: Some(format!("Test Lab Device - {} ({})", hostname, ip)),
                    algorithm_preferences: None,
                    compat_profile: Some("modern_strict".to_string()),
                    legacy_nxos_tagged: None,
                    allow_legacy_fallback: None,
                    refuse_legacy_crypto: None,
                };

                state
                    .db
                    .save_ghost_connection(input, &vault)
                    .await
                    .map_err(|e| e.to_string())?;

                test_devices_created += 1;
                tracing::info!("Created test lab connection: {} ({})", name, ip);
            }
        }
    }

    Ok(InitGroupsResult {
        groups_created,
        groups_existed,
        test_devices_created,
    })
}
