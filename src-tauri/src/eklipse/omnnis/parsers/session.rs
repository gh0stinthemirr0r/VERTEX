//! Session-related parsers
//!
//! Parsers for session info, meter, and GlobalProtect.

use super::{ParsedMetrics, extract_xml_number, extract_xml_int, extract_xml_bool};
use crate::eklipse::omnnis::types::*;
use chrono::Utc;

/// Parse `show session info` response
pub fn parse_session_info(xml: &str) -> ParsedMetrics {
    let mut result = ParsedMetrics::new();
    let timestamp = Utc::now();

    // Active sessions (num-active)
    if let Some(active) = extract_xml_int(xml, "num-active") {
        result.add_metric(MetricSnapshot {
            name: "active_sessions".into(),
            category: MetricCategory::Session,
            value: MetricValue::Number(active as f64),
            unit: "".into(),
            timestamp,
            trend: None,
            delta: None,
            warning_level: Some(WarningLevel::Normal),
        });
    }

    // Max sessions (num-max)
    if let Some(max) = extract_xml_int(xml, "num-max") {
        result.add_metric(MetricSnapshot {
            name: "max_sessions".into(),
            category: MetricCategory::Session,
            value: MetricValue::Number(max as f64),
            unit: "".into(),
            timestamp,
            trend: None,
            delta: None,
            warning_level: None,
        });

        // Calculate utilization
        if let Some(active) = extract_xml_int(xml, "num-active") {
            let utilization = (active as f64 / max as f64) * 100.0;
            let warning_level = if utilization >= 90.0 {
                WarningLevel::Critical
            } else if utilization >= 70.0 {
                WarningLevel::Warning
            } else {
                WarningLevel::Normal
            };

            result.add_metric(MetricSnapshot {
                name: "session_utilization_pct".into(),
                category: MetricCategory::Session,
                value: MetricValue::Number(utilization),
                unit: "%".into(),
                timestamp,
                trend: None,
                delta: None,
                warning_level: Some(warning_level),
            });
        }
    }

    // TCP sessions
    if let Some(tcp) = extract_xml_int(xml, "num-tcp") {
        result.add_metric(MetricSnapshot {
            name: "tcp_sessions".into(),
            category: MetricCategory::Session,
            value: MetricValue::Number(tcp as f64),
            unit: "".into(),
            timestamp,
            trend: None,
            delta: None,
            warning_level: None,
        });
    }

    // UDP sessions
    if let Some(udp) = extract_xml_int(xml, "num-udp") {
        result.add_metric(MetricSnapshot {
            name: "udp_sessions".into(),
            category: MetricCategory::Session,
            value: MetricValue::Number(udp as f64),
            unit: "".into(),
            timestamp,
            trend: None,
            delta: None,
            warning_level: None,
        });
    }

    // ICMP sessions
    if let Some(icmp) = extract_xml_int(xml, "num-icmp") {
        result.add_metric(MetricSnapshot {
            name: "icmp_sessions".into(),
            category: MetricCategory::Session,
            value: MetricValue::Number(icmp as f64),
            unit: "".into(),
            timestamp,
            trend: None,
            delta: None,
            warning_level: None,
        });
    }

    // Session setup rate (cps)
    if let Some(cps) = extract_xml_number(xml, "cps") {
        result.add_metric(MetricSnapshot {
            name: "session_cps".into(),
            category: MetricCategory::Session,
            value: MetricValue::Number(cps),
            unit: "cps".into(),
            timestamp,
            trend: None,
            delta: None,
            warning_level: None,
        });
    }

    // Throughput (kbps)
    if let Some(kbps) = extract_xml_number(xml, "kbps") {
        result.add_metric(MetricSnapshot {
            name: "throughput_kbps".into(),
            category: MetricCategory::Session,
            value: MetricValue::Number(kbps),
            unit: "kbps".into(),
            timestamp,
            trend: None,
            delta: None,
            warning_level: None,
        });
    }

    // Packet buffer protection (pkt-buf-prot)
    if let Some(pbp) = extract_xml_bool(xml, "pkt-buf-prot") {
        let warning_level = if pbp {
            WarningLevel::Critical
        } else {
            WarningLevel::Normal
        };

        result.add_metric(MetricSnapshot {
            name: "pbp_active".into(),
            category: MetricCategory::Session,
            value: MetricValue::Boolean(pbp),
            unit: "".into(),
            timestamp,
            trend: None,
            delta: None,
            warning_level: Some(warning_level),
        });
    }

    result
}

/// Parse `show session meter` response
pub fn parse_session_meter(xml: &str) -> ParsedMetrics {
    let mut result = ParsedMetrics::new();
    let timestamp = Utc::now();

    // Current throughput
    if let Some(current) = extract_xml_number(xml, "current") {
        result.add_metric(MetricSnapshot {
            name: "meter_current".into(),
            category: MetricCategory::Session,
            value: MetricValue::Number(current),
            unit: "".into(),
            timestamp,
            trend: None,
            delta: None,
            warning_level: None,
        });
    }

    // Maximum throughput
    if let Some(maximum) = extract_xml_number(xml, "maximum") {
        result.add_metric(MetricSnapshot {
            name: "meter_maximum".into(),
            category: MetricCategory::Session,
            value: MetricValue::Number(maximum),
            unit: "".into(),
            timestamp,
            trend: None,
            delta: None,
            warning_level: None,
        });
    }

    // Throttle rate
    if let Some(throttle) = extract_xml_number(xml, "throttle") {
        let warning_level = if throttle > 0.0 {
            WarningLevel::Warning
        } else {
            WarningLevel::Normal
        };

        result.add_metric(MetricSnapshot {
            name: "meter_throttle".into(),
            category: MetricCategory::Session,
            value: MetricValue::Number(throttle),
            unit: "".into(),
            timestamp,
            trend: None,
            delta: None,
            warning_level: Some(warning_level),
        });
    }

    result
}

/// Parse `show global-protect-gateway current-user` response
pub fn parse_globalprotect(xml: &str) -> ParsedMetrics {
    let mut result = ParsedMetrics::new();
    let timestamp = Utc::now();

    // Count connected users
    let user_count = xml.matches("<entry>").count();
    result.add_metric(MetricSnapshot {
        name: "gp_connected_users".into(),
        category: MetricCategory::GlobalProtect,
        value: MetricValue::Number(user_count as f64),
        unit: "".into(),
        timestamp,
        trend: None,
        delta: None,
        warning_level: Some(WarningLevel::Normal),
    });

    result
}
