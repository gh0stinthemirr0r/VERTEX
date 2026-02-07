//! OMNNIS Anomaly Detector
//!
//! Detects anomalies using Z-score and IQR methods.

use crate::eklipse::omnnis::types::TimeSeriesPoint;

/// Anomaly detection result
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct AnomalyResult {
    /// Whether an anomaly was detected
    pub is_anomaly: bool,
    /// The value that was analyzed
    pub value: f64,
    /// Z-score of the value
    pub z_score: f64,
    /// IQR score (distance from median in IQR units)
    pub iqr_score: f64,
    /// Anomaly score (0.0 - 1.0)
    pub anomaly_score: f64,
    /// Description of the anomaly
    pub description: String,
}

/// Anomaly Detector
///
/// Detects anomalies in time series data using statistical methods.
pub struct AnomalyDetector {
    /// Z-score threshold for anomaly detection
    z_threshold: f64,
    /// IQR multiplier for anomaly detection
    iqr_multiplier: f64,
    /// Minimum data points required
    min_points: usize,
}

impl Default for AnomalyDetector {
    fn default() -> Self {
        Self {
            z_threshold: 3.0,
            iqr_multiplier: 1.5,
            min_points: 10,
        }
    }
}

impl AnomalyDetector {
    /// Create a new anomaly detector
    pub fn new(z_threshold: f64, iqr_multiplier: f64) -> Self {
        Self {
            z_threshold,
            iqr_multiplier,
            min_points: 10,
        }
    }

    /// Detect if the latest value is an anomaly
    pub fn detect(&self, points: &[TimeSeriesPoint]) -> Option<AnomalyResult> {
        if points.len() < self.min_points {
            return None;
        }

        let values: Vec<f64> = points.iter().map(|p| p.value).collect();
        let latest = *values.last()?;

        // Calculate Z-score
        let z_score = self.calculate_z_score(&values, latest);

        // Calculate IQR score
        let iqr_score = self.calculate_iqr_score(&values, latest);

        // Determine if anomaly
        let z_anomaly = z_score.abs() > self.z_threshold;
        let iqr_anomaly = iqr_score.abs() > self.iqr_multiplier;
        let is_anomaly = z_anomaly || iqr_anomaly;

        // Calculate composite anomaly score
        let anomaly_score = self.calculate_anomaly_score(z_score, iqr_score);

        // Generate description
        let description = self.generate_description(latest, z_score, iqr_score, is_anomaly);

        Some(AnomalyResult {
            is_anomaly,
            value: latest,
            z_score,
            iqr_score,
            anomaly_score,
            description,
        })
    }

    /// Detect anomalies across all points
    pub fn detect_all(&self, points: &[TimeSeriesPoint]) -> Vec<AnomalyResult> {
        if points.len() < self.min_points {
            return vec![];
        }

        let values: Vec<f64> = points.iter().map(|p| p.value).collect();

        values
            .iter()
            .enumerate()
            .filter_map(|(i, &value)| {
                // Use a sliding window for context
                let window_start = i.saturating_sub(self.min_points);
                let window = &values[window_start..=i];

                if window.len() < self.min_points {
                    return None;
                }

                let z_score = self.calculate_z_score(window, value);
                let iqr_score = self.calculate_iqr_score(window, value);

                let z_anomaly = z_score.abs() > self.z_threshold;
                let iqr_anomaly = iqr_score.abs() > self.iqr_multiplier;
                let is_anomaly = z_anomaly || iqr_anomaly;

                if is_anomaly {
                    Some(AnomalyResult {
                        is_anomaly,
                        value,
                        z_score,
                        iqr_score,
                        anomaly_score: self.calculate_anomaly_score(z_score, iqr_score),
                        description: self.generate_description(value, z_score, iqr_score, true),
                    })
                } else {
                    None
                }
            })
            .collect()
    }

    /// Calculate Z-score for a value
    fn calculate_z_score(&self, values: &[f64], target: f64) -> f64 {
        let n = values.len() as f64;
        let mean: f64 = values.iter().sum::<f64>() / n;
        let variance: f64 = values.iter().map(|&v| (v - mean).powi(2)).sum::<f64>() / n;
        let std_dev = variance.sqrt();

        if std_dev == 0.0 {
            0.0
        } else {
            (target - mean) / std_dev
        }
    }

    /// Calculate IQR score for a value
    fn calculate_iqr_score(&self, values: &[f64], target: f64) -> f64 {
        let mut sorted = values.to_vec();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let n = sorted.len();
        let q1_idx = n / 4;
        let q3_idx = 3 * n / 4;
        let median_idx = n / 2;

        let q1 = sorted[q1_idx];
        let q3 = sorted[q3_idx];
        let median = sorted[median_idx];
        let iqr = q3 - q1;

        if iqr == 0.0 {
            0.0
        } else {
            (target - median) / iqr
        }
    }

    /// Calculate composite anomaly score
    fn calculate_anomaly_score(&self, z_score: f64, iqr_score: f64) -> f64 {
        // Normalize scores to 0-1 range
        let z_normalized = (z_score.abs() / self.z_threshold).min(1.0);
        let iqr_normalized = (iqr_score.abs() / (self.iqr_multiplier * 2.0)).min(1.0);

        // Weighted average
        ((z_normalized * 0.6) + (iqr_normalized * 0.4)).clamp(0.0, 1.0)
    }

    /// Generate description for anomaly
    fn generate_description(&self, value: f64, z_score: f64, iqr_score: f64, is_anomaly: bool) -> String {
        if !is_anomaly {
            return format!("Value {:.2} is within normal range", value);
        }

        let direction = if z_score > 0.0 { "above" } else { "below" };
        let severity = if z_score.abs() > 4.0 {
            "extremely"
        } else if z_score.abs() > 3.0 {
            "significantly"
        } else {
            "moderately"
        };

        format!(
            "Value {:.2} is {} {} normal (Z={:.2}, IQR={:.2})",
            value, severity, direction, z_score, iqr_score
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn make_points(values: &[f64]) -> Vec<TimeSeriesPoint> {
        values
            .iter()
            .map(|&v| TimeSeriesPoint {
                timestamp: Utc::now(),
                value: v,
                predicted: false,
            })
            .collect()
    }

    #[test]
    fn test_normal_value() {
        let detector = AnomalyDetector::default();
        let mut values: Vec<f64> = (0..20).map(|i| 50.0 + (i as f64 * 0.1)).collect();
        values.push(50.5); // Normal value

        let points = make_points(&values);
        let result = detector.detect(&points).unwrap();

        assert!(!result.is_anomaly);
    }

    #[test]
    fn test_anomaly_high() {
        let detector = AnomalyDetector::default();
        let mut values: Vec<f64> = (0..20).map(|_| 50.0).collect();
        values.push(100.0); // Anomaly - way above normal

        let points = make_points(&values);
        let result = detector.detect(&points).unwrap();

        assert!(result.is_anomaly);
        assert!(result.z_score > 3.0);
    }

    #[test]
    fn test_anomaly_low() {
        let detector = AnomalyDetector::default();
        let mut values: Vec<f64> = (0..20).map(|_| 50.0).collect();
        values.push(0.0); // Anomaly - way below normal

        let points = make_points(&values);
        let result = detector.detect(&points).unwrap();

        assert!(result.is_anomaly);
        assert!(result.z_score < -3.0);
    }
}
