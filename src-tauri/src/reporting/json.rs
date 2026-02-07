//! JSON Report Generator
//!
//! Generates structured JSON exports for API consumption, integration
//! with other tools, and machine-readable output.
//!
//! Design Philosophy:
//! - Complete data representation
//! - Consistent structure for parsing
//! - Optional pretty printing
//! - Support for ServiceNow/Jira formats

use std::fmt::Write;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::core::session::Severity;
use crate::core::scoring::{HealthGrade, HealthScore};
use crate::analysis::InsightCategory;

use super::{
    generate_filename,
    ReportConfig, ReportContext, ReportError, ReportErrorKind,
    ReportFormat, ReportGenerator, ReportOutput,
};

// ═══════════════════════════════════════════════════════════════════════════════
// JSON Output Structures
// ═══════════════════════════════════════════════════════════════════════════════

/// Complete JSON report structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonReport {
    /// Report metadata
    pub metadata: JsonMetadata,
    
    /// Summary statistics
    pub summary: JsonSummary,
    
    /// Health score details
    #[serde(skip_serializing_if = "Option::is_none")]
    pub health_score: Option<JsonHealthScore>,
    
    /// All findings
    pub findings: Vec<JsonFinding>,
    
    /// Analysis insights
    pub insights: Vec<JsonInsight>,
    
    /// Recommendations
    pub recommendations: Vec<JsonRecommendation>,
    
    /// Command execution details
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub commands: Vec<JsonCommand>,
}

/// Report metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonMetadata {
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub subtitle: Option<String>,
    pub generated_at: String,
    pub author: String,
    pub reference_id: String,
    pub version: String,
    pub firewall: JsonFirewallInfo,
}

/// Firewall information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonFirewallInfo {
    pub hostname: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub panos_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub serial: Option<String>,
}

/// Summary statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonSummary {
    pub total_findings: usize,
    pub critical_count: usize,
    pub high_count: usize,
    pub medium_count: usize,
    pub low_count: usize,
    pub info_count: usize,
    pub commands_executed: usize,
    pub insights_generated: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub executive_summary: Option<String>,
}

/// Health score structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonHealthScore {
    pub overall: f64,
    pub grade: String,
    pub tier_scores: Vec<JsonTierScore>,
}

/// Tier score
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonTierScore {
    pub tier: u8,
    pub name: String,
    pub score: f64,
    pub status: String,
}

/// Finding structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonFinding {
    pub id: String,
    pub severity: String,
    pub severity_level: u8,
    pub title: String,
    pub description: String,
    pub recommendation: String,
    pub category: JsonCategory,
    pub evidence: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub command_id: Option<String>,
}

/// Category information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonCategory {
    pub bucket: String,
    pub tier: u8,
    pub tier_name: String,
}

/// Insight structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonInsight {
    pub id: String,
    pub severity: String,
    pub category: String,
    pub title: String,
    pub description: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub technical_detail: Option<String>,
    pub confidence: f64,
    pub suggested_actions: Vec<JsonAction>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub related_commands: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub kb_articles: Vec<JsonKbArticle>,
}

/// Suggested action
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonAction {
    pub priority: u8,
    pub title: String,
    pub steps: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub commands: Vec<String>,
    pub impact: String,
    pub risk: String,
    pub requires_maintenance_window: bool,
}

/// Knowledge base article
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonKbArticle {
    pub id: String,
    pub title: String,
    pub url: String,
    pub relevance: f64,
}

/// Recommendation structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRecommendation {
    pub priority: usize,
    pub severity: String,
    pub category: String,
    pub title: String,
    pub description: String,
    pub steps: Vec<String>,
    pub expected_benefit: String,
    pub effort_level: String,
}

/// Command execution details
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonCommand {
    pub id: String,
    pub command: String,
    pub description: String,
    pub bucket: String,
    pub executed_at: String,
    pub duration_ms: u64,
    pub success: bool,
    pub finding_count: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output_preview: Option<String>,
}

// ═══════════════════════════════════════════════════════════════════════════════
// ServiceNow Format
// ═══════════════════════════════════════════════════════════════════════════════

/// ServiceNow incident structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceNowIncident {
    pub short_description: String,
    pub description: String,
    pub category: String,
    pub subcategory: String,
    pub impact: String,
    pub urgency: String,
    pub priority: String,
    pub assignment_group: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub configuration_item: Option<String>,
    pub work_notes: String,
}

/// ServiceNow export structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceNowExport {
    pub incidents: Vec<ServiceNowIncident>,
    pub metadata: JsonMetadata,
}

// ═══════════════════════════════════════════════════════════════════════════════
// Jira Format
// ═══════════════════════════════════════════════════════════════════════════════

/// Jira issue structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JiraIssue {
    pub summary: String,
    pub description: String,
    pub issuetype: String,
    pub priority: String,
    pub labels: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub components: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_fields: Option<serde_json::Value>,
}

/// Jira export structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JiraExport {
    pub issues: Vec<JiraIssue>,
    pub metadata: JsonMetadata,
}

// ═══════════════════════════════════════════════════════════════════════════════
// JSON Report Generator
// ═══════════════════════════════════════════════════════════════════════════════

/// JSON Report Generator
pub struct JsonReportGenerator {
    /// Pretty print output
    pretty: bool,
}

impl JsonReportGenerator {
    /// Create a new JSON report generator
    pub fn new() -> Self {
        Self { pretty: true }
    }
    
    /// Create with custom settings
    pub fn with_pretty(pretty: bool) -> Self {
        Self { pretty }
    }
    
    /// Build the JSON report structure
    fn build_report(&self, context: &ReportContext) -> JsonReport {
        let critical = context.findings.iter().filter(|f| f.severity == Severity::Critical).count();
        let high = context.findings.iter().filter(|f| f.severity == Severity::High).count();
        let medium = context.findings.iter().filter(|f| f.severity == Severity::Medium).count();
        let low = context.findings.iter().filter(|f| f.severity == Severity::Low).count();
        let info = context.findings.iter().filter(|f| f.severity == Severity::Info).count();
        
        JsonReport {
            metadata: JsonMetadata {
                title: context.metadata.title.clone(),
                subtitle: context.metadata.subtitle.clone(),
                generated_at: context.metadata.generated_at.to_rfc3339(),
                author: context.metadata.author.clone(),
                reference_id: context.metadata.reference_id.clone(),
                version: context.metadata.version.clone(),
                firewall: JsonFirewallInfo {
                    hostname: context.metadata.firewall_host.clone(),
                    model: context.metadata.firewall_model.clone(),
                    panos_version: context.metadata.panos_version.clone(),
                    serial: None,
                },
            },
            summary: JsonSummary {
                total_findings: context.findings.len(),
                critical_count: critical,
                high_count: high,
                medium_count: medium,
                low_count: low,
                info_count: info,
                commands_executed: context.command_outputs.len(),
                insights_generated: context.insights.len(),
                executive_summary: context.analysis.as_ref()
                    .map(|a| a.summary.executive_summary.clone()),
            },
            health_score: context.health_score.as_ref().map(|h| self.build_health_score(h)),
            findings: self.build_findings(context),
            insights: self.build_insights(context),
            recommendations: self.build_recommendations(context),
            commands: if context.config.include_command_outputs {
                self.build_commands(context)
            } else {
                Vec::new()
            },
        }
    }
    
    fn build_health_score(&self, health: &HealthScore) -> JsonHealthScore {
        let grade = match health.grade {
            HealthGrade::A => "A",
            HealthGrade::B => "B",
            HealthGrade::C => "C",
            HealthGrade::D => "D",
            HealthGrade::F => "F",
        };
        
        let tier_scores: Vec<JsonTierScore> = (1..=8u8).map(|tier| {
            let score = health.tier_scores.get(&tier).copied().unwrap_or(100.0);
            let name = match tier {
                1 => "Critical Infrastructure",
                2 => "Network Infrastructure",
                3 => "Security Services",
                4 => "VPN Services",
                5 => "Identity & Access",
                6 => "Logging & Monitoring",
                7 => "Advanced Features",
                8 => "Cloud & Virtualization",
                _ => "Unknown",
            };
            let status = if score >= 90.0 { "Healthy" }
                        else if score >= 70.0 { "Warning" }
                        else { "Critical" };
            
            JsonTierScore {
                tier,
                name: name.to_string(),
                score,
                status: status.to_string(),
            }
        }).collect();
        
        JsonHealthScore {
            overall: health.overall,
            grade: grade.to_string(),
            tier_scores,
        }
    }
    
    fn build_findings(&self, context: &ReportContext) -> Vec<JsonFinding> {
        context.findings.iter().map(|f| {
            let (severity_text, _) = super::format_severity(f.severity);
            let severity_level = match f.severity {
                Severity::Critical => 1,
                Severity::High => 2,
                Severity::Medium => 3,
                Severity::Low => 4,
                Severity::Info => 5,
            };
            
            JsonFinding {
                id: f.id.clone(),
                severity: severity_text.to_string(),
                severity_level,
                title: f.title.clone(),
                description: f.description.clone(),
                recommendation: f.recommendation.clone(),
                category: JsonCategory {
                    bucket: format!("{:?}", f.bucket),
                    tier: f.bucket.tier(),
                    tier_name: f.bucket.tier_name().to_string(),
                },
                evidence: f.evidence.clone(),
                command_id: Some(f.command.clone()),
            }
        }).collect()
    }
    
    fn build_insights(&self, context: &ReportContext) -> Vec<JsonInsight> {
        context.insights.iter().map(|i| {
            let (severity_text, _) = super::format_severity(i.severity);
            
            JsonInsight {
                id: i.id.clone(),
                severity: severity_text.to_string(),
                category: i.category.display_name().to_string(),
                title: i.title.clone(),
                description: i.description.clone(),
                technical_detail: i.technical_detail.clone(),
                confidence: i.confidence,
                suggested_actions: i.suggested_actions.iter().map(|a| {
                    JsonAction {
                        priority: a.priority,
                        title: a.title.clone(),
                        steps: a.steps.clone(),
                        commands: a.commands.clone(),
                        impact: format!("{:?}", a.impact),
                        risk: format!("{:?}", a.risk),
                        requires_maintenance_window: a.requires_maintenance_window,
                    }
                }).collect(),
                related_commands: i.related_commands.clone(),
                kb_articles: i.kb_articles.iter().map(|kb| {
                    JsonKbArticle {
                        id: kb.id.clone(),
                        title: kb.title.clone(),
                        url: kb.url.clone(),
                        relevance: kb.relevance,
                    }
                }).collect(),
            }
        }).collect()
    }
    
    fn build_recommendations(&self, context: &ReportContext) -> Vec<JsonRecommendation> {
        context.recommendations.iter().enumerate().map(|(idx, r)| {
            let (severity_text, _) = super::format_severity(r.severity);
            
            JsonRecommendation {
                priority: idx + 1,
                severity: severity_text.to_string(),
                category: r.category.display_name().to_string(),
                title: r.title.clone(),
                description: r.description.clone(),
                steps: r.steps.clone(),
                expected_benefit: r.expected_benefit.clone(),
                effort_level: format!("{:?}", r.effort),
            }
        }).collect()
    }
    
    fn build_commands(&self, context: &ReportContext) -> Vec<JsonCommand> {
        context.command_outputs.iter().map(|(_, o)| {
            JsonCommand {
                id: o.command_id.clone(),
                command: o.command.clone(),
                description: o.description.clone(),
                bucket: format!("{:?}", o.bucket),
                executed_at: o.executed_at.to_rfc3339(),
                duration_ms: o.duration_ms,
                success: o.success,
                finding_count: o.finding_count,
                output_preview: if context.config.include_raw_outputs {
                    Some(o.raw_output.chars().take(500).collect())
                } else {
                    None
                },
            }
        }).collect()
    }
    
    /// Generate ServiceNow format
    fn generate_servicenow(&self, context: &ReportContext) -> ServiceNowExport {
        let incidents: Vec<ServiceNowIncident> = context.findings.iter()
            .filter(|f| matches!(f.severity, Severity::Critical | Severity::High))
            .map(|f| {
                let (impact, urgency, priority) = match f.severity {
                    Severity::Critical => ("1 - High", "1 - High", "1 - Critical"),
                    Severity::High => ("2 - Medium", "2 - Medium", "2 - High"),
                    _ => ("3 - Low", "3 - Low", "3 - Moderate"),
                };
                
                ServiceNowIncident {
                    short_description: f.title.clone(),
                    description: format!(
                        "{}\n\nEvidence: {}\n\nRecommendation: {}",
                        f.description, f.evidence, f.recommendation
                    ),
                    category: "Network".to_string(),
                    subcategory: "Firewall".to_string(),
                    impact: impact.to_string(),
                    urgency: urgency.to_string(),
                    priority: priority.to_string(),
                    assignment_group: "Network Operations".to_string(),
                    configuration_item: Some(context.metadata.firewall_host.clone()),
                    work_notes: format!(
                        "Generated by VORTEX diagnostic analysis.\nReference: {}",
                        context.metadata.reference_id
                    ),
                }
            })
            .collect();
        
        ServiceNowExport {
            incidents,
            metadata: JsonMetadata {
                title: context.metadata.title.clone(),
                subtitle: context.metadata.subtitle.clone(),
                generated_at: context.metadata.generated_at.to_rfc3339(),
                author: context.metadata.author.clone(),
                reference_id: context.metadata.reference_id.clone(),
                version: context.metadata.version.clone(),
                firewall: JsonFirewallInfo {
                    hostname: context.metadata.firewall_host.clone(),
                    model: context.metadata.firewall_model.clone(),
                    panos_version: context.metadata.panos_version.clone(),
                    serial: None,
                },
            },
        }
    }
    
    /// Generate Jira format
    fn generate_jira(&self, context: &ReportContext) -> JiraExport {
        let issues: Vec<JiraIssue> = context.findings.iter()
            .filter(|f| matches!(f.severity, Severity::Critical | Severity::High | Severity::Medium))
            .map(|f| {
                let priority = match f.severity {
                    Severity::Critical => "Highest",
                    Severity::High => "High",
                    Severity::Medium => "Medium",
                    _ => "Low",
                };
                
                let issue_type = match f.severity {
                    Severity::Critical => "Bug",
                    _ => "Task",
                };
                
                JiraIssue {
                    summary: format!("[{}] {}", context.metadata.firewall_host, f.title),
                    description: format!(
                        "h3. Description\n{}\n\nh3. Evidence\n{{{}}}\n{}\n{{{}}}\n\nh3. Recommendation\n{}",
                        f.description, "code", f.evidence, "code", f.recommendation
                    ),
                    issuetype: issue_type.to_string(),
                    priority: priority.to_string(),
                    labels: vec![
                        "vortex".to_string(),
                        "firewall".to_string(),
                        f.bucket.tier_name().to_lowercase().replace(' ', "-"),
                    ],
                    components: Some(vec!["Network Infrastructure".to_string()]),
                    custom_fields: None,
                }
            })
            .collect();
        
        JiraExport {
            issues,
            metadata: JsonMetadata {
                title: context.metadata.title.clone(),
                subtitle: context.metadata.subtitle.clone(),
                generated_at: context.metadata.generated_at.to_rfc3339(),
                author: context.metadata.author.clone(),
                reference_id: context.metadata.reference_id.clone(),
                version: context.metadata.version.clone(),
                firewall: JsonFirewallInfo {
                    hostname: context.metadata.firewall_host.clone(),
                    model: context.metadata.firewall_model.clone(),
                    panos_version: context.metadata.panos_version.clone(),
                    serial: None,
                },
            },
        }
    }
    
    /// Serialize to JSON string
    fn to_json<T: Serialize>(&self, value: &T) -> Result<String, ReportError> {
        if self.pretty {
            serde_json::to_string_pretty(value)
        } else {
            serde_json::to_string(value)
        }
        .map_err(|e| ReportError {
            message: format!("JSON serialization failed: {}", e),
            kind: ReportErrorKind::SerializationError,
            source: None,
        })
    }
}

impl ReportGenerator for JsonReportGenerator {
    fn generate(&self, context: &ReportContext) -> Result<ReportOutput, ReportError> {
        let start = std::time::Instant::now();
        
        let report = self.build_report(context);
        let json = self.to_json(&report)?;
        let data = json.into_bytes();
        
        let filename = generate_filename("taceng_report", ReportFormat::Json, &context.metadata.firewall_host);
        
        Ok(ReportOutput::new(
            ReportFormat::Json,
            filename,
            data,
            start.elapsed().as_millis() as u64,
        ))
    }
    
    fn format(&self) -> ReportFormat {
        ReportFormat::Json
    }
    
    fn name(&self) -> &'static str {
        "JSON Report Generator"
    }
}

impl Default for JsonReportGenerator {
    fn default() -> Self {
        Self::new()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// ServiceNow Report Generator
// ═══════════════════════════════════════════════════════════════════════════════

/// ServiceNow format generator
pub struct ServiceNowReportGenerator {
    json_gen: JsonReportGenerator,
}

impl ServiceNowReportGenerator {
    pub fn new() -> Self {
        Self {
            json_gen: JsonReportGenerator::new(),
        }
    }
}

impl ReportGenerator for ServiceNowReportGenerator {
    fn generate(&self, context: &ReportContext) -> Result<ReportOutput, ReportError> {
        let start = std::time::Instant::now();
        
        let export = self.json_gen.generate_servicenow(context);
        let json = self.json_gen.to_json(&export)?;
        let data = json.into_bytes();
        
        let filename = generate_filename("taceng_servicenow", ReportFormat::ServiceNow, &context.metadata.firewall_host);
        
        Ok(ReportOutput::new(
            ReportFormat::ServiceNow,
            filename,
            data,
            start.elapsed().as_millis() as u64,
        ))
    }
    
    fn format(&self) -> ReportFormat {
        ReportFormat::ServiceNow
    }
    
    fn name(&self) -> &'static str {
        "ServiceNow Report Generator"
    }
}

impl Default for ServiceNowReportGenerator {
    fn default() -> Self {
        Self::new()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Jira Report Generator
// ═══════════════════════════════════════════════════════════════════════════════

/// Jira format generator
pub struct JiraReportGenerator {
    json_gen: JsonReportGenerator,
}

impl JiraReportGenerator {
    pub fn new() -> Self {
        Self {
            json_gen: JsonReportGenerator::new(),
        }
    }
}

impl ReportGenerator for JiraReportGenerator {
    fn generate(&self, context: &ReportContext) -> Result<ReportOutput, ReportError> {
        let start = std::time::Instant::now();
        
        let export = self.json_gen.generate_jira(context);
        let json = self.json_gen.to_json(&export)?;
        let data = json.into_bytes();
        
        let filename = generate_filename("taceng_jira", ReportFormat::Jira, &context.metadata.firewall_host);
        
        Ok(ReportOutput::new(
            ReportFormat::Jira,
            filename,
            data,
            start.elapsed().as_millis() as u64,
        ))
    }
    
    fn format(&self) -> ReportFormat {
        ReportFormat::Jira
    }
    
    fn name(&self) -> &'static str {
        "Jira Report Generator"
    }
}

impl Default for JiraReportGenerator {
    fn default() -> Self {
        Self::new()
    }
}
