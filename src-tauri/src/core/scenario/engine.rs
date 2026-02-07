//! Scenario execution engine with 115+ diagnostic scenarios
//!
//! This module contains comprehensive troubleshooting scenarios for Palo Alto Networks
//! firewalls, organized into 24 groups (12 Palo Alto-specific + 12 Enterprise).

use std::collections::HashMap;

use crate::core::session::BucketType;
use super::types::{
    CommandParameter, Scenario, ScenarioCommand, ScenarioComplexity,
    ScenarioGroupId, ScenarioGroupSummary, ScenarioStep, ScenarioSummary,
};

/// Scenario engine for managing and executing diagnostic scenarios
pub struct ScenarioEngine {
    scenarios: HashMap<String, Scenario>,
    groups: HashMap<ScenarioGroupId, Vec<String>>,
}

impl ScenarioEngine {
    /// Create a new scenario engine with all scenarios loaded
    pub fn new() -> Self {
        let mut engine = Self {
            scenarios: HashMap::new(),
            groups: HashMap::new(),
        };
        engine.load_all_scenarios();
        engine
    }

    /// Load all scenarios into the engine
    fn load_all_scenarios(&mut self) {
        // Group 1: Packet Processing & PCP
        self.load_packet_processing_scenarios();

        // Group 2: Dataplane CPU
        self.load_dataplane_cpu_scenarios();

        // Group 3: Packet Buffer & Descriptor
        self.load_packet_buffer_scenarios();

        // Group 4: Session Table & CPS
        self.load_session_table_scenarios();

        // Group 5: NAT Behaviors
        self.load_nat_scenarios();

        // Group 6: App-ID & Content Inspection
        self.load_appid_scenarios();

        // Group 7: Decryption
        self.load_decryption_scenarios();

        // Group 8: Logging Impact
        self.load_logging_scenarios();

        // Group 9: Policy Evaluation
        self.load_policy_scenarios();

        // Group 10: HA Traffic Effects
        self.load_ha_scenarios();

        // Group 11: Interface & Hardware
        self.load_interface_scenarios();

        // Group 12: Diagnostic Pitfalls
        self.load_diagnostic_pitfalls_scenarios();

        // Enterprise Groups 13-24
        self.load_enterprise_scenarios();
    }

    fn add_scenario(&mut self, scenario: Scenario) {
        let id = scenario.id.clone();
        let group_id = scenario.group_id;
        self.scenarios.insert(id.clone(), scenario);
        self.groups.entry(group_id).or_default().push(id);
    }

    // ═══════════════════════════════════════════════════════════════════════════════
    // Group 1: Packet Processing & PCP (14 scenarios)
    // ═══════════════════════════════════════════════════════════════════════════════

    fn load_packet_processing_scenarios(&mut self) {
        // PCP-001: Buffer Protection
        self.add_scenario(Scenario {
            id: "pcp-001".into(),
            group_id: ScenarioGroupId::PacketProcessingPcp,
            name: "PCP packet loss due to packet buffer protection".into(),
            description: "Packet buffer protection is triggering, causing packet drops to protect the dataplane from exhaustion.".into(),
            symptoms: vec![
                "Intermittent packet drops across multiple flows".into(),
                "show counter global shows pkt_buf_protection increments".into(),
                "Drops not correlated with interface errors".into(),
                "Traffic drops during high utilization periods".into(),
            ],
            root_causes: vec![
                "Traffic volume exceeding dataplane capacity".into(),
                "Burst traffic overwhelming buffers".into(),
                "Slow-path processing consuming buffers".into(),
                "Logging backpressure holding buffers".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Check packet buffer protection counters".into(),
                    description: "Review global counters for buffer protection triggers".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session packet-buffer-protection".into(),
                        "show counter global filter delta yes | match pkt_buf|packet_buffer|buffer".into(),
                        "show counter global filter severity drop delta yes".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Check dataplane resource utilization".into(),
                    description: "Review CPU, memory, and buffer usage".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show running resource-monitor minute last 5".into(),
                        "show running resource-monitor ingress-backlogs".into(),
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        "show system state filter-pretty sys.s1.p*.s.cpu".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Identify high-volume sessions".into(),
                    description: "Find sessions consuming the most resources".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session info".into(),
                        "show session meter".into(),
                        "show session distribution".into(),
                        "show session all filter count yes".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::FastLoop, BucketType::DataplaneDeepDive],
            kb_articles: vec!["https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClVH".into()],
            estimated_duration_seconds: 210,
            complexity: ScenarioComplexity::High,
        });

        // PCP-002: Microbursts
        // Note: PAN-OS CLI has limited sub-second visibility - minimum granularity is minute.
        // For true microburst analysis, external tools (SNMP polling, packet capture) may be needed.
        self.add_scenario(Scenario {
            id: "pcp-002".into(),
            group_id: ScenarioGroupId::PacketProcessingPcp,
            name: "PCP drops during traffic microbursts".into(),
            description: "Short-duration traffic spikes overwhelming packet buffers faster than steady-state monitoring can detect.".into(),
            symptoms: vec![
                "Intermittent drops not visible in average throughput".into(),
                "Millisecond-level traffic spikes".into(),
                "Counters increment in bursts".into(),
                "Ingress backlog spikes during traffic peaks".into(),
                "Socket buffer exhaustion indicators".into(),
            ],
            root_causes: vec![
                "Bursty application traffic patterns".into(),
                "TCP window scaling causing bursts".into(),
                "Backup or sync job traffic".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Capture rapid counter deltas".into(),
                    description: "Sample drop and buffer counters to catch burst indicators".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show counter global filter severity drop delta yes".into(),
                        "show counter global filter delta yes | match drop|discard|exhaust|full".into(),
                        "show counter global filter delta yes | match buffer|queue|sobuf".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Check resource pressure".into(),
                    description: "Review resource utilization and queue backlogs".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show running resource-monitor minute last 5".into(),
                        "show running resource-monitor ingress-backlogs".into(),
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Localize burst source".into(),
                    description: "Identify interfaces and sessions experiencing burst drops".into(),
                    bucket_type: BucketType::InterfacePhysical,
                    commands: vec![
                        "show counter interface all".into(),
                        "show interface all".into(),
                        "show session packet-buffer-protection".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::FastLoop, BucketType::DataplaneDeepDive, BucketType::InterfacePhysical],
            kb_articles: vec![],
            estimated_duration_seconds: 240,
            complexity: ScenarioComplexity::Medium,
        });

        // PCP-003: Ingress Drops
        // Note: Zone protection requires per-zone queries - use `show routing zones` to get zone list
        self.add_scenario(Scenario {
            id: "pcp-003".into(),
            group_id: ScenarioGroupId::PacketProcessingPcp,
            name: "PCP drops only on ingress".into(),
            description: "Packet drops occurring specifically on ingress path before session lookup.".into(),
            symptoms: vec![
                "Drops isolated to incoming traffic".into(),
                "Ingress counters incrementing while egress normal".into(),
                "New connection failures".into(),
                "Ingress queue pressure (non-zero backlogs)".into(),
                "Zone protection block counts incrementing".into(),
            ],
            root_causes: vec![
                "Zone protection triggering (flood/scan detection)".into(),
                "DoS protection active".into(),
                "Session setup rate limiting".into(),
                "Ingress queue exhaustion".into(),
                "Non-SYN first packet drops".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Identify ingress drop location".into(),
                    description: "Check ingress backlogs and interface-level drops".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show running resource-monitor ingress-backlogs".into(),
                        "show counter global filter severity drop delta yes".into(),
                        "show counter global filter delta yes | match flow_rcv|ingress|parse".into(),
                        "show counter interface all".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Check zone and DoS protection".into(),
                    description: "Review zone protection and DoS rule status".into(),
                    bucket_type: BucketType::ZoneProtection,
                    commands: vec![
                        "show routing zones".into(),
                        "show dos-protection rule".into(),
                        "show running zone-protection".into(),
                        "show counter global filter delta yes | match zone|flood|dos|spoof|sweep".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Session path analysis".into(),
                    description: "Check session establishment and policy denials".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show counter global filter delta yes | match flow_tcp_non_syn|flow_no_sync".into(),
                        "show counter global filter delta yes | match session_install|flow_policy_deny".into(),
                        "show session packet-buffer-protection".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::DataplaneDeepDive, BucketType::ZoneProtection, BucketType::FastLoop],
            kb_articles: vec![],
            estimated_duration_seconds: 180,
            complexity: ScenarioComplexity::Medium,
        });

        // PCP-004: Egress Drops
        // Note: QoS commands require specific interface names - enumerate from `show interface all`
        self.add_scenario(Scenario {
            id: "pcp-004".into(),
            group_id: ScenarioGroupId::PacketProcessingPcp,
            name: "PCP drops only on egress".into(),
            description: "Packet drops occurring on egress path after session processing.".into(),
            symptoms: vec![
                "Drops on outbound traffic only".into(),
                "Egress queue drops incrementing".into(),
                "Return traffic failures".into(),
                "TX interface drops visible in counters".into(),
                "Socket buffer exhaustion indicators".into(),
            ],
            root_causes: vec![
                "Egress interface congestion".into(),
                "Output queue overflow".into(),
                "Interface speed mismatch".into(),
                "QoS shaping/policing drops".into(),
                "NAT pool exhaustion".into(),
                "Socket buffer exhaustion".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Identify egress drop location".into(),
                    description: "Check interface output counters and transmit errors".into(),
                    bucket_type: BucketType::InterfacePhysical,
                    commands: vec![
                        "show interface all".into(),
                        "show counter interface all".into(),
                        "show counter global filter severity drop delta yes".into(),
                        "show counter global filter delta yes | match tx_|transmit|egress|output".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Check queue and buffer health".into(),
                    description: "Review queue drops and socket buffer state".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show counter global filter delta yes | match queue|sobuf|buffer".into(),
                        "show system state filter-pretty sys.s1.p*.s.sobuf*".into(),
                        "show running resource-monitor minute last 5".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Check QoS configuration".into(),
                    description: "Review QoS policy and shaping drops if configured".into(),
                    bucket_type: BucketType::QosStatus,
                    commands: vec![
                        "show running qos-policy".into(),
                        "show counter global filter delta yes | match qos|shape|police".into(),
                        "show rule-hit-count vsys vsys1 qos".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Check NAT and forwarding".into(),
                    description: "Review NAT pool status and routing/ARP state".into(),
                    bucket_type: BucketType::NatPolicy,
                    commands: vec![
                        "show running ippool".into(),
                        "show counter global filter delta yes | match nat".into(),
                        "show routing fib".into(),
                        "show arp all".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::InterfacePhysical, BucketType::DataplaneDeepDive, BucketType::QosStatus, BucketType::NatPolicy],
            kb_articles: vec![],
            estimated_duration_seconds: 240,
            complexity: ScenarioComplexity::Medium,
        });

        // PCP-005: CPS Correlation
        self.add_scenario(Scenario {
            id: "pcp-005".into(),
            group_id: ScenarioGroupId::PacketProcessingPcp,
            name: "PCP drops correlated with CPS spikes".into(),
            description: "Packet drops directly correlating with connections-per-second spikes.".into(),
            symptoms: vec![
                "Drops spike when CPS increases".into(),
                "New session establishment failures".into(),
                "Session table pressure during connection storms".into(),
                "Session allocation failures in counters".into(),
                "DP CPU spike during CPS spike".into(),
            ],
            root_causes: vec![
                "Session setup rate overwhelming dataplane".into(),
                "Slow-path session creation bottleneck".into(),
                "Security policy evaluation overhead".into(),
                "Session table exhaustion".into(),
                "CPS limit hit".into(),
                "SYN flood attack".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Baseline session metrics".into(),
                    description: "Review session statistics, CPS, and distribution".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session info".into(),
                        "show session meter".into(),
                        "show session distribution".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "CPS counter analysis".into(),
                    description: "Check session-related counters for install/allocation issues".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show counter global filter delta yes | match session|cps".into(),
                        "show counter global filter delta yes | match session_install|session_alloc".into(),
                        "show counter global filter severity drop delta yes | match session".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Resource correlation".into(),
                    description: "Check resource utilization during CPS spikes".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show running resource-monitor minute last 5".into(),
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        "show session packet-buffer-protection".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Protection mechanisms".into(),
                    description: "Check DoS and zone protection activation".into(),
                    bucket_type: BucketType::DosProtection,
                    commands: vec![
                        "show dos-protection rule".into(),
                        "show counter global filter delta yes | match flood|syn|dos".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::FastLoop, BucketType::DataplaneDeepDive, BucketType::DosProtection],
            kb_articles: vec![],
            estimated_duration_seconds: 240,
            complexity: ScenarioComplexity::Medium,
        });

        // PCP-006: No Interface Drops
        // Drops occur at various processing stages: parsing, session lookup, policy, App-ID, Content-ID, NAT, forwarding
        self.add_scenario(Scenario {
            id: "pcp-006".into(),
            group_id: ScenarioGroupId::PacketProcessingPcp,
            name: "PCP drops without interface drops".into(),
            description: "Packet drops occurring in dataplane processing without corresponding interface errors.".into(),
            symptoms: vec![
                "Global drop counters incrementing".into(),
                "Interface counters show zero errors".into(),
                "Drops occur between ingress and egress".into(),
                "Policy deny counters incrementing".into(),
                "Threat detection blocks occurring".into(),
            ],
            root_causes: vec![
                "Security policy denies".into(),
                "Threat/Content-ID inspection drops".into(),
                "Session timeout drops".into(),
                "NAT failures".into(),
                "TCP state mismatch (non-SYN first packet)".into(),
                "URL filtering blocks".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Confirm interface is clean".into(),
                    description: "Verify no interface-level drops".into(),
                    bucket_type: BucketType::InterfacePhysical,
                    commands: vec![
                        "show counter interface all".into(),
                        "show interface all".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Identify drop category".into(),
                    description: "Review global drop counters by category".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show counter global filter severity drop delta yes".into(),
                        "show counter global filter delta yes | match drop|discard|deny|block".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Policy analysis".into(),
                    description: "Review security policy denies and rule hits".into(),
                    bucket_type: BucketType::SecurityPolicy,
                    commands: vec![
                        "show running security-policy".into(),
                        "show rule-hit-count vsys vsys1 security".into(),
                        "show counter global filter delta yes | match flow_policy_deny|flow_action".into(),
                        "show log traffic direction equal backward max-logs 50 action equal deny".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Content and threat analysis".into(),
                    description: "Review threat detection and content inspection drops".into(),
                    bucket_type: BucketType::ThreatPrevention,
                    commands: vec![
                        "show threat statistics".into(),
                        "show counter global filter delta yes | match threat|virus|spyware|vulnerability".into(),
                        "show log threat direction equal backward max-logs 50".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 5,
                    name: "Session state analysis".into(),
                    description: "Check for session state mismatch and timeout drops".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show counter global filter delta yes | match flow_tcp_non_syn|flow_no_sync".into(),
                        "show counter global filter delta yes | match session_discard|aged-out".into(),
                        "show session info".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::InterfacePhysical, BucketType::FastLoop, BucketType::SecurityPolicy, BucketType::ThreatPrevention],
            kb_articles: vec![],
            estimated_duration_seconds: 330,
            complexity: ScenarioComplexity::High,
        });

        // PCP-007: Decryption Drops
        // Decryption drops can stem from certificates, protocols, resources, or policy - use decision tree approach
        self.add_scenario(Scenario {
            id: "pcp-007".into(),
            group_id: ScenarioGroupId::PacketProcessingPcp,
            name: "PCP drops during decryption traffic".into(),
            description: "Packet drops specifically affecting SSL/TLS decryption flows.".into(),
            symptoms: vec![
                "HTTPS traffic experiencing drops".into(),
                "Decryption proxy counters incrementing".into(),
                "TLS handshake failures".into(),
                "Certificate-related error counters".into(),
                "High CPU during decryption".into(),
            ],
            root_causes: vec![
                "Decryption CPU saturation".into(),
                "Certificate untrusted/expired/revoked".into(),
                "Unsupported cipher or protocol".into(),
                "Handshake timeout".into(),
                "OCSP/CRL check failures".into(),
                "Certificate pinning".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Identify decryption drops".into(),
                    description: "Review proxy counters and decryption-related drops".into(),
                    bucket_type: BucketType::SslDecryption,
                    commands: vec![
                        "show counter global filter aspect proxy".into(),
                        "show counter global filter severity drop delta yes | match ssl|proxy|decrypt".into(),
                        "show counter global filter delta yes | match proxy_|ssl_err|handshake".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Session analysis".into(),
                    description: "Review decrypted sessions and decryption policy".into(),
                    bucket_type: BucketType::SslDecryption,
                    commands: vec![
                        "show session all filter ssl-decrypted yes".into(),
                        "show session info".into(),
                        "show running ssl-decryption-policy".into(),
                        "show rule-hit-count vsys vsys1 decryption".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Certificate health".into(),
                    description: "Check certificate store and revocation cache".into(),
                    bucket_type: BucketType::CertificateHealth,
                    commands: vec![
                        "show sslmgr-store certificates".into(),
                        "show sslmgr-store ocsp-cache".into(),
                        "show sslmgr-store crl-cache".into(),
                        "show counter global filter delta yes | match cert_|ocsp|crl".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Exclusion and failure analysis".into(),
                    description: "Review SSL exclusions and decryption logs".into(),
                    bucket_type: BucketType::DecryptionExclusions,
                    commands: vec![
                        "show ssl-exclude-cert all".into(),
                        "show ssl-exclude-cert statistics".into(),
                        "show log decryption direction equal backward max-logs 50".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 5,
                    name: "Resource impact".into(),
                    description: "Check CPU and proxy engine resource usage".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        "show running resource-monitor minute last 5".into(),
                        "show system state filter-pretty sys.s1.proxy*".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::SslDecryption, BucketType::CertificateHealth, BucketType::DecryptionExclusions, BucketType::DataplaneDeepDive],
            kb_articles: vec![],
            estimated_duration_seconds: 300,
            complexity: ScenarioComplexity::High,
        });

        // PCP-008: Slow Path
        // Slow-path = full CPU processing (first packet, App-ID, threat, decryption)
        // Fast-path = hardware-accelerated (established sessions, offloaded flows)
        // Note: Flow offload capabilities vary by platform (PA-3200/5200/7000 have HW offload, VM-Series limited)
        self.add_scenario(Scenario {
            id: "pcp-008".into(),
            group_id: ScenarioGroupId::PacketProcessingPcp,
            name: "PCP drops caused by slow-path forwarding".into(),
            description: "Drops occurring due to packets requiring slow-path processing instead of fast-path.".into(),
            symptoms: vec![
                "First packets of flows being dropped".into(),
                "Slow-path counter incrementing".into(),
                "Session setup latency".into(),
                "DP CPU saturation above 80%".into(),
                "Low hardware offload ratio".into(),
            ],
            root_causes: vec![
                "DP CPU saturation".into(),
                "High CPS (connections per second)".into(),
                "SSL decryption load".into(),
                "Complex App-ID requiring deep inspection".into(),
                "Threat inspection overhead".into(),
                "Non-offloadable traffic types".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Identify slow-path pressure".into(),
                    description: "Check slow-path vs fast-path and offload statistics".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show counter global filter delta yes | match slow".into(),
                        "show counter global filter delta yes | match fast|offload".into(),
                        "show flow-offload statistics".into(),
                        "show counter global filter delta yes | match pkt_sent_to_cpu".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Check CPU saturation".into(),
                    description: "Review dataplane CPU utilization and per-core distribution".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        "show running resource-monitor minute last 5".into(),
                        "show system state filter-pretty sys.s1.p*.s.cpu".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Identify heavy inspection loads".into(),
                    description: "Check App-ID, decryption, and threat inspection overhead".into(),
                    bucket_type: BucketType::AppIdEngine,
                    commands: vec![
                        "show application statistics".into(),
                        "show counter global filter delta yes | match appid|app_".into(),
                        "show counter global filter aspect proxy".into(),
                        "show threat statistics".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Session rate analysis".into(),
                    description: "Check session establishment rate and incomplete App-ID sessions".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session info".into(),
                        "show session meter".into(),
                        "show counter global filter delta yes | match session_install".into(),
                        "show session all filter application incomplete filter count yes".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::FastLoop, BucketType::DataplaneDeepDive, BucketType::AppIdEngine],
            kb_articles: vec![],
            estimated_duration_seconds: 240,
            complexity: ScenarioComplexity::High,
        });
    }

    // ═══════════════════════════════════════════════════════════════════════════════
    // Group 2: Dataplane CPU (10 scenarios)
    // ═══════════════════════════════════════════════════════════════════════════════

    fn load_dataplane_cpu_scenarios(&mut self) {
        // DPC-001: High CPU utilization
        // CPU thresholds: <60% normal, 60-80% elevated, 80-90% high, >90% critical
        // Platform cores vary: PA-220 (2), PA-400 (2-4), PA-3200 (4-8), PA-5200 (16+), PA-7000 (many per NPC)
        self.add_scenario(Scenario {
            id: "dpc-001".into(),
            group_id: ScenarioGroupId::DataplaneCpu,
            name: "High dataplane CPU utilization".into(),
            description: "Dataplane CPU cores running at high utilization affecting traffic processing.".into(),
            symptoms: vec![
                "CPU utilization consistently above 80%".into(),
                "Increased latency for traffic".into(),
                "Intermittent packet drops".into(),
                "Per-core hotspots visible".into(),
                "PBP activation due to CPU pressure".into(),
            ],
            root_causes: vec![
                "High traffic volume".into(),
                "Complex security policies".into(),
                "SSL decryption overhead".into(),
                "Threat scanning overhead".into(),
                "App-ID deep inspection".into(),
                "Session imbalance across cores".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Baseline CPU metrics".into(),
                    description: "Check overall DP CPU saturation and per-core breakdown".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        "show running resource-monitor minute last 5".into(),
                        "show system state filter-pretty sys.s1.p*.s.cpu".into(),
                        "show system resources".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Session distribution analysis".into(),
                    description: "Review session distribution across cores for imbalance".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session info".into(),
                        "show session distribution".into(),
                        "show session meter".into(),
                        "show running resource-monitor ingress-backlogs".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Identify CPU consumers".into(),
                    description: "Check decryption, threat, App-ID, and WildFire load".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show counter global filter aspect proxy".into(),
                        "show session all filter ssl-decrypted yes filter count yes".into(),
                        "show threat statistics".into(),
                        "show counter global filter delta yes | match threat|ctd".into(),
                        "show application statistics".into(),
                        "show wildfire statistics".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Check for resulting drops".into(),
                    description: "Verify if CPU pressure is causing drops".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show counter global filter severity drop delta yes".into(),
                        "show session packet-buffer-protection".into(),
                        "show counter global filter delta yes | match resource|exhaust|queue".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::DataplaneDeepDive, BucketType::FastLoop],
            kb_articles: vec!["https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClEPCA0".into()],
            estimated_duration_seconds: 270,
            complexity: ScenarioComplexity::High,
        });

        // DPC-002: Uneven core distribution
        // Sessions distributed by 5-tuple hash (src IP, dst IP, src port, dst port, protocol)
        // Imbalance thresholds: <20% normal, 20-50% minor, 50-100% significant, >100% severe
        self.add_scenario(Scenario {
            id: "dpc-002".into(),
            group_id: ScenarioGroupId::DataplaneCpu,
            name: "Uneven CPU core utilization".into(),
            description: "Some dataplane cores heavily loaded while others are idle.".into(),
            symptoms: vec![
                "One or few cores at high utilization".into(),
                "Other cores relatively idle".into(),
                "Specific traffic types affected".into(),
                "Session distribution shows significant variance".into(),
                "Ingress backlog elevated on single core".into(),
            ],
            root_causes: vec![
                "Session hash collisions".into(),
                "Single high-volume destination (many clients to one server)".into(),
                "Elephant flows (few sessions with massive traffic)".into(),
                "NAT pool concentration (single NAT IP)".into(),
                "Asymmetric routing".into(),
                "Load balancer VIP concentration".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Identify imbalanced cores".into(),
                    description: "Check per-core CPU and session distribution".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        "show system state filter-pretty sys.s1.p*.s.cpu".into(),
                        "show session distribution".into(),
                        "show running resource-monitor ingress-backlogs".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Correlate session distribution".into(),
                    description: "Compare session counts to CPU distribution".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session info".into(),
                        "show session all filter count yes".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Identify traffic pattern causing imbalance".into(),
                    description: "Check for elephant flows and traffic concentration".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session all filter bytes-total gt 1000000000".into(),
                        "show session all filter packets gt 1000000".into(),
                        "show counter global filter delta yes | match flow_".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Verify hash distribution factors".into(),
                    description: "Check NAT pools and routing that affect session hash".into(),
                    bucket_type: BucketType::NatPolicy,
                    commands: vec![
                        "show running ippool".into(),
                        "show routing route".into(),
                        "show flow-offload statistics".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::DataplaneDeepDive, BucketType::FastLoop, BucketType::NatPolicy],
            kb_articles: vec![],
            estimated_duration_seconds: 270,
            complexity: ScenarioComplexity::High,
        });
    }

    // ═══════════════════════════════════════════════════════════════════════════════
    // Group 3: Packet Buffer & Descriptor (8 scenarios)
    // ═══════════════════════════════════════════════════════════════════════════════

    fn load_packet_buffer_scenarios(&mut self) {
        // PBD-001: Buffer exhaustion
        // Buffer types: packet buffers (hw), socket buffers (sobuf), descriptor buffers, queue buffers
        // Exhaustion occurs when traffic arrival rate exceeds processing capacity
        self.add_scenario(Scenario {
            id: "pbd-001".into(),
            group_id: ScenarioGroupId::PacketBufferDescriptor,
            name: "Packet buffer exhaustion".into(),
            description: "Packet buffers depleted causing widespread packet drops.".into(),
            symptoms: vec![
                "All traffic affected equally".into(),
                "Buffer exhaustion counters incrementing".into(),
                "No specific interface or flow pattern".into(),
                "PBP (Packet Buffer Protection) activated".into(),
                "Socket buffer (sobuf) counters incrementing".into(),
            ],
            root_causes: vec![
                "Traffic volume exceeds capacity".into(),
                "Slow-path processing delay".into(),
                "Logging backpressure".into(),
                "Traffic microburst".into(),
                "Decryption bottleneck".into(),
                "Session storm".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Confirm buffer exhaustion".into(),
                    description: "Check PBP status and buffer counters".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session packet-buffer-protection".into(),
                        "show counter global filter delta yes | match pkt_buf|packet_buffer|buffer".into(),
                        "show counter global filter delta yes | match sobuf|exhaust|full".into(),
                        "show counter global filter severity drop delta yes".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Identify buffer type affected".into(),
                    description: "Check packet buffers, socket buffers, and ingress queues".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show system state filter-pretty sys.s1.dp*.packet_buffer*".into(),
                        "show counter global filter delta yes | match sobuf_full|sobuf_drop".into(),
                        "show system state filter-pretty sys.s1.p*.s.sobuf*".into(),
                        "show running resource-monitor ingress-backlogs".into(),
                        "show counter interface all".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Correlate with resource pressure".into(),
                    description: "Check CPU and memory contributing to buffer buildup".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show running resource-monitor minute last 5".into(),
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        "show system state filter-pretty sys.s*.m*.*.m*".into(),
                        "show system resources".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Identify traffic cause".into(),
                    description: "Determine traffic pattern causing exhaustion".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session info".into(),
                        "show session distribution".into(),
                        "show session meter".into(),
                        "show counter global filter delta yes | match flow_rcv".into(),
                        "show interface all".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::FastLoop, BucketType::DataplaneDeepDive],
            kb_articles: vec!["https://knowledgebase.paloaltonetworks.com/KCSArticleDetail?id=kA10g000000ClH9CAK".into()],
            estimated_duration_seconds: 240,
            complexity: ScenarioComplexity::High,
        });

        // PBD-002: Descriptor depletion
        // Descriptors = metadata structures tracking packets; depletion means no tracking capacity
        // Key differentiator: drops occur even when buffers are available
        self.add_scenario(Scenario {
            id: "pbd-002".into(),
            group_id: ScenarioGroupId::PacketBufferDescriptor,
            name: "Packet descriptor depletion".into(),
            description: "Packet descriptors exhausted affecting packet processing.".into(),
            symptoms: vec![
                "Descriptor drop counters incrementing".into(),
                "Traffic drops with available buffers".into(),
                "High packets-per-second (PPS) rate".into(),
                "CPU not saturated but drops occurring".into(),
            ],
            root_causes: vec![
                "Many small packets overwhelming descriptors".into(),
                "Descriptor pool sizing".into(),
                "High packet rate (PPS)".into(),
                "Fragmented traffic".into(),
                "Slow descriptor recycling".into(),
                "Platform descriptor limit".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Confirm descriptor depletion".into(),
                    description: "Check descriptor-specific counters".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show counter global filter delta yes | match descriptor|desc_|pkt_desc".into(),
                        "show counter global filter delta yes | match desc_exhaust|desc_fail|desc_alloc".into(),
                        "show counter global filter severity drop delta yes | match desc".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Check descriptor state".into(),
                    description: "Review descriptor pool availability".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show system state filter-pretty sys.s1.dp*.desc*".into(),
                        "show system state filter-pretty sys.s1.p*.s.desc*".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Differentiate from buffer exhaustion".into(),
                    description: "Confirm buffers available while descriptors depleted".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show counter global filter delta yes | match buffer|pkt_buf|sobuf".into(),
                        "show session packet-buffer-protection".into(),
                        "show running resource-monitor ingress-backlogs".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Identify traffic cause".into(),
                    description: "Check packet rate and traffic patterns".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session info".into(),
                        "show session meter".into(),
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        "show counter global filter delta yes | match flow_rcv".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::FastLoop, BucketType::DataplaneDeepDive],
            kb_articles: vec![],
            estimated_duration_seconds: 240,
            complexity: ScenarioComplexity::Medium,
        });
    }

    // ═══════════════════════════════════════════════════════════════════════════════
    // Group 4: Session Table & CPS (10 scenarios)
    // ═══════════════════════════════════════════════════════════════════════════════

    fn load_session_table_scenarios(&mut self) {
        // STC-001: Session table exhaustion
        // Thresholds: <70% normal, 70-80% elevated, 80-90% warning, 90-95% critical, >95% emergency
        self.add_scenario(Scenario {
            id: "stc-001".into(),
            group_id: ScenarioGroupId::SessionTableCps,
            name: "Session table nearing capacity".into(),
            description: "Session table utilization approaching maximum, risking new connection failures.".into(),
            symptoms: vec![
                "Session count approaching max".into(),
                "New connection failures".into(),
                "Established connections work fine".into(),
                "Session limit counters incrementing".into(),
                "Session allocation failures".into(),
            ],
            root_causes: vec![
                "High number of concurrent connections".into(),
                "Long session timeouts".into(),
                "Connection storms".into(),
                "Specific application consuming sessions".into(),
                "Long-lived stale sessions".into(),
                "Predict sessions (ALG) accumulating".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Assess session table health".into(),
                    description: "Review session counts, limits, and distribution".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session info".into(),
                        "show session meter".into(),
                        "show session distribution".into(),
                        "show counter global filter delta yes | match session_limit|session_discard".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Identify top consumers".into(),
                    description: "Find applications and hosts consuming sessions".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session all filter count yes".into(),
                        "show session all filter application incomplete filter count yes".into(),
                        "show session all filter application unknown-tcp filter count yes".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Analyze session age".into(),
                    description: "Check for long-lived and stale sessions".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session timeouts".into(),
                        "show session all filter min-age 3600 filter count yes".into(),
                        "show session all filter min-age 86400 filter count yes".into(),
                        "show session all filter type predict filter count yes".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Check protection mechanisms".into(),
                    description: "Review DoS protection and session-related drops".into(),
                    bucket_type: BucketType::DosProtection,
                    commands: vec![
                        "show dos-protection rule".into(),
                        "show counter global filter severity drop delta yes | match session".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::FastLoop, BucketType::DosProtection],
            kb_articles: vec![],
            estimated_duration_seconds: 270,
            complexity: ScenarioComplexity::Medium,
        });

        // STC-002: High CPS causing issues
        self.add_scenario(Scenario {
            id: "stc-002".into(),
            group_id: ScenarioGroupId::SessionTableCps,
            name: "High connections-per-second rate".into(),
            description: "CPS rate overwhelming session creation capacity.".into(),
            // CPS capacity varies by platform: PA-220 ~4K, PA-400 ~10-40K, PA-3200 ~50-150K, PA-5200 ~200-400K
            symptoms: vec![
                "Elevated CPS metrics".into(),
                "New connection timeouts".into(),
                "Existing sessions unaffected".into(),
                "Session metering active".into(),
                "High CPU from session setup (slow-path)".into(),
            ],
            root_causes: vec![
                "Application generating many connections".into(),
                "Scanning or reconnaissance activity".into(),
                "SYN flood attack".into(),
                "DNS amplification".into(),
                "Botnet activity".into(),
                "Misconfigured application".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Baseline CPS metrics".into(),
                    description: "Review current CPS and session metering status".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session info".into(),
                        "show session meter".into(),
                        "show counter global filter delta yes | match session_install|cps".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Assess resource impact".into(),
                    description: "Check CPU and buffer impact from high CPS".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        "show running resource-monitor minute last 5".into(),
                        "show session packet-buffer-protection".into(),
                        "show counter global filter severity drop delta yes | match session".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Identify CPS sources".into(),
                    description: "Find sources of high connection rates and attack indicators".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session distribution".into(),
                        "show session all filter source-zone untrust filter count yes".into(),
                        "show session all filter application incomplete filter count yes".into(),
                        "show counter global filter delta yes | match session".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Check protection status".into(),
                    description: "Review DoS and zone protection for CPS limiting".into(),
                    bucket_type: BucketType::DosProtection,
                    commands: vec![
                        "show dos-protection rule".into(),
                        "show counter global filter delta yes | match flood|syn|dos".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::FastLoop, BucketType::DataplaneDeepDive, BucketType::DosProtection],
            kb_articles: vec![],
            estimated_duration_seconds: 270,
            complexity: ScenarioComplexity::High,
        });
    }

    // ═══════════════════════════════════════════════════════════════════════════════
    // Group 5: NAT Behaviors (8 scenarios)
    // ═══════════════════════════════════════════════════════════════════════════════

    fn load_nat_scenarios(&mut self) {
        // NAT-001: NAT pool exhaustion
        // NAT-001: NAT pool exhaustion
        // Capacity: DIPP mode = IPs × ~64,000 ports; Dynamic IP = 1:1 mapping
        // Note: `filter nat yes` is invalid - must use `filter nat-rule <rule-name>`
        self.add_scenario(Scenario {
            id: "nat-001".into(),
            group_id: ScenarioGroupId::NatBehaviors,
            name: "NAT pool exhaustion".into(),
            description: "NAT IP pool running out of available addresses or ports.".into(),
            symptoms: vec![
                "New connections failing through NAT".into(),
                "NAT pool utilization at or near 100%".into(),
                "Established NAT sessions working".into(),
                "nat_port_exhaust counters incrementing".into(),
                "nat_alloc_fail counters incrementing".into(),
            ],
            root_causes: vec![
                "Pool sizing insufficient".into(),
                "Port exhaustion on single IP".into(),
                "High session volume through NAT".into(),
                "Long-lived sessions holding ports".into(),
                "Single source consuming many ports".into(),
                "High CPS consuming ports rapidly".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Assess NAT pool health".into(),
                    description: "Review NAT pool utilization and allocation counters".into(),
                    bucket_type: BucketType::NatPolicy,
                    commands: vec![
                        "show running ippool".into(),
                        "show counter global filter delta yes | match nat_pool|nat_port|nat_alloc".into(),
                        "show counter global filter delta yes | match nat_no_pool|nat_exhaust|nat_fail".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Check NAT policy".into(),
                    description: "Review NAT rules and hit counts".into(),
                    bucket_type: BucketType::NatPolicy,
                    commands: vec![
                        "show running nat-policy".into(),
                        "show rule-hit-count vsys vsys1 nat".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Identify high consumers".into(),
                    description: "Review session distribution and NAT usage".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session info".into(),
                        "show session timeouts".into(),
                        "show session all filter count yes".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Analyze NAT failures".into(),
                    description: "Check for NAT-related drops and failures".into(),
                    bucket_type: BucketType::NatPolicy,
                    commands: vec![
                        "show counter global filter severity drop delta yes | match nat".into(),
                        "show counter global filter delta yes | match nat_no_pool|nat_port_exhaust".into(),
                        "show system state filter-pretty sys.s1.nat*".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::NatPolicy, BucketType::FastLoop],
            kb_articles: vec![],
            estimated_duration_seconds: 240,
            complexity: ScenarioComplexity::Medium,
        });

        // NAT-002: NAT translation failures
        // Key diagnostic: `test nat-policy-match source <ip> destination <ip> destination-port <port> protocol <6|17> from <zone> to <zone>`
        // This requires user-provided traffic parameters for interactive testing
        self.add_scenario(Scenario {
            id: "nat-002".into(),
            group_id: ScenarioGroupId::NatBehaviors,
            name: "NAT translation failures".into(),
            description: "NAT translations failing for specific traffic.".into(),
            symptoms: vec![
                "Specific flows failing through NAT".into(),
                "NAT rule not matching".into(),
                "Unexpected source/destination after NAT".into(),
                "NAT rule hit count is zero for expected rule".into(),
                "nat_no_rule counter incrementing".into(),
            ],
            root_causes: vec![
                "NAT rule ordering issue".into(),
                "Zone mismatch".into(),
                "Service mismatch".into(),
                "No matching NAT rule".into(),
                "Bidirectional NAT conflict".into(),
                "U-Turn/Hairpin NAT not configured".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Check NAT policy configuration".into(),
                    description: "Review NAT rules and hit counts".into(),
                    bucket_type: BucketType::NatPolicy,
                    commands: vec![
                        "show running nat-policy".into(),
                        "show rule-hit-count vsys vsys1 nat".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Check NAT counters".into(),
                    description: "Review NAT match and failure counters".into(),
                    bucket_type: BucketType::NatPolicy,
                    commands: vec![
                        "show counter global filter delta yes | match nat".into(),
                        "show counter global filter delta yes | match nat_no_rule|nat_miss".into(),
                        "show counter global filter severity drop delta yes | match nat".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Verify routing and zones".into(),
                    description: "Check zone configuration and routing for NAT traffic".into(),
                    bucket_type: BucketType::RoutingAdvanced,
                    commands: vec![
                        "show routing zones".into(),
                        "show interface all".into(),
                        "show running ippool".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Session verification".into(),
                    description: "Check session table for NAT translations".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session info".into(),
                        "show session all filter count yes".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::NatPolicy, BucketType::RoutingAdvanced, BucketType::FastLoop],
            kb_articles: vec![],
            estimated_duration_seconds: 240,
            complexity: ScenarioComplexity::Medium,
        });
    }

    // ═══════════════════════════════════════════════════════════════════════════════
    // Remaining groups - simplified for brevity
    // ═══════════════════════════════════════════════════════════════════════════════

    fn load_appid_scenarios(&mut self) {
        // APP-001: App-ID delays
        // Normal: incomplete <5%, unknown <10%; Abnormal: incomplete >10%, unknown >20%
        // App-ID requires multiple packets to identify - delay expected for first few packets
        self.add_scenario(Scenario {
            id: "app-001".into(),
            group_id: ScenarioGroupId::AppIdContentInspection,
            name: "Application identification delays".into(),
            description: "App-ID taking too long to identify applications causing latency.".into(),
            symptoms: vec![
                "Initial connection latency".into(),
                "App-ID showing incomplete for many sessions".into(),
                "High percentage of unknown-tcp/unknown-udp sessions".into(),
                "appid_timeout counters incrementing".into(),
                "DP CPU elevated during App-ID processing".into(),
            ],
            root_causes: vec![
                "Complex application signatures".into(),
                "Insufficient data for identification".into(),
                "High CPU saturation".into(),
                "Encrypted traffic without decryption".into(),
                "Outdated App-ID signatures".into(),
                "Custom/unknown applications".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Check App-ID engine health".into(),
                    description: "Review App-ID status and database version".into(),
                    bucket_type: BucketType::AppIdEngine,
                    commands: vec![
                        "show application status".into(),
                        "show application statistics".into(),
                        "show system info | match app".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Analyze incomplete sessions".into(),
                    description: "Check session states for App-ID issues".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session all filter application incomplete filter count yes".into(),
                        "show session all filter application insufficient-data filter count yes".into(),
                        "show session all filter application unknown-tcp filter count yes".into(),
                        "show session all filter application unknown-udp filter count yes".into(),
                        "show session info".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Check App-ID counters".into(),
                    description: "Review App-ID processing and timeout counters".into(),
                    bucket_type: BucketType::AppIdEngine,
                    commands: vec![
                        "show counter global filter delta yes | match appid|app_".into(),
                        "show counter global filter delta yes | match app_timeout|app_incomplete".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Assess resource impact".into(),
                    description: "Check CPU impact from App-ID processing".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        "show running resource-monitor minute last 5".into(),
                        "show system state filter-pretty sys.s1.p*.s.cpu".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 5,
                    name: "Check for workarounds".into(),
                    description: "Review app override rules that bypass App-ID".into(),
                    bucket_type: BucketType::AppIdEngine,
                    commands: vec![
                        "show running application-override-policy".into(),
                        "show rule-hit-count vsys vsys1 application-override".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::AppIdEngine, BucketType::FastLoop, BucketType::DataplaneDeepDive],
            kb_articles: vec![],
            estimated_duration_seconds: 330,
            complexity: ScenarioComplexity::Medium,
        });
    }

    fn load_decryption_scenarios(&mut self) {
        // DEC-001: SSL Decryption Causing High CPU
        // Validated commands - aspect filter doesn't support "proxy", use match pattern
        // show running resource-monitor requires subcommand
        self.add_scenario(Scenario {
            id: "dec-001".into(),
            group_id: ScenarioGroupId::Decryption,
            name: "SSL decryption causing high CPU".into(),
            description: "SSL/TLS decryption consuming excessive CPU resources.".into(),
            symptoms: vec![
                "High proxy CPU utilization".into(),
                "Decryption sessions slow".into(),
                "Increased latency for HTTPS traffic".into(),
                "Session timeout during SSL handshake".into(),
            ],
            root_causes: vec![
                "High volume of decrypted traffic".into(),
                "Resource-intensive cipher suites".into(),
                "Too broad decryption policy scope".into(),
                "PFS cipher negotiation overhead".into(),
            ],
            diagnostic_steps: vec![
                // Step 1: Quantify CPU impact from decryption
                ScenarioStep {
                    order: 1,
                    name: "Quantify CPU impact".into(),
                    description: "Measure overall CPU and identify decryption-related load".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        // Dataplane CPU saturation check
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        // Historical CPU trend
                        "show running resource-monitor minute last 5".into(),
                        // Per-core CPU distribution
                        "show system state filter-pretty sys.s1.p*.s.cpu".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 2: Correlate with decryption load
                ScenarioStep {
                    order: 2,
                    name: "Correlate with decryption load".into(),
                    description: "Check SSL proxy session counts and throughput".into(),
                    bucket_type: BucketType::SslDecryption,
                    commands: vec![
                        // SSL proxy session statistics
                        "show session info".into(),
                        // Active decrypted session count
                        "show session all filter type PRED count yes".into(),
                        // Check SSL-related counters
                        "show counter global filter delta yes | match ssl|proxy|decrypt".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 3: Analyze decryption scope
                ScenarioStep {
                    order: 3,
                    name: "Analyze decryption scope".into(),
                    description: "Review which traffic is being decrypted".into(),
                    bucket_type: BucketType::SslDecryption,
                    commands: vec![
                        // Decryption policy hit counts
                        "show rule-hit-count vsys vsys1 decryption".into(),
                        // SSL decryption exclusion cache
                        "show system setting ssl-decrypt ssl-exclude-cache".into(),
                        // Check certificate status
                        "show sslmgr-store certificates".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 4: Identify CPU-expensive operations
                ScenarioStep {
                    order: 4,
                    name: "Identify expensive operations".into(),
                    description: "Find specific SSL operations consuming resources".into(),
                    bucket_type: BucketType::SslDecryption,
                    commands: vec![
                        // SSL handshake and key exchange counters
                        "show counter global filter delta yes | match ssl_handshake|key_exchange".into(),
                        // PFS-related overhead
                        "show counter global filter delta yes | match pfs|ecdhe|dhe".into(),
                        // Certificate validation overhead
                        "show counter global filter delta yes | match cert_|ocsp|crl".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 5: Check for optimization opportunities
                ScenarioStep {
                    order: 5,
                    name: "Check optimization opportunities".into(),
                    description: "Review settings that can reduce CPU load".into(),
                    bucket_type: BucketType::SslDecryption,
                    commands: vec![
                        // SSL decryption settings
                        "show system setting ssl-decrypt settings".into(),
                        // Session cache effectiveness
                        "show counter global filter delta yes | match ssl_session_cache|session_reuse".into(),
                        // Hardware acceleration status (if available)
                        "show system state filter-pretty sys.ssl.hw".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::SslDecryption, BucketType::DataplaneDeepDive],
            kb_articles: vec![],
            estimated_duration_seconds: 330,
            complexity: ScenarioComplexity::High,
        });
    }

    fn load_logging_scenarios(&mut self) {
        // LOG-001: Logging Backpressure Affecting Traffic
        // Validated commands - aspect filter doesn't support "logging", use match pattern
        // show logging-status is the universal logging health indicator
        // show log-collector detail only valid on Panorama-managed environments
        self.add_scenario(Scenario {
            id: "log-001".into(),
            group_id: ScenarioGroupId::LoggingImpact,
            name: "Logging backpressure affecting traffic".into(),
            description: "Log generation rate causing backpressure on dataplane.".into(),
            symptoms: vec![
                "High log generation rate".into(),
                "Packet drops during heavy logging".into(),
                "show logging-status shows backlog or queue filling".into(),
                "Log drop counters incrementing".into(),
                "Forwarding destination unreachable".into(),
            ],
            root_causes: vec![
                "Verbose logging policies".into(),
                "Log collector not keeping up".into(),
                "Panorama or syslog server unreachable".into(),
                "Disk space or log quota exhausted".into(),
                "High traffic volume generating excessive logs".into(),
            ],
            diagnostic_steps: vec![
                // Step 1: Assess logging health
                ScenarioStep {
                    order: 1,
                    name: "Assess logging health".into(),
                    description: "Check logging status, quota, and disk space".into(),
                    bucket_type: BucketType::LoggingPressure,
                    commands: vec![
                        // Primary logging health indicator - queue depth, forwarding status
                        "show logging-status".into(),
                        // Log database quota allocation and usage
                        "show system logdb-quota".into(),
                        // Disk usage affects local logging
                        "show system disk-space".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 2: Check log queue pressure
                ScenarioStep {
                    order: 2,
                    name: "Check log queue pressure".into(),
                    description: "Review log queue, forwarding, and drop counters".into(),
                    bucket_type: BucketType::LoggingPressure,
                    commands: vec![
                        // Log queue, forwarding, and drop counters
                        "show counter global filter delta yes | match log_queue|log_fwd|log_drop".into(),
                        // All log-related counters
                        "show counter global filter delta yes | match log".into(),
                        // Log-related drops specifically
                        "show counter global filter severity drop delta yes | match log".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 3: Check forwarding destinations
                ScenarioStep {
                    order: 3,
                    name: "Check forwarding destinations".into(),
                    description: "Verify Panorama and syslog connectivity".into(),
                    bucket_type: BucketType::LoggingPressure,
                    commands: vec![
                        // Panorama connectivity status
                        "show panorama status".into(),
                        // Syslog server configuration
                        "show config running | match syslog".into(),
                        // Log forwarding failure counters
                        "show counter global filter delta yes | match log_fwd_fail|log_fail".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 4: Analyze internal state
                ScenarioStep {
                    order: 4,
                    name: "Analyze internal state".into(),
                    description: "Check logging subsystem internals and resources".into(),
                    bucket_type: BucketType::LoggingPressure,
                    commands: vec![
                        // Logging internal state
                        "show system state filter-pretty sys.s1.log*".into(),
                        // Log daemon state
                        "show system state filter-pretty sys.s1.logd*".into(),
                        // CPU/memory usage
                        "show system resources".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 5: Correlate with traffic impact
                ScenarioStep {
                    order: 5,
                    name: "Correlate with traffic impact".into(),
                    description: "Determine if log backpressure is affecting packet processing".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        // Resource utilization trend
                        "show running resource-monitor minute last 5".into(),
                        // All drop counters to correlate with log drops
                        "show counter global filter severity drop delta yes".into(),
                        // Session processing status
                        "show session info".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::LoggingPressure, BucketType::DataplaneDeepDive],
            kb_articles: vec![],
            estimated_duration_seconds: 300,
            complexity: ScenarioComplexity::Medium,
        });
    }

    fn load_policy_scenarios(&mut self) {
        // POL-001: Policy Evaluation Performance
        // Validated commands - show rule-hit-count requires vsys and rule type
        // aspect filter doesn't support "policy", use match pattern
        // Policy evaluation occurs on slow-path (first packet of each session)
        self.add_scenario(Scenario {
            id: "pol-001".into(),
            group_id: ScenarioGroupId::PolicyEvaluation,
            name: "Policy evaluation performance".into(),
            description: "Large rulebase causing slow policy evaluation.".into(),
            symptoms: vec![
                "First packet latency high".into(),
                "Slow-path processing elevated".into(),
                "High rule count (>500 security rules)".into(),
                "Many zero-hit rules indicating unused or shadowed rules".into(),
                "DP CPU elevated with high CPS".into(),
            ],
            root_causes: vec![
                "Large number of rules".into(),
                "Complex rule conditions".into(),
                "High-hit rules positioned low in ruleset".into(),
                "Unused or shadowed rules not removed".into(),
                "High CPS amplifying policy evaluation cost".into(),
            ],
            diagnostic_steps: vec![
                // Step 1: Baseline policy configuration
                ScenarioStep {
                    order: 1,
                    name: "Baseline policy configuration".into(),
                    description: "Review active ruleset and rule counts".into(),
                    bucket_type: BucketType::SecurityPolicy,
                    commands: vec![
                        // Active security policy ruleset - count rules
                        "show running security-policy".into(),
                        // Hit count per security rule - identify efficiency
                        "show rule-hit-count vsys vsys1 security".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 2: Analyze rule hit distribution
                ScenarioStep {
                    order: 2,
                    name: "Analyze rule hit distribution".into(),
                    description: "Review hit counts across all policy types".into(),
                    bucket_type: BucketType::SecurityPolicy,
                    commands: vec![
                        // NAT rule hits (also evaluated per session)
                        "show rule-hit-count vsys vsys1 nat".into(),
                        // Decryption rule hits (evaluated first)
                        "show rule-hit-count vsys vsys1 decryption".into(),
                        // Application override hits (pre-App-ID)
                        "show rule-hit-count vsys vsys1 application-override".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 3: Check slow-path impact
                ScenarioStep {
                    order: 3,
                    name: "Check slow-path impact".into(),
                    description: "Correlate CPS with CPU to identify policy evaluation overhead".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        // DP CPU saturation - policy eval is CPU-bound
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        // Session creation rate - triggers policy eval
                        "show session meter".into(),
                        // CPS and session stats
                        "show session info".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 4: Analyze policy counters
                ScenarioStep {
                    order: 4,
                    name: "Analyze policy counters".into(),
                    description: "Review policy evaluation and flow counters".into(),
                    bucket_type: BucketType::SecurityPolicy,
                    commands: vec![
                        // Policy-related counters
                        "show counter global filter delta yes | match policy".into(),
                        // Flow policy allow/deny counters
                        "show counter global filter delta yes | match flow_policy_deny|flow_policy_allow".into(),
                        // Slow-path and first packet processing
                        "show counter global filter delta yes | match slow|flow_rcv".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 5: Identify optimization opportunities
                ScenarioStep {
                    order: 5,
                    name: "Identify optimization opportunities".into(),
                    description: "Look for rule consolidation and reordering opportunities".into(),
                    bucket_type: BucketType::SecurityPolicy,
                    commands: vec![
                        // Rule evaluation counters
                        "show counter global filter delta yes | match rule".into(),
                        // Policy internal state
                        "show system state filter-pretty sys.s1.policy*".into(),
                        // Resource history for trending
                        "show running resource-monitor minute last 5".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::SecurityPolicy, BucketType::DataplaneDeepDive],
            kb_articles: vec![],
            estimated_duration_seconds: 390,
            complexity: ScenarioComplexity::Medium,
        });
    }

    fn load_ha_scenarios(&mut self) {
        self.add_scenario(Scenario {
            id: "ha-001".into(),
            group_id: ScenarioGroupId::HaTrafficEffects,
            name: "HA failover causing session drops".into(),
            description: "High availability failover not preserving sessions properly. Session drops during failover require analysis of HA2 (session sync link), sync state, and session table comparison between units.".into(),
            symptoms: vec![
                "Sessions dropped during failover".into(),
                "HA synchronization issues".into(),
                "Session count difference between active and passive units".into(),
                "HA2 link errors or drops".into(),
                "State-synchronization not showing synchronized".into(),
                "Applications requiring re-authentication after failover".into(),
                "Frequent HA state transitions".into(),
            ],
            root_causes: vec![
                "Session sync not enabled or incomplete".into(),
                "HA2 link congestion or down".into(),
                "HA2 bandwidth insufficient for session table size".into(),
                "MTU mismatch on HA2 links".into(),
                "High session creation rate exceeding sync capacity".into(),
                "Preemption causing premature failback".into(),
                "Asymmetric routing causing sessions on wrong unit".into(),
                "Non-syncable session types (captive portal, incomplete sessions)".into(),
            ],
            diagnostic_steps: vec![
                // Step 1: Check HA state and transitions
                ScenarioStep {
                    order: 1,
                    name: "Check HA state".into(),
                    description: "Review current HA state, peer status, and recent transitions".into(),
                    bucket_type: BucketType::HaStateDetail,
                    commands: vec![
                        "show high-availability state".into(),
                        "show high-availability transitions".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 2: Check session synchronization status - CRITICAL
                ScenarioStep {
                    order: 2,
                    name: "Check session synchronization status".into(),
                    description: "Verify session sync state and HA2 data link health - key for session preservation".into(),
                    bucket_type: BucketType::HaStateDetail,
                    commands: vec![
                        // Critical command for session sync status
                        "show high-availability state-synchronization".into(),
                        // HA2 data link (session sync)
                        "show high-availability interface ha2".into(),
                        // HA2 backup link if configured
                        "show high-availability interface ha2-backup".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 3: Compare session tables
                ScenarioStep {
                    order: 3,
                    name: "Compare session tables".into(),
                    description: "Check session counts - significant difference indicates sync issues".into(),
                    bucket_type: BucketType::HaStateDetail,
                    commands: vec![
                        // Session count on local unit
                        "show session info".into(),
                        // Session meter for rate info
                        "show session meter".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 4: Check HA counters
                ScenarioStep {
                    order: 4,
                    name: "Check HA counters".into(),
                    description: "Review HA and session sync counters for errors".into(),
                    bucket_type: BucketType::HaStateDetail,
                    commands: vec![
                        // All HA-related counters
                        "show counter global filter delta yes | match ha".into(),
                        // Session sync specific counters
                        "show counter global filter delta yes | match session_sync|ha_session|ha2".into(),
                        // Control link statistics
                        "show high-availability control-link statistics".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 5: Check link health
                ScenarioStep {
                    order: 5,
                    name: "Check link health".into(),
                    description: "Verify HA link monitoring, path monitoring, and control link status".into(),
                    bucket_type: BucketType::HaStateDetail,
                    commands: vec![
                        "show high-availability link-monitoring".into(),
                        "show high-availability path-monitoring".into(),
                        // HA1 control link status
                        "show high-availability interface ha1".into(),
                        "show high-availability interface ha1-backup".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 6: Review failover history
                ScenarioStep {
                    order: 6,
                    name: "Review failover history".into(),
                    description: "Analyze transition history and system logs for failover patterns".into(),
                    bucket_type: BucketType::HaStateDetail,
                    commands: vec![
                        // Detailed transition history
                        "show high-availability transitions".into(),
                        // Comprehensive HA dump for full context
                        "show high-availability all".into(),
                        // System logs for HA events
                        "show log system direction equal backward max-logs 50 | match ha|failover|preempt".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::HaStateDetail],
            kb_articles: vec![],
            estimated_duration_seconds: 390,
            complexity: ScenarioComplexity::Medium,
        });
    }

    fn load_interface_scenarios(&mut self) {
        self.add_scenario(Scenario {
            id: "int-001".into(),
            group_id: ScenarioGroupId::InterfaceHardware,
            name: "Interface errors causing traffic loss".into(),
            description: "Physical interface errors resulting in packet drops. Error types include CRC errors (cable/connector), discards (buffer overflow), collisions (duplex mismatch), and overruns (capacity exceeded).".into(),
            symptoms: vec![
                "Interface error counters incrementing".into(),
                "Traffic drops on specific interface".into(),
                "CRC errors incrementing on specific interface".into(),
                "Interface showing down or flapping state".into(),
                "Input or output discards on interface".into(),
                "Collision counters non-zero".into(),
                "Traffic loss isolated to flows through specific interface".into(),
            ],
            root_causes: vec![
                "Cable or connector issues".into(),
                "Speed/duplex mismatch".into(),
                "SFP/transceiver problems".into(),
                "MTU mismatch causing giants".into(),
                "Traffic exceeding interface capacity".into(),
                "Bad NIC on connected device".into(),
                "EMI/interference on cable run".into(),
                "Dirty fiber connectors".into(),
            ],
            diagnostic_steps: vec![
                // Step 1: Identify interface with errors
                ScenarioStep {
                    order: 1,
                    name: "Identify interface with errors".into(),
                    description: "Review all interfaces to identify which have error counters".into(),
                    bucket_type: BucketType::InterfacePhysical,
                    commands: vec![
                        // All interface status overview
                        "show interface all".into(),
                        // Detailed per-interface counters - key diagnostic
                        "show counter interface all".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 2: Analyze specific interface errors
                ScenarioStep {
                    order: 2,
                    name: "Analyze interface error types".into(),
                    description: "Examine error counters to classify error type (CRC, drops, collisions)".into(),
                    bucket_type: BucketType::InterfacePhysical,
                    commands: vec![
                        // Hardware-level counters
                        "show counter global filter delta yes | match hw_".into(),
                        // Interface-related global counters
                        "show counter global filter delta yes | match interface".into(),
                        // Error and drop counters specifically
                        "show counter global filter delta yes | match err|drop|crc|discard|collision".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 3: Check physical layer
                ScenarioStep {
                    order: 3,
                    name: "Check physical layer".into(),
                    description: "Verify physical link state, media type, and connected device".into(),
                    bucket_type: BucketType::InterfacePhysical,
                    commands: vec![
                        // Physical link state
                        "show system state filter-pretty sys.s1.p*.s.link*".into(),
                        // Media type and speed
                        "show system state filter-pretty sys.s1.p*.s.media*".into(),
                        // LLDP neighbor info
                        "show lldp neighbors all".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 4: Correlate with traffic impact
                ScenarioStep {
                    order: 4,
                    name: "Correlate with traffic impact".into(),
                    description: "Determine traffic impact and affected sessions/routes".into(),
                    bucket_type: BucketType::InterfacePhysical,
                    commands: vec![
                        // Global drop counters for correlation
                        "show counter global filter severity drop delta yes".into(),
                        // Aggregate ethernet status if applicable
                        "show interface aggregate-ethernet all".into(),
                        // LACP state for LAG interfaces
                        "show lacp aggregate-ethernet all".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::InterfacePhysical],
            kb_articles: vec![],
            estimated_duration_seconds: 240,
            complexity: ScenarioComplexity::Medium,
        });
    }

    fn load_diagnostic_pitfalls_scenarios(&mut self) {
        self.add_scenario(Scenario {
            id: "diag-001".into(),
            group_id: ScenarioGroupId::DiagnosticPitfalls,
            name: "Counter interpretation challenges".into(),
            description: "Understanding what counters actually indicate. Counter interpretation requires understanding severity levels (info/warn/error/drop), naming conventions (flow_/session_/nat_/proxy_/pkt_), and rate analysis rather than absolute values.".into(),
            symptoms: vec![
                "High counter values but unclear impact".into(),
                "Counter trends not matching symptoms".into(),
                "Unsure which counters to check for specific issue".into(),
                "Counter name is confusing or ambiguous".into(),
            ],
            root_causes: vec![
                "Counter context not understood".into(),
                "Delta vs cumulative confusion".into(),
                "Rate not calculated - only absolute values examined".into(),
                "Expected security drops mistaken for problems".into(),
                "Counter severity not considered".into(),
                "Wrong counter category examined for symptom".into(),
            ],
            diagnostic_steps: vec![
                // Step 1: Capture drop counters in delta mode - most useful for troubleshooting
                ScenarioStep {
                    order: 1,
                    name: "Capture drop counters".into(),
                    description: "Get drop-severity counters in delta mode - most relevant for troubleshooting".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Most useful command for active troubleshooting
                        "show counter global filter severity drop delta yes".into(),
                        // All counters in delta mode for baseline
                        "show counter global filter delta yes".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 2: Filter by counter category
                ScenarioStep {
                    order: 2,
                    name: "Filter by counter category".into(),
                    description: "Examine counters by subsystem - flow_, session_, nat_, proxy_, pkt_".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Flow/session processing counters
                        "show counter global filter delta yes | match flow_".into(),
                        // Session table counters
                        "show counter global filter delta yes | match session".into(),
                        // NAT counters
                        "show counter global filter delta yes | match nat".into(),
                        // Resource/buffer counters
                        "show counter global filter delta yes | match pkt_buf|sobuf|resource".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 3: Examine counter details
                ScenarioStep {
                    order: 3,
                    name: "Examine counter details".into(),
                    description: "Get full description and context for specific counters".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Counters with packet capture capability
                        "show counter global filter packet-filter yes".into(),
                        // All severity levels for comparison
                        "show counter global filter severity warn delta yes".into(),
                        "show counter global filter severity error delta yes".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 4: Correlate with subsystem state
                ScenarioStep {
                    order: 4,
                    name: "Correlate with subsystem state".into(),
                    description: "Cross-reference counters with session, resource, and policy state".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Session table state
                        "show session info".into(),
                        // Resource monitor for correlation
                        "show running resource-monitor minute last 5".into(),
                        // Rule hit counts to correlate policy denies
                        "show rule-hit-count vsys vsys1 security".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::FastLoop],
            kb_articles: vec![],
            estimated_duration_seconds: 330,
            complexity: ScenarioComplexity::Medium,
        });
    }

    fn load_enterprise_scenarios(&mut self) {
        // Load all 12 enterprise scenario groups with detailed multi-step scenarios
        self.load_ent_traffic_performance_scenarios();
        self.load_ent_session_management_scenarios();
        self.load_ent_nat_translation_scenarios();
        self.load_ent_dataplane_health_scenarios();
        self.load_ent_logging_telemetry_scenarios();
        self.load_ent_application_patterns_scenarios();
        self.load_ent_policy_behavior_scenarios();
        self.load_ent_high_availability_scenarios();
        self.load_ent_interface_path_scenarios();
        self.load_ent_change_induced_scenarios();
        self.load_ent_failure_amplification_scenarios();
        self.load_ent_diagnostic_constraints_scenarios();
    }

    // ═══════════════════════════════════════════════════════════════════════════════
    // Group 13: Traffic Performance & Flow Behavior (10 scenarios)
    // ═══════════════════════════════════════════════════════════════════════════════

    fn load_ent_traffic_performance_scenarios(&mut self) {
        // ENT-TP-001: Sustained high latency
        self.add_scenario(Scenario {
            id: "ent-tp-001".into(),
            group_id: ScenarioGroupId::EntTrafficPerformance,
            name: "Sustained high latency between zones".into(),
            description: "Persistent elevated latency affecting traffic between network zones. Latency sources include CPU saturation, buffer pressure, interface congestion, SSL decryption overhead, and QoS shaping.".into(),
            symptoms: vec![
                "Consistent high round-trip times".into(),
                "Application timeouts".into(),
                "Slow response times".into(),
                "Dataplane CPU saturation above 70%".into(),
                "Ingress backlogs non-zero".into(),
                "Interface output discards incrementing".into(),
            ],
            root_causes: vec![
                "Dataplane CPU saturation".into(),
                "Ingress queue buildup causing queuing delay".into(),
                "Packet buffer protection activated".into(),
                "Interface congestion on egress path".into(),
                "SSL decryption overhead".into(),
                "QoS shaping causing intentional delay".into(),
                "Core imbalance causing hotspots".into(),
                "High CPS causing session setup delays".into(),
            ],
            diagnostic_steps: vec![
                // Step 1: Check CPU saturation - primary latency indicator
                ScenarioStep {
                    order: 1,
                    name: "Check CPU saturation".into(),
                    description: "Review dataplane CPU utilization - primary latency indicator".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        // Primary CPU saturation indicator
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        // Historical CPU patterns
                        "show running resource-monitor minute last 5".into(),
                        // Per-core breakdown to detect imbalance
                        "show system state filter-pretty sys.s1.p*.s.cpu".into(),
                        // Overall system resources
                        "show system resources".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 2: Check buffer/queue pressure
                ScenarioStep {
                    order: 2,
                    name: "Check buffer and queue pressure".into(),
                    description: "Review ingress backlogs and buffer protection status".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        // Ingress queue depth - queuing delay indicator
                        "show running resource-monitor ingress-backlogs".into(),
                        // Packet buffer protection status
                        "show session packet-buffer-protection".into(),
                        // Buffer and queue counters
                        "show counter global filter delta yes | match buffer|queue|sobuf".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 3: Check interface congestion
                ScenarioStep {
                    order: 3,
                    name: "Check interface congestion".into(),
                    description: "Review interface utilization and output discards".into(),
                    bucket_type: BucketType::InterfacePhysical,
                    commands: vec![
                        // Interface utilization overview
                        "show interface all".into(),
                        // Per-interface detailed counters
                        "show counter interface all".into(),
                        // Transmit/output related counters
                        "show counter global filter delta yes | match tx_|output|discard".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 4: Check inspection overhead
                ScenarioStep {
                    order: 4,
                    name: "Check inspection overhead".into(),
                    description: "Review SSL decryption and threat inspection load".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        // SSL/decryption proxy counters
                        "show counter global filter aspect proxy".into(),
                        // Count of decrypted sessions
                        "show session all filter ssl-decrypted yes filter count yes".into(),
                        // Threat inspection activity
                        "show threat statistics".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 5: Check session distribution
                ScenarioStep {
                    order: 5,
                    name: "Check session distribution".into(),
                    description: "Analyze session load and distribution across cores".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Session table stats and CPS
                        "show session info".into(),
                        // Session distribution across cores
                        "show session distribution".into(),
                        // Session rate metering
                        "show session meter".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 6: Analyze flow counters
                ScenarioStep {
                    order: 6,
                    name: "Analyze flow counters".into(),
                    description: "Review flow processing and slow-path counters".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Flow processing counters
                        "show counter global filter delta yes | match flow".into(),
                        // Slow-path processing (first packet delay)
                        "show counter global filter delta yes | match slow".into(),
                        // Drop severity counters for correlation
                        "show counter global filter severity drop delta yes".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::DataplaneDeepDive, BucketType::InterfacePhysical, BucketType::FastLoop],
            kb_articles: vec![],
            estimated_duration_seconds: 420,
            complexity: ScenarioComplexity::High,
        });

        // ENT-TP-002: Intermittent latency spikes
        self.add_scenario(Scenario {
            id: "ent-tp-002".into(),
            group_id: ScenarioGroupId::EntTrafficPerformance,
            name: "Intermittent latency spikes under load".into(),
            description: "Periodic latency spikes during high traffic periods. Intermittent issues require capturing data during the event and correlating CPU, queues, buffers, and traffic patterns.".into(),
            symptoms: vec![
                "Latency spikes correlating with traffic".into(),
                "Sporadic timeouts".into(),
                "User complaints during peak hours".into(),
                "CPU saturation spikes above 80% during load".into(),
                "Ingress backlogs appear during spikes".into(),
                "Packet buffer protection activates during high traffic".into(),
            ],
            root_causes: vec![
                "Traffic microbursts exceeding capacity".into(),
                "CPS spikes causing new connection floods".into(),
                "CPU saturation during processing peaks".into(),
                "Buffer exhaustion during bursts".into(),
                "Decryption load spikes during HTTPS-heavy periods".into(),
                "Scheduled jobs or backups causing resource contention".into(),
                "Queue buildup on egress interfaces".into(),
            ],
            diagnostic_steps: vec![
                // Step 1: Capture during spike (time-sensitive)
                ScenarioStep {
                    order: 1,
                    name: "Capture during spike".into(),
                    description: "Run these commands quickly when spike occurs - time-sensitive capture".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        // Instant CPU snapshot
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        // Instant queue depth
                        "show running resource-monitor ingress-backlogs".into(),
                        // Active drops
                        "show counter global filter severity drop delta yes".into(),
                        // PBP activation
                        "show session packet-buffer-protection".into(),
                        // Current session load and CPS
                        "show session info".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 2: Analyze counter patterns
                ScenarioStep {
                    order: 2,
                    name: "Analyze counter patterns".into(),
                    description: "Review queue, buffer, and drop counter patterns".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Queue and buffer counters
                        "show counter global filter delta yes | match queue|buffer|sobuf".into(),
                        // Drop and exhaustion counters
                        "show counter global filter delta yes | match drop|discard|exhaust".into(),
                        // Flow and session counters
                        "show counter global filter delta yes | match flow_|session".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 3: Review historical data
                ScenarioStep {
                    order: 3,
                    name: "Review historical data".into(),
                    description: "Analyze resource utilization history to find spike patterns".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        // CPU history to find spike timing
                        "show running resource-monitor minute last 60".into(),
                        // Longer-term patterns
                        "show running resource-monitor hour last 24".into(),
                        // Per-core CPU for imbalance detection
                        "show system state filter-pretty sys.s1.p*.s.cpu".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 4: Identify load source
                ScenarioStep {
                    order: 4,
                    name: "Identify load source".into(),
                    description: "Determine what is driving the load during spikes".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        // Session distribution across cores
                        "show session distribution".into(),
                        // SSL decryption activity
                        "show counter global filter aspect proxy".into(),
                        // Threat inspection activity
                        "show threat statistics".into(),
                        // Interface utilization
                        "show interface all".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 5: Check for scheduled events
                ScenarioStep {
                    order: 5,
                    name: "Check for scheduled events".into(),
                    description: "Look for scheduled jobs or recurring events causing spikes".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Scheduled jobs
                        "show jobs all".into(),
                        // Session rate metering
                        "show session meter".into(),
                        // HA events that might correlate
                        "show high-availability transitions".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::DataplaneDeepDive, BucketType::FastLoop],
            kb_articles: vec![],
            estimated_duration_seconds: 390,
            complexity: ScenarioComplexity::High,
        });

        // ENT-TP-003: Packet loss during peak
        self.add_scenario(Scenario {
            id: "ent-tp-003".into(),
            group_id: ScenarioGroupId::EntTrafficPerformance,
            name: "Packet loss during peak traffic".into(),
            description: "Packets being dropped when traffic volume is high. Drops can occur at ingress interface, ingress queue, packet buffers, session processing, content inspection, or egress queue/interface.".into(),
            symptoms: vec![
                "Packet loss during peak hours".into(),
                "Retransmission spikes".into(),
                "Drop counters incrementing".into(),
                "Packet buffer protection activated during peaks".into(),
                "CPU saturation above 80% during peak traffic".into(),
                "Interface output discards on egress path".into(),
                "Session table or NAT pool approaching capacity".into(),
            ],
            root_causes: vec![
                "Buffer exhaustion (pkt_buf, sobuf)".into(),
                "Ingress queue overflow".into(),
                "CPU saturation causing processing backlog".into(),
                "Session table full".into(),
                "NAT pool exhaustion".into(),
                "Egress interface congestion".into(),
                "Rate limiting triggers (session metering)".into(),
                "Expected security drops (policy deny, threat block)".into(),
            ],
            diagnostic_steps: vec![
                // Step 1: Quantify overall drop rate
                ScenarioStep {
                    order: 1,
                    name: "Quantify overall drop rate".into(),
                    description: "Get total drop counters to understand magnitude".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // All drops in delta mode - primary diagnostic
                        "show counter global filter severity drop delta yes".into(),
                        // Counters with packet capture capability
                        "show counter global filter packet-filter yes".into(),
                        // Discard, drop, and exhaustion counters
                        "show counter global filter delta yes | match discard|drop|exhaust".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 2: Categorize drops by subsystem
                ScenarioStep {
                    order: 2,
                    name: "Categorize drops by subsystem".into(),
                    description: "Identify which subsystem is dropping packets".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Flow/policy drops (may be expected)
                        "show counter global filter delta yes | match flow_policy|flow_action".into(),
                        // Resource/buffer drops (unexpected)
                        "show counter global filter delta yes | match buffer|sobuf|queue|pkt_buf".into(),
                        // Session drops
                        "show counter global filter delta yes | match session_alloc|session_discard|session_limit".into(),
                        // NAT drops
                        "show counter global filter delta yes | match nat_no_pool|nat_port".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 3: Check interface-level drops
                ScenarioStep {
                    order: 3,
                    name: "Check interface-level drops".into(),
                    description: "Review per-interface drop and discard counters".into(),
                    bucket_type: BucketType::InterfacePhysical,
                    commands: vec![
                        // Interface state and utilization
                        "show interface all".into(),
                        // Per-interface detailed counters
                        "show counter interface all".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 4: Check buffer and queue status
                ScenarioStep {
                    order: 4,
                    name: "Check buffer and queue status".into(),
                    description: "Review packet buffer protection and ingress queue pressure".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        // Ingress queue depth
                        "show running resource-monitor ingress-backlogs".into(),
                        // PBP activation status
                        "show session packet-buffer-protection".into(),
                        // Buffer and socket buffer counters
                        "show counter global filter delta yes | match pkt_buf|sobuf".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 5: Check resource utilization
                ScenarioStep {
                    order: 5,
                    name: "Check resource utilization".into(),
                    description: "Review CPU and session table utilization".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        // CPU saturation
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        // Resource history
                        "show running resource-monitor minute last 15".into(),
                        // Session table state
                        "show session info".into(),
                        // Session distribution
                        "show session distribution".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 6: Identify traffic patterns
                ScenarioStep {
                    order: 6,
                    name: "Identify traffic patterns".into(),
                    description: "Analyze traffic patterns and rate limiting".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Session rate metering
                        "show session meter".into(),
                        // NAT pool utilization
                        "show running ippool".into(),
                        // Rule hit counts for policy drops
                        "show rule-hit-count vsys vsys1 security".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::FastLoop, BucketType::InterfacePhysical, BucketType::DataplaneDeepDive],
            kb_articles: vec![],
            estimated_duration_seconds: 420,
            complexity: ScenarioComplexity::High,
        });

        // ENT-TP-004: TCP retransmissions
        self.add_scenario(Scenario {
            id: "ent-tp-004".into(),
            group_id: ScenarioGroupId::EntTrafficPerformance,
            name: "High TCP retransmission rates".into(),
            description: "Elevated TCP retransmissions indicating packet loss. Retransmissions are a symptom - diagnose whether the firewall is causing them (drops, buffers, asymmetric routing) or just observing external loss.".into(),
            symptoms: vec![
                "High retransmission counters".into(),
                "TCP timeouts in logs".into(),
                "Application performance degradation".into(),
                "flow_tcp_non_syn counters incrementing (asymmetric routing)".into(),
                "Drop counters correlating with retransmission times".into(),
                "TCP handshake sessions elevated".into(),
            ],
            root_causes: vec![
                "Firewall dropping packets (buffers, policy)".into(),
                "Asymmetric routing causing flow_tcp_non_syn".into(),
                "Buffer exhaustion (sobuf, pkt_buf)".into(),
                "Interface drops on firewall path".into(),
                "Upstream packet loss (before firewall)".into(),
                "Downstream packet loss (after firewall)".into(),
                "MTU mismatches causing fragmentation issues".into(),
                "Session timeout before response received".into(),
            ],
            diagnostic_steps: vec![
                // Step 1: Check TCP-specific counters
                ScenarioStep {
                    order: 1,
                    name: "Check TCP-specific counters".into(),
                    description: "Review TCP and retransmission counters in delta mode".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // All TCP counters
                        "show counter global filter delta yes | match tcp".into(),
                        // Retransmission counters specifically
                        "show counter global filter delta yes | match retrans".into(),
                        // Non-SYN first packet (asymmetric routing indicator)
                        "show counter global filter delta yes | match flow_tcp_non_syn|flow_no_sync".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 2: Check for firewall-induced drops
                ScenarioStep {
                    order: 2,
                    name: "Check for firewall-induced drops".into(),
                    description: "Determine if firewall is causing the packet loss".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // All drops
                        "show counter global filter severity drop delta yes".into(),
                        // Buffer and queue drops
                        "show counter global filter delta yes | match pkt_buf|sobuf|queue".into(),
                        // PBP status
                        "show session packet-buffer-protection".into(),
                        // Ingress queue pressure
                        "show running resource-monitor ingress-backlogs".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 3: Check interface drops
                ScenarioStep {
                    order: 3,
                    name: "Check interface drops".into(),
                    description: "Review interface-level drop counters".into(),
                    bucket_type: BucketType::InterfacePhysical,
                    commands: vec![
                        // Per-interface counters
                        "show counter interface all".into(),
                        // Interface state and errors
                        "show interface all".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 4: Analyze session state
                ScenarioStep {
                    order: 4,
                    name: "Analyze session state".into(),
                    description: "Review TCP session statistics and state breakdown".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Session table stats including TCP state breakdown
                        "show session info".into(),
                        // TCP session count
                        "show session all filter protocol 6 filter count yes".into(),
                        // Session timeouts
                        "show session timeouts".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 5: Check resource pressure
                ScenarioStep {
                    order: 5,
                    name: "Check resource pressure".into(),
                    description: "Review CPU and resource utilization affecting processing".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        // CPU saturation
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        // Resource history
                        "show running resource-monitor minute last 5".into(),
                        // Per-core CPU
                        "show system state filter-pretty sys.s1.p*.s.cpu".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::FastLoop, BucketType::InterfacePhysical, BucketType::DataplaneDeepDive],
            kb_articles: vec![],
            estimated_duration_seconds: 360,
            complexity: ScenarioComplexity::High,
        });

        // ENT-TP-005: QoS misclassification
        self.add_scenario(Scenario {
            id: "ent-tp-005".into(),
            group_id: ScenarioGroupId::EntTrafficPerformance,
            name: "QoS traffic misclassification".into(),
            description: "Traffic not being classified into correct QoS queues. Misclassification can occur due to rule order, App-ID timing, rule criteria, or profile application issues.".into(),
            symptoms: vec![
                "Voice/video quality issues".into(),
                "Priority traffic being delayed".into(),
                "QoS policy not taking effect".into(),
                "QoS rule hit count is 0 for expected rules".into(),
                "Catch-all/default rule has unexpectedly high hit count".into(),
                "Session inspection shows wrong QoS class assignment".into(),
            ],
            root_causes: vec![
                "QoS rule not matching traffic criteria".into(),
                "Rule order issue - wrong rule matching first".into(),
                "QoS profile not applied to interface".into(),
                "App-ID delay causing initial misclassification".into(),
                "Class/queue misconfiguration".into(),
                "DSCP marking issues".into(),
                "Application not recognized by App-ID".into(),
            ],
            diagnostic_steps: vec![
                // Step 1: Check QoS policy configuration
                ScenarioStep {
                    order: 1,
                    name: "Check QoS policy configuration".into(),
                    description: "Review QoS policy rules and hit counts".into(),
                    bucket_type: BucketType::QosStatus,
                    commands: vec![
                        // Active QoS policy rules
                        "show running qos-policy".into(),
                        // Rule hit counts - key diagnostic
                        "show rule-hit-count vsys vsys1 qos".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 2: Verify interface QoS application
                ScenarioStep {
                    order: 2,
                    name: "Verify interface QoS application".into(),
                    description: "Check QoS profile assignment and per-interface stats".into(),
                    bucket_type: BucketType::QosStatus,
                    commands: vec![
                        // List interfaces to identify QoS-enabled ones
                        "show interface all".into(),
                        // QoS configuration elements
                        "show config running | match qos-profile".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 3: Check QoS counters
                ScenarioStep {
                    order: 3,
                    name: "Check QoS counters".into(),
                    description: "Review QoS-related counters for classification activity".into(),
                    bucket_type: BucketType::QosStatus,
                    commands: vec![
                        // QoS-related counters
                        "show counter global filter delta yes | match qos|class|queue".into(),
                        // Shaping and policing counters
                        "show counter global filter delta yes | match shape|police|priority".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 4: Analyze session classification
                ScenarioStep {
                    order: 4,
                    name: "Analyze session classification".into(),
                    description: "Check how specific sessions are being classified".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Check App-ID classification status
                        "show application statistics".into(),
                        // Sessions pending App-ID (may be misclassified initially)
                        "show session all filter application incomplete filter count yes".into(),
                        // Session info for state overview
                        "show session info".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::QosStatus, BucketType::FastLoop],
            kb_articles: vec![],
            estimated_duration_seconds: 300,
            complexity: ScenarioComplexity::Medium,
        });
    }

    // ═══════════════════════════════════════════════════════════════════════════════
    // Group 14: Session & Connection Management (8 scenarios)
    // ═══════════════════════════════════════════════════════════════════════════════

    fn load_ent_session_management_scenarios(&mut self) {
        // ENT-SM-001: Session table exhaustion
        self.add_scenario(Scenario {
            id: "ent-sm-001".into(),
            group_id: ScenarioGroupId::EntSessionManagement,
            name: "Session table approaching capacity".into(),
            description: "Session table utilization nearing maximum causing new connection failures. Identify top consumers by application, source, and age to determine optimization strategy.".into(),
            symptoms: vec![
                "New connections failing".into(),
                "Session limit warnings".into(),
                "High session count".into(),
                "session_alloc_fail counter incrementing".into(),
                "Session metering active".into(),
                "High percentage of old sessions (>1 day)".into(),
            ],
            root_causes: vec![
                "High traffic volume".into(),
                "Session timeouts too long".into(),
                "DDoS or scanning attack".into(),
                "Single application consuming disproportionate sessions".into(),
                "Stale sessions not timing out".into(),
                "Incomplete App-ID sessions accumulating".into(),
                "Per-source limits not configured".into(),
            ],
            diagnostic_steps: vec![
                // Step 1: Assess session table health
                ScenarioStep {
                    order: 1,
                    name: "Assess session table health".into(),
                    description: "Review current session utilization and distribution".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Core session metrics - current, max, CPS, utilization
                        "show session info".into(),
                        // Session rate metering status
                        "show session meter".into(),
                        // Sessions per DP core
                        "show session distribution".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 2: Check for allocation failures
                ScenarioStep {
                    order: 2,
                    name: "Check for allocation failures".into(),
                    description: "Review session counters for failures and limits".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Session-related counters
                        "show counter global filter delta yes | match session".into(),
                        // Critical: allocation failures and limits
                        "show counter global filter delta yes | match session_alloc_fail|session_limit|session_discard".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 3: Identify top consumers by application
                ScenarioStep {
                    order: 3,
                    name: "Identify top consumers by application".into(),
                    description: "Find which applications are using the most sessions".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Total session count
                        "show session all filter count yes".into(),
                        // Check major application categories
                        "show session all filter application dns filter count yes".into(),
                        "show session all filter application web-browsing filter count yes".into(),
                        "show session all filter application ssl filter count yes".into(),
                        // Sessions with incomplete App-ID
                        "show session all filter application incomplete filter count yes".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 4: Analyze session age
                ScenarioStep {
                    order: 4,
                    name: "Analyze session age".into(),
                    description: "Find stale sessions that could be optimized".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Current timeout settings
                        "show session timeouts".into(),
                        // Sessions older than 1 hour
                        "show session all filter min-age 3600 filter count yes".into(),
                        // Sessions older than 1 day
                        "show session all filter min-age 86400 filter count yes".into(),
                        // Predict sessions (ALG)
                        "show session all filter type predict filter count yes".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 5: Check protocol distribution
                ScenarioStep {
                    order: 5,
                    name: "Check protocol distribution".into(),
                    description: "Analyze session distribution by protocol".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // TCP sessions
                        "show session all filter protocol 6 filter count yes".into(),
                        // UDP sessions
                        "show session all filter protocol 17 filter count yes".into(),
                        // ICMP sessions
                        "show session all filter protocol 1 filter count yes".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 6: Review protection mechanisms
                ScenarioStep {
                    order: 6,
                    name: "Review protection mechanisms".into(),
                    description: "Check DoS and zone protection settings".into(),
                    bucket_type: BucketType::SecurityPolicy,
                    commands: vec![
                        // DoS protection rules
                        "show dos-protection rule".into(),
                        // Current security policy for timeout overrides
                        "show running security-policy".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::FastLoop, BucketType::SecurityPolicy],
            kb_articles: vec![],
            estimated_duration_seconds: 450,
            complexity: ScenarioComplexity::High,
        });

        // ENT-SM-002: CPS threshold exceeded
        self.add_scenario(Scenario {
            id: "ent-sm-002".into(),
            group_id: ScenarioGroupId::EntSessionManagement,
            name: "Connections per second threshold exceeded".into(),
            description: "New connection rate exceeding platform capacity. High CPS directly impacts slow-path CPU since every new session requires policy lookup, NAT, and App-ID initialization.".into(),
            symptoms: vec![
                "Connection setup delays".into(),
                "CPS counter high relative to platform capacity".into(),
                "Session setup failures".into(),
                "Session metering active".into(),
                "session_alloc_fail counter incrementing".into(),
                "High percentage of incomplete sessions (possible attack)".into(),
            ],
            root_causes: vec![
                "Legitimate traffic growth exceeding capacity".into(),
                "SYN flood attack".into(),
                "Scanning or reconnaissance activity".into(),
                "Application generating many short-lived connections".into(),
                "DNS amplification or flood".into(),
                "Botnet activity".into(),
                "Misconfigured application opening excessive connections".into(),
            ],
            diagnostic_steps: vec![
                // Step 1: Quantify CPS rate
                ScenarioStep {
                    order: 1,
                    name: "Quantify CPS rate".into(),
                    description: "Review current CPS rate and metering status".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Primary CPS display - current vs capacity
                        "show session info".into(),
                        // Rate limiting status
                        "show session meter".into(),
                        // Session creation rate counters
                        "show counter global filter delta yes | match session_install|cps".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 2: Check for failures and limits
                ScenarioStep {
                    order: 2,
                    name: "Check for failures and limits".into(),
                    description: "Review counters for allocation failures and limits".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Critical failure counters
                        "show counter global filter delta yes | match session_alloc_fail|session_limit".into(),
                        // Session-related drops
                        "show counter global filter severity drop delta yes | match session".into(),
                        // Session distribution across cores
                        "show session distribution".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 3: Check CPU impact
                ScenarioStep {
                    order: 3,
                    name: "Check CPU impact".into(),
                    description: "Review dataplane CPU - CPS directly impacts slow-path processing".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        // DP CPU saturation - key indicator
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        // CPU history during CPS spike
                        "show running resource-monitor minute last 15".into(),
                        // Per-core CPU breakdown
                        "show system state filter-pretty sys.s1.p*.s.cpu".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 4: Identify CPS source
                ScenarioStep {
                    order: 4,
                    name: "Identify CPS source".into(),
                    description: "Determine traffic source contributing to high CPS".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Check for incomplete sessions (attack indicator)
                        "show session all filter application incomplete filter count yes".into(),
                        // Sessions by source zone
                        "show session all filter source-zone untrust filter count yes".into(),
                        // Total session count
                        "show session all filter count yes".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 5: Check protection mechanisms
                ScenarioStep {
                    order: 5,
                    name: "Check protection mechanisms".into(),
                    description: "Review DoS and zone protection status".into(),
                    bucket_type: BucketType::SecurityPolicy,
                    commands: vec![
                        // DoS protection rules
                        "show dos-protection rule".into(),
                        // Flood protection counters
                        "show counter global filter delta yes | match flood|syn|dos".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::FastLoop, BucketType::DataplaneDeepDive, BucketType::SecurityPolicy],
            kb_articles: vec![],
            estimated_duration_seconds: 360,
            complexity: ScenarioComplexity::High,
        });

        // ENT-SM-003: Session asymmetry
        self.add_scenario(Scenario {
            id: "ent-sm-003".into(),
            group_id: ScenarioGroupId::EntSessionManagement,
            name: "Asymmetric session routing issues".into(),
            description: "Traffic flows taking different paths causing session lookup failures. When return traffic arrives at a firewall without the session, it appears as a non-SYN first packet and is dropped.".into(),
            symptoms: vec![
                "Session not found errors".into(),
                "TCP resets".into(),
                "One-way traffic flows".into(),
                "flow_tcp_non_syn counter incrementing rapidly".into(),
                "TCP sessions stuck in handshake state".into(),
                "User reports of intermittent connectivity".into(),
            ],
            root_causes: vec![
                "Asymmetric routing - request and response use different firewalls".into(),
                "ECMP without session affinity".into(),
                "Policy-based routing misconfiguration".into(),
                "Load balancer not maintaining session persistence".into(),
                "HA session sync failure".into(),
                "Dual-homed hosts with incorrect source selection".into(),
                "ISP routing changes causing path asymmetry".into(),
            ],
            diagnostic_steps: vec![
                // Step 1: Identify asymmetric routing symptoms
                ScenarioStep {
                    order: 1,
                    name: "Identify asymmetric routing symptoms".into(),
                    description: "Check for non-SYN first packet counters - primary indicator".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // PRIMARY indicator for asymmetric routing
                        "show counter global filter delta yes | match flow_tcp_non_syn".into(),
                        // Out-of-sync packets
                        "show counter global filter delta yes | match flow_no_sync".into(),
                        // TCP drops and resets
                        "show counter global filter delta yes | match tcp_drop|tcp_rst".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 2: Quantify impact
                ScenarioStep {
                    order: 2,
                    name: "Quantify impact".into(),
                    description: "Review session state and TCP-related drops".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Session state breakdown
                        "show session info".into(),
                        // Session-related drop counters
                        "show counter global filter severity drop delta yes | match flow_tcp|session".into(),
                        // Discard counters
                        "show counter global filter delta yes | match discard|drop".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 3: Verify routing paths
                ScenarioStep {
                    order: 3,
                    name: "Verify routing paths".into(),
                    description: "Check routing table and FIB for path verification".into(),
                    bucket_type: BucketType::RoutingAdvanced,
                    commands: vec![
                        // Full routing table
                        "show routing route".into(),
                        // Routing summary
                        "show routing summary".into(),
                        // FIB for actual forwarding decisions
                        "show routing fib".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 4: Check HA status (if applicable)
                ScenarioStep {
                    order: 4,
                    name: "Check HA status".into(),
                    description: "Verify HA session synchronization if HA is deployed".into(),
                    bucket_type: BucketType::HaStateDetail,
                    commands: vec![
                        // HA state
                        "show high-availability state".into(),
                        // Session sync status - critical for asymmetric HA
                        "show high-availability state-synchronization".into(),
                        // HA2 data link (session sync)
                        "show high-availability interface ha2".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 5: Analyze interface and zone paths
                ScenarioStep {
                    order: 5,
                    name: "Analyze interface and zone paths".into(),
                    description: "Check interface status and zone assignments".into(),
                    bucket_type: BucketType::InterfaceLogical,
                    commands: vec![
                        // Interface status and zones
                        "show interface all".into(),
                        // Zone-to-interface mapping
                        "show routing zones".into(),
                        // ARP table for next-hop verification
                        "show arp all".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::FastLoop, BucketType::RoutingAdvanced, BucketType::HaStateDetail, BucketType::InterfaceLogical],
            kb_articles: vec![],
            estimated_duration_seconds: 360,
            complexity: ScenarioComplexity::High,
        });

        // ENT-SM-004: Session timeout issues
        self.add_scenario(Scenario {
            id: "ent-sm-004".into(),
            group_id: ScenarioGroupId::EntSessionManagement,
            name: "Premature session timeout".into(),
            description: "Sessions timing out before application completes transaction. Compare configured timeouts against application requirements and verify individual session time-to-live values.".into(),
            symptoms: vec![
                "Long-running connections dropped".into(),
                "Application timeouts".into(),
                "Idle session closures".into(),
                "Session time-to-live approaching zero for active applications".into(),
                "Timeout counters incrementing during application use".into(),
            ],
            root_causes: vec![
                "Global timeout value too low for application".into(),
                "Application-policy timeout mismatch".into(),
                "Application not sending keepalives".into(),
                "Custom policy timeout shorter than needed".into(),
                "UDP timeout too aggressive for UDP-based apps".into(),
                "TCP timeout too short for long-idle sessions (SSH, database)".into(),
            ],
            diagnostic_steps: vec![
                // Step 1: Check timeout configuration
                ScenarioStep {
                    order: 1,
                    name: "Check timeout configuration".into(),
                    description: "Review current session timeout settings".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Key diagnostic - current timeout values
                        "show session timeouts".into(),
                        // Session overview
                        "show session info".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 2: Check timeout counters
                ScenarioStep {
                    order: 2,
                    name: "Check timeout counters".into(),
                    description: "Review counters for timeout and age-out events".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Timeout-related counters
                        "show counter global filter delta yes | match timeout".into(),
                        // Age-out and discard counters
                        "show counter global filter delta yes | match age_out|session_discard".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 3: Analyze session age distribution
                ScenarioStep {
                    order: 3,
                    name: "Analyze session age distribution".into(),
                    description: "Check for sessions approaching timeout thresholds".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Sessions older than 30 minutes (nearing 1hr TCP timeout)
                        "show session all filter min-age 1800 filter count yes".into(),
                        // Sessions older than 1 hour
                        "show session all filter min-age 3600 filter count yes".into(),
                        // Total session count for comparison
                        "show session all filter count yes".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 4: Check policy timeout overrides
                ScenarioStep {
                    order: 4,
                    name: "Check policy timeout overrides".into(),
                    description: "Review security policy for application-specific timeouts".into(),
                    bucket_type: BucketType::SecurityPolicy,
                    commands: vec![
                        // Security policy may have timeout overrides
                        "show running security-policy".into(),
                        // Timeout-related configuration
                        "show config running | match timeout".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::FastLoop, BucketType::SecurityPolicy],
            kb_articles: vec![],
            estimated_duration_seconds: 300,
            complexity: ScenarioComplexity::Medium,
        });
    }

    // ═══════════════════════════════════════════════════════════════════════════════
    // Group 15: NAT & Address Translation (6 scenarios)
    // ═══════════════════════════════════════════════════════════════════════════════

    fn load_ent_nat_translation_scenarios(&mut self) {
        // ENT-NAT-001: NAT pool exhaustion
        self.add_scenario(Scenario {
            id: "ent-nat-001".into(),
            group_id: ScenarioGroupId::EntNatTranslation,
            name: "NAT pool address exhaustion".into(),
            description: "NAT pool running out of available addresses or ports. For Dynamic IP/Port (DIPP), each IP provides ~64,000 concurrent NAT sessions. Monitor pool utilization and failure counters.".into(),
            symptoms: vec![
                "NAT allocation failures".into(),
                "New connections failing through NAT".into(),
                "Pool utilization high in show running ippool".into(),
                "nat_port_exhaust counter incrementing".into(),
                "nat_alloc_fail counter incrementing".into(),
            ],
            root_causes: vec![
                "Pool too small for traffic volume".into(),
                "High session volume consuming ports".into(),
                "Port exhaustion on overloaded IPs".into(),
                "Long-lived sessions holding ports".into(),
                "Single source consuming disproportionate ports".into(),
                "Session timeouts too long".into(),
            ],
            diagnostic_steps: vec![
                // Step 1: Check pool utilization - PRIMARY diagnostic
                ScenarioStep {
                    order: 1,
                    name: "Check pool utilization".into(),
                    description: "Review NAT pool allocation - primary diagnostic".into(),
                    bucket_type: BucketType::NatPolicy,
                    commands: vec![
                        // PRIMARY command for pool utilization
                        "show running ippool".into(),
                        // Active NAT rules
                        "show running nat-policy".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 2: Check for NAT failures
                ScenarioStep {
                    order: 2,
                    name: "Check for NAT failures".into(),
                    description: "Review critical NAT failure counters".into(),
                    bucket_type: BucketType::NatPolicy,
                    commands: vec![
                        // Critical failure counters
                        "show counter global filter delta yes | match nat_no_pool|nat_port_exhaust".into(),
                        // Allocation failures
                        "show counter global filter delta yes | match nat_alloc_fail".into(),
                        // NAT-related drops
                        "show counter global filter severity drop delta yes | match nat".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 3: Analyze NAT rule usage
                ScenarioStep {
                    order: 3,
                    name: "Analyze NAT rule usage".into(),
                    description: "Review NAT rule hit counts and session distribution".into(),
                    bucket_type: BucketType::NatPolicy,
                    commands: vec![
                        // NAT rule hit counts
                        "show rule-hit-count vsys vsys1 nat".into(),
                        // All NAT-related counters
                        "show counter global filter delta yes | match nat".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 4: Check session age and timeouts
                ScenarioStep {
                    order: 4,
                    name: "Check session age and timeouts".into(),
                    description: "Review session timeouts affecting port recycling".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Session timeouts
                        "show session timeouts".into(),
                        // Sessions older than 1 hour
                        "show session all filter min-age 3600 filter count yes".into(),
                        // Session info for overall state
                        "show session info".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::NatPolicy, BucketType::FastLoop],
            kb_articles: vec![],
            estimated_duration_seconds: 300,
            complexity: ScenarioComplexity::High,
        });

        // ENT-NAT-002: NAT rule not matching
        self.add_scenario(Scenario {
            id: "ent-nat-002".into(),
            group_id: ScenarioGroupId::EntNatTranslation,
            name: "NAT rule not matching expected traffic".into(),
            description: "Traffic not being translated as expected due to rule order or criteria. Use test nat-policy-match to simulate NAT lookup and compare results to expected behavior.".into(),
            symptoms: vec![
                "Traffic not being translated".into(),
                "Wrong translation applied".into(),
                "Application connectivity issues".into(),
                "test nat-policy-match shows no matching rule".into(),
                "Expected NAT rule has 0 hit count".into(),
            ],
            root_causes: vec![
                "Rule order incorrect - wrong rule matching first".into(),
                "Rule criteria too specific or too broad".into(),
                "Zone mismatch between traffic and rule".into(),
                "Address/service object mismatch".into(),
                "No-NAT rule shadowing expected NAT rule".into(),
                "Rule disabled or not committed".into(),
            ],
            diagnostic_steps: vec![
                // Step 1: Check NAT policy configuration
                ScenarioStep {
                    order: 1,
                    name: "Check NAT policy configuration".into(),
                    description: "Review NAT policy rules and hit counts".into(),
                    bucket_type: BucketType::NatPolicy,
                    commands: vec![
                        // Active NAT rules - view order and criteria
                        "show running nat-policy".into(),
                        // NAT rule hit counts - key diagnostic
                        "show rule-hit-count vsys vsys1 nat".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 2: Check NAT counters
                ScenarioStep {
                    order: 2,
                    name: "Check NAT counters".into(),
                    description: "Review NAT-related counters for misses and errors".into(),
                    bucket_type: BucketType::NatPolicy,
                    commands: vec![
                        // NAT miss and no-rule counters
                        "show counter global filter delta yes | match nat_no_rule|nat_miss".into(),
                        // All NAT-related counters
                        "show counter global filter delta yes | match nat".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 3: Verify session translation
                ScenarioStep {
                    order: 3,
                    name: "Verify session translation".into(),
                    description: "Check existing sessions for NAT rule and translation details".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        // Session info overview
                        "show session info".into(),
                        // Total sessions for context
                        "show session all filter count yes".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                // Step 4: Review NAT pool configuration
                ScenarioStep {
                    order: 4,
                    name: "Review NAT pool configuration".into(),
                    description: "Check NAT pool availability for source NAT".into(),
                    bucket_type: BucketType::NatPolicy,
                    commands: vec![
                        // NAT pool status
                        "show running ippool".into(),
                        // NAT configuration details
                        "show config running | match nat".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::NatPolicy, BucketType::FastLoop],
            kb_articles: vec![],
            estimated_duration_seconds: 300,
            complexity: ScenarioComplexity::Medium,
        });

        // ENT-NAT-003: Bidirectional NAT issues
        self.add_scenario(Scenario {
            id: "ent-nat-003".into(),
            group_id: ScenarioGroupId::EntNatTranslation,
            name: "Bidirectional NAT translation failures".into(),
            description: "Issues with U-turn NAT or hairpinning scenarios where internal clients access internal servers via public IP.".into(),
            symptoms: vec![
                "Internal-to-internal traffic via public IP failing".into(),
                "Hairpin NAT not working for internal clients".into(),
                "Return traffic not translated correctly".into(),
                "Server sees firewall IP instead of client IP".into(),
                "Connection works externally but fails internally".into(),
            ],
            root_causes: vec![
                "Missing hairpin SNAT rule (U-Turn requires two NAT rules)".into(),
                "DNAT rule missing internal source zone".into(),
                "Incorrect destination zone in NAT rule".into(),
                "Security policy blocking translated traffic".into(),
                "Zone configuration mismatch".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Review DNAT rule configuration".into(),
                    description: "Check destination NAT rules - verify internal source zone is included in DNAT rule".into(),
                    bucket_type: BucketType::NatPolicy,
                    commands: vec![
                        "show running nat-policy".into(),
                        "show rule-hit-count vsys vsys1 nat".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Verify zone configuration".into(),
                    description: "Check interface zone assignments and routing zones for hairpin traffic path".into(),
                    bucket_type: BucketType::InterfaceLogical,
                    commands: vec![
                        "show routing zones".into(),
                        "show interface logical".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Check for hairpin SNAT rule".into(),
                    description: "U-Turn NAT requires a second SNAT rule to translate source for return traffic".into(),
                    bucket_type: BucketType::NatPolicy,
                    commands: vec![
                        "show running nat-policy".into(),
                        "show running ippool".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Analyze active sessions".into(),
                    description: "Review session table for NAT translations and traffic flow".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![],
                    scenario_commands: vec![
                        ScenarioCommand::parameterized_skippable(
                            "show session all filter destination {server-ip}",
                            vec![
                                CommandParameter::ip("server-ip", "Server IP", "IP address of the destination server to filter sessions"),
                            ],
                            "Skip if you don't have a specific server IP to analyze",
                        ),
                        ScenarioCommand::parameterized_skippable(
                            "show session all filter source {client-ip}",
                            vec![
                                CommandParameter::ip("client-ip", "Client IP", "IP address of the source client to filter sessions"),
                            ],
                            "Skip if you don't have a specific client IP to analyze",
                        ),
                    ],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 5,
                    name: "Verify security policy".into(),
                    description: "Check security rules allow traffic after NAT translation (post-NAT zones and IPs)".into(),
                    bucket_type: BucketType::SecurityPolicy,
                    commands: vec![
                        "show running security-policy".into(),
                    ],
                    scenario_commands: vec![
                        ScenarioCommand::parameterized(
                            "test security-policy-match source {source-ip} destination {destination-ip} destination-port {port} protocol {protocol} from {source-zone} to {destination-zone}{application}{source-user}{category}",
                            vec![
                                CommandParameter::ip("source-ip", "Source IP", "Source IP address of the traffic"),
                                CommandParameter::ip("destination-ip", "Destination IP", "Destination IP address of the traffic"),
                                CommandParameter::port("port", "Destination Port", "Destination port number (e.g., 443)"),
                                CommandParameter::protocol("protocol", "Protocol"),
                                CommandParameter::zone("source-zone", "Source Zone", "Source security zone (e.g., trust)"),
                                CommandParameter::zone("destination-zone", "Destination Zone", "Destination security zone (e.g., untrust)"),
                                CommandParameter::application("application", "Application").optional(),
                                CommandParameter::user("source-user", "Source User").optional(),
                                CommandParameter::url_category("category", "URL Category").optional(),
                            ],
                        ),
                    ],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 6,
                    name: "Check traffic counters".into(),
                    description: "Review NAT and flow counters for translation issues".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show counter global filter delta yes | match nat".into(),
                        "show counter global filter delta yes | match flow".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![
                BucketType::NatPolicy,
                BucketType::InterfaceLogical,
                BucketType::FastLoop,
                BucketType::SecurityPolicy,
            ],
            kb_articles: vec![],
            estimated_duration_seconds: 360,
            complexity: ScenarioComplexity::High,
        });
    }

    // ═══════════════════════════════════════════════════════════════════════════════
    // Group 16: Firewall Dataplane Health (6 scenarios)
    // ═══════════════════════════════════════════════════════════════════════════════

    fn load_ent_dataplane_health_scenarios(&mut self) {
        // ENT-DPH-001: High CPU utilization
        self.add_scenario(Scenario {
            id: "ent-dph-001".into(),
            group_id: ScenarioGroupId::EntDataplaneHealth,
            name: "Sustained high dataplane CPU".into(),
            description: "Dataplane CPU consistently running at high utilization affecting packet processing performance.".into(),
            symptoms: vec![
                "DP CPU saturation above 80% sustained".into(),
                "Processing delays and latency".into(),
                "Packet drops under load".into(),
                "Per-core CPU shows imbalance (single core hotspot)".into(),
                "Ingress backlogs present".into(),
                "Packet buffer protection activated".into(),
            ],
            root_causes: vec![
                "SSL decryption load (very high CPU impact)".into(),
                "High CPS (new session rate exceeding capacity)".into(),
                "Threat prevention processing load".into(),
                "Core imbalance from elephant flows".into(),
                "Content inspection overhead".into(),
                "Complex security policy evaluation".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Quantify CPU utilization".into(),
                    description: "Check DP CPU saturation - the primary indicator of dataplane performance".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        "show running resource-monitor minute last 60".into(),
                        "show system resources".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Check per-core distribution".into(),
                    description: "Identify per-core CPU and session imbalance - critical for hotspot detection".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show system state filter-pretty sys.s1.p*.s.cpu".into(),
                        "show session distribution".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Identify session/CPS load".into(),
                    description: "Check session count and new session rate - high CPS consumes slow-path CPU".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session info".into(),
                        "show session meter".into(),
                        "show counter global filter delta yes | match session_install".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Check SSL decryption load".into(),
                    description: "SSL decryption is the highest CPU consumer - check decryption volume".into(),
                    bucket_type: BucketType::SslDecryption,
                    commands: vec![
                        "show counter global filter aspect proxy".into(),
                        "show session all filter ssl-decrypted yes filter count yes".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 5,
                    name: "Check threat/content inspection load".into(),
                    description: "Threat prevention and content inspection are significant CPU consumers".into(),
                    bucket_type: BucketType::ThreatPrevention,
                    commands: vec![
                        "show threat statistics".into(),
                        "show counter global filter delta yes | match threat_".into(),
                        "show application statistics".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 6,
                    name: "Check resource correlation".into(),
                    description: "Correlate CPU with queuing and drops - high CPU causes ingress backlogs and PBP".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show running resource-monitor ingress-backlogs".into(),
                        "show session packet-buffer-protection".into(),
                        "show counter global filter severity drop delta yes".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![
                BucketType::DataplaneDeepDive,
                BucketType::FastLoop,
                BucketType::SslDecryption,
                BucketType::ThreatPrevention,
            ],
            kb_articles: vec![],
            estimated_duration_seconds: 420,
            complexity: ScenarioComplexity::High,
        });

        // ENT-DPH-002: Memory pressure
        self.add_scenario(Scenario {
            id: "ent-dph-002".into(),
            group_id: ScenarioGroupId::EntDataplaneHealth,
            name: "Dataplane memory pressure".into(),
            description: "Memory utilization approaching critical thresholds affecting session creation and packet processing.".into(),
            symptoms: vec![
                "Memory utilization above 80%".into(),
                "session_alloc_fail counter incrementing".into(),
                "pkt_alloc_fail or sobuf_alloc_fail incrementing".into(),
                "Session table utilization above 85%".into(),
                "Packet buffer protection activated".into(),
                "Swap usage elevated".into(),
            ],
            root_causes: vec![
                "Session table approaching capacity".into(),
                "Packet buffer exhaustion".into(),
                "Content inspection buffer pressure".into(),
                "NAT pool state exhaustion".into(),
                "High CPS causing rapid session creation".into(),
                "Memory leak (gradual increase without traffic growth)".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Check overall memory status".into(),
                    description: "Review system memory utilization and resource history".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show system resources".into(),
                        "show running resource-monitor minute last 5".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Check session table (primary consumer)".into(),
                    description: "Session table is often the largest DP memory consumer - check utilization and distribution".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session info".into(),
                        "show counter global filter delta yes | match session_alloc_fail".into(),
                        "show session distribution".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Check buffer memory".into(),
                    description: "Check packet buffer status and ingress queue depth".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show session packet-buffer-protection".into(),
                        "show running resource-monitor ingress-backlogs".into(),
                        "show counter global filter delta yes | match pkt_buf|sobuf".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Check allocation failures".into(),
                    description: "Any non-zero allocation failure indicates active memory pressure".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show counter global filter delta yes | match alloc_fail".into(),
                        "show counter global filter delta yes | match exhaust|full|resource".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 5,
                    name: "Check feature-specific memory".into(),
                    description: "Identify specific features contributing to memory consumption".into(),
                    bucket_type: BucketType::NatPolicy,
                    commands: vec![
                        "show running ippool".into(),
                        "show counter global filter aspect proxy".into(),
                        "show counter global filter delta yes | match ctd_".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![
                BucketType::DataplaneDeepDive,
                BucketType::FastLoop,
                BucketType::NatPolicy,
            ],
            kb_articles: vec![],
            estimated_duration_seconds: 300,
            complexity: ScenarioComplexity::High,
        });

        // ENT-DPH-003: Packet buffer exhaustion
        self.add_scenario(Scenario {
            id: "ent-dph-003".into(),
            group_id: ScenarioGroupId::EntDataplaneHealth,
            name: "Packet buffer exhaustion".into(),
            description: "Packet buffers being depleted causing drops - PBP may activate to protect system.".into(),
            symptoms: vec![
                "PBP status shows activated".into(),
                "sobuf_full or sobuf_drop counters incrementing".into(),
                "Ingress backlogs non-zero sustained".into(),
                "DP CPU saturation above 80% (often correlated)".into(),
                "Interface input discards present".into(),
                "Traffic from specific zones affected (per PBP zone list)".into(),
            ],
            root_causes: vec![
                "CPU saturation causing buffer buildup".into(),
                "Traffic burst exceeding processing capacity".into(),
                "Slow processing from content inspection".into(),
                "Asymmetric traffic overwhelming one direction".into(),
                "Interface oversubscription".into(),
                "Session storms (high CPS consuming resources)".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Check PBP status".into(),
                    description: "Packet Buffer Protection is the primary indicator - shows affected zones".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show session packet-buffer-protection".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Check buffer counters".into(),
                    description: "Socket buffer counters (sobuf) often indicate the specific bottleneck".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show counter global filter delta yes | match pkt_buf".into(),
                        "show counter global filter delta yes | match sobuf".into(),
                        "show counter global filter delta yes | match exhaust|full".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Check ingress backlogs".into(),
                    description: "Non-zero backlogs indicate packets queued waiting for DP processing".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show running resource-monitor ingress-backlogs".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Correlate with CPU".into(),
                    description: "High CPU + high backlogs = CPU is root cause of buffer buildup".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        "show system state filter-pretty sys.s1.p*.s.cpu".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 5,
                    name: "Identify traffic source".into(),
                    description: "Check interfaces for drops and session rate for storms".into(),
                    bucket_type: BucketType::InterfacePhysical,
                    commands: vec![
                        "show interface all".into(),
                        "show counter interface all".into(),
                        "show session info".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 6,
                    name: "Check overall drops".into(),
                    description: "Review all drop counters to identify specific drop reasons".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show counter global filter severity drop delta yes".into(),
                        "show counter global filter delta yes | match drop|discard".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![
                BucketType::DataplaneDeepDive,
                BucketType::FastLoop,
                BucketType::InterfacePhysical,
            ],
            kb_articles: vec![],
            estimated_duration_seconds: 300,
            complexity: ScenarioComplexity::High,
        });
    }

    // ═══════════════════════════════════════════════════════════════════════════════
    // Group 17: Logging & Telemetry Impact (5 scenarios)
    // ═══════════════════════════════════════════════════════════════════════════════

    fn load_ent_logging_telemetry_scenarios(&mut self) {
        // ENT-LOG-001: Logging backpressure
        self.add_scenario(Scenario {
            id: "ent-log-001".into(),
            group_id: ScenarioGroupId::EntLoggingTelemetry,
            name: "Log forwarding backpressure".into(),
            description: "Log destination not keeping up causing queue buildup and potential log loss.".into(),
            symptoms: vec![
                "log_drop counter incrementing (logs being lost)".into(),
                "show logging-status shows high queue depth".into(),
                "Forwarding destination disconnected".into(),
                "log_fwd_fail counter incrementing".into(),
                "Disk space or log quota near capacity".into(),
            ],
            root_causes: vec![
                "Panorama unreachable or overloaded".into(),
                "Syslog server down or slow".into(),
                "Network congestion to log destination".into(),
                "Log volume exceeds forwarding capacity".into(),
                "Disk full affecting local logging".into(),
                "Log quota exceeded".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Check logging health".into(),
                    description: "show logging-status is THE primary diagnostic - shows queue depth and destination status".into(),
                    bucket_type: BucketType::LoggingPressure,
                    commands: vec![
                        "show logging-status".into(),
                        "show system logdb-quota".into(),
                        "show system disk-space".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Check forwarding destinations".into(),
                    description: "Verify connectivity and status of each log destination".into(),
                    bucket_type: BucketType::LoggingPressure,
                    commands: vec![
                        "show panorama status".into(),
                        "show log-collector detail".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Check log counters".into(),
                    description: "Any non-zero log_drop means logs are being lost".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show counter global filter delta yes | match log_fwd|log_drop|log_queue".into(),
                        "show counter global filter delta yes | match log_fail|log_throttle".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Check system resources".into(),
                    description: "Logging uses management plane resources - check MP health".into(),
                    bucket_type: BucketType::ManagementPlane,
                    commands: vec![
                        "show system resources".into(),
                        "show jobs all".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![
                BucketType::LoggingPressure,
                BucketType::FastLoop,
                BucketType::ManagementPlane,
            ],
            kb_articles: vec![],
            estimated_duration_seconds: 240,
            complexity: ScenarioComplexity::Medium,
        });

        // ENT-LOG-002: High logging rate impact
        self.add_scenario(Scenario {
            id: "ent-log-002".into(),
            group_id: ScenarioGroupId::EntLoggingTelemetry,
            name: "Excessive logging rate impacting performance".into(),
            description: "High log generation rate consuming MP resources and filling storage.".into(),
            symptoms: vec![
                "Traffic log quota above 85% used".into(),
                "High log forwarding rate (above 10,000/sec)".into(),
                "High-hit rules with dual logging (start + end)".into(),
                "Disk usage elevated due to logs".into(),
                "Log queue building (backpressure beginning)".into(),
            ],
            root_causes: vec![
                "Log-at-start AND log-at-end enabled (double logging)".into(),
                "High-hit rules with logging enabled".into(),
                "URL logging all categories instead of blocked only".into(),
                "Internal-to-internal traffic being logged".into(),
                "Many short-lived sessions generating logs".into(),
                "Threat logging at all severities".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Assess log generation rate".into(),
                    description: "Check forwarding rate and queue depth from logging-status".into(),
                    bucket_type: BucketType::LoggingPressure,
                    commands: vec![
                        "show logging-status".into(),
                        "show counter global filter delta yes | match log_rcv|log_gen|log_fwd".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Check storage impact".into(),
                    description: "Review per-log-type quota usage - traffic logs are usually highest volume".into(),
                    bucket_type: BucketType::ChassisHealth,
                    commands: vec![
                        "show system disk-space".into(),
                        "show system logdb-quota".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Identify log sources".into(),
                    description: "Find which rules are generating the most logs - candidates for optimization".into(),
                    bucket_type: BucketType::SecurityPolicy,
                    commands: vec![
                        "show rule-hit-count vsys vsys1 security".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Check resource impact".into(),
                    description: "Logging primarily impacts Management Plane - check MP resources".into(),
                    bucket_type: BucketType::ManagementPlane,
                    commands: vec![
                        "show system resources".into(),
                        "show jobs all".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 5,
                    name: "Analyze log configuration".into(),
                    description: "Identify rules with log-start enabled - changing to log-end only gives 50% reduction".into(),
                    bucket_type: BucketType::SecurityPolicy,
                    commands: vec![
                        "show running security-policy".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![
                BucketType::LoggingPressure,
                BucketType::ChassisHealth,
                BucketType::SecurityPolicy,
                BucketType::ManagementPlane,
            ],
            kb_articles: vec![],
            estimated_duration_seconds: 300,
            complexity: ScenarioComplexity::Medium,
        });
    }

    // ═══════════════════════════════════════════════════════════════════════════════
    // Group 18: Application-Driven Traffic Patterns (5 scenarios)
    // ═══════════════════════════════════════════════════════════════════════════════

    fn load_ent_application_patterns_scenarios(&mut self) {
        // ENT-APP-001: App-ID not identifying correctly
        self.add_scenario(Scenario {
            id: "ent-app-001".into(),
            group_id: ScenarioGroupId::EntApplicationPatterns,
            name: "Application identification failures".into(),
            description: "Traffic not being identified correctly by App-ID - showing as unknown or misidentified.".into(),
            symptoms: vec![
                "Unknown-tcp or unknown-udp exceeding 10% of sessions".into(),
                "Outdated App-ID database (more than 7 days old)".into(),
                "High percentage of non-decrypted SSL with unknowns".into(),
                "Specific destinations consistently showing as unknown".into(),
                "App-ID timeout counters incrementing".into(),
            ],
            root_causes: vec![
                "Encrypted traffic without decryption enabled".into(),
                "Outdated App-ID signature database".into(),
                "Custom/internal applications needing App-ID signatures".into(),
                "Non-standard ports for applications".into(),
                "Insufficient packets for identification (short sessions)".into(),
                "Evasion techniques in traffic".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Check App-ID engine health".into(),
                    description: "Verify App-ID engine status and database version".into(),
                    bucket_type: BucketType::AppIdEngine,
                    commands: vec![
                        "show application status".into(),
                        "show system info | match app".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Quantify unknown applications".into(),
                    description: "Check unknown percentages - normal is less than 10% TCP, less than 20% UDP".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session all filter application unknown-tcp filter count yes".into(),
                        "show session all filter application unknown-udp filter count yes".into(),
                        "show session all filter application incomplete filter count yes".into(),
                        "show session info".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Analyze unknown sessions".into(),
                    description: "Sample unknown sessions to identify patterns - same dest port, same dest IP".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session all filter application unknown-tcp".into(),
                        "show session all filter application unknown-udp".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Check decryption status".into(),
                    description: "Encrypted traffic without decryption is a major cause of unknown-tcp".into(),
                    bucket_type: BucketType::SslDecryption,
                    commands: vec![
                        "show session all filter ssl-decrypted yes filter count yes".into(),
                        "show session all filter ssl-decrypted no filter count yes".into(),
                        "show counter global filter aspect proxy".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 5,
                    name: "Check App-ID counters".into(),
                    description: "Review App-ID timeout and identification counters".into(),
                    bucket_type: BucketType::AppIdEngine,
                    commands: vec![
                        "show counter global filter delta yes | match appid|app_".into(),
                        "show application statistics".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![
                BucketType::AppIdEngine,
                BucketType::FastLoop,
                BucketType::SslDecryption,
            ],
            kb_articles: vec![],
            estimated_duration_seconds: 300,
            complexity: ScenarioComplexity::Medium,
        });

        // ENT-APP-002: Application shift impact
        self.add_scenario(Scenario {
            id: "ent-app-002".into(),
            group_id: ScenarioGroupId::EntApplicationPatterns,
            name: "Mid-session application shift".into(),
            description: "Application changing during session causing policy re-evaluation and potential denial.".into(),
            symptoms: vec![
                "appid_change_policy_deny counter incrementing".into(),
                "Traffic logs showing app change with deny action".into(),
                "Sessions allowed initially then terminated".into(),
                "Pattern of base app to specific app denials".into(),
                "Users report specific applications failing mid-session".into(),
            ],
            root_causes: vec![
                "Policy allows base app (ssl) but not dependent app (youtube)".into(),
                "Application dependencies not included in rule".into(),
                "Encrypted traffic refined from ssl to specific app".into(),
                "Web-browsing refined to specific web application".into(),
                "Policy rule order causing wrong rule match after shift".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Check application change counters".into(),
                    description: "appid_change_policy_deny indicates sessions denied after app refinement".into(),
                    bucket_type: BucketType::AppIdEngine,
                    commands: vec![
                        "show counter global filter delta yes | match app_change|appid_change".into(),
                        "show counter global filter delta yes | match appid".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Check logs for app-change events".into(),
                    description: "Traffic logs show application changes and resulting action".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show log traffic direction equal backward max-logs 100 action equal deny".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Review security policy".into(),
                    description: "Check if rules allow only base apps without dependent applications".into(),
                    bucket_type: BucketType::SecurityPolicy,
                    commands: vec![
                        "show running security-policy".into(),
                        "show rule-hit-count vsys vsys1 security".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Check application dependencies".into(),
                    description: "See what applications depend on base apps like ssl or web-browsing".into(),
                    bucket_type: BucketType::AppIdEngine,
                    commands: vec![
                        "show application container ssl".into(),
                        "show application container web-browsing".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![
                BucketType::AppIdEngine,
                BucketType::FastLoop,
                BucketType::SecurityPolicy,
            ],
            kb_articles: vec![],
            estimated_duration_seconds: 240,
            complexity: ScenarioComplexity::Medium,
        });
    }

    // ═══════════════════════════════════════════════════════════════════════════════
    // Group 19: Policy Evaluation & Rule Behavior (5 scenarios)
    // ═══════════════════════════════════════════════════════════════════════════════

    fn load_ent_policy_behavior_scenarios(&mut self) {
        // ENT-POL-001: Policy not matching
        self.add_scenario(Scenario {
            id: "ent-pol-001".into(),
            group_id: ScenarioGroupId::EntPolicyBehavior,
            name: "Security policy not matching expected traffic".into(),
            description: "Traffic not matching intended security policy rules - wrong rule matching or no rule matching.".into(),
            symptoms: vec![
                "test security-policy-match returns unexpected rule".into(),
                "Expected rule has 0 hit count".into(),
                "Session rule field shows wrong rule name".into(),
                "Traffic logs show unexpected action (deny/allow)".into(),
                "Zone mismatch between traffic path and rule criteria".into(),
            ],
            root_causes: vec![
                "Rule order issue (broader rule matches before specific rule)".into(),
                "Zone mismatch (traffic zones differ from rule criteria)".into(),
                "Address object missing the traffic IP".into(),
                "Application not included in rule".into(),
                "Service/port mismatch".into(),
                "Shadow rule (expected rule never hit)".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Check rule hit counts".into(),
                    description: "Identify which rules are matching - expected rule should have hits".into(),
                    bucket_type: BucketType::SecurityPolicy,
                    commands: vec![
                        "show rule-hit-count vsys vsys1 security".into(),
                        "show running security-policy".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Test policy match".into(),
                    description: "THE primary diagnostic - simulate policy lookup for specific traffic".into(),
                    bucket_type: BucketType::SecurityPolicy,
                    commands: vec![],
                    scenario_commands: vec![
                        ScenarioCommand::parameterized(
                            "test security-policy-match source {source-ip} destination {destination-ip} destination-port {port} protocol {protocol} from {source-zone} to {destination-zone}{application}{source-user}{category}",
                            vec![
                                CommandParameter::ip("source-ip", "Source IP", "Source IP address of the traffic to test"),
                                CommandParameter::ip("destination-ip", "Destination IP", "Destination IP address of the traffic to test"),
                                CommandParameter::port("port", "Destination Port", "Destination port number (e.g., 443, 80)"),
                                CommandParameter::protocol("protocol", "Protocol"),
                                CommandParameter::zone("source-zone", "Source Zone", "Source security zone (e.g., trust)"),
                                CommandParameter::zone("destination-zone", "Destination Zone", "Destination security zone (e.g., untrust)"),
                                CommandParameter::application("application", "Application").optional(),
                                CommandParameter::user("source-user", "Source User").optional(),
                                CommandParameter::url_category("category", "URL Category").optional(),
                            ],
                        ),
                    ],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Verify session details".into(),
                    description: "Check actual session to see which rule matched and verify zones".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![],
                    scenario_commands: vec![
                        ScenarioCommand::parameterized_skippable(
                            "show session all filter source {source-ip} destination {destination-ip}",
                            vec![
                                CommandParameter::ip("source-ip", "Source IP", "Source IP address to filter sessions"),
                                CommandParameter::ip("destination-ip", "Destination IP", "Destination IP address to filter sessions"),
                            ],
                            "Skip if you don't have specific IPs to analyze",
                        ),
                    ],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Verify zones".into(),
                    description: "Zone mismatch is common - verify source zone and destination zone via routing".into(),
                    bucket_type: BucketType::InterfaceLogical,
                    commands: vec![
                        "show routing zones".into(),
                        "show interface all".into(),
                    ],
                    scenario_commands: vec![
                        ScenarioCommand::parameterized_skippable(
                            "show routing fib destination {destination-ip}",
                            vec![
                                CommandParameter::ip("destination-ip", "Destination IP", "IP address to check routing/zone for"),
                            ],
                            "Skip if you don't need to verify routing for a specific IP",
                        ),
                    ],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 5,
                    name: "Check traffic logs".into(),
                    description: "Verify policy decisions in traffic logs".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show log traffic direction equal backward max-logs 50 action equal deny".into(),
                        "show log traffic direction equal backward max-logs 50 action equal allow".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![
                BucketType::SecurityPolicy,
                BucketType::FastLoop,
                BucketType::InterfaceLogical,
            ],
            kb_articles: vec![],
            estimated_duration_seconds: 300,
            complexity: ScenarioComplexity::Medium,
        });

        // ENT-POL-002: Policy evaluation performance
        self.add_scenario(Scenario {
            id: "ent-pol-002".into(),
            group_id: ScenarioGroupId::EntPolicyBehavior,
            name: "Policy evaluation causing latency".into(),
            description: "Complex or large policy taking too long to evaluate causing slow-path latency.".into(),
            symptoms: vec![
                "Rule count exceeds guidelines (more than 500-1000 rules)".into(),
                "High-hit rules positioned low in policy".into(),
                "Many unused rules (0 hits)".into(),
                "High CPU correlating with high CPS".into(),
                "Long commit times (more than 5 minutes)".into(),
            ],
            root_causes: vec![
                "Too many security rules".into(),
                "Inefficient rule order (high-hit rules low in policy)".into(),
                "Many unused rules wasting evaluation cycles".into(),
                "Complex or deeply nested address groups".into(),
                "High CPS amplifying policy evaluation load".into(),
                "Large address objects with many members".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Assess policy size".into(),
                    description: "Check total rule count - more than 500 is elevated, more than 1000 is high".into(),
                    bucket_type: BucketType::SecurityPolicy,
                    commands: vec![
                        "show running security-policy".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Analyze rule hit distribution".into(),
                    description: "Find unused rules (0 hits) and high-hit rules positioned low in policy".into(),
                    bucket_type: BucketType::SecurityPolicy,
                    commands: vec![
                        "show rule-hit-count vsys vsys1 security".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Check CPU impact".into(),
                    description: "High CPU with high CPS suggests policy evaluation overhead".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        "show running resource-monitor minute last 15".into(),
                        "show system state filter-pretty sys.s1.p*.s.cpu".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Check session setup rate".into(),
                    description: "High CPS amplifies policy complexity impact".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session info".into(),
                        "show session meter".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 5,
                    name: "Check policy counters".into(),
                    description: "Review policy and slow-path evaluation counters".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show counter global filter delta yes | match policy|rule|slow_path".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![
                BucketType::SecurityPolicy,
                BucketType::DataplaneDeepDive,
                BucketType::FastLoop,
            ],
            kb_articles: vec![],
            estimated_duration_seconds: 300,
            complexity: ScenarioComplexity::Medium,
        });
    }

    // ═══════════════════════════════════════════════════════════════════════════════
    // Group 20: High Availability & Traffic Continuity (5 scenarios)
    // ═══════════════════════════════════════════════════════════════════════════════

    fn load_ent_high_availability_scenarios(&mut self) {
        // ENT-HA-001: Failover causing session drops
        self.add_scenario(Scenario {
            id: "ent-ha-001".into(),
            group_id: ScenarioGroupId::EntHighAvailability,
            name: "HA failover dropping sessions".into(),
            description: "Sessions not surviving HA failover events - sync issues or non-syncable session types.".into(),
            symptoms: vec![
                "Session sync status shows not synchronized".into(),
                "Large sync gap between Active and Passive (more than 15%)".into(),
                "HA2 link down or showing errors".into(),
                "Frequent HA transitions (instability)".into(),
                "Pending sync count high (backlog)".into(),
                "GlobalProtect and captive portal sessions require reconnection".into(),
            ],
            root_causes: vec![
                "HA2 link failure (session sync link)".into(),
                "Session sync disabled or misconfigured".into(),
                "Sync backlog from high CPS".into(),
                "Non-syncable sessions (GP, captive portal, incomplete TCP)".into(),
                "Preemption causing frequent failovers".into(),
                "HA timer too aggressive".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Check HA state".into(),
                    description: "Review current HA status and recent transitions".into(),
                    bucket_type: BucketType::HaStateDetail,
                    commands: vec![
                        "show high-availability state".into(),
                        "show high-availability all".into(),
                        "show high-availability transitions".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Check session sync status".into(),
                    description: "THE key diagnostic - check sync status and compare session counts between units".into(),
                    bucket_type: BucketType::HaStateDetail,
                    commands: vec![
                        "show high-availability state-synchronization".into(),
                        "show session info".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Check HA2 link health".into(),
                    description: "HA2 carries session sync - must be up and error-free".into(),
                    bucket_type: BucketType::HaStateDetail,
                    commands: vec![
                        "show high-availability interface ha2".into(),
                        "show high-availability interface ha1".into(),
                        "show high-availability link-monitoring".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Check HA logs".into(),
                    description: "Review system logs for HA and sync events".into(),
                    bucket_type: BucketType::ManagementPlane,
                    commands: vec![
                        "show log system direction equal backward max-logs 100 | match HA".into(),
                        "show log system direction equal backward max-logs 100 | match sync".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 5,
                    name: "Check HA counters".into(),
                    description: "Review HA and sync related counters for errors".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show counter global filter delta yes | match ha_|sync".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![
                BucketType::HaStateDetail,
                BucketType::ManagementPlane,
                BucketType::FastLoop,
            ],
            kb_articles: vec![],
            estimated_duration_seconds: 360,
            complexity: ScenarioComplexity::High,
        });

        // ENT-HA-002: Split brain condition
        self.add_scenario(Scenario {
            id: "ent-ha-002".into(),
            group_id: ScenarioGroupId::EntHighAvailability,
            name: "HA split brain condition".into(),
            description: "CRITICAL: Both HA peers claiming active state - requires immediate intervention.".into(),
            symptoms: vec![
                "Both units show local-state active with peer-state unknown".into(),
                "HA1 link down on one or both units".into(),
                "Both units responding to same virtual IP".into(),
                "Network reports duplicate MAC addresses".into(),
                "ARP table conflicts observed".into(),
            ],
            root_causes: vec![
                "HA1 link failure (heartbeat communication lost)".into(),
                "HA1 cable disconnected or damaged".into(),
                "HA1 IP misconfiguration".into(),
                "Switch port failure for HA1".into(),
                "HA1-backup not configured (no redundancy)".into(),
                "Management plane crash on one unit".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Confirm split-brain".into(),
                    description: "CRITICAL: Check HA state on BOTH units - both showing Active confirms split-brain".into(),
                    bucket_type: BucketType::HaStateDetail,
                    commands: vec![
                        "show high-availability state".into(),
                        "show high-availability all".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Check HA1 heartbeat link".into(),
                    description: "HA1 carries heartbeat - if down, units cannot communicate and both go Active".into(),
                    bucket_type: BucketType::HaStateDetail,
                    commands: vec![
                        "show high-availability interface ha1".into(),
                        "show high-availability interface ha1-backup".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Review transition history".into(),
                    description: "Check when split-brain started and what triggered it".into(),
                    bucket_type: BucketType::HaStateDetail,
                    commands: vec![
                        "show high-availability transitions".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Check system logs".into(),
                    description: "Review HA and heartbeat related log events".into(),
                    bucket_type: BucketType::ManagementPlane,
                    commands: vec![
                        "show log system direction equal backward max-logs 100 | match HA".into(),
                        "show log system direction equal backward max-logs 100 | match heartbeat".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 5,
                    name: "Verify link monitoring".into(),
                    description: "Check link and path monitoring configuration".into(),
                    bucket_type: BucketType::HaStateDetail,
                    commands: vec![
                        "show high-availability link-monitoring".into(),
                        "show high-availability path-monitoring".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![
                BucketType::HaStateDetail,
                BucketType::ManagementPlane,
            ],
            kb_articles: vec![],
            estimated_duration_seconds: 240,
            complexity: ScenarioComplexity::High,
        });
    }

    // ═══════════════════════════════════════════════════════════════════════════════
    // Group 21: Interface, Link & Path Behavior (5 scenarios)
    // ═══════════════════════════════════════════════════════════════════════════════

    fn load_ent_interface_path_scenarios(&mut self) {
        // ENT-INT-001: Interface flapping
        self.add_scenario(Scenario {
            id: "ent-int-001".into(),
            group_id: ScenarioGroupId::EntInterfacePath,
            name: "Interface state flapping".into(),
            description: "Physical or logical interface repeatedly transitioning between up and down states.".into(),
            symptoms: vec![
                "High Link state changes counter in show interface".into(),
                "CRC errors incrementing".into(),
                "Multiple up/down events in system logs".into(),
                "Routing protocol neighbor flapping".into(),
                "HA link-monitoring events triggered".into(),
            ],
            root_causes: vec![
                "Bad cable or loose connection".into(),
                "Faulty SFP/transceiver".into(),
                "Duplex mismatch (collisions indicate this)".into(),
                "Speed mismatch or auto-negotiation failure".into(),
                "Remote device or switch port issue".into(),
                "Overheating or power supply issues".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Check interface status".into(),
                    description: "Review current interface state and Link state changes counter for all interfaces".into(),
                    bucket_type: BucketType::InterfacePhysical,
                    commands: vec![
                        "show interface all".into(),
                    ],
                    scenario_commands: vec![
                        // Dynamically enumerate all interfaces and run detailed check on each
                        ScenarioCommand::enumerate_interfaces("show interface {item}"),
                    ],
                    timeout_seconds: 120,
                },
                ScenarioStep {
                    order: 2,
                    name: "Check interface counters".into(),
                    description: "CRC errors indicate cable/SFP issues, collisions indicate duplex mismatch".into(),
                    bucket_type: BucketType::InterfacePhysical,
                    commands: vec![
                        "show counter interface all".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Review state change logs".into(),
                    description: "Check system logs for link up/down events and frequency".into(),
                    bucket_type: BucketType::ManagementPlane,
                    commands: vec![
                        "show log system direction equal backward max-logs 100 | match link".into(),
                        "show log system direction equal backward max-logs 100 | match interface".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Check error patterns".into(),
                    description: "Identify specific error types to determine root cause".into(),
                    bucket_type: BucketType::InterfacePhysical,
                    commands: vec![
                        "show counter global filter delta yes | match interface".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 5,
                    name: "Check routing and HA impact".into(),
                    description: "Determine if flapping is affecting routing protocols or HA".into(),
                    bucket_type: BucketType::RoutingAdvanced,
                    commands: vec![
                        "show routing summary".into(),
                        "show high-availability link-monitoring".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![
                BucketType::InterfacePhysical,
                BucketType::ManagementPlane,
                BucketType::RoutingAdvanced,
            ],
            kb_articles: vec![],
            estimated_duration_seconds: 240,
            complexity: ScenarioComplexity::Medium,
        });

        // ENT-INT-002: LACP/aggregate issues
        self.add_scenario(Scenario {
            id: "ent-int-002".into(),
            group_id: ScenarioGroupId::EntInterfacePath,
            name: "Aggregate interface LACP issues".into(),
            description: "Link aggregation not functioning correctly - members not bundling or negotiation failures.".into(),
            symptoms: vec![
                "Active member count less than total members".into(),
                "Member showing standby or suspended with link up".into(),
                "LACPDUs not received on specific member".into(),
                "Partner information missing for member".into(),
                "Traffic distribution severely uneven across members".into(),
            ],
            root_causes: vec![
                "LACP mode mismatch (both passive or one side static)".into(),
                "Partner port not in LACP channel group".into(),
                "Speed or duplex mismatch between members".into(),
                "Physical link down on member".into(),
                "Wrong channel group on partner switch".into(),
                "Min-links threshold not met".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Identify aggregate interfaces".into(),
                    description: "List all aggregate interfaces configured".into(),
                    bucket_type: BucketType::AggregateLacp,
                    commands: vec![
                        "show interface all".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Check aggregate status".into(),
                    description: "Check active vs total members - active less than total indicates degraded state".into(),
                    bucket_type: BucketType::AggregateLacp,
                    commands: vec![
                        "show interface aggregate-ethernet<X>".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Check LACP status".into(),
                    description: "Review LACP state per member - look for standby, suspended, or no partner".into(),
                    bucket_type: BucketType::AggregateLacp,
                    commands: vec![
                        "show lacp aggregate-ethernet<X>".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Check LACP neighbor".into(),
                    description: "Verify partner information - missing partner indicates negotiation failure".into(),
                    bucket_type: BucketType::AggregateLacp,
                    commands: vec![
                        "show lacp aggregate-ethernet<X> neighbor".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 5,
                    name: "Check member interfaces".into(),
                    description: "Review individual member interface status and counters".into(),
                    bucket_type: BucketType::InterfacePhysical,
                    commands: vec![
                        "show counter interface all".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::AggregateLacp, BucketType::InterfacePhysical],
            kb_articles: vec![],
            estimated_duration_seconds: 300,
            complexity: ScenarioComplexity::Medium,
        });
    }

    // ═══════════════════════════════════════════════════════════════════════════════
    // Group 22: Change-Induced Traffic Issues (5 scenarios)
    // ═══════════════════════════════════════════════════════════════════════════════

    fn load_ent_change_induced_scenarios(&mut self) {
        // ENT-CHG-001: Post-commit traffic issues
        self.add_scenario(Scenario {
            id: "ent-chg-001".into(),
            group_id: ScenarioGroupId::EntChangeInduced,
            name: "Traffic issues after configuration commit".into(),
            description: "Traffic problems starting after a configuration change - correlate commit time with issue onset.".into(),
            symptoms: vec![
                "New deny rule with high hit count".into(),
                "Expected rule no longer matching (0 hits)".into(),
                "Address or service object modified".into(),
                "Spike in denied traffic in logs".into(),
                "Policy match test returns unexpected rule".into(),
            ],
            root_causes: vec![
                "New deny rule added".into(),
                "Rule order changed (specific rule shadowed)".into(),
                "Address object scope changed (narrowed or expanded)".into(),
                "NAT rule added or modified".into(),
                "Zone or interface assignment changed".into(),
                "Unintended change (accidental modification)".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Identify recent commits".into(),
                    description: "Find commits around the time issues started".into(),
                    bucket_type: BucketType::ManagementPlane,
                    commands: vec![
                        "show jobs all".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Review configuration change logs".into(),
                    description: "See exactly what objects and rules were changed".into(),
                    bucket_type: BucketType::ManagementPlane,
                    commands: vec![
                        "show log config direction equal backward max-logs 50".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Compare configuration".into(),
                    description: "Compare running config to saved - identify unexpected differences".into(),
                    bucket_type: BucketType::ManagementPlane,
                    commands: vec![
                        "show config diff running saved-config".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Check policy hit counts".into(),
                    description: "New deny rules with high hits or expected rules with 0 hits indicate issue".into(),
                    bucket_type: BucketType::SecurityPolicy,
                    commands: vec![
                        "show rule-hit-count vsys vsys1 security".into(),
                        "show rule-hit-count vsys vsys1 nat".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 5,
                    name: "Test specific traffic".into(),
                    description: "Verify which rule matches for affected traffic".into(),
                    bucket_type: BucketType::SecurityPolicy,
                    commands: vec![],
                    scenario_commands: vec![
                        ScenarioCommand::parameterized(
                            "test security-policy-match source {source-ip} destination {destination-ip} destination-port {port} protocol {protocol} from {source-zone} to {destination-zone}{application}{source-user}{category}",
                            vec![
                                CommandParameter::ip("source-ip", "Source IP", "Source IP address of the affected traffic"),
                                CommandParameter::ip("destination-ip", "Destination IP", "Destination IP address of the affected traffic"),
                                CommandParameter::port("port", "Destination Port", "Destination port number"),
                                CommandParameter::protocol("protocol", "Protocol"),
                                CommandParameter::zone("source-zone", "Source Zone", "Source security zone"),
                                CommandParameter::zone("destination-zone", "Destination Zone", "Destination security zone"),
                                CommandParameter::application("application", "Application").optional(),
                                CommandParameter::user("source-user", "Source User").optional(),
                                CommandParameter::url_category("category", "URL Category").optional(),
                            ],
                        ),
                    ],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::ManagementPlane, BucketType::SecurityPolicy],
            kb_articles: vec![],
            estimated_duration_seconds: 300,
            complexity: ScenarioComplexity::Medium,
        });

        // ENT-CHG-002: Content update impact
        self.add_scenario(Scenario {
            id: "ent-chg-002".into(),
            group_id: ScenarioGroupId::EntChangeInduced,
            name: "Content update causing traffic issues".into(),
            description: "Problems starting after content (App-ID, Threat) update - traffic may be identified differently.".into(),
            symptoms: vec![
                "New application name appearing in denied traffic logs".into(),
                "Traffic previously allowed now hitting different rule".into(),
                "Threat detection spike after update (possible false positives)".into(),
                "Application now identified specifically (was generic like ssl)".into(),
                "Application split into multiple new applications".into(),
            ],
            root_causes: vec![
                "App-ID signature change (traffic now identified differently)".into(),
                "New application added to database".into(),
                "Application merged or split".into(),
                "Threat signature false positive".into(),
                "URL recategorization".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Identify content update".into(),
                    description: "Check App-ID and Threat versions and when they were updated".into(),
                    bucket_type: BucketType::AppIdEngine,
                    commands: vec![
                        "show system info | match app".into(),
                        "show system info | match threat".into(),
                        "show jobs all".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Correlate timeline".into(),
                    description: "Compare content update time to when issues started".into(),
                    bucket_type: BucketType::ManagementPlane,
                    commands: vec![
                        "request content upgrade info".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Identify affected traffic".into(),
                    description: "Check for new application names in denied traffic and unexpected app identification".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show log traffic direction equal backward max-logs 100 action equal deny".into(),
                        "show application statistics".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Check for threat false positives".into(),
                    description: "Review threat detections for spike after update indicating possible false positives".into(),
                    bucket_type: BucketType::ThreatPrevention,
                    commands: vec![
                        "show log threat direction equal backward max-logs 100".into(),
                        "show threat statistics".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 5,
                    name: "Check application details".into(),
                    description: "Review details of new or changed applications".into(),
                    bucket_type: BucketType::AppIdEngine,
                    commands: vec![
                        "show application status".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![
                BucketType::AppIdEngine,
                BucketType::ManagementPlane,
                BucketType::FastLoop,
                BucketType::ThreatPrevention,
            ],
            kb_articles: vec![],
            estimated_duration_seconds: 300,
            complexity: ScenarioComplexity::Medium,
        });
    }

    // ═══════════════════════════════════════════════════════════════════════════════
    // Group 23: Failure Amplification & Cascades (5 scenarios)
    // ═══════════════════════════════════════════════════════════════════════════════

    fn load_ent_failure_amplification_scenarios(&mut self) {
        // ENT-FAIL-001: Cascading failure
        self.add_scenario(Scenario {
            id: "ent-fail-001".into(),
            group_id: ScenarioGroupId::EntFailureAmplification,
            name: "Cascading failure from single event".into(),
            description: "Initial failure causing multiple downstream failures.".into(),
            symptoms: vec![
                "Multiple services affected simultaneously".into(),
                "Progressive degradation over time".into(),
                "Rapid-fire alerts from multiple subsystems".into(),
                "First failure triggers chain of subsequent failures".into(),
                "Services fail in dependency order".into(),
            ],
            root_causes: vec![
                "Dependency chain failure propagation".into(),
                "Resource exhaustion spreading across subsystems".into(),
                "Control plane overload from recovery attempts".into(),
                "Insufficient isolation between failure domains".into(),
                "Missing circuit breakers in critical paths".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Establish failure timeline".into(),
                    description: "Review system logs to identify first event and progression".into(),
                    bucket_type: BucketType::ManagementPlane,
                    commands: vec![
                        "show log system direction equal backward max-logs 200".into(),
                        "show clock".into(),
                        "show system info".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Identify first symptom".into(),
                    description: "Find the initial failure that triggered the cascade".into(),
                    bucket_type: BucketType::ManagementPlane,
                    commands: vec![
                        "show log system direction equal backward max-logs 100 | match critical".into(),
                        "show log system direction equal backward max-logs 100 | match error".into(),
                        "show jobs all".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Check resource impact".into(),
                    description: "Assess resource exhaustion from cascading failures".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show running resource-monitor minute last 15".into(),
                        "show system resources".into(),
                        "show session info".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Check connectivity impact".into(),
                    description: "Identify which paths and services are affected".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show counter global filter delta yes | match drop".into(),
                        "show counter global filter severity drop delta yes".into(),
                        "show interface all".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 5,
                    name: "Quantify cascade damage".into(),
                    description: "Measure total impact of failure cascade".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show counter global filter severity warn delta yes".into(),
                        "show counter global filter packet-filter yes delta yes".into(),
                        "show session meter".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 6,
                    name: "Verify recovery path".into(),
                    description: "Check that recovery is possible and systems are stabilizing".into(),
                    bucket_type: BucketType::ManagementPlane,
                    commands: vec![
                        "show system state filter-pretty sys.s1.p*.mp-cpu".into(),
                        "show high-availability state".into(),
                        "show routing protocol bgp summary".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::ManagementPlane, BucketType::DataplaneDeepDive, BucketType::FastLoop],
            kb_articles: vec![],
            estimated_duration_seconds: 360,
            complexity: ScenarioComplexity::High,
        });

        // ENT-FAIL-002: Amplified retry storm
        self.add_scenario(Scenario {
            id: "ent-fail-002".into(),
            group_id: ScenarioGroupId::EntFailureAmplification,
            name: "Retry storm amplifying failure".into(),
            description: "Client retries amplifying initial failure.".into(),
            symptoms: vec![
                "CPS growing exponentially over time".into(),
                "Disproportionate sessions to single destination".into(),
                "TCP RST counter elevated from server rejections".into(),
                "Session metering activated".into(),
                "Multiple sources all hitting same destination".into(),
                "Short session lifespan with rapid create/destroy".into(),
            ],
            root_causes: vec![
                "Backend service failure causing client retries".into(),
                "Aggressive client retry policy without backoff".into(),
                "Timeout misconfiguration causing premature retries".into(),
                "Policy deny rule triggering futile retries".into(),
                "NAT exhaustion causing connection failures".into(),
                "SSL handshake failures triggering retries".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Quantify retry rate".into(),
                    description: "Measure session creation rate and detect CPS spike".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session info".into(),
                        "show session meter".into(),
                        "show counter global filter delta yes | match session_install|cps".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Identify retry target".into(),
                    description: "Find which destination is being hammered by retries".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session all filter count yes".into(),
                        "show session distribution".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Identify retry sources".into(),
                    description: "Determine which clients are generating retries".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session all".into(),
                        "show counter global filter delta yes | match tcp_rst|tcp_drop".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Identify original failure".into(),
                    description: "Find the root failure triggering the retry storm".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show counter global filter severity drop delta yes".into(),
                        "show counter global filter delta yes | match flow_policy_deny|session_discard".into(),
                        "show log traffic direction equal backward max-logs 100 action equal deny".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 5,
                    name: "Check resource impact".into(),
                    description: "Assess firewall resource consumption from retry processing".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        "show running resource-monitor ingress-backlogs".into(),
                        "show session packet-buffer-protection".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::FastLoop, BucketType::DataplaneDeepDive],
            kb_articles: vec![],
            estimated_duration_seconds: 360,
            complexity: ScenarioComplexity::High,
        });
    }

    // ═══════════════════════════════════════════════════════════════════════════════
    // Group 24: Diagnostic Constraints & Pitfalls (5 scenarios)
    // ═══════════════════════════════════════════════════════════════════════════════

    fn load_ent_diagnostic_constraints_scenarios(&mut self) {
        // ENT-DIAG-001: Counter interpretation
        self.add_scenario(Scenario {
            id: "ent-diag-001".into(),
            group_id: ScenarioGroupId::EntDiagnosticConstraints,
            name: "Counter misinterpretation".into(),
            description: "Counters being misread leading to incorrect conclusions.".into(),
            symptoms: vec![
                "Drop counters incrementing but no user-reported impact".into(),
                "High absolute counter values causing alarm".into(),
                "Treating expected drops as problems".into(),
                "Conflating cumulative values with current rates".into(),
                "Missing actual problems due to focus on wrong counters".into(),
                "False positive diagnosis from counter analysis".into(),
            ],
            root_causes: vec![
                "Policy deny drops misread as failures (they are expected)".into(),
                "Delta vs cumulative value confusion".into(),
                "Not correlating counter rates with traffic volume".into(),
                "Missing baseline for normal counter behavior".into(),
                "Ignoring severity context (info vs warn vs drop)".into(),
                "Not distinguishing expected drops from resource exhaustion".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Use delta mode for current state".into(),
                    description: "Always use delta yes for troubleshooting to see current activity not historical".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show counter global filter delta yes".into(),
                        "show counter global filter severity drop delta yes".into(),
                        "show counter global filter severity error delta yes".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Distinguish expected vs unexpected drops".into(),
                    description: "Separate policy-working drops from resource-exhaustion drops".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show counter global filter delta yes | match flow_policy_deny".into(),
                        "show counter global filter delta yes | match session_alloc_fail|pkt_alloc_fail".into(),
                        "show counter global filter delta yes | match sobuf_full|sobuf_drop".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Calculate rate vs traffic volume".into(),
                    description: "Compare drop rate to total traffic to assess actual impact percentage".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show session info".into(),
                        "show interface all".into(),
                        "show counter global filter delta yes | match flow_rcv".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Correlate with actual symptoms".into(),
                    description: "Verify counters correlate with user-reported problems".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        "show session meter".into(),
                        "show session packet-buffer-protection".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 5,
                    name: "Check critical resource counters".into(),
                    description: "These counters are always bad if incrementing (unlike policy drops)".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show counter global filter delta yes | match nat_no_pool|nat_port_exhaust".into(),
                        "show counter global filter delta yes | match log_drop".into(),
                        "show counter global filter delta yes | match ha_.*fail".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::FastLoop, BucketType::DataplaneDeepDive],
            kb_articles: vec![],
            estimated_duration_seconds: 300,
            complexity: ScenarioComplexity::Medium,
        });

        // ENT-DIAG-002: Debug output flooding
        self.add_scenario(Scenario {
            id: "ent-diag-002".into(),
            group_id: ScenarioGroupId::EntDiagnosticConstraints,
            name: "Debug output overwhelming analysis".into(),
            description: "Excessive debug output making diagnosis difficult.".into(),
            symptoms: vec![
                "Debug output too verbose to analyze".into(),
                "Key information lost in noise".into(),
                "Performance degradation during debug".into(),
                "Unfiltered packet capture running".into(),
                "CPU spike correlated with debug activity".into(),
                "Large capture buffer with too many packets".into(),
            ],
            root_causes: vec![
                "Packet capture without source/dest filters".into(),
                "All capture stages enabled unnecessarily".into(),
                "Debug left running after troubleshooting".into(),
                "No byte or packet count limits set".into(),
                "Using packet capture when counters would suffice".into(),
                "Multiple debug features enabled simultaneously".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Check current debug state".into(),
                    description: "Review active packet capture settings and status".into(),
                    bucket_type: BucketType::ManagementPlane,
                    commands: vec![
                        "debug dataplane packet-diag show setting".into(),
                        "debug dataplane packet-diag show capture".into(),
                        "debug dataplane packet-diag show filter".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Assess resource impact".into(),
                    description: "Check CPU and resource consumption from debug activity".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        "show system resources".into(),
                        "show running resource-monitor minute last 5".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Stop active capture if impacting".into(),
                    description: "Disable capture to stop performance impact".into(),
                    bucket_type: BucketType::ManagementPlane,
                    commands: vec![
                        "debug dataplane packet-diag set capture off".into(),
                        "debug dataplane packet-diag show setting".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Clear all debug settings".into(),
                    description: "Clean up all debug configuration to restore normal operation".into(),
                    bucket_type: BucketType::ManagementPlane,
                    commands: vec![
                        "debug dataplane packet-diag clear all".into(),
                        "debug dataplane packet-diag show setting".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 5,
                    name: "Verify resource recovery".into(),
                    description: "Confirm CPU and resources return to normal after debug cleanup".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                        "show system resources".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::ManagementPlane, BucketType::DataplaneDeepDive],
            kb_articles: vec![],
            estimated_duration_seconds: 240,
            complexity: ScenarioComplexity::Medium,
        });

        // ENT-DIAG-003: Timing-sensitive issues
        self.add_scenario(Scenario {
            id: "ent-diag-003".into(),
            group_id: ScenarioGroupId::EntDiagnosticConstraints,
            name: "Timing-dependent issue diagnosis".into(),
            description: "Issue only occurs at specific times making capture difficult.".into(),
            symptoms: vec![
                "Issue correlates with scheduled job completion time".into(),
                "Resource history shows spikes at consistent times".into(),
                "Problem disappears during investigation (Heisenbug)".into(),
                "Issue occurs during specific traffic patterns".into(),
                "Problem self-resolves without intervention".into(),
            ],
            root_causes: vec![
                "Content update causing temporary resource pressure".into(),
                "Scheduled commit triggering policy re-evaluation".into(),
                "Peak traffic load during business hours".into(),
                "External system batch jobs generating traffic".into(),
                "Backup or log export operations".into(),
                "Maintenance window overlap with traffic".into(),
            ],
            diagnostic_steps: vec![
                ScenarioStep {
                    order: 1,
                    name: "Document timing pattern".into(),
                    description: "Establish when issues occur and current system time".into(),
                    bucket_type: BucketType::ManagementPlane,
                    commands: vec![
                        "show clock".into(),
                        "show log system direction equal backward max-logs 200".into(),
                        "show jobs all".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 2,
                    name: "Review scheduled operations".into(),
                    description: "Check scheduled tasks that may correlate with issue timing".into(),
                    bucket_type: BucketType::ManagementPlane,
                    commands: vec![
                        "show jobs all | match Content".into(),
                        "show jobs all | match Commit".into(),
                        "show config running | match schedule".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 3,
                    name: "Analyze resource history".into(),
                    description: "Review historical resource data to identify patterns matching issue timing".into(),
                    bucket_type: BucketType::DataplaneDeepDive,
                    commands: vec![
                        "show running resource-monitor minute last 60".into(),
                        "show running resource-monitor hour last 24".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 4,
                    name: "Correlate with system events".into(),
                    description: "Match system events to reported issue timing".into(),
                    bucket_type: BucketType::ManagementPlane,
                    commands: vec![
                        "show high-availability transitions".into(),
                        "show system info | match app".into(),
                        "show system info | match content".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
                ScenarioStep {
                    order: 5,
                    name: "Capture current state for baseline".into(),
                    description: "Document current state to compare when issue recurs".into(),
                    bucket_type: BucketType::FastLoop,
                    commands: vec![
                        "show counter global filter severity drop delta yes".into(),
                        "show session info".into(),
                        "show running resource-monitor dataplane-cpu-saturation".into(),
                    ],
                    scenario_commands: vec![],
                    timeout_seconds: 60,
                },
            ],
            required_buckets: vec![BucketType::ManagementPlane, BucketType::DataplaneDeepDive, BucketType::FastLoop],
            kb_articles: vec![],
            estimated_duration_seconds: 330,
            complexity: ScenarioComplexity::High,
        });
    }

    // ═══════════════════════════════════════════════════════════════════════════════
    // Public API
    // ═══════════════════════════════════════════════════════════════════════════════

    /// Get all group summaries
    pub fn get_groups(&self) -> Vec<ScenarioGroupSummary> {
        ScenarioGroupId::all().iter().map(|group_id| {
            let scenario_count = self.groups.get(group_id).map(|v| v.len()).unwrap_or(0);
            ScenarioGroupSummary {
                id: *group_id,
                name: group_id.name().to_string(),
                description: group_id.description().to_string(),
                icon: group_id.icon().to_string(),
                color: group_id.color().to_string(),
                scenario_count,
            }
        }).collect()
    }

    /// Get scenarios for a group
    pub fn get_group_scenarios(&self, group_id: &ScenarioGroupId) -> Vec<ScenarioSummary> {
        self.groups.get(group_id)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.scenarios.get(id))
                    .map(|s| ScenarioSummary {
                        id: s.id.clone(),
                        group_id: s.group_id,
                        name: s.name.clone(),
                        description: s.description.clone(),
                        complexity: s.complexity,
                        estimated_duration_seconds: s.estimated_duration_seconds,
                        symptom_count: s.symptoms.len(),
                        step_count: s.diagnostic_steps.len(),
                    })
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Get a scenario by ID
    pub fn get_scenario(&self, scenario_id: &str) -> Option<&Scenario> {
        self.scenarios.get(scenario_id)
    }

    /// Search scenarios
    pub fn search_scenarios(&self, query: &str) -> Vec<ScenarioSummary> {
        let query_lower = query.to_lowercase();
        self.scenarios.values()
            .filter(|s| {
                s.name.to_lowercase().contains(&query_lower) ||
                s.description.to_lowercase().contains(&query_lower) ||
                s.symptoms.iter().any(|sym| sym.to_lowercase().contains(&query_lower))
            })
            .map(|s| ScenarioSummary {
                id: s.id.clone(),
                group_id: s.group_id,
                name: s.name.clone(),
                description: s.description.clone(),
                complexity: s.complexity,
                estimated_duration_seconds: s.estimated_duration_seconds,
                symptom_count: s.symptoms.len(),
                step_count: s.diagnostic_steps.len(),
            })
            .collect()
    }

    /// Get total scenario count
    pub fn total_scenarios(&self) -> usize {
        self.scenarios.len()
    }
}

impl Default for ScenarioEngine {
    fn default() -> Self {
        Self::new()
    }
}

