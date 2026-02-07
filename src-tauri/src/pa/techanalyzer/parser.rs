// ═══════════════════════════════════════════════════════════════════════════════
// Tech Analyzer Parser - Configuration and Log File Parsing
// ═══════════════════════════════════════════════════════════════════════════════

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use chrono::{DateTime, Utc, NaiveDateTime, TimeZone};
use quick_xml::Reader;
use quick_xml::events::Event;
use regex::Regex;
use lazy_static::lazy_static;

use super::models::*;
use super::TechAnalyzerError;

lazy_static! {
    // Log pattern matchers
    static ref LOG_TIMESTAMP_RE: Regex = Regex::new(
        r"(\d{4}[-/]\d{2}[-/]\d{2}[T\s]\d{2}:\d{2}:\d{2})"
    ).unwrap();

    static ref CRASH_PATTERN: Regex = Regex::new(
        r"(?i)(SIGABRT|SIGSEGV|SIGBUS|SIGFPE|core\s*dump|segmentation\s*fault|panic)"
    ).unwrap();

    static ref ERROR_PATTERN: Regex = Regex::new(
        r"(?i)\b(error|failed|failure|cannot|unable|exception|critical)\b"
    ).unwrap();

    static ref WARNING_PATTERN: Regex = Regex::new(
        r"(?i)\b(warning|warn|deprecated|timeout)\b"
    ).unwrap();

    static ref AUTH_FAILURE_PATTERN: Regex = Regex::new(
        r"(?i)(authentication\s*(fail|error)|auth\s*fail|login\s*fail|invalid\s*(credential|password|user))"
    ).unwrap();

    static ref HA_EVENT_PATTERN: Regex = Regex::new(
        r"(?i)(ha\s*state|failover|active-passive|peer\s*(down|up)|sync\s*(fail|error))"
    ).unwrap();

    static ref COMMIT_PATTERN: Regex = Regex::new(
        r"(?i)(commit\s*(fail|error|success)|validation\s*error|config\s*error)"
    ).unwrap();

    static ref OOM_PATTERN: Regex = Regex::new(
        r"(?i)(out\s*of\s*memory|OOM|memory\s*exhaust|malloc\s*fail)"
    ).unwrap();

    static ref LICENSE_PATTERN: Regex = Regex::new(
        r"(?i)(license\s*(expir|invalid|missing|fail))"
    ).unwrap();
}

/// Tech File Parser - Parses configuration and log files
pub struct TechFileParser {
    max_log_entries: usize,
}

impl TechFileParser {
    pub fn new() -> Self {
        Self {
            max_log_entries: 10000,
        }
    }

    /// Parse all available data from discovered files
    pub fn parse_all(&self, discovered: &DiscoveredFiles) -> Result<ParsedTechData, TechAnalyzerError> {
        let mut data = ParsedTechData::default();

        // Parse running config
        if let Some(ref path) = discovered.running_config {
            data.running_config = self.parse_running_config(path).ok();
            data.security_policies = self.parse_security_policies_from_config(path).unwrap_or_default();
            data.nat_policies = self.parse_nat_policies_from_config(path).unwrap_or_default();
            data.interfaces = self.parse_interfaces_from_config(path).unwrap_or_default();
            data.zones = self.parse_zones_from_config(path).unwrap_or_default();
            data.certificates = self.parse_certificates_from_config(path).unwrap_or_default();
        }

        // Parse platform info
        if let Some(ref path) = discovered.platform_xml {
            data.platform_info = self.parse_platform_info(path).ok();
        }

        // Parse log files
        let mut all_logs = Vec::new();
        all_logs.extend(self.parse_log_files(&discovered.system_logs, LogType::System)?);
        all_logs.extend(self.parse_log_files(&discovered.mp_logs, LogType::System)?);
        for dp_logs in &discovered.dp_logs {
            all_logs.extend(self.parse_log_files(dp_logs, LogType::System)?);
        }
        all_logs.extend(self.parse_log_files(&discovered.audit_logs, LogType::Audit)?);

        // Limit total log entries
        if all_logs.len() > self.max_log_entries {
            all_logs.sort_by(|a, b| b.severity.cmp(&a.severity));
            all_logs.truncate(self.max_log_entries);
        }
        data.log_entries = all_logs;

        // Parse rule hit counts
        if let Some(ref path) = discovered.rule_hit_count {
            self.parse_rule_hit_counts(path, &mut data.security_policies).ok();
        }

        Ok(data)
    }

    /// Parse running-config.xml for basic system info
    pub fn parse_running_config(&self, path: &str) -> Result<ParsedRunningConfig, TechAnalyzerError> {
        let file = File::open(path)
            .map_err(|e| TechAnalyzerError::IoError(format!("Failed to open running config: {}", e)))?;

        let reader = BufReader::new(file);
        let mut xml_reader = Reader::from_reader(reader);
        // Configure XML reader to trim whitespace from text events
        // In quick-xml 0.31, trim_text() is called directly on the Reader
        xml_reader.trim_text(true);

        let mut config = ParsedRunningConfig {
            version: String::new(),
            hostname: String::new(),
            domain: None,
            timezone: None,
            dns_servers: Vec::new(),
            ntp_servers: Vec::new(),
            management_interface: None,
            vsys_list: Vec::new(),
            device_groups: Vec::new(),
        };

        let mut buf = Vec::new();
        let mut current_path: Vec<String> = Vec::new();
        let mut in_hostname = false;
        let mut in_domain = false;
        let mut in_timezone = false;
        let mut in_dns_primary = false;
        let mut in_ntp_server = false;

        loop {
            match xml_reader.read_event_into(&mut buf) {
                Ok(Event::Start(ref e)) => {
                    let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                    current_path.push(name.clone());

                    match name.as_str() {
                        "hostname" if self.in_system_path(&current_path) => in_hostname = true,
                        "domain" if self.in_system_path(&current_path) => in_domain = true,
                        "timezone" if self.in_system_path(&current_path) => in_timezone = true,
                        "primary-dns-server" => in_dns_primary = true,
                        "ntp-server-address" => in_ntp_server = true,
                        _ => {}
                    }
                }
                Ok(Event::End(_)) => {
                    if !current_path.is_empty() {
                        let name = current_path.pop().unwrap_or_default();
                        match name.as_str() {
                            "hostname" => in_hostname = false,
                            "domain" => in_domain = false,
                            "timezone" => in_timezone = false,
                            "primary-dns-server" => in_dns_primary = false,
                            "ntp-server-address" => in_ntp_server = false,
                            _ => {}
                        }
                    }
                }
                Ok(Event::Text(e)) => {
                    let text = e.unescape().unwrap_or_default().to_string();
                    if in_hostname {
                        config.hostname = text;
                    } else if in_domain {
                        config.domain = Some(text);
                    } else if in_timezone {
                        config.timezone = Some(text);
                    } else if in_dns_primary && !text.is_empty() {
                        config.dns_servers.push(text);
                    } else if in_ntp_server && !text.is_empty() {
                        config.ntp_servers.push(text);
                    }
                }
                Ok(Event::Eof) => break,
                Err(e) => {
                    tracing::warn!("XML parse error in running config: {}", e);
                    break;
                }
                _ => {}
            }
            buf.clear();
        }

        Ok(config)
    }

    fn in_system_path(&self, path: &[String]) -> bool {
        path.iter().any(|p| p == "system" || p == "deviceconfig")
    }

    /// Parse platform.xml for device capabilities
    pub fn parse_platform_info(&self, path: &str) -> Result<PlatformInfo, TechAnalyzerError> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| TechAnalyzerError::IoError(format!("Failed to read platform.xml: {}", e)))?;

        let mut info = PlatformInfo {
            model: String::new(),
            serial: String::new(),
            max_sessions: 0,
            max_policies: 0,
            max_zones: 0,
            max_interfaces: 0,
            max_ike_peers: 0,
            dataplane_count: 1,
            is_chassis: false,
            is_vm: false,
        };

        // Simple regex-based extraction for key values
        if let Some(caps) = Regex::new(r"<model>([^<]+)</model>").ok().and_then(|r| r.captures(&content)) {
            info.model = caps.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
        }

        if let Some(caps) = Regex::new(r"<max-session>(\d+)</max-session>").ok().and_then(|r| r.captures(&content)) {
            info.max_sessions = caps.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
        }

        if let Some(caps) = Regex::new(r"<max-policy>(\d+)</max-policy>").ok().and_then(|r| r.captures(&content)) {
            info.max_policies = caps.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
        }

        if let Some(caps) = Regex::new(r"<max-zone>(\d+)</max-zone>").ok().and_then(|r| r.captures(&content)) {
            info.max_zones = caps.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
        }

        if let Some(caps) = Regex::new(r"<max-ike-peer>(\d+)</max-ike-peer>").ok().and_then(|r| r.captures(&content)) {
            info.max_ike_peers = caps.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
        }

        // Detect VM-series or chassis
        info.is_vm = info.model.contains("VM-") || info.model.contains("Panorama");
        info.is_chassis = info.model.contains("7080") || info.model.contains("7050") || info.model.contains("5400");

        Ok(info)
    }

    /// Parse security policies from running config
    pub fn parse_security_policies_from_config(&self, path: &str) -> Result<Vec<ParsedSecurityRule>, TechAnalyzerError> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| TechAnalyzerError::IoError(format!("Failed to read config: {}", e)))?;

        let mut rules = Vec::new();
        let mut position = 0;

        // Find security rulebase section
        let rule_pattern = Regex::new(r#"<entry\s+name="([^"]+)"[^>]*>[\s\S]*?</entry>"#)
            .map_err(|e| TechAnalyzerError::ParseError(e.to_string()))?;

        // Look for security rules section
        if let Some(start) = content.find("<security>") {
            if let Some(end) = content[start..].find("</security>") {
                let security_section = &content[start..start + end + 11];

                // Find the rules section
                if let Some(rules_start) = security_section.find("<rules>") {
                    if let Some(rules_end) = security_section[rules_start..].find("</rules>") {
                        let rules_section = &security_section[rules_start..rules_start + rules_end];

                        for cap in rule_pattern.captures_iter(rules_section) {
                            position += 1;
                            let name = cap.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
                            let entry_content = cap.get(0).map(|m| m.as_str()).unwrap_or("");

                            let rule = self.parse_security_rule_entry(&name, entry_content, position);
                            rules.push(rule);
                        }
                    }
                }
            }
        }

        Ok(rules)
    }

    fn parse_security_rule_entry(&self, name: &str, content: &str, position: u32) -> ParsedSecurityRule {
        let extract_list = |tag: &str| -> Vec<String> {
            let pattern = format!(r"<{0}>\s*<member>([^<]+)</member>", tag);
            if let Ok(re) = Regex::new(&pattern) {
                re.captures_iter(content)
                    .filter_map(|c| c.get(1).map(|m| m.as_str().to_string()))
                    .collect()
            } else {
                vec![]
            }
        };

        let extract_single = |tag: &str| -> Option<String> {
            let pattern = format!(r"<{0}>([^<]+)</{0}>", tag);
            Regex::new(&pattern).ok()
                .and_then(|re| re.captures(content))
                .and_then(|c| c.get(1).map(|m| m.as_str().to_string()))
        };

        let has_tag = |tag: &str| -> bool {
            content.contains(&format!("<{}>yes</{}>", tag, tag))
        };

        ParsedSecurityRule {
            name: name.to_string(),
            uuid: extract_single("uuid"),
            position,
            device_group: None,
            vsys: "vsys1".to_string(),
            rule_type: extract_single("rule-type").unwrap_or_else(|| "universal".to_string()),
            source_zones: extract_list("from"),
            source_addresses: extract_list("source"),
            source_users: extract_list("source-user"),
            destination_zones: extract_list("to"),
            destination_addresses: extract_list("destination"),
            applications: extract_list("application"),
            services: extract_list("service"),
            action: extract_single("action").unwrap_or_else(|| "allow".to_string()),
            log_start: has_tag("log-start"),
            log_end: has_tag("log-end"),
            log_setting: extract_single("log-setting"),
            profile_setting: extract_single("group"),
            disabled: has_tag("disabled"),
            description: extract_single("description"),
            tags: extract_list("tag"),
            hit_count: None,
            last_hit_time: None,
        }
    }

    /// Parse NAT policies from running config
    pub fn parse_nat_policies_from_config(&self, path: &str) -> Result<Vec<ParsedNatRule>, TechAnalyzerError> {
        // Similar structure to security policies but for NAT rules
        Ok(Vec::new()) // Simplified for brevity - full implementation would parse NAT section
    }

    /// Parse interfaces from config
    pub fn parse_interfaces_from_config(&self, path: &str) -> Result<Vec<ParsedInterface>, TechAnalyzerError> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| TechAnalyzerError::IoError(format!("Failed to read config: {}", e)))?;

        let mut interfaces = Vec::new();

        // Look for ethernet interfaces
        let iface_pattern = Regex::new(r#"<entry\s+name="(ethernet\d+/\d+)"[^>]*>([\s\S]*?)</entry>"#)
            .map_err(|e| TechAnalyzerError::ParseError(e.to_string()))?;

        if let Some(start) = content.find("<interface>") {
            if let Some(end) = content[start..].find("</interface>") {
                let iface_section = &content[start..start + end];

                for cap in iface_pattern.captures_iter(iface_section) {
                    let name = cap.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
                    let entry_content = cap.get(2).map(|m| m.as_str()).unwrap_or("");

                    let iface = ParsedInterface {
                        name,
                        interface_type: if entry_content.contains("<layer3>") {
                            "layer3".to_string()
                        } else if entry_content.contains("<layer2>") {
                            "layer2".to_string()
                        } else {
                            "unknown".to_string()
                        },
                        zone: None,
                        vsys: None,
                        ip_addresses: Vec::new(),
                        management_profile: None,
                        link_status: None,
                        link_speed: None,
                        link_duplex: None,
                        mac_address: None,
                        mtu: None,
                        comment: None,
                    };
                    interfaces.push(iface);
                }
            }
        }

        Ok(interfaces)
    }

    /// Parse zones from config
    pub fn parse_zones_from_config(&self, path: &str) -> Result<Vec<ParsedZone>, TechAnalyzerError> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| TechAnalyzerError::IoError(format!("Failed to read config: {}", e)))?;

        let mut zones = Vec::new();

        let zone_pattern = Regex::new(r#"<entry\s+name="([^"]+)"[^>]*>([\s\S]*?)</entry>"#)
            .map_err(|e| TechAnalyzerError::ParseError(e.to_string()))?;

        if let Some(start) = content.find("<zone>") {
            if let Some(end) = content[start..].find("</zone>") {
                let zone_section = &content[start..start + end];

                for cap in zone_pattern.captures_iter(zone_section) {
                    let name = cap.get(1).map(|m| m.as_str().to_string()).unwrap_or_default();
                    let entry_content = cap.get(2).map(|m| m.as_str()).unwrap_or("");

                    let zone = ParsedZone {
                        name,
                        vsys: "vsys1".to_string(),
                        zone_type: if entry_content.contains("<layer3>") {
                            "layer3".to_string()
                        } else {
                            "layer2".to_string()
                        },
                        interfaces: Vec::new(),
                        protection_profile: None,
                        log_setting: None,
                        enable_user_id: entry_content.contains("<enable-user-identification>yes"),
                        enable_packet_buffer_protection: entry_content.contains("<enable-packet-buffer-protection>yes"),
                    };
                    zones.push(zone);
                }
            }
        }

        Ok(zones)
    }

    /// Parse certificates from config
    pub fn parse_certificates_from_config(&self, path: &str) -> Result<Vec<ParsedCertificate>, TechAnalyzerError> {
        // Certificate parsing would extract from certificate section
        Ok(Vec::new()) // Simplified
    }

    /// Parse log files and extract important entries
    pub fn parse_log_files(&self, paths: &[String], log_type: LogType) -> Result<Vec<ParsedLogEntry>, TechAnalyzerError> {
        let mut entries = Vec::new();

        for path in paths {
            if let Ok(file) = File::open(path) {
                let reader = BufReader::new(file);
                let filename = Path::new(path)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_default();

                for (line_num, line) in reader.lines().enumerate() {
                    if let Ok(line) = line {
                        if let Some(entry) = self.parse_log_line(&line, log_type, &filename, line_num as u32 + 1) {
                            entries.push(entry);
                        }
                    }

                    // Limit entries per file
                    if entries.len() > self.max_log_entries / 2 {
                        break;
                    }
                }
            }
        }

        Ok(entries)
    }

    fn parse_log_line(&self, line: &str, log_type: LogType, source_file: &str, line_number: u32) -> Option<ParsedLogEntry> {
        // Determine severity based on patterns
        let (severity, detected_type) = if CRASH_PATTERN.is_match(line) {
            (LogSeverity::Critical, Some(LogType::Crash))
        } else if OOM_PATTERN.is_match(line) {
            (LogSeverity::Critical, None)
        } else if AUTH_FAILURE_PATTERN.is_match(line) {
            (LogSeverity::Warning, Some(LogType::Auth))
        } else if HA_EVENT_PATTERN.is_match(line) {
            (LogSeverity::Warning, Some(LogType::HA))
        } else if COMMIT_PATTERN.is_match(line) {
            (LogSeverity::Warning, Some(LogType::Config))
        } else if LICENSE_PATTERN.is_match(line) {
            (LogSeverity::Warning, None)
        } else if ERROR_PATTERN.is_match(line) {
            (LogSeverity::Error, None)
        } else if WARNING_PATTERN.is_match(line) {
            (LogSeverity::Warning, None)
        } else {
            return None; // Skip normal lines
        };

        let timestamp = LOG_TIMESTAMP_RE.captures(line)
            .and_then(|c| c.get(1))
            .and_then(|m| {
                NaiveDateTime::parse_from_str(m.as_str(), "%Y-%m-%d %H:%M:%S").ok()
                    .or_else(|| NaiveDateTime::parse_from_str(m.as_str(), "%Y/%m/%d %H:%M:%S").ok())
                    .or_else(|| NaiveDateTime::parse_from_str(m.as_str(), "%Y-%m-%dT%H:%M:%S").ok())
            })
            .map(|dt| Utc.from_utc_datetime(&dt))
            .unwrap_or_else(Utc::now);

        Some(ParsedLogEntry {
            timestamp,
            log_type: detected_type.unwrap_or(log_type),
            severity,
            component: self.extract_component(line),
            message: line.chars().take(500).collect(), // Truncate long lines
            source_file: source_file.to_string(),
            line_number: Some(line_number),
        })
    }

    fn extract_component(&self, line: &str) -> String {
        // Try to extract component from log line
        // Common formats: "component: message" or "[component] message"
        if let Some(idx) = line.find(':') {
            let before = &line[..idx];
            if before.len() < 30 && !before.contains(' ') {
                return before.trim().to_string();
            }
        }

        if let Some(start) = line.find('[') {
            if let Some(end) = line[start..].find(']') {
                let component = &line[start + 1..start + end];
                if component.len() < 30 {
                    return component.trim().to_string();
                }
            }
        }

        "system".to_string()
    }

    /// Parse rule hit counts from the hit count database file
    pub fn parse_rule_hit_counts(&self, path: &str, rules: &mut [ParsedSecurityRule]) -> Result<(), TechAnalyzerError> {
        let file = File::open(path)
            .map_err(|e| TechAnalyzerError::IoError(format!("Failed to open rule hit count file: {}", e)))?;

        let reader = BufReader::new(file);
        let hit_pattern = Regex::new(r#"^([^\t]+)\t(\d+)\t(.*)$"#)
            .map_err(|e| TechAnalyzerError::ParseError(e.to_string()))?;

        for line in reader.lines().filter_map(|l| l.ok()) {
            if let Some(caps) = hit_pattern.captures(&line) {
                let rule_name = caps.get(1).map(|m| m.as_str()).unwrap_or("");
                let hit_count: u64 = caps.get(2).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);

                // Find matching rule and update hit count
                if let Some(rule) = rules.iter_mut().find(|r| r.name == rule_name) {
                    rule.hit_count = Some(hit_count);
                }
            }
        }

        Ok(())
    }
}

impl Default for TechFileParser {
    fn default() -> Self {
        Self::new()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// TESTS
// ═══════════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parser_creation() {
        let parser = TechFileParser::new();
        assert_eq!(parser.max_log_entries, 10000);
    }

    #[test]
    fn test_crash_pattern() {
        assert!(CRASH_PATTERN.is_match("Process received SIGABRT"));
        assert!(CRASH_PATTERN.is_match("core dump generated"));
        assert!(!CRASH_PATTERN.is_match("normal log entry"));
    }

    #[test]
    fn test_error_pattern() {
        assert!(ERROR_PATTERN.is_match("Error occurred during processing"));
        assert!(ERROR_PATTERN.is_match("Connection failed"));
        assert!(!ERROR_PATTERN.is_match("Processing completed successfully"));
    }
}
