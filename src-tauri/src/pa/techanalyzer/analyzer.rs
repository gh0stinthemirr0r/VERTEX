// ═══════════════════════════════════════════════════════════════════════════════
// Tech Analyzer Analyzer - Analysis Rules, Findings Detection & Scoring
// ═══════════════════════════════════════════════════════════════════════════════

use chrono::Utc;
use std::collections::HashMap;

use super::models::*;
use super::cli_parser::CliParsedData;

/// Performance thresholds for analysis
#[derive(Debug, Clone)]
pub struct PerformanceThresholds {
    pub cpu_warning: f64,
    pub cpu_critical: f64,
    pub memory_warning: f64,
    pub memory_critical: f64,
    pub session_util_warning: f64,
    pub session_util_critical: f64,
    pub buffer_warning: f64,
    pub buffer_critical: f64,
    pub cert_warning_days: i32,
    pub cert_critical_days: i32,
}

impl Default for PerformanceThresholds {
    fn default() -> Self {
        Self {
            cpu_warning: 70.0,
            cpu_critical: 90.0,
            memory_warning: 75.0,
            memory_critical: 90.0,
            session_util_warning: 70.0,
            session_util_critical: 85.0,
            buffer_warning: 50.0,
            buffer_critical: 80.0,
            cert_warning_days: 30,
            cert_critical_days: 7,
        }
    }
}

/// Tech File Analyzer - Rule-based analysis engine
pub struct TechFileAnalyzer {
    thresholds: PerformanceThresholds,
}

impl TechFileAnalyzer {
    pub fn new() -> Self {
        Self {
            thresholds: PerformanceThresholds::default(),
        }
    }

    pub fn with_thresholds(mut self, thresholds: PerformanceThresholds) -> Self {
        self.thresholds = thresholds;
        self
    }

    /// Helper to create a TechFinding with all required fields
    fn create_finding(
        &self,
        rule_id: Option<&str>,
        category: AnalysisCategory,
        severity: Severity,
        finding_type: FindingType,
        title: String,
        description: String,
        evidence: Option<String>,
        recommendation: Option<String>,
        affected_objects: Vec<String>,
        remediation_effort: Option<String>,
    ) -> TechFinding {
        let id = if let Some(rid) = rule_id {
            format!("{}-{}", rid, uuid::Uuid::new_v4().to_string()[..8].to_string())
        } else {
            uuid::Uuid::new_v4().to_string()
        };
        TechFinding {
            id,
            timestamp: Utc::now(),
            category,
            severity,
            finding_type,
            title,
            description,
            evidence,
            source_file: None,
            recommendation,
            kb_articles: vec![],
            impact: None,
            rule_id: rule_id.map(|s| s.to_string()),
            affected_objects,
            remediation_effort,
            detected_at: Utc::now(),
        }
    }

    /// Run complete analysis on parsed data
    pub fn analyze(&self, data: &ParsedTechData) -> Vec<TechFinding> {
        let mut findings = Vec::new();

        // Analyze security policies
        findings.extend(self.analyze_security_policies(&data.security_policies));

        // Analyze certificates
        findings.extend(self.analyze_certificates(&data.certificates));

        // Analyze resource metrics
        if let Some(ref metrics) = data.resource_metrics {
            findings.extend(self.analyze_resources(metrics));
        }

        // Analyze log entries for patterns
        findings.extend(self.analyze_logs(&data.log_entries));

        // Analyze HA state
        if let Some(ref ha) = data.ha_state {
            findings.extend(self.analyze_ha_state(ha));
        }

        // Analyze VPN tunnels
        findings.extend(self.analyze_vpn_tunnels(&data.vpn_tunnels));

        // Analyze content versions
        if let Some(ref versions) = data.content_versions {
            findings.extend(self.analyze_content_versions(versions));
        }

        // Analyze interfaces
        findings.extend(self.analyze_interfaces(&data.interfaces));

        // Analyze zones
        findings.extend(self.analyze_zones(&data.zones));

        findings
    }

    /// Run comprehensive analysis with CLI data (the deep analysis)
    pub fn analyze_with_cli(&self, data: &ParsedTechData, cli: &CliParsedData) -> Vec<TechFinding> {
        let mut findings = Vec::new();

        // Run base analysis
        findings.extend(self.analyze(data));

        // ═══════════════════════════════════════════════════════════════════════════
        // SYSTEM HEALTH ANALYSIS
        // ═══════════════════════════════════════════════════════════════════════════

        // Uptime analysis
        if cli.system_info.uptime_days > 180 {
            findings.push(self.create_finding(
                Some("SYS001"),
                AnalysisCategory::SystemConfiguration,
                Severity::Low,
                FindingType::SuboptimalConfiguration,
                "Extended Uptime - Consider Scheduled Maintenance".to_string(),
                format!(
                    "The firewall has been running for {} days without a reboot. While stability is good, \
                    extended uptime may indicate missed software updates, security patches, or memory leak \
                    accumulation. Consider scheduling maintenance during a change window.",
                    cli.system_info.uptime_days
                ),
                Some(format!("Uptime: {} days", cli.system_info.uptime_days)),
                Some(
                    "Schedule a maintenance window to apply pending updates and clear potential memory fragmentation. \
                    Review release notes for any critical fixes in newer PAN-OS versions.".to_string()
                ),
                vec![format!("System uptime: {}", cli.system_info.uptime)],
                Some("Medium".to_string()),
            ));
        }

        // ═══════════════════════════════════════════════════════════════════════════
        // CPU & RESOURCE ANALYSIS
        // ═══════════════════════════════════════════════════════════════════════════

        if cli.resource_metrics.cpu_avg_percent > self.thresholds.cpu_warning {
            let severity = if cli.resource_metrics.cpu_avg_percent > self.thresholds.cpu_critical {
                Severity::Critical
            } else {
                Severity::High
            };

            findings.push(self.create_finding(
                Some("PERF001"),
                AnalysisCategory::PerformanceMonitoring,
                severity,
                FindingType::HighCpuUtilization,
                "High CPU Utilization Detected".to_string(),
                format!(
                    "Average CPU utilization is {:.1}% with peaks reaching {:.1}%. This level of sustained \
                    CPU usage indicates the firewall is under significant load. High CPU can cause packet \
                    drops, increased latency, and degraded throughput. Common causes include: excessive \
                    App-ID processing, SSL decryption overhead, complex security policy evaluation, or \
                    threat prevention deep packet inspection.",
                    cli.resource_metrics.cpu_avg_percent,
                    cli.resource_metrics.cpu_max_percent
                ),
                Some(format!("CPU Avg: {:.1}%, Max: {:.1}%",
                    cli.resource_metrics.cpu_avg_percent, cli.resource_metrics.cpu_max_percent)),
                Some(
                    "1. Review App-ID usage and consider hardware upgrades if traffic growth is expected\n\
                    2. Optimize SSL decryption scope - exclude trusted internal traffic\n\
                    3. Review security policy ordering - most-matched rules should be near the top\n\
                    4. Check for excessive logging or reporting load\n\
                    5. Consider policy-based forwarding to offload non-critical traffic".to_string()
                ),
                vec!["All dataplane cores".to_string()],
                Some("High".to_string()),
            ));
        }

        // Session utilization
        if cli.resource_metrics.session_util_avg > self.thresholds.session_util_warning {
            findings.push(self.create_finding(
                Some("PERF002"),
                AnalysisCategory::PerformanceMonitoring,
                if cli.resource_metrics.session_util_avg > self.thresholds.session_util_critical {
                    Severity::Critical
                } else {
                    Severity::High
                },
                FindingType::SessionTablePressure,
                "High Session Table Utilization".to_string(),
                format!(
                    "Session table utilization is averaging {:.1}% with peaks at {:.1}%. The firewall \
                    is approaching its session capacity limits. When session limits are reached, new \
                    connections will be dropped, causing application failures and user complaints.",
                    cli.resource_metrics.session_util_avg,
                    cli.resource_metrics.session_util_max
                ),
                Some(format!("Session util: {:.1}% avg, {:.1}% max",
                    cli.resource_metrics.session_util_avg, cli.resource_metrics.session_util_max)),
                Some(
                    "1. Review session timeout values - reduce idle timeouts for less critical applications\n\
                    2. Identify high-session applications using 'show session all' and optimize accordingly\n\
                    3. Implement QoS to prioritize critical traffic\n\
                    4. Consider upgrading to higher-capacity hardware".to_string()
                ),
                vec!["Session table".to_string()],
                Some("Medium".to_string()),
            ));
        }

        // Packet buffer analysis
        if cli.resource_metrics.packet_buffer_max > self.thresholds.buffer_warning {
            findings.push(self.create_finding(
                Some("PERF003"),
                AnalysisCategory::PerformanceMonitoring,
                Severity::Medium,
                FindingType::PacketBufferPressure,
                "Packet Buffer Utilization Spikes".to_string(),
                format!(
                    "Packet buffer utilization peaked at {:.1}%. While bursts are normal, sustained high \
                    buffer usage can indicate microbursts or traffic patterns that exceed the firewall's \
                    ability to process packets in real-time, leading to drops.",
                    cli.resource_metrics.packet_buffer_max
                ),
                Some(format!("Packet buffer max: {:.1}%", cli.resource_metrics.packet_buffer_max)),
                Some(
                    "1. Monitor for persistent buffer utilization patterns\n\
                    2. Review interface speeds and QoS configuration\n\
                    3. Consider implementing traffic shaping for bursty applications".to_string()
                ),
                vec!["Dataplane packet buffers".to_string()],
                Some("Low".to_string()),
            ));
        }

        // ═══════════════════════════════════════════════════════════════════════════
        // HIGH AVAILABILITY ANALYSIS
        // ═══════════════════════════════════════════════════════════════════════════

        if cli.ha_status.enabled {
            // Check sync status
            if !cli.ha_status.config_synced {
                findings.push(self.create_finding(
                    Some("HA001"),
                    AnalysisCategory::HaStatus,
                    Severity::Critical,
                    FindingType::HaSyncFailure,
                    "HA Configuration Out of Sync".to_string(),
                    "The HA pair has configuration synchronization issues. This means failover \
                        would result in different policy behavior between active and passive units, potentially \
                        causing security gaps or connectivity issues.".to_string(),
                    Some("Configuration synchronization: NOT synchronized".to_string()),
                    Some(
                        "1. Run 'request high-availability sync-to-remote running-config' to force sync\n\
                        2. Review commit logs for failed sync operations\n\
                        3. Check HA link connectivity and latency".to_string()
                    ),
                    vec!["HA configuration".to_string()],
                    Some("Medium".to_string()),
                ));
            }

            if !cli.ha_status.state_sync_complete {
                findings.push(self.create_finding(
                    Some("HA002"),
                    AnalysisCategory::HaStatus,
                    Severity::High,
                    FindingType::HaSyncFailure,
                    "HA State Synchronization Incomplete".to_string(),
                    "Session state synchronization between HA peers is not complete. During \
                        failover, active sessions may be disrupted as the passive unit won't have full \
                        session state information.".to_string(),
                    Some("State synchronization: Incomplete".to_string()),
                    Some(
                        "1. Check HA2 link bandwidth and utilization\n\
                        2. Review session table size and sync queue depth\n\
                        3. Consider enabling selective sync for critical applications only".to_string()
                    ),
                    vec!["Session state sync".to_string()],
                    Some("Medium".to_string()),
                ));
            }

            if !cli.ha_status.peer_connected {
                findings.push(self.create_finding(
                    Some("HA003"),
                    AnalysisCategory::HaStatus,
                    Severity::Critical,
                    FindingType::HaStateAnomaly,
                    "HA Peer Connection Down".to_string(),
                    "The HA peer connection is down. This unit is operating standalone without \
                        failover protection. Any failure will result in a complete outage.".to_string(),
                    Some("Peer status: disconnected".to_string()),
                    Some(
                        "1. Verify HA1 control link physical connectivity\n\
                        2. Check for IP conflicts or routing issues\n\
                        3. Review peer firewall status and logs".to_string()
                    ),
                    vec!["HA peer connection".to_string()],
                    Some("High".to_string()),
                ));
            }

            // HA link health
            if !cli.ha_status.ha1_link_up || !cli.ha_status.ha2_link_up {
                findings.push(self.create_finding(
                    Some("HA004"),
                    AnalysisCategory::HaStatus,
                    Severity::High,
                    FindingType::HaStateAnomaly,
                    "HA Link Degraded".to_string(),
                    format!(
                        "One or more HA links are down. HA1 (control): {}, HA2 (data): {}. \
                        This reduces HA resilience and may affect failover capabilities.",
                        if cli.ha_status.ha1_link_up { "Up" } else { "DOWN" },
                        if cli.ha_status.ha2_link_up { "Up" } else { "DOWN" }
                    ),
                    Some(format!("HA1: {}, HA2: {}",
                        if cli.ha_status.ha1_link_up { "Up" } else { "Down" },
                        if cli.ha_status.ha2_link_up { "Up" } else { "Down" })),
                    Some(
                        "1. Check physical cabling and switch port status\n\
                        2. Verify HA backup links are configured and operational\n\
                        3. Review interface error counters for link issues".to_string()
                    ),
                    vec!["HA links".to_string()],
                    Some("Medium".to_string()),
                ));
            }
        } else {
            // HA not enabled - might be a concern for production
            findings.push(self.create_finding(
                Some("HA005"),
                AnalysisCategory::HaStatus,
                Severity::Medium,
                FindingType::SuboptimalConfiguration,
                "High Availability Not Configured".to_string(),
                "This firewall is operating standalone without high availability. Any hardware \
                    failure, software crash, or maintenance will result in a complete network outage for \
                    traffic passing through this device.".to_string(),
                Some("HA mode: standalone".to_string()),
                Some(
                    "Consider implementing HA for production environments to ensure business continuity. \
                    Active-Passive HA provides failover protection with minimal complexity.".to_string()
                ),
                vec!["System".to_string()],
                Some("High".to_string()),
            ));
        }

        // ═══════════════════════════════════════════════════════════════════════════
        // SECURITY POLICY ANALYSIS (from CLI)
        // ═══════════════════════════════════════════════════════════════════════════

        for rule in &cli.security_rules {
            // Check for overly permissive rules (any/any)
            let is_any_source = rule.source.iter().any(|s| s == "any");
            let is_any_dest = rule.destination.iter().any(|d| d == "any");
            let is_any_app = rule.application_service.is_empty() ||
                             rule.application_service.iter().any(|a| a == "any");

            if rule.action == "allow" && is_any_source && is_any_dest && is_any_app {
                findings.push(self.create_finding(
                    Some("SEC001"),
                    AnalysisCategory::SecurityPolicies,
                    Severity::High,
                    FindingType::OverlyPermissiveRule,
                    format!("Overly Permissive Rule: {}", rule.name),
                    format!(
                        "Rule '{}' at position {} allows any source to any destination with any application. \
                        This effectively bypasses security controls and could allow malicious traffic to \
                        traverse the firewall unchallenged. This configuration is commonly found in migration \
                        scenarios or as temporary rules that were never cleaned up.",
                        rule.name, rule.index
                    ),
                    Some(format!("From: {:?}, To: {:?}, App: {:?}",
                        rule.from_zones, rule.to_zones, rule.application_service)),
                    Some(
                        "1. Identify the business need for this rule\n\
                        2. Define specific source/destination zones and addresses\n\
                        3. Specify allowed applications using App-ID\n\
                        4. If legacy apps require port-based rules, document the justification\n\
                        5. Enable logging and review traffic patterns before tightening".to_string()
                    ),
                    vec![format!("Rule: {} (index {})", rule.name, rule.index)],
                    Some("Medium".to_string()),
                ));
            }

            // Check for rules without security profiles
            if rule.action == "allow" && !rule.has_profile {
                findings.push(self.create_finding(
                    Some("SEC002"),
                    AnalysisCategory::SecurityPolicies,
                    Severity::Medium,
                    FindingType::MissingThreatProfile,
                    format!("Allow Rule Missing Security Profile: {}", rule.name),
                    format!(
                        "Rule '{}' at position {} allows traffic without a security profile attached. \
                        Traffic matching this rule will not be inspected for threats, viruses, spyware, \
                        or other malicious content. This creates a security blind spot.",
                        rule.name, rule.index
                    ),
                    Some("No security profile attached".to_string()),
                    Some(
                        "Apply a security profile group that includes:\n\
                        - Antivirus profile\n\
                        - Anti-Spyware profile\n\
                        - Vulnerability Protection profile\n\
                        - URL Filtering (for web traffic)\n\
                        - File Blocking profile\n\
                        - WildFire Analysis profile".to_string()
                    ),
                    vec![format!("Rule: {} (index {})", rule.name, rule.index)],
                    Some("Low".to_string()),
                ));
            }

            // Check for disabled rules
            if rule.disabled {
                findings.push(self.create_finding(
                    Some("SEC003"),
                    AnalysisCategory::SecurityPolicies,
                    Severity::Info,
                    FindingType::UnusedRule,
                    format!("Disabled Rule Found: {}", rule.name),
                    format!(
                        "Rule '{}' at position {} is disabled. Disabled rules consume policy space and \
                        can create confusion during troubleshooting. They may also indicate incomplete \
                        change management processes.",
                        rule.name, rule.index
                    ),
                    Some("Rule status: disabled".to_string()),
                    Some(
                        "Review disabled rules periodically. If a rule has been disabled for more than \
                        30 days without a documented reason, consider removing it entirely.".to_string()
                    ),
                    vec![format!("Rule: {} (index {})", rule.name, rule.index)],
                    Some("Low".to_string()),
                ));
            }
        }

        // Policy statistics analysis
        if cli.policy_stats.total_rules > 500 {
            findings.push(self.create_finding(
                Some("POL001"),
                AnalysisCategory::SecurityPolicies,
                Severity::Medium,
                FindingType::SuboptimalConfiguration,
                "Large Security Policy Rulebase".to_string(),
                format!(
                    "The security policy contains {} rules. Large rulebases are harder to manage, \
                    audit, and troubleshoot. They can also impact performance as the firewall must \
                    evaluate more rules for each session.",
                    cli.policy_stats.total_rules
                ),
                Some(format!("{} rules ({} allow, {} deny, {} disabled)",
                    cli.policy_stats.total_rules,
                    cli.policy_stats.allow_rules,
                    cli.policy_stats.deny_rules,
                    cli.policy_stats.disabled_rules)),
                Some(
                    "1. Review and consolidate overlapping rules\n\
                    2. Remove unused or disabled rules\n\
                    3. Use address and service groups to simplify rules\n\
                    4. Implement a hierarchical policy structure\n\
                    5. Consider using Panorama for centralized policy management".to_string()
                ),
                vec!["Security rulebase".to_string()],
                Some("High".to_string()),
            ));
        }

        // ═══════════════════════════════════════════════════════════════════════════
        // ENVIRONMENTAL ANALYSIS
        // ═══════════════════════════════════════════════════════════════════════════

        if cli.environmentals.max_temperature > 70 {
            findings.push(self.create_finding(
                Some("ENV001"),
                AnalysisCategory::SystemConfiguration,
                if cli.environmentals.max_temperature > 80 { Severity::Critical } else { Severity::High },
                FindingType::HardwareFault,
                "High Temperature Detected".to_string(),
                format!(
                    "System temperature reached {}°C. Sustained high temperatures can cause hardware \
                    degradation, unexpected shutdowns, or permanent damage. Optimal operating temperature \
                    is typically below 65°C.",
                    cli.environmentals.max_temperature
                ),
                Some(format!("Max temp: {}°C, Avg temp: {:.1}°C",
                    cli.environmentals.max_temperature, cli.environmentals.avg_temperature)),
                Some(
                    "1. Check datacenter cooling and airflow\n\
                    2. Verify fan operation and clear any obstructions\n\
                    3. Review rack layout for hot spots\n\
                    4. Consider adding blanking panels to improve airflow".to_string()
                ),
                vec!["System thermals".to_string()],
                Some("Medium".to_string()),
            ));
        }

        if cli.environmentals.fans_failed > 0 {
            findings.push(self.create_finding(
                Some("ENV002"),
                AnalysisCategory::SystemConfiguration,
                Severity::High,
                FindingType::HardwareFault,
                "Fan Failure Detected".to_string(),
                format!(
                    "{} fan(s) have failed or are in alarm state. Reduced cooling capacity can lead \
                    to thermal throttling or system shutdown.",
                    cli.environmentals.fans_failed
                ),
                Some(format!("Fans OK: {}, Fans Failed: {}",
                    cli.environmentals.fans_ok, cli.environmentals.fans_failed)),
                Some("Schedule hardware maintenance to replace failed fan units.".to_string()),
                vec!["Cooling system".to_string()],
                Some("Low".to_string()),
            ));
        }

        if cli.environmentals.power_supplies_failed > 0 {
            findings.push(self.create_finding(
                Some("ENV003"),
                AnalysisCategory::SystemConfiguration,
                Severity::Critical,
                FindingType::HardwareFault,
                "Power Supply Failure".to_string(),
                format!(
                    "{} power supply unit(s) have failed. The system is operating with reduced \
                    power redundancy. A second PSU failure could cause a complete outage.",
                    cli.environmentals.power_supplies_failed
                ),
                Some(format!("PSUs OK: {}, PSUs Failed: {}",
                    cli.environmentals.power_supplies_ok, cli.environmentals.power_supplies_failed)),
                Some("Immediately schedule replacement of failed power supply units.".to_string()),
                vec!["Power supplies".to_string()],
                Some("Low".to_string()),
            ));
        }

        // ═══════════════════════════════════════════════════════════════════════════
        // PROCESS HEALTH
        // ═══════════════════════════════════════════════════════════════════════════

        if cli.processes_stopped > 0 {
            findings.push(self.create_finding(
                Some("PROC001"),
                AnalysisCategory::SystemConfiguration,
                Severity::High,
                FindingType::CrashDetected,
                "System Processes Stopped".to_string(),
                format!(
                    "{} system process(es) are in stopped/crashed state. This may indicate system \
                    instability and could affect firewall functionality.",
                    cli.processes_stopped
                ),
                Some(format!("Running: {}, Suspended: {}, Stopped: {}",
                    cli.processes_running, cli.processes_suspended, cli.processes_stopped)),
                Some(
                    "1. Review system logs for crash information\n\
                    2. Consider restarting affected services\n\
                    3. Open a TAC case if crashes are recurring\n\
                    4. Check for known issues in the release notes".to_string()
                ),
                vec!["System processes".to_string()],
                Some("Medium".to_string()),
            ));
        }

        // ═══════════════════════════════════════════════════════════════════════════
        // ADMIN USER ANALYSIS
        // ═══════════════════════════════════════════════════════════════════════════

        if cli.admin_users.len() > 20 {
            findings.push(self.create_finding(
                Some("AUTH001"),
                AnalysisCategory::SystemConfiguration,
                Severity::Low,
                FindingType::SuboptimalConfiguration,
                "Large Number of Admin Accounts".to_string(),
                format!(
                    "There are {} administrative accounts configured. A large number of admin accounts \
                    increases the attack surface and makes access management more difficult. Some accounts \
                    may be stale or no longer needed.",
                    cli.admin_users.len()
                ),
                Some(format!("{} admin accounts configured", cli.admin_users.len())),
                Some(
                    "1. Audit admin accounts regularly (quarterly recommended)\n\
                    2. Remove accounts for users who no longer need access\n\
                    3. Implement role-based access control\n\
                    4. Consider using RADIUS/LDAP for centralized authentication\n\
                    5. Enable multi-factor authentication for all admin access".to_string()
                ),
                cli.admin_users.iter().take(10).cloned().collect(),
                Some("Low".to_string()),
            ));
        }

        // Zone protection analysis
        if cli.zones_count > 0 && cli.zones_with_protection < cli.zones_count {
            findings.push(self.create_finding(
                Some("ZONE001"),
                AnalysisCategory::SecurityPolicies,
                Severity::Medium,
                FindingType::MissingConfiguration,
                "Zones Without Protection Profiles".to_string(),
                format!(
                    "Only {} of {} zones have zone protection profiles applied. Zones without protection \
                    are vulnerable to flood attacks, reconnaissance, and protocol-based exploits.",
                    cli.zones_with_protection, cli.zones_count
                ),
                Some(format!("{}/{} zones protected", cli.zones_with_protection, cli.zones_count)),
                Some(
                    "Apply zone protection profiles to all zones, especially those facing untrusted networks. \
                    Zone protection provides DoS protection, reconnaissance detection, and packet-based attack prevention.".to_string()
                ),
                vec!["Network zones".to_string()],
                Some("Medium".to_string()),
            ));
        }

        // Add positive findings for healthy areas
        if cli.ha_status.enabled && cli.ha_status.config_synced && cli.ha_status.peer_connected {
            findings.push(TechFinding {
                id: format!("INFO001-{}", uuid::Uuid::new_v4().to_string()[..8].to_string()),
                timestamp: Utc::now(),
                category: AnalysisCategory::HaStatus,
                severity: Severity::Info,
                finding_type: FindingType::InformationalNote,
                title: "HA Configuration Healthy".to_string(),
                description: format!(
                    "High availability is properly configured and operational. Mode: {}, Local state: {}, \
                    Peer state: {}, Stable for {} days.",
                    cli.ha_status.mode, cli.ha_status.local_state,
                    cli.ha_status.peer_state, cli.ha_status.state_duration_days
                ),
                evidence: Some("All HA components operational".to_string()),
                source_file: None,
                recommendation: None,
                kb_articles: vec![],
                impact: None,
                rule_id: Some("INFO001".to_string()),
                affected_objects: vec!["HA cluster".to_string()],
                remediation_effort: None,
                detected_at: Utc::now(),
            });
        }

        if cli.resource_metrics.cpu_avg_percent < 50.0 && cli.resource_metrics.session_util_avg < 50.0 {
            findings.push(TechFinding {
                id: format!("INFO002-{}", uuid::Uuid::new_v4().to_string()[..8].to_string()),
                timestamp: Utc::now(),
                category: AnalysisCategory::PerformanceMonitoring,
                severity: Severity::Info,
                finding_type: FindingType::InformationalNote,
                title: "System Resources Healthy".to_string(),
                description: format!(
                    "System resources are within healthy ranges. CPU average: {:.1}%, Session utilization: {:.1}%. \
                    The firewall has adequate capacity for current traffic levels.",
                    cli.resource_metrics.cpu_avg_percent, cli.resource_metrics.session_util_avg
                ),
                evidence: Some(format!("CPU: {:.1}%, Sessions: {:.1}%",
                    cli.resource_metrics.cpu_avg_percent, cli.resource_metrics.session_util_avg)),
                source_file: None,
                recommendation: None,
                kb_articles: vec![],
                impact: None,
                rule_id: Some("INFO002".to_string()),
                affected_objects: vec!["System resources".to_string()],
                remediation_effort: None,
                detected_at: Utc::now(),
            });
        }

        findings
    }

    /// Analyze security policies for issues
    fn analyze_security_policies(&self, rules: &[ParsedSecurityRule]) -> Vec<TechFinding> {
        let mut findings = Vec::new();

        for rule in rules {
            // SEC001: Overly permissive rule
            if self.is_overly_permissive(rule) {
                findings.push(TechFinding {
                    id: format!("SEC001-{}", rule.name),
                    timestamp: Utc::now(),
                    category: AnalysisCategory::SecurityPolicies,
                    severity: Severity::High,
                    finding_type: FindingType::OverlyPermissiveRule,
                    title: format!("Overly permissive security rule: {}", rule.name),
                    description: format!(
                        "Security rule '{}' allows traffic from any source to any destination with any application. \
                         This configuration is extremely permissive and may expose the network to security risks.",
                        rule.name
                    ),
                    evidence: Some(format!(
                        "Source: {:?}, Destination: {:?}, Application: {:?}, Action: {}",
                        rule.source_addresses, rule.destination_addresses, rule.applications, rule.action
                    )),
                    source_file: None,
                    recommendation: Some("Review this rule and restrict source/destination addresses and applications to only what is required.".to_string()),
                    kb_articles: vec!["https://docs.paloaltonetworks.com/best-practices".to_string()],
                    impact: Some("Potential unauthorized access or data exfiltration".to_string()),
                    rule_id: Some("SEC001".to_string()),
                    affected_objects: vec![format!("Rule: {}", rule.name)],
                    remediation_effort: Some("Medium".to_string()),
                    detected_at: Utc::now(),
                });
            }

            // SEC002: Logging disabled
            if !rule.log_start && !rule.log_end && rule.action == "allow" {
                findings.push(TechFinding {
                    id: format!("SEC002-{}", rule.name),
                    timestamp: Utc::now(),
                    category: AnalysisCategory::SecurityPolicies,
                    severity: Severity::Medium,
                    finding_type: FindingType::LoggingDisabled,
                    title: format!("Logging disabled on rule: {}", rule.name),
                    description: format!(
                        "Security rule '{}' has logging disabled. Without logging, security events \
                         cannot be tracked or analyzed for this traffic.",
                        rule.name
                    ),
                    evidence: Some(format!("log-start: {}, log-end: {}", rule.log_start, rule.log_end)),
                    source_file: None,
                    recommendation: Some("Enable at least log-end for this rule to track session information.".to_string()),
                    kb_articles: vec![],
                    impact: Some("Reduced visibility into network traffic".to_string()),
                    rule_id: Some("SEC002".to_string()),
                    affected_objects: vec![format!("Rule: {}", rule.name)],
                    remediation_effort: Some("Low".to_string()),
                    detected_at: Utc::now(),
                });
            }

            // SEC003: Missing threat profile
            if rule.action == "allow" && rule.profile_setting.is_none() && !rule.disabled {
                findings.push(TechFinding {
                    id: format!("SEC003-{}", rule.name),
                    timestamp: Utc::now(),
                    category: AnalysisCategory::SecurityPolicies,
                    severity: Severity::Medium,
                    finding_type: FindingType::MissingThreatProfile,
                    title: format!("No security profile on rule: {}", rule.name),
                    description: format!(
                        "Security rule '{}' does not have a security profile group attached. \
                         Traffic matching this rule will not be inspected for threats.",
                        rule.name
                    ),
                    evidence: Some("profile-setting: None".to_string()),
                    source_file: None,
                    recommendation: Some("Attach a security profile group to enable threat prevention, URL filtering, and file blocking.".to_string()),
                    kb_articles: vec![],
                    impact: Some("Traffic not inspected for malware, exploits, or malicious URLs".to_string()),
                    rule_id: Some("SEC003".to_string()),
                    affected_objects: vec![format!("Rule: {}", rule.name)],
                    remediation_effort: Some("Low".to_string()),
                    detected_at: Utc::now(),
                });
            }

            // SEC004: Unused/shadowed rule (hit count = 0)
            if let Some(hits) = rule.hit_count {
                if hits == 0 && !rule.disabled {
                    findings.push(TechFinding {
                        id: format!("SEC004-{}", rule.name),
                        timestamp: Utc::now(),
                        category: AnalysisCategory::SecurityPolicies,
                        severity: Severity::Low,
                        finding_type: FindingType::UnusedRule,
                        title: format!("Unused security rule: {}", rule.name),
                        description: format!(
                            "Security rule '{}' has zero hit count, indicating it has never matched any traffic. \
                             This rule may be shadowed by another rule or simply unused.",
                            rule.name
                        ),
                        evidence: Some(format!("Hit count: 0")),
                        source_file: None,
                        recommendation: Some("Review this rule to determine if it is needed. If shadowed, reorder rules. If unused, consider removing.".to_string()),
                        kb_articles: vec![],
                        impact: Some("Rule complexity without benefit".to_string()),
                        rule_id: Some("SEC004".to_string()),
                        affected_objects: vec![format!("Rule: {}", rule.name)],
                        remediation_effort: Some("Low".to_string()),
                        detected_at: Utc::now(),
                    });
                }
            }

            // SEC005: Any application
            if rule.applications.iter().any(|a| a == "any") && rule.action == "allow" && !rule.disabled {
                findings.push(TechFinding {
                    id: format!("SEC005-{}", rule.name),
                    timestamp: Utc::now(),
                    category: AnalysisCategory::SecurityPolicies,
                    severity: Severity::Medium,
                    finding_type: FindingType::SecurityWeakness,
                    title: format!("Any application allowed: {}", rule.name),
                    description: format!(
                        "Security rule '{}' allows any application. This bypasses App-ID identification \
                         and allows all applications through this rule.",
                        rule.name
                    ),
                    evidence: Some(format!("Applications: {:?}", rule.applications)),
                    source_file: None,
                    recommendation: Some("Specify explicit applications instead of 'any' to leverage App-ID protection.".to_string()),
                    kb_articles: vec![],
                    impact: Some("Reduced application visibility and control".to_string()),
                    rule_id: Some("SEC005".to_string()),
                    affected_objects: vec![format!("Rule: {}", rule.name)],
                    remediation_effort: Some("Medium".to_string()),
                    detected_at: Utc::now(),
                });
            }
        }

        findings
    }

    fn is_overly_permissive(&self, rule: &ParsedSecurityRule) -> bool {
        if rule.action != "allow" || rule.disabled {
            return false;
        }

        let any_source = rule.source_addresses.iter().any(|a| a == "any");
        let any_dest = rule.destination_addresses.iter().any(|a| a == "any");
        let any_app = rule.applications.iter().any(|a| a == "any");

        any_source && any_dest && any_app
    }

    /// Analyze certificates for expiration and weakness
    fn analyze_certificates(&self, certs: &[ParsedCertificate]) -> Vec<TechFinding> {
        let mut findings = Vec::new();

        for cert in certs {
            // CERT001: Expired certificate
            if cert.days_until_expiry <= 0 {
                findings.push(TechFinding {
                    id: format!("CERT001-{}", cert.name),
                    timestamp: Utc::now(),
                    category: AnalysisCategory::Certificates,
                    severity: Severity::Critical,
                    finding_type: FindingType::ExpiredCertificate,
                    title: format!("Expired certificate: {}", cert.name),
                    description: format!(
                        "Certificate '{}' has expired. Services using this certificate may fail.",
                        cert.name
                    ),
                    evidence: Some(format!(
                        "Expiry: {:?}, Days expired: {}",
                        cert.not_after, -cert.days_until_expiry
                    )),
                    source_file: None,
                    recommendation: Some("Renew or replace this certificate immediately.".to_string()),
                    kb_articles: vec![],
                    impact: Some("Service disruption or security warnings for users".to_string()),
                    rule_id: Some("CERT001".to_string()),
                    affected_objects: vec![format!("Certificate: {}", cert.name)],
                    remediation_effort: Some("Low".to_string()),
                    detected_at: Utc::now(),
                });
            }
            // CERT002: Expiring soon (critical)
            else if cert.days_until_expiry <= self.thresholds.cert_critical_days {
                findings.push(TechFinding {
                    id: format!("CERT002-{}", cert.name),
                    timestamp: Utc::now(),
                    category: AnalysisCategory::Certificates,
                    severity: Severity::High,
                    finding_type: FindingType::ExpiringCertificate,
                    title: format!("Certificate expiring soon: {}", cert.name),
                    description: format!(
                        "Certificate '{}' will expire in {} days.",
                        cert.name, cert.days_until_expiry
                    ),
                    evidence: Some(format!("Expiry: {:?}", cert.not_after)),
                    source_file: None,
                    recommendation: Some("Plan certificate renewal before expiration.".to_string()),
                    kb_articles: vec![],
                    impact: Some("Potential service disruption if not renewed".to_string()),
                    rule_id: Some("CERT002".to_string()),
                    affected_objects: vec![format!("Certificate: {}", cert.name)],
                    remediation_effort: Some("Low".to_string()),
                    detected_at: Utc::now(),
                });
            }
            // CERT003: Expiring warning
            else if cert.days_until_expiry <= self.thresholds.cert_warning_days {
                findings.push(TechFinding {
                    id: format!("CERT003-{}", cert.name),
                    timestamp: Utc::now(),
                    category: AnalysisCategory::Certificates,
                    severity: Severity::Medium,
                    finding_type: FindingType::ExpiringCertificate,
                    title: format!("Certificate expiration warning: {}", cert.name),
                    description: format!(
                        "Certificate '{}' will expire in {} days.",
                        cert.name, cert.days_until_expiry
                    ),
                    evidence: Some(format!("Expiry: {:?}", cert.not_after)),
                    source_file: None,
                    recommendation: Some("Schedule certificate renewal.".to_string()),
                    kb_articles: vec![],
                    impact: None,
                    rule_id: Some("CERT003".to_string()),
                    affected_objects: vec![format!("Certificate: {}", cert.name)],
                    remediation_effort: Some("Low".to_string()),
                    detected_at: Utc::now(),
                });
            }

            // CERT004: Weak key
            if let Some(key_size) = cert.key_size {
                if key_size < 2048 {
                    findings.push(TechFinding {
                        id: format!("CERT004-{}", cert.name),
                        timestamp: Utc::now(),
                        category: AnalysisCategory::Certificates,
                        severity: Severity::High,
                        finding_type: FindingType::WeakCertificate,
                        title: format!("Weak certificate key: {}", cert.name),
                        description: format!(
                            "Certificate '{}' uses a {} bit key which is considered weak.",
                            cert.name, key_size
                        ),
                        evidence: Some(format!("Key size: {} bits", key_size)),
                        source_file: None,
                        recommendation: Some("Replace with a certificate using at least 2048 bit RSA or 256 bit ECDSA key.".to_string()),
                        kb_articles: vec![],
                        impact: Some("Vulnerable to cryptographic attacks".to_string()),
                        rule_id: Some("CERT004".to_string()),
                        affected_objects: vec![format!("Certificate: {}", cert.name)],
                        remediation_effort: Some("Medium".to_string()),
                        detected_at: Utc::now(),
                    });
                }
            }
        }

        findings
    }

    /// Analyze resource utilization
    fn analyze_resources(&self, metrics: &ResourceMetrics) -> Vec<TechFinding> {
        let mut findings = Vec::new();

        // CPU utilization
        if metrics.cpu_mp_percent >= self.thresholds.cpu_critical {
            findings.push(TechFinding {
                id: "PERF001-CPU-MP".to_string(),
                timestamp: Utc::now(),
                category: AnalysisCategory::ResourceUtilization,
                severity: Severity::Critical,
                finding_type: FindingType::HighCpuUtilization,
                title: "Critical management plane CPU utilization".to_string(),
                description: format!(
                    "Management plane CPU utilization is at {:.1}% which exceeds the critical threshold of {:.1}%.",
                    metrics.cpu_mp_percent, self.thresholds.cpu_critical
                ),
                evidence: Some(format!("CPU MP: {:.1}%", metrics.cpu_mp_percent)),
                source_file: None,
                recommendation: Some("Investigate high CPU processes. Consider reducing logging, disabling unused features, or upgrading hardware.".to_string()),
                kb_articles: vec![],
                impact: Some("System instability, slow management response".to_string()),
                rule_id: Some("PERF001".to_string()),
                affected_objects: vec!["Management plane CPU".to_string()],
                remediation_effort: Some("High".to_string()),
                detected_at: Utc::now(),
            });
        } else if metrics.cpu_mp_percent >= self.thresholds.cpu_warning {
            findings.push(TechFinding {
                id: "PERF001-CPU-MP-WARN".to_string(),
                timestamp: Utc::now(),
                category: AnalysisCategory::ResourceUtilization,
                severity: Severity::High,
                finding_type: FindingType::HighCpuUtilization,
                title: "High management plane CPU utilization".to_string(),
                description: format!(
                    "Management plane CPU utilization is at {:.1}%.",
                    metrics.cpu_mp_percent
                ),
                evidence: Some(format!("CPU MP: {:.1}%", metrics.cpu_mp_percent)),
                source_file: None,
                recommendation: Some("Monitor CPU trends and investigate if sustained.".to_string()),
                kb_articles: vec![],
                impact: None,
                rule_id: Some("PERF001".to_string()),
                affected_objects: vec!["Management plane CPU".to_string()],
                remediation_effort: Some("Medium".to_string()),
                detected_at: Utc::now(),
            });
        }

        // Memory utilization
        if metrics.memory_used_percent >= self.thresholds.memory_critical {
            findings.push(TechFinding {
                id: "PERF002-MEM".to_string(),
                timestamp: Utc::now(),
                category: AnalysisCategory::ResourceUtilization,
                severity: Severity::Critical,
                finding_type: FindingType::HighMemoryUtilization,
                title: "Critical memory utilization".to_string(),
                description: format!(
                    "Memory utilization is at {:.1}% ({} MB / {} MB).",
                    metrics.memory_used_percent, metrics.memory_used_mb, metrics.memory_total_mb
                ),
                evidence: Some(format!("Memory: {:.1}%", metrics.memory_used_percent)),
                source_file: None,
                recommendation: Some("Identify memory-consuming processes. Clear session table if possible. Consider hardware upgrade.".to_string()),
                kb_articles: vec![],
                impact: Some("OOM conditions, process crashes".to_string()),
                rule_id: Some("PERF002".to_string()),
                affected_objects: vec!["System memory".to_string()],
                remediation_effort: Some("High".to_string()),
                detected_at: Utc::now(),
            });
        }

        // Session utilization
        if metrics.sessions_utilization >= self.thresholds.session_util_critical {
            findings.push(TechFinding {
                id: "PERF003-SESS".to_string(),
                timestamp: Utc::now(),
                category: AnalysisCategory::SessionStatistics,
                severity: Severity::Critical,
                finding_type: FindingType::SessionTablePressure,
                title: "Critical session table utilization".to_string(),
                description: format!(
                    "Session table is at {:.1}% capacity ({} / {} sessions).",
                    metrics.sessions_utilization, metrics.sessions_active, metrics.sessions_max
                ),
                evidence: Some(format!("Sessions: {} / {}", metrics.sessions_active, metrics.sessions_max)),
                source_file: None,
                recommendation: Some("Review session aging timers. Identify session-heavy applications. Consider DoS protection.".to_string()),
                kb_articles: vec![],
                impact: Some("New connections may be dropped".to_string()),
                rule_id: Some("PERF003".to_string()),
                affected_objects: vec!["Session table".to_string()],
                remediation_effort: Some("High".to_string()),
                detected_at: Utc::now(),
            });
        }

        // Packet buffer utilization
        if metrics.packet_buffers_utilization >= self.thresholds.buffer_critical {
            findings.push(TechFinding {
                id: "PERF004-BUF".to_string(),
                timestamp: Utc::now(),
                category: AnalysisCategory::PacketBuffers,
                severity: Severity::Critical,
                finding_type: FindingType::PacketBufferPressure,
                title: "Critical packet buffer utilization".to_string(),
                description: format!(
                    "Packet buffer utilization is at {:.1}%.",
                    metrics.packet_buffers_utilization
                ),
                evidence: Some(format!(
                    "Buffers: {} / {}",
                    metrics.packet_buffers_used, metrics.packet_buffers_max
                )),
                source_file: None,
                recommendation: Some("Enable packet buffer protection. Review traffic patterns for microbursts.".to_string()),
                kb_articles: vec![],
                impact: Some("Packet drops, latency spikes".to_string()),
                rule_id: Some("PERF004".to_string()),
                affected_objects: vec!["Packet buffers".to_string()],
                remediation_effort: Some("Medium".to_string()),
                detected_at: Utc::now(),
            });
        }

        findings
    }

    /// Analyze log entries for patterns
    fn analyze_logs(&self, logs: &[ParsedLogEntry]) -> Vec<TechFinding> {
        let mut findings = Vec::new();

        // Count critical patterns
        let mut crash_count = 0;
        let mut auth_fail_count = 0;
        let mut error_count = 0;

        for log in logs {
            match log.log_type {
                LogType::Crash => crash_count += 1,
                LogType::Auth if log.severity <= LogSeverity::Warning => auth_fail_count += 1,
                _ if log.severity <= LogSeverity::Error => error_count += 1,
                _ => {}
            }
        }

        if crash_count > 0 {
            findings.push(TechFinding {
                id: "LOG001-CRASH".to_string(),
                timestamp: Utc::now(),
                category: AnalysisCategory::SystemLogs,
                severity: Severity::Critical,
                finding_type: FindingType::CrashDetected,
                title: format!("{} crash event(s) detected", crash_count),
                description: format!(
                    "Found {} crash-related log entries indicating process crashes or system instability.",
                    crash_count
                ),
                evidence: Some(format!("Crash events: {}", crash_count)),
                source_file: None,
                recommendation: Some("Review crash logs and core dumps. Contact TAC if crashes persist.".to_string()),
                kb_articles: vec![],
                impact: Some("Service disruption, potential security implications".to_string()),
                rule_id: Some("LOG001".to_string()),
                affected_objects: vec!["System processes".to_string()],
                remediation_effort: Some("High".to_string()),
                detected_at: Utc::now(),
            });
        }

        if auth_fail_count > 10 {
            findings.push(TechFinding {
                id: "LOG002-AUTH".to_string(),
                timestamp: Utc::now(),
                category: AnalysisCategory::AuditLogs,
                severity: Severity::High,
                finding_type: FindingType::AuthenticationFailure,
                title: format!("{} authentication failures detected", auth_fail_count),
                description: format!(
                    "Found {} authentication failure events which may indicate brute force attempts or misconfiguration.",
                    auth_fail_count
                ),
                evidence: Some(format!("Auth failures: {}", auth_fail_count)),
                source_file: None,
                recommendation: Some("Review authentication logs. Check for source IPs. Consider implementing lockout policies.".to_string()),
                kb_articles: vec![],
                impact: Some("Potential unauthorized access attempts".to_string()),
                rule_id: Some("LOG002".to_string()),
                affected_objects: vec!["Authentication system".to_string()],
                remediation_effort: Some("Medium".to_string()),
                detected_at: Utc::now(),
            });
        }

        if error_count > 100 {
            findings.push(TechFinding {
                id: "LOG003-ERR".to_string(),
                timestamp: Utc::now(),
                category: AnalysisCategory::SystemLogs,
                severity: Severity::Medium,
                finding_type: FindingType::ErrorPattern,
                title: format!("{} error events detected", error_count),
                description: format!(
                    "Found {} error-level log entries indicating system issues.",
                    error_count
                ),
                evidence: Some(format!("Error events: {}", error_count)),
                source_file: None,
                recommendation: Some("Review error logs to identify root causes.".to_string()),
                kb_articles: vec![],
                impact: None,
                rule_id: Some("LOG003".to_string()),
                affected_objects: vec!["System logs".to_string()],
                remediation_effort: Some("Medium".to_string()),
                detected_at: Utc::now(),
            });
        }

        findings
    }

    /// Analyze HA state
    fn analyze_ha_state(&self, ha: &ParsedHaState) -> Vec<TechFinding> {
        let mut findings = Vec::new();

        if ha.enabled {
            // Check sync status
            if !ha.config_sync {
                findings.push(TechFinding {
                    id: "HA001-SYNC".to_string(),
                    timestamp: Utc::now(),
                    category: AnalysisCategory::HaSynchronization,
                    severity: Severity::High,
                    finding_type: FindingType::HaSyncFailure,
                    title: "HA configuration not synchronized".to_string(),
                    description: "The HA peers are not synchronized. Configuration changes may not be replicated.".to_string(),
                    evidence: Some(format!("Config sync: {}, Running sync: {}", ha.config_sync, ha.running_sync)),
                    source_file: None,
                    recommendation: Some("Check HA link status. Review HA logs. Force sync if needed.".to_string()),
                    kb_articles: vec![],
                    impact: Some("Failover may result in configuration inconsistency".to_string()),
                    rule_id: Some("HA001".to_string()),
                    affected_objects: vec!["HA configuration".to_string()],
                    remediation_effort: Some("Medium".to_string()),
                    detected_at: Utc::now(),
                });
            }

            // Check peer state
            if ha.peer_state == "non-functional" || ha.peer_state == "unknown" {
                findings.push(TechFinding {
                    id: "HA002-PEER".to_string(),
                    timestamp: Utc::now(),
                    category: AnalysisCategory::HaConfiguration,
                    severity: Severity::High,
                    finding_type: FindingType::HaStateAnomaly,
                    title: format!("HA peer in abnormal state: {}", ha.peer_state),
                    description: format!(
                        "HA peer is in '{}' state which indicates connectivity or health issues.",
                        ha.peer_state
                    ),
                    evidence: Some(format!("Local: {}, Peer: {}", ha.local_state, ha.peer_state)),
                    source_file: None,
                    recommendation: Some("Check HA link connectivity. Review peer firewall status.".to_string()),
                    kb_articles: vec![],
                    impact: Some("No failover capability".to_string()),
                    rule_id: Some("HA002".to_string()),
                    affected_objects: vec!["HA peer".to_string()],
                    remediation_effort: Some("High".to_string()),
                    detected_at: Utc::now(),
                });
            }
        }

        findings
    }

    /// Analyze VPN tunnels
    fn analyze_vpn_tunnels(&self, tunnels: &[ParsedVpnTunnel]) -> Vec<TechFinding> {
        let mut findings = Vec::new();

        for tunnel in tunnels {
            if tunnel.status == "down" || tunnel.status == "init" {
                findings.push(TechFinding {
                    id: format!("VPN001-{}", tunnel.name),
                    timestamp: Utc::now(),
                    category: AnalysisCategory::IpsecVpn,
                    severity: Severity::High,
                    finding_type: FindingType::TunnelDown,
                    title: format!("VPN tunnel down: {}", tunnel.name),
                    description: format!(
                        "VPN tunnel '{}' is in '{}' state.",
                        tunnel.name, tunnel.status
                    ),
                    evidence: Some(format!(
                        "Status: {}, Type: {}",
                        tunnel.status, tunnel.tunnel_type
                    )),
                    source_file: None,
                    recommendation: Some("Check IKE gateway configuration and peer connectivity.".to_string()),
                    kb_articles: vec![],
                    impact: Some("Site connectivity affected".to_string()),
                    rule_id: Some("VPN001".to_string()),
                    affected_objects: vec![format!("VPN tunnel: {}", tunnel.name)],
                    remediation_effort: Some("Medium".to_string()),
                    detected_at: Utc::now(),
                });
            }
        }

        findings
    }

    /// Analyze content versions
    fn analyze_content_versions(&self, versions: &ContentVersions) -> Vec<TechFinding> {
        let mut findings = Vec::new();

        // Check for outdated content (simplified check - could compare against known latest)
        if versions.threat_version.is_none() {
            findings.push(TechFinding {
                id: "CONTENT001-THREAT".to_string(),
                timestamp: Utc::now(),
                category: AnalysisCategory::ContentVersions,
                severity: Severity::Medium,
                finding_type: FindingType::OutdatedContent,
                title: "Threat content version unknown".to_string(),
                description: "Unable to determine threat content version.".to_string(),
                evidence: Some("Threat version: None".to_string()),
                source_file: None,
                recommendation: Some("Verify content update schedule and license status.".to_string()),
                kb_articles: vec![],
                impact: None,
                rule_id: Some("CONTENT001".to_string()),
                affected_objects: vec!["Content updates".to_string()],
                remediation_effort: Some("Low".to_string()),
                detected_at: Utc::now(),
            });
        }

        findings
    }

    /// Analyze interfaces
    fn analyze_interfaces(&self, interfaces: &[ParsedInterface]) -> Vec<TechFinding> {
        let mut findings = Vec::new();

        for iface in interfaces {
            if let Some(ref status) = iface.link_status {
                if status == "down" {
                    findings.push(TechFinding {
                        id: format!("IFACE001-{}", iface.name),
                        timestamp: Utc::now(),
                        category: AnalysisCategory::InterfaceConfiguration,
                        severity: Severity::Info,
                        finding_type: FindingType::InformationalNote,
                        title: format!("Interface down: {}", iface.name),
                        description: format!("Interface '{}' is in down state.", iface.name),
                        evidence: Some(format!("Status: {}", status)),
                        source_file: None,
                        recommendation: Some("Verify physical connectivity if interface should be active.".to_string()),
                        kb_articles: vec![],
                        impact: None,
                        rule_id: Some("IFACE001".to_string()),
                        affected_objects: vec![format!("Interface: {}", iface.name)],
                        remediation_effort: Some("Low".to_string()),
                        detected_at: Utc::now(),
                    });
                }
            }
        }

        findings
    }

    /// Analyze zones
    fn analyze_zones(&self, zones: &[ParsedZone]) -> Vec<TechFinding> {
        let mut findings = Vec::new();

        for zone in zones {
            if !zone.enable_packet_buffer_protection && zone.zone_type == "layer3" {
                findings.push(TechFinding {
                    id: format!("ZONE001-{}", zone.name),
                    timestamp: Utc::now(),
                    category: AnalysisCategory::ZoneConfiguration,
                    severity: Severity::Low,
                    finding_type: FindingType::SuboptimalConfiguration,
                    title: format!("Packet buffer protection disabled: {}", zone.name),
                    description: format!(
                        "Zone '{}' does not have packet buffer protection enabled.",
                        zone.name
                    ),
                    evidence: Some("enable-packet-buffer-protection: false".to_string()),
                    source_file: None,
                    recommendation: Some("Consider enabling packet buffer protection for DoS mitigation.".to_string()),
                    kb_articles: vec![],
                    impact: None,
                    rule_id: Some("ZONE001".to_string()),
                    affected_objects: vec![format!("Zone: {}", zone.name)],
                    remediation_effort: Some("Low".to_string()),
                    detected_at: Utc::now(),
                });
            }
        }

        findings
    }

    /// Calculate multi-dimensional health score
    pub fn calculate_score(&self, findings: &[TechFinding], data: &ParsedTechData) -> TechAnalysisScore {
        let mut factors = Vec::new();
        let mut category_scores: HashMap<AnalysisCategory, u8> = HashMap::new();

        // Initialize all categories at 100
        for cat in AnalysisCategory::all() {
            category_scores.insert(cat, 100);
        }

        // Deduct points based on findings
        for finding in findings {
            let deduction = match finding.severity {
                Severity::Critical => 25,
                Severity::High => 15,
                Severity::Medium => 8,
                Severity::Low => 3,
                Severity::Info => 0,
            };

            if deduction > 0 {
                let current = category_scores.get(&finding.category).copied().unwrap_or(100);
                let new_score = current.saturating_sub(deduction);
                category_scores.insert(finding.category, new_score);

                factors.push(ScoreFactor {
                    factor: finding.title.clone(),
                    impact: -(deduction as i8),
                    description: finding.description.clone(),
                    category: finding.category,
                });
            }
        }

        // Calculate dimension scores
        let health_score = self.calculate_dimension_score(&category_scores, &[
            AnalysisCategory::SystemLogs,
            AnalysisCategory::ControlPlaneLogs,
            AnalysisCategory::DataPlaneLogs,
            AnalysisCategory::ResourceUtilization,
        ]);

        let security_score = self.calculate_dimension_score(&category_scores, &[
            AnalysisCategory::SecurityPolicies,
            AnalysisCategory::ThreatPrevention,
            AnalysisCategory::Certificates,
            AnalysisCategory::SslDecryption,
        ]);

        let compliance_score = self.calculate_dimension_score(&category_scores, &[
            AnalysisCategory::AuditLogs,
            AnalysisCategory::ContentVersions,
            AnalysisCategory::LicenseStatus,
        ]);

        let utilization_score = self.calculate_dimension_score(&category_scores, &[
            AnalysisCategory::ResourceUtilization,
            AnalysisCategory::SessionStatistics,
            AnalysisCategory::PacketBuffers,
        ]);

        // Calculate overall score (weighted average)
        let overall = (
            (health_score as u32 * 25) +
            (security_score as u32 * 35) +
            (compliance_score as u32 * 20) +
            (utilization_score as u32 * 20)
        ) / 100;
        let overall = overall as u8;

        TechAnalysisScore {
            overall,
            grade: HealthGrade::from_score(overall),
            health_score,
            security_score,
            compliance_score,
            utilization_score,
            category_breakdown: category_scores.into_iter().collect(),
            contributing_factors: factors,
            calculated_at: Utc::now(),
        }
    }

    fn calculate_dimension_score(&self, scores: &HashMap<AnalysisCategory, u8>, categories: &[AnalysisCategory]) -> u8 {
        let sum: u32 = categories.iter()
            .filter_map(|c| scores.get(c))
            .map(|s| *s as u32)
            .sum();
        let count = categories.len() as u32;
        if count > 0 {
            (sum / count) as u8
        } else {
            100
        }
    }
}

impl Default for TechFileAnalyzer {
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
    fn test_analyzer_creation() {
        let analyzer = TechFileAnalyzer::new();
        assert_eq!(analyzer.thresholds.cpu_warning, 70.0);
    }

    #[test]
    fn test_overly_permissive_detection() {
        let analyzer = TechFileAnalyzer::new();
        let rule = ParsedSecurityRule {
            name: "test-rule".to_string(),
            uuid: None,
            position: 1,
            device_group: None,
            vsys: "vsys1".to_string(),
            rule_type: "universal".to_string(),
            source_zones: vec!["any".to_string()],
            source_addresses: vec!["any".to_string()],
            source_users: vec![],
            destination_zones: vec!["any".to_string()],
            destination_addresses: vec!["any".to_string()],
            applications: vec!["any".to_string()],
            services: vec!["any".to_string()],
            action: "allow".to_string(),
            log_start: false,
            log_end: false,
            log_setting: None,
            profile_setting: None,
            disabled: false,
            description: None,
            tags: vec![],
            hit_count: None,
            last_hit_time: None,
        };

        assert!(analyzer.is_overly_permissive(&rule));
    }

    #[test]
    fn test_score_calculation() {
        let analyzer = TechFileAnalyzer::new();
        let findings = vec![];
        let data = ParsedTechData::default();
        let score = analyzer.calculate_score(&findings, &data);
        assert_eq!(score.overall, 100);
        assert_eq!(score.grade, HealthGrade::A);
    }
}
