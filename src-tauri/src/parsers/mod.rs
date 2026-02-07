//! Output parsers for PAN-OS command output

mod traits;
mod table;
mod keyvalue;
mod counter;

pub use traits::*;
pub use table::*;
pub use keyvalue::*;
pub use counter::*;

use serde::{Deserialize, Serialize};

/// Parsed output types
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum ParsedOutput {
    KeyValue(KeyValueData),
    Table(TableData),
    Counters(CounterData),
    SystemInfo(SystemInfoData),
    Raw(String),
}

/// System information data
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SystemInfoData {
    pub hostname: Option<String>,
    pub version: Option<String>,
    pub uptime: Option<String>,
    pub serial: Option<String>,
    pub model: Option<String>,
    pub family: Option<String>,
    pub ip_address: Option<String>,
}

impl SystemInfoData {
    /// Parse from "show system info" output
    pub fn parse(output: &str) -> Self {
        let kv = KeyValueParser::default().parse(output);
        Self {
            hostname: kv.get("hostname").cloned(),
            version: kv.get("sw-version").cloned(),
            uptime: kv.get("uptime").cloned(),
            serial: kv.get("serial").cloned(),
            model: kv.get("model").cloned(),
            family: kv.get("family").cloned(),
            ip_address: kv.get("ip-address").cloned(),
        }
    }
}

/// Auto-detect and parse output
pub fn auto_parse(command: &str, output: &str) -> ParsedOutput {
    // Determine parser based on command
    if command.contains("counter") {
        match CounterParser::default().parse(output) {
            Ok(data) => ParsedOutput::Counters(data),
            Err(_) => ParsedOutput::Raw(output.to_string()),
        }
    } else if command.contains("system info") {
        ParsedOutput::SystemInfo(SystemInfoData::parse(output))
    } else if output.contains("------") || output.contains("|") {
        // Likely a table
        match TableParser::default().parse(output) {
            Ok(data) if !data.rows.is_empty() => ParsedOutput::Table(data),
            _ => ParsedOutput::KeyValue(KeyValueData {
                pairs: KeyValueParser::default().parse(output)
            }),
        }
    } else {
        // Default to key-value
        ParsedOutput::KeyValue(KeyValueData {
            pairs: KeyValueParser::default().parse(output)
        })
    }
}
