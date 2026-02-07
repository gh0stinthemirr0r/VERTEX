//! Health score calculation logic

use std::collections::HashMap;

use crate::core::findings::Finding;
use crate::core::session::Severity;
use super::types::{CategoryScore, ContributingFactor, HealthGrade, HealthScore};

impl HealthScore {
    /// Calculate health score from findings
    pub fn calculate(findings: &[Finding]) -> Self {
        let mut tier_deductions: HashMap<u8, f64> = HashMap::new();
        let mut category_findings: HashMap<String, Vec<&Finding>> = HashMap::new();

        // Group findings by tier and category
        for finding in findings {
            let tier = finding.bucket.tier();
            let deduction = finding.severity.weight() * get_tier_weight(tier);

            *tier_deductions.entry(tier).or_insert(0.0) += deduction;

            let category = finding.bucket.tier_name().to_string();
            category_findings.entry(category).or_default().push(finding);
        }

        // Calculate tier scores (start at 100, deduct based on findings)
        let mut tier_scores: HashMap<u8, f64> = HashMap::new();
        for tier in 1..=8 {
            let deduction = tier_deductions.get(&tier).copied().unwrap_or(0.0);
            let score = (100.0_f64 - deduction).max(0.0);
            tier_scores.insert(tier, score);
        }

        // Calculate category scores
        let mut category_scores: HashMap<String, CategoryScore> = HashMap::new();
        for (category, cat_findings) in &category_findings {
            let critical_count = cat_findings.iter()
                .filter(|f| f.severity == Severity::Critical)
                .count();
            let high_count = cat_findings.iter()
                .filter(|f| f.severity == Severity::High)
                .count();

            let deduction: f64 = cat_findings.iter()
                .map(|f| f.severity.weight())
                .sum();

            let score = (100.0_f64 - deduction).max(0.0);
            let weight = get_category_weight(category);

            category_scores.insert(category.clone(), CategoryScore {
                name: category.clone(),
                score,
                weight,
                findings_count: cat_findings.len(),
                critical_count,
                high_count,
            });
        }

        // Calculate overall score (weighted average of tier scores)
        let total_weight: f64 = (1..=8).map(get_tier_weight).sum();
        let weighted_sum: f64 = tier_scores.iter()
            .map(|(tier, score)| score * get_tier_weight(*tier))
            .sum();
        let overall = weighted_sum / total_weight;

        // Identify contributing factors
        let mut contributing_factors = Vec::new();
        for (category, score) in &category_scores {
            if score.critical_count > 0 {
                contributing_factors.push(ContributingFactor {
                    category: category.clone(),
                    impact: -(score.critical_count as f64 * 10.0),
                    description: format!("{} critical findings in {}", score.critical_count, category),
                });
            }
            if score.high_count > 0 {
                contributing_factors.push(ContributingFactor {
                    category: category.clone(),
                    impact: -(score.high_count as f64 * 5.0),
                    description: format!("{} high severity findings in {}", score.high_count, category),
                });
            }
        }

        // Sort by impact
        contributing_factors.sort_by(|a, b| a.impact.partial_cmp(&b.impact).unwrap());

        HealthScore {
            overall,
            grade: HealthGrade::from_score(overall),
            tier_scores,
            category_scores,
            contributing_factors,
            calculated_at: chrono::Utc::now(),
        }
    }
}

/// Get weight for a tier (1-8)
pub fn get_tier_weight(tier: u8) -> f64 {
    match tier {
        1 => 2.0,   // Critical Infrastructure
        2 => 1.5,   // Network Infrastructure
        3 => 1.8,   // Security Services (high weight)
        4 => 1.2,   // VPN Services
        5 => 1.3,   // Identity & Access
        6 => 1.0,   // Logging & Monitoring
        7 => 0.8,   // Advanced Features
        8 => 0.9,   // Cloud & Virtualization
        _ => 1.0,
    }
}

/// Get weight for a category
pub fn get_category_weight(category: &str) -> f64 {
    match category {
        "Security Services" => 1.5,
        "Critical Infrastructure" => 1.5,
        "Identity & Access" => 1.2,
        "Network Infrastructure" => 1.0,
        _ => 1.0,
    }
}
