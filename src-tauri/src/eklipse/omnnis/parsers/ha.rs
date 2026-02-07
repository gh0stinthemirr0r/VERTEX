//! HA-related parsers
//!
//! Parsers for high availability state and information.

use super::{ParsedMetrics, extract_xml_text, extract_xml_bool};
use crate::eklipse::omnnis::types::*;
use chrono::Utc;

/// Parse `show high-availability state` response
pub fn parse_ha_state(xml: &str) -> ParsedMetrics {
    let mut result = ParsedMetrics::new();
    let timestamp = Utc::now();

    // HA enabled
    if let Some(enabled) = extract_xml_bool(xml, "enabled") {
        result.add_metric(MetricSnapshot {
            name: "ha_enabled".into(),
            category: MetricCategory::Ha,
            value: MetricValue::Boolean(enabled),
            unit: "".into(),
            timestamp,
            trend: None,
            delta: None,
            warning_level: Some(WarningLevel::Normal),
        });
    }

    // Local state
    if let Some(local_state) = extract_xml_text(xml, "local-info") {
        // Try to find state within local-info
        if let Some(state) = extract_xml_text(&local_state, "state") {
            let warning_level = match state.to_lowercase().as_str() {
                "active" | "active-primary" | "active-secondary" => WarningLevel::Normal,
                "passive" | "passive-primary" | "passive-secondary" => WarningLevel::Normal,
                "initial" | "suspended" | "tentative" => WarningLevel::Warning,
                "non-functional" => WarningLevel::Critical,
                _ => WarningLevel::Normal,
            };

            result.add_metric(MetricSnapshot {
                name: "ha_local_state".into(),
                category: MetricCategory::Ha,
                value: MetricValue::Text(state.clone()),
                unit: "".into(),
                timestamp,
                trend: None,
                delta: None,
                warning_level: Some(warning_level),
            });

            result.raw_values.insert("ha_local_state".into(), state.into());
        }
    }

    // Simpler approach: Look for state directly
    if let Some(state) = extract_xml_text(xml, "state") {
        if !result.raw_values.contains_key("ha_local_state") {
            let warning_level = match state.to_lowercase().as_str() {
                "active" | "active-primary" | "active-secondary" => WarningLevel::Normal,
                "passive" | "passive-primary" | "passive-secondary" => WarningLevel::Normal,
                "initial" | "suspended" | "tentative" => WarningLevel::Warning,
                "non-functional" => WarningLevel::Critical,
                _ => WarningLevel::Normal,
            };

            result.add_metric(MetricSnapshot {
                name: "ha_local_state".into(),
                category: MetricCategory::Ha,
                value: MetricValue::Text(state.clone()),
                unit: "".into(),
                timestamp,
                trend: None,
                delta: None,
                warning_level: Some(warning_level),
            });

            result.raw_values.insert("ha_local_state".into(), state.into());
        }
    }

    // Peer state
    if let Some(peer_info) = extract_xml_text(xml, "peer-info") {
        if let Some(peer_state) = extract_xml_text(&peer_info, "state") {
            let warning_level = match peer_state.to_lowercase().as_str() {
                "active" | "active-primary" | "active-secondary" => WarningLevel::Normal,
                "passive" | "passive-primary" | "passive-secondary" => WarningLevel::Normal,
                "initial" | "suspended" | "tentative" => WarningLevel::Warning,
                "non-functional" | "unknown" => WarningLevel::Critical,
                _ => WarningLevel::Normal,
            };

            result.add_metric(MetricSnapshot {
                name: "ha_peer_state".into(),
                category: MetricCategory::Ha,
                value: MetricValue::Text(peer_state.clone()),
                unit: "".into(),
                timestamp,
                trend: None,
                delta: None,
                warning_level: Some(warning_level),
            });

            result.raw_values.insert("ha_peer_state".into(), peer_state.into());
        }
    }

    // Config sync status
    if let Some(running_sync) = extract_xml_text(xml, "running-sync") {
        let synced = running_sync.to_lowercase() == "synchronized";
        let warning_level = if synced {
            WarningLevel::Normal
        } else {
            WarningLevel::Warning
        };

        result.add_metric(MetricSnapshot {
            name: "ha_config_synced".into(),
            category: MetricCategory::Ha,
            value: MetricValue::Boolean(synced),
            unit: "".into(),
            timestamp,
            trend: None,
            delta: None,
            warning_level: Some(warning_level),
        });
    }

    // Link monitoring status
    if let Some(link_mon) = extract_xml_text(xml, "link-monitoring") {
        if let Some(enabled) = extract_xml_bool(&link_mon, "enabled") {
            result.add_metric(MetricSnapshot {
                name: "ha_link_monitoring".into(),
                category: MetricCategory::Ha,
                value: MetricValue::Boolean(enabled),
                unit: "".into(),
                timestamp,
                trend: None,
                delta: None,
                warning_level: None,
            });
        }
    }

    // Path monitoring status
    if let Some(path_mon) = extract_xml_text(xml, "path-monitoring") {
        if let Some(enabled) = extract_xml_bool(&path_mon, "enabled") {
            result.add_metric(MetricSnapshot {
                name: "ha_path_monitoring".into(),
                category: MetricCategory::Ha,
                value: MetricValue::Boolean(enabled),
                unit: "".into(),
                timestamp,
                trend: None,
                delta: None,
                warning_level: None,
            });
        }
    }

    // Mode (active-passive or active-active)
    if let Some(mode) = extract_xml_text(xml, "mode") {
        result.raw_values.insert("ha_mode".into(), mode.clone().into());
        result.add_metric(MetricSnapshot {
            name: "ha_mode".into(),
            category: MetricCategory::Ha,
            value: MetricValue::Text(mode),
            unit: "".into(),
            timestamp,
            trend: None,
            delta: None,
            warning_level: None,
        });
    }

    result
}
