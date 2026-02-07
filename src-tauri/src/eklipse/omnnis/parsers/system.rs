//! System-related parsers
//!
//! Parsers for system info, resources, and licenses.

use super::{ParsedMetrics, extract_xml_text, extract_xml_number, parse_percentage};
use crate::eklipse::omnnis::types::*;
use chrono::Utc;

/// Parse `show system info` response
pub fn parse_system_info(xml: &str) -> ParsedMetrics {
    let mut result = ParsedMetrics::new();
    let timestamp = Utc::now();

    // Extract system info fields
    if let Some(hostname) = extract_xml_text(xml, "hostname") {
        result.raw_values.insert("hostname".into(), hostname.clone().into());
    }

    if let Some(model) = extract_xml_text(xml, "model") {
        result.raw_values.insert("model".into(), model.clone().into());
    }

    if let Some(serial) = extract_xml_text(xml, "serial") {
        result.raw_values.insert("serial".into(), serial.clone().into());
    }

    if let Some(version) = extract_xml_text(xml, "sw-version") {
        result.raw_values.insert("sw_version".into(), version.clone().into());
    }

    if let Some(uptime) = extract_xml_text(xml, "uptime") {
        result.raw_values.insert("uptime".into(), uptime.clone().into());
        // Parse uptime to seconds
        if let Some(seconds) = parse_uptime(&uptime) {
            result.add_metric(MetricSnapshot {
                name: "uptime_seconds".into(),
                category: MetricCategory::System,
                value: MetricValue::Number(seconds as f64),
                unit: "seconds".into(),
                timestamp,
                trend: None,
                delta: None,
                warning_level: Some(WarningLevel::Normal),
            });
        }
    }

    // App version
    if let Some(app_version) = extract_xml_text(xml, "app-version") {
        result.raw_values.insert("app_version".into(), app_version.into());
    }

    // Threat version
    if let Some(threat_version) = extract_xml_text(xml, "threat-version") {
        result.raw_values.insert("threat_version".into(), threat_version.into());
    }

    // Wildfire version
    if let Some(wf_version) = extract_xml_text(xml, "wildfire-version") {
        result.raw_values.insert("wildfire_version".into(), wf_version.into());
    }

    // URL filtering version
    if let Some(url_version) = extract_xml_text(xml, "url-filtering-version") {
        result.raw_values.insert("url_filtering_version".into(), url_version.into());
    }

    // GlobalProtect client version
    if let Some(gp_version) = extract_xml_text(xml, "global-protect-client-package-version") {
        result.raw_values.insert("gp_client_version".into(), gp_version.into());
    }

    result
}

/// Parse `show system resources` response
pub fn parse_system_resources(xml: &str) -> ParsedMetrics {
    let mut result = ParsedMetrics::new();
    let timestamp = Utc::now();

    // CPU usage - Management Plane
    if let Some(cpu_text) = extract_xml_text(xml, "cpu") {
        if let Some(cpu_pct) = parse_percentage(&cpu_text) {
            let warning_level = if cpu_pct >= 85.0 {
                WarningLevel::Critical
            } else if cpu_pct >= 70.0 {
                WarningLevel::Warning
            } else {
                WarningLevel::Normal
            };

            result.add_metric(MetricSnapshot {
                name: "mp_cpu".into(),
                category: MetricCategory::Performance,
                value: MetricValue::Number(cpu_pct),
                unit: "%".into(),
                timestamp,
                trend: None,
                delta: None,
                warning_level: Some(warning_level),
            });
        }
    }

    // Memory usage
    if let Some(mem_text) = extract_xml_text(xml, "mem") {
        if let Some(mem_pct) = parse_percentage(&mem_text) {
            let warning_level = if mem_pct >= 90.0 {
                WarningLevel::Critical
            } else if mem_pct >= 75.0 {
                WarningLevel::Warning
            } else {
                WarningLevel::Normal
            };

            result.add_metric(MetricSnapshot {
                name: "memory_pct".into(),
                category: MetricCategory::Performance,
                value: MetricValue::Number(mem_pct),
                unit: "%".into(),
                timestamp,
                trend: None,
                delta: None,
                warning_level: Some(warning_level),
            });
        }
    }

    // Swap usage
    if let Some(swap_text) = extract_xml_text(xml, "swap") {
        if let Some(swap_pct) = parse_percentage(&swap_text) {
            let warning_level = if swap_pct >= 50.0 {
                WarningLevel::Critical
            } else if swap_pct >= 20.0 {
                WarningLevel::Warning
            } else {
                WarningLevel::Normal
            };

            result.add_metric(MetricSnapshot {
                name: "swap_pct".into(),
                category: MetricCategory::Performance,
                value: MetricValue::Number(swap_pct),
                unit: "%".into(),
                timestamp,
                trend: None,
                delta: None,
                warning_level: Some(warning_level),
            });
        }
    }

    // Disk usage
    if let Some(disk_text) = extract_xml_text(xml, "disk") {
        if let Some(disk_pct) = parse_percentage(&disk_text) {
            let warning_level = if disk_pct >= 90.0 {
                WarningLevel::Critical
            } else if disk_pct >= 80.0 {
                WarningLevel::Warning
            } else {
                WarningLevel::Normal
            };

            result.add_metric(MetricSnapshot {
                name: "disk_pct".into(),
                category: MetricCategory::Performance,
                value: MetricValue::Number(disk_pct),
                unit: "%".into(),
                timestamp,
                trend: None,
                delta: None,
                warning_level: Some(warning_level),
            });
        }
    }

    // Load average
    if let Some(load1) = extract_xml_number(xml, "load-average-1") {
        result.add_metric(MetricSnapshot {
            name: "load_avg_1m".into(),
            category: MetricCategory::Performance,
            value: MetricValue::Number(load1),
            unit: "".into(),
            timestamp,
            trend: None,
            delta: None,
            warning_level: None,
        });
    }

    if let Some(load5) = extract_xml_number(xml, "load-average-5") {
        result.add_metric(MetricSnapshot {
            name: "load_avg_5m".into(),
            category: MetricCategory::Performance,
            value: MetricValue::Number(load5),
            unit: "".into(),
            timestamp,
            trend: None,
            delta: None,
            warning_level: None,
        });
    }

    if let Some(load15) = extract_xml_number(xml, "load-average-15") {
        result.add_metric(MetricSnapshot {
            name: "load_avg_15m".into(),
            category: MetricCategory::Performance,
            value: MetricValue::Number(load15),
            unit: "".into(),
            timestamp,
            trend: None,
            delta: None,
            warning_level: None,
        });
    }

    result
}

/// Parse `show license all` response
pub fn parse_licenses(xml: &str) -> ParsedMetrics {
    let mut result = ParsedMetrics::new();
    let timestamp = Utc::now();

    // Count active licenses
    let license_count = xml.matches("<entry>").count();
    result.add_metric(MetricSnapshot {
        name: "license_count".into(),
        category: MetricCategory::Licensing,
        value: MetricValue::Number(license_count as f64),
        unit: "".into(),
        timestamp,
        trend: None,
        delta: None,
        warning_level: Some(WarningLevel::Normal),
    });

    // Check for expiring licenses (simplified)
    let expires_soon = xml.matches("expires").count();
    if expires_soon > 0 {
        result.raw_values.insert("has_expiring_licenses".into(), true.into());
    }

    result
}

/// Parse uptime string like "5 days, 3:45:22" to seconds
fn parse_uptime(uptime: &str) -> Option<u64> {
    let mut total_seconds: u64 = 0;

    // Extract days if present
    if let Some(days_pos) = uptime.find("day") {
        let days_str: String = uptime[..days_pos]
            .chars()
            .filter(|c| c.is_ascii_digit())
            .collect();
        if let Ok(days) = days_str.parse::<u64>() {
            total_seconds += days * 86400;
        }
    }

    // Extract time portion (HH:MM:SS)
    let time_parts: Vec<&str> = uptime
        .split(|c: char| !c.is_ascii_digit() && c != ':')
        .filter(|s| s.contains(':'))
        .collect();

    if let Some(time_str) = time_parts.first() {
        let parts: Vec<&str> = time_str.split(':').collect();
        if parts.len() >= 2 {
            if let Ok(hours) = parts[0].parse::<u64>() {
                total_seconds += hours * 3600;
            }
            if let Ok(minutes) = parts[1].parse::<u64>() {
                total_seconds += minutes * 60;
            }
            if parts.len() >= 3 {
                if let Ok(seconds) = parts[2].parse::<u64>() {
                    total_seconds += seconds;
                }
            }
        }
    }

    if total_seconds > 0 {
        Some(total_seconds)
    } else {
        None
    }
}
