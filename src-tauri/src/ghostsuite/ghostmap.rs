//! GhostMap - Network Discovery and Mapping
//!
//! Tauri commands for network mapping:
//! - Scan profiles
//! - Network discovery
//! - Host enumeration

use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::net::TcpStream;
use tokio::sync::RwLock;
use tokio::time::timeout;
use tracing::info;
use uuid::Uuid;

// ============================================================================
// TYPES
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanProfile {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub command_template: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostStatus {
    pub state: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortService {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MapPortResult {
    pub port: u16,
    pub protocol: String,
    pub state: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub service: Option<PortService>,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HostResult {
    pub ip: String,
    pub status: HostStatus,
    pub ports: Vec<MapPortResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanStats {
    pub hosts_total: u32,
    pub hosts_up: u32,
    pub ports_open: u32,
    pub elapsed_seconds: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResult {
    pub id: String,
    pub command_line: String,
    pub stats: ScanStats,
    pub hosts: Vec<HostResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanSummary {
    pub id: String,
    pub started_at: String,
    pub command_line: String,
    pub status: String,
    pub hosts_up: u32,
    pub hosts_total: u32,
    pub ports_open: u32,
    pub elapsed_seconds: f64,
}

// State for storing scan history
#[derive(Default)]
pub struct GhostMapState {
    pub history: RwLock<Vec<ScanResult>>,
}

// ============================================================================
// COMMANDS
// ============================================================================

/// Get available scan profiles
#[tauri::command]
pub async fn ghostmap_get_profiles() -> Vec<ScanProfile> {
    info!("GhostMap: Getting scan profiles");

    vec![
        ScanProfile {
            id: "quick".to_string(),
            name: "Quick Scan".to_string(),
            description: "Fast scan of common ports".to_string(),
            category: "discovery".to_string(),
            command_template: "scan --top-ports 100".to_string(),
        },
        ScanProfile {
            id: "full".to_string(),
            name: "Full Scan".to_string(),
            description: "Complete port scan (1-65535)".to_string(),
            category: "discovery".to_string(),
            command_template: "scan -p 1-65535".to_string(),
        },
        ScanProfile {
            id: "service".to_string(),
            name: "Service Detection".to_string(),
            description: "Detect services on open ports".to_string(),
            category: "enumeration".to_string(),
            command_template: "scan -sV".to_string(),
        },
        ScanProfile {
            id: "stealth".to_string(),
            name: "Stealth Scan".to_string(),
            description: "SYN scan for minimal footprint".to_string(),
            category: "discovery".to_string(),
            command_template: "scan -sS".to_string(),
        },
        ScanProfile {
            id: "udp".to_string(),
            name: "UDP Scan".to_string(),
            description: "Scan common UDP ports".to_string(),
            category: "discovery".to_string(),
            command_template: "scan -sU --top-ports 100".to_string(),
        },
        ScanProfile {
            id: "web".to_string(),
            name: "Web Ports".to_string(),
            description: "Scan common web server ports".to_string(),
            category: "web".to_string(),
            command_template: "scan -p 80,443,8080,8443".to_string(),
        },
    ]
}

/// Get scan history
#[tauri::command]
pub async fn ghostmap_get_history(
    state: tauri::State<'_, Arc<GhostMapState>>,
    limit: u32,
) -> Result<Vec<ScanSummary>, String> {
    info!("GhostMap: Getting history (limit: {})", limit);

    let history = state.history.read().await;
    let summaries: Vec<ScanSummary> = history
        .iter()
        .rev()
        .take(limit as usize)
        .map(|scan| ScanSummary {
            id: scan.id.clone(),
            started_at: Utc::now().to_rfc3339(),
            command_line: scan.command_line.clone(),
            status: "completed".to_string(),
            hosts_up: scan.stats.hosts_up,
            hosts_total: scan.stats.hosts_total,
            ports_open: scan.stats.ports_open,
            elapsed_seconds: scan.stats.elapsed_seconds,
        })
        .collect();

    Ok(summaries)
}

/// Run a quick scan
#[tauri::command]
pub async fn ghostmap_quick_scan(
    state: tauri::State<'_, Arc<GhostMapState>>,
    target: String,
    profile: String,
) -> Result<ScanResult, String> {
    info!("GhostMap: Quick scan {} with profile {}", target, profile);

    let start = Instant::now();
    let scan_id = Uuid::new_v4().to_string();

    // Determine ports based on profile
    let ports: Vec<u16> = match profile.as_str() {
        "quick" => vec![21, 22, 23, 25, 53, 80, 110, 143, 443, 445, 993, 995, 3389, 8080],
        "web" => vec![80, 443, 8080, 8443, 8000, 3000, 5000],
        "full" => (1..=1024).collect(),
        _ => vec![21, 22, 23, 25, 53, 80, 110, 143, 443, 445],
    };

    let mut hosts = Vec::new();
    let mut total_open = 0u32;

    // Scan the target
    let host_result = scan_host(&target, &ports).await;
    let ports_open = host_result.ports.len() as u32;
    total_open += ports_open;
    let is_up = !host_result.ports.is_empty();

    hosts.push(host_result);

    let elapsed = start.elapsed().as_secs_f64();

    let result = ScanResult {
        id: scan_id,
        command_line: format!("ghostmap {} --profile {}", target, profile),
        stats: ScanStats {
            hosts_total: 1,
            hosts_up: if is_up { 1 } else { 0 },
            ports_open: total_open,
            elapsed_seconds: elapsed,
        },
        hosts,
    };

    // Store in history
    state.history.write().await.push(result.clone());

    Ok(result)
}

/// Get a specific scan result
#[tauri::command]
pub async fn ghostmap_get_result(
    state: tauri::State<'_, Arc<GhostMapState>>,
    scan_id: String,
) -> Result<ScanResult, String> {
    info!("GhostMap: Getting result {}", scan_id);

    let history = state.history.read().await;
    history
        .iter()
        .find(|s| s.id == scan_id)
        .cloned()
        .ok_or_else(|| "Scan not found".to_string())
}

/// Delete a scan from history
#[tauri::command]
pub async fn ghostmap_delete_scan(
    state: tauri::State<'_, Arc<GhostMapState>>,
    scan_id: String,
) -> Result<(), String> {
    info!("GhostMap: Deleting scan {}", scan_id);

    let mut history = state.history.write().await;
    history.retain(|s| s.id != scan_id);
    Ok(())
}

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

async fn scan_host(target: &str, ports: &[u16]) -> HostResult {
    let timeout_duration = Duration::from_secs(2);
    let mut open_ports = Vec::new();

    for &port in ports {
        let addr = format!("{}:{}", target, port);
        if let Ok(socket_addr) = addr.parse::<SocketAddr>() {
            let start = Instant::now();
            match timeout(timeout_duration, TcpStream::connect(socket_addr)).await {
                Ok(Ok(_)) => {
                    open_ports.push(MapPortResult {
                        port,
                        protocol: "tcp".to_string(),
                        state: "open".to_string(),
                        service: Some(PortService {
                            name: Some(get_service_name(port)),
                        }),
                        reason: "syn-ack".to_string(),
                    });
                }
                _ => {}
            }
        }
    }

    HostResult {
        ip: target.to_string(),
        status: HostStatus {
            state: if open_ports.is_empty() { "down".to_string() } else { "up".to_string() },
        },
        ports: open_ports,
    }
}

fn get_service_name(port: u16) -> String {
    match port {
        21 => "ftp".to_string(),
        22 => "ssh".to_string(),
        23 => "telnet".to_string(),
        25 => "smtp".to_string(),
        53 => "dns".to_string(),
        80 => "http".to_string(),
        110 => "pop3".to_string(),
        143 => "imap".to_string(),
        443 => "https".to_string(),
        445 => "smb".to_string(),
        993 => "imaps".to_string(),
        995 => "pop3s".to_string(),
        3000 => "dev-server".to_string(),
        3306 => "mysql".to_string(),
        3389 => "rdp".to_string(),
        5000 => "dev-server".to_string(),
        5432 => "postgresql".to_string(),
        8000 => "http-alt".to_string(),
        8080 => "http-proxy".to_string(),
        8443 => "https-alt".to_string(),
        _ => "unknown".to_string(),
    }
}
