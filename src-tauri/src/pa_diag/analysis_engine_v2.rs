//! ═══════════════════════════════════════════════════════════════════════════════════════════════════
//! PA-DIAGNOSTICS - Enterprise Analysis Engine V2.1 (Evolved)
//! ═══════════════════════════════════════════════════════════════════════════════════════════════════
//!
//! EVOLUTION NOTES:
//! - Comprehensive analysis for ALL diagnostic loop commands
//! - Holistic "story-driven" concern generation
//! - Intelligent noise filtering for small sample sizes
//! - Visual trend indicators with statistical backing
//! - TAC-ready automated report generation
//!
//! Key Improvements:
//! - Minimum sample requirements for statistical claims
//! - Big-picture correlation before individual flagging
//! - Severity scaling based on iteration count
//! - Deduplicated, prioritized Top Concerns (max 3-5)
//!
//! Designed for Palo Alto Networks firewall diagnostic analysis.

use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// CONFIGURATION CONSTANTS - TUNED FOR REAL-WORLD DIAGNOSTICS
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

/// Minimum iterations before making statistical claims
const MIN_ITERATIONS_FOR_TREND: usize = 3;
const MIN_ITERATIONS_FOR_ANOMALY: usize = 5;
const MIN_ITERATIONS_FOR_CORRELATION: usize = 4;

/// Severity dampening factors for small sample sizes
fn sample_size_confidence_factor(n: usize) -> f64 {
    match n {
        0..=1 => 0.1,
        2 => 0.3,
        3 => 0.5,
        4 => 0.7,
        5..=9 => 0.85,
        _ => 1.0,
    }
}

/// Maximum number of Top Concerns to report
const MAX_TOP_CONCERNS: usize = 5;

/// Z-score thresholds scaled by sample size
fn adjusted_z_threshold(base_threshold: f64, n: usize) -> f64 {
    // More lenient for small samples
    match n {
        0..=2 => base_threshold * 2.0,
        3..=4 => base_threshold * 1.5,
        5..=9 => base_threshold * 1.2,
        _ => base_threshold,
    }
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// CORE STATISTICAL STRUCTURES
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

/// Comprehensive statistical summary with advanced metrics
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EnhancedStatistics {
    // Basic statistics
    pub count: usize,
    pub min: f64,
    pub max: f64,
    pub sum: f64,
    pub mean: f64,
    pub median: f64,
    pub mode: Option<f64>,
    pub range: f64,
    
    // Dispersion measures
    pub variance: f64,
    pub std_dev: f64,
    pub std_error: f64,
    pub coefficient_of_variation: f64,
    pub mean_absolute_deviation: f64,
    
    // Percentiles
    pub percentiles: Percentiles,
    pub iqr: f64,
    
    // Shape statistics
    pub skewness: f64,
    pub kurtosis: f64,
    pub excess_kurtosis: f64,
    
    // Confidence intervals
    pub ci_95_lower: f64,
    pub ci_95_upper: f64,
    pub ci_99_lower: f64,
    pub ci_99_upper: f64,
    
    // Robust statistics
    pub trimmed_mean_10: f64,
    pub winsorized_mean_10: f64,
    pub median_absolute_deviation: f64,
    
    // Growth metrics
    pub total_delta: f64,
    pub growth_rate_percent: f64,
    pub compound_growth_rate: f64,
    pub velocity: f64,
    pub acceleration: f64,
    
    // First and last values for delta tracking
    pub first_value: f64,
    pub last_value: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Percentiles {
    pub p1: f64,
    pub p5: f64,
    pub p10: f64,
    pub p25: f64,
    pub p50: f64,
    pub p75: f64,
    pub p90: f64,
    pub p95: f64,
    pub p99: f64,
}

/// Calculate comprehensive statistics
pub fn calculate_enhanced_statistics(values: &[f64]) -> EnhancedStatistics {
    if values.is_empty() {
        return EnhancedStatistics::default();
    }

    let n = values.len();
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

    // Basic stats
    let min = sorted[0];
    let max = sorted[n - 1];
    let range = max - min;
    let sum: f64 = values.iter().sum();
    let mean = sum / n as f64;
    let median = percentile_value(&sorted, 50.0);
    let first_value = values[0];
    let last_value = values[n - 1];

    // Calculate mode
    let mode = calculate_mode(values);

    // Variance and standard deviation (sample)
    let variance = if n > 1 {
        values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (n - 1) as f64
    } else {
        0.0
    };
    let std_dev = variance.sqrt();
    let std_error = if n > 0 { std_dev / (n as f64).sqrt() } else { 0.0 };
    
    // Coefficient of variation
    let coefficient_of_variation = if mean.abs() > 1e-10 {
        (std_dev / mean.abs()) * 100.0
    } else {
        0.0
    };

    // Mean absolute deviation
    let mean_absolute_deviation = values.iter().map(|v| (v - mean).abs()).sum::<f64>() / n as f64;

    // Percentiles
    let percentiles = Percentiles {
        p1: percentile_value(&sorted, 1.0),
        p5: percentile_value(&sorted, 5.0),
        p10: percentile_value(&sorted, 10.0),
        p25: percentile_value(&sorted, 25.0),
        p50: median,
        p75: percentile_value(&sorted, 75.0),
        p90: percentile_value(&sorted, 90.0),
        p95: percentile_value(&sorted, 95.0),
        p99: percentile_value(&sorted, 99.0),
    };
    let iqr = percentiles.p75 - percentiles.p25;

    // Skewness (Fisher-Pearson)
    let skewness = if std_dev > 1e-10 && n > 2 {
        let m3: f64 = values.iter().map(|v| (v - mean).powi(3)).sum::<f64>() / n as f64;
        m3 / std_dev.powi(3)
    } else {
        0.0
    };

    // Kurtosis (Fisher)
    let kurtosis = if std_dev > 1e-10 && n > 3 {
        let m4: f64 = values.iter().map(|v| (v - mean).powi(4)).sum::<f64>() / n as f64;
        m4 / std_dev.powi(4)
    } else {
        3.0
    };
    let excess_kurtosis = kurtosis - 3.0;

    // Confidence intervals
    let t_95 = 1.96;
    let t_99 = 2.576;
    let ci_95_lower = mean - t_95 * std_error;
    let ci_95_upper = mean + t_95 * std_error;
    let ci_99_lower = mean - t_99 * std_error;
    let ci_99_upper = mean + t_99 * std_error;

    // Robust statistics
    let trim_count = (n as f64 * 0.1).ceil() as usize;
    let trimmed_mean_10 = if n > trim_count * 2 {
        let trimmed: Vec<f64> = sorted[trim_count..n - trim_count].to_vec();
        trimmed.iter().sum::<f64>() / trimmed.len() as f64
    } else {
        mean
    };

    let winsorized_mean_10 = {
        let lower_bound = percentiles.p10;
        let upper_bound = percentiles.p90;
        let winsorized: Vec<f64> = values.iter()
            .map(|&v| v.max(lower_bound).min(upper_bound))
            .collect();
        winsorized.iter().sum::<f64>() / winsorized.len() as f64
    };

    let median_absolute_deviation = {
        let deviations: Vec<f64> = values.iter().map(|v| (v - median).abs()).collect();
        let mut sorted_dev = deviations;
        sorted_dev.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        percentile_value(&sorted_dev, 50.0)
    };

    // Growth metrics
    let total_delta = if n > 1 { last_value - first_value } else { 0.0 };
    let growth_rate_percent = if first_value.abs() > 1e-10 && n > 1 {
        (total_delta / first_value.abs()) * 100.0
    } else if n > 1 && last_value.abs() > 1e-10 {
        100.0
    } else {
        0.0
    };

    let compound_growth_rate = if n > 1 && first_value.abs() > 1e-10 && last_value > 0.0 && first_value > 0.0 {
        ((last_value / first_value).powf(1.0 / (n - 1) as f64) - 1.0) * 100.0
    } else {
        0.0
    };

    let velocity = if n > 1 { total_delta / (n - 1) as f64 } else { 0.0 };

    let acceleration = if n > 2 {
        let mid = n / 2;
        let first_half_velocity = if mid > 0 {
            (values[mid] - values[0]) / mid as f64
        } else { 0.0 };
        let second_half_velocity = if n - mid > 0 {
            (values[n - 1] - values[mid]) / (n - mid) as f64
        } else { 0.0 };
        second_half_velocity - first_half_velocity
    } else {
        0.0
    };

    EnhancedStatistics {
        count: n,
        min,
        max,
        sum,
        mean,
        median,
        mode,
        range,
        variance,
        std_dev,
        std_error,
        coefficient_of_variation,
        mean_absolute_deviation,
        percentiles,
        iqr,
        skewness,
        kurtosis,
        excess_kurtosis,
        ci_95_lower,
        ci_95_upper,
        ci_99_lower,
        ci_99_upper,
        trimmed_mean_10,
        winsorized_mean_10,
        median_absolute_deviation,
        total_delta,
        growth_rate_percent,
        compound_growth_rate,
        velocity,
        acceleration,
        first_value,
        last_value,
    }
}

fn percentile_value(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    if sorted.len() == 1 {
        return sorted[0];
    }

    let n = sorted.len();
    let rank = (p / 100.0) * (n - 1) as f64;
    let lower = rank.floor() as usize;
    let upper = (rank.ceil() as usize).min(n - 1);
    let weight = rank - lower as f64;

    sorted[lower] * (1.0 - weight) + sorted[upper] * weight
}

fn calculate_mode(values: &[f64]) -> Option<f64> {
    if values.is_empty() {
        return None;
    }

    let precision = 0.001;
    let mut freq: HashMap<i64, usize> = HashMap::new();
    
    for &v in values {
        let key = (v / precision).round() as i64;
        *freq.entry(key).or_insert(0) += 1;
    }

    let max_freq = freq.values().max().copied().unwrap_or(0);
    if max_freq > 1 {
        freq.into_iter()
            .filter(|(_, count)| *count == max_freq)
            .map(|(key, _)| key as f64 * precision)
            .next()
    } else {
        None
    }
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// TREND ANALYSIS - ENHANCED WITH VISUAL INDICATORS
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum TrendDirection {
    Increasing,
    Decreasing,
    Stable,
    Volatile,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TrendStrength {
    VeryStrong,
    Strong,
    Moderate,
    Weak,
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinearRegressionResult {
    pub slope: f64,
    pub intercept: f64,
    pub r_squared: f64,
    pub adjusted_r_squared: f64,
    pub standard_error: f64,
    pub slope_std_error: f64,
    pub p_value: f64,
    pub predicted_values: Vec<f64>,
    pub residuals: Vec<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExponentialFitResult {
    pub base: f64,
    pub rate: f64,
    pub r_squared: f64,
    pub doubling_time: Option<f64>,
    pub halving_time: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Prediction {
    pub iteration: usize,
    pub predicted_value: f64,
    pub confidence_lower: f64,
    pub confidence_upper: f64,
    pub model_used: String,
}

/// Comprehensive trend analysis
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AdvancedTrendAnalysis {
    pub linear: LinearRegressionResult,
    pub exponential: Option<ExponentialFitResult>,
    pub sma_5: Vec<f64>,
    pub sma_10: Vec<f64>,
    pub trend_direction: TrendDirection,
    pub trend_strength: TrendStrength,
    pub trend_consistency: f64,
    pub predictions: Vec<Prediction>,
    pub is_monotonic_increasing: bool,
    pub is_monotonic_decreasing: bool,
    pub longest_increasing_run: usize,
    pub longest_decreasing_run: usize,
    // Visual indicator (emoji)
    pub trend_indicator: String,
    pub trend_description: String,
    // Confidence in the trend claim
    pub confidence_level: f64,
}

pub fn analyze_trend_advanced(values: &[f64]) -> AdvancedTrendAnalysis {
    let n = values.len();
    
    if n < 2 {
        return create_empty_trend_analysis();
    }

    let linear = perform_linear_regression(values);
    
    let exponential = if values.iter().all(|&v| v > 0.0) && n >= MIN_ITERATIONS_FOR_TREND {
        Some(perform_exponential_fit(values))
    } else {
        None
    };

    let sma_5 = calculate_sma(values, 5);
    let sma_10 = calculate_sma(values, 10);

    let stats = calculate_enhanced_statistics(values);
    
    // Determine trend with sample-size awareness
    let (trend_direction, trend_strength, confidence_level) = 
        determine_trend_with_confidence(&linear, values, &stats);
    
    let trend_consistency = calculate_trend_consistency(values, linear.slope);

    let (is_mono_inc, is_mono_dec, longest_inc, longest_dec) = analyze_monotonicity(values);

    let predictions = if n >= MIN_ITERATIONS_FOR_TREND {
        generate_predictions(values, &linear, n)
    } else {
        vec![]
    };

    // Generate visual indicator and description
    let (trend_indicator, trend_description) = generate_trend_visuals(
        &trend_direction, 
        &trend_strength, 
        &stats,
        confidence_level
    );

    AdvancedTrendAnalysis {
        linear,
        exponential,
        sma_5,
        sma_10,
        trend_direction,
        trend_strength,
        trend_consistency,
        predictions,
        is_monotonic_increasing: is_mono_inc,
        is_monotonic_decreasing: is_mono_dec,
        longest_increasing_run: longest_inc,
        longest_decreasing_run: longest_dec,
        trend_indicator,
        trend_description,
        confidence_level,
    }
}

fn determine_trend_with_confidence(
    linear: &LinearRegressionResult,
    values: &[f64],
    stats: &EnhancedStatistics,
) -> (TrendDirection, TrendStrength, f64) {
    let n = values.len();
    let confidence_factor = sample_size_confidence_factor(n);
    
    // Not enough data for trend claims
    if n < MIN_ITERATIONS_FOR_TREND {
        return (TrendDirection::Unknown, TrendStrength::None, confidence_factor * 100.0);
    }

    // High volatility = volatile
    if stats.coefficient_of_variation > 50.0 * confidence_factor {
        return (TrendDirection::Volatile, TrendStrength::None, confidence_factor * 100.0);
    }

    // Stable if slope is negligible relative to data scale
    let slope_threshold = stats.std_dev * 0.05 / confidence_factor;
    if linear.slope.abs() < slope_threshold && stats.std_dev > 1e-10 {
        return (TrendDirection::Stable, TrendStrength::None, confidence_factor * 100.0);
    }

    // Determine direction
    let direction = if linear.slope > 0.0 {
        TrendDirection::Increasing
    } else {
        TrendDirection::Decreasing
    };

    // Determine strength - adjusted thresholds for small samples
    let r_sq = linear.r_squared;
    let strength = if n < 5 {
        // More conservative for small samples
        if r_sq > 0.95 { TrendStrength::Strong }
        else if r_sq > 0.85 { TrendStrength::Moderate }
        else if r_sq > 0.7 { TrendStrength::Weak }
        else { TrendStrength::None }
    } else {
        if r_sq > 0.9 { TrendStrength::VeryStrong }
        else if r_sq > 0.7 { TrendStrength::Strong }
        else if r_sq > 0.4 { TrendStrength::Moderate }
        else if r_sq > 0.2 { TrendStrength::Weak }
        else { TrendStrength::None }
    };

    (direction, strength, confidence_factor * linear.r_squared * 100.0)
}

fn generate_trend_visuals(
    direction: &TrendDirection,
    strength: &TrendStrength,
    stats: &EnhancedStatistics,
    confidence: f64,
) -> (String, String) {
    let indicator = match (direction, strength) {
        (TrendDirection::Increasing, TrendStrength::VeryStrong) => "📈🔴",
        (TrendDirection::Increasing, TrendStrength::Strong) => "📈",
        (TrendDirection::Increasing, TrendStrength::Moderate) => "↗️",
        (TrendDirection::Increasing, _) => "↑",
        (TrendDirection::Decreasing, TrendStrength::VeryStrong) => "📉🔵",
        (TrendDirection::Decreasing, TrendStrength::Strong) => "📉",
        (TrendDirection::Decreasing, TrendStrength::Moderate) => "↘️",
        (TrendDirection::Decreasing, _) => "↓",
        (TrendDirection::Stable, _) => "➡️",
        (TrendDirection::Volatile, _) => "〰️",
        (TrendDirection::Unknown, _) => "❓",
    };

    let confidence_qualifier = if confidence < 50.0 {
        " (low confidence)"
    } else if confidence < 70.0 {
        " (moderate confidence)"
    } else {
        ""
    };

    let description = match direction {
        TrendDirection::Increasing => format!(
            "{:?} trend: +{:.2} per iteration, total change: {:+.2} ({:+.1}%){}",
            strength, stats.velocity, stats.total_delta, stats.growth_rate_percent, confidence_qualifier
        ),
        TrendDirection::Decreasing => format!(
            "{:?} trend: {:.2} per iteration, total change: {:+.2} ({:+.1}%){}",
            strength, stats.velocity, stats.total_delta, stats.growth_rate_percent, confidence_qualifier
        ),
        TrendDirection::Stable => format!(
            "Stable: mean {:.2}, range {:.2}-{:.2}{}",
            stats.mean, stats.min, stats.max, confidence_qualifier
        ),
        TrendDirection::Volatile => format!(
            "Volatile: CV={:.1}%, range {:.2}-{:.2}{}",
            stats.coefficient_of_variation, stats.min, stats.max, confidence_qualifier
        ),
        TrendDirection::Unknown => "Insufficient data for trend analysis".to_string(),
    };

    (indicator.to_string(), description)
}

fn perform_linear_regression(values: &[f64]) -> LinearRegressionResult {
    let n = values.len() as f64;
    let x_values: Vec<f64> = (0..values.len()).map(|i| i as f64).collect();
    
    let x_mean: f64 = x_values.iter().sum::<f64>() / n;
    let y_mean: f64 = values.iter().sum::<f64>() / n;

    let mut ss_xy = 0.0;
    let mut ss_xx = 0.0;
    let mut ss_yy = 0.0;

    for i in 0..values.len() {
        let x_diff = x_values[i] - x_mean;
        let y_diff = values[i] - y_mean;
        ss_xy += x_diff * y_diff;
        ss_xx += x_diff * x_diff;
        ss_yy += y_diff * y_diff;
    }

    let slope = if ss_xx.abs() > 1e-10 { ss_xy / ss_xx } else { 0.0 };
    let intercept = y_mean - slope * x_mean;

    let predicted_values: Vec<f64> = x_values.iter().map(|&x| slope * x + intercept).collect();
    let residuals: Vec<f64> = values.iter().zip(&predicted_values)
        .map(|(y, yhat)| y - yhat)
        .collect();

    let ss_res: f64 = residuals.iter().map(|r| r * r).sum();
    let ss_tot = ss_yy;

    let r_squared = if ss_tot > 1e-10 { 1.0 - (ss_res / ss_tot) } else { 0.0 };
    let r_squared = r_squared.max(0.0);
    
    let adjusted_r_squared = if n > 2.0 {
        1.0 - (1.0 - r_squared) * (n - 1.0) / (n - 2.0)
    } else {
        r_squared
    };

    let mse = if n > 2.0 { ss_res / (n - 2.0) } else { 0.0 };
    let standard_error = mse.sqrt();

    let slope_std_error = if ss_xx > 1e-10 { standard_error / ss_xx.sqrt() } else { 0.0 };

    let t_stat = if slope_std_error > 1e-10 { slope / slope_std_error } else { 0.0 };
    let p_value = approximate_t_p_value(t_stat.abs(), (n - 2.0) as usize);

    LinearRegressionResult {
        slope,
        intercept,
        r_squared,
        adjusted_r_squared,
        standard_error,
        slope_std_error,
        p_value,
        predicted_values,
        residuals,
    }
}

fn perform_exponential_fit(values: &[f64]) -> ExponentialFitResult {
    let log_values: Vec<f64> = values.iter().map(|v| v.ln()).collect();
    let linear = perform_linear_regression(&log_values);
    
    let rate = linear.slope;
    let base = linear.intercept.exp();
    
    let y_mean: f64 = values.iter().sum::<f64>() / values.len() as f64;
    let mut ss_tot = 0.0;
    let mut ss_res = 0.0;
    
    for (i, &y) in values.iter().enumerate() {
        let y_pred = base * (rate * i as f64).exp();
        ss_tot += (y - y_mean).powi(2);
        ss_res += (y - y_pred).powi(2);
    }
    
    let r_squared = if ss_tot > 1e-10 { 1.0 - (ss_res / ss_tot) } else { 0.0 };

    let doubling_time = if rate > 0.0 { Some((2.0_f64).ln() / rate) } else { None };
    let halving_time = if rate < 0.0 { Some(-(2.0_f64).ln() / rate) } else { None };

    ExponentialFitResult {
        base,
        rate,
        r_squared: r_squared.max(0.0),
        doubling_time,
        halving_time,
    }
}

fn calculate_sma(values: &[f64], window: usize) -> Vec<f64> {
    if values.len() < window {
        return vec![];
    }

    let mut result = Vec::with_capacity(values.len() - window + 1);
    let mut sum: f64 = values[..window].iter().sum();
    result.push(sum / window as f64);

    for i in window..values.len() {
        sum += values[i] - values[i - window];
        result.push(sum / window as f64);
    }

    result
}

fn calculate_trend_consistency(values: &[f64], overall_slope: f64) -> f64 {
    if values.len() < 2 {
        return 0.0;
    }

    let mut consistent_count = 0;
    for i in 1..values.len() {
        let local_change = values[i] - values[i - 1];
        if (local_change >= 0.0 && overall_slope >= 0.0) || (local_change <= 0.0 && overall_slope <= 0.0) {
            consistent_count += 1;
        }
    }

    (consistent_count as f64 / (values.len() - 1) as f64) * 100.0
}

fn analyze_monotonicity(values: &[f64]) -> (bool, bool, usize, usize) {
    if values.len() < 2 {
        return (true, true, 0, 0);
    }

    let mut is_mono_inc = true;
    let mut is_mono_dec = true;
    let mut current_inc_run = 0;
    let mut current_dec_run = 0;
    let mut longest_inc = 0;
    let mut longest_dec = 0;

    for i in 1..values.len() {
        if values[i] >= values[i - 1] {
            current_inc_run += 1;
            longest_inc = longest_inc.max(current_inc_run);
            is_mono_dec = false;
        } else {
            current_inc_run = 0;
        }

        if values[i] <= values[i - 1] {
            current_dec_run += 1;
            longest_dec = longest_dec.max(current_dec_run);
            is_mono_inc = false;
        } else {
            current_dec_run = 0;
        }
    }

    (is_mono_inc, is_mono_dec, longest_inc, longest_dec)
}

fn generate_predictions(_values: &[f64], linear: &LinearRegressionResult, n: usize) -> Vec<Prediction> {
    let mut predictions = Vec::new();
    
    for offset in 1..=3 {
        let iter = n + offset;
        let predicted = linear.slope * iter as f64 + linear.intercept;
        let se = linear.standard_error * 2.0;
        
        predictions.push(Prediction {
            iteration: iter,
            predicted_value: predicted,
            confidence_lower: predicted - se,
            confidence_upper: predicted + se,
            model_used: "linear".to_string(),
        });
    }

    predictions
}

fn create_empty_trend_analysis() -> AdvancedTrendAnalysis {
    AdvancedTrendAnalysis {
        linear: LinearRegressionResult {
            slope: 0.0,
            intercept: 0.0,
            r_squared: 0.0,
            adjusted_r_squared: 0.0,
            standard_error: 0.0,
            slope_std_error: 0.0,
            p_value: 1.0,
            predicted_values: vec![],
            residuals: vec![],
        },
        exponential: None,
        sma_5: vec![],
        sma_10: vec![],
        trend_direction: TrendDirection::Unknown,
        trend_strength: TrendStrength::None,
        trend_consistency: 0.0,
        predictions: vec![],
        is_monotonic_increasing: true,
        is_monotonic_decreasing: true,
        longest_increasing_run: 0,
        longest_decreasing_run: 0,
        trend_indicator: "❓".to_string(),
        trend_description: "Insufficient data".to_string(),
        confidence_level: 0.0,
    }
}

fn approximate_t_p_value(t: f64, df: usize) -> f64 {
    if df < 2 {
        return 1.0;
    }
    
    let x = t;
    let p = 0.5 * (1.0 + erf_approx(x / (2.0_f64).sqrt()));
    2.0 * (1.0 - p)
}

fn erf_approx(x: f64) -> f64 {
    let a1 =  0.254829592;
    let a2 = -0.284496736;
    let a3 =  1.421413741;
    let a4 = -1.453152027;
    let a5 =  1.061405429;
    let p  =  0.3275911;

    let sign = if x >= 0.0 { 1.0 } else { -1.0 };
    let x = x.abs();
    let t = 1.0 / (1.0 + p * x);
    let y = 1.0 - (((((a5 * t + a4) * t) + a3) * t + a2) * t + a1) * t * (-x * x).exp();
    sign * y
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// CUSUM ANALYSIS
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CusumAnalysis {
    pub cusum_positive: Vec<f64>,
    pub cusum_negative: Vec<f64>,
    pub change_points: Vec<ChangePoint>,
    pub threshold_h: f64,
    pub drift_k: f64,
    pub target_mean: f64,
    pub out_of_control: bool,
    pub max_deviation: f64,
    pub time_to_detection: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChangePoint {
    pub iteration: usize,
    pub timestamp: Option<String>,
    pub direction: ChangeDirection,
    pub magnitude: f64,
    pub cusum_value: f64,
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ChangeDirection {
    Increase,
    Decrease,
}

pub fn perform_cusum_analysis(values: &[f64], timestamps: Option<&[String]>) -> CusumAnalysis {
    if values.len() < MIN_ITERATIONS_FOR_TREND {
        return CusumAnalysis {
            cusum_positive: vec![],
            cusum_negative: vec![],
            change_points: vec![],
            threshold_h: 0.0,
            drift_k: 0.0,
            target_mean: 0.0,
            out_of_control: false,
            max_deviation: 0.0,
            time_to_detection: None,
        };
    }

    let stats = calculate_enhanced_statistics(values);
    let target_mean = stats.mean;
    
    let sigma = stats.median_absolute_deviation * 1.4826;
    let sigma = if sigma > 1e-10 { sigma } else { stats.std_dev.max(1.0) };

    // Adjust thresholds for sample size
    let size_factor = sample_size_confidence_factor(values.len());
    let k = 0.5 * sigma;
    let h = (5.0 / size_factor) * sigma;  // More lenient for small samples

    let mut cusum_pos = vec![0.0; values.len()];
    let mut cusum_neg = vec![0.0; values.len()];
    let mut change_points = Vec::new();
    let mut max_deviation: f64 = 0.0;
    let mut time_to_detection = None;

    for i in 0..values.len() {
        let deviation = values[i] - target_mean;
        
        cusum_pos[i] = if i == 0 {
            (deviation - k).max(0.0)
        } else {
            (cusum_pos[i - 1] + deviation - k).max(0.0)
        };

        cusum_neg[i] = if i == 0 {
            (-deviation - k).max(0.0)
        } else {
            (cusum_neg[i - 1] - deviation - k).max(0.0)
        };

        max_deviation = max_deviation.max(cusum_pos[i]).max(cusum_neg[i]);

        if cusum_pos[i] > h {
            if time_to_detection.is_none() {
                time_to_detection = Some(i);
            }
            
            change_points.push(ChangePoint {
                iteration: i,
                timestamp: timestamps.and_then(|ts| ts.get(i).cloned()),
                direction: ChangeDirection::Increase,
                magnitude: cusum_pos[i],
                cusum_value: cusum_pos[i],
                confidence: (cusum_pos[i] / h).min(1.0) * 100.0 * size_factor,
            });
        }

        if cusum_neg[i] > h {
            if time_to_detection.is_none() {
                time_to_detection = Some(i);
            }
            
            change_points.push(ChangePoint {
                iteration: i,
                timestamp: timestamps.and_then(|ts| ts.get(i).cloned()),
                direction: ChangeDirection::Decrease,
                magnitude: cusum_neg[i],
                cusum_value: -cusum_neg[i],
                confidence: (cusum_neg[i] / h).min(1.0) * 100.0 * size_factor,
            });
        }
    }

    let out_of_control = !change_points.is_empty();

    CusumAnalysis {
        cusum_positive: cusum_pos,
        cusum_negative: cusum_neg,
        change_points,
        threshold_h: h,
        drift_k: k,
        target_mean,
        out_of_control,
        max_deviation,
        time_to_detection,
    }
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// EWMA ANALYSIS
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EwmaAnalysis {
    pub ewma_values: Vec<f64>,
    pub lambda: f64,
    pub center_line: f64,
    pub control_limits: Vec<ControlLimit>,
    pub violations: Vec<EwmaViolation>,
    pub smoothed_trend: TrendDirection,
    pub current_ewma: f64,
    pub forecast_next: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ControlLimit {
    pub iteration: usize,
    pub ucl: f64,
    pub lcl: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EwmaViolation {
    pub iteration: usize,
    pub value: f64,
    pub ewma: f64,
    pub limit_breached: LimitType,
    pub deviation_sigma: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum LimitType {
    Upper,
    Lower,
}

pub fn perform_ewma_analysis(values: &[f64], lambda: Option<f64>) -> EwmaAnalysis {
    if values.is_empty() {
        return EwmaAnalysis {
            ewma_values: vec![],
            lambda: 0.2,
            center_line: 0.0,
            control_limits: vec![],
            violations: vec![],
            smoothed_trend: TrendDirection::Unknown,
            current_ewma: 0.0,
            forecast_next: 0.0,
        };
    }

    let stats = calculate_enhanced_statistics(values);
    let lambda = lambda.unwrap_or(0.2);
    let center_line = stats.mean;
    let sigma = stats.std_dev;

    let mut ewma_values = Vec::with_capacity(values.len());
    let mut control_limits = Vec::with_capacity(values.len());
    let mut violations = Vec::new();

    // Adjust control limit factor for sample size
    let size_factor = sample_size_confidence_factor(values.len());
    let l_factor = 3.0 / size_factor;

    for i in 0..values.len() {
        let ewma = if i == 0 {
            center_line
        } else {
            lambda * values[i] + (1.0 - lambda) * ewma_values[i - 1]
        };
        ewma_values.push(ewma);

        let variance_factor = (lambda / (2.0 - lambda)) * (1.0 - (1.0 - lambda).powi(2 * (i as i32 + 1)));
        let limit_width = l_factor * sigma * variance_factor.sqrt();
        
        let ucl = center_line + limit_width;
        let lcl = center_line - limit_width;
        
        control_limits.push(ControlLimit {
            iteration: i,
            ucl,
            lcl,
        });

        // Only flag violations with enough data
        if values.len() >= MIN_ITERATIONS_FOR_ANOMALY {
            if ewma > ucl {
                violations.push(EwmaViolation {
                    iteration: i,
                    value: values[i],
                    ewma,
                    limit_breached: LimitType::Upper,
                    deviation_sigma: (ewma - center_line) / sigma,
                });
            } else if ewma < lcl {
                violations.push(EwmaViolation {
                    iteration: i,
                    value: values[i],
                    ewma,
                    limit_breached: LimitType::Lower,
                    deviation_sigma: (center_line - ewma) / sigma,
                });
            }
        }
    }

    let smoothed_trend = if ewma_values.len() < 2 {
        TrendDirection::Unknown
    } else {
        let recent_ewma = ewma_values.last().unwrap();
        let mid_ewma = ewma_values[ewma_values.len() / 2];
        let start_ewma = ewma_values[0];
        
        let overall_change = recent_ewma - start_ewma;
        let recent_change = recent_ewma - mid_ewma;
        
        if stats.coefficient_of_variation > 50.0 {
            TrendDirection::Volatile
        } else if overall_change.abs() < sigma * 0.1 {
            TrendDirection::Stable
        } else if overall_change > 0.0 && recent_change >= 0.0 {
            TrendDirection::Increasing
        } else if overall_change < 0.0 && recent_change <= 0.0 {
            TrendDirection::Decreasing
        } else {
            TrendDirection::Stable
        }
    };

    let current_ewma = *ewma_values.last().unwrap_or(&center_line);
    
    let forecast_next = if ewma_values.len() >= 2 {
        let trend = ewma_values[ewma_values.len() - 1] - ewma_values[ewma_values.len() - 2];
        current_ewma + trend
    } else {
        current_ewma
    };

    EwmaAnalysis {
        ewma_values,
        lambda,
        center_line,
        control_limits,
        violations,
        smoothed_trend,
        current_ewma,
        forecast_next,
    }
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// ANOMALY DETECTION - SAMPLE-SIZE AWARE
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnomalyDetectionResult {
    pub anomalies: Vec<DetectedAnomaly>,
    pub anomaly_score: f64,
    pub methods_used: Vec<String>,
    pub clusters: Vec<AnomalyCluster>,
    pub is_anomalous_sequence: bool,
    // Visual summary
    pub anomaly_summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetectedAnomaly {
    pub iteration: usize,
    pub value: f64,
    pub timestamp: Option<String>,
    pub anomaly_type: AnomalyType,
    pub severity: AnomalySeverity,
    pub confidence: f64,
    pub detection_method: String,
    pub context: AnomalyContext,
    // Visual indicator
    pub indicator: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AnomalyType {
    PointAnomaly,
    ContextualAnomaly,
    CollectiveAnomaly,
    Spike,
    Drop,
    LevelShift,
    Trend,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum AnomalySeverity {
    Critical,
    High,
    Medium,
    Low,
    Info,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnomalyContext {
    pub expected_value: f64,
    pub deviation: f64,
    pub deviation_sigma: f64,
    pub local_trend: String,
    pub previous_values: Vec<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnomalyCluster {
    pub start_iteration: usize,
    pub end_iteration: usize,
    pub anomaly_count: usize,
    pub severity: AnomalySeverity,
    pub description: String,
}

pub fn detect_anomalies_advanced(
    values: &[f64],
    timestamps: Option<&[String]>,
    metric_name: &str,
) -> AnomalyDetectionResult {
    let n = values.len();
    
    // Not enough data for anomaly detection
    if n < MIN_ITERATIONS_FOR_ANOMALY {
        return AnomalyDetectionResult {
            anomalies: vec![],
            anomaly_score: 0.0,
            methods_used: vec![],
            clusters: vec![],
            is_anomalous_sequence: false,
            anomaly_summary: format!("Insufficient data ({} points, need {})", n, MIN_ITERATIONS_FOR_ANOMALY),
        };
    }

    let stats = calculate_enhanced_statistics(values);
    let mut anomalies = Vec::new();
    let mut methods_used = Vec::new();

    // Adjusted thresholds based on sample size
    let z_threshold = adjusted_z_threshold(3.0, n);
    
    // Method 1: Z-score detection (adjusted)
    let zscore_anomalies = detect_zscore_anomalies_adjusted(values, timestamps, &stats, z_threshold);
    if !zscore_anomalies.is_empty() {
        methods_used.push("z-score".to_string());
        anomalies.extend(zscore_anomalies);
    }

    // Method 2: IQR-based detection (more robust for small samples)
    if n >= 5 {
        let iqr_anomalies = detect_iqr_anomalies(values, timestamps, &stats);
        if !iqr_anomalies.is_empty() {
            methods_used.push("IQR".to_string());
            anomalies.extend(iqr_anomalies);
        }
    }

    // Method 3: Spike/Drop detection (relative change)
    let spike_anomalies = detect_spike_drop_anomalies(values, timestamps, &stats);
    if !spike_anomalies.is_empty() {
        methods_used.push("spike/drop".to_string());
        anomalies.extend(spike_anomalies);
    }

    // Method 4: Metric-specific thresholds
    let threshold_anomalies = detect_threshold_anomalies(values, timestamps, metric_name);
    if !threshold_anomalies.is_empty() {
        methods_used.push("threshold".to_string());
        anomalies.extend(threshold_anomalies);
    }

    // Deduplicate
    anomalies = deduplicate_anomalies(anomalies);

    // Cluster nearby anomalies
    let clusters = cluster_anomalies(&anomalies);

    // Calculate overall anomaly score
    let anomaly_score = calculate_anomaly_score(&anomalies, n);

    // Determine if sequence is anomalous
    let is_anomalous_sequence = anomaly_score > 50.0 || clusters.iter().any(|c| c.anomaly_count > 3);

    // Generate summary
    let anomaly_summary = generate_anomaly_summary(&anomalies, &clusters, n);

    AnomalyDetectionResult {
        anomalies,
        anomaly_score,
        methods_used,
        clusters,
        is_anomalous_sequence,
        anomaly_summary,
    }
}

fn detect_zscore_anomalies_adjusted(
    values: &[f64],
    timestamps: Option<&[String]>,
    stats: &EnhancedStatistics,
    threshold: f64,
) -> Vec<DetectedAnomaly> {
    let mut anomalies = Vec::new();
    
    if stats.std_dev < 1e-10 {
        return anomalies;
    }

    for (i, &value) in values.iter().enumerate() {
        let z_score = (value - stats.mean) / stats.std_dev;
        
        if z_score.abs() > threshold + 1.0 {
            let (anomaly_type, indicator) = if z_score > 0.0 {
                (AnomalyType::Spike, "🔺".to_string())
            } else {
                (AnomalyType::Drop, "🔻".to_string())
            };

            anomalies.push(DetectedAnomaly {
                iteration: i,
                value,
                timestamp: timestamps.and_then(|ts| ts.get(i).cloned()),
                anomaly_type,
                severity: AnomalySeverity::Critical,
                confidence: ((z_score.abs() - threshold) / 2.0).min(1.0) * 100.0,
                detection_method: "z-score".to_string(),
                context: AnomalyContext {
                    expected_value: stats.mean,
                    deviation: value - stats.mean,
                    deviation_sigma: z_score,
                    local_trend: "n/a".to_string(),
                    previous_values: if i > 0 {
                        values[..i].iter().rev().take(3).copied().collect()
                    } else {
                        vec![]
                    },
                },
                indicator,
            });
        } else if z_score.abs() > threshold {
            let (anomaly_type, indicator) = if z_score > 0.0 {
                (AnomalyType::Spike, "△".to_string())
            } else {
                (AnomalyType::Drop, "▽".to_string())
            };

            anomalies.push(DetectedAnomaly {
                iteration: i,
                value,
                timestamp: timestamps.and_then(|ts| ts.get(i).cloned()),
                anomaly_type,
                severity: AnomalySeverity::High,
                confidence: ((z_score.abs() - threshold + 1.0) / 2.0).min(1.0) * 100.0,
                detection_method: "z-score".to_string(),
                context: AnomalyContext {
                    expected_value: stats.mean,
                    deviation: value - stats.mean,
                    deviation_sigma: z_score,
                    local_trend: "n/a".to_string(),
                    previous_values: vec![],
                },
                indicator,
            });
        }
    }

    anomalies
}

fn detect_iqr_anomalies(
    values: &[f64],
    timestamps: Option<&[String]>,
    stats: &EnhancedStatistics,
) -> Vec<DetectedAnomaly> {
    let mut anomalies = Vec::new();
    
    let lower_fence = stats.percentiles.p25 - 1.5 * stats.iqr;
    let upper_fence = stats.percentiles.p75 + 1.5 * stats.iqr;
    let extreme_lower = stats.percentiles.p25 - 3.0 * stats.iqr;
    let extreme_upper = stats.percentiles.p75 + 3.0 * stats.iqr;

    for (i, &value) in values.iter().enumerate() {
        if value < extreme_lower || value > extreme_upper {
            let indicator = if value > extreme_upper { "🔺" } else { "🔻" };
            anomalies.push(DetectedAnomaly {
                iteration: i,
                value,
                timestamp: timestamps.and_then(|ts| ts.get(i).cloned()),
                anomaly_type: AnomalyType::PointAnomaly,
                severity: AnomalySeverity::High,
                confidence: 95.0,
                detection_method: "IQR".to_string(),
                context: AnomalyContext {
                    expected_value: stats.median,
                    deviation: value - stats.median,
                    deviation_sigma: if stats.iqr > 0.0 { (value - stats.median) / stats.iqr } else { 0.0 },
                    local_trend: "extreme outlier".to_string(),
                    previous_values: vec![],
                },
                indicator: indicator.to_string(),
            });
        } else if value < lower_fence || value > upper_fence {
            let indicator = if value > upper_fence { "△" } else { "▽" };
            anomalies.push(DetectedAnomaly {
                iteration: i,
                value,
                timestamp: timestamps.and_then(|ts| ts.get(i).cloned()),
                anomaly_type: AnomalyType::PointAnomaly,
                severity: AnomalySeverity::Medium,
                confidence: 75.0,
                detection_method: "IQR".to_string(),
                context: AnomalyContext {
                    expected_value: stats.median,
                    deviation: value - stats.median,
                    deviation_sigma: if stats.iqr > 0.0 { (value - stats.median) / stats.iqr } else { 0.0 },
                    local_trend: "mild outlier".to_string(),
                    previous_values: vec![],
                },
                indicator: indicator.to_string(),
            });
        }
    }

    anomalies
}

fn detect_spike_drop_anomalies(
    values: &[f64],
    timestamps: Option<&[String]>,
    stats: &EnhancedStatistics,
) -> Vec<DetectedAnomaly> {
    let mut anomalies = Vec::new();
    
    if values.len() < 2 {
        return anomalies;
    }

    for i in 1..values.len() {
        let prev = values[i - 1];
        let curr = values[i];
        let change = curr - prev;
        let pct_change = if prev.abs() > 1e-10 {
            (change / prev.abs()) * 100.0
        } else {
            0.0
        };

        // Large relative change (>50% for small samples, >100% spike/drop)
        let threshold = if values.len() < 5 { 100.0 } else { 50.0 };
        
        if pct_change.abs() > threshold {
            let (anomaly_type, severity, indicator) = if change > 0.0 {
                if pct_change > 200.0 {
                    (AnomalyType::Spike, AnomalySeverity::Critical, "🔺🔺")
                } else {
                    (AnomalyType::Spike, AnomalySeverity::High, "🔺")
                }
            } else {
                if pct_change < -200.0 {
                    (AnomalyType::Drop, AnomalySeverity::Critical, "🔻🔻")
                } else {
                    (AnomalyType::Drop, AnomalySeverity::High, "🔻")
                }
            };

            anomalies.push(DetectedAnomaly {
                iteration: i,
                value: curr,
                timestamp: timestamps.and_then(|ts| ts.get(i).cloned()),
                anomaly_type,
                severity,
                confidence: (pct_change.abs() / 200.0).min(1.0) * 100.0,
                detection_method: "spike/drop".to_string(),
                context: AnomalyContext {
                    expected_value: prev,
                    deviation: change,
                    deviation_sigma: change / stats.std_dev.max(1.0),
                    local_trend: format!("{:+.1}% change", pct_change),
                    previous_values: vec![prev],
                },
                indicator: indicator.to_string(),
            });
        }
    }

    anomalies
}

#[derive(Debug, Clone)]
struct MetricThresholds {
    warning: Option<f64>,
    critical: Option<f64>,
    #[allow(dead_code)]
    min_safe: Option<f64>,
    #[allow(dead_code)]
    max_safe: Option<f64>,
}

fn get_metric_thresholds(metric_name: &str) -> MetricThresholds {
    match metric_name.to_lowercase().as_str() {
        "pkt_inconsist" => MetricThresholds {
            warning: Some(1000.0),  // Raised from 100
            critical: Some(10000.0), // Raised from 1000
            min_safe: None,
            max_safe: None,
        },
        "cpu_dp" | "cpu_mp" | "dp_cpu" | "mp_cpu" => MetricThresholds {
            warning: Some(80.0),  // Raised from 70
            critical: Some(95.0), // Raised from 90
            min_safe: Some(0.0),
            max_safe: Some(100.0),
        },
        "memory" | "mem" | "memory_util" => MetricThresholds {
            warning: Some(85.0),  // Raised from 75
            critical: Some(95.0), // Raised from 90
            min_safe: Some(0.0),
            max_safe: Some(100.0),
        },
        "buffer_util" | "buffer" | "packet_buffer" => MetricThresholds {
            warning: Some(70.0),  // Raised from 60
            critical: Some(90.0), // Raised from 85
            min_safe: Some(0.0),
            max_safe: Some(100.0),
        },
        "drops" | "discards" | "drop_count" => MetricThresholds {
            warning: Some(10000.0),  // Raised from 1000
            critical: Some(100000.0), // Raised from 10000
            min_safe: None,
            max_safe: None,
        },
        "backlogs" | "backlog" | "ingress_backlog" => MetricThresholds {
            warning: Some(1000.0),  // Raised from 100
            critical: Some(10000.0), // Raised from 1000
            min_safe: None,
            max_safe: None,
        },
        "pbp_activated" | "pbp_sessions" => MetricThresholds {
            warning: Some(10.0),  // Raised from 1
            critical: Some(100.0), // Raised from 10
            min_safe: None,
            max_safe: None,
        },
        "session_util" | "sessions_pct" => MetricThresholds {
            warning: Some(80.0),
            critical: Some(95.0),
            min_safe: Some(0.0),
            max_safe: Some(100.0),
        },
        "pow_util" | "pow_utilization" => MetricThresholds {
            warning: Some(80.0),
            critical: Some(95.0),
            min_safe: Some(0.0),
            max_safe: Some(100.0),
        },
        _ => MetricThresholds {
            warning: None,
            critical: None,
            min_safe: None,
            max_safe: None,
        },
    }
}

fn detect_threshold_anomalies(
    values: &[f64],
    timestamps: Option<&[String]>,
    metric_name: &str,
) -> Vec<DetectedAnomaly> {
    let mut anomalies = Vec::new();
    let thresholds = get_metric_thresholds(metric_name);
    
    for (i, &value) in values.iter().enumerate() {
        if let Some((severity, desc)) = evaluate_threshold(value, metric_name, &thresholds) {
            let indicator = match severity {
                AnomalySeverity::Critical => "🚨",
                AnomalySeverity::High => "⚠️",
                _ => "ℹ️",
            };
            
            anomalies.push(DetectedAnomaly {
                iteration: i,
                value,
                timestamp: timestamps.and_then(|ts| ts.get(i).cloned()),
                anomaly_type: AnomalyType::PointAnomaly,
                severity,
                confidence: 100.0,
                detection_method: "threshold".to_string(),
                context: AnomalyContext {
                    expected_value: thresholds.warning.unwrap_or(0.0),
                    deviation: value - thresholds.warning.unwrap_or(0.0),
                    deviation_sigma: 0.0,
                    local_trend: desc,
                    previous_values: vec![],
                },
                indicator: indicator.to_string(),
            });
        }
    }

    anomalies
}

fn evaluate_threshold(value: f64, metric_name: &str, thresholds: &MetricThresholds) -> Option<(AnomalySeverity, String)> {
    if let Some(critical) = thresholds.critical {
        if value >= critical {
            return Some((AnomalySeverity::Critical, format!("{} at critical level: {:.2}", metric_name, value)));
        }
    }
    
    if let Some(warning) = thresholds.warning {
        if value >= warning {
            return Some((AnomalySeverity::High, format!("{} at warning level: {:.2}", metric_name, value)));
        }
    }
    
    None
}

fn deduplicate_anomalies(mut anomalies: Vec<DetectedAnomaly>) -> Vec<DetectedAnomaly> {
    anomalies.sort_by(|a, b| {
        a.iteration.cmp(&b.iteration)
            .then_with(|| severity_to_num(&b.severity).cmp(&severity_to_num(&a.severity)))
    });

    let mut result: Vec<DetectedAnomaly> = Vec::new();
    let mut seen_iterations: HashSet<usize> = HashSet::new();

    for anomaly in anomalies {
        if !seen_iterations.contains(&anomaly.iteration) {
            seen_iterations.insert(anomaly.iteration);
            result.push(anomaly);
        }
    }

    result
}

fn severity_to_num(severity: &AnomalySeverity) -> u8 {
    match severity {
        AnomalySeverity::Critical => 4,
        AnomalySeverity::High => 3,
        AnomalySeverity::Medium => 2,
        AnomalySeverity::Low => 1,
        AnomalySeverity::Info => 0,
    }
}

fn cluster_anomalies(anomalies: &[DetectedAnomaly]) -> Vec<AnomalyCluster> {
    if anomalies.is_empty() {
        return vec![];
    }

    let mut clusters: Vec<AnomalyCluster> = Vec::new();
    let mut current_start = anomalies[0].iteration;
    let mut current_end = anomalies[0].iteration;
    let mut current_count = 1;
    let mut max_severity = anomalies[0].severity.clone();

    for i in 1..anomalies.len() {
        let gap = anomalies[i].iteration.saturating_sub(anomalies[i - 1].iteration);
        
        if gap <= 2 {
            current_end = anomalies[i].iteration;
            current_count += 1;
            if severity_to_num(&anomalies[i].severity) > severity_to_num(&max_severity) {
                max_severity = anomalies[i].severity.clone();
            }
        } else {
            if current_count >= 2 {
                clusters.push(AnomalyCluster {
                    start_iteration: current_start,
                    end_iteration: current_end,
                    anomaly_count: current_count,
                    severity: max_severity.clone(),
                    description: format!("{} anomalies across iterations {}-{}", current_count, current_start, current_end),
                });
            }
            
            current_start = anomalies[i].iteration;
            current_end = anomalies[i].iteration;
            current_count = 1;
            max_severity = anomalies[i].severity.clone();
        }
    }

    if current_count >= 2 {
        clusters.push(AnomalyCluster {
            start_iteration: current_start,
            end_iteration: current_end,
            anomaly_count: current_count,
            severity: max_severity,
            description: format!("{} anomalies across iterations {}-{}", current_count, current_start, current_end),
        });
    }

    clusters
}

fn calculate_anomaly_score(anomalies: &[DetectedAnomaly], total_points: usize) -> f64 {
    if total_points == 0 {
        return 0.0;
    }

    let weighted_sum: f64 = anomalies.iter().map(|a| {
        let weight = match a.severity {
            AnomalySeverity::Critical => 5.0,
            AnomalySeverity::High => 3.0,
            AnomalySeverity::Medium => 1.5,
            AnomalySeverity::Low => 0.5,
            AnomalySeverity::Info => 0.1,
        };
        weight * (a.confidence / 100.0)
    }).sum();

    let score = (weighted_sum / total_points as f64) * 20.0;
    score.min(100.0)
}

fn generate_anomaly_summary(anomalies: &[DetectedAnomaly], clusters: &[AnomalyCluster], n: usize) -> String {
    if anomalies.is_empty() {
        return format!("No anomalies detected in {} data points", n);
    }

    let critical_count = anomalies.iter().filter(|a| a.severity == AnomalySeverity::Critical).count();
    let high_count = anomalies.iter().filter(|a| a.severity == AnomalySeverity::High).count();
    
    let spikes = anomalies.iter().filter(|a| a.anomaly_type == AnomalyType::Spike).count();
    let drops = anomalies.iter().filter(|a| a.anomaly_type == AnomalyType::Drop).count();

    let mut parts = Vec::new();
    
    if critical_count > 0 {
        parts.push(format!("{} critical", critical_count));
    }
    if high_count > 0 {
        parts.push(format!("{} high", high_count));
    }
    if spikes > 0 {
        parts.push(format!("{} spike(s)", spikes));
    }
    if drops > 0 {
        parts.push(format!("{} drop(s)", drops));
    }
    if !clusters.is_empty() {
        parts.push(format!("{} cluster(s)", clusters.len()));
    }

    if parts.is_empty() {
        format!("{} minor anomalies in {} points", anomalies.len(), n)
    } else {
        parts.join(", ")
    }
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// CORRELATION ANALYSIS
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelationAnalysis {
    pub correlations: Vec<MetricCorrelation>,
    pub correlation_matrix: HashMap<String, HashMap<String, f64>>,
    pub significant_relationships: Vec<SignificantRelationship>,
    pub causal_hypotheses: Vec<CausalHypothesis>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricCorrelation {
    pub metric_a: String,
    pub metric_b: String,
    pub pearson_r: f64,
    pub spearman_rho: f64,
    pub p_value: f64,
    pub is_significant: bool,
    pub relationship: CorrelationType,
    pub lag: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum CorrelationType {
    StrongPositive,
    ModeratePositive,
    WeakPositive,
    NoCorrelation,
    WeakNegative,
    ModerateNegative,
    StrongNegative,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignificantRelationship {
    pub metrics: (String, String),
    pub description: String,
    pub strength: f64,
    pub implications: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CausalHypothesis {
    pub cause: String,
    pub effect: String,
    pub confidence: f64,
    pub evidence: String,
    pub mechanism: String,
}

pub fn analyze_correlations(metrics: &HashMap<String, Vec<f64>>) -> CorrelationAnalysis {
    let mut correlations = Vec::new();
    let mut correlation_matrix: HashMap<String, HashMap<String, f64>> = HashMap::new();
    
    let metric_names: Vec<&String> = metrics.keys().collect();
    
    // Need minimum data for correlation
    let min_len = metrics.values().map(|v| v.len()).min().unwrap_or(0);
    if min_len < MIN_ITERATIONS_FOR_CORRELATION {
        return CorrelationAnalysis {
            correlations: vec![],
            correlation_matrix: HashMap::new(),
            significant_relationships: vec![],
            causal_hypotheses: vec![],
        };
    }
    
    for (i, name_a) in metric_names.iter().enumerate() {
        correlation_matrix.insert((*name_a).clone(), HashMap::new());
        
        for name_b in metric_names.iter().skip(i + 1) {
            let values_a = &metrics[*name_a];
            let values_b = &metrics[*name_b];
            
            if values_a.len() != values_b.len() || values_a.len() < MIN_ITERATIONS_FOR_CORRELATION {
                continue;
            }

            let (pearson_r, p_value) = calculate_pearson_correlation(values_a, values_b);
            let spearman_rho = calculate_spearman_correlation(values_a, values_b);
            
            let relationship = classify_correlation(pearson_r);
            
            // Adjust significance threshold for small samples
            let sig_threshold = if values_a.len() < 10 { 0.1 } else { 0.05 };
            let is_significant = p_value < sig_threshold && pearson_r.abs() > 0.5;

            correlations.push(MetricCorrelation {
                metric_a: (*name_a).clone(),
                metric_b: (*name_b).clone(),
                pearson_r,
                spearman_rho,
                p_value,
                is_significant,
                relationship,
                lag: None,
            });

            correlation_matrix.get_mut(*name_a).unwrap().insert((*name_b).clone(), pearson_r);
            correlation_matrix.entry((*name_b).clone()).or_default().insert((*name_a).clone(), pearson_r);
        }
    }

    let significant_relationships = identify_significant_relationships(&correlations);
    let causal_hypotheses = generate_causal_hypotheses(&correlations);

    CorrelationAnalysis {
        correlations,
        correlation_matrix,
        significant_relationships,
        causal_hypotheses,
    }
}

fn calculate_pearson_correlation(x: &[f64], y: &[f64]) -> (f64, f64) {
    let n = x.len() as f64;
    let x_mean: f64 = x.iter().sum::<f64>() / n;
    let y_mean: f64 = y.iter().sum::<f64>() / n;

    let mut cov = 0.0;
    let mut var_x = 0.0;
    let mut var_y = 0.0;

    for i in 0..x.len() {
        let dx = x[i] - x_mean;
        let dy = y[i] - y_mean;
        cov += dx * dy;
        var_x += dx * dx;
        var_y += dy * dy;
    }

    let r = if var_x > 1e-10 && var_y > 1e-10 {
        cov / (var_x * var_y).sqrt()
    } else {
        0.0
    };

    let t = if (1.0 - r * r).abs() > 1e-10 && n > 2.0 {
        r * ((n - 2.0) / (1.0 - r * r)).sqrt()
    } else {
        0.0
    };
    
    let p_value = approximate_t_p_value(t.abs(), (n - 2.0) as usize);

    (r, p_value)
}

fn calculate_spearman_correlation(x: &[f64], y: &[f64]) -> f64 {
    let _n = x.len();

    let rank_x = compute_ranks(x);
    let rank_y = compute_ranks(y);
    
    let (r, _) = calculate_pearson_correlation(&rank_x, &rank_y);
    r
}

fn compute_ranks(values: &[f64]) -> Vec<f64> {
    let mut indexed: Vec<(usize, f64)> = values.iter().enumerate().map(|(i, &v)| (i, v)).collect();
    indexed.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    
    let mut ranks = vec![0.0; values.len()];
    for (rank, (idx, _)) in indexed.iter().enumerate() {
        ranks[*idx] = (rank + 1) as f64;
    }
    
    ranks
}

fn classify_correlation(r: f64) -> CorrelationType {
    if r > 0.7 { CorrelationType::StrongPositive }
    else if r > 0.3 { CorrelationType::ModeratePositive }
    else if r > 0.0 { CorrelationType::WeakPositive }
    else if r > -0.3 { CorrelationType::NoCorrelation }
    else if r > -0.7 { CorrelationType::ModerateNegative }
    else { CorrelationType::StrongNegative }
}

fn identify_significant_relationships(correlations: &[MetricCorrelation]) -> Vec<SignificantRelationship> {
    correlations.iter()
        .filter(|c| c.is_significant)
        .map(|c| {
            let desc = format!(
                "{} and {} are {} correlated (r={:.3})",
                c.metric_a, c.metric_b,
                match c.relationship {
                    CorrelationType::StrongPositive | CorrelationType::StrongNegative => "strongly",
                    CorrelationType::ModeratePositive | CorrelationType::ModerateNegative => "moderately",
                    _ => "weakly",
                },
                c.pearson_r
            );
            
            let implications = generate_correlation_implications(&c.metric_a, &c.metric_b, c.pearson_r);
            
            SignificantRelationship {
                metrics: (c.metric_a.clone(), c.metric_b.clone()),
                description: desc,
                strength: c.pearson_r,
                implications,
            }
        })
        .collect()
}

fn generate_correlation_implications(metric_a: &str, metric_b: &str, r: f64) -> Vec<String> {
    let mut implications = Vec::new();
    
    // Known correlation patterns for firewall metrics
    let a_lower = metric_a.to_lowercase();
    let b_lower = metric_b.to_lowercase();
    
    if (a_lower.contains("cpu") && b_lower.contains("session")) ||
       (b_lower.contains("cpu") && a_lower.contains("session")) {
        if r > 0.5 {
            implications.push("High session count may be driving CPU utilization".to_string());
        }
    }
    
    if (a_lower.contains("drop") && b_lower.contains("backlog")) ||
       (b_lower.contains("drop") && a_lower.contains("backlog")) {
        if r > 0.5 {
            implications.push("Drops may be caused by ingress backlog pressure".to_string());
        }
    }
    
    if (a_lower.contains("pbp") && b_lower.contains("buffer")) ||
       (b_lower.contains("pbp") && a_lower.contains("buffer")) {
        if r > 0.5 {
            implications.push("PBP activation is correlated with buffer utilization".to_string());
        }
    }
    
    if implications.is_empty() && r.abs() > 0.7 {
        implications.push(format!("Strong {} correlation - investigate shared root cause",
            if r > 0.0 { "positive" } else { "negative" }));
    }
    
    implications
}

fn generate_causal_hypotheses(correlations: &[MetricCorrelation]) -> Vec<CausalHypothesis> {
    correlations.iter()
        .filter(|c| c.is_significant && c.pearson_r.abs() > 0.7)
        .filter_map(|c| {
            // Known causal patterns
            let a = c.metric_a.to_lowercase();
            let b = c.metric_b.to_lowercase();
            
            if a.contains("cpu") && b.contains("drop") && c.pearson_r > 0.7 {
                Some(CausalHypothesis {
                    cause: c.metric_a.clone(),
                    effect: c.metric_b.clone(),
                    confidence: c.pearson_r * 100.0,
                    evidence: format!("r={:.3}, p={:.4}", c.pearson_r, c.p_value),
                    mechanism: "High CPU utilization can cause packet drops due to processing delays".to_string(),
                })
            } else if a.contains("backlog") && b.contains("drop") && c.pearson_r > 0.7 {
                Some(CausalHypothesis {
                    cause: c.metric_a.clone(),
                    effect: c.metric_b.clone(),
                    confidence: c.pearson_r * 100.0,
                    evidence: format!("r={:.3}, p={:.4}", c.pearson_r, c.p_value),
                    mechanism: "Ingress backlogs can lead to packet drops when buffers overflow".to_string(),
                })
            } else {
                None
            }
        })
        .collect()
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// DIFF ANALYSIS
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffAnalysis {
    pub iteration_diffs: Vec<IterationDiff>,
    pub summary: DiffSummary,
    pub trend_shifts: Vec<TrendShift>,
    pub level_changes: Vec<LevelChange>,
    pub volatility_changes: Vec<VolatilityChange>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IterationDiff {
    pub from_iteration: usize,
    pub to_iteration: usize,
    pub from_value: f64,
    pub to_value: f64,
    pub absolute_change: f64,
    pub percent_change: f64,
    pub significance: DiffSignificance,
    pub impact_description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DiffSignificance {
    Critical,
    Major,
    Moderate,
    Minor,
    Negligible,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiffSummary {
    pub total_absolute_change: f64,
    pub net_change: f64,
    pub average_change: f64,
    pub max_single_change: f64,
    pub min_single_change: f64,
    pub significant_changes_count: usize,
    pub most_volatile_period: Option<(usize, usize)>,
    pub stability_trend: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendShift {
    pub iteration: usize,
    pub from_trend: TrendDirection,
    pub to_trend: TrendDirection,
    pub confidence: f64,
    pub description: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LevelChange {
    pub iteration: usize,
    pub from_level: f64,
    pub to_level: f64,
    pub change_magnitude: f64,
    pub is_permanent: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolatilityChange {
    pub from_iteration: usize,
    pub to_iteration: usize,
    pub from_volatility: f64,
    pub to_volatility: f64,
    pub description: String,
}

pub fn perform_diff_analysis(
    metric_name: &str,
    values: &[f64],
    stats: &EnhancedStatistics,
) -> DiffAnalysis {
    let mut iteration_diffs = Vec::new();
    
    if values.len() < 2 {
        return DiffAnalysis {
            iteration_diffs: vec![],
            summary: DiffSummary {
                total_absolute_change: 0.0,
                net_change: 0.0,
                average_change: 0.0,
                max_single_change: 0.0,
                min_single_change: 0.0,
                significant_changes_count: 0,
                most_volatile_period: None,
                stability_trend: "insufficient data".to_string(),
            },
            trend_shifts: vec![],
            level_changes: vec![],
            volatility_changes: vec![],
        };
    }

    let thresholds = get_diff_thresholds(metric_name);
    let mut total_abs_change = 0.0;
    let mut max_change = f64::MIN;
    let mut min_change = f64::MAX;
    let mut significant_count = 0;

    for i in 1..values.len() {
        let abs_change = values[i] - values[i - 1];
        let pct_change = if values[i - 1].abs() > 1e-10 {
            (abs_change / values[i - 1].abs()) * 100.0
        } else {
            0.0
        };

        total_abs_change += abs_change.abs();
        max_change = max_change.max(abs_change);
        min_change = min_change.min(abs_change);

        let significance = classify_diff_significance(abs_change.abs(), pct_change.abs(), &thresholds);
        if !matches!(significance, DiffSignificance::Negligible | DiffSignificance::Minor) {
            significant_count += 1;
        }

        let impact = assess_diff_impact(metric_name, abs_change, &significance);

        iteration_diffs.push(IterationDiff {
            from_iteration: i - 1,
            to_iteration: i,
            from_value: values[i - 1],
            to_value: values[i],
            absolute_change: abs_change,
            percent_change: pct_change,
            significance,
            impact_description: impact,
        });
    }

    let net_change = values.last().unwrap_or(&0.0) - values.first().unwrap_or(&0.0);
    let avg_change = if !iteration_diffs.is_empty() {
        total_abs_change / iteration_diffs.len() as f64
    } else {
        0.0
    };

    let trend_shifts = if values.len() >= 6 {
        detect_trend_shifts(values)
    } else {
        vec![]
    };
    
    let level_changes = if values.len() >= 4 {
        detect_level_changes(values, stats)
    } else {
        vec![]
    };
    
    let volatility_changes = if values.len() >= 10 {
        detect_volatility_changes(values)
    } else {
        vec![]
    };

    let most_volatile_period = find_most_volatile_period(&iteration_diffs);
    let stability_trend = assess_stability_trend(&volatility_changes);

    DiffAnalysis {
        iteration_diffs,
        summary: DiffSummary {
            total_absolute_change: total_abs_change,
            net_change,
            average_change: avg_change,
            max_single_change: if max_change > f64::MIN { max_change } else { 0.0 },
            min_single_change: if min_change < f64::MAX { min_change } else { 0.0 },
            significant_changes_count: significant_count,
            most_volatile_period,
            stability_trend,
        },
        trend_shifts,
        level_changes,
        volatility_changes,
    }
}

#[derive(Debug, Clone)]
struct DiffThresholds {
    moderate_abs: f64,
    major_abs: f64,
    critical_abs: f64,
    moderate_pct: f64,
    major_pct: f64,
    critical_pct: f64,
}

fn get_diff_thresholds(metric_name: &str) -> DiffThresholds {
    match metric_name.to_lowercase().as_str() {
        "pkt_inconsist" => DiffThresholds {
            moderate_abs: 1000.0,
            major_abs: 10000.0,
            critical_abs: 100000.0,
            moderate_pct: 50.0,
            major_pct: 100.0,
            critical_pct: 500.0,
        },
        "cpu_dp" | "cpu_mp" | "dp_cpu" | "mp_cpu" => DiffThresholds {
            moderate_abs: 10.0,
            major_abs: 25.0,
            critical_abs: 40.0,
            moderate_pct: 25.0,
            major_pct: 50.0,
            critical_pct: 100.0,
        },
        "drops" | "discards" => DiffThresholds {
            moderate_abs: 10000.0,
            major_abs: 50000.0,
            critical_abs: 100000.0,
            moderate_pct: 100.0,
            major_pct: 500.0,
            critical_pct: 1000.0,
        },
        _ => DiffThresholds {
            moderate_abs: 10.0,
            major_abs: 50.0,
            critical_abs: 100.0,
            moderate_pct: 25.0,
            major_pct: 50.0,
            critical_pct: 100.0,
        },
    }
}

fn classify_diff_significance(abs_change: f64, pct_change: f64, thresholds: &DiffThresholds) -> DiffSignificance {
    if abs_change >= thresholds.critical_abs || pct_change >= thresholds.critical_pct {
        DiffSignificance::Critical
    } else if abs_change >= thresholds.major_abs || pct_change >= thresholds.major_pct {
        DiffSignificance::Major
    } else if abs_change >= thresholds.moderate_abs || pct_change >= thresholds.moderate_pct {
        DiffSignificance::Moderate
    } else if pct_change >= 10.0 {
        DiffSignificance::Minor
    } else {
        DiffSignificance::Negligible
    }
}

fn assess_diff_impact(metric_name: &str, change: f64, significance: &DiffSignificance) -> String {
    let direction = if change > 0.0 { "increase" } else { "decrease" };
    
    match metric_name.to_lowercase().as_str() {
        "pkt_inconsist" => {
            if change > 0.0 {
                match significance {
                    DiffSignificance::Critical => "CRITICAL: Severe packet buffer stress".to_string(),
                    DiffSignificance::Major => "HIGH: Significant packet buffer stress".to_string(),
                    _ => format!("Packet inconsistency {}", direction),
                }
            } else {
                "Positive: Packet inconsistency decreasing".to_string()
            }
        }
        "cpu_dp" | "dp_cpu" => {
            match significance {
                DiffSignificance::Critical => format!("CRITICAL: Dataplane CPU {}", direction),
                DiffSignificance::Major => format!("HIGH: Dataplane CPU {}", direction),
                _ => format!("Dataplane CPU {}", direction),
            }
        }
        "drops" | "discards" => {
            if change > 0.0 {
                match significance {
                    DiffSignificance::Critical => "CRITICAL: Major packet drop increase".to_string(),
                    DiffSignificance::Major => "HIGH: Significant drop increase".to_string(),
                    _ => format!("Packet drops {}", direction),
                }
            } else {
                "Positive: Packet drops decreasing".to_string()
            }
        }
        _ => format!("{}: {:+.2}", metric_name, change),
    }
}

fn detect_trend_shifts(values: &[f64]) -> Vec<TrendShift> {
    let mut shifts = Vec::new();
    
    if values.len() < 6 {
        return shifts;
    }

    let window = 3;
    
    for i in window..values.len() - window {
        let before: Vec<f64> = values[i-window..i].to_vec();
        let after: Vec<f64> = values[i..i+window].to_vec();
        
        let trend_before = analyze_trend_advanced(&before);
        let trend_after = analyze_trend_advanced(&after);
        
        if trend_before.trend_direction != trend_after.trend_direction 
           && trend_before.trend_direction != TrendDirection::Unknown
           && trend_after.trend_direction != TrendDirection::Unknown {
            let confidence = (trend_before.linear.r_squared + trend_after.linear.r_squared) / 2.0 * 100.0;
            
            shifts.push(TrendShift {
                iteration: i,
                from_trend: trend_before.trend_direction,
                to_trend: trend_after.trend_direction,
                confidence,
                description: format!(
                    "Trend shifted from {:?} to {:?} at iteration {}",
                    trend_before.trend_direction, trend_after.trend_direction, i
                ),
            });
        }
    }

    shifts
}

fn detect_level_changes(values: &[f64], stats: &EnhancedStatistics) -> Vec<LevelChange> {
    let mut changes = Vec::new();
    
    if values.len() < 4 {
        return changes;
    }

    let threshold = stats.std_dev * 2.0;
    
    for i in 2..values.len() - 1 {
        let before_mean = (values[i-2] + values[i-1]) / 2.0;
        let after_mean = (values[i] + values[i+1]) / 2.0;
        let change = after_mean - before_mean;
        
        if change.abs() > threshold {
            let is_permanent = if i + 2 < values.len() {
                let later_mean = (values[i+1] + values[i+2]) / 2.0;
                (later_mean - before_mean).abs() > threshold
            } else {
                true
            };

            changes.push(LevelChange {
                iteration: i,
                from_level: before_mean,
                to_level: after_mean,
                change_magnitude: change,
                is_permanent,
            });
        }
    }

    changes
}

fn detect_volatility_changes(values: &[f64]) -> Vec<VolatilityChange> {
    let mut changes = Vec::new();
    
    if values.len() < 10 {
        return changes;
    }

    let window = 5;
    let mut previous_vol = calculate_window_volatility(&values[..window]);
    
    for i in window..(values.len() - window) {
        let current_vol = calculate_window_volatility(&values[i..i+window]);
        
        let vol_change = (current_vol - previous_vol) / previous_vol.max(1e-10) * 100.0;
        
        if vol_change.abs() > 50.0 {
            changes.push(VolatilityChange {
                from_iteration: i - 1,
                to_iteration: i + window - 1,
                from_volatility: previous_vol,
                to_volatility: current_vol,
                description: if vol_change > 0.0 {
                    format!("Volatility increased by {:.1}%", vol_change)
                } else {
                    format!("Volatility decreased by {:.1}%", vol_change.abs())
                },
            });
        }
        
        previous_vol = current_vol;
    }

    changes
}

fn calculate_window_volatility(values: &[f64]) -> f64 {
    if values.len() < 2 {
        return 0.0;
    }
    
    let mean: f64 = values.iter().sum::<f64>() / values.len() as f64;
    let variance: f64 = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / (values.len() - 1) as f64;
    
    if mean.abs() > 1e-10 {
        (variance.sqrt() / mean.abs()) * 100.0
    } else {
        variance.sqrt()
    }
}

fn find_most_volatile_period(diffs: &[IterationDiff]) -> Option<(usize, usize)> {
    if diffs.len() < 3 {
        return None;
    }

    let window = 3;
    let mut max_volatility = 0.0;
    let mut max_start = 0;

    for i in 0..=diffs.len() - window {
        let volatility: f64 = diffs[i..i+window].iter()
            .map(|d| d.absolute_change.abs())
            .sum();
        
        if volatility > max_volatility {
            max_volatility = volatility;
            max_start = i;
        }
    }

    if max_volatility > 0.0 {
        Some((max_start, max_start + window - 1))
    } else {
        None
    }
}

fn assess_stability_trend(volatility_changes: &[VolatilityChange]) -> String {
    if volatility_changes.is_empty() {
        return "stable".to_string();
    }

    let increasing = volatility_changes.iter()
        .filter(|v| v.to_volatility > v.from_volatility)
        .count();
    let decreasing = volatility_changes.iter()
        .filter(|v| v.to_volatility < v.from_volatility)
        .count();

    if increasing > decreasing * 2 {
        "becoming more volatile".to_string()
    } else if decreasing > increasing * 2 {
        "stabilizing".to_string()
    } else {
        "variable stability".to_string()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// HEALTH SCORING SYSTEM
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricHealthScore {
    pub overall_score: f64,
    pub status: HealthStatus,
    pub component_scores: HealthComponentScores,
    pub risk_factors: Vec<RiskFactor>,
    pub recommendations: Vec<HealthRecommendation>,
    // Visual summary
    pub health_indicator: String,
    pub health_summary: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum HealthStatus {
    Excellent,
    Good,
    Fair,
    Poor,
    Critical,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct HealthComponentScores {
    pub stability_score: f64,
    pub trend_score: f64,
    pub threshold_score: f64,
    pub anomaly_score: f64,
    pub volatility_score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskFactor {
    pub factor: String,
    pub severity: RiskSeverity,
    pub description: String,
    pub mitigation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum RiskSeverity {
    Critical,
    High,
    Medium,
    Low,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthRecommendation {
    pub priority: u8,
    pub action: String,
    pub rationale: String,
    pub expected_impact: String,
}

pub fn calculate_health_score(
    metric_name: &str,
    values: &[f64],
    stats: &EnhancedStatistics,
    trend: &AdvancedTrendAnalysis,
    anomalies: &AnomalyDetectionResult,
    diffs: &DiffAnalysis,
) -> MetricHealthScore {
    let n = values.len();
    let confidence_factor = sample_size_confidence_factor(n);
    
    // Component scores (all 0-100, higher is better)
    let stability_score = calculate_stability_score(stats);
    let trend_score = calculate_trend_score(metric_name, trend);
    let threshold_score = calculate_threshold_score(metric_name, stats);
    let anomaly_score_component = 100.0 - anomalies.anomaly_score;
    let volatility_score = calculate_volatility_score(stats);

    // Weighted average with confidence adjustment
    let weights = get_health_weights(metric_name);
    let raw_score = stability_score * weights.stability +
        trend_score * weights.trend +
        threshold_score * weights.threshold +
        anomaly_score_component * weights.anomaly +
        volatility_score * weights.volatility;
    
    // Bias toward "good" for small samples (less confident in problems)
    let overall_score = if n < MIN_ITERATIONS_FOR_TREND {
        (raw_score + 100.0 * (1.0 - confidence_factor)) / (1.0 + (1.0 - confidence_factor))
    } else {
        raw_score
    }.min(100.0).max(0.0);

    let status = classify_health_status(overall_score);

    // Only identify risk factors with enough data
    let risk_factors = if n >= MIN_ITERATIONS_FOR_TREND {
        identify_risk_factors(metric_name, stats, trend, anomalies, diffs)
    } else {
        vec![]
    };

    let recommendations = generate_health_recommendations(metric_name, &risk_factors, &status);

    let (health_indicator, health_summary) = generate_health_visuals(&status, overall_score, &risk_factors);

    MetricHealthScore {
        overall_score,
        status,
        component_scores: HealthComponentScores {
            stability_score,
            trend_score,
            threshold_score,
            anomaly_score: anomaly_score_component,
            volatility_score,
        },
        risk_factors,
        recommendations,
        health_indicator,
        health_summary,
    }
}

fn generate_health_visuals(status: &HealthStatus, score: f64, risk_factors: &[RiskFactor]) -> (String, String) {
    let indicator = match status {
        HealthStatus::Excellent => "🟢",
        HealthStatus::Good => "🟢",
        HealthStatus::Fair => "🟡",
        HealthStatus::Poor => "🟠",
        HealthStatus::Critical => "🔴",
    };

    let risk_summary = if risk_factors.is_empty() {
        "No significant issues detected".to_string()
    } else {
        let critical = risk_factors.iter().filter(|r| r.severity == RiskSeverity::Critical).count();
        let high = risk_factors.iter().filter(|r| r.severity == RiskSeverity::High).count();
        
        if critical > 0 {
            format!("{} critical, {} high risk factors", critical, high)
        } else if high > 0 {
            format!("{} high risk factors", high)
        } else {
            format!("{} risk factors", risk_factors.len())
        }
    };

    let summary = format!("{:.0}/100 - {}", score, risk_summary);
    
    (indicator.to_string(), summary)
}

struct HealthWeights {
    stability: f64,
    trend: f64,
    threshold: f64,
    anomaly: f64,
    volatility: f64,
}

fn get_health_weights(metric_name: &str) -> HealthWeights {
    match metric_name.to_lowercase().as_str() {
        "pkt_inconsist" => HealthWeights {
            stability: 0.15,
            trend: 0.35,
            threshold: 0.20,
            anomaly: 0.20,
            volatility: 0.10,
        },
        "cpu_dp" | "cpu_mp" | "dp_cpu" | "mp_cpu" => HealthWeights {
            stability: 0.20,
            trend: 0.15,
            threshold: 0.35,
            anomaly: 0.20,
            volatility: 0.10,
        },
        "drops" | "discards" => HealthWeights {
            stability: 0.15,
            trend: 0.30,
            threshold: 0.25,
            anomaly: 0.20,
            volatility: 0.10,
        },
        _ => HealthWeights {
            stability: 0.20,
            trend: 0.20,
            threshold: 0.20,
            anomaly: 0.25,
            volatility: 0.15,
        },
    }
}

fn calculate_stability_score(stats: &EnhancedStatistics) -> f64 {
    let cv = stats.coefficient_of_variation;
    if cv < 5.0 {
        100.0
    } else if cv < 15.0 {
        100.0 - (cv - 5.0) * 2.0
    } else if cv < 30.0 {
        80.0 - (cv - 15.0) * 2.0
    } else if cv < 50.0 {
        50.0 - (cv - 30.0) * 1.5
    } else {
        20.0 - (cv - 50.0) * 0.4
    }.max(0.0)
}

fn calculate_trend_score(metric_name: &str, trend: &AdvancedTrendAnalysis) -> f64 {
    let is_counter = matches!(
        metric_name.to_lowercase().as_str(),
        "pkt_inconsist" | "drops" | "discards" | "backlogs"
    );

    let base_score = match trend.trend_strength {
        TrendStrength::None => 100.0,
        TrendStrength::Weak => 90.0,
        TrendStrength::Moderate => 70.0,
        TrendStrength::Strong => 50.0,
        TrendStrength::VeryStrong => 30.0,
    };

    if is_counter && trend.trend_direction == TrendDirection::Increasing {
        base_score * 0.5
    } else if is_counter && trend.trend_direction == TrendDirection::Decreasing {
        base_score.min(100.0)
    } else {
        base_score
    }
}

fn calculate_threshold_score(metric_name: &str, stats: &EnhancedStatistics) -> f64 {
    let thresholds = get_metric_thresholds(metric_name);
    
    let mut score = 100.0;
    
    if let Some(critical) = thresholds.critical {
        if stats.max >= critical {
            score = 10.0;
        } else if stats.max >= critical * 0.9 {
            score = 30.0;
        }
    }
    
    if let Some(warning) = thresholds.warning {
        if stats.max >= warning && score > 50.0 {
            score = 50.0 + 50.0 * (1.0 - (stats.max - warning) / warning.max(1.0));
        }
    }

    score.max(0.0)
}

fn calculate_volatility_score(stats: &EnhancedStatistics) -> f64 {
    if stats.median.abs() < 1e-10 {
        return 100.0;
    }
    
    let relative_mad = stats.median_absolute_deviation / stats.median.abs() * 100.0;
    
    if relative_mad < 5.0 {
        100.0
    } else if relative_mad < 15.0 {
        90.0 - (relative_mad - 5.0) * 2.0
    } else if relative_mad < 30.0 {
        70.0 - (relative_mad - 15.0) * 2.0
    } else {
        40.0 - (relative_mad - 30.0)
    }.max(0.0)
}

fn classify_health_status(score: f64) -> HealthStatus {
    if score >= 90.0 {
        HealthStatus::Excellent
    } else if score >= 70.0 {
        HealthStatus::Good
    } else if score >= 50.0 {
        HealthStatus::Fair
    } else if score >= 30.0 {
        HealthStatus::Poor
    } else {
        HealthStatus::Critical
    }
}

fn identify_risk_factors(
    metric_name: &str,
    stats: &EnhancedStatistics,
    trend: &AdvancedTrendAnalysis,
    anomalies: &AnomalyDetectionResult,
    _diffs: &DiffAnalysis,
) -> Vec<RiskFactor> {
    let mut factors = Vec::new();

    // High variability (only flag if very high)
    if stats.coefficient_of_variation > 50.0 {
        factors.push(RiskFactor {
            factor: "High Variability".to_string(),
            severity: RiskSeverity::Medium,
            description: format!("CV of {:.1}% indicates unstable behavior", stats.coefficient_of_variation),
            mitigation: "Investigate sources of variability".to_string(),
        });
    }

    // Strong upward trend for counter metrics
    if trend.trend_direction == TrendDirection::Increasing && 
       matches!(trend.trend_strength, TrendStrength::Strong | TrendStrength::VeryStrong) {
        let is_counter = matches!(metric_name.to_lowercase().as_str(), "pkt_inconsist" | "drops" | "discards");
        if is_counter {
            factors.push(RiskFactor {
                factor: "Strong Growth Trend".to_string(),
                severity: RiskSeverity::High,
                description: format!("Consistent increase at {:.2} per iteration (R²={:.2})", 
                    trend.linear.slope, trend.linear.r_squared),
                mitigation: "Investigate root cause of growth".to_string(),
            });
        }
    }

    // Critical anomalies (only count actual critical ones)
    let critical_anomalies: Vec<_> = anomalies.anomalies.iter()
        .filter(|a| a.severity == AnomalySeverity::Critical)
        .collect();
    
    if !critical_anomalies.is_empty() {
        factors.push(RiskFactor {
            factor: "Critical Anomalies".to_string(),
            severity: RiskSeverity::High,
            description: format!("{} critical anomalies detected", critical_anomalies.len()),
            mitigation: "Review anomaly details and timestamps".to_string(),
        });
    }

    factors
}

fn generate_health_recommendations(
    metric_name: &str,
    risk_factors: &[RiskFactor],
    status: &HealthStatus,
) -> Vec<HealthRecommendation> {
    let mut recommendations = Vec::new();

    // Critical status recommendations
    if *status == HealthStatus::Critical {
        recommendations.push(HealthRecommendation {
            priority: 1,
            action: format!("Immediate investigation of {} required", metric_name),
            rationale: "Metric is in critical state".to_string(),
            expected_impact: "Identify root cause and prevent potential outage".to_string(),
        });
    }

    // Recommendations based on risk factors
    for factor in risk_factors.iter().filter(|f| f.severity == RiskSeverity::Critical || f.severity == RiskSeverity::High) {
        recommendations.push(HealthRecommendation {
            priority: 2,
            action: factor.mitigation.clone(),
            rationale: factor.description.clone(),
            expected_impact: "Mitigate identified risk".to_string(),
        });
    }

    // Limit recommendations
    recommendations.truncate(3);
    recommendations
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// METRIC DISPLAY METADATA - CUSTOMER-FRIENDLY NAMES AND CONTEXT
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

/// Enhanced display information for customer-friendly metric presentation
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MetricDisplayInfo {
    /// Customer-friendly name (e.g., "Packet Buffer Lifecycle Stress")
    pub friendly_name: String,
    /// One-line summary for quick understanding
    pub short_description: String,
    /// Business impact explanation
    pub why_it_matters: String,
    /// Key behaviors to monitor
    pub what_to_watch: String,
    /// Category label for grouping (e.g., "Packet Buffer Health")
    pub category_label: String,
    /// Icon identifier for UI
    pub icon: String,
    /// Detailed technical description
    pub detailed_description: String,
}

/// Get enhanced display information for a metric
pub fn get_enhanced_metric_info(metric_name: &str) -> MetricDisplayInfo {
    match metric_name {
        // ═══ PACKET BUFFER METRICS ═══
        "pkt_inconsist" => MetricDisplayInfo {
            friendly_name: "Packet Buffer Lifecycle Stress".to_string(),
            short_description: "Internal buffer allocation mismatches - early warning of packet drops".to_string(),
            why_it_matters: "Buffer lifecycle issues can lead to packet loss, application timeouts, and degraded throughput. Early detection prevents service impact.".to_string(),
            what_to_watch: "Any growth trend indicates accumulating stress. Sudden spikes may correlate with traffic bursts.".to_string(),
            category_label: "Packet Buffer Health".to_string(),
            icon: "buffer".to_string(),
            detailed_description: "Tracks mismatches between packet allocation and deallocation cycles in the dataplane. Non-zero values indicate internal bookkeeping discrepancies that may precede buffer exhaustion.".to_string(),
        },
        "pktbuf_full" => MetricDisplayInfo {
            friendly_name: "Buffer Exhaustion Events".to_string(),
            short_description: "Critical capacity events where packet buffers were completely consumed".to_string(),
            why_it_matters: "Buffer exhaustion directly causes packet drops. Any occurrence indicates the system hit capacity limits.".to_string(),
            what_to_watch: "Should remain at zero. Any increase requires immediate attention.".to_string(),
            category_label: "Packet Buffer Health".to_string(),
            icon: "alert-buffer".to_string(),
            detailed_description: "Counts instances where the packet buffer pool was fully exhausted, forcing the firewall to drop incoming packets. This is a critical indicator of capacity issues.".to_string(),
        },
        "pktbuf_lwm" => MetricDisplayInfo {
            friendly_name: "Buffer Low Watermark Events".to_string(),
            short_description: "Buffer pool dropped below safety threshold".to_string(),
            why_it_matters: "Low watermark events are early warnings before exhaustion. Frequent occurrences indicate insufficient headroom.".to_string(),
            what_to_watch: "Occasional events during traffic spikes are normal. Sustained increases suggest capacity planning needed.".to_string(),
            category_label: "Packet Buffer Health".to_string(),
            icon: "warning-buffer".to_string(),
            detailed_description: "Records when available packet buffers fell below the configured low watermark threshold, indicating the system is approaching capacity.".to_string(),
        },
        "pbp_activated" => MetricDisplayInfo {
            friendly_name: "Buffer Protection Events".to_string(),
            short_description: "Emergency protective measures activated due to buffer pressure".to_string(),
            why_it_matters: "Packet Buffer Protection (PBP) activation means aggressive session management kicked in to prevent complete buffer exhaustion.".to_string(),
            what_to_watch: "Any activation indicates stress. Check for correlation with session counts and traffic patterns.".to_string(),
            category_label: "Packet Buffer Health".to_string(),
            icon: "shield".to_string(),
            detailed_description: "Counts activations of the Packet Buffer Protection feature, which aggressively clears sessions consuming buffer space when the system approaches critical thresholds.".to_string(),
        },
        "buffer_util" => MetricDisplayInfo {
            friendly_name: "Buffer Pool Utilization".to_string(),
            short_description: "Current percentage of packet buffers in use".to_string(),
            why_it_matters: "High utilization leaves little room for traffic bursts. Sustained high values indicate capacity concerns.".to_string(),
            what_to_watch: "Normal operation: <70%. Warning: 70-85%. Critical: >85%.".to_string(),
            category_label: "Packet Buffer Health".to_string(),
            icon: "gauge".to_string(),
            detailed_description: "Real-time percentage of packet buffer pool currently allocated to active traffic processing.".to_string(),
        },
        "flow_policy_pktbuf" => MetricDisplayInfo {
            friendly_name: "Policy-Denied Buffer Requests".to_string(),
            short_description: "Buffer allocation requests denied by policy engine".to_string(),
            why_it_matters: "Indicates traffic being dropped due to policy decisions combined with buffer pressure.".to_string(),
            what_to_watch: "Growth may indicate DoS attempts or legitimate traffic exceeding capacity.".to_string(),
            category_label: "Packet Buffer Health".to_string(),
            icon: "policy".to_string(),
            detailed_description: "Counts packet buffer allocation requests denied due to policy constraints, often occurring during buffer pressure situations.".to_string(),
        },
        "pkt_sent" => MetricDisplayInfo {
            friendly_name: "Packets Transmitted".to_string(),
            short_description: "Total packets successfully sent through the firewall".to_string(),
            why_it_matters: "Baseline traffic indicator. Correlate with throughput for capacity planning.".to_string(),
            what_to_watch: "Should track with normal business patterns. Sudden changes may indicate network events.".to_string(),
            category_label: "Packet Flow".to_string(),
            icon: "arrow-up".to_string(),
            detailed_description: "Cumulative count of packets that were successfully processed and transmitted by the dataplane.".to_string(),
        },
        "pkt_recv" => MetricDisplayInfo {
            friendly_name: "Packets Received".to_string(),
            short_description: "Total packets received by the firewall".to_string(),
            why_it_matters: "Baseline traffic indicator. Compare with sent packets to identify drops.".to_string(),
            what_to_watch: "Large differences between received and sent may indicate drops or asymmetric routing.".to_string(),
            category_label: "Packet Flow".to_string(),
            icon: "arrow-down".to_string(),
            detailed_description: "Cumulative count of packets received by the firewall's dataplane for processing.".to_string(),
        },
        "pkt_alloc" => MetricDisplayInfo {
            friendly_name: "Buffer Allocations".to_string(),
            short_description: "Packet buffer allocation operations".to_string(),
            why_it_matters: "High allocation rates with growing inconsistency counters indicates buffer lifecycle issues.".to_string(),
            what_to_watch: "Should closely track with pkt_free. Growing delta indicates potential leak.".to_string(),
            category_label: "Packet Flow".to_string(),
            icon: "plus-circle".to_string(),
            detailed_description: "Tracks packet buffer allocations. Should be balanced with frees for healthy operation.".to_string(),
        },
        "pkt_free" => MetricDisplayInfo {
            friendly_name: "Buffer Releases".to_string(),
            short_description: "Packet buffer deallocation operations".to_string(),
            why_it_matters: "Should track closely with allocations. Imbalance indicates buffer lifecycle problems.".to_string(),
            what_to_watch: "Compare with pkt_alloc - should be within small percentage of each other.".to_string(),
            category_label: "Packet Flow".to_string(),
            icon: "minus-circle".to_string(),
            detailed_description: "Tracks packet buffer releases back to the pool. A healthy system shows allocations and frees in near-balance.".to_string(),
        },

        // ═══ CPU / RESOURCE METRICS ═══
        "cpu_dp" => MetricDisplayInfo {
            friendly_name: "Firewall Processing Load".to_string(),
            short_description: "How hard the traffic processing engine is working".to_string(),
            why_it_matters: "High dataplane CPU limits throughput and increases latency. Sustained high usage degrades all traffic.".to_string(),
            what_to_watch: "Normal: <60%. Warning: 60-80%. Critical: >80% sustained.".to_string(),
            category_label: "System Resources".to_string(),
            icon: "cpu".to_string(),
            detailed_description: "Utilization of the dataplane processors that handle packet inspection, NAT, encryption, and all per-packet operations.".to_string(),
        },
        "cpu_mp" => MetricDisplayInfo {
            friendly_name: "Management System Load".to_string(),
            short_description: "Control plane CPU usage for management operations".to_string(),
            why_it_matters: "High management CPU can delay logging, commits, and HA synchronization. Does not directly impact traffic.".to_string(),
            what_to_watch: "Spikes during commits are normal. Sustained high usage may indicate logging pressure.".to_string(),
            category_label: "System Resources".to_string(),
            icon: "settings".to_string(),
            detailed_description: "Utilization of the management plane CPU handling configuration, logging, reporting, and system management tasks.".to_string(),
        },
        "sys_cpu" => MetricDisplayInfo {
            friendly_name: "Overall System CPU".to_string(),
            short_description: "Combined system CPU utilization".to_string(),
            why_it_matters: "Aggregate view of system load. Use DP/MP breakdown for detailed analysis.".to_string(),
            what_to_watch: "Correlate spikes with specific plane (DP vs MP) for root cause.".to_string(),
            category_label: "System Resources".to_string(),
            icon: "cpu".to_string(),
            detailed_description: "Overall CPU utilization across all system processors.".to_string(),
        },
        "load_1min" | "load_5min" | "load_15min" => MetricDisplayInfo {
            friendly_name: "System Load Average".to_string(),
            short_description: "Number of processes waiting for CPU time".to_string(),
            why_it_matters: "Load averages above core count indicate CPU contention. Useful for trend analysis.".to_string(),
            what_to_watch: "Compare against available cores. Sustained values above 1.0 per core indicate pressure.".to_string(),
            category_label: "System Resources".to_string(),
            icon: "activity".to_string(),
            detailed_description: "Unix-style load average showing the number of runnable processes. Compares demand against available CPU resources.".to_string(),
        },

        // ═══ MEMORY METRICS ═══
        "memory_util" => MetricDisplayInfo {
            friendly_name: "System Memory Usage".to_string(),
            short_description: "Percentage of system memory currently in use".to_string(),
            why_it_matters: "Memory exhaustion can cause process crashes and system instability. Monitor trends carefully.".to_string(),
            what_to_watch: "Normal: <80%. Warning: 80-90%. Critical: >90%.".to_string(),
            category_label: "Memory".to_string(),
            icon: "memory".to_string(),
            detailed_description: "Overall system memory utilization including OS, applications, and caches.".to_string(),
        },
        "memory_available" => MetricDisplayInfo {
            friendly_name: "Available Memory".to_string(),
            short_description: "Memory available for new allocations".to_string(),
            why_it_matters: "Low available memory can cause allocation failures. Critical for system stability.".to_string(),
            what_to_watch: "Declining trend indicates growing memory pressure.".to_string(),
            category_label: "Memory".to_string(),
            icon: "memory".to_string(),
            detailed_description: "Memory available for immediate allocation, including reclaimable caches.".to_string(),
        },
        "swap_used" => MetricDisplayInfo {
            friendly_name: "Swap Space Usage".to_string(),
            short_description: "Amount of swap space currently in use".to_string(),
            why_it_matters: "Any swap usage on a firewall indicates memory pressure. Swap is much slower than RAM.".to_string(),
            what_to_watch: "Should remain near zero. Any sustained usage requires investigation.".to_string(),
            category_label: "Memory".to_string(),
            icon: "hard-drive".to_string(),
            detailed_description: "Swap space utilization. Firewalls should operate primarily from RAM; swap usage indicates memory exhaustion.".to_string(),
        },
        "pool_used" => MetricDisplayInfo {
            friendly_name: "Memory Pool Utilization".to_string(),
            short_description: "Dataplane memory allocation status".to_string(),
            why_it_matters: "Dataplane pools are fixed-size. High utilization limits new session creation.".to_string(),
            what_to_watch: "Monitor trends. Sustained high usage may require platform right-sizing.".to_string(),
            category_label: "Memory".to_string(),
            icon: "database".to_string(),
            detailed_description: "Utilization of pre-allocated dataplane memory pools used for session tracking and packet processing.".to_string(),
        },
        "pool_free" => MetricDisplayInfo {
            friendly_name: "Available Pool Memory".to_string(),
            short_description: "Free space in dataplane memory pools".to_string(),
            why_it_matters: "Low free pool space limits the firewall's ability to handle new traffic.".to_string(),
            what_to_watch: "Compare with pool_used to understand capacity headroom.".to_string(),
            category_label: "Memory".to_string(),
            icon: "database".to_string(),
            detailed_description: "Available space in dataplane memory pools for new allocations.".to_string(),
        },
        "pool_util" => MetricDisplayInfo {
            friendly_name: "Pool Utilization Percentage".to_string(),
            short_description: "Percentage of memory pools in use".to_string(),
            why_it_matters: "Direct percentage view of dataplane memory pressure.".to_string(),
            what_to_watch: "Normal: <70%. Warning: 70-85%. Critical: >85%.".to_string(),
            category_label: "Memory".to_string(),
            icon: "pie-chart".to_string(),
            detailed_description: "Percentage utilization of dataplane memory pools.".to_string(),
        },

        // ═══ SESSION METRICS ═══
        "sessions" => MetricDisplayInfo {
            friendly_name: "Total Active Connections".to_string(),
            short_description: "All connections currently being tracked".to_string(),
            why_it_matters: "Session count directly affects memory and CPU usage. Approaching limits impacts new connections.".to_string(),
            what_to_watch: "Compare against max_sessions for capacity. Watch for unusual growth patterns.".to_string(),
            category_label: "Session Tracking".to_string(),
            icon: "users".to_string(),
            detailed_description: "Total number of active sessions (TCP, UDP, ICMP, etc.) currently tracked in the session table.".to_string(),
        },
        "sessions_tcp" => MetricDisplayInfo {
            friendly_name: "Active TCP Connections".to_string(),
            short_description: "Live TCP conversations being tracked".to_string(),
            why_it_matters: "TCP sessions typically consume more resources and have longer timeouts than UDP.".to_string(),
            what_to_watch: "Should correlate with application usage patterns.".to_string(),
            category_label: "Session Tracking".to_string(),
            icon: "link".to_string(),
            detailed_description: "Count of active TCP sessions in the session table.".to_string(),
        },
        "sessions_udp" => MetricDisplayInfo {
            friendly_name: "Active UDP Connections".to_string(),
            short_description: "UDP flows being tracked".to_string(),
            why_it_matters: "UDP sessions typically have shorter timeouts. High counts may indicate DNS, VoIP, or streaming activity.".to_string(),
            what_to_watch: "Spikes may correlate with DNS queries or media streaming.".to_string(),
            category_label: "Session Tracking".to_string(),
            icon: "link-2".to_string(),
            detailed_description: "Count of active UDP sessions (flows) in the session table.".to_string(),
        },
        "sessions_icmp" => MetricDisplayInfo {
            friendly_name: "Active ICMP Sessions".to_string(),
            short_description: "ICMP flows (ping, traceroute) being tracked".to_string(),
            why_it_matters: "ICMP sessions are typically short-lived. High counts may indicate scanning activity.".to_string(),
            what_to_watch: "Unusual spikes may indicate network reconnaissance.".to_string(),
            category_label: "Session Tracking".to_string(),
            icon: "radio".to_string(),
            detailed_description: "Count of active ICMP sessions for ping, traceroute, and other ICMP-based communications.".to_string(),
        },
        "session_util" => MetricDisplayInfo {
            friendly_name: "Session Table Capacity".to_string(),
            short_description: "Percentage of session table currently used".to_string(),
            why_it_matters: "When session table fills, new connections are rejected. Critical capacity metric.".to_string(),
            what_to_watch: "Normal: <70%. Warning: 70-85%. Critical: >85%.".to_string(),
            category_label: "Session Tracking".to_string(),
            icon: "percent".to_string(),
            detailed_description: "Percentage utilization of the firewall's session table capacity.".to_string(),
        },
        "session_max" => MetricDisplayInfo {
            friendly_name: "Maximum Session Capacity".to_string(),
            short_description: "Platform's maximum session table size".to_string(),
            why_it_matters: "Hard limit for concurrent connections. Compare with current sessions for headroom.".to_string(),
            what_to_watch: "Reference value for capacity planning.".to_string(),
            category_label: "Session Tracking".to_string(),
            icon: "maximize".to_string(),
            detailed_description: "The maximum number of sessions the platform can track simultaneously.".to_string(),
        },
        "cps" => MetricDisplayInfo {
            friendly_name: "New Connection Rate".to_string(),
            short_description: "Connections established per second".to_string(),
            why_it_matters: "High CPS stresses session setup. Compare against platform limits for capacity.".to_string(),
            what_to_watch: "Business hours should show predictable patterns. Spikes may indicate scanning or attacks.".to_string(),
            category_label: "Session Tracking".to_string(),
            icon: "trending-up".to_string(),
            detailed_description: "Rate of new session creations per second, indicating connection setup load.".to_string(),
        },
        "session_predict" => MetricDisplayInfo {
            friendly_name: "Predicted Sessions".to_string(),
            short_description: "Sessions predicted for application inspection".to_string(),
            why_it_matters: "Predicted sessions prepare resources for expected traffic patterns.".to_string(),
            what_to_watch: "Should correlate with actual traffic patterns.".to_string(),
            category_label: "Session Tracking".to_string(),
            icon: "git-branch".to_string(),
            detailed_description: "Count of predicted sessions allocated for application inspection and traffic analysis.".to_string(),
        },

        // ═══ NETWORK / THROUGHPUT METRICS ═══
        "throughput_mbps" => MetricDisplayInfo {
            friendly_name: "Network Throughput".to_string(),
            short_description: "Data transfer rate in Mbps".to_string(),
            why_it_matters: "Approaching platform throughput limits increases latency and may cause drops.".to_string(),
            what_to_watch: "Compare against licensed/platform throughput limits.".to_string(),
            category_label: "Network Performance".to_string(),
            icon: "activity".to_string(),
            detailed_description: "Current data transfer rate through the firewall in megabits per second.".to_string(),
        },
        "ingress_backlog" => MetricDisplayInfo {
            friendly_name: "Incoming Traffic Queue".to_string(),
            short_description: "Packets waiting to be processed".to_string(),
            why_it_matters: "Backlog indicates dataplane can't keep up with incoming traffic. Causes latency.".to_string(),
            what_to_watch: "Should remain low. Growing backlog indicates processing bottleneck.".to_string(),
            category_label: "Network Performance".to_string(),
            icon: "inbox".to_string(),
            detailed_description: "Number of packets queued waiting for dataplane processing. High values indicate CPU or capacity constraints.".to_string(),
        },
        "egress_backlog" => MetricDisplayInfo {
            friendly_name: "Outgoing Traffic Queue".to_string(),
            short_description: "Packets waiting to be transmitted".to_string(),
            why_it_matters: "Egress backlog may indicate interface congestion or downstream issues.".to_string(),
            what_to_watch: "Correlate with interface utilization to identify bottlenecks.".to_string(),
            category_label: "Network Performance".to_string(),
            icon: "send".to_string(),
            detailed_description: "Number of packets queued for transmission. May indicate interface or downstream congestion.".to_string(),
        },
        "queue_depth" => MetricDisplayInfo {
            friendly_name: "Processing Queue Depth".to_string(),
            short_description: "Total packets in processing queues".to_string(),
            why_it_matters: "Deep queues add latency to traffic. Monitor for capacity issues.".to_string(),
            what_to_watch: "Sustained high values indicate persistent capacity problems.".to_string(),
            category_label: "Network Performance".to_string(),
            icon: "layers".to_string(),
            detailed_description: "Combined depth of all processing queues in the dataplane.".to_string(),
        },
        "queue_drops" => MetricDisplayInfo {
            friendly_name: "Queue Overflow Drops".to_string(),
            short_description: "Packets dropped due to queue overflow".to_string(),
            why_it_matters: "Direct packet loss indicator. Any drops impact application performance.".to_string(),
            what_to_watch: "Should remain at zero. Any increase requires immediate attention.".to_string(),
            category_label: "Network Performance".to_string(),
            icon: "alert-triangle".to_string(),
            detailed_description: "Count of packets dropped because processing queues exceeded capacity.".to_string(),
        },
        "flow_drop" => MetricDisplayInfo {
            friendly_name: "Dropped Connections".to_string(),
            short_description: "Traffic discarded by firewall".to_string(),
            why_it_matters: "Drops impact user experience. May be policy (expected) or resource-related (concern).".to_string(),
            what_to_watch: "Correlate with policy rules vs resource metrics to determine cause.".to_string(),
            category_label: "Network Performance".to_string(),
            icon: "x-circle".to_string(),
            detailed_description: "Count of flows dropped during processing. May be policy-based or resource-constrained.".to_string(),
        },
        "flow_discard" => MetricDisplayInfo {
            friendly_name: "Discarded Flows".to_string(),
            short_description: "Flows discarded during processing".to_string(),
            why_it_matters: "Discards may indicate malformed packets or policy violations.".to_string(),
            what_to_watch: "Investigate spikes for potential attack patterns.".to_string(),
            category_label: "Network Performance".to_string(),
            icon: "trash".to_string(),
            detailed_description: "Count of flows discarded, typically due to malformed packets or security policy.".to_string(),
        },
        "flow_aged" => MetricDisplayInfo {
            friendly_name: "Aged Out Connections".to_string(),
            short_description: "Sessions closed due to inactivity timeout".to_string(),
            why_it_matters: "Normal session lifecycle. High rates may indicate short-lived connections or aggressive timeouts.".to_string(),
            what_to_watch: "Should correlate with session patterns. Unusual spikes may warrant investigation.".to_string(),
            category_label: "Network Performance".to_string(),
            icon: "clock".to_string(),
            detailed_description: "Count of sessions removed from the table due to inactivity timeout expiration.".to_string(),
        },
        "flow_denied" => MetricDisplayInfo {
            friendly_name: "Policy Denied Flows".to_string(),
            short_description: "Connections blocked by security policy".to_string(),
            why_it_matters: "May be expected (security working) or indicate misconfiguration. Review denied traffic.".to_string(),
            what_to_watch: "Correlate with security logs to ensure denials are intentional.".to_string(),
            category_label: "Security".to_string(),
            icon: "shield-off".to_string(),
            detailed_description: "Count of flows denied by security policy rules.".to_string(),
        },

        // ═══ POW (PACKET OFFLOAD WORKER) METRICS ═══
        "pow_util" => MetricDisplayInfo {
            friendly_name: "Packet Processing Utilization".to_string(),
            short_description: "Hardware acceleration usage".to_string(),
            why_it_matters: "POW offloads packet processing. High utilization may indicate hardware assistance limits.".to_string(),
            what_to_watch: "Normal: <70%. High utilization may require platform upgrade.".to_string(),
            category_label: "Dataplane Performance".to_string(),
            icon: "zap".to_string(),
            detailed_description: "Utilization of hardware packet processing offload workers.".to_string(),
        },
        "pow_packets" => MetricDisplayInfo {
            friendly_name: "Offloaded Packets".to_string(),
            short_description: "Packets processed by hardware acceleration".to_string(),
            why_it_matters: "Higher offload counts improve performance by reducing CPU load.".to_string(),
            what_to_watch: "Should scale with traffic. Low offload rates may indicate feature issues.".to_string(),
            category_label: "Dataplane Performance".to_string(),
            icon: "zap".to_string(),
            detailed_description: "Count of packets processed through hardware acceleration paths.".to_string(),
        },
        "pow_latency" => MetricDisplayInfo {
            friendly_name: "Processing Latency".to_string(),
            short_description: "Time to process packets through dataplane".to_string(),
            why_it_matters: "Latency directly impacts application responsiveness. Monitor for degradation.".to_string(),
            what_to_watch: "Sudden increases may indicate resource contention.".to_string(),
            category_label: "Dataplane Performance".to_string(),
            icon: "watch".to_string(),
            detailed_description: "Average latency for packet processing through the dataplane.".to_string(),
        },
        "pbp_latency" => MetricDisplayInfo {
            friendly_name: "Buffer Protection Latency".to_string(),
            short_description: "Latency introduced by buffer protection".to_string(),
            why_it_matters: "PBP activation adds latency. Persistent latency indicates ongoing buffer pressure.".to_string(),
            what_to_watch: "Should be minimal. Sustained values indicate resource issues.".to_string(),
            category_label: "Dataplane Performance".to_string(),
            icon: "watch".to_string(),
            detailed_description: "Additional latency introduced when Packet Buffer Protection is active.".to_string(),
        },

        // ═══ SECURITY / THREAT METRICS ═══
        "threat_detect" => MetricDisplayInfo {
            friendly_name: "Threats Detected".to_string(),
            short_description: "Security threats identified by threat prevention".to_string(),
            why_it_matters: "Indicates security events. High counts may indicate attacks or compromised hosts.".to_string(),
            what_to_watch: "Investigate sudden spikes. Correlate with source/destination for context.".to_string(),
            category_label: "Security".to_string(),
            icon: "alert-octagon".to_string(),
            detailed_description: "Count of threats detected by the threat prevention engine.".to_string(),
        },
        "virus_detect" => MetricDisplayInfo {
            friendly_name: "Viruses Detected".to_string(),
            short_description: "Malware identified by antivirus scanning".to_string(),
            why_it_matters: "Direct indicator of malware in traffic. Investigate affected hosts.".to_string(),
            what_to_watch: "Any detection warrants investigation of source and destination.".to_string(),
            category_label: "Security".to_string(),
            icon: "shield-alert".to_string(),
            detailed_description: "Count of viruses and malware detected by antivirus scanning.".to_string(),
        },
        "spyware_detect" => MetricDisplayInfo {
            friendly_name: "Spyware Detected".to_string(),
            short_description: "Spyware/adware identified in traffic".to_string(),
            why_it_matters: "May indicate compromised endpoints or unwanted software.".to_string(),
            what_to_watch: "Investigate affected hosts for cleanup.".to_string(),
            category_label: "Security".to_string(),
            icon: "eye-off".to_string(),
            detailed_description: "Count of spyware and potentially unwanted applications detected.".to_string(),
        },
        "vulnerability" => MetricDisplayInfo {
            friendly_name: "Vulnerability Exploits".to_string(),
            short_description: "Exploit attempts blocked".to_string(),
            why_it_matters: "Indicates active exploitation attempts against vulnerabilities.".to_string(),
            what_to_watch: "Investigate targets to ensure they are patched.".to_string(),
            category_label: "Security".to_string(),
            icon: "unlock".to_string(),
            detailed_description: "Count of vulnerability exploitation attempts detected and blocked.".to_string(),
        },
        "wildfire" => MetricDisplayInfo {
            friendly_name: "WildFire Verdicts".to_string(),
            short_description: "Files analyzed by WildFire cloud".to_string(),
            why_it_matters: "Advanced threat analysis results. Malicious verdicts require follow-up.".to_string(),
            what_to_watch: "Monitor for malicious verdicts and investigate affected flows.".to_string(),
            category_label: "Security".to_string(),
            icon: "flame".to_string(),
            detailed_description: "Count of files submitted to and analyzed by WildFire advanced threat analysis.".to_string(),
        },

        // ═══ HA METRICS ═══
        "ha_state" => MetricDisplayInfo {
            friendly_name: "HA State".to_string(),
            short_description: "Current High Availability state".to_string(),
            why_it_matters: "HA state changes impact traffic handling. Monitor for unexpected transitions.".to_string(),
            what_to_watch: "State should be stable. Flapping indicates HA issues.".to_string(),
            category_label: "High Availability".to_string(),
            icon: "git-merge".to_string(),
            detailed_description: "Current High Availability operational state of this firewall unit.".to_string(),
        },
        "ha_peer_state" => MetricDisplayInfo {
            friendly_name: "HA Peer State".to_string(),
            short_description: "Partner firewall's HA state".to_string(),
            why_it_matters: "Peer state affects failover behavior. Both units should show valid states.".to_string(),
            what_to_watch: "Peer should be responsive with valid state.".to_string(),
            category_label: "High Availability".to_string(),
            icon: "git-merge".to_string(),
            detailed_description: "High Availability state reported by the peer firewall unit.".to_string(),
        },

        // Default for unknown metrics
        _ => MetricDisplayInfo {
            friendly_name: format_metric_name_friendly(metric_name),
            short_description: format!("Metric: {}", metric_name),
            why_it_matters: "Monitor for unusual changes or trends.".to_string(),
            what_to_watch: "Compare against baseline values for your environment.".to_string(),
            category_label: categorize_metric(metric_name),
            icon: "activity".to_string(),
            detailed_description: format!("Technical metric: {}", metric_name),
        },
    }
}

/// Convert metric_name to a more readable format for unknown metrics
fn format_metric_name_friendly(name: &str) -> String {
    name.replace('_', " ")
        .split_whitespace()
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().chain(chars).collect(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Categorize unknown metrics based on name patterns
fn categorize_metric(name: &str) -> String {
    if name.contains("pkt") || name.contains("buffer") || name.contains("pbp") {
        "Packet Buffer Health".to_string()
    } else if name.contains("cpu") || name.contains("load") {
        "System Resources".to_string()
    } else if name.contains("mem") || name.contains("pool") || name.contains("swap") {
        "Memory".to_string()
    } else if name.contains("session") {
        "Session Tracking".to_string()
    } else if name.contains("flow") || name.contains("throughput") || name.contains("backlog") {
        "Network Performance".to_string()
    } else if name.contains("threat") || name.contains("virus") || name.contains("wildfire") {
        "Security".to_string()
    } else if name.contains("ha") || name.contains("peer") {
        "High Availability".to_string()
    } else if name.contains("pow") {
        "Dataplane Performance".to_string()
    } else {
        "Other Metrics".to_string()
    }
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// COMPREHENSIVE METRIC ANALYSIS
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComprehensiveMetricAnalysis {
    pub metric_name: String,
    pub display_name: String,
    pub category: String,
    pub unit: String,

    // Enhanced display information
    pub enhanced_info: MetricDisplayInfo,
    pub data_points: usize,
    pub raw_values: Vec<f64>,
    pub timestamps: Option<Vec<String>>,
    
    // Statistical analysis
    pub statistics: EnhancedStatistics,
    
    // Trend analysis
    pub trend_analysis: AdvancedTrendAnalysis,
    
    // Control chart analysis
    pub cusum_analysis: CusumAnalysis,
    pub ewma_analysis: EwmaAnalysis,
    
    // Anomaly detection
    pub anomaly_detection: AnomalyDetectionResult,
    
    // Diff analysis
    pub diff_analysis: DiffAnalysis,
    
    // Health scoring
    pub health_score: MetricHealthScore,
    
    // Visual sparkline data (normalized 0-100)
    pub sparkline: Vec<f64>,
    
    // Quick summary for dashboard
    pub dashboard_summary: DashboardMetricSummary,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DashboardMetricSummary {
    pub current_value: f64,
    pub trend_indicator: String,
    pub trend_description: String,
    pub health_indicator: String,
    pub health_score: f64,
    pub alert_level: AlertLevel,
    pub key_insight: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum AlertLevel {
    None,
    Info,
    Warning,
    Critical,
}

pub fn analyze_metric_comprehensive(
    name: &str,
    values: Vec<f64>,
    unit: String,
    timestamps: Option<Vec<String>>,
) -> ComprehensiveMetricAnalysis {
    let n = values.len();
    
    // Basic statistics
    let statistics = calculate_enhanced_statistics(&values);
    
    // Trend analysis
    let trend_analysis = analyze_trend_advanced(&values);
    
    // CUSUM
    let cusum_analysis = perform_cusum_analysis(&values, timestamps.as_deref());
    
    // EWMA
    let ewma_analysis = perform_ewma_analysis(&values, None);
    
    // Anomaly detection
    let anomaly_detection = detect_anomalies_advanced(&values, timestamps.as_deref(), name);
    
    // Diff analysis
    let diff_analysis = perform_diff_analysis(name, &values, &statistics);
    
    // Health score
    let health_score = calculate_health_score(
        name, &values, &statistics, &trend_analysis, &anomaly_detection, &diff_analysis
    );
    
    // Generate sparkline (normalized 0-100)
    let sparkline = if !values.is_empty() && statistics.range > 1e-10 {
        values.iter()
            .map(|&v| ((v - statistics.min) / statistics.range * 100.0).max(5.0))
            .collect()
    } else {
        values.iter().map(|_| 50.0).collect()
    };

    // Dashboard summary
    let dashboard_summary = generate_dashboard_summary(
        &statistics, &trend_analysis, &health_score, &anomaly_detection, n
    );

    // Determine display name and category
    let (display_name, category) = get_metric_display_info(name);

    // Get enhanced display information
    let enhanced_info = get_enhanced_metric_info(name);

    ComprehensiveMetricAnalysis {
        metric_name: name.to_string(),
        display_name,
        category,
        unit,
        enhanced_info,
        data_points: n,
        raw_values: values,
        timestamps,
        statistics,
        trend_analysis,
        cusum_analysis,
        ewma_analysis,
        anomaly_detection,
        diff_analysis,
        health_score,
        sparkline,
        dashboard_summary,
    }
}

fn generate_dashboard_summary(
    stats: &EnhancedStatistics,
    trend: &AdvancedTrendAnalysis,
    health: &MetricHealthScore,
    anomalies: &AnomalyDetectionResult,
    n: usize,
) -> DashboardMetricSummary {
    let alert_level = if health.status == HealthStatus::Critical {
        AlertLevel::Critical
    } else if health.status == HealthStatus::Poor || !anomalies.anomalies.iter().any(|a| a.severity == AnomalySeverity::Critical).not() {
        AlertLevel::Warning
    } else if health.status == HealthStatus::Fair {
        AlertLevel::Info
    } else {
        AlertLevel::None
    };

    // Generate key insight
    let key_insight = if n < MIN_ITERATIONS_FOR_TREND {
        format!("Limited data ({} points) - monitoring", n)
    } else if health.status == HealthStatus::Critical {
        "Critical: Immediate attention required".to_string()
    } else if !health.risk_factors.is_empty() {
        health.risk_factors[0].description.clone()
    } else if trend.trend_direction == TrendDirection::Increasing && trend.trend_strength != TrendStrength::None {
        format!("Growing {:?}, +{:.2}/iter", trend.trend_strength, stats.velocity)
    } else if trend.trend_direction == TrendDirection::Decreasing && trend.trend_strength != TrendStrength::None {
        format!("Decreasing {:?}, {:.2}/iter", trend.trend_strength, stats.velocity)
    } else {
        format!("Stable at {:.2}", stats.mean)
    };

    DashboardMetricSummary {
        current_value: stats.last_value,
        trend_indicator: trend.trend_indicator.clone(),
        trend_description: trend.trend_description.clone(),
        health_indicator: health.health_indicator.clone(),
        health_score: health.overall_score,
        alert_level,
        key_insight,
    }
}

fn get_metric_display_info(name: &str) -> (String, String) {
    match name.to_lowercase().as_str() {
        "pkt_inconsist" => ("Packet Inconsistency".to_string(), "Packet Buffer".to_string()),
        "pkt_sent" => ("Packets Sent".to_string(), "Packet Buffer".to_string()),
        "pkt_recv" => ("Packets Received".to_string(), "Packet Buffer".to_string()),
        "pkt_alloc" => ("Packets Allocated".to_string(), "Packet Buffer".to_string()),
        "pkt_free" => ("Packets Freed".to_string(), "Packet Buffer".to_string()),
        "cpu_dp" | "dp_cpu" => ("Dataplane CPU".to_string(), "Resource".to_string()),
        "cpu_mp" | "mp_cpu" => ("Management CPU".to_string(), "Resource".to_string()),
        "sys_cpu" => ("System CPU".to_string(), "Resource".to_string()),
        "memory" | "mem" | "memory_util" => ("Memory Utilization".to_string(), "Resource".to_string()),
        "sessions" | "session_count" => ("Active Sessions".to_string(), "Session".to_string()),
        "session_util" => ("Session Utilization".to_string(), "Session".to_string()),
        "pbp_activated" | "pbp_sessions" => ("PBP Activated".to_string(), "Packet Buffer".to_string()),
        "buffer_util" | "packet_buffer" => ("Buffer Utilization".to_string(), "Packet Buffer".to_string()),
        "drops" | "drop_count" => ("Packet Drops".to_string(), "Network".to_string()),
        "discards" => ("Discards".to_string(), "Network".to_string()),
        "backlogs" | "ingress_backlog" => ("Ingress Backlogs".to_string(), "Network".to_string()),
        "throughput" => ("Throughput".to_string(), "Performance".to_string()),
        "latency" => ("Latency".to_string(), "Performance".to_string()),
        "cps" => ("Connections/Sec".to_string(), "Session".to_string()),
        "pow_util" | "pow_utilization" => ("POW Utilization".to_string(), "Resource".to_string()),
        "threats" => ("Threat Events".to_string(), "Security".to_string()),
        _ => (name.replace('_', " ").to_uppercase(), "General".to_string()),
    }
}

trait Not {
    fn not(&self) -> bool;
}

impl Not for bool {
    fn not(&self) -> bool {
        !self
    }
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// SYSTEM-LEVEL ANALYSIS - HOLISTIC STORY GENERATION
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemAnalysisResult {
    pub analysis_timestamp: String,
    pub total_iterations: usize,
    pub metrics: HashMap<String, ComprehensiveMetricAnalysis>,
    pub correlations: CorrelationAnalysis,
    pub system_health: SystemHealthSummary,
    pub executive_summary: ExecutiveSummary,
    pub tac_readiness: TacReadinessAssessment,
    // NEW: Holistic story-driven analysis
    pub system_story: SystemStory,
    // NEW: Analysis notes and root cause signals from Additions.txt
    pub analysis_notes: AnalysisNotes,
    pub root_cause_signals: Vec<RootCauseSignal>,
    pub incident_classification: Option<IncidentClassification>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemHealthSummary {
    pub overall_score: f64,
    pub status: HealthStatus,
    pub critical_metrics: Vec<String>,
    pub warning_metrics: Vec<String>,
    pub healthy_metrics: Vec<String>,
    // REVISED: Holistic top concerns (max 5, deduplicated, prioritized)
    pub top_concerns: Vec<TopConcern>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopConcern {
    pub severity: ConcernSeverity,
    pub title: String,
    pub description: String,
    pub affected_metrics: Vec<String>,
    pub recommended_action: String,
    pub indicator: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
pub enum ConcernSeverity {
    Critical = 3,
    High = 2,
    Medium = 1,
    Low = 0,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutiveSummary {
    pub headline: String,
    pub key_findings: Vec<String>,
    pub immediate_actions: Vec<String>,
    pub monitoring_recommendations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TacReadinessAssessment {
    pub escalation_recommended: bool,
    pub urgency: EscalationUrgency,
    pub relevant_metrics: Vec<String>,
    pub supporting_evidence: Vec<String>,
    pub recommended_data_collection: Vec<String>,
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// ANALYSIS NOTES & ROOT CAUSE SIGNALS (from Additions.txt)
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisNotes {
    pub baseline_observations: Vec<BaselineObservation>,
    pub loop_observations: Vec<LoopObservation>,
    pub critical_insights: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BaselineObservation {
    pub category: String,
    pub command_name: String,
    pub expected_values: Vec<String>,
    pub why_baseline: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoopObservation {
    pub category: String,
    pub command_name: String,
    pub what_to_analyze: Vec<String>,
    pub root_cause_signal: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RootCauseSignal {
    pub signal_type: RootCauseType,
    pub description: String,
    pub detected_at_iteration: Option<usize>,
    pub severity: SignalSeverity,
    pub related_metrics: Vec<String>,
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum RootCauseType {
    IngressBurstSaturation,
    DescriptorStarvationNatChurn,
    InspectionInducedPacketRetention,
    DPCoreHashImbalance,
    LoggingBackpressureCascade,
    HaSyncDegradation,
    ManagementPlaneContention,
    ThermalThrottling,
    Unknown,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SignalSeverity {
    Critical,
    High,
    Medium,
    Low,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IncidentClassification {
    pub classification_type: IncidentType,
    pub confidence: f64,
    pub reasoning: Vec<String>,
    pub first_deviation_iteration: Option<usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum IncidentType {
    IngressBurstSaturation,
    DescriptorStarvationNatChurn,
    InspectionInducedPacketRetention,
    DPCoreHashImbalance,
    LoggingBackpressureCascade,
    HaSyncDegradation,
    ManagementPlaneContention,
    ThermalThrottling,
    MultipleRootCauses,
    NoClearRootCause,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum EscalationUrgency {
    Immediate,
    Urgent,
    Normal,
    None,
}

/// NEW: System-wide story that explains what the data is telling us
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemStory {
    pub narrative: String,
    pub primary_observation: String,
    pub supporting_observations: Vec<String>,
    pub data_quality_note: String,
    pub confidence_level: StoryConfidence,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StoryConfidence {
    High,
    Moderate,
    Low,
    Insufficient,
}

/// Main analysis entry point
pub fn analyze_system(
    metrics_data: HashMap<String, (Vec<f64>, String, Option<Vec<String>>)>,
    total_iterations: usize,
) -> SystemAnalysisResult {
    let analysis_timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
    
    // Analyze each metric
    let mut metrics: HashMap<String, ComprehensiveMetricAnalysis> = HashMap::new();
    
    for (name, (values, unit, timestamps)) in metrics_data {
        if !values.is_empty() {
            let analysis = analyze_metric_comprehensive(&name, values, unit, timestamps);
            metrics.insert(name, analysis);
        }
    }

    // Cross-metric correlation analysis
    let metric_values: HashMap<String, Vec<f64>> = metrics.iter()
        .map(|(k, v)| (k.clone(), v.raw_values.clone()))
        .collect();
    let correlations = analyze_correlations(&metric_values);

    // Generate holistic system story
    let system_story = generate_system_story(&metrics, &correlations, total_iterations);

    // Calculate system health with holistic concerns
    let system_health = calculate_system_health(&metrics, &system_story, total_iterations);

    // Generate executive summary
    let executive_summary = generate_executive_summary(&metrics, &system_health, &correlations, &system_story);

    // Assess TAC readiness
    let tac_readiness = assess_tac_readiness(&metrics, &system_health, total_iterations);

    // Generate analysis notes from Additions.txt methodology
    let analysis_notes = generate_analysis_notes(&metrics, total_iterations);
    
    // Detect root cause signals
    let root_cause_signals = detect_root_cause_signals(&metrics, &correlations, total_iterations);
    
    // Auto-classify incident type
    let incident_classification = classify_incident(&root_cause_signals, &metrics, total_iterations);

    SystemAnalysisResult {
        analysis_timestamp,
        total_iterations,
        metrics,
        correlations,
        system_health,
        executive_summary,
        tac_readiness,
        system_story,
        analysis_notes,
        root_cause_signals,
        incident_classification,
    }
}

fn generate_system_story(
    metrics: &HashMap<String, ComprehensiveMetricAnalysis>,
    correlations: &CorrelationAnalysis,
    total_iterations: usize,
) -> SystemStory {
    // Determine confidence based on data quantity
    let confidence_level = if total_iterations < MIN_ITERATIONS_FOR_TREND {
        StoryConfidence::Insufficient
    } else if total_iterations < MIN_ITERATIONS_FOR_ANOMALY {
        StoryConfidence::Low
    } else if total_iterations < 10 {
        StoryConfidence::Moderate
    } else {
        StoryConfidence::High
    };

    // Insufficient data case
    if matches!(confidence_level, StoryConfidence::Insufficient) {
        return SystemStory {
            narrative: format!(
                "With only {} iteration(s) of data, statistical analysis is limited. \
                Continue monitoring to build a clearer picture of system behavior.",
                total_iterations
            ),
            primary_observation: "Insufficient data for trend analysis".to_string(),
            supporting_observations: vec![
                format!("Collected data from {} metrics", metrics.len()),
                "Recommend at least 5 iterations for meaningful analysis".to_string(),
            ],
            data_quality_note: format!("Only {} data points - all findings should be considered preliminary", total_iterations),
            confidence_level,
        };
    }

    // Analyze patterns across all metrics
    let mut increasing_counters: Vec<&str> = Vec::new();
    let mut critical_metrics: Vec<&str> = Vec::new();
    let mut volatile_metrics: Vec<&str> = Vec::new();
    let mut stable_metrics: Vec<&str> = Vec::new();
    let mut all_healthy = true;

    for (name, analysis) in metrics {
        match analysis.health_score.status {
            HealthStatus::Critical => {
                critical_metrics.push(name);
                all_healthy = false;
            }
            HealthStatus::Poor => {
                all_healthy = false;
            }
            HealthStatus::Fair => {
                all_healthy = false;
            }
            _ => {}
        }

        if analysis.trend_analysis.trend_direction == TrendDirection::Increasing 
           && matches!(analysis.trend_analysis.trend_strength, TrendStrength::Strong | TrendStrength::VeryStrong | TrendStrength::Moderate) {
            // Check if it's a counter that shouldn't be increasing
            let is_bad_counter = name.to_lowercase().contains("inconsist") 
                || name.to_lowercase().contains("drop")
                || name.to_lowercase().contains("backlog");
            if is_bad_counter {
                increasing_counters.push(name);
            }
        }

        if analysis.trend_analysis.trend_direction == TrendDirection::Volatile {
            volatile_metrics.push(name);
        }

        if analysis.trend_analysis.trend_direction == TrendDirection::Stable 
           && matches!(analysis.health_score.status, HealthStatus::Good | HealthStatus::Excellent) {
            stable_metrics.push(name);
        }
    }

    // Build the narrative
    let (primary_observation, narrative) = if !critical_metrics.is_empty() {
        let critical_list = critical_metrics.join(", ");
        (
            format!("Critical issues detected in: {}", critical_list),
            format!(
                "System analysis reveals critical conditions requiring attention. {} metric(s) are in critical state: {}. \
                Immediate investigation is recommended to prevent potential service impact.",
                critical_metrics.len(), critical_list
            )
        )
    } else if !increasing_counters.is_empty() {
        let counter_list = increasing_counters.join(", ");
        (
            format!("Growing error/stress counters: {}", counter_list),
            format!(
                "System is showing increasing stress indicators in {} counter(s): {}. \
                While not yet critical, this trend should be monitored closely. \
                Consider investigating root causes if the trend continues.",
                increasing_counters.len(), counter_list
            )
        )
    } else if all_healthy && stable_metrics.len() > metrics.len() / 2 {
        (
            "System operating normally".to_string(),
            format!(
                "System analysis shows healthy operation across {} metrics. \
                {} metric(s) are stable with good health scores. \
                No significant concerns detected during the {} iteration monitoring period.",
                metrics.len(), stable_metrics.len(), total_iterations
            )
        )
    } else if !volatile_metrics.is_empty() {
        let vol_list = volatile_metrics.join(", ");
        (
            format!("Volatility detected in: {}", vol_list),
            format!(
                "System shows variable behavior in {} metric(s): {}. \
                This may indicate intermittent load patterns or environmental factors. \
                Continue monitoring to determine if this is normal operational variance.",
                volatile_metrics.len(), vol_list
            )
        )
    } else {
        (
            "System operating within normal parameters".to_string(),
            format!(
                "Analysis of {} metrics over {} iterations shows overall stable operation. \
                Minor variations detected are within expected ranges. \
                No immediate action required.",
                metrics.len(), total_iterations
            )
        )
    };

    // Supporting observations
    let mut supporting = Vec::new();
    
    if !correlations.significant_relationships.is_empty() {
        supporting.push(format!(
            "Found {} significant metric correlations that may indicate related behavior",
            correlations.significant_relationships.len()
        ));
    }

    let total_anomalies: usize = metrics.values()
        .map(|m| m.anomaly_detection.anomalies.len())
        .sum();
    if total_anomalies > 0 {
        supporting.push(format!(
            "Detected {} anomalous data points across all metrics",
            total_anomalies
        ));
    }

    let healthy_count = metrics.values()
        .filter(|m| matches!(m.health_score.status, HealthStatus::Good | HealthStatus::Excellent))
        .count();
    supporting.push(format!(
        "{} of {} metrics ({:.0}%) are in good or excellent health",
        healthy_count, metrics.len(), 
        healthy_count as f64 / metrics.len().max(1) as f64 * 100.0
    ));

    let data_quality_note = match confidence_level {
        StoryConfidence::High => format!("{} iterations provide reliable statistical basis", total_iterations),
        StoryConfidence::Moderate => format!("{} iterations - moderate confidence, continue monitoring", total_iterations),
        StoryConfidence::Low => format!("Only {} iterations - findings are preliminary", total_iterations),
        StoryConfidence::Insufficient => "Insufficient data for reliable analysis".to_string(),
    };

    SystemStory {
        narrative,
        primary_observation,
        supporting_observations: supporting,
        data_quality_note,
        confidence_level,
    }
}

fn calculate_system_health(
    metrics: &HashMap<String, ComprehensiveMetricAnalysis>,
    story: &SystemStory,
    total_iterations: usize,
) -> SystemHealthSummary {
    let mut total_score = 0.0;
    let mut critical_metrics = Vec::new();
    let mut warning_metrics = Vec::new();
    let mut healthy_metrics = Vec::new();

    for (name, analysis) in metrics {
        total_score += analysis.health_score.overall_score;

        match analysis.health_score.status {
            HealthStatus::Critical => {
                critical_metrics.push(name.clone());
            }
            HealthStatus::Poor => {
                warning_metrics.push(name.clone());
            }
            HealthStatus::Fair => {
                warning_metrics.push(name.clone());
            }
            HealthStatus::Good | HealthStatus::Excellent => {
                healthy_metrics.push(name.clone());
            }
        }
    }

    let overall_score = if !metrics.is_empty() {
        total_score / metrics.len() as f64
    } else {
        100.0
    };

    let status = classify_health_status(overall_score);

    // Generate holistic top concerns (max 5, deduplicated, prioritized)
    let top_concerns = generate_holistic_concerns(metrics, story, total_iterations);

    SystemHealthSummary {
        overall_score,
        status,
        critical_metrics,
        warning_metrics,
        healthy_metrics,
        top_concerns,
    }
}

fn generate_holistic_concerns(
    metrics: &HashMap<String, ComprehensiveMetricAnalysis>,
    _story: &SystemStory,
    total_iterations: usize,
) -> Vec<TopConcern> {
    let mut concerns: Vec<TopConcern> = Vec::new();

    // Not enough data - single concern
    if total_iterations < MIN_ITERATIONS_FOR_TREND {
        concerns.push(TopConcern {
            severity: ConcernSeverity::Low,
            title: "Limited Data".to_string(),
            description: format!(
                "Only {} iteration(s) collected. Recommend {} more for reliable analysis.",
                total_iterations, MIN_ITERATIONS_FOR_TREND - total_iterations
            ),
            affected_metrics: vec!["all".to_string()],
            recommended_action: "Continue monitoring to gather more data".to_string(),
            indicator: "ℹ️".to_string(),
        });
        return concerns;
    }

    // Group metrics by concern type for holistic view
    let mut critical_health_metrics: Vec<&str> = Vec::new();
    let mut growing_bad_counters: Vec<(&str, f64)> = Vec::new();
    let mut high_anomaly_metrics: Vec<(&str, usize)> = Vec::new();
    let mut threshold_breach_metrics: Vec<(&str, f64)> = Vec::new();

    for (name, analysis) in metrics {
        // Critical health
        if analysis.health_score.status == HealthStatus::Critical {
            critical_health_metrics.push(name);
        }

        // Growing bad counters
        let is_bad_counter = name.to_lowercase().contains("inconsist") 
            || name.to_lowercase().contains("drop")
            || name.to_lowercase().contains("backlog")
            || name.to_lowercase().contains("discard");
        
        if is_bad_counter 
           && analysis.trend_analysis.trend_direction == TrendDirection::Increasing
           && matches!(analysis.trend_analysis.trend_strength, TrendStrength::Strong | TrendStrength::VeryStrong) {
            growing_bad_counters.push((name, analysis.trend_analysis.linear.slope));
        }

        // High anomaly counts
        let critical_anomalies = analysis.anomaly_detection.anomalies.iter()
            .filter(|a| matches!(a.severity, AnomalySeverity::Critical | AnomalySeverity::High))
            .count();
        if critical_anomalies >= 2 {
            high_anomaly_metrics.push((name, critical_anomalies));
        }

        // Threshold breaches
        let thresholds = get_metric_thresholds(name);
        if let Some(critical) = thresholds.critical {
            if analysis.statistics.max >= critical {
                threshold_breach_metrics.push((name, analysis.statistics.max));
            }
        }
    }

    // Generate concerns in priority order

    // 1. Critical health metrics (combine into one concern)
    if !critical_health_metrics.is_empty() {
        concerns.push(TopConcern {
            severity: ConcernSeverity::Critical,
            title: "Critical System Health".to_string(),
            description: format!(
                "{} metric(s) in critical state: {}",
                critical_health_metrics.len(),
                critical_health_metrics.join(", ")
            ),
            affected_metrics: critical_health_metrics.iter().map(|s| s.to_string()).collect(),
            recommended_action: "Immediate investigation required".to_string(),
            indicator: "🔴".to_string(),
        });
    }

    // 2. Growing bad counters (combine into one concern)
    if !growing_bad_counters.is_empty() {
        let names: Vec<&str> = growing_bad_counters.iter().map(|(n, _)| *n).collect();
        concerns.push(TopConcern {
            severity: ConcernSeverity::High,
            title: "Growing Error Counters".to_string(),
            description: format!(
                "Consistent growth detected in {} error/stress counter(s): {}",
                growing_bad_counters.len(),
                names.join(", ")
            ),
            affected_metrics: names.iter().map(|s| s.to_string()).collect(),
            recommended_action: "Monitor trend and investigate if continues".to_string(),
            indicator: "📈".to_string(),
        });
    }

    // 3. Threshold breaches (combine into one concern)
    if !threshold_breach_metrics.is_empty() {
        let names: Vec<&str> = threshold_breach_metrics.iter().map(|(n, _)| *n).collect();
        concerns.push(TopConcern {
            severity: ConcernSeverity::High,
            title: "Threshold Breaches".to_string(),
            description: format!(
                "{} metric(s) exceeded critical thresholds: {}",
                threshold_breach_metrics.len(),
                names.join(", ")
            ),
            affected_metrics: names.iter().map(|s| s.to_string()).collect(),
            recommended_action: "Review threshold configurations and current values".to_string(),
            indicator: "⚠️".to_string(),
        });
    }

    // 4. High anomaly activity (combine into one concern)
    if !high_anomaly_metrics.is_empty() {
        let names: Vec<&str> = high_anomaly_metrics.iter().map(|(n, _)| *n).collect();
        let total_anomalies: usize = high_anomaly_metrics.iter().map(|(_, c)| c).sum();
        concerns.push(TopConcern {
            severity: ConcernSeverity::Medium,
            title: "Anomalous Behavior Detected".to_string(),
            description: format!(
                "{} significant anomalies across {} metric(s): {}",
                total_anomalies,
                high_anomaly_metrics.len(),
                names.join(", ")
            ),
            affected_metrics: names.iter().map(|s| s.to_string()).collect(),
            recommended_action: "Review anomaly timestamps and correlate with events".to_string(),
            indicator: "〰️".to_string(),
        });
    }

    // Sort by severity and limit to MAX_TOP_CONCERNS
    concerns.sort_by(|a, b| b.severity.cmp(&a.severity));
    concerns.truncate(MAX_TOP_CONCERNS);

    // If no concerns, add an "all clear" note
    if concerns.is_empty() && total_iterations >= MIN_ITERATIONS_FOR_TREND {
        concerns.push(TopConcern {
            severity: ConcernSeverity::Low,
            title: "System Operating Normally".to_string(),
            description: format!(
                "No significant issues detected across {} metrics over {} iterations",
                metrics.len(), total_iterations
            ),
            affected_metrics: vec![],
            recommended_action: "Continue standard monitoring".to_string(),
            indicator: "✅".to_string(),
        });
    }

    concerns
}

fn generate_executive_summary(
    _metrics: &HashMap<String, ComprehensiveMetricAnalysis>,
    health: &SystemHealthSummary,
    correlations: &CorrelationAnalysis,
    story: &SystemStory,
) -> ExecutiveSummary {
    let headline = match health.status {
        HealthStatus::Critical => "🔴 CRITICAL: System requires immediate attention".to_string(),
        HealthStatus::Poor => "🟠 WARNING: System showing concerning behavior".to_string(),
        HealthStatus::Fair => "🟡 NOTICE: System showing some anomalies".to_string(),
        HealthStatus::Good => "🟢 NORMAL: System operating within parameters".to_string(),
        HealthStatus::Excellent => "🟢 OPTIMAL: System health excellent".to_string(),
    };

    let mut key_findings = Vec::new();
    
    // Add primary observation from story
    key_findings.push(story.primary_observation.clone());

    // Add health score summary
    key_findings.push(format!(
        "Overall health score: {:.0}/100 ({:?})",
        health.overall_score, health.status
    ));

    // Add metric counts
    key_findings.push(format!(
        "Metrics: {} critical, {} warning, {} healthy",
        health.critical_metrics.len(),
        health.warning_metrics.len(),
        health.healthy_metrics.len()
    ));

    // Add significant correlations if any
    if !correlations.significant_relationships.is_empty() {
        key_findings.push(format!(
            "{} significant metric correlations found",
            correlations.significant_relationships.len()
        ));
    }

    // Immediate actions from top concerns
    let mut immediate_actions: Vec<String> = health.top_concerns.iter()
        .filter(|c| matches!(c.severity, ConcernSeverity::Critical | ConcernSeverity::High))
        .map(|c| c.recommended_action.clone())
        .collect();
    immediate_actions.truncate(3);

    // Monitoring recommendations
    let mut monitoring_recommendations = Vec::new();
    
    if !health.warning_metrics.is_empty() {
        monitoring_recommendations.push(format!(
            "Continue close monitoring of: {}",
            health.warning_metrics.iter().take(3).cloned().collect::<Vec<_>>().join(", ")
        ));
    }
    
    monitoring_recommendations.push(story.data_quality_note.clone());

    if monitoring_recommendations.is_empty() {
        monitoring_recommendations.push("Continue standard monitoring schedule".to_string());
    }

    ExecutiveSummary {
        headline,
        key_findings,
        immediate_actions,
        monitoring_recommendations,
    }
}

fn assess_tac_readiness(
    metrics: &HashMap<String, ComprehensiveMetricAnalysis>,
    health: &SystemHealthSummary,
    total_iterations: usize,
) -> TacReadinessAssessment {
    // Not enough data for TAC escalation
    if total_iterations < MIN_ITERATIONS_FOR_TREND {
        return TacReadinessAssessment {
            escalation_recommended: false,
            urgency: EscalationUrgency::None,
            relevant_metrics: vec![],
            supporting_evidence: vec![
                format!("Only {} iteration(s) - need more data for escalation decision", total_iterations)
            ],
            recommended_data_collection: vec![
                "Continue monitoring loop to gather more data".to_string(),
            ],
        };
    }

    let mut escalation_recommended = false;
    let mut urgency = EscalationUrgency::None;
    let mut relevant_metrics = Vec::new();
    let mut supporting_evidence = Vec::new();
    let mut recommended_data_collection = Vec::new();

    // Check pkt_inconsist specifically
    if let Some(analysis) = metrics.get("pkt_inconsist") {
        if analysis.trend_analysis.trend_direction == TrendDirection::Increasing &&
           matches!(analysis.trend_analysis.trend_strength, TrendStrength::Strong | TrendStrength::VeryStrong) &&
           analysis.trend_analysis.linear.r_squared > 0.7 {
            escalation_recommended = true;
            urgency = EscalationUrgency::Urgent;
            relevant_metrics.push("pkt_inconsist".to_string());
            supporting_evidence.push(format!(
                "pkt_inconsist growing at {:.2}/iteration with R²={:.3}",
                analysis.trend_analysis.linear.slope,
                analysis.trend_analysis.linear.r_squared
            ));
            recommended_data_collection.push("tech_support file".to_string());
            recommended_data_collection.push("show counter global filter delta yes".to_string());
        }
    }

    // Check for critical status metrics
    if health.critical_metrics.len() >= 2 {
        escalation_recommended = true;
        if urgency == EscalationUrgency::None {
            urgency = EscalationUrgency::Urgent;
        }
        relevant_metrics.extend(health.critical_metrics.clone());
        supporting_evidence.push(format!(
            "{} metrics in critical state: {}",
            health.critical_metrics.len(),
            health.critical_metrics.join(", ")
        ));
    }

    // Remove duplicates
    relevant_metrics.sort();
    relevant_metrics.dedup();

    // Standard data collection recommendations
    if escalation_recommended {
        recommended_data_collection.push("show running resource-monitor".to_string());
        recommended_data_collection.push("show session packet-buffer-protection".to_string());
        recommended_data_collection.push("debug dataplane pow performance all".to_string());
    }

    TacReadinessAssessment {
        escalation_recommended,
        urgency,
        relevant_metrics,
        supporting_evidence,
        recommended_data_collection,
    }
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// ANALYSIS NOTES GENERATION (from Additions.txt)
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

fn generate_analysis_notes(
    _metrics: &HashMap<String, ComprehensiveMetricAnalysis>,
    _total_iterations: usize,
) -> AnalysisNotes {
    let mut baseline_observations = Vec::new();
    let mut loop_observations = Vec::new();
    let mut critical_insights = Vec::new();

    // BASELINE OBSERVATIONS - Category 1: Interface & Hardware State
    baseline_observations.push(BaselineObservation {
        category: "Interface & Hardware State".to_string(),
        command_name: "show interface all / show interface hardware".to_string(),
        expected_values: vec![
            "Expected RX/TX queue depths".to_string(),
            "Normal link speeds and duplex".to_string(),
            "Any pre-existing errors or drops".to_string(),
        ],
        why_baseline: "Microbursts don't show in averages. You need a 'normal queue' reference.".to_string(),
    });

    // BASELINE OBSERVATIONS - Category 2: Dataplane & Session Distribution
    baseline_observations.push(BaselineObservation {
        category: "Dataplane & Session Distribution".to_string(),
        command_name: "show session distribution / show running resource-monitor dataplane last 60".to_string(),
        expected_values: vec![
            "Normal DP core utilization".to_string(),
            "Even vs uneven session hashing".to_string(),
            "Baseline packet processing balance".to_string(),
        ],
        why_baseline: "Later imbalance only matters if you know what 'balanced' looks like.".to_string(),
    });

    // BASELINE OBSERVATIONS - Category 3: NAT & Translation Characteristics
    baseline_observations.push(BaselineObservation {
        category: "NAT & Translation Characteristics".to_string(),
        command_name: "show session all filter nat-rule / show counter global filter delta yes | match -i nat".to_string(),
        expected_values: vec![
            "Which NAT rules are hottest".to_string(),
            "Typical NAT session lifetime".to_string(),
            "Normal NAT counter growth rate".to_string(),
        ],
        why_baseline: "NAT churn is relative - spikes only matter vs normal.".to_string(),
    });

    // BASELINE OBSERVATIONS - Category 4: App-ID / Decryption Cost Profile
    baseline_observations.push(BaselineObservation {
        category: "App-ID / Decryption Cost Profile".to_string(),
        command_name: "show running resource-monitor application last 60 / show session packet-buffer-protection".to_string(),
        expected_values: vec![
            "Normal App-ID processing cost".to_string(),
            "Whether decrypt-heavy apps are present".to_string(),
            "Baseline packet lifetime characteristics".to_string(),
        ],
        why_baseline: "Inspection-induced PBP looks like 'mystery pressure' without this.".to_string(),
    });

    // BASELINE OBSERVATIONS - Category 5: HA & Sync Health
    baseline_observations.push(BaselineObservation {
        category: "HA & Sync Health".to_string(),
        command_name: "show high-availability all / show session sync statistics".to_string(),
        expected_values: vec![
            "Normal sync latency".to_string(),
            "Typical session replication rate".to_string(),
            "Baseline cleanup behavior".to_string(),
        ],
        why_baseline: "HA degradation is subtle and cumulative.".to_string(),
    });

    // BASELINE OBSERVATIONS - Category 6: Platform & Environmental Health
    baseline_observations.push(BaselineObservation {
        category: "Platform & Environmental Health".to_string(),
        command_name: "show system environmentals / show system state filter sw.mprelay".to_string(),
        expected_values: vec![
            "Normal temperature ranges".to_string(),
            "Fan and power state".to_string(),
            "No throttling or retry patterns".to_string(),
        ],
        why_baseline: "Thermal throttling increases packet lifetime without obvious alarms.".to_string(),
    });

    // LOOP OBSERVATIONS - Category 7: Interface Queue Pressure
    loop_observations.push(LoopObservation {
        category: "Interface Queue Pressure".to_string(),
        command_name: "show interface hardware".to_string(),
        what_to_analyze: vec![
            "RX/TX queue growth over time".to_string(),
            "Queues that stop draining".to_string(),
            "Correlation to ingress backlog rise".to_string(),
        ],
        root_cause_signal: "Microburst / interface saturation preceding PBP.".to_string(),
    });

    // LOOP OBSERVATIONS - Category 8: Dataplane Core Imbalance
    loop_observations.push(LoopObservation {
        category: "Dataplane Core Imbalance".to_string(),
        command_name: "show running resource-monitor dataplane last 60 / show session distribution".to_string(),
        what_to_analyze: vec![
            "One DP core saturating while others idle".to_string(),
            "Increasing skew over time".to_string(),
        ],
        root_cause_signal: "Hash imbalance → localized descriptor exhaustion.".to_string(),
    });

    // LOOP OBSERVATIONS - Category 9: NAT Churn Acceleration
    loop_observations.push(LoopObservation {
        category: "NAT Churn Acceleration".to_string(),
        command_name: "show counter global filter delta yes | match -i nat / show session info".to_string(),
        what_to_analyze: vec![
            "NAT counters rising faster than sessions".to_string(),
            "High create/destroy ratio".to_string(),
        ],
        root_cause_signal: "Translation churn consuming descriptors, not traffic volume.".to_string(),
    });

    // LOOP OBSERVATIONS - Category 10: App-ID / Inspection Backpressure
    loop_observations.push(LoopObservation {
        category: "App-ID / Inspection Backpressure".to_string(),
        command_name: "show running resource-monitor application last 60 / show session packet-buffer-protection".to_string(),
        what_to_analyze: vec![
            "App processing time increasing".to_string(),
            "Descriptor growth without ingress spikes".to_string(),
        ],
        root_cause_signal: "Inspection-induced packet retention.".to_string(),
    });

    // LOOP OBSERVATIONS - Category 11: HA Sync Degradation
    loop_observations.push(LoopObservation {
        category: "HA Sync Degradation".to_string(),
        command_name: "show session sync statistics".to_string(),
        what_to_analyze: vec![
            "Sync lag increasing".to_string(),
            "Cleanup slowing".to_string(),
            "Session lifetime extending".to_string(),
        ],
        root_cause_signal: "State handling degradation amplifying PBP.".to_string(),
    });

    // LOOP OBSERVATIONS - Category 12: Management & Job Contention
    loop_observations.push(LoopObservation {
        category: "Management & Job Contention".to_string(),
        command_name: "show jobs all / show management-plane status".to_string(),
        what_to_analyze: vec![
            "Commits, installs, log maintenance overlapping event".to_string(),
            "Mgmt stalls preceding logging pressure".to_string(),
        ],
        root_cause_signal: "Control-plane contention causing dataplane backpressure.".to_string(),
    });

    // CRITICAL INSIGHTS from Additions.txt methodology
    critical_insights.push("After collection, do not ask 'what looks high?' Ask instead: 'What changed first?'".to_string());
    critical_insights.push("Correct root cause always follows this order: Subsystem metric deviates from baseline → That subsystem stops draining → Descriptor usage climbs → PBP triggers → Traffic impact occurs".to_string());
    critical_insights.push("If PBP is the first thing you notice, you're already late.".to_string());

    AnalysisNotes {
        baseline_observations,
        loop_observations,
        critical_insights,
    }
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// ROOT CAUSE SIGNAL DETECTION
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

fn detect_root_cause_signals(
    metrics: &HashMap<String, ComprehensiveMetricAnalysis>,
    _correlations: &CorrelationAnalysis,
    _total_iterations: usize,
) -> Vec<RootCauseSignal> {
    let mut signals = Vec::new();

    // Detect Ingress Burst Saturation
    if let Some(interface_metrics) = metrics.get("interface_queue_depth") {
        if interface_metrics.trend_analysis.trend_direction == TrendDirection::Increasing &&
           interface_metrics.statistics.max > interface_metrics.statistics.mean * 2.0 {
            signals.push(RootCauseSignal {
                signal_type: RootCauseType::IngressBurstSaturation,
                description: "Interface queue depth showing significant growth, indicating microburst/interface saturation preceding PBP".to_string(),
                detected_at_iteration: find_first_deviation(interface_metrics),
                severity: SignalSeverity::High,
                related_metrics: vec!["interface_queue_depth".to_string(), "ingress_backlog".to_string()],
                evidence: vec![
                    format!("Max queue depth: {:.2}, Mean: {:.2}", interface_metrics.statistics.max, interface_metrics.statistics.mean),
                    format!("Trend: {:?}", interface_metrics.trend_analysis.trend_direction),
                ],
            });
        }
    }

    // Detect NAT Churn
    if let Some(nat_metrics) = metrics.get("nat_counters") {
        if nat_metrics.trend_analysis.trend_direction == TrendDirection::Increasing &&
           nat_metrics.trend_analysis.linear.slope > 0.0 {
            if let Some(session_metrics) = metrics.get("session_count") {
                let nat_growth_rate = nat_metrics.trend_analysis.linear.slope;
                let session_growth_rate = session_metrics.trend_analysis.linear.slope;
                if nat_growth_rate > session_growth_rate * 1.5 {
                    signals.push(RootCauseSignal {
                        signal_type: RootCauseType::DescriptorStarvationNatChurn,
                        description: "NAT counters rising faster than sessions, indicating translation churn consuming descriptors".to_string(),
                        detected_at_iteration: find_first_deviation(nat_metrics),
                        severity: SignalSeverity::Critical,
                        related_metrics: vec!["nat_counters".to_string(), "session_count".to_string()],
                        evidence: vec![
                            format!("NAT growth rate: {:.2}/iter", nat_growth_rate),
                            format!("Session growth rate: {:.2}/iter", session_growth_rate),
                        ],
                    });
                }
            }
        }
    }

    // Detect DP Core Imbalance
    if let Some(dp_metrics) = metrics.get("dataplane_core_util") {
        if dp_metrics.statistics.std_dev > dp_metrics.statistics.mean * 0.3 {
            signals.push(RootCauseSignal {
                signal_type: RootCauseType::DPCoreHashImbalance,
                description: "Dataplane core utilization showing high variance, indicating hash imbalance".to_string(),
                detected_at_iteration: find_first_deviation(dp_metrics),
                severity: SignalSeverity::High,
                related_metrics: vec!["dataplane_core_util".to_string(), "session_distribution".to_string()],
                evidence: vec![
                    format!("StdDev: {:.2}, Mean: {:.2}", dp_metrics.statistics.std_dev, dp_metrics.statistics.mean),
                ],
            });
        }
    }

    // Detect Inspection-Induced Packet Retention
    if let Some(app_metrics) = metrics.get("app_processing_time") {
        if app_metrics.trend_analysis.trend_direction == TrendDirection::Increasing {
            if let Some(pbp_metrics) = metrics.get("pbp_sessions") {
                if pbp_metrics.trend_analysis.trend_direction == TrendDirection::Increasing &&
                   app_metrics.trend_analysis.linear.slope > 0.0 {
                    signals.push(RootCauseSignal {
                        signal_type: RootCauseType::InspectionInducedPacketRetention,
                        description: "App processing time increasing with PBP activation, indicating inspection-induced packet retention".to_string(),
                        detected_at_iteration: find_first_deviation(app_metrics),
                        severity: SignalSeverity::High,
                        related_metrics: vec!["app_processing_time".to_string(), "pbp_sessions".to_string()],
                        evidence: vec![
                            format!("App processing trend: {:?}", app_metrics.trend_analysis.trend_direction),
                            format!("PBP sessions trend: {:?}", pbp_metrics.trend_analysis.trend_direction),
                        ],
                    });
                }
            }
        }
    }

    // Detect HA Sync Degradation
    if let Some(sync_metrics) = metrics.get("ha_sync_lag") {
        if sync_metrics.trend_analysis.trend_direction == TrendDirection::Increasing {
            signals.push(RootCauseSignal {
                signal_type: RootCauseType::HaSyncDegradation,
                description: "HA sync lag increasing, indicating state handling degradation".to_string(),
                detected_at_iteration: find_first_deviation(sync_metrics),
                severity: SignalSeverity::Medium,
                related_metrics: vec!["ha_sync_lag".to_string(), "session_lifetime".to_string()],
                evidence: vec![
                    format!("Sync lag trend: {:?}", sync_metrics.trend_analysis.trend_direction),
                ],
            });
        }
    }

    // Detect Management Plane Contention
    if let Some(mgmt_metrics) = metrics.get("management_cpu") {
        if mgmt_metrics.statistics.max > 80.0 {
            signals.push(RootCauseSignal {
                signal_type: RootCauseType::ManagementPlaneContention,
                description: "Management plane CPU utilization high, indicating control-plane contention".to_string(),
                detected_at_iteration: find_first_deviation(mgmt_metrics),
                severity: SignalSeverity::Medium,
                related_metrics: vec!["management_cpu".to_string(), "jobs_running".to_string()],
                evidence: vec![
                    format!("Max management CPU: {:.2}%", mgmt_metrics.statistics.max),
                ],
            });
        }
    }

    signals
}

fn find_first_deviation(metric: &ComprehensiveMetricAnalysis) -> Option<usize> {
    // Find first iteration where value deviates significantly from mean
    let mean = metric.statistics.mean;
    let threshold = mean * 1.2; // 20% deviation
    
    for (idx, value) in metric.raw_values.iter().enumerate() {
        if *value > threshold {
            return Some(idx + 1);
        }
    }
    None
}

// ═══════════════════════════════════════════════════════════════════════════════════════════════════
// AUTO-CLASSIFICATION LOGIC
// ═══════════════════════════════════════════════════════════════════════════════════════════════════

fn classify_incident(
    signals: &[RootCauseSignal],
    _metrics: &HashMap<String, ComprehensiveMetricAnalysis>,
    _total_iterations: usize,
) -> Option<IncidentClassification> {
    if signals.is_empty() {
        return Some(IncidentClassification {
            classification_type: IncidentType::NoClearRootCause,
            confidence: 0.5,
            reasoning: vec!["No clear root cause signals detected".to_string()],
            first_deviation_iteration: None,
        });
    }

    // Count signal types
    let mut signal_counts: std::collections::HashMap<&RootCauseType, usize> = std::collections::HashMap::new();
    for signal in signals {
        *signal_counts.entry(&signal.signal_type).or_insert(0) += 1;
    }

    // Find most common signal type
    let primary_signal = signal_counts.iter()
        .max_by_key(|(_, count)| **count)
        .map(|(signal_type, _)| *signal_type);

    if let Some(signal_type) = primary_signal {
        let classification_type = match signal_type {
            RootCauseType::IngressBurstSaturation => IncidentType::IngressBurstSaturation,
            RootCauseType::DescriptorStarvationNatChurn => IncidentType::DescriptorStarvationNatChurn,
            RootCauseType::InspectionInducedPacketRetention => IncidentType::InspectionInducedPacketRetention,
            RootCauseType::DPCoreHashImbalance => IncidentType::DPCoreHashImbalance,
            RootCauseType::LoggingBackpressureCascade => IncidentType::LoggingBackpressureCascade,
            RootCauseType::HaSyncDegradation => IncidentType::HaSyncDegradation,
            RootCauseType::ManagementPlaneContention => IncidentType::ManagementPlaneContention,
            RootCauseType::ThermalThrottling => IncidentType::ThermalThrottling,
            RootCauseType::Unknown => IncidentType::NoClearRootCause,
        };

        let confidence = if signal_counts.len() == 1 {
            0.9
        } else if signal_counts.len() == 2 {
            0.7
        } else {
            0.5
        };

        let mut reasoning = Vec::new();
        reasoning.push(format!("Primary signal type: {:?}", signal_type));
        if signal_counts.len() > 1 {
            reasoning.push(format!("Multiple signals detected: {} different types", signal_counts.len()));
        }

        let first_iteration = signals.iter()
            .filter_map(|s| s.detected_at_iteration)
            .min();

        Some(IncidentClassification {
            classification_type,
            confidence,
            reasoning,
            first_deviation_iteration: first_iteration,
        })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_enhanced_statistics() {
        let values = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0];
        let stats = calculate_enhanced_statistics(&values);
        
        assert!((stats.mean - 5.5).abs() < 0.001);
        assert!((stats.median - 5.5).abs() < 0.001);
        assert_eq!(stats.min, 1.0);
        assert_eq!(stats.max, 10.0);
    }

    #[test]
    fn test_small_sample_dampening() {
        // Small sample should have lower confidence
        assert!(sample_size_confidence_factor(2) < sample_size_confidence_factor(10));
    }

    #[test]
    fn test_holistic_concerns_limit() {
        // Ensure we never exceed MAX_TOP_CONCERNS
        let mut metrics: HashMap<String, (Vec<f64>, String, Option<Vec<String>>)> = HashMap::new();
        
        // Create many metrics with problems
        for i in 0..20 {
            metrics.insert(
                format!("metric_{}", i),
                (vec![100.0, 200.0, 300.0, 400.0, 500.0], "%".to_string(), None)
            );
        }
        
        let result = analyze_system(metrics, 5);
        
        assert!(result.system_health.top_concerns.len() <= MAX_TOP_CONCERNS);
    }

    #[test]
    fn test_insufficient_data_handling() {
        let mut metrics: HashMap<String, (Vec<f64>, String, Option<Vec<String>>)> = HashMap::new();
        metrics.insert("test".to_string(), (vec![1.0, 2.0], "%".to_string(), None));
        
        let result = analyze_system(metrics, 2);
        
        // Should recognize insufficient data
        assert!(matches!(result.system_story.confidence_level, StoryConfidence::Insufficient | StoryConfidence::Low));
    }
}
