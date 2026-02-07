//! OMNNIS Command Parsers
//!
//! Parsers for PAN-OS XML API responses and CLI output.

pub mod system;
pub mod session;
pub mod counters;
pub mod ha;
pub mod network;

use crate::eklipse::omnnis::types::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Parser result containing extracted metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedMetrics {
    pub metrics: Vec<MetricSnapshot>,
    pub raw_values: HashMap<String, serde_json::Value>,
    pub parse_errors: Vec<String>,
}

impl ParsedMetrics {
    pub fn new() -> Self {
        Self {
            metrics: Vec::new(),
            raw_values: HashMap::new(),
            parse_errors: Vec::new(),
        }
    }

    pub fn add_metric(&mut self, metric: MetricSnapshot) {
        self.metrics.push(metric);
    }

    pub fn add_error(&mut self, error: String) {
        self.parse_errors.push(error);
    }
}

impl Default for ParsedMetrics {
    fn default() -> Self {
        Self::new()
    }
}

/// Parser type enum for routing to correct parser
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ParserType {
    SystemInfo,
    SystemResources,
    SessionInfo,
    SessionMeter,
    HaState,
    Interfaces,
    GlobalCounters,
    Routing,
    Vpn,
    GlobalProtect,
    Licenses,
    Generic,
}

/// Main parser dispatcher
pub fn parse_api_response(
    parser_type: &ParserType,
    xml_response: &str,
) -> ParsedMetrics {
    match parser_type {
        ParserType::SystemInfo => system::parse_system_info(xml_response),
        ParserType::SystemResources => system::parse_system_resources(xml_response),
        ParserType::SessionInfo => session::parse_session_info(xml_response),
        ParserType::SessionMeter => session::parse_session_meter(xml_response),
        ParserType::HaState => ha::parse_ha_state(xml_response),
        ParserType::Interfaces => network::parse_interfaces(xml_response),
        ParserType::GlobalCounters => counters::parse_global_counters(xml_response),
        ParserType::Routing => network::parse_routing(xml_response),
        ParserType::Vpn => network::parse_vpn(xml_response),
        ParserType::GlobalProtect => session::parse_globalprotect(xml_response),
        ParserType::Licenses => system::parse_licenses(xml_response),
        ParserType::Generic => parse_generic(xml_response),
    }
}

/// Generic parser for unknown response types
fn parse_generic(xml_response: &str) -> ParsedMetrics {
    let mut result = ParsedMetrics::new();

    // Just store the raw response
    result.raw_values.insert(
        "raw_xml".to_string(),
        serde_json::Value::String(xml_response.to_string()),
    );

    result
}

/// Extract text content from XML element
pub fn extract_xml_text(xml: &str, tag: &str) -> Option<String> {
    let open_tag = format!("<{}>", tag);
    let close_tag = format!("</{}>", tag);

    if let Some(start) = xml.find(&open_tag) {
        let content_start = start + open_tag.len();
        if let Some(end) = xml[content_start..].find(&close_tag) {
            let content = &xml[content_start..content_start + end];
            return Some(content.trim().to_string());
        }
    }
    None
}

/// Extract numeric value from XML
pub fn extract_xml_number(xml: &str, tag: &str) -> Option<f64> {
    extract_xml_text(xml, tag)
        .and_then(|s| s.parse::<f64>().ok())
}

/// Extract integer value from XML
pub fn extract_xml_int(xml: &str, tag: &str) -> Option<i64> {
    extract_xml_text(xml, tag)
        .and_then(|s| s.parse::<i64>().ok())
}

/// Extract boolean value from XML (yes/no, true/false, 1/0)
pub fn extract_xml_bool(xml: &str, tag: &str) -> Option<bool> {
    extract_xml_text(xml, tag).map(|s| {
        matches!(s.to_lowercase().as_str(), "yes" | "true" | "1" | "enabled")
    })
}

/// Parse percentage string like "45%" or "45.5%"
pub fn parse_percentage(s: &str) -> Option<f64> {
    s.trim_end_matches('%')
        .trim()
        .parse::<f64>()
        .ok()
}

/// Parse memory size like "2048 MB" or "4 GB"
pub fn parse_memory_size(s: &str) -> Option<u64> {
    let s = s.trim().to_uppercase();
    let parts: Vec<&str> = s.split_whitespace().collect();

    if parts.len() >= 1 {
        if let Ok(value) = parts[0].parse::<f64>() {
            let multiplier = if parts.len() > 1 {
                match parts[1] {
                    "KB" | "K" => 1024u64,
                    "MB" | "M" => 1024 * 1024,
                    "GB" | "G" => 1024 * 1024 * 1024,
                    "TB" | "T" => 1024 * 1024 * 1024 * 1024,
                    _ => 1,
                }
            } else {
                1
            };
            return Some((value * multiplier as f64) as u64);
        }
    }
    None
}
