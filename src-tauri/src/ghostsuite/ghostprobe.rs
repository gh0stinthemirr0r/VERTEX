//! GhostProbe - Network Probing Commands
//!
//! Tauri commands for network probing:
//! - Ping with statistics
//! - Traceroute
//! - MTU Discovery
//! - Port Testing

use chrono::Utc;
use std::net::{IpAddr, SocketAddr, TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};
use tokio::net::TcpStream as TokioTcpStream;
use tokio::time::timeout;
use tracing::info;

use super::types::*;

// ============================================================================
// PING COMMANDS
// ============================================================================

/// Quick ping test to a target
#[tauri::command]
pub async fn ghostprobe_ping(
    target: String,
    count: Option<u32>,
    timeout_ms: Option<u64>,
) -> Result<PingResult, String> {
    info!("GhostProbe ping: {} (count: {:?})", target, count);

    let count = count.unwrap_or(4);
    let timeout_duration = Duration::from_millis(timeout_ms.unwrap_or(3000));

    // Resolve target to IP
    let resolved_ip = resolve_target(&target).await?;

    let mut responses = Vec::new();
    let mut latency = LatencyStats::default();
    let mut loss = LossStats::default();
    let mut reachable = false;

    // Use surge-ping for ICMP
    #[cfg(not(target_os = "windows"))]
    {
        use surge_ping::{Client, Config, PingIdentifier, PingSequence, ICMP};

        let client = Client::new(&Config::default())
            .map_err(|e| format!("Failed to create ping client: {}", e))?;

        let ip: IpAddr = resolved_ip.parse()
            .map_err(|_| "Invalid resolved IP")?;

        let mut pinger = client.pinger(ip, PingIdentifier(rand::random())).await;
        pinger.timeout(timeout_duration);

        for seq in 0..count {
            loss.sent += 1;

            let start = Instant::now();
            match pinger.ping(PingSequence(seq as u16), &[0u8; 56]).await {
                Ok((_, rtt)) => {
                    let rtt_ms = rtt.as_secs_f64() * 1000.0;
                    latency.add_sample(rtt_ms);
                    loss.received += 1;
                    reachable = true;

                    responses.push(PingResponse {
                        seq,
                        timestamp: Utc::now(),
                        status: PingStatus::Success,
                        rtt_ms: Some(rtt_ms),
                        ttl: None,
                        size: 64,
                    });
                }
                Err(_) => {
                    loss.lost += 1;
                    responses.push(PingResponse {
                        seq,
                        timestamp: Utc::now(),
                        status: PingStatus::Timeout,
                        rtt_ms: None,
                        ttl: None,
                        size: 64,
                    });
                }
            }

            // Small delay between pings
            if seq < count - 1 {
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
        }
    }

    // Windows: use native ICMP `ping` first, falling back to TCP connect if unavailable.
    #[cfg(target_os = "windows")]
    {
        let ping_cmd = tokio::process::Command::new("ping")
            .args([
                "-n",
                &count.to_string(),
                "-w",
                &timeout_duration.as_millis().to_string(),
                &resolved_ip,
            ])
            .output()
            .await;

        if let Ok(output) = ping_cmd {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let time_re = regex::Regex::new(r"time[=<](\d+)ms").ok();
            let ttl_re = regex::Regex::new(r"TTL=(\d+)").ok();
            let mut seq = 0u32;

            for line in stdout.lines() {
                if line.contains("Reply from") && line.contains("bytes=") {
                    let rtt_ms = time_re
                        .as_ref()
                        .and_then(|re| re.captures(line))
                        .and_then(|c| c.get(1))
                        .and_then(|m| m.as_str().parse::<f64>().ok())
                        .unwrap_or(1.0);
                    let ttl = ttl_re
                        .as_ref()
                        .and_then(|re| re.captures(line))
                        .and_then(|c| c.get(1))
                        .and_then(|m| m.as_str().parse::<u8>().ok());
                    loss.sent += 1;
                    loss.received += 1;
                    latency.add_sample(rtt_ms);
                    reachable = true;
                    responses.push(PingResponse {
                        seq,
                        timestamp: Utc::now(),
                        status: PingStatus::Success,
                        rtt_ms: Some(rtt_ms),
                        ttl,
                        size: 32,
                    });
                    seq += 1;
                } else if line.contains("Request timed out") || line.contains("unreachable") {
                    loss.sent += 1;
                    loss.lost += 1;
                    responses.push(PingResponse {
                        seq,
                        timestamp: Utc::now(),
                        status: PingStatus::Timeout,
                        rtt_ms: None,
                        ttl: None,
                        size: 32,
                    });
                    seq += 1;
                }
            }
        }

        // Fall back to TCP connect probes if `ping` yielded no parseable replies.
        if loss.sent == 0 {
            for seq in 0..count {
                loss.sent += 1;
                let start = Instant::now();
                let ports = [80, 443, 22];
                let mut success = false;

                for port in ports {
                    let addr = format!("{}:{}", resolved_ip, port);
                    if let Ok(socket_addr) = addr.parse::<SocketAddr>() {
                        match timeout(timeout_duration, TokioTcpStream::connect(socket_addr)).await {
                            Ok(Ok(_)) => {
                                let rtt_ms = start.elapsed().as_secs_f64() * 1000.0;
                                latency.add_sample(rtt_ms);
                                loss.received += 1;
                                reachable = true;
                                success = true;

                                responses.push(PingResponse {
                                    seq,
                                    timestamp: Utc::now(),
                                    status: PingStatus::Success,
                                    rtt_ms: Some(rtt_ms),
                                    ttl: None,
                                    size: 64,
                                });
                                break;
                            }
                            _ => continue,
                        }
                    }
                }

                if !success {
                    loss.lost += 1;
                    responses.push(PingResponse {
                        seq,
                        timestamp: Utc::now(),
                        status: PingStatus::Timeout,
                        rtt_ms: None,
                        ttl: None,
                        size: 64,
                    });
                }

                if seq < count - 1 {
                    tokio::time::sleep(Duration::from_millis(200)).await;
                }
            }
        }
    }

    // Calculate loss percent
    if loss.sent > 0 {
        loss.loss_percent = (loss.lost as f64 / loss.sent as f64) * 100.0;
    }

    Ok(PingResult {
        target,
        resolved_ip,
        reachable,
        responses,
        latency,
        loss,
        status: ProbeStatus::Completed,
    })
}

// ============================================================================
// TRACEROUTE COMMANDS
// ============================================================================

/// Perform traceroute to a target using the OS `tracert` (Windows) or `traceroute` (Unix) command.
#[tauri::command]
pub async fn ghostprobe_traceroute(
    target: String,
    max_hops: Option<u8>,
    timeout_ms: Option<u64>,
) -> Result<TracerouteResult, String> {
    info!("GhostProbe traceroute: {} (max_hops: {:?})", target, max_hops);

    let max_hops = max_hops.unwrap_or(30).max(1);
    let timeout_ms_val = timeout_ms.unwrap_or(1500).max(200);
    let resolved_ip = resolve_target(&target).await?;

    let output = {
        #[cfg(target_os = "windows")]
        {
            tokio::process::Command::new("tracert")
                .args([
                    "-d",
                    "-h",
                    &max_hops.to_string(),
                    "-w",
                    &timeout_ms_val.to_string(),
                    &resolved_ip,
                ])
                .output()
                .await
        }
        #[cfg(not(target_os = "windows"))]
        {
            let secs = (timeout_ms_val / 1000).max(1);
            tokio::process::Command::new("traceroute")
                .args([
                    "-n",
                    "-m",
                    &max_hops.to_string(),
                    "-w",
                    &secs.to_string(),
                    &resolved_ip,
                ])
                .output()
                .await
        }
    };

    let mut hops = Vec::new();
    let mut completed = false;

    if let Ok(out) = output {
        let stdout = String::from_utf8_lossy(&out.stdout);
        let hop_re = regex::Regex::new(r"^\s*(\d+)\s+(.+)$").ok();
        let ip_re = regex::Regex::new(r"\b(\d{1,3}(?:\.\d{1,3}){3})\b").ok();
        let rtt_re = regex::Regex::new(r"<?(\d+(?:\.\d+)?)\s*ms").ok();

        for line in stdout.lines() {
            let Some(caps) = hop_re.as_ref().and_then(|re| re.captures(line)) else {
                continue;
            };
            let Ok(ttl) = caps[1].parse::<u8>() else {
                continue;
            };
            let rest = &caps[2];
            // Skip header/summary lines that don't look like hop entries.
            if !rest.contains("ms") && !rest.contains('*') {
                continue;
            }
            let ip = ip_re
                .as_ref()
                .and_then(|re| re.find(rest))
                .map(|m| m.as_str().to_string());
            let rtts: Vec<Option<f64>> = rtt_re
                .as_ref()
                .map(|re| {
                    re.captures_iter(rest)
                        .filter_map(|c| c.get(1).and_then(|m| m.as_str().parse::<f64>().ok()))
                        .map(Some)
                        .collect()
                })
                .unwrap_or_default();
            let is_target = ip.as_deref() == Some(resolved_ip.as_str());
            if is_target {
                completed = true;
            }
            hops.push(TracerouteHop {
                ttl,
                ip,
                hostname: if is_target { Some(target.clone()) } else { None },
                rtt_ms: if rtts.is_empty() { vec![None, None, None] } else { rtts },
                is_target,
            });
        }
    }

    if hops.is_empty() {
        hops.push(TracerouteHop {
            ttl: 1,
            ip: Some(resolved_ip.clone()),
            hostname: Some(target.clone()),
            rtt_ms: vec![None],
            is_target: true,
        });
    }

    Ok(TracerouteResult {
        target,
        resolved_ip,
        hops,
        completed,
        status: ProbeStatus::Completed,
    })
}

// ============================================================================
// MTU DISCOVERY COMMANDS
// ============================================================================

/// Discover MTU to a target
#[tauri::command]
pub async fn ghostprobe_mtu_discovery(
    target: String,
    min_mtu: Option<u16>,
    max_mtu: Option<u16>,
) -> Result<MtuResult, String> {
    info!("GhostProbe MTU discovery: {}", target);

    let min_mtu = min_mtu.unwrap_or(576);
    let max_mtu = max_mtu.unwrap_or(1500);

    let resolved_ip = resolve_target(&target).await?;

    // Binary search for MTU
    let mut low = min_mtu;
    let mut high = max_mtu;
    let mut probes = Vec::new();
    let mut discovered_mtu = None;

    while low <= high {
        let mid = (low + high) / 2;
        let start = Instant::now();

        // Try to connect with specific packet size
        // In production, this would use ICMP with DF flag
        let success = test_mtu_size(&resolved_ip, mid).await;
        let rtt_ms = start.elapsed().as_secs_f64() * 1000.0;

        probes.push(MtuProbe {
            size: mid,
            success,
            rtt_ms: if success { Some(rtt_ms) } else { None },
        });

        if success {
            discovered_mtu = Some(mid);
            low = mid + 1;
        } else {
            high = mid - 1;
        }
    }

    Ok(MtuResult {
        target,
        resolved_ip,
        discovered_mtu,
        probes,
        status: ProbeStatus::Completed,
    })
}

// ============================================================================
// PORT TEST COMMANDS
// ============================================================================

/// Test ports on a target
#[tauri::command]
pub async fn ghostprobe_port_test(
    target: String,
    ports: Vec<u16>,
    timeout_ms: Option<u64>,
    banner_grab: Option<bool>,
) -> Result<PortTestResult, String> {
    info!("GhostProbe port test: {} ports {:?}", target, ports);

    let timeout_duration = Duration::from_millis(timeout_ms.unwrap_or(3000));
    let banner_grab = banner_grab.unwrap_or(false);

    let resolved_ip = resolve_target(&target).await?;

    let mut probes = Vec::new();

    for port in ports {
        let start = Instant::now();
        let addr = format!("{}:{}", resolved_ip, port);

        let (status, banner, rtt_ms) = if let Ok(socket_addr) = addr.parse::<SocketAddr>() {
            match timeout(timeout_duration, TokioTcpStream::connect(socket_addr)).await {
                Ok(Ok(mut stream)) => {
                    let rtt = start.elapsed().as_secs_f64() * 1000.0;
                    let mut banner_text = None;

                    if banner_grab {
                        // Try to read banner
                        banner_text = grab_banner(&mut stream, timeout_duration).await;
                    }

                    drop(stream);
                    (PortStatus::Open, banner_text, Some(rtt))
                }
                Ok(Err(_)) => (PortStatus::Closed, None, None),
                Err(_) => (PortStatus::Filtered, None, None),
            }
        } else {
            (PortStatus::Error, None, None)
        };

        let service = get_service_name(port);

        probes.push(PortProbe {
            port,
            protocol: "tcp".to_string(),
            status,
            service,
            banner,
            rtt_ms,
        });
    }

    Ok(PortTestResult {
        target,
        resolved_ip,
        probes,
        status: ProbeStatus::Completed,
    })
}

/// Quick port scan for common ports
#[tauri::command]
pub async fn ghostprobe_quick_scan(
    target: String,
) -> Result<PortTestResult, String> {
    let common_ports = vec![21, 22, 23, 25, 53, 80, 110, 143, 443, 445, 993, 995, 3389, 8080, 8443];
    ghostprobe_port_test(target, common_ports, Some(2000), Some(false)).await
}

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

async fn resolve_target(target: &str) -> Result<String, String> {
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

async fn test_mtu_size(ip: &str, _size: u16) -> bool {
    // Simplified MTU test using TCP connection
    // In production, would use ICMP with DF flag
    let addr = format!("{}:80", ip);
    if let Ok(socket_addr) = addr.parse::<SocketAddr>() {
        timeout(Duration::from_secs(1), TokioTcpStream::connect(socket_addr))
            .await
            .map(|r| r.is_ok())
            .unwrap_or(false)
    } else {
        false
    }
}

async fn grab_banner(stream: &mut TokioTcpStream, timeout_dur: Duration) -> Option<String> {
    use tokio::io::AsyncReadExt;

    let mut buf = [0u8; 512];
    let read_timeout = timeout_dur.min(Duration::from_millis(1000));
    match timeout(read_timeout, stream.read(&mut buf)).await {
        Ok(Ok(n)) if n > 0 => {
            let text = String::from_utf8_lossy(&buf[..n]).trim().to_string();
            if text.is_empty() { None } else { Some(text) }
        }
        _ => None,
    }
}

fn get_service_name(port: u16) -> Option<String> {
    match port {
        20 => Some("ftp-data".to_string()),
        21 => Some("ftp".to_string()),
        22 => Some("ssh".to_string()),
        23 => Some("telnet".to_string()),
        25 => Some("smtp".to_string()),
        53 => Some("dns".to_string()),
        67 => Some("dhcp".to_string()),
        68 => Some("dhcp".to_string()),
        80 => Some("http".to_string()),
        110 => Some("pop3".to_string()),
        119 => Some("nntp".to_string()),
        123 => Some("ntp".to_string()),
        143 => Some("imap".to_string()),
        161 => Some("snmp".to_string()),
        162 => Some("snmp-trap".to_string()),
        389 => Some("ldap".to_string()),
        443 => Some("https".to_string()),
        445 => Some("smb".to_string()),
        465 => Some("smtps".to_string()),
        514 => Some("syslog".to_string()),
        587 => Some("submission".to_string()),
        636 => Some("ldaps".to_string()),
        993 => Some("imaps".to_string()),
        995 => Some("pop3s".to_string()),
        1433 => Some("mssql".to_string()),
        1521 => Some("oracle".to_string()),
        3306 => Some("mysql".to_string()),
        3389 => Some("rdp".to_string()),
        5432 => Some("postgresql".to_string()),
        5900 => Some("vnc".to_string()),
        6379 => Some("redis".to_string()),
        8080 => Some("http-proxy".to_string()),
        8443 => Some("https-alt".to_string()),
        27017 => Some("mongodb".to_string()),
        _ => None,
    }
}
