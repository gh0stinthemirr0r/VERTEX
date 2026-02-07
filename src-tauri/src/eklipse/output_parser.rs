//! EKLIPSE Output Parser Pipeline
//!
//! Specialized parsers for PAN-OS monitoring commands that convert
//! raw CLI output into structured metrics and telemetry data.

use chrono::Utc;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::types::*;
use crate::parsers::{KeyValueParser, TableParser, OutputParser as ParserTrait};

// ═══════════════════════════════════════════════════════════════════════════════
// PARSER RESULT TYPES
// ═══════════════════════════════════════════════════════════════════════════════

/// Parsed resource metrics from "show system resources"
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ParsedResources {
    pub cpu_management: f64,
    pub cpu_dataplane: f64,
    pub memory_management: f64,
    pub memory_dataplane: f64,
    pub load_average: [f64; 3],
    pub process_count: u32,
}

/// Parsed session information
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ParsedSessions {
    pub active: u64,
    pub max: u64,
    pub tcp: u64,
    pub udp: u64,
    pub icmp: u64,
    pub other: u64,
    pub setup_rate: f64,
    pub teardown_rate: f64,
    pub utilization: f64,
}

/// Parsed packet buffer state
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ParsedPacketBuffer {
    pub usage_percent: f64,
    pub pbp_activated: bool,
    pub blocked_ips: Vec<String>,
    pub zones: Vec<ParsedPbpZone>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ParsedPbpZone {
    pub name: String,
    pub usage_percent: f64,
    pub alert_threshold: f64,
    pub activate_threshold: f64,
    pub activated: bool,
}

/// Parsed HA state
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ParsedHaState {
    pub enabled: bool,
    pub local_state: String,
    pub peer_state: Option<String>,
    pub config_sync: Option<String>,
    pub running_sync: Option<String>,
    pub preemptive: bool,
    pub ha_link_status: Option<String>,
    pub priority: Option<u32>,
}

/// Parsed interface statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ParsedInterface {
    pub name: String,
    pub state: String,
    pub speed: String,
    pub rx_bytes: u64,
    pub tx_bytes: u64,
    pub rx_packets: u64,
    pub tx_packets: u64,
    pub rx_errors: u64,
    pub tx_errors: u64,
    pub zone: Option<String>,
}

/// Parsed counter entry
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ParsedCounter {
    pub name: String,
    pub value: i64,
    pub delta: i64,
    pub rate: f64,
    pub severity: String,
    pub category: String,
    pub aspect: String,
    pub description: String,
}

/// Parsed GlobalProtect statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ParsedGlobalProtect {
    pub current_users: u32,
    pub max_users: u32,
    pub tunnels_active: u32,
    pub tunnels_total: u32,
}

// ═══════════════════════════════════════════════════════════════════════════════
// OUTPUT PARSER
// ═══════════════════════════════════════════════════════════════════════════════

/// Main parser for EKLIPSE monitoring output
pub struct OutputParser {
    /// Regex cache
    cpu_regex: Regex,
    memory_regex: Regex,
    load_regex: Regex,
    session_regex: Regex,
    pbp_regex: Regex,
}

impl Default for OutputParser {
    fn default() -> Self {
        Self::new()
    }
}

impl OutputParser {
    pub fn new() -> Self {
        Self {
            cpu_regex: Regex::new(r"(?i)(?:cpu|load).*?(\d+(?:\.\d+)?)\s*%").unwrap(),
            memory_regex: Regex::new(r"(?i)(?:mem|memory).*?(\d+(?:\.\d+)?)\s*%").unwrap(),
            load_regex: Regex::new(r"load average:\s*([\d.]+),?\s*([\d.]+),?\s*([\d.]+)").unwrap(),
            session_regex: Regex::new(r"(\d+)\s+sessions?").unwrap(),
            pbp_regex: Regex::new(r"packet buffer.*?(\d+(?:\.\d+)?)\s*%").unwrap(),
        }
    }

    /// Parse system resources output
    pub fn parse_resources(&self, output: &str) -> ParsedResources {
        let mut result = ParsedResources::default();
        let kv = KeyValueParser::default().parse(output);

        // Parse CPU - look for various patterns
        if let Some(cpu) = kv.get("cpu") {
            if let Ok(val) = cpu.trim_end_matches('%').parse::<f64>() {
                result.cpu_management = val;
            }
        }

        // Try to extract from "top" style output
        for line in output.lines() {
            let line_lower = line.to_lowercase();

            // CPU extraction
            if line_lower.contains("cpu") || line_lower.contains("%cpu") {
                if let Some(cap) = self.cpu_regex.captures(line) {
                    if let Ok(val) = cap[1].parse::<f64>() {
                        if result.cpu_management == 0.0 {
                            result.cpu_management = val;
                        } else if result.cpu_dataplane == 0.0 {
                            result.cpu_dataplane = val;
                        }
                    }
                }
            }

            // Memory extraction
            if line_lower.contains("mem") {
                if let Some(cap) = self.memory_regex.captures(line) {
                    if let Ok(val) = cap[1].parse::<f64>() {
                        if result.memory_management == 0.0 {
                            result.memory_management = val;
                        } else if result.memory_dataplane == 0.0 {
                            result.memory_dataplane = val;
                        }
                    }
                }
            }

            // Load average
            if line_lower.contains("load average") {
                if let Some(cap) = self.load_regex.captures(line) {
                    result.load_average[0] = cap[1].parse().unwrap_or(0.0);
                    result.load_average[1] = cap[2].parse().unwrap_or(0.0);
                    result.load_average[2] = cap[3].parse().unwrap_or(0.0);
                }
            }
        }

        // Key-value based parsing
        for (key, value) in &kv {
            let key_lower = key.to_lowercase();
            if key_lower.contains("management") && key_lower.contains("cpu") {
                if let Ok(val) = value.trim_end_matches('%').parse::<f64>() {
                    result.cpu_management = val;
                }
            }
            if key_lower.contains("dataplane") && key_lower.contains("cpu") {
                if let Ok(val) = value.trim_end_matches('%').parse::<f64>() {
                    result.cpu_dataplane = val;
                }
            }
        }

        result
    }

    /// Parse session info output
    pub fn parse_sessions(&self, output: &str) -> ParsedSessions {
        let mut result = ParsedSessions::default();
        let kv = KeyValueParser::default().parse(output);

        // Key-value based parsing
        for (key, value) in &kv {
            let key_lower = key.to_lowercase();
            let clean_val = value.replace(",", "").trim().to_string();

            if key_lower.contains("num active") || key_lower == "active" {
                result.active = clean_val.parse().unwrap_or(0);
            } else if key_lower.contains("max") && key_lower.contains("session") {
                result.max = clean_val.parse().unwrap_or(0);
            } else if key_lower.contains("tcp") {
                result.tcp = clean_val.parse().unwrap_or(0);
            } else if key_lower.contains("udp") {
                result.udp = clean_val.parse().unwrap_or(0);
            } else if key_lower.contains("icmp") {
                result.icmp = clean_val.parse().unwrap_or(0);
            } else if key_lower.contains("cps") || key_lower.contains("setup") {
                result.setup_rate = clean_val.parse().unwrap_or(0.0);
            }
        }

        // Calculate utilization
        if result.max > 0 {
            result.utilization = (result.active as f64 / result.max as f64) * 100.0;
        }

        // Extract from lines
        for line in output.lines() {
            let line_lower = line.to_lowercase();

            // Pattern: "number of sessions: 12345"
            if line_lower.contains("number of") && line_lower.contains("session") {
                if let Some(cap) = self.session_regex.captures(line) {
                    if let Ok(val) = cap[1].parse::<u64>() {
                        if result.active == 0 {
                            result.active = val;
                        }
                    }
                }
            }
        }

        result
    }

    /// Parse packet buffer/PBP output
    pub fn parse_packet_buffer(&self, output: &str) -> ParsedPacketBuffer {
        let mut result = ParsedPacketBuffer::default();

        for line in output.lines() {
            let line_lower = line.to_lowercase();

            // Check for PBP activation
            if line_lower.contains("packet buffer protection") {
                if line_lower.contains("activated") || line_lower.contains("enabled") {
                    result.pbp_activated = true;
                }
            }

            // Extract usage percentage
            if line_lower.contains("packet buffer") || line_lower.contains("buffer utilization") {
                if let Some(cap) = self.pbp_regex.captures(line) {
                    if let Ok(val) = cap[1].parse::<f64>() {
                        result.usage_percent = val;
                    }
                }
            }

            // Look for percentage pattern in general
            if line_lower.contains("utilization") || line_lower.contains("usage") {
                let percent_re = Regex::new(r"(\d+(?:\.\d+)?)\s*%").unwrap();
                if let Some(cap) = percent_re.captures(line) {
                    if let Ok(val) = cap[1].parse::<f64>() {
                        if result.usage_percent == 0.0 {
                            result.usage_percent = val;
                        }
                    }
                }
            }

            // Parse zone information
            if line.contains("Zone:") || line.contains("zone:") {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2 {
                    let zone = ParsedPbpZone {
                        name: parts[1].to_string(),
                        ..Default::default()
                    };
                    result.zones.push(zone);
                }
            }
        }

        result
    }

    /// Parse HA state output
    pub fn parse_ha_state(&self, output: &str) -> ParsedHaState {
        let mut result = ParsedHaState::default();
        let kv = KeyValueParser::default().parse(output);

        // Check if HA is enabled
        if output.to_lowercase().contains("ha mode") || output.to_lowercase().contains("high-availability") {
            result.enabled = !output.to_lowercase().contains("disabled");
        }

        for (key, value) in &kv {
            let key_lower = key.to_lowercase();

            if key_lower.contains("state") && !key_lower.contains("peer") {
                result.local_state = value.clone();
            } else if key_lower.contains("peer") && key_lower.contains("state") {
                result.peer_state = Some(value.clone());
            } else if key_lower.contains("config") && key_lower.contains("sync") {
                result.config_sync = Some(value.clone());
            } else if key_lower.contains("running") && key_lower.contains("sync") {
                result.running_sync = Some(value.clone());
            } else if key_lower.contains("preempt") {
                result.preemptive = value.to_lowercase().contains("yes") || value.to_lowercase().contains("true");
            } else if key_lower.contains("priority") {
                result.priority = value.parse().ok();
            } else if key_lower.contains("link") && key_lower.contains("status") {
                result.ha_link_status = Some(value.clone());
            }
        }

        // Extract state from common patterns
        for line in output.lines() {
            let line_lower = line.to_lowercase();

            if line_lower.contains("local state:") {
                let parts: Vec<&str> = line.split(':').collect();
                if parts.len() >= 2 {
                    result.local_state = parts[1].trim().to_string();
                }
            }

            if line_lower.contains("active") && !line_lower.contains("passive") {
                if result.local_state.is_empty() {
                    result.local_state = "active".to_string();
                }
            } else if line_lower.contains("passive") {
                if result.local_state.is_empty() {
                    result.local_state = "passive".to_string();
                }
            }
        }

        result
    }

    /// Parse interface statistics
    pub fn parse_interfaces(&self, output: &str) -> Vec<ParsedInterface> {
        let mut interfaces = Vec::new();

        // Try table parsing first
        if let Ok(table) = TableParser::default().parse(output) {
            for row in table.rows {
                let mut iface = ParsedInterface::default();

                for (col, val) in table.headers.iter().zip(row.iter()) {
                    let col_lower = col.to_lowercase();
                    let clean_val = val.replace(",", "").trim().to_string();

                    if col_lower == "name" || col_lower == "interface" {
                        iface.name = clean_val;
                    } else if col_lower.contains("state") || col_lower == "status" {
                        iface.state = clean_val;
                    } else if col_lower.contains("speed") {
                        iface.speed = clean_val;
                    } else if col_lower.contains("rx") && col_lower.contains("byte") {
                        iface.rx_bytes = clean_val.parse().unwrap_or(0);
                    } else if col_lower.contains("tx") && col_lower.contains("byte") {
                        iface.tx_bytes = clean_val.parse().unwrap_or(0);
                    } else if col_lower.contains("rx") && col_lower.contains("pkt") {
                        iface.rx_packets = clean_val.parse().unwrap_or(0);
                    } else if col_lower.contains("tx") && col_lower.contains("pkt") {
                        iface.tx_packets = clean_val.parse().unwrap_or(0);
                    } else if col_lower.contains("rx") && col_lower.contains("err") {
                        iface.rx_errors = clean_val.parse().unwrap_or(0);
                    } else if col_lower.contains("tx") && col_lower.contains("err") {
                        iface.tx_errors = clean_val.parse().unwrap_or(0);
                    } else if col_lower == "zone" {
                        iface.zone = Some(clean_val);
                    }
                }

                if !iface.name.is_empty() {
                    interfaces.push(iface);
                }
            }
        }

        // Fallback: line-by-line parsing for non-table format
        if interfaces.is_empty() {
            let iface_re = Regex::new(r"(?i)(ethernet\d+/\d+|ae\d+|loopback\.\d+|tunnel\.\d+|vlan\.\d+)").unwrap();
            let mut current_iface: Option<ParsedInterface> = None;

            for line in output.lines() {
                if let Some(cap) = iface_re.captures(line) {
                    // Save previous interface
                    if let Some(iface) = current_iface.take() {
                        interfaces.push(iface);
                    }
                    current_iface = Some(ParsedInterface {
                        name: cap[1].to_string(),
                        ..Default::default()
                    });
                }

                if let Some(ref mut iface) = current_iface {
                    let line_lower = line.to_lowercase();
                    if line_lower.contains("state:") {
                        let parts: Vec<&str> = line.split(':').collect();
                        if parts.len() >= 2 {
                            iface.state = parts[1].trim().to_string();
                        }
                    } else if line_lower.contains("speed:") {
                        let parts: Vec<&str> = line.split(':').collect();
                        if parts.len() >= 2 {
                            iface.speed = parts[1].trim().to_string();
                        }
                    }
                }
            }

            // Don't forget the last one
            if let Some(iface) = current_iface {
                interfaces.push(iface);
            }
        }

        interfaces
    }

    /// Parse counter output (global counters)
    pub fn parse_counters(&self, output: &str) -> Vec<ParsedCounter> {
        let mut counters = Vec::new();

        // Try table parsing
        if let Ok(table) = TableParser::default().parse(output) {
            for row in table.rows {
                let mut counter = ParsedCounter::default();

                for (col, val) in table.headers.iter().zip(row.iter()) {
                    let col_lower = col.to_lowercase();
                    let clean_val = val.trim().to_string();

                    if col_lower == "name" || col_lower == "counter" {
                        counter.name = clean_val;
                    } else if col_lower == "value" {
                        counter.value = clean_val.replace(",", "").parse().unwrap_or(0);
                    } else if col_lower == "delta" {
                        counter.delta = clean_val.replace(",", "").parse().unwrap_or(0);
                    } else if col_lower == "rate" {
                        counter.rate = clean_val.replace(",", "").parse().unwrap_or(0.0);
                    } else if col_lower == "severity" {
                        counter.severity = clean_val;
                    } else if col_lower == "category" {
                        counter.category = clean_val;
                    } else if col_lower == "aspect" {
                        counter.aspect = clean_val;
                    } else if col_lower == "desc" || col_lower == "description" {
                        counter.description = clean_val;
                    }
                }

                if !counter.name.is_empty() {
                    counters.push(counter);
                }
            }
        }

        counters
    }

    /// Parse GlobalProtect statistics
    pub fn parse_globalprotect(&self, output: &str) -> ParsedGlobalProtect {
        let mut result = ParsedGlobalProtect::default();
        let kv = KeyValueParser::default().parse(output);

        for (key, value) in &kv {
            let key_lower = key.to_lowercase();
            let clean_val = value.replace(",", "").trim().to_string();

            if key_lower.contains("current") && key_lower.contains("user") {
                result.current_users = clean_val.parse().unwrap_or(0);
            } else if key_lower.contains("max") && key_lower.contains("user") {
                result.max_users = clean_val.parse().unwrap_or(0);
            } else if key_lower.contains("tunnel") && key_lower.contains("active") {
                result.tunnels_active = clean_val.parse().unwrap_or(0);
            } else if key_lower.contains("tunnel") && key_lower.contains("total") {
                result.tunnels_total = clean_val.parse().unwrap_or(0);
            }
        }

        // Line pattern matching
        for line in output.lines() {
            let line_lower = line.to_lowercase();
            let num_re = Regex::new(r"(\d+)").unwrap();

            if line_lower.contains("current user") || line_lower.contains("connected user") {
                if let Some(cap) = num_re.captures(line) {
                    result.current_users = cap[1].parse().unwrap_or(0);
                }
            }
        }

        result
    }

    /// Convert parsed resources to metric points
    pub fn resources_to_metrics(&self, parsed: &ParsedResources) -> Vec<MetricPoint> {
        let now = Utc::now();
        vec![
            MetricPoint {
                timestamp: now,
                source: DataSource::Ssh,
                category: MetricCategory::Cpu,
                key: "cpu.management".to_string(),
                value: parsed.cpu_management,
                unit: MetricUnit::Percent,
                metadata: None,
            },
            MetricPoint {
                timestamp: now,
                source: DataSource::Ssh,
                category: MetricCategory::Cpu,
                key: "cpu.dataplane".to_string(),
                value: parsed.cpu_dataplane,
                unit: MetricUnit::Percent,
                metadata: None,
            },
            MetricPoint {
                timestamp: now,
                source: DataSource::Ssh,
                category: MetricCategory::Memory,
                key: "memory.management".to_string(),
                value: parsed.memory_management,
                unit: MetricUnit::Percent,
                metadata: None,
            },
            MetricPoint {
                timestamp: now,
                source: DataSource::Ssh,
                category: MetricCategory::Memory,
                key: "memory.dataplane".to_string(),
                value: parsed.memory_dataplane,
                unit: MetricUnit::Percent,
                metadata: None,
            },
        ]
    }

    /// Convert parsed sessions to metric points
    pub fn sessions_to_metrics(&self, parsed: &ParsedSessions) -> Vec<MetricPoint> {
        let now = Utc::now();
        vec![
            MetricPoint {
                timestamp: now,
                source: DataSource::Ssh,
                category: MetricCategory::Sessions,
                key: "sessions.active".to_string(),
                value: parsed.active as f64,
                unit: MetricUnit::Count,
                metadata: None,
            },
            MetricPoint {
                timestamp: now,
                source: DataSource::Ssh,
                category: MetricCategory::Sessions,
                key: "sessions.utilization".to_string(),
                value: parsed.utilization,
                unit: MetricUnit::Percent,
                metadata: None,
            },
            MetricPoint {
                timestamp: now,
                source: DataSource::Ssh,
                category: MetricCategory::Sessions,
                key: "sessions.tcp".to_string(),
                value: parsed.tcp as f64,
                unit: MetricUnit::Count,
                metadata: None,
            },
            MetricPoint {
                timestamp: now,
                source: DataSource::Ssh,
                category: MetricCategory::Sessions,
                key: "sessions.udp".to_string(),
                value: parsed.udp as f64,
                unit: MetricUnit::Count,
                metadata: None,
            },
            MetricPoint {
                timestamp: now,
                source: DataSource::Ssh,
                category: MetricCategory::Sessions,
                key: "sessions.setup_rate".to_string(),
                value: parsed.setup_rate,
                unit: MetricUnit::Count,
                metadata: None,
            },
        ]
    }

    /// Convert parsed packet buffer to metric points
    pub fn packet_buffer_to_metrics(&self, parsed: &ParsedPacketBuffer) -> Vec<MetricPoint> {
        let now = Utc::now();
        let mut metadata = HashMap::new();
        metadata.insert("pbp_activated".to_string(), parsed.pbp_activated.to_string());

        vec![
            MetricPoint {
                timestamp: now,
                source: DataSource::Ssh,
                category: MetricCategory::Buffers,
                key: "packet_buffer.usage".to_string(),
                value: parsed.usage_percent,
                unit: MetricUnit::Percent,
                metadata: Some(metadata),
            },
        ]
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// COMMAND ROUTER
// ═══════════════════════════════════════════════════════════════════════════════

/// Routes command output to appropriate parser
pub struct CommandRouter {
    parser: OutputParser,
}

impl Default for CommandRouter {
    fn default() -> Self {
        Self::new()
    }
}

impl CommandRouter {
    pub fn new() -> Self {
        Self {
            parser: OutputParser::new(),
        }
    }

    /// Parse command output based on the command that was executed
    pub fn parse(&self, command: &str, output: &str) -> Vec<MetricPoint> {
        let cmd_lower = command.to_lowercase();

        if cmd_lower.contains("system resources") || cmd_lower.contains("resource-monitor") {
            let parsed = self.parser.parse_resources(output);
            self.parser.resources_to_metrics(&parsed)
        } else if cmd_lower.contains("session info") || cmd_lower.contains("session all") {
            let parsed = self.parser.parse_sessions(output);
            self.parser.sessions_to_metrics(&parsed)
        } else if cmd_lower.contains("ingress-backlogs") || cmd_lower.contains("packet-buffer") {
            let parsed = self.parser.parse_packet_buffer(output);
            self.parser.packet_buffer_to_metrics(&parsed)
        } else {
            // Return empty for commands we don't know how to parse
            Vec::new()
        }
    }

    /// Get the parser for direct access
    pub fn parser(&self) -> &OutputParser {
        &self.parser
    }
}
