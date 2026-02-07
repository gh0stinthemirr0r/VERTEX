// ═══════════════════════════════════════════════════════════════════════════════
// Tech Analyzer CLI Parser - Parses CLI output from tech support txt files
// This parser extracts rich diagnostic data from the main techsupport_*.txt file
// ═══════════════════════════════════════════════════════════════════════════════

use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use regex::Regex;
use lazy_static::lazy_static;
use chrono::{DateTime, Utc, NaiveDateTime, TimeZone, Datelike};
use tracing::{info, warn, debug};

use super::models::*;
use super::TechAnalyzerError;

lazy_static! {
    // Command header pattern
    static ref COMMAND_RE: Regex = Regex::new(r"^>\s*(.+)$").unwrap();

    // Key-value pattern (key: value)
    static ref KV_RE: Regex = Regex::new(r"^([a-zA-Z0-9_-]+):\s*(.*)$").unwrap();

    // Session line pattern
    static ref SESSION_RE: Regex = Regex::new(
        r"(\d+)\s+([\w-]+)\s+(ACTIVE|DISCARD|INIT|CLOSE)\s+(\w+)"
    ).unwrap();

    // Resource percentage pattern
    static ref RESOURCE_PCT_RE: Regex = Regex::new(r"(\d+(?:\.\d+)?)\s*%").unwrap();

    // Security rule pattern
    static ref RULE_PATTERN: Regex = Regex::new(
        r#""([^"]+);\s*index:\s*(\d+)"\s*\{"#
    ).unwrap();

    // HA state pattern
    static ref HA_STATE_RE: Regex = Regex::new(
        r"State:\s*(active|passive|initial|non-functional)\s*\(last\s+(\d+)\s+days?\)"
    ).unwrap();
}

/// CLI Output Parser - Extracts structured data from techsupport_*.txt
pub struct CliOutputParser {
    /// Maximum lines to process (for safety)
    max_lines: usize,
}

impl CliOutputParser {
    pub fn new() -> Self {
        Self {
            max_lines: 500_000, // Process up to 500K lines
        }
    }

    /// Parse the main CLI output file and extract all available data
    pub fn parse_cli_output(&self, path: &str) -> Result<CliParsedData, TechAnalyzerError> {
        info!("[CliParser] Parsing CLI output file: {}", path);

        let file = File::open(path)
            .map_err(|e| TechAnalyzerError::IoError(format!("Failed to open CLI file: {}", e)))?;

        let reader = BufReader::new(file);
        let mut data = CliParsedData::default();
        let mut current_section: Option<String> = None;
        let mut section_content: Vec<String> = Vec::new();
        let mut line_count = 0;

        for line_result in reader.lines() {
            line_count += 1;
            if line_count > self.max_lines {
                warn!("[CliParser] Reached max lines limit: {}", self.max_lines);
                break;
            }

            let line = match line_result {
                Ok(l) => l,
                Err(_) => continue,
            };

            // Check for new command
            if let Some(caps) = COMMAND_RE.captures(&line) {
                // Process previous section if exists
                if let Some(ref section) = current_section {
                    self.process_section(section, &section_content, &mut data);
                }

                current_section = Some(caps.get(1).map(|m| m.as_str().to_string()).unwrap_or_default());
                section_content.clear();
            } else if current_section.is_some() {
                section_content.push(line);
            }
        }

        // Process final section
        if let Some(ref section) = current_section {
            self.process_section(section, &section_content, &mut data);
        }

        info!("[CliParser] Processed {} lines", line_count);
        Ok(data)
    }

    /// Parse separate CLI log files (show_log_system.txt, show_log_config.txt, etc.)
    /// These files have a different format than the main techsupport file
    pub fn parse_cli_log_files(&self, log_files: &[String], data: &mut CliParsedData) {
        for file_path in log_files {
            let file_name = Path::new(file_path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("");

            if file_name == "show_log_system.txt" {
                info!("[CliParser] Parsing system log file: {}", file_path);
                self.parse_standalone_system_log(file_path, data);
            } else if file_name == "show_log_config.txt" {
                info!("[CliParser] Parsing config log file: {}", file_path);
                self.parse_standalone_config_log(file_path, data);
            } else if file_name == "show_log_alarm.txt" {
                info!("[CliParser] Parsing alarm log file: {}", file_path);
                self.parse_standalone_alarm_log(file_path, data);
            } else if file_name == "show_log_globalprotect.txt" {
                info!("[CliParser] Parsing GlobalProtect log file: {}", file_path);
                self.parse_standalone_globalprotect_log(file_path, data);
            } else if file_name == "show_log_traffic.txt" {
                info!("[CliParser] Parsing traffic log file: {}", file_path);
                self.parse_standalone_traffic_log(file_path, data);
            } else if file_name == "show_session_all.txt" {
                info!("[CliParser] Parsing session all file: {}", file_path);
                self.parse_standalone_session_all(file_path, data);
            }
        }
    }

    /// Parse standalone show_log_system.txt file
    /// Format: Time Severity Subtype Object EventID ID Description
    fn parse_standalone_system_log(&self, path: &str, data: &mut CliParsedData) {
        let file = match File::open(path) {
            Ok(f) => f,
            Err(e) => {
                warn!("[CliParser] Failed to open system log: {}", e);
                return;
            }
        };

        let reader = BufReader::new(file);
        let mut line_count = 0;
        let max_log_lines = 100_000; // Limit for large log files

        // Issue tracking: key = (category, title), value = (severity, description, count, first_seen, last_seen)
        let mut issues: HashMap<(String, String), (String, String, u32, Option<String>, Option<String>)> = HashMap::new();

        for line_result in reader.lines() {
            line_count += 1;
            if line_count > max_log_lines {
                warn!("[CliParser] Reached max log lines limit: {}", max_log_lines);
                break;
            }

            let line = match line_result {
                Ok(l) => l,
                Err(_) => continue,
            };

            let trimmed = line.trim();

            // Skip header and separator lines
            if trimmed.is_empty() ||
               trimmed.starts_with("Time") ||
               trimmed.starts_with("===") ||
               trimmed.len() < 30 {
                continue;
            }

            // Parse the structured log line
            // Format: 2026/01/13 14:40:35 high userid connect-agent-failu 0 TS-Agent...
            self.parse_system_log_line(trimmed, &mut issues);
        }

        // Convert issues map to CliSystemIssue vec
        for ((category, title), (severity, description, count, first_seen, last_seen)) in issues {
            // Check if issue already exists
            if let Some(existing) = data.system_issues.iter_mut()
                .find(|i| i.title == title && i.category == category) {
                existing.count += count;
                // Update timestamps if needed
                if first_seen.is_some() && (existing.first_seen.is_none() || first_seen < existing.first_seen) {
                    existing.first_seen = first_seen;
                }
                if last_seen.is_some() && (existing.last_seen.is_none() || last_seen > existing.last_seen) {
                    existing.last_seen = last_seen.clone();
                }
            } else {
                data.system_issues.push(CliSystemIssue {
                    severity,
                    category,
                    title,
                    description,
                    count,
                    first_seen,
                    last_seen,
                    source: "show_log_system".to_string(),
                });
            }
        }

        // Sort by severity
        data.system_issues.sort_by(|a, b| {
            let severity_order = |s: &str| match s {
                "critical" => 0,
                "high" => 1,
                "medium" => 2,
                "low" => 3,
                "info" => 4,
                _ => 5,
            };
            severity_order(&a.severity).cmp(&severity_order(&b.severity))
                .then_with(|| b.count.cmp(&a.count))
        });

        info!("[CliParser] Parsed {} lines from system log, found {} unique issues",
            line_count, data.system_issues.len());
    }

    /// Parse a single system log line and categorize the issue
    fn parse_system_log_line(
        &self,
        line: &str,
        issues: &mut HashMap<(String, String), (String, String, u32, Option<String>, Option<String>)>
    ) {
        // Extract timestamp (first 19 chars: 2026/01/13 14:40:35)
        let timestamp = if line.len() >= 19 {
            Some(line[..19].to_string())
        } else {
            None
        };

        let line_lower = line.to_lowercase();

        // User-ID / TS-Agent issues
        if (line_lower.contains("ts-agent") || line_lower.contains("ts agent")) &&
           (line_lower.contains("failed") || line_lower.contains("error") || line_lower.contains("disconnect")) {
            let key = ("user_id".to_string(), "User-ID Agent Connection Failure".to_string());
            let entry = issues.entry(key).or_insert((
                "high".to_string(),
                "User-ID TS-Agent connection failures detected. User identity mapping may be incomplete.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // Authentication failures
        else if line_lower.contains("authentication") &&
                (line_lower.contains("failed") || line_lower.contains("failure") || line_lower.contains("denied")) {
            let key = ("authentication".to_string(), "Authentication Failure".to_string());
            let entry = issues.entry(key).or_insert((
                "high".to_string(),
                "Authentication failures detected. Review authentication server connectivity and credentials.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // LDAP/RADIUS server issues
        else if (line_lower.contains("ldap") || line_lower.contains("radius")) &&
                (line_lower.contains("unreachable") || line_lower.contains("timeout") || line_lower.contains("failed") || line_lower.contains("error")) {
            let key = ("authentication".to_string(), "Auth Server Connectivity Issue".to_string());
            let entry = issues.entry(key).or_insert((
                "high".to_string(),
                "Authentication server (LDAP/RADIUS) connectivity issues detected.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // SSL/TLS handshake failures
        else if (line_lower.contains("ssl") || line_lower.contains("tls")) &&
                line_lower.contains("handshake") &&
                (line_lower.contains("failed") || line_lower.contains("error")) {
            let key = ("ssl".to_string(), "SSL/TLS Handshake Failure".to_string());
            let entry = issues.entry(key).or_insert((
                "medium".to_string(),
                "SSL/TLS handshake failures detected. May indicate decryption or certificate issues.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // Certificate issues
        else if line_lower.contains("certificate") &&
                (line_lower.contains("expired") || line_lower.contains("invalid") || line_lower.contains("revoked")) {
            let key = ("ssl".to_string(), "Certificate Issue".to_string());
            let entry = issues.entry(key).or_insert((
                "high".to_string(),
                "Certificate validation issues detected. Check certificate expiration and trust chain.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // IoT cloud errors
        else if line_lower.contains("iot") &&
                (line_lower.contains("grpc") || line_lower.contains("cloud")) &&
                (line_lower.contains("error") || line_lower.contains("failed")) {
            let key = ("iot".to_string(), "IoT Cloud Connection Error".to_string());
            let entry = issues.entry(key).or_insert((
                "medium".to_string(),
                "IoT Security cloud connection errors detected.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // Commit failures
        else if line_lower.contains("commit") &&
                (line_lower.contains("failed") || line_lower.contains("failure") || line_lower.contains("error")) {
            let key = ("commit".to_string(), "Commit Failure".to_string());
            let entry = issues.entry(key).or_insert((
                "high".to_string(),
                "Configuration commit failures detected. Review commit logs for details.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // HA synchronization issues
        else if (line_lower.contains("ha") || line_lower.contains("high-availability")) &&
                (line_lower.contains("sync") || line_lower.contains("synchronization")) &&
                (line_lower.contains("failed") || line_lower.contains("error") || line_lower.contains("mismatch")) {
            let key = ("ha".to_string(), "HA Synchronization Issue".to_string());
            let entry = issues.entry(key).or_insert((
                "critical".to_string(),
                "High Availability synchronization issues detected.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // HA state changes
        else if (line_lower.contains("ha ") || line_lower.contains("failover")) &&
                line_lower.contains("state") {
            let key = ("ha".to_string(), "HA State Change".to_string());
            let entry = issues.entry(key).or_insert((
                "high".to_string(),
                "High Availability state changes detected.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // VPN/IPSec tunnel issues
        else if (line_lower.contains("ipsec") || line_lower.contains("ike") || line_lower.contains("tunnel")) &&
                (line_lower.contains("down") || line_lower.contains("failed") || line_lower.contains("timeout")) &&
                !line_lower.contains("shutdown") {
            let key = ("vpn".to_string(), "VPN Tunnel Issue".to_string());
            let entry = issues.entry(key).or_insert((
                "high".to_string(),
                "VPN/IPSec tunnel connectivity issues detected.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // GlobalProtect issues
        else if line_lower.contains("globalprotect") &&
                (line_lower.contains("error") || line_lower.contains("failed") || line_lower.contains("disconnect")) {
            let key = ("vpn".to_string(), "GlobalProtect Issue".to_string());
            let entry = issues.entry(key).or_insert((
                "medium".to_string(),
                "GlobalProtect gateway or portal issues detected.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // System crashes
        else if line_lower.contains("sigabrt") || line_lower.contains("sigsegv") ||
                line_lower.contains("core dump") || line_lower.contains("panic") ||
                line_lower.contains("crashed") {
            let key = ("system".to_string(), "System Crash Detected".to_string());
            let entry = issues.entry(key).or_insert((
                "critical".to_string(),
                "System crash or panic detected. Review core dumps and contact TAC if recurring.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // Out of memory
        else if line_lower.contains("out of memory") || line_lower.contains("oom") ||
                line_lower.contains("memory exhausted") {
            let key = ("system".to_string(), "Memory Exhaustion".to_string());
            let entry = issues.entry(key).or_insert((
                "critical".to_string(),
                "Out of memory condition detected.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // Disk space issues
        else if line_lower.contains("disk") &&
                (line_lower.contains("full") || line_lower.contains("low space") || line_lower.contains("no space")) {
            let key = ("system".to_string(), "Disk Space Issue".to_string());
            let entry = issues.entry(key).or_insert((
                "high".to_string(),
                "Disk space issues detected.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // License issues
        else if line_lower.contains("license") &&
                (line_lower.contains("expired") || line_lower.contains("invalid") || line_lower.contains("missing")) {
            let key = ("system".to_string(), "License Issue".to_string());
            let entry = issues.entry(key).or_insert((
                "high".to_string(),
                "License issues detected. Review license status.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // Content/update failures
        else if (line_lower.contains("content") || line_lower.contains("update") || line_lower.contains("download")) &&
                line_lower.contains("failed") {
            let key = ("system".to_string(), "Content Update Failure".to_string());
            let entry = issues.entry(key).or_insert((
                "medium".to_string(),
                "Content or software update failures detected.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // DNS resolution failures
        else if line_lower.contains("dns") &&
                (line_lower.contains("failed") || line_lower.contains("timeout") || line_lower.contains("error")) {
            let key = ("system".to_string(), "DNS Resolution Failure".to_string());
            let entry = issues.entry(key).or_insert((
                "medium".to_string(),
                "DNS resolution failures detected.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // NTP sync issues
        else if line_lower.contains("ntp") &&
                (line_lower.contains("failed") || line_lower.contains("unreachable") || line_lower.contains("not synced")) {
            let key = ("system".to_string(), "NTP Synchronization Issue".to_string());
            let entry = issues.entry(key).or_insert((
                "low".to_string(),
                "NTP time synchronization issues detected.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // EDL update issues
        else if line_lower.contains("edl") &&
                (line_lower.contains("failed") || line_lower.contains("error") || line_lower.contains("timeout")) {
            let key = ("system".to_string(), "EDL Update Failure".to_string());
            let entry = issues.entry(key).or_insert((
                "medium".to_string(),
                "External Dynamic List update failures detected.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // WildFire issues
        else if line_lower.contains("wildfire") &&
                (line_lower.contains("failed") || line_lower.contains("error") || line_lower.contains("unreachable")) {
            let key = ("system".to_string(), "WildFire Connection Issue".to_string());
            let entry = issues.entry(key).or_insert((
                "medium".to_string(),
                "WildFire cloud connectivity issues detected.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // Log forwarding issues
        else if (line_lower.contains("syslog") || line_lower.contains("log forward") || line_lower.contains("log server")) &&
                (line_lower.contains("failed") || line_lower.contains("error") || line_lower.contains("unreachable")) {
            let key = ("system".to_string(), "Log Forwarding Issue".to_string());
            let entry = issues.entry(key).or_insert((
                "medium".to_string(),
                "Log forwarding/syslog connectivity issues detected.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // Panorama connectivity
        else if line_lower.contains("panorama") &&
                (line_lower.contains("disconnect") || line_lower.contains("failed") || line_lower.contains("unreachable")) {
            let key = ("system".to_string(), "Panorama Connection Issue".to_string());
            let entry = issues.entry(key).or_insert((
                "high".to_string(),
                "Panorama connectivity issues detected.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // AutoFocus issues
        else if line_lower.contains("autofocus") &&
                (line_lower.contains("failed") || line_lower.contains("error")) {
            let key = ("system".to_string(), "AutoFocus Connection Issue".to_string());
            let entry = issues.entry(key).or_insert((
                "low".to_string(),
                "AutoFocus cloud connectivity issues detected.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // Cortex Data Lake issues
        else if (line_lower.contains("cortex") || line_lower.contains("cdl") || line_lower.contains("logging service")) &&
                (line_lower.contains("failed") || line_lower.contains("error") || line_lower.contains("disconnect")) {
            let key = ("system".to_string(), "Cortex Data Lake Issue".to_string());
            let entry = issues.entry(key).or_insert((
                "medium".to_string(),
                "Cortex Data Lake connectivity issues detected.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // Interface errors
        else if line_lower.contains("interface") && line_lower.contains("error") &&
                !line_lower.contains("no error") {
            let key = ("system".to_string(), "Interface Error".to_string());
            let entry = issues.entry(key).or_insert((
                "medium".to_string(),
                "Network interface errors detected.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // SNMP issues
        else if line_lower.contains("snmp") &&
                (line_lower.contains("failed") || line_lower.contains("error") || line_lower.contains("timeout")) {
            let key = ("system".to_string(), "SNMP Issue".to_string());
            let entry = issues.entry(key).or_insert((
                "low".to_string(),
                "SNMP communication issues detected.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // NTP authentication issues (ntpd auth subtype)
        else if line_lower.contains("ntpd") && line_lower.contains("auth") {
            let key = ("system".to_string(), "NTP Authentication Issue".to_string());
            let entry = issues.entry(key).or_insert((
                "medium".to_string(),
                "NTP authentication issues detected. Time synchronization may be affected.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // DNS Security issues
        else if line_lower.contains("dns-security") || line_lower.contains("dns-si") {
            let key = ("security".to_string(), "DNS Security Alert".to_string());
            let entry = issues.entry(key).or_insert((
                "medium".to_string(),
                "DNS Security alerts detected. Potential malicious DNS activity identified.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // Admin login/logout events (for awareness)
        else if line_lower.contains("auth") && line_lower.contains("admin") &&
                (line_lower.contains("failed") || line_lower.contains("denied")) {
            let key = ("security".to_string(), "Admin Authentication Failure".to_string());
            let entry = issues.entry(key).or_insert((
                "high".to_string(),
                "Administrative authentication failures detected. Review for potential unauthorized access attempts.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // Routing protocol issues (BGP/OSPF)
        else if (line_lower.contains("bgp") || line_lower.contains("ospf")) &&
                (line_lower.contains("down") || line_lower.contains("failed") || line_lower.contains("neighbor") && line_lower.contains("lost")) {
            let key = ("routing".to_string(), "Routing Protocol Issue".to_string());
            let entry = issues.entry(key).or_insert((
                "high".to_string(),
                "Routing protocol issues detected. Network connectivity may be affected.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // Session table full or near full
        else if line_lower.contains("session") &&
                (line_lower.contains("table full") || line_lower.contains("exhausted") || line_lower.contains("limit reached")) {
            let key = ("performance".to_string(), "Session Table Exhaustion".to_string());
            let entry = issues.entry(key).or_insert((
                "critical".to_string(),
                "Session table exhaustion detected. New connections may be dropped.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // Software/firmware issues
        else if line_lower.contains("software") && line_lower.contains("error") {
            let key = ("system".to_string(), "Software Error".to_string());
            let entry = issues.entry(key).or_insert((
                "medium".to_string(),
                "Software errors detected in system logs.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
        // Decryption failures
        else if line_lower.contains("decrypt") &&
                (line_lower.contains("failed") || line_lower.contains("error") || line_lower.contains("failure")) {
            let key = ("ssl".to_string(), "Decryption Failure".to_string());
            let entry = issues.entry(key).or_insert((
                "medium".to_string(),
                "SSL/TLS decryption failures detected.".to_string(),
                0, None, None
            ));
            entry.2 += 1;
            if entry.3.is_none() { entry.3 = timestamp.clone(); }
            entry.4 = timestamp;
        }
    }

    /// Parse standalone show_log_config.txt file
    fn parse_standalone_config_log(&self, path: &str, data: &mut CliParsedData) {
        let file = match File::open(path) {
            Ok(f) => f,
            Err(e) => {
                warn!("[CliParser] Failed to open config log: {}", e);
                return;
            }
        };

        let reader = BufReader::new(file);
        let mut commit_failures = 0;
        let mut first_seen: Option<String> = None;
        let mut last_seen: Option<String> = None;

        for line_result in reader.lines() {
            let line = match line_result {
                Ok(l) => l,
                Err(_) => continue,
            };

            let trimmed = line.trim();
            let line_lower = trimmed.to_lowercase();

            // Skip headers
            if trimmed.is_empty() || trimmed.starts_with("Time") || trimmed.starts_with("===") {
                continue;
            }

            // Extract timestamp
            let timestamp = if trimmed.len() >= 19 {
                Some(trimmed[..19].to_string())
            } else {
                None
            };

            // Check for commit failures
            if line_lower.contains("commit") &&
               (line_lower.contains("failed") || line_lower.contains("failure") || line_lower.contains("error")) {
                commit_failures += 1;
                if first_seen.is_none() { first_seen = timestamp.clone(); }
                last_seen = timestamp;
            }
        }

        if commit_failures > 0 {
            // Check if already exists
            if let Some(existing) = data.system_issues.iter_mut()
                .find(|i| i.title == "Commit Failure" && i.category == "commit") {
                existing.count += commit_failures;
            } else {
                data.system_issues.push(CliSystemIssue {
                    severity: "high".to_string(),
                    category: "commit".to_string(),
                    title: "Commit Failure".to_string(),
                    description: "Configuration commit failures detected in config log.".to_string(),
                    count: commit_failures,
                    first_seen,
                    last_seen,
                    source: "show_log_config".to_string(),
                });
            }
        }

        info!("[CliParser] Parsed config log, found {} commit failures", commit_failures);
    }

    /// Parse standalone show_log_alarm.txt file
    fn parse_standalone_alarm_log(&self, path: &str, data: &mut CliParsedData) {
        let file = match File::open(path) {
            Ok(f) => f,
            Err(e) => {
                warn!("[CliParser] Failed to open alarm log: {}", e);
                return;
            }
        };

        let reader = BufReader::new(file);
        let mut alarm_count = 0;

        for line_result in reader.lines() {
            let line = match line_result {
                Ok(l) => l,
                Err(_) => continue,
            };

            let trimmed = line.trim();

            // Skip headers
            if trimmed.is_empty() || trimmed.starts_with("Time") || trimmed.starts_with("===") {
                continue;
            }

            // Count alarms (each non-header line is an alarm)
            if trimmed.len() > 20 {
                alarm_count += 1;
            }
        }

        if alarm_count > 0 {
            data.system_issues.push(CliSystemIssue {
                severity: "medium".to_string(),
                category: "system".to_string(),
                title: "System Alarms Active".to_string(),
                description: format!("{} system alarms found in alarm log.", alarm_count),
                count: alarm_count,
                first_seen: None,
                last_seen: None,
                source: "show_log_alarm".to_string(),
            });
        }

        info!("[CliParser] Parsed alarm log, found {} alarms", alarm_count);
    }

    /// Parse standalone show_log_globalprotect.txt file
    /// Format: Time Portal/Gateway Status Event Region Source User / Host Name / Public IP / Auth Method / Error
    fn parse_standalone_globalprotect_log(&self, path: &str, data: &mut CliParsedData) {
        let file = match File::open(path) {
            Ok(f) => f,
            Err(e) => {
                warn!("[CliParser] Failed to open GlobalProtect log: {}", e);
                return;
            }
        };

        let reader = BufReader::new(file);
        let mut line_count = 0;
        let max_log_lines = 200_000; // GP logs can be large

        // Track different GP failure types
        let mut portal_prelogin_failures = 0;
        let mut portal_auth_failures = 0;
        let mut gateway_auth_failures = 0;
        let mut gateway_config_failures = 0;
        let mut gateway_tunnel_failures = 0;
        let mut cert_failures = 0;
        let mut hip_check_failures = 0;

        let mut first_seen: Option<String> = None;
        let mut last_seen: Option<String> = None;

        // Track unique failed users for auth issues
        let mut failed_users: std::collections::HashSet<String> = std::collections::HashSet::new();

        for line_result in reader.lines() {
            line_count += 1;
            if line_count > max_log_lines {
                warn!("[CliParser] Reached max GP log lines limit: {}", max_log_lines);
                break;
            }

            let line = match line_result {
                Ok(l) => l,
                Err(_) => continue,
            };

            let trimmed = line.trim();

            // Skip header and separator lines
            if trimmed.is_empty() ||
               trimmed.starts_with("Time") ||
               trimmed.starts_with("===") ||
               trimmed.starts_with("Host") ||
               trimmed.len() < 30 {
                continue;
            }

            // Extract timestamp (first 19 chars: 2026/01/13 14:42:57)
            let timestamp = if trimmed.len() >= 19 && trimmed.chars().nth(4) == Some('/') {
                Some(trimmed[..19].to_string())
            } else {
                continue; // Skip non-log lines (like continuation lines)
            };

            // Check for failure status
            if trimmed.contains("failure") {
                if first_seen.is_none() { first_seen = timestamp.clone(); }
                last_seen = timestamp.clone();

                // Categorize by event type
                if trimmed.contains("portal-prelogin") {
                    portal_prelogin_failures += 1;
                    if trimmed.contains("cert not present") || trimmed.contains("Certificate") {
                        cert_failures += 1;
                    }
                } else if trimmed.contains("portal-auth") {
                    portal_auth_failures += 1;
                    // Try to extract username
                    if let Some(user_start) = trimmed.find('@') {
                        if let Some(user_end) = trimmed[..user_start].rfind(char::is_whitespace) {
                            let user = trimmed[user_end+1..user_start+trimmed[user_start..].find(char::is_whitespace).unwrap_or(trimmed.len()-user_start)].to_string();
                            if !user.is_empty() && user.len() < 100 {
                                failed_users.insert(user);
                            }
                        }
                    }
                } else if trimmed.contains("gateway-auth") {
                    gateway_auth_failures += 1;
                } else if trimmed.contains("gateway-config") {
                    gateway_config_failures += 1;
                } else if trimmed.contains("gateway-tunnel") {
                    gateway_tunnel_failures += 1;
                } else if trimmed.contains("hip-check") {
                    hip_check_failures += 1;
                }
            }
        }

        // Add issues for each failure type found
        if portal_prelogin_failures > 0 {
            data.system_issues.push(CliSystemIssue {
                severity: if portal_prelogin_failures > 100 { "high".to_string() } else { "medium".to_string() },
                category: "globalprotect".to_string(),
                title: "GP Portal Pre-login Failures".to_string(),
                description: format!("{} GlobalProtect portal pre-login failures. Users may not have proper certificates or portal is misconfigured.", portal_prelogin_failures),
                count: portal_prelogin_failures,
                first_seen: first_seen.clone(),
                last_seen: last_seen.clone(),
                source: "show_log_globalprotect".to_string(),
            });
        }

        if cert_failures > 0 {
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "globalprotect".to_string(),
                title: "GP Certificate Not Present".to_string(),
                description: format!("{} connections failed due to missing client certificates. Check certificate deployment to endpoints.", cert_failures),
                count: cert_failures,
                first_seen: first_seen.clone(),
                last_seen: last_seen.clone(),
                source: "show_log_globalprotect".to_string(),
            });
        }

        if portal_auth_failures > 0 {
            let user_info = if !failed_users.is_empty() && failed_users.len() <= 10 {
                format!(" Affected users: {}", failed_users.iter().take(10).cloned().collect::<Vec<_>>().join(", "))
            } else if failed_users.len() > 10 {
                format!(" {} unique users affected.", failed_users.len())
            } else {
                String::new()
            };
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "globalprotect".to_string(),
                title: "GP Portal Authentication Failures".to_string(),
                description: format!("{} GlobalProtect portal authentication failures.{}", portal_auth_failures, user_info),
                count: portal_auth_failures,
                first_seen: first_seen.clone(),
                last_seen: last_seen.clone(),
                source: "show_log_globalprotect".to_string(),
            });
        }

        if gateway_auth_failures > 0 {
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "globalprotect".to_string(),
                title: "GP Gateway Authentication Failures".to_string(),
                description: format!("{} GlobalProtect gateway authentication failures.", gateway_auth_failures),
                count: gateway_auth_failures,
                first_seen: first_seen.clone(),
                last_seen: last_seen.clone(),
                source: "show_log_globalprotect".to_string(),
            });
        }

        if gateway_config_failures > 0 {
            data.system_issues.push(CliSystemIssue {
                severity: "medium".to_string(),
                category: "globalprotect".to_string(),
                title: "GP Gateway Config Failures".to_string(),
                description: format!("{} GlobalProtect gateway configuration retrieval failures.", gateway_config_failures),
                count: gateway_config_failures,
                first_seen: first_seen.clone(),
                last_seen: last_seen.clone(),
                source: "show_log_globalprotect".to_string(),
            });
        }

        if gateway_tunnel_failures > 0 {
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "globalprotect".to_string(),
                title: "GP Tunnel Establishment Failures".to_string(),
                description: format!("{} GlobalProtect tunnel establishment failures. Users may experience connection drops.", gateway_tunnel_failures),
                count: gateway_tunnel_failures,
                first_seen: first_seen.clone(),
                last_seen: last_seen.clone(),
                source: "show_log_globalprotect".to_string(),
            });
        }

        if hip_check_failures > 0 {
            data.system_issues.push(CliSystemIssue {
                severity: "medium".to_string(),
                category: "globalprotect".to_string(),
                title: "GP HIP Check Failures".to_string(),
                description: format!("{} Host Information Profile (HIP) check failures. Endpoints may not meet security requirements.", hip_check_failures),
                count: hip_check_failures,
                first_seen: first_seen.clone(),
                last_seen: last_seen.clone(),
                source: "show_log_globalprotect".to_string(),
            });
        }

        let total_failures = portal_prelogin_failures + portal_auth_failures + gateway_auth_failures +
                            gateway_config_failures + gateway_tunnel_failures + hip_check_failures;

        info!("[CliParser] Parsed {} GP log lines, found {} total failures across {} categories",
            line_count, total_failures,
            [portal_prelogin_failures > 0, portal_auth_failures > 0, gateway_auth_failures > 0,
             gateway_config_failures > 0, gateway_tunnel_failures > 0, hip_check_failures > 0]
                .iter().filter(|&&x| x).count());
    }

    /// Parse standalone show_log_traffic.txt file
    /// Traffic logs contain: Time, Source, Destination, Application, Action, Rule, Bytes, etc.
    fn parse_standalone_traffic_log(&self, path: &str, data: &mut CliParsedData) {
        let file = match File::open(path) {
            Ok(f) => f,
            Err(e) => {
                warn!("[CliParser] Failed to open traffic log: {}", e);
                return;
            }
        };

        let reader = BufReader::new(file);
        let mut line_count = 0;
        let max_entries = 500; // Limit entries to keep response size manageable

        // Track for ACC data generation
        let mut app_counts: HashMap<String, (u64, u64)> = HashMap::new();
        let mut dest_counts: HashMap<String, (u64, u64)> = HashMap::new();
        let mut source_counts: HashMap<String, (u64, u64)> = HashMap::new();
        let mut rule_counts: HashMap<String, (u64, u64)> = HashMap::new();

        for line_result in reader.lines() {
            let line = match line_result {
                Ok(l) => l,
                Err(_) => continue,
            };

            let trimmed = line.trim();

            // Skip headers and empty lines
            if trimmed.is_empty() ||
               trimmed.starts_with("Time") ||
               trimmed.starts_with("===") ||
               trimmed.starts_with("---") ||
               trimmed.len() < 30 {
                continue;
            }

            // Parse CSV or tab-separated traffic log format
            // Typical format: Timestamp,Type,Action,Source,Destination,Application,Rule,Bytes...
            let parts: Vec<&str> = if trimmed.contains('\t') {
                trimmed.split('\t').collect()
            } else if trimmed.contains(',') {
                trimmed.split(',').collect()
            } else {
                trimmed.split_whitespace().collect()
            };

            if parts.len() >= 6 {
                // Try to identify the fields based on content
                let mut timestamp = String::new();
                let mut source_ip = String::new();
                let mut source_port: u16 = 0;
                let mut dest_ip = String::new();
                let mut dest_port: u16 = 0;
                let mut application = String::new();
                let mut action = String::new();
                let mut rule = String::new();
                let mut bytes: u64 = 0;

                for (idx, part) in parts.iter().enumerate() {
                    let p = part.trim();

                    // Timestamp detection (looks like date/time)
                    if idx == 0 && (p.contains('/') || p.contains('-')) && p.len() >= 10 {
                        timestamp = p.to_string();
                        continue;
                    }

                    // Action detection
                    let p_lower = p.to_lowercase();
                    if p_lower == "allow" || p_lower == "deny" || p_lower == "drop" ||
                       p_lower == "reset-client" || p_lower == "reset-server" || p_lower == "reset-both" {
                        action = p_lower;
                        continue;
                    }

                    // IP detection (with optional port)
                    if p.contains('.') && p.chars().filter(|c| *c == '.').count() == 3 {
                        let ip_parts: Vec<&str> = p.split(':').collect();
                        if source_ip.is_empty() {
                            source_ip = ip_parts[0].to_string();
                            if ip_parts.len() > 1 {
                                source_port = ip_parts[1].parse().unwrap_or(0);
                            }
                        } else if dest_ip.is_empty() {
                            dest_ip = ip_parts[0].to_string();
                            if ip_parts.len() > 1 {
                                dest_port = ip_parts[1].parse().unwrap_or(0);
                            }
                        }
                        continue;
                    }

                    // Bytes detection (large numbers)
                    if let Ok(num) = p.replace(",", "").parse::<u64>() {
                        if num > 100 {
                            bytes = num;
                        } else if num > 0 && num <= 65535 && dest_port == 0 {
                            dest_port = num as u16;
                        }
                        continue;
                    }

                    // Application or rule names (alphabetic with possible dashes/underscores)
                    if p.len() > 1 && p.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_') {
                        if application.is_empty() && !p.contains("rule") {
                            application = p.to_string();
                        } else if rule.is_empty() {
                            rule = p.to_string();
                        }
                    }
                }

                // Only add if we have meaningful data
                if !source_ip.is_empty() || !dest_ip.is_empty() || !application.is_empty() {
                    if line_count < max_entries {
                        data.traffic_logs.push(TrafficLogEntry {
                            timestamp,
                            source_ip: source_ip.clone(),
                            source_port,
                            dest_ip: dest_ip.clone(),
                            dest_port,
                            application: application.clone(),
                            action: action.clone(),
                            rule: rule.clone(),
                            bytes,
                            packets: 0,
                            session_id: None,
                            zone_from: None,
                            zone_to: None,
                        });
                    }

                    // Always track ACC data even beyond display limit
                    if !application.is_empty() && application != "unknown" {
                        let entry = app_counts.entry(application).or_insert((0, 0));
                        entry.0 += 1;
                        entry.1 += bytes;
                    }
                    if !dest_ip.is_empty() {
                        let entry = dest_counts.entry(dest_ip).or_insert((0, 0));
                        entry.0 += 1;
                        entry.1 += bytes;
                    }
                    if !source_ip.is_empty() {
                        let entry = source_counts.entry(source_ip).or_insert((0, 0));
                        entry.0 += 1;
                        entry.1 += bytes;
                    }
                    if !rule.is_empty() {
                        let entry = rule_counts.entry(rule).or_insert((0, 0));
                        entry.0 += 1;
                        entry.1 += bytes;
                    }

                    line_count += 1;
                }
            }
        }

        // Build ACC data
        self.build_acc_data_from_counts(&mut data.acc_data, app_counts, dest_counts, source_counts, rule_counts);

        info!("[CliParser] Parsed {} traffic log entries from file", data.traffic_logs.len());
    }

    /// Parse standalone show_session_all.txt file
    fn parse_standalone_session_all(&self, path: &str, data: &mut CliParsedData) {
        let file = match File::open(path) {
            Ok(f) => f,
            Err(e) => {
                warn!("[CliParser] Failed to open session all file: {}", e);
                return;
            }
        };

        let reader = BufReader::new(file);
        let content: Vec<String> = reader.lines().filter_map(|l| l.ok()).collect();

        // Use existing parse_session_all method
        self.parse_session_all(&content, data);

        info!("[CliParser] Parsed session all file with {} entries",
            data.acc_data.top_applications.len());
    }

    /// Parse reboot history from reboot.log
    /// Format: SYSTEM REBOOT [reason at timestamp]
    pub fn parse_reboot_log(&self, path: &str, data: &mut CliParsedData) {
        let file = match File::open(path) {
            Ok(f) => f,
            Err(e) => {
                warn!("[CliParser] Failed to open reboot log: {}", e);
                return;
            }
        };

        let reader = BufReader::new(file);
        let mut total_reboots = 0;
        let mut unknown_reboots = 0;
        let mut ui_reboots = 0;
        let mut scheduled_reboots = 0;
        let mut crash_reboots = 0;
        let mut first_reboot: Option<String> = None;
        let mut last_reboot: Option<String> = None;

        for line_result in reader.lines() {
            let line = match line_result {
                Ok(l) => l,
                Err(_) => continue,
            };

            let trimmed = line.trim();
            if !trimmed.starts_with("SYSTEM REBOOT") {
                continue;
            }

            total_reboots += 1;

            // Extract timestamp if present
            if let Some(start) = trimmed.find(" at ") {
                let timestamp = trimmed[start+4..].trim_end_matches(']').to_string();
                if first_reboot.is_none() {
                    first_reboot = Some(timestamp.clone());
                }
                last_reboot = Some(timestamp);
            }

            // Categorize reboot reason
            let line_lower = trimmed.to_lowercase();
            if line_lower.contains("unknown") {
                unknown_reboots += 1;
            } else if line_lower.contains("ui initiated") {
                ui_reboots += 1;
            } else if line_lower.contains("scheduled") {
                scheduled_reboots += 1;
            } else if line_lower.contains("crash") || line_lower.contains("panic") || line_lower.contains("watchdog") {
                crash_reboots += 1;
            }
        }

        if total_reboots > 0 {
            // Report unexpected/unknown reboots as issues
            if unknown_reboots > 0 {
                data.system_issues.push(CliSystemIssue {
                    severity: "high".to_string(),
                    category: "system".to_string(),
                    title: "Unknown/Unexpected Reboots".to_string(),
                    description: format!("{} unknown or unexpected reboots detected. May indicate hardware issues or crashes.", unknown_reboots),
                    count: unknown_reboots,
                    first_seen: first_reboot.clone(),
                    last_seen: last_reboot.clone(),
                    source: "reboot.log".to_string(),
                });
            }

            if crash_reboots > 0 {
                data.system_issues.push(CliSystemIssue {
                    severity: "critical".to_string(),
                    category: "system".to_string(),
                    title: "Crash-Related Reboots".to_string(),
                    description: format!("{} crash or panic-related reboots detected. Contact TAC if recurring.", crash_reboots),
                    count: crash_reboots,
                    first_seen: first_reboot.clone(),
                    last_seen: last_reboot.clone(),
                    source: "reboot.log".to_string(),
                });
            }

            // Also report total reboots as info if > 2
            if total_reboots > 2 {
                data.system_issues.push(CliSystemIssue {
                    severity: "info".to_string(),
                    category: "system".to_string(),
                    title: "System Reboot History".to_string(),
                    description: format!("{} total reboots recorded ({} UI initiated, {} scheduled, {} unknown).",
                        total_reboots, ui_reboots, scheduled_reboots, unknown_reboots),
                    count: total_reboots,
                    first_seen: first_reboot,
                    last_seen: last_reboot,
                    source: "reboot.log".to_string(),
                });
            }
        }

        info!("[CliParser] Parsed reboot log: {} total reboots ({} unknown, {} crashes)",
            total_reboots, unknown_reboots, crash_reboots);
    }

    /// Parse syslog files for system issues
    pub fn parse_syslog_files(&self, syslog_files: &[String], data: &mut CliParsedData) {
        let mut ntp_host_failures: HashMap<String, u32> = HashMap::new();
        let mut clock_unsync_count = 0;
        let mut ssh_errors = 0;
        let mut kernel_errors = 0;
        let mut first_seen: Option<String> = None;
        let mut last_seen: Option<String> = None;

        for file_path in syslog_files {
            let file = match File::open(file_path) {
                Ok(f) => f,
                Err(_) => continue,
            };

            let reader = BufReader::new(file);
            let mut line_count = 0;
            let max_lines = 100_000;

            for line_result in reader.lines() {
                line_count += 1;
                if line_count > max_lines {
                    break;
                }

                let line = match line_result {
                    Ok(l) => l,
                    Err(_) => continue,
                };

                let line_lower = line.to_lowercase();

                // NTP host resolution failures
                if line_lower.contains("can't find host") && line_lower.contains("ntp") {
                    // Extract hostname
                    if let Some(host_start) = line.find("host ") {
                        let rest = &line[host_start+5..];
                        if let Some(host_end) = rest.find(':') {
                            let host = rest[..host_end].to_string();
                            *ntp_host_failures.entry(host).or_insert(0) += 1;
                        }
                    }
                    if first_seen.is_none() {
                        first_seen = Some(line.chars().take(15).collect());
                    }
                    last_seen = Some(line.chars().take(15).collect());
                }

                // Clock unsynchronized
                if line_lower.contains("time_error") && line_lower.contains("clock unsynchronized") {
                    clock_unsync_count += 1;
                }

                // SSH errors
                if line_lower.contains("sshd") && line_lower.contains("error") {
                    ssh_errors += 1;
                }

                // Kernel errors
                if line_lower.contains("kernel") &&
                   (line_lower.contains("error") || line_lower.contains("failed") || line_lower.contains("fault")) {
                    kernel_errors += 1;
                }
            }
        }

        // Create issues for findings
        if !ntp_host_failures.is_empty() {
            let hosts: Vec<String> = ntp_host_failures.keys().take(5).cloned().collect();
            let total_failures: u32 = ntp_host_failures.values().sum();
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "system".to_string(),
                title: "NTP Server Resolution Failure".to_string(),
                description: format!("Cannot resolve NTP server hostname(s): {}. {} total failures. Time sync may be affected.",
                    hosts.join(", "), total_failures),
                count: total_failures,
                first_seen: first_seen.clone(),
                last_seen: last_seen.clone(),
                source: "syslog-system.log".to_string(),
            });
        }

        if clock_unsync_count > 0 {
            data.system_issues.push(CliSystemIssue {
                severity: "medium".to_string(),
                category: "system".to_string(),
                title: "Clock Not Synchronized".to_string(),
                description: format!("{} clock unsynchronized events. System time may drift affecting logs, certificates, and authentication.", clock_unsync_count),
                count: clock_unsync_count,
                first_seen: first_seen.clone(),
                last_seen: last_seen.clone(),
                source: "syslog-system.log".to_string(),
            });
        }

        if ssh_errors > 10 {
            data.system_issues.push(CliSystemIssue {
                severity: "low".to_string(),
                category: "system".to_string(),
                title: "SSH Service Errors".to_string(),
                description: format!("{} SSH daemon errors detected.", ssh_errors),
                count: ssh_errors,
                first_seen: None,
                last_seen: None,
                source: "syslog-system.log".to_string(),
            });
        }

        if kernel_errors > 10 {
            data.system_issues.push(CliSystemIssue {
                severity: "medium".to_string(),
                category: "system".to_string(),
                title: "Kernel Errors".to_string(),
                description: format!("{} kernel-level errors detected in syslog.", kernel_errors),
                count: kernel_errors,
                first_seen: None,
                last_seen: None,
                source: "syslog-system.log".to_string(),
            });
        }

        info!("[CliParser] Parsed syslog: {} NTP failures, {} clock unsync, {} SSH errors, {} kernel errors",
            ntp_host_failures.values().sum::<u32>(), clock_unsync_count, ssh_errors, kernel_errors);
    }

    /// Parse enhanced health monitoring log for SFP/optics issues
    pub fn parse_ehmon_log(&self, path: &str, data: &mut CliParsedData) {
        let file = match File::open(path) {
            Ok(f) => f,
            Err(e) => {
                warn!("[CliParser] Failed to open ehmon log: {}", e);
                return;
            }
        };

        let reader = BufReader::new(file);
        let mut sfp_issues: HashMap<String, Vec<String>> = HashMap::new(); // port -> issues
        let mut high_temp_ports: Vec<String> = Vec::new();
        let mut low_power_ports: Vec<String> = Vec::new();
        let mut line_count = 0;
        let max_lines = 50_000;

        for line_result in reader.lines() {
            line_count += 1;
            if line_count > max_lines {
                break;
            }

            let line = match line_result {
                Ok(l) => l,
                Err(_) => continue,
            };

            // Parse SFP_DOM lines
            if !line.contains("SFP_DOM:") || line.contains("---") || line.contains("Port") {
                continue;
            }

            // Format: timestamp SFP_DOM: ethernet X/Y temp voltage current tx_power rx_power
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 9 {
                continue;
            }

            // Find the ethernet port
            let port_idx = parts.iter().position(|&p| p.starts_with("ethernet"));
            if port_idx.is_none() {
                continue;
            }
            let port_idx = port_idx.unwrap();

            if parts.len() < port_idx + 6 {
                continue;
            }

            let port = format!("{} {}", parts[port_idx], parts[port_idx + 1]);

            // Parse temperature (should be after port, look for "C")
            for (i, part) in parts.iter().enumerate().skip(port_idx + 2) {
                if *part == "C" && i > 0 {
                    if let Ok(temp) = parts[i-1].parse::<f32>() {
                        if temp > 70.0 {
                            high_temp_ports.push(format!("{} ({}°C)", port, temp));
                        }
                    }
                    break;
                }
            }

            // Check for low Rx power (0.00 indicates no light)
            if let Some(rx_idx) = parts.iter().rposition(|p| p.parse::<f32>().is_ok()) {
                if let Ok(rx_power) = parts[rx_idx].parse::<f32>() {
                    if rx_power == 0.0 || rx_power < 0.01 {
                        if !low_power_ports.contains(&port) {
                            low_power_ports.push(port.clone());
                        }
                    }
                }
            }
        }

        // Create issues
        if !high_temp_ports.is_empty() {
            let unique_ports: std::collections::HashSet<_> = high_temp_ports.iter().collect();
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "hardware".to_string(),
                title: "SFP High Temperature".to_string(),
                description: format!("{} SFP transceiver(s) reporting high temperature (>70°C): {}",
                    unique_ports.len(),
                    unique_ports.iter().take(5).map(|s| s.as_str()).collect::<Vec<_>>().join(", ")),
                count: unique_ports.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "ehmon.log".to_string(),
            });
        }

        if !low_power_ports.is_empty() {
            let unique_ports: std::collections::HashSet<_> = low_power_ports.iter().collect();
            // Only report if more than a few ports (some may just be unused)
            if unique_ports.len() >= 2 {
                data.system_issues.push(CliSystemIssue {
                    severity: "medium".to_string(),
                    category: "hardware".to_string(),
                    title: "SFP Low/No Rx Power".to_string(),
                    description: format!("{} port(s) showing no or very low receive power. May indicate fiber issues or disconnected links: {}",
                        unique_ports.len(),
                        unique_ports.iter().take(5).map(|s| s.as_str()).collect::<Vec<_>>().join(", ")),
                    count: unique_ports.len() as u32,
                    first_seen: None,
                    last_seen: None,
                    source: "ehmon.log".to_string(),
                });
            }
        }

        info!("[CliParser] Parsed ehmon log: {} high temp ports, {} low power ports",
            high_temp_ports.len(), low_power_ports.len());
    }

    /// Process a single CLI section based on command type
    fn process_section(&self, command: &str, content: &[String], data: &mut CliParsedData) {
        let cmd_lower = command.to_lowercase();

        if cmd_lower.contains("show system info") {
            self.parse_system_info(content, data);
        } else if cmd_lower.contains("show running resource-monitor") {
            self.parse_resource_monitor(content, data);
        } else if cmd_lower.contains("show session info") {
            self.parse_session_info(content, data);
        } else if cmd_lower.contains("show session meter") {
            self.parse_session_meter(content, data);
        } else if cmd_lower.contains("show high-availability all") {
            self.parse_ha_status(content, data);
        } else if cmd_lower.contains("show running security-policy") {
            self.parse_security_policies(content, data);
        } else if cmd_lower.contains("show system environmentals") {
            self.parse_environmentals(content, data);
        } else if cmd_lower.contains("show counter global") && !cmd_lower.contains("filter") {
            self.parse_global_counters(content, data);
        } else if cmd_lower.contains("show interface") {
            self.parse_interfaces(content, data);
        } else if cmd_lower.contains("show zone-protection") {
            self.parse_zone_protection(content, data);
        } else if cmd_lower.contains("show system software status") {
            self.parse_software_status(content, data);
        } else if cmd_lower.contains("show admins") {
            self.parse_admins(content, data);
        } else if cmd_lower.contains("show global-protect-portal") ||
                  cmd_lower.contains("show global-protect-gateway statistics") {
            self.parse_globalprotect_stats(content, data);
        } else if cmd_lower.contains("show log system") ||
                  cmd_lower.contains("show_log_system") ||
                  cmd_lower.contains("show log config") {
            self.parse_system_logs(content, data);
        } else if cmd_lower.contains("show vpn tunnel") && !cmd_lower.contains("ipsec") {
            self.parse_vpn_tunnels(content, data);
        } else if cmd_lower.contains("show vpn ipsec-sa") {
            self.parse_vpn_ipsec_sa(content, data);
        } else if cmd_lower.contains("request license info") {
            self.parse_license_info(content, data);
        } else if cmd_lower.contains("show system disk-space") {
            self.parse_disk_space(content, data);
        } else if cmd_lower.contains("show system setting ssl-decrypt certificate") && !cmd_lower.contains("cache") {
            self.parse_ssl_certificates(content, data);
        } else if cmd_lower.contains("show management-plane drop") {
            self.parse_mp_drops(content, data);
        } else if cmd_lower.contains("show dataplane drop") || cmd_lower.contains("show running dp-drop") {
            self.parse_dp_drops(content, data);
        } else if cmd_lower.contains("show ike sa") || cmd_lower.contains("show vpn ike-sa") {
            self.parse_ike_sa(content, data);
        } else if cmd_lower.contains("show qos interface") {
            self.parse_qos_stats(content, data);
        } else if cmd_lower.contains("show authentication") ||
                  cmd_lower.contains("show radius") ||
                  cmd_lower.contains("show tacacs") ||
                  cmd_lower.contains("show ldap") {
            self.parse_auth_server_status(content, data);
        } else if cmd_lower.contains("show wildfire") {
            self.parse_wildfire_status(content, data);
        } else if cmd_lower.contains("show memory") || cmd_lower.contains("show system memory") {
            self.parse_memory_breakdown(content, data);
        } else if cmd_lower.contains("show routing protocol") ||
                  cmd_lower.contains("show bgp summary") || cmd_lower.contains("show bgp peer") ||
                  cmd_lower.contains("show ospf neighbor") || cmd_lower.contains("show ospf interface") {
            self.parse_routing_protocols(content, data);
        } else if cmd_lower.contains("show processes") || cmd_lower.contains("show system resources") {
            self.parse_process_stats(content, data);
        } else if cmd_lower.contains("show counter interface") {
            self.parse_interface_counters(content, data);
        } else if cmd_lower.contains("show user-id-agent") || cmd_lower.contains("show user id-agent") {
            self.parse_userid_agent_status(content, data);
        } else if cmd_lower.contains("show ntp") {
            self.parse_ntp_status(content, data);
        } else if cmd_lower.contains("show arp") {
            self.parse_arp_table(content, data);
        } else if cmd_lower.contains("show panorama-status") || cmd_lower.contains("show panorama status") {
            self.parse_panorama_status(content, data);
        } else if cmd_lower.contains("show log-forwarding") || cmd_lower.contains("show logging-status") {
            self.parse_log_forwarding(content, data);
        } else if cmd_lower.contains("show dns-proxy") {
            self.parse_dns_proxy(content, data);
        } else if cmd_lower.contains("show decryption") || cmd_lower.contains("show ssl-decryption") {
            self.parse_decryption_stats(content, data);
        } else if cmd_lower.contains("show threat") && !cmd_lower.contains("threat-id") {
            self.parse_threat_stats(content, data);
        } else if cmd_lower.contains("show external-list") || cmd_lower.contains("show edl") {
            self.parse_edl_status(content, data);
        } else if cmd_lower.contains("show running nat") || cmd_lower.contains("show nat pool") ||
                  cmd_lower.contains("show session meter") {
            self.parse_nat_pool_status(content, data);
        } else if cmd_lower.contains("show url-filtering") || cmd_lower.contains("show url cloud") {
            self.parse_url_filtering_stats(content, data);
        } else if cmd_lower.contains("show dhcp server") || cmd_lower.contains("show dhcp lease") {
            self.parse_dhcp_status(content, data);
        } else if cmd_lower.contains("show sdwan") {
            self.parse_sdwan_status(content, data);
        } else if cmd_lower.contains("show clock") {
            self.parse_clock_status(content, data);
        } else if cmd_lower.contains("show config audit") || cmd_lower.contains("show jobs all") {
            self.parse_commit_history(content, data);
        } else if cmd_lower.contains("show log traffic") {
            self.parse_traffic_logs(content, data);
        } else if cmd_lower.contains("show session all") {
            self.parse_session_all(content, data);
        }

        // Always scan all sections for error patterns (catches errors in any output)
        self.scan_for_errors(content, data);
    }

    /// Parse VPN tunnel configuration
    fn parse_vpn_tunnels(&self, content: &[String], data: &mut CliParsedData) {
        let mut tunnel_count = 0;
        let mut tunnel_names: Vec<String> = Vec::new();

        for line in content {
            let trimmed = line.trim();
            // Skip header and separator lines
            if trimmed.is_empty() || trimmed.starts_with("TnID") || trimmed.starts_with("----") {
                continue;
            }

            // Tunnel lines start with a number
            if trimmed.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
                tunnel_count += 1;
                // Extract tunnel name (second column)
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if parts.len() >= 2 {
                    tunnel_names.push(parts[1].to_string());
                }
            }
        }

        // Store for later comparison with active SAs
        if tunnel_count > 0 {
            info!("[CliParser] Found {} configured VPN tunnels", tunnel_count);
        }
    }

    /// Parse VPN IPSec SA status
    fn parse_vpn_ipsec_sa(&self, content: &[String], data: &mut CliParsedData) {
        let mut has_active_sa = false;

        for line in content {
            let trimmed = line.trim();
            if trimmed.contains("There is no IPSec SA found") {
                // No active IPSec SAs - this might be an issue if tunnels are configured
                data.system_issues.push(CliSystemIssue {
                    severity: "medium".to_string(),
                    category: "vpn".to_string(),
                    title: "No Active IPSec SAs".to_string(),
                    description: "No IPSec Security Associations are currently active. VPN tunnels may be down or on-demand.".to_string(),
                    count: 1,
                    first_seen: None,
                    last_seen: None,
                    source: "show vpn ipsec-sa".to_string(),
                });
                return;
            }

            // Check for actual SA entries
            if trimmed.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
                has_active_sa = true;
            }
        }

        if has_active_sa {
            info!("[CliParser] IPSec SAs are active");
        }
    }

    /// Parse license information and check for expiring/expired licenses
    fn parse_license_info(&self, content: &[String], data: &mut CliParsedData) {
        let mut current_feature = String::new();
        let mut current_expires = String::new();
        let mut current_expired = false;
        let mut expired_licenses: Vec<String> = Vec::new();
        let mut expiring_soon: Vec<(String, String)> = Vec::new(); // (feature, date)
        let mut valid_licenses = 0;

        for line in content {
            let trimmed = line.trim();

            if trimmed.starts_with("Feature:") {
                // Save previous license if any
                if !current_feature.is_empty() {
                    if current_expired {
                        expired_licenses.push(current_feature.clone());
                    } else if !current_expires.is_empty() {
                        // Check if expiring within 90 days
                        if let Some(days) = self.days_until_expiry(&current_expires) {
                            if days <= 90 && days > 0 {
                                expiring_soon.push((current_feature.clone(), current_expires.clone()));
                            }
                        }
                        valid_licenses += 1;
                    }
                }
                current_feature = trimmed.trim_start_matches("Feature:").trim().to_string();
                current_expires = String::new();
                current_expired = false;
            } else if trimmed.starts_with("Expires:") {
                current_expires = trimmed.trim_start_matches("Expires:").trim().to_string();
            } else if trimmed.starts_with("Expired?:") {
                current_expired = trimmed.to_lowercase().contains("yes");
            }
        }

        // Don't forget the last entry
        if !current_feature.is_empty() {
            if current_expired {
                expired_licenses.push(current_feature.clone());
            } else if !current_expires.is_empty() {
                if let Some(days) = self.days_until_expiry(&current_expires) {
                    if days <= 90 && days > 0 {
                        expiring_soon.push((current_feature.clone(), current_expires.clone()));
                    }
                }
                valid_licenses += 1;
            }
        }

        // Create issues for expired licenses
        if !expired_licenses.is_empty() {
            data.system_issues.push(CliSystemIssue {
                severity: "critical".to_string(),
                category: "license".to_string(),
                title: "Expired License(s)".to_string(),
                description: format!("{} license(s) have expired: {}. Features may be disabled.",
                    expired_licenses.len(),
                    expired_licenses.iter().take(5).cloned().collect::<Vec<_>>().join(", ")),
                count: expired_licenses.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "request license info".to_string(),
            });
        }

        // Create issues for expiring licenses
        if !expiring_soon.is_empty() {
            let details: Vec<String> = expiring_soon.iter()
                .take(5)
                .map(|(f, d)| format!("{} ({})", f, d))
                .collect();
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "license".to_string(),
                title: "License(s) Expiring Soon".to_string(),
                description: format!("{} license(s) expiring within 90 days: {}",
                    expiring_soon.len(), details.join(", ")),
                count: expiring_soon.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "request license info".to_string(),
            });
        }

        info!("[CliParser] Parsed licenses: {} valid, {} expired, {} expiring soon",
            valid_licenses, expired_licenses.len(), expiring_soon.len());
    }

    /// Helper to calculate days until license expiry
    fn days_until_expiry(&self, date_str: &str) -> Option<i64> {
        // Format: "March 30, 2027" or similar
        use chrono::{NaiveDate, Utc};

        // Try parsing common date formats
        let formats = [
            "%B %d, %Y",     // March 30, 2027
            "%Y-%m-%d",      // 2027-03-30
            "%m/%d/%Y",      // 03/30/2027
        ];

        for format in &formats {
            if let Ok(date) = NaiveDate::parse_from_str(date_str, format) {
                let today = Utc::now().date_naive();
                return Some((date - today).num_days());
            }
        }
        None
    }

    /// Parse disk space usage
    fn parse_disk_space(&self, content: &[String], data: &mut CliParsedData) {
        let mut high_usage_partitions: Vec<(String, u32)> = Vec::new(); // (mount, percentage)
        let mut critical_usage_partitions: Vec<(String, u32)> = Vec::new();

        for line in content {
            let trimmed = line.trim();

            // Skip header and non-data lines
            if trimmed.is_empty() || trimmed.starts_with("Filesystem") || !trimmed.contains('%') {
                continue;
            }

            // Parse df output: Filesystem Size Used Avail Use% Mounted
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() >= 6 {
                // Find the percentage column
                for (i, part) in parts.iter().enumerate() {
                    if part.ends_with('%') {
                        if let Ok(usage) = part.trim_end_matches('%').parse::<u32>() {
                            let mount = parts.get(i + 1).unwrap_or(&"unknown");
                            if usage >= 90 {
                                critical_usage_partitions.push((mount.to_string(), usage));
                            } else if usage >= 80 {
                                high_usage_partitions.push((mount.to_string(), usage));
                            }
                        }
                        break;
                    }
                }
            }
        }

        // Create issues for critical disk usage
        if !critical_usage_partitions.is_empty() {
            let details: Vec<String> = critical_usage_partitions.iter()
                .map(|(m, p)| format!("{} ({}%)", m, p))
                .collect();
            data.system_issues.push(CliSystemIssue {
                severity: "critical".to_string(),
                category: "system".to_string(),
                title: "Critical Disk Usage".to_string(),
                description: format!("{} partition(s) at critical disk usage (>=90%): {}",
                    critical_usage_partitions.len(), details.join(", ")),
                count: critical_usage_partitions.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show system disk-space".to_string(),
            });
        }

        // Create issues for high disk usage
        if !high_usage_partitions.is_empty() {
            let details: Vec<String> = high_usage_partitions.iter()
                .map(|(m, p)| format!("{} ({}%)", m, p))
                .collect();
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "system".to_string(),
                title: "High Disk Usage".to_string(),
                description: format!("{} partition(s) at high disk usage (>=80%): {}",
                    high_usage_partitions.len(), details.join(", ")),
                count: high_usage_partitions.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show system disk-space".to_string(),
            });
        }

        info!("[CliParser] Disk space: {} critical, {} high usage partitions",
            critical_usage_partitions.len(), high_usage_partitions.len());
    }

    /// Parse SSL decrypt certificates for expiration
    fn parse_ssl_certificates(&self, content: &[String], data: &mut CliParsedData) {
        let mut expired_certs: Vec<String> = Vec::new();
        let mut expiring_certs: Vec<(String, i64)> = Vec::new(); // (subject, days)
        let mut current_cert = CertificateInfo::default();
        let mut certificates: Vec<CertificateInfo> = Vec::new();

        for line in content {
            let trimmed = line.trim();

            // Start of new certificate block
            if trimmed.starts_with("certificate:") || trimmed.starts_with("Certificate:") {
                if !current_cert.subject.is_empty() {
                    certificates.push(current_cert.clone());
                }
                current_cert = CertificateInfo::default();
            }

            // Capture certificate subject
            if trimmed.starts_with("subject:") {
                current_cert.subject = trimmed.trim_start_matches("subject:").trim().to_string();
            }

            // Capture issuer
            if trimmed.starts_with("issuer:") {
                current_cert.issuer = trimmed.trim_start_matches("issuer:").trim().to_string();
            }

            // Capture key size
            if trimmed.contains("key size:") || trimmed.contains("RSA ") || trimmed.contains("ECDSA ") {
                if let Some(size) = self.extract_key_size(trimmed) {
                    current_cert.key_size = size;
                }
            }

            // Capture algorithm
            if trimmed.contains("signature algorithm:") || trimmed.contains("Signature Algorithm:") {
                current_cert.algorithm = self.extract_algorithm(trimmed);
            }

            // Parse validity period: "valid YYMMDDHHMMSSZ -- YYMMDDHHMMSSZ"
            if trimmed.starts_with("valid ") && trimmed.contains(" -- ") {
                if let Some(days) = self.parse_cert_validity(trimmed) {
                    current_cert.days_until_expiry = days;
                    if days < 0 {
                        let name = if current_cert.subject.is_empty() { "Unknown".to_string() } else { current_cert.subject.clone() };
                        expired_certs.push(name);
                    } else if days <= 30 {
                        let name = if current_cert.subject.is_empty() { "Unknown".to_string() } else { current_cert.subject.clone() };
                        expiring_certs.push((name, days));
                    }
                }
            }
        }

        // Don't forget the last certificate
        if !current_cert.subject.is_empty() {
            certificates.push(current_cert);
        }

        // Perform certificate chain analysis
        self.analyze_certificate_chain(&certificates, data);

        // Create issues for expired certificates
        if !expired_certs.is_empty() {
            data.system_issues.push(CliSystemIssue {
                severity: "critical".to_string(),
                category: "ssl".to_string(),
                title: "Expired SSL Certificate(s)".to_string(),
                description: format!("{} SSL certificate(s) have expired: {}. SSL decryption may fail.",
                    expired_certs.len(),
                    expired_certs.iter().take(5).cloned().collect::<Vec<_>>().join(", ")),
                count: expired_certs.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "ssl-decrypt certificate".to_string(),
            });
        }

        // Create issues for expiring certificates
        if !expiring_certs.is_empty() {
            let details: Vec<String> = expiring_certs.iter()
                .take(5)
                .map(|(n, d)| format!("{} ({} days)", n, d))
                .collect();
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "ssl".to_string(),
                title: "SSL Certificate(s) Expiring Soon".to_string(),
                description: format!("{} SSL certificate(s) expiring within 30 days: {}",
                    expiring_certs.len(), details.join(", ")),
                count: expiring_certs.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "ssl-decrypt certificate".to_string(),
            });
        }

        info!("[CliParser] SSL certificates: {} parsed, {} expired, {} expiring soon, {} chain issues",
            certificates.len(), expired_certs.len(), expiring_certs.len(),
            data.certificate_chain_analysis.len());
    }

    /// Extract key size from certificate line
    fn extract_key_size(&self, line: &str) -> Option<u32> {
        // Look for patterns like "RSA 2048", "key size: 2048", "ECDSA 256"
        let line_lower = line.to_lowercase();
        if let Some(idx) = line_lower.find("rsa ") {
            let after = &line[idx + 4..];
            if let Ok(size) = after.split_whitespace().next().unwrap_or("0").parse::<u32>() {
                return Some(size);
            }
        }
        if let Some(idx) = line_lower.find("ecdsa ") {
            let after = &line[idx + 6..];
            if let Ok(size) = after.split_whitespace().next().unwrap_or("0").parse::<u32>() {
                return Some(size);
            }
        }
        if let Some(idx) = line_lower.find("key size:") {
            let after = &line[idx + 9..].trim();
            if let Ok(size) = after.split_whitespace().next().unwrap_or("0").parse::<u32>() {
                return Some(size);
            }
        }
        None
    }

    /// Extract signature algorithm from certificate line
    fn extract_algorithm(&self, line: &str) -> String {
        let line_lower = line.to_lowercase();
        if line_lower.contains("sha256") {
            "SHA-256".to_string()
        } else if line_lower.contains("sha384") {
            "SHA-384".to_string()
        } else if line_lower.contains("sha512") {
            "SHA-512".to_string()
        } else if line_lower.contains("sha1") {
            "SHA-1".to_string()
        } else if line_lower.contains("md5") {
            "MD5".to_string()
        } else {
            String::new()
        }
    }

    /// Analyze certificate chain for issues
    fn analyze_certificate_chain(&self, certs: &[CertificateInfo], data: &mut CliParsedData) {
        for cert in certs {
            // Check for self-signed certificates (subject == issuer)
            if !cert.subject.is_empty() && cert.subject == cert.issuer {
                data.certificate_chain_analysis.push(CertificateChainIssue {
                    certificate_name: cert.subject.clone(),
                    issue_type: "self_signed".to_string(),
                    severity: "medium".to_string(),
                    description: format!("Certificate '{}' is self-signed. Self-signed certificates may not be trusted by clients.", cert.subject),
                    affected_services: vec!["SSL Decryption".to_string()],
                    recommendation: "Replace with a certificate signed by a trusted CA, or ensure the self-signed certificate is imported into client trust stores.".to_string(),
                });
            }

            // Check for weak key sizes
            if cert.key_size > 0 && cert.key_size < 2048 {
                data.certificate_chain_analysis.push(CertificateChainIssue {
                    certificate_name: cert.subject.clone(),
                    issue_type: "weak_key".to_string(),
                    severity: "high".to_string(),
                    description: format!("Certificate '{}' uses a weak key size ({} bits). Keys below 2048 bits are considered insecure.", cert.subject, cert.key_size),
                    affected_services: vec!["SSL Decryption".to_string()],
                    recommendation: "Replace with a certificate using RSA 2048-bit or higher, or ECDSA 256-bit or higher.".to_string(),
                });
            }

            // Check for weak algorithms
            if cert.algorithm.to_uppercase().contains("SHA-1") || cert.algorithm.to_uppercase().contains("MD5") {
                data.certificate_chain_analysis.push(CertificateChainIssue {
                    certificate_name: cert.subject.clone(),
                    issue_type: "weak_algorithm".to_string(),
                    severity: "high".to_string(),
                    description: format!("Certificate '{}' uses deprecated signature algorithm ({}). This is vulnerable to collision attacks.", cert.subject, cert.algorithm),
                    affected_services: vec!["SSL Decryption".to_string()],
                    recommendation: "Replace with a certificate using SHA-256 or stronger signature algorithm.".to_string(),
                });
            }

            // Check for expired certificates
            if cert.days_until_expiry < 0 {
                data.certificate_chain_analysis.push(CertificateChainIssue {
                    certificate_name: cert.subject.clone(),
                    issue_type: "expired".to_string(),
                    severity: "critical".to_string(),
                    description: format!("Certificate '{}' has expired ({} days ago). SSL decryption will fail for this certificate.", cert.subject, -cert.days_until_expiry),
                    affected_services: vec!["SSL Decryption".to_string(), "GlobalProtect".to_string()],
                    recommendation: "Immediately renew and replace the expired certificate.".to_string(),
                });
            }
        }

        // Check for potential incomplete chains
        // If we have certs where issuer doesn't match any other cert's subject, and it's not self-signed
        for cert in certs {
            if !cert.subject.is_empty() && !cert.issuer.is_empty() && cert.subject != cert.issuer {
                // Look for the issuer in other certs
                let issuer_found = certs.iter().any(|c| c.subject == cert.issuer);
                if !issuer_found {
                    // This could indicate an incomplete chain
                    data.certificate_chain_analysis.push(CertificateChainIssue {
                        certificate_name: cert.subject.clone(),
                        issue_type: "incomplete_chain".to_string(),
                        severity: "medium".to_string(),
                        description: format!("Certificate '{}' may have an incomplete chain. Issuer '{}' not found in certificate store.", cert.subject, cert.issuer),
                        affected_services: vec!["SSL Decryption".to_string()],
                        recommendation: "Ensure all intermediate CA certificates are imported into the certificate store.".to_string(),
                    });
                }
            }
        }
    }

    /// Parse certificate validity string and return days until expiry
    fn parse_cert_validity(&self, validity_line: &str) -> Option<i64> {
        // Format: "valid YYMMDDHHMMSSZ -- YYMMDDHHMMSSZ"
        // Example: "valid 250826155833Z -- 270826160833Z"
        use chrono::{NaiveDateTime, Utc};

        let parts: Vec<&str> = validity_line.split(" -- ").collect();
        if parts.len() != 2 {
            return None;
        }

        let end_str = parts[1].trim().trim_end_matches('Z');
        if end_str.len() < 12 {
            return None;
        }

        // Parse YYMMDDHHMMSS format
        let year = format!("20{}", &end_str[0..2]);
        let month = &end_str[2..4];
        let day = &end_str[4..6];
        let hour = &end_str[6..8];
        let min = &end_str[8..10];
        let sec = &end_str[10..12];

        let datetime_str = format!("{}-{}-{} {}:{}:{}", year, month, day, hour, min, sec);
        if let Ok(expiry) = NaiveDateTime::parse_from_str(&datetime_str, "%Y-%m-%d %H:%M:%S") {
            let now = Utc::now().naive_utc();
            return Some((expiry - now).num_days());
        }

        None
    }

    /// Parse system info section
    fn parse_system_info(&self, content: &[String], data: &mut CliParsedData) {
        let mut content_dates: Vec<(String, String)> = Vec::new(); // (content_type, release_date)

        for line in content {
            if let Some(caps) = KV_RE.captures(line.trim()) {
                let key = caps.get(1).map(|m| m.as_str()).unwrap_or("");
                let value = caps.get(2).map(|m| m.as_str().trim()).unwrap_or("");

                match key {
                    "hostname" => data.system_info.hostname = value.to_string(),
                    "ip-address" => data.system_info.mgmt_ip = value.to_string(),
                    "model" => data.system_info.model = value.to_string(),
                    "serial" => data.system_info.serial = value.to_string(),
                    "sw-version" => data.system_info.sw_version = value.to_string(),
                    "app-version" => data.system_info.app_version = Some(value.to_string()),
                    "threat-version" => data.system_info.threat_version = Some(value.to_string()),
                    "av-version" => data.system_info.av_version = Some(value.to_string()),
                    "wildfire-version" => data.system_info.wildfire_version = Some(value.to_string()),
                    "url-filtering-version" => data.system_info.url_version = Some(value.to_string()),
                    "uptime" => {
                        data.system_info.uptime = value.to_string();
                        data.system_info.uptime_days = self.parse_uptime_days(value);
                    },
                    "family" => data.system_info.family = value.to_string(),
                    "multi-vsys" => data.system_info.multi_vsys = value == "on",
                    "operational-mode" => data.system_info.operational_mode = value.to_string(),
                    "global-protect-client-package-version" => {
                        data.system_info.gp_client_version = Some(value.to_string());
                    },
                    // Capture release dates for content age checking
                    "app-release-date" => content_dates.push(("App/Threat".to_string(), value.to_string())),
                    "av-release-date" => content_dates.push(("Antivirus".to_string(), value.to_string())),
                    "wildfire-release-date" => content_dates.push(("WildFire".to_string(), value.to_string())),
                    "global-protect-datafile-release-date" => {
                        // Check for epoch date (indicates missing/broken data)
                        if value.contains("1970") {
                            data.system_issues.push(CliSystemIssue {
                                severity: "medium".to_string(),
                                category: "content".to_string(),
                                title: "GlobalProtect Data File Missing".to_string(),
                                description: "GlobalProtect data file has invalid release date (1970). File may be missing or corrupted.".to_string(),
                                count: 1,
                                first_seen: None,
                                last_seen: None,
                                source: "show system info".to_string(),
                            });
                        }
                    },
                    _ => {}
                }
            }
        }

        // Check content version ages
        self.check_content_ages(&content_dates, data);

        debug!("[CliParser] Parsed system info: hostname={}", data.system_info.hostname);
    }

    /// Check content/signature ages and create issues for outdated content
    fn check_content_ages(&self, content_dates: &[(String, String)], data: &mut CliParsedData) {
        use chrono::{NaiveDateTime, Utc};

        let mut outdated_content: Vec<(String, i64)> = Vec::new(); // (content_type, days_old)

        for (content_type, date_str) in content_dates {
            // Parse date format: "2026/01/08 11:36:21 PST"
            let date_part = date_str.split_whitespace().take(2).collect::<Vec<_>>().join(" ");

            if let Ok(release_date) = NaiveDateTime::parse_from_str(&date_part, "%Y/%m/%d %H:%M:%S") {
                let now = Utc::now().naive_utc();
                let days_old = (now - release_date).num_days();

                // Flag content older than 7 days
                if days_old > 7 {
                    outdated_content.push((content_type.clone(), days_old));
                }
            }
        }

        // Create issues for outdated content
        if !outdated_content.is_empty() {
            let critical_outdated: Vec<_> = outdated_content.iter().filter(|(_, d)| *d > 30).collect();
            let warning_outdated: Vec<_> = outdated_content.iter().filter(|(_, d)| *d > 7 && *d <= 30).collect();

            if !critical_outdated.is_empty() {
                let details: Vec<String> = critical_outdated.iter()
                    .map(|(t, d)| format!("{} ({} days)", t, d))
                    .collect();
                data.system_issues.push(CliSystemIssue {
                    severity: "critical".to_string(),
                    category: "content".to_string(),
                    title: "Critically Outdated Content".to_string(),
                    description: format!("{} content package(s) are over 30 days old: {}. Update immediately for security.",
                        critical_outdated.len(), details.join(", ")),
                    count: critical_outdated.len() as u32,
                    first_seen: None,
                    last_seen: None,
                    source: "show system info".to_string(),
                });
            }

            if !warning_outdated.is_empty() {
                let details: Vec<String> = warning_outdated.iter()
                    .map(|(t, d)| format!("{} ({} days)", t, d))
                    .collect();
                data.system_issues.push(CliSystemIssue {
                    severity: "high".to_string(),
                    category: "content".to_string(),
                    title: "Outdated Content".to_string(),
                    description: format!("{} content package(s) are over 7 days old: {}. Consider updating.",
                        warning_outdated.len(), details.join(", ")),
                    count: warning_outdated.len() as u32,
                    first_seen: None,
                    last_seen: None,
                    source: "show system info".to_string(),
                });
            }
        }
    }

    /// Parse uptime string like "32 days, 16:49:34" into days
    fn parse_uptime_days(&self, uptime: &str) -> u32 {
        if let Some(caps) = Regex::new(r"(\d+)\s*days?").ok().and_then(|r| r.captures(uptime)) {
            caps.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0)
        } else {
            0
        }
    }

    /// Parse resource monitor section for CPU, memory, sessions
    fn parse_resource_monitor(&self, content: &[String], data: &mut CliParsedData) {
        let mut in_session = false;
        let mut in_packet_buffer = false;
        let mut in_cpu_section = false;
        let mut cpu_values: Vec<f64> = Vec::new();
        let mut session_values: Vec<u8> = Vec::new();
        let mut buffer_values: Vec<u8> = Vec::new();

        for line in content {
            let trimmed = line.trim();

            if trimmed.contains("Resource utilization") {
                in_cpu_section = false;
            } else if trimmed.starts_with("session:") {
                in_session = true;
                in_packet_buffer = false;
            } else if trimmed.starts_with("packet buffer:") {
                in_session = false;
                in_packet_buffer = true;
            } else if trimmed.starts_with("packet descriptor") && !trimmed.contains("on-chip") {
                in_session = false;
                in_packet_buffer = false;
            } else if trimmed.contains("CPU load") && trimmed.contains("during last 60 seconds") {
                in_cpu_section = true;
            } else if in_cpu_section && !trimmed.is_empty() && !trimmed.starts_with("core") {
                // Parse CPU values from row
                for part in trimmed.split_whitespace() {
                    if part != "*" {
                        if let Ok(val) = part.parse::<f64>() {
                            cpu_values.push(val);
                        }
                    }
                }
            } else if in_session {
                // Parse session utilization values
                for part in trimmed.split_whitespace() {
                    if let Ok(val) = part.parse::<u8>() {
                        session_values.push(val);
                    }
                }
            } else if in_packet_buffer {
                // Parse packet buffer utilization values
                for part in trimmed.split_whitespace() {
                    if let Ok(val) = part.parse::<u8>() {
                        buffer_values.push(val);
                    }
                }
            }
        }

        // Calculate averages
        if !cpu_values.is_empty() {
            let avg: f64 = cpu_values.iter().sum::<f64>() / cpu_values.len() as f64;
            let max = cpu_values.iter().cloned().fold(0.0_f64, f64::max);
            data.resource_metrics.cpu_avg_percent = avg;
            data.resource_metrics.cpu_max_percent = max;
            data.resource_metrics.cpu_core_count = cpu_values.len() / 60; // 60 samples per core
        }

        if !session_values.is_empty() {
            let avg: f64 = session_values.iter().map(|&v| v as f64).sum::<f64>() / session_values.len() as f64;
            let max = *session_values.iter().max().unwrap_or(&0);
            data.resource_metrics.session_util_avg = avg;
            data.resource_metrics.session_util_max = max as f64;
        }

        if !buffer_values.is_empty() {
            let avg: f64 = buffer_values.iter().map(|&v| v as f64).sum::<f64>() / buffer_values.len() as f64;
            let max = *buffer_values.iter().max().unwrap_or(&0);
            data.resource_metrics.packet_buffer_avg = avg;
            data.resource_metrics.packet_buffer_max = max as f64;
        }

        debug!("[CliParser] Parsed resource metrics: CPU avg={:.1}%, session util={:.1}%",
            data.resource_metrics.cpu_avg_percent, data.resource_metrics.session_util_avg);
    }

    /// Parse session info section
    /// Handles the actual format from "show session info":
    /// Number of sessions supported:                    33000000
    /// Number of allocated sessions:                    243410
    /// Number of active TCP sessions:                   204831
    fn parse_session_info(&self, content: &[String], data: &mut CliParsedData) {
        for line in content {
            let trimmed = line.trim();

            // Parse the verbose format: "Description:                    value"
            if let Some(colon_pos) = trimmed.rfind(':') {
                let key_part = trimmed[..colon_pos].trim().to_lowercase();
                let value_part = trimmed[colon_pos + 1..].trim();

                // Try to parse as number (removing commas if present)
                let clean_value = value_part.replace(',', "");

                if key_part.contains("sessions supported") || key_part.contains("num-max") {
                    data.session_stats.max_sessions = clean_value.parse().unwrap_or(0);
                } else if key_part.contains("allocated sessions") || key_part.contains("num-active") {
                    data.session_stats.active_sessions = clean_value.parse().unwrap_or(0);
                } else if key_part.contains("active tcp sessions") || key_part.contains("num-tcp") {
                    data.session_stats.tcp_sessions = clean_value.parse().unwrap_or(0);
                } else if key_part.contains("active udp sessions") || key_part.contains("num-udp") {
                    data.session_stats.udp_sessions = clean_value.parse().unwrap_or(0);
                } else if key_part.contains("active icmp sessions") || key_part.contains("num-icmp") {
                    data.session_stats.icmp_sessions = clean_value.parse().unwrap_or(0);
                } else if key_part.contains("connection establish rate") || key_part.contains("cps") {
                    // Parse "2549 cps" format
                    if let Some(cps_val) = clean_value.split_whitespace().next() {
                        data.session_stats.connections_per_second = cps_val.parse().unwrap_or(0);
                    }
                } else if key_part.contains("throughput") {
                    // Parse "2746526 kbps" format
                    if let Some(kbps_val) = clean_value.split_whitespace().next() {
                        data.session_stats.throughput_kbps = kbps_val.parse().unwrap_or(0);
                    }
                } else if key_part.contains("packet rate") {
                    // Parse "455461/s" format - extract the number
                    if let Some(rate) = clean_value.split('/').next() {
                        data.traffic_stats.packets_received = rate.parse().unwrap_or(0);
                    }
                }
            }
        }

        // Calculate utilization
        if data.session_stats.max_sessions > 0 {
            data.session_stats.utilization_percent =
                (data.session_stats.active_sessions as f64 / data.session_stats.max_sessions as f64) * 100.0;
        }

        debug!("[CliParser] Parsed session info: active={}, max={}, tcp={}, udp={}, cps={}, throughput={}kbps",
            data.session_stats.active_sessions,
            data.session_stats.max_sessions,
            data.session_stats.tcp_sessions,
            data.session_stats.udp_sessions,
            data.session_stats.connections_per_second,
            data.session_stats.throughput_kbps);
    }

    /// Parse session meter section
    fn parse_session_meter(&self, content: &[String], data: &mut CliParsedData) {
        for line in content {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() >= 3 {
                if let (Ok(vsys), Ok(current)) = (parts[0].parse::<u8>(), parts[2].parse::<u64>()) {
                    if vsys == 1 {
                        data.session_stats.vsys1_sessions = current;
                    }
                }
            }
        }
    }

    /// Parse HA status section
    fn parse_ha_status(&self, content: &[String], data: &mut CliParsedData) {
        let full_content = content.join("\n");

        // Check if HA is enabled
        if full_content.contains("Mode: Active-Passive") || full_content.contains("Mode: Active-Active") {
            data.ha_status.enabled = true;
            data.ha_status.mode = if full_content.contains("Active-Passive") {
                "Active-Passive".to_string()
            } else {
                "Active-Active".to_string()
            };
        }

        // Parse local state
        if let Some(caps) = HA_STATE_RE.captures(&full_content) {
            data.ha_status.local_state = caps.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
            data.ha_status.state_duration_days = caps.get(2).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
        }

        // Check sync status
        data.ha_status.config_synced = full_content.contains("Configuration Synchronization") &&
                                        full_content.contains("synchronized");
        data.ha_status.state_sync_complete = full_content.contains("State Synchronization: Complete") ||
                                              full_content.contains("State Synchronization Status: Complete");

        // Check peer status
        data.ha_status.peer_connected = full_content.contains("Connection status: up");

        // Parse peer state
        let peer_section_start = full_content.find("Peer Information:");
        if let Some(start) = peer_section_start {
            let peer_section = &full_content[start..];
            if let Some(caps) = HA_STATE_RE.captures(peer_section) {
                data.ha_status.peer_state = caps.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
            }
        }

        // Check link status
        data.ha_status.ha1_link_up = full_content.contains("HA1 Control Link Information:") &&
                                      full_content.contains("Link State: Up");
        data.ha_status.ha2_link_up = full_content.contains("HA2 Data Link Information:") &&
                                      full_content.contains("Link State: Up");

        debug!("[CliParser] Parsed HA status: enabled={}, local={}, peer={}",
            data.ha_status.enabled, data.ha_status.local_state, data.ha_status.peer_state);
    }

    /// Parse security policies section
    fn parse_security_policies(&self, content: &[String], data: &mut CliParsedData) {
        let full_content = content.join("\n");
        let mut current_vsys = "vsys1".to_string();

        // Track VSYS context from the output
        // Format: "vsys1 {" or "vsys2 {" at the top level
        for line in content.iter() {
            let trimmed = line.trim();
            if let Some(vsys_match) = trimmed.strip_suffix(" {") {
                if vsys_match.starts_with("vsys") {
                    current_vsys = vsys_match.to_string();
                }
            }
        }

        for cap in RULE_PATTERN.captures_iter(&full_content) {
            let name = cap.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
            let index: u32 = cap.get(2).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);

            // Find the rule block content
            if let Some(start) = full_content.find(&format!("\"{}; index: {}\"", name, index)) {
                if let Some(end) = full_content[start..].find("\n}") {
                    let rule_block = &full_content[start..start + end + 2];

                    // Detect VSYS from context before this rule
                    let pre_content = &full_content[..start];
                    let rule_vsys = self.detect_vsys_from_context(pre_content, &current_vsys);

                    let rule = CliSecurityRule {
                        name: name.clone(),
                        index,
                        vsys: rule_vsys,
                        from_zones: self.extract_list_field(rule_block, "from"),
                        to_zones: self.extract_list_field(rule_block, "to"),
                        source: self.extract_list_field(rule_block, "source"),
                        destination: self.extract_list_field(rule_block, "destination"),
                        source_region: self.extract_list_field(rule_block, "source-region"),
                        destination_region: self.extract_list_field(rule_block, "destination-region"),
                        application_service: self.extract_app_service(rule_block),
                        action: self.extract_simple_field(rule_block, "action"),
                        has_profile: rule_block.contains("profile-setting") ||
                                     rule_block.contains("security-profile"),
                        log_enabled: !rule_block.contains("log-end no") &&
                                     !rule_block.contains("log-start no;"),
                        disabled: rule_block.contains("disabled yes"),
                    };

                    data.security_rules.push(rule);
                }
            }
        }

        // Compute global stats
        data.policy_stats.total_rules = data.security_rules.len();
        data.policy_stats.allow_rules = data.security_rules.iter().filter(|r| r.action == "allow").count();
        data.policy_stats.deny_rules = data.security_rules.iter().filter(|r| r.action == "deny").count();
        data.policy_stats.disabled_rules = data.security_rules.iter().filter(|r| r.disabled).count();

        // Compute per-VSYS stats
        self.compute_vsys_policy_stats(data);

        debug!("[CliParser] Parsed {} security rules", data.security_rules.len());
    }

    /// Detect VSYS from the content context before a rule
    fn detect_vsys_from_context(&self, pre_content: &str, default: &str) -> String {
        // Look for the most recent vsys marker
        let mut last_vsys = default.to_string();
        for line in pre_content.lines().rev().take(100) {
            let trimmed = line.trim();
            if let Some(vsys_match) = trimmed.strip_suffix(" {") {
                if vsys_match.starts_with("vsys") {
                    last_vsys = vsys_match.to_string();
                    break;
                }
            }
        }
        last_vsys
    }

    /// Compute per-VSYS policy statistics
    fn compute_vsys_policy_stats(&self, data: &mut CliParsedData) {
        // Group rules by VSYS
        let mut vsys_rules: HashMap<String, Vec<&CliSecurityRule>> = HashMap::new();
        for rule in &data.security_rules {
            vsys_rules.entry(rule.vsys.clone())
                .or_insert_with(Vec::new)
                .push(rule);
        }

        // Compute stats for each VSYS
        for (vsys_name, rules) in vsys_rules {
            let total_rules = rules.len();
            let allow_rules = rules.iter().filter(|r| r.action == "allow").count();
            let deny_rules = rules.iter().filter(|r| r.action == "deny").count();
            let disabled_rules = rules.iter().filter(|r| r.disabled).count();
            let rules_without_logging = rules.iter().filter(|r| !r.log_enabled && !r.disabled).count();
            let rules_without_profiles = rules.iter().filter(|r| !r.has_profile && r.action == "allow" && !r.disabled).count();

            // Check for overly permissive rules (any/any or allow with no restrictions)
            let overly_permissive_rules = rules.iter().filter(|r| {
                r.action == "allow" && !r.disabled &&
                (r.source.contains(&"any".to_string()) || r.source.is_empty()) &&
                (r.destination.contains(&"any".to_string()) || r.destination.is_empty()) &&
                (r.application_service.contains(&"any".to_string()) || r.application_service.is_empty())
            }).count();

            data.vsys_policy_stats.insert(vsys_name.clone(), VsysPolicyStats {
                vsys_name,
                total_rules,
                allow_rules,
                deny_rules,
                disabled_rules,
                rules_without_logging,
                rules_without_profiles,
                overly_permissive_rules,
            });
        }

        // Log VSYS stats summary
        for (vsys, stats) in &data.vsys_policy_stats {
            if stats.overly_permissive_rules > 0 || stats.rules_without_logging > 3 {
                info!("[CliParser] VSYS {} policy analysis: {} total, {} permissive, {} without logging",
                    vsys, stats.total_rules, stats.overly_permissive_rules, stats.rules_without_logging);
            }
        }
    }

    fn extract_list_field(&self, content: &str, field: &str) -> Vec<String> {
        let pattern = format!(r"{}\s+\[\s*([^\]]+)\s*\]|{}\s+(any|none);", field, field);
        if let Ok(re) = Regex::new(&pattern) {
            if let Some(caps) = re.captures(content) {
                if let Some(list) = caps.get(1) {
                    return list.as_str()
                        .split_whitespace()
                        .map(|s| s.trim().to_string())
                        .collect();
                }
                if let Some(single) = caps.get(2) {
                    return vec![single.as_str().to_string()];
                }
            }
        }
        vec![]
    }

    fn extract_simple_field(&self, content: &str, field: &str) -> String {
        let pattern = format!(r"{}\s+(\w+);", field);
        if let Ok(re) = Regex::new(&pattern) {
            if let Some(caps) = re.captures(content) {
                return caps.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
            }
        }
        String::new()
    }

    fn extract_app_service(&self, content: &str) -> Vec<String> {
        let mut apps = Vec::new();
        let pattern = r"application/service\s+\[([^\]]+)\]";
        if let Ok(re) = Regex::new(pattern) {
            if let Some(caps) = re.captures(content) {
                let app_str = caps.get(1).map(|m| m.as_str()).unwrap_or("");
                for part in app_str.split_whitespace() {
                    // Extract just the app name from format like "0:ssl/tcp/any/443"
                    if let Some(app) = part.split(':').nth(1) {
                        if let Some(name) = app.split('/').next() {
                            apps.push(name.to_string());
                        }
                    }
                }
            }
        }
        apps
    }

    /// Parse environmentals section (temperatures, fans, power)
    /// Format from "show system environmentals":
    /// ----Thermal----
    /// Slot   Description                         Alarm    Degrees C  Min C   Max C
    ///  S0    Temperature: Broadwell MP Core      False    29.80      -5.00   85.00
    /// ----Fan Tray----
    /// Slot   Description                         Alarm    Inserted
    ///  S1    Fan Tray #1 (left)                  False    True
    /// ----Power Supplies----
    ///  S1    Power Supply #1 (left)              False    True
    fn parse_environmentals(&self, content: &[String], data: &mut CliParsedData) {
        let mut in_thermal = false;
        let mut in_fan_tray = false;
        let mut in_power_supplies = false;

        for line in content {
            let trimmed = line.trim();

            // Section detection
            if trimmed.contains("----Thermal----") {
                in_thermal = true;
                in_fan_tray = false;
                in_power_supplies = false;
                continue;
            } else if trimmed.contains("----Fan Tray----") {
                in_thermal = false;
                in_fan_tray = true;
                in_power_supplies = false;
                continue;
            } else if trimmed.contains("----Fans----") {
                // Skip individual fan RPMs, we use fan trays
                in_thermal = false;
                in_fan_tray = false;
                in_power_supplies = false;
                continue;
            } else if trimmed.contains("----Power Supplies----") {
                in_thermal = false;
                in_fan_tray = false;
                in_power_supplies = true;
                continue;
            } else if trimmed.contains("----Power----") {
                // Skip power rails section
                in_thermal = false;
                in_fan_tray = false;
                in_power_supplies = false;
                continue;
            }

            // Skip header lines
            if trimmed.starts_with("Slot") || trimmed.is_empty() {
                continue;
            }

            // Parse thermal data: S0    Temperature: ...      False    29.80      -5.00   85.00
            if in_thermal && (trimmed.starts_with("S0") || trimmed.starts_with("S1")) {
                // Extract temperature value (4th column, after False)
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                // Format: S1 Description... False 36.00 -5.00 70.00
                // Find "False" or "True" and get the next value
                for (i, part) in parts.iter().enumerate() {
                    if *part == "False" || *part == "True" {
                        if let Some(temp_str) = parts.get(i + 1) {
                            if let Ok(temp) = temp_str.parse::<f64>() {
                                data.environmentals.temperatures.push(temp as i32);
                            }
                        }
                        break;
                    }
                }
            }

            // Parse fan tray: S1    Fan Tray #1 (left)      False    True
            if in_fan_tray && trimmed.contains("Fan Tray") {
                if trimmed.contains("False") && trimmed.ends_with("True") {
                    // No alarm and inserted
                    data.environmentals.fans_ok += 1;
                } else if trimmed.contains("True") && !trimmed.ends_with("True") {
                    // Alarm is True = failed
                    data.environmentals.fans_failed += 1;
                }
            }

            // Parse power supplies: S1    Power Supply #1 (left)      False    True
            if in_power_supplies && trimmed.contains("Power Supply") {
                if trimmed.contains("False") && trimmed.ends_with("True") {
                    // No alarm and inserted
                    data.environmentals.power_supplies_ok += 1;
                } else if trimmed.contains("True") && !trimmed.ends_with("True") {
                    // Alarm is True = failed
                    data.environmentals.power_supplies_failed += 1;
                } else if trimmed.ends_with("False") {
                    // Not inserted
                    data.environmentals.power_supplies_failed += 1;
                }
            }
        }

        // Calculate average and max temp
        if !data.environmentals.temperatures.is_empty() {
            data.environmentals.avg_temperature =
                data.environmentals.temperatures.iter().sum::<i32>() as f64 /
                data.environmentals.temperatures.len() as f64;
            data.environmentals.max_temperature =
                *data.environmentals.temperatures.iter().max().unwrap_or(&0);
        }

        debug!("[CliParser] Parsed environmentals: {} temps (avg={:.1}°C, max={}°C), {} fans OK, {} PSUs OK",
            data.environmentals.temperatures.len(),
            data.environmentals.avg_temperature,
            data.environmentals.max_temperature,
            data.environmentals.fans_ok,
            data.environmentals.power_supplies_ok);
    }

    /// Parse global counters for traffic statistics
    /// Format from "show counter global":
    /// name                                   value     rate severity  category  aspect    description
    /// pkt_recv                           287635084866   217678 info      packet    pktproc   Packets received
    fn parse_global_counters(&self, content: &[String], data: &mut CliParsedData) {
        for line in content {
            let parts: Vec<&str> = line.split_whitespace().collect();
            // Format: name value rate severity category aspect description...
            if parts.len() >= 3 {
                let name = parts[0];
                // The value is the second column (large number)
                let value: u64 = parts.get(1).and_then(|v| v.parse().ok()).unwrap_or(0);

                match name {
                    "pkt_recv" => data.traffic_stats.packets_received = value,
                    "pkt_sent" => data.traffic_stats.packets_sent = value,
                    "session_allocated" => data.traffic_stats.sessions_created = value,
                    "session_freed" => data.traffic_stats.sessions_closed = value,
                    "session_discard" => data.traffic_stats.sessions_discarded = value,
                    "flow_policy_deny" => data.traffic_stats.packets_dropped += value,
                    "flow_fwd_l3_ttl_zero" => data.traffic_stats.packets_dropped += value,
                    "flow_fwd_l3_noarp" => data.traffic_stats.packets_dropped += value,
                    "flow_tcp_non_syn_drop" => data.traffic_stats.packets_dropped += value,
                    _ => {}
                }
            }
        }

        debug!("[CliParser] Parsed global counters: recv={}, sent={}, created={}, closed={}",
            data.traffic_stats.packets_received,
            data.traffic_stats.packets_sent,
            data.traffic_stats.sessions_created,
            data.traffic_stats.sessions_closed);
    }

    /// Parse interface information
    /// Format from "show interface all":
    /// name                    id    speed/duplex/state            mac address
    /// ethernet1/1             64    1000/full/up                  b4:0c:25:e1:80:40
    /// ethernet1/18            81    ukn/ukn/down((power-down))    b4:0c:25:e1:80:51
    fn parse_interfaces(&self, content: &[String], data: &mut CliParsedData) {
        let mut in_hardware_section = false;
        let mut in_logical_section = false;

        for line in content {
            let trimmed = line.trim();

            if trimmed.contains("total configured hardware interfaces") {
                in_hardware_section = true;
                in_logical_section = false;
                continue;
            }
            if trimmed.contains("total configured logical interfaces") {
                in_hardware_section = false;
                in_logical_section = true;
                continue;
            }

            // Skip header lines
            if trimmed.starts_with("name") || trimmed.starts_with("---") || trimmed.is_empty() {
                continue;
            }

            // Parse hardware interfaces: name id speed/duplex/state mac
            if in_hardware_section {
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if parts.len() >= 3 {
                    let name = parts[0].to_string();
                    // Speed/duplex/state is in format like "1000/full/up" or "ukn/ukn/down((power-down))"
                    let speed_state = parts.get(2).unwrap_or(&"");

                    let (speed, status) = if speed_state.contains('/') {
                        let state_parts: Vec<&str> = speed_state.split('/').collect();
                        let speed = if state_parts[0] != "ukn" && state_parts[0] != "[n" {
                            Some(format!("{}Mbps", state_parts[0]))
                        } else {
                            None
                        };
                        let status = if speed_state.contains("/up") { "up" } else { "down" };
                        (speed, status.to_string())
                    } else {
                        (None, "unknown".to_string())
                    };

                    let iface = CliInterface {
                        name,
                        status,
                        speed,
                        zone: None,
                    };
                    data.interfaces.push(iface);
                }
            }

            // Parse logical interfaces: name id vsys zone forwarding tag address
            if in_logical_section {
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if parts.len() >= 4 && (parts[0].contains("ethernet") || parts[0].contains("ae") ||
                                         parts[0].contains("tunnel") || parts[0].contains("loopback")) {
                    // Try to find zone info (usually column 4)
                    let zone = if parts.len() > 3 && !parts[3].starts_with("vr:") && parts[3] != "N/A" {
                        Some(parts[3].to_string())
                    } else {
                        None
                    };

                    // Update existing interface with zone info or add new one
                    let name = parts[0].to_string();
                    if let Some(existing) = data.interfaces.iter_mut().find(|i| i.name == name) {
                        existing.zone = zone;
                    } else if zone.is_some() {
                        // Add logical interface with zone
                        data.interfaces.push(CliInterface {
                            name,
                            status: "up".to_string(),
                            speed: None,
                            zone,
                        });
                    }
                }
            }
        }

        debug!("[CliParser] Parsed {} interfaces", data.interfaces.len());
    }

    /// Parse zone protection info
    fn parse_zone_protection(&self, content: &[String], data: &mut CliParsedData) {
        for line in content {
            if line.contains("Zone:") || line.contains("zone:") {
                data.zones_count += 1;
            }
            if line.contains("protection-profile") || line.contains("Zone Protection Profile") {
                data.zones_with_protection += 1;
            }
        }
    }

    /// Parse software status
    fn parse_software_status(&self, content: &[String], data: &mut CliParsedData) {
        for line in content {
            let trimmed = line.trim();
            if trimmed.starts_with("Process") && trimmed.contains("running") {
                data.processes_running += 1;
            } else if trimmed.starts_with("Process") && trimmed.contains("suspended") {
                data.processes_suspended += 1;
            } else if trimmed.starts_with("Process") &&
                      (trimmed.contains("stopped") || trimmed.contains("crashed")) {
                data.processes_stopped += 1;
            }
        }
    }

    /// Parse admin users
    fn parse_admins(&self, content: &[String], data: &mut CliParsedData) {
        for line in content {
            let trimmed = line.trim();
            if !trimmed.is_empty() && !trimmed.starts_with("Username") && !trimmed.contains("---") {
                data.admin_users.push(trimmed.to_string());
            }
        }
    }

    /// Parse GlobalProtect statistics
    /// Format from "show global-protect-gateway statistics":
    /// GlobalProtect Gateway: ACP-COX-GW:
    ///     Current Users: 157
    ///     Previous Users: 462
    /// Total Current Users: 195
    /// Total Previous Users: 746
    fn parse_globalprotect_stats(&self, content: &[String], data: &mut CliParsedData) {
        for line in content {
            let trimmed = line.trim();

            // Look for "Total Current Users:" or "Current Users:" patterns
            if trimmed.contains("Total Current Users:") {
                if let Some(colon_pos) = trimmed.rfind(':') {
                    let value_part = trimmed[colon_pos + 1..].trim();
                    data.gp_stats.current_users = value_part.parse().unwrap_or(0);
                }
            } else if trimmed.contains("Total Previous Users:") {
                if let Some(colon_pos) = trimmed.rfind(':') {
                    let value_part = trimmed[colon_pos + 1..].trim();
                    data.gp_stats.total_users = value_part.parse().unwrap_or(0);
                }
            }
        }

        debug!("[CliParser] Parsed GlobalProtect stats: current={}, total={}",
            data.gp_stats.current_users, data.gp_stats.total_users);
    }

    /// Parse system logs for errors and warnings
    /// Looks for common error patterns in log output
    fn parse_system_logs(&self, content: &[String], data: &mut CliParsedData) {
        use std::collections::HashMap;

        // Issue tracking: key = (category, title), value = (severity, description, count, first_seen, last_seen)
        let mut issues: HashMap<(String, String), (String, String, u32, Option<String>, Option<String>)> = HashMap::new();

        // Regex patterns for timestamps
        let timestamp_re = Regex::new(r"(\d{4}/\d{2}/\d{2}\s+\d{2}:\d{2}:\d{2})").ok();

        for line in content {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }

            // Extract timestamp if present
            let timestamp = timestamp_re.as_ref()
                .and_then(|re| re.captures(trimmed))
                .and_then(|caps| caps.get(1))
                .map(|m| m.as_str().to_string());

            // User-ID Agent connection failures
            if trimmed.contains("TS agent") && (trimmed.contains("disconnected") || trimmed.contains("failed") || trimmed.contains("unreachable")) {
                let key = ("user_id".to_string(), "User-ID Agent Connection Failure".to_string());
                let entry = issues.entry(key).or_insert((
                    "high".to_string(),
                    "User-ID TS-Agent has connection issues. User identity mapping may be incomplete.".to_string(),
                    0, None, None
                ));
                entry.2 += 1;
                if entry.3.is_none() { entry.3 = timestamp.clone(); }
                entry.4 = timestamp;
            }
            // User-ID agent registration issues
            else if trimmed.contains("User-ID") && trimmed.contains("agent") && trimmed.contains("not registered") {
                let key = ("user_id".to_string(), "User-ID Agent Not Registered".to_string());
                let entry = issues.entry(key).or_insert((
                    "medium".to_string(),
                    "User-ID agent is not properly registered with the firewall.".to_string(),
                    0, None, None
                ));
                entry.2 += 1;
                if entry.3.is_none() { entry.3 = timestamp.clone(); }
                entry.4 = timestamp;
            }
            // Authentication failures
            else if (trimmed.contains("authentication") || trimmed.contains("Authentication")) &&
                    (trimmed.contains("failed") || trimmed.contains("failure") || trimmed.contains("denied")) {
                let key = ("authentication".to_string(), "Authentication Failure".to_string());
                let entry = issues.entry(key).or_insert((
                    "high".to_string(),
                    "Authentication failures detected. Review authentication server connectivity and credentials.".to_string(),
                    0, None, None
                ));
                entry.2 += 1;
                if entry.3.is_none() { entry.3 = timestamp.clone(); }
                entry.4 = timestamp;
            }
            // LDAP/RADIUS connection issues
            else if (trimmed.contains("LDAP") || trimmed.contains("RADIUS")) &&
                    (trimmed.contains("unreachable") || trimmed.contains("timeout") || trimmed.contains("failed")) {
                let key = ("authentication".to_string(), "Auth Server Connectivity Issue".to_string());
                let entry = issues.entry(key).or_insert((
                    "high".to_string(),
                    "Authentication server (LDAP/RADIUS) connectivity issues detected.".to_string(),
                    0, None, None
                ));
                entry.2 += 1;
                if entry.3.is_none() { entry.3 = timestamp.clone(); }
                entry.4 = timestamp;
            }
            // IoT gRPC errors
            else if trimmed.contains("IoT") && trimmed.contains("gRPC") &&
                    (trimmed.contains("error") || trimmed.contains("failed") || trimmed.contains("Error")) {
                let key = ("iot".to_string(), "IoT Cloud gRPC Error".to_string());
                let entry = issues.entry(key).or_insert((
                    "medium".to_string(),
                    "IoT Security cloud connection experiencing gRPC communication errors.".to_string(),
                    0, None, None
                ));
                entry.2 += 1;
                if entry.3.is_none() { entry.3 = timestamp.clone(); }
                entry.4 = timestamp;
            }
            // SSL/TLS handshake failures
            else if (trimmed.contains("SSL") || trimmed.contains("TLS")) &&
                    (trimmed.contains("handshake") || trimmed.contains("Handshake")) &&
                    (trimmed.contains("failed") || trimmed.contains("error") || trimmed.contains("failure")) {
                let key = ("ssl".to_string(), "SSL/TLS Handshake Failure".to_string());
                let entry = issues.entry(key).or_insert((
                    "medium".to_string(),
                    "SSL/TLS handshake failures occurring. May indicate decryption or certificate issues.".to_string(),
                    0, None, None
                ));
                entry.2 += 1;
                if entry.3.is_none() { entry.3 = timestamp.clone(); }
                entry.4 = timestamp;
            }
            // Certificate issues
            else if trimmed.contains("certificate") &&
                    (trimmed.contains("expired") || trimmed.contains("invalid") || trimmed.contains("revoked")) {
                let key = ("ssl".to_string(), "Certificate Issue".to_string());
                let entry = issues.entry(key).or_insert((
                    "high".to_string(),
                    "Certificate validation issues detected. Check certificate expiration and trust chain.".to_string(),
                    0, None, None
                ));
                entry.2 += 1;
                if entry.3.is_none() { entry.3 = timestamp.clone(); }
                entry.4 = timestamp;
            }
            // Commit failures
            else if trimmed.contains("commit") &&
                    (trimmed.contains("failed") || trimmed.contains("failure") || trimmed.contains("error")) {
                let key = ("commit".to_string(), "Commit Failure".to_string());
                let entry = issues.entry(key).or_insert((
                    "high".to_string(),
                    "Configuration commit failures detected. Review commit logs for details.".to_string(),
                    0, None, None
                ));
                entry.2 += 1;
                if entry.3.is_none() { entry.3 = timestamp.clone(); }
                entry.4 = timestamp;
            }
            // HA synchronization issues
            else if (trimmed.contains("HA") || trimmed.contains("high-availability")) &&
                    (trimmed.contains("sync") || trimmed.contains("synchronization")) &&
                    (trimmed.contains("failed") || trimmed.contains("error") || trimmed.contains("mismatch")) {
                let key = ("ha".to_string(), "HA Synchronization Issue".to_string());
                let entry = issues.entry(key).or_insert((
                    "critical".to_string(),
                    "High Availability synchronization issues detected. Verify HA peer connectivity.".to_string(),
                    0, None, None
                ));
                entry.2 += 1;
                if entry.3.is_none() { entry.3 = timestamp.clone(); }
                entry.4 = timestamp;
            }
            // HA failover events
            else if (trimmed.contains("HA") || trimmed.contains("failover")) &&
                    (trimmed.contains("state change") || trimmed.contains("failover")) {
                let key = ("ha".to_string(), "HA State Change Event".to_string());
                let entry = issues.entry(key).or_insert((
                    "high".to_string(),
                    "High Availability state change or failover events detected.".to_string(),
                    0, None, None
                ));
                entry.2 += 1;
                if entry.3.is_none() { entry.3 = timestamp.clone(); }
                entry.4 = timestamp;
            }
            // VPN/IPSec tunnel issues
            else if (trimmed.contains("IPSec") || trimmed.contains("IKE") || trimmed.contains("tunnel")) &&
                    (trimmed.contains("down") || trimmed.contains("failed") || trimmed.contains("timeout")) {
                let key = ("vpn".to_string(), "VPN Tunnel Issue".to_string());
                let entry = issues.entry(key).or_insert((
                    "high".to_string(),
                    "VPN/IPSec tunnel connectivity issues detected.".to_string(),
                    0, None, None
                ));
                entry.2 += 1;
                if entry.3.is_none() { entry.3 = timestamp.clone(); }
                entry.4 = timestamp;
            }
            // GlobalProtect gateway issues
            else if trimmed.contains("GlobalProtect") &&
                    (trimmed.contains("error") || trimmed.contains("failed") || trimmed.contains("disconnected")) {
                let key = ("vpn".to_string(), "GlobalProtect Issue".to_string());
                let entry = issues.entry(key).or_insert((
                    "medium".to_string(),
                    "GlobalProtect gateway or portal issues detected.".to_string(),
                    0, None, None
                ));
                entry.2 += 1;
                if entry.3.is_none() { entry.3 = timestamp.clone(); }
                entry.4 = timestamp;
            }
            // System crashes / panics
            else if trimmed.contains("SIGABRT") || trimmed.contains("SIGSEGV") ||
                    trimmed.contains("core dump") || trimmed.contains("panic") ||
                    trimmed.contains("crashed") {
                let key = ("system".to_string(), "System Crash Detected".to_string());
                let entry = issues.entry(key).or_insert((
                    "critical".to_string(),
                    "System crash or panic detected. Review core dumps and contact TAC if recurring.".to_string(),
                    0, None, None
                ));
                entry.2 += 1;
                if entry.3.is_none() { entry.3 = timestamp.clone(); }
                entry.4 = timestamp;
            }
            // Out of memory
            else if trimmed.contains("out of memory") || trimmed.contains("OOM") ||
                    trimmed.contains("memory exhausted") {
                let key = ("system".to_string(), "Memory Exhaustion".to_string());
                let entry = issues.entry(key).or_insert((
                    "critical".to_string(),
                    "Out of memory condition detected. Review memory utilization and session counts.".to_string(),
                    0, None, None
                ));
                entry.2 += 1;
                if entry.3.is_none() { entry.3 = timestamp.clone(); }
                entry.4 = timestamp;
            }
            // Disk space issues
            else if trimmed.contains("disk") &&
                    (trimmed.contains("full") || trimmed.contains("low space") || trimmed.contains("no space")) {
                let key = ("system".to_string(), "Disk Space Issue".to_string());
                let entry = issues.entry(key).or_insert((
                    "high".to_string(),
                    "Disk space issues detected. Clean up logs or expand storage.".to_string(),
                    0, None, None
                ));
                entry.2 += 1;
                if entry.3.is_none() { entry.3 = timestamp.clone(); }
                entry.4 = timestamp;
            }
            // License issues
            else if trimmed.contains("license") &&
                    (trimmed.contains("expired") || trimmed.contains("invalid") || trimmed.contains("missing")) {
                let key = ("system".to_string(), "License Issue".to_string());
                let entry = issues.entry(key).or_insert((
                    "high".to_string(),
                    "License issues detected. Review license status and renew if necessary.".to_string(),
                    0, None, None
                ));
                entry.2 += 1;
                if entry.3.is_none() { entry.3 = timestamp.clone(); }
                entry.4 = timestamp;
            }
            // Content update failures
            else if (trimmed.contains("content") || trimmed.contains("update") || trimmed.contains("download")) &&
                    trimmed.contains("failed") {
                let key = ("system".to_string(), "Content Update Failure".to_string());
                let entry = issues.entry(key).or_insert((
                    "medium".to_string(),
                    "Content or software update failures detected. Check internet connectivity.".to_string(),
                    0, None, None
                ));
                entry.2 += 1;
                if entry.3.is_none() { entry.3 = timestamp.clone(); }
                entry.4 = timestamp;
            }
            // DNS resolution failures
            else if trimmed.contains("DNS") &&
                    (trimmed.contains("failed") || trimmed.contains("timeout") || trimmed.contains("error")) {
                let key = ("system".to_string(), "DNS Resolution Failure".to_string());
                let entry = issues.entry(key).or_insert((
                    "medium".to_string(),
                    "DNS resolution failures detected. Check DNS server configuration.".to_string(),
                    0, None, None
                ));
                entry.2 += 1;
                if entry.3.is_none() { entry.3 = timestamp.clone(); }
                entry.4 = timestamp;
            }
            // NTP sync issues
            else if trimmed.contains("NTP") &&
                    (trimmed.contains("failed") || trimmed.contains("unreachable") || trimmed.contains("sync")) {
                let key = ("system".to_string(), "NTP Synchronization Issue".to_string());
                let entry = issues.entry(key).or_insert((
                    "low".to_string(),
                    "NTP time synchronization issues detected. Verify NTP server accessibility.".to_string(),
                    0, None, None
                ));
                entry.2 += 1;
                if entry.3.is_none() { entry.3 = timestamp.clone(); }
                entry.4 = timestamp;
            }
            // General errors (catch-all for lines containing "error" at severity level)
            else if trimmed.to_lowercase().contains("error") || trimmed.to_lowercase().contains("critical") {
                // Skip if it's just the word "error" in a header or count line
                if !trimmed.starts_with("name") && !trimmed.contains("error_count") &&
                   !trimmed.contains("Total") && trimmed.len() > 20 {
                    let key = ("system".to_string(), "General System Error".to_string());
                    let entry = issues.entry(key).or_insert((
                        "info".to_string(),
                        "General system errors detected in logs.".to_string(),
                        0, None, None
                    ));
                    entry.2 += 1;
                    if entry.3.is_none() { entry.3 = timestamp.clone(); }
                    entry.4 = timestamp;
                }
            }
        }

        // Convert to Vec<CliSystemIssue>
        for ((category, title), (severity, description, count, first_seen, last_seen)) in issues {
            data.system_issues.push(CliSystemIssue {
                severity,
                category,
                title,
                description,
                count,
                first_seen,
                last_seen,
                source: "system_log".to_string(),
            });
        }

        // Sort by severity (critical first, then high, medium, low, info)
        data.system_issues.sort_by(|a, b| {
            let severity_order = |s: &str| match s {
                "critical" => 0,
                "high" => 1,
                "medium" => 2,
                "low" => 3,
                "info" => 4,
                _ => 5,
            };
            severity_order(&a.severity).cmp(&severity_order(&b.severity))
                .then_with(|| b.count.cmp(&a.count))
        });

        debug!("[CliParser] Parsed {} system issues", data.system_issues.len());
    }

    /// Lightweight scan for error patterns in any CLI section
    /// This catches errors that appear in non-log sections
    fn scan_for_errors(&self, content: &[String], data: &mut CliParsedData) {
        for line in content {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.len() < 15 {
                continue;
            }

            // Skip header lines and common non-error patterns
            if trimmed.starts_with("name") || trimmed.starts_with("---") ||
               trimmed.starts_with(">") || trimmed.contains("error_count") ||
               trimmed.starts_with("Total") || trimmed.starts_with("Slot") {
                continue;
            }

            // OCSP responder errors (certificate validation issues)
            if trimmed.contains("error querying OCSP") || trimmed.contains("OCSP responder") && trimmed.contains("error") {
                self.add_or_increment_issue(data, CliSystemIssue {
                    severity: "medium".to_string(),
                    category: "ssl".to_string(),
                    title: "OCSP Responder Error".to_string(),
                    description: "Certificate OCSP validation failures detected. Some certificates cannot be validated for revocation status.".to_string(),
                    count: 1,
                    first_seen: None,
                    last_seen: None,
                    source: "cli_output".to_string(),
                });
            }

            // Certificate unavailable/invalid
            if trimmed.contains("unavailable") && (trimmed.contains("GMT") || trimmed.contains("certificate")) {
                self.add_or_increment_issue(data, CliSystemIssue {
                    severity: "medium".to_string(),
                    category: "ssl".to_string(),
                    title: "Certificate Status Unavailable".to_string(),
                    description: "One or more certificates have unavailable status. OCSP/CRL validation may be failing.".to_string(),
                    count: 1,
                    first_seen: None,
                    last_seen: None,
                    source: "cli_output".to_string(),
                });
            }

            // User-ID agent issues (common in state output)
            if trimmed.contains("TS agent") && trimmed.contains("not connected") {
                self.add_or_increment_issue(data, CliSystemIssue {
                    severity: "high".to_string(),
                    category: "user_id".to_string(),
                    title: "User-ID Agent Not Connected".to_string(),
                    description: "User-ID TS-Agent is not connected. User identity mapping may be incomplete.".to_string(),
                    count: 1,
                    first_seen: None,
                    last_seen: None,
                    source: "cli_output".to_string(),
                });
            }

            // HA peer not connected
            if trimmed.contains("peer") && trimmed.to_lowercase().contains("not connected") {
                self.add_or_increment_issue(data, CliSystemIssue {
                    severity: "critical".to_string(),
                    category: "ha".to_string(),
                    title: "HA Peer Not Connected".to_string(),
                    description: "High Availability peer is not connected. HA failover may not work.".to_string(),
                    count: 1,
                    first_seen: None,
                    last_seen: None,
                    source: "cli_output".to_string(),
                });
            }

            // Tunnel down
            if trimmed.contains("tunnel") && trimmed.to_lowercase().contains("down") &&
               !trimmed.contains("shutdown") && !trimmed.contains("power-down") {
                self.add_or_increment_issue(data, CliSystemIssue {
                    severity: "high".to_string(),
                    category: "vpn".to_string(),
                    title: "VPN Tunnel Down".to_string(),
                    description: "One or more VPN tunnels are in down state.".to_string(),
                    count: 1,
                    first_seen: None,
                    last_seen: None,
                    source: "cli_output".to_string(),
                });
            }

            // Interface down (but not expected down like unused ports)
            if trimmed.contains("ethernet") && trimmed.contains("/down") &&
               !trimmed.contains("power-down") && !trimmed.contains("admin-down") {
                self.add_or_increment_issue(data, CliSystemIssue {
                    severity: "medium".to_string(),
                    category: "system".to_string(),
                    title: "Interface Down".to_string(),
                    description: "One or more network interfaces are down unexpectedly.".to_string(),
                    count: 1,
                    first_seen: None,
                    last_seen: None,
                    source: "cli_output".to_string(),
                });
            }

            // Dataplane errors
            if trimmed.to_lowercase().contains("dp") && trimmed.to_lowercase().contains("error") &&
               !trimmed.contains("error_count") && !trimmed.contains("errors: 0") {
                self.add_or_increment_issue(data, CliSystemIssue {
                    severity: "high".to_string(),
                    category: "system".to_string(),
                    title: "Dataplane Error".to_string(),
                    description: "Dataplane errors detected. May impact traffic processing.".to_string(),
                    count: 1,
                    first_seen: None,
                    last_seen: None,
                    source: "cli_output".to_string(),
                });
            }

            // Session table issues
            if trimmed.to_lowercase().contains("session") &&
               (trimmed.contains("exhausted") || trimmed.contains("limit reached") || trimmed.contains("table full")) {
                self.add_or_increment_issue(data, CliSystemIssue {
                    severity: "critical".to_string(),
                    category: "system".to_string(),
                    title: "Session Table Exhaustion".to_string(),
                    description: "Session table is full or near capacity. New connections may be dropped.".to_string(),
                    count: 1,
                    first_seen: None,
                    last_seen: None,
                    source: "cli_output".to_string(),
                });
            }

            // Packet buffer issues
            if trimmed.to_lowercase().contains("packet") && trimmed.to_lowercase().contains("buffer") &&
               (trimmed.contains("exhausted") || trimmed.contains("pressure") || trimmed.contains("full")) {
                self.add_or_increment_issue(data, CliSystemIssue {
                    severity: "critical".to_string(),
                    category: "system".to_string(),
                    title: "Packet Buffer Pressure".to_string(),
                    description: "Packet buffers under pressure. May cause packet drops.".to_string(),
                    count: 1,
                    first_seen: None,
                    last_seen: None,
                    source: "cli_output".to_string(),
                });
            }
        }
    }

    /// Helper to add new issue or increment count if exists
    fn add_or_increment_issue(&self, data: &mut CliParsedData, issue: CliSystemIssue) {
        if let Some(existing) = data.system_issues.iter_mut()
            .find(|i| i.title == issue.title && i.category == issue.category) {
            existing.count += 1;
        } else {
            data.system_issues.push(issue);
        }
    }

    // ═══════════════════════════════════════════════════════════════════════════════
    // NEW PARSING METHODS - Management/Dataplane Drops, IKE, QoS, Auth, WildFire, Memory
    // ═══════════════════════════════════════════════════════════════════════════════

    /// Parse management plane drops (show management-plane drop)
    fn parse_mp_drops(&self, content: &[String], data: &mut CliParsedData) {
        let mut total_drops: u64 = 0;
        let mut high_drop_categories: Vec<(String, u64)> = Vec::new();

        for line in content {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with("---") || trimmed.starts_with("name") {
                continue;
            }

            // Format: "category_name    count"
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() >= 2 {
                if let Ok(count) = parts.last().unwrap().parse::<u64>() {
                    if count > 0 {
                        total_drops += count;
                        let category = parts[..parts.len()-1].join(" ");
                        if count > 1000 {
                            high_drop_categories.push((category, count));
                        }
                    }
                }
            }
        }

        if total_drops > 10000 {
            let severity = if total_drops > 100000 { "critical" } else if total_drops > 50000 { "high" } else { "medium" };
            let details = if !high_drop_categories.is_empty() {
                format!(". Top categories: {}", high_drop_categories.iter()
                    .take(5)
                    .map(|(c, n)| format!("{} ({})", c, n))
                    .collect::<Vec<_>>().join(", "))
            } else {
                String::new()
            };

            data.system_issues.push(CliSystemIssue {
                severity: severity.to_string(),
                category: "management_plane".to_string(),
                title: "High Management Plane Drops".to_string(),
                description: format!("Management plane has {} total packet drops{}. This may indicate MP overload or resource contention.", total_drops, details),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show management-plane drop".to_string(),
            });
        }

        info!("[CliParser] Parsed MP drops: total={}", total_drops);
    }

    /// Parse dataplane drops (show dataplane drop / show running dp-drop)
    fn parse_dp_drops(&self, content: &[String], data: &mut CliParsedData) {
        let mut total_drops: u64 = 0;
        let mut drop_reasons: Vec<(String, u64)> = Vec::new();
        let mut critical_drops: Vec<(String, u64)> = Vec::new();

        // Critical drop reasons that indicate real problems
        let critical_patterns = [
            "flow_no_route", "flow_policy_deny", "flow_action_close",
            "flow_fwd_err", "session_discard", "appid_proc_err",
            "nat_no_ip", "threat_content", "decrypt_err", "ssl_error",
            "flow_resource", "session_limit", "packet_buffer"
        ];

        for line in content {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with("---") ||
               trimmed.to_lowercase().contains("counter") || trimmed.to_lowercase().contains("name") {
                continue;
            }

            // Format varies: "drop_reason    count" or "drop_reason: count"
            let parts: Vec<&str> = if trimmed.contains(':') {
                trimmed.split(':').map(|s| s.trim()).collect()
            } else {
                trimmed.split_whitespace().collect()
            };

            if parts.len() >= 2 {
                if let Ok(count) = parts.last().unwrap().trim().parse::<u64>() {
                    if count > 0 {
                        total_drops += count;
                        let reason = parts[0].to_string();

                        // Check if this is a critical drop type
                        let is_critical = critical_patterns.iter()
                            .any(|p| reason.to_lowercase().contains(p));

                        if is_critical && count > 100 {
                            critical_drops.push((reason.clone(), count));
                        } else if count > 1000 {
                            drop_reasons.push((reason, count));
                        }
                    }
                }
            }
        }

        // Report critical drops separately
        if !critical_drops.is_empty() {
            let details: Vec<String> = critical_drops.iter()
                .take(5)
                .map(|(r, c)| format!("{} ({})", r, c))
                .collect();

            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "dataplane".to_string(),
                title: "Critical Dataplane Drops".to_string(),
                description: format!("Dataplane experiencing critical packet drops: {}. These may indicate routing, policy, or resource issues.", details.join(", ")),
                count: critical_drops.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show dataplane drop".to_string(),
            });
        }

        // Report high volume drops
        if total_drops > 100000 {
            let severity = if total_drops > 1000000 { "critical" } else if total_drops > 500000 { "high" } else { "medium" };

            data.system_issues.push(CliSystemIssue {
                severity: severity.to_string(),
                category: "dataplane".to_string(),
                title: "High Dataplane Drop Volume".to_string(),
                description: format!("Dataplane has {} total packet drops. Top reasons: {}",
                    total_drops,
                    drop_reasons.iter().take(3).map(|(r, c)| format!("{} ({})", r, c)).collect::<Vec<_>>().join(", ")),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show dataplane drop".to_string(),
            });
        }

        info!("[CliParser] Parsed DP drops: total={}, critical_categories={}", total_drops, critical_drops.len());
    }

    /// Parse IKE SA status (show ike sa / show vpn ike-sa)
    fn parse_ike_sa(&self, content: &[String], data: &mut CliParsedData) {
        let mut total_sas = 0;
        let mut down_tunnels: Vec<String> = Vec::new();
        let mut init_tunnels: Vec<String> = Vec::new();
        let mut phase1_failures: Vec<String> = Vec::new();

        for line in content {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with("---") ||
               trimmed.to_lowercase().starts_with("gateway") ||
               trimmed.to_lowercase().starts_with("name") {
                continue;
            }

            // Check for "no IKE SA found" message
            if trimmed.to_lowercase().contains("no ike sa") ||
               trimmed.to_lowercase().contains("no ipsec sa") {
                // This may or may not be an issue depending on config
                continue;
            }

            // Parse SA entries - format varies by PAN-OS version
            // Common: "tunnel_name    peer_ip    state    ..."
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() >= 3 {
                let name = parts[0];
                let state_lower = trimmed.to_lowercase();

                total_sas += 1;

                // Check for problematic states
                if state_lower.contains("down") || state_lower.contains("disconnected") {
                    down_tunnels.push(name.to_string());
                } else if state_lower.contains("init") || state_lower.contains("connecting") {
                    init_tunnels.push(name.to_string());
                } else if state_lower.contains("fail") || state_lower.contains("error") ||
                          state_lower.contains("mismatch") || state_lower.contains("timeout") {
                    phase1_failures.push(name.to_string());
                }
            }
        }

        // Report Phase 1 failures (most critical)
        if !phase1_failures.is_empty() {
            data.system_issues.push(CliSystemIssue {
                severity: "critical".to_string(),
                category: "vpn".to_string(),
                title: "IKE Phase 1 Failures".to_string(),
                description: format!("{} VPN tunnel(s) have IKE Phase 1 failures: {}. Check peer configuration, pre-shared keys, and crypto settings.",
                    phase1_failures.len(),
                    phase1_failures.iter().take(5).cloned().collect::<Vec<_>>().join(", ")),
                count: phase1_failures.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show ike sa".to_string(),
            });
        }

        // Report down tunnels
        if !down_tunnels.is_empty() {
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "vpn".to_string(),
                title: "IKE SA Down".to_string(),
                description: format!("{} VPN tunnel(s) have IKE SA down: {}. Tunnels may be on-demand or peer unreachable.",
                    down_tunnels.len(),
                    down_tunnels.iter().take(5).cloned().collect::<Vec<_>>().join(", ")),
                count: down_tunnels.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show ike sa".to_string(),
            });
        }

        // Report stuck in init
        if !init_tunnels.is_empty() {
            data.system_issues.push(CliSystemIssue {
                severity: "medium".to_string(),
                category: "vpn".to_string(),
                title: "IKE SA Initializing".to_string(),
                description: format!("{} VPN tunnel(s) stuck in initialization: {}. May indicate connectivity or negotiation issues.",
                    init_tunnels.len(),
                    init_tunnels.iter().take(5).cloned().collect::<Vec<_>>().join(", ")),
                count: init_tunnels.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show ike sa".to_string(),
            });
        }

        info!("[CliParser] Parsed IKE SA: total={}, down={}, init={}, failures={}",
            total_sas, down_tunnels.len(), init_tunnels.len(), phase1_failures.len());
    }

    /// Parse QoS interface statistics (show qos interface)
    fn parse_qos_stats(&self, content: &[String], data: &mut CliParsedData) {
        let mut interfaces_with_drops: Vec<(String, u64)> = Vec::new();
        let mut current_interface = String::new();
        let mut total_qos_drops: u64 = 0;

        for line in content {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }

            // Detect interface section
            if trimmed.to_lowercase().starts_with("interface") ||
               (trimmed.contains("ethernet") && !trimmed.contains("drop")) {
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if parts.len() >= 2 {
                    current_interface = parts.last().unwrap_or(&"unknown").to_string();
                }
            }

            // Look for drop counters
            let lower = trimmed.to_lowercase();
            if lower.contains("drop") || lower.contains("exceed") || lower.contains("tail") {
                // Try to extract drop count
                if let Some(count) = self.extract_counter_value(trimmed) {
                    if count > 0 {
                        total_qos_drops += count;
                        if count > 1000 && !current_interface.is_empty() {
                            interfaces_with_drops.push((current_interface.clone(), count));
                        }
                    }
                }
            }
        }

        if total_qos_drops > 10000 {
            let severity = if total_qos_drops > 100000 { "high" } else { "medium" };
            let interface_details = if !interfaces_with_drops.is_empty() {
                format!(" Affected interfaces: {}", interfaces_with_drops.iter()
                    .take(5)
                    .map(|(i, c)| format!("{} ({})", i, c))
                    .collect::<Vec<_>>().join(", "))
            } else {
                String::new()
            };

            data.system_issues.push(CliSystemIssue {
                severity: severity.to_string(),
                category: "qos".to_string(),
                title: "QoS Queue Drops".to_string(),
                description: format!("QoS queues have {} total dropped packets.{} Consider adjusting QoS policies or increasing bandwidth.",
                    total_qos_drops, interface_details),
                count: interfaces_with_drops.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show qos interface".to_string(),
            });
        }

        info!("[CliParser] Parsed QoS stats: total_drops={}, interfaces_affected={}",
            total_qos_drops, interfaces_with_drops.len());
    }

    /// Helper to extract counter value from a line
    fn extract_counter_value(&self, line: &str) -> Option<u64> {
        // Try to find a number in the line
        for part in line.split_whitespace().rev() {
            // Remove commas and try to parse
            let cleaned = part.replace(",", "").replace(":", "");
            if let Ok(val) = cleaned.parse::<u64>() {
                return Some(val);
            }
        }
        None
    }

    /// Parse authentication server status (RADIUS/TACACS/LDAP)
    fn parse_auth_server_status(&self, content: &[String], data: &mut CliParsedData) {
        let mut unreachable_servers: Vec<(String, String)> = Vec::new(); // (type, server)
        let mut auth_failures: Vec<(String, String)> = Vec::new();
        let mut timeout_servers: Vec<(String, String)> = Vec::new();
        let mut current_type = "authentication".to_string();

        for line in content {
            let trimmed = line.trim();
            let lower = trimmed.to_lowercase();

            // Detect server type section
            if lower.contains("radius") {
                current_type = "RADIUS".to_string();
            } else if lower.contains("tacacs") {
                current_type = "TACACS+".to_string();
            } else if lower.contains("ldap") {
                current_type = "LDAP".to_string();
            }

            // Check for connectivity issues
            if lower.contains("unreachable") || lower.contains("not reachable") ||
               lower.contains("connection refused") || lower.contains("no route") {
                // Extract server name/IP if possible
                let server = self.extract_server_name(trimmed);
                unreachable_servers.push((current_type.clone(), server));
            }

            // Check for authentication failures
            if lower.contains("authentication failed") || lower.contains("auth fail") ||
               lower.contains("access reject") || lower.contains("invalid credential") {
                let server = self.extract_server_name(trimmed);
                auth_failures.push((current_type.clone(), server));
            }

            // Check for timeouts
            if lower.contains("timeout") || lower.contains("timed out") ||
               lower.contains("no response") {
                let server = self.extract_server_name(trimmed);
                timeout_servers.push((current_type.clone(), server));
            }

            // Check for down/offline status
            if lower.contains("down") || lower.contains("offline") ||
               (lower.contains("status") && lower.contains("fail")) {
                let server = self.extract_server_name(trimmed);
                unreachable_servers.push((current_type.clone(), server));
            }
        }

        // Report unreachable servers
        if !unreachable_servers.is_empty() {
            let details: Vec<String> = unreachable_servers.iter()
                .map(|(t, s)| format!("{}: {}", t, s))
                .collect();

            data.system_issues.push(CliSystemIssue {
                severity: "critical".to_string(),
                category: "authentication".to_string(),
                title: "Authentication Servers Unreachable".to_string(),
                description: format!("{} authentication server(s) unreachable: {}. User authentication may fail.",
                    unreachable_servers.len(), details.join(", ")),
                count: unreachable_servers.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show authentication".to_string(),
            });
        }

        // Report timeout issues
        if !timeout_servers.is_empty() {
            let details: Vec<String> = timeout_servers.iter()
                .map(|(t, s)| format!("{}: {}", t, s))
                .collect();

            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "authentication".to_string(),
                title: "Authentication Server Timeouts".to_string(),
                description: format!("{} authentication server(s) timing out: {}. Check network connectivity and server load.",
                    timeout_servers.len(), details.join(", ")),
                count: timeout_servers.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show authentication".to_string(),
            });
        }

        // Report auth failures (may be config issue)
        if !auth_failures.is_empty() {
            let details: Vec<String> = auth_failures.iter()
                .map(|(t, s)| format!("{}: {}", t, s))
                .collect();

            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "authentication".to_string(),
                title: "Authentication Failures".to_string(),
                description: format!("{} authentication failure(s) detected: {}. Verify shared secrets and credentials.",
                    auth_failures.len(), details.join(", ")),
                count: auth_failures.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show authentication".to_string(),
            });
        }

        info!("[CliParser] Parsed auth status: unreachable={}, timeouts={}, failures={}",
            unreachable_servers.len(), timeout_servers.len(), auth_failures.len());
    }

    /// Helper to extract server name/IP from a line
    fn extract_server_name(&self, line: &str) -> String {
        // Try to find IP address or hostname
        let ip_regex = Regex::new(r"\b(\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3})\b").ok();
        if let Some(ref re) = ip_regex {
            if let Some(caps) = re.captures(line) {
                return caps.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
            }
        }

        // Try to find hostname pattern
        let host_regex = Regex::new(r"server[:\s]+([^\s,]+)").ok();
        if let Some(ref re) = host_regex {
            if let Some(caps) = re.captures(&line.to_lowercase()) {
                return caps.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
            }
        }

        "unknown".to_string()
    }

    /// Parse WildFire status (show wildfire)
    fn parse_wildfire_status(&self, content: &[String], data: &mut CliParsedData) {
        let mut connection_issues = false;
        let mut submission_failures: u64 = 0;
        let mut pending_samples: u64 = 0;
        let mut cloud_unreachable = false;
        let mut license_issue = false;
        let mut last_successful: Option<String> = None;

        for line in content {
            let trimmed = line.trim();
            let lower = trimmed.to_lowercase();

            // Check connection status
            if lower.contains("connection") && (lower.contains("fail") || lower.contains("error") || lower.contains("down")) {
                connection_issues = true;
            }

            // Check cloud reachability
            if lower.contains("cloud") && (lower.contains("unreachable") || lower.contains("not reachable") || lower.contains("timeout")) {
                cloud_unreachable = true;
            }

            // Check for license issues
            if lower.contains("license") && (lower.contains("invalid") || lower.contains("expired") || lower.contains("not found")) {
                license_issue = true;
            }

            // Parse submission statistics
            if lower.contains("submission") && lower.contains("fail") {
                if let Some(count) = self.extract_counter_value(trimmed) {
                    submission_failures = count;
                }
            }

            // Parse pending/queued samples
            if lower.contains("pending") || lower.contains("queued") || lower.contains("waiting") {
                if let Some(count) = self.extract_counter_value(trimmed) {
                    pending_samples = count;
                }
            }

            // Parse last successful submission time
            if lower.contains("last") && (lower.contains("success") || lower.contains("submit")) {
                // Try to extract timestamp
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if parts.len() >= 2 {
                    last_successful = Some(parts[parts.len()-2..].join(" "));
                }
            }
        }

        // Report cloud unreachable (most critical)
        if cloud_unreachable {
            data.system_issues.push(CliSystemIssue {
                severity: "critical".to_string(),
                category: "wildfire".to_string(),
                title: "WildFire Cloud Unreachable".to_string(),
                description: "Cannot reach WildFire cloud service. Zero-day malware detection is not functioning. Check internet connectivity and firewall policy.".to_string(),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show wildfire".to_string(),
            });
        }

        // Report license issues
        if license_issue {
            data.system_issues.push(CliSystemIssue {
                severity: "critical".to_string(),
                category: "wildfire".to_string(),
                title: "WildFire License Issue".to_string(),
                description: "WildFire license is invalid, expired, or not found. Malware analysis is disabled.".to_string(),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show wildfire".to_string(),
            });
        }

        // Report connection issues
        if connection_issues && !cloud_unreachable {
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "wildfire".to_string(),
                title: "WildFire Connection Issues".to_string(),
                description: "WildFire is experiencing connection problems. Sample submission may be delayed or failing.".to_string(),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show wildfire".to_string(),
            });
        }

        // Report high submission failures
        if submission_failures > 100 {
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "wildfire".to_string(),
                title: "WildFire Submission Failures".to_string(),
                description: format!("{} sample submissions have failed. Check WildFire connectivity and configuration.", submission_failures),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show wildfire".to_string(),
            });
        }

        // Report large pending queue
        if pending_samples > 1000 {
            let severity = if pending_samples > 10000 { "high" } else { "medium" };
            data.system_issues.push(CliSystemIssue {
                severity: severity.to_string(),
                category: "wildfire".to_string(),
                title: "WildFire Queue Backlog".to_string(),
                description: format!("{} samples pending submission to WildFire. Analysis may be significantly delayed.", pending_samples),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show wildfire".to_string(),
            });
        }

        info!("[CliParser] Parsed WildFire: connection_issues={}, cloud_unreachable={}, failures={}, pending={}",
            connection_issues, cloud_unreachable, submission_failures, pending_samples);
    }

    /// Parse memory breakdown (show memory / show system memory)
    fn parse_memory_breakdown(&self, content: &[String], data: &mut CliParsedData) {
        let mut total_memory: u64 = 0;
        let mut used_memory: u64 = 0;
        let mut free_memory: u64 = 0;
        let mut swap_used: u64 = 0;
        let mut swap_total: u64 = 0;
        let mut high_consumers: Vec<(String, u64)> = Vec::new();
        let mut memory_pressure = false;

        for line in content {
            let trimmed = line.trim();
            let lower = trimmed.to_lowercase();

            // Parse total memory
            if lower.contains("total") && (lower.contains("mem") || lower.contains("memory")) {
                if let Some(val) = self.extract_memory_value(trimmed) {
                    total_memory = val;
                }
            }

            // Parse used memory
            if lower.contains("used") && !lower.contains("swap") {
                if let Some(val) = self.extract_memory_value(trimmed) {
                    used_memory = val;
                }
            }

            // Parse free memory
            if lower.contains("free") && !lower.contains("swap") {
                if let Some(val) = self.extract_memory_value(trimmed) {
                    free_memory = val;
                }
            }

            // Parse swap usage
            if lower.contains("swap") {
                if lower.contains("total") {
                    if let Some(val) = self.extract_memory_value(trimmed) {
                        swap_total = val;
                    }
                } else if lower.contains("used") {
                    if let Some(val) = self.extract_memory_value(trimmed) {
                        swap_used = val;
                    }
                }
            }

            // Check for memory pressure indicators
            if lower.contains("pressure") || lower.contains("oom") ||
               lower.contains("out of memory") || lower.contains("memory exhausted") {
                memory_pressure = true;
            }

            // Parse per-process memory (if available)
            // Format: "process_name    RSS    VSZ    ..."
            if !lower.contains("mem") && !lower.contains("swap") && !lower.contains("total") {
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if parts.len() >= 3 {
                    // Try to parse memory values
                    if let Ok(mem_val) = parts[1].replace(",", "").parse::<u64>() {
                        if mem_val > 100_000 { // > 100MB
                            high_consumers.push((parts[0].to_string(), mem_val));
                        }
                    }
                }
            }
        }

        // Calculate memory usage percentage if we have total
        let usage_percent = if total_memory > 0 && used_memory > 0 {
            (used_memory as f64 / total_memory as f64) * 100.0
        } else {
            0.0
        };

        // Report memory pressure
        if memory_pressure {
            data.system_issues.push(CliSystemIssue {
                severity: "critical".to_string(),
                category: "memory".to_string(),
                title: "Memory Pressure Detected".to_string(),
                description: "System is experiencing memory pressure or OOM conditions. Performance degradation or instability may occur.".to_string(),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show memory".to_string(),
            });
        }

        // Report high memory usage
        if usage_percent > 90.0 {
            let top_consumers = if !high_consumers.is_empty() {
                format!(" Top consumers: {}", high_consumers.iter()
                    .take(3)
                    .map(|(p, m)| format!("{} ({}MB)", p, m / 1024))
                    .collect::<Vec<_>>().join(", "))
            } else {
                String::new()
            };

            data.system_issues.push(CliSystemIssue {
                severity: "critical".to_string(),
                category: "memory".to_string(),
                title: "Critical Memory Usage".to_string(),
                description: format!("Memory usage is at {:.1}% ({} / {} KB).{} System may become unstable.",
                    usage_percent, used_memory, total_memory, top_consumers),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show memory".to_string(),
            });
        } else if usage_percent > 80.0 {
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "memory".to_string(),
                title: "High Memory Usage".to_string(),
                description: format!("Memory usage is at {:.1}% ({} / {} KB). Monitor closely and consider freeing resources.",
                    usage_percent, used_memory, total_memory),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show memory".to_string(),
            });
        }

        // Report swap usage
        if swap_total > 0 && swap_used > 0 {
            let swap_percent = (swap_used as f64 / swap_total as f64) * 100.0;
            if swap_percent > 50.0 {
                let severity = if swap_percent > 80.0 { "high" } else { "medium" };
                data.system_issues.push(CliSystemIssue {
                    severity: severity.to_string(),
                    category: "memory".to_string(),
                    title: "High Swap Usage".to_string(),
                    description: format!("Swap usage is at {:.1}% ({} / {} KB). System may experience performance issues.",
                        swap_percent, swap_used, swap_total),
                    count: 1,
                    first_seen: None,
                    last_seen: None,
                    source: "show memory".to_string(),
                });
            }
        }

        info!("[CliParser] Parsed memory: usage={:.1}%, swap_used={}, pressure={}",
            usage_percent, swap_used, memory_pressure);
    }

    /// Helper to extract memory value (handles KB, MB, GB suffixes)
    fn extract_memory_value(&self, line: &str) -> Option<u64> {
        let re = Regex::new(r"(\d[\d,]*)\s*(KB|MB|GB|K|M|G)?").ok()?;

        if let Some(caps) = re.captures(line) {
            let value_str = caps.get(1)?.as_str().replace(",", "");
            let value: u64 = value_str.parse().ok()?;

            let suffix = caps.get(2).map(|m| m.as_str().to_uppercase()).unwrap_or_default();

            let multiplier = match suffix.as_str() {
                "GB" | "G" => 1024 * 1024,
                "MB" | "M" => 1024,
                "KB" | "K" | "" => 1,
                _ => 1,
            };

            return Some(value * multiplier);
        }
        None
    }

    // ═══════════════════════════════════════════════════════════════════════════════
    // ADDITIONAL PARSING METHODS - Routing, Processes, Interfaces, User-ID, NTP, etc.
    // ═══════════════════════════════════════════════════════════════════════════════

    /// Parse routing protocol status (BGP/OSPF)
    fn parse_routing_protocols(&self, content: &[String], data: &mut CliParsedData) {
        let mut bgp_down_peers: Vec<String> = Vec::new();
        let mut bgp_idle_peers: Vec<String> = Vec::new();
        let mut ospf_down_neighbors: Vec<String> = Vec::new();
        let mut ospf_stuck_states: Vec<String> = Vec::new();
        let mut current_protocol = String::new();

        for line in content {
            let trimmed = line.trim();
            let lower = trimmed.to_lowercase();

            // Detect protocol section
            if lower.contains("bgp") {
                current_protocol = "BGP".to_string();
            } else if lower.contains("ospf") {
                current_protocol = "OSPF".to_string();
            }

            // Skip headers
            if trimmed.is_empty() || lower.starts_with("neighbor") ||
               lower.starts_with("peer") || trimmed.starts_with("---") {
                continue;
            }

            // Parse BGP peer status
            if current_protocol == "BGP" {
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if parts.len() >= 3 {
                    // Try to find IP address (peer identifier)
                    let peer_ip = parts.iter()
                        .find(|p| p.contains('.') && p.chars().filter(|c| *c == '.').count() == 3)
                        .unwrap_or(&parts[0]);

                    if lower.contains("idle") || lower.contains("active") {
                        bgp_idle_peers.push(peer_ip.to_string());
                    } else if lower.contains("down") || lower.contains("disconnect") {
                        bgp_down_peers.push(peer_ip.to_string());
                    }
                }
            }

            // Parse OSPF neighbor status
            if current_protocol == "OSPF" {
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if parts.len() >= 2 {
                    let neighbor = parts[0];

                    if lower.contains("down") || lower.contains("deleted") {
                        ospf_down_neighbors.push(neighbor.to_string());
                    } else if lower.contains("init") || lower.contains("2-way") ||
                              lower.contains("exstart") || lower.contains("exchange") {
                        // Stuck in non-full state
                        ospf_stuck_states.push(format!("{} ({})", neighbor,
                            if lower.contains("init") { "Init" }
                            else if lower.contains("2-way") { "2-Way" }
                            else if lower.contains("exstart") { "ExStart" }
                            else { "Exchange" }));
                    }
                }
            }
        }

        // Report BGP issues
        if !bgp_down_peers.is_empty() {
            data.system_issues.push(CliSystemIssue {
                severity: "critical".to_string(),
                category: "routing".to_string(),
                title: "BGP Peers Down".to_string(),
                description: format!("{} BGP peer(s) are down: {}. Check connectivity and BGP configuration.",
                    bgp_down_peers.len(),
                    bgp_down_peers.iter().take(5).cloned().collect::<Vec<_>>().join(", ")),
                count: bgp_down_peers.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show bgp summary".to_string(),
            });
        }

        if !bgp_idle_peers.is_empty() {
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "routing".to_string(),
                title: "BGP Peers Idle/Active".to_string(),
                description: format!("{} BGP peer(s) in Idle/Active state: {}. Session not established.",
                    bgp_idle_peers.len(),
                    bgp_idle_peers.iter().take(5).cloned().collect::<Vec<_>>().join(", ")),
                count: bgp_idle_peers.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show bgp summary".to_string(),
            });
        }

        // Report OSPF issues
        if !ospf_down_neighbors.is_empty() {
            data.system_issues.push(CliSystemIssue {
                severity: "critical".to_string(),
                category: "routing".to_string(),
                title: "OSPF Neighbors Down".to_string(),
                description: format!("{} OSPF neighbor(s) are down: {}. Check interface and OSPF configuration.",
                    ospf_down_neighbors.len(),
                    ospf_down_neighbors.iter().take(5).cloned().collect::<Vec<_>>().join(", ")),
                count: ospf_down_neighbors.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show ospf neighbor".to_string(),
            });
        }

        if !ospf_stuck_states.is_empty() {
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "routing".to_string(),
                title: "OSPF Neighbors Stuck".to_string(),
                description: format!("{} OSPF neighbor(s) stuck in non-Full state: {}. Check MTU, authentication, or network type mismatch.",
                    ospf_stuck_states.len(),
                    ospf_stuck_states.iter().take(5).cloned().collect::<Vec<_>>().join(", ")),
                count: ospf_stuck_states.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show ospf neighbor".to_string(),
            });
        }

        info!("[CliParser] Parsed routing: BGP down={}, idle={}, OSPF down={}, stuck={}",
            bgp_down_peers.len(), bgp_idle_peers.len(), ospf_down_neighbors.len(), ospf_stuck_states.len());
    }

    /// Parse process statistics (show processes / show processes top)
    fn parse_process_stats(&self, content: &[String], data: &mut CliParsedData) {
        let mut high_cpu_processes: Vec<(String, f64)> = Vec::new();
        let mut high_mem_processes: Vec<(String, u64)> = Vec::new();
        let mut zombie_processes: Vec<String> = Vec::new();

        for line in content {
            let trimmed = line.trim();
            let lower = trimmed.to_lowercase();

            // Skip headers
            if trimmed.is_empty() || lower.starts_with("pid") ||
               lower.starts_with("user") || lower.contains("command") ||
               trimmed.starts_with("---") || lower.starts_with("top") {
                continue;
            }

            // Check for zombie processes
            if lower.contains("zombie") || lower.contains("<defunct>") || lower.contains(" z ") {
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if !parts.is_empty() {
                    zombie_processes.push(parts.last().unwrap_or(&"unknown").to_string());
                }
                continue;
            }

            // Parse process stats - format varies
            // Common: "PID USER PR NI VIRT RES SHR S %CPU %MEM TIME+ COMMAND"
            // Or: "process_name cpu% mem%"
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() >= 4 {
                // Try to find CPU and memory percentages
                for (i, part) in parts.iter().enumerate() {
                    let cleaned = part.replace("%", "");
                    if let Ok(val) = cleaned.parse::<f64>() {
                        // High CPU (> 80%)
                        if val > 80.0 && val <= 100.0 && i > 0 {
                            let process_name = parts.last().unwrap_or(&"unknown");
                            if !high_cpu_processes.iter().any(|(p, _)| p == *process_name) {
                                high_cpu_processes.push((process_name.to_string(), val));
                            }
                        }
                    }
                }

                // Check memory (RES column typically in KB)
                if parts.len() >= 6 {
                    let mem_str = parts[5].replace(",", "");
                    if let Ok(mem_kb) = mem_str.parse::<u64>() {
                        // High memory (> 1GB)
                        if mem_kb > 1_000_000 {
                            let process_name = parts.last().unwrap_or(&"unknown");
                            high_mem_processes.push((process_name.to_string(), mem_kb));
                        }
                    }
                }
            }
        }

        // Report high CPU processes
        if !high_cpu_processes.is_empty() {
            let details: Vec<String> = high_cpu_processes.iter()
                .take(5)
                .map(|(p, c)| format!("{} ({:.1}%)", p, c))
                .collect();

            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "performance".to_string(),
                title: "High CPU Processes".to_string(),
                description: format!("{} process(es) consuming high CPU: {}. May cause performance degradation.",
                    high_cpu_processes.len(), details.join(", ")),
                count: high_cpu_processes.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show processes".to_string(),
            });
        }

        // Report zombie processes
        if !zombie_processes.is_empty() {
            data.system_issues.push(CliSystemIssue {
                severity: "medium".to_string(),
                category: "system".to_string(),
                title: "Zombie Processes".to_string(),
                description: format!("{} zombie process(es) detected: {}. May indicate process management issues.",
                    zombie_processes.len(),
                    zombie_processes.iter().take(5).cloned().collect::<Vec<_>>().join(", ")),
                count: zombie_processes.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show processes".to_string(),
            });
        }

        info!("[CliParser] Parsed processes: high_cpu={}, high_mem={}, zombies={}",
            high_cpu_processes.len(), high_mem_processes.len(), zombie_processes.len());
    }

    /// Parse interface counters (show counter interface)
    fn parse_interface_counters(&self, content: &[String], data: &mut CliParsedData) {
        let mut interfaces_with_errors: Vec<(String, String, u64)> = Vec::new(); // (interface, error_type, count)
        let mut current_interface = String::new();

        // Error types to look for
        let error_patterns = [
            ("crc", "CRC Errors"),
            ("input error", "Input Errors"),
            ("output error", "Output Errors"),
            ("collision", "Collisions"),
            ("drop", "Drops"),
            ("overrun", "Overruns"),
            ("underrun", "Underruns"),
            ("frame", "Frame Errors"),
            ("carrier", "Carrier Errors"),
            ("fifo", "FIFO Errors"),
        ];

        for line in content {
            let trimmed = line.trim();
            let lower = trimmed.to_lowercase();

            // Detect interface section
            if lower.starts_with("ethernet") || lower.starts_with("ae") ||
               lower.starts_with("loopback") || lower.starts_with("tunnel") ||
               lower.starts_with("vlan") {
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                current_interface = parts[0].to_string();
                continue;
            }

            if current_interface.is_empty() {
                continue;
            }

            // Check for error counters
            for (pattern, error_name) in &error_patterns {
                if lower.contains(pattern) {
                    if let Some(count) = self.extract_counter_value(trimmed) {
                        if count > 0 {
                            interfaces_with_errors.push((
                                current_interface.clone(),
                                error_name.to_string(),
                                count
                            ));
                        }
                    }
                }
            }
        }

        // Group errors by interface
        let mut interface_error_summary: std::collections::HashMap<String, Vec<(String, u64)>> =
            std::collections::HashMap::new();

        for (iface, error_type, count) in &interfaces_with_errors {
            interface_error_summary
                .entry(iface.clone())
                .or_insert_with(Vec::new)
                .push((error_type.clone(), *count));
        }

        // Report interfaces with significant errors
        let critical_interfaces: Vec<_> = interface_error_summary.iter()
            .filter(|(_, errors)| errors.iter().any(|(_, c)| *c > 1000))
            .collect();

        if !critical_interfaces.is_empty() {
            let details: Vec<String> = critical_interfaces.iter()
                .take(5)
                .map(|(iface, errors)| {
                    let error_summary: Vec<String> = errors.iter()
                        .filter(|(_, c)| *c > 100)
                        .take(3)
                        .map(|(t, c)| format!("{}: {}", t, c))
                        .collect();
                    format!("{} ({})", iface, error_summary.join(", "))
                })
                .collect();

            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "interface".to_string(),
                title: "Interface Errors Detected".to_string(),
                description: format!("{} interface(s) with significant errors: {}. Check cables, transceivers, and connected devices.",
                    critical_interfaces.len(), details.join("; ")),
                count: critical_interfaces.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show counter interface".to_string(),
            });
        }

        info!("[CliParser] Parsed interface counters: {} interfaces with errors",
            interface_error_summary.len());
    }

    /// Parse User-ID agent status
    fn parse_userid_agent_status(&self, content: &[String], data: &mut CliParsedData) {
        let mut disconnected_agents: Vec<String> = Vec::new();
        let mut sync_failed_agents: Vec<String> = Vec::new();
        let mut timeout_agents: Vec<String> = Vec::new();

        for line in content {
            let trimmed = line.trim();
            let lower = trimmed.to_lowercase();

            // Skip headers
            if trimmed.is_empty() || lower.starts_with("name") ||
               lower.starts_with("agent") || trimmed.starts_with("---") {
                continue;
            }

            // Parse agent entries
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() >= 2 {
                let agent_name = parts[0];

                // Check for disconnected status
                if lower.contains("disconnect") || lower.contains("not connected") ||
                   lower.contains("down") || lower.contains("offline") {
                    disconnected_agents.push(agent_name.to_string());
                }

                // Check for sync failures
                if lower.contains("sync fail") || lower.contains("synchronization error") ||
                   lower.contains("sync error") {
                    sync_failed_agents.push(agent_name.to_string());
                }

                // Check for timeouts
                if lower.contains("timeout") || lower.contains("timed out") {
                    timeout_agents.push(agent_name.to_string());
                }
            }
        }

        // Report disconnected agents
        if !disconnected_agents.is_empty() {
            data.system_issues.push(CliSystemIssue {
                severity: "critical".to_string(),
                category: "user_id".to_string(),
                title: "User-ID Agents Disconnected".to_string(),
                description: format!("{} User-ID agent(s) disconnected: {}. User-to-IP mapping may be incomplete.",
                    disconnected_agents.len(),
                    disconnected_agents.iter().take(5).cloned().collect::<Vec<_>>().join(", ")),
                count: disconnected_agents.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show user-id-agent".to_string(),
            });
        }

        // Report sync failures
        if !sync_failed_agents.is_empty() {
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "user_id".to_string(),
                title: "User-ID Sync Failures".to_string(),
                description: format!("{} User-ID agent(s) have sync failures: {}. Check agent connectivity and credentials.",
                    sync_failed_agents.len(),
                    sync_failed_agents.iter().take(5).cloned().collect::<Vec<_>>().join(", ")),
                count: sync_failed_agents.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show user-id-agent".to_string(),
            });
        }

        info!("[CliParser] Parsed User-ID agents: disconnected={}, sync_failed={}",
            disconnected_agents.len(), sync_failed_agents.len());
    }

    /// Parse NTP status
    fn parse_ntp_status(&self, content: &[String], data: &mut CliParsedData) {
        let mut ntp_unreachable: Vec<String> = Vec::new();
        let mut ntp_not_synced = false;
        let mut clock_offset_high = false;
        let mut no_ntp_configured = true;

        for line in content {
            let trimmed = line.trim();
            let lower = trimmed.to_lowercase();

            // Skip empty lines
            if trimmed.is_empty() {
                continue;
            }

            // Check if NTP is configured
            if lower.contains("server") || lower.contains("peer") || lower.contains("ntp") {
                no_ntp_configured = false;
            }

            // Check for unreachable servers
            if lower.contains("unreachable") || lower.contains("not reachable") ||
               lower.contains("timeout") || lower.contains("no response") {
                // Try to extract server address
                let server = self.extract_server_name(trimmed);
                if server != "unknown" {
                    ntp_unreachable.push(server);
                } else {
                    ntp_unreachable.push("NTP server".to_string());
                }
            }

            // Check sync status
            if lower.contains("unsynchronized") || lower.contains("not synchronized") ||
               lower.contains("sync_alarm") || lower.contains("no sync") {
                ntp_not_synced = true;
            }

            // Check clock offset
            if lower.contains("offset") || lower.contains("drift") {
                // Try to parse offset value (in ms or seconds)
                if let Some(offset) = self.extract_offset_value(trimmed) {
                    // Offset > 1000ms (1 second) is concerning
                    if offset.abs() > 1000.0 {
                        clock_offset_high = true;
                    }
                }
            }
        }

        // Report NTP issues
        if no_ntp_configured {
            // Only report if we're sure NTP isn't configured
            // Some outputs might just be empty
        }

        if !ntp_unreachable.is_empty() {
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "ntp".to_string(),
                title: "NTP Servers Unreachable".to_string(),
                description: format!("{} NTP server(s) unreachable: {}. Time synchronization may fail.",
                    ntp_unreachable.len(),
                    ntp_unreachable.iter().take(3).cloned().collect::<Vec<_>>().join(", ")),
                count: ntp_unreachable.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show ntp".to_string(),
            });
        }

        if ntp_not_synced {
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "ntp".to_string(),
                title: "NTP Not Synchronized".to_string(),
                description: "System clock is not synchronized with NTP. This can affect certificate validation, logs, and security features.".to_string(),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show ntp".to_string(),
            });
        }

        if clock_offset_high {
            data.system_issues.push(CliSystemIssue {
                severity: "medium".to_string(),
                category: "ntp".to_string(),
                title: "High Clock Offset".to_string(),
                description: "System clock has significant offset from NTP server. May affect time-sensitive operations.".to_string(),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show ntp".to_string(),
            });
        }

        info!("[CliParser] Parsed NTP: unreachable={}, synced={}, offset_high={}",
            ntp_unreachable.len(), !ntp_not_synced, clock_offset_high);
    }

    /// Helper to extract offset value from NTP output
    fn extract_offset_value(&self, line: &str) -> Option<f64> {
        let re = Regex::new(r"[-+]?(\d+\.?\d*)\s*(ms|sec|s)?").ok()?;
        if let Some(caps) = re.captures(line) {
            let value: f64 = caps.get(1)?.as_str().parse().ok()?;
            let unit = caps.get(2).map(|m| m.as_str()).unwrap_or("ms");

            // Convert to milliseconds
            let ms = match unit {
                "sec" | "s" => value * 1000.0,
                _ => value,
            };
            return Some(ms);
        }
        None
    }

    /// Parse ARP table for issues
    fn parse_arp_table(&self, content: &[String], data: &mut CliParsedData) {
        let mut incomplete_entries: Vec<String> = Vec::new();
        let mut total_entries = 0;
        let mut duplicate_ips: std::collections::HashMap<String, Vec<String>> = std::collections::HashMap::new();

        for line in content {
            let trimmed = line.trim();
            let lower = trimmed.to_lowercase();

            // Skip headers
            if trimmed.is_empty() || lower.starts_with("address") ||
               lower.starts_with("ip") || trimmed.starts_with("---") {
                continue;
            }

            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() >= 2 {
                total_entries += 1;

                // Check for incomplete entries
                if lower.contains("incomplete") || lower.contains("failed") ||
                   parts.iter().any(|p| *p == "(incomplete)") {
                    incomplete_entries.push(parts[0].to_string());
                }

                // Track IP to MAC mappings for duplicate detection
                if parts.len() >= 3 {
                    let ip = parts[0];
                    let mac = parts[1];
                    duplicate_ips.entry(ip.to_string())
                        .or_insert_with(Vec::new)
                        .push(mac.to_string());
                }
            }
        }

        // Find duplicate IPs (same IP, different MACs)
        let duplicates: Vec<_> = duplicate_ips.iter()
            .filter(|(_, macs)| {
                let unique: std::collections::HashSet<_> = macs.iter().collect();
                unique.len() > 1
            })
            .collect();

        // Report incomplete ARP entries
        if incomplete_entries.len() > 5 {
            data.system_issues.push(CliSystemIssue {
                severity: "medium".to_string(),
                category: "network".to_string(),
                title: "Incomplete ARP Entries".to_string(),
                description: format!("{} incomplete ARP entries detected. May indicate network connectivity issues or hosts that are down.",
                    incomplete_entries.len()),
                count: incomplete_entries.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show arp".to_string(),
            });
        }

        // Report duplicate IP/MAC issues (potential ARP spoofing or misconfiguration)
        if !duplicates.is_empty() {
            let details: Vec<String> = duplicates.iter()
                .take(3)
                .map(|(ip, _)| ip.to_string())
                .collect();

            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "security".to_string(),
                title: "Duplicate IP Addresses".to_string(),
                description: format!("{} IP address(es) have multiple MAC addresses: {}. May indicate ARP spoofing or IP conflict.",
                    duplicates.len(), details.join(", ")),
                count: duplicates.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show arp".to_string(),
            });
        }

        // Check for ARP table exhaustion (rough estimate)
        if total_entries > 50000 {
            data.system_issues.push(CliSystemIssue {
                severity: "medium".to_string(),
                category: "network".to_string(),
                title: "Large ARP Table".to_string(),
                description: format!("ARP table has {} entries. May approach system limits on some platforms.", total_entries),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show arp".to_string(),
            });
        }

        info!("[CliParser] Parsed ARP: total={}, incomplete={}, duplicates={}",
            total_entries, incomplete_entries.len(), duplicates.len());
    }

    /// Parse Panorama connection status
    fn parse_panorama_status(&self, content: &[String], data: &mut CliParsedData) {
        let mut panorama_disconnected = false;
        let mut sync_failed = false;
        let mut config_out_of_sync = false;
        let mut panorama_server: Option<String> = None;

        for line in content {
            let trimmed = line.trim();
            let lower = trimmed.to_lowercase();

            // Extract Panorama server address
            if lower.contains("panorama server") || lower.contains("panorama ip") {
                panorama_server = Some(self.extract_server_name(trimmed));
            }

            // Check connection status
            if lower.contains("not connected") || lower.contains("disconnected") ||
               lower.contains("connection failed") || lower.contains("unreachable") {
                panorama_disconnected = true;
            }

            // Check sync status
            if lower.contains("sync failed") || lower.contains("synchronization failed") ||
               lower.contains("sync error") {
                sync_failed = true;
            }

            // Check config sync
            if lower.contains("config out of sync") || lower.contains("configuration mismatch") ||
               lower.contains("pending changes") {
                config_out_of_sync = true;
            }

            // Also check for connected status to override
            if lower.contains("connected") && !lower.contains("not connected") &&
               !lower.contains("disconnected") {
                panorama_disconnected = false;
            }
        }

        // Report Panorama disconnection
        if panorama_disconnected {
            let server_info = panorama_server.as_ref()
                .map(|s| format!(" ({})", s))
                .unwrap_or_default();

            data.system_issues.push(CliSystemIssue {
                severity: "critical".to_string(),
                category: "management".to_string(),
                title: "Panorama Disconnected".to_string(),
                description: format!("Firewall is not connected to Panorama{}. Centralized management and policy updates are unavailable.", server_info),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show panorama-status".to_string(),
            });
        }

        // Report sync failures
        if sync_failed {
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "management".to_string(),
                title: "Panorama Sync Failed".to_string(),
                description: "Configuration synchronization with Panorama has failed. Local configuration may differ from Panorama.".to_string(),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show panorama-status".to_string(),
            });
        }

        // Report config out of sync
        if config_out_of_sync {
            data.system_issues.push(CliSystemIssue {
                severity: "medium".to_string(),
                category: "management".to_string(),
                title: "Panorama Config Out of Sync".to_string(),
                description: "Local configuration is out of sync with Panorama. Push configuration from Panorama to resolve.".to_string(),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show panorama-status".to_string(),
            });
        }

        info!("[CliParser] Parsed Panorama: disconnected={}, sync_failed={}, out_of_sync={}",
            panorama_disconnected, sync_failed, config_out_of_sync);
    }

    /// Parse log forwarding status
    fn parse_log_forwarding(&self, content: &[String], data: &mut CliParsedData) {
        let mut failed_destinations: Vec<String> = Vec::new();
        let mut queue_full: Vec<String> = Vec::new();
        let mut connection_errors: Vec<String> = Vec::new();

        for line in content {
            let trimmed = line.trim();
            let lower = trimmed.to_lowercase();

            // Skip headers
            if trimmed.is_empty() || trimmed.starts_with("---") {
                continue;
            }

            // Try to extract destination name/IP
            let dest = self.extract_server_name(trimmed);

            // Check for failures
            if lower.contains("failed") || lower.contains("error") || lower.contains("down") {
                if !failed_destinations.contains(&dest) {
                    failed_destinations.push(dest.clone());
                }
            }

            // Check for queue issues
            if lower.contains("queue full") || lower.contains("buffer full") ||
               lower.contains("dropping") || lower.contains("overflow") {
                if !queue_full.contains(&dest) {
                    queue_full.push(dest.clone());
                }
            }

            // Check for connection errors
            if lower.contains("connection refused") || lower.contains("unreachable") ||
               lower.contains("timeout") || lower.contains("not reachable") {
                if !connection_errors.contains(&dest) {
                    connection_errors.push(dest.clone());
                }
            }
        }

        // Report failed destinations
        if !failed_destinations.is_empty() {
            data.system_issues.push(CliSystemIssue {
                severity: "critical".to_string(),
                category: "logging".to_string(),
                title: "Log Forwarding Failed".to_string(),
                description: format!("{} log destination(s) failing: {}. Logs may not be reaching SIEM/syslog servers.",
                    failed_destinations.len(),
                    failed_destinations.iter().take(5).cloned().collect::<Vec<_>>().join(", ")),
                count: failed_destinations.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show log-forwarding".to_string(),
            });
        }

        // Report queue issues
        if !queue_full.is_empty() {
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "logging".to_string(),
                title: "Log Queue Full".to_string(),
                description: format!("{} log destination(s) have full queues: {}. Logs may be dropped.",
                    queue_full.len(),
                    queue_full.iter().take(5).cloned().collect::<Vec<_>>().join(", ")),
                count: queue_full.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show log-forwarding".to_string(),
            });
        }

        // Report connection errors
        if !connection_errors.is_empty() && failed_destinations.is_empty() {
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "logging".to_string(),
                title: "Log Destination Unreachable".to_string(),
                description: format!("{} log destination(s) unreachable: {}. Check network connectivity.",
                    connection_errors.len(),
                    connection_errors.iter().take(5).cloned().collect::<Vec<_>>().join(", ")),
                count: connection_errors.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show log-forwarding".to_string(),
            });
        }

        info!("[CliParser] Parsed log forwarding: failed={}, queue_full={}, conn_errors={}",
            failed_destinations.len(), queue_full.len(), connection_errors.len());
    }

    /// Parse DNS proxy status
    fn parse_dns_proxy(&self, content: &[String], data: &mut CliParsedData) {
        let mut dns_failures: u64 = 0;
        let mut cache_issues = false;
        let mut upstream_failures: Vec<String> = Vec::new();

        for line in content {
            let trimmed = line.trim();
            let lower = trimmed.to_lowercase();

            // Check for resolution failures
            if lower.contains("resolution fail") || lower.contains("lookup fail") ||
               lower.contains("query fail") {
                if let Some(count) = self.extract_counter_value(trimmed) {
                    dns_failures += count;
                } else {
                    dns_failures += 1;
                }
            }

            // Check cache issues
            if lower.contains("cache error") || lower.contains("cache full") ||
               lower.contains("cache corrupt") {
                cache_issues = true;
            }

            // Check upstream server issues
            if lower.contains("upstream") || lower.contains("server") {
                if lower.contains("fail") || lower.contains("timeout") ||
                   lower.contains("unreachable") || lower.contains("error") {
                    let server = self.extract_server_name(trimmed);
                    if !upstream_failures.contains(&server) {
                        upstream_failures.push(server);
                    }
                }
            }
        }

        // Report high DNS failures
        if dns_failures > 100 {
            let severity = if dns_failures > 1000 { "high" } else { "medium" };
            data.system_issues.push(CliSystemIssue {
                severity: severity.to_string(),
                category: "dns".to_string(),
                title: "DNS Resolution Failures".to_string(),
                description: format!("{} DNS resolution failures detected. Users may experience connectivity issues.", dns_failures),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show dns-proxy".to_string(),
            });
        }

        // Report upstream failures
        if !upstream_failures.is_empty() {
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "dns".to_string(),
                title: "DNS Upstream Server Issues".to_string(),
                description: format!("{} upstream DNS server(s) experiencing issues: {}. DNS resolution may be slow or failing.",
                    upstream_failures.len(),
                    upstream_failures.iter().take(3).cloned().collect::<Vec<_>>().join(", ")),
                count: upstream_failures.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show dns-proxy".to_string(),
            });
        }

        // Report cache issues
        if cache_issues {
            data.system_issues.push(CliSystemIssue {
                severity: "medium".to_string(),
                category: "dns".to_string(),
                title: "DNS Cache Issues".to_string(),
                description: "DNS proxy cache is experiencing issues. May affect DNS performance.".to_string(),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show dns-proxy".to_string(),
            });
        }

        info!("[CliParser] Parsed DNS proxy: failures={}, upstream_issues={}, cache_issues={}",
            dns_failures, upstream_failures.len(), cache_issues);
    }

    /// Parse decryption statistics
    fn parse_decryption_stats(&self, content: &[String], data: &mut CliParsedData) {
        let mut decryption_failures: u64 = 0;
        let mut unsupported_ciphers: u64 = 0;
        let mut cert_errors: u64 = 0;
        let mut resource_exhaustion = false;

        for line in content {
            let trimmed = line.trim();
            let lower = trimmed.to_lowercase();

            // Check for decryption failures
            if lower.contains("decrypt") && (lower.contains("fail") || lower.contains("error")) {
                if let Some(count) = self.extract_counter_value(trimmed) {
                    decryption_failures += count;
                }
            }

            // Check for unsupported ciphers
            if lower.contains("unsupported cipher") || lower.contains("cipher mismatch") ||
               lower.contains("unknown cipher") {
                if let Some(count) = self.extract_counter_value(trimmed) {
                    unsupported_ciphers += count;
                }
            }

            // Check for certificate errors
            if lower.contains("cert") && (lower.contains("error") || lower.contains("fail") ||
               lower.contains("invalid") || lower.contains("expired")) {
                if let Some(count) = self.extract_counter_value(trimmed) {
                    cert_errors += count;
                }
            }

            // Check for resource exhaustion
            if lower.contains("resource") && (lower.contains("exhaust") || lower.contains("limit")) {
                resource_exhaustion = true;
            }

            // Check for session limits
            if lower.contains("session limit") || lower.contains("max session") {
                resource_exhaustion = true;
            }
        }

        // Report decryption failures
        if decryption_failures > 1000 {
            let severity = if decryption_failures > 10000 { "high" } else { "medium" };
            data.system_issues.push(CliSystemIssue {
                severity: severity.to_string(),
                category: "decryption".to_string(),
                title: "SSL Decryption Failures".to_string(),
                description: format!("{} SSL decryption failures. Some encrypted traffic may not be inspected.",
                    decryption_failures),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show decryption".to_string(),
            });
        }

        // Report unsupported ciphers
        if unsupported_ciphers > 100 {
            data.system_issues.push(CliSystemIssue {
                severity: "medium".to_string(),
                category: "decryption".to_string(),
                title: "Unsupported SSL Ciphers".to_string(),
                description: format!("{} sessions using unsupported ciphers. Consider updating decryption profile.",
                    unsupported_ciphers),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show decryption".to_string(),
            });
        }

        // Report certificate errors
        if cert_errors > 100 {
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "decryption".to_string(),
                title: "SSL Certificate Errors".to_string(),
                description: format!("{} SSL certificate errors during decryption. Check certificate configuration.",
                    cert_errors),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show decryption".to_string(),
            });
        }

        // Report resource exhaustion
        if resource_exhaustion {
            data.system_issues.push(CliSystemIssue {
                severity: "critical".to_string(),
                category: "decryption".to_string(),
                title: "Decryption Resource Exhaustion".to_string(),
                description: "SSL decryption is hitting resource limits. Some traffic may bypass decryption.".to_string(),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show decryption".to_string(),
            });
        }

        info!("[CliParser] Parsed decryption: failures={}, unsupported={}, cert_errors={}, resource_exhausted={}",
            decryption_failures, unsupported_ciphers, cert_errors, resource_exhaustion);
    }

    /// Parse threat statistics
    fn parse_threat_stats(&self, content: &[String], data: &mut CliParsedData) {
        let mut threats_blocked: u64 = 0;
        let mut threats_detected: u64 = 0;
        let mut high_severity_threats: u64 = 0;
        let mut threat_categories: std::collections::HashMap<String, u64> = std::collections::HashMap::new();

        for line in content {
            let trimmed = line.trim();
            let lower = trimmed.to_lowercase();

            // Skip headers
            if trimmed.is_empty() || trimmed.starts_with("---") {
                continue;
            }

            // Parse blocked threats
            if lower.contains("blocked") || lower.contains("denied") || lower.contains("dropped") {
                if let Some(count) = self.extract_counter_value(trimmed) {
                    threats_blocked += count;
                }
            }

            // Parse detected threats
            if lower.contains("detected") || lower.contains("identified") {
                if let Some(count) = self.extract_counter_value(trimmed) {
                    threats_detected += count;
                }
            }

            // Parse high severity threats
            if lower.contains("critical") || lower.contains("high") {
                if let Some(count) = self.extract_counter_value(trimmed) {
                    high_severity_threats += count;
                }
            }

            // Try to categorize threats
            let categories = ["virus", "spyware", "vulnerability", "exploit", "malware",
                           "phishing", "command-and-control", "c2", "botnet"];
            for cat in &categories {
                if lower.contains(cat) {
                    if let Some(count) = self.extract_counter_value(trimmed) {
                        *threat_categories.entry(cat.to_string()).or_insert(0) += count;
                    }
                }
            }
        }

        // Report high volume of high-severity threats
        if high_severity_threats > 100 {
            let category_summary: Vec<String> = threat_categories.iter()
                .filter(|(_, c)| **c > 10)
                .map(|(cat, count)| format!("{}: {}", cat, count))
                .collect();

            let details = if !category_summary.is_empty() {
                format!(" Categories: {}", category_summary.join(", "))
            } else {
                String::new()
            };

            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "threat".to_string(),
                title: "High Volume of Threats".to_string(),
                description: format!("{} high-severity threats detected.{} Review threat logs for details.",
                    high_severity_threats, details),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show threat".to_string(),
            });
        }

        // Report C2/botnet activity specifically
        let c2_count = threat_categories.get("command-and-control").unwrap_or(&0) +
                       threat_categories.get("c2").unwrap_or(&0) +
                       threat_categories.get("botnet").unwrap_or(&0);

        if c2_count > 10 {
            data.system_issues.push(CliSystemIssue {
                severity: "critical".to_string(),
                category: "threat".to_string(),
                title: "Command & Control Activity".to_string(),
                description: format!("{} C2/botnet communications detected. Hosts may be compromised.", c2_count),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show threat".to_string(),
            });
        }

        info!("[CliParser] Parsed threats: blocked={}, detected={}, high_severity={}",
            threats_blocked, threats_detected, high_severity_threats);
    }

    // ═══════════════════════════════════════════════════════════════════════════════
    // FINAL BATCH - EDL, NAT, URL, DHCP, SD-WAN, Clock, Commit History
    // ═══════════════════════════════════════════════════════════════════════════════

    /// Parse External Dynamic List (EDL) status
    fn parse_edl_status(&self, content: &[String], data: &mut CliParsedData) {
        let mut stale_lists: Vec<String> = Vec::new();
        let mut failed_lists: Vec<String> = Vec::new();
        let mut current_list = String::new();

        for line in content {
            let trimmed = line.trim();
            let lower = trimmed.to_lowercase();

            // Detect list name
            if lower.starts_with("name:") || lower.starts_with("list:") {
                let parts: Vec<&str> = trimmed.splitn(2, ':').collect();
                if parts.len() >= 2 {
                    current_list = parts[1].trim().to_string();
                }
            }

            // Check for failed refresh
            if lower.contains("failed") || lower.contains("error") ||
               lower.contains("unreachable") || lower.contains("timeout") {
                if !current_list.is_empty() && !failed_lists.contains(&current_list) {
                    failed_lists.push(current_list.clone());
                }
            }

            // Check for stale data (last refresh too old)
            if lower.contains("last") && (lower.contains("refresh") || lower.contains("update")) {
                // Try to detect if refresh is old (more than 24 hours)
                if lower.contains("day") || lower.contains("week") || lower.contains("never") {
                    if !current_list.is_empty() && !stale_lists.contains(&current_list) {
                        stale_lists.push(current_list.clone());
                    }
                }
            }

            // Check for invalid/empty lists
            if lower.contains("empty") || lower.contains("invalid") || lower.contains("0 entries") {
                if !current_list.is_empty() && !failed_lists.contains(&current_list) {
                    failed_lists.push(current_list.clone());
                }
            }
        }

        // Report failed EDLs
        if !failed_lists.is_empty() {
            data.system_issues.push(CliSystemIssue {
                severity: "critical".to_string(),
                category: "edl".to_string(),
                title: "EDL Refresh Failures".to_string(),
                description: format!("{} External Dynamic List(s) failed to refresh: {}. Security policies using these lists may not be effective.",
                    failed_lists.len(),
                    failed_lists.iter().take(5).cloned().collect::<Vec<_>>().join(", ")),
                count: failed_lists.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show external-list".to_string(),
            });
        }

        // Report stale EDLs
        if !stale_lists.is_empty() {
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "edl".to_string(),
                title: "Stale External Lists".to_string(),
                description: format!("{} External Dynamic List(s) have stale data: {}. Lists may not reflect current threat intelligence.",
                    stale_lists.len(),
                    stale_lists.iter().take(5).cloned().collect::<Vec<_>>().join(", ")),
                count: stale_lists.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show external-list".to_string(),
            });
        }

        info!("[CliParser] Parsed EDL: failed={}, stale={}", failed_lists.len(), stale_lists.len());
    }

    /// Parse NAT pool status and session meter for NAT exhaustion
    fn parse_nat_pool_status(&self, content: &[String], data: &mut CliParsedData) {
        let mut nat_exhaustion = false;
        let mut high_utilization_pools: Vec<(String, u32)> = Vec::new();
        let mut current_pool = String::new();

        for line in content {
            let trimmed = line.trim();
            let lower = trimmed.to_lowercase();

            // Detect pool name
            if lower.contains("pool") && (lower.contains("name") || lower.contains(":")) {
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                for (i, part) in parts.iter().enumerate() {
                    if part.to_lowercase() == "pool" && i + 1 < parts.len() {
                        current_pool = parts[i + 1].to_string();
                        break;
                    }
                }
            }

            // Check for exhaustion indicators
            if lower.contains("exhaust") || lower.contains("no available") ||
               lower.contains("pool full") || lower.contains("allocation fail") {
                nat_exhaustion = true;
            }

            // Check utilization percentage
            if lower.contains("utilization") || lower.contains("usage") || lower.contains("used") {
                if let Some(percent) = self.extract_percentage(trimmed) {
                    if percent > 80 {
                        let pool_name = if current_pool.is_empty() { "default".to_string() } else { current_pool.clone() };
                        high_utilization_pools.push((pool_name, percent));
                    }
                }
            }

            // Check session meter for NAT session limits
            if lower.contains("nat session") || lower.contains("snat session") {
                if let Some(percent) = self.extract_percentage(trimmed) {
                    if percent > 90 {
                        nat_exhaustion = true;
                    } else if percent > 80 {
                        high_utilization_pools.push(("NAT Sessions".to_string(), percent));
                    }
                }
            }
        }

        // Report NAT exhaustion
        if nat_exhaustion {
            data.system_issues.push(CliSystemIssue {
                severity: "critical".to_string(),
                category: "nat".to_string(),
                title: "NAT Pool Exhaustion".to_string(),
                description: "NAT pool is exhausted or has no available addresses. New connections may fail.".to_string(),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show nat pool".to_string(),
            });
        }

        // Report high utilization
        if !high_utilization_pools.is_empty() && !nat_exhaustion {
            let details: Vec<String> = high_utilization_pools.iter()
                .take(5)
                .map(|(p, u)| format!("{} ({}%)", p, u))
                .collect();

            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "nat".to_string(),
                title: "High NAT Pool Utilization".to_string(),
                description: format!("NAT pool(s) with high utilization: {}. Monitor for potential exhaustion.",
                    details.join(", ")),
                count: high_utilization_pools.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show nat pool".to_string(),
            });
        }

        info!("[CliParser] Parsed NAT: exhaustion={}, high_util_pools={}", nat_exhaustion, high_utilization_pools.len());
    }

    /// Helper to extract percentage value from text
    fn extract_percentage(&self, line: &str) -> Option<u32> {
        let re = Regex::new(r"(\d{1,3})\s*%").ok()?;
        if let Some(caps) = re.captures(line) {
            return caps.get(1)?.as_str().parse().ok();
        }
        None
    }

    /// Parse URL filtering statistics
    fn parse_url_filtering_stats(&self, content: &[String], data: &mut CliParsedData) {
        let mut cloud_lookup_failures: u64 = 0;
        let mut cloud_unreachable = false;
        let mut cache_issues = false;
        let mut high_block_rate = false;
        let mut total_lookups: u64 = 0;
        let mut blocked_count: u64 = 0;

        for line in content {
            let trimmed = line.trim();
            let lower = trimmed.to_lowercase();

            // Check cloud connectivity
            if lower.contains("cloud") && (lower.contains("unreachable") || lower.contains("fail") ||
               lower.contains("timeout") || lower.contains("error")) {
                cloud_unreachable = true;
            }

            // Parse lookup failures
            if lower.contains("lookup") && lower.contains("fail") {
                if let Some(count) = self.extract_counter_value(trimmed) {
                    cloud_lookup_failures += count;
                }
            }

            // Check cache status
            if lower.contains("cache") && (lower.contains("fail") || lower.contains("error") ||
               lower.contains("corrupt")) {
                cache_issues = true;
            }

            // Parse total lookups and blocks for rate calculation
            if lower.contains("total") && lower.contains("lookup") {
                if let Some(count) = self.extract_counter_value(trimmed) {
                    total_lookups = count;
                }
            }

            if lower.contains("blocked") || lower.contains("denied") {
                if let Some(count) = self.extract_counter_value(trimmed) {
                    blocked_count += count;
                }
            }
        }

        // Calculate block rate
        if total_lookups > 1000 && blocked_count > 0 {
            let block_rate = (blocked_count as f64 / total_lookups as f64) * 100.0;
            if block_rate > 50.0 {
                high_block_rate = true;
            }
        }

        // Report cloud unreachable
        if cloud_unreachable {
            data.system_issues.push(CliSystemIssue {
                severity: "critical".to_string(),
                category: "url_filtering".to_string(),
                title: "URL Filtering Cloud Unreachable".to_string(),
                description: "Cannot reach URL filtering cloud service. URL categorization may fall back to local cache only.".to_string(),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show url-filtering".to_string(),
            });
        }

        // Report high lookup failures
        if cloud_lookup_failures > 1000 {
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "url_filtering".to_string(),
                title: "URL Lookup Failures".to_string(),
                description: format!("{} URL cloud lookup failures. Some URLs may not be properly categorized.", cloud_lookup_failures),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show url-filtering".to_string(),
            });
        }

        // Report high block rate (might indicate misconfiguration)
        if high_block_rate {
            data.system_issues.push(CliSystemIssue {
                severity: "medium".to_string(),
                category: "url_filtering".to_string(),
                title: "High URL Block Rate".to_string(),
                description: format!("Over 50% of URLs are being blocked ({} of {}). Review URL filtering policy for over-blocking.",
                    blocked_count, total_lookups),
                count: 1,
                first_seen: None,
                last_seen: None,
                source: "show url-filtering".to_string(),
            });
        }

        info!("[CliParser] Parsed URL filtering: cloud_fail={}, lookup_failures={}", cloud_unreachable, cloud_lookup_failures);
    }

    /// Parse DHCP server status
    fn parse_dhcp_status(&self, content: &[String], data: &mut CliParsedData) {
        let mut exhausted_pools: Vec<String> = Vec::new();
        let mut high_utilization_pools: Vec<(String, u32)> = Vec::new();
        let mut current_pool = String::new();
        let mut lease_failures: u64 = 0;

        for line in content {
            let trimmed = line.trim();
            let lower = trimmed.to_lowercase();

            // Detect pool/subnet
            if lower.contains("pool") || lower.contains("subnet") || lower.contains("scope") {
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if parts.len() >= 2 {
                    current_pool = parts.last().unwrap_or(&"unknown").to_string();
                }
            }

            // Check for exhaustion
            if lower.contains("exhaust") || lower.contains("no available") ||
               lower.contains("pool empty") || lower.contains("0 available") {
                if !current_pool.is_empty() {
                    exhausted_pools.push(current_pool.clone());
                }
            }

            // Check utilization
            if lower.contains("utilization") || lower.contains("used") {
                if let Some(percent) = self.extract_percentage(trimmed) {
                    if percent > 90 {
                        exhausted_pools.push(current_pool.clone());
                    } else if percent > 80 {
                        high_utilization_pools.push((current_pool.clone(), percent));
                    }
                }
            }

            // Check for lease failures
            if lower.contains("lease") && lower.contains("fail") {
                if let Some(count) = self.extract_counter_value(trimmed) {
                    lease_failures += count;
                }
            }
        }

        // Report exhausted pools
        if !exhausted_pools.is_empty() {
            data.system_issues.push(CliSystemIssue {
                severity: "critical".to_string(),
                category: "dhcp".to_string(),
                title: "DHCP Pool Exhausted".to_string(),
                description: format!("{} DHCP pool(s) exhausted: {}. New clients cannot obtain IP addresses.",
                    exhausted_pools.len(),
                    exhausted_pools.iter().take(5).cloned().collect::<Vec<_>>().join(", ")),
                count: exhausted_pools.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show dhcp server".to_string(),
            });
        }

        // Report high utilization
        if !high_utilization_pools.is_empty() {
            let details: Vec<String> = high_utilization_pools.iter()
                .map(|(p, u)| format!("{} ({}%)", p, u))
                .collect();

            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "dhcp".to_string(),
                title: "High DHCP Pool Utilization".to_string(),
                description: format!("DHCP pool(s) with high utilization: {}. May run out of addresses soon.",
                    details.join(", ")),
                count: high_utilization_pools.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show dhcp server".to_string(),
            });
        }

        info!("[CliParser] Parsed DHCP: exhausted={}, high_util={}", exhausted_pools.len(), high_utilization_pools.len());
    }

    /// Parse SD-WAN status
    fn parse_sdwan_status(&self, content: &[String], data: &mut CliParsedData) {
        let mut down_links: Vec<String> = Vec::new();
        let mut degraded_links: Vec<(String, String)> = Vec::new(); // (link, reason)
        let mut path_failures: Vec<String> = Vec::new();

        for line in content {
            let trimmed = line.trim();
            let lower = trimmed.to_lowercase();

            // Skip headers
            if trimmed.is_empty() || trimmed.starts_with("---") {
                continue;
            }

            // Detect link/path name
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            let link_name = if !parts.is_empty() { parts[0].to_string() } else { continue };

            // Check for down links
            if lower.contains("down") || lower.contains("offline") || lower.contains("unreachable") {
                if !down_links.contains(&link_name) {
                    down_links.push(link_name.clone());
                }
            }

            // Check for degraded links (high latency, packet loss, jitter)
            if lower.contains("degrad") {
                degraded_links.push((link_name.clone(), "degraded".to_string()));
            } else if lower.contains("latency") {
                // Check for high latency (> 100ms)
                if let Some(latency) = self.extract_counter_value(trimmed) {
                    if latency > 100 {
                        degraded_links.push((link_name.clone(), format!("latency {}ms", latency)));
                    }
                }
            } else if lower.contains("loss") {
                // Check for packet loss (> 1%)
                if let Some(loss) = self.extract_percentage(trimmed) {
                    if loss > 1 {
                        degraded_links.push((link_name.clone(), format!("{}% loss", loss)));
                    }
                }
            }

            // Check for path selection failures
            if lower.contains("path") && (lower.contains("fail") || lower.contains("error")) {
                path_failures.push(link_name);
            }
        }

        // Report down links
        if !down_links.is_empty() {
            data.system_issues.push(CliSystemIssue {
                severity: "critical".to_string(),
                category: "sdwan".to_string(),
                title: "SD-WAN Links Down".to_string(),
                description: format!("{} SD-WAN link(s) are down: {}. Traffic may be using suboptimal paths.",
                    down_links.len(),
                    down_links.iter().take(5).cloned().collect::<Vec<_>>().join(", ")),
                count: down_links.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show sdwan".to_string(),
            });
        }

        // Report degraded links
        if !degraded_links.is_empty() {
            let details: Vec<String> = degraded_links.iter()
                .take(5)
                .map(|(l, r)| format!("{} ({})", l, r))
                .collect();

            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "sdwan".to_string(),
                title: "SD-WAN Links Degraded".to_string(),
                description: format!("{} SD-WAN link(s) experiencing issues: {}.",
                    degraded_links.len(), details.join(", ")),
                count: degraded_links.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "show sdwan".to_string(),
            });
        }

        info!("[CliParser] Parsed SD-WAN: down={}, degraded={}", down_links.len(), degraded_links.len());
    }

    /// Parse clock status for time sync issues
    fn parse_clock_status(&self, content: &[String], data: &mut CliParsedData) {
        use chrono::{NaiveDateTime, Utc};

        for line in content {
            let trimmed = line.trim();

            // Try to parse the clock time
            // Format: "Thu Jan 13 15:30:45 PST 2026" or similar
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() >= 5 {
                // Try to extract year
                if let Some(year_str) = parts.iter().find(|p| p.len() == 4 && p.chars().all(|c| c.is_ascii_digit())) {
                    if let Ok(year) = year_str.parse::<i32>() {
                        let current_year = Utc::now().date_naive().year();

                        // Check if year is way off
                        if (year - current_year).abs() > 1 {
                            data.system_issues.push(CliSystemIssue {
                                severity: "critical".to_string(),
                                category: "time".to_string(),
                                title: "System Clock Year Incorrect".to_string(),
                                description: format!("System clock shows year {} but current year is {}. This will cause certificate validation failures and log timestamp issues.",
                                    year, current_year),
                                count: 1,
                                first_seen: None,
                                last_seen: None,
                                source: "show clock".to_string(),
                            });
                            return;
                        }
                    }
                }
            }

            // Check for explicit time sync warnings
            let lower = trimmed.to_lowercase();
            if lower.contains("unsync") || lower.contains("not set") || lower.contains("invalid") {
                data.system_issues.push(CliSystemIssue {
                    severity: "high".to_string(),
                    category: "time".to_string(),
                    title: "System Clock Not Set".to_string(),
                    description: "System clock is not properly set or synchronized. This affects logs, certificates, and time-based policies.".to_string(),
                    count: 1,
                    first_seen: None,
                    last_seen: None,
                    source: "show clock".to_string(),
                });
            }
        }
    }

    /// Parse commit history and job status
    fn parse_commit_history(&self, content: &[String], data: &mut CliParsedData) {
        let mut failed_commits: Vec<String> = Vec::new();
        let mut pending_commits = 0;
        let mut recent_failures = 0;

        for line in content {
            let trimmed = line.trim();
            let lower = trimmed.to_lowercase();

            // Skip headers
            if trimmed.is_empty() || trimmed.starts_with("---") ||
               lower.starts_with("job") || lower.starts_with("id") {
                continue;
            }

            // Check for failed commits
            if lower.contains("fail") || lower.contains("error") || lower.contains("abort") {
                recent_failures += 1;

                // Try to extract commit description
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if parts.len() >= 3 {
                    let commit_info = parts[..3.min(parts.len())].join(" ");
                    failed_commits.push(commit_info);
                }
            }

            // Check for pending/queued commits
            if lower.contains("pending") || lower.contains("queued") || lower.contains("running") {
                pending_commits += 1;
            }
        }

        // Report failed commits
        if recent_failures > 0 {
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "config".to_string(),
                title: "Failed Commits Detected".to_string(),
                description: format!("{} failed commit(s) in history. Most recent: {}. Review commit logs for errors.",
                    recent_failures,
                    failed_commits.iter().take(3).cloned().collect::<Vec<_>>().join(", ")),
                count: recent_failures as u32,
                first_seen: None,
                last_seen: None,
                source: "show config audit".to_string(),
            });
        }

        // Report pending commits
        if pending_commits > 5 {
            data.system_issues.push(CliSystemIssue {
                severity: "medium".to_string(),
                category: "config".to_string(),
                title: "Multiple Pending Commits".to_string(),
                description: format!("{} commits are pending or running. May indicate commit queue backup.", pending_commits),
                count: pending_commits as u32,
                first_seen: None,
                last_seen: None,
                source: "show jobs all".to_string(),
            });
        }

        info!("[CliParser] Parsed commits: failed={}, pending={}", recent_failures, pending_commits);
    }

    /// Parse panrepo logs for software update history
    pub fn parse_panrepo_logs(&self, log_paths: &[String], data: &mut CliParsedData) {
        let mut failed_updates: Vec<String> = Vec::new();
        let mut pending_updates: Vec<String> = Vec::new();
        let mut update_errors: Vec<String> = Vec::new();

        for log_path in log_paths {
            let content = match std::fs::read_to_string(log_path) {
                Ok(c) => c,
                Err(_) => continue,
            };

            for line in content.lines() {
                let trimmed = line.trim();
                let lower = trimmed.to_lowercase();

                // Check for update failures
                if lower.contains("update") || lower.contains("upgrade") || lower.contains("install") {
                    if lower.contains("fail") || lower.contains("error") || lower.contains("abort") {
                        // Extract package/version info
                        let parts: Vec<&str> = trimmed.split_whitespace().collect();
                        let info = if parts.len() > 3 {
                            parts[..4.min(parts.len())].join(" ")
                        } else {
                            trimmed.chars().take(60).collect()
                        };

                        if !failed_updates.iter().any(|f| f.contains(&info)) {
                            failed_updates.push(info);
                        }
                    }
                }

                // Check for download errors
                if lower.contains("download") && (lower.contains("fail") || lower.contains("error") ||
                   lower.contains("timeout")) {
                    update_errors.push("Download failure".to_string());
                }

                // Check for signature/verification errors
                if lower.contains("signature") && (lower.contains("fail") || lower.contains("invalid")) {
                    update_errors.push("Signature verification failed".to_string());
                }

                // Check for pending updates
                if lower.contains("pending") && (lower.contains("update") || lower.contains("install")) {
                    let parts: Vec<&str> = trimmed.split_whitespace().collect();
                    if parts.len() > 2 {
                        pending_updates.push(parts[..3.min(parts.len())].join(" "));
                    }
                }

                // Check for disk space issues during update
                if lower.contains("disk") && (lower.contains("full") || lower.contains("space") ||
                   lower.contains("insufficient")) {
                    update_errors.push("Insufficient disk space for updates".to_string());
                }
            }
        }

        // Report failed updates
        if !failed_updates.is_empty() {
            data.system_issues.push(CliSystemIssue {
                severity: "high".to_string(),
                category: "software".to_string(),
                title: "Software Update Failures".to_string(),
                description: format!("{} software update(s) failed: {}. System may be missing security patches.",
                    failed_updates.len(),
                    failed_updates.iter().take(3).cloned().collect::<Vec<_>>().join("; ")),
                count: failed_updates.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "panrepo logs".to_string(),
            });
        }

        // Report update errors
        if !update_errors.is_empty() {
            // Deduplicate
            let unique_errors: std::collections::HashSet<_> = update_errors.iter().collect();

            data.system_issues.push(CliSystemIssue {
                severity: "medium".to_string(),
                category: "software".to_string(),
                title: "Software Update Errors".to_string(),
                description: format!("Update process errors detected: {}. Check connectivity and disk space.",
                    unique_errors.iter().take(3).map(|s| s.as_str()).collect::<Vec<_>>().join(", ")),
                count: unique_errors.len() as u32,
                first_seen: None,
                last_seen: None,
                source: "panrepo logs".to_string(),
            });
        }

        info!("[CliParser] Parsed panrepo logs: failed_updates={}, errors={}",
            failed_updates.len(), update_errors.len());
    }

    /// Parse traffic logs (show log traffic)
    /// Format varies but typically: Time Src Dst Port App Action Rule Bytes
    fn parse_traffic_logs(&self, content: &[String], data: &mut CliParsedData) {
        // Limit to most recent entries
        let max_entries = 500;
        let mut entry_count = 0;

        // Track for ACC data generation
        let mut app_counts: HashMap<String, (u64, u64)> = HashMap::new(); // (sessions, bytes)
        let mut dest_counts: HashMap<String, (u64, u64)> = HashMap::new();
        let mut source_counts: HashMap<String, (u64, u64)> = HashMap::new();
        let mut rule_counts: HashMap<String, (u64, u64)> = HashMap::new();

        for line in content {
            if entry_count >= max_entries {
                break;
            }

            let trimmed = line.trim();

            // Skip headers and separators
            if trimmed.is_empty() ||
               trimmed.starts_with("Time") ||
               trimmed.starts_with("===") ||
               trimmed.starts_with("----") ||
               trimmed.len() < 30 {
                continue;
            }

            // Traffic log format (CSV-like):
            // 2026/01/13 14:40:35,10.1.1.100,8.8.8.8,53,dns-base,allow,dns-rule,1024
            // Or tab/space separated with more fields
            let parts: Vec<&str> = if trimmed.contains(',') {
                trimmed.split(',').collect()
            } else {
                trimmed.split_whitespace().collect()
            };

            if parts.len() >= 6 {
                let timestamp = parts.get(0).unwrap_or(&"").to_string();
                let source_str = parts.get(1).unwrap_or(&"").to_string();
                let dest_str = parts.get(2).unwrap_or(&"").to_string();
                let port_str = parts.get(3).unwrap_or(&"0");
                let application = parts.get(4).unwrap_or(&"unknown").to_string();
                let action = parts.get(5).unwrap_or(&"allow").to_lowercase();
                let rule = parts.get(6).unwrap_or(&"").to_string();
                let bytes_str = parts.get(7).unwrap_or(&"0");

                // Parse source IP:port
                let (source_ip, source_port) = if source_str.contains(':') {
                    let sp: Vec<&str> = source_str.split(':').collect();
                    (sp[0].to_string(), sp.get(1).and_then(|p| p.parse().ok()).unwrap_or(0))
                } else {
                    (source_str.clone(), 0)
                };

                // Parse dest IP:port
                let (dest_ip, dest_port) = if dest_str.contains(':') {
                    let dp: Vec<&str> = dest_str.split(':').collect();
                    (dp[0].to_string(), dp.get(1).and_then(|p| p.parse().ok()).unwrap_or(port_str.parse().unwrap_or(0)))
                } else {
                    (dest_str.clone(), port_str.parse().unwrap_or(0))
                };

                let bytes: u64 = bytes_str.replace(",", "").parse().unwrap_or(0);

                data.traffic_logs.push(TrafficLogEntry {
                    timestamp,
                    source_ip: source_ip.clone(),
                    source_port,
                    dest_ip: dest_ip.clone(),
                    dest_port,
                    application: application.clone(),
                    action: action.clone(),
                    rule: rule.clone(),
                    bytes,
                    packets: 0,
                    session_id: None,
                    zone_from: None,
                    zone_to: None,
                });

                // Update ACC tracking
                if !application.is_empty() && application != "unknown" {
                    let entry = app_counts.entry(application).or_insert((0, 0));
                    entry.0 += 1;
                    entry.1 += bytes;
                }

                if !dest_ip.is_empty() && dest_ip != "any" {
                    let entry = dest_counts.entry(dest_ip).or_insert((0, 0));
                    entry.0 += 1;
                    entry.1 += bytes;
                }

                if !source_ip.is_empty() && source_ip != "any" {
                    let entry = source_counts.entry(source_ip).or_insert((0, 0));
                    entry.0 += 1;
                    entry.1 += bytes;
                }

                if !rule.is_empty() {
                    let entry = rule_counts.entry(rule).or_insert((0, 0));
                    entry.0 += 1;
                    entry.1 += bytes;
                }

                entry_count += 1;
            }
        }

        // Build ACC data from traffic logs
        self.build_acc_data_from_counts(&mut data.acc_data, app_counts, dest_counts, source_counts, rule_counts);

        info!("[CliParser] Parsed {} traffic log entries", entry_count);
    }

    /// Parse session all output to build ACC data
    /// Format: ID  App  State  Type  Src  Dst  Bytes  ...
    fn parse_session_all(&self, content: &[String], data: &mut CliParsedData) {
        let mut session_count = 0;

        // Track for ACC data generation
        let mut app_counts: HashMap<String, (u64, u64)> = HashMap::new();
        let mut dest_counts: HashMap<String, (u64, u64)> = HashMap::new();
        let mut source_counts: HashMap<String, (u64, u64)> = HashMap::new();
        let mut user_counts: HashMap<String, (u64, u64)> = HashMap::new();

        for line in content {
            let trimmed = line.trim();

            // Skip headers and separators
            if trimmed.is_empty() ||
               trimmed.starts_with("ID") ||
               trimmed.starts_with("Session ID") ||
               trimmed.starts_with("===") ||
               trimmed.starts_with("----") ||
               trimmed.starts_with("Number of") ||
               trimmed.len() < 20 {
                continue;
            }

            let parts: Vec<&str> = trimmed.split_whitespace().collect();

            // Session table format varies by PAN-OS version
            // Typical: ID Application State Type Src[Nat] Dst[Nat] Port User ...
            if parts.len() >= 5 {
                // Try to identify session lines (start with numeric ID)
                if let Some(first) = parts.get(0) {
                    if !first.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
                        continue;
                    }
                }

                let application = parts.get(1).unwrap_or(&"unknown").to_string();

                // Find source and destination (look for IP-like patterns)
                let mut source_ip = String::new();
                let mut dest_ip = String::new();
                let mut bytes: u64 = 0;
                let mut user = String::new();

                for (idx, part) in parts.iter().enumerate() {
                    // IP detection
                    if part.contains('.') && part.chars().filter(|c| *c == '.').count() == 3 {
                        if source_ip.is_empty() {
                            source_ip = part.split(':').next().unwrap_or(part).to_string();
                        } else if dest_ip.is_empty() {
                            dest_ip = part.split(':').next().unwrap_or(part).to_string();
                        }
                    }
                    // Bytes (large numeric values)
                    if let Ok(num) = part.replace(",", "").parse::<u64>() {
                        if num > 1000 {
                            bytes = num;
                        }
                    }
                    // User (domain\user or just username at end)
                    if part.contains('\\') || (idx > parts.len() - 3 && part.len() > 3 && part.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '-')) {
                        if !part.contains('.') && !part.chars().all(|c| c.is_ascii_digit()) {
                            user = part.to_string();
                        }
                    }
                }

                // Update counters
                if !application.is_empty() && application != "unknown" && application != "incomplete" {
                    let entry = app_counts.entry(application.clone()).or_insert((0, 0));
                    entry.0 += 1;
                    entry.1 += bytes;
                }

                if !dest_ip.is_empty() {
                    let entry = dest_counts.entry(dest_ip.clone()).or_insert((0, 0));
                    entry.0 += 1;
                    entry.1 += bytes;
                }

                if !source_ip.is_empty() {
                    let entry = source_counts.entry(source_ip.clone()).or_insert((0, 0));
                    entry.0 += 1;
                    entry.1 += bytes;
                }

                if !user.is_empty() && user != "unknown" {
                    let entry = user_counts.entry(user.clone()).or_insert((0, 0));
                    entry.0 += 1;
                    entry.1 += bytes;
                }

                session_count += 1;
            }
        }

        // Build ACC data - merge with existing
        let mut rule_counts: HashMap<String, (u64, u64)> = HashMap::new();
        self.build_acc_data_from_counts(&mut data.acc_data, app_counts, dest_counts, source_counts, rule_counts);

        // Add users separately
        let mut top_users: Vec<AccItem> = user_counts.into_iter()
            .map(|(name, (sessions, bytes))| AccItem {
                name,
                sessions,
                bytes,
                packets: 0,
            })
            .collect();
        top_users.sort_by(|a, b| b.sessions.cmp(&a.sessions));
        top_users.truncate(50);

        // Merge users with existing
        for user in top_users {
            if let Some(existing) = data.acc_data.top_users.iter_mut().find(|u| u.name == user.name) {
                existing.sessions += user.sessions;
                existing.bytes += user.bytes;
            } else {
                data.acc_data.top_users.push(user);
            }
        }
        data.acc_data.top_users.sort_by(|a, b| b.sessions.cmp(&a.sessions));
        data.acc_data.top_users.truncate(50);

        info!("[CliParser] Parsed {} sessions for ACC data", session_count);
    }

    /// Helper to build ACC data from counted hashmaps
    fn build_acc_data_from_counts(
        &self,
        acc_data: &mut AccData,
        app_counts: HashMap<String, (u64, u64)>,
        dest_counts: HashMap<String, (u64, u64)>,
        source_counts: HashMap<String, (u64, u64)>,
        rule_counts: HashMap<String, (u64, u64)>,
    ) {
        // Top applications
        let mut top_apps: Vec<AccItem> = app_counts.into_iter()
            .map(|(name, (sessions, bytes))| AccItem {
                name,
                sessions,
                bytes,
                packets: 0,
            })
            .collect();
        top_apps.sort_by(|a, b| b.sessions.cmp(&a.sessions));
        top_apps.truncate(50);

        // Merge with existing
        for app in top_apps {
            if let Some(existing) = acc_data.top_applications.iter_mut().find(|a| a.name == app.name) {
                existing.sessions += app.sessions;
                existing.bytes += app.bytes;
            } else {
                acc_data.top_applications.push(app);
            }
        }
        acc_data.top_applications.sort_by(|a, b| b.sessions.cmp(&a.sessions));
        acc_data.top_applications.truncate(50);

        // Top destinations
        let mut top_dests: Vec<AccItem> = dest_counts.into_iter()
            .map(|(name, (sessions, bytes))| AccItem {
                name,
                sessions,
                bytes,
                packets: 0,
            })
            .collect();
        top_dests.sort_by(|a, b| b.sessions.cmp(&a.sessions));
        top_dests.truncate(50);

        for dest in top_dests {
            if let Some(existing) = acc_data.top_destinations.iter_mut().find(|d| d.name == dest.name) {
                existing.sessions += dest.sessions;
                existing.bytes += dest.bytes;
            } else {
                acc_data.top_destinations.push(dest);
            }
        }
        acc_data.top_destinations.sort_by(|a, b| b.sessions.cmp(&a.sessions));
        acc_data.top_destinations.truncate(50);

        // Top sources
        let mut top_sources: Vec<AccItem> = source_counts.into_iter()
            .map(|(name, (sessions, bytes))| AccItem {
                name,
                sessions,
                bytes,
                packets: 0,
            })
            .collect();
        top_sources.sort_by(|a, b| b.sessions.cmp(&a.sessions));
        top_sources.truncate(50);

        for source in top_sources {
            if let Some(existing) = acc_data.top_sources.iter_mut().find(|s| s.name == source.name) {
                existing.sessions += source.sessions;
                existing.bytes += source.bytes;
            } else {
                acc_data.top_sources.push(source);
            }
        }
        acc_data.top_sources.sort_by(|a, b| b.sessions.cmp(&a.sessions));
        acc_data.top_sources.truncate(50);

        // Top rules
        let mut top_rules: Vec<AccItem> = rule_counts.into_iter()
            .map(|(name, (sessions, bytes))| AccItem {
                name,
                sessions,
                bytes,
                packets: 0,
            })
            .collect();
        top_rules.sort_by(|a, b| b.sessions.cmp(&a.sessions));
        top_rules.truncate(50);

        for rule in top_rules {
            if let Some(existing) = acc_data.top_rules.iter_mut().find(|r| r.name == rule.name) {
                existing.sessions += rule.sessions;
                existing.bytes += rule.bytes;
            } else {
                acc_data.top_rules.push(rule);
            }
        }
        acc_data.top_rules.sort_by(|a, b| b.sessions.cmp(&a.sessions));
        acc_data.top_rules.truncate(50);
    }
}

impl Default for CliOutputParser {
    fn default() -> Self {
        Self::new()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Data Structures for CLI Parsed Data
// ═══════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CliParsedData {
    pub system_info: CliSystemInfo,
    pub resource_metrics: CliResourceMetrics,
    pub session_stats: CliSessionStats,
    pub ha_status: CliHaStatus,
    pub security_rules: Vec<CliSecurityRule>,
    pub policy_stats: CliPolicyStats,
    pub environmentals: CliEnvironmentals,
    pub traffic_stats: CliTrafficStats,
    pub interfaces: Vec<CliInterface>,
    pub zones_count: usize,
    pub zones_with_protection: usize,
    pub processes_running: usize,
    pub processes_suspended: usize,
    pub processes_stopped: usize,
    pub admin_users: Vec<String>,
    pub gp_stats: CliGlobalProtectStats,
    pub system_issues: Vec<CliSystemIssue>,
    pub traffic_logs: Vec<TrafficLogEntry>,
    pub acc_data: AccData,
    pub vsys_policy_stats: HashMap<String, VsysPolicyStats>,
    pub certificate_chain_analysis: Vec<CertificateChainIssue>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CliSystemInfo {
    pub hostname: String,
    pub mgmt_ip: String,
    pub model: String,
    pub serial: String,
    pub sw_version: String,
    pub family: String,
    pub uptime: String,
    pub uptime_days: u32,
    pub app_version: Option<String>,
    pub threat_version: Option<String>,
    pub av_version: Option<String>,
    pub wildfire_version: Option<String>,
    pub url_version: Option<String>,
    pub gp_client_version: Option<String>,
    pub multi_vsys: bool,
    pub operational_mode: String,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CliResourceMetrics {
    pub cpu_avg_percent: f64,
    pub cpu_max_percent: f64,
    pub cpu_core_count: usize,
    pub memory_used_percent: f64,
    pub memory_used_mb: u64,
    pub memory_total_mb: u64,
    pub session_util_avg: f64,
    pub session_util_max: f64,
    pub packet_buffer_avg: f64,
    pub packet_buffer_max: f64,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CliSessionStats {
    pub active_sessions: u64,
    pub max_sessions: u64,
    pub tcp_sessions: u64,
    pub udp_sessions: u64,
    pub icmp_sessions: u64,
    pub connections_per_second: u64,
    pub throughput_kbps: u64,
    pub utilization_percent: f64,
    pub vsys1_sessions: u64,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CliHaStatus {
    pub enabled: bool,
    pub mode: String,
    pub local_state: String,
    pub peer_state: String,
    pub state_duration_days: u32,
    pub config_synced: bool,
    pub state_sync_complete: bool,
    pub peer_connected: bool,
    pub ha1_link_up: bool,
    pub ha2_link_up: bool,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CliSecurityRule {
    pub name: String,
    pub index: u32,
    pub vsys: String,
    pub from_zones: Vec<String>,
    pub to_zones: Vec<String>,
    pub source: Vec<String>,
    pub destination: Vec<String>,
    pub source_region: Vec<String>,
    pub destination_region: Vec<String>,
    pub application_service: Vec<String>,
    pub action: String,
    pub has_profile: bool,
    pub log_enabled: bool,
    pub disabled: bool,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CliPolicyStats {
    pub total_rules: usize,
    pub allow_rules: usize,
    pub deny_rules: usize,
    pub disabled_rules: usize,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CliEnvironmentals {
    pub temperatures: Vec<i32>,
    pub avg_temperature: f64,
    pub max_temperature: i32,
    pub fans_ok: usize,
    pub fans_failed: usize,
    pub power_supplies_ok: usize,
    pub power_supplies_failed: usize,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CliTrafficStats {
    pub packets_received: u64,
    pub packets_sent: u64,
    pub bytes_received: u64,
    pub bytes_sent: u64,
    pub sessions_created: u64,
    pub sessions_closed: u64,
    pub sessions_discarded: u64,
    pub packets_dropped: u64,
    pub threats_detected: u64,
    pub urls_blocked: u64,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CliInterface {
    pub name: String,
    pub status: String,
    pub speed: Option<String>,
    pub zone: Option<String>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CliGlobalProtectStats {
    pub current_users: u64,
    pub total_users: u64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CliSystemIssue {
    pub severity: String,         // "critical", "high", "medium", "low", "info"
    pub category: String,         // "user_id", "authentication", "ssl", "iot", "commit", "ha", "vpn", "system"
    pub title: String,
    pub description: String,
    pub count: u32,               // How many times this issue occurred
    pub first_seen: Option<String>,
    pub last_seen: Option<String>,
    pub source: String,           // Log source (system, traffic, threat, etc.)
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct TrafficLogEntry {
    pub timestamp: String,
    pub source_ip: String,
    pub source_port: u16,
    pub dest_ip: String,
    pub dest_port: u16,
    pub application: String,
    pub action: String,           // "allow", "deny", "drop"
    pub rule: String,
    pub bytes: u64,
    pub packets: u64,
    pub session_id: Option<u64>,
    pub zone_from: Option<String>,
    pub zone_to: Option<String>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AccData {
    pub top_applications: Vec<AccItem>,
    pub top_users: Vec<AccItem>,
    pub top_destinations: Vec<AccItem>,
    pub top_sources: Vec<AccItem>,
    pub top_rules: Vec<AccItem>,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct AccItem {
    pub name: String,
    pub sessions: u64,
    pub bytes: u64,
    pub packets: u64,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct VsysPolicyStats {
    pub vsys_name: String,
    pub total_rules: usize,
    pub allow_rules: usize,
    pub deny_rules: usize,
    pub disabled_rules: usize,
    pub rules_without_logging: usize,
    pub rules_without_profiles: usize,
    pub overly_permissive_rules: usize,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct CertificateChainIssue {
    pub certificate_name: String,
    pub issue_type: String,        // "incomplete_chain", "expired", "weak_key", "untrusted_root", "self_signed"
    pub severity: String,          // "critical", "high", "medium", "low"
    pub description: String,
    pub affected_services: Vec<String>,
    pub recommendation: String,
}

/// Internal structure for tracking certificate info during parsing
#[derive(Debug, Clone, Default)]
struct CertificateInfo {
    subject: String,
    issuer: String,
    key_size: u32,
    algorithm: String,
    days_until_expiry: i64,
}

// ═══════════════════════════════════════════════════════════════════════════════
// TESTS
// ═══════════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cli_parser_creation() {
        let parser = CliOutputParser::new();
        assert_eq!(parser.max_lines, 500_000);
    }

    #[test]
    fn test_parse_uptime_days() {
        let parser = CliOutputParser::new();
        assert_eq!(parser.parse_uptime_days("32 days, 16:49:34"), 32);
        assert_eq!(parser.parse_uptime_days("1 day, 2:30:00"), 1);
        assert_eq!(parser.parse_uptime_days("0 days, 5:00:00"), 0);
    }
}
