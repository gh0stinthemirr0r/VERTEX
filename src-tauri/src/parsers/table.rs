//! Table output parser

use serde::{Deserialize, Serialize};
use crate::error::Result;
use super::traits::OutputParser;

/// Parsed table data
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TableData {
    pub headers: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

impl TableData {
    /// Get a cell value by row and column name
    pub fn get(&self, row: usize, column: &str) -> Option<&String> {
        let col_idx = self.headers.iter().position(|h| h == column)?;
        self.rows.get(row)?.get(col_idx)
    }

    /// Get number of rows
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// Table parser
#[derive(Default)]
pub struct TableParser {
    separator: Option<char>,
}

impl TableParser {
    /// Create a new table parser with custom separator
    pub fn with_separator(separator: char) -> Self {
        Self { separator: Some(separator) }
    }
}

impl OutputParser for TableParser {
    type Output = TableData;

    fn parse(&self, output: &str) -> Result<TableData> {
        let separator = self.separator.unwrap_or(' ');
        let mut lines: Vec<&str> = output.lines()
            .map(|l| l.trim())
            .filter(|l| !l.is_empty() && !l.starts_with('-'))
            .collect();

        if lines.is_empty() {
            return Ok(TableData::default());
        }

        // First non-separator line is headers
        let header_line = lines.remove(0);
        let headers: Vec<String> = if separator == ' ' {
            // Split on multiple spaces for space-separated tables
            header_line.split_whitespace()
                .map(|s| s.to_string())
                .collect()
        } else {
            header_line.split(separator)
                .map(|s| s.trim().to_string())
                .collect()
        };

        // Parse rows
        let rows: Vec<Vec<String>> = lines.iter()
            .filter(|l| !l.starts_with('-') && !l.is_empty())
            .map(|line| {
                if separator == ' ' {
                    line.split_whitespace()
                        .map(|s| s.to_string())
                        .collect()
                } else {
                    line.split(separator)
                        .map(|s| s.trim().to_string())
                        .collect()
                }
            })
            .collect();

        Ok(TableData { headers, rows })
    }

    fn name(&self) -> &str {
        "TableParser"
    }
}
