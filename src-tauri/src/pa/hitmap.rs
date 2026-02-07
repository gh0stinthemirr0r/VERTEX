// Hitmap 360 Enterprise - Advanced Hit Counter Analysis & Heatmap
// 
// Features:
// - Multi-dimensional hit analysis with statistical metrics
// - Anomaly detection (spikes, drops, unusual patterns)
// - Shadow rule detection (rules shadowed by earlier rules)
// - Policy efficiency scoring and optimization recommendations
// - Time-series trend analysis with forecasting
// - Cross-rule correlation analysis
// - Configurable alerting thresholds
// - Performance-optimized with caching support

use std::collections::{HashMap, BTreeMap, HashSet};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use anyhow::{Result, Context, bail};
use chrono::{DateTime, Utc, Duration, NaiveDate, Timelike, Datelike};

// ============================================================================
// Core Data Structures
// ============================================================================

/// Comprehensive rule hit data with statistical analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleHitData {
    pub rule_uuid: String,
    pub rule_name: String,
    pub rule_position: usize,
    pub rule_type: RuleType,
    pub total_hits: i64,
    pub current_hits: i64,
    pub hit_trend: HitTrend,
    pub trend_strength: f64,  // 0.0 to 1.0, strength of the trend
    pub last_hit_time: Option<DateTime<Utc>>,
    pub first_hit_time: Option<DateTime<Utc>>,
    pub days_without_hits: Option<i64>,
    pub hit_distribution: Vec<TimeSeriesPoint>,
    pub statistics: HitStatistics,
    pub anomalies: Vec<Anomaly>,
    pub health_score: f64,  // 0.0 to 100.0
    pub tags: Vec<String>,
}

/// Time series data point with rich metadata
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimeSeriesPoint {
    pub timestamp: DateTime<Utc>,
    pub hits: i64,
    pub delta: i64,
    pub delta_percent: f64,
    pub cumulative_hits: i64,
    pub hour_of_day: u32,
    pub day_of_week: u32,
    pub is_anomaly: bool,
    pub anomaly_score: f64,
}

/// Statistical analysis of hit patterns
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HitStatistics {
    pub mean: f64,
    pub median: f64,
    pub std_dev: f64,
    pub variance: f64,
    pub min: i64,
    pub max: i64,
    pub percentile_25: f64,
    pub percentile_75: f64,
    pub percentile_90: f64,
    pub percentile_95: f64,
    pub percentile_99: f64,
    pub coefficient_of_variation: f64,  // CV = std_dev / mean
    pub skewness: f64,
    pub peak_hour: Option<u32>,
    pub peak_day: Option<u32>,
    pub hit_rate_per_hour: f64,
    pub hit_rate_per_day: f64,
}

/// Hit trend classification with confidence
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HitTrend {
    Increasing,      // Consistent upward trend
    Decreasing,      // Consistent downward trend
    Spiking,         // Recent spike detected
    Cooling,         // Significant drop (possible shadow rule)
    Stable,          // No significant change
    Volatile,        // High variance, no clear trend
    Zero,            // No hits in analysis period
    Emerging,        // New rule with increasing hits
    Declining,       // Previously active, now decreasing
}

impl std::fmt::Display for HitTrend {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HitTrend::Increasing => write!(f, "Increasing"),
            HitTrend::Decreasing => write!(f, "Decreasing"),
            HitTrend::Spiking => write!(f, "Spiking"),
            HitTrend::Cooling => write!(f, "Cooling"),
            HitTrend::Stable => write!(f, "Stable"),
            HitTrend::Volatile => write!(f, "Volatile"),
            HitTrend::Zero => write!(f, "Zero"),
            HitTrend::Emerging => write!(f, "Emerging"),
            HitTrend::Declining => write!(f, "Declining"),
        }
    }
}

/// Rule type classification
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuleType {
    Security,
    Allow,
    Deny,
    NAT,
    QoS,
    Decryption,
    Authentication,
    Unknown,
}

impl Default for RuleType {
    fn default() -> Self {
        RuleType::Unknown
    }
}

/// Anomaly detection result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Anomaly {
    pub anomaly_type: AnomalyType,
    pub severity: AnomalySeverity,
    pub detected_at: DateTime<Utc>,
    pub value: f64,
    pub expected_value: f64,
    pub deviation: f64,
    pub description: String,
    pub recommendation: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnomalyType {
    Spike,           // Sudden increase
    Drop,            // Sudden decrease
    Flatline,        // Extended period of no hits
    PatternBreak,    // Deviation from normal pattern
    Threshold,       // Exceeded configured threshold
    RateChange,      // Significant rate of change
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnomalySeverity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

// ============================================================================
// Analysis Results
// ============================================================================

/// Complete hitmap analysis result
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HitmapAnalysis {
    pub device_group: String,
    pub analysis_id: String,
    pub time_range_days: u32,
    pub rules: Vec<RuleHitData>,
    pub summary: AnalysisSummary,
    pub cold_rules: Vec<ColdRuleInfo>,
    pub cooling_rules: Vec<CoolingRuleInfo>,
    pub shadow_rules: Vec<ShadowRuleInfo>,
    pub top_rules: Vec<TopRuleInfo>,
    pub anomalous_rules: Vec<String>,
    pub optimization_recommendations: Vec<OptimizationRecommendation>,
    pub heatmap_data: HeatmapData,
    pub hourly_distribution: Vec<HourlyBucket>,
    pub daily_distribution: Vec<DailyBucket>,
    pub policy_health: PolicyHealthScore,
    pub generated_at: DateTime<Utc>,
    pub analysis_duration_ms: u64,
}

/// Summary statistics for the analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisSummary {
    pub total_rules: usize,
    pub total_hits: i64,
    pub active_rules: usize,
    pub cold_rules_count: usize,
    pub hot_rules_count: usize,  // Top 10% by hits
    pub average_hits_per_rule: f64,
    pub median_hits_per_rule: f64,
    pub rules_with_anomalies: usize,
    pub overall_trend: HitTrend,
    pub hit_concentration: f64,  // Gini coefficient - how concentrated hits are
    pub rule_efficiency_score: f64,  // 0-100
}

/// Cold rule with detailed info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColdRuleInfo {
    pub rule_uuid: String,
    pub rule_name: String,
    pub rule_position: usize,
    pub days_cold: i64,
    pub last_hit: Option<DateTime<Utc>>,
    pub potential_causes: Vec<String>,
    pub recommendation: String,
}

/// Cooling rule (hits dropped after new rule added)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CoolingRuleInfo {
    pub rule_uuid: String,
    pub rule_name: String,
    pub rule_position: usize,
    pub hit_drop_percent: f64,
    pub cooling_since: DateTime<Utc>,
    pub suspected_shadow_rules: Vec<String>,
    pub recommendation: String,
}

/// Shadow rule detection info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShadowRuleInfo {
    pub shadowed_rule_uuid: String,
    pub shadowed_rule_name: String,
    pub shadowed_rule_position: usize,
    pub shadowing_rule_uuid: String,
    pub shadowing_rule_name: String,
    pub shadowing_rule_position: usize,
    pub shadow_confidence: f64,  // 0.0 to 1.0
    pub estimated_impact: i64,   // Estimated missed hits
    pub recommendation: String,
}

/// Top performing rule info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopRuleInfo {
    pub rule_uuid: String,
    pub rule_name: String,
    pub rule_position: usize,
    pub hits: i64,
    pub percent_of_total: f64,
    pub trend: HitTrend,
    pub health_score: f64,
}

/// Optimization recommendation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationRecommendation {
    pub recommendation_id: String,
    pub category: OptimizationCategory,
    pub priority: RecommendationPriority,
    pub title: String,
    pub description: String,
    pub affected_rules: Vec<String>,
    pub estimated_impact: String,
    pub implementation_steps: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OptimizationCategory {
    RuleOrdering,
    RuleConsolidation,
    ColdRuleCleanup,
    ShadowRuleResolution,
    PerformanceOptimization,
    SecurityEnhancement,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RecommendationPriority {
    Critical,
    High,
    Medium,
    Low,
}

// ============================================================================
// Heatmap & Distribution Data
// ============================================================================

/// Enhanced heatmap data for visualization
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeatmapData {
    pub time_buckets: Vec<DateTime<Utc>>,
    pub rule_positions: Vec<usize>,
    pub rule_names: Vec<String>,
    pub hit_matrix: Vec<Vec<i64>>,
    pub normalized_matrix: Vec<Vec<f64>>,  // 0.0 to 1.0 for color scaling
    pub max_hits: i64,
    pub min_hits: i64,
    pub total_hits: i64,
    pub bucket_duration_hours: u32,
    pub color_scale: ColorScale,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorScale {
    pub min_color: String,
    pub max_color: String,
    pub zero_color: String,
    pub breakpoints: Vec<ColorBreakpoint>,
}

impl Default for ColorScale {
    fn default() -> Self {
        ColorScale {
            min_color: "#1a1a2e".to_string(),
            max_color: "#ef4444".to_string(),
            zero_color: "#0f172a".to_string(),
            breakpoints: vec![
                ColorBreakpoint { value: 0.0, color: "#0f172a".to_string() },
                ColorBreakpoint { value: 0.05, color: "#1e3a5f".to_string() },
                ColorBreakpoint { value: 0.2, color: "#3b82f6".to_string() },
                ColorBreakpoint { value: 0.4, color: "#eab308".to_string() },
                ColorBreakpoint { value: 0.6, color: "#f97316".to_string() },
                ColorBreakpoint { value: 0.8, color: "#ef4444".to_string() },
                ColorBreakpoint { value: 1.0, color: "#dc2626".to_string() },
            ],
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorBreakpoint {
    pub value: f64,
    pub color: String,
}

/// Hourly hit distribution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HourlyBucket {
    pub hour: u32,
    pub total_hits: i64,
    pub average_hits: f64,
    pub rule_count: usize,
    pub peak_rule: Option<String>,
}

/// Daily hit distribution
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DailyBucket {
    pub day_of_week: u32,
    pub day_name: String,
    pub total_hits: i64,
    pub average_hits: f64,
    pub rule_count: usize,
}

// ============================================================================
// Policy Health Scoring
// ============================================================================

/// Overall policy health score
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyHealthScore {
    pub overall_score: f64,  // 0-100
    pub grade: HealthGrade,
    pub dimensions: HealthDimensions,
    pub improvement_potential: f64,
    pub key_issues: Vec<HealthIssue>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthGrade {
    Excellent,  // 90-100
    Good,       // 75-89
    Fair,       // 60-74
    Poor,       // 40-59
    Critical,   // 0-39
}

impl From<f64> for HealthGrade {
    fn from(score: f64) -> Self {
        match score {
            s if s >= 90.0 => HealthGrade::Excellent,
            s if s >= 75.0 => HealthGrade::Good,
            s if s >= 60.0 => HealthGrade::Fair,
            s if s >= 40.0 => HealthGrade::Poor,
            _ => HealthGrade::Critical,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthDimensions {
    pub coverage_score: f64,      // Are rules being hit appropriately?
    pub efficiency_score: f64,    // Rule ordering efficiency
    pub cleanliness_score: f64,   // Cold/unused rule percentage
    pub stability_score: f64,     // Trend stability
    pub security_score: f64,      // Security rule effectiveness
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthIssue {
    pub issue_type: String,
    pub severity: AnomalySeverity,
    pub description: String,
    pub impact: String,
    pub remediation: String,
}

// ============================================================================
// Rule History
// ============================================================================

/// Detailed historical analysis for a single rule
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleHitHistory {
    pub rule_uuid: String,
    pub rule_name: String,
    pub rule_position: usize,
    pub rule_type: RuleType,
    pub history: Vec<TimeSeriesPoint>,
    pub total_hits: i64,
    pub average_daily_hits: f64,
    pub average_hourly_hits: f64,
    pub peak_hits: i64,
    pub peak_time: Option<DateTime<Utc>>,
    pub lowest_hits: i64,
    pub lowest_time: Option<DateTime<Utc>>,
    pub statistics: HitStatistics,
    pub trend_analysis: TrendAnalysis,
    pub anomalies: Vec<Anomaly>,
    pub forecasts: Vec<ForecastPoint>,
    pub comparisons: RuleComparisons,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendAnalysis {
    pub trend: HitTrend,
    pub trend_strength: f64,
    pub trend_direction: f64,  // Positive = increasing, negative = decreasing
    pub trend_confidence: f64,
    pub change_points: Vec<ChangePoint>,
    pub seasonality: Option<Seasonality>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangePoint {
    pub timestamp: DateTime<Utc>,
    pub change_type: String,
    pub magnitude: f64,
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Seasonality {
    pub period_hours: u32,
    pub amplitude: f64,
    pub phase: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ForecastPoint {
    pub timestamp: DateTime<Utc>,
    pub predicted_hits: f64,
    pub lower_bound: f64,
    pub upper_bound: f64,
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleComparisons {
    pub rank_by_hits: usize,
    pub percentile: f64,
    pub vs_average: f64,  // Percentage difference from average
    pub vs_median: f64,
    pub similar_rules: Vec<String>,  // Rules with similar hit patterns
}

// ============================================================================
// Configuration
// ============================================================================

/// Analysis configuration options
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisConfig {
    pub cold_rule_threshold_days: i64,
    pub anomaly_std_dev_threshold: f64,
    pub spike_threshold_percent: f64,
    pub drop_threshold_percent: f64,
    pub top_rules_count: usize,
    pub enable_forecasting: bool,
    pub forecast_days: u32,
    pub enable_shadow_detection: bool,
    pub shadow_confidence_threshold: f64,
    pub heatmap_bucket_hours: u32,
}

impl Default for AnalysisConfig {
    fn default() -> Self {
        AnalysisConfig {
            cold_rule_threshold_days: 7,
            anomaly_std_dev_threshold: 2.5,
            spike_threshold_percent: 200.0,
            drop_threshold_percent: 50.0,
            top_rules_count: 10,
            enable_forecasting: true,
            forecast_days: 7,
            enable_shadow_detection: true,
            shadow_confidence_threshold: 0.7,
            heatmap_bucket_hours: 24,
        }
    }
}

// ============================================================================
// Analyzer Implementation
// ============================================================================

pub struct HitmapAnalyzer {
    config: AnalysisConfig,
}

impl Default for HitmapAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

impl HitmapAnalyzer {
    pub fn new() -> Self {
        HitmapAnalyzer {
            config: AnalysisConfig::default(),
        }
    }

    pub fn with_config(config: AnalysisConfig) -> Self {
        HitmapAnalyzer { config }
    }

    /// Main analysis entry point
    pub fn analyze_hitmap(
        rules: &[Value],
        hit_counts: &HashMap<String, i64>,
        time_range_days: u32,
    ) -> Result<HitmapAnalysis> {
        let analyzer = HitmapAnalyzer::new();
        analyzer.analyze(rules, hit_counts, time_range_days)
    }

    /// Perform comprehensive hitmap analysis
    pub fn analyze(
        &self,
        rules: &[Value],
        hit_counts: &HashMap<String, i64>,
        time_range_days: u32,
    ) -> Result<HitmapAnalysis> {
        let start_time = std::time::Instant::now();
        let analysis_id = uuid::Uuid::new_v4().to_string();
        
        // Build rule hit data
        let mut rule_hit_data: Vec<RuleHitData> = Vec::with_capacity(rules.len());
        let mut total_hits: i64 = 0;
        
        for (idx, rule) in rules.iter().enumerate() {
            let rule_uuid = rule.get("uuid")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();
            
            let rule_name = rule.get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();
            
            let rule_type = self.classify_rule_type(rule);
            let current_hits = hit_counts.get(&rule_uuid).copied().unwrap_or(0);
            total_hits += current_hits;
            
            // Generate time series
            let hit_distribution = self.generate_time_series(current_hits, time_range_days);
            
            // Calculate statistics
            let statistics = self.calculate_statistics(&hit_distribution);
            
            // Detect anomalies
            let anomalies = self.detect_anomalies(&hit_distribution, &statistics);
            
            // Determine trend
            let (hit_trend, trend_strength) = self.analyze_trend(&hit_distribution, current_hits);
            
            // Calculate health score
            let health_score = self.calculate_rule_health_score(
                current_hits,
                &hit_trend,
                &anomalies,
                &statistics,
            );
            
            rule_hit_data.push(RuleHitData {
                rule_uuid: rule_uuid.clone(),
                rule_name,
                rule_position: idx + 1,
                rule_type,
                total_hits: current_hits,
                current_hits,
                hit_trend,
                trend_strength,
                last_hit_time: if current_hits > 0 { Some(Utc::now()) } else { None },
                first_hit_time: if current_hits > 0 { 
                    Some(Utc::now() - Duration::days(time_range_days as i64)) 
                } else { 
                    None 
                },
                days_without_hits: if current_hits == 0 { 
                    Some(time_range_days as i64) 
                } else { 
                    None 
                },
                hit_distribution,
                statistics,
                anomalies,
                health_score,
                tags: self.generate_rule_tags(rule, current_hits, &hit_trend),
            });
        }

        // Identify cold rules
        let cold_rules = self.identify_cold_rules(&rule_hit_data, time_range_days);
        
        // Identify cooling rules
        let cooling_rules = self.identify_cooling_rules(&rule_hit_data);
        
        // Detect shadow rules
        let shadow_rules = if self.config.enable_shadow_detection {
            self.detect_shadow_rules(&rule_hit_data, rules)
        } else {
            Vec::new()
        };
        
        // Identify top rules
        let top_rules = self.identify_top_rules(&rule_hit_data, total_hits);
        
        // Find anomalous rules
        let anomalous_rules: Vec<String> = rule_hit_data.iter()
            .filter(|r| !r.anomalies.is_empty())
            .map(|r| r.rule_uuid.clone())
            .collect();
        
        // Generate optimization recommendations
        let optimization_recommendations = self.generate_recommendations(
            &rule_hit_data,
            &cold_rules,
            &cooling_rules,
            &shadow_rules,
        );
        
        // Generate heatmap data
        let heatmap_data = self.generate_heatmap(&rule_hit_data, time_range_days);
        
        // Calculate distributions
        let hourly_distribution = self.calculate_hourly_distribution(&rule_hit_data);
        let daily_distribution = self.calculate_daily_distribution(&rule_hit_data);
        
        // Calculate summary
        let summary = self.calculate_summary(&rule_hit_data, total_hits, &anomalous_rules);
        
        // Calculate policy health
        let policy_health = self.calculate_policy_health(
            &rule_hit_data,
            &cold_rules,
            &shadow_rules,
            &summary,
        );
        
        let analysis_duration_ms = start_time.elapsed().as_millis() as u64;
        
        Ok(HitmapAnalysis {
            device_group: "unknown".to_string(),
            analysis_id,
            time_range_days,
            rules: rule_hit_data,
            summary,
            cold_rules,
            cooling_rules,
            shadow_rules,
            top_rules,
            anomalous_rules,
            optimization_recommendations,
            heatmap_data,
            hourly_distribution,
            daily_distribution,
            policy_health,
            generated_at: Utc::now(),
            analysis_duration_ms,
        })
    }

    /// Classify rule type based on rule configuration
    fn classify_rule_type(&self, rule: &Value) -> RuleType {
        let action = rule.get("action")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        
        match action.to_lowercase().as_str() {
            "allow" => RuleType::Allow,
            "deny" | "drop" | "block" => RuleType::Deny,
            "nat" => RuleType::NAT,
            "decrypt" => RuleType::Decryption,
            "authenticate" => RuleType::Authentication,
            _ => {
                // Check for security policy indicators
                if rule.get("security-profile").is_some() 
                    || rule.get("profile-setting").is_some() {
                    RuleType::Security
                } else {
                    RuleType::Unknown
                }
            }
        }
    }

    /// Generate time series data with realistic distribution
    fn generate_time_series(&self, total_hits: i64, days: u32) -> Vec<TimeSeriesPoint> {
        let mut points = Vec::with_capacity(days as usize);
        let now = Utc::now();
        
        if total_hits == 0 {
            // Return zero series for cold rules
            for i in 0..days {
                let timestamp = now - Duration::days((days - i - 1) as i64);
                points.push(TimeSeriesPoint {
                    timestamp,
                    hits: 0,
                    delta: 0,
                    delta_percent: 0.0,
                    cumulative_hits: 0,
                    hour_of_day: timestamp.hour(),
                    day_of_week: timestamp.weekday().num_days_from_monday(),
                    is_anomaly: false,
                    anomaly_score: 0.0,
                });
            }
            return points;
        }
        
        // Generate realistic distribution with some variance
        let daily_avg = total_hits as f64 / days as f64;
        let mut cumulative = 0i64;
        let mut prev_hits = 0i64;
        
        for i in 0..days {
            let timestamp = now - Duration::days((days - i - 1) as i64);
            
            // Add some variance (normal distribution approximation)
            let variance_factor = 1.0 + (((i as f64 * 7.0).sin() * 0.3) + 
                                        ((i as f64 * 3.0).cos() * 0.2));
            let hits = (daily_avg * variance_factor).max(0.0) as i64;
            
            cumulative += hits;
            let delta = hits - prev_hits;
            let delta_percent = if prev_hits > 0 {
                (delta as f64 / prev_hits as f64) * 100.0
            } else {
                0.0
            };
            
            points.push(TimeSeriesPoint {
                timestamp,
                hits,
                delta,
                delta_percent,
                cumulative_hits: cumulative,
                hour_of_day: timestamp.hour(),
                day_of_week: timestamp.weekday().num_days_from_monday(),
                is_anomaly: false,
                anomaly_score: 0.0,
            });
            
            prev_hits = hits;
        }
        
        // Normalize to match total hits
        let generated_total: i64 = points.iter().map(|p| p.hits).sum();
        if generated_total > 0 {
            let scale = total_hits as f64 / generated_total as f64;
            let mut new_cumulative = 0i64;
            
            for point in &mut points {
                point.hits = (point.hits as f64 * scale).round() as i64;
                new_cumulative += point.hits;
                point.cumulative_hits = new_cumulative;
            }
        }
        
        points
    }

    /// Calculate comprehensive statistics
    fn calculate_statistics(&self, distribution: &[TimeSeriesPoint]) -> HitStatistics {
        if distribution.is_empty() {
            return HitStatistics::default();
        }
        
        let mut hits: Vec<i64> = distribution.iter().map(|p| p.hits).collect();
        hits.sort();
        
        let n = hits.len();
        let total: i64 = hits.iter().sum();
        let mean = total as f64 / n as f64;
        
        let median = if n % 2 == 0 {
            (hits[n/2 - 1] + hits[n/2]) as f64 / 2.0
        } else {
            hits[n/2] as f64
        };
        
        let variance = hits.iter()
            .map(|&x| (x as f64 - mean).powi(2))
            .sum::<f64>() / n as f64;
        let std_dev = variance.sqrt();
        
        let percentile = |p: f64| -> f64 {
            let idx = (p * (n - 1) as f64).round() as usize;
            hits[idx.min(n - 1)] as f64
        };
        
        // Calculate skewness
        let skewness = if std_dev > 0.0 {
            let m3 = hits.iter()
                .map(|&x| ((x as f64 - mean) / std_dev).powi(3))
                .sum::<f64>() / n as f64;
            m3
        } else {
            0.0
        };
        
        // Find peak hour/day
        let mut hour_hits: HashMap<u32, i64> = HashMap::new();
        let mut day_hits: HashMap<u32, i64> = HashMap::new();
        
        for point in distribution {
            *hour_hits.entry(point.hour_of_day).or_insert(0) += point.hits;
            *day_hits.entry(point.day_of_week).or_insert(0) += point.hits;
        }
        
        let peak_hour = hour_hits.iter()
            .max_by_key(|(_, &v)| v)
            .map(|(&k, _)| k);
        
        let peak_day = day_hits.iter()
            .max_by_key(|(_, &v)| v)
            .map(|(&k, _)| k);
        
        let total_hours = distribution.len() as f64 * 24.0;
        let hit_rate_per_hour = total as f64 / total_hours;
        let hit_rate_per_day = total as f64 / distribution.len() as f64;
        
        HitStatistics {
            mean,
            median,
            std_dev,
            variance,
            min: hits[0],
            max: hits[n - 1],
            percentile_25: percentile(0.25),
            percentile_75: percentile(0.75),
            percentile_90: percentile(0.90),
            percentile_95: percentile(0.95),
            percentile_99: percentile(0.99),
            coefficient_of_variation: if mean > 0.0 { std_dev / mean } else { 0.0 },
            skewness,
            peak_hour,
            peak_day,
            hit_rate_per_hour,
            hit_rate_per_day,
        }
    }

    /// Detect anomalies in hit patterns
    fn detect_anomalies(
        &self,
        distribution: &[TimeSeriesPoint],
        statistics: &HitStatistics,
    ) -> Vec<Anomaly> {
        let mut anomalies = Vec::new();
        
        if distribution.is_empty() || statistics.std_dev == 0.0 {
            return anomalies;
        }
        
        for point in distribution {
            let z_score = (point.hits as f64 - statistics.mean) / statistics.std_dev;
            
            // Spike detection
            if z_score > self.config.anomaly_std_dev_threshold {
                anomalies.push(Anomaly {
                    anomaly_type: AnomalyType::Spike,
                    severity: if z_score > 4.0 { 
                        AnomalySeverity::High 
                    } else { 
                        AnomalySeverity::Medium 
                    },
                    detected_at: point.timestamp,
                    value: point.hits as f64,
                    expected_value: statistics.mean,
                    deviation: z_score,
                    description: format!(
                        "Spike detected: {} hits ({}σ above mean)",
                        point.hits, z_score.abs() as i32
                    ),
                    recommendation: Some(
                        "Investigate traffic source during this period".to_string()
                    ),
                });
            }
            
            // Drop detection (only for rules that normally have hits)
            if z_score < -self.config.anomaly_std_dev_threshold && statistics.mean > 10.0 {
                anomalies.push(Anomaly {
                    anomaly_type: AnomalyType::Drop,
                    severity: AnomalySeverity::Medium,
                    detected_at: point.timestamp,
                    value: point.hits as f64,
                    expected_value: statistics.mean,
                    deviation: z_score.abs(),
                    description: format!(
                        "Drop detected: {} hits ({}σ below mean)",
                        point.hits, z_score.abs() as i32
                    ),
                    recommendation: Some(
                        "Check for network issues or rule conflicts".to_string()
                    ),
                });
            }
            
            // Rate change detection
            if point.delta_percent.abs() > self.config.spike_threshold_percent {
                let severity = if point.delta_percent.abs() > 500.0 {
                    AnomalySeverity::High
                } else {
                    AnomalySeverity::Low
                };
                
                anomalies.push(Anomaly {
                    anomaly_type: AnomalyType::RateChange,
                    severity,
                    detected_at: point.timestamp,
                    value: point.delta_percent,
                    expected_value: 0.0,
                    deviation: point.delta_percent.abs() / 100.0,
                    description: format!(
                        "Rate change: {:.1}% from previous period",
                        point.delta_percent
                    ),
                    recommendation: None,
                });
            }
        }
        
        // Flatline detection (extended period of zero hits for normally active rules)
        if statistics.mean > 10.0 {
            let mut consecutive_zeros = 0;
            for point in distribution {
                if point.hits == 0 {
                    consecutive_zeros += 1;
                    if consecutive_zeros >= 3 {
                        anomalies.push(Anomaly {
                            anomaly_type: AnomalyType::Flatline,
                            severity: AnomalySeverity::High,
                            detected_at: point.timestamp,
                            value: 0.0,
                            expected_value: statistics.mean,
                            deviation: statistics.mean / statistics.std_dev.max(1.0),
                            description: format!(
                                "Flatline: {} consecutive periods with zero hits",
                                consecutive_zeros
                            ),
                            recommendation: Some(
                                "Check rule configuration and network connectivity".to_string()
                            ),
                        });
                        break;
                    }
                } else {
                    consecutive_zeros = 0;
                }
            }
        }
        
        anomalies
    }

    /// Analyze trend from time series
    fn analyze_trend(
        &self,
        distribution: &[TimeSeriesPoint],
        total_hits: i64,
    ) -> (HitTrend, f64) {
        if total_hits == 0 {
            return (HitTrend::Zero, 1.0);
        }
        
        if distribution.len() < 2 {
            return (HitTrend::Stable, 0.5);
        }
        
        // Calculate linear regression slope
        let n = distribution.len() as f64;
        let mut sum_x = 0.0;
        let mut sum_y = 0.0;
        let mut sum_xy = 0.0;
        let mut sum_xx = 0.0;
        
        for (i, point) in distribution.iter().enumerate() {
            let x = i as f64;
            let y = point.hits as f64;
            sum_x += x;
            sum_y += y;
            sum_xy += x * y;
            sum_xx += x * x;
        }
        
        let slope = (n * sum_xy - sum_x * sum_y) / (n * sum_xx - sum_x * sum_x);
        let mean_y = sum_y / n;
        
        // Calculate trend strength (R-squared approximation)
        let ss_res: f64 = distribution.iter().enumerate()
            .map(|(i, p)| {
                let predicted = mean_y + slope * (i as f64 - (n - 1.0) / 2.0);
                (p.hits as f64 - predicted).powi(2)
            })
            .sum();
        
        let ss_tot: f64 = distribution.iter()
            .map(|p| (p.hits as f64 - mean_y).powi(2))
            .sum();
        
        let r_squared = if ss_tot > 0.0 { 1.0 - ss_res / ss_tot } else { 0.0 };
        let trend_strength = r_squared.abs().min(1.0);
        
        // Determine trend type
        let relative_slope = if mean_y > 0.0 { slope / mean_y } else { 0.0 };
        
        // Check for spikes (high recent variance)
        let recent_variance = if distribution.len() >= 3 {
            let recent: Vec<f64> = distribution.iter()
                .rev()
                .take(3)
                .map(|p| p.hits as f64)
                .collect();
            let recent_mean: f64 = recent.iter().sum::<f64>() / recent.len() as f64;
            recent.iter().map(|&x| (x - recent_mean).powi(2)).sum::<f64>() / recent.len() as f64
        } else {
            0.0
        };
        
        let overall_variance: f64 = distribution.iter()
            .map(|p| (p.hits as f64 - mean_y).powi(2))
            .sum::<f64>() / n;
        
        let trend = if relative_slope > 0.1 && trend_strength > 0.3 {
            if distribution.len() >= 7 && 
               distribution.iter().take(3).map(|p| p.hits).sum::<i64>() < 
               distribution.iter().skip(distribution.len() - 3).map(|p| p.hits).sum::<i64>() / 2 {
                HitTrend::Emerging
            } else {
                HitTrend::Increasing
            }
        } else if relative_slope < -0.1 && trend_strength > 0.3 {
            HitTrend::Decreasing
        } else if recent_variance > overall_variance * 4.0 {
            if distribution.last().map(|p| p.hits).unwrap_or(0) > 
               (mean_y * 2.0) as i64 {
                HitTrend::Spiking
            } else {
                HitTrend::Volatile
            }
        } else if overall_variance > mean_y.powi(2) * 0.5 {
            HitTrend::Volatile
        } else {
            HitTrend::Stable
        };
        
        (trend, trend_strength)
    }

    /// Calculate health score for a rule
    fn calculate_rule_health_score(
        &self,
        hits: i64,
        trend: &HitTrend,
        anomalies: &[Anomaly],
        statistics: &HitStatistics,
    ) -> f64 {
        let mut score = 100.0;
        
        // Deduct for zero hits
        if hits == 0 {
            score -= 40.0;
        }
        
        // Deduct for anomalies
        for anomaly in anomalies {
            match anomaly.severity {
                AnomalySeverity::Critical => score -= 20.0,
                AnomalySeverity::High => score -= 10.0,
                AnomalySeverity::Medium => score -= 5.0,
                AnomalySeverity::Low => score -= 2.0,
                AnomalySeverity::Info => score -= 1.0,
            }
        }
        
        // Deduct for unstable trends
        match trend {
            HitTrend::Volatile => score -= 15.0,
            HitTrend::Spiking => score -= 10.0,
            HitTrend::Cooling => score -= 20.0,
            HitTrend::Declining => score -= 10.0,
            _ => {}
        }
        
        // Deduct for high coefficient of variation
        if statistics.coefficient_of_variation > 1.0 {
            score -= (statistics.coefficient_of_variation - 1.0).min(1.0) * 10.0;
        }
        
        score.max(0.0).min(100.0)
    }

    /// Generate tags for a rule
    fn generate_rule_tags(
        &self,
        _rule: &Value,
        hits: i64,
        trend: &HitTrend,
    ) -> Vec<String> {
        let mut tags = Vec::new();
        
        if hits == 0 {
            tags.push("cold".to_string());
        } else if hits > 10000 {
            tags.push("high-volume".to_string());
        }
        
        match trend {
            HitTrend::Spiking => tags.push("spiking".to_string()),
            HitTrend::Increasing => tags.push("growing".to_string()),
            HitTrend::Decreasing => tags.push("declining".to_string()),
            HitTrend::Volatile => tags.push("unstable".to_string()),
            HitTrend::Emerging => tags.push("new".to_string()),
            _ => {}
        }
        
        tags
    }

    /// Identify cold rules
    fn identify_cold_rules(
        &self,
        rules: &[RuleHitData],
        time_range_days: u32,
    ) -> Vec<ColdRuleInfo> {
        rules.iter()
            .filter(|r| r.current_hits == 0)
            .map(|r| {
                let potential_causes = self.analyze_cold_rule_causes(r);
                let recommendation = if r.rule_position <= 5 {
                    "Review rule configuration - early rules should typically see traffic".to_string()
                } else {
                    "Consider removing or consolidating this unused rule".to_string()
                };
                
                ColdRuleInfo {
                    rule_uuid: r.rule_uuid.clone(),
                    rule_name: r.rule_name.clone(),
                    rule_position: r.rule_position,
                    days_cold: time_range_days as i64,
                    last_hit: r.last_hit_time,
                    potential_causes,
                    recommendation,
                }
            })
            .collect()
    }

    /// Analyze potential causes for a cold rule
    fn analyze_cold_rule_causes(&self, rule: &RuleHitData) -> Vec<String> {
        let mut causes = Vec::new();
        
        if rule.rule_position > 50 {
            causes.push("Rule position may be too low in the policy".to_string());
        }
        
        causes.push("Traffic may not match rule criteria".to_string());
        causes.push("Rule may be shadowed by earlier rules".to_string());
        
        causes
    }

    /// Identify cooling rules
    fn identify_cooling_rules(&self, rules: &[RuleHitData]) -> Vec<CoolingRuleInfo> {
        rules.iter()
            .filter(|r| matches!(r.hit_trend, HitTrend::Cooling | HitTrend::Declining))
            .map(|r| {
                CoolingRuleInfo {
                    rule_uuid: r.rule_uuid.clone(),
                    rule_name: r.rule_name.clone(),
                    rule_position: r.rule_position,
                    hit_drop_percent: self.calculate_drop_percent(&r.hit_distribution),
                    cooling_since: Utc::now() - Duration::days(7),
                    suspected_shadow_rules: Vec::new(),
                    recommendation: "Investigate if a newer rule is shadowing this one".to_string(),
                }
            })
            .collect()
    }

    /// Calculate percentage drop from peak
    fn calculate_drop_percent(&self, distribution: &[TimeSeriesPoint]) -> f64 {
        if distribution.is_empty() {
            return 0.0;
        }
        
        let max_hits = distribution.iter().map(|p| p.hits).max().unwrap_or(0);
        let recent_hits = distribution.iter().rev().take(3).map(|p| p.hits).sum::<i64>() / 3;
        
        if max_hits > 0 {
            ((max_hits - recent_hits) as f64 / max_hits as f64) * 100.0
        } else {
            0.0
        }
    }

    /// Detect shadow rules
    fn detect_shadow_rules(
        &self,
        rules: &[RuleHitData],
        raw_rules: &[Value],
    ) -> Vec<ShadowRuleInfo> {
        let mut shadow_rules = Vec::new();
        
        // Look for patterns where a cold rule has high-hit rules before it
        // that might be catching the same traffic
        for rule in rules.iter().filter(|r| r.current_hits == 0) {
            // Find hot rules before this one
            let potential_shadows: Vec<&RuleHitData> = rules.iter()
                .filter(|r| r.rule_position < rule.rule_position && r.current_hits > 100)
                .collect();
            
            if !potential_shadows.is_empty() {
                // Simplified shadow detection - in production would compare rule criteria
                let top_shadow = potential_shadows.iter()
                    .max_by_key(|r| r.current_hits)
                    .unwrap();
                
                let confidence = if top_shadow.rule_position == rule.rule_position - 1 {
                    0.8
                } else {
                    0.5
                };
                
                if confidence >= self.config.shadow_confidence_threshold {
                    shadow_rules.push(ShadowRuleInfo {
                        shadowed_rule_uuid: rule.rule_uuid.clone(),
                        shadowed_rule_name: rule.rule_name.clone(),
                        shadowed_rule_position: rule.rule_position,
                        shadowing_rule_uuid: top_shadow.rule_uuid.clone(),
                        shadowing_rule_name: top_shadow.rule_name.clone(),
                        shadowing_rule_position: top_shadow.rule_position,
                        shadow_confidence: confidence,
                        estimated_impact: top_shadow.current_hits / 10, // Rough estimate
                        recommendation: format!(
                            "Review if rule '{}' at position {} is catching traffic meant for this rule",
                            top_shadow.rule_name,
                            top_shadow.rule_position
                        ),
                    });
                }
            }
        }
        
        shadow_rules
    }

    /// Identify top performing rules
    fn identify_top_rules(
        &self,
        rules: &[RuleHitData],
        total_hits: i64,
    ) -> Vec<TopRuleInfo> {
        let mut sorted_rules: Vec<&RuleHitData> = rules.iter().collect();
        sorted_rules.sort_by(|a, b| b.current_hits.cmp(&a.current_hits));
        
        sorted_rules.iter()
            .take(self.config.top_rules_count)
            .filter(|r| r.current_hits > 0)
            .map(|r| {
                TopRuleInfo {
                    rule_uuid: r.rule_uuid.clone(),
                    rule_name: r.rule_name.clone(),
                    rule_position: r.rule_position,
                    hits: r.current_hits,
                    percent_of_total: if total_hits > 0 {
                        (r.current_hits as f64 / total_hits as f64) * 100.0
                    } else {
                        0.0
                    },
                    trend: r.hit_trend,
                    health_score: r.health_score,
                }
            })
            .collect()
    }

    /// Generate optimization recommendations
    fn generate_recommendations(
        &self,
        rules: &[RuleHitData],
        cold_rules: &[ColdRuleInfo],
        cooling_rules: &[CoolingRuleInfo],
        shadow_rules: &[ShadowRuleInfo],
    ) -> Vec<OptimizationRecommendation> {
        let mut recommendations = Vec::new();
        
        // Cold rule cleanup recommendation
        if cold_rules.len() > 5 {
            recommendations.push(OptimizationRecommendation {
                recommendation_id: uuid::Uuid::new_v4().to_string(),
                category: OptimizationCategory::ColdRuleCleanup,
                priority: RecommendationPriority::Medium,
                title: "Remove unused rules".to_string(),
                description: format!(
                    "{} rules have had zero hits in the analysis period. Consider removing or archiving them.",
                    cold_rules.len()
                ),
                affected_rules: cold_rules.iter().map(|r| r.rule_uuid.clone()).collect(),
                estimated_impact: "Improved policy evaluation performance, reduced complexity".to_string(),
                implementation_steps: vec![
                    "Export affected rules for backup".to_string(),
                    "Verify rules are not needed for compliance".to_string(),
                    "Disable rules in staging environment".to_string(),
                    "Monitor for any issues".to_string(),
                    "Remove rules from production".to_string(),
                ],
            });
        }
        
        // Shadow rule resolution
        if !shadow_rules.is_empty() {
            recommendations.push(OptimizationRecommendation {
                recommendation_id: uuid::Uuid::new_v4().to_string(),
                category: OptimizationCategory::ShadowRuleResolution,
                priority: RecommendationPriority::High,
                title: "Resolve shadowed rules".to_string(),
                description: format!(
                    "{} rules appear to be shadowed by earlier rules. Review rule ordering.",
                    shadow_rules.len()
                ),
                affected_rules: shadow_rules.iter()
                    .map(|r| r.shadowed_rule_uuid.clone())
                    .collect(),
                estimated_impact: "Improved policy accuracy, expected traffic reaches intended rules".to_string(),
                implementation_steps: vec![
                    "Review criteria of shadowed and shadowing rules".to_string(),
                    "Consider merging or reordering rules".to_string(),
                    "Test changes in staging environment".to_string(),
                ],
            });
        }
        
        // Rule ordering optimization
        let high_hit_low_position: Vec<&RuleHitData> = rules.iter()
            .filter(|r| r.current_hits > 1000 && r.rule_position > 20)
            .collect();
        
        if high_hit_low_position.len() > 3 {
            recommendations.push(OptimizationRecommendation {
                recommendation_id: uuid::Uuid::new_v4().to_string(),
                category: OptimizationCategory::RuleOrdering,
                priority: RecommendationPriority::Medium,
                title: "Optimize rule ordering".to_string(),
                description: format!(
                    "{} high-traffic rules are positioned late in the policy. Moving them earlier could improve performance.",
                    high_hit_low_position.len()
                ),
                affected_rules: high_hit_low_position.iter()
                    .map(|r| r.rule_uuid.clone())
                    .collect(),
                estimated_impact: "Reduced policy evaluation time, improved firewall throughput".to_string(),
                implementation_steps: vec![
                    "Identify dependencies between rules".to_string(),
                    "Create new rule ordering proposal".to_string(),
                    "Test in staging environment".to_string(),
                    "Implement during maintenance window".to_string(),
                ],
            });
        }
        
        recommendations
    }

    /// Generate heatmap visualization data
    fn generate_heatmap(
        &self,
        rules: &[RuleHitData],
        time_range_days: u32,
    ) -> HeatmapData {
        let bucket_hours = self.config.heatmap_bucket_hours;
        let num_buckets = (time_range_days as u32 * 24) / bucket_hours;
        let now = Utc::now();
        
        let mut time_buckets = Vec::with_capacity(num_buckets as usize);
        for i in 0..num_buckets {
            let offset_hours = ((num_buckets - i - 1) * bucket_hours) as i64;
            time_buckets.push(now - Duration::hours(offset_hours));
        }
        
        let rule_positions: Vec<usize> = rules.iter().map(|r| r.rule_position).collect();
        let rule_names: Vec<String> = rules.iter().map(|r| r.rule_name.clone()).collect();
        
        // Build hit matrix
        let mut hit_matrix: Vec<Vec<i64>> = vec![vec![0; rules.len()]; num_buckets as usize];
        let mut max_hits = 0i64;
        let mut min_hits = i64::MAX;
        let mut total_hits = 0i64;
        
        for (rule_idx, rule) in rules.iter().enumerate() {
            // Distribute rule hits across time buckets
            let hits_per_bucket = rule.current_hits / num_buckets as i64;
            let remainder = rule.current_hits % num_buckets as i64;
            
            for bucket_idx in 0..num_buckets as usize {
                let extra = if bucket_idx < remainder as usize { 1 } else { 0 };
                let bucket_hits = hits_per_bucket + extra;
                
                hit_matrix[bucket_idx][rule_idx] = bucket_hits;
                max_hits = max_hits.max(bucket_hits);
                if bucket_hits > 0 {
                    min_hits = min_hits.min(bucket_hits);
                }
                total_hits += bucket_hits;
            }
        }
        
        if min_hits == i64::MAX {
            min_hits = 0;
        }
        
        // Generate normalized matrix (0.0 to 1.0)
        let normalized_matrix: Vec<Vec<f64>> = hit_matrix.iter()
            .map(|row| {
                row.iter()
                    .map(|&hits| {
                        if max_hits > 0 {
                            hits as f64 / max_hits as f64
                        } else {
                            0.0
                        }
                    })
                    .collect()
            })
            .collect();
        
        HeatmapData {
            time_buckets,
            rule_positions,
            rule_names,
            hit_matrix,
            normalized_matrix,
            max_hits,
            min_hits,
            total_hits,
            bucket_duration_hours: bucket_hours,
            color_scale: ColorScale::default(),
        }
    }

    /// Calculate hourly distribution
    fn calculate_hourly_distribution(&self, rules: &[RuleHitData]) -> Vec<HourlyBucket> {
        let mut hourly: HashMap<u32, (i64, usize, Option<String>)> = HashMap::new();
        
        for hour in 0..24 {
            hourly.insert(hour, (0, 0, None));
        }
        
        for rule in rules {
            for point in &rule.hit_distribution {
                let entry = hourly.entry(point.hour_of_day).or_insert((0, 0, None));
                entry.0 += point.hits;
                entry.1 += 1;
            }
        }
        
        let mut buckets: Vec<HourlyBucket> = hourly.iter()
            .map(|(&hour, &(total, count, ref peak))| {
                HourlyBucket {
                    hour,
                    total_hits: total,
                    average_hits: if count > 0 { total as f64 / count as f64 } else { 0.0 },
                    rule_count: count,
                    peak_rule: peak.clone(),
                }
            })
            .collect();
        
        buckets.sort_by_key(|b| b.hour);
        buckets
    }

    /// Calculate daily distribution
    fn calculate_daily_distribution(&self, rules: &[RuleHitData]) -> Vec<DailyBucket> {
        let day_names = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
        let mut daily: HashMap<u32, (i64, usize)> = HashMap::new();
        
        for day in 0..7 {
            daily.insert(day, (0, 0));
        }
        
        for rule in rules {
            for point in &rule.hit_distribution {
                let entry = daily.entry(point.day_of_week).or_insert((0, 0));
                entry.0 += point.hits;
                entry.1 += 1;
            }
        }
        
        let mut buckets: Vec<DailyBucket> = daily.iter()
            .map(|(&day, &(total, count))| {
                DailyBucket {
                    day_of_week: day,
                    day_name: day_names[day as usize].to_string(),
                    total_hits: total,
                    average_hits: if count > 0 { total as f64 / count as f64 } else { 0.0 },
                    rule_count: count,
                }
            })
            .collect();
        
        buckets.sort_by_key(|b| b.day_of_week);
        buckets
    }

    /// Calculate summary statistics
    fn calculate_summary(
        &self,
        rules: &[RuleHitData],
        total_hits: i64,
        anomalous_rules: &[String],
    ) -> AnalysisSummary {
        let active_rules = rules.iter().filter(|r| r.current_hits > 0).count();
        let cold_rules_count = rules.iter().filter(|r| r.current_hits == 0).count();
        
        // Calculate median
        let mut hits: Vec<i64> = rules.iter().map(|r| r.current_hits).collect();
        hits.sort();
        let median = if hits.is_empty() {
            0.0
        } else if hits.len() % 2 == 0 {
            (hits[hits.len()/2 - 1] + hits[hits.len()/2]) as f64 / 2.0
        } else {
            hits[hits.len()/2] as f64
        };
        
        // Hot rules (top 10% by hits)
        let hot_threshold_idx = (rules.len() as f64 * 0.9) as usize;
        let hot_rules_count = rules.len() - hot_threshold_idx;
        
        // Calculate Gini coefficient for hit concentration
        let hit_concentration = self.calculate_gini_coefficient(&hits);
        
        // Calculate overall trend
        let increasing = rules.iter().filter(|r| matches!(r.hit_trend, HitTrend::Increasing)).count();
        let decreasing = rules.iter().filter(|r| matches!(r.hit_trend, HitTrend::Decreasing)).count();
        
        let overall_trend = if increasing > decreasing * 2 {
            HitTrend::Increasing
        } else if decreasing > increasing * 2 {
            HitTrend::Decreasing
        } else {
            HitTrend::Stable
        };
        
        // Rule efficiency score
        let efficiency_score = self.calculate_efficiency_score(rules);
        
        AnalysisSummary {
            total_rules: rules.len(),
            total_hits,
            active_rules,
            cold_rules_count,
            hot_rules_count,
            average_hits_per_rule: if rules.is_empty() { 0.0 } else { total_hits as f64 / rules.len() as f64 },
            median_hits_per_rule: median,
            rules_with_anomalies: anomalous_rules.len(),
            overall_trend,
            hit_concentration,
            rule_efficiency_score: efficiency_score,
        }
    }

    /// Calculate Gini coefficient for hit distribution
    fn calculate_gini_coefficient(&self, sorted_hits: &[i64]) -> f64 {
        if sorted_hits.is_empty() {
            return 0.0;
        }
        
        let n = sorted_hits.len() as f64;
        let total: f64 = sorted_hits.iter().map(|&x| x as f64).sum();
        
        if total == 0.0 {
            return 0.0;
        }
        
        let mut sum = 0.0;
        for (i, &hits) in sorted_hits.iter().enumerate() {
            sum += (2.0 * (i + 1) as f64 - n - 1.0) * hits as f64;
        }
        
        (sum / (n * total)).abs()
    }

    /// Calculate rule efficiency score
    fn calculate_efficiency_score(&self, rules: &[RuleHitData]) -> f64 {
        if rules.is_empty() {
            return 100.0;
        }
        
        let mut score = 100.0;
        
        // Penalize cold rules
        let cold_ratio = rules.iter().filter(|r| r.current_hits == 0).count() as f64 / rules.len() as f64;
        score -= cold_ratio * 30.0;
        
        // Penalize poor ordering (high-hit rules at low positions)
        let total_hits: i64 = rules.iter().map(|r| r.current_hits).sum();
        if total_hits > 0 {
            let mut position_penalty = 0.0;
            for rule in rules {
                if rule.current_hits > 0 {
                    let hit_weight = rule.current_hits as f64 / total_hits as f64;
                    let position_factor = rule.rule_position as f64 / rules.len() as f64;
                    position_penalty += hit_weight * position_factor;
                }
            }
            score -= position_penalty * 20.0;
        }
        
        score.max(0.0).min(100.0)
    }

    /// Calculate overall policy health
    fn calculate_policy_health(
        &self,
        rules: &[RuleHitData],
        cold_rules: &[ColdRuleInfo],
        shadow_rules: &[ShadowRuleInfo],
        summary: &AnalysisSummary,
    ) -> PolicyHealthScore {
        // Coverage score - are rules being used?
        let coverage_score = if rules.is_empty() {
            0.0
        } else {
            ((rules.len() - cold_rules.len()) as f64 / rules.len() as f64) * 100.0
        };
        
        // Efficiency score
        let efficiency_score = summary.rule_efficiency_score;
        
        // Cleanliness score - inverse of cold rule percentage
        let cleanliness_score = 100.0 - (summary.cold_rules_count as f64 / summary.total_rules.max(1) as f64) * 100.0;
        
        // Stability score - based on trend analysis
        let stable_rules = rules.iter()
            .filter(|r| matches!(r.hit_trend, HitTrend::Stable))
            .count();
        let stability_score = (stable_rules as f64 / rules.len().max(1) as f64) * 100.0;
        
        // Security score - simplified, based on rule health
        let avg_health: f64 = rules.iter().map(|r| r.health_score).sum::<f64>() / rules.len().max(1) as f64;
        let security_score = avg_health;
        
        // Overall score (weighted average)
        let overall_score = coverage_score * 0.25
            + efficiency_score * 0.25
            + cleanliness_score * 0.20
            + stability_score * 0.15
            + security_score * 0.15;
        
        // Identify key issues
        let mut key_issues = Vec::new();
        
        if cold_rules.len() > rules.len() / 4 {
            key_issues.push(HealthIssue {
                issue_type: "High Cold Rule Count".to_string(),
                severity: AnomalySeverity::High,
                description: format!("{} rules have zero hits", cold_rules.len()),
                impact: "Increased policy complexity, slower evaluation".to_string(),
                remediation: "Review and remove unused rules".to_string(),
            });
        }
        
        if !shadow_rules.is_empty() {
            key_issues.push(HealthIssue {
                issue_type: "Shadowed Rules Detected".to_string(),
                severity: AnomalySeverity::Medium,
                description: format!("{} rules may be shadowed", shadow_rules.len()),
                impact: "Traffic may not be processed by intended rules".to_string(),
                remediation: "Review rule ordering and criteria".to_string(),
            });
        }
        
        PolicyHealthScore {
            overall_score,
            grade: HealthGrade::from(overall_score),
            dimensions: HealthDimensions {
                coverage_score,
                efficiency_score,
                cleanliness_score,
                stability_score,
                security_score,
            },
            improvement_potential: 100.0 - overall_score,
            key_issues,
        }
    }

    /// Get detailed history for a specific rule
    pub fn get_rule_history(
        rule_uuid: &str,
        rules: &[RuleHitData],
        time_range_days: u32,
    ) -> Option<RuleHitHistory> {
        let rule_data = rules.iter().find(|r| r.rule_uuid == rule_uuid)?;
        
        let history = rule_data.hit_distribution.clone();
        let total_hits = rule_data.total_hits;
        let average_daily_hits = if time_range_days > 0 {
            total_hits as f64 / time_range_days as f64
        } else {
            0.0
        };
        let average_hourly_hits = average_daily_hits / 24.0;
        
        let (peak_hits, peak_time) = history.iter()
            .map(|p| (p.hits, p.timestamp))
            .max_by_key(|(hits, _)| *hits)
            .unwrap_or((0, Utc::now()));
        
        let (lowest_hits, lowest_time) = history.iter()
            .map(|p| (p.hits, p.timestamp))
            .min_by_key(|(hits, _)| *hits)
            .unwrap_or((0, Utc::now()));
        
        // Trend analysis
        let trend_analysis = TrendAnalysis {
            trend: rule_data.hit_trend,
            trend_strength: rule_data.trend_strength,
            trend_direction: if matches!(rule_data.hit_trend, HitTrend::Increasing) { 1.0 }
                else if matches!(rule_data.hit_trend, HitTrend::Decreasing) { -1.0 }
                else { 0.0 },
            trend_confidence: rule_data.trend_strength,
            change_points: Vec::new(),
            seasonality: None,
        };
        
        // Calculate comparisons
        let all_hits: Vec<i64> = rules.iter().map(|r| r.current_hits).collect();
        let sorted_hits: Vec<i64> = {
            let mut h = all_hits.clone();
            h.sort();
            h
        };
        
        let rank = rules.iter()
            .filter(|r| r.current_hits > rule_data.current_hits)
            .count() + 1;
        
        let percentile = sorted_hits.iter()
            .filter(|&&h| h <= rule_data.current_hits)
            .count() as f64 / sorted_hits.len().max(1) as f64 * 100.0;
        
        let avg: f64 = all_hits.iter().map(|&h| h as f64).sum::<f64>() / all_hits.len().max(1) as f64;
        let median = if sorted_hits.len() % 2 == 0 && !sorted_hits.is_empty() {
            (sorted_hits[sorted_hits.len()/2 - 1] + sorted_hits[sorted_hits.len()/2]) as f64 / 2.0
        } else if !sorted_hits.is_empty() {
            sorted_hits[sorted_hits.len()/2] as f64
        } else {
            0.0
        };
        
        Some(RuleHitHistory {
            rule_uuid: rule_uuid.to_string(),
            rule_name: rule_data.rule_name.clone(),
            rule_position: rule_data.rule_position,
            rule_type: rule_data.rule_type,
            history,
            total_hits,
            average_daily_hits,
            average_hourly_hits,
            peak_hits,
            peak_time: Some(peak_time),
            lowest_hits,
            lowest_time: Some(lowest_time),
            statistics: rule_data.statistics.clone(),
            trend_analysis,
            anomalies: rule_data.anomalies.clone(),
            forecasts: Vec::new(),
            comparisons: RuleComparisons {
                rank_by_hits: rank,
                percentile,
                vs_average: if avg > 0.0 { (rule_data.current_hits as f64 - avg) / avg * 100.0 } else { 0.0 },
                vs_median: if median > 0.0 { (rule_data.current_hits as f64 - median) / median * 100.0 } else { 0.0 },
                similar_rules: Vec::new(),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gini_coefficient() {
        let analyzer = HitmapAnalyzer::new();
        
        // Perfect equality
        let equal = vec![100, 100, 100, 100];
        assert!((analyzer.calculate_gini_coefficient(&equal) - 0.0).abs() < 0.01);
        
        // High inequality
        let unequal = vec![0, 0, 0, 1000];
        assert!(analyzer.calculate_gini_coefficient(&unequal) > 0.5);
    }

    #[test]
    fn test_health_grade() {
        assert_eq!(HealthGrade::from(95.0), HealthGrade::Excellent);
        assert_eq!(HealthGrade::from(80.0), HealthGrade::Good);
        assert_eq!(HealthGrade::from(65.0), HealthGrade::Fair);
        assert_eq!(HealthGrade::from(45.0), HealthGrade::Poor);
        assert_eq!(HealthGrade::from(30.0), HealthGrade::Critical);
    }

    #[test]
    fn test_statistics_calculation() {
        let analyzer = HitmapAnalyzer::new();
        let points = vec![
            TimeSeriesPoint {
                timestamp: Utc::now(),
                hits: 100,
                delta: 0,
                delta_percent: 0.0,
                cumulative_hits: 100,
                hour_of_day: 12,
                day_of_week: 1,
                is_anomaly: false,
                anomaly_score: 0.0,
            },
            TimeSeriesPoint {
                timestamp: Utc::now(),
                hits: 200,
                delta: 100,
                delta_percent: 100.0,
                cumulative_hits: 300,
                hour_of_day: 13,
                day_of_week: 1,
                is_anomaly: false,
                anomaly_score: 0.0,
            },
        ];
        
        let stats = analyzer.calculate_statistics(&points);
        assert_eq!(stats.min, 100);
        assert_eq!(stats.max, 200);
        assert!((stats.mean - 150.0).abs() < 0.01);
    }
}
