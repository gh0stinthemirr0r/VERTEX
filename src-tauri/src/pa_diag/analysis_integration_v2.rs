//! ═══════════════════════════════════════════════════════════════════════════════════════════════════
//! PA-DIAGNOSTICS - Analysis Integration V2.1 (Evolved)
//! ═══════════════════════════════════════════════════════════════════════════════════════════════════
//!
//! EVOLUTION NOTES:
//! - Comprehensive metric extraction for ALL diagnostic loop commands
//! - Enhanced regex patterns for real PAN-OS output formats
//! - Command-specific extraction strategies
//! - Intelligent delta tracking for counter metrics
//! - Holistic integration with V2.1 analysis engine
//!
//! SUPPORTED COMMANDS:
//! - show counter global filter delta yes (all counters)
//! - show running resource-monitor second last 60 (CPU, memory, sessions, throughput)
//! - show session packet-buffer-protection (PBP metrics)
//! - show running resource-monitor ingress-backlogs (backlog counters)
//! - debug dataplane pow performance all (POW utilization)
//! - debug dataplane pool statistics (memory pool stats)
//! - debug dataplane pow status (POW status details)
//! - show session info (session counts and limits)
//! - show system resources (system CPU/memory)
//! - show counter global filter delta yes | match "threat|..." (threat counters)
//!
//! Designed for Palo Alto Networks firewall diagnostic analysis.

use super::analysis_engine_v2::*;
use super::diagnostics::{CommandResult, DiagnosticSummary};
use once_cell::sync::Lazy;
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// COMPREHENSIVE REGEX PATTERNS - ORGANIZED BY COMMAND OUTPUT
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

// ───────────────────────────────────────────────────────────────────────────────────────────────────
// GLOBAL COUNTER PATTERNS (show counter global)
// Format: counter_name    value    rate    severity    category    aspect    description
// ───────────────────────────────────────────────────────────────────────────────────────────────────

/// pkt_inconsist - Critical packet buffer lifecycle indicator
static PKT_INCONSIST_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?m)^\s*pkt_inconsist\s+(\d+)").unwrap());

/// pkt_sent/recv/alloc/free - Packet buffer traffic counters
static PKT_SENT_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?m)^\s*pkt_sent\s+(\d+)").unwrap());
static PKT_RECV_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?m)^\s*pkt_recv\s+(\d+)").unwrap());
static PKT_ALLOC_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?m)^\s*pkt_alloc\s+(\d+)").unwrap());
static PKT_FREE_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?m)^\s*pkt_free\s+(\d+)").unwrap());

/// Packet buffer specific counters
static PKTBUF_FULL_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?m)^\s*pktbuf_full\s+(\d+)").unwrap());
static PKTBUF_LWM_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?m)^\s*(?:pktbuf_lwm|packet_buffer_lwm)\s+(\d+)").unwrap());
static FLOW_POLICY_PKTBUF_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?m)^\s*flow_policy_pktbuf(?:_denied)?\s+(\d+)").unwrap());

/// Drop/discard counters (various types in counter output)
static FLOW_DROP_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?m)^\s*(?:flow_)?(?:fwd_)?(?:l3_)?drop(?:ped)?\s+(\d+)").unwrap());
static FLOW_DISCARD_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?m)^\s*(?:flow_)?discard(?:ed)?\s+(\d+)").unwrap());
static FLOW_AGED_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?m)^\s*(?:flow_)?aged(?:_out)?\s+(\d+)").unwrap());
static FLOW_DENIED_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?m)^\s*(?:flow_)?(?:action_)?deny(?:_policy)?\s+(\d+)").unwrap());

/// Threat counters (from filtered output)
static THREAT_DETECT_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?m)^\s*threat(?:_detect(?:ion)?|_block(?:ed)?|_alert)?\s+(\d+)").unwrap());
static VIRUS_DETECT_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?m)^\s*virus(?:_detect(?:ed)?|_block(?:ed)?)?\s+(\d+)").unwrap());
static SPYWARE_DETECT_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?m)^\s*spyware(?:_detect(?:ed)?|_block(?:ed)?)?\s+(\d+)").unwrap());
static VULNERABILITY_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?m)^\s*vulnerability(?:_detect(?:ed)?|_block(?:ed)?)?\s+(\d+)").unwrap());
static WILDFIRE_RE: Lazy<Regex> =
    Lazy::new(|| Regex::new(r"(?m)^\s*wildfire(?:_detect(?:ed)?|_upload(?:ed)?|_verdict)?\s+(\d+)").unwrap());

// ───────────────────────────────────────────────────────────────────────────────────────────────────
// RESOURCE MONITOR PATTERNS (show running resource-monitor second last 60)
// Format varies - multiline output with sections for CPU, memory, etc.
// ───────────────────────────────────────────────────────────────────────────────────────────────────

/// CPU patterns - tightened for PAN-OS resource-monitor output
static CPU_DP_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches specific DP CPU patterns like "dp0: 45%", "dp0 cpu utilization: 45%", or "Dataplane CPU: 45%"
    Regex::new(r"(?i)(?:dp\d*[\s:_-]*(?:cpu[\s:_-]*(?:util(?:ization)?|usage)?[\s:_-]*)?|dataplane[\s_-]*(?:\d+[\s_-]*)?cpu[\s:_-]*(?:util(?:ization)?|usage)?[\s:_-]*)(\d+(?:\.\d+)?)\s*%").unwrap()
});
static CPU_MP_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches specific MP CPU patterns like "mp: 25%" or "Management Plane CPU: 25%"
    Regex::new(r"(?i)(?:mp[\s:_-]*(?:cpu[\s:_-]*)?|management[\s_-]*(?:plane[\s_-]*)?cpu[\s:_-]*)(\d+(?:\.\d+)?)\s*%").unwrap()
});

/// Memory patterns - tightened for specific output formats
static MEMORY_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "Memory: 78%", "Memory utilization: 45%", or "mem used: 45%"
    Regex::new(r"(?i)(?:memory|mem)(?:[\s_-]*(?:util(?:ization)?|used|usage))?[\s:_-]+(\d+(?:\.\d+)?)\s*%").unwrap()
});
static MEMORY_AVAILABLE_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "Memory available: 12345 MB" with explicit unit
    Regex::new(r"(?i)(?:memory|mem)[\s_-]*(?:avail(?:able)?|free)[\s:_-]+(\d+(?:\.\d+)?)\s*(?:mb|gb|kb)").unwrap()
});
static SWAP_USED_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "Swap used: 10%" with explicit percentage
    Regex::new(r"(?i)swap[\s_-]*used[\s:_-]+(\d+(?:\.\d+)?)\s*%").unwrap()
});

/// Session patterns - tightened to match specific PAN-OS output formats
static SESSION_COUNT_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "Number of sessions: 12345" or "active sessions: 12345" or specific column values
    Regex::new(r"(?i)(?:number[\s_-]*of[\s_-]*(?:active[\s_-]*)?sessions|active[\s_-]*sessions|num[\s_-]*active)[\s:_-]+(\d+)").unwrap()
});
static SESSION_MAX_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "Maximum supported sessions: 12345" or "Session table capacity: 12345"
    Regex::new(r"(?i)(?:max(?:imum)?[\s_-]*(?:supported[\s_-]*)?sessions|session[\s_-]*(?:table[\s_-]*)?capacity)[\s:_-]+(\d+)").unwrap()
});
static SESSION_UTIL_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "Session utilization: 45%" or "session table utilization: 45.5%"
    Regex::new(r"(?i)session[\s_-]*(?:table[\s_-]*)?util(?:ization)?[\s:_-]+(\d+(?:\.\d+)?)\s*%").unwrap()
});
static CPS_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "CPS: 1234" or "connections per second: 1234"
    Regex::new(r"(?i)(?:cps|connections?[\s_-]*per[\s_-]*sec(?:ond)?|new[\s_-]*cps)[\s:_-]+(\d+)").unwrap()
});

/// Throughput patterns
static THROUGHPUT_MBPS_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(?:throughput|thruput|bw|bandwidth)[\s:_-]*(\d+(?:\.\d+)?)\s*(?:mbps|mb/?s)").unwrap()
});
static THROUGHPUT_GBPS_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(?:throughput|thruput|bw|bandwidth)[\s:_-]*(\d+(?:\.\d+)?)\s*(?:gbps|gb/?s)").unwrap()
});
static THROUGHPUT_KBPS_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(?:throughput|thruput|bw|bandwidth)[\s:_-]*(\d+(?:\.\d+)?)\s*(?:kbps|kb/?s)").unwrap()
});

// ───────────────────────────────────────────────────────────────────────────────────────────────────
// PBP PATTERNS (show session packet-buffer-protection)
// ───────────────────────────────────────────────────────────────────────────────────────────────────

static PBP_ACTIVATED_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "PBP activated: 5" or "packet-buffer-protection activated: 5"
    Regex::new(r"(?i)(?:pbp|packet[\s_-]*buffer[\s_-]*protection)[\s_-]*(?:times[\s_-]*)?activated[\s:_-]+(\d+)").unwrap()
});
static PBP_THRESHOLD_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "PBP threshold: 80" or "activate threshold: 80%"
    Regex::new(r"(?i)(?:pbp[\s_-]*|activate[\s_-]*)threshold[\s:_-]+(\d+)").unwrap()
});
static PBP_MAX_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "max buffers: 12345" or "maximum packet buffers: 12345"
    Regex::new(r"(?i)max(?:imum)?[\s_-]*(?:packet[\s_-]*)?buffers?[\s:_-]+(\d+)").unwrap()
});
static BUFFER_UTIL_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "buffer utilization: 45%" with explicit percent
    Regex::new(r"(?i)(?:packet[\s_-]*)?buffer[\s_-]*(?:util(?:ization)?|usage)[\s:_-]+(\d+(?:\.\d+)?)\s*%").unwrap()
});
static PBP_LATENCY_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "latency: 123 usec" with explicit unit
    Regex::new(r"(?i)(?:pbp[\s_-]*)?latency[\s:_-]+(\d+(?:\.\d+)?)\s*(?:ms|usec|us)").unwrap()
});

// ───────────────────────────────────────────────────────────────────────────────────────────────────
// INGRESS BACKLOG PATTERNS (show running resource-monitor ingress-backlogs)
// ───────────────────────────────────────────────────────────────────────────────────────────────────

static INGRESS_BACKLOG_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(?:ingress[\s_-]*)?backlog[\s:_-]*(\d+)").unwrap()
});
static EGRESS_BACKLOG_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)egress[\s_-]*backlog[\s:_-]*(\d+)").unwrap()
});
static QUEUE_DEPTH_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(?:queue|q)[\s_-]*depth[\s:_-]*(\d+)").unwrap()
});
static QUEUE_DROPS_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(?:queue|q)[\s_-]*(?:drop(?:s|ped)?|discard(?:s|ed)?)[\s:_-]*(\d+)").unwrap()
});

// ───────────────────────────────────────────────────────────────────────────────────────────────────
// POW PATTERNS (debug dataplane pow performance all, pow status)
// ───────────────────────────────────────────────────────────────────────────────────────────────────

static POW_UTIL_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)pow[\s:_-]*(?:util(?:ization)?|usage|load)[\s:_-]*(\d+(?:\.\d+)?)\s*%?").unwrap()
});
static POW_PACKETS_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)pow[\s:_-]*(?:packets?|pkts?)[\s:_-]*(\d+)").unwrap()
});
static POW_CYCLES_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)pow[\s:_-]*cycles[\s:_-]*(\d+)").unwrap()
});
static POW_LATENCY_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)pow[\s:_-]*latency[\s:_-]*(\d+(?:\.\d+)?)\s*(?:us|usec|ns)?").unwrap()
});

// ───────────────────────────────────────────────────────────────────────────────────────────────────
// POOL STATISTICS PATTERNS (debug dataplane pool statistics)
// ───────────────────────────────────────────────────────────────────────────────────────────────────

static POOL_USED_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "pool used: 12345" or "buffers used: 12345"
    Regex::new(r"(?i)(?:pool|buffer)s?[\s_-]*used[\s:_-]+(\d+)").unwrap()
});
static POOL_FREE_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "pool free: 12345" or "buffers free: 12345"
    Regex::new(r"(?i)(?:pool|buffer)s?[\s_-]*free[\s:_-]+(\d+)").unwrap()
});
static POOL_TOTAL_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "pool total: 12345" or "total buffers: 12345"
    Regex::new(r"(?i)(?:(?:pool|buffer)s?[\s_-]*total|total[\s_-]*(?:pool|buffer)s?)[\s:_-]+(\d+)").unwrap()
});
static POOL_UTIL_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "pool utilization: 45%" with explicit percentage
    Regex::new(r"(?i)pool[\s_-]*util(?:ization)?[\s:_-]+(\d+(?:\.\d+)?)\s*%").unwrap()
});

// ───────────────────────────────────────────────────────────────────────────────────────────────────
// SESSION INFO PATTERNS (show session info)
// ───────────────────────────────────────────────────────────────────────────────────────────────────

static SESSION_TCP_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "TCP sessions: 12345" or "TCP: 12345" in session context
    Regex::new(r"(?i)tcp[\s_-]*(?:sessions?|count)[\s:_-]+(\d+)").unwrap()
});
static SESSION_UDP_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "UDP sessions: 12345" or "UDP: 12345" in session context
    Regex::new(r"(?i)udp[\s_-]*(?:sessions?|count)[\s:_-]+(\d+)").unwrap()
});
static SESSION_ICMP_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "ICMP sessions: 123" or "ICMP: 123" in session context
    Regex::new(r"(?i)icmp[\s_-]*(?:sessions?|count)[\s:_-]+(\d+)").unwrap()
});
static SESSION_PREDICT_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "Predicted sessions: 12345"
    Regex::new(r"(?i)predict(?:ed)?[\s_-]*sessions?[\s:_-]+(\d+)").unwrap()
});

// ───────────────────────────────────────────────────────────────────────────────────────────────────
// SYSTEM RESOURCES PATTERNS (show system resources)
// ───────────────────────────────────────────────────────────────────────────────────────────────────

static SYS_CPU_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "CPU: 45%" or "CPU usage: 45%" - requires explicit percentage
    Regex::new(r"(?i)cpu[\s_-]*(?:usage|util(?:ization)?)[\s:_-]+(\d+(?:\.\d+)?)\s*%").unwrap()
});
static SYS_LOAD_1_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "load average: 1.23, 2.34, 3.45" - first value is 1-min
    Regex::new(r"(?i)load[\s_-]*average[\s:_-]+(\d+(?:\.\d+)?)").unwrap()
});
static SYS_LOAD_5_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches second value in "load average: 1.23, 2.34, 3.45"
    Regex::new(r"(?i)load[\s_-]*average[\s:_-]+\d+(?:\.\d+)?,\s*(\d+(?:\.\d+)?)").unwrap()
});
static SYS_LOAD_15_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches third value in "load average: 1.23, 2.34, 3.45"
    Regex::new(r"(?i)load[\s_-]*average[\s:_-]+\d+(?:\.\d+)?,\s*\d+(?:\.\d+)?,\s*(\d+(?:\.\d+)?)").unwrap()
});
static SYS_MEM_TOTAL_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "Mem total: 12345 MB" - requires explicit unit
    Regex::new(r"(?i)(?:mem(?:ory)?|total[\s_-]*mem(?:ory)?)[\s_-]*total[\s:_-]+(\d+)\s*(?:mb|gb|kb)").unwrap()
});
static SYS_MEM_USED_RE: Lazy<Regex> = Lazy::new(|| {
    // Matches "Mem used: 8000 MB" - requires explicit unit
    Regex::new(r"(?i)mem(?:ory)?[\s_-]*used[\s:_-]+(\d+)\s*(?:mb|gb|kb)").unwrap()
});

// ───────────────────────────────────────────────────────────────────────────────────────────────────
// HA PATTERNS (for context) - Textual state extraction for future HA health tracking
// These patterns extract textual state values (not numeric), used for HA state monitoring
// ───────────────────────────────────────────────────────────────────────────────────────────────────

#[allow(dead_code)] // Reserved for future HA state tracking feature
static HA_STATE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)(?:ha[\s_-]*)?state[\s:_-]*(active|passive|active-primary|active-secondary|tentative|suspended|non-functional|initial)").unwrap()
});
#[allow(dead_code)] // Reserved for future HA peer state tracking feature
static HA_PEER_STATE_RE: Lazy<Regex> = Lazy::new(|| {
    Regex::new(r"(?i)peer[\s_-]*state[\s:_-]*(active|passive|active-primary|active-secondary|tentative|suspended|non-functional|initial|unknown)").unwrap()
});

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// METRIC DEFINITIONS - COMPREHENSIVE CATALOG
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

/// Metric definition with extraction rules and analysis hints
/// Note: Some fields are reserved for future analysis enhancements (counter/gauge tracking, health scoring)
#[allow(dead_code)]
#[derive(Debug, Clone)]
struct MetricDefinition {
    name: &'static str,
    display_name: &'static str,
    unit: &'static str,
    regex: &'static Lazy<Regex>,
    is_counter: bool,        // If true, track deltas (monotonically increasing)
    is_gauge: bool,          // If true, can go up and down
    higher_is_worse: bool,   // For health scoring
    category: MetricCategory,
    command_hint: &'static str, // Which command typically provides this
}

#[derive(Debug, Clone, PartialEq)]
enum MetricCategory {
    PacketBuffer,
    Resource,
    Session,
    Network,
    Security,
    Performance,
    Memory,
    Dataplane,
}

/// Complete metric definitions catalog - ALL extractable metrics
const METRIC_DEFINITIONS: &[MetricDefinition] = &[
    // ═══ PACKET BUFFER / COUNTER METRICS ═══
    MetricDefinition {
        name: "pkt_inconsist",
        display_name: "Packet Inconsistency",
        unit: "count",
        regex: &PKT_INCONSIST_RE,
        is_counter: true,
        is_gauge: false,
        higher_is_worse: true,
        category: MetricCategory::PacketBuffer,
        command_hint: "show counter global",
    },
    MetricDefinition {
        name: "pkt_sent",
        display_name: "Packets Sent",
        unit: "count",
        regex: &PKT_SENT_RE,
        is_counter: true,
        is_gauge: false,
        higher_is_worse: false,
        category: MetricCategory::PacketBuffer,
        command_hint: "show counter global",
    },
    MetricDefinition {
        name: "pkt_recv",
        display_name: "Packets Received",
        unit: "count",
        regex: &PKT_RECV_RE,
        is_counter: true,
        is_gauge: false,
        higher_is_worse: false,
        category: MetricCategory::PacketBuffer,
        command_hint: "show counter global",
    },
    MetricDefinition {
        name: "pkt_alloc",
        display_name: "Packets Allocated",
        unit: "count",
        regex: &PKT_ALLOC_RE,
        is_counter: true,
        is_gauge: false,
        higher_is_worse: false,
        category: MetricCategory::PacketBuffer,
        command_hint: "show counter global",
    },
    MetricDefinition {
        name: "pkt_free",
        display_name: "Packets Freed",
        unit: "count",
        regex: &PKT_FREE_RE,
        is_counter: true,
        is_gauge: false,
        higher_is_worse: false,
        category: MetricCategory::PacketBuffer,
        command_hint: "show counter global",
    },
    MetricDefinition {
        name: "pktbuf_full",
        display_name: "Packet Buffer Full Events",
        unit: "count",
        regex: &PKTBUF_FULL_RE,
        is_counter: true,
        is_gauge: false,
        higher_is_worse: true,
        category: MetricCategory::PacketBuffer,
        command_hint: "show counter global",
    },
    MetricDefinition {
        name: "pktbuf_lwm",
        display_name: "Packet Buffer Low Watermark",
        unit: "count",
        regex: &PKTBUF_LWM_RE,
        is_counter: true,
        is_gauge: false,
        higher_is_worse: true,
        category: MetricCategory::PacketBuffer,
        command_hint: "show counter global",
    },
    MetricDefinition {
        name: "flow_policy_pktbuf",
        display_name: "Flow Policy Packet Buffer",
        unit: "count",
        regex: &FLOW_POLICY_PKTBUF_RE,
        is_counter: true,
        is_gauge: false,
        higher_is_worse: true,
        category: MetricCategory::PacketBuffer,
        command_hint: "show counter global",
    },
    
    // ═══ DROP/DISCARD COUNTERS ═══
    MetricDefinition {
        name: "flow_drop",
        display_name: "Flow Drops",
        unit: "count",
        regex: &FLOW_DROP_RE,
        is_counter: true,
        is_gauge: false,
        higher_is_worse: true,
        category: MetricCategory::Network,
        command_hint: "show counter global",
    },
    MetricDefinition {
        name: "flow_discard",
        display_name: "Flow Discards",
        unit: "count",
        regex: &FLOW_DISCARD_RE,
        is_counter: true,
        is_gauge: false,
        higher_is_worse: true,
        category: MetricCategory::Network,
        command_hint: "show counter global",
    },
    MetricDefinition {
        name: "flow_aged",
        display_name: "Flow Aged Out",
        unit: "count",
        regex: &FLOW_AGED_RE,
        is_counter: true,
        is_gauge: false,
        higher_is_worse: false, // Normal behavior
        category: MetricCategory::Network,
        command_hint: "show counter global",
    },
    MetricDefinition {
        name: "flow_denied",
        display_name: "Flow Denied",
        unit: "count",
        regex: &FLOW_DENIED_RE,
        is_counter: true,
        is_gauge: false,
        higher_is_worse: false, // May be expected policy behavior
        category: MetricCategory::Security,
        command_hint: "show counter global",
    },
    
    // ═══ RESOURCE / CPU METRICS ═══
    MetricDefinition {
        name: "cpu_dp",
        display_name: "Dataplane CPU",
        unit: "%",
        regex: &CPU_DP_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: true,
        category: MetricCategory::Resource,
        command_hint: "show running resource-monitor",
    },
    MetricDefinition {
        name: "cpu_mp",
        display_name: "Management Plane CPU",
        unit: "%",
        regex: &CPU_MP_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: true,
        category: MetricCategory::Resource,
        command_hint: "show running resource-monitor",
    },
    MetricDefinition {
        name: "sys_cpu",
        display_name: "System CPU",
        unit: "%",
        regex: &SYS_CPU_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: true,
        category: MetricCategory::Resource,
        command_hint: "show system resources",
    },
    MetricDefinition {
        name: "load_1min",
        display_name: "Load Average (1 min)",
        unit: "load",
        regex: &SYS_LOAD_1_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: true,
        category: MetricCategory::Resource,
        command_hint: "show system resources",
    },
    MetricDefinition {
        name: "load_5min",
        display_name: "Load Average (5 min)",
        unit: "load",
        regex: &SYS_LOAD_5_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: true,
        category: MetricCategory::Resource,
        command_hint: "show system resources",
    },
    MetricDefinition {
        name: "load_15min",
        display_name: "Load Average (15 min)",
        unit: "load",
        regex: &SYS_LOAD_15_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: true,
        category: MetricCategory::Resource,
        command_hint: "show system resources",
    },
    
    // ═══ MEMORY METRICS ═══
    MetricDefinition {
        name: "memory_util",
        display_name: "Memory Utilization",
        unit: "%",
        regex: &MEMORY_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: true,
        category: MetricCategory::Memory,
        command_hint: "show running resource-monitor",
    },
    MetricDefinition {
        name: "memory_available",
        display_name: "Memory Available",
        unit: "MB",
        regex: &MEMORY_AVAILABLE_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: false,
        category: MetricCategory::Memory,
        command_hint: "show system resources",
    },
    MetricDefinition {
        name: "swap_used",
        display_name: "Swap Used",
        unit: "%",
        regex: &SWAP_USED_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: true,
        category: MetricCategory::Memory,
        command_hint: "show system resources",
    },
    
    // ═══ SESSION METRICS ═══
    MetricDefinition {
        name: "sessions",
        display_name: "Active Sessions",
        unit: "count",
        regex: &SESSION_COUNT_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: false,
        category: MetricCategory::Session,
        command_hint: "show session info",
    },
    MetricDefinition {
        name: "sessions_max",
        display_name: "Maximum Sessions",
        unit: "count",
        regex: &SESSION_MAX_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: false,
        category: MetricCategory::Session,
        command_hint: "show session info",
    },
    MetricDefinition {
        name: "session_util",
        display_name: "Session Table Utilization",
        unit: "%",
        regex: &SESSION_UTIL_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: true,
        category: MetricCategory::Session,
        command_hint: "show session info",
    },
    MetricDefinition {
        name: "cps",
        display_name: "Connections Per Second",
        unit: "cps",
        regex: &CPS_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: false,
        category: MetricCategory::Session,
        command_hint: "show running resource-monitor",
    },
    MetricDefinition {
        name: "sessions_tcp",
        display_name: "TCP Sessions",
        unit: "count",
        regex: &SESSION_TCP_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: false,
        category: MetricCategory::Session,
        command_hint: "show session info",
    },
    MetricDefinition {
        name: "sessions_udp",
        display_name: "UDP Sessions",
        unit: "count",
        regex: &SESSION_UDP_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: false,
        category: MetricCategory::Session,
        command_hint: "show session info",
    },
    MetricDefinition {
        name: "sessions_icmp",
        display_name: "ICMP Sessions",
        unit: "count",
        regex: &SESSION_ICMP_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: false,
        category: MetricCategory::Session,
        command_hint: "show session info",
    },
    
    // ═══ PBP METRICS ═══
    MetricDefinition {
        name: "pbp_activated",
        display_name: "PBP Activations",
        unit: "count",
        regex: &PBP_ACTIVATED_RE,
        is_counter: true,
        is_gauge: false,
        higher_is_worse: true,
        category: MetricCategory::PacketBuffer,
        command_hint: "show session packet-buffer-protection",
    },
    MetricDefinition {
        name: "pbp_threshold",
        display_name: "PBP Threshold",
        unit: "count",
        regex: &PBP_THRESHOLD_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: false,
        category: MetricCategory::PacketBuffer,
        command_hint: "show session packet-buffer-protection",
    },
    MetricDefinition {
        name: "buffer_util",
        display_name: "Buffer Utilization",
        unit: "%",
        regex: &BUFFER_UTIL_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: true,
        category: MetricCategory::PacketBuffer,
        command_hint: "show session packet-buffer-protection",
    },
    
    // ═══ BACKLOG METRICS ═══
    MetricDefinition {
        name: "ingress_backlog",
        display_name: "Ingress Backlog",
        unit: "count",
        regex: &INGRESS_BACKLOG_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: true,
        category: MetricCategory::Network,
        command_hint: "show running resource-monitor ingress-backlogs",
    },
    MetricDefinition {
        name: "egress_backlog",
        display_name: "Egress Backlog",
        unit: "count",
        regex: &EGRESS_BACKLOG_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: true,
        category: MetricCategory::Network,
        command_hint: "show running resource-monitor ingress-backlogs",
    },
    MetricDefinition {
        name: "queue_depth",
        display_name: "Queue Depth",
        unit: "count",
        regex: &QUEUE_DEPTH_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: true,
        category: MetricCategory::Network,
        command_hint: "show running resource-monitor ingress-backlogs",
    },
    MetricDefinition {
        name: "queue_drops",
        display_name: "Queue Drops",
        unit: "count",
        regex: &QUEUE_DROPS_RE,
        is_counter: true,
        is_gauge: false,
        higher_is_worse: true,
        category: MetricCategory::Network,
        command_hint: "show running resource-monitor ingress-backlogs",
    },
    
    // ═══ POW METRICS ═══
    MetricDefinition {
        name: "pow_util",
        display_name: "POW Utilization",
        unit: "%",
        regex: &POW_UTIL_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: true,
        category: MetricCategory::Dataplane,
        command_hint: "debug dataplane pow performance",
    },
    MetricDefinition {
        name: "pow_packets",
        display_name: "POW Packets",
        unit: "count",
        regex: &POW_PACKETS_RE,
        is_counter: true,
        is_gauge: false,
        higher_is_worse: false,
        category: MetricCategory::Dataplane,
        command_hint: "debug dataplane pow performance",
    },
    MetricDefinition {
        name: "pow_latency",
        display_name: "POW Latency",
        unit: "usec",
        regex: &POW_LATENCY_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: true,
        category: MetricCategory::Dataplane,
        command_hint: "debug dataplane pow performance",
    },
    
    // ═══ POOL STATISTICS ═══
    MetricDefinition {
        name: "pool_used",
        display_name: "Pool Used",
        unit: "count",
        regex: &POOL_USED_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: false,
        category: MetricCategory::Memory,
        command_hint: "debug dataplane pool statistics",
    },
    MetricDefinition {
        name: "pool_free",
        display_name: "Pool Free",
        unit: "count",
        regex: &POOL_FREE_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: false,
        category: MetricCategory::Memory,
        command_hint: "debug dataplane pool statistics",
    },
    MetricDefinition {
        name: "pool_util",
        display_name: "Pool Utilization",
        unit: "%",
        regex: &POOL_UTIL_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: true,
        category: MetricCategory::Memory,
        command_hint: "debug dataplane pool statistics",
    },
    
    // ═══ THROUGHPUT METRICS ═══
    MetricDefinition {
        name: "throughput_mbps",
        display_name: "Throughput (Mbps)",
        unit: "Mbps",
        regex: &THROUGHPUT_MBPS_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: false,
        category: MetricCategory::Performance,
        command_hint: "show running resource-monitor",
    },
    MetricDefinition {
        name: "throughput_gbps",
        display_name: "Throughput (Gbps)",
        unit: "Gbps",
        regex: &THROUGHPUT_GBPS_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: false,
        category: MetricCategory::Performance,
        command_hint: "show running resource-monitor",
    },
    
    // ═══ SECURITY / THREAT METRICS ═══
    MetricDefinition {
        name: "threats_detected",
        display_name: "Threats Detected",
        unit: "count",
        regex: &THREAT_DETECT_RE,
        is_counter: true,
        is_gauge: false,
        higher_is_worse: false, // Detecting is good
        category: MetricCategory::Security,
        command_hint: "show counter global | match threat",
    },
    MetricDefinition {
        name: "virus_detected",
        display_name: "Viruses Detected",
        unit: "count",
        regex: &VIRUS_DETECT_RE,
        is_counter: true,
        is_gauge: false,
        higher_is_worse: false,
        category: MetricCategory::Security,
        command_hint: "show counter global | match virus",
    },
    MetricDefinition {
        name: "spyware_detected",
        display_name: "Spyware Detected",
        unit: "count",
        regex: &SPYWARE_DETECT_RE,
        is_counter: true,
        is_gauge: false,
        higher_is_worse: false,
        category: MetricCategory::Security,
        command_hint: "show counter global | match spyware",
    },
    MetricDefinition {
        name: "vulnerability_detected",
        display_name: "Vulnerabilities Detected",
        unit: "count",
        regex: &VULNERABILITY_RE,
        is_counter: true,
        is_gauge: false,
        higher_is_worse: false,
        category: MetricCategory::Security,
        command_hint: "show counter global | match vulnerability",
    },
    MetricDefinition {
        name: "wildfire_detected",
        display_name: "WildFire Detections",
        unit: "count",
        regex: &WILDFIRE_RE,
        is_counter: true,
        is_gauge: false,
        higher_is_worse: false,
        category: MetricCategory::Security,
        command_hint: "show counter global | match wildfire",
    },

    // ═══ ADDITIONAL THROUGHPUT METRICS ═══
    MetricDefinition {
        name: "throughput_kbps",
        display_name: "Throughput (Kbps)",
        unit: "Kbps",
        regex: &THROUGHPUT_KBPS_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: false,
        category: MetricCategory::Performance,
        command_hint: "show running resource-monitor",
    },

    // ═══ ADDITIONAL PBP METRICS ═══
    MetricDefinition {
        name: "pbp_max_buffer",
        display_name: "PBP Maximum Buffers",
        unit: "count",
        regex: &PBP_MAX_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: false,
        category: MetricCategory::PacketBuffer,
        command_hint: "show session packet-buffer-protection",
    },
    MetricDefinition {
        name: "pbp_latency",
        display_name: "PBP Latency",
        unit: "ms",
        regex: &PBP_LATENCY_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: true,
        category: MetricCategory::PacketBuffer,
        command_hint: "show session packet-buffer-protection",
    },

    // ═══ ADDITIONAL POW METRICS ═══
    MetricDefinition {
        name: "pow_cycles",
        display_name: "POW Cycles",
        unit: "count",
        regex: &POW_CYCLES_RE,
        is_counter: true,
        is_gauge: false,
        higher_is_worse: false,
        category: MetricCategory::Dataplane,
        command_hint: "debug dataplane pow performance",
    },

    // ═══ ADDITIONAL POOL METRICS ═══
    MetricDefinition {
        name: "pool_total",
        display_name: "Pool Total",
        unit: "count",
        regex: &POOL_TOTAL_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: false,
        category: MetricCategory::Memory,
        command_hint: "debug dataplane pool statistics",
    },

    // ═══ ADDITIONAL SESSION METRICS ═══
    MetricDefinition {
        name: "sessions_predict",
        display_name: "Predicted Sessions",
        unit: "count",
        regex: &SESSION_PREDICT_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: false,
        category: MetricCategory::Session,
        command_hint: "show session info",
    },

    // ═══ ADDITIONAL SYSTEM MEMORY METRICS ═══
    MetricDefinition {
        name: "sys_mem_total",
        display_name: "System Memory Total",
        unit: "MB",
        regex: &SYS_MEM_TOTAL_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: false,
        category: MetricCategory::Memory,
        command_hint: "show system resources",
    },
    MetricDefinition {
        name: "sys_mem_used",
        display_name: "System Memory Used",
        unit: "MB",
        regex: &SYS_MEM_USED_RE,
        is_counter: false,
        is_gauge: true,
        higher_is_worse: true,
        category: MetricCategory::Memory,
        command_hint: "show system resources",
    },
];

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// ADVANCED METRIC EXTRACTION
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

/// Raw extracted metric point
/// Note: command_name and source_line are kept for debugging and diagnostic purposes
#[allow(dead_code)]
#[derive(Debug, Clone)]
struct RawMetricPoint {
    iteration: usize,
    value: f64,
    timestamp: String,
    command_name: String,
    source_line: Option<String>,  // For debugging
}

/// Command output context for smarter extraction
/// Note: category is kept for future command categorization features
#[allow(dead_code)]
#[derive(Debug, Clone)]
struct CommandContext {
    name: String,
    command: String,
    category: String,
    is_delta_command: bool,
}

impl CommandContext {
    fn from_result(result: &CommandResult) -> Self {
        let cmd_lower = result.command.to_lowercase();
        // Detect if this is a delta command
        let is_delta = cmd_lower.contains("delta yes") || cmd_lower.contains("filter delta");

        Self {
            name: result.name.clone(),
            command: result.command.clone(),
            category: result.category.clone(),
            is_delta_command: is_delta,
        }
    }

    /// Check if this command is likely to contain a specific metric type
    /// For counter metrics, we ONLY extract from delta commands to avoid
    /// mixing cumulative values (millions) with delta values (per-interval changes)
    fn is_relevant_for(&self, metric: &MetricDefinition) -> bool {
        let cmd_lower = self.command.to_lowercase();
        let name_lower = self.name.to_lowercase();

        // For counter metrics from global counters, only use delta commands
        // This prevents mixing cumulative values with delta values
        if metric.is_counter && metric.command_hint == "show counter global" {
            // Only extract counter metrics from delta commands
            if !self.is_delta_command {
                return false;
            }
        }
        
        match metric.category {
            MetricCategory::PacketBuffer => {
                cmd_lower.contains("counter") || 
                cmd_lower.contains("packet-buffer") ||
                name_lower.contains("pkt") ||
                name_lower.contains("buffer")
            }
            MetricCategory::Resource => {
                cmd_lower.contains("resource") || 
                cmd_lower.contains("system") ||
                name_lower.contains("cpu") ||
                name_lower.contains("resource")
            }
            MetricCategory::Session => {
                cmd_lower.contains("session") ||
                name_lower.contains("session")
            }
            MetricCategory::Network => {
                cmd_lower.contains("counter") ||
                cmd_lower.contains("backlog") ||
                name_lower.contains("backlog") ||
                name_lower.contains("drop")
            }
            MetricCategory::Security => {
                cmd_lower.contains("threat") ||
                cmd_lower.contains("virus") ||
                cmd_lower.contains("spyware") ||
                cmd_lower.contains("wildfire") ||
                name_lower.contains("threat")
            }
            MetricCategory::Performance => {
                cmd_lower.contains("resource") ||
                cmd_lower.contains("throughput") ||
                name_lower.contains("throughput")
            }
            MetricCategory::Memory => {
                cmd_lower.contains("resource") ||
                cmd_lower.contains("pool") ||
                cmd_lower.contains("system") ||
                name_lower.contains("memory") ||
                name_lower.contains("pool")
            }
            MetricCategory::Dataplane => {
                cmd_lower.contains("pow") ||
                cmd_lower.contains("dataplane") ||
                name_lower.contains("pow") ||
                name_lower.contains("dataplane")
            }
        }
    }
}

/// Extract all metrics from diagnostic summary with command context awareness
fn extract_all_metrics(summary: &DiagnosticSummary) -> HashMap<String, Vec<RawMetricPoint>> {
    let mut raw_metrics: HashMap<String, Vec<RawMetricPoint>> = HashMap::new();

    // Initialize containers
    for def in METRIC_DEFINITIONS {
        raw_metrics.insert(def.name.to_string(), Vec::new());
    }

    // IMPORTANT: Temporal ordering matters for trend analysis!
    // Loop runs FIRST (time T1, T2, ...), then Baseline runs LAST (time T_final)
    // So we assign iterations in temporal order:
    // - Loop iteration 1 → iteration 0
    // - Loop iteration 2 → iteration 1
    // - ...
    // - Baseline → iteration N (last)

    let num_loop_iterations = summary.loop_results.len();

    // Process loop results FIRST (they ran first temporally)
    log::debug!("Processing {} loop iterations (temporal order)", num_loop_iterations);
    for (loop_idx, results) in summary.loop_results.iter().enumerate() {
        log::debug!("  Loop {} -> iteration {}: {} results", loop_idx + 1, loop_idx, results.len());
        for result in results {
            let context = CommandContext::from_result(result);
            extract_metrics_from_result_with_context(result, loop_idx, &context, &mut raw_metrics);
        }
    }

    // Process baseline results LAST (they ran after loops)
    log::debug!("Processing {} baseline results -> iteration {}", summary.baseline_results.len(), num_loop_iterations);
    for result in &summary.baseline_results {
        let context = CommandContext::from_result(result);
        extract_metrics_from_result_with_context(result, num_loop_iterations, &context, &mut raw_metrics);
    }

    // Log extraction summary before cleanup
    let extraction_summary: Vec<_> = raw_metrics.iter()
        .filter(|(_, points)| !points.is_empty())
        .map(|(name, points)| format!("{}: {} points", name, points.len()))
        .collect();
    log::debug!("Extracted metrics before cleanup: {:?}", extraction_summary);

    // Remove empty metrics and sort by iteration
    raw_metrics.retain(|_, points| !points.is_empty());

    for points in raw_metrics.values_mut() {
        points.sort_by_key(|p| p.iteration);
        // Deduplicate - keep first value per iteration
        points.dedup_by_key(|p| p.iteration);
    }

    // Log final extraction summary
    let final_summary: Vec<_> = raw_metrics.iter()
        .map(|(name, points)| format!("{}: {} points", name, points.len()))
        .collect();
    log::debug!("Final extracted metrics: {:?}", final_summary);

    raw_metrics
}

/// Extract metrics with command context awareness
fn extract_metrics_from_result_with_context(
    result: &CommandResult,
    iteration: usize,
    context: &CommandContext,
    metrics: &mut HashMap<String, Vec<RawMetricPoint>>,
) {
    // Skip failed commands
    if !result.success {
        log::debug!("  Skipping failed command: {} (iteration {})", result.name, iteration);
        return;
    }

    // Log command being processed for loop iterations
    if iteration > 0 {
        log::debug!("  Processing loop command '{}' (iteration {}, output length: {} bytes)",
            result.name, iteration, result.output.len());
    }

    let mut extracted_count = 0;
    for def in METRIC_DEFINITIONS {
        // Only try to extract if command is relevant for this metric type
        if !context.is_relevant_for(def) {
            continue;
        }

        // Try all captures in case there are multiple matches
        for caps in def.regex.captures_iter(&result.output) {
            if let Ok(val) = caps[1].parse::<f64>() {
                // Sanity check - skip obviously bad values
                if val.is_nan() || val.is_infinite() || val < 0.0 {
                    continue;
                }

                // For percentage metrics, skip if > 100 (likely parsing error)
                if def.unit == "%" && val > 100.0 {
                    continue;
                }

                // For count metrics, skip absurdly large values (likely parsing error)
                // Most counters shouldn't exceed 10 billion in normal operation
                if def.unit == "count" && val > 10_000_000_000.0 {
                    log::debug!("    Skipping absurdly large count value: {} for {}", val, def.name);
                    continue;
                }

                // For load averages, skip if > 1000 (unrealistic)
                if def.unit == "load" && val > 1000.0 {
                    continue;
                }

                // For latency metrics, skip if > 1000000 (1 second in usec)
                if def.unit == "usec" && val > 1_000_000.0 {
                    continue;
                }

                if let Some(points) = metrics.get_mut(def.name) {
                    // Check if we already have a value for this iteration
                    if !points.iter().any(|p| p.iteration == iteration) {
                        points.push(RawMetricPoint {
                            iteration,
                            value: val,
                            timestamp: result.timestamp.clone(),
                            command_name: result.name.clone(),
                            source_line: caps.get(0).map(|m| m.as_str().to_string()),
                        });
                        extracted_count += 1;
                        if iteration > 0 {
                            log::debug!("    Extracted {}: {} (iteration {})", def.name, val, iteration);
                        }
                    }
                }

                // Only take first match for most metrics
                break;
            }
        }
    }

    if iteration > 0 && extracted_count == 0 {
        log::debug!("    No metrics extracted from '{}' (iteration {})", result.name, iteration);
    }
}

/// Special handling for show counter global output - extracts ALL counters
#[allow(dead_code)] // Reserved for enhanced counter extraction feature
fn extract_global_counters(output: &str) -> HashMap<String, f64> {
    let mut counters = HashMap::new();
    
    // Pattern: counter_name   value   rate   severity   category   aspect   description
    // Example: pkt_inconsist    12345   0/s   drop       resource   pktproc  Packet inconsistency detected
    let counter_re = Regex::new(
        r"(?m)^\s*([a-zA-Z][a-zA-Z0-9_]*)\s+(\d+)\s+"
    ).unwrap();
    
    for caps in counter_re.captures_iter(output) {
        if let (Some(name), Some(value)) = (caps.get(1), caps.get(2)) {
            if let Ok(val) = value.as_str().parse::<f64>() {
                counters.insert(name.as_str().to_string(), val);
            }
        }
    }
    
    counters
}

/// Special handling for resource monitor output - multi-line parsing
#[allow(dead_code)] // Reserved for enhanced resource monitor extraction
fn extract_resource_monitor_data(output: &str) -> HashMap<String, f64> {
    let mut data = HashMap::new();
    
    // Resource monitor has structured output, try to parse sections
    let lines: Vec<&str> = output.lines().collect();
    
    for line in &lines {
        let line_lower = line.to_lowercase();
        
        // CPU section
        if line_lower.contains("dp") && line_lower.contains("cpu") {
            if let Some(pct) = extract_percentage(line) {
                data.insert("cpu_dp".to_string(), pct);
            }
        }
        if line_lower.contains("mp") && line_lower.contains("cpu") {
            if let Some(pct) = extract_percentage(line) {
                data.insert("cpu_mp".to_string(), pct);
            }
        }
        
        // Memory section
        if line_lower.contains("memory") || line_lower.contains("mem ") {
            if let Some(pct) = extract_percentage(line) {
                if !data.contains_key("memory_util") {
                    data.insert("memory_util".to_string(), pct);
                }
            }
        }
        
        // Session section
        if line_lower.contains("session") && line_lower.contains("active") {
            if let Some(count) = extract_number(line) {
                data.insert("sessions".to_string(), count);
            }
        }
        
        // CPS
        if line_lower.contains("cps") || line_lower.contains("connections per") {
            if let Some(count) = extract_number(line) {
                data.insert("cps".to_string(), count);
            }
        }
    }
    
    data
}

/// Helper to extract percentage from a line
#[allow(dead_code)] // Used by extract_resource_monitor_data
fn extract_percentage(line: &str) -> Option<f64> {
    let pct_re = Regex::new(r"(\d+(?:\.\d+)?)\s*%").unwrap();
    pct_re.captures(line).and_then(|c| c[1].parse().ok())
}

/// Helper to extract a number from a line
#[allow(dead_code)] // Used by extract_resource_monitor_data
fn extract_number(line: &str) -> Option<f64> {
    let num_re = Regex::new(r"\b(\d+(?:\.\d+)?)\b").unwrap();
    // Get the last number in the line (usually the value)
    let mut last_num = None;
    for caps in num_re.captures_iter(line) {
        if let Ok(n) = caps[1].parse::<f64>() {
            last_num = Some(n);
        }
    }
    last_num
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// ANALYSIS ORCHESTRATION
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

/// Perform comprehensive analysis on diagnostic summary
pub fn perform_comprehensive_analysis_v2(summary: &DiagnosticSummary) -> SystemAnalysisResult {
    // Log incoming data summary
    log::info!("=== Analysis V2 Starting ===");
    log::info!("Baseline results: {} commands", summary.baseline_results.len());
    log::info!("Loop iterations: {}", summary.loop_results.len());
    for (i, results) in summary.loop_results.iter().enumerate() {
        log::info!("  Iteration {}: {} commands", i + 1, results.len());
    }
    log::info!("Total iterations config: {}", summary.total_iterations);

    // Extract raw metrics
    let raw_metrics = extract_all_metrics(summary);

    // Convert to format expected by analysis engine
    let mut metrics_data: HashMap<String, (Vec<f64>, String, Option<Vec<String>>)> = HashMap::new();

    for def in METRIC_DEFINITIONS {
        if let Some(points) = raw_metrics.get(def.name) {
            if !points.is_empty() {
                let values: Vec<f64> = points.iter().map(|p| p.value).collect();
                let timestamps: Vec<String> = points.iter().map(|p| p.timestamp.clone()).collect();
                
                metrics_data.insert(
                    def.name.to_string(),
                    (values, def.unit.to_string(), Some(timestamps)),
                );
            }
        }
    }

    // Determine total iterations
    // IMPORTANT: Use actual loop_results length, not summary.total_iterations config value
    // This ensures we analyze ALL iterations that were actually captured and logged,
    // providing factual numbers for reports and dashboards
    let total_iterations = summary.loop_results.len().max(1);

    // Perform comprehensive analysis
    analyze_system(metrics_data, total_iterations)
}

/// Get extraction summary for diagnostics
#[allow(dead_code)] // Public API for debugging metric extraction
pub fn get_extraction_summary(summary: &DiagnosticSummary) -> ExtractionSummary {
    let raw_metrics = extract_all_metrics(summary);
    
    let mut by_category: HashMap<String, Vec<String>> = HashMap::new();
    let mut metrics_found = Vec::new();
    let mut metrics_missing = Vec::new();
    
    for def in METRIC_DEFINITIONS {
        if let Some(points) = raw_metrics.get(def.name) {
            if !points.is_empty() {
                metrics_found.push(MetricExtracted {
                    name: def.name.to_string(),
                    display_name: def.display_name.to_string(),
                    sample_count: points.len(),
                    category: format!("{:?}", def.category),
                    source_commands: points.iter()
                        .map(|p| p.command_name.clone())
                        .collect::<std::collections::HashSet<_>>()
                        .into_iter()
                        .collect(),
                });
                
                let cat_key = format!("{:?}", def.category);
                by_category.entry(cat_key).or_default().push(def.name.to_string());
            } else {
                metrics_missing.push(def.name.to_string());
            }
        } else {
            metrics_missing.push(def.name.to_string());
        }
    }
    
    ExtractionSummary {
        total_iterations: summary.loop_results.len(),
        metrics_found,
        metrics_missing,
        by_category,
        commands_processed: summary.baseline_results.len() + 
            summary.loop_results.iter().map(|r| r.len()).sum::<usize>(),
    }
}

#[allow(dead_code)] // Used by get_extraction_summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractionSummary {
    pub total_iterations: usize,
    pub metrics_found: Vec<MetricExtracted>,
    pub metrics_missing: Vec<String>,
    pub by_category: HashMap<String, Vec<String>>,
    pub commands_processed: usize,
}

#[allow(dead_code)] // Used by get_extraction_summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricExtracted {
    pub name: String,
    pub display_name: String,
    pub sample_count: usize,
    pub category: String,
    pub source_commands: Vec<String>,
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// REPORT GENERATION
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

/// Report format options
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ReportFormat {
    Html,
    Json,
    Markdown,
    Text,
    TacBundle,
    Csv,
}

/// Generate analysis report in specified format
pub fn generate_report(analysis: &SystemAnalysisResult, format: ReportFormat) -> String {
    match format {
        ReportFormat::Html => generate_html_report(analysis),
        ReportFormat::Json => generate_json_report(analysis),
        ReportFormat::Markdown => generate_markdown_report(analysis),
        ReportFormat::Text => generate_text_report(analysis),
        ReportFormat::TacBundle => generate_tac_bundle_report(analysis),
        ReportFormat::Csv => generate_csv_metrics_report(analysis),
    }
}

/// Generate a CSV report with all extracted metrics and statistics
/// Ideal for import into Excel or data analysis tools
fn generate_csv_metrics_report(analysis: &SystemAnalysisResult) -> String {
    let mut csv = String::new();

    // Header row
    csv.push_str("Metric,DisplayName,Unit,Category,SampleCount,Min,Max,Mean,Median,StdDev,");
    csv.push_str("P25,P50,P75,P90,P95,P99,CoefVar,TrendDirection,TrendStrength,");
    csv.push_str("HasAnomalies,AnomalyCount,HealthScore,LastValue,Velocity,Acceleration,GrowthRate\n");

    // Helper to escape CSV fields
    let escape_csv = |s: &str| -> String {
        if s.contains(',') || s.contains('"') || s.contains('\n') || s.contains('\r') {
            format!("\"{}\"", s.replace('"', "\"\""))
        } else {
            s.to_string()
        }
    };

    // Data rows for each metric
    for (name, metric) in &analysis.metrics {
        let stats = &metric.statistics;
        let trend = &metric.trend_analysis;
        let health = &metric.health_score;
        let anomaly = &metric.anomaly_detection;

        csv.push_str(&format!(
            "{},{},{},{},{},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{:.4},{},{},{},{},{:.2},{:.4},{:.4},{:.4},{:.6}\n",
            escape_csv(name),
            escape_csv(&metric.display_name),
            escape_csv(&metric.unit),
            escape_csv(&metric.category),
            stats.count,
            stats.min,
            stats.max,
            stats.mean,
            stats.median,
            stats.std_dev,
            stats.percentiles.p25,
            stats.percentiles.p50,
            stats.percentiles.p75,
            stats.percentiles.p90,
            stats.percentiles.p95,
            stats.percentiles.p99,
            stats.coefficient_of_variation,
            escape_csv(&format!("{:?}", trend.trend_direction)),
            escape_csv(&format!("{:?}", trend.trend_strength)),
            !anomaly.anomalies.is_empty(),
            anomaly.anomalies.len(),
            health.overall_score,
            stats.last_value,
            stats.velocity,
            stats.acceleration,
            stats.compound_growth_rate
        ));
    }

    csv
}

fn generate_json_report(analysis: &SystemAnalysisResult) -> String {
    serde_json::to_string_pretty(analysis).unwrap_or_else(|e| format!("{{\"error\": \"{}\"}}", e))
}

fn generate_text_report(analysis: &SystemAnalysisResult) -> String {
    let mut report = String::new();

    // Header
    report.push_str(&"═".repeat(120));
    report.push('\n');
    report.push_str(" PA-DIAGNOSTICS ENTERPRISE ANALYSIS REPORT V2.1\n");
    report.push_str(&format!(" Generated: {}\n", analysis.analysis_timestamp));
    report.push_str(&format!(" Iterations Analyzed: {}\n", analysis.total_iterations));
    report.push_str(&"═".repeat(120));
    report.push_str("\n\n");

    // Executive Summary
    report.push_str(&"─".repeat(120));
    report.push('\n');
    report.push_str(" EXECUTIVE SUMMARY\n");
    report.push_str(&"─".repeat(120));
    report.push_str("\n\n");
    report.push_str(&format!(" {}\n\n", analysis.executive_summary.headline));
    
    if !analysis.executive_summary.key_findings.is_empty() {
        report.push_str(" Key Findings:\n");
        for (i, finding) in analysis.executive_summary.key_findings.iter().enumerate() {
            report.push_str(&format!("  {}. {}\n", i + 1, finding));
        }
        report.push('\n');
    }

    if !analysis.executive_summary.immediate_actions.is_empty() {
        report.push_str(" Immediate Actions Required:\n");
        for action in &analysis.executive_summary.immediate_actions {
            report.push_str(&format!("  • {}\n", action));
        }
        report.push('\n');
    }

    // System Health
    report.push_str(&"─".repeat(120));
    report.push('\n');
    report.push_str(" SYSTEM HEALTH SUMMARY\n");
    report.push_str(&"─".repeat(120));
    report.push_str("\n\n");
    
    let health_indicator = match analysis.system_health.status {
        HealthStatus::Excellent | HealthStatus::Good => "🟢",
        HealthStatus::Fair => "🟡",
        HealthStatus::Poor => "🟠",
        HealthStatus::Critical => "🔴",
    };
    
    report.push_str(&format!(" {} Overall Score: {:.1}/100 ({:?})\n\n", 
        health_indicator,
        analysis.system_health.overall_score,
        analysis.system_health.status
    ));

    if !analysis.system_health.critical_metrics.is_empty() {
        report.push_str(" 🔴 CRITICAL Metrics:\n");
        for metric in &analysis.system_health.critical_metrics {
            report.push_str(&format!("  • {}\n", metric));
        }
        report.push('\n');
    }

    if !analysis.system_health.warning_metrics.is_empty() {
        report.push_str(" 🟡 WARNING Metrics:\n");
        for metric in &analysis.system_health.warning_metrics {
            report.push_str(&format!("  • {}\n", metric));
        }
        report.push('\n');
    }

    // Top Concerns (Holistic)
    if !analysis.system_health.top_concerns.is_empty() {
        report.push_str(&"─".repeat(120));
        report.push('\n');
        report.push_str(" TOP CONCERNS (Holistic Analysis)\n");
        report.push_str(&"─".repeat(120));
        report.push_str("\n\n");
        
        for (i, concern) in analysis.system_health.top_concerns.iter().take(5).enumerate() {
            report.push_str(&format!(" {}. [{}] {}: {}\n", i + 1, concern.indicator, concern.title, concern.description));
        }
        report.push('\n');
    }

    // TAC Readiness
    if analysis.tac_readiness.escalation_recommended {
        report.push_str(&"─".repeat(120));
        report.push('\n');
        report.push_str(" 🚨 TAC ESCALATION ASSESSMENT\n");
        report.push_str(&"─".repeat(120));
        report.push_str("\n\n");
        
        let urgency_indicator = match analysis.tac_readiness.urgency {
            EscalationUrgency::Immediate => "🔴 IMMEDIATE",
            EscalationUrgency::Urgent => "🟠 URGENT",
            EscalationUrgency::Normal => "🟡 Normal",
            EscalationUrgency::None => "🟢 None",
        };
        
        report.push_str(&format!(" Escalation Recommended: YES\n"));
        report.push_str(&format!(" Urgency: {}\n\n", urgency_indicator));
        
        report.push_str(" Supporting Evidence:\n");
        for evidence in &analysis.tac_readiness.supporting_evidence {
            report.push_str(&format!("  • {}\n", evidence));
        }
        report.push('\n');
        
        report.push_str(" Recommended Data Collection:\n");
        for cmd in &analysis.tac_readiness.recommended_data_collection {
            report.push_str(&format!("  • {}\n", cmd));
        }
        report.push('\n');
    }

    // Metrics Summary (sorted by health score)
    report.push_str(&"─".repeat(120));
    report.push('\n');
    report.push_str(" METRIC ANALYSIS SUMMARY\n");
    report.push_str(&"─".repeat(120));
    report.push_str("\n\n");
    
    let mut metrics_sorted: Vec<_> = analysis.metrics.iter().collect();
    metrics_sorted.sort_by(|a, b| {
        a.1.health_score.overall_score
            .partial_cmp(&b.1.health_score.overall_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    for (name, metric) in metrics_sorted.iter().take(20) {
        let status_indicator = match metric.health_score.status {
            HealthStatus::Excellent => "🟢",
            HealthStatus::Good => "🟢",
            HealthStatus::Fair => "🟡",
            HealthStatus::Poor => "🟠",
            HealthStatus::Critical => "🔴",
        };
        
        let trend_indicator = match metric.trend_analysis.trend_direction {
            TrendDirection::Increasing => {
                if metric.trend_analysis.trend_strength == TrendStrength::Strong 
                    || metric.trend_analysis.trend_strength == TrendStrength::VeryStrong {
                    "📈"
                } else {
                    "↗️"
                }
            },
            TrendDirection::Decreasing => "📉",
            TrendDirection::Stable => "➡️",
            TrendDirection::Volatile => "〰️",
            TrendDirection::Unknown => "❓",
        };
        
        report.push_str(&format!(" {} {} [{:.0}/100] {} | ",
            status_indicator,
            name,
            metric.health_score.overall_score,
            trend_indicator
        ));
        
        report.push_str(&format!("min: {:.2}, max: {:.2}, mean: {:.2}, Δ: {:+.2}\n",
            metric.statistics.min,
            metric.statistics.max,
            metric.statistics.mean,
            metric.statistics.total_delta
        ));
    }
    
    if analysis.metrics.len() > 20 {
        report.push_str(&format!("\n ... and {} more metrics\n", analysis.metrics.len() - 20));
    }

    // Correlations (if any significant)
    if !analysis.correlations.significant_relationships.is_empty() {
        report.push_str(&"\n");
        report.push_str(&"─".repeat(120));
        report.push('\n');
        report.push_str(" SIGNIFICANT CORRELATIONS\n");
        report.push_str(&"─".repeat(120));
        report.push_str("\n\n");

        for rel in analysis.correlations.significant_relationships.iter().take(5) {
            report.push_str(&format!(" • {}\n", rel.description));
        }
    }

    // Footer
    report.push_str(&"\n");
    report.push_str(&"═".repeat(120));
    report.push('\n');
    report.push_str(" END OF REPORT\n");
    report.push_str(&"═".repeat(120));
    report.push('\n');

    report
}

fn generate_markdown_report(analysis: &SystemAnalysisResult) -> String {
    let mut md = String::new();

    // Header
    md.push_str("# PA-DIAGNOSTICS Enterprise Analysis Report V2.1\n\n");
    md.push_str(&format!("**Generated:** {}\n\n", analysis.analysis_timestamp));
    md.push_str(&format!("**Total Iterations:** {}\n\n", analysis.total_iterations));
    md.push_str("---\n\n");

    // Executive Summary
    md.push_str("## Executive Summary\n\n");
    md.push_str(&format!("### {}\n\n", analysis.executive_summary.headline));

    if !analysis.executive_summary.key_findings.is_empty() {
        md.push_str("**Key Findings:**\n");
        for finding in &analysis.executive_summary.key_findings {
            md.push_str(&format!("- {}\n", finding));
        }
        md.push('\n');
    }

    if !analysis.executive_summary.immediate_actions.is_empty() {
        md.push_str("**⚠️ Immediate Actions Required:**\n");
        for action in &analysis.executive_summary.immediate_actions {
            md.push_str(&format!("- [ ] {}\n", action));
        }
        md.push('\n');
    }

    // System Health
    md.push_str("## System Health Summary\n\n");
    
    let status_emoji = match analysis.system_health.status {
        HealthStatus::Excellent => "🟢",
        HealthStatus::Good => "🟢",
        HealthStatus::Fair => "🟡",
        HealthStatus::Poor => "🟠",
        HealthStatus::Critical => "🔴",
    };
    
    md.push_str("| Metric | Value |\n");
    md.push_str("|--------|-------|\n");
    md.push_str(&format!("| Overall Score | **{:.1}/100** {} |\n", 
        analysis.system_health.overall_score, status_emoji));
    md.push_str(&format!("| Status | {:?} |\n", analysis.system_health.status));
    md.push_str(&format!("| Critical Metrics | {} |\n", analysis.system_health.critical_metrics.len()));
    md.push_str(&format!("| Warning Metrics | {} |\n", analysis.system_health.warning_metrics.len()));
    md.push('\n');

    // Top Concerns
    if !analysis.system_health.top_concerns.is_empty() {
        md.push_str("### Top Concerns\n\n");
        for concern in analysis.system_health.top_concerns.iter().take(5) {
            md.push_str(&format!("- {} **{}**: {}\n", concern.indicator, concern.title, concern.description));
        }
        md.push('\n');
    }

    // TAC Readiness
    if analysis.tac_readiness.escalation_recommended {
        md.push_str("## 🚨 TAC Escalation Assessment\n\n");
        
        let urgency_emoji = match analysis.tac_readiness.urgency {
            EscalationUrgency::Immediate => "🔴 **IMMEDIATE**",
            EscalationUrgency::Urgent => "🟠 **URGENT**",
            EscalationUrgency::Normal => "🟡 Normal",
            EscalationUrgency::None => "🟢 None",
        };
        
        md.push_str("**Escalation Recommended:** YES\n\n");
        md.push_str(&format!("**Urgency:** {}\n\n", urgency_emoji));
        
        md.push_str("**Supporting Evidence:**\n");
        for evidence in &analysis.tac_readiness.supporting_evidence {
            md.push_str(&format!("- {}\n", evidence));
        }
        md.push('\n');
        
        md.push_str("**Recommended Data Collection:**\n```\n");
        for cmd in &analysis.tac_readiness.recommended_data_collection {
            md.push_str(&format!("{}\n", cmd));
        }
        md.push_str("```\n\n");
    }

    // Detailed Metrics
    md.push_str("## Detailed Metric Analysis\n\n");

    let mut metrics_sorted: Vec<_> = analysis.metrics.iter().collect();
    metrics_sorted.sort_by(|a, b| {
        a.1.health_score.overall_score
            .partial_cmp(&b.1.health_score.overall_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    for (name, metric) in metrics_sorted.iter().take(15) {
        let status_badge = match metric.health_score.status {
            HealthStatus::Excellent => "![excellent](https://img.shields.io/badge/health-excellent-brightgreen)",
            HealthStatus::Good => "![good](https://img.shields.io/badge/health-good-green)",
            HealthStatus::Fair => "![fair](https://img.shields.io/badge/health-fair-yellow)",
            HealthStatus::Poor => "![poor](https://img.shields.io/badge/health-poor-orange)",
            HealthStatus::Critical => "![critical](https://img.shields.io/badge/health-critical-red)",
        };
        
        md.push_str(&format!("### {} ({})\n\n", name, metric.unit));
        md.push_str(&format!("{} Score: **{:.0}/100**\n\n", status_badge, metric.health_score.overall_score));

        // Statistics table
        md.push_str("| Statistic | Value |\n");
        md.push_str("|-----------|-------|\n");
        md.push_str(&format!("| Min | {:.2} |\n", metric.statistics.min));
        md.push_str(&format!("| Max | {:.2} |\n", metric.statistics.max));
        md.push_str(&format!("| Mean | {:.2} |\n", metric.statistics.mean));
        md.push_str(&format!("| Median | {:.2} |\n", metric.statistics.median));
        md.push_str(&format!("| Std Dev | {:.2} |\n", metric.statistics.std_dev));
        md.push_str(&format!("| Total Delta | {:+.2} |\n", metric.statistics.total_delta));
        md.push('\n');

        // Trend
        let trend_emoji = match metric.trend_analysis.trend_direction {
            TrendDirection::Increasing => "📈",
            TrendDirection::Decreasing => "📉",
            TrendDirection::Stable => "➡️",
            TrendDirection::Volatile => "📊",
            TrendDirection::Unknown => "❓",
        };
        
        md.push_str(&format!("**Trend:** {} {:?} ({:?})\n\n",
            trend_emoji,
            metric.trend_analysis.trend_direction,
            metric.trend_analysis.trend_strength,
        ));

        // Risk factors
        if !metric.health_score.risk_factors.is_empty() {
            md.push_str("**Risk Factors:**\n");
            for factor in &metric.health_score.risk_factors {
                let severity_emoji = match factor.severity {
                    RiskSeverity::Critical => "🔴",
                    RiskSeverity::High => "🟠",
                    RiskSeverity::Medium => "🟡",
                    RiskSeverity::Low => "🟢",
                };
                md.push_str(&format!("- {} **{}**: {}\n", 
                    severity_emoji, factor.factor, factor.description));
            }
            md.push('\n');
        }

        md.push_str("---\n\n");
    }

    // Correlations
    if !analysis.correlations.significant_relationships.is_empty() {
        md.push_str("## Significant Correlations\n\n");
        for rel in &analysis.correlations.significant_relationships {
            md.push_str(&format!("- **{} ↔ {}**: {}\n", rel.metrics.0, rel.metrics.1, rel.description));
        }
        md.push('\n');
    }

    md
}

fn generate_html_report(analysis: &SystemAnalysisResult) -> String {
    let mut html = String::new();

    // Beautiful Glassmorphic CSS Design
    html.push_str(r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>PA-DIAG Analysis Engine Report</title>
    <link rel="preconnect" href="https://fonts.googleapis.com">
    <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
    <style>
        @import url('https://fonts.googleapis.com/css2?family=Inter:wght@300;400;500;600;700;800&family=JetBrains+Mono:wght@400;500&display=swap');

        :root {
            --bg-void: #030308;
            --bg-deep: #0a0a12;
            --bg-surface: #12121c;
            --glass-bg: rgba(20, 20, 35, 0.6);
            --glass-border: rgba(255, 255, 255, 0.08);
            --glass-highlight: rgba(255, 255, 255, 0.05);
            --text-primary: #f0f0f5;
            --text-secondary: #9090a8;
            --text-muted: #606078;
            --accent-cyan: #00e5ff;
            --accent-violet: #b24dff;
            --accent-magenta: #ff00aa;
            --accent-blue: #4d7fff;
            --status-excellent: #00ff9d;
            --status-good: #00e676;
            --status-fair: #ffab00;
            --status-warning: #ff6d00;
            --status-poor: #ff3d00;
            --status-critical: #ff1744;
            --glow-cyan: 0 0 30px rgba(0, 229, 255, 0.3);
            --glow-violet: 0 0 30px rgba(178, 77, 255, 0.3);
            --glow-critical: 0 0 30px rgba(255, 23, 68, 0.4);
        }

        * { margin: 0; padding: 0; box-sizing: border-box; }

        body {
            font-family: 'Inter', -apple-system, BlinkMacSystemFont, sans-serif;
            background: var(--bg-void);
            background-image:
                radial-gradient(ellipse at 20% 20%, rgba(0, 229, 255, 0.03) 0%, transparent 50%),
                radial-gradient(ellipse at 80% 80%, rgba(178, 77, 255, 0.03) 0%, transparent 50%),
                radial-gradient(ellipse at 50% 50%, rgba(255, 0, 170, 0.02) 0%, transparent 60%);
            background-attachment: fixed;
            color: var(--text-primary);
            line-height: 1.7;
            min-height: 100vh;
            padding: 2rem;
        }

        .container {
            max-width: 1400px;
            margin: 0 auto;
        }

        /* Glassmorphic Header */
        .header {
            text-align: center;
            margin-bottom: 2.5rem;
            padding: 3rem 2rem;
            background: var(--glass-bg);
            backdrop-filter: blur(20px);
            -webkit-backdrop-filter: blur(20px);
            border: 1px solid var(--glass-border);
            border-radius: 24px;
            position: relative;
            overflow: hidden;
        }

        .header::before {
            content: '';
            position: absolute;
            top: 0; left: 0; right: 0;
            height: 2px;
            background: linear-gradient(90deg,
                transparent,
                var(--accent-cyan),
                var(--accent-violet),
                var(--accent-magenta),
                transparent);
        }

        .header::after {
            content: '';
            position: absolute;
            top: -50%; left: -50%;
            width: 200%; height: 200%;
            background: radial-gradient(circle at 30% 30%, rgba(0, 229, 255, 0.05) 0%, transparent 30%);
            pointer-events: none;
        }

        .header-logo {
            font-size: 0.9rem;
            letter-spacing: 0.3em;
            text-transform: uppercase;
            color: var(--text-muted);
            margin-bottom: 0.5rem;
        }

        .header h1 {
            font-size: 2.75rem;
            font-weight: 800;
            background: linear-gradient(135deg, var(--accent-cyan), var(--accent-violet), var(--accent-magenta));
            -webkit-background-clip: text;
            -webkit-text-fill-color: transparent;
            background-clip: text;
            margin-bottom: 0.75rem;
            letter-spacing: -0.02em;
            text-shadow: var(--glow-cyan);
        }

        .header .timestamp {
            color: var(--text-secondary);
            font-size: 0.9rem;
            font-weight: 400;
        }

        /* Glass Card Base */
        .glass-card {
            background: var(--glass-bg);
            backdrop-filter: blur(16px);
            -webkit-backdrop-filter: blur(16px);
            border: 1px solid var(--glass-border);
            border-radius: 20px;
            padding: 1.75rem;
            margin-bottom: 1.5rem;
            position: relative;
            overflow: hidden;
        }

        .glass-card::before {
            content: '';
            position: absolute;
            top: 0; left: 0; right: 0;
            height: 1px;
            background: linear-gradient(90deg, transparent, var(--glass-highlight), transparent);
        }

        .section-title {
            font-size: 1.1rem;
            font-weight: 600;
            color: var(--text-primary);
            margin-bottom: 1.25rem;
            display: flex;
            align-items: center;
            gap: 0.75rem;
        }

        .section-title .icon {
            width: 32px;
            height: 32px;
            display: flex;
            align-items: center;
            justify-content: center;
            background: linear-gradient(135deg, var(--accent-cyan), var(--accent-violet));
            border-radius: 8px;
            font-size: 1rem;
        }

        /* Executive Story */
        .story-section {
            background: linear-gradient(135deg, rgba(0, 229, 255, 0.08), rgba(178, 77, 255, 0.04));
            border-left: 3px solid var(--accent-cyan);
            padding: 1.5rem;
            border-radius: 0 16px 16px 0;
            margin-bottom: 1.5rem;
        }

        .story-section.warning {
            background: linear-gradient(135deg, rgba(255, 171, 0, 0.1), rgba(255, 109, 0, 0.04));
            border-left-color: var(--status-warning);
        }

        .story-section.critical {
            background: linear-gradient(135deg, rgba(255, 23, 68, 0.12), rgba(255, 61, 0, 0.04));
            border-left-color: var(--status-critical);
            box-shadow: var(--glow-critical);
        }

        .story-narrative {
            font-size: 1.15rem;
            font-weight: 400;
            line-height: 1.9;
            color: var(--text-primary);
            margin-bottom: 1rem;
        }

        .story-observation {
            font-weight: 500;
            color: var(--text-primary);
            margin-bottom: 0.5rem;
        }

        .story-supporting {
            color: var(--text-secondary);
            font-size: 0.95rem;
        }

        .story-supporting ul {
            margin-left: 1.25rem;
            margin-top: 0.5rem;
        }

        .story-supporting li {
            margin-bottom: 0.25rem;
        }

        .data-quality-badge {
            display: inline-flex;
            align-items: center;
            gap: 0.5rem;
            background: rgba(255, 255, 255, 0.05);
            padding: 0.5rem 1rem;
            border-radius: 100px;
            font-size: 0.85rem;
            color: var(--text-muted);
            margin-top: 1rem;
            border: 1px solid var(--glass-border);
        }

        /* Health Dial */
        .health-container {
            display: flex;
            align-items: center;
            gap: 2.5rem;
            padding: 1.5rem;
            background: rgba(0, 0, 0, 0.3);
            border-radius: 16px;
            margin-bottom: 1.5rem;
        }

        .health-dial {
            width: 160px;
            height: 160px;
            position: relative;
            flex-shrink: 0;
        }

        .health-dial svg {
            width: 100%;
            height: 100%;
            transform: rotate(-90deg);
            filter: drop-shadow(var(--glow-cyan));
        }

        .health-dial-bg {
            fill: none;
            stroke: rgba(255, 255, 255, 0.05);
            stroke-width: 10;
        }

        .health-dial-progress {
            fill: none;
            stroke-width: 10;
            stroke-linecap: round;
        }

        .health-dial-center {
            position: absolute;
            top: 50%;
            left: 50%;
            transform: translate(-50%, -50%);
            text-align: center;
        }

        .health-score {
            font-size: 3rem;
            font-weight: 800;
            line-height: 1;
            letter-spacing: -0.02em;
        }

        .health-label {
            font-size: 0.75rem;
            color: var(--text-muted);
            text-transform: uppercase;
            letter-spacing: 0.1em;
            margin-top: 0.25rem;
        }

        .health-info {
            flex: 1;
        }

        .health-info h3 {
            font-size: 1.35rem;
            font-weight: 600;
            margin-bottom: 0.75rem;
            color: var(--text-primary);
        }

        .status-badge {
            display: inline-block;
            padding: 0.4rem 1rem;
            border-radius: 100px;
            font-size: 0.75rem;
            font-weight: 600;
            text-transform: uppercase;
            letter-spacing: 0.05em;
        }

        .status-badge.excellent { background: var(--status-excellent); color: #000; }
        .status-badge.good { background: var(--status-good); color: #000; }
        .status-badge.fair { background: var(--status-fair); color: #000; }
        .status-badge.poor { background: var(--status-poor); color: #fff; }
        .status-badge.critical { background: var(--status-critical); color: #fff; box-shadow: var(--glow-critical); }

        .health-summary {
            color: var(--text-secondary);
            margin-top: 1rem;
            font-size: 0.95rem;
        }

        /* Action Items */
        .action-list {
            list-style: none;
        }

        .action-item {
            display: flex;
            align-items: flex-start;
            gap: 1rem;
            padding: 1rem 1.25rem;
            background: rgba(255, 255, 255, 0.02);
            border: 1px solid var(--glass-border);
            border-radius: 12px;
            margin-bottom: 0.75rem;
            transition: all 0.2s ease;
        }

        .action-item:hover {
            background: rgba(255, 255, 255, 0.04);
            border-color: rgba(255, 255, 255, 0.12);
        }

        .action-item.critical {
            border-left: 3px solid var(--status-critical);
            background: rgba(255, 23, 68, 0.06);
        }

        .action-item.warning {
            border-left: 3px solid var(--status-warning);
            background: rgba(255, 171, 0, 0.06);
        }

        .action-icon {
            color: var(--accent-cyan);
            font-size: 1.1rem;
        }

        .action-text {
            flex: 1;
            color: var(--text-primary);
        }

        /* Concern Cards */
        .concern-card {
            background: rgba(255, 255, 255, 0.02);
            border: 1px solid var(--glass-border);
            border-radius: 16px;
            padding: 1.25rem;
            margin-bottom: 1rem;
            transition: all 0.2s ease;
        }

        .concern-card:hover {
            transform: translateY(-2px);
            box-shadow: 0 8px 32px rgba(0, 0, 0, 0.3);
        }

        .concern-card.critical {
            border-left: 4px solid var(--status-critical);
            background: rgba(255, 23, 68, 0.08);
        }

        .concern-card.high {
            border-left: 4px solid var(--status-warning);
            background: rgba(255, 171, 0, 0.06);
        }

        .concern-card.medium { border-left: 4px solid var(--status-fair); }
        .concern-card.low { border-left: 4px solid var(--status-good); }

        .concern-header {
            display: flex;
            align-items: center;
            gap: 0.5rem;
            margin-bottom: 0.75rem;
        }

        .concern-title {
            font-weight: 600;
            font-size: 1rem;
            color: var(--text-primary);
        }

        .concern-description {
            color: var(--text-secondary);
            margin-bottom: 1rem;
            line-height: 1.6;
        }

        .concern-action {
            display: inline-flex;
            align-items: center;
            gap: 0.5rem;
            padding: 0.5rem 1rem;
            background: rgba(0, 229, 255, 0.1);
            border: 1px solid rgba(0, 229, 255, 0.2);
            border-radius: 8px;
            font-size: 0.9rem;
            color: var(--accent-cyan);
        }

        .concern-metrics {
            display: flex;
            flex-wrap: wrap;
            gap: 0.5rem;
            margin-top: 1rem;
        }

        .metric-tag {
            background: rgba(255, 255, 255, 0.05);
            padding: 0.3rem 0.6rem;
            border-radius: 6px;
            font-size: 0.75rem;
            font-family: 'JetBrains Mono', monospace;
            color: var(--text-muted);
        }

        /* Correlation Cards */
        .correlation-card {
            background: rgba(255, 255, 255, 0.02);
            border: 1px solid var(--glass-border);
            border-radius: 16px;
            padding: 1.25rem;
            margin-bottom: 1rem;
        }

        .correlation-pair {
            display: flex;
            align-items: center;
            gap: 0.75rem;
            margin-bottom: 0.75rem;
        }

        .correlation-metric {
            background: linear-gradient(135deg, rgba(0, 229, 255, 0.1), rgba(178, 77, 255, 0.1));
            padding: 0.5rem 1rem;
            border-radius: 8px;
            font-weight: 500;
            font-size: 0.9rem;
            border: 1px solid rgba(0, 229, 255, 0.2);
        }

        .correlation-arrow {
            color: var(--accent-cyan);
            font-size: 1.25rem;
        }

        .correlation-strength {
            font-size: 0.8rem;
            color: var(--text-muted);
            margin-left: auto;
        }

        .correlation-desc {
            color: var(--text-secondary);
            margin-bottom: 0.5rem;
        }

        .correlation-implications {
            list-style: none;
            padding-left: 0;
        }

        .correlation-implications li {
            padding: 0.25rem 0 0.25rem 1.25rem;
            position: relative;
            font-size: 0.9rem;
            color: var(--text-muted);
        }

        .correlation-implications li::before {
            content: '→';
            position: absolute;
            left: 0;
            color: var(--accent-violet);
        }

        /* Metric Categories */
        .metric-category {
            margin-bottom: 2rem;
        }

        .category-header {
            display: flex;
            align-items: center;
            gap: 0.75rem;
            margin-bottom: 1rem;
            padding-bottom: 0.75rem;
            border-bottom: 1px solid var(--glass-border);
        }

        .category-dot {
            width: 10px;
            height: 10px;
            border-radius: 50%;
        }

        .category-dot.critical { background: var(--status-critical); box-shadow: 0 0 10px var(--status-critical); }
        .category-dot.warning { background: var(--status-warning); box-shadow: 0 0 10px var(--status-warning); }
        .category-dot.healthy { background: var(--status-good); box-shadow: 0 0 10px var(--status-good); }

        .category-title {
            font-size: 1.1rem;
            font-weight: 600;
        }

        .category-count {
            background: rgba(255, 255, 255, 0.05);
            padding: 0.25rem 0.75rem;
            border-radius: 100px;
            font-size: 0.8rem;
            color: var(--text-muted);
        }

        .metric-grid {
            display: grid;
            grid-template-columns: repeat(auto-fill, minmax(320px, 1fr));
            gap: 1rem;
        }

        .metric-grid-compact {
            grid-template-columns: repeat(auto-fill, minmax(220px, 1fr));
        }

        .metric-card {
            background: rgba(255, 255, 255, 0.02);
            border: 1px solid var(--glass-border);
            border-radius: 16px;
            padding: 1.25rem;
            transition: all 0.25s ease;
        }

        .metric-card:hover {
            transform: translateY(-3px);
            box-shadow: 0 12px 40px rgba(0, 0, 0, 0.4);
            border-color: rgba(255, 255, 255, 0.15);
        }

        .metric-card.critical {
            border-left: 4px solid var(--status-critical);
            background: linear-gradient(135deg, rgba(255, 23, 68, 0.1), transparent);
        }

        .metric-card.warning {
            border-left: 4px solid var(--status-warning);
            background: linear-gradient(135deg, rgba(255, 171, 0, 0.08), transparent);
        }

        .metric-name {
            font-weight: 600;
            font-size: 1rem;
            color: var(--text-primary);
            margin-bottom: 0.25rem;
        }

        .metric-technical {
            font-size: 0.75rem;
            font-family: 'JetBrains Mono', monospace;
            color: var(--text-muted);
            margin-bottom: 0.75rem;
        }

        .metric-value-row {
            display: flex;
            align-items: baseline;
            gap: 0.5rem;
            margin-bottom: 0.5rem;
        }

        .metric-value {
            font-size: 2rem;
            font-weight: 700;
            background: linear-gradient(135deg, var(--accent-cyan), var(--accent-violet));
            -webkit-background-clip: text;
            -webkit-text-fill-color: transparent;
            background-clip: text;
        }

        .metric-unit {
            font-size: 0.9rem;
            color: var(--text-secondary);
        }

        .metric-trend {
            margin-left: auto;
            font-size: 1.25rem;
        }

        .metric-insight {
            font-size: 0.85rem;
            color: var(--text-secondary);
            padding: 0.75rem;
            background: rgba(0, 0, 0, 0.2);
            border-radius: 8px;
            margin-top: 0.75rem;
            line-height: 1.5;
        }

        .metric-stats-row {
            display: grid;
            grid-template-columns: repeat(3, 1fr);
            gap: 0.5rem;
            margin-top: 0.75rem;
        }

        .metric-stat {
            text-align: center;
            padding: 0.5rem;
            background: rgba(0, 0, 0, 0.2);
            border-radius: 8px;
        }

        .stat-label {
            font-size: 0.65rem;
            text-transform: uppercase;
            letter-spacing: 0.05em;
            color: var(--text-muted);
        }

        .stat-value {
            font-size: 0.9rem;
            font-weight: 600;
            font-family: 'JetBrains Mono', monospace;
            color: var(--text-primary);
        }

        .risk-factors {
            margin-top: 1rem;
            padding-top: 0.75rem;
            border-top: 1px solid var(--glass-border);
        }

        .risk-item {
            display: flex;
            gap: 0.5rem;
            padding: 0.5rem;
            margin-bottom: 0.5rem;
            background: rgba(255, 23, 68, 0.05);
            border-radius: 8px;
            font-size: 0.85rem;
        }

        .risk-severity {
            font-weight: 600;
            flex-shrink: 0;
        }

        .risk-severity.critical { color: var(--status-critical); }
        .risk-severity.high { color: var(--status-warning); }
        .risk-severity.medium { color: var(--status-fair); }

        /* TAC Alert */
        .tac-alert {
            background: linear-gradient(135deg, rgba(255, 23, 68, 0.15), rgba(255, 61, 0, 0.08));
            border: 2px solid var(--status-critical);
            border-radius: 20px;
            padding: 2rem;
            margin-bottom: 1.5rem;
            box-shadow: var(--glow-critical);
        }

        .tac-alert .section-title {
            color: var(--status-critical);
        }

        .tac-urgency {
            display: inline-block;
            padding: 0.5rem 1.25rem;
            background: var(--status-critical);
            color: #fff;
            border-radius: 100px;
            font-weight: 600;
            margin-bottom: 1rem;
            font-size: 0.9rem;
        }

        .tac-commands {
            background: rgba(0, 0, 0, 0.4);
            border-radius: 12px;
            padding: 1.25rem;
            margin-top: 1.25rem;
            font-family: 'JetBrains Mono', monospace;
        }

        .tac-commands h4 {
            color: var(--accent-cyan);
            margin-bottom: 0.75rem;
            font-family: 'Inter', sans-serif;
            font-size: 0.9rem;
        }

        .tac-command {
            display: block;
            padding: 0.6rem 0.75rem;
            margin-bottom: 0.5rem;
            background: rgba(255, 255, 255, 0.03);
            border: 1px solid var(--glass-border);
            border-radius: 6px;
            color: var(--text-primary);
            font-size: 0.85rem;
        }

        /* Monitoring Grid */
        .monitoring-grid {
            display: grid;
            grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
            gap: 1rem;
        }

        .monitoring-item {
            display: flex;
            align-items: flex-start;
            gap: 0.75rem;
            background: rgba(255, 255, 255, 0.02);
            border: 1px solid var(--glass-border);
            border-radius: 12px;
            padding: 1rem;
        }

        .monitoring-icon {
            color: var(--accent-cyan);
        }

        /* Footer */
        .footer {
            text-align: center;
            padding: 3rem 2rem;
            margin-top: 3rem;
            background: var(--glass-bg);
            backdrop-filter: blur(20px);
            -webkit-backdrop-filter: blur(20px);
            border: 1px solid var(--glass-border);
            border-radius: 24px;
            position: relative;
        }

        .footer::before {
            content: '';
            position: absolute;
            bottom: 0; left: 0; right: 0;
            height: 2px;
            background: linear-gradient(90deg,
                transparent,
                var(--accent-cyan),
                var(--accent-violet),
                var(--accent-magenta),
                transparent);
        }

        .footer-brand {
            font-size: 1.5rem;
            font-weight: 800;
            background: linear-gradient(135deg, var(--accent-cyan), var(--accent-violet), var(--accent-magenta));
            -webkit-background-clip: text;
            -webkit-text-fill-color: transparent;
            background-clip: text;
            margin-bottom: 0.5rem;
            letter-spacing: -0.02em;
        }

        .footer-subtitle {
            color: var(--text-secondary);
            font-size: 0.9rem;
            margin-bottom: 1.5rem;
        }

        .footer-credit {
            color: var(--text-muted);
            font-size: 0.85rem;
            padding-top: 1.5rem;
            border-top: 1px solid var(--glass-border);
        }

        /* Section Container */
        .section {
            background: var(--glass-bg);
            backdrop-filter: blur(16px);
            -webkit-backdrop-filter: blur(16px);
            border: 1px solid var(--glass-border);
            border-radius: 20px;
            padding: 1.75rem;
            margin-bottom: 1.5rem;
        }

        .section h2 {
            font-size: 1.25rem;
            font-weight: 600;
            margin-bottom: 1.25rem;
            color: var(--text-primary);
        }

        /* Health Dial Container - Fixed Layout */
        .health-dial-container {
            display: flex;
            align-items: center;
            justify-content: center;
            gap: 3rem;
            padding: 1.5rem;
            background: rgba(0, 0, 0, 0.3);
            border-radius: 16px;
        }

        .health-dial {
            width: 160px;
            height: 160px;
            position: relative;
            flex-shrink: 0;
        }

        .health-dial svg {
            width: 100%;
            height: 100%;
            transform: rotate(-90deg);
        }

        .health-dial-bg {
            fill: none;
            stroke: rgba(255, 255, 255, 0.08);
            stroke-width: 12;
        }

        .health-dial-progress {
            fill: none;
            stroke-width: 12;
            stroke-linecap: round;
            transition: stroke-dashoffset 0.5s ease;
        }

        .health-dial-text {
            position: absolute;
            top: 50%;
            left: 50%;
            transform: translate(-50%, -50%);
            text-align: center;
        }

        .health-dial-score {
            font-size: 2.5rem;
            font-weight: 800;
            line-height: 1;
        }

        .health-dial-label {
            font-size: 0.7rem;
            color: var(--text-muted);
            text-transform: uppercase;
            letter-spacing: 0.1em;
            margin-top: 0.25rem;
        }

        .health-status-info {
            text-align: left;
        }

        .health-status-info h3 {
            font-size: 1.25rem;
            font-weight: 600;
            margin-bottom: 0.75rem;
            color: var(--text-primary);
        }

        /* Metric Card Components */
        .metric-card-header {
            display: flex;
            justify-content: space-between;
            align-items: flex-start;
            margin-bottom: 0.75rem;
        }

        .metric-friendly-name {
            font-size: 1rem;
            font-weight: 600;
            color: var(--text-primary);
            margin-bottom: 0.25rem;
        }

        .metric-technical-name {
            font-size: 0.75rem;
            font-family: 'JetBrains Mono', monospace;
            color: var(--text-muted);
        }

        .metric-stats {
            display: grid;
            grid-template-columns: repeat(3, 1fr);
            gap: 0.5rem;
            margin-top: 0.75rem;
        }

        .metric-stat {
            text-align: center;
            padding: 0.5rem;
            background: rgba(0, 0, 0, 0.25);
            border-radius: 8px;
        }

        .metric-stat-label {
            font-size: 0.65rem;
            text-transform: uppercase;
            letter-spacing: 0.05em;
            color: var(--text-muted);
        }

        .metric-stat-value {
            font-size: 0.9rem;
            font-weight: 600;
            font-family: 'JetBrains Mono', monospace;
            color: var(--text-primary);
        }

        .metric-risk-factors {
            margin-top: 1rem;
            padding-top: 0.75rem;
            border-top: 1px solid var(--glass-border);
        }

        .risk-factor-item {
            display: flex;
            gap: 0.5rem;
            padding: 0.5rem;
            margin-top: 0.5rem;
            background: rgba(255, 23, 68, 0.08);
            border-radius: 8px;
            font-size: 0.85rem;
        }

        .risk-factor-severity {
            font-weight: 600;
            flex-shrink: 0;
        }

        .risk-factor-severity.critical { color: var(--status-critical); }
        .risk-factor-severity.high { color: var(--status-warning); }
        .risk-factor-severity.medium { color: var(--status-fair); }

        /* Metric Category Headers */
        .metric-category-header {
            display: flex;
            align-items: center;
            gap: 0.75rem;
            margin-bottom: 1rem;
            padding-bottom: 0.75rem;
            border-bottom: 1px solid var(--glass-border);
        }

        .metric-category-title {
            font-size: 1.1rem;
            font-weight: 600;
        }

        .metric-category-count {
            background: rgba(255, 255, 255, 0.05);
            padding: 0.25rem 0.75rem;
            border-radius: 100px;
            font-size: 0.8rem;
            color: var(--text-muted);
            margin-left: auto;
        }

        /* Correlation Display */
        .correlation-metrics {
            display: flex;
            align-items: center;
            gap: 0.75rem;
            flex-wrap: wrap;
            margin-bottom: 0.75rem;
        }

        .correlation-description {
            color: var(--text-secondary);
            margin-bottom: 0.5rem;
            line-height: 1.6;
        }

        /* Concern Metric Tags */
        .concern-metric-tag {
            display: inline-block;
            background: rgba(255, 255, 255, 0.05);
            padding: 0.3rem 0.6rem;
            border-radius: 6px;
            font-size: 0.75rem;
            font-family: 'JetBrains Mono', monospace;
            color: var(--text-muted);
            margin-right: 0.5rem;
            margin-bottom: 0.5rem;
        }

        /* Data Quality Note */
        .data-quality-note {
            display: inline-flex;
            align-items: center;
            gap: 0.5rem;
            background: rgba(255, 255, 255, 0.05);
            padding: 0.5rem 1rem;
            border-radius: 100px;
            font-size: 0.85rem;
            color: var(--text-muted);
            margin-top: 1rem;
            border: 1px solid var(--glass-border);
        }

        /* Print Styles */
        @media print {
            body {
                background: #fff;
                color: #000;
                padding: 1rem;
            }

            .glass-card, .header, .footer, .metric-card, .concern-card, .correlation-card, .section {
                background: #f8f9fa !important;
                border-color: #ddd !important;
                backdrop-filter: none !important;
                box-shadow: none !important;
                break-inside: avoid;
            }

            .header::before, .header::after, .footer::before { display: none; }

            .header h1, .footer-brand, .metric-value {
                background: none !important;
                -webkit-text-fill-color: #000 !important;
                color: #000 !important;
            }

            .status-badge {
                print-color-adjust: exact;
                -webkit-print-color-adjust: exact;
            }
        }
    </style>
</head>
<body>
    <div class="container">
"#);

    // Header
    html.push_str(&format!(r#"
        <div class="header">
            <div class="header-logo">Enterprise Firewall Analysis</div>
            <h1>PA-DIAG ANALYSIS ENGINE</h1>
            <div class="timestamp">Generated: {} | {} Iterations Analyzed</div>
        </div>
    "#, analysis.analysis_timestamp, analysis.total_iterations));

    // ═══ SECTION 1: EXECUTIVE STORY ═══
    let story_class = match analysis.system_health.status {
        HealthStatus::Critical | HealthStatus::Poor => "critical",
        HealthStatus::Fair => "warning",
        _ => "",
    };

    html.push_str(&format!(r#"
        <div class="story-section {}">
            <div class="story-narrative">{}</div>
            <div class="story-observation"><strong>Primary Observation:</strong> {}</div>
    "#, story_class, analysis.system_story.narrative, analysis.system_story.primary_observation));

    if !analysis.system_story.supporting_observations.is_empty() {
        html.push_str(r#"<div class="story-supporting"><strong>Supporting Evidence:</strong><ul>"#);
        for obs in &analysis.system_story.supporting_observations {
            html.push_str(&format!("<li>{}</li>", obs));
        }
        html.push_str(r#"</ul></div>"#);
    }

    html.push_str(&format!(r#"
            <div class="data-quality-note">📊 {}</div>
        </div>
    "#, analysis.system_story.data_quality_note));

    // ═══ SECTION 2: HEALTH DIAL & STATUS ═══
    let health_class = match analysis.system_health.status {
        HealthStatus::Excellent => "excellent",
        HealthStatus::Good => "good",
        HealthStatus::Fair => "fair",
        HealthStatus::Poor => "poor",
        HealthStatus::Critical => "critical",
    };

    let dial_color = match analysis.system_health.status {
        HealthStatus::Excellent | HealthStatus::Good => "#22c55e",
        HealthStatus::Fair => "#f59e0b",
        HealthStatus::Poor | HealthStatus::Critical => "#ef4444",
    };

    let circumference = 2.0 * std::f64::consts::PI * 54.0;
    let progress = (analysis.system_health.overall_score / 100.0) * circumference;
    let offset = circumference - progress;

    html.push_str(&format!(r#"
        <div class="section">
            <h2>System Health Overview</h2>
            <div class="health-dial-container">
                <div class="health-dial">
                    <svg viewBox="0 0 120 120">
                        <circle class="health-dial-bg" cx="60" cy="60" r="54"/>
                        <circle class="health-dial-progress" cx="60" cy="60" r="54"
                            stroke="{}"
                            stroke-dasharray="{:.1}"
                            stroke-dashoffset="{:.1}"/>
                    </svg>
                    <div class="health-dial-text">
                        <div class="health-dial-score" style="color: {}">{:.0}</div>
                        <div class="health-dial-label">Health</div>
                    </div>
                </div>
                <div class="health-status-info">
                    <h3>{}</h3>
                    <span class="status-badge {}">{:?}</span>
                    <p style="margin-top: 1rem; color: var(--text-secondary);">{}</p>
                </div>
            </div>
        </div>
    "#, dial_color, circumference, offset, dial_color,
        analysis.system_health.overall_score,
        analysis.executive_summary.headline, health_class, analysis.system_health.status,
        if analysis.system_health.critical_metrics.is_empty() && analysis.system_health.warning_metrics.is_empty() {
            format!("{} metrics analyzed - all within normal parameters", analysis.metrics.len())
        } else {
            format!("{} critical, {} warning metrics detected",
                analysis.system_health.critical_metrics.len(),
                analysis.system_health.warning_metrics.len())
        }
    ));

    // ═══ SECTION 3: IMMEDIATE ACTIONS ═══
    if !analysis.executive_summary.immediate_actions.is_empty() {
        html.push_str(r#"<div class="section"><h2>⚡ Immediate Actions Required</h2><ul class="action-list">"#);
        for action in &analysis.executive_summary.immediate_actions {
            let action_class = if action.contains("Critical") || action.contains("critical") {
                "critical"
            } else if action.contains("Warning") || action.contains("monitor") {
                "warning"
            } else {
                ""
            };
            html.push_str(&format!(r#"
                <li class="action-item {}">
                    <span class="action-icon">▸</span>
                    <span class="action-text">{}</span>
                </li>
            "#, action_class, action));
        }
        html.push_str(r#"</ul></div>"#);
    }

    // ═══ SECTION 4: KEY CONCERNS ═══
    if !analysis.system_health.top_concerns.is_empty() {
        html.push_str(r#"<div class="section"><h2>⚠️ Key Concerns</h2>"#);
        for concern in &analysis.system_health.top_concerns {
            let severity_class = match concern.severity {
                ConcernSeverity::Critical => "critical",
                ConcernSeverity::High => "high",
                ConcernSeverity::Medium => "medium",
                ConcernSeverity::Low => "low",
            };
            html.push_str(&format!(r#"
                <div class="concern-card {}">
                    <div class="concern-header">
                        <span>{}</span>
                        <span class="concern-title">{}</span>
                    </div>
                    <div class="concern-description">{}</div>
                    <div class="concern-action">
                        <span>💡</span>
                        <span><strong>Recommended:</strong> {}</span>
                    </div>
            "#, severity_class, concern.indicator, concern.title, concern.description, concern.recommended_action));

            if !concern.affected_metrics.is_empty() {
                html.push_str(r#"<div class="concern-metrics">"#);
                for metric in &concern.affected_metrics {
                    html.push_str(&format!(r#"<span class="concern-metric-tag">{}</span>"#, metric));
                }
                html.push_str(r#"</div>"#);
            }
            html.push_str(r#"</div>"#);
        }
        html.push_str(r#"</div>"#);
    }

    // ═══ SECTION 5: METRIC CORRELATIONS ═══
    if !analysis.correlations.significant_relationships.is_empty() {
        html.push_str(r#"<div class="section"><h2>🔗 Metric Correlations</h2>
            <p style="color: var(--text-secondary); margin-bottom: 1rem;">Related metrics that may indicate common root causes:</p>"#);

        for rel in analysis.correlations.significant_relationships.iter().take(6) {
            html.push_str(&format!(r#"
                <div class="correlation-card">
                    <div class="correlation-metrics">
                        <span class="correlation-metric">{}</span>
                        <span class="correlation-arrow">↔</span>
                        <span class="correlation-metric">{}</span>
                        <span style="color: var(--text-muted); font-size: 0.85rem;">Strength: {:.0}%</span>
                    </div>
                    <div class="correlation-description">{}</div>
            "#, rel.metrics.0, rel.metrics.1, rel.strength * 100.0, rel.description));

            if !rel.implications.is_empty() {
                html.push_str(r#"<ul class="correlation-implications">"#);
                for implication in &rel.implications {
                    html.push_str(&format!("<li>{}</li>", implication));
                }
                html.push_str(r#"</ul>"#);
            }
            html.push_str(r#"</div>"#);
        }
        html.push_str(r#"</div>"#);
    }

    // ═══ SECTION 6: CATEGORIZED METRIC ANALYSIS ═══
    let mut critical_metrics: Vec<_> = analysis.metrics.iter()
        .filter(|(_, m)| m.health_score.status == HealthStatus::Critical)
        .collect();
    let mut warning_metrics: Vec<_> = analysis.metrics.iter()
        .filter(|(_, m)| m.health_score.status == HealthStatus::Poor || m.health_score.status == HealthStatus::Fair)
        .collect();
    let mut healthy_metrics: Vec<_> = analysis.metrics.iter()
        .filter(|(_, m)| m.health_score.status == HealthStatus::Good || m.health_score.status == HealthStatus::Excellent)
        .collect();

    // Sort each category by health score
    critical_metrics.sort_by(|a, b| a.1.health_score.overall_score.partial_cmp(&b.1.health_score.overall_score).unwrap_or(std::cmp::Ordering::Equal));
    warning_metrics.sort_by(|a, b| a.1.health_score.overall_score.partial_cmp(&b.1.health_score.overall_score).unwrap_or(std::cmp::Ordering::Equal));
    healthy_metrics.sort_by(|a, b| b.1.health_score.overall_score.partial_cmp(&a.1.health_score.overall_score).unwrap_or(std::cmp::Ordering::Equal));

    html.push_str(r#"<div class="section"><h2>📊 Metric Analysis by Category</h2>"#);

    // Critical Metrics - Full Detail
    if !critical_metrics.is_empty() {
        html.push_str(&format!(r#"
            <div class="metric-category">
                <div class="metric-category-header">
                    <span style="color: var(--status-critical);">🔴</span>
                    <span class="metric-category-title" style="color: var(--status-critical);">Critical Metrics</span>
                    <span class="metric-category-count">{} metrics</span>
                </div>
                <div class="metric-grid">
        "#, critical_metrics.len()));

        for (name, metric) in &critical_metrics {
            render_metric_card_full(&mut html, name, metric, "critical");
        }
        html.push_str(r#"</div></div>"#);
    }

    // Warning Metrics - Moderate Detail
    if !warning_metrics.is_empty() {
        html.push_str(&format!(r#"
            <div class="metric-category">
                <div class="metric-category-header">
                    <span style="color: var(--status-warning);">🟠</span>
                    <span class="metric-category-title" style="color: var(--status-warning);">Warning Metrics</span>
                    <span class="metric-category-count">{} metrics</span>
                </div>
                <div class="metric-grid">
        "#, warning_metrics.len()));

        for (name, metric) in &warning_metrics {
            render_metric_card_full(&mut html, name, metric, "warning");
        }
        html.push_str(r#"</div></div>"#);
    }

    // Healthy Metrics - Compact Grid
    if !healthy_metrics.is_empty() {
        html.push_str(&format!(r#"
            <div class="metric-category">
                <div class="metric-category-header">
                    <span style="color: var(--status-good);">🟢</span>
                    <span class="metric-category-title" style="color: var(--status-good);">Healthy Metrics</span>
                    <span class="metric-category-count">{} metrics</span>
                </div>
                <div class="metric-grid metric-grid-compact">
        "#, healthy_metrics.len()));

        for (name, metric) in healthy_metrics.iter().take(12) {
            render_metric_card_compact(&mut html, name, metric);
        }

        if healthy_metrics.len() > 12 {
            html.push_str(&format!(r#"
                <div class="metric-card" style="display: flex; align-items: center; justify-content: center; color: var(--text-muted);">
                    +{} more healthy metrics
                </div>
            "#, healthy_metrics.len() - 12));
        }
        html.push_str(r#"</div></div>"#);
    }

    html.push_str(r#"</div>"#);

    // ═══ SECTION 7: TAC ESCALATION ═══
    if analysis.tac_readiness.escalation_recommended {
        html.push_str(&format!(r#"
            <div class="tac-alert">
                <h2>🚨 TAC Escalation Recommended</h2>
                <div class="tac-urgency">Urgency: {:?}</div>

                <h3>Supporting Evidence:</h3>
                <ul>
        "#, analysis.tac_readiness.urgency));

        for evidence in &analysis.tac_readiness.supporting_evidence {
            html.push_str(&format!("<li>{}</li>", evidence));
        }
        html.push_str(r#"</ul>"#);

        if !analysis.tac_readiness.recommended_data_collection.is_empty() {
            html.push_str(r#"
                <div class="tac-commands">
                    <h4>Recommended Data Collection Commands</h4>
            "#);
            for cmd in &analysis.tac_readiness.recommended_data_collection {
                html.push_str(&format!(r#"<code class="tac-command">{}</code>"#, cmd));
            }
            html.push_str(r#"</div>"#);
        }
        html.push_str(r#"</div>"#);
    }

    // ═══ SECTION 8: MONITORING RECOMMENDATIONS ═══
    if !analysis.executive_summary.monitoring_recommendations.is_empty() {
        html.push_str(r#"<div class="section"><h2>📈 Monitoring Recommendations</h2><div class="monitoring-grid">"#);
        for rec in &analysis.executive_summary.monitoring_recommendations {
            html.push_str(&format!(r#"
                <div class="monitoring-item">
                    <span style="color: var(--accent-cyan);">▸</span> {}
                </div>
            "#, rec));
        }
        html.push_str(r#"</div></div>"#);
    }

    // Footer
    html.push_str(r#"
        <div class="footer">
            <div class="footer-brand">PA-DIAG ANALYSIS ENGINE</div>
            <div class="footer-subtitle">Enterprise Firewall Diagnostic Analysis</div>
            <div class="footer-credit">VERTEX Enterprise Network Analysis Suite</div>
        </div>
    </div>
</body>
</html>"#);

    html
}

/// Render a full-detail metric card for critical/warning metrics
fn render_metric_card_full(html: &mut String, name: &str, metric: &ComprehensiveMetricAnalysis, severity_class: &str) {
    let trend_icon = match metric.trend_analysis.trend_direction {
        TrendDirection::Increasing => "📈",
        TrendDirection::Decreasing => "📉",
        TrendDirection::Stable => "➡️",
        TrendDirection::Volatile => "〰️",
        TrendDirection::Unknown => "❓",
    };

    html.push_str(&format!(r#"
        <div class="metric-card {}">
            <div class="metric-card-header">
                <div>
                    <div class="metric-friendly-name">{}</div>
                    <div class="metric-technical-name">{}</div>
                </div>
                <span class="status-badge {}">{:.0}</span>
            </div>
            <div class="metric-value-row">
                <span class="metric-value">{:.2}</span>
                <span class="metric-unit">{}</span>
                <span class="metric-trend">{}</span>
            </div>
            <div class="metric-insight">{}</div>
            <div class="metric-stats">
                <div class="metric-stat">
                    <div class="metric-stat-label">Min</div>
                    <div class="metric-stat-value">{:.2}</div>
                </div>
                <div class="metric-stat">
                    <div class="metric-stat-label">Max</div>
                    <div class="metric-stat-value">{:.2}</div>
                </div>
                <div class="metric-stat">
                    <div class="metric-stat-label">Delta</div>
                    <div class="metric-stat-value">{:+.2}</div>
                </div>
            </div>
    "#,
        severity_class,
        metric.enhanced_info.friendly_name, name, severity_class, metric.health_score.overall_score,
        metric.statistics.mean, metric.unit, trend_icon,
        metric.enhanced_info.short_description,
        metric.statistics.min, metric.statistics.max, metric.statistics.total_delta
    ));

    // Add risk factors for critical metrics
    if !metric.health_score.risk_factors.is_empty() && severity_class == "critical" {
        html.push_str(r#"<div class="metric-risk-factors"><strong style="font-size: 0.85rem;">Risk Factors:</strong>"#);
        for factor in metric.health_score.risk_factors.iter().take(2) {
            let sev_class = format!("{:?}", factor.severity).to_lowercase();
            html.push_str(&format!(r#"
                <div class="risk-factor-item">
                    <span class="risk-factor-severity {}">{:?}</span>
                    <span>{}</span>
                </div>
            "#, sev_class, factor.severity, factor.description));
        }
        html.push_str(r#"</div>"#);
    }

    html.push_str(r#"</div>"#);
}

/// Render a compact metric card for healthy metrics
fn render_metric_card_compact(html: &mut String, name: &str, metric: &ComprehensiveMetricAnalysis) {
    let trend_icon = match metric.trend_analysis.trend_direction {
        TrendDirection::Increasing => "📈",
        TrendDirection::Decreasing => "📉",
        TrendDirection::Stable => "➡️",
        TrendDirection::Volatile => "〰️",
        TrendDirection::Unknown => "❓",
    };

    html.push_str(&format!(r#"
        <div class="metric-card">
            <div class="metric-friendly-name" style="font-size: 0.9rem;">{}</div>
            <div class="metric-technical-name">{}</div>
            <div class="metric-value-row" style="margin-top: 0.5rem;">
                <span class="metric-value" style="font-size: 1.25rem;">{:.2}</span>
                <span class="metric-unit">{}</span>
                <span class="metric-trend">{}</span>
            </div>
        </div>
    "#,
        metric.enhanced_info.friendly_name, name,
        metric.statistics.mean, metric.unit, trend_icon
    ));
}

fn generate_tac_bundle_report(analysis: &SystemAnalysisResult) -> String {
    let mut report = String::new();
    
    // TAC Bundle is a structured format for Palo Alto TAC
    report.push_str("====== PA-DIAGNOSTICS TAC BUNDLE ======\n");
    report.push_str(&format!("Generated: {}\n", analysis.analysis_timestamp));
    report.push_str(&format!("Iterations: {}\n", analysis.total_iterations));
    report.push_str("=======================================\n\n");
    
    // Problem Summary
    report.push_str("[PROBLEM SUMMARY]\n");
    report.push_str(&format!("{}\n\n", analysis.executive_summary.headline));
    
    // Escalation Details
    report.push_str("[ESCALATION ASSESSMENT]\n");
    report.push_str(&format!("Recommended: {}\n", analysis.tac_readiness.escalation_recommended));
    report.push_str(&format!("Urgency: {:?}\n\n", analysis.tac_readiness.urgency));
    
    // Evidence
    if !analysis.tac_readiness.supporting_evidence.is_empty() {
        report.push_str("[SUPPORTING EVIDENCE]\n");
        for evidence in &analysis.tac_readiness.supporting_evidence {
            report.push_str(&format!("- {}\n", evidence));
        }
        report.push('\n');
    }
    
    // Critical Metrics
    if !analysis.system_health.critical_metrics.is_empty() {
        report.push_str("[CRITICAL METRICS]\n");
        for metric in &analysis.system_health.critical_metrics {
            report.push_str(&format!("- {}\n", metric));
        }
        report.push('\n');
    }
    
    // Key Metric Data
    report.push_str("[KEY METRIC DATA]\n");
    
    // Focus on packet buffer and critical metrics
    let key_metrics = ["pkt_inconsist", "cpu_dp", "memory_util", "sessions", "pbp_activated", "ingress_backlog"];
    
    for metric_name in &key_metrics {
        if let Some(metric) = analysis.metrics.get(*metric_name) {
            report.push_str(&format!("\n{}:\n", metric_name));
            report.push_str(&format!("  Values: min={:.2}, max={:.2}, mean={:.2}\n", 
                metric.statistics.min, metric.statistics.max, metric.statistics.mean));
            report.push_str(&format!("  Delta: {:+.2}\n", metric.statistics.total_delta));
            report.push_str(&format!("  Trend: {:?} ({:?})\n", 
                metric.trend_analysis.trend_direction, metric.trend_analysis.trend_strength));
            report.push_str(&format!("  Health: {:.0}/100 ({:?})\n", 
                metric.health_score.overall_score, metric.health_score.status));
        }
    }
    
    // Recommended Commands
    report.push_str("\n[RECOMMENDED DATA COLLECTION]\n");
    for cmd in &analysis.tac_readiness.recommended_data_collection {
        report.push_str(&format!("{}\n", cmd));
    }
    
    report.push_str("\n====== END TAC BUNDLE ======\n");
    
    report
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// DASHBOARD DATA STRUCTURES
// These structures are designed for future frontend dashboard integration
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

/// Dashboard-ready summary for frontend consumption
#[allow(dead_code)] // Reserved for future dashboard API
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardSummary {
    pub overall_health: HealthIndicator,
    pub top_concerns: Vec<DashboardConcern>,
    pub metric_summaries: Vec<MetricSummary>,
    pub tac_status: TacStatus,
    pub data_quality: DataQualityIndicator,
}

#[allow(dead_code)] // Used by DashboardSummary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthIndicator {
    pub score: f64,
    pub status: String,
    pub indicator: String,
    pub description: String,
}

#[allow(dead_code)] // Used by DashboardSummary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardConcern {
    pub severity: String,
    pub indicator: String,
    pub title: String,
    pub description: String,
    pub affected_metrics: Vec<String>,
}

#[allow(dead_code)] // Used by DashboardSummary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricSummary {
    pub name: String,
    pub display_name: String,
    pub current_value: f64,
    pub unit: String,
    pub health_score: f64,
    pub health_indicator: String,
    pub trend_indicator: String,
    pub trend_description: String,
    pub sparkline_data: Vec<f64>,
}

#[allow(dead_code)] // Used by DashboardSummary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TacStatus {
    pub escalation_recommended: bool,
    pub urgency: String,
    pub urgency_indicator: String,
    pub evidence_count: usize,
}

#[allow(dead_code)] // Used by DashboardSummary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataQualityIndicator {
    pub iterations: usize,
    pub metrics_extracted: usize,
    pub confidence_level: String,
    pub confidence_indicator: String,
}

/// Generate dashboard-ready summary from analysis
#[allow(dead_code)] // Reserved for future dashboard API
pub fn generate_dashboard_summary(analysis: &SystemAnalysisResult) -> DashboardSummary {
    // Health indicator
    let (health_indicator, health_desc) = match analysis.system_health.status {
        HealthStatus::Excellent => ("🟢", "System operating optimally"),
        HealthStatus::Good => ("🟢", "System operating normally"),
        HealthStatus::Fair => ("🟡", "Minor issues detected"),
        HealthStatus::Poor => ("🟠", "Significant issues detected"),
        HealthStatus::Critical => ("🔴", "Critical issues require attention"),
    };
    
    let overall_health = HealthIndicator {
        score: analysis.system_health.overall_score,
        status: format!("{:?}", analysis.system_health.status),
        indicator: health_indicator.to_string(),
        description: health_desc.to_string(),
    };
    
    // Top concerns
    let top_concerns: Vec<DashboardConcern> = analysis.system_health.top_concerns
        .iter()
        .take(5)
        .map(|concern| {
            DashboardConcern {
                severity: format!("{:?}", concern.severity),
                indicator: concern.indicator.clone(),
                title: concern.title.clone(),
                description: concern.description.clone(),
                affected_metrics: concern.affected_metrics.clone(),
            }
        })
        .collect();
    
    // Metric summaries
    let metric_summaries: Vec<MetricSummary> = analysis.metrics
        .iter()
        .map(|(name, metric)| {
            let health_indicator = match metric.health_score.status {
                HealthStatus::Excellent | HealthStatus::Good => "🟢",
                HealthStatus::Fair => "🟡",
                HealthStatus::Poor => "🟠",
                HealthStatus::Critical => "🔴",
            };
            
            let trend_indicator = match metric.trend_analysis.trend_direction {
                TrendDirection::Increasing => {
                    match metric.trend_analysis.trend_strength {
                        TrendStrength::VeryStrong | TrendStrength::Strong => "📈🔴",
                        TrendStrength::Moderate => "📈",
                        _ => "↗️",
                    }
                },
                TrendDirection::Decreasing => "📉",
                TrendDirection::Stable => "➡️",
                TrendDirection::Volatile => "〰️",
                TrendDirection::Unknown => "❓",
            };
            
            let trend_desc = format!("{:?} {:?}", 
                metric.trend_analysis.trend_direction,
                metric.trend_analysis.trend_strength
            );
            
            // Find display name from definitions
            let display_name = METRIC_DEFINITIONS
                .iter()
                .find(|d| d.name == name)
                .map(|d| d.display_name.to_string())
                .unwrap_or_else(|| name.clone());
            
            MetricSummary {
                name: name.clone(),
                display_name,
                current_value: metric.statistics.last_value,
                unit: metric.unit.clone(),
                health_score: metric.health_score.overall_score,
                health_indicator: health_indicator.to_string(),
                trend_indicator: trend_indicator.to_string(),
                trend_description: trend_desc,
                sparkline_data: metric.raw_values.clone(),
            }
        })
        .collect();
    
    // TAC status
    let (urgency_str, urgency_indicator) = match analysis.tac_readiness.urgency {
        EscalationUrgency::Immediate => ("Immediate", "🔴"),
        EscalationUrgency::Urgent => ("Urgent", "🟠"),
        EscalationUrgency::Normal => ("Normal", "🟡"),
        EscalationUrgency::None => ("None", "🟢"),
    };
    
    let tac_status = TacStatus {
        escalation_recommended: analysis.tac_readiness.escalation_recommended,
        urgency: urgency_str.to_string(),
        urgency_indicator: urgency_indicator.to_string(),
        evidence_count: analysis.tac_readiness.supporting_evidence.len(),
    };
    
    // Data quality
    let (confidence, conf_indicator) = if analysis.total_iterations < 3 {
        ("Low - Insufficient data", "⚠️")
    } else if analysis.total_iterations < 5 {
        ("Moderate - Limited samples", "🟡")
    } else if analysis.total_iterations < 10 {
        ("Good - Adequate samples", "🟢")
    } else {
        ("High - Comprehensive data", "✅")
    };
    
    let data_quality = DataQualityIndicator {
        iterations: analysis.total_iterations,
        metrics_extracted: analysis.metrics.len(),
        confidence_level: confidence.to_string(),
        confidence_indicator: conf_indicator.to_string(),
    };
    
    DashboardSummary {
        overall_health,
        top_concerns,
        metric_summaries,
        tac_status,
        data_quality,
    }
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// TESTS
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_regex_pkt_inconsist() {
        let output = "pkt_inconsist    12345   0/s   drop";
        assert!(PKT_INCONSIST_RE.is_match(output));
        let caps = PKT_INCONSIST_RE.captures(output).unwrap();
        assert_eq!(&caps[1], "12345");
    }

    #[test]
    fn test_regex_cpu_dp() {
        let outputs = vec![
            "Dataplane CPU: 45%",
            "dp0 cpu utilization: 45%",
            "DP CPU: 45%",
            "cpu_dp: 45%",
        ];
        
        for output in outputs {
            assert!(CPU_DP_RE.is_match(output), "Failed to match: {}", output);
        }
    }

    #[test]
    fn test_regex_memory() {
        let outputs = vec![
            "Memory: 78%",
            "memory utilization: 78%",
            "mem used: 78%",
        ];
        
        for output in outputs {
            assert!(MEMORY_RE.is_match(output), "Failed to match: {}", output);
        }
    }

    #[test]
    fn test_extract_percentage() {
        assert_eq!(extract_percentage("CPU: 45%"), Some(45.0));
        assert_eq!(extract_percentage("Memory utilization: 78.5 %"), Some(78.5));
        assert_eq!(extract_percentage("No percentage here"), None);
    }

    #[test]
    fn test_command_context_relevance() {
        let counter_context = CommandContext {
            name: "Global Counters".to_string(),
            command: "show counter global filter delta yes".to_string(),
            category: "PacketBuffer".to_string(),
            is_delta_command: true,
        };

        let pkt_def = &METRIC_DEFINITIONS[0]; // pkt_inconsist
        assert!(counter_context.is_relevant_for(pkt_def));

        let resource_context = CommandContext {
            name: "Resource Monitor".to_string(),
            command: "show running resource-monitor second last 60".to_string(),
            category: "ResourceMonitor".to_string(),
            is_delta_command: false,
        };
        
        // CPU metric should be relevant for resource monitor
        let cpu_def = METRIC_DEFINITIONS.iter().find(|d| d.name == "cpu_dp").unwrap();
        assert!(resource_context.is_relevant_for(cpu_def));
    }

    #[test]
    fn test_metric_definitions_complete() {
        // Ensure we have metrics for all major categories
        let categories: Vec<_> = METRIC_DEFINITIONS.iter().map(|d| &d.category).collect();
        
        assert!(categories.contains(&&MetricCategory::PacketBuffer));
        assert!(categories.contains(&&MetricCategory::Resource));
        assert!(categories.contains(&&MetricCategory::Session));
        assert!(categories.contains(&&MetricCategory::Network));
        assert!(categories.contains(&&MetricCategory::Security));
        assert!(categories.contains(&&MetricCategory::Memory));
        assert!(categories.contains(&&MetricCategory::Dataplane));
    }
}
