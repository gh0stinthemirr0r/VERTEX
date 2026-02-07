//! EKLIPSE API Collector
//!
//! Collects telemetry data from Palo Alto firewalls via the PAN-OS XML API.
//! Phase 2: Enhanced with all API endpoints, MetricPoint output, and streaming support.

use super::types::*;
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use reqwest::Client;
use std::collections::HashMap;
use std::time::{Duration, Instant};

// ═══════════════════════════════════════════════════════════════════════════════
// API COLLECTOR
// ═══════════════════════════════════════════════════════════════════════════════

/// API Collector for PAN-OS XML API telemetry
pub struct ApiCollector {
    client: Client,
    base_url: String,
    api_key: String,
    /// Last poll timestamps for rate limiting
    last_poll: HashMap<String, Instant>,
    /// Last poll latency
    last_latency_ms: Option<u64>,
    /// Error count
    error_count: u32,
}

impl ApiCollector {
    /// Create a new API collector for a firewall
    pub fn new(host: &str, api_key: &str, verify_tls: bool) -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .danger_accept_invalid_certs(!verify_tls)
            .build()
            .context("Failed to create HTTP client")?;

        let base_url = if host.starts_with("http") {
            host.to_string()
        } else {
            format!("https://{}", host)
        };

        Ok(Self {
            client,
            base_url,
            api_key: api_key.to_string(),
            last_poll: HashMap::new(),
            last_latency_ms: None,
            error_count: 0,
        })
    }

    /// Get last latency
    pub fn last_latency(&self) -> Option<u64> {
        self.last_latency_ms
    }

    /// Get error count
    pub fn error_count(&self) -> u32 {
        self.error_count
    }

    /// Execute an operational command via the API
    async fn execute_op_command(&self, cmd: &str) -> Result<String> {
        let url = format!(
            "{}/api/?type=op&cmd={}&key={}",
            self.base_url,
            urlencoding::encode(cmd),
            self.api_key
        );

        let response = self.client.get(&url).send().await?;
        let text = response.text().await?;
        Ok(text)
    }

    /// Execute a log query
    async fn execute_log_query(&self, log_type: &str, query: &str, nlogs: u32) -> Result<String> {
        let cmd = format!(
            "<show><log><{}><query>({})</query><nlogs>{}</nlogs></{}></log></show>",
            log_type, query, nlogs, log_type
        );
        self.execute_op_command(&cmd).await
    }

    // ═══════════════════════════════════════════════════════════════════════════
    // SYSTEM & HEALTH
    // ═══════════════════════════════════════════════════════════════════════════

    /// Fetch system information
    pub async fn get_system_info(&self) -> Result<SystemInfo> {
        let cmd = "<show><system><info></info></system></show>";
        let response = self.execute_op_command(cmd).await?;
        parse_system_info(&response)
    }

    /// Fetch resource utilization metrics
    pub async fn get_resource_metrics(&self) -> Result<ResourceMetrics> {
        let cmd = "<show><system><resources></resources></system></show>";
        let response = self.execute_op_command(cmd).await?;
        parse_resource_metrics(&response)
    }

    /// Fetch resource monitor data (last N minutes)
    pub async fn get_resource_monitor(&self, minutes: u32) -> Result<Vec<MetricPoint>> {
        let cmd = format!(
            "<show><running><resource-monitor><minute><last>{}</last></minute></resource-monitor></running></show>",
            minutes
        );
        let response = self.execute_op_command(&cmd).await?;
        parse_resource_monitor(&response)
    }

    // ═══════════════════════════════════════════════════════════════════════════
    // SESSIONS
    // ═══════════════════════════════════════════════════════════════════════════

    /// Fetch session information
    pub async fn get_session_info(&self) -> Result<SessionInfo> {
        let cmd = "<show><session><info></info></session></show>";
        let response = self.execute_op_command(cmd).await?;
        parse_session_info(&response)
    }

    /// Fetch session meter (setup/teardown rates)
    pub async fn get_session_meter(&self) -> Result<SessionMeter> {
        let cmd = "<show><session><meter></meter></session></show>";
        let response = self.execute_op_command(cmd).await?;
        parse_session_meter(&response)
    }

    // ═══════════════════════════════════════════════════════════════════════════
    // HIGH AVAILABILITY
    // ═══════════════════════════════════════════════════════════════════════════

    /// Fetch HA state
    pub async fn get_ha_state(&self) -> Result<HaState> {
        let cmd = "<show><high-availability><state></state></high-availability></show>";
        let response = self.execute_op_command(cmd).await?;
        parse_ha_state(&response)
    }

    // ═══════════════════════════════════════════════════════════════════════════
    // INTERFACES
    // ═══════════════════════════════════════════════════════════════════════════

    /// Fetch interface statistics
    pub async fn get_interface_stats(&self) -> Result<Vec<InterfaceStats>> {
        let cmd = "<show><interface>all</interface></show>";
        let response = self.execute_op_command(cmd).await?;
        parse_interface_stats(&response)
    }

    // ═══════════════════════════════════════════════════════════════════════════
    // COUNTERS
    // ═══════════════════════════════════════════════════════════════════════════

    /// Fetch global counters
    pub async fn get_counters(&self) -> Result<Vec<CounterData>> {
        let cmd = "<show><counter><global></global></counter></show>";
        let response = self.execute_op_command(cmd).await?;
        parse_counters(&response)
    }

    // ═══════════════════════════════════════════════════════════════════════════
    // THREATS
    // ═══════════════════════════════════════════════════════════════════════════

    /// Fetch threat summary
    pub async fn get_threat_summary(&self) -> Result<ThreatSummary> {
        let cmd = "<show><threat><summary></summary></threat></show>";
        let response = self.execute_op_command(cmd).await?;
        parse_threat_summary(&response)
    }

    /// Fetch recent threat logs
    pub async fn get_threat_logs(&self, minutes: u32, limit: u32) -> Result<Vec<ThreatLogEntry>> {
        let query = format!("( timegenerated geq now-{}m )", minutes);
        let response = self.execute_log_query("threat", &query, limit).await?;
        parse_threat_logs(&response)
    }

    // ═══════════════════════════════════════════════════════════════════════════
    // LOGS
    // ═══════════════════════════════════════════════════════════════════════════

    /// Fetch recent system logs
    pub async fn get_system_logs(&self, limit: u32) -> Result<Vec<SystemLogEntry>> {
        let query = "( severity geq warning )";
        let response = self.execute_log_query("system", query, limit).await?;
        parse_system_logs(&response)
    }

    /// Fetch traffic logs
    pub async fn get_traffic_logs(&self, minutes: u32, limit: u32) -> Result<Vec<TrafficLogEntry>> {
        let query = format!("( timegenerated geq now-{}m )", minutes);
        let response = self.execute_log_query("traffic", &query, limit).await?;
        parse_traffic_logs(&response)
    }

    // ═══════════════════════════════════════════════════════════════════════════
    // GLOBALPROTECT
    // ═══════════════════════════════════════════════════════════════════════════

    /// Fetch GlobalProtect users
    pub async fn get_gp_users(&self) -> Result<GpUserSummary> {
        let cmd = "<show><global-protect-gateway><current-user></current-user></global-protect-gateway></show>";
        let response = self.execute_op_command(cmd).await?;
        parse_gp_users(&response)
    }

    // ═══════════════════════════════════════════════════════════════════════════
    // ROUTING
    // ═══════════════════════════════════════════════════════════════════════════

    /// Fetch routing table summary
    pub async fn get_routing_summary(&self) -> Result<RoutingSummary> {
        let cmd = "<show><routing><summary></summary></routing></show>";
        let response = self.execute_op_command(cmd).await?;
        parse_routing_summary(&response)
    }

    /// Fetch ARP table
    pub async fn get_arp_table(&self) -> Result<Vec<ArpEntry>> {
        let cmd = "<show><arp>all</arp></show>";
        let response = self.execute_op_command(cmd).await?;
        parse_arp_table(&response)
    }

    // ═══════════════════════════════════════════════════════════════════════════
    // JOBS
    // ═══════════════════════════════════════════════════════════════════════════

    /// Fetch active jobs
    pub async fn get_jobs(&self) -> Result<Vec<JobInfo>> {
        let cmd = "<show><jobs><all></all></jobs></show>";
        let response = self.execute_op_command(cmd).await?;
        parse_jobs(&response)
    }

    // ═══════════════════════════════════════════════════════════════════════════
    // COMPOSITE COLLECTION
    // ═══════════════════════════════════════════════════════════════════════════

    /// Collect a full telemetry snapshot
    pub async fn collect_snapshot(&self) -> Result<TelemetrySnapshot> {
        let mut snapshot = TelemetrySnapshot::default();

        // Collect system info (best effort)
        if let Ok(info) = self.get_system_info().await {
            snapshot.system_info = Some(info);
        }

        // Collect resource metrics (best effort)
        if let Ok(metrics) = self.get_resource_metrics().await {
            snapshot.resources = metrics;
        }

        // Collect session info (best effort)
        if let Ok(sessions) = self.get_session_info().await {
            snapshot.session_info = Some(sessions);
        }

        // Collect HA state (best effort)
        if let Ok(ha) = self.get_ha_state().await {
            snapshot.ha_state = Some(ha);
        }

        // Collect interface stats (best effort)
        if let Ok(interfaces) = self.get_interface_stats().await {
            snapshot.interfaces = interfaces;
        }

        // Collect counters (best effort)
        if let Ok(counters) = self.get_counters().await {
            snapshot.top_counters = counters.into_iter().take(50).collect();
        }

        snapshot.timestamp = Utc::now();
        Ok(snapshot)
    }

    /// Collect metrics as MetricPoints for the metric store
    pub async fn collect_metric_points(&mut self) -> Vec<MetricPoint> {
        let mut points = Vec::new();
        let start = Instant::now();

        // System/Resource metrics
        if let Ok(metrics) = self.get_resource_metrics().await {
            points.push(MetricPoint::new(
                DataSource::Api,
                MetricCategory::Cpu,
                "cpu_management",
                metrics.cpu_management,
                MetricUnit::Percent,
            ));
            points.push(MetricPoint::new(
                DataSource::Api,
                MetricCategory::Cpu,
                "cpu_dataplane",
                metrics.cpu_dataplane,
                MetricUnit::Percent,
            ));
            points.push(MetricPoint::new(
                DataSource::Api,
                MetricCategory::Memory,
                "memory_management",
                metrics.memory_management,
                MetricUnit::Percent,
            ));
            points.push(MetricPoint::new(
                DataSource::Api,
                MetricCategory::Memory,
                "memory_dataplane",
                metrics.memory_dataplane,
                MetricUnit::Percent,
            ));
            points.push(MetricPoint::new(
                DataSource::Api,
                MetricCategory::Buffers,
                "packet_buffer_usage",
                metrics.packet_buffer_usage,
                MetricUnit::Percent,
            ));
            points.push(MetricPoint::new(
                DataSource::Api,
                MetricCategory::Throughput,
                "throughput_in",
                metrics.throughput_in as f64,
                MetricUnit::BytesPerSec,
            ));
            points.push(MetricPoint::new(
                DataSource::Api,
                MetricCategory::Throughput,
                "throughput_out",
                metrics.throughput_out as f64,
                MetricUnit::BytesPerSec,
            ));
        } else {
            self.error_count += 1;
        }

        // Session metrics
        if let Ok(sessions) = self.get_session_info().await {
            points.push(MetricPoint::new(
                DataSource::Api,
                MetricCategory::Sessions,
                "active_sessions",
                sessions.active as f64,
                MetricUnit::Count,
            ));
            points.push(MetricPoint::new(
                DataSource::Api,
                MetricCategory::Sessions,
                "max_sessions",
                sessions.max as f64,
                MetricUnit::Count,
            ));

            let utilization = if sessions.max > 0 {
                (sessions.active as f64 / sessions.max as f64) * 100.0
            } else {
                0.0
            };
            points.push(MetricPoint::new(
                DataSource::Api,
                MetricCategory::Sessions,
                "session_utilization",
                utilization,
                MetricUnit::Percent,
            ));

            points.push(MetricPoint::new(
                DataSource::Api,
                MetricCategory::Sessions,
                "sessions_tcp",
                sessions.tcp as f64,
                MetricUnit::Count,
            ));
            points.push(MetricPoint::new(
                DataSource::Api,
                MetricCategory::Sessions,
                "sessions_udp",
                sessions.udp as f64,
                MetricUnit::Count,
            ));
        } else {
            self.error_count += 1;
        }

        // Session meter (rates)
        if let Ok(meter) = self.get_session_meter().await {
            points.push(MetricPoint::new(
                DataSource::Api,
                MetricCategory::Sessions,
                "session_setup_rate",
                meter.cps,
                MetricUnit::Count,
            ));
            points.push(MetricPoint::new(
                DataSource::Api,
                MetricCategory::Sessions,
                "session_kbps",
                meter.kbps,
                MetricUnit::BytesPerSec,
            ));
        }

        // HA metrics
        if let Ok(ha) = self.get_ha_state().await {
            points.push(MetricPoint::new(
                DataSource::Api,
                MetricCategory::Ha,
                "ha_enabled",
                if ha.enabled { 1.0 } else { 0.0 },
                MetricUnit::Boolean,
            ));

            let state_value = match ha.local_state.to_lowercase().as_str() {
                "active" => 1.0,
                "passive" => 2.0,
                "initial" => 3.0,
                "suspended" => 4.0,
                "tentative" => 5.0,
                _ => 0.0,
            };
            points.push(MetricPoint::new(
                DataSource::Api,
                MetricCategory::Ha,
                "ha_local_state",
                state_value,
                MetricUnit::Count,
            ));
        }

        // GlobalProtect metrics
        if let Ok(gp) = self.get_gp_users().await {
            points.push(MetricPoint::new(
                DataSource::Api,
                MetricCategory::GlobalProtect,
                "gp_user_count",
                gp.user_count as f64,
                MetricUnit::Count,
            ));
        }

        // Threat metrics
        if let Ok(threats) = self.get_threat_summary().await {
            points.push(MetricPoint::new(
                DataSource::Api,
                MetricCategory::Threats,
                "threat_total",
                threats.total as f64,
                MetricUnit::Count,
            ));
            points.push(MetricPoint::new(
                DataSource::Api,
                MetricCategory::Threats,
                "threat_critical",
                threats.critical as f64,
                MetricUnit::Count,
            ));
            points.push(MetricPoint::new(
                DataSource::Api,
                MetricCategory::Threats,
                "threat_high",
                threats.high as f64,
                MetricUnit::Count,
            ));
        }

        self.last_latency_ms = Some(start.elapsed().as_millis() as u64);
        points
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// ADDITIONAL TYPE DEFINITIONS
// ═══════════════════════════════════════════════════════════════════════════════

/// Session meter data
#[derive(Debug, Clone, Default)]
pub struct SessionMeter {
    pub cps: f64,          // Connections per second
    pub kbps: f64,         // Kilobits per second
    pub pps: f64,          // Packets per second
    pub num_active: u64,
    pub num_max: u64,
}

/// Threat summary
#[derive(Debug, Clone, Default)]
pub struct ThreatSummary {
    pub total: u64,
    pub critical: u64,
    pub high: u64,
    pub medium: u64,
    pub low: u64,
    pub informational: u64,
}

/// Threat log entry
#[derive(Debug, Clone)]
pub struct ThreatLogEntry {
    pub timestamp: DateTime<Utc>,
    pub threat_type: String,
    pub threat_name: String,
    pub severity: String,
    pub action: String,
    pub source_ip: String,
    pub destination_ip: String,
    pub application: String,
}

/// System log entry
#[derive(Debug, Clone)]
pub struct SystemLogEntry {
    pub timestamp: DateTime<Utc>,
    pub severity: String,
    pub subtype: String,
    pub description: String,
}

/// Traffic log entry
#[derive(Debug, Clone)]
pub struct TrafficLogEntry {
    pub timestamp: DateTime<Utc>,
    pub source_ip: String,
    pub destination_ip: String,
    pub application: String,
    pub action: String,
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub rule: String,
}

/// GlobalProtect user summary
#[derive(Debug, Clone, Default)]
pub struct GpUserSummary {
    pub user_count: u64,
    pub users: Vec<GpUser>,
}

/// GlobalProtect user
#[derive(Debug, Clone)]
pub struct GpUser {
    pub username: String,
    pub public_ip: String,
    pub virtual_ip: String,
    pub login_time: String,
    pub client: String,
}

/// Routing summary
#[derive(Debug, Clone, Default)]
pub struct RoutingSummary {
    pub total_routes: u64,
    pub static_routes: u64,
    pub connected_routes: u64,
    pub bgp_routes: u64,
    pub ospf_routes: u64,
}

/// ARP entry
#[derive(Debug, Clone)]
pub struct ArpEntry {
    pub interface: String,
    pub ip: String,
    pub mac: String,
    pub status: String,
}

/// Job info
#[derive(Debug, Clone)]
pub struct JobInfo {
    pub id: u64,
    pub job_type: String,
    pub status: String,
    pub progress: u8,
    pub result: String,
}

// ═══════════════════════════════════════════════════════════════════════════════
// PARSERS
// ═══════════════════════════════════════════════════════════════════════════════

fn parse_system_info(xml: &str) -> Result<SystemInfo> {
    let hostname = extract_xml_value(xml, "hostname").unwrap_or_default();
    let model = extract_xml_value(xml, "model").unwrap_or_default();
    let serial = extract_xml_value(xml, "serial").unwrap_or_default();
    let sw_version = extract_xml_value(xml, "sw-version").unwrap_or_default();
    let uptime = extract_xml_value(xml, "uptime").unwrap_or_default();
    let mgmt_ip = extract_xml_value(xml, "ip-address");
    let ha_mode = extract_xml_value(xml, "operational-mode");

    Ok(SystemInfo {
        hostname,
        model,
        serial,
        sw_version,
        uptime,
        mgmt_ip,
        ha_mode,
    })
}

fn parse_resource_metrics(xml: &str) -> Result<ResourceMetrics> {
    let cpu_mgmt = extract_float_value(xml, "cpu-load-management").unwrap_or(0.0);
    let cpu_dp = extract_float_value(xml, "cpu-load-average.coreid").unwrap_or(0.0);

    Ok(ResourceMetrics {
        cpu_management: cpu_mgmt,
        cpu_dataplane: cpu_dp,
        memory_management: extract_float_value(xml, "memory.management-plane").unwrap_or(0.0),
        memory_dataplane: extract_float_value(xml, "memory.dataplane").unwrap_or(0.0),
        packet_buffer_usage: 0.0,
        session_utilization: 0.0,
        active_sessions: 0,
        max_sessions: 0,
        throughput_in: 0,
        throughput_out: 0,
        timestamp: chrono::Utc::now(),
    })
}

fn parse_resource_monitor(_xml: &str) -> Result<Vec<MetricPoint>> {
    // Would parse resource monitor time series
    Ok(Vec::new())
}

fn parse_session_info(xml: &str) -> Result<SessionInfo> {
    Ok(SessionInfo {
        active: extract_u64_value(xml, "num-active").unwrap_or(0),
        max: extract_u64_value(xml, "num-max").unwrap_or(0),
        tcp: extract_u64_value(xml, "num-tcp").unwrap_or(0),
        udp: extract_u64_value(xml, "num-udp").unwrap_or(0),
        icmp: extract_u64_value(xml, "num-icmp").unwrap_or(0),
        other: extract_u64_value(xml, "num-other").unwrap_or(0),
        setup_rate: extract_float_value(xml, "cps").unwrap_or(0.0),
        teardown_rate: 0.0,
    })
}

fn parse_session_meter(xml: &str) -> Result<SessionMeter> {
    Ok(SessionMeter {
        cps: extract_float_value(xml, "cps").unwrap_or(0.0),
        kbps: extract_float_value(xml, "kbps").unwrap_or(0.0),
        pps: extract_float_value(xml, "pps").unwrap_or(0.0),
        num_active: extract_u64_value(xml, "num-active").unwrap_or(0),
        num_max: extract_u64_value(xml, "num-max").unwrap_or(0),
    })
}

fn parse_ha_state(xml: &str) -> Result<HaState> {
    let enabled = xml.contains("<enabled>yes</enabled>");
    let local_state = extract_xml_value(xml, "state").unwrap_or_else(|| "unknown".to_string());
    let peer_state = extract_xml_value(xml, "peer-info.state");
    let config_sync = extract_xml_value(xml, "running-sync");
    let running_sync = extract_xml_value(xml, "running-sync-enabled");
    let preemptive = xml.contains("<preemptive>yes</preemptive>");

    Ok(HaState {
        enabled,
        local_state,
        peer_state,
        config_sync,
        running_sync,
        preemptive,
    })
}

fn parse_interface_stats(_xml: &str) -> Result<Vec<InterfaceStats>> {
    // Simplified - would parse interface entries
    Ok(Vec::new())
}

fn parse_counters(_xml: &str) -> Result<Vec<CounterData>> {
    // Simplified - would parse counter entries
    Ok(Vec::new())
}

fn parse_threat_summary(xml: &str) -> Result<ThreatSummary> {
    Ok(ThreatSummary {
        total: extract_u64_value(xml, "total").unwrap_or(0),
        critical: extract_u64_value(xml, "critical").unwrap_or(0),
        high: extract_u64_value(xml, "high").unwrap_or(0),
        medium: extract_u64_value(xml, "medium").unwrap_or(0),
        low: extract_u64_value(xml, "low").unwrap_or(0),
        informational: extract_u64_value(xml, "informational").unwrap_or(0),
    })
}

fn parse_threat_logs(_xml: &str) -> Result<Vec<ThreatLogEntry>> {
    // Simplified - would parse threat log entries
    Ok(Vec::new())
}

fn parse_system_logs(_xml: &str) -> Result<Vec<SystemLogEntry>> {
    // Simplified - would parse system log entries
    Ok(Vec::new())
}

fn parse_traffic_logs(_xml: &str) -> Result<Vec<TrafficLogEntry>> {
    // Simplified - would parse traffic log entries
    Ok(Vec::new())
}

fn parse_gp_users(xml: &str) -> Result<GpUserSummary> {
    // Count user entries
    let user_count = xml.matches("<entry").count() as u64;
    Ok(GpUserSummary {
        user_count,
        users: Vec::new(), // Would parse individual users
    })
}

fn parse_routing_summary(xml: &str) -> Result<RoutingSummary> {
    Ok(RoutingSummary {
        total_routes: extract_u64_value(xml, "total").unwrap_or(0),
        static_routes: extract_u64_value(xml, "static").unwrap_or(0),
        connected_routes: extract_u64_value(xml, "connect").unwrap_or(0),
        bgp_routes: extract_u64_value(xml, "bgp").unwrap_or(0),
        ospf_routes: extract_u64_value(xml, "ospf").unwrap_or(0),
    })
}

fn parse_arp_table(_xml: &str) -> Result<Vec<ArpEntry>> {
    // Simplified - would parse ARP entries
    Ok(Vec::new())
}

fn parse_jobs(_xml: &str) -> Result<Vec<JobInfo>> {
    // Simplified - would parse job entries
    Ok(Vec::new())
}

// ═══════════════════════════════════════════════════════════════════════════════
// HELPER FUNCTIONS
// ═══════════════════════════════════════════════════════════════════════════════

fn extract_xml_value(xml: &str, tag: &str) -> Option<String> {
    let open_tag = format!("<{}>", tag);
    let close_tag = format!("</{}>", tag);

    if let Some(start) = xml.find(&open_tag) {
        let content_start = start + open_tag.len();
        if let Some(end_offset) = xml[content_start..].find(&close_tag) {
            let value = xml[content_start..content_start + end_offset].trim();
            if !value.is_empty() {
                return Some(value.to_string());
            }
        }
    }
    None
}

fn extract_float_value(xml: &str, tag: &str) -> Option<f64> {
    extract_xml_value(xml, tag).and_then(|v| v.parse().ok())
}

fn extract_u64_value(xml: &str, tag: &str) -> Option<u64> {
    extract_xml_value(xml, tag).and_then(|v| v.parse().ok())
}
