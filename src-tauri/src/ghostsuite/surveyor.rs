//! Surveyor - Port Scanning & Service Detection
//!
//! Tauri commands for network scanning:
//! - Port scanning (TCP/UDP)
//! - Service detection
//! - Banner grabbing
//! - OS detection hints

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::net::TcpStream;
use tokio::sync::RwLock;
use tokio::time::timeout;
use tracing::info;

// ============================================================================
// TYPES
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SurveyorScanConfig {
    pub targets: Vec<String>,
    pub port_start: u16,
    pub port_end: u16,
    pub scan_udp: bool,
    pub udp_port_start: u16,
    pub udp_port_end: u16,
    pub timeout_ms: u64,
    pub concurrent_scans: u32,
    pub service_detection: bool,
    pub banner_grab: bool,
    pub os_detection: bool,
    pub excluded_ports: Vec<u16>,
}

impl Default for SurveyorScanConfig {
    fn default() -> Self {
        Self {
            targets: vec![],
            port_start: 1,
            port_end: 1024,
            scan_udp: false,
            udp_port_start: 1,
            udp_port_end: 1024,
            timeout_ms: 2000,
            concurrent_scans: 100,
            service_detection: true,
            banner_grab: false,
            os_detection: false,
            excluded_ports: vec![],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SurveyorOpenPort {
    pub port: u16,
    pub service: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    pub response_time_ms: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SurveyorScanResult {
    pub target: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    pub is_online: bool,
    pub open_ports: Vec<SurveyorOpenPort>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub os_hint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ping_ms: Option<f64>,
    pub duration_ms: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SurveyorScanSummary {
    pub hosts_scanned: u32,
    pub hosts_online: u32,
    pub open_tcp_ports: u32,
    pub duration_ms: f64,
    pub scan_rate: f64,
    pub services_detected: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SurveyorQuickScanResult {
    pub target: String,
    pub is_online: bool,
    pub open_ports: Vec<SurveyorOpenPort>,
    pub scan_time_ms: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SurveyorStatus {
    pub is_scanning: bool,
}

// State for storing scan results
#[derive(Default)]
pub struct SurveyorState {
    pub config: RwLock<SurveyorScanConfig>,
    pub results: RwLock<Vec<SurveyorScanResult>>,
    pub is_scanning: RwLock<bool>,
}

// ============================================================================
// COMMANDS
// ============================================================================

/// Get current scan configuration
#[tauri::command]
pub async fn surveyor_get_config(
    state: tauri::State<'_, Arc<SurveyorState>>,
) -> Result<SurveyorScanConfig, String> {
    info!("Surveyor: Getting config");
    Ok(state.config.read().await.clone())
}

/// Save scan configuration
#[tauri::command]
pub async fn surveyor_save_config(
    state: tauri::State<'_, Arc<SurveyorState>>,
    config: SurveyorScanConfig,
) -> Result<(), String> {
    info!("Surveyor: Saving config");
    *state.config.write().await = config;
    Ok(())
}

/// Run a full scan
#[tauri::command]
pub async fn surveyor_scan(
    state: tauri::State<'_, Arc<SurveyorState>>,
    targets: Vec<String>,
    config: SurveyorScanConfig,
) -> Result<Vec<SurveyorScanResult>, String> {
    info!("Surveyor: Starting scan for {} targets", targets.len());

    *state.is_scanning.write().await = true;
    let mut results = Vec::new();

    for target in targets {
        let result = scan_target(&target, &config).await;
        results.push(result);
    }

    *state.results.write().await = results.clone();
    *state.is_scanning.write().await = false;

    Ok(results)
}

/// Quick scan common ports on a single target
#[tauri::command]
pub async fn surveyor_quick_scan(
    target: String,
    timeout_ms: Option<u64>,
) -> Result<SurveyorQuickScanResult, String> {
    info!("Surveyor: Quick scan for {}", target);

    let start = Instant::now();
    let timeout_duration = Duration::from_millis(timeout_ms.unwrap_or(2000));

    // Common ports to scan
    let common_ports = vec![
        21, 22, 23, 25, 53, 80, 110, 111, 135, 139, 143, 443, 445, 993, 995,
        1433, 1521, 3306, 3389, 5432, 5900, 6379, 8080, 8443, 27017
    ];

    let mut open_ports = Vec::new();
    let mut is_online = false;

    for port in common_ports {
        let port_start = Instant::now();
        let addr = format!("{}:{}", target, port);

        if let Ok(socket_addr) = addr.parse::<SocketAddr>() {
            match timeout(timeout_duration, TcpStream::connect(socket_addr)).await {
                Ok(Ok(_)) => {
                    is_online = true;
                    open_ports.push(SurveyorOpenPort {
                        port,
                        service: get_service_name(port),
                        version: None,
                        response_time_ms: port_start.elapsed().as_secs_f64() * 1000.0,
                    });
                }
                _ => {}
            }
        }
    }

    Ok(SurveyorQuickScanResult {
        target,
        is_online,
        open_ports,
        scan_time_ms: start.elapsed().as_secs_f64() * 1000.0,
    })
}

/// Get stored scan results
#[tauri::command]
pub async fn surveyor_get_results(
    state: tauri::State<'_, Arc<SurveyorState>>,
) -> Result<Vec<SurveyorScanResult>, String> {
    info!("Surveyor: Getting results");
    Ok(state.results.read().await.clone())
}

/// Get scan summary
#[tauri::command]
pub async fn surveyor_get_summary(
    state: tauri::State<'_, Arc<SurveyorState>>,
) -> Result<SurveyorScanSummary, String> {
    info!("Surveyor: Getting summary");

    let results = state.results.read().await;

    let hosts_scanned = results.len() as u32;
    let hosts_online = results.iter().filter(|r| r.is_online).count() as u32;
    let open_tcp_ports: u32 = results.iter().map(|r| r.open_ports.len() as u32).sum();
    let total_duration: f64 = results.iter().map(|r| r.duration_ms).sum();

    let mut services: HashMap<String, bool> = HashMap::new();
    for result in results.iter() {
        for port in &result.open_ports {
            services.insert(port.service.clone(), true);
        }
    }

    let scan_rate = if total_duration > 0.0 {
        (hosts_scanned as f64) / (total_duration / 1000.0)
    } else {
        0.0
    };

    Ok(SurveyorScanSummary {
        hosts_scanned,
        hosts_online,
        open_tcp_ports,
        duration_ms: total_duration,
        scan_rate,
        services_detected: services.keys().cloned().collect(),
    })
}

/// Get scan status
#[tauri::command]
pub async fn surveyor_get_status(
    state: tauri::State<'_, Arc<SurveyorState>>,
) -> Result<SurveyorStatus, String> {
    info!("Surveyor: Getting status");
    Ok(SurveyorStatus {
        is_scanning: *state.is_scanning.read().await,
    })
}

/// Clear stored results
#[tauri::command]
pub async fn surveyor_clear_results(
    state: tauri::State<'_, Arc<SurveyorState>>,
) -> Result<(), String> {
    info!("Surveyor: Clearing results");
    state.results.write().await.clear();
    Ok(())
}

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

async fn scan_target(target: &str, config: &SurveyorScanConfig) -> SurveyorScanResult {
    let start = Instant::now();
    let timeout_duration = Duration::from_millis(config.timeout_ms);

    let mut open_ports = Vec::new();
    let mut is_online = false;

    // Resolve target to IP if needed
    let ip_address = resolve_target(target).await.ok();

    // Scan TCP ports
    for port in config.port_start..=config.port_end {
        if config.excluded_ports.contains(&port) {
            continue;
        }

        let addr = if let Some(ref ip) = ip_address {
            format!("{}:{}", ip, port)
        } else {
            format!("{}:{}", target, port)
        };

        if let Ok(socket_addr) = addr.parse::<SocketAddr>() {
            let port_start = Instant::now();
            match timeout(timeout_duration, TcpStream::connect(socket_addr)).await {
                Ok(Ok(_)) => {
                    is_online = true;
                    open_ports.push(SurveyorOpenPort {
                        port,
                        service: get_service_name(port),
                        version: None,
                        response_time_ms: port_start.elapsed().as_secs_f64() * 1000.0,
                    });
                }
                _ => {}
            }
        }
    }

    SurveyorScanResult {
        target: target.to_string(),
        ip_address,
        is_online,
        open_ports,
        os_hint: None,
        ping_ms: None,
        duration_ms: start.elapsed().as_secs_f64() * 1000.0,
        error: None,
    }
}

async fn resolve_target(target: &str) -> Result<String, String> {
    use std::net::{IpAddr, ToSocketAddrs};

    // Check if already an IP
    if target.parse::<IpAddr>().is_ok() {
        return Ok(target.to_string());
    }

    // Resolve hostname
    let addrs: Vec<_> = format!("{}:80", target)
        .to_socket_addrs()
        .map_err(|e| format!("Failed to resolve {}: {}", target, e))?
        .collect();

    addrs.first()
        .map(|addr| addr.ip().to_string())
        .ok_or_else(|| format!("Could not resolve {}", target))
}

fn get_service_name(port: u16) -> String {
    match port {
        20 => "ftp-data".to_string(),
        21 => "ftp".to_string(),
        22 => "ssh".to_string(),
        23 => "telnet".to_string(),
        25 => "smtp".to_string(),
        53 => "dns".to_string(),
        67 | 68 => "dhcp".to_string(),
        80 => "http".to_string(),
        110 => "pop3".to_string(),
        111 => "rpcbind".to_string(),
        119 => "nntp".to_string(),
        123 => "ntp".to_string(),
        135 => "msrpc".to_string(),
        139 => "netbios-ssn".to_string(),
        143 => "imap".to_string(),
        161 | 162 => "snmp".to_string(),
        389 => "ldap".to_string(),
        443 => "https".to_string(),
        445 => "smb".to_string(),
        465 => "smtps".to_string(),
        514 => "syslog".to_string(),
        587 => "submission".to_string(),
        636 => "ldaps".to_string(),
        993 => "imaps".to_string(),
        995 => "pop3s".to_string(),
        1433 => "mssql".to_string(),
        1521 => "oracle".to_string(),
        3306 => "mysql".to_string(),
        3389 => "rdp".to_string(),
        5432 => "postgresql".to_string(),
        5900 => "vnc".to_string(),
        6379 => "redis".to_string(),
        8080 => "http-proxy".to_string(),
        8443 => "https-alt".to_string(),
        27017 => "mongodb".to_string(),
        _ => format!("unknown-{}", port),
    }
}
