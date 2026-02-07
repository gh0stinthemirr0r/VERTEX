//! Tauri Commands Module
//!
//! Exposes all diagnostic functionality to the Svelte frontend.
//! All commands are async and thread-safe using tokio::sync::Mutex.

use super::diagnostics::{
    get_baseline_commands, get_loop_commands, CommandResult, DiagnosticState, DiagnosticSummary,
};
use super::logger::DiagnosticLogger;
use super::ssh::{execute_commands_concurrent, PaloAltoSshClient, SshConfig};
use chrono::Local;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;
use tauri::{Emitter, State, AppHandle};
use tokio::sync::Mutex;

/// Default number of concurrent SSH connections for command execution
pub const DEFAULT_CONCURRENCY: usize = 5;

/// Connection credentials from frontend
#[derive(Debug, Deserialize)]
pub struct ConnectionCredentials {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
}

/// Connection status response
#[derive(Debug, Serialize)]
pub struct ConnectionStatus {
    pub connected: bool,
    pub hostname: Option<String>,
    pub firewall_hostname: Option<String>,
    pub error: Option<String>,
}

/// Progress update event payload
#[derive(Debug, Clone, Serialize)]
pub struct ProgressUpdate {
    pub phase: String,
    pub current: u32,
    pub total: u32,
    pub iteration: Option<u32>,
    pub command_name: String,
    pub status: String,
}

/// Global SSH client state - using tokio::sync::Mutex for async
pub struct SshClientState {
    pub client: Arc<Mutex<Option<PaloAltoSshClient>>>,
    pub config: Arc<Mutex<Option<SshConfig>>>,
}

impl Default for SshClientState {
    fn default() -> Self {
        Self {
            client: Arc::new(Mutex::new(None)),
            config: Arc::new(Mutex::new(None)),
        }
    }
}

/// Get the default logs directory in user's Documents folder
fn get_logs_dir() -> std::path::PathBuf {
    if let Some(docs_dir) = dirs::document_dir() {
        docs_dir.join("VERTEX").join("PA-DIAG").join("Logs")
    } else if let Some(home_dir) = dirs::home_dir() {
        home_dir.join("VERTEX").join("PA-DIAG").join("Logs")
    } else {
        std::path::PathBuf::from("VERTEX/PA-DIAG/Logs")
    }
}

/// Write to runtime log (shared with main.rs)
fn write_runtime_log(message: &str) {
    use std::fs::{self, OpenOptions};
    use std::io::Write as IoWrite;

    let log_path = get_logs_dir().join("runtime.log");

    if let Some(parent) = log_path.parent() {
        let _ = fs::create_dir_all(parent);
    }

    if let Ok(mut file) = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log_path)
    {
        let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
        let _ = writeln!(file, "[{}] {}", timestamp, message);
    }
}

/// Connect to the firewall
#[tauri::command]
pub async fn connect_firewall(
    credentials: ConnectionCredentials,
    ssh_state: State<'_, SshClientState>,
    _app: AppHandle,
) -> Result<ConnectionStatus, String> {
    write_runtime_log(&format!(
        "connect_firewall called: host={}, port={}, user={}",
        credentials.host, credentials.port, credentials.username
    ));

    log::info!(
        "Connecting to firewall: {}:{}",
        credentials.host,
        credentials.port
    );

    let host_clone = credentials.host.clone();

    // Create SSH config
    let config = SshConfig {
        host: credentials.host.clone(),
        port: credentials.port,
        username: credentials.username.clone(),
        password: credentials.password.clone(),
        connection_timeout: Duration::from_secs(30),
        command_timeout: Duration::from_secs(120),
        max_retries: 3,
    };

    write_runtime_log("SSH config created, creating client...");

    // Create SSH client
    let mut client = PaloAltoSshClient::new(config.clone());

    write_runtime_log("Attempting connection...");

    // Connect (native async, no spawn_blocking needed)
    match client.connect().await {
        Ok(()) => {
            write_runtime_log("SSH connection successful!");

            // Get firewall hostname
            let firewall_hostname = client.get_firewall_hostname().await;
            write_runtime_log(&format!("Firewall hostname: {:?}", firewall_hostname));

            // Store client and config in state
            let mut client_guard = ssh_state.client.lock().await;
            *client_guard = Some(client);

            let mut config_guard = ssh_state.config.lock().await;
            *config_guard = Some(config);

            write_runtime_log("Client and config stored successfully!");

            Ok(ConnectionStatus {
                connected: true,
                hostname: Some(host_clone),
                firewall_hostname,
                error: None,
            })
        }
        Err(e) => {
            write_runtime_log(&format!("SSH connection error: {}", e));
            Ok(ConnectionStatus {
                connected: false,
                hostname: None,
                firewall_hostname: None,
                error: Some(e.to_string()),
            })
        }
    }
}

/// Disconnect from the firewall
#[tauri::command]
pub async fn disconnect_firewall(ssh_state: State<'_, SshClientState>) -> Result<bool, String> {
    let mut client_guard = ssh_state.client.lock().await;

    if let Some(client) = client_guard.as_mut() {
        client.disconnect().await;
    }
    *client_guard = None;

    Ok(true)
}

/// Get current connection status
#[tauri::command]
pub async fn get_connection_status(
    ssh_state: State<'_, SshClientState>,
) -> Result<ConnectionStatus, String> {
    let client_guard = ssh_state.client.lock().await;

    if let Some(client) = client_guard.as_ref() {
        Ok(ConnectionStatus {
            connected: client.is_connected(),
            hostname: None,
            firewall_hostname: client.hostname().map(|s| s.to_string()),
            error: None,
        })
    } else {
        Ok(ConnectionStatus {
            connected: false,
            hostname: None,
            firewall_hostname: None,
            error: None,
        })
    }
}

/// Parse interface names from 'show interface all' output
fn parse_interfaces(output: &str) -> Vec<String> {
    let mut interfaces = Vec::new();

    for line in output.lines() {
        let trimmed = line.trim();
        // Only ethernet and ae (aggregate) interfaces - skip vlan, tunnel, loopback
        if trimmed.starts_with("ethernet") || trimmed.starts_with("ae") {
            // Extract just the interface name (first word)
            if let Some(iface) = trimmed.split_whitespace().next() {
                interfaces.push(iface.to_string());
            }
        }
    }

    interfaces
}

/// Execute dynamic QoS interface commands
async fn execute_qos_interfaces(
    client: &mut PaloAltoSshClient,
    timeout: Duration,
) -> Result<String, String> {
    // First get the interface list
    let iface_output = client
        .execute_command("show interface all", Duration::from_secs(60))
        .await
        .map_err(|e| e.to_string())?;

    let interfaces = parse_interfaces(&iface_output.output);

    if interfaces.is_empty() {
        return Ok("No interfaces found".to_string());
    }

    let mut combined_output = format!("=== QoS Statistics for {} interfaces ===\n\n", interfaces.len());

    for iface in interfaces {
        let cmd = format!("show qos interface {}", iface);
        combined_output.push_str(&format!("--- {} ---\n", cmd));

        match client.execute_command(&cmd, timeout).await {
            Ok(output) => {
                if output.output.trim().is_empty() {
                    combined_output.push_str("(no QoS data)\n");
                } else {
                    combined_output.push_str(&output.output);
                }
            }
            Err(e) => {
                combined_output.push_str(&format!("Error: {}\n", e));
            }
        }
        combined_output.push_str("\n");
    }

    Ok(combined_output)
}

/// Run baseline diagnostics with concurrent execution
#[tauri::command]
pub async fn run_baseline_diagnostics(
    concurrency: Option<usize>,
    ssh_state: State<'_, SshClientState>,
    diag_state: State<'_, DiagnosticState>,
    app: AppHandle,
) -> Result<Vec<CommandResult>, String> {
    diag_state.reset();
    diag_state.set_running(true);

    let max_concurrent = concurrency.unwrap_or(DEFAULT_CONCURRENCY);
    let commands = get_baseline_commands();
    let total = commands.len() as u32;
    let mut results = Vec::new();

    log::info!("run_baseline_diagnostics: concurrency={}, max_concurrent={}",
        concurrency.unwrap_or(0), max_concurrent);

    // Get the SSH config from stored state
    let ssh_config = {
        let config_guard = ssh_state.config.lock().await;
        config_guard.clone()
    };

    log::info!("SSH config available: {}", ssh_config.is_some());

    // Verify we're connected
    {
        let client_guard = ssh_state.client.lock().await;
        if client_guard.is_none() {
            diag_state.set_running(false);
            return Err("Not connected to firewall".to_string());
        }
    }

    // Separate dynamic commands (need special handling) from regular commands
    let mut dynamic_commands = Vec::new();
    let mut regular_commands = Vec::new();

    for (idx, cmd) in commands.iter().enumerate() {
        if cmd.command == "[DYNAMIC:QOS_INTERFACES]" {
            dynamic_commands.push((idx, cmd.clone()));
        } else {
            regular_commands.push((idx, cmd.clone()));
        }
    }

    log::info!("Regular commands: {}, Dynamic commands: {}",
        regular_commands.len(), dynamic_commands.len());

    // If concurrent execution is enabled and we have config, use batch processing
    if max_concurrent > 1 && ssh_config.is_some() {
        log::info!("Using CONCURRENT execution with {} parallel connections", max_concurrent);
        let config = ssh_config.unwrap();

        // Process regular commands in concurrent batches
        let batch_size = max_concurrent;
        let mut processed = 0;

        for chunk in regular_commands.chunks(batch_size) {
            if diag_state.should_stop() {
                break;
            }

            // Emit progress for batch start
            let _ = app.emit(
                "diagnostic-progress",
                ProgressUpdate {
                    phase: "baseline".to_string(),
                    current: (processed + 1) as u32,
                    total,
                    iteration: None,
                    command_name: format!("Batch of {} commands", chunk.len()),
                    status: "running".to_string(),
                },
            );

            // Prepare commands for concurrent execution
            let batch_commands: Vec<(usize, String, Duration)> = chunk
                .iter()
                .map(|(idx, cmd)| (*idx, cmd.command.clone(), Duration::from_secs(cmd.timeout_secs)))
                .collect();

            // Execute batch concurrently
            let batch_results = execute_commands_concurrent(
                config.clone(),
                batch_commands,
                max_concurrent,
            )
            .await;

            // Process results and emit them
            for concurrent_result in batch_results {
                let original_cmd = &commands[concurrent_result.index];

                let result = CommandResult {
                    name: original_cmd.name.clone(),
                    command: original_cmd.command.clone(),
                    category: original_cmd.category.to_string(),
                    output: concurrent_result.output.output,
                    duration_ms: concurrent_result.output.duration.as_millis() as u64,
                    success: concurrent_result.success,
                    error: concurrent_result.error,
                    timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                };

                let _ = app.emit("command-result", &result);
                results.push(result);
                processed += 1;

                // Emit individual progress
                let _ = app.emit(
                    "diagnostic-progress",
                    ProgressUpdate {
                        phase: "baseline".to_string(),
                        current: processed as u32,
                        total,
                        iteration: None,
                        command_name: original_cmd.name.clone(),
                        status: "complete".to_string(),
                    },
                );
            }
        }

        // Handle dynamic commands sequentially using the main client
        for (_idx, cmd) in dynamic_commands {
            if diag_state.should_stop() {
                break;
            }

            let _ = app.emit(
                "diagnostic-progress",
                ProgressUpdate {
                    phase: "baseline".to_string(),
                    current: (processed + 1) as u32,
                    total,
                    iteration: None,
                    command_name: cmd.name.clone(),
                    status: "running".to_string(),
                },
            );

            let timeout = Duration::from_secs(cmd.timeout_secs);
            let start_time = std::time::Instant::now();

            let result = {
                let mut client_guard = ssh_state.client.lock().await;
                if let Some(client) = client_guard.as_mut() {
                    match execute_qos_interfaces(client, timeout).await {
                        Ok(output) => CommandResult {
                            name: cmd.name.clone(),
                            command: "show qos interface <all>".to_string(),
                            category: cmd.category.to_string(),
                            output,
                            duration_ms: start_time.elapsed().as_millis() as u64,
                            success: true,
                            error: None,
                            timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                        },
                        Err(e) => CommandResult {
                            name: cmd.name.clone(),
                            command: "show qos interface <all>".to_string(),
                            category: cmd.category.to_string(),
                            output: String::new(),
                            duration_ms: start_time.elapsed().as_millis() as u64,
                            success: false,
                            error: Some(e),
                            timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                        },
                    }
                } else {
                    CommandResult {
                        name: cmd.name.clone(),
                        command: "show qos interface <all>".to_string(),
                        category: cmd.category.to_string(),
                        output: String::new(),
                        duration_ms: 0,
                        success: false,
                        error: Some("Not connected".to_string()),
                        timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                    }
                }
            };

            let _ = app.emit("command-result", &result);
            results.push(result);
            processed += 1;
        }
    } else {
        // Sequential execution fallback (when concurrency=1 or no config)
        log::info!("Using SEQUENTIAL execution (max_concurrent={}, config_available={})",
            max_concurrent, ssh_config.is_some());
        for (idx, cmd) in commands.iter().enumerate() {
            if diag_state.should_stop() {
                break;
            }

            let _ = app.emit(
                "diagnostic-progress",
                ProgressUpdate {
                    phase: "baseline".to_string(),
                    current: (idx + 1) as u32,
                    total,
                    iteration: None,
                    command_name: cmd.name.clone(),
                    status: "running".to_string(),
                },
            );

            let cmd_clone = cmd.clone();
            let timeout = Duration::from_secs(cmd_clone.timeout_secs);
            let start_time = std::time::Instant::now();

            let result = {
                let mut client_guard = ssh_state.client.lock().await;

                if let Some(client) = client_guard.as_mut() {
                    if cmd_clone.command == "[DYNAMIC:QOS_INTERFACES]" {
                        match execute_qos_interfaces(client, timeout).await {
                            Ok(output) => CommandResult {
                                name: cmd_clone.name,
                                command: "show qos interface <all>".to_string(),
                                category: cmd_clone.category.to_string(),
                                output,
                                duration_ms: start_time.elapsed().as_millis() as u64,
                                success: true,
                                error: None,
                                timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                            },
                            Err(e) => CommandResult {
                                name: cmd_clone.name,
                                command: "show qos interface <all>".to_string(),
                                category: cmd_clone.category.to_string(),
                                output: String::new(),
                                duration_ms: start_time.elapsed().as_millis() as u64,
                                success: false,
                                error: Some(e),
                                timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                            },
                        }
                    } else {
                        match client.execute_command(&cmd_clone.command, timeout).await {
                            Ok(output) => CommandResult {
                                name: cmd_clone.name,
                                command: cmd_clone.command,
                                category: cmd_clone.category.to_string(),
                                output: output.output,
                                duration_ms: output.duration.as_millis() as u64,
                                success: true,
                                error: None,
                                timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                            },
                            Err(e) => CommandResult {
                                name: cmd_clone.name,
                                command: cmd_clone.command,
                                category: cmd_clone.category.to_string(),
                                output: String::new(),
                                duration_ms: 0,
                                success: false,
                                error: Some(e.to_string()),
                                timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                            },
                        }
                    }
                } else {
                    CommandResult {
                        name: cmd_clone.name,
                        command: cmd_clone.command,
                        category: cmd_clone.category.to_string(),
                        output: String::new(),
                        duration_ms: 0,
                        success: false,
                        error: Some("Not connected".to_string()),
                        timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                    }
                }
            };

            let _ = app.emit("command-result", &result);
            results.push(result);

            // Small delay between sequential commands
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }

    // Sort results by original index to maintain order
    results.sort_by(|a, b| {
        let idx_a = commands.iter().position(|c| c.name == a.name).unwrap_or(0);
        let idx_b = commands.iter().position(|c| c.name == b.name).unwrap_or(0);
        idx_a.cmp(&idx_b)
    });

    diag_state.set_running(false);
    Ok(results)
}

/// Commands that require specific timing delays (run sequentially)
const DELAY_REQUIRED_COMMANDS: &[(&str, u64)] = &[
    ("Global Counters (Delta)", 4000),
    ("Resource Monitor (Last 60s)", 6000),
    ("POW Status", 28000),
];

/// Check if a command requires a delay
fn get_command_delay(name: &str) -> Option<u64> {
    DELAY_REQUIRED_COMMANDS.iter()
        .find(|(n, _)| *n == name)
        .map(|(_, delay)| *delay)
}

/// Run loop diagnostics with iteration control and concurrent execution
/// Commands with timing requirements run sequentially; others run concurrently
#[tauri::command]
pub async fn run_loop_diagnostics(
    max_iterations: u32,
    concurrency: Option<usize>,
    ssh_state: State<'_, SshClientState>,
    diag_state: State<'_, DiagnosticState>,
    app: AppHandle,
) -> Result<Vec<Vec<CommandResult>>, String> {
    diag_state.reset();
    diag_state.set_running(true);

    let max_concurrent = concurrency.unwrap_or(DEFAULT_CONCURRENCY);
    let commands = get_loop_commands();
    let total_commands = commands.len() as u32;
    let mut all_iterations = Vec::new();

    // Get SSH config for concurrent execution
    let ssh_config = {
        let config_guard = ssh_state.config.lock().await;
        config_guard.clone()
    };

    // Verify connection
    {
        let client_guard = ssh_state.client.lock().await;
        if client_guard.is_none() {
            diag_state.set_running(false);
            return Err("Not connected to firewall".to_string());
        }
    }

    // Separate commands into concurrent and sequential groups
    let mut concurrent_commands: Vec<(usize, super::diagnostics::DiagnosticCommand)> = Vec::new();
    let mut sequential_commands: Vec<(usize, super::diagnostics::DiagnosticCommand, u64)> = Vec::new();

    for (idx, cmd) in commands.iter().enumerate() {
        if let Some(delay) = get_command_delay(&cmd.name) {
            sequential_commands.push((idx, cmd.clone(), delay));
        } else if cmd.command != "[DYNAMIC:QOS_INTERFACES]" {
            concurrent_commands.push((idx, cmd.clone()));
        } else {
            // Dynamic commands go sequential with no delay
            sequential_commands.push((idx, cmd.clone(), 0));
        }
    }

    log::info!("Loop diagnostics: {} concurrent commands, {} sequential commands",
        concurrent_commands.len(), sequential_commands.len());

    let stop_flag = diag_state.stop_flag.clone();

    for iteration in 1..=max_iterations {
        if stop_flag.load(std::sync::atomic::Ordering::SeqCst) {
            log::info!("Loop diagnostics stopped at iteration {}", iteration);
            break;
        }

        diag_state.increment_iteration();
        let mut iteration_results: Vec<(usize, CommandResult)> = Vec::new();

        // Emit iteration start
        let _ = app.emit(
            "iteration-start",
            serde_json::json!({
                "iteration": iteration,
                "total": max_iterations
            }),
        );

        // Run concurrent commands first (if we have config for concurrent execution)
        if max_concurrent > 1 && ssh_config.is_some() && !concurrent_commands.is_empty() {
            let config = ssh_config.as_ref().unwrap();

            // Emit progress for concurrent batch
            let _ = app.emit(
                "diagnostic-progress",
                ProgressUpdate {
                    phase: "loop".to_string(),
                    current: 1,
                    total: total_commands,
                    iteration: Some(iteration),
                    command_name: format!("Running {} commands concurrently", concurrent_commands.len()),
                    status: "running".to_string(),
                },
            );

            // Prepare commands for concurrent execution
            let batch_commands: Vec<(usize, String, Duration)> = concurrent_commands
                .iter()
                .map(|(idx, cmd)| (*idx, cmd.command.clone(), Duration::from_secs(cmd.timeout_secs)))
                .collect();

            // Execute concurrently
            let batch_results = execute_commands_concurrent(
                config.clone(),
                batch_commands,
                max_concurrent,
            ).await;

            // Process results
            for concurrent_result in batch_results {
                let original_cmd = &commands[concurrent_result.index];

                let result = CommandResult {
                    name: original_cmd.name.clone(),
                    command: original_cmd.command.clone(),
                    category: original_cmd.category.to_string(),
                    output: concurrent_result.output.output,
                    duration_ms: concurrent_result.output.duration.as_millis() as u64,
                    success: concurrent_result.success,
                    error: concurrent_result.error,
                    timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                };

                let _ = app.emit("command-result", &result);
                iteration_results.push((concurrent_result.index, result));
            }
        } else {
            // Fallback: run concurrent commands sequentially if no config
            for (idx, cmd) in &concurrent_commands {
                if stop_flag.load(std::sync::atomic::Ordering::SeqCst) {
                    break;
                }

                let _ = app.emit(
                    "diagnostic-progress",
                    ProgressUpdate {
                        phase: "loop".to_string(),
                        current: (*idx + 1) as u32,
                        total: total_commands,
                        iteration: Some(iteration),
                        command_name: cmd.name.clone(),
                        status: "running".to_string(),
                    },
                );

                let timeout = Duration::from_secs(cmd.timeout_secs);
                let result = {
                    let mut client_guard = ssh_state.client.lock().await;
                    if let Some(client) = client_guard.as_mut() {
                        match client.execute_command(&cmd.command, timeout).await {
                            Ok(output) => CommandResult {
                                name: cmd.name.clone(),
                                command: cmd.command.clone(),
                                category: cmd.category.to_string(),
                                output: output.output,
                                duration_ms: output.duration.as_millis() as u64,
                                success: true,
                                error: None,
                                timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                            },
                            Err(e) => CommandResult {
                                name: cmd.name.clone(),
                                command: cmd.command.clone(),
                                category: cmd.category.to_string(),
                                output: String::new(),
                                duration_ms: 0,
                                success: false,
                                error: Some(e.to_string()),
                                timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                            },
                        }
                    } else {
                        CommandResult {
                            name: cmd.name.clone(),
                            command: cmd.command.clone(),
                            category: cmd.category.to_string(),
                            output: String::new(),
                            duration_ms: 0,
                            success: false,
                            error: Some("Not connected".to_string()),
                            timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                        }
                    }
                };

                let _ = app.emit("command-result", &result);
                iteration_results.push((*idx, result));
            }
        }

        // Run sequential commands with their specific delays
        for (idx, cmd, delay_ms) in &sequential_commands {
            if stop_flag.load(std::sync::atomic::Ordering::SeqCst) {
                break;
            }

            let _ = app.emit(
                "diagnostic-progress",
                ProgressUpdate {
                    phase: "loop".to_string(),
                    current: (*idx + 1) as u32,
                    total: total_commands,
                    iteration: Some(iteration),
                    command_name: cmd.name.clone(),
                    status: "running".to_string(),
                },
            );

            let timeout = Duration::from_secs(cmd.timeout_secs);
            let start_time = std::time::Instant::now();

            let result = {
                let mut client_guard = ssh_state.client.lock().await;
                if let Some(client) = client_guard.as_mut() {
                    if cmd.command == "[DYNAMIC:QOS_INTERFACES]" {
                        match execute_qos_interfaces(client, timeout).await {
                            Ok(output) => CommandResult {
                                name: cmd.name.clone(),
                                command: "show qos interface <all>".to_string(),
                                category: cmd.category.to_string(),
                                output,
                                duration_ms: start_time.elapsed().as_millis() as u64,
                                success: true,
                                error: None,
                                timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                            },
                            Err(e) => CommandResult {
                                name: cmd.name.clone(),
                                command: "show qos interface <all>".to_string(),
                                category: cmd.category.to_string(),
                                output: String::new(),
                                duration_ms: start_time.elapsed().as_millis() as u64,
                                success: false,
                                error: Some(e),
                                timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                            },
                        }
                    } else {
                        match client.execute_command(&cmd.command, timeout).await {
                            Ok(output) => CommandResult {
                                name: cmd.name.clone(),
                                command: cmd.command.clone(),
                                category: cmd.category.to_string(),
                                output: output.output,
                                duration_ms: output.duration.as_millis() as u64,
                                success: true,
                                error: None,
                                timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                            },
                            Err(e) => CommandResult {
                                name: cmd.name.clone(),
                                command: cmd.command.clone(),
                                category: cmd.category.to_string(),
                                output: String::new(),
                                duration_ms: 0,
                                success: false,
                                error: Some(e.to_string()),
                                timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                            },
                        }
                    }
                } else {
                    CommandResult {
                        name: cmd.name.clone(),
                        command: cmd.command.clone(),
                        category: cmd.category.to_string(),
                        output: String::new(),
                        duration_ms: 0,
                        success: false,
                        error: Some("Not connected".to_string()),
                        timestamp: Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
                    }
                }
            };

            let _ = app.emit("command-result", &result);
            iteration_results.push((*idx, result));

            // Apply the specific delay for this command
            if *delay_ms > 0 {
                tokio::time::sleep(Duration::from_millis(*delay_ms)).await;
            }
        }

        // Sort results by original index to maintain order
        iteration_results.sort_by_key(|(idx, _)| *idx);
        let sorted_results: Vec<CommandResult> = iteration_results.into_iter().map(|(_, r)| r).collect();

        all_iterations.push(sorted_results);

        // Emit iteration complete
        let _ = app.emit(
            "iteration-complete",
            serde_json::json!({
                "iteration": iteration,
                "total": max_iterations
            }),
        );
    }

    diag_state.set_running(false);
    Ok(all_iterations)
}

/// Stop running diagnostics
#[tauri::command]
pub async fn stop_diagnostics(diag_state: State<'_, DiagnosticState>) -> Result<bool, String> {
    diag_state.request_stop();
    Ok(true)
}

/// Get the default log directory path
#[tauri::command]
pub async fn pa_diag_get_log_directory() -> Result<String, String> {
    let log_dir = get_logs_dir();
    Ok(log_dir.to_string_lossy().to_string())
}

/// Open the log directory in file explorer
#[tauri::command]
pub async fn pa_diag_open_log_directory() -> Result<(), String> {
    let log_dir = get_logs_dir();

    // Ensure directory exists
    std::fs::create_dir_all(&log_dir).map_err(|e| e.to_string())?;

    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(&log_dir)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&log_dir)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&log_dir)
            .spawn()
            .map_err(|e| e.to_string())?;
    }

    Ok(())
}

/// Get the log file path (legacy alias)
#[tauri::command]
pub async fn get_log_path() -> Result<String, String> {
    pa_diag_get_log_directory().await
}

/// Export result structure
#[derive(Debug, Serialize)]
pub struct ExportResult {
    pub success: bool,
    pub path: String,
    pub format: String,
    pub error: Option<String>,
}

/// Export logs to file - supports log, html, pdf, json formats
#[tauri::command]
pub async fn export_logs(
    summary: DiagnosticSummary,
    format: String,
) -> Result<ExportResult, String> {
    let logger = DiagnosticLogger::new(&summary.firewall_host)?;

    let result = match format.as_str() {
        "log" | "txt" => {
            match logger.write_text_log(&summary) {
                Ok(path) => ExportResult {
                    success: true,
                    path,
                    format: "log".to_string(),
                    error: None,
                },
                Err(e) => ExportResult {
                    success: false,
                    path: String::new(),
                    format: "log".to_string(),
                    error: Some(e),
                },
            }
        }
        "html" => {
            match logger.write_html_report(&summary) {
                Ok(path) => ExportResult {
                    success: true,
                    path,
                    format: "html".to_string(),
                    error: None,
                },
                Err(e) => ExportResult {
                    success: false,
                    path: String::new(),
                    format: "html".to_string(),
                    error: Some(e),
                },
            }
        }
        "pdf" => {
            // Generate print-optimized HTML that can be opened in browser and printed to PDF
            match logger.write_pdf_report(&summary) {
                Ok(path) => ExportResult {
                    success: true,
                    path,
                    format: "pdf".to_string(),
                    error: None,
                },
                Err(e) => ExportResult {
                    success: false,
                    path: String::new(),
                    format: "pdf".to_string(),
                    error: Some(e),
                },
            }
        }
        "json" => {
            match logger.write_json_log(&summary) {
                Ok(path) => ExportResult {
                    success: true,
                    path,
                    format: "json".to_string(),
                    error: None,
                },
                Err(e) => ExportResult {
                    success: false,
                    path: String::new(),
                    format: "json".to_string(),
                    error: Some(e),
                },
            }
        }
        "csv" => {
            match logger.write_csv_export(&summary) {
                Ok(path) => ExportResult {
                    success: true,
                    path,
                    format: "csv".to_string(),
                    error: None,
                },
                Err(e) => ExportResult {
                    success: false,
                    path: String::new(),
                    format: "csv".to_string(),
                    error: Some(e),
                },
            }
        }
        "all" => {
            // Export all formats (log, html, json, csv)
            let log_result = logger.write_text_log(&summary);
            let html_result = logger.write_html_report(&summary);
            let json_result = logger.write_json_log(&summary);
            let csv_result = logger.write_csv_export(&summary);

            let html_path = html_result.unwrap_or_default();
            let mut errors = Vec::new();

            if log_result.is_err() {
                errors.push("log");
            }
            if html_path.is_empty() {
                errors.push("html");
            }
            if json_result.is_err() {
                errors.push("json");
            }
            if csv_result.is_err() {
                errors.push("csv");
            }

            if errors.is_empty() {
                ExportResult {
                    success: true,
                    path: html_path,
                    format: "all".to_string(),
                    error: None,
                }
            } else {
                ExportResult {
                    success: false,
                    path: String::new(),
                    format: "all".to_string(),
                    error: Some(format!("Failed to export: {}", errors.join(", "))),
                }
            }
        }
        _ => ExportResult {
            success: false,
            path: String::new(),
            format: format.clone(),
            error: Some(format!("Unknown format: {}", format)),
        },
    };

    Ok(result)
}

/// Open file in system default application
#[tauri::command]
pub async fn open_file(path: String) -> Result<bool, String> {
    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(&path)
            .spawn()
            .map_err(|e| format!("Failed to open file: {}", e))?;
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&path)
            .spawn()
            .map_err(|e| format!("Failed to open file: {}", e))?;
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&path)
            .spawn()
            .map_err(|e| format!("Failed to open file: {}", e))?;
    }

    Ok(true)
}

/// Open folder containing the file
#[tauri::command]
pub async fn open_folder(path: String) -> Result<bool, String> {
    let folder = std::path::Path::new(&path)
        .parent()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or(path);

    #[cfg(target_os = "windows")]
    {
        std::process::Command::new("explorer")
            .arg(&folder)
            .spawn()
            .map_err(|e| format!("Failed to open folder: {}", e))?;
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&folder)
            .spawn()
            .map_err(|e| format!("Failed to open folder: {}", e))?;
    }

    #[cfg(target_os = "linux")]
    {
        std::process::Command::new("xdg-open")
            .arg(&folder)
            .spawn()
            .map_err(|e| format!("Failed to open folder: {}", e))?;
    }

    Ok(true)
}

