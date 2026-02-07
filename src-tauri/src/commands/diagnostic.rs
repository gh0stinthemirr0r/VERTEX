//! Diagnostic command handlers

use serde::{Deserialize, Serialize};
use tauri::State;

use crate::commands::session::AppState;
use crate::core::session::{BucketType, SystemIdentity, CommandRegistry};
use crate::core::findings::Finding;
use crate::parsers::{auto_parse, ParsedOutput};

/// Execute a command on a session
#[tauri::command]
pub async fn execute_command(
    state: State<'_, AppState>,
    session_id: String,
    command: String,
) -> std::result::Result<CommandExecutionResult, String> {
    let session = state.session_manager.get_session(&session_id)
        .ok_or_else(|| format!("Session {} not found", session_id))?;

    let start = std::time::Instant::now();
    let output = session.execute_command(&command).await
        .map_err(|e| e.to_string())?;

    let duration_ms = start.elapsed().as_millis() as u64;
    let parsed = auto_parse(&command, &output);

    Ok(CommandExecutionResult {
        command,
        raw_output: output,
        parsed_output: Some(parsed),
        duration_ms,
        success: true,
    })
}

/// Result of command execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandExecutionResult {
    pub command: String,
    pub raw_output: String,
    pub parsed_output: Option<ParsedOutput>,
    pub duration_ms: u64,
    pub success: bool,
}

/// Get system info for a session
#[tauri::command]
pub async fn get_system_info(
    state: State<'_, AppState>,
    session_id: String,
) -> std::result::Result<SystemIdentity, String> {
    let session = state.session_manager.get_session(&session_id)
        .ok_or_else(|| format!("Session {} not found", session_id))?;

    session.get_system_identity().await
        .map_err(|e| e.to_string())
}

/// Get findings for a session
#[tauri::command]
pub async fn get_findings(
    state: State<'_, AppState>,
    session_id: String,
) -> std::result::Result<Vec<Finding>, String> {
    let session = state.session_manager.get_session(&session_id)
        .ok_or_else(|| format!("Session {} not found", session_id))?;

    Ok(session.get_findings())
}

/// Bucket information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BucketInfo {
    pub bucket_type: BucketType,
    pub name: String,
    pub tier: u8,
    pub tier_name: String,
    pub commands: Vec<String>,
}

/// List all diagnostic buckets with commands from the registry
#[tauri::command]
pub async fn list_buckets() -> std::result::Result<Vec<BucketInfo>, String> {
    let registry = CommandRegistry::new();

    Ok(BucketType::all().iter().map(|bucket| {
        // Get bucket from registry with all commands
        let bucket_data = registry.get_bucket(bucket);

        let (name, commands) = match bucket_data {
            Some(b) => (
                b.name.clone(),
                b.commands.iter().map(|c| c.command.clone()).collect()
            ),
            None => (
                format!("{:?}", bucket),
                vec!["show system info".to_string()]
            ),
        };

        BucketInfo {
            bucket_type: *bucket,
            name,
            tier: bucket.tier(),
            tier_name: bucket.tier_name().to_string(),
            commands,
        }
    }).collect())
}
