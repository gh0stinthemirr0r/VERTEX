//! Health score type definitions

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Health grade
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthGrade {
    A,
    B,
    C,
    D,
    F,
}

impl HealthGrade {
    /// Get grade from score
    pub fn from_score(score: f64) -> Self {
        match score {
            s if s >= 90.0 => HealthGrade::A,
            s if s >= 80.0 => HealthGrade::B,
            s if s >= 70.0 => HealthGrade::C,
            s if s >= 60.0 => HealthGrade::D,
            _ => HealthGrade::F,
        }
    }

    /// Get display string
    pub fn as_str(&self) -> &'static str {
        match self {
            HealthGrade::A => "A",
            HealthGrade::B => "B",
            HealthGrade::C => "C",
            HealthGrade::D => "D",
            HealthGrade::F => "F",
        }
    }
}

/// Category score
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CategoryScore {
    pub name: String,
    pub score: f64,
    pub weight: f64,
    pub findings_count: usize,
    pub critical_count: usize,
    pub high_count: usize,
}

/// Contributing factor to health score
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContributingFactor {
    pub category: String,
    pub impact: f64,
    pub description: String,
}

/// Overall health score
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthScore {
    pub overall: f64,
    pub grade: HealthGrade,
    pub tier_scores: HashMap<u8, f64>,
    pub category_scores: HashMap<String, CategoryScore>,
    pub contributing_factors: Vec<ContributingFactor>,
    pub calculated_at: chrono::DateTime<chrono::Utc>,
}

impl Default for HealthScore {
    fn default() -> Self {
        Self {
            overall: 100.0,
            grade: HealthGrade::A,
            tier_scores: (1..=8).map(|t| (t, 100.0)).collect(),
            category_scores: HashMap::new(),
            contributing_factors: Vec::new(),
            calculated_at: chrono::Utc::now(),
        }
    }
}
