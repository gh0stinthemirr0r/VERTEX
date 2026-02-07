//! SPECTER — Object Search + Impact Analysis
//!
//! Searches address objects, service objects, security rules, NAT rules, and
//! zones for a query (IP / network / FQDN / object name / port / zone / free
//! text), reports impact (which rules reference a matched object), and finds
//! unused objects. Drives the CNTRL > Specter frontend.
//!
//! See `docs/05-implementation-plan.md` Phase 3 Task 20.

use crate::pa::paloalto::PaloAltoClient;
use crate::commands::pagen::PaGenState;
use serde_json::{json, Value};
use std::collections::HashSet;
use tauri::State;
use std::sync::Arc;

// ============================================================================
// Tauri commands
// ============================================================================

#[tauri::command]
pub async fn specter_status() -> Result<Value, String> {
    Ok(json!({ "ready": true, "engine": "specter", "version": "1.0.0" }))
}

/// Search across objects/rules/zones by the given query type.
#[tauri::command]
pub async fn specter_search(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: Option<String>,
    search_type: Option<String>,
    value: Option<String>,
    query: Option<String>,
    partial_match: Option<bool>,
    recursive: Option<bool>,
    include_disabled: Option<bool>,
    protocol: Option<String>,
    port: Option<u16>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let dg = device_group.as_deref();
    let search_type = search_type.unwrap_or_else(|| "free".to_string());
    let value = value.or(query);
    let partial = partial_match.unwrap_or(true);
    let _recursive = recursive.unwrap_or(true);
    let inc_disabled = include_disabled.unwrap_or(true);

    // Gather the full object/rule inventory once.
    let security_rules = client.get_security_rules(dg).await.unwrap_or_default();
    let nat_rules = client.get_nat_rules(dg).await.unwrap_or_default();
    let addresses = client.get_addresses(dg).await.unwrap_or_default();
    let address_groups = client.get_address_groups(dg).await.unwrap_or_default();
    let services = client.get_services(dg).await.unwrap_or_default();

    let mut matches: Vec<Value> = Vec::new();

    match search_type.as_str() {
        "ip" | "network" => {
            let q = value.as_deref().unwrap_or("");
            // Address objects whose value is/contains the IP or network.
            for obj in &addresses {
                let name = obj.get("@name").and_then(|v| v.as_str()).unwrap_or("");
                let obj_val = obj.get("value").or_else(|| obj.get("@value")).and_then(|v| v.as_str()).unwrap_or("");
                if obj_val == q || (partial && (obj_val.contains(q) || q.contains(obj_val))) {
                    matches.push(json!({ "type": "AddressObject", "name": name, "value": obj_val, "severity": "info" }));
                }
            }
            // Rules that reference the IP literally in source/destination.
            collect_rule_ip_matches(&security_rules, &nat_rules, q, &mut matches);
        }
        "fqdn" => {
            let q = value.as_deref().unwrap_or("").to_lowercase();
            for obj in &addresses {
                let name = obj.get("@name").and_then(|v| v.as_str()).unwrap_or("");
                let kind = obj.get("@type").and_then(|v| v.as_str()).unwrap_or("");
                let obj_val = obj.get("value").or_else(|| obj.get("@value")).and_then(|v| v.as_str()).unwrap_or("");
                if kind == "fqdn" && (obj_val.to_lowercase() == q || (partial && obj_val.to_lowercase().contains(&q))) {
                    matches.push(json!({ "type": "AddressObject", "name": name, "value": obj_val, "severity": "info" }));
                }
            }
        }
        "object" => {
            let q = value.as_deref().unwrap_or("").to_lowercase();
            for obj in &addresses {
                let name = obj.get("@name").and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
                if name == q || (partial && name.contains(&q)) {
                    let raw_name = obj.get("@name").and_then(|v| v.as_str()).unwrap_or("");
                    let obj_val = obj.get("value").or_else(|| obj.get("@value")).and_then(|v| v.as_str()).unwrap_or("");
                    matches.push(json!({ "type": "AddressObject", "name": raw_name, "value": obj_val, "severity": "info" }));
                }
            }
            for obj in &services {
                let name = obj.get("@name").and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
                if name == q || (partial && name.contains(&q)) {
                    let raw_name = obj.get("@name").and_then(|v| v.as_str()).unwrap_or("");
                    matches.push(json!({ "type": "ServiceObject", "name": raw_name, "value": format_service(obj), "severity": "info" }));
                }
            }
        }
        "port" => {
            let proto = protocol.as_deref().unwrap_or("tcp");
            let p = port.unwrap_or(0);
            for svc in &services {
                if service_matches_port(svc, proto, p) {
                    let name = svc.get("@name").and_then(|v| v.as_str()).unwrap_or("");
                    matches.push(json!({ "type": "ServiceObject", "name": name, "value": format_service(svc), "severity": "info" }));
                }
            }
            collect_rule_port_matches(&security_rules, proto, p, &mut matches);
        }
        "zone" => {
            let q = value.as_deref().unwrap_or("").to_lowercase();
            let zones = client.get_zones(dg).await.unwrap_or_default();
            for zone in &zones {
                let name = zone.get("@name").or_else(|| zone.get("name")).and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
                if name == q || (partial && name.contains(&q)) {
                    let raw = zone.get("@name").or_else(|| zone.get("name")).and_then(|v| v.as_str()).unwrap_or("");
                    matches.push(json!({ "type": "Zone", "name": raw, "value": raw, "severity": "info" }));
                }
            }
        }
        "free" => {
            let q = value.as_deref().unwrap_or("").to_lowercase();
            free_text_search(&security_rules, &nat_rules, &addresses, &services, &q, &mut matches);
        }
        _ => return Err(format!("Unknown search type: {}", search_type)),
    }

    // If disabled rules should be excluded, filter them out of rule matches.
    if !inc_disabled {
        matches.retain(|m| {
            m.get("disabled").and_then(|v| v.as_bool()).unwrap_or(false) == false
        });
    }

    Ok(json!({
        "query_type": search_type,
        "query_value": value,
        "match_count": matches.len(),
        "matches": matches,
    }))
}

/// Analyze the impact of a single object: which rules/groups reference it.
#[tauri::command]
pub async fn specter_impact(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: Option<String>,
    object_name: String,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let dg = device_group.as_deref();

    let security_rules = client.get_security_rules(dg).await.unwrap_or_default();
    let nat_rules = client.get_nat_rules(dg).await.unwrap_or_default();
    let address_groups = client.get_address_groups(dg).await.unwrap_or_default();
    let service_groups = client.get_service_groups(dg).await.unwrap_or_default();

    let mut references: Vec<Value> = Vec::new();
    let name = object_name.as_str();

    // Security rules referencing the object in source/destination.
    for rule in &security_rules {
        let rule_name = rule.get("@name").and_then(|v| v.as_str()).unwrap_or("unknown");
        let rule_uuid = rule.get("@uuid").and_then(|v| v.as_str()).unwrap_or("");
        if rule_references(rule, name, &["source", "destination"]) {
            references.push(json!({
                "reference_type": "SecurityRule",
                "name": rule_name,
                "uuid": rule_uuid,
                "severity": "high",
                "fields": matched_fields(rule, name, &["source", "destination"]),
            }));
        }
    }
    // NAT rules.
    for rule in &nat_rules {
        let rule_name = rule.get("@name").and_then(|v| v.as_str()).unwrap_or("unknown");
        if rule_references(rule, name, &["source", "destination", "translated-address"]) {
            references.push(json!({
                "reference_type": "NatRule",
                "name": rule_name,
                "severity": "high",
                "fields": matched_fields(rule, name, &["source", "destination", "translated-address"]),
            }));
        }
    }
    // Address groups containing the object.
    for grp in &address_groups {
        let grp_name = grp.get("@name").and_then(|v| v.as_str()).unwrap_or("");
        let members: Vec<String> = grp.get("static").and_then(|v| v.as_array())
            .map(|a| a.iter().filter_map(|m| m.as_str().map(String::from)).collect())
            .unwrap_or_default();
        if members.iter().any(|m| m == name) {
            references.push(json!({ "reference_type": "AddressGroup", "name": grp_name, "severity": "medium", "fields": ["member"] }));
        }
    }
    // Service groups.
    for grp in &service_groups {
        let grp_name = grp.get("@name").and_then(|v| v.as_str()).unwrap_or("");
        let members: Vec<String> = grp.get("members").and_then(|v| v.get("member")).and_then(|m| m.as_array())
            .map(|a| a.iter().filter_map(|m| m.as_str().map(String::from)).collect())
            .unwrap_or_default();
        if members.iter().any(|m| m == name) {
            references.push(json!({ "reference_type": "ServiceGroup", "name": grp_name, "severity": "medium", "fields": ["member"] }));
        }
    }

    Ok(json!({
        "object_name": object_name,
        "reference_count": references.len(),
        "references": references,
        "safe_to_delete": references.is_empty(),
    }))
}

/// Find unused address/service objects (not referenced by any rule or group).
#[tauri::command]
pub async fn specter_unused(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let dg = device_group.as_deref();

    let addresses = client.get_addresses(dg).await.unwrap_or_default();
    let services = client.get_services(dg).await.unwrap_or_default();
    let security_rules = client.get_security_rules(dg).await.unwrap_or_default();
    let nat_rules = client.get_nat_rules(dg).await.unwrap_or_default();
    let address_groups = client.get_address_groups(dg).await.unwrap_or_default();
    let service_groups = client.get_service_groups(dg).await.unwrap_or_default();

    // Build the set of all referenced names.
    let mut referenced: HashSet<String> = HashSet::new();
    for rule in security_rules.iter().chain(nat_rules.iter()) {
        for key in &["source", "destination", "service", "translated-address"] {
            if let Some(arr) = rule.get(*key).and_then(|v| v.as_array()) {
                for v in arr {
                    if let Some(s) = v.as_str() {
                        referenced.insert(s.to_string());
                    }
                }
            }
        }
    }
    for grp in address_groups.iter().chain(service_groups.iter()) {
        collect_members(grp, &mut referenced);
    }

    // Filter out built-in names that are always "referenced" implicitly.
    let builtins: HashSet<&str> = ["any", "all", "any-json-api"].iter().copied().collect();

    let unused_addresses: Vec<Value> = addresses.iter()
        .filter(|o| {
            let name = o.get("@name").and_then(|v| v.as_str()).unwrap_or("");
            !name.is_empty() && !builtins.contains(name) && !referenced.contains(name)
        })
        .map(|o| json!({
            "name": o.get("@name").and_then(|v| v.as_str()).unwrap_or(""),
            "type": "AddressObject",
            "value": o.get("value").and_then(|v| v.as_str()).unwrap_or(""),
        }))
        .collect();

    let unused_services: Vec<Value> = services.iter()
        .filter(|o| {
            let name = o.get("@name").and_then(|v| v.as_str()).unwrap_or("");
            !name.is_empty() && !builtins.contains(name) && !referenced.contains(name)
        })
        .map(|o| json!({
            "name": o.get("@name").and_then(|v| v.as_str()).unwrap_or(""),
            "type": "ServiceObject",
            "value": format_service(o),
        }))
        .collect();

    let total_unused = unused_addresses.len() + unused_services.len();

    Ok(json!({
        "total_unused": total_unused,
        "unused_addresses": unused_addresses,
        "unused_services": unused_services,
        "scanned_addresses": addresses.len(),
        "scanned_services": services.len(),
    }))
}

// ============================================================================
// Helpers
// ============================================================================

async fn get_client(state: &State<'_, Arc<PaGenState>>, connection_id: Option<&str>) -> Result<PaloAltoClient, String> {
    // Reuse the same connection resolution as cntrl.rs.
    let saved_conn = if let Some(id) = connection_id {
        state.get_connection(id).ok_or_else(|| format!("Connection {} not found", id))?
    } else {
        let ids = state.list_connection_ids();
        let mut default_conn = None;
        for id in ids {
            if let Some(conn) = state.get_connection(&id) {
                if conn.is_default {
                    default_conn = Some(conn);
                    break;
                }
            }
        }
        default_conn.ok_or_else(|| "No default connection configured. Configure one in PA-GEN first.".to_string())?
    };

    let api_key = saved_conn.api_key.clone();
    if api_key.is_empty() {
        return Err("Connection has no API key configured".to_string());
    }

    use crate::shared::models::*;
    let connection = ConnectionProfile {
        id: saved_conn.id.clone(),
        kind: match saved_conn.device_type {
            crate::commands::pagen::types::DeviceType::Panorama => DeviceKind::Panorama,
            crate::commands::pagen::types::DeviceType::Firewall => DeviceKind::Firewall,
        },
        host: saved_conn.hostname.clone(),
        port: saved_conn.port,
        username: String::new(),
        tls: if saved_conn.verify_ssl { TlsMode::Strict } else { TlsMode::Tofu { fp_sha256: None } },
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
        org_id: None,
        region: None,
    };

    PaloAltoClient::new(&connection, &api_key).await
        .map_err(|e| format!("Failed to create client: {}", e))
}

fn collect_rule_ip_matches(security: &[Value], nat: &[Value], ip: &str, out: &mut Vec<Value>) {
    for rule in security.iter().chain(nat.iter()) {
        let name = rule.get("@name").and_then(|v| v.as_str()).unwrap_or("unknown");
        for field in &["source", "destination"] {
            if let Some(arr) = rule.get(*field).and_then(|v| v.as_array()) {
                if arr.iter().any(|a| a.as_str() == Some(ip)) {
                    out.push(json!({ "type": "RuleReference", "name": name, "value": format!("{} in {}", ip, field), "severity": "high" }));
                }
            }
        }
    }
}

fn collect_rule_port_matches(rules: &[Value], proto: &str, port: u16, out: &mut Vec<Value>) {
    for rule in rules {
        let name = rule.get("@name").and_then(|v| v.as_str()).unwrap_or("unknown");
        if let Some(arr) = rule.get("service").and_then(|v| v.as_array()) {
            for svc in arr {
                if let Some(s) = svc.as_str() {
                    if s == "any" || s.contains(&port.to_string()) {
                        let _ = proto;
                        out.push(json!({ "type": "RuleReference", "name": name, "value": format!("port {} in service", port), "severity": "medium" }));
                    }
                }
            }
        }
    }
}

fn free_text_search(
    security: &[Value],
    nat: &[Value],
    addresses: &[Value],
    services: &[Value],
    q: &str,
    out: &mut Vec<Value>,
) {
    for rule in security.iter().chain(nat.iter()) {
        let name = rule.get("@name").and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
        let desc = rule.get("description").and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
        if name.contains(q) || desc.contains(q) {
            let raw = rule.get("@name").and_then(|v| v.as_str()).unwrap_or("unknown");
            out.push(json!({ "type": "Rule", "name": raw, "value": desc, "severity": "low" }));
        }
    }
    for obj in addresses.iter().chain(services.iter()) {
        let name = obj.get("@name").and_then(|v| v.as_str()).unwrap_or("").to_lowercase();
        if name.contains(q) {
            let raw = obj.get("@name").and_then(|v| v.as_str()).unwrap_or("");
            out.push(json!({ "type": "Object", "name": raw, "value": raw, "severity": "info" }));
        }
    }
}

fn rule_references(rule: &Value, name: &str, fields: &[&str]) -> bool {
    fields.iter().any(|f| {
        rule.get(*f).and_then(|v| v.as_array())
            .map(|arr| arr.iter().any(|a| a.as_str() == Some(name)))
            .unwrap_or(false)
    })
}

fn matched_fields(rule: &Value, name: &str, fields: &[&str]) -> Vec<String> {
    fields.iter()
        .filter(|f| rule.get(*f).and_then(|v| v.as_array())
            .map(|arr| arr.iter().any(|a| a.as_str() == Some(name)))
            .unwrap_or(false))
        .map(|s| s.to_string())
        .collect()
}

fn collect_members(group: &Value, out: &mut HashSet<String>) {
    if let Some(arr) = group.get("static").and_then(|v| v.as_array()) {
        for m in arr {
            if let Some(s) = m.as_str() { out.insert(s.to_string()); }
        }
    }
    if let Some(arr) = group.get("members").and_then(|v| v.get("member")).and_then(|m| m.as_array()) {
        for m in arr {
            if let Some(s) = m.as_str() { out.insert(s.to_string()); }
        }
    }
}

fn format_service(svc: &Value) -> String {
    let proto = svc.get("protocol").and_then(|v| v.as_str()).unwrap_or("tcp");
    let port = svc.get("port").or_else(|| svc.get("destination-port")).and_then(|v| v.as_str()).unwrap_or("0");
    format!("{}/{}", proto, port)
}

fn service_matches_port(svc: &Value, proto: &str, port: u16) -> bool {
    let svc_proto = svc.get("protocol").and_then(|v| v.as_str()).unwrap_or("tcp");
    if svc_proto != proto { return false; }
    let port_str = svc.get("port").or_else(|| svc.get("destination-port")).and_then(|v| v.as_str()).unwrap_or("");
    if port_str == "any" { return true; }
    // Port ranges like "80,443" or "1000-2000".
    port_str.split(',').any(|p| {
        let p = p.trim();
        if let Some((lo, hi)) = p.split_once('-') {
            let lo: u16 = lo.parse().unwrap_or(0);
            let hi: u16 = hi.parse().unwrap_or(0);
            port >= lo && port <= hi
        } else {
            p.parse::<u16>().unwrap_or(0) == port
        }
    })
}
