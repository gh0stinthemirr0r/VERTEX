//! Finding detection and builder

use crate::core::session::{BucketType, Severity};
use super::types::{Finding, FindingCategory};

/// Finding detector trait for extensibility
pub trait FindingDetector: Send + Sync {
    /// Detect findings from command output
    fn detect(&self, bucket: BucketType, command: &str, output: &str) -> Vec<Finding>;

    /// Get detector name
    fn name(&self) -> &str;
}

/// Finding builder for convenient construction
pub struct FindingBuilder {
    finding: Finding,
}

impl FindingBuilder {
    pub fn new(bucket: BucketType, severity: Severity, title: impl Into<String>) -> Self {
        Self {
            finding: Finding::new(
                bucket,
                "",
                severity,
                FindingCategory::ConfigurationError,
                title,
                "",
            ),
        }
    }

    pub fn command(mut self, command: impl Into<String>) -> Self {
        self.finding.command = command.into();
        self
    }

    pub fn category(mut self, category: FindingCategory) -> Self {
        self.finding.category = category;
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.finding.description = description.into();
        self
    }

    pub fn evidence(mut self, evidence: impl Into<String>) -> Self {
        self.finding.evidence = evidence.into();
        self
    }

    pub fn recommendation(mut self, recommendation: impl Into<String>) -> Self {
        self.finding.recommendation = recommendation.into();
        self
    }

    pub fn kb_articles(mut self, articles: Vec<String>) -> Self {
        self.finding.kb_articles = articles;
        self
    }

    pub fn build(self) -> Finding {
        self.finding
    }
}

/// Default pattern-based detector for common issues
pub struct PatternDetector {
    name: String,
    patterns: Vec<DetectionPattern>,
}

/// A detection pattern
pub struct DetectionPattern {
    pub regex: regex::Regex,
    pub severity: Severity,
    pub category: FindingCategory,
    pub title_template: String,
    pub description_template: String,
    pub recommendation: String,
}

impl PatternDetector {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            patterns: Vec::new(),
        }
    }

    pub fn add_pattern(mut self, pattern: DetectionPattern) -> Self {
        self.patterns.push(pattern);
        self
    }
}

impl FindingDetector for PatternDetector {
    fn detect(&self, bucket: BucketType, command: &str, output: &str) -> Vec<Finding> {
        let mut findings = Vec::new();

        for pattern in &self.patterns {
            if pattern.regex.is_match(output) {
                let finding = FindingBuilder::new(bucket, pattern.severity, &pattern.title_template)
                    .command(command)
                    .category(pattern.category)
                    .description(&pattern.description_template)
                    .recommendation(&pattern.recommendation)
                    .build();
                findings.push(finding);
            }
        }

        findings
    }

    fn name(&self) -> &str {
        &self.name
    }
}
