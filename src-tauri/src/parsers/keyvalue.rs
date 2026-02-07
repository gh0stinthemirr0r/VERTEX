//! Key-value output parser

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Key-value data
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct KeyValueData {
    pub pairs: HashMap<String, String>,
}

impl KeyValueData {
    /// Get a value
    pub fn get(&self, key: &str) -> Option<&String> {
        self.pairs.get(key)
    }

    /// Check if a key exists
    pub fn contains(&self, key: &str) -> bool {
        self.pairs.contains_key(key)
    }
}

/// Key-value parser for PAN-OS output
#[derive(Default)]
pub struct KeyValueParser {
    separator: String,
}

impl KeyValueParser {
    /// Create with custom separator
    pub fn with_separator(separator: impl Into<String>) -> Self {
        Self { separator: separator.into() }
    }

    /// Parse output to HashMap
    pub fn parse(&self, output: &str) -> HashMap<String, String> {
        let sep = if self.separator.is_empty() { ":" } else { &self.separator };
        let mut result = HashMap::new();

        for line in output.lines() {
            let line = line.trim();
            if let Some(pos) = line.find(sep) {
                let key = line[..pos].trim().to_lowercase().replace(' ', "-");
                let value = line[pos + sep.len()..].trim().to_string();
                if !key.is_empty() && !value.is_empty() {
                    result.insert(key, value);
                }
            }
        }

        result
    }
}
