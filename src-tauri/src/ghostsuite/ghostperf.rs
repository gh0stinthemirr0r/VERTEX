//! GhostPerf - Bandwidth & Performance Testing
//!
//! Tauri commands for network performance testing:
//! - Throughput testing
//! - Latency measurement
//! - Jitter analysis
//! - QoS profiling

use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::RwLock;
use tokio::time::timeout;
use tracing::info;
use uuid::Uuid;

// ============================================================================
// TYPES
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GhostPerfProtocol {
    Tcp,
    Udp,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GhostPerfTestType {
    Throughput,
    Latency,
    Jitter,
    PacketLoss,
    QoS,
    Comprehensive,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GhostPerfDirection {
    Upload,
    Download,
    Bidirectional,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GhostPerfTarget {
    #[serde(rename = "type")]
    pub target_type: String,
    pub address: String,
    pub port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GhostPerfTestConfig {
    pub name: String,
    pub target: GhostPerfTarget,
    pub protocol: GhostPerfProtocol,
    pub test_type: GhostPerfTestType,
    pub direction: GhostPerfDirection,
    pub duration_secs: u32,
    pub streams: u32,
    pub buffer_size: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub udp_packet_size: Option<u32>,
    pub tos: u8,
}

impl Default for GhostPerfTestConfig {
    fn default() -> Self {
        Self {
            name: "Default Test".to_string(),
            target: GhostPerfTarget {
                target_type: "server".to_string(),
                address: "localhost".to_string(),
                port: 5201,
            },
            protocol: GhostPerfProtocol::Tcp,
            test_type: GhostPerfTestType::Throughput,
            direction: GhostPerfDirection::Upload,
            duration_secs: 10,
            streams: 1,
            buffer_size: 131072,
            udp_packet_size: None,
            tos: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GhostPerfTestInterval {
    pub start_secs: f64,
    pub end_secs: f64,
    pub bits_per_second: f64,
    pub bytes_transferred: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jitter_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub packets_lost: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GhostPerfTestSummary {
    pub bits_per_second_send: f64,
    pub bytes_sent: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jitter_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub loss_percent: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retransmits: Option<u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GhostPerfTestResult {
    pub id: String,
    pub config: GhostPerfTestConfig,
    pub status: String,
    pub started_at: String,
    pub duration_secs: f64,
    pub summary: GhostPerfTestSummary,
    pub intervals: Vec<GhostPerfTestInterval>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GhostPerfServerConfig {
    pub bind_address: String,
    pub port: u16,
    pub max_streams: u32,
    pub idle_timeout_secs: u32,
}

impl Default for GhostPerfServerConfig {
    fn default() -> Self {
        Self {
            bind_address: "0.0.0.0".to_string(),
            port: 5201,
            max_streams: 10,
            idle_timeout_secs: 300,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GhostPerfServerStatus {
    pub running: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub protocol: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GhostPerfAgent {
    pub id: String,
    pub name: String,
    pub address: String,
    pub port: u16,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    pub status: String,
    pub last_seen: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GhostPerfBaseline {
    pub id: String,
    pub name: String,
    pub source: String,
    pub destination: String,
    pub protocol: String,
    pub throughput_avg_mbps: f64,
    pub throughput_min_mbps: f64,
    pub throughput_max_mbps: f64,
    pub throughput_stddev: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latency_avg_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jitter_avg_ms: Option<f64>,
    pub samples: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GhostPerfQoSProfile {
    pub name: String,
    pub dscp: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_min_bandwidth_mbps: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_max_latency_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_max_jitter_ms: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expected_max_loss_percent: Option<f64>,
}

// State for GhostPerf
#[derive(Default)]
pub struct GhostPerfState {
    pub results: RwLock<Vec<GhostPerfTestResult>>,
    pub agents: RwLock<Vec<GhostPerfAgent>>,
    pub baselines: RwLock<Vec<GhostPerfBaseline>>,
    pub server_running: RwLock<bool>,
    pub server_protocol: RwLock<Option<String>>,
    pub server_shutdown: RwLock<Option<tokio::sync::watch::Sender<bool>>>,
}

// ============================================================================
// COMMANDS
// ============================================================================

/// Get default test configuration
#[tauri::command]
pub async fn ghostperf_get_default_config() -> GhostPerfTestConfig {
    info!("GhostPerf: Getting default config");
    GhostPerfTestConfig::default()
}

/// Get default server configuration
#[tauri::command]
pub async fn ghostperf_get_default_server_config() -> GhostPerfServerConfig {
    info!("GhostPerf: Getting default server config");
    GhostPerfServerConfig::default()
}

/// Run a performance test
#[tauri::command]
pub async fn ghostperf_run_test(
    state: tauri::State<'_, Arc<GhostPerfState>>,
    config: GhostPerfTestConfig,
) -> Result<GhostPerfTestResult, String> {
    info!("GhostPerf: Running test to {}:{}", config.target.address, config.target.port);

    let start = Instant::now();
    let test_id = Uuid::new_v4().to_string();

    // Resolve hostnames like "localhost" as well as raw IP literals.
    let addr = format!("{}:{}", config.target.address, config.target.port);
    let socket_addr: SocketAddr = resolve_socket_addr(&addr).await?;

    let mut intervals = Vec::new();
    let mut total_bytes: u64 = 0;

    // Run test in 1-second intervals
    for i in 0..config.duration_secs {
        let bytes_this_interval = run_test_interval(&socket_addr, &config).await;
        total_bytes += bytes_this_interval;

        intervals.push(GhostPerfTestInterval {
            start_secs: i as f64,
            end_secs: (i + 1) as f64,
            bits_per_second: (bytes_this_interval * 8) as f64,
            bytes_transferred: bytes_this_interval,
            jitter_ms: None,
            packets_lost: None,
        });
    }

    let elapsed = start.elapsed().as_secs_f64().max(0.001);
    let bits_per_second = (total_bytes * 8) as f64 / elapsed;

    let result = GhostPerfTestResult {
        id: test_id,
        config: config.clone(),
        status: "completed".to_string(),
        started_at: Utc::now().to_rfc3339(),
        duration_secs: elapsed,
        summary: GhostPerfTestSummary {
            bits_per_second_send: bits_per_second,
            bytes_sent: total_bytes,
            jitter_ms: None,
            loss_percent: None,
            retransmits: None,
        },
        intervals,
    };

    // Store result
    state.results.write().await.push(result.clone());

    Ok(result)
}

/// Get server status
#[tauri::command]
pub async fn ghostperf_get_server_status(
    state: tauri::State<'_, Arc<GhostPerfState>>,
) -> Result<GhostPerfServerStatus, String> {
    info!("GhostPerf: Getting server status");
    Ok(GhostPerfServerStatus {
        running: *state.server_running.read().await,
        protocol: state.server_protocol.read().await.clone(),
    })
}

/// Start a real TCP or UDP sink server for GhostPerf throughput testing.
#[tauri::command]
pub async fn ghostperf_start_server(
    state: tauri::State<'_, Arc<GhostPerfState>>,
    config: GhostPerfServerConfig,
    protocol: GhostPerfProtocol,
) -> Result<(), String> {
    // Stop any previous server first.
    if let Some(tx) = state.server_shutdown.write().await.take() {
        let _ = tx.send(true);
    }

    let bind_addr = format!("{}:{}", config.bind_address, config.port);
    let (shutdown_tx, mut shutdown_rx) = tokio::sync::watch::channel(false);
    let proto_label = format!("{:?}", protocol);

    match protocol {
        GhostPerfProtocol::Tcp => {
            let listener = tokio::net::TcpListener::bind(&bind_addr)
                .await
                .map_err(|e| format!("Failed to bind TCP server on {}: {}", bind_addr, e))?;
            info!("GhostPerf: TCP server listening on {}", bind_addr);

            tokio::spawn(async move {
                loop {
                    tokio::select! {
                        changed = shutdown_rx.changed() => {
                            if changed.is_err() || *shutdown_rx.borrow() {
                                break;
                            }
                        }
                        accepted = listener.accept() => {
                            if let Ok((mut stream, _)) = accepted {
                                let mut conn_rx = shutdown_rx.clone();
                                tokio::spawn(async move {
                                    let mut buf = vec![0u8; 65536];
                                    loop {
                                        tokio::select! {
                                            _ = conn_rx.changed() => break,
                                            res = stream.read(&mut buf) => {
                                                match res {
                                                    Ok(0) | Err(_) => break,
                                                    Ok(_) => {}
                                                }
                                            }
                                        }
                                    }
                                });
                            }
                        }
                    }
                }
            });
        }
        GhostPerfProtocol::Udp => {
            let socket = tokio::net::UdpSocket::bind(&bind_addr)
                .await
                .map_err(|e| format!("Failed to bind UDP server on {}: {}", bind_addr, e))?;
            info!("GhostPerf: UDP server listening on {}", bind_addr);

            tokio::spawn(async move {
                let mut buf = vec![0u8; 65536];
                loop {
                    tokio::select! {
                        changed = shutdown_rx.changed() => {
                            if changed.is_err() || *shutdown_rx.borrow() {
                                break;
                            }
                        }
                        res = socket.recv_from(&mut buf) => {
                            if res.is_err() {
                                break;
                            }
                        }
                    }
                }
            });
        }
    }

    *state.server_shutdown.write().await = Some(shutdown_tx);
    *state.server_protocol.write().await = Some(proto_label);
    *state.server_running.write().await = true;
    Ok(())
}

/// Stop server
#[tauri::command]
pub async fn ghostperf_stop_server(
    state: tauri::State<'_, Arc<GhostPerfState>>,
) -> Result<(), String> {
    info!("GhostPerf: Stopping server");
    if let Some(tx) = state.server_shutdown.write().await.take() {
        let _ = tx.send(true);
    }
    *state.server_running.write().await = false;
    *state.server_protocol.write().await = None;
    Ok(())
}

/// Get test results
#[tauri::command]
pub async fn ghostperf_get_results(
    state: tauri::State<'_, Arc<GhostPerfState>>,
    limit: u32,
) -> Result<Vec<GhostPerfTestResult>, String> {
    info!("GhostPerf: Getting results (limit: {})", limit);
    let results = state.results.read().await;
    Ok(results.iter().rev().take(limit as usize).cloned().collect())
}

/// Delete a test result
#[tauri::command]
pub async fn ghostperf_delete_result(
    state: tauri::State<'_, Arc<GhostPerfState>>,
    id: String,
) -> Result<(), String> {
    info!("GhostPerf: Deleting result {}", id);
    state.results.write().await.retain(|r| r.id != id);
    Ok(())
}

/// Get registered agents
#[tauri::command]
pub async fn ghostperf_get_agents(
    state: tauri::State<'_, Arc<GhostPerfState>>,
) -> Result<Vec<GhostPerfAgent>, String> {
    info!("GhostPerf: Getting agents");
    Ok(state.agents.read().await.clone())
}

/// Add a new agent
#[tauri::command]
pub async fn ghostperf_add_agent(
    state: tauri::State<'_, Arc<GhostPerfState>>,
    name: String,
    address: String,
    port: u16,
    location: Option<String>,
) -> Result<(), String> {
    info!("GhostPerf: Adding agent {} at {}:{}", name, address, port);

    let agent = GhostPerfAgent {
        id: Uuid::new_v4().to_string(),
        name,
        address,
        port,
        location,
        status: "unknown".to_string(),
        last_seen: Utc::now().to_rfc3339(),
    };

    state.agents.write().await.push(agent);
    Ok(())
}

/// Delete an agent
#[tauri::command]
pub async fn ghostperf_delete_agent(
    state: tauri::State<'_, Arc<GhostPerfState>>,
    id: String,
) -> Result<(), String> {
    info!("GhostPerf: Deleting agent {}", id);
    state.agents.write().await.retain(|a| a.id != id);
    Ok(())
}

/// Ping an agent to check connectivity
#[tauri::command]
pub async fn ghostperf_ping_agent(
    state: tauri::State<'_, Arc<GhostPerfState>>,
    id: String,
) -> Result<bool, String> {
    info!("GhostPerf: Pinging agent {}", id);

    let agents = state.agents.read().await;
    if let Some(agent) = agents.iter().find(|a| a.id == id) {
        let addr = format!("{}:{}", agent.address, agent.port);
        if let Ok(socket_addr) = resolve_socket_addr(&addr).await {
            match timeout(Duration::from_secs(5), TcpStream::connect(socket_addr)).await {
                Ok(Ok(_)) => return Ok(true),
                _ => return Ok(false),
            }
        }
    }
    Ok(false)
}

/// Get baselines
#[tauri::command]
pub async fn ghostperf_get_baselines(
    state: tauri::State<'_, Arc<GhostPerfState>>,
) -> Result<Vec<GhostPerfBaseline>, String> {
    info!("GhostPerf: Getting baselines");
    Ok(state.baselines.read().await.clone())
}

/// Delete a baseline
#[tauri::command]
pub async fn ghostperf_delete_baseline(
    state: tauri::State<'_, Arc<GhostPerfState>>,
    id: String,
) -> Result<(), String> {
    info!("GhostPerf: Deleting baseline {}", id);
    state.baselines.write().await.retain(|b| b.id != id);
    Ok(())
}

/// Get QoS profiles
#[tauri::command]
pub async fn ghostperf_get_qos_profiles() -> Vec<GhostPerfQoSProfile> {
    info!("GhostPerf: Getting QoS profiles");

    vec![
        GhostPerfQoSProfile {
            name: "Best Effort".to_string(),
            dscp: 0,
            expected_min_bandwidth_mbps: None,
            expected_max_latency_ms: None,
            expected_max_jitter_ms: None,
            expected_max_loss_percent: None,
        },
        GhostPerfQoSProfile {
            name: "Voice".to_string(),
            dscp: 46, // EF
            expected_min_bandwidth_mbps: Some(0.1),
            expected_max_latency_ms: Some(150.0),
            expected_max_jitter_ms: Some(30.0),
            expected_max_loss_percent: Some(1.0),
        },
        GhostPerfQoSProfile {
            name: "Video".to_string(),
            dscp: 34, // AF41
            expected_min_bandwidth_mbps: Some(1.0),
            expected_max_latency_ms: Some(200.0),
            expected_max_jitter_ms: Some(50.0),
            expected_max_loss_percent: Some(1.0),
        },
        GhostPerfQoSProfile {
            name: "Critical Data".to_string(),
            dscp: 26, // AF31
            expected_min_bandwidth_mbps: Some(10.0),
            expected_max_latency_ms: Some(500.0),
            expected_max_jitter_ms: None,
            expected_max_loss_percent: Some(0.1),
        },
    ]
}

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

async fn resolve_socket_addr(addr: &str) -> Result<SocketAddr, String> {
    if let Ok(sa) = addr.parse::<SocketAddr>() {
        return Ok(sa);
    }
    tokio::net::lookup_host(addr)
        .await
        .map_err(|e| format!("Failed to resolve '{}': {}", addr, e))?
        .next()
        .ok_or_else(|| format!("No addresses resolved for '{}'", addr))
}

async fn run_test_interval(addr: &SocketAddr, config: &GhostPerfTestConfig) -> u64 {
    let mut bytes_transferred: u64 = 0;
    let buf_len = (config.buffer_size as usize).clamp(64, 1_048_576);
    let buffer = vec![0u8; buf_len];

    match config.protocol {
        GhostPerfProtocol::Tcp => {
            if let Ok(Ok(mut stream)) = timeout(Duration::from_secs(1), TcpStream::connect(*addr)).await {
                let interval_start = Instant::now();
                while interval_start.elapsed() < Duration::from_secs(1) {
                    match timeout(Duration::from_millis(250), stream.write(&buffer)).await {
                        Ok(Ok(n)) if n > 0 => bytes_transferred += n as u64,
                        _ => break,
                    }
                }
            }
        }
        GhostPerfProtocol::Udp => {
            let bind_ip = if addr.is_ipv6() { "[::]:0" } else { "0.0.0.0:0" };
            let pkt_size = config.udp_packet_size.unwrap_or(1400).clamp(64, 65507) as usize;
            let pkt = vec![0u8; pkt_size];
            if let Ok(socket) = tokio::net::UdpSocket::bind(bind_ip).await {
                let interval_start = Instant::now();
                while interval_start.elapsed() < Duration::from_secs(1) {
                    match socket.send_to(&pkt, *addr).await {
                        Ok(n) => bytes_transferred += n as u64,
                        Err(_) => break,
                    }
                }
            }
        }
    }

    bytes_transferred
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_resolve_localhost_and_tcp_throughput() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();

        let server = tokio::spawn(async move {
            if let Ok((mut stream, _)) = listener.accept().await {
                let mut buf = vec![0u8; 65536];
                while let Ok(n) = stream.read(&mut buf).await {
                    if n == 0 {
                        break;
                    }
                }
            }
        });

        let resolved = resolve_socket_addr(&format!("localhost:{}", port)).await.unwrap();
        assert_eq!(resolved.port(), port);

        let v4_addr: SocketAddr = format!("127.0.0.1:{}", port).parse().unwrap();
        let cfg = GhostPerfTestConfig {
            target: GhostPerfTarget {
                target_type: "server".into(),
                address: "127.0.0.1".into(),
                port,
            },
            protocol: GhostPerfProtocol::Tcp,
            duration_secs: 1,
            buffer_size: 16384,
            ..Default::default()
        };
        let bytes = run_test_interval(&v4_addr, &cfg).await;
        assert!(bytes > 0, "expected TCP throughput bytes > 0");
        server.abort();
    }

    #[tokio::test]
    async fn test_udp_throughput_interval() {
        let socket = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let port = socket.local_addr().unwrap().port();
        let sink = tokio::spawn(async move {
            let mut buf = vec![0u8; 2048];
            let _ = socket.recv_from(&mut buf).await;
        });

        let addr: SocketAddr = format!("127.0.0.1:{}", port).parse().unwrap();
        let cfg = GhostPerfTestConfig {
            protocol: GhostPerfProtocol::Udp,
            udp_packet_size: Some(512),
            ..Default::default()
        };
        let bytes = run_test_interval(&addr, &cfg).await;
        assert!(bytes > 0, "expected UDP bytes > 0");
        sink.abort();
    }
}
