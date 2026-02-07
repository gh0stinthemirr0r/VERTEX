//! PA-TACENG Analysis Engine
//!
//! Comprehensive analysis system for Palo Alto Networks firewall diagnostics.
//! Provides deep command output analysis, pattern correlation, insight generation,
//! and guided troubleshooting recommendations.
//!
//! # Architecture
//!
//! ```text
//! ┌─────────────────────────────────────────────────────────────────────────┐
//! │                        Analysis Engine                                   │
//! ├─────────────────────────────────────────────────────────────────────────┤
//! │  ┌───────────────┐  ┌───────────────┐  ┌───────────────┐               │
//! │  │   Analyzer    │  │  Correlator   │  │   Insights    │               │
//! │  │               │  │               │  │   Generator   │               │
//! │  │ • Pattern     │  │ • Cross-cmd   │  │               │               │
//! │  │   matching    │  │   analysis    │  │ • Actionable  │               │
//! │  │ • Anomaly     │  │ • Temporal    │  │   guidance    │               │
//! │  │   detection   │  │   correlation │  │ • KB links    │               │
//! │  │ • Metric      │  │ • Causal      │  │ • Severity    │               │
//! │  │   extraction  │  │   inference   │  │   ranking     │               │
//! │  └───────────────┘  └───────────────┘  └───────────────┘               │
//! │           │                  │                  │                       │
//! │           └──────────────────┴──────────────────┘                       │
//! │                              │                                          │
//! │                    ┌─────────▼─────────┐                                │
//! │                    │  Analysis Result  │                                │
//! │                    │                   │                                │
//! │                    │ • Findings        │                                │
//! │                    │ • Insights        │                                │
//! │                    │ • Correlations    │                                │
//! │                    │ • Recommendations │                                │
//! │                    └───────────────────┘                                │
//! └─────────────────────────────────────────────────────────────────────────┘
//! ```

pub mod analyzer;
pub mod correlator;
pub mod insights;
pub mod syntax;

// Re-exports for convenient access
pub use analyzer::CommandAnalyzer;
pub use correlator::CorrelationEngine;
pub use insights::InsightGenerator;
pub use syntax::{SyntaxHighlighter, HighlightedOutput};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::core::findings::Finding;
use crate::core::session::{BucketType, CommandResult, Severity};

// ═══════════════════════════════════════════════════════════════════════════════
// Core Analysis Types
// ═══════════════════════════════════════════════════════════════════════════════

/// Complete analysis result for a diagnostic session or scenario execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisResult {
    /// Unique identifier for this analysis
    pub id: String,
    
    /// When the analysis was performed
    pub analyzed_at: DateTime<Utc>,
    
    /// Analysis duration in milliseconds
    pub duration_ms: u64,
    
    /// Individual command analyses
    pub command_analyses: Vec<CommandAnalysis>,
    
    /// Generated insights from pattern analysis
    pub insights: Vec<Insight>,
    
    /// Cross-command correlations discovered
    pub correlations: Vec<Correlation>,
    
    /// Consolidated findings with deduplication
    pub findings: Vec<Finding>,
    
    /// Prioritized recommendations
    pub recommendations: Vec<Recommendation>,
    
    /// Overall analysis summary
    pub summary: AnalysisSummary,
    
    /// Metadata about the analysis context
    pub metadata: AnalysisMetadata,
}

/// Analysis of a single command's output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandAnalysis {
    /// Command identifier
    pub command_id: String,
    
    /// The actual command executed
    pub command: String,
    
    /// Human-readable command description
    pub description: String,
    
    /// Associated bucket type
    pub bucket_type: BucketType,
    
    /// Raw output from the command
    pub raw_output: String,
    
    /// Syntax-highlighted output segments
    pub highlighted_segments: Vec<HighlightedSegment>,
    
    /// Extracted metrics and values
    pub extracted_metrics: HashMap<String, MetricValue>,
    
    /// Patterns matched in the output
    pub matched_patterns: Vec<MatchedPattern>,
    
    /// Anomalies detected
    pub anomalies: Vec<Anomaly>,
    
    /// Command-specific insights
    pub insights: Vec<Insight>,
    
    /// Findings generated from this command
    pub findings: Vec<Finding>,
    
    /// Execution metadata
    pub execution: CommandExecutionMeta,
}

/// Metadata about command execution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CommandExecutionMeta {
    /// When the command was executed
    pub executed_at: DateTime<Utc>,
    
    /// Execution duration in milliseconds
    pub duration_ms: u64,
    
    /// Whether execution succeeded
    pub success: bool,
    
    /// Error message if execution failed
    pub error: Option<String>,
    
    /// Output size in bytes
    pub output_size_bytes: usize,
    
    /// Number of lines in output
    pub line_count: usize,
}

// ═══════════════════════════════════════════════════════════════════════════════
// Insight Types
// ═══════════════════════════════════════════════════════════════════════════════

/// An actionable insight derived from analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Insight {
    /// Unique insight identifier
    pub id: String,
    
    /// Insight category
    pub category: InsightCategory,
    
    /// Severity level
    pub severity: Severity,
    
    /// Short title
    pub title: String,
    
    /// Detailed description
    pub description: String,
    
    /// Technical explanation for advanced users
    pub technical_detail: Option<String>,
    
    /// Evidence supporting this insight
    pub evidence: Vec<Evidence>,
    
    /// Related KB articles
    pub kb_articles: Vec<KnowledgeBaseArticle>,
    
    /// Suggested actions
    pub suggested_actions: Vec<SuggestedAction>,
    
    /// Confidence score (0.0 - 1.0)
    pub confidence: f64,
    
    /// Related command IDs
    pub related_commands: Vec<String>,
    
    /// Tags for filtering/grouping
    pub tags: Vec<String>,
}

/// Categories of insights
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum InsightCategory {
    /// Performance-related insights
    Performance,
    
    /// Security posture insights
    Security,
    
    /// Configuration issues
    Configuration,
    
    /// Resource utilization
    Resources,
    
    /// High availability concerns
    HighAvailability,
    
    /// Connectivity issues
    Connectivity,
    
    /// Policy effectiveness
    Policy,
    
    /// Logging and monitoring
    Logging,
    
    /// Best practice recommendations
    BestPractice,
    
    /// Capacity planning
    Capacity,
    
    /// Troubleshooting guidance
    Troubleshooting,
}

impl InsightCategory {
    /// Get display name for the category
    pub fn display_name(&self) -> &'static str {
        match self {
            Self::Performance => "Performance",
            Self::Security => "Security",
            Self::Configuration => "Configuration",
            Self::Resources => "Resource Utilization",
            Self::HighAvailability => "High Availability",
            Self::Connectivity => "Connectivity",
            Self::Policy => "Policy",
            Self::Logging => "Logging & Monitoring",
            Self::BestPractice => "Best Practice",
            Self::Capacity => "Capacity Planning",
            Self::Troubleshooting => "Troubleshooting",
        }
    }
    
    /// Get icon identifier for UI
    pub fn icon(&self) -> &'static str {
        match self {
            Self::Performance => "gauge",
            Self::Security => "shield",
            Self::Configuration => "settings",
            Self::Resources => "cpu",
            Self::HighAvailability => "layers",
            Self::Connectivity => "network",
            Self::Policy => "file-check",
            Self::Logging => "file-text",
            Self::BestPractice => "star",
            Self::Capacity => "trending-up",
            Self::Troubleshooting => "tool",
        }
    }
    
    /// Get category color (hex)
    pub fn color(&self) -> &'static str {
        match self {
            Self::Performance => "#f59e0b",
            Self::Security => "#ef4444",
            Self::Configuration => "#8b5cf6",
            Self::Resources => "#06b6d4",
            Self::HighAvailability => "#10b981",
            Self::Connectivity => "#3b82f6",
            Self::Policy => "#6366f1",
            Self::Logging => "#84cc16",
            Self::BestPractice => "#eab308",
            Self::Capacity => "#f97316",
            Self::Troubleshooting => "#ec4899",
        }
    }
}

/// Evidence supporting an insight
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Evidence {
    /// Source command ID
    pub command_id: String,
    
    /// Relevant output excerpt
    pub excerpt: String,
    
    /// Line numbers in original output (start, end)
    pub line_range: Option<(usize, usize)>,
    
    /// Highlighted version of the excerpt
    pub highlighted: Option<Vec<HighlightedSegment>>,
    
    /// Explanation of why this is evidence
    pub explanation: String,
}

/// Knowledge base article reference
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeBaseArticle {
    /// Article ID or reference
    pub id: String,
    
    /// Article title
    pub title: String,
    
    /// Full URL
    pub url: String,
    
    /// Brief description
    pub description: Option<String>,
    
    /// Relevance score (0.0 - 1.0)
    pub relevance: f64,
}

/// A suggested action to address an insight
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuggestedAction {
    /// Action priority (1 = highest)
    pub priority: u8,
    
    /// Short action title
    pub title: String,
    
    /// Detailed steps
    pub steps: Vec<String>,
    
    /// Commands to execute (if applicable)
    pub commands: Vec<String>,
    
    /// Estimated impact
    pub impact: ActionImpact,
    
    /// Risk level of taking this action
    pub risk: ActionRisk,
    
    /// Whether this requires a maintenance window
    pub requires_maintenance_window: bool,
}

/// Impact level of an action
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionImpact {
    /// Minimal impact on operations
    Low,
    /// Moderate impact, some services affected
    Medium,
    /// Significant impact, major services affected
    High,
    /// Critical impact, full service disruption possible
    Critical,
}

/// Risk level of an action
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ActionRisk {
    /// Safe to execute anytime
    None,
    /// Low risk, reversible
    Low,
    /// Moderate risk, verify before executing
    Medium,
    /// High risk, requires approval
    High,
}

// ═══════════════════════════════════════════════════════════════════════════════
// Correlation Types
// ═══════════════════════════════════════════════════════════════════════════════

/// A correlation between multiple commands or findings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Correlation {
    /// Unique correlation identifier
    pub id: String,
    
    /// Correlation type
    pub correlation_type: CorrelationType,
    
    /// Strength of correlation (0.0 - 1.0)
    pub strength: f64,
    
    /// Commands involved in this correlation
    pub command_ids: Vec<String>,
    
    /// Findings involved
    pub finding_ids: Vec<String>,
    
    /// Description of the correlation
    pub description: String,
    
    /// Causal hypothesis if applicable
    pub causal_hypothesis: Option<String>,
    
    /// Supporting evidence
    pub evidence: Vec<Evidence>,
}

/// Types of correlations
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CorrelationType {
    /// Same root cause
    CommonCause,
    
    /// One issue causes another
    CausalChain,
    
    /// Issues that frequently occur together
    CoOccurrence,
    
    /// Temporal relationship
    Temporal,
    
    /// Resource contention
    ResourceContention,
    
    /// Configuration dependency
    ConfigurationDependency,
}

// ═══════════════════════════════════════════════════════════════════════════════
// Pattern & Anomaly Types
// ═══════════════════════════════════════════════════════════════════════════════

/// A pattern matched in command output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatchedPattern {
    /// Pattern name
    pub name: String,
    
    /// Pattern regex or identifier
    pub pattern: String,
    
    /// Matched text
    pub matched_text: String,
    
    /// Extracted capture groups
    pub captures: HashMap<String, String>,
    
    /// Line number where match occurred
    pub line_number: usize,
    
    /// Character position in line
    pub position: usize,
}

/// An anomaly detected in command output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Anomaly {
    /// Anomaly identifier
    pub id: String,
    
    /// Anomaly type
    pub anomaly_type: AnomalyType,
    
    /// Severity level
    pub severity: Severity,
    
    /// Short description
    pub title: String,
    
    /// Detailed description
    pub description: String,
    
    /// The anomalous value or text
    pub value: String,
    
    /// Expected value or range (if applicable)
    pub expected: Option<String>,
    
    /// Line number in output
    pub line_number: Option<usize>,
    
    /// Recommendation for addressing
    pub recommendation: String,
}

/// Types of anomalies
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnomalyType {
    /// Value exceeds threshold
    ThresholdExceeded,
    
    /// Value below minimum
    BelowMinimum,
    
    /// Unexpected state
    UnexpectedState,
    
    /// Error condition
    ErrorCondition,
    
    /// Warning condition
    WarningCondition,
    
    /// Missing expected data
    MissingData,
    
    /// Inconsistent values
    Inconsistency,
    
    /// Counter increment (drops, errors)
    CounterIncrement,
    
    /// Resource exhaustion
    ResourceExhaustion,
}

// ═══════════════════════════════════════════════════════════════════════════════
// Metric Types
// ═══════════════════════════════════════════════════════════════════════════════

/// A metric value extracted from command output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricValue {
    /// Metric name
    pub name: String,
    
    /// The value
    pub value: MetricData,
    
    /// Unit of measurement
    pub unit: Option<String>,
    
    /// Timestamp of the metric
    pub timestamp: Option<DateTime<Utc>>,
    
    /// Threshold information
    pub thresholds: Option<MetricThresholds>,
    
    /// Current status based on thresholds
    pub status: MetricStatus,
}

/// Metric data variants
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "value")]
pub enum MetricData {
    /// Integer value
    Integer(i64),
    
    /// Floating point value
    Float(f64),
    
    /// Percentage (0-100)
    Percentage(f64),
    
    /// Boolean value
    Boolean(bool),
    
    /// String value
    String(String),
    
    /// Duration in seconds
    Duration(f64),
    
    /// Byte count
    Bytes(u64),
    
    /// Rate (per second)
    Rate(f64),
}

/// Threshold configuration for a metric
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricThresholds {
    /// Warning threshold
    pub warning: Option<f64>,
    
    /// Critical threshold
    pub critical: Option<f64>,
    
    /// Whether higher is worse (true) or lower is worse (false)
    pub higher_is_worse: bool,
}

/// Status of a metric relative to thresholds
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MetricStatus {
    /// Within normal range
    Normal,
    
    /// Approaching threshold
    Warning,
    
    /// Exceeded critical threshold
    Critical,
    
    /// Unable to determine status
    Unknown,
}

// ═══════════════════════════════════════════════════════════════════════════════
// Syntax Highlighting Types
// ═══════════════════════════════════════════════════════════════════════════════

/// A segment of highlighted output
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HighlightedSegment {
    /// The text content
    pub text: String,
    
    /// Token type for styling
    pub token_type: TokenType,
    
    /// Line number (1-indexed)
    pub line: usize,
    
    /// Column position (0-indexed)
    pub column: usize,
    
    /// Whether this segment is part of an anomaly
    pub is_anomaly: bool,
    
    /// Optional annotation
    pub annotation: Option<String>,
}

/// Token types for syntax highlighting
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum TokenType {
    /// Plain text
    Text,
    
    /// Command prompt
    Prompt,
    
    /// Command being executed
    Command,
    
    /// Keywords (yes, no, enabled, disabled, etc.)
    Keyword,
    
    /// Numeric values
    Number,
    
    /// IP addresses
    IpAddress,
    
    /// MAC addresses
    MacAddress,
    
    /// Interface names
    Interface,
    
    /// Status indicators (up, down, active, etc.)
    Status,
    
    /// Success status
    StatusSuccess,
    
    /// Warning status
    StatusWarning,
    
    /// Error/failure status
    StatusError,
    
    /// Timestamps
    Timestamp,
    
    /// Table headers
    TableHeader,
    
    /// Table separators
    TableSeparator,
    
    /// Counter names
    CounterName,
    
    /// Counter values
    CounterValue,
    
    /// Error messages
    Error,
    
    /// Warning messages
    Warning,
    
    /// Information messages
    Info,
    
    /// Comments or notes
    Comment,
    
    /// Configuration keys
    ConfigKey,
    
    /// Configuration values
    ConfigValue,
    
    /// Percentage values
    Percentage,
    
    /// Byte/size values
    ByteSize,
    
    /// Duration values
    Duration,
    
    /// Zone names
    Zone,
    
    /// Policy/rule names
    PolicyName,
    
    /// Application names
    AppName,
    
    /// User names
    Username,
    
    /// Highlighted/important
    Highlight,
    
    /// Matched pattern
    Match,
}

impl TokenType {
    /// Get CSS class name for this token type
    pub fn css_class(&self) -> &'static str {
        match self {
            Self::Text => "token-text",
            Self::Prompt => "token-prompt",
            Self::Command => "token-command",
            Self::Keyword => "token-keyword",
            Self::Number => "token-number",
            Self::IpAddress => "token-ip",
            Self::MacAddress => "token-mac",
            Self::Interface => "token-interface",
            Self::Status => "token-status",
            Self::StatusSuccess => "token-status-success",
            Self::StatusWarning => "token-status-warning",
            Self::StatusError => "token-status-error",
            Self::Timestamp => "token-timestamp",
            Self::TableHeader => "token-table-header",
            Self::TableSeparator => "token-table-sep",
            Self::CounterName => "token-counter-name",
            Self::CounterValue => "token-counter-value",
            Self::Error => "token-error",
            Self::Warning => "token-warning",
            Self::Info => "token-info",
            Self::Comment => "token-comment",
            Self::ConfigKey => "token-config-key",
            Self::ConfigValue => "token-config-value",
            Self::Percentage => "token-percentage",
            Self::ByteSize => "token-byte-size",
            Self::Duration => "token-duration",
            Self::Zone => "token-zone",
            Self::PolicyName => "token-policy",
            Self::AppName => "token-app",
            Self::Username => "token-user",
            Self::Highlight => "token-highlight",
            Self::Match => "token-match",
        }
    }
    
    /// Get default color for this token type (hex)
    pub fn default_color(&self) -> &'static str {
        match self {
            Self::Text => "#e2e8f0",
            Self::Prompt => "#94a3b8",
            Self::Command => "#38bdf8",
            Self::Keyword => "#c084fc",
            Self::Number => "#fbbf24",
            Self::IpAddress => "#34d399",
            Self::MacAddress => "#22d3d8",
            Self::Interface => "#60a5fa",
            Self::Status => "#a78bfa",
            Self::StatusSuccess => "#22c55e",
            Self::StatusWarning => "#f59e0b",
            Self::StatusError => "#ef4444",
            Self::Timestamp => "#94a3b8",
            Self::TableHeader => "#818cf8",
            Self::TableSeparator => "#475569",
            Self::CounterName => "#67e8f9",
            Self::CounterValue => "#fde047",
            Self::Error => "#f87171",
            Self::Warning => "#fbbf24",
            Self::Info => "#60a5fa",
            Self::Comment => "#64748b",
            Self::ConfigKey => "#a78bfa",
            Self::ConfigValue => "#4ade80",
            Self::Percentage => "#fb923c",
            Self::ByteSize => "#2dd4bf",
            Self::Duration => "#c4b5fd",
            Self::Zone => "#f472b6",
            Self::PolicyName => "#818cf8",
            Self::AppName => "#38bdf8",
            Self::Username => "#fb7185",
            Self::Highlight => "#fef08a",
            Self::Match => "#a3e635",
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Summary & Recommendation Types
// ═══════════════════════════════════════════════════════════════════════════════

/// Overall analysis summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisSummary {
    /// Total commands analyzed
    pub commands_analyzed: usize,
    
    /// Commands with issues
    pub commands_with_issues: usize,
    
    /// Total findings count
    pub total_findings: usize,
    
    /// Findings by severity
    pub findings_by_severity: HashMap<Severity, usize>,
    
    /// Total insights generated
    pub total_insights: usize,
    
    /// Insights by category
    pub insights_by_category: HashMap<InsightCategory, usize>,
    
    /// Total correlations discovered
    pub total_correlations: usize,
    
    /// Key metrics extracted
    pub key_metrics: Vec<KeyMetric>,
    
    /// Executive summary text
    pub executive_summary: String,
    
    /// Top priorities
    pub top_priorities: Vec<String>,
}

/// A key metric for the summary
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyMetric {
    /// Metric name
    pub name: String,
    
    /// Current value (formatted)
    pub value: String,
    
    /// Status
    pub status: MetricStatus,
    
    /// Trend indicator
    pub trend: Option<MetricTrend>,
}

/// Trend direction for metrics
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MetricTrend {
    Improving,
    Stable,
    Degrading,
}

/// A prioritized recommendation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recommendation {
    /// Priority rank (1 = highest)
    pub priority: u8,
    
    /// Recommendation category
    pub category: InsightCategory,
    
    /// Severity of the underlying issue
    pub severity: Severity,
    
    /// Short title
    pub title: String,
    
    /// Detailed description
    pub description: String,
    
    /// Implementation steps
    pub steps: Vec<String>,
    
    /// Expected benefit
    pub expected_benefit: String,
    
    /// Related finding IDs
    pub related_findings: Vec<String>,
    
    /// Related insight IDs
    pub related_insights: Vec<String>,
    
    /// Estimated effort
    pub effort: EffortLevel,
    
    /// Business impact if not addressed
    pub business_impact: String,
}

/// Effort level for implementing a recommendation
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EffortLevel {
    /// Quick fix, < 1 hour
    Minimal,
    
    /// Small task, 1-4 hours
    Low,
    
    /// Medium task, 4-8 hours
    Medium,
    
    /// Significant effort, 1-3 days
    High,
    
    /// Major project, > 3 days
    Major,
}

// ═══════════════════════════════════════════════════════════════════════════════
// Metadata Types
// ═══════════════════════════════════════════════════════════════════════════════

/// Metadata about the analysis context
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisMetadata {
    /// Source session ID
    pub session_id: Option<String>,
    
    /// Source scenario ID
    pub scenario_id: Option<String>,
    
    /// Firewall hostname
    pub firewall_host: Option<String>,
    
    /// Firewall model
    pub firewall_model: Option<String>,
    
    /// PAN-OS version
    pub panos_version: Option<String>,
    
    /// Analysis engine version
    pub engine_version: String,
    
    /// Buckets included in analysis
    pub buckets_analyzed: Vec<BucketType>,
    
    /// Analysis configuration
    pub config: AnalysisConfig,
}

/// Configuration for analysis behavior
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisConfig {
    /// Enable syntax highlighting
    pub enable_highlighting: bool,
    
    /// Enable correlation analysis
    pub enable_correlation: bool,
    
    /// Minimum severity to report
    pub min_severity: Severity,
    
    /// Maximum insights to generate
    pub max_insights: usize,
    
    /// Include raw output in results
    pub include_raw_output: bool,
    
    /// Custom threshold overrides
    pub threshold_overrides: HashMap<String, f64>,
}

impl Default for AnalysisConfig {
    fn default() -> Self {
        Self {
            enable_highlighting: true,
            enable_correlation: true,
            min_severity: Severity::Info,
            max_insights: 100,
            include_raw_output: true,
            threshold_overrides: HashMap::new(),
        }
    }
}

// ═══════════════════════════════════════════════════════════════════════════════
// Analysis Engine (Main Entry Point)
// ═══════════════════════════════════════════════════════════════════════════════

/// Main analysis engine coordinating all analysis components
pub struct AnalysisEngine {
    /// Command output analyzer
    pub analyzer: CommandAnalyzer,
    
    /// Correlation engine
    pub correlator: CorrelationEngine,
    
    /// Insight generator
    pub insights: InsightGenerator,
    
    /// Syntax highlighter
    pub highlighter: SyntaxHighlighter,
    
    /// Configuration
    pub config: AnalysisConfig,
}

impl AnalysisEngine {
    /// Create a new analysis engine with default configuration
    pub fn new() -> Self {
        Self::with_config(AnalysisConfig::default())
    }
    
    /// Create a new analysis engine with custom configuration
    pub fn with_config(config: AnalysisConfig) -> Self {
        Self {
            analyzer: CommandAnalyzer::new(),
            correlator: CorrelationEngine::new(),
            insights: InsightGenerator::new(),
            highlighter: SyntaxHighlighter::new(),
            config,
        }
    }
    
    /// Analyze a collection of command results
    pub fn analyze(&self, results: &[CommandResult], metadata: AnalysisMetadata) -> AnalysisResult {
        let start = std::time::Instant::now();
        let id = uuid::Uuid::new_v4().to_string();
        
        // Analyze each command
        let mut command_analyses: Vec<CommandAnalysis> = results
            .iter()
            .map(|r| self.analyzer.analyze_command(r, &self.highlighter, &self.config))
            .collect();
        
        // Collect all findings
        let mut all_findings: Vec<Finding> = command_analyses
            .iter()
            .flat_map(|ca| ca.findings.clone())
            .collect();
        
        // Run correlation analysis
        let correlations = if self.config.enable_correlation {
            self.correlator.find_correlations(&command_analyses)
        } else {
            Vec::new()
        };
        
        // Generate insights
        let insights = self.insights.generate(
            &command_analyses,
            &correlations,
            &all_findings,
            self.config.max_insights,
        );
        
        // Generate recommendations
        let recommendations = self.generate_recommendations(&insights, &all_findings);
        
        // Build summary
        let summary = self.build_summary(&command_analyses, &insights, &correlations, &all_findings);
        
        // Deduplicate findings
        all_findings = self.deduplicate_findings(all_findings);
        
        AnalysisResult {
            id,
            analyzed_at: Utc::now(),
            duration_ms: start.elapsed().as_millis() as u64,
            command_analyses,
            insights,
            correlations,
            findings: all_findings,
            recommendations,
            summary,
            metadata,
        }
    }
    
    /// Generate prioritized recommendations from insights and findings
    fn generate_recommendations(&self, insights: &[Insight], findings: &[Finding]) -> Vec<Recommendation> {
        let mut recommendations = Vec::new();
        
        // Create recommendations from critical/high severity insights
        for insight in insights.iter().filter(|i| matches!(i.severity, Severity::Critical | Severity::High)) {
            let priority = match insight.severity {
                Severity::Critical => 1,
                Severity::High => 2,
                _ => 3,
            };
            
            recommendations.push(Recommendation {
                priority,
                category: insight.category,
                severity: insight.severity,
                title: insight.title.clone(),
                description: insight.description.clone(),
                steps: insight.suggested_actions.iter()
                    .flat_map(|a| a.steps.clone())
                    .collect(),
                expected_benefit: format!("Resolves {} issue", insight.category.display_name().to_lowercase()),
                related_findings: Vec::new(),
                related_insights: vec![insight.id.clone()],
                effort: EffortLevel::Medium,
                business_impact: format!("Potential {} impact if not addressed", 
                    if insight.severity == Severity::Critical { "critical" } else { "significant" }),
            });
        }
        
        // Sort by priority
        recommendations.sort_by_key(|r| r.priority);
        
        recommendations
    }
    
    /// Build analysis summary
    fn build_summary(
        &self,
        commands: &[CommandAnalysis],
        insights: &[Insight],
        correlations: &[Correlation],
        findings: &[Finding],
    ) -> AnalysisSummary {
        let mut findings_by_severity: HashMap<Severity, usize> = HashMap::new();
        for finding in findings {
            *findings_by_severity.entry(finding.severity).or_insert(0) += 1;
        }
        
        let mut insights_by_category: HashMap<InsightCategory, usize> = HashMap::new();
        for insight in insights {
            *insights_by_category.entry(insight.category).or_insert(0) += 1;
        }
        
        let commands_with_issues = commands.iter()
            .filter(|c| !c.findings.is_empty() || !c.anomalies.is_empty())
            .count();
        
        let critical_count = findings_by_severity.get(&Severity::Critical).copied().unwrap_or(0);
        let high_count = findings_by_severity.get(&Severity::High).copied().unwrap_or(0);
        
        let executive_summary = if critical_count > 0 {
            format!(
                "Analysis identified {} critical and {} high severity findings requiring immediate attention. \
                 {} commands showed anomalies out of {} analyzed.",
                critical_count, high_count, commands_with_issues, commands.len()
            )
        } else if high_count > 0 {
            format!(
                "Analysis identified {} high severity findings that should be addressed. \
                 Overall system health appears stable with {} commands analyzed.",
                high_count, commands.len()
            )
        } else {
            format!(
                "System appears healthy. {} commands analyzed with {} minor findings. \
                 No critical issues detected.",
                commands.len(), findings.len()
            )
        };
        
        let top_priorities: Vec<String> = insights
            .iter()
            .filter(|i| matches!(i.severity, Severity::Critical | Severity::High))
            .take(5)
            .map(|i| i.title.clone())
            .collect();
        
        AnalysisSummary {
            commands_analyzed: commands.len(),
            commands_with_issues,
            total_findings: findings.len(),
            findings_by_severity,
            total_insights: insights.len(),
            insights_by_category,
            total_correlations: correlations.len(),
            key_metrics: Vec::new(), // Populated by specific analyzers
            executive_summary,
            top_priorities,
        }
    }
    
    /// Deduplicate findings based on title and severity
    fn deduplicate_findings(&self, findings: Vec<Finding>) -> Vec<Finding> {
        let mut seen: HashMap<(String, Severity), Finding> = HashMap::new();
        
        for finding in findings {
            let key = (finding.title.clone(), finding.severity);
            seen.entry(key).or_insert(finding);
        }
        
        seen.into_values().collect()
    }
}

impl Default for AnalysisEngine {
    fn default() -> Self {
        Self::new()
    }
}
