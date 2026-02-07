//! Counter output parser for "show counter global" and similar

use serde::{Deserialize, Serialize};
use regex::Regex;
use crate::error::{Error, Result};
use super::traits::OutputParser;

/// A single counter
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Counter {
    pub name: String,
    pub value: i64,
    pub rate: Option<f64>,
    pub category: String,
    pub severity_indicator: Option<String>,
    pub aspect: Option<String>,
    pub description: Option<String>,
}

/// Counter data
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CounterData {
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub counters: Vec<Counter>,
    pub delta_mode: bool,
}

impl CounterData {
    /// Get a counter by name
    pub fn get(&self, name: &str) -> Option<&Counter> {
        self.counters.iter().find(|c| c.name == name)
    }

    /// Get counters by category
    pub fn by_category(&self, category: &str) -> Vec<&Counter> {
        self.counters.iter()
            .filter(|c| c.category == category)
            .collect()
    }

    /// Get counters with non-zero values
    pub fn non_zero(&self) -> Vec<&Counter> {
        self.counters.iter()
            .filter(|c| c.value != 0)
            .collect()
    }
}

/// Counter parser
#[derive(Default)]
pub struct CounterParser;

impl OutputParser for CounterParser {
    type Output = CounterData;

    fn parse(&self, output: &str) -> Result<CounterData> {
        let mut counters = Vec::new();

        // Pattern: name value rate severity aspect category desc
        // Example: pkt_drop 100 10/s drop flow pktproc Packets dropped
        let re = Regex::new(
            r"^\s*(\S+)\s+(\d+)\s+(\d+(?:\.\d+)?(?:/s)?)\s+(\w+)\s+(\w+)\s+(\w+)\s+(.*)$"
        ).map_err(|e| Error::parse(e.to_string()))?;

        // Simpler pattern for basic counters
        let simple_re = Regex::new(
            r"^\s*(\S+)\s+(\d+)\s*(.*)$"
        ).map_err(|e| Error::parse(e.to_string()))?;

        for line in output.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('-') || line.starts_with("Global") {
                continue;
            }

            if let Some(caps) = re.captures(line) {
                let rate_str = caps.get(3).map(|m| m.as_str()).unwrap_or("0");
                let rate: f64 = rate_str.trim_end_matches("/s").parse().unwrap_or(0.0);

                counters.push(Counter {
                    name: caps[1].to_string(),
                    value: caps[2].parse().unwrap_or(0),
                    rate: Some(rate),
                    category: caps[6].to_string(),
                    severity_indicator: Some(caps[4].to_string()),
                    aspect: Some(caps[5].to_string()),
                    description: Some(caps[7].to_string()),
                });
            } else if let Some(caps) = simple_re.captures(line) {
                counters.push(Counter {
                    name: caps[1].to_string(),
                    value: caps[2].parse().unwrap_or(0),
                    rate: None,
                    category: "general".to_string(),
                    severity_indicator: None,
                    aspect: None,
                    description: caps.get(3).map(|m| m.as_str().to_string()),
                });
            }
        }

        Ok(CounterData {
            timestamp: chrono::Utc::now(),
            counters,
            delta_mode: false,
        })
    }

    fn name(&self) -> &str {
        "CounterParser"
    }
}
