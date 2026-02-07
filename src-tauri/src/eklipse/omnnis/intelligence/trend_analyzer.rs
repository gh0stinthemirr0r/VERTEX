//! OMNNIS Trend Analyzer
//!
//! Provides trend analysis using linear regression and exponential smoothing.

use crate::eklipse::omnnis::types::{TrendDirection, TimeSeriesPoint};

/// Trend analysis result
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TrendAnalysis {
    /// Trend direction
    pub direction: TrendDirection,
    /// Slope of the trend line
    pub slope: f64,
    /// Confidence score (0.0 - 1.0)
    pub confidence: f64,
    /// R-squared value
    pub r_squared: f64,
    /// Predicted next value
    pub predicted_next: f64,
    /// Estimated time to reach a threshold (in seconds)
    pub time_to_threshold: Option<u64>,
}

/// Trend Analyzer
///
/// Analyzes time series data to determine trends and make predictions.
pub struct TrendAnalyzer {
    /// Minimum data points required for analysis
    min_points: usize,
    /// EMA smoothing factor (alpha)
    ema_alpha: f64,
    /// Threshold for considering trend as stable
    stability_threshold: f64,
    /// Threshold for considering trend as volatile
    volatility_threshold: f64,
}

impl Default for TrendAnalyzer {
    fn default() -> Self {
        Self {
            min_points: 5,
            ema_alpha: 0.3,
            stability_threshold: 0.01,
            volatility_threshold: 0.5,
        }
    }
}

impl TrendAnalyzer {
    /// Create a new trend analyzer
    pub fn new(min_points: usize, ema_alpha: f64) -> Self {
        Self {
            min_points,
            ema_alpha,
            ..Default::default()
        }
    }

    /// Analyze trend from time series points
    pub fn analyze(&self, points: &[TimeSeriesPoint]) -> Option<TrendAnalysis> {
        if points.len() < self.min_points {
            return None;
        }

        let values: Vec<f64> = points.iter().map(|p| p.value).collect();

        // Calculate linear regression
        let (slope, intercept, r_squared) = self.linear_regression(&values);

        // Determine direction
        let direction = self.determine_direction(slope, r_squared, &values);

        // Calculate confidence based on R-squared and sample size
        let confidence = self.calculate_confidence(r_squared, values.len());

        // Predict next value
        let predicted_next = intercept + slope * values.len() as f64;

        Some(TrendAnalysis {
            direction,
            slope,
            confidence,
            r_squared,
            predicted_next,
            time_to_threshold: None,
        })
    }

    /// Analyze with threshold prediction
    pub fn analyze_with_threshold(
        &self,
        points: &[TimeSeriesPoint],
        threshold: f64,
    ) -> Option<TrendAnalysis> {
        let mut analysis = self.analyze(points)?;

        // Calculate time to threshold
        if analysis.slope != 0.0 {
            let current = points.last()?.value;
            let distance = threshold - current;

            // Only calculate if heading towards threshold
            if (distance > 0.0 && analysis.slope > 0.0) || (distance < 0.0 && analysis.slope < 0.0) {
                // Estimate based on average time between points
                let avg_interval = self.average_interval(points);
                let steps_to_threshold = distance / analysis.slope;
                let time_seconds = (steps_to_threshold.abs() * avg_interval) as u64;

                analysis.time_to_threshold = Some(time_seconds);
            }
        }

        Some(analysis)
    }

    /// Calculate linear regression
    fn linear_regression(&self, values: &[f64]) -> (f64, f64, f64) {
        let n = values.len() as f64;

        // X values are indices
        let sum_x: f64 = (0..values.len()).map(|i| i as f64).sum();
        let sum_y: f64 = values.iter().sum();
        let sum_xy: f64 = values.iter().enumerate().map(|(i, &y)| i as f64 * y).sum();
        let sum_x2: f64 = (0..values.len()).map(|i| (i as f64).powi(2)).sum();

        let slope = (n * sum_xy - sum_x * sum_y) / (n * sum_x2 - sum_x.powi(2));
        let intercept = (sum_y - slope * sum_x) / n;

        // Calculate R-squared
        let y_mean = sum_y / n;
        let ss_tot: f64 = values.iter().map(|&y| (y - y_mean).powi(2)).sum();
        let ss_res: f64 = values
            .iter()
            .enumerate()
            .map(|(i, &y)| {
                let y_pred = intercept + slope * i as f64;
                (y - y_pred).powi(2)
            })
            .sum();

        let r_squared = if ss_tot > 0.0 {
            1.0 - (ss_res / ss_tot)
        } else {
            0.0
        };

        (slope, intercept, r_squared.max(0.0))
    }

    /// Calculate Exponential Moving Average
    pub fn ema(&self, values: &[f64]) -> Vec<f64> {
        if values.is_empty() {
            return vec![];
        }

        let mut ema_values = vec![values[0]];

        for &value in &values[1..] {
            let prev_ema = ema_values.last().unwrap();
            let new_ema = self.ema_alpha * value + (1.0 - self.ema_alpha) * prev_ema;
            ema_values.push(new_ema);
        }

        ema_values
    }

    /// Determine trend direction
    fn determine_direction(&self, slope: f64, r_squared: f64, values: &[f64]) -> TrendDirection {
        // Check volatility first
        let volatility = self.calculate_volatility(values);
        if volatility > self.volatility_threshold {
            return TrendDirection::Volatile;
        }

        // Check if stable
        if slope.abs() < self.stability_threshold && r_squared > 0.8 {
            return TrendDirection::Stable;
        }

        // Determine direction based on slope
        if slope > self.stability_threshold {
            TrendDirection::Rising
        } else if slope < -self.stability_threshold {
            TrendDirection::Falling
        } else {
            TrendDirection::Stable
        }
    }

    /// Calculate volatility (coefficient of variation)
    fn calculate_volatility(&self, values: &[f64]) -> f64 {
        if values.is_empty() {
            return 0.0;
        }

        let mean: f64 = values.iter().sum::<f64>() / values.len() as f64;
        if mean == 0.0 {
            return 0.0;
        }

        let variance: f64 = values
            .iter()
            .map(|&v| (v - mean).powi(2))
            .sum::<f64>()
            / values.len() as f64;

        (variance.sqrt() / mean.abs()).abs()
    }

    /// Calculate confidence score
    fn calculate_confidence(&self, r_squared: f64, sample_size: usize) -> f64 {
        // Base confidence on R-squared
        let base_confidence = r_squared;

        // Adjust for sample size (more samples = higher confidence)
        let size_factor = (sample_size as f64 / (sample_size as f64 + 10.0)).min(1.0);

        (base_confidence * size_factor).clamp(0.0, 1.0)
    }

    /// Calculate average interval between points (in seconds)
    fn average_interval(&self, points: &[TimeSeriesPoint]) -> f64 {
        if points.len() < 2 {
            return 1.0;
        }

        let total_duration = (points.last().unwrap().timestamp - points.first().unwrap().timestamp)
            .num_seconds() as f64;

        total_duration / (points.len() - 1) as f64
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn make_points(values: &[f64]) -> Vec<TimeSeriesPoint> {
        values
            .iter()
            .enumerate()
            .map(|(i, &v)| TimeSeriesPoint {
                timestamp: Utc::now() + chrono::Duration::seconds(i as i64),
                value: v,
                predicted: false,
            })
            .collect()
    }

    #[test]
    fn test_rising_trend() {
        let analyzer = TrendAnalyzer::default();
        let points = make_points(&[10.0, 20.0, 30.0, 40.0, 50.0]);

        let result = analyzer.analyze(&points).unwrap();
        assert_eq!(result.direction, TrendDirection::Rising);
        assert!(result.slope > 0.0);
        assert!(result.r_squared > 0.9);
    }

    #[test]
    fn test_falling_trend() {
        let analyzer = TrendAnalyzer::default();
        let points = make_points(&[50.0, 40.0, 30.0, 20.0, 10.0]);

        let result = analyzer.analyze(&points).unwrap();
        assert_eq!(result.direction, TrendDirection::Falling);
        assert!(result.slope < 0.0);
    }

    #[test]
    fn test_stable_trend() {
        let analyzer = TrendAnalyzer::default();
        let points = make_points(&[50.0, 50.0, 50.0, 50.0, 50.0]);

        let result = analyzer.analyze(&points).unwrap();
        assert_eq!(result.direction, TrendDirection::Stable);
    }

    #[test]
    fn test_ema() {
        let analyzer = TrendAnalyzer::new(5, 0.5);
        let values = vec![10.0, 20.0, 30.0, 20.0, 10.0];
        let ema = analyzer.ema(&values);

        assert_eq!(ema.len(), 5);
        assert_eq!(ema[0], 10.0);
    }
}
