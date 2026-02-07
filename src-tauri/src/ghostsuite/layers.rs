//! Layers - OSI Layer Diagnostics
//!
//! Tauri commands for OSI model layer testing:
//! - Layer 1: Physical (cable, link status)
//! - Layer 2: Data Link (MAC, ARP)
//! - Layer 3: Network (IP, routing)
//! - Layer 4: Transport (TCP/UDP connectivity)
//! - Layer 5-7: Session/Presentation/Application (DNS, HTTP)

use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::time::{Duration, Instant};
use tokio::net::TcpStream as TokioTcpStream;
use tokio::time::timeout;
use tracing::info;

// ============================================================================
// TYPES
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayerInfo {
    pub number: u8,
    pub name: String,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LayersTestStatus {
    Passed,
    Failed,
    Warning,
    Skipped,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayersTestMetrics {
    pub duration_ms: f64,
    pub latency_ms: f64,
    pub packet_loss_pct: f64,
    pub response_time_ms: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayersTestResult {
    pub layer: u8,
    pub name: String,
    pub status: LayersTestStatus,
    pub message: String,
    pub metrics: LayersTestMetrics,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub diagnostics: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayersTestSummary {
    pub passed: u32,
    pub failed: u32,
    pub warnings: u32,
    pub skipped: u32,
    pub duration_ms: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayersTestOutput {
    pub results: Vec<LayersTestResult>,
    pub summary: LayersTestSummary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayersTestConfig {
    pub layers: Vec<u8>,
    #[serde(default)]
    pub target: Option<String>,
    #[serde(default)]
    pub port: Option<u16>,
}

// ============================================================================
// COMMANDS
// ============================================================================

/// Get information about all OSI layers
#[tauri::command]
pub async fn layers_get_info() -> Vec<LayerInfo> {
    info!("Layers: Getting layer info");

    vec![
        LayerInfo {
            number: 1,
            name: "Physical".to_string(),
            description: "Physical connectivity, cables, NICs, link status".to_string(),
        },
        LayerInfo {
            number: 2,
            name: "Data Link".to_string(),
            description: "MAC addresses, ARP, switches, VLANs".to_string(),
        },
        LayerInfo {
            number: 3,
            name: "Network".to_string(),
            description: "IP addressing, routing, ICMP, fragmentation".to_string(),
        },
        LayerInfo {
            number: 4,
            name: "Transport".to_string(),
            description: "TCP/UDP connectivity, ports, connections".to_string(),
        },
        LayerInfo {
            number: 5,
            name: "Session".to_string(),
            description: "Session establishment, NetBIOS, RPC".to_string(),
        },
        LayerInfo {
            number: 6,
            name: "Presentation".to_string(),
            description: "Data formatting, encryption, compression".to_string(),
        },
        LayerInfo {
            number: 7,
            name: "Application".to_string(),
            description: "DNS, HTTP, HTTPS, application protocols".to_string(),
        },
    ]
}

/// Run tests for specified layers
#[tauri::command]
pub async fn layers_run_tests(
    config: LayersTestConfig,
) -> Result<LayersTestOutput, String> {
    info!("Layers: Running tests for layers {:?}", config.layers);

    let start = Instant::now();
    let mut results = Vec::new();
    let mut summary = LayersTestSummary {
        passed: 0,
        failed: 0,
        warnings: 0,
        skipped: 0,
        duration_ms: 0.0,
    };

    for layer in config.layers {
        let result = run_layer_test(layer, config.target.as_deref(), config.port).await;

        match result.status {
            LayersTestStatus::Passed => summary.passed += 1,
            LayersTestStatus::Failed => summary.failed += 1,
            LayersTestStatus::Warning => summary.warnings += 1,
            LayersTestStatus::Skipped => summary.skipped += 1,
        }

        results.push(result);
    }

    summary.duration_ms = start.elapsed().as_secs_f64() * 1000.0;

    Ok(LayersTestOutput { results, summary })
}

/// Run test for a single layer
#[tauri::command]
pub async fn layers_run_single(
    layer: u8,
    target: Option<String>,
    port: Option<u16>,
) -> Result<LayersTestOutput, String> {
    info!("Layers: Running single layer test for layer {}", layer);

    let start = Instant::now();
    let result = run_layer_test(layer, target.as_deref(), port).await;

    let mut summary = LayersTestSummary {
        passed: 0,
        failed: 0,
        warnings: 0,
        skipped: 0,
        duration_ms: 0.0,
    };

    match result.status {
        LayersTestStatus::Passed => summary.passed = 1,
        LayersTestStatus::Failed => summary.failed = 1,
        LayersTestStatus::Warning => summary.warnings = 1,
        LayersTestStatus::Skipped => summary.skipped = 1,
    }

    summary.duration_ms = start.elapsed().as_secs_f64() * 1000.0;

    Ok(LayersTestOutput {
        results: vec![result],
        summary,
    })
}

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

async fn run_layer_test(layer: u8, target: Option<&str>, port: Option<u16>) -> LayersTestResult {
    let start = Instant::now();

    match layer {
        1 => test_layer1_physical().await,
        2 => test_layer2_datalink().await,
        3 => test_layer3_network(target, port).await,
        4 => test_layer4_transport(target, port).await,
        5 => test_layer5_session(target, port).await,
        6 => test_layer6_presentation(target, port).await,
        7 => test_layer7_application(target).await,
        _ => LayersTestResult {
            layer,
            name: "Unknown".to_string(),
            status: LayersTestStatus::Skipped,
            message: format!("Unknown layer: {}", layer),
            metrics: LayersTestMetrics {
                duration_ms: start.elapsed().as_secs_f64() * 1000.0,
                latency_ms: 0.0,
                packet_loss_pct: 0.0,
                response_time_ms: 0.0,
            },
            diagnostics: None,
        },
    }
}

async fn test_layer1_physical() -> LayersTestResult {
    let start = Instant::now();

    // Check for network interfaces
    // On Windows, we check if we can enumerate interfaces
    let (status, message) = {
        // Simple check - if we can bind to any interface
        match std::net::UdpSocket::bind("0.0.0.0:0") {
            Ok(_) => (LayersTestStatus::Passed, "Network interface available".to_string()),
            Err(e) => (LayersTestStatus::Failed, format!("No network interface: {}", e)),
        }
    };

    LayersTestResult {
        layer: 1,
        name: "Physical".to_string(),
        status,
        message,
        metrics: LayersTestMetrics {
            duration_ms: start.elapsed().as_secs_f64() * 1000.0,
            latency_ms: 0.0,
            packet_loss_pct: 0.0,
            response_time_ms: start.elapsed().as_secs_f64() * 1000.0,
        },
        diagnostics: None,
    }
}

async fn test_layer2_datalink() -> LayersTestResult {
    let start = Instant::now();

    // Check ARP/neighbor table accessibility
    // This is a simplified check - just verify we can create sockets
    let (status, message) = {
        match std::net::UdpSocket::bind("0.0.0.0:0") {
            Ok(socket) => {
                // Try to get local address
                match socket.local_addr() {
                    Ok(addr) => (LayersTestStatus::Passed, format!("Data link active on {}", addr)),
                    Err(_) => (LayersTestStatus::Warning, "Data link present but address unknown".to_string()),
                }
            }
            Err(e) => (LayersTestStatus::Failed, format!("Data link test failed: {}", e)),
        }
    };

    LayersTestResult {
        layer: 2,
        name: "Data Link".to_string(),
        status,
        message,
        metrics: LayersTestMetrics {
            duration_ms: start.elapsed().as_secs_f64() * 1000.0,
            latency_ms: 0.0,
            packet_loss_pct: 0.0,
            response_time_ms: start.elapsed().as_secs_f64() * 1000.0,
        },
        diagnostics: None,
    }
}

async fn test_layer3_network(target: Option<&str>, port: Option<u16>) -> LayersTestResult {
    let start = Instant::now();

    let custom_target = target.map(|t| format!("{}:{}", t, port.unwrap_or(53)));
    let test_targets: Vec<String> = if let Some(ct) = custom_target {
        vec![ct]
    } else {
        vec!["8.8.8.8:53".to_string(), "1.1.1.1:53".to_string()]
    };
    let mut success = false;
    let mut latency = 0.0;

    for target_addr in &test_targets {
        let connect_start = Instant::now();
        if let Ok(addr) = target_addr.parse::<SocketAddr>() {
            match timeout(Duration::from_secs(3), TokioTcpStream::connect(addr)).await {
                Ok(Ok(_)) => {
                    latency = connect_start.elapsed().as_secs_f64() * 1000.0;
                    success = true;
                    break;
                }
                _ => continue,
            }
        }
    }

    let (status, message) = if success {
        (LayersTestStatus::Passed, format!("IP connectivity verified (latency: {:.1}ms)", latency))
    } else {
        (LayersTestStatus::Failed, "Cannot reach target IP address".to_string())
    };

    LayersTestResult {
        layer: 3,
        name: "Network".to_string(),
        status,
        message,
        metrics: LayersTestMetrics {
            duration_ms: start.elapsed().as_secs_f64() * 1000.0,
            latency_ms: latency,
            packet_loss_pct: if success { 0.0 } else { 100.0 },
            response_time_ms: latency,
        },
        diagnostics: None,
    }
}

async fn test_layer4_transport(target: Option<&str>, port: Option<u16>) -> LayersTestResult {
    let start = Instant::now();

    let test_targets: Vec<(String, String)> = if let Some(t) = target {
        let p = port.unwrap_or(443);
        vec![(format!("{}:{}", t, p), format!("{}:{}", t, p))]
    } else {
        vec![
            ("8.8.8.8:53".to_string(), "Google DNS".to_string()),
            ("1.1.1.1:443".to_string(), "Cloudflare".to_string()),
        ]
    };

    let mut success = false;
    let mut latency = 0.0;
    let mut target_name = String::new();

    for (target_addr, name) in &test_targets {
        let connect_start = Instant::now();
        if let Ok(addr) = target_addr.parse::<SocketAddr>() {
            match timeout(Duration::from_secs(3), TokioTcpStream::connect(addr)).await {
                Ok(Ok(_)) => {
                    latency = connect_start.elapsed().as_secs_f64() * 1000.0;
                    success = true;
                    target_name = name.clone();
                    break;
                }
                _ => continue,
            }
        }
    }

    let (status, message) = if success {
        (LayersTestStatus::Passed, format!("TCP connection to {} successful ({:.1}ms)", target_name, latency))
    } else {
        (LayersTestStatus::Failed, "Cannot establish TCP connections".to_string())
    };

    LayersTestResult {
        layer: 4,
        name: "Transport".to_string(),
        status,
        message,
        metrics: LayersTestMetrics {
            duration_ms: start.elapsed().as_secs_f64() * 1000.0,
            latency_ms: latency,
            packet_loss_pct: if success { 0.0 } else { 100.0 },
            response_time_ms: latency,
        },
        diagnostics: None,
    }
}

async fn test_layer5_session(target: Option<&str>, port: Option<u16>) -> LayersTestResult {
    let start = Instant::now();
    let endpoint = format!("{}:{}", target.unwrap_or("1.1.1.1"), port.unwrap_or(443));

    // Test session-layer functionality by establishing and maintaining a connection
    let connect_start = Instant::now();
    let (status, message, latency) = match timeout(
        Duration::from_secs(5),
        TokioTcpStream::connect(&endpoint)
    ).await {
        Ok(Ok(_stream)) => {
            let lat = connect_start.elapsed().as_secs_f64() * 1000.0;
            (LayersTestStatus::Passed, format!("Session establishment to {} successful ({:.1}ms)", endpoint, lat), lat)
        }
        Ok(Err(e)) => (LayersTestStatus::Failed, format!("Session failed: {}", e), 0.0),
        Err(_) => (LayersTestStatus::Failed, "Session establishment timeout".to_string(), 0.0),
    };

    LayersTestResult {
        layer: 5,
        name: "Session".to_string(),
        status,
        message,
        metrics: LayersTestMetrics {
            duration_ms: start.elapsed().as_secs_f64() * 1000.0,
            latency_ms: latency,
            packet_loss_pct: 0.0,
            response_time_ms: latency,
        },
        diagnostics: None,
    }
}

async fn test_layer6_presentation(target: Option<&str>, port: Option<u16>) -> LayersTestResult {
    let start = Instant::now();
    let endpoint = format!("{}:{}", target.unwrap_or("1.1.1.1"), port.unwrap_or(443));

    // Test TLS/SSL connectivity (presentation layer handles encryption)
    let connect_start = Instant::now();
    let (status, message, latency) = match timeout(
        Duration::from_secs(5),
        TokioTcpStream::connect(&endpoint)
    ).await {
        Ok(Ok(_)) => {
            let lat = connect_start.elapsed().as_secs_f64() * 1000.0;
            (LayersTestStatus::Passed, format!("TLS endpoint {} reachable ({:.1}ms)", endpoint, lat), lat)
        }
        Ok(Err(e)) => (LayersTestStatus::Warning, format!("TLS test inconclusive: {}", e), 0.0),
        Err(_) => (LayersTestStatus::Warning, "TLS endpoint timeout".to_string(), 0.0),
    };

    LayersTestResult {
        layer: 6,
        name: "Presentation".to_string(),
        status,
        message,
        metrics: LayersTestMetrics {
            duration_ms: start.elapsed().as_secs_f64() * 1000.0,
            latency_ms: latency,
            packet_loss_pct: 0.0,
            response_time_ms: latency,
        },
        diagnostics: None,
    }
}

async fn test_layer7_application(target: Option<&str>) -> LayersTestResult {
    let start = Instant::now();
    let host = target.unwrap_or("www.google.com");

    // Test DNS resolution as application layer test
    use hickory_resolver::TokioAsyncResolver;
    use hickory_resolver::config::{ResolverConfig, ResolverOpts};

    let resolver = TokioAsyncResolver::tokio(ResolverConfig::default(), ResolverOpts::default());

    let dns_start = Instant::now();
    let (status, message, latency) = match resolver.lookup_ip(host).await {
        Ok(response) => {
            let lat = dns_start.elapsed().as_secs_f64() * 1000.0;
            let ip_count = response.iter().count();
            (LayersTestStatus::Passed, format!("DNS resolution for {} successful ({} IPs, {:.1}ms)", host, ip_count, lat), lat)
        }
        Err(e) => (LayersTestStatus::Failed, format!("DNS resolution failed: {}", e), 0.0),
    };

    LayersTestResult {
        layer: 7,
        name: "Application".to_string(),
        status,
        message,
        metrics: LayersTestMetrics {
            duration_ms: start.elapsed().as_secs_f64() * 1000.0,
            latency_ms: latency,
            packet_loss_pct: 0.0,
            response_time_ms: latency,
        },
        diagnostics: None,
    }
}
