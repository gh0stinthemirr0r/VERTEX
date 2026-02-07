//! Diagnostic Commands Module
//!
//! Comprehensive diagnostic command definitions for:
//! - Baseline system health checks
//! - PBP (Packet Buffer Protection) troubleshooting
//! - Peak Congestion analysis
//! - CTD (Critical Threat Detection) analysis
//! - Loop-based continuous monitoring
//!
//! All commands are safe for production use and will not impact traffic.

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// Diagnostic command definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticCommand {
    pub name: String,
    pub command: String,
    pub description: String,
    pub category: CommandCategory,
    pub timeout_secs: u64,
    pub critical: bool,
}

/// Command categories for organization
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CommandCategory {
    SystemHealth,
    PacketBuffer,
    ResourceMonitor,
    SessionAnalysis,
    DataplaneDebug,
    Logging,
    HighAvailability,
    NetworkInterfaces,
    Routing,
    Security,
    CTD,
    PeakCongestion,
    ZoneProtection,
}

impl std::fmt::Display for CommandCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CommandCategory::SystemHealth => write!(f, "System Health"),
            CommandCategory::PacketBuffer => write!(f, "Packet Buffer / PBP"),
            CommandCategory::ResourceMonitor => write!(f, "Resource Monitor"),
            CommandCategory::SessionAnalysis => write!(f, "Session Analysis"),
            CommandCategory::DataplaneDebug => write!(f, "Dataplane Debug"),
            CommandCategory::Logging => write!(f, "System Logging"),
            CommandCategory::HighAvailability => write!(f, "High Availability"),
            CommandCategory::NetworkInterfaces => write!(f, "Network Interfaces"),
            CommandCategory::Routing => write!(f, "Routing"),
            CommandCategory::Security => write!(f, "Security"),
            CommandCategory::CTD => write!(f, "CTD Analysis"),
            CommandCategory::PeakCongestion => write!(f, "Peak Congestion"),
            CommandCategory::ZoneProtection => write!(f, "Zone Protection"),
        }
    }
}

/// Global diagnostic state
#[allow(dead_code)]
#[derive(Default)]
pub struct DiagnosticState {
    pub stop_flag: Arc<AtomicBool>,
    pub is_running: Arc<AtomicBool>,
    pub current_iteration: Arc<std::sync::atomic::AtomicU32>,
}

#[allow(dead_code)]
impl DiagnosticState {
    pub fn new() -> Self {
        Self {
            stop_flag: Arc::new(AtomicBool::new(false)),
            is_running: Arc::new(AtomicBool::new(false)),
            current_iteration: Arc::new(std::sync::atomic::AtomicU32::new(0)),
        }
    }

    pub fn should_stop(&self) -> bool {
        self.stop_flag.load(Ordering::SeqCst)
    }

    pub fn request_stop(&self) {
        self.stop_flag.store(true, Ordering::SeqCst);
    }

    pub fn reset(&self) {
        self.stop_flag.store(false, Ordering::SeqCst);
        self.is_running.store(false, Ordering::SeqCst);
        self.current_iteration.store(0, Ordering::SeqCst);
    }

    pub fn set_running(&self, running: bool) {
        self.is_running.store(running, Ordering::SeqCst);
    }

    pub fn is_running(&self) -> bool {
        self.is_running.load(Ordering::SeqCst)
    }

    pub fn increment_iteration(&self) -> u32 {
        self.current_iteration.fetch_add(1, Ordering::SeqCst) + 1
    }

    pub fn get_iteration(&self) -> u32 {
        self.current_iteration.load(Ordering::SeqCst)
    }
}

/// Packet inconsistency analysis data for trend detection
#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PktInconsistAnalysis {
    pub samples: Vec<PktInconsistSample>,
    pub growth_rate_per_second: Option<f64>,
    pub is_concerning: bool,
    pub recommendation: String,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PktInconsistSample {
    pub timestamp: String,
    pub value: u64,
    pub delta: Option<u64>,
}

#[allow(dead_code)]
impl PktInconsistAnalysis {
    pub fn new() -> Self {
        Self {
            samples: Vec::new(),
            growth_rate_per_second: None,
            is_concerning: false,
            recommendation: String::new(),
        }
    }

    /// Add a sample and calculate trends
    pub fn add_sample(&mut self, timestamp: &str, value: u64) {
        let delta = self.samples.last().map(|s| {
            if value > s.value {
                value - s.value
            } else {
                0
            }
        });

        self.samples.push(PktInconsistSample {
            timestamp: timestamp.to_string(),
            value,
            delta,
        });

        // Calculate growth rate if we have enough samples
        if self.samples.len() >= 2 {
            self.calculate_growth_rate();
        }
    }

    fn calculate_growth_rate(&mut self) {
        if self.samples.len() < 2 {
            return;
        }

        let first = &self.samples[0];
        let last = self.samples.last().unwrap();

        // Assume ~30 seconds between samples for loop iterations
        let time_diff_secs = (self.samples.len() - 1) as f64 * 30.0;

        if time_diff_secs > 0.0 && last.value > first.value {
            let total_growth = last.value - first.value;
            self.growth_rate_per_second = Some(total_growth as f64 / time_diff_secs);

            // Analysis thresholds based on TAC feedback
            // pkt_inconsist growth > 100/sec is concerning
            // pkt_inconsist growth > 1000/sec is critical
            if let Some(rate) = self.growth_rate_per_second {
                if rate > 1000.0 {
                    self.is_concerning = true;
                    self.recommendation = format!(
                        "CRITICAL: pkt_inconsist growing at {:.2}/sec. This indicates severe packet-buffer \
                        lifecycle stress. Immediate TAC escalation recommended. Possible causes: \
                        bursty workloads, high churn in inspection paths, or software defect. \
                        Consider capturing tech support file and opening P1 case.",
                        rate
                    );
                } else if rate > 100.0 {
                    self.is_concerning = true;
                    self.recommendation = format!(
                        "WARNING: pkt_inconsist growing at {:.2}/sec. This indicates packet-buffer \
                        lifecycle stress. Monitor closely and prepare for TAC escalation. \
                        Correlate with traffic patterns and inspection policies.",
                        rate
                    );
                } else if rate > 10.0 {
                    self.is_concerning = false;
                    self.recommendation = format!(
                        "NOTICE: pkt_inconsist showing low growth rate ({:.2}/sec). \
                        This may be normal under certain workloads but should be monitored.",
                        rate
                    );
                } else {
                    self.is_concerning = false;
                    self.recommendation = "pkt_inconsist counter stable. No immediate concerns.".to_string();
                }
            }
        }
    }

    /// Generate TAC-ready analysis report
    pub fn generate_report(&self) -> String {
        let mut report = String::new();
        report.push_str("═══════════════════════════════════════════════════════════════════════════════\n");
        report.push_str(" PKT_INCONSIST ANALYSIS - PACKET BUFFER LIFECYCLE STRESS INDICATOR\n");
        report.push_str("═══════════════════════════════════════════════════════════════════════════════\n\n");

        if self.samples.is_empty() {
            report.push_str(" No samples collected.\n");
            return report;
        }

        report.push_str(&format!(" Total Samples: {}\n", self.samples.len()));

        if let Some(rate) = self.growth_rate_per_second {
            report.push_str(&format!(" Growth Rate: {:.2} per second\n", rate));
        }

        report.push_str(&format!(" Status: {}\n\n", if self.is_concerning { "⚠️  CONCERNING" } else { "✓ NORMAL" }));

        report.push_str(" Sample History:\n");
        report.push_str(" ───────────────────────────────────────────────────────────────────────────────\n");
        report.push_str(" | Timestamp           | Value        | Delta        |\n");
        report.push_str(" |─────────────────────|──────────────|──────────────|\n");

        for sample in &self.samples {
            let delta_str = sample.delta.map_or("N/A".to_string(), |d| format!("{}", d));
            report.push_str(&format!(
                " | {:<19} | {:>12} | {:>12} |\n",
                sample.timestamp, sample.value, delta_str
            ));
        }

        report.push_str(" ───────────────────────────────────────────────────────────────────────────────\n\n");
        report.push_str(" RECOMMENDATION:\n");
        report.push_str(&format!(" {}\n\n", self.recommendation));

        report.push_str(" TAC ESCALATION NOTES:\n");
        report.push_str(" • pkt_inconsist indicates packet buffer lifecycle stress\n");
        report.push_str(" • High growth rate = packets being processed out of expected lifecycle\n");
        report.push_str(" • Can be caused by: bursty workloads, inspection path churn, software defects\n");
        report.push_str(" • Provide this analysis with tech support file to TAC\n");

        report
    }
}

/// Get baseline diagnostic commands (run once at start)
pub fn get_baseline_commands() -> Vec<DiagnosticCommand> {
    vec![
        // ═══════════════════════════════════════════════════════════════════
        // SYSTEM HEALTH
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "System Info".to_string(),
            command: "show system info".to_string(),
            description: "Display system information including model, serial, PAN-OS version".to_string(),
            category: CommandCategory::SystemHealth,
            timeout_secs: 60,
            critical: true,
        },
        DiagnosticCommand {
            name: "System Resources".to_string(),
            command: "show system resources".to_string(),
            description: "Display CPU, memory, and disk utilization".to_string(),
            category: CommandCategory::SystemHealth,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "System Disk Space".to_string(),
            command: "show system disk-space".to_string(),
            description: "Display disk space utilization".to_string(),
            category: CommandCategory::SystemHealth,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "System Environment".to_string(),
            command: "show system environmentals".to_string(),
            description: "Display hardware environmental status (fans, temperature, power)".to_string(),
            category: CommandCategory::SystemHealth,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "System State".to_string(),
            command: "show system state".to_string(),
            description: "Display overall system state and health".to_string(),
            category: CommandCategory::SystemHealth,
            timeout_secs: 90,
            critical: false,
        },

        // ═══════════════════════════════════════════════════════════════════
        // HIGH AVAILABILITY - See Baseline HA section for comprehensive HA commands
        // ═══════════════════════════════════════════════════════════════════

        // ═══════════════════════════════════════════════════════════════════
        // LOGGING - Critical for TAC Analysis
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "System Logs".to_string(),
            command: "show log system direction equal backward receive_time in last-6-hrs".to_string(),
            description: "Display system log entries from last 6 hours".to_string(),
            category: CommandCategory::Logging,
            timeout_secs: 180,
            critical: false,
        },
        DiagnosticCommand {
            name: "Alarm Logs".to_string(),
            command: "show log alarm".to_string(),
            description: "Display alarm log entries".to_string(),
            category: CommandCategory::Logging,
            timeout_secs: 180,
            critical: false,
        },
        DiagnosticCommand {
            name: "Config Logs".to_string(),
            command: "show log config".to_string(),
            description: "Display configuration change log entries".to_string(),
            category: CommandCategory::Logging,
            timeout_secs: 180,
            critical: false,
        },
        DiagnosticCommand {
            name: "Crashinfo Summary".to_string(),
            command: "show crashinfo".to_string(),
            description: "Display crash information summary".to_string(),
            category: CommandCategory::Logging,
            timeout_secs: 180,
            critical: false,
        },
        DiagnosticCommand {
            name: "Crash Dumps List".to_string(),
            command: "show system files crashinfo".to_string(),
            description: "List available crash dump files".to_string(),
            category: CommandCategory::Logging,
            timeout_secs: 180,
            critical: false,
        },
        DiagnosticCommand {
            name: "MP Crash Log".to_string(),
            command: "less mp-log pan_crashinfo.log".to_string(),
            description: "View management plane crash logs".to_string(),
            category: CommandCategory::Logging,
            timeout_secs: 180,
            critical: false,
        },
        DiagnosticCommand {
            name: "Core Files List".to_string(),
            command: "show system files cores".to_string(),
            description: "List core dump files".to_string(),
            category: CommandCategory::Logging,
            timeout_secs: 180,
            critical: false,
        },
        DiagnosticCommand {
            name: "MP Messages Log".to_string(),
            command: "less mp-log messages".to_string(),
            description: "Recent daemonization/restart events and system messages".to_string(),
            category: CommandCategory::Logging,
            timeout_secs: 180,
            critical: false,
        },
        DiagnosticCommand {
            name: "MP Log - panio".to_string(),
            command: "tail follow yes mp-log panio.log".to_string(),
            description: "Display management plane I/O log tail".to_string(),
            category: CommandCategory::Logging,
            timeout_secs: 180,
            critical: false,
        },
        DiagnosticCommand {
            name: "MP Log - devsrvr".to_string(),
            command: "tail follow yes mp-log devsrvr.log".to_string(),
            description: "Display device server log tail".to_string(),
            category: CommandCategory::Logging,
            timeout_secs: 180,
            critical: false,
        },
        DiagnosticCommand {
            name: "MP Log - configd".to_string(),
            command: "tail follow yes mp-log configd.log".to_string(),
            description: "Display configuration daemon log - tracks config commits, validation errors, and commit performance issues that can cause control-plane delays affecting dataplane".to_string(),
            category: CommandCategory::Logging,
            timeout_secs: 180,
            critical: false,
        },
        DiagnosticCommand {
            name: "MP Log - ms".to_string(),
            command: "tail follow yes mp-log ms.log".to_string(),
            description: "Display management server log - tracks management plane operations, API calls, and inter-process communication issues".to_string(),
            category: CommandCategory::Logging,
            timeout_secs: 180,
            critical: false,
        },
        DiagnosticCommand {
            name: "MP Log - routed".to_string(),
            command: "tail mp-log routed.log".to_string(),
            description: "Display routing daemon log - routing flaps can cause session churn and PBP pressure".to_string(),
            category: CommandCategory::Logging,
            timeout_secs: 180,
            critical: false,
        },
        DiagnosticCommand {
            name: "MP Log - sslmgr".to_string(),
            command: "tail mp-log sslmgr.log".to_string(),
            description: "Display SSL manager log - SSL/TLS decryption issues can cause packet retention and PBP".to_string(),
            category: CommandCategory::Logging,
            timeout_secs: 180,
            critical: false,
        },
        DiagnosticCommand {
            name: "MP Log - useridd".to_string(),
            command: "tail mp-log useridd.log".to_string(),
            description: "Display User-ID daemon log - User-ID agent issues can cause policy evaluation delays".to_string(),
            category: CommandCategory::Logging,
            timeout_secs: 180,
            critical: false,
        },
        DiagnosticCommand {
            name: "MP Log - pan_task".to_string(),
            command: "tail mp-log pan_task.log".to_string(),
            description: "Display pan_task log - background task scheduling and execution issues".to_string(),
            category: CommandCategory::Logging,
            timeout_secs: 180,
            critical: false,
        },

        // ═══════════════════════════════════════════════════════════════════
        // PACKET BUFFER / PBP ANALYSIS
        // ═══════════════════════════════════════════════════════════════════
        // Session Packet Buffer Protection - covered in Baseline: Session Packet Buffer Protection below
        DiagnosticCommand {
            name: "Global Counters (pktbuf)".to_string(),
            command: "show counter global filter delta yes | match pktbuf".to_string(),
            description: "Display pktbuf related counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Global Counters (packet buffer)".to_string(),
            command: "show counter global filter delta yes | match packet buffer".to_string(),
            description: "Display packet buffer related counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Global Counters (pbp)".to_string(),
            command: "show counter global filter delta yes | match pbp".to_string(),
            description: "Display PBP related counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Global Counters (drop)".to_string(),
            command: "show counter global filter delta yes | match drop".to_string(),
            description: "Display drop counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Global Counters (discard)".to_string(),
            command: "show counter global filter delta yes | match discard".to_string(),
            description: "Display discard counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Global Counters (resource)".to_string(),
            command: "show counter global filter delta yes | match resource".to_string(),
            description: "Display resource related counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Global Counters (flow_rc)".to_string(),
            command: "show counter global filter delta yes | match flow_rc".to_string(),
            description: "Display flow_rc counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Global Counters (flow_dos)".to_string(),
            command: "show counter global filter delta yes | match flow_dos".to_string(),
            description: "Display flow_dos counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Global Counters (tcp_drop)".to_string(),
            command: "show counter global filter delta yes | match tcp_drop".to_string(),
            description: "Display tcp_drop counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Global Counters (lwm)".to_string(),
            command: "show counter global filter delta yes | match lwm".to_string(),
            description: "Display low water mark counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Global Counters (wqe)".to_string(),
            command: "show counter global filter delta yes | match wqe".to_string(),
            description: "Display WQE counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Global Counters (pbuf)".to_string(),
            command: "show counter global filter delta yes | match pbuf".to_string(),
            description: "Display pbuf counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Global Counters (congestion)".to_string(),
            command: "show counter global filter delta yes | match congestion".to_string(),
            description: "Display congestion counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Global Counters (Full Snapshot)".to_string(),
            command: "show counter global".to_string(),
            description: "Full global counter snapshot for baseline".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 180,
            critical: false,
        },
        // ═══════════════════════════════════════════════════════════════════
        // PKT_INCONSIST ANALYSIS - Critical TAC Escalation Artifact
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Pkt_Inconsist Counter (Baseline)".to_string(),
            command: "show counter global | match pkt_inconsist".to_string(),
            description: "Baseline pkt_inconsist counter - key indicator for packet buffer lifecycle stress".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "Packet Lifecycle (pkt_inconsist)".to_string(),
            command: "show counter global | match pkt_inconsist".to_string(),
            description: "Display pkt_inconsist counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Packet Lifecycle (pkt_alloc)".to_string(),
            command: "show counter global | match pkt_alloc".to_string(),
            description: "Display pkt_alloc counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Packet Lifecycle (pkt_free)".to_string(),
            command: "show counter global | match pkt_free".to_string(),
            description: "Display pkt_free counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Packet Lifecycle (pktbuf_)".to_string(),
            command: "show counter global | match pktbuf_".to_string(),
            description: "Display pktbuf_ counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Packet Lifecycle (packet_buffer)".to_string(),
            command: "show counter global | match packet_buffer".to_string(),
            description: "Display packet_buffer counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 120,
            critical: false,
        },

        // ═══════════════════════════════════════════════════════════════════
        // RESOURCE MONITOR - Peak Congestion Analysis
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Resource Monitor (Current)".to_string(),
            command: "show running resource-monitor".to_string(),
            description: "Display current resource utilization snapshot".to_string(),
            category: CommandCategory::ResourceMonitor,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Resource Monitor (Last 60s)".to_string(),
            command: "show running resource-monitor second last 60".to_string(),
            description: "Display resource utilization over the last 60 seconds".to_string(),
            category: CommandCategory::ResourceMonitor,
            timeout_secs: 180,
            critical: false,
        },
        DiagnosticCommand {
            name: "Resource Monitor Ingress Backlogs".to_string(),
            command: "show running resource-monitor ingress-backlogs".to_string(),
            description: "Display ingress backlog status - critical for peak congestion analysis".to_string(),
            category: CommandCategory::PeakCongestion,
            timeout_secs: 120,
            critical: false,
        },

        // ═══════════════════════════════════════════════════════════════════
        // SESSION ANALYSIS
        // ═══════════════════════════════════════════════════════════════════
        // Session Info - covered in Baseline: Session Info (Distribution) below
        DiagnosticCommand {
            name: "Session All (Summary)".to_string(),
            command: "show session all".to_string(),
            description: "Display all active sessions".to_string(),
            category: CommandCategory::SessionAnalysis,
            timeout_secs: 90,
            critical: false,
        },

        // ═══════════════════════════════════════════════════════════════════
        // DATAPLANE DEBUG - Safe Commands Only
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Dataplane Pool Statistics".to_string(),
            command: "debug dataplane pool statistics".to_string(),
            description: "Display dataplane memory pool statistics".to_string(),
            category: CommandCategory::DataplaneDebug,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "Dataplane POW Status".to_string(),
            command: "debug dataplane pow status".to_string(),
            description: "Display dataplane POW (Packet Order Workgroup) status".to_string(),
            category: CommandCategory::DataplaneDebug,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Dataplane Packet Diag Settings".to_string(),
            command: "debug dataplane packet-diag show setting".to_string(),
            description: "Display current packet diagnostic settings".to_string(),
            category: CommandCategory::DataplaneDebug,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "Dataplane Internal Statistics".to_string(),
            command: "show running resource-monitor minute".to_string(),
            description: "Display dataplane resource statistics per minute".to_string(),
            category: CommandCategory::DataplaneDebug,
            timeout_secs: 120,
            critical: false,
        },

        // ═══════════════════════════════════════════════════════════════════
        // BASELINE: INTERFACE & HARDWARE STATE (Category 1)
        // Establishes normal behavior - do not diff these every loop
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Baseline: Interface All".to_string(),
            command: "show interface all".to_string(),
            description: "Baseline: Expected RX/TX queue depths, normal link speeds and duplex, any pre-existing errors or drops. Microbursts don't show in averages - you need a 'normal queue' reference.".to_string(),
            category: CommandCategory::NetworkInterfaces,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Baseline: Interface Hardware".to_string(),
            command: "show interface hardware".to_string(),
            description: "Baseline: Interface hardware state for queue depth reference. Critical for detecting microburst/saturation preceding PBP.".to_string(),
            category: CommandCategory::NetworkInterfaces,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Baseline: Interface Logical".to_string(),
            command: "show interface logical".to_string(),
            description: "Baseline: Logical interface state and configuration for reference.".to_string(),
            category: CommandCategory::NetworkInterfaces,
            timeout_secs: 120,
            critical: false,
        },
        
        // ═══════════════════════════════════════════════════════════════════
        // BASELINE: DATAPLANE & SESSION DISTRIBUTION (Category 2)
        // Establishes normal DP core utilization and session hashing balance
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Baseline: Session Info (Distribution)".to_string(),
            command: "show session info".to_string(),
            description: "Baseline: General session info including distribution stats on multi-DP platforms.".to_string(),
            category: CommandCategory::SessionAnalysis,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Baseline: Session Distribution Policy".to_string(),
            command: "show session distribution policy".to_string(),
            description: "Baseline: Session distribution across slots/DPs (PA-5000/PA-7000 series).".to_string(),
            category: CommandCategory::SessionAnalysis,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Baseline: Resource Monitor Minute (60s)".to_string(),
            command: "show running resource-monitor minute last 60".to_string(),
            description: "Baseline: Dataplane CPU and resource utilization over 60 seconds for reference. Critical for detecting hash imbalance → localized descriptor exhaustion.".to_string(),
            category: CommandCategory::ResourceMonitor,
            timeout_secs: 120,
            critical: false,
        },
        
        // ═══════════════════════════════════════════════════════════════════
        // BASELINE: NAT & TRANSLATION CHARACTERISTICS (Category 3)
        // Establishes normal NAT rule activity and session lifetime
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Baseline: NAT Counters".to_string(),
            command: "show counter global filter delta yes | match nat".to_string(),
            description: "Baseline: Normal NAT counter growth rate. Translation churn consuming descriptors, not traffic volume.".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 90,
            critical: false,
        },
        
        // ═══════════════════════════════════════════════════════════════════
        // BASELINE: APP-ID / DECRYPTION COST PROFILE (Category 4)
        // Establishes normal App-ID processing cost and packet lifetime
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Baseline: Session Packet Buffer Protection".to_string(),
            command: "show session packet-buffer-protection".to_string(),
            description: "Baseline: Packet buffer protection state for reference. Descriptor growth without ingress spikes indicates inspection-induced packet retention.".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 60,
            critical: false,
        },
        
        // ═══════════════════════════════════════════════════════════════════
        // BASELINE: HA & SYNC HEALTH (Category 5)
        // Establishes normal sync latency and session replication rate
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Baseline: HA All".to_string(),
            command: "show high-availability all".to_string(),
            description: "Baseline: Normal sync latency, typical session replication rate, baseline cleanup behavior. HA degradation is subtle and cumulative.".to_string(),
            category: CommandCategory::HighAvailability,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Baseline: HA State Synchronization".to_string(),
            command: "show high-availability state-synchronization".to_string(),
            description: "Baseline: Detailed HA state sync info.".to_string(),
            category: CommandCategory::HighAvailability,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Baseline: HA Link Monitoring".to_string(),
            command: "show high-availability link-monitoring".to_string(),
            description: "Baseline: HA link stats including HA1/HA2 sync traffic.".to_string(),
            category: CommandCategory::HighAvailability,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Baseline: HA Path Monitoring".to_string(),
            command: "show high-availability path-monitoring".to_string(),
            description: "Baseline: HA path monitoring status.".to_string(),
            category: CommandCategory::HighAvailability,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Baseline: HA Session Sync Pending".to_string(),
            command: "show high-availability session-reestablish-status".to_string(),
            description: "Baseline: Session sync pending queue status.".to_string(),
            category: CommandCategory::HighAvailability,
            timeout_secs: 90,
            critical: false,
        },
        
        // ═══════════════════════════════════════════════════════════════════
        // BASELINE: PLATFORM & ENVIRONMENTAL HEALTH (Category 6)
        // Establishes normal temperature ranges and power state
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Baseline: System Environmentals".to_string(),
            command: "show system environmentals".to_string(),
            description: "Baseline: Normal temperature ranges, fan and power state, no throttling or retry patterns. Thermal throttling increases packet lifetime without obvious alarms.".to_string(),
            category: CommandCategory::SystemHealth,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Baseline: System State (MPRelay)".to_string(),
            command: "show system state filter sw.mprelay".to_string(),
            description: "Baseline: Management plane relay state for reference. Control-plane contention causing dataplane backpressure.".to_string(),
            category: CommandCategory::SystemHealth,
            timeout_secs: 90,
            critical: false,
        },

        // ═══════════════════════════════════════════════════════════════════
        // CTD ANALYSIS
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Threat Logs".to_string(),
            command: "show log threat".to_string(),
            description: "Display recent threat log entries for CTD analysis".to_string(),
            category: CommandCategory::CTD,
            timeout_secs: 180,
            critical: false,
        },
        DiagnosticCommand {
            name: "WildFire Status".to_string(),
            command: "show wildfire status".to_string(),
            description: "Display WildFire analysis status".to_string(),
            category: CommandCategory::CTD,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "URL Cloud Status".to_string(),
            command: "show url-cloud status".to_string(),
            description: "Display URL filtering cloud status".to_string(),
            category: CommandCategory::CTD,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "WildFire Statistics".to_string(),
            command: "show wildfire statistics".to_string(),
            description: "Display WildFire scanning statistics".to_string(),
            category: CommandCategory::CTD,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "DNS Proxy Statistics".to_string(),
            command: "show dns-proxy statistics all".to_string(),
            description: "Display DNS proxy statistics for DNS security analysis".to_string(),
            category: CommandCategory::CTD,
            timeout_secs: 60,
            critical: false,
        },

        // ═══════════════════════════════════════════════════════════════════
        // PEAK CONGESTION ANALYSIS
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "QoS Interfaces".to_string(),
            command: "[DYNAMIC:QOS_INTERFACES]".to_string(),
            description: "Display QoS statistics for all interfaces (dynamic)".to_string(),
            category: CommandCategory::PeakCongestion,
            timeout_secs: 300,
            critical: false,
        },
        DiagnosticCommand {
            name: "NAT Pool Usage".to_string(),
            command: "show running nat-policy".to_string(),
            description: "Display NAT pool usage which can cause congestion".to_string(),
            category: CommandCategory::PeakCongestion,
            timeout_secs: 10,  // Short timeout - this command can hang
            critical: false,
        },
        DiagnosticCommand {
            name: "Traffic Logs".to_string(),
            command: "show log traffic".to_string(),
            description: "Display recent traffic log entries".to_string(),
            category: CommandCategory::Logging,
            timeout_secs: 120,
            critical: false,
        },

        // ═══════════════════════════════════════════════════════════════════
        // ROUTING AND CONNECTIVITY
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Routing Table Summary".to_string(),
            command: "show routing summary".to_string(),
            description: "Display routing table summary".to_string(),
            category: CommandCategory::Routing,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "BGP Summary".to_string(),
            command: "show routing protocol bgp summary".to_string(),
            description: "Display BGP peer summary".to_string(),
            category: CommandCategory::Routing,
            timeout_secs: 60,
            critical: false,
        },

        // ═══════════════════════════════════════════════════════════════════
        // ADDITIONAL USEFUL COMMANDS FOR TAC
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Software Version".to_string(),
            command: "show system software status".to_string(),
            description: "Display software version details".to_string(),
            category: CommandCategory::SystemHealth,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "License Info".to_string(),
            command: "request license info".to_string(),
            description: "Display license information".to_string(),
            category: CommandCategory::SystemHealth,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "Jobs".to_string(),
            command: "show jobs processed".to_string(),
            description: "Display processed commit jobs".to_string(),
            category: CommandCategory::SystemHealth,
            timeout_secs: 60,
            critical: false,
        },

        // ═══════════════════════════════════════════════════════════════════
        // ADDITIONAL DATAPLANE DIAGNOSTICS FOR PBP/CONGESTION ANALYSIS
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Dataplane Accelerated Aging".to_string(),
            command: "show session info | match \"accelerated aging\"".to_string(),
            description: "Display accelerated aging status - indicates session table pressure".to_string(),
            category: CommandCategory::DataplaneDebug,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "Dataplane Buffer Statistics".to_string(),
            command: "debug dataplane internal fpp statistics".to_string(),
            description: "Display internal dataplane memory statistics for buffer analysis".to_string(),
            category: CommandCategory::DataplaneDebug,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Session Meter".to_string(),
            command: "show session meter".to_string(),
            description: "Display session rate meter - tracks CPS and session creation rate".to_string(),
            category: CommandCategory::SessionAnalysis,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "Flow Session Usage".to_string(),
            command: "show counter global | match \"flow_|session_\"".to_string(),
            description: "Display flow and session related counters for baseline".to_string(),
            category: CommandCategory::SessionAnalysis,
            timeout_secs: 90,
            critical: false,
        },

        // ═══════════════════════════════════════════════════════════════════
        // DECRYPTION & CONTENT INSPECTION (Can Cause PBP)
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "SSL Decryption Statistics".to_string(),
            command: "show system setting ssl-decrypt rewrite-stats".to_string(),
            description: "Display SSL decryption statistics - heavy decryption can cause packet retention".to_string(),
            category: CommandCategory::Security,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "SSL Decryption Certificate Cache".to_string(),
            command: "show system setting ssl-decrypt certificate-cache".to_string(),
            description: "Display SSL certificate cache status - cache misses increase processing time".to_string(),
            category: CommandCategory::Security,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "Content Inspection Status".to_string(),
            command: "show system state filter sys.s*.p*".to_string(),
            description: "Display content inspection process status".to_string(),
            category: CommandCategory::Security,
            timeout_secs: 90,
            critical: false,
        },

        // ═══════════════════════════════════════════════════════════════════
        // MANAGEMENT PLANE HEALTH (MP Issues Can Backpressure DP)
        // ═══════════════════════════════════════════════════════════════════
        // Process List - same as Software Version above, removed duplicate

        // ═══════════════════════════════════════════════════════════════════
        // ADDITIONAL COUNTERS FOR ROOT CAUSE ANALYSIS
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Flow Action Drop Counters".to_string(),
            command: "show counter global | match flow_action_drop".to_string(),
            description: "Display flow action drop counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Flow Action Deny Counters".to_string(),
            command: "show counter global | match flow_action_deny".to_string(),
            description: "Display flow action deny counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Flow Forward Counters".to_string(),
            command: "show counter global | match flow_fwd_".to_string(),
            description: "Display flow forward counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Flow Teardown Counters".to_string(),
            command: "show counter global | match flow_teardown".to_string(),
            description: "Display flow teardown counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "TCP Drop Counters".to_string(),
            command: "show counter global | match tcp_drop".to_string(),
            description: "Display TCP drop counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "TCP Out of Window Counters".to_string(),
            command: "show counter global | match tcp_out_of_wnd".to_string(),
            description: "Display TCP out of window counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "TCP State Counters".to_string(),
            command: "show counter global | match tcp_state".to_string(),
            description: "Display TCP state machine counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Resource Unavailable Counters".to_string(),
            command: "show counter global | match resource_unavail".to_string(),
            description: "Display resource unavailable counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "No Resource Counters".to_string(),
            command: "show counter global | match no_".to_string(),
            description: "Display no resource counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Exhaust Counters".to_string(),
            command: "show counter global | match exhaust".to_string(),
            description: "Display exhaustion counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Limit Counters".to_string(),
            command: "show counter global | match limit".to_string(),
            description: "Display limit counters".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 90,
            critical: false,
        },
    ]
}

/// Get loop diagnostic commands (run continuously for monitoring)
/// These are specifically for PBP, Peak Congestion, and CTD analysis
pub fn get_loop_commands() -> Vec<DiagnosticCommand> {
    vec![
        // ═══════════════════════════════════════════════════════════════════
        // TIME SYNCHRONIZATION
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Clock".to_string(),
            command: "show clock".to_string(),
            description: "Display current time for log correlation".to_string(),
            category: CommandCategory::SystemHealth,
            timeout_secs: 10,
            critical: false,
        },

        // ═══════════════════════════════════════════════════════════════════
        // COUNTER DELTA ANALYSIS
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Global Counters (Delta)".to_string(),
            command: "show counter global filter delta yes".to_string(),
            description: "Display global counter deltas - key for identifying active issues".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Global Counters (Packet Filter Delta)".to_string(),
            command: "show counter global filter delta yes packet-filter yes".to_string(),
            description: "Display packet-filtered counter deltas".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 90,
            critical: false,
        },

        // ═══════════════════════════════════════════════════════════════════
        // RESOURCE MONITORING - Critical for Peak Congestion
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Resource Monitor (Last 60s)".to_string(),
            command: "show running resource-monitor second last 60".to_string(),
            description: "Display 60-second resource utilization".to_string(),
            category: CommandCategory::ResourceMonitor,
            timeout_secs: 120,
            critical: false,
        },

        // ═══════════════════════════════════════════════════════════════════
        // PACKET BUFFER PROTECTION - see Loop: Session Packet Buffer Protection below
        // ═══════════════════════════════════════════════════════════════════

        // ═══════════════════════════════════════════════════════════════════
        // PKT_INCONSIST TREND MONITORING - TAC Escalation Artifact
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Pkt_Inconsist Counter (Loop Sample)".to_string(),
            command: "show counter global | match pkt_inconsist".to_string(),
            description: "Track pkt_inconsist growth rate - critical for packet buffer lifecycle stress detection".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "Packet Buffer Stress Counters".to_string(),
            command: "show counter global filter delta yes | match \"pkt_inconsist|pktbuf_|packet_buffer|flow_policy_pktbuf|lwm\"".to_string(),
            description: "Delta counters for packet buffer stress indicators".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 90,
            critical: false,
        },

        // ═══════════════════════════════════════════════════════════════════
        // INGRESS BACKLOGS - Peak Congestion Key Metric
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Ingress Backlogs (First Sample)".to_string(),
            command: "show running resource-monitor ingress-backlogs".to_string(),
            description: "Display ingress backlog status - first sample".to_string(),
            category: CommandCategory::PeakCongestion,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "Ingress Backlogs (Second Sample)".to_string(),
            command: "show running resource-monitor ingress-backlogs".to_string(),
            description: "Display ingress backlog status - second sample for trend".to_string(),
            category: CommandCategory::PeakCongestion,
            timeout_secs: 60,
            critical: false,
        },

        // ═══════════════════════════════════════════════════════════════════
        // SESSION ANALYSIS - see Loop: Session Info (Distribution) below
        // ═══════════════════════════════════════════════════════════════════

        // ═══════════════════════════════════════════════════════════════════
        // DATAPLANE POW - Critical for PBP Analysis
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "POW Performance (First Sample)".to_string(),
            command: "debug dataplane pow performance all".to_string(),
            description: "Display POW performance - first sample".to_string(),
            category: CommandCategory::DataplaneDebug,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "POW Performance (Second Sample)".to_string(),
            command: "debug dataplane pow performance all".to_string(),
            description: "Display POW performance - second sample for delta".to_string(),
            category: CommandCategory::DataplaneDebug,
            timeout_secs: 60,
            critical: false,
        },

        // ═══════════════════════════════════════════════════════════════════
        // ADDITIONAL DATAPLANE DEBUG
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Packet Diag Settings".to_string(),
            command: "debug dataplane packet-diag show setting".to_string(),
            description: "Display packet diagnostic settings".to_string(),
            category: CommandCategory::DataplaneDebug,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "Pool Statistics".to_string(),
            command: "debug dataplane pool statistics".to_string(),
            description: "Display memory pool statistics".to_string(),
            category: CommandCategory::DataplaneDebug,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "POW Status".to_string(),
            command: "debug dataplane pow status".to_string(),
            description: "Display detailed POW status".to_string(),
            category: CommandCategory::DataplaneDebug,
            timeout_secs: 120,
            critical: false,
        },

        // ═══════════════════════════════════════════════════════════════════
        // CTD CONTINUOUS MONITORING
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Threat Counter Delta (threat)".to_string(),
            command: "show counter global filter delta yes | match threat".to_string(),
            description: "Display threat counter deltas".to_string(),
            category: CommandCategory::CTD,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Threat Counter Delta (virus)".to_string(),
            command: "show counter global filter delta yes | match virus".to_string(),
            description: "Display virus counter deltas".to_string(),
            category: CommandCategory::CTD,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Threat Counter Delta (spyware)".to_string(),
            command: "show counter global filter delta yes | match spyware".to_string(),
            description: "Display spyware counter deltas".to_string(),
            category: CommandCategory::CTD,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Threat Counter Delta (vulnerability)".to_string(),
            command: "show counter global filter delta yes | match vulnerability".to_string(),
            description: "Display vulnerability counter deltas".to_string(),
            category: CommandCategory::CTD,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Threat Counter Delta (wildfire)".to_string(),
            command: "show counter global filter delta yes | match wildfire".to_string(),
            description: "Display wildfire counter deltas".to_string(),
            category: CommandCategory::CTD,
            timeout_secs: 90,
            critical: false,
        },

        // ═══════════════════════════════════════════════════════════════════
        // SYSTEM RESOURCES - see Loop: System Resources (MP) below
        // ═══════════════════════════════════════════════════════════════════

        // ═══════════════════════════════════════════════════════════════════
        // ZONE PROTECTION
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Zone Protection Inside".to_string(),
            command: "show zone-protection zone inside".to_string(),
            description: "Display zone protection statistics for inside zone".to_string(),
            category: CommandCategory::ZoneProtection,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "Zone Protection Outside".to_string(),
            command: "show zone-protection zone outside".to_string(),
            description: "Display zone protection statistics for outside zone".to_string(),
            category: CommandCategory::ZoneProtection,
            timeout_secs: 60,
            critical: false,
        },
        
        // ═══════════════════════════════════════════════════════════════════
        // LOOP: INTERFACE QUEUE PRESSURE (Category 7)
        // Run every 30-60 seconds during impact window - diffed and correlated
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Loop: Interface Hardware (Queue Pressure)".to_string(),
            command: "show interface hardware".to_string(),
            description: "Loop: RX/TX queue growth over time, queues that stop draining, correlation to ingress backlog rise. Root-cause signal: Microburst / interface saturation preceding PBP.".to_string(),
            category: CommandCategory::NetworkInterfaces,
            timeout_secs: 120,
            critical: false,
        },
        
        // ═══════════════════════════════════════════════════════════════════
        // LOOP: DATAPLANE CORE IMBALANCE (Category 8)
        // Detects hash imbalance → localized descriptor exhaustion
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Loop: Resource Monitor Minute (60s)".to_string(),
            command: "show running resource-monitor minute last 60".to_string(),
            description: "Loop: Dataplane CPU utilization over time. Root-cause signal: Hash imbalance → localized descriptor exhaustion.".to_string(),
            category: CommandCategory::ResourceMonitor,
            timeout_secs: 120,
            critical: false,
        },
        // Loop: Resource Monitor Ingress Backlogs - covered by Ingress Backlogs First/Second Sample above
        DiagnosticCommand {
            name: "Loop: Session Info (Distribution)".to_string(),
            command: "show session info".to_string(),
            description: "Loop: General session info including distribution stats on multi-DP platforms.".to_string(),
            category: CommandCategory::SessionAnalysis,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: Session Distribution Policy".to_string(),
            command: "show session distribution policy".to_string(),
            description: "Loop: Session distribution across slots/DPs (PA-5000/PA-7000 series).".to_string(),
            category: CommandCategory::SessionAnalysis,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: Session Meter".to_string(),
            command: "show session meter".to_string(),
            description: "Loop: Current session counts and rate.".to_string(),
            category: CommandCategory::SessionAnalysis,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: Resource Monitor Minute (5s)".to_string(),
            command: "show running resource-monitor minute last 5".to_string(),
            description: "Loop: Short-term resource monitoring for quick trend detection.".to_string(),
            category: CommandCategory::ResourceMonitor,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: Session Distribution Policy Alt".to_string(),
            command: "show session distribution policy".to_string(),
            description: "Loop: Alternative session distribution policy command.".to_string(),
            category: CommandCategory::SessionAnalysis,
            timeout_secs: 90,
            critical: false,
        },
        
        // ═══════════════════════════════════════════════════════════════════
        // LOOP: NAT CHURN ACCELERATION (Category 9)
        // Translation churn consuming descriptors, not traffic volume
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Loop: NAT Counters (Delta)".to_string(),
            command: "show counter global filter delta yes | match nat".to_string(),
            description: "Loop: NAT counters rising faster than sessions, high create/destroy ratio. Root-cause signal: Translation churn consuming descriptors, not traffic volume.".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 90,
            critical: false,
        },
        // Loop: Session Info (NAT Churn) - covered by Loop: Session Info (Distribution) above
        
        // ═══════════════════════════════════════════════════════════════════
        // LOOP: PACKET BUFFER PROTECTION MONITORING (Category 10)
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Loop: Session Packet Buffer Protection".to_string(),
            command: "show session packet-buffer-protection".to_string(),
            description: "Loop: PBP status to detect inspection-induced backpressure.".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 60,
            critical: false,
        },
        
        // ═══════════════════════════════════════════════════════════════════
        // LOOP: HA SYNC DEGRADATION (Category 11)
        // State handling degradation amplifying PBP
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Loop: HA State Synchronization".to_string(),
            command: "show high-availability state-synchronization".to_string(),
            description: "Loop: Detailed HA state sync info for detecting degradation.".to_string(),
            category: CommandCategory::HighAvailability,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: HA All".to_string(),
            command: "show high-availability all".to_string(),
            description: "Loop: Full HA status including sync stats.".to_string(),
            category: CommandCategory::HighAvailability,
            timeout_secs: 120,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: HA Link Monitoring".to_string(),
            command: "show high-availability link-monitoring".to_string(),
            description: "Loop: HA link stats including HA1/HA2 sync traffic.".to_string(),
            category: CommandCategory::HighAvailability,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: HA Path Monitoring".to_string(),
            command: "show high-availability path-monitoring".to_string(),
            description: "Loop: HA path monitoring status.".to_string(),
            category: CommandCategory::HighAvailability,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: HA State".to_string(),
            command: "show high-availability state".to_string(),
            description: "Loop: HA state for detecting changes.".to_string(),
            category: CommandCategory::HighAvailability,
            timeout_secs: 90,
            critical: false,
        },
        
        // ═══════════════════════════════════════════════════════════════════
        // LOOP: MANAGEMENT & JOB CONTENTION (Category 12)
        // Control-plane contention causing dataplane backpressure
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Loop: Jobs All".to_string(),
            command: "show jobs all".to_string(),
            description: "Loop: Commits, installs, log maintenance overlapping event, mgmt stalls preceding logging pressure. Root-cause signal: Control-plane contention causing dataplane backpressure.".to_string(),
            category: CommandCategory::SystemHealth,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: System Resources (MP)".to_string(),
            command: "show system resources".to_string(),
            description: "Loop: MP CPU/memory/load for detecting management plane contention.".to_string(),
            category: CommandCategory::SystemHealth,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: Interface Management".to_string(),
            command: "show interface management".to_string(),
            description: "Loop: Management interface status.".to_string(),
            category: CommandCategory::NetworkInterfaces,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: System Info".to_string(),
            command: "show system info".to_string(),
            description: "Loop: General system status including MP info.".to_string(),
            category: CommandCategory::SystemHealth,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: Software Status".to_string(),
            command: "show system software status".to_string(),
            description: "Loop: Software/process status.".to_string(),
            category: CommandCategory::SystemHealth,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: Debug Management Server".to_string(),
            command: "debug management-server show".to_string(),
            description: "Loop: Management server processes status.".to_string(),
            category: CommandCategory::SystemHealth,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: System Disk Space".to_string(),
            command: "show system disk-space".to_string(),
            description: "Loop: MP disk usage.".to_string(),
            category: CommandCategory::SystemHealth,
            timeout_secs: 60,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: System LogDB Quota".to_string(),
            command: "show system logdb-quota".to_string(),
            description: "Loop: Log/config storage usage.".to_string(),
            category: CommandCategory::SystemHealth,
            timeout_secs: 180,
            critical: false,
        },
        // Loop: Resource Monitor Minute (5s) - MP/DP - covered by Loop: Resource Monitor Minute (5s) above

        // ═══════════════════════════════════════════════════════════════════
        // LOOP: ADDITIONAL CRITICAL METRICS FOR TREND ANALYSIS
        // ═══════════════════════════════════════════════════════════════════
        DiagnosticCommand {
            name: "Loop: SSL Metrics".to_string(),
            command: "show counter global filter delta yes | match ssl_".to_string(),
            description: "Loop: SSL counter deltas".to_string(),
            category: CommandCategory::Security,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: Decrypt Metrics".to_string(),
            command: "show counter global filter delta yes | match decrypt".to_string(),
            description: "Loop: Decryption counter deltas".to_string(),
            category: CommandCategory::Security,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: Flow Action Drop".to_string(),
            command: "show counter global filter delta yes | match flow_action_drop".to_string(),
            description: "Loop: Flow action drop deltas".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: Flow Action Deny".to_string(),
            command: "show counter global filter delta yes | match flow_action_deny".to_string(),
            description: "Loop: Flow action deny deltas".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: Flow DOS".to_string(),
            command: "show counter global filter delta yes | match flow_dos_".to_string(),
            description: "Loop: Flow DOS deltas".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: Flow Policy Deny".to_string(),
            command: "show counter global filter delta yes | match flow_policy_deny".to_string(),
            description: "Loop: Flow policy deny deltas".to_string(),
            category: CommandCategory::PacketBuffer,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: Session Aged".to_string(),
            command: "show counter global filter delta yes | match session_aged".to_string(),
            description: "Loop: Session aged deltas".to_string(),
            category: CommandCategory::SessionAnalysis,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: Session Discard".to_string(),
            command: "show counter global filter delta yes | match session_discard".to_string(),
            description: "Loop: Session discard deltas".to_string(),
            category: CommandCategory::SessionAnalysis,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: Session Timeout".to_string(),
            command: "show counter global filter delta yes | match session_timeout".to_string(),
            description: "Loop: Session timeout deltas".to_string(),
            category: CommandCategory::SessionAnalysis,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: Aged Out".to_string(),
            command: "show counter global filter delta yes | match aged_out".to_string(),
            description: "Loop: Aged out deltas".to_string(),
            category: CommandCategory::SessionAnalysis,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: Interface Counters Delta".to_string(),
            command: "show counter global filter delta yes | match interface_".to_string(),
            description: "Loop: Interface counter deltas".to_string(),
            category: CommandCategory::NetworkInterfaces,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: Port Counters Delta".to_string(),
            command: "show counter global filter delta yes | match port_".to_string(),
            description: "Loop: Port counter deltas".to_string(),
            category: CommandCategory::NetworkInterfaces,
            timeout_secs: 90,
            critical: false,
        },
        DiagnosticCommand {
            name: "Loop: Descriptor Pool Status".to_string(),
            command: "debug dataplane pool statistics | match \"desc\\|alloc\\|free\\|total\"".to_string(),
            description: "Loop: Descriptor pool allocation status - key indicator for buffer exhaustion".to_string(),
            category: CommandCategory::DataplaneDebug,
            timeout_secs: 60,
            critical: false,
        },
    ]
}

/// Command execution result for frontend
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandResult {
    pub name: String,
    pub command: String,
    pub category: String,
    pub output: String,
    pub duration_ms: u64,
    pub success: bool,
    pub error: Option<String>,
    pub timestamp: String,
}

/// Diagnostic session summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticSummary {
    pub session_id: String,
    pub firewall_host: String,
    pub firewall_hostname: Option<String>,
    pub username: String,
    pub session_start: String,
    pub session_end: Option<String>,
    pub total_commands: u32,
    pub successful_commands: u32,
    pub failed_commands: u32,
    pub total_iterations: u32,
    pub baseline_results: Vec<CommandResult>,
    pub loop_results: Vec<Vec<CommandResult>>,
}
