// =============================================================================
// Policy Hygiene Enterprise Engine
// Version: 2.0.0
// Description: Enterprise-grade analysis engine with comprehensive detection
// =============================================================================

use crate::shared::models::*;
use crate::pa::shadowing::{AddressSet, ServiceSet, RuleMatchSpace, ServiceDefinition};
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use tokio::sync::RwLock;
use tracing::{info, warn, instrument};

// =============================================================================
// Group Resolver with Caching
// =============================================================================

#[derive(Debug, Clone)]
pub struct CachedResolver {
    address_objects: HashMap<String, (String, String)>, // name -> (type, value)
    address_groups: HashMap<String, Vec<String>>,
    service_objects: HashMap<String, ServiceDefinition>,
    service_groups: HashMap<String, Vec<String>>,
    application_groups: HashMap<String, Vec<String>>,
    dynamic_address_groups: HashSet<String>,
    cache_timestamp: DateTime<Utc>,
}

// ServiceDefinition is now imported from shadowing module

impl CachedResolver {
    pub fn new() -> Self {
        Self {
            address_objects: HashMap::new(),
            address_groups: HashMap::new(),
            service_objects: HashMap::new(),
            service_groups: HashMap::new(),
            application_groups: HashMap::new(),
            dynamic_address_groups: HashSet::new(),
            cache_timestamp: Utc::now(),
        }
    }

    pub fn with_data(
        address_objects: HashMap<String, (String, String)>,
        address_groups: HashMap<String, Vec<String>>,
        service_objects: HashMap<String, ServiceDefinition>,
        service_groups: HashMap<String, Vec<String>>,
        application_groups: HashMap<String, Vec<String>>,
        dynamic_address_groups: HashSet<String>,
    ) -> Self {
        Self {
            address_objects,
            address_groups,
            service_objects,
            service_groups,
            application_groups,
            dynamic_address_groups,
            cache_timestamp: Utc::now(),
        }
    }

    pub fn expand_addresses(&self, names: &[String]) -> AddressSet {
        AddressSet::from_strings_with_types(names, &self.address_objects, &self.address_groups)
    }

    pub fn expand_services(&self, names: &[String]) -> ServiceSet {
        ServiceSet::from_strings_with_objects(names, &self.service_objects, &self.service_groups)
    }

    pub fn is_dynamic_group(&self, name: &str) -> bool {
        self.dynamic_address_groups.contains(name)
    }

    pub fn get_address_group_members(&self, name: &str) -> Option<&Vec<String>> {
        self.address_groups.get(name)
    }

    pub fn get_service_group_members(&self, name: &str) -> Option<&Vec<String>> {
        self.service_groups.get(name)
    }
}

// =============================================================================
// Hygiene Analysis Engine
// =============================================================================

pub struct HygieneEngine {
    config: HygieneConfig,
    resolver: Arc<RwLock<CachedResolver>>,
    compiled_patterns: CompiledPatterns,
}

struct CompiledPatterns {
    name_regex: Regex,
    exclude_name_regex: Regex,
    temp_patterns: Vec<Regex>,
    test_patterns: Vec<Regex>,
    protected_patterns: Vec<Regex>,
    owner_tag_pattern: Regex,
    ticket_tag_pattern: Regex,
    expiration_tag_pattern: Regex,
}

impl CompiledPatterns {
    fn new(config: &HygieneConfig) -> Result<Self> {
        Ok(Self {
            name_regex: Regex::new(&config.lint_config.name_regex)
                .context("Invalid name_regex pattern")?,
            exclude_name_regex: Regex::new(&config.cold_policy.exclude_name_re)
                .context("Invalid exclude_name_re pattern")?,
            temp_patterns: config.lifecycle_config.temp_tag_patterns
                .iter()
                .filter_map(|p| Regex::new(p).ok())
                .collect(),
            test_patterns: config.lifecycle_config.test_tag_patterns
                .iter()
                .filter_map(|p| Regex::new(p).ok())
                .collect(),
            protected_patterns: config.lifecycle_config.protected_tag_patterns
                .iter()
                .filter_map(|p| Regex::new(p).ok())
                .collect(),
            owner_tag_pattern: Regex::new(r"(?i)^owner[-_:]").unwrap(),
            ticket_tag_pattern: Regex::new(r"(?i)^(ticket|jira|issue|cr|change)[-_:]").unwrap(),
            expiration_tag_pattern: Regex::new(r"(?i)^(exp|expire|expires|expiration)[-_:]").unwrap(),
        })
    }
}

impl HygieneEngine {
    pub fn new(config: HygieneConfig) -> Result<Self> {
        let compiled_patterns = CompiledPatterns::new(&config)?;
        Ok(Self {
            config,
            resolver: Arc::new(RwLock::new(CachedResolver::new())),
            compiled_patterns,
        })
    }

    pub async fn set_resolver(&self, resolver: CachedResolver) {
        let mut guard = self.resolver.write().await;
        *guard = resolver;
    }

    // =========================================================================
    // Main Analysis Entry Point
    // =========================================================================

    #[instrument(skip(self, rules, hit_data, progress_callback))]
    pub async fn run_analysis<F>(
        &self,
        device_id: i64,
        device_group: &str,
        scope: &str,
        rules: &[SecurityRule],
        hit_data: &HashMap<String, RuleHitData>,
        analysis_types: &[AnalysisType],
        progress_callback: F,
    ) -> Result<HygieneResponse>
    where
        F: Fn(HygieneProgress) + Send + Sync,
    {
        let start_time = std::time::Instant::now();
        info!(
            "Starting hygiene analysis for device {} device_group {} scope {} with {} rules",
            device_id, device_group, scope, rules.len()
        );

        let mut reports = HygieneReports::default();
        let mut severity_breakdown = SeverityBreakdown::default();
        let mut warnings = Vec::new();

        let should_analyze = |t: AnalysisType| {
            analysis_types.is_empty() || 
            analysis_types.contains(&AnalysisType::All) || 
            analysis_types.contains(&t)
        };

        let total_phases = analysis_types.len().max(5);
        let mut current_phase = 0;

        // Phase 1: Overlap Analysis
        if should_analyze(AnalysisType::Overlap) {
            current_phase += 1;
            progress_callback(HygieneProgress {
                device_group: device_group.to_string(),
                scope: scope.to_string(),
                phase: AnalysisPhase::AnalyzingOverlap,
                step: "Analyzing rule overlaps and shadows...".to_string(),
                pct: (current_phase as f32 / total_phases as f32) * 100.0,
                rules_processed: 0,
                total_rules: rules.len(),
                current_analysis: Some(AnalysisType::Overlap),
                elapsed_ms: start_time.elapsed().as_millis() as u64,
                estimated_remaining_ms: None,
            });

            let overlap_results = self.analyze_overlaps(device_id, scope, rules, hit_data).await?;
            for report in &overlap_results {
                let severity = self.overlap_to_severity(report);
                severity_breakdown.increment(severity);
            }
            reports.overlap = overlap_results;
        }

        // Phase 2: Unused Rules Analysis
        if should_analyze(AnalysisType::Unused) {
            current_phase += 1;
            progress_callback(HygieneProgress {
                device_group: device_group.to_string(),
                scope: scope.to_string(),
                phase: AnalysisPhase::AnalyzingUnused,
                step: "Analyzing unused and cold rules...".to_string(),
                pct: (current_phase as f32 / total_phases as f32) * 100.0,
                rules_processed: 0,
                total_rules: rules.len(),
                current_analysis: Some(AnalysisType::Unused),
                elapsed_ms: start_time.elapsed().as_millis() as u64,
                estimated_remaining_ms: None,
            });

            let unused_results = self.analyze_unused(device_id, scope, rules, hit_data).await?;
            for report in &unused_results {
                let severity = self.unused_to_severity(report);
                severity_breakdown.increment(severity);
            }
            reports.unused = unused_results;
        }

        // Phase 3: Lint Analysis
        if should_analyze(AnalysisType::Lint) {
            current_phase += 1;
            progress_callback(HygieneProgress {
                device_group: device_group.to_string(),
                scope: scope.to_string(),
                phase: AnalysisPhase::AnalyzingLint,
                step: "Checking best practices and lint rules...".to_string(),
                pct: (current_phase as f32 / total_phases as f32) * 100.0,
                rules_processed: 0,
                total_rules: rules.len(),
                current_analysis: Some(AnalysisType::Lint),
                elapsed_ms: start_time.elapsed().as_millis() as u64,
                estimated_remaining_ms: None,
            });

            let lint_results = self.analyze_lint(device_id, scope, rules).await?;
            for report in &lint_results {
                severity_breakdown.increment(report.severity);
            }
            reports.lint = lint_results;
        }

        // Phase 4: Lifecycle Analysis
        if should_analyze(AnalysisType::Lifecycle) {
            current_phase += 1;
            progress_callback(HygieneProgress {
                device_group: device_group.to_string(),
                scope: scope.to_string(),
                phase: AnalysisPhase::AnalyzingLifecycle,
                step: "Analyzing policy lifecycle...".to_string(),
                pct: (current_phase as f32 / total_phases as f32) * 100.0,
                rules_processed: 0,
                total_rules: rules.len(),
                current_analysis: Some(AnalysisType::Lifecycle),
                elapsed_ms: start_time.elapsed().as_millis() as u64,
                estimated_remaining_ms: None,
            });

            let lifecycle_results = self.analyze_lifecycle(device_id, scope, rules, hit_data).await?;
            for report in &lifecycle_results {
                severity_breakdown.increment(report.priority);
            }
            reports.lifecycle = lifecycle_results;
        }

        // Phase 5: Compliance Analysis
        if should_analyze(AnalysisType::Compliance) {
            current_phase += 1;
            progress_callback(HygieneProgress {
                device_group: device_group.to_string(),
                scope: scope.to_string(),
                phase: AnalysisPhase::AnalyzingCompliance,
                step: "Checking compliance requirements...".to_string(),
                pct: (current_phase as f32 / total_phases as f32) * 100.0,
                rules_processed: 0,
                total_rules: rules.len(),
                current_analysis: Some(AnalysisType::Compliance),
                elapsed_ms: start_time.elapsed().as_millis() as u64,
                estimated_remaining_ms: None,
            });

            let compliance_results = self.analyze_compliance(device_id, scope, rules).await?;
            for report in &compliance_results {
                severity_breakdown.increment(report.severity);
            }
            reports.compliance = compliance_results;
        }

        // Extract unique tags
        let unique_tags = self.extract_tag_catalog(rules);

        // Calculate health scores
        let health_scores = self.calculate_health_scores(rules, &reports);

        // Build top issues
        let top_issues = self.build_top_issues(&reports, &severity_breakdown);

        // Count enabled/disabled rules
        let enabled_count = rules.iter().filter(|r| !r.disabled).count();
        let disabled_count = rules.len() - enabled_count;

        let summary = HygieneSummary {
            device_id,
            scope: scope.to_string(),
            device_group: device_group.to_string(),
            generated_at: Utc::now(),
            analysis_duration_ms: start_time.elapsed().as_millis() as u64,
            overlap_count: reports.overlap.len(),
            unused_count: reports.unused.len(),
            lint_count: reports.lint.len(),
            lifecycle_count: reports.lifecycle.len(),
            compliance_count: reports.compliance.len(),
            total_rule_count: rules.len(),
            enabled_rule_count: enabled_count,
            disabled_rule_count: disabled_count,
            severity_breakdown,
            health_scores,
            trend: None, // TODO: Load previous run and calculate trend
            top_issues,
        };

        progress_callback(HygieneProgress {
            device_group: device_group.to_string(),
            scope: scope.to_string(),
            phase: AnalysisPhase::Complete,
            step: "Analysis complete".to_string(),
            pct: 100.0,
            rules_processed: rules.len(),
            total_rules: rules.len(),
            current_analysis: None,
            elapsed_ms: start_time.elapsed().as_millis() as u64,
            estimated_remaining_ms: Some(0),
        });

        info!(
            "Hygiene analysis complete: {} overlaps, {} unused, {} lint, {} lifecycle, {} compliance in {}ms",
            reports.overlap.len(),
            reports.unused.len(),
            reports.lint.len(),
            reports.lifecycle.len(),
            reports.compliance.len(),
            start_time.elapsed().as_millis()
        );

        Ok(HygieneResponse {
            summary,
            reports,
            unique_tags,
            warnings,
        })
    }

    // =========================================================================
    // Overlap/Shadowing Analysis
    // =========================================================================

    async fn analyze_overlaps(
        &self,
        device_id: i64,
        scope: &str,
        rules: &[SecurityRule],
        hit_data: &HashMap<String, RuleHitData>,
    ) -> Result<Vec<OverlapReport>> {
        let mut overlaps = Vec::new();
        let resolver = self.resolver.read().await;
        
        let enabled_rules: Vec<_> = if self.config.overlap_config.skip_disabled_rules {
            rules.iter().filter(|r| !r.disabled).collect()
        } else {
            rules.iter().collect()
        };

        // Build match spaces for all rules
        let mut match_spaces: Vec<(usize, &SecurityRule, RuleMatchSpace)> = Vec::new();
        for (idx, rule) in enabled_rules.iter().enumerate() {
            let match_space = self.build_match_space(rule, &resolver);
            match_spaces.push((idx, *rule, match_space));
        }

        // Pairwise comparison (O(n²) but with early termination)
        let max_pairs = self.config.overlap_config.max_rule_pairs;
        let mut pair_count = 0;

        for i in 0..match_spaces.len() {
            if pair_count >= max_pairs {
                warn!("Reached maximum rule pairs limit ({}), stopping overlap analysis", max_pairs);
                break;
            }

            for j in (i + 1)..match_spaces.len() {
                pair_count += 1;
                if pair_count >= max_pairs {
                    break;
                }

                let (idx_a, rule_a, space_a) = &match_spaces[i];
                let (idx_b, rule_b, space_b) = &match_spaces[j];

                // Check for various overlap types
                if let Some(overlap) = self.detect_overlap(
                    device_id,
                    scope,
                    rule_a,
                    space_a,
                    rule_b,
                    space_b,
                    hit_data,
                ) {
                    overlaps.push(overlap);
                }
            }
        }

        // Sort by impact score (highest first)
        overlaps.sort_by(|a, b| {
            b.impact_score.partial_cmp(&a.impact_score).unwrap_or(std::cmp::Ordering::Equal)
        });

        Ok(overlaps)
    }

    fn build_match_space(&self, rule: &SecurityRule, resolver: &CachedResolver) -> RuleMatchSpace {
        RuleMatchSpace {
            from_zones: rule.from_zones.iter().cloned().collect(),
            to_zones: rule.to_zones.iter().cloned().collect(),
            src_addresses: resolver.expand_addresses(&rule.src),
            dst_addresses: resolver.expand_addresses(&rule.dst),
            services: resolver.expand_services(&rule.services),
            apps: rule.apps.iter().cloned().collect(),
            source_users: rule.src_users.iter().cloned().collect(),
            url_categories: rule.categories.iter().cloned().collect(),
            schedule: rule.schedule.clone(),
        }
    }

    fn detect_overlap(
        &self,
        device_id: i64,
        scope: &str,
        rule_a: &SecurityRule,
        space_a: &RuleMatchSpace,
        rule_b: &SecurityRule,
        space_b: &RuleMatchSpace,
        hit_data: &HashMap<String, RuleHitData>,
    ) -> Option<OverlapReport> {
        let pos_a = rule_a.position.unwrap_or(0);
        let pos_b = rule_b.position.unwrap_or(0);

        // Determine which rule comes first (shadower) and which comes after (shadowed)
        let (earlier_rule, earlier_space, later_rule, later_space) = if pos_a < pos_b {
            (rule_a, space_a, rule_b, space_b)
            } else {
            (rule_b, space_b, rule_a, space_a)
        };

        // Check if earlier rule completely contains later rule (full shadow)
        if earlier_space.contains(later_space) {
            let overlap_type = if earlier_rule.action == later_rule.action {
                OverlapType::Redundant
            } else {
                OverlapType::FullShadow
            };

            let impact_score = self.calculate_impact_score(later_rule, hit_data);
            let dims = self.get_overlap_dimensions(earlier_space, later_space);

            return Some(OverlapReport {
                    id: 0,
                device_id,
                    scope: scope.to_string(),
                generated_at: Utc::now(),
                shadowed_rule: later_rule.name.clone(),
                shadowed_pos: later_rule.position.unwrap_or(0),
                shadowed_uuid: later_rule.uuid.clone(),
                shadowed_action: later_rule.action.clone(),
                by_rule: earlier_rule.name.clone(),
                by_pos: earlier_rule.position.unwrap_or(0),
                by_uuid: earlier_rule.uuid.clone(),
                by_action: earlier_rule.action.clone(),
                overlap_type,
                dims,
                overlap_percentage: 1.0,
                impact_score,
                estimated_affected_traffic: hit_data.get(&later_rule.name).map(|h| h.total_hits),
                why: format!(
                    "Rule '{}' at position {} completely shadows rule '{}' at position {} - all traffic matching the later rule will be handled by the earlier rule",
                    earlier_rule.name, earlier_rule.position.unwrap_or(0),
                    later_rule.name, later_rule.position.unwrap_or(0)
                ),
                details: OverlapDetails {
                    zones_overlap: true,
                    src_overlap: true,
                    dst_overlap: true,
                    services_overlap: true,
                    apps_overlap: true,
                    users_overlap: true,
                    categories_overlap: true,
                    schedule_conflict: false,
                    action_differs: earlier_rule.action != later_rule.action,
                },
                recommendation: if earlier_rule.action != later_rule.action {
                    Recommendation::Review
                } else {
                    Recommendation::Delete
                },
                auto_fix_available: earlier_rule.action == later_rule.action,
            });
        }

        // Check for partial overlap
        if self.config.overlap_config.detect_partial_overlap && earlier_space.overlaps(later_space) {
            let overlap_pct = self.estimate_overlap_percentage(earlier_space, later_space);
            
            if overlap_pct >= self.config.overlap_config.min_overlap_threshold {
                let overlap_type = if earlier_rule.action != later_rule.action {
                    OverlapType::Conflict
                } else {
                    OverlapType::PartialOverlap
                };

                let impact_score = self.calculate_impact_score(later_rule, hit_data) * overlap_pct;
                let dims = self.get_overlap_dimensions(earlier_space, later_space);

                return Some(OverlapReport {
                    id: 0,
                    device_id,
                    scope: scope.to_string(),
                    generated_at: Utc::now(),
                    shadowed_rule: later_rule.name.clone(),
                    shadowed_pos: later_rule.position.unwrap_or(0),
                    shadowed_uuid: later_rule.uuid.clone(),
                    shadowed_action: later_rule.action.clone(),
                    by_rule: earlier_rule.name.clone(),
                    by_pos: earlier_rule.position.unwrap_or(0),
                    by_uuid: earlier_rule.uuid.clone(),
                    by_action: earlier_rule.action.clone(),
                    overlap_type,
                    dims,
                    overlap_percentage: overlap_pct,
                    impact_score,
                    estimated_affected_traffic: hit_data.get(&later_rule.name)
                        .map(|h| (h.total_hits as f64 * overlap_pct) as u64),
                    why: format!(
                        "Rule '{}' at position {} partially overlaps with rule '{}' at position {} ({:.0}% overlap)",
                        earlier_rule.name, earlier_rule.position.unwrap_or(0),
                        later_rule.name, later_rule.position.unwrap_or(0),
                        overlap_pct * 100.0
                    ),
                    details: OverlapDetails {
                        zones_overlap: !earlier_space.from_zones.is_disjoint(&later_space.from_zones),
                        src_overlap: earlier_space.src_addresses.overlaps(&later_space.src_addresses),
                        dst_overlap: earlier_space.dst_addresses.overlaps(&later_space.dst_addresses),
                        services_overlap: earlier_space.services.overlaps(&later_space.services),
                        apps_overlap: !earlier_space.apps.is_disjoint(&later_space.apps),
                        users_overlap: !earlier_space.source_users.is_disjoint(&later_space.source_users),
                        categories_overlap: !earlier_space.url_categories.is_disjoint(&later_space.url_categories),
                        schedule_conflict: false,
                        action_differs: earlier_rule.action != later_rule.action,
                    },
                    recommendation: if earlier_rule.action != later_rule.action {
                        Recommendation::Review
                    } else {
                        Recommendation::Merge
                    },
                    auto_fix_available: false,
                });
            }
        }

        None
    }

    fn get_overlap_dimensions(
        &self,
        space_a: &RuleMatchSpace,
        space_b: &RuleMatchSpace,
    ) -> Vec<OverlapDimension> {
        let mut dims = Vec::new();

        // Zones
        if !space_a.from_zones.is_disjoint(&space_b.from_zones) {
            dims.push(OverlapDimension {
                dimension: "from_zones".to_string(),
                overlap_type: self.classify_set_overlap(&space_a.from_zones, &space_b.from_zones),
                self_values: space_a.from_zones.iter().cloned().collect(),
                other_values: space_b.from_zones.iter().cloned().collect(),
            });
        }

        if !space_a.to_zones.is_disjoint(&space_b.to_zones) {
            dims.push(OverlapDimension {
                dimension: "to_zones".to_string(),
                overlap_type: self.classify_set_overlap(&space_a.to_zones, &space_b.to_zones),
                self_values: space_a.to_zones.iter().cloned().collect(),
                other_values: space_b.to_zones.iter().cloned().collect(),
            });
        }

        // Add more dimensions as needed
        dims
    }

    fn classify_set_overlap(&self, a: &HashSet<String>, b: &HashSet<String>) -> DimensionOverlapType {
        if a == b {
            DimensionOverlapType::Identical
        } else if a.is_superset(b) {
            DimensionOverlapType::SelfContainsOther
        } else if b.is_superset(a) {
            DimensionOverlapType::OtherContainsSelf
        } else if a.is_disjoint(b) {
            DimensionOverlapType::Disjoint
        } else {
            DimensionOverlapType::Overlapping
        }
    }

    fn estimate_overlap_percentage(
        &self,
        space_a: &RuleMatchSpace,
        space_b: &RuleMatchSpace,
    ) -> f64 {
        // Simplified estimation - average of dimension overlaps
        let mut overlap_sum = 0.0;
        let mut dim_count = 0;

        // Zones
        let zones_overlap = self.set_overlap_ratio(&space_a.from_zones, &space_b.from_zones);
        overlap_sum += zones_overlap;
        dim_count += 1;

        let to_zones_overlap = self.set_overlap_ratio(&space_a.to_zones, &space_b.to_zones);
        overlap_sum += to_zones_overlap;
        dim_count += 1;

        // Apps
        if !space_a.apps.is_empty() && !space_b.apps.is_empty() {
            let apps_overlap = self.set_overlap_ratio(&space_a.apps, &space_b.apps);
            overlap_sum += apps_overlap;
            dim_count += 1;
        }

        if dim_count > 0 {
            overlap_sum / dim_count as f64
        } else {
            0.0
        }
    }

    fn set_overlap_ratio(&self, a: &HashSet<String>, b: &HashSet<String>) -> f64 {
        if a.is_empty() || b.is_empty() {
            return 1.0; // Empty = any = always overlaps
        }
        
        let intersection = a.intersection(b).count();
        let union = a.union(b).count();
        
        if union == 0 {
            0.0
        } else {
            intersection as f64 / union as f64
        }
    }

    fn calculate_impact_score(
        &self,
        rule: &SecurityRule,
        hit_data: &HashMap<String, RuleHitData>,
    ) -> f64 {
        if !self.config.overlap_config.use_hit_data_for_impact {
            return 0.5; // Default medium impact if not using hit data
        }

        let hit_info = match hit_data.get(&rule.name) {
            Some(info) => info,
            None => return 0.3, // Low-medium if no hit data
        };

        let now = Utc::now();
        
        // Recency score (more recent = higher impact)
        let recency_score = if let Some(last_hit) = hit_info.last_hit {
            let days_since_hit = (now - last_hit).num_days().max(0) as f64;
            (1.0 - (days_since_hit / 90.0).min(1.0)).max(0.0)
        } else {
            0.0
        };

        // Volume score (more hits = higher impact)
        let volume_score = if hit_info.total_hits > 0 {
            let daily_avg = hit_info.total_hits as f64 / 90.0;
            (daily_avg / 1000.0).min(1.0) // Cap at 1000 hits/day = 1.0
        } else {
            0.0
        };

        // Weighted combination
        let recency_weight = self.config.overlap_config.recency_weight;
        let volume_weight = self.config.overlap_config.volume_weight;

        (recency_score * recency_weight + volume_score * volume_weight).min(1.0)
    }

    fn overlap_to_severity(&self, report: &OverlapReport) -> Severity {
        match report.overlap_type {
            OverlapType::FullShadow if report.details.action_differs => Severity::Critical,
            OverlapType::FullShadow => Severity::High,
            OverlapType::Conflict => Severity::Critical,
            OverlapType::Redundant => Severity::Medium,
            OverlapType::PartialOverlap if report.overlap_percentage > 0.75 => Severity::High,
            OverlapType::PartialOverlap => Severity::Medium,
            OverlapType::Subset => Severity::Medium,
        }
    }

    // =========================================================================
    // Unused Rules Analysis
    // =========================================================================

    async fn analyze_unused(
        &self,
        device_id: i64,
        scope: &str,
        rules: &[SecurityRule],
        hit_data: &HashMap<String, RuleHitData>,
    ) -> Result<Vec<UnusedReport>> {
        let mut unused_reports = Vec::new();
        let now = Utc::now();

        for rule in rules {
            // Skip if excluded by configuration
            if self.is_rule_excluded_from_cold(rule) {
                continue;
            }

            let hit_info = hit_data.get(&rule.name);
            
            let (days_cold, hit_count, last_hit, avg_daily) = match hit_info {
                Some(info) => {
                    let last = info.last_hit;
                    let days = last.map(|l| (now - l).num_days() as i32).unwrap_or(999);
                    (days, info.total_hits, last, info.avg_daily_hits)
                }
                None => (999, 0, None, None),
            };

            // Determine cold classification
            let (classification, suggest, confidence, reason) = 
                self.classify_cold_rule(rule, days_cold, hit_count, last_hit);

            // Skip if rule is actively used
            if matches!(classification, ColdClassification::Protected) && suggest == Recommendation::Monitor {
                continue;
            }

            // Only report if suggestion is not just "monitor"
            if suggest != Recommendation::Monitor || 
               matches!(classification, ColdClassification::ZeroDay | ColdClassification::DeadRule) {
                
                let rule_age = rule.created_at.map(|c| (now - c).num_days() as i32);

                unused_reports.push(UnusedReport {
                    id: 0,
                    device_id,
                    scope: scope.to_string(),
                    generated_at: now,
                    rule_name: rule.name.clone(),
                    rule_uuid: rule.uuid.clone(),
                    rule_pos: rule.position,
                    last_hit,
                    days_cold,
                    hit_count,
                    avg_daily_hits: avg_daily,
                    action: rule.action.clone(),
                    disabled: rule.disabled,
                    tags: rule.tags.clone(),
                    created_at: rule.created_at,
                    rule_age_days: rule_age,
                    cold_classification: classification,
                    suggest,
                    confidence,
                    reason,
                    related_rules: Vec::new(), // TODO: Find related rules
                });
            }
        }

        // Sort by days_cold descending
        unused_reports.sort_by(|a, b| b.days_cold.cmp(&a.days_cold));

        Ok(unused_reports)
    }

    fn is_rule_excluded_from_cold(&self, rule: &SecurityRule) -> bool {
        let config = &self.config.cold_policy;

        // Check excluded actions
        if config.exclude_actions.contains(&rule.action) {
            return true;
        }

        // Check excluded tags
        for tag in &rule.tags {
            if config.exclude_tags.iter().any(|t| tag.to_lowercase().contains(&t.to_lowercase())) {
                return true;
            }
        }

        // Check name pattern
        if self.compiled_patterns.exclude_name_regex.is_match(&rule.name) {
            return true;
        }

        // Check minimum age
        if let Some(created_at) = rule.created_at {
            let age_days = (Utc::now() - created_at).num_days();
            if age_days < config.min_rule_age_days as i64 {
                return true;
            }
        }

        false
    }

    fn classify_cold_rule(
        &self,
        rule: &SecurityRule,
        days_cold: i32,
        hit_count: u64,
        last_hit: Option<DateTime<Utc>>,
    ) -> (ColdClassification, Recommendation, f64, String) {
        let config = &self.config.cold_policy;

        // Check for protected patterns
        for tag in &rule.tags {
            if self.compiled_patterns.protected_patterns.iter().any(|p| p.is_match(tag)) {
                return (
                    ColdClassification::Protected,
                    Recommendation::Monitor,
                    1.0,
                    "Rule has protected tag".to_string(),
                );
            }
        }

        // Zero-day detection (never hit)
        if config.detect_zero_day_rules && hit_count == 0 && last_hit.is_none() {
            if let Some(created_at) = rule.created_at {
                let age = (Utc::now() - created_at).num_days();
                if age >= config.min_rule_age_days as i64 {
                    return (
                        ColdClassification::ZeroDay,
                        Recommendation::Review,
                        0.85,
                        format!("Rule has never been hit since creation {} days ago", age),
                    );
                }
            }
        }

        // Standard cold thresholds
        if days_cold >= config.delete_days as i32 {
            (
                ColdClassification::DeadRule,
                Recommendation::Delete,
                0.9,
                format!("No hits for {} days (threshold: {})", days_cold, config.delete_days),
            )
        } else if days_cold >= config.disable_days as i32 {
            (
                ColdClassification::Stale,
                Recommendation::Disable,
                0.8,
                format!("No hits for {} days (threshold: {})", days_cold, config.disable_days),
            )
        } else if days_cold >= config.warning_days as i32 {
            (
                ColdClassification::NewlyCold,
                Recommendation::Monitor,
                0.6,
                format!("No hits for {} days - entering cold period", days_cold),
            )
        } else if hit_count > 0 && hit_count <= config.low_hit_threshold {
            (
                ColdClassification::LowActivity,
                Recommendation::Review,
                0.5,
                format!("Very low hit count: {} hits total", hit_count),
            )
        } else {
            (
                ColdClassification::Protected,
                Recommendation::Monitor,
                0.3,
                "Rule is active".to_string(),
            )
        }
    }

    fn unused_to_severity(&self, report: &UnusedReport) -> Severity {
        match report.cold_classification {
            ColdClassification::ZeroDay => Severity::High,
            ColdClassification::DeadRule => Severity::High,
            ColdClassification::Stale => Severity::Medium,
            ColdClassification::LowActivity => Severity::Low,
            ColdClassification::NewlyCold => Severity::Info,
            ColdClassification::Protected => Severity::Info,
        }
    }

    // =========================================================================
    // Lint Analysis
    // =========================================================================

    async fn analyze_lint(
        &self,
        device_id: i64,
        scope: &str,
        rules: &[SecurityRule],
    ) -> Result<Vec<LintReport>> {
        let mut lint_reports = Vec::new();
        let config = &self.config.lint_config;
        let now = Utc::now();

        for rule in rules {
            // Naming convention check
            if !self.compiled_patterns.name_regex.is_match(&rule.name) {
                lint_reports.push(LintReport {
                    id: 0,
                    device_id,
                    scope: scope.to_string(),
                    generated_at: now,
                    rule_name: rule.name.clone(),
                    rule_uuid: rule.uuid.clone(),
                    rule_pos: rule.position,
                    code: "LINT001".to_string(),
                    category: LintCategory::Naming,
                    severity: Severity::Medium,
                    message: format!("Rule name '{}' does not match naming convention", rule.name),
                    fix_hint: Some(format!("Use pattern: {}", config.name_regex)),
                    affected_fields: vec!["name".to_string()],
                    current_values: vec![rule.name.clone()],
                    suggested_values: Vec::new(),
                    auto_fix_available: false,
                    compliance_violations: Vec::new(),
                    remediation_effort_minutes: Some(5),
                });
            }

            // Owner tag check
            if config.require_owner_tag {
                let has_owner = rule.tags.iter().any(|t| self.compiled_patterns.owner_tag_pattern.is_match(t));
                if !has_owner {
                    lint_reports.push(LintReport {
                    id: 0,
                        device_id,
                        scope: scope.to_string(),
                        generated_at: now,
                    rule_name: rule.name.clone(),
                        rule_uuid: rule.uuid.clone(),
                        rule_pos: rule.position,
                        code: "LINT002".to_string(),
                        category: LintCategory::Documentation,
                        severity: Severity::Medium,
                        message: "Rule is missing owner tag".to_string(),
                        fix_hint: Some("Add tag like 'owner:team-name' or 'owner-infosec'".to_string()),
                        affected_fields: vec!["tags".to_string()],
                        current_values: rule.tags.clone(),
                        suggested_values: vec!["owner:YOUR_TEAM".to_string()],
                        auto_fix_available: false,
                        compliance_violations: Vec::new(),
                        remediation_effort_minutes: Some(2),
                    });
                }
            }

            // Any source check for allow rules
            if config.forbid_any_src_on_allow && rule.action == "allow" && !rule.src_negate {
                if rule.src.is_empty() || rule.src.iter().any(|s| s.to_lowercase() == "any") {
                    lint_reports.push(LintReport {
                    id: 0,
                        device_id,
                        scope: scope.to_string(),
                        generated_at: now,
                    rule_name: rule.name.clone(),
                        rule_uuid: rule.uuid.clone(),
                        rule_pos: rule.position,
                        code: "SEC001".to_string(),
                        category: LintCategory::Security,
                        severity: Severity::High,
                        message: "ALLOW rule uses 'any' source - this exposes services to all networks".to_string(),
                        fix_hint: Some("Restrict source to specific IP addresses or address groups".to_string()),
                        affected_fields: vec!["source".to_string()],
                        current_values: rule.src.clone(),
                        suggested_values: Vec::new(),
                        auto_fix_available: false,
                        compliance_violations: vec!["PCI-DSS 1.2.1".to_string()],
                        remediation_effort_minutes: Some(15),
                });
            }
        }

            // Any destination check for allow rules
            if config.forbid_any_dst_on_allow && rule.action == "allow" && !rule.dst_negate {
                if rule.dst.is_empty() || rule.dst.iter().any(|d| d.to_lowercase() == "any") {
                    lint_reports.push(LintReport {
                        id: 0,
                        device_id,
                        scope: scope.to_string(),
                        generated_at: now,
                        rule_name: rule.name.clone(),
                        rule_uuid: rule.uuid.clone(),
                        rule_pos: rule.position,
                        code: "SEC002".to_string(),
                        category: LintCategory::Security,
                        severity: Severity::High,
                        message: "ALLOW rule uses 'any' destination - this allows access to all destinations".to_string(),
                        fix_hint: Some("Restrict destination to specific IP addresses or address groups".to_string()),
                        affected_fields: vec!["destination".to_string()],
                        current_values: rule.dst.clone(),
                        suggested_values: Vec::new(),
                        auto_fix_available: false,
                        compliance_violations: vec!["PCI-DSS 1.2.1".to_string()],
                        remediation_effort_minutes: Some(15),
                    });
                }
            }

            // Any service check for allow rules
            if config.forbid_any_service_on_allow && rule.action == "allow" {
                if rule.services.iter().any(|s| s.to_lowercase() == "any") {
                    // Check for exemption tags
                    let has_exemption = rule.tags.iter().any(|t| {
                        config.allow_any_service_tags.iter().any(|exempt| t.contains(exempt))
                    });

                    if !has_exemption {
                        lint_reports.push(LintReport {
                            id: 0,
                            device_id,
                            scope: scope.to_string(),
                            generated_at: now,
                            rule_name: rule.name.clone(),
                            rule_uuid: rule.uuid.clone(),
                            rule_pos: rule.position,
                            code: "SEC003".to_string(),
                            category: LintCategory::Security,
                            severity: Severity::High,
                            message: "ALLOW rule uses 'any' service - this allows all protocols and ports".to_string(),
                            fix_hint: Some("Specify explicit services (e.g., application-default, ssl, web-browsing, dns) or ports (e.g., TCP-443, UDP-53)".to_string()),
                            affected_fields: vec!["service".to_string()],
                            current_values: rule.services.clone(),
                            suggested_values: vec!["application-default".to_string()],
                            auto_fix_available: false,
                            compliance_violations: vec!["PCI-DSS 1.2.1".to_string()],
                            remediation_effort_minutes: Some(10),
                        });
                    }
                }
            }

            // Any application check for allow rules
            if config.forbid_any_app_on_allow && rule.action == "allow" {
                if rule.apps.iter().any(|a| a.to_lowercase() == "any") {
                    lint_reports.push(LintReport {
                        id: 0,
                        device_id,
                        scope: scope.to_string(),
                        generated_at: now,
                        rule_name: rule.name.clone(),
                        rule_uuid: rule.uuid.clone(),
                        rule_pos: rule.position,
                        code: "SEC004".to_string(),
                        category: LintCategory::Security,
                        severity: Severity::High,
                        message: "ALLOW rule uses 'any' application - App-ID inspection is bypassed".to_string(),
                        fix_hint: Some("Specify explicit applications or use application groups".to_string()),
                        affected_fields: vec!["application".to_string()],
                        current_values: rule.apps.clone(),
                        suggested_values: Vec::new(),
                        auto_fix_available: false,
                        compliance_violations: Vec::new(),
                        remediation_effort_minutes: Some(15),
                    });
                }
            }

            // Disabled rule warning
            if config.warn_disabled_rules && rule.disabled {
                lint_reports.push(LintReport {
                    id: 0,
                    device_id,
                    scope: scope.to_string(),
                    generated_at: now,
                    rule_name: rule.name.clone(),
                    rule_uuid: rule.uuid.clone(),
                    rule_pos: rule.position,
                    code: "LINT003".to_string(),
                    category: LintCategory::Configuration,
                    severity: Severity::Low,
                    message: "Rule is disabled - consider removing if no longer needed".to_string(),
                    fix_hint: Some("Either re-enable or delete the rule".to_string()),
                    affected_fields: vec!["disabled".to_string()],
                    current_values: vec!["true".to_string()],
                    suggested_values: vec!["false".to_string()],
                    auto_fix_available: true,
                    compliance_violations: Vec::new(),
                    remediation_effort_minutes: Some(5),
                });
            }

            // Logging check for allow rules
            if config.warn_no_logging_on_allow && rule.action == "allow" {
                if !rule.log_end && !rule.log_start {
                    lint_reports.push(LintReport {
                        id: 0,
                        device_id,
                        scope: scope.to_string(),
                        generated_at: now,
                        rule_name: rule.name.clone(),
                        rule_uuid: rule.uuid.clone(),
                        rule_pos: rule.position,
                        code: "LINT004".to_string(),
                        category: LintCategory::BestPractice,
                        severity: Severity::Medium,
                        message: "ALLOW rule has no logging enabled - traffic won't appear in logs".to_string(),
                        fix_hint: Some("Enable 'Log at Session End' for visibility".to_string()),
                        affected_fields: vec!["log_end".to_string()],
                        current_values: vec!["false".to_string()],
                        suggested_values: vec!["true".to_string()],
                        auto_fix_available: true,
                        compliance_violations: vec!["SOC2".to_string()],
                        remediation_effort_minutes: Some(2),
                    });
                }
            }

            // Too many sources check
            if let Some(max) = config.max_sources_per_rule {
                if rule.src.len() > max {
                    lint_reports.push(LintReport {
                        id: 0,
                        device_id,
                        scope: scope.to_string(),
                        generated_at: now,
                        rule_name: rule.name.clone(),
                        rule_uuid: rule.uuid.clone(),
                        rule_pos: rule.position,
                        code: "PERF001".to_string(),
                        category: LintCategory::Performance,
                        severity: Severity::Low,
                        message: format!("Rule has {} sources (max recommended: {}) - consider using an address group", rule.src.len(), max),
                        fix_hint: Some("Create an address group to consolidate sources".to_string()),
                        affected_fields: vec!["source".to_string()],
                        current_values: vec![format!("{} sources", rule.src.len())],
                        suggested_values: vec!["Use address group".to_string()],
                        auto_fix_available: false,
                        compliance_violations: Vec::new(),
                        remediation_effort_minutes: Some(10),
                    });
                }
            }

            // Too many destinations check
            if let Some(max) = config.max_destinations_per_rule {
                if rule.dst.len() > max {
                    lint_reports.push(LintReport {
                        id: 0,
                        device_id,
                        scope: scope.to_string(),
                        generated_at: now,
                        rule_name: rule.name.clone(),
                        rule_uuid: rule.uuid.clone(),
                        rule_pos: rule.position,
                        code: "PERF002".to_string(),
                        category: LintCategory::Performance,
                        severity: Severity::Low,
                        message: format!("Rule has {} destinations (max recommended: {}) - consider using an address group", rule.dst.len(), max),
                        fix_hint: Some("Create an address group to consolidate destinations".to_string()),
                        affected_fields: vec!["destination".to_string()],
                        current_values: vec![format!("{} destinations", rule.dst.len())],
                        suggested_values: vec!["Use address group".to_string()],
                        auto_fix_available: false,
                        compliance_violations: Vec::new(),
                        remediation_effort_minutes: Some(10),
                    });
                }
            }
        }

        // Duplicate detection
        if config.detect_duplicates {
            let duplicates = self.detect_duplicate_rules(rules);
            for (rule_a, rule_b) in duplicates {
                lint_reports.push(LintReport {
                    id: 0,
                    device_id,
                    scope: scope.to_string(),
                    generated_at: now,
                    rule_name: rule_a.clone(),
                    rule_uuid: None,
                    rule_pos: None,
                    code: "DUP001".to_string(),
                    category: LintCategory::Duplicate,
                    severity: Severity::Medium,
                    message: format!("Rule '{}' appears to be a duplicate of '{}'", rule_a, rule_b),
                    fix_hint: Some("Review and consolidate duplicate rules".to_string()),
                    affected_fields: Vec::new(),
                    current_values: vec![rule_a, rule_b],
                    suggested_values: Vec::new(),
                    auto_fix_available: false,
                    compliance_violations: Vec::new(),
                    remediation_effort_minutes: Some(15),
                });
            }
        }

        // Sort by severity
        lint_reports.sort_by_key(|r| r.severity);

        Ok(lint_reports)
    }

    fn detect_duplicate_rules(&self, rules: &[SecurityRule]) -> Vec<(String, String)> {
        let mut duplicates = Vec::new();
        let mut seen: HashMap<String, String> = HashMap::new();

        for rule in rules {
            // Create a signature for the rule (zones, src, dst, services, apps, action)
            let sig = format!(
                "{:?}|{:?}|{:?}|{:?}|{:?}|{:?}|{}",
                sorted(&rule.from_zones),
                sorted(&rule.to_zones),
                sorted(&rule.src),
                sorted(&rule.dst),
                sorted(&rule.services),
                sorted(&rule.apps),
                rule.action
            );

            if let Some(existing) = seen.get(&sig) {
                duplicates.push((rule.name.clone(), existing.clone()));
            } else {
                seen.insert(sig, rule.name.clone());
            }
        }

        duplicates
    }

    // =========================================================================
    // Lifecycle Analysis
    // =========================================================================

    async fn analyze_lifecycle(
        &self,
        device_id: i64,
        scope: &str,
        rules: &[SecurityRule],
        hit_data: &HashMap<String, RuleHitData>,
    ) -> Result<Vec<LifecycleReport>> {
        let mut lifecycle_reports = Vec::new();
        let now = Utc::now();
        let config = &self.config.lifecycle_config;

        for rule in rules {
            // Check for temp tags
            for tag in &rule.tags {
                if self.compiled_patterns.temp_patterns.iter().any(|p| p.is_match(tag)) {
                    let (priority, message) = self.assess_temp_rule_priority(rule, hit_data);
                    
                    lifecycle_reports.push(LifecycleReport {
                        id: 0,
                        device_id,
                        scope: scope.to_string(),
                        generated_at: now,
                        rule_name: rule.name.clone(),
                        rule_uuid: rule.uuid.clone(),
                        rule_pos: rule.position.unwrap_or(0),
                        tags: rule.tags.clone(),
                        reason: LifecycleReason::TempTagStale,
                        priority,
                        message,
                        created_at: rule.created_at,
                        days_old: rule.created_at.map(|c| (now - c).num_days() as i32),
                        expires_at: self.extract_expiration_from_tags(&rule.tags),
                        days_to_expiration: None,
                        hit_count: hit_data.get(&rule.name).map(|h| h.total_hits),
                        last_hit: hit_data.get(&rule.name).and_then(|h| h.last_hit),
                        owner: self.extract_owner_from_tags(&rule.tags),
                        ticket_ref: self.extract_ticket_from_tags(&rule.tags),
                        recommendation: Recommendation::Review,
                        related_rules: Vec::new(),
                    });
                    break;
                }
            }

            // Check for test tags
            for tag in &rule.tags {
                if self.compiled_patterns.test_patterns.iter().any(|p| p.is_match(tag)) {
                    let age = rule.created_at.map(|c| (now - c).num_days() as i32).unwrap_or(0);
                    
                    let priority = if age > config.test_rule_stale_days as i32 * 2 {
                        Severity::High
                    } else if age > config.test_rule_stale_days as i32 {
                        Severity::Medium
                    } else {
                        Severity::Low
                    };

                    lifecycle_reports.push(LifecycleReport {
                        id: 0,
                        device_id,
                        scope: scope.to_string(),
                        generated_at: now,
                        rule_name: rule.name.clone(),
                        rule_uuid: rule.uuid.clone(),
                        rule_pos: rule.position.unwrap_or(0),
                        tags: rule.tags.clone(),
                        reason: LifecycleReason::TestTagStale,
                        priority,
                        message: format!("Test rule is {} days old - should be removed after testing", age),
                        created_at: rule.created_at,
                        days_old: Some(age),
                        expires_at: None,
                        days_to_expiration: None,
                        hit_count: hit_data.get(&rule.name).map(|h| h.total_hits),
                        last_hit: hit_data.get(&rule.name).and_then(|h| h.last_hit),
                        owner: self.extract_owner_from_tags(&rule.tags),
                        ticket_ref: self.extract_ticket_from_tags(&rule.tags),
                        recommendation: Recommendation::Delete,
                        related_rules: Vec::new(),
                    });
                    break;
                }
            }

            // Check for missing owner
            if self.config.lint_config.require_owner_tag {
                let has_owner = rule.tags.iter().any(|t| self.compiled_patterns.owner_tag_pattern.is_match(t));
                if !has_owner && !rule.disabled {
                    lifecycle_reports.push(LifecycleReport {
                        id: 0,
                        device_id,
                        scope: scope.to_string(),
                        generated_at: now,
                        rule_name: rule.name.clone(),
                        rule_uuid: rule.uuid.clone(),
                        rule_pos: rule.position.unwrap_or(0),
                        tags: rule.tags.clone(),
                        reason: LifecycleReason::NoOwner,
                        priority: Severity::Medium,
                        message: "Rule has no owner tag - assign ownership for accountability".to_string(),
                        created_at: rule.created_at,
                        days_old: rule.created_at.map(|c| (now - c).num_days() as i32),
                        expires_at: None,
                        days_to_expiration: None,
                        hit_count: hit_data.get(&rule.name).map(|h| h.total_hits),
                        last_hit: hit_data.get(&rule.name).and_then(|h| h.last_hit),
                        owner: None,
                        ticket_ref: self.extract_ticket_from_tags(&rule.tags),
                        recommendation: Recommendation::Refactor,
                        related_rules: Vec::new(),
                    });
                }
            }

            // Age-based analysis
            if config.enable_age_priority {
                if let Some(created_at) = rule.created_at {
                    let age = (now - created_at).num_days() as u32;
                    let thresholds = &config.age_priority_thresholds;

                    if age >= thresholds.critical {
                        // Check if rule is still being used
                        let hit_info = hit_data.get(&rule.name);
                        let is_active = hit_info.map(|h| h.total_hits > 0).unwrap_or(false);

                        if !is_active {
                            lifecycle_reports.push(LifecycleReport {
                                id: 0,
                                device_id,
                                scope: scope.to_string(),
                                generated_at: now,
                                rule_name: rule.name.clone(),
                                rule_uuid: rule.uuid.clone(),
                                rule_pos: rule.position.unwrap_or(0),
                                tags: rule.tags.clone(),
                                reason: LifecycleReason::AgedRule,
                                priority: Severity::High,
                                message: format!("Rule is {} days old with no recent activity - review for relevance", age),
                                created_at: Some(created_at),
                                days_old: Some(age as i32),
                                expires_at: None,
                                days_to_expiration: None,
                                hit_count: hit_info.map(|h| h.total_hits),
                                last_hit: hit_info.and_then(|h| h.last_hit),
                                owner: self.extract_owner_from_tags(&rule.tags),
                                ticket_ref: self.extract_ticket_from_tags(&rule.tags),
                                recommendation: Recommendation::Review,
                                related_rules: Vec::new(),
                            });
                        }
                    }
                }
            }
        }

        // Sort by priority
        lifecycle_reports.sort_by_key(|r| r.priority);

        Ok(lifecycle_reports)
    }

    fn assess_temp_rule_priority(
        &self,
        rule: &SecurityRule,
        hit_data: &HashMap<String, RuleHitData>,
    ) -> (Severity, String) {
        let now = Utc::now();
        let age = rule.created_at.map(|c| (now - c).num_days()).unwrap_or(0);
        let threshold = self.config.lifecycle_config.temp_rule_stale_days as i64;

        let hit_info = hit_data.get(&rule.name);
        let has_traffic = hit_info.map(|h| h.total_hits > 0).unwrap_or(false);

        if age > threshold * 3 {
            (Severity::Critical, format!(
                "Temporary rule is {} days old ({}x stale threshold) - {}",
                age, age / threshold,
                if has_traffic { "still receiving traffic" } else { "no traffic" }
            ))
        } else if age > threshold * 2 {
            (Severity::High, format!(
                "Temporary rule is {} days old - should have been removed",
                age
            ))
        } else if age > threshold {
            (Severity::Medium, format!(
                "Temporary rule is {} days old - past stale threshold of {} days",
                age, threshold
            ))
        } else {
            (Severity::Low, format!(
                "Temporary rule is {} days old - will become stale in {} days",
                age, threshold - age
            ))
        }
    }

    fn extract_owner_from_tags(&self, tags: &[String]) -> Option<String> {
        for tag in tags {
            if self.compiled_patterns.owner_tag_pattern.is_match(tag) {
                // Extract value after the prefix
                if let Some(pos) = tag.find(':').or_else(|| tag.find('-').or_else(|| tag.find('_'))) {
                    return Some(tag[pos+1..].trim().to_string());
                }
            }
        }
        None
    }

    fn extract_ticket_from_tags(&self, tags: &[String]) -> Option<String> {
        for tag in tags {
            if self.compiled_patterns.ticket_tag_pattern.is_match(tag) {
                if let Some(pos) = tag.find(':').or_else(|| tag.find('-').or_else(|| tag.find('_'))) {
                    return Some(tag[pos+1..].trim().to_string());
                }
            }
        }
        None
    }

    fn extract_expiration_from_tags(&self, tags: &[String]) -> Option<DateTime<Utc>> {
        for tag in tags {
            if self.compiled_patterns.expiration_tag_pattern.is_match(tag) {
                if let Some(pos) = tag.find(':').or_else(|| tag.find('-').or_else(|| tag.find('_'))) {
                    let date_str = &tag[pos+1..].trim();
                    // Try parsing common date formats
                    if let Ok(date) = chrono::NaiveDate::parse_from_str(date_str, "%Y-%m-%d") {
                        return Some(DateTime::from_naive_utc_and_offset(
                            date.and_hms_opt(0, 0, 0).unwrap(),
                            Utc
                        ));
                    }
                }
            }
        }
        None
    }

    // =========================================================================
    // Compliance Analysis
    // =========================================================================

    async fn analyze_compliance(
        &self,
        device_id: i64,
        scope: &str,
        rules: &[SecurityRule],
    ) -> Result<Vec<ComplianceReport>> {
        let mut compliance_reports = Vec::new();
        let config = &self.config.compliance_config;
        let now = Utc::now();

        // PCI-DSS checks
        if config.enable_pci_dss {
            for rule in rules {
                if rule.action == "allow" && !rule.disabled {
                    // PCI-DSS 1.2.1 - No "any" sources to cardholder data zones
                    if rule.src.iter().any(|s| s.to_lowercase() == "any") {
                        if rule.to_zones.iter().any(|z| z.to_lowercase().contains("pci") || z.to_lowercase().contains("cardholder")) {
                            compliance_reports.push(ComplianceReport {
                                id: 0,
                                device_id,
                                scope: scope.to_string(),
                                generated_at: now,
                                rule_name: rule.name.clone(),
                                rule_uuid: rule.uuid.clone(),
                                rule_pos: rule.position,
                                framework_id: "PCI-DSS".to_string(),
                                control_id: "1.2.1".to_string(),
                                severity: Severity::Critical,
                                message: "Rule allows traffic from 'any' source to PCI zone".to_string(),
                                remediation: "Restrict source addresses to known, authorized networks".to_string(),
                                evidence: vec![
                                    format!("Source: {:?}", rule.src),
                                    format!("Destination Zone: {:?}", rule.to_zones),
                                ],
                                affected_fields: vec!["source".to_string()],
                            });
                        }
                    }

                    // PCI-DSS 1.3.7 - No direct public access to cardholder data
                    if rule.from_zones.iter().any(|z| z.to_lowercase().contains("untrust") || z.to_lowercase().contains("public")) {
                        if rule.to_zones.iter().any(|z| z.to_lowercase().contains("pci") || z.to_lowercase().contains("cardholder")) {
                            compliance_reports.push(ComplianceReport {
                                id: 0,
                                device_id,
                                scope: scope.to_string(),
                                generated_at: now,
                                rule_name: rule.name.clone(),
                                rule_uuid: rule.uuid.clone(),
                                rule_pos: rule.position,
                                framework_id: "PCI-DSS".to_string(),
                                control_id: "1.3.7".to_string(),
                                severity: Severity::Critical,
                                message: "Rule allows direct access from untrusted zone to PCI zone".to_string(),
                                remediation: "Route traffic through DMZ or proxy".to_string(),
                                evidence: vec![
                                    format!("From Zone: {:?}", rule.from_zones),
                                    format!("To Zone: {:?}", rule.to_zones),
                                ],
                                affected_fields: vec!["from_zone".to_string(), "to_zone".to_string()],
                            });
                        }
                    }
                }
            }
        }

        // Add more compliance framework checks as needed

        Ok(compliance_reports)
    }

    // =========================================================================
    // Health Score Calculation
    // =========================================================================

    fn calculate_health_scores(&self, rules: &[SecurityRule], reports: &HygieneReports) -> HealthScores {
        let total_rules = rules.len().max(1) as f64;
        let enabled_rules = rules.iter().filter(|r| !r.disabled).count().max(1) as f64;

        // Shadow health: 100 - (shadow_issues / total_rules * 100)
        let shadow_health = 100.0 - (reports.overlap.len() as f64 / total_rules * 100.0).min(100.0);

        // Usage health: based on unused rules ratio
        let unused_ratio = reports.unused.len() as f64 / enabled_rules;
        let usage_health = (100.0 - unused_ratio * 100.0).max(0.0);

        // Lint health: based on issues per rule
        let lint_per_rule = reports.lint.len() as f64 / total_rules;
        let lint_health = (100.0 - lint_per_rule * 50.0).max(0.0); // 2 issues per rule = 0%

        // Lifecycle health
        let lifecycle_ratio = reports.lifecycle.len() as f64 / total_rules;
        let lifecycle_health = (100.0 - lifecycle_ratio * 100.0).max(0.0);

        // Compliance health
        let compliance_ratio = reports.compliance.len() as f64 / total_rules;
        let compliance_health = (100.0 - compliance_ratio * 200.0).max(0.0); // Stricter

        // Security health: weighted average of security-related lint issues
        let security_lint_count = reports.lint.iter()
            .filter(|l| matches!(l.category, LintCategory::Security))
            .count() as f64;
        let security_health = (100.0 - security_lint_count / enabled_rules * 50.0).max(0.0);

        // Overall: weighted average
        let overall = (
            shadow_health * 0.20 +
            usage_health * 0.15 +
            lint_health * 0.20 +
            lifecycle_health * 0.15 +
            compliance_health * 0.15 +
            security_health * 0.15
        ).min(100.0);

        HealthScores {
            overall,
            shadow_health,
            usage_health,
            lint_health,
            lifecycle_health,
            compliance_health,
            security_health,
        }
    }

    fn build_top_issues(&self, reports: &HygieneReports, severity: &SeverityBreakdown) -> Vec<TopIssue> {
        let mut issues = Vec::new();

        if severity.critical > 0 {
            issues.push(TopIssue {
                category: "Critical Issues".to_string(),
                severity: Severity::Critical,
                count: severity.critical,
                message: format!("{} critical issues require immediate attention", severity.critical),
                example_rule: None,
            });
        }

        if !reports.overlap.is_empty() {
            let full_shadows = reports.overlap.iter()
                .filter(|o| matches!(o.overlap_type, OverlapType::FullShadow))
                .count();
            if full_shadows > 0 {
                issues.push(TopIssue {
                    category: "Shadowed Rules".to_string(),
                    severity: Severity::High,
                    count: full_shadows,
                    message: format!("{} rules are completely shadowed and unreachable", full_shadows),
                    example_rule: reports.overlap.first().map(|o| o.shadowed_rule.clone()),
                });
            }
        }

        if !reports.unused.is_empty() {
            let zero_day = reports.unused.iter()
                .filter(|u| matches!(u.cold_classification, ColdClassification::ZeroDay))
                .count();
            if zero_day > 0 {
                issues.push(TopIssue {
                    category: "Zero-Day Rules".to_string(),
                    severity: Severity::High,
                    count: zero_day,
                    message: format!("{} rules have never been hit since creation", zero_day),
                    example_rule: reports.unused.first().map(|u| u.rule_name.clone()),
                });
            }
        }

        issues
    }

    // =========================================================================
    // Tag Catalog Extraction
    // =========================================================================

    fn extract_tag_catalog(&self, rules: &[SecurityRule]) -> Vec<TagCatalogEntry> {
        let mut tag_map: HashMap<String, TagCatalogEntry> = HashMap::new();

        for rule in rules {
            for tag in &rule.tags {
                let entry = tag_map.entry(tag.clone()).or_insert_with(|| {
                    TagCatalogEntry {
                        tag_name: tag.clone(),
                        frequency: 0,
                        usage_locations: Vec::new(),
                        classification: self.classify_tag(tag),
                        first_seen: rule.created_at,
                        last_seen: rule.modified_at.or(rule.created_at),
                        color: None,
                        comment: None,
                        suggested_action: None,
                    }
                });

                entry.frequency += 1;
                entry.usage_locations.push(TagUsage {
                    object_type: "rule".to_string(),
                    object_name: rule.name.clone(),
                    scope: rule.scope.clone(),
                });

                // Update first/last seen
                if let Some(created) = rule.created_at {
                    if entry.first_seen.is_none() || entry.first_seen.unwrap() > created {
                        entry.first_seen = Some(created);
                    }
                }
                if let Some(modified) = rule.modified_at {
                    if entry.last_seen.is_none() || entry.last_seen.unwrap() < modified {
                        entry.last_seen = Some(modified);
                    }
                }
            }
        }

        let mut entries: Vec<_> = tag_map.into_values().collect();
        entries.sort_by(|a, b| b.frequency.cmp(&a.frequency));
        entries
    }

    fn classify_tag(&self, tag: &str) -> TagClassification {
        if self.compiled_patterns.temp_patterns.iter().any(|p| p.is_match(tag)) {
            TagClassification::Temp
        } else if self.compiled_patterns.test_patterns.iter().any(|p| p.is_match(tag)) {
            TagClassification::Test
        } else if self.compiled_patterns.owner_tag_pattern.is_match(tag) {
            TagClassification::Owner
        } else if self.compiled_patterns.ticket_tag_pattern.is_match(tag) {
            TagClassification::Ticket
        } else if self.compiled_patterns.expiration_tag_pattern.is_match(tag) {
            TagClassification::Expiration
        } else if self.compiled_patterns.protected_patterns.iter().any(|p| p.is_match(tag)) {
            TagClassification::Compliance
        } else {
            TagClassification::Standard
        }
    }
}

// =============================================================================
// Helper Types
// =============================================================================

#[derive(Debug, Clone, Default)]
pub struct RuleHitData {
    pub total_hits: u64,
    pub last_hit: Option<DateTime<Utc>>,
    pub first_hit: Option<DateTime<Utc>>,
    pub avg_daily_hits: Option<f64>,
    pub peak_daily_hits: Option<u64>,
}

fn sorted(v: &[String]) -> Vec<String> {
    let mut s = v.to_vec();
    s.sort();
    s
}
