//! Network-related parsers
//!
//! Parsers for interfaces, routing, and VPN.

use super::ParsedMetrics;
use crate::eklipse::omnnis::types::*;
use chrono::Utc;

/// Parse `show interface all` response
pub fn parse_interfaces(xml: &str) -> ParsedMetrics {
    let mut result = ParsedMetrics::new();
    let timestamp = Utc::now();

    // Count interfaces by state
    let mut up_count = 0;
    let mut down_count = 0;
    let mut total_count = 0;

    // Parse interface entries
    for entry in xml.split("<entry") {
        if entry.contains("</entry>") {
            total_count += 1;

            // Check state
            if let Some(state) = extract_entry_field(entry, "state") {
                if state.to_lowercase() == "up" {
                    up_count += 1;
                } else {
                    down_count += 1;
                }
            }
        }
    }

    // Interfaces up
    result.add_metric(MetricSnapshot {
        name: "interfaces_up".into(),
        category: MetricCategory::Network,
        value: MetricValue::Number(up_count as f64),
        unit: "".into(),
        timestamp,
        trend: None,
        delta: None,
        warning_level: Some(WarningLevel::Normal),
    });

    // Interfaces down
    let warning_level = if down_count > 0 {
        WarningLevel::Warning
    } else {
        WarningLevel::Normal
    };

    result.add_metric(MetricSnapshot {
        name: "interfaces_down".into(),
        category: MetricCategory::Network,
        value: MetricValue::Number(down_count as f64),
        unit: "".into(),
        timestamp,
        trend: None,
        delta: None,
        warning_level: Some(warning_level),
    });

    // Total interfaces
    result.add_metric(MetricSnapshot {
        name: "interfaces_total".into(),
        category: MetricCategory::Network,
        value: MetricValue::Number(total_count as f64),
        unit: "".into(),
        timestamp,
        trend: None,
        delta: None,
        warning_level: None,
    });

    result
}

/// Parse `show routing route` response
pub fn parse_routing(xml: &str) -> ParsedMetrics {
    let mut result = ParsedMetrics::new();
    let timestamp = Utc::now();

    // Count routes by type
    let mut total_routes = 0;
    let mut connected_routes = 0;
    let mut static_routes = 0;
    let mut bgp_routes = 0;
    let mut ospf_routes = 0;

    for entry in xml.split("<entry") {
        if entry.contains("</entry>") {
            total_routes += 1;

            if let Some(route_type) = extract_entry_field(entry, "type") {
                match route_type.to_lowercase().as_str() {
                    "connect" | "connected" => connected_routes += 1,
                    "static" => static_routes += 1,
                    "bgp" => bgp_routes += 1,
                    "ospf" | "ospfv3" => ospf_routes += 1,
                    _ => {}
                }
            }
        }
    }

    // Total routes
    result.add_metric(MetricSnapshot {
        name: "routes_total".into(),
        category: MetricCategory::Routing,
        value: MetricValue::Number(total_routes as f64),
        unit: "".into(),
        timestamp,
        trend: None,
        delta: None,
        warning_level: Some(WarningLevel::Normal),
    });

    // Connected routes
    result.add_metric(MetricSnapshot {
        name: "routes_connected".into(),
        category: MetricCategory::Routing,
        value: MetricValue::Number(connected_routes as f64),
        unit: "".into(),
        timestamp,
        trend: None,
        delta: None,
        warning_level: None,
    });

    // Static routes
    result.add_metric(MetricSnapshot {
        name: "routes_static".into(),
        category: MetricCategory::Routing,
        value: MetricValue::Number(static_routes as f64),
        unit: "".into(),
        timestamp,
        trend: None,
        delta: None,
        warning_level: None,
    });

    // BGP routes
    if bgp_routes > 0 {
        result.add_metric(MetricSnapshot {
            name: "routes_bgp".into(),
            category: MetricCategory::Routing,
            value: MetricValue::Number(bgp_routes as f64),
            unit: "".into(),
            timestamp,
            trend: None,
            delta: None,
            warning_level: None,
        });
    }

    // OSPF routes
    if ospf_routes > 0 {
        result.add_metric(MetricSnapshot {
            name: "routes_ospf".into(),
            category: MetricCategory::Routing,
            value: MetricValue::Number(ospf_routes as f64),
            unit: "".into(),
            timestamp,
            trend: None,
            delta: None,
            warning_level: None,
        });
    }

    result
}

/// Parse `show vpn ipsec-sa` response
pub fn parse_vpn(xml: &str) -> ParsedMetrics {
    let mut result = ParsedMetrics::new();
    let timestamp = Utc::now();

    // Count tunnels by state
    let mut up_count = 0;
    let mut down_count = 0;
    let mut total_count = 0;

    for entry in xml.split("<entry") {
        if entry.contains("</entry>") {
            total_count += 1;

            // Check state/status
            if let Some(state) = extract_entry_field(entry, "state") {
                if state.to_lowercase() == "active" || state.to_lowercase() == "up" {
                    up_count += 1;
                } else {
                    down_count += 1;
                }
            } else if let Some(status) = extract_entry_field(entry, "status") {
                if status.to_lowercase().contains("active") {
                    up_count += 1;
                } else {
                    down_count += 1;
                }
            }
        }
    }

    // Tunnels up
    result.add_metric(MetricSnapshot {
        name: "vpn_tunnels_up".into(),
        category: MetricCategory::Vpn,
        value: MetricValue::Number(up_count as f64),
        unit: "".into(),
        timestamp,
        trend: None,
        delta: None,
        warning_level: Some(WarningLevel::Normal),
    });

    // Tunnels down
    let warning_level = if down_count > 0 && total_count > 0 {
        WarningLevel::Warning
    } else {
        WarningLevel::Normal
    };

    result.add_metric(MetricSnapshot {
        name: "vpn_tunnels_down".into(),
        category: MetricCategory::Vpn,
        value: MetricValue::Number(down_count as f64),
        unit: "".into(),
        timestamp,
        trend: None,
        delta: None,
        warning_level: Some(warning_level),
    });

    // Total tunnels
    result.add_metric(MetricSnapshot {
        name: "vpn_tunnels_total".into(),
        category: MetricCategory::Vpn,
        value: MetricValue::Number(total_count as f64),
        unit: "".into(),
        timestamp,
        trend: None,
        delta: None,
        warning_level: None,
    });

    result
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
