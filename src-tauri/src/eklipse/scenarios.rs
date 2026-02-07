//! EKLIPSE Scenario Definitions
//!
//! Pre-defined monitoring scenarios that configure dashboard layout,
//! polling intervals, and metric focus areas.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use super::types::*;

// ═══════════════════════════════════════════════════════════════════════════════
// SCENARIO DEFINITIONS
// ═══════════════════════════════════════════════════════════════════════════════

/// Full scenario configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScenarioConfig {
    /// Scenario identifier
    pub id: ScenarioId,
    /// Human-readable name
    pub name: String,
    /// Description
    pub description: String,
    /// Category for grouping
    pub category: ScenarioCategory,
    /// Dashboard layout
    pub layout: DashboardLayout,
    /// Metric categories to focus on
    pub focus_metrics: Vec<MetricCategory>,
    /// Chart series configuration
    pub charts: Vec<ChartSeries>,
    /// Alert threshold overrides
    pub thresholds: HashMap<String, ThresholdConfig>,
    /// Polling profile (affects intervals)
    pub polling_profile: PollingProfileType,
    /// SSH commands to enable
    pub ssh_commands: Vec<String>,
    /// Tags for filtering
    pub tags: Vec<String>,
}

/// Scenario categories
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScenarioCategory {
    Emergency,
    Investigation,
    Operations,
    Compliance,
    Custom,
}

impl std::fmt::Display for ScenarioCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ScenarioCategory::Emergency => write!(f, "Emergency"),
            ScenarioCategory::Investigation => write!(f, "Investigation"),
            ScenarioCategory::Operations => write!(f, "Operations"),
            ScenarioCategory::Compliance => write!(f, "Compliance"),
            ScenarioCategory::Custom => write!(f, "Custom"),
        }
    }
}

/// Polling profile types
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PollingProfileType {
    /// Fast polling (15s fast, 60s medium, 180s slow)
    Fast,
    /// Standard polling (30s fast, 300s medium, 900s slow)
    Standard,
    /// Slow polling (60s fast, 600s medium, 1800s slow)
    Slow,
    /// Custom (user-defined)
    Custom,
}

impl PollingProfileType {
    /// Get polling intervals for this profile type
    pub fn intervals(&self) -> (u64, u64, u64) {
        match self {
            PollingProfileType::Fast => (15, 60, 180),
            PollingProfileType::Standard => (30, 300, 900),
            PollingProfileType::Slow => (60, 600, 1800),
            PollingProfileType::Custom => (30, 300, 900), // Default to standard
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// BUILT-IN SCENARIOS
// ═══════════════════════════════════════════════════════════════════════════════

/// Get all built-in scenarios
pub fn builtin_scenarios() -> Vec<ScenarioConfig> {
    vec![
        // Overview
        ScenarioConfig {
            id: ScenarioId::Overview,
            name: "Overview".into(),
            description: "General system health and key metrics at a glance".into(),
            category: ScenarioCategory::Operations,
            layout: DashboardLayout {
                primary_tiles: vec![
                    "cpu".into(),
                    "memory".into(),
                    "sessions".into(),
                    "throughput".into(),
                ],
                secondary_tiles: vec![
                    "ha_state".into(),
                    "drops".into(),
                    "threats".into(),
                    "gp_users".into(),
                ],
                hidden_tiles: Vec::new(),
                enlarged_tiles: Vec::new(),
            },
            focus_metrics: vec![
                MetricCategory::Cpu,
                MetricCategory::Memory,
                MetricCategory::Sessions,
                MetricCategory::Throughput,
            ],
            charts: vec![
                ChartSeries {
                    metric_key: "cpu.dataplane".into(),
                    label: "DP CPU".into(),
                    color: "#00ff88".into(),
                    y_axis: "percent".into(),
                    enabled: true,
                },
                ChartSeries {
                    metric_key: "sessions.utilization".into(),
                    label: "Sessions".into(),
                    color: "#00c8ff".into(),
                    y_axis: "percent".into(),
                    enabled: true,
                },
            ],
            thresholds: HashMap::new(),
            polling_profile: PollingProfileType::Standard,
            ssh_commands: vec![
                "show system resources".into(),
                "show session info".into(),
            ],
            tags: vec!["general".into(), "dashboard".into()],
        },

        // Packet Buffer Crisis
        ScenarioConfig {
            id: ScenarioId::PacketBufferCrisis,
            name: "Packet Buffer Crisis".into(),
            description: "Focus on PBP monitoring, buffer usage, and drop counters".into(),
            category: ScenarioCategory::Emergency,
            layout: DashboardLayout {
                primary_tiles: vec![
                    "packet_buffer".into(),
                    "drops".into(),
                    "cpu".into(),
                    "sessions".into(),
                ],
                secondary_tiles: vec![
                    "throughput".into(),
                    "memory".into(),
                ],
                hidden_tiles: vec![
                    "gp_users".into(),
                    "certificates".into(),
                ],
                enlarged_tiles: vec!["packet_buffer".into()],
            },
            focus_metrics: vec![
                MetricCategory::Buffers,
                MetricCategory::Drops,
                MetricCategory::Cpu,
                MetricCategory::Sessions,
            ],
            charts: vec![
                ChartSeries {
                    metric_key: "packet_buffer.usage".into(),
                    label: "Buffer Usage".into(),
                    color: "#ff3366".into(),
                    y_axis: "percent".into(),
                    enabled: true,
                },
                ChartSeries {
                    metric_key: "drops.flow_rc".into(),
                    label: "Flow Drops".into(),
                    color: "#ff8800".into(),
                    y_axis: "count".into(),
                    enabled: true,
                },
            ],
            thresholds: {
                let mut t = HashMap::new();
                t.insert("packet_buffer.usage".into(), ThresholdConfig {
                    warning: Some(40.0),
                    critical: Some(60.0),
                    emergency: Some(80.0),
                    rate_of_change_threshold: Some(5.0),
                    baseline_deviation_sigma: None,
                });
                t
            },
            polling_profile: PollingProfileType::Fast,
            ssh_commands: vec![
                "show running resource-monitor ingress-backlogs".into(),
                "show counter global filter severity drop".into(),
                "show session info".into(),
                "show system resources".into(),
            ],
            tags: vec!["emergency".into(), "pbp".into(), "drops".into()],
        },

        // Session Capacity
        ScenarioConfig {
            id: ScenarioId::SessionCapacity,
            name: "Session Capacity".into(),
            description: "Monitor session table utilization and connection rates".into(),
            category: ScenarioCategory::Emergency,
            layout: DashboardLayout {
                primary_tiles: vec![
                    "sessions".into(),
                    "session_rate".into(),
                    "cpu".into(),
                    "memory".into(),
                ],
                secondary_tiles: vec![
                    "throughput".into(),
                    "drops".into(),
                ],
                hidden_tiles: Vec::new(),
                enlarged_tiles: vec!["sessions".into()],
            },
            focus_metrics: vec![
                MetricCategory::Sessions,
                MetricCategory::Cpu,
                MetricCategory::Memory,
            ],
            charts: vec![
                ChartSeries {
                    metric_key: "sessions.utilization".into(),
                    label: "Session Util".into(),
                    color: "#ff8800".into(),
                    y_axis: "percent".into(),
                    enabled: true,
                },
                ChartSeries {
                    metric_key: "sessions.setup_rate".into(),
                    label: "Setup Rate".into(),
                    color: "#00c8ff".into(),
                    y_axis: "rate".into(),
                    enabled: true,
                },
            ],
            thresholds: {
                let mut t = HashMap::new();
                t.insert("sessions.utilization".into(), ThresholdConfig {
                    warning: Some(60.0),
                    critical: Some(80.0),
                    emergency: Some(90.0),
                    rate_of_change_threshold: Some(2.0),
                    baseline_deviation_sigma: None,
                });
                t
            },
            polling_profile: PollingProfileType::Fast,
            ssh_commands: vec![
                "show session info".into(),
                "show session all".into(),
                "show system resources".into(),
            ],
            tags: vec!["emergency".into(), "capacity".into(), "sessions".into()],
        },

        // HA Health
        ScenarioConfig {
            id: ScenarioId::HaHealth,
            name: "HA Health".into(),
            description: "High availability state, sync status, and peer monitoring".into(),
            category: ScenarioCategory::Emergency,
            layout: DashboardLayout {
                primary_tiles: vec![
                    "ha_state".into(),
                    "ha_sync".into(),
                    "ha_peer".into(),
                    "cpu".into(),
                ],
                secondary_tiles: vec![
                    "memory".into(),
                    "sessions".into(),
                ],
                hidden_tiles: Vec::new(),
                enlarged_tiles: vec!["ha_state".into()],
            },
            focus_metrics: vec![
                MetricCategory::Ha,
                MetricCategory::Cpu,
                MetricCategory::Memory,
            ],
            charts: vec![
                ChartSeries {
                    metric_key: "ha.sync_lag".into(),
                    label: "Sync Lag".into(),
                    color: "#00c8ff".into(),
                    y_axis: "seconds".into(),
                    enabled: true,
                },
                ChartSeries {
                    metric_key: "ha.heartbeat_latency".into(),
                    label: "Heartbeat".into(),
                    color: "#a855f7".into(),
                    y_axis: "ms".into(),
                    enabled: true,
                },
            ],
            thresholds: HashMap::new(),
            polling_profile: PollingProfileType::Fast,
            ssh_commands: vec![
                "show high-availability state".into(),
                "show high-availability all".into(),
                "show high-availability state-synchronization".into(),
            ],
            tags: vec!["emergency".into(), "ha".into(), "redundancy".into()],
        },

        // Threat Investigation
        ScenarioConfig {
            id: ScenarioId::ThreatInvestigation,
            name: "Threat Investigation".into(),
            description: "Security events, threat logs, and attack indicators".into(),
            category: ScenarioCategory::Investigation,
            layout: DashboardLayout {
                primary_tiles: vec![
                    "threats".into(),
                    "drops".into(),
                    "cpu".into(),
                    "sessions".into(),
                ],
                secondary_tiles: vec![
                    "throughput".into(),
                    "memory".into(),
                ],
                hidden_tiles: Vec::new(),
                enlarged_tiles: vec!["threats".into()],
            },
            focus_metrics: vec![
                MetricCategory::Threats,
                MetricCategory::Drops,
                MetricCategory::Sessions,
            ],
            charts: vec![
                ChartSeries {
                    metric_key: "threats.rate".into(),
                    label: "Threat Rate".into(),
                    color: "#ff3366".into(),
                    y_axis: "rate".into(),
                    enabled: true,
                },
                ChartSeries {
                    metric_key: "threats.blocked".into(),
                    label: "Blocked".into(),
                    color: "#00ff88".into(),
                    y_axis: "count".into(),
                    enabled: true,
                },
            ],
            thresholds: HashMap::new(),
            polling_profile: PollingProfileType::Fast,
            ssh_commands: vec![
                "show threat statistics".into(),
                "show counter global filter severity drop".into(),
                "show zone-protection summary".into(),
            ],
            tags: vec!["security".into(), "threats".into(), "investigation".into()],
        },

        // Interface Diagnostics
        ScenarioConfig {
            id: ScenarioId::InterfaceDiagnostics,
            name: "Interface Diagnostics".into(),
            description: "Network interface status, errors, and utilization".into(),
            category: ScenarioCategory::Investigation,
            layout: DashboardLayout {
                primary_tiles: vec![
                    "interfaces".into(),
                    "throughput".into(),
                    "errors".into(),
                    "cpu".into(),
                ],
                secondary_tiles: vec![
                    "sessions".into(),
                    "drops".into(),
                ],
                hidden_tiles: Vec::new(),
                enlarged_tiles: vec!["interfaces".into()],
            },
            focus_metrics: vec![
                MetricCategory::Interfaces,
                MetricCategory::Throughput,
                MetricCategory::Drops,
            ],
            charts: vec![
                ChartSeries {
                    metric_key: "interface.utilization".into(),
                    label: "IF Util".into(),
                    color: "#14b8a6".into(),
                    y_axis: "percent".into(),
                    enabled: true,
                },
                ChartSeries {
                    metric_key: "interface.errors".into(),
                    label: "Errors".into(),
                    color: "#ff3366".into(),
                    y_axis: "count".into(),
                    enabled: true,
                },
            ],
            thresholds: HashMap::new(),
            polling_profile: PollingProfileType::Standard,
            ssh_commands: vec![
                "show interface all".into(),
                "show interface hardware".into(),
            ],
            tags: vec!["network".into(), "interfaces".into(), "diagnostics".into()],
        },

        // GlobalProtect
        ScenarioConfig {
            id: ScenarioId::GlobalProtect,
            name: "GlobalProtect".into(),
            description: "VPN gateway load, user connections, and tunnel status".into(),
            category: ScenarioCategory::Operations,
            layout: DashboardLayout {
                primary_tiles: vec![
                    "gp_users".into(),
                    "gp_tunnels".into(),
                    "cpu".into(),
                    "memory".into(),
                ],
                secondary_tiles: vec![
                    "sessions".into(),
                    "throughput".into(),
                ],
                hidden_tiles: Vec::new(),
                enlarged_tiles: vec!["gp_users".into()],
            },
            focus_metrics: vec![
                MetricCategory::GlobalProtect,
                MetricCategory::Cpu,
                MetricCategory::Memory,
            ],
            charts: vec![
                ChartSeries {
                    metric_key: "globalprotect.users".into(),
                    label: "GP Users".into(),
                    color: "#f59e0b".into(),
                    y_axis: "count".into(),
                    enabled: true,
                },
                ChartSeries {
                    metric_key: "globalprotect.auth_rate".into(),
                    label: "Auth Rate".into(),
                    color: "#00c8ff".into(),
                    y_axis: "rate".into(),
                    enabled: true,
                },
            ],
            thresholds: HashMap::new(),
            polling_profile: PollingProfileType::Standard,
            ssh_commands: vec![
                "show global-protect-gateway current-user".into(),
                "show global-protect-gateway statistics".into(),
            ],
            tags: vec!["vpn".into(), "globalprotect".into(), "remote".into()],
        },

        // Performance Baseline
        ScenarioConfig {
            id: ScenarioId::PerformanceBaseline,
            name: "Performance Baseline".into(),
            description: "Establish normal operating baselines for comparison".into(),
            category: ScenarioCategory::Operations,
            layout: DashboardLayout {
                primary_tiles: vec![
                    "cpu".into(),
                    "memory".into(),
                    "sessions".into(),
                    "throughput".into(),
                ],
                secondary_tiles: vec![
                    "drops".into(),
                    "ha_state".into(),
                ],
                hidden_tiles: Vec::new(),
                enlarged_tiles: Vec::new(),
            },
            focus_metrics: vec![
                MetricCategory::Cpu,
                MetricCategory::Memory,
                MetricCategory::Sessions,
                MetricCategory::Throughput,
            ],
            charts: vec![
                ChartSeries {
                    metric_key: "cpu.dataplane".into(),
                    label: "DP CPU".into(),
                    color: "#6366f1".into(),
                    y_axis: "percent".into(),
                    enabled: true,
                },
                ChartSeries {
                    metric_key: "cpu.management".into(),
                    label: "MP CPU".into(),
                    color: "#a855f7".into(),
                    y_axis: "percent".into(),
                    enabled: true,
                },
                ChartSeries {
                    metric_key: "memory.dataplane".into(),
                    label: "DP Memory".into(),
                    color: "#14b8a6".into(),
                    y_axis: "percent".into(),
                    enabled: true,
                },
            ],
            thresholds: HashMap::new(),
            polling_profile: PollingProfileType::Slow,
            ssh_commands: vec![
                "show system resources".into(),
                "show session info".into(),
                "show interface all".into(),
            ],
            tags: vec!["baseline".into(), "trending".into(), "capacity".into()],
        },

        // Routing Stability
        ScenarioConfig {
            id: ScenarioId::RoutingStability,
            name: "Routing Stability".into(),
            description: "BGP/OSPF peer status and route table changes".into(),
            category: ScenarioCategory::Investigation,
            layout: DashboardLayout {
                primary_tiles: vec![
                    "routing".into(),
                    "bgp_peers".into(),
                    "cpu".into(),
                    "memory".into(),
                ],
                secondary_tiles: vec![
                    "interfaces".into(),
                    "drops".into(),
                ],
                hidden_tiles: Vec::new(),
                enlarged_tiles: vec!["routing".into()],
            },
            focus_metrics: vec![
                MetricCategory::Routing,
                MetricCategory::Interfaces,
                MetricCategory::Cpu,
            ],
            charts: vec![
                ChartSeries {
                    metric_key: "routing.total_routes".into(),
                    label: "Routes".into(),
                    color: "#ec4899".into(),
                    y_axis: "count".into(),
                    enabled: true,
                },
                ChartSeries {
                    metric_key: "routing.changes".into(),
                    label: "Changes".into(),
                    color: "#f59e0b".into(),
                    y_axis: "count".into(),
                    enabled: true,
                },
            ],
            thresholds: HashMap::new(),
            polling_profile: PollingProfileType::Standard,
            ssh_commands: vec![
                "show routing summary".into(),
                "show routing protocol bgp summary".into(),
                "show routing protocol ospf neighbor".into(),
            ],
            tags: vec!["routing".into(), "bgp".into(), "network".into()],
        },

        // Compliance Audit
        ScenarioConfig {
            id: ScenarioId::ComplianceAudit,
            name: "Compliance Audit".into(),
            description: "Configuration compliance and security posture".into(),
            category: ScenarioCategory::Compliance,
            layout: DashboardLayout {
                primary_tiles: vec![
                    "certificates".into(),
                    "licenses".into(),
                    "config".into(),
                    "uptime".into(),
                ],
                secondary_tiles: vec![
                    "cpu".into(),
                    "memory".into(),
                ],
                hidden_tiles: Vec::new(),
                enlarged_tiles: Vec::new(),
            },
            focus_metrics: vec![
                MetricCategory::Certificates,
                MetricCategory::System,
            ],
            charts: Vec::new(),
            thresholds: HashMap::new(),
            polling_profile: PollingProfileType::Slow,
            ssh_commands: vec![
                "show system info".into(),
                "show config running".into(),
                "request license info".into(),
            ],
            tags: vec!["compliance".into(), "audit".into(), "security".into()],
        },

        // Custom (placeholder)
        ScenarioConfig {
            id: ScenarioId::Custom,
            name: "Custom".into(),
            description: "Configure your own metric focus and polling rates".into(),
            category: ScenarioCategory::Custom,
            layout: DashboardLayout::default(),
            focus_metrics: Vec::new(),
            charts: Vec::new(),
            thresholds: HashMap::new(),
            polling_profile: PollingProfileType::Standard,
            ssh_commands: Vec::new(),
            tags: vec!["custom".into()],
        },
    ]
}

/// Get a scenario by ID
pub fn get_scenario(id: ScenarioId) -> Option<ScenarioConfig> {
    builtin_scenarios().into_iter().find(|s| s.id == id)
}

/// Get scenarios by category
pub fn get_scenarios_by_category(category: ScenarioCategory) -> Vec<ScenarioConfig> {
    builtin_scenarios()
        .into_iter()
        .filter(|s| s.category == category)
        .collect()
}

/// Get scenario summary (for listing)
#[derive(Debug, Clone, Serialize)]
pub struct ScenarioSummary {
    pub id: ScenarioId,
    pub name: String,
    pub description: String,
    pub category: String,
    pub polling_profile: PollingProfileType,
    pub tags: Vec<String>,
}

/// Get all scenario summaries
pub fn get_scenario_summaries() -> Vec<ScenarioSummary> {
    builtin_scenarios()
        .into_iter()
        .map(|s| ScenarioSummary {
            id: s.id,
            name: s.name,
            description: s.description,
            category: s.category.to_string(),
            polling_profile: s.polling_profile,
            tags: s.tags,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_builtin_scenarios() {
        let scenarios = builtin_scenarios();
        assert!(!scenarios.is_empty());
        assert!(scenarios.iter().any(|s| s.id == ScenarioId::Overview));
        assert!(scenarios.iter().any(|s| s.id == ScenarioId::PacketBufferCrisis));
    }

    #[test]
    fn test_get_scenario() {
        let scenario = get_scenario(ScenarioId::HaHealth);
        assert!(scenario.is_some());
        assert_eq!(scenario.unwrap().name, "HA Health");
    }

    #[test]
    fn test_polling_intervals() {
        assert_eq!(PollingProfileType::Fast.intervals(), (15, 60, 180));
        assert_eq!(PollingProfileType::Standard.intervals(), (30, 300, 900));
    }
}
