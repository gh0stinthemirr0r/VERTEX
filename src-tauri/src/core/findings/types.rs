//! Finding type definitions

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::core::session::{BucketType, Severity};

/// Category of a finding
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FindingCategory {
    ResourceExhaustion,
    PerformanceDegradation,
    SecurityVulnerability,
    ConfigurationError,
    ConnectivityIssue,
    HighAvailability,
    CertificateExpiry,
    PolicyViolation,
    LoggingIssue,
    AuthenticationIssue,
    RoutingIssue,
    VpnIssue,
    ApplicationIdentification,
}

/// Auto-remediation information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutoRemediation {
    pub available: bool,
    pub commands: Vec<String>,
    pub risk_level: String,
    pub requires_reboot: bool,
}

/// Trend information for a finding
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FindingTrend {
    pub direction: TrendDirection,
    pub previous_value: Option<String>,
    pub current_value: String,
    pub change_percent: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrendDirection {
    Improving,
    Stable,
    Degrading,
    Unknown,
}

/// A diagnostic finding
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub bucket: BucketType,
    pub command: String,
    pub severity: Severity,
    pub category: FindingCategory,
    pub title: String,
    pub description: String,
    pub evidence: String,
    pub recommendation: String,
    pub kb_articles: Vec<String>,
    pub auto_remediation: Option<AutoRemediation>,
    pub trend: Option<FindingTrend>,
    pub correlated_findings: Vec<String>,
}

impl Finding {
    /// Create a new finding
    pub fn new(
        bucket: BucketType,
        command: &str,
        severity: Severity,
        category: FindingCategory,
        title: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            timestamp: Utc::now(),
            bucket,
            command: command.to_string(),
            severity,
            category,
            title: title.into(),
            description: description.into(),
            evidence: String::new(),
            recommendation: String::new(),
            kb_articles: Vec::new(),
            auto_remediation: None,
            trend: None,
            correlated_findings: Vec::new(),
        }
    }

    /// Add evidence
    pub fn with_evidence(mut self, evidence: impl Into<String>) -> Self {
        self.evidence = evidence.into();
        self
    }

    /// Add recommendation
    pub fn with_recommendation(mut self, recommendation: impl Into<String>) -> Self {
        self.recommendation = recommendation.into();
        self
    }

    /// Add KB articles
    pub fn with_kb_articles(mut self, articles: Vec<String>) -> Self {
        self.kb_articles = articles;
        self
    }

    /// Add auto-remediation
    pub fn with_auto_remediation(mut self, remediation: AutoRemediation) -> Self {
        self.auto_remediation = Some(remediation);
        self
    }
}
