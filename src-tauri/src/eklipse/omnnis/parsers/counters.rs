//! Counter parsers
//!
//! Parsers for global counters and drop statistics.

use super::ParsedMetrics;
use crate::eklipse::omnnis::types::*;
use chrono::Utc;
use std::collections::HashMap;

/// Critical counters to track
const CRITICAL_COUNTERS: &[&str] = &[
    "flow_no_rule_drop",
    "flow_action_drop",
    "flow_policy_deny",
    "flow_session_discard",
    "pktproc_drop",
    "tcp_drop_syn_sent_timeout",
    "tcp_drop_out_of_wnd",
    "pktbuf_pkt_drop",
    "pbp_tot_pkts_dropped",
    "flow_dos_pps_ratelimit",
    "flow_dos_bps_ratelimit",
    "resource_limit_drop",
];

/// Parse `show counter global` response
pub fn parse_global_counters(xml: &str) -> ParsedMetrics {
    let mut result = ParsedMetrics::new();
    let timestamp = Utc::now();

    // Parse counter entries
    let counters = parse_counter_entries(xml);

    // Store all counters in raw values
    for (name, value) in &counters {
        result.raw_values.insert(name.clone(), (*value).into());
    }

    // Extract critical counters as metrics
    let mut total_drops: i64 = 0;
    let mut critical_drops: i64 = 0;

    for counter_name in CRITICAL_COUNTERS {
        if let Some(&value) = counters.get(*counter_name) {
            if value > 0 {
                critical_drops += value;
            }
        }
    }

    // Count all drop-related counters
    for (name, value) in &counters {
        if name.contains("drop") || name.contains("discard") || name.contains("deny") {
            total_drops += value;
        }
    }

    // Total drops metric
    let warning_level = if total_drops > 10000 {
        WarningLevel::Critical
    } else if total_drops > 1000 {
        WarningLevel::Warning
    } else {
        WarningLevel::Normal
    };

    result.add_metric(MetricSnapshot {
        name: "total_drops".into(),
        category: MetricCategory::Performance,
        value: MetricValue::Number(total_drops as f64),
        unit: "".into(),
        timestamp,
        trend: None,
        delta: None,
        warning_level: Some(warning_level),
    });

    // Critical drops metric
    let warning_level = if critical_drops > 1000 {
        WarningLevel::Critical
    } else if critical_drops > 100 {
        WarningLevel::Warning
    } else {
        WarningLevel::Normal
    };

    result.add_metric(MetricSnapshot {
        name: "critical_drops".into(),
        category: MetricCategory::Performance,
        value: MetricValue::Number(critical_drops as f64),
        unit: "".into(),
        timestamp,
        trend: None,
        delta: None,
        warning_level: Some(warning_level),
    });

    // PBP drops specifically
    if let Some(&pbp_drops) = counters.get("pbp_tot_pkts_dropped") {
        let warning_level = if pbp_drops > 0 {
            WarningLevel::Critical
        } else {
            WarningLevel::Normal
        };

        result.add_metric(MetricSnapshot {
            name: "pbp_drops".into(),
            category: MetricCategory::Session,
            value: MetricValue::Number(pbp_drops as f64),
            unit: "".into(),
            timestamp,
            trend: None,
            delta: None,
            warning_level: Some(warning_level),
        });
    }

    // Packet buffer drops
    if let Some(&pktbuf_drops) = counters.get("pktbuf_pkt_drop") {
        let warning_level = if pktbuf_drops > 100 {
            WarningLevel::Critical
        } else if pktbuf_drops > 0 {
            WarningLevel::Warning
        } else {
            WarningLevel::Normal
        };

        result.add_metric(MetricSnapshot {
            name: "pktbuf_drops".into(),
            category: MetricCategory::Performance,
            value: MetricValue::Number(pktbuf_drops as f64),
            unit: "".into(),
            timestamp,
            trend: None,
            delta: None,
            warning_level: Some(warning_level),
        });
    }

    // Resource limit drops
    if let Some(&res_drops) = counters.get("resource_limit_drop") {
        let warning_level = if res_drops > 0 {
            WarningLevel::Critical
        } else {
            WarningLevel::Normal
        };

        result.add_metric(MetricSnapshot {
            name: "resource_limit_drops".into(),
            category: MetricCategory::Performance,
            value: MetricValue::Number(res_drops as f64),
            unit: "".into(),
            timestamp,
            trend: None,
            delta: None,
            warning_level: Some(warning_level),
        });
    }

    // Counter count metric (total counters parsed)
    result.add_metric(MetricSnapshot {
        name: "counter_count".into(),
        category: MetricCategory::System,
        value: MetricValue::Number(counters.len() as f64),
        unit: "".into(),
        timestamp,
        trend: None,
        delta: None,
        warning_level: None,
    });

    result
}

/// Parse counter entries from XML
fn parse_counter_entries(xml: &str) -> HashMap<String, i64> {
    let mut counters = HashMap::new();

    // Split by entry tags
    for entry in xml.split("<entry") {
        if entry.contains("</entry>") {
            // Extract counter name
            let name = extract_entry_field(entry, "name");
            // Extract counter value
            let value = extract_entry_field(entry, "value")
                .and_then(|v| v.parse::<i64>().ok());

            if let (Some(n), Some(v)) = (name, value) {
                counters.insert(n, v);
            }
        }
    }

    counters
}

/// Extract a field from an entry block
fn extract_entry_field(entry: &str, field: &str) -> Option<String> {
    let open_tag = format!("<{}>", field);
    let close_tag = format!("</{}>", field);

    if let Some(start) = entry.find(&open_tag) {
        let content_start = start + open_tag.len();
        if let Some(end) = entry[content_start..].find(&close_tag) {
            let content = &entry[content_start..content_start + end];
            return Some(content.trim().to_string());
        }
    }
    None
}

/// Parse delta counters (difference between two polls)
pub fn compute_counter_deltas(
    previous: &HashMap<String, i64>,
    current: &HashMap<String, i64>,
) -> HashMap<String, i64> {
    let mut deltas = HashMap::new();

    for (name, &current_value) in current {
        if let Some(&previous_value) = previous.get(name) {
            let delta = current_value - previous_value;
            if delta != 0 {
                deltas.insert(name.clone(), delta);
            }
        }
    }

    deltas
}
