// ═══════════════════════════════════════════════════════════════════════════════
// Tech Analyzer Comparator - Tech Support File Comparison
// ═══════════════════════════════════════════════════════════════════════════════

use std::collections::HashSet;

use super::models::*;

/// Tech File Comparator - Compares two tech support file analyses
pub struct TechFileComparator;

impl TechFileComparator {
    pub fn new() -> Self {
        Self
    }

    /// Compare two analysis results
    pub fn compare(&self, baseline: &AnalysisResults, comparison: &AnalysisResults) -> ComparisonResult {
        let config_differences = self.find_config_differences(baseline, comparison);
        let policy_changes = self.find_policy_changes(baseline, comparison);
        let (new_findings, resolved_findings) = self.compare_findings(baseline, comparison);
        let score_delta = self.calculate_score_delta(baseline, comparison);

        let summary = self.generate_summary(
            &config_differences,
            &policy_changes,
            &new_findings,
            &resolved_findings,
            &score_delta,
        );

        ComparisonResult {
            baseline_id: baseline.session_id.clone(),
            comparison_id: comparison.session_id.clone(),
            baseline_hostname: baseline.firewall_info.as_ref().map(|f| f.hostname.clone()),
            comparison_hostname: comparison.firewall_info.as_ref().map(|f| f.hostname.clone()),
            baseline_timestamp: baseline.started_at,
            comparison_timestamp: comparison.started_at,
            config_differences,
            policy_changes,
            new_findings,
            resolved_findings,
            score_delta,
            summary,
        }
    }

    /// Find configuration differences between two analyses
    fn find_config_differences(&self, baseline: &AnalysisResults, comparison: &AnalysisResults) -> Vec<ConfigDifference> {
        let mut differences = Vec::new();

        // Compare firewall info
        if let (Some(base_fw), Some(comp_fw)) = (&baseline.firewall_info, &comparison.firewall_info) {
            if base_fw.sw_version != comp_fw.sw_version {
                differences.push(ConfigDifference {
                    path: "/system/software-version".to_string(),
                    diff_type: DiffType::Modified,
                    category: AnalysisCategory::SystemConfiguration,
                    old_value: Some(base_fw.sw_version.clone()),
                    new_value: Some(comp_fw.sw_version.clone()),
                    description: format!(
                        "Software version changed from {} to {}",
                        base_fw.sw_version, comp_fw.sw_version
                    ),
                });
            }

            if base_fw.app_version != comp_fw.app_version {
                differences.push(ConfigDifference {
                    path: "/content/app-version".to_string(),
                    diff_type: DiffType::Modified,
                    category: AnalysisCategory::ContentVersions,
                    old_value: base_fw.app_version.clone(),
                    new_value: comp_fw.app_version.clone(),
                    description: "Application content version changed".to_string(),
                });
            }

            if base_fw.threat_version != comp_fw.threat_version {
                differences.push(ConfigDifference {
                    path: "/content/threat-version".to_string(),
                    diff_type: DiffType::Modified,
                    category: AnalysisCategory::ContentVersions,
                    old_value: base_fw.threat_version.clone(),
                    new_value: comp_fw.threat_version.clone(),
                    description: "Threat content version changed".to_string(),
                });
            }

            if base_fw.hostname != comp_fw.hostname {
                differences.push(ConfigDifference {
                    path: "/system/hostname".to_string(),
                    diff_type: DiffType::Modified,
                    category: AnalysisCategory::SystemConfiguration,
                    old_value: Some(base_fw.hostname.clone()),
                    new_value: Some(comp_fw.hostname.clone()),
                    description: "Hostname changed".to_string(),
                });
            }
        }

        // Compare interfaces
        let base_ifaces: HashSet<_> = baseline.parsed_data.interfaces.iter()
            .map(|i| &i.name)
            .collect();
        let comp_ifaces: HashSet<_> = comparison.parsed_data.interfaces.iter()
            .map(|i| &i.name)
            .collect();

        for iface in comp_ifaces.difference(&base_ifaces) {
            differences.push(ConfigDifference {
                path: format!("/network/interface/{}", iface),
                diff_type: DiffType::Added,
                category: AnalysisCategory::InterfaceConfiguration,
                old_value: None,
                new_value: Some(iface.to_string()),
                description: format!("Interface {} added", iface),
            });
        }

        for iface in base_ifaces.difference(&comp_ifaces) {
            differences.push(ConfigDifference {
                path: format!("/network/interface/{}", iface),
                diff_type: DiffType::Removed,
                category: AnalysisCategory::InterfaceConfiguration,
                old_value: Some(iface.to_string()),
                new_value: None,
                description: format!("Interface {} removed", iface),
            });
        }

        // Compare zones
        let base_zones: HashSet<_> = baseline.parsed_data.zones.iter()
            .map(|z| &z.name)
            .collect();
        let comp_zones: HashSet<_> = comparison.parsed_data.zones.iter()
            .map(|z| &z.name)
            .collect();

        for zone in comp_zones.difference(&base_zones) {
            differences.push(ConfigDifference {
                path: format!("/zone/{}", zone),
                diff_type: DiffType::Added,
                category: AnalysisCategory::ZoneConfiguration,
                old_value: None,
                new_value: Some(zone.to_string()),
                description: format!("Zone {} added", zone),
            });
        }

        for zone in base_zones.difference(&comp_zones) {
            differences.push(ConfigDifference {
                path: format!("/zone/{}", zone),
                diff_type: DiffType::Removed,
                category: AnalysisCategory::ZoneConfiguration,
                old_value: Some(zone.to_string()),
                new_value: None,
                description: format!("Zone {} removed", zone),
            });
        }

        differences
    }

    /// Find security policy changes
    fn find_policy_changes(&self, baseline: &AnalysisResults, comparison: &AnalysisResults) -> Vec<PolicyChange> {
        let mut changes = Vec::new();

        let base_rules: HashSet<_> = baseline.parsed_data.security_policies.iter()
            .map(|r| &r.name)
            .collect();
        let comp_rules: HashSet<_> = comparison.parsed_data.security_policies.iter()
            .map(|r| &r.name)
            .collect();

        // Added rules
        for rule_name in comp_rules.difference(&base_rules) {
            if let Some(rule) = comparison.parsed_data.security_policies.iter().find(|r| &r.name == *rule_name) {
                changes.push(PolicyChange {
                    change_type: DiffType::Added,
                    policy_type: "security".to_string(),
                    policy_name: rule_name.to_string(),
                    details: format!(
                        "New rule: {} -> {} ({})",
                        rule.source_zones.join(","),
                        rule.destination_zones.join(","),
                        rule.action
                    ),
                });
            }
        }

        // Removed rules
        for rule_name in base_rules.difference(&comp_rules) {
            changes.push(PolicyChange {
                change_type: DiffType::Removed,
                policy_type: "security".to_string(),
                policy_name: rule_name.to_string(),
                details: "Rule removed".to_string(),
            });
        }

        // Modified rules (same name, different config)
        for rule_name in base_rules.intersection(&comp_rules) {
            let base_rule = baseline.parsed_data.security_policies.iter().find(|r| &r.name == *rule_name);
            let comp_rule = comparison.parsed_data.security_policies.iter().find(|r| &r.name == *rule_name);

            if let (Some(base), Some(comp)) = (base_rule, comp_rule) {
                let mut diffs = Vec::new();

                if base.action != comp.action {
                    diffs.push(format!("action: {} -> {}", base.action, comp.action));
                }
                if base.disabled != comp.disabled {
                    diffs.push(format!("disabled: {} -> {}", base.disabled, comp.disabled));
                }
                if base.log_end != comp.log_end {
                    diffs.push(format!("log-end: {} -> {}", base.log_end, comp.log_end));
                }
                if base.profile_setting != comp.profile_setting {
                    diffs.push(format!(
                        "profile: {:?} -> {:?}",
                        base.profile_setting, comp.profile_setting
                    ));
                }

                if !diffs.is_empty() {
                    changes.push(PolicyChange {
                        change_type: DiffType::Modified,
                        policy_type: "security".to_string(),
                        policy_name: rule_name.to_string(),
                        details: diffs.join(", "),
                    });
                }
            }
        }

        changes
    }

    /// Compare findings between two analyses
    fn compare_findings(&self, baseline: &AnalysisResults, comparison: &AnalysisResults) -> (Vec<TechFinding>, Vec<TechFinding>) {
        let base_ids: HashSet<_> = baseline.findings.iter()
            .map(|f| (&f.finding_type, &f.title))
            .collect();
        let comp_ids: HashSet<_> = comparison.findings.iter()
            .map(|f| (&f.finding_type, &f.title))
            .collect();

        // New findings in comparison
        let new_findings: Vec<_> = comparison.findings.iter()
            .filter(|f| !base_ids.contains(&(&f.finding_type, &f.title)))
            .cloned()
            .collect();

        // Resolved findings (in baseline but not in comparison)
        let resolved_findings: Vec<_> = baseline.findings.iter()
            .filter(|f| !comp_ids.contains(&(&f.finding_type, &f.title)))
            .cloned()
            .collect();

        (new_findings, resolved_findings)
    }

    /// Calculate score delta between analyses
    fn calculate_score_delta(&self, baseline: &AnalysisResults, comparison: &AnalysisResults) -> ScoreDelta {
        let (base_overall, base_health, base_security, base_compliance, base_util) =
            baseline.score.as_ref()
                .map(|s| (s.overall as i16, s.health_score as i16, s.security_score as i16, s.compliance_score as i16, s.utilization_score as i16))
                .unwrap_or((100, 100, 100, 100, 100));

        let (comp_overall, comp_health, comp_security, comp_compliance, comp_util) =
            comparison.score.as_ref()
                .map(|s| (s.overall as i16, s.health_score as i16, s.security_score as i16, s.compliance_score as i16, s.utilization_score as i16))
                .unwrap_or((100, 100, 100, 100, 100));

        ScoreDelta {
            overall_delta: (comp_overall - base_overall) as i8,
            health_delta: (comp_health - base_health) as i8,
            security_delta: (comp_security - base_security) as i8,
            compliance_delta: (comp_compliance - base_compliance) as i8,
            utilization_delta: (comp_util - base_util) as i8,
        }
    }

    /// Generate comparison summary
    fn generate_summary(
        &self,
        config_diffs: &[ConfigDifference],
        policy_changes: &[PolicyChange],
        new_findings: &[TechFinding],
        resolved_findings: &[TechFinding],
        score_delta: &ScoreDelta,
    ) -> ComparisonSummary {
        let total_differences = config_diffs.len() + policy_changes.len();

        let critical_changes = new_findings.iter()
            .filter(|f| f.severity == Severity::Critical || f.severity == Severity::High)
            .count();

        let recommendation = if score_delta.overall_delta < -10 {
            "Significant degradation detected. Review new critical/high findings immediately.".to_string()
        } else if score_delta.overall_delta > 10 {
            "Improvement detected. Continue monitoring to ensure stability.".to_string()
        } else if new_findings.iter().any(|f| f.severity == Severity::Critical) {
            "New critical findings require immediate attention.".to_string()
        } else if resolved_findings.len() > new_findings.len() {
            "Progress made - more issues resolved than introduced.".to_string()
        } else {
            "Stable configuration with minor changes.".to_string()
        };

        let risk_assessment = if critical_changes > 0 {
            "HIGH - Critical security issues introduced".to_string()
        } else if score_delta.security_delta < -15 {
            "MEDIUM - Security posture degraded".to_string()
        } else if total_differences > 20 {
            "MEDIUM - Significant configuration drift".to_string()
        } else {
            "LOW - Minor changes detected".to_string()
        };

        ComparisonSummary {
            total_differences,
            critical_changes,
            new_issues_count: new_findings.len(),
            resolved_issues_count: resolved_findings.len(),
            recommendation,
            risk_assessment,
        }
    }
}

impl Default for TechFileComparator {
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
    fn test_comparator_creation() {
        let _comparator = TechFileComparator::new();
        // Basic test - comparator should be created
        assert!(true);
    }

    #[test]
    fn test_score_delta_calculation() {
        let comparator = TechFileComparator::new();

        let baseline = AnalysisResults {
            session_id: "baseline".to_string(),
            tech_file: TechSupportFile {
                id: "1".to_string(),
                filename: "test.tgz".to_string(),
                file_path: "/tmp/test.tgz".to_string(),
                extracted_path: None,
                file_size_bytes: 0,
                extracted_size_bytes: 0,
                file_count: 0,
                capture_timestamp: None,
                firewall_info: None,
                extraction_status: ExtractionStatus::Completed,
            },
            firewall_info: None,
            status: AnalysisStatus::Completed,
            started_at: chrono::Utc::now(),
            completed_at: Some(chrono::Utc::now()),
            category_results: std::collections::HashMap::new(),
            findings: vec![],
            score: Some(TechAnalysisScore {
                overall: 80,
                grade: HealthGrade::B,
                health_score: 85,
                security_score: 75,
                compliance_score: 80,
                utilization_score: 80,
                category_breakdown: std::collections::HashMap::new(),
                contributing_factors: vec![],
                calculated_at: chrono::Utc::now(),
            }),
            parsed_data: ParsedTechData::default(),
            cli_data: crate::pa::techanalyzer::cli_parser::CliParsedData::default(),
            error_message: None,
        };

        let comparison = AnalysisResults {
            score: Some(TechAnalysisScore {
                overall: 90,
                grade: HealthGrade::A,
                health_score: 95,
                security_score: 85,
                compliance_score: 90,
                utilization_score: 90,
                category_breakdown: std::collections::HashMap::new(),
                contributing_factors: vec![],
                calculated_at: chrono::Utc::now(),
            }),
            ..baseline.clone()
        };

        let delta = comparator.calculate_score_delta(&baseline, &comparison);
        assert_eq!(delta.overall_delta, 10);
        assert_eq!(delta.health_delta, 10);
        assert_eq!(delta.security_delta, 10);
    }
}
