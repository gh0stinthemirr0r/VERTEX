//! Command Output Analyzer
//!
//! Analyzes individual command outputs from Palo Alto Networks firewalls,
//! extracting metrics, detecting patterns, identifying anomalies, and
//! generating syntax-highlighted output.

use std::collections::HashMap;
use chrono::Utc;
use regex::Regex;
use once_cell::sync::Lazy;

use crate::core::findings::Finding;
use crate::core::session::{BucketType, CommandResult, DiagnosticCommand, ExecutionStatus, Severity};

use super::{
    AnalysisConfig, Anomaly, AnomalyType, CommandAnalysis, CommandExecutionMeta,
    Evidence, Insight, InsightCategory, MatchedPattern, MetricData, MetricStatus,
    MetricThresholds, MetricValue, SuggestedAction, SyntaxHighlighter,
};

// ═══════════════════════════════════════════════════════════════════════════════
// Regex Patterns for PAN-OS Output Parsing
// ═══════════════════════════════════════════════════════════════════════════════

static RE_IP_ADDRESS: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"\b(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)(?:/\d{1,2})?\b").unwrap()
});

#[allow(dead_code)]
static RE_IPV6_ADDRESS: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"\b(?:[0-9a-fA-F]{1,4}:){7}[0-9a-fA-F]{1,4}\b|\b(?:[0-9a-fA-F]{1,4}:){1,7}:\b|\b(?:[0-9a-fA-F]{1,4}:){1,6}:[0-9a-fA-F]{1,4}\b").unwrap()
});

static RE_MAC_ADDRESS: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"\b(?:[0-9a-fA-F]{2}:){5}[0-9a-fA-F]{2}\b").unwrap()
});

static RE_INTERFACE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"\b(?:ethernet|ae|loopback|tunnel|vlan)\.?\d+(?:/\d+)?(?:\.\d+)?\b").unwrap()
});

static RE_PERCENTAGE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"\b(\d+(?:\.\d+)?)\s*%").unwrap()
});

#[allow(dead_code)]
static RE_BYTE_SIZE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"\b(\d+(?:\.\d+)?)\s*(bytes?|[KMGTP]B|[kmgtp]b)\b").unwrap()
});

#[allow(dead_code)]
static RE_COUNTER_LINE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"^\s*(\S+)\s+(\d+)\s+(\d+)\s+(.*)$").unwrap()
});

static RE_KEY_VALUE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"^\s*([^:]+):\s*(.+)$").unwrap()
});

static RE_TIMESTAMP: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"\b\d{4}/\d{2}/\d{2}\s+\d{2}:\d{2}:\d{2}\b|\b\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\b").unwrap()
});

#[allow(dead_code)]
static RE_DURATION: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"\b(\d+)\s*(days?|hours?|hrs?|minutes?|mins?|seconds?|secs?|ms)\b").unwrap()
});

#[allow(dead_code)]
static RE_NUMBER: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"\b\d+(?:,\d{3})*(?:\.\d+)?\b").unwrap()
});

#[allow(dead_code)]
static RE_STATUS_UP: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)\b(up|active|enabled|connected|established|running|healthy|ok|yes|true|success|complete|valid)\b").unwrap()
});

#[allow(dead_code)]
static RE_STATUS_DOWN: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)\b(down|inactive|disabled|disconnected|failed|stopped|unhealthy|error|no|false|timeout|invalid|expired)\b").unwrap()
});

#[allow(dead_code)]
static RE_STATUS_WARNING: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)\b(warning|pending|degraded|partial|retry|unknown|initializing|waiting)\b").unwrap()
});

#[allow(dead_code)]
static RE_ZONE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)\b(trust|untrust|dmz|internal|external|inside|outside|lan|wan|mgmt|management)\b").unwrap()
});

static RE_ERROR_LINE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(error|failed|failure|cannot|unable|denied|rejected|dropped|blocked|timeout|exceeded|exhausted|critical|fatal|panic)").unwrap()
});

static RE_WARNING_LINE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(warning|warn|caution|deprecated|approaching|threshold|limit|retry|retrying)").unwrap()
});

// ═══════════════════════════════════════════════════════════════════════════════
// Threshold Definitions for Common Metrics
// ═══════════════════════════════════════════════════════════════════════════════

/// Standard thresholds for PAN-OS metrics
pub struct MetricThresholdDefs;

impl MetricThresholdDefs {
    /// CPU utilization thresholds
    pub fn cpu_utilization() -> MetricThresholds {
        MetricThresholds {
            warning: Some(70.0),
            critical: Some(90.0),
            higher_is_worse: true,
        }
    }
    
    /// Memory utilization thresholds
    pub fn memory_utilization() -> MetricThresholds {
        MetricThresholds {
            warning: Some(75.0),
            critical: Some(90.0),
            higher_is_worse: true,
        }
    }
    
    /// Packet buffer utilization thresholds
    pub fn packet_buffer() -> MetricThresholds {
        MetricThresholds {
            warning: Some(60.0),
            critical: Some(80.0),
            higher_is_worse: true,
        }
    }
    
    /// Session utilization thresholds
    pub fn session_utilization() -> MetricThresholds {
        MetricThresholds {
            warning: Some(70.0),
            critical: Some(85.0),
            higher_is_worse: true,
        }
    }
    
    /// Descriptor utilization thresholds
    pub fn descriptor_utilization() -> MetricThresholds {
        MetricThresholds {
            warning: Some(70.0),
            critical: Some(85.0),
            higher_is_worse: true,
        }
    }
    
    /// HA sync status (1 = synced, 0 = not synced)
    pub fn ha_sync() -> MetricThresholds {
        MetricThresholds {
            warning: Some(1.0),
            critical: Some(0.5),
            higher_is_worse: false,
        }
    }
    
    /// Log forwarding queue thresholds
    pub fn log_queue() -> MetricThresholds {
        MetricThresholds {
            warning: Some(50.0),
            critical: Some(80.0),
            higher_is_worse: true,
        }
    }
    
    /// SSL decryption session utilization
    pub fn ssl_session_utilization() -> MetricThresholds {
        MetricThresholds {
            warning: Some(70.0),
            critical: Some(90.0),
            higher_is_worse: true,
        }
    }
    
    /// GlobalProtect concurrent users
    pub fn gp_user_utilization() -> MetricThresholds {
        MetricThresholds {
            warning: Some(75.0),
            critical: Some(90.0),
            higher_is_worse: true,
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Command Analyzer
// ═══════════════════════════════════════════════════════════════════════════════

/// Analyzer for individual command outputs
pub struct CommandAnalyzer {
    /// Custom anomaly patterns (loaded from command definitions)
    anomaly_patterns: Vec<CompiledAnomalyPattern>,
    
    /// Metric extraction rules
    metric_rules: Vec<MetricExtractionRule>,
}

/// Compiled anomaly pattern for efficient matching
#[allow(dead_code)]
struct CompiledAnomalyPattern {
    pub name: String,
    pub regex: Regex,
    pub severity: Severity,
    pub description: String,
    pub recommendation: String,
    pub kb_article: Option<String>,
    pub applicable_commands: Vec<String>,
}

/// Rule for extracting metrics from output
struct MetricExtractionRule {
    pub name: String,
    pub pattern: Regex,
    pub capture_group: usize,
    pub metric_type: MetricType,
    pub unit: Option<String>,
    pub thresholds: Option<MetricThresholds>,
    pub applicable_commands: Vec<String>,
}

#[derive(Clone, Copy)]
#[allow(dead_code)]
enum MetricType {
    Integer,
    Float,
    Percentage,
    Bytes,
    Duration,
    Boolean,
}

impl CommandAnalyzer {
    /// Create a new command analyzer
    pub fn new() -> Self {
        let mut analyzer = Self {
            anomaly_patterns: Vec::new(),
            metric_rules: Vec::new(),
        };
        analyzer.load_default_patterns();
        analyzer.load_default_metric_rules();
        analyzer
    }
    
    /// Load default anomaly patterns for common issues
    fn load_default_patterns(&mut self) {
        // Critical infrastructure patterns
        self.add_anomaly_pattern(CompiledAnomalyPattern {
            name: "ha_state_mismatch".into(),
            regex: Regex::new(r"(?i)state\s*:\s*(non-functional|suspended|tentative)").unwrap(),
            severity: Severity::Critical,
            description: "HA state is not functional".into(),
            recommendation: "Check HA peer connectivity and sync status. Review HA logs for errors.".into(),
            kb_article: Some("https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClVH".into()),
            applicable_commands: vec!["show high-availability".into()],
        });
        
        self.add_anomaly_pattern(CompiledAnomalyPattern {
            name: "config_out_of_sync".into(),
            regex: Regex::new(r"(?i)running config\s*:\s*(not synchronized|out of sync)").unwrap(),
            severity: Severity::High,
            description: "HA configuration is out of sync".into(),
            recommendation: "Synchronize configuration to peer. Check for commit errors.".into(),
            kb_article: None,
            applicable_commands: vec!["show high-availability".into()],
        });
        
        self.add_anomaly_pattern(CompiledAnomalyPattern {
            name: "packet_buffer_exhaustion".into(),
            regex: Regex::new(r"(?i)packet buffer.*(?:exhaust|critical|depleted)").unwrap(),
            severity: Severity::Critical,
            description: "Packet buffer exhaustion detected".into(),
            recommendation: "Review traffic patterns and consider QoS. Check for traffic loops or DDoS.".into(),
            kb_article: Some("https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClVH".into()),
            applicable_commands: vec![],
        });
        
        self.add_anomaly_pattern(CompiledAnomalyPattern {
            name: "dataplane_high_cpu".into(),
            regex: Regex::new(r"(?i)(?:dp|dataplane)\s+cpu.*?(\d{2,3})%").unwrap(),
            severity: Severity::High,
            description: "Dataplane CPU utilization is high".into(),
            recommendation: "Identify high-volume sessions and optimize security policies.".into(),
            kb_article: None,
            applicable_commands: vec!["show running resource-monitor".into()],
        });
        
        self.add_anomaly_pattern(CompiledAnomalyPattern {
            name: "management_plane_high_cpu".into(),
            regex: Regex::new(r"(?i)(?:mp|management)\s+cpu.*?(\d{2,3})%").unwrap(),
            severity: Severity::Medium,
            description: "Management plane CPU utilization is elevated".into(),
            recommendation: "Check for excessive API calls, logging pressure, or commit operations.".into(),
            kb_article: None,
            applicable_commands: vec!["show system resources".into()],
        });
        
        self.add_anomaly_pattern(CompiledAnomalyPattern {
            name: "interface_down".into(),
            regex: Regex::new(r"(?i)(?:state|status)\s*:\s*down").unwrap(),
            severity: Severity::High,
            description: "Interface is down".into(),
            recommendation: "Check physical connectivity, SFP modules, and peer device status.".into(),
            kb_article: None,
            applicable_commands: vec!["show interface".into()],
        });
        
        self.add_anomaly_pattern(CompiledAnomalyPattern {
            name: "interface_errors".into(),
            regex: Regex::new(r"(?i)(?:input|output|crc|fcs)\s+errors?\s*:?\s*(\d+)").unwrap(),
            severity: Severity::Medium,
            description: "Interface errors detected".into(),
            recommendation: "Check cable quality, SFP compatibility, and speed/duplex settings.".into(),
            kb_article: None,
            applicable_commands: vec!["show interface".into(), "show counter interface".into()],
        });
        
        self.add_anomaly_pattern(CompiledAnomalyPattern {
            name: "bgp_neighbor_down".into(),
            regex: Regex::new(r"(?i)(?:bgp|peer)\s+state\s*:\s*(?:idle|active|connect|opensent)").unwrap(),
            severity: Severity::High,
            description: "BGP neighbor is not established".into(),
            recommendation: "Verify BGP configuration, peer IP, AS numbers, and network connectivity.".into(),
            kb_article: None,
            applicable_commands: vec!["show routing protocol bgp".into()],
        });
        
        self.add_anomaly_pattern(CompiledAnomalyPattern {
            name: "ospf_neighbor_issue".into(),
            regex: Regex::new(r"(?i)ospf.*(?:state|status)\s*:\s*(?:down|init|2-way|exstart|exchange|loading)").unwrap(),
            severity: Severity::High,
            description: "OSPF neighbor is not fully adjacent".into(),
            recommendation: "Check OSPF area configuration, hello/dead timers, and network type.".into(),
            kb_article: None,
            applicable_commands: vec!["show routing protocol ospf".into()],
        });
        
        self.add_anomaly_pattern(CompiledAnomalyPattern {
            name: "certificate_expiring".into(),
            regex: Regex::new(r"(?i)(?:expires?|expir(?:ing|ation))\s*:?\s*(\d+)\s*days?").unwrap(),
            severity: Severity::Medium,
            description: "Certificate expiring soon".into(),
            recommendation: "Renew certificates before expiration to avoid service disruption.".into(),
            kb_article: None,
            applicable_commands: vec!["show certificate".into()],
        });
        
        self.add_anomaly_pattern(CompiledAnomalyPattern {
            name: "certificate_expired".into(),
            regex: Regex::new(r"(?i)(?:status|state)\s*:\s*expired").unwrap(),
            severity: Severity::Critical,
            description: "Certificate has expired".into(),
            recommendation: "Immediately renew expired certificates to restore functionality.".into(),
            kb_article: None,
            applicable_commands: vec!["show certificate".into()],
        });
        
        self.add_anomaly_pattern(CompiledAnomalyPattern {
            name: "threat_update_failed".into(),
            regex: Regex::new(r"(?i)(?:threat|antivirus|wildfire)\s+(?:update|download)\s*:?\s*(?:failed|error)").unwrap(),
            severity: Severity::High,
            description: "Threat content update failed".into(),
            recommendation: "Check internet connectivity and Palo Alto update server reachability.".into(),
            kb_article: None,
            applicable_commands: vec!["show system info".into(), "request content".into()],
        });
        
        self.add_anomaly_pattern(CompiledAnomalyPattern {
            name: "logging_queue_full".into(),
            regex: Regex::new(r"(?i)(?:log|logging)\s+(?:queue|buffer)\s*:?\s*(?:full|overflow|100%)").unwrap(),
            severity: Severity::High,
            description: "Log queue is full or overflowing".into(),
            recommendation: "Review logging configuration and forwarding destinations. Consider log filtering.".into(),
            kb_article: None,
            applicable_commands: vec!["show logging-status".into()],
        });
        
        self.add_anomaly_pattern(CompiledAnomalyPattern {
            name: "vpn_tunnel_down".into(),
            regex: Regex::new(r"(?i)(?:tunnel|ipsec)\s+(?:state|status)\s*:\s*(?:down|init|not established)").unwrap(),
            severity: Severity::High,
            description: "VPN tunnel is down".into(),
            recommendation: "Check IKE phase 1/2 negotiation, crypto settings, and proxy IDs.".into(),
            kb_article: None,
            applicable_commands: vec!["show vpn".into(), "show vpn ipsec-sa".into()],
        });
        
        self.add_anomaly_pattern(CompiledAnomalyPattern {
            name: "globalprotect_auth_failure".into(),
            regex: Regex::new(r"(?i)(?:authentication|auth)\s*:?\s*(?:failed|failure|denied|rejected)").unwrap(),
            severity: Severity::Medium,
            description: "GlobalProtect authentication failures detected".into(),
            recommendation: "Review authentication server connectivity and user credentials.".into(),
            kb_article: None,
            applicable_commands: vec!["show global-protect".into()],
        });
        
        self.add_anomaly_pattern(CompiledAnomalyPattern {
            name: "drop_counter_increment".into(),
            regex: Regex::new(r"(?i)(flow_\w*drop|pkt_drop|session_drop|packet_drop)\s+(\d+)").unwrap(),
            severity: Severity::Medium,
            description: "Drop counters incrementing".into(),
            recommendation: "Investigate the specific drop reason using 'show counter global filter packet-filter yes'.".into(),
            kb_article: None,
            applicable_commands: vec!["show counter global".into()],
        });
        
        self.add_anomaly_pattern(CompiledAnomalyPattern {
            name: "session_table_critical".into(),
            regex: Regex::new(r"(?i)session\s+(?:table|count|utilization)\s*:?\s*(?:9[0-9]|100)%").unwrap(),
            severity: Severity::Critical,
            description: "Session table utilization is critical".into(),
            recommendation: "Review session limits, enable DoS protection, and identify high-session sources.".into(),
            kb_article: None,
            applicable_commands: vec!["show session info".into()],
        });
        
        self.add_anomaly_pattern(CompiledAnomalyPattern {
            name: "panorama_disconnected".into(),
            regex: Regex::new(r"(?i)panorama\s*:?\s*(?:not connected|disconnected|down)").unwrap(),
            severity: Severity::High,
            description: "Panorama connection lost".into(),
            recommendation: "Check Panorama server connectivity and verify device registration.".into(),
            kb_article: None,
            applicable_commands: vec!["show panorama status".into()],
        });
    }
    
    fn add_anomaly_pattern(&mut self, pattern: CompiledAnomalyPattern) {
        self.anomaly_patterns.push(pattern);
    }
    
    /// Load default metric extraction rules
    fn load_default_metric_rules(&mut self) {
        // CPU metrics
        self.metric_rules.push(MetricExtractionRule {
            name: "dp_cpu_utilization".into(),
            pattern: Regex::new(r"(?i)(?:dp|dataplane)\s+(?:cpu|load)\s*:?\s*(\d+(?:\.\d+)?)%?").unwrap(),
            capture_group: 1,
            metric_type: MetricType::Percentage,
            unit: Some("%".into()),
            thresholds: Some(MetricThresholdDefs::cpu_utilization()),
            applicable_commands: vec!["show running resource-monitor".into()],
        });
        
        self.metric_rules.push(MetricExtractionRule {
            name: "mp_cpu_utilization".into(),
            pattern: Regex::new(r"(?i)(?:mp|management)\s+(?:cpu|load)\s*:?\s*(\d+(?:\.\d+)?)%?").unwrap(),
            capture_group: 1,
            metric_type: MetricType::Percentage,
            unit: Some("%".into()),
            thresholds: Some(MetricThresholdDefs::cpu_utilization()),
            applicable_commands: vec!["show system resources".into()],
        });
        
        // Memory metrics
        self.metric_rules.push(MetricExtractionRule {
            name: "memory_utilization".into(),
            pattern: Regex::new(r"(?i)memory\s+(?:usage|utilization|used)\s*:?\s*(\d+(?:\.\d+)?)%?").unwrap(),
            capture_group: 1,
            metric_type: MetricType::Percentage,
            unit: Some("%".into()),
            thresholds: Some(MetricThresholdDefs::memory_utilization()),
            applicable_commands: vec![],
        });
        
        // Packet buffer metrics
        self.metric_rules.push(MetricExtractionRule {
            name: "packet_buffer_utilization".into(),
            pattern: Regex::new(r"(?i)packet\s+buffer\s*:?\s*(\d+(?:\.\d+)?)%?").unwrap(),
            capture_group: 1,
            metric_type: MetricType::Percentage,
            unit: Some("%".into()),
            thresholds: Some(MetricThresholdDefs::packet_buffer()),
            applicable_commands: vec!["show running resource-monitor".into()],
        });
        
        // Session metrics
        self.metric_rules.push(MetricExtractionRule {
            name: "active_sessions".into(),
            pattern: Regex::new(r"(?i)(?:active|current)\s+sessions?\s*:?\s*(\d+)").unwrap(),
            capture_group: 1,
            metric_type: MetricType::Integer,
            unit: Some("sessions".into()),
            thresholds: None,
            applicable_commands: vec!["show session info".into()],
        });
        
        self.metric_rules.push(MetricExtractionRule {
            name: "session_utilization".into(),
            pattern: Regex::new(r"(?i)session\s+(?:table\s+)?utilization\s*:?\s*(\d+(?:\.\d+)?)%?").unwrap(),
            capture_group: 1,
            metric_type: MetricType::Percentage,
            unit: Some("%".into()),
            thresholds: Some(MetricThresholdDefs::session_utilization()),
            applicable_commands: vec!["show session info".into()],
        });
        
        self.metric_rules.push(MetricExtractionRule {
            name: "cps".into(),
            pattern: Regex::new(r"(?i)(?:cps|connections?\s+per\s+second)\s*:?\s*(\d+)").unwrap(),
            capture_group: 1,
            metric_type: MetricType::Integer,
            unit: Some("cps".into()),
            thresholds: None,
            applicable_commands: vec!["show session info".into()],
        });
        
        // Throughput metrics
        self.metric_rules.push(MetricExtractionRule {
            name: "throughput_kbps".into(),
            pattern: Regex::new(r"(?i)throughput\s*:?\s*(\d+(?:\.\d+)?)\s*(?:kbps|kb/s)").unwrap(),
            capture_group: 1,
            metric_type: MetricType::Float,
            unit: Some("Kbps".into()),
            thresholds: None,
            applicable_commands: vec![],
        });
        
        self.metric_rules.push(MetricExtractionRule {
            name: "throughput_mbps".into(),
            pattern: Regex::new(r"(?i)throughput\s*:?\s*(\d+(?:\.\d+)?)\s*(?:mbps|mb/s)").unwrap(),
            capture_group: 1,
            metric_type: MetricType::Float,
            unit: Some("Mbps".into()),
            thresholds: None,
            applicable_commands: vec![],
        });
        
        // Uptime
        self.metric_rules.push(MetricExtractionRule {
            name: "uptime_days".into(),
            pattern: Regex::new(r"(?i)uptime\s*:?\s*(\d+)\s*days?").unwrap(),
            capture_group: 1,
            metric_type: MetricType::Integer,
            unit: Some("days".into()),
            thresholds: None,
            applicable_commands: vec!["show system info".into()],
        });
        
        // GlobalProtect users
        self.metric_rules.push(MetricExtractionRule {
            name: "gp_current_users".into(),
            pattern: Regex::new(r"(?i)(?:current|active)\s+users?\s*:?\s*(\d+)").unwrap(),
            capture_group: 1,
            metric_type: MetricType::Integer,
            unit: Some("users".into()),
            thresholds: None,
            applicable_commands: vec!["show global-protect".into()],
        });
        
        // SSL sessions
        self.metric_rules.push(MetricExtractionRule {
            name: "ssl_decrypt_sessions".into(),
            pattern: Regex::new(r"(?i)(?:ssl|decryption)\s+sessions?\s*:?\s*(\d+)").unwrap(),
            capture_group: 1,
            metric_type: MetricType::Integer,
            unit: Some("sessions".into()),
            thresholds: None,
            applicable_commands: vec!["show system setting ssl-decrypt".into()],
        });
    }
    
    /// Analyze a single command result
    pub fn analyze_command(
        &self,
        result: &CommandResult,
        highlighter: &SyntaxHighlighter,
        config: &AnalysisConfig,
    ) -> CommandAnalysis {
        let lines: Vec<&str> = result.raw_output.lines().collect();
        let line_count = lines.len();
        
        // Extract metrics
        let extracted_metrics = self.extract_metrics(&result.raw_output, &result.command);
        
        // Match patterns
        let matched_patterns = self.match_patterns(&result.raw_output);
        
        // Detect anomalies
        let anomalies = self.detect_anomalies(&result.raw_output, &result.command, &extracted_metrics);
        
        // Generate syntax highlighting
        let highlighted_segments = if config.enable_highlighting {
            highlighter.highlight(&result.raw_output)
        } else {
            Vec::new()
        };
        
        // Generate command-specific insights
        let insights = self.generate_command_insights(&extracted_metrics, &anomalies, &result.command);
        
        // Convert anomalies to findings
        let findings = self.anomalies_to_findings(&anomalies, &result.command_id);
        
        // Build execution metadata
        let execution = CommandExecutionMeta {
            executed_at: result.executed_at,
            duration_ms: result.duration_ms,
            success: result.execution_status == ExecutionStatus::Success,
            error: result.error_message.clone(),
            output_size_bytes: result.raw_output.len(),
            line_count,
        };
        
        CommandAnalysis {
            command_id: result.command_id.clone(),
            command: result.command.clone(),
            description: String::new(), // Will be populated from command registry
            bucket_type: BucketType::IdentityEnvironment, // Will be populated properly
            raw_output: if config.include_raw_output {
                result.raw_output.clone()
            } else {
                String::new()
            },
            highlighted_segments,
            extracted_metrics,
            matched_patterns,
            anomalies,
            insights,
            findings,
            execution,
        }
    }
    
    /// Extract metrics from command output
    fn extract_metrics(&self, output: &str, command: &str) -> HashMap<String, MetricValue> {
        let mut metrics = HashMap::new();
        
        // Apply metric extraction rules
        for rule in &self.metric_rules {
            // Check if rule applies to this command
            if !rule.applicable_commands.is_empty() 
                && !rule.applicable_commands.iter().any(|c| command.contains(c)) {
                continue;
            }
            
            if let Some(captures) = rule.pattern.captures(output) {
                if let Some(value_match) = captures.get(rule.capture_group) {
                    let value_str = value_match.as_str();
                    
                    if let Some(value) = self.parse_metric_value(value_str, rule.metric_type) {
                        let status = self.calculate_metric_status(&value, &rule.thresholds);
                        
                        metrics.insert(rule.name.clone(), MetricValue {
                            name: rule.name.clone(),
                            value,
                            unit: rule.unit.clone(),
                            timestamp: Some(Utc::now()),
                            thresholds: rule.thresholds.clone(),
                            status,
                        });
                    }
                }
            }
        }
        
        // Generic metric extraction for key-value pairs
        for line in output.lines() {
            if let Some(captures) = RE_KEY_VALUE.captures(line) {
                let key = captures.get(1).map(|m| m.as_str().trim()).unwrap_or("");
                let value = captures.get(2).map(|m| m.as_str().trim()).unwrap_or("");
                
                // Try to parse as percentage
                if let Some(pct_caps) = RE_PERCENTAGE.captures(value) {
                    if let Some(num_match) = pct_caps.get(1) {
                        if let Ok(num) = num_match.as_str().parse::<f64>() {
                            let metric_name = self.normalize_metric_name(key);
                            if !metrics.contains_key(&metric_name) {
                                metrics.insert(metric_name.clone(), MetricValue {
                                    name: metric_name,
                                    value: MetricData::Percentage(num),
                                    unit: Some("%".into()),
                                    timestamp: Some(Utc::now()),
                                    thresholds: None,
                                    status: MetricStatus::Unknown,
                                });
                            }
                        }
                    }
                }
            }
        }
        
        metrics
    }
    
    /// Parse a metric value based on type
    fn parse_metric_value(&self, value_str: &str, metric_type: MetricType) -> Option<MetricData> {
        let cleaned = value_str.replace(',', "").trim().to_string();
        
        match metric_type {
            MetricType::Integer => {
                cleaned.parse::<i64>().ok().map(MetricData::Integer)
            }
            MetricType::Float => {
                cleaned.parse::<f64>().ok().map(MetricData::Float)
            }
            MetricType::Percentage => {
                cleaned.trim_end_matches('%').parse::<f64>().ok().map(MetricData::Percentage)
            }
            MetricType::Bytes => {
                cleaned.parse::<u64>().ok().map(MetricData::Bytes)
            }
            MetricType::Duration => {
                cleaned.parse::<f64>().ok().map(MetricData::Duration)
            }
            MetricType::Boolean => {
                let lower = cleaned.to_lowercase();
                if lower == "yes" || lower == "true" || lower == "enabled" || lower == "1" {
                    Some(MetricData::Boolean(true))
                } else if lower == "no" || lower == "false" || lower == "disabled" || lower == "0" {
                    Some(MetricData::Boolean(false))
                } else {
                    None
                }
            }
        }
    }
    
    /// Calculate metric status based on thresholds
    fn calculate_metric_status(&self, value: &MetricData, thresholds: &Option<MetricThresholds>) -> MetricStatus {
        let thresholds = match thresholds {
            Some(t) => t,
            None => return MetricStatus::Unknown,
        };
        
        let numeric_value = match value {
            MetricData::Integer(v) => *v as f64,
            MetricData::Float(v) => *v,
            MetricData::Percentage(v) => *v,
            MetricData::Rate(v) => *v,
            MetricData::Duration(v) => *v,
            MetricData::Bytes(v) => *v as f64,
            MetricData::Boolean(v) => if *v { 1.0 } else { 0.0 },
            MetricData::String(_) => return MetricStatus::Unknown,
        };
        
        if thresholds.higher_is_worse {
            if let Some(critical) = thresholds.critical {
                if numeric_value >= critical {
                    return MetricStatus::Critical;
                }
            }
            if let Some(warning) = thresholds.warning {
                if numeric_value >= warning {
                    return MetricStatus::Warning;
                }
            }
        } else {
            if let Some(critical) = thresholds.critical {
                if numeric_value <= critical {
                    return MetricStatus::Critical;
                }
            }
            if let Some(warning) = thresholds.warning {
                if numeric_value <= warning {
                    return MetricStatus::Warning;
                }
            }
        }
        
        MetricStatus::Normal
    }
    
    /// Normalize metric name for consistent storage
    fn normalize_metric_name(&self, name: &str) -> String {
        name.to_lowercase()
            .replace(' ', "_")
            .replace('-', "_")
            .chars()
            .filter(|c| c.is_alphanumeric() || *c == '_')
            .collect()
    }
    
    /// Match patterns in output
    fn match_patterns(&self, output: &str) -> Vec<MatchedPattern> {
        let mut patterns = Vec::new();
        
        for (line_num, line) in output.lines().enumerate() {
            // IP addresses
            for m in RE_IP_ADDRESS.find_iter(line) {
                patterns.push(MatchedPattern {
                    name: "ip_address".into(),
                    pattern: RE_IP_ADDRESS.as_str().into(),
                    matched_text: m.as_str().into(),
                    captures: HashMap::new(),
                    line_number: line_num + 1,
                    position: m.start(),
                });
            }
            
            // MAC addresses
            for m in RE_MAC_ADDRESS.find_iter(line) {
                patterns.push(MatchedPattern {
                    name: "mac_address".into(),
                    pattern: RE_MAC_ADDRESS.as_str().into(),
                    matched_text: m.as_str().into(),
                    captures: HashMap::new(),
                    line_number: line_num + 1,
                    position: m.start(),
                });
            }
            
            // Interfaces
            for m in RE_INTERFACE.find_iter(line) {
                patterns.push(MatchedPattern {
                    name: "interface".into(),
                    pattern: RE_INTERFACE.as_str().into(),
                    matched_text: m.as_str().into(),
                    captures: HashMap::new(),
                    line_number: line_num + 1,
                    position: m.start(),
                });
            }
            
            // Timestamps
            for m in RE_TIMESTAMP.find_iter(line) {
                patterns.push(MatchedPattern {
                    name: "timestamp".into(),
                    pattern: RE_TIMESTAMP.as_str().into(),
                    matched_text: m.as_str().into(),
                    captures: HashMap::new(),
                    line_number: line_num + 1,
                    position: m.start(),
                });
            }
        }
        
        patterns
    }
    
    /// Detect anomalies in command output
    fn detect_anomalies(
        &self,
        output: &str,
        command: &str,
        metrics: &HashMap<String, MetricValue>,
    ) -> Vec<Anomaly> {
        let mut anomalies = Vec::new();
        let mut anomaly_counter = 0;
        
        // Check compiled anomaly patterns
        for pattern in &self.anomaly_patterns {
            // Check if pattern applies to this command
            if !pattern.applicable_commands.is_empty() 
                && !pattern.applicable_commands.iter().any(|c| command.contains(c)) {
                continue;
            }
            
            for (line_num, line) in output.lines().enumerate() {
                if pattern.regex.is_match(line) {
                    anomaly_counter += 1;
                    anomalies.push(Anomaly {
                        id: format!("anomaly-{}", anomaly_counter),
                        anomaly_type: self.classify_anomaly_type(&pattern.name),
                        severity: pattern.severity,
                        title: pattern.name.replace('_', " ").to_string(),
                        description: pattern.description.clone(),
                        value: line.trim().to_string(),
                        expected: None,
                        line_number: Some(line_num + 1),
                        recommendation: pattern.recommendation.clone(),
                    });
                }
            }
        }
        
        // Check metric thresholds
        for (name, metric) in metrics {
            match metric.status {
                MetricStatus::Critical => {
                    anomaly_counter += 1;
                    anomalies.push(Anomaly {
                        id: format!("anomaly-{}", anomaly_counter),
                        anomaly_type: AnomalyType::ThresholdExceeded,
                        severity: Severity::Critical,
                        title: format!("{} critical threshold exceeded", name.replace('_', " ")),
                        description: format!("{} has reached critical levels", name.replace('_', " ")),
                        value: self.format_metric_value(&metric.value, &metric.unit),
                        expected: metric.thresholds.as_ref().map(|t| {
                            format!("< {}{}",
                                t.critical.unwrap_or(0.0),
                                metric.unit.as_deref().unwrap_or(""))
                        }),
                        line_number: None,
                        recommendation: format!("Investigate high {} immediately", name.replace('_', " ")),
                    });
                }
                MetricStatus::Warning => {
                    anomaly_counter += 1;
                    anomalies.push(Anomaly {
                        id: format!("anomaly-{}", anomaly_counter),
                        anomaly_type: AnomalyType::ThresholdExceeded,
                        severity: Severity::Medium,
                        title: format!("{} warning threshold exceeded", name.replace('_', " ")),
                        description: format!("{} is approaching critical levels", name.replace('_', " ")),
                        value: self.format_metric_value(&metric.value, &metric.unit),
                        expected: metric.thresholds.as_ref().map(|t| {
                            format!("< {}{}",
                                t.warning.unwrap_or(0.0),
                                metric.unit.as_deref().unwrap_or(""))
                        }),
                        line_number: None,
                        recommendation: format!("Monitor {} and plan remediation", name.replace('_', " ")),
                    });
                }
                _ => {}
            }
        }
        
        // Generic error/warning detection
        for (line_num, line) in output.lines().enumerate() {
            if RE_ERROR_LINE.is_match(line) && !self.already_detected(&anomalies, line) {
                anomaly_counter += 1;
                anomalies.push(Anomaly {
                    id: format!("anomaly-{}", anomaly_counter),
                    anomaly_type: AnomalyType::ErrorCondition,
                    severity: Severity::High,
                    title: "Error condition detected".into(),
                    description: "Error message found in output".into(),
                    value: line.trim().to_string(),
                    expected: None,
                    line_number: Some(line_num + 1),
                    recommendation: "Review the error message and take appropriate action".into(),
                });
            } else if RE_WARNING_LINE.is_match(line) && !self.already_detected(&anomalies, line) {
                anomaly_counter += 1;
                anomalies.push(Anomaly {
                    id: format!("anomaly-{}", anomaly_counter),
                    anomaly_type: AnomalyType::WarningCondition,
                    severity: Severity::Low,
                    title: "Warning condition detected".into(),
                    description: "Warning message found in output".into(),
                    value: line.trim().to_string(),
                    expected: None,
                    line_number: Some(line_num + 1),
                    recommendation: "Review the warning and determine if action is needed".into(),
                });
            }
        }
        
        anomalies
    }
    
    /// Check if a line has already been flagged as an anomaly
    fn already_detected(&self, anomalies: &[Anomaly], line: &str) -> bool {
        let trimmed = line.trim();
        anomalies.iter().any(|a| a.value == trimmed)
    }
    
    /// Classify anomaly type based on pattern name
    fn classify_anomaly_type(&self, name: &str) -> AnomalyType {
        let lower = name.to_lowercase();
        
        if lower.contains("exhaust") || lower.contains("full") || lower.contains("depleted") {
            AnomalyType::ResourceExhaustion
        } else if lower.contains("down") || lower.contains("disconnect") || lower.contains("failed") {
            AnomalyType::UnexpectedState
        } else if lower.contains("error") {
            AnomalyType::ErrorCondition
        } else if lower.contains("warning") {
            AnomalyType::WarningCondition
        } else if lower.contains("high") || lower.contains("exceed") || lower.contains("critical") {
            AnomalyType::ThresholdExceeded
        } else if lower.contains("drop") || lower.contains("increment") {
            AnomalyType::CounterIncrement
        } else if lower.contains("mismatch") || lower.contains("sync") {
            AnomalyType::Inconsistency
        } else if lower.contains("missing") || lower.contains("not found") {
            AnomalyType::MissingData
        } else {
            AnomalyType::WarningCondition
        }
    }
    
    /// Format metric value for display
    fn format_metric_value(&self, value: &MetricData, unit: &Option<String>) -> String {
        let unit_str = unit.as_deref().unwrap_or("");
        match value {
            MetricData::Integer(v) => format!("{}{}", v, unit_str),
            MetricData::Float(v) => format!("{:.2}{}", v, unit_str),
            MetricData::Percentage(v) => format!("{:.1}%", v),
            MetricData::Boolean(v) => if *v { "Yes".into() } else { "No".into() },
            MetricData::String(s) => s.clone(),
            MetricData::Duration(v) => format!("{:.1}s", v),
            MetricData::Bytes(v) => self.format_bytes(*v),
            MetricData::Rate(v) => format!("{:.2}/s", v),
        }
    }
    
    /// Format bytes with appropriate unit
    fn format_bytes(&self, bytes: u64) -> String {
        const KB: u64 = 1024;
        const MB: u64 = KB * 1024;
        const GB: u64 = MB * 1024;
        const TB: u64 = GB * 1024;
        
        if bytes >= TB {
            format!("{:.2} TB", bytes as f64 / TB as f64)
        } else if bytes >= GB {
            format!("{:.2} GB", bytes as f64 / GB as f64)
        } else if bytes >= MB {
            format!("{:.2} MB", bytes as f64 / MB as f64)
        } else if bytes >= KB {
            format!("{:.2} KB", bytes as f64 / KB as f64)
        } else {
            format!("{} B", bytes)
        }
    }
    
    /// Generate insights from command analysis
    fn generate_command_insights(
        &self,
        metrics: &HashMap<String, MetricValue>,
        anomalies: &[Anomaly],
        command: &str,
    ) -> Vec<Insight> {
        let mut insights = Vec::new();
        let mut insight_counter = 0;
        
        // Generate insights from critical/high anomalies
        for anomaly in anomalies.iter().filter(|a| matches!(a.severity, Severity::Critical | Severity::High)) {
            insight_counter += 1;
            
            let category = self.categorize_insight(&anomaly.anomaly_type, command);
            
            insights.push(Insight {
                id: format!("insight-cmd-{}", insight_counter),
                category,
                severity: anomaly.severity,
                title: anomaly.title.clone(),
                description: anomaly.description.clone(),
                technical_detail: Some(format!("Detected value: {}", anomaly.value)),
                evidence: vec![Evidence {
                    command_id: String::new(), // Will be populated later
                    excerpt: anomaly.value.clone(),
                    line_range: anomaly.line_number.map(|ln| (ln, ln)),
                    highlighted: None,
                    explanation: anomaly.recommendation.clone(),
                }],
                kb_articles: Vec::new(),
                suggested_actions: vec![SuggestedAction {
                    priority: 1,
                    title: "Investigate".into(),
                    steps: vec![anomaly.recommendation.clone()],
                    commands: Vec::new(),
                    impact: super::ActionImpact::Low,
                    risk: super::ActionRisk::None,
                    requires_maintenance_window: false,
                }],
                confidence: 0.9,
                related_commands: vec![command.to_string()],
                tags: vec![category.display_name().to_lowercase().replace(' ', "-")],
            });
        }
        
        // Generate insights from metric thresholds
        for (name, metric) in metrics {
            if matches!(metric.status, MetricStatus::Critical | MetricStatus::Warning) {
                insight_counter += 1;
                
                let severity = match metric.status {
                    MetricStatus::Critical => Severity::Critical,
                    MetricStatus::Warning => Severity::Medium,
                    _ => continue,
                };
                
                insights.push(Insight {
                    id: format!("insight-metric-{}", insight_counter),
                    category: InsightCategory::Resources,
                    severity,
                    title: format!("{} threshold exceeded", name.replace('_', " ")),
                    description: format!(
                        "{} is currently at {} which exceeds the {} threshold",
                        name.replace('_', " "),
                        self.format_metric_value(&metric.value, &metric.unit),
                        if severity == Severity::Critical { "critical" } else { "warning" }
                    ),
                    technical_detail: metric.thresholds.as_ref().map(|t| {
                        format!("Warning: {:?}, Critical: {:?}", t.warning, t.critical)
                    }),
                    evidence: Vec::new(),
                    kb_articles: Vec::new(),
                    suggested_actions: vec![SuggestedAction {
                        priority: if severity == Severity::Critical { 1 } else { 2 },
                        title: format!("Reduce {} utilization", name.replace('_', " ")),
                        steps: vec![
                            format!("Monitor {} over time to identify trends", name.replace('_', " ")),
                            "Identify contributing factors".into(),
                            "Implement appropriate remediation".into(),
                        ],
                        commands: Vec::new(),
                        impact: super::ActionImpact::Medium,
                        risk: super::ActionRisk::Low,
                        requires_maintenance_window: false,
                    }],
                    confidence: 0.95,
                    related_commands: vec![command.to_string()],
                    tags: vec!["resources".into(), "threshold".into()],
                });
            }
        }
        
        insights
    }
    
    /// Categorize insight based on anomaly type and command
    fn categorize_insight(&self, anomaly_type: &AnomalyType, command: &str) -> InsightCategory {
        let cmd_lower = command.to_lowercase();
        
        // Command-based categorization
        if cmd_lower.contains("resource") || cmd_lower.contains("cpu") || cmd_lower.contains("memory") {
            return InsightCategory::Resources;
        }
        if cmd_lower.contains("high-availability") || cmd_lower.contains("ha ") {
            return InsightCategory::HighAvailability;
        }
        if cmd_lower.contains("interface") || cmd_lower.contains("routing") || cmd_lower.contains("bgp") || cmd_lower.contains("ospf") {
            return InsightCategory::Connectivity;
        }
        if cmd_lower.contains("security") || cmd_lower.contains("threat") || cmd_lower.contains("wildfire") {
            return InsightCategory::Security;
        }
        if cmd_lower.contains("logging") || cmd_lower.contains("log ") {
            return InsightCategory::Logging;
        }
        if cmd_lower.contains("vpn") || cmd_lower.contains("global-protect") || cmd_lower.contains("ipsec") {
            return InsightCategory::Connectivity;
        }
        if cmd_lower.contains("session") {
            return InsightCategory::Performance;
        }
        if cmd_lower.contains("config") {
            return InsightCategory::Configuration;
        }
        
        // Anomaly-type-based categorization
        match anomaly_type {
            AnomalyType::ResourceExhaustion | AnomalyType::ThresholdExceeded => InsightCategory::Resources,
            AnomalyType::ErrorCondition | AnomalyType::UnexpectedState => InsightCategory::Troubleshooting,
            AnomalyType::CounterIncrement => InsightCategory::Performance,
            AnomalyType::Inconsistency => InsightCategory::Configuration,
            _ => InsightCategory::Troubleshooting,
        }
    }
    
    /// Convert anomalies to findings
    fn anomalies_to_findings(&self, anomalies: &[Anomaly], command_id: &str) -> Vec<Finding> {
        use crate::core::findings::FindingCategory;
        anomalies.iter().map(|anomaly| {
            Finding {
                id: format!("{}-{}", command_id, anomaly.id),
                timestamp: Utc::now(),
                bucket: BucketType::IdentityEnvironment, // Will be set properly by caller
                command: command_id.to_string(),
                severity: anomaly.severity,
                category: match anomaly.anomaly_type {
                    AnomalyType::ResourceExhaustion => FindingCategory::ResourceExhaustion,
                    AnomalyType::ThresholdExceeded => FindingCategory::PerformanceDegradation,
                    AnomalyType::ErrorCondition => FindingCategory::ConfigurationError,
                    AnomalyType::UnexpectedState => FindingCategory::ConfigurationError,
                    AnomalyType::WarningCondition => FindingCategory::ConfigurationError,
                    AnomalyType::MissingData => FindingCategory::ConfigurationError,
                    AnomalyType::Inconsistency => FindingCategory::ConfigurationError,
                    AnomalyType::CounterIncrement => FindingCategory::PerformanceDegradation,
                    AnomalyType::BelowMinimum => FindingCategory::PerformanceDegradation,
                },
                title: anomaly.title.clone(),
                description: anomaly.description.clone(),
                evidence: anomaly.value.clone(),
                recommendation: anomaly.recommendation.clone(),
                kb_articles: Vec::new(),
                auto_remediation: None,
                trend: None,
                correlated_findings: Vec::new(),
            }
        }).collect()
    }
    
    /// Add custom anomaly patterns from command definitions
    pub fn add_patterns_from_command(&mut self, command: &DiagnosticCommand) {
        for pattern in &command.anomaly_patterns {
            if let Ok(regex) = Regex::new(&pattern.pattern) {
                self.anomaly_patterns.push(CompiledAnomalyPattern {
                    name: pattern.name.clone(),
                    regex,
                    severity: pattern.severity,
                    description: pattern.description.clone(),
                    recommendation: pattern.recommendation.clone(),
                    kb_article: pattern.kb_article.clone(),
                    applicable_commands: vec![command.command.clone()],
                });
            }
        }
    }
}

impl Default for CommandAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_ip_address_pattern() {
        assert!(RE_IP_ADDRESS.is_match("192.168.1.1"));
        assert!(RE_IP_ADDRESS.is_match("10.0.0.1/24"));
        assert!(!RE_IP_ADDRESS.is_match("999.999.999.999"));
    }
    
    #[test]
    fn test_interface_pattern() {
        assert!(RE_INTERFACE.is_match("ethernet1/1"));
        assert!(RE_INTERFACE.is_match("ae1"));
        assert!(RE_INTERFACE.is_match("loopback1"));
        assert!(RE_INTERFACE.is_match("tunnel.100"));
    }
    
    #[test]
    fn test_percentage_pattern() {
        assert!(RE_PERCENTAGE.is_match("75%"));
        assert!(RE_PERCENTAGE.is_match("99.5 %"));
    }
    
    #[test]
    fn test_metric_extraction() {
        let analyzer = CommandAnalyzer::new();
        let output = "dp cpu: 45%\nmemory usage: 60%\nactive sessions: 50000";
        let metrics = analyzer.extract_metrics(output, "show running resource-monitor");
        
        assert!(!metrics.is_empty());
    }
}
