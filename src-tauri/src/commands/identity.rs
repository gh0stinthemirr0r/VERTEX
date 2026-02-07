//! User-ID commands for the Identity workspace (W9).
//!
//! User-ID had no exposed command surface at all. Three router paths
//! (`/api/pa/users`, `/api/pa/users-from-rules`, `/api/pa/user-id/entries`)
//! were mapped to `cntrl_get_zones` with a `() => []` normalizer — they fired a
//! zone fetch on every page load and discarded the result, so a missing feature
//! looked like an implemented one returning no data (docs/06 A4.5).
//!
//! `PaloAltoClient` already had most of the capability; it simply was never
//! reachable. These commands expose it, plus the agent and group-mapping views
//! the workspace needs.
//!
//! ## Why User-ID is worth its own workspace
//!
//! Any security rule with a `source-user` depends on a working IP→user mapping.
//! When that mapping is stale or an agent is disconnected, the rule silently
//! stops matching the users it names — traffic falls through to a later rule.
//! Surfacing agent health next to mapping counts makes that diagnosable.

use std::collections::HashMap;
use std::sync::Arc;

use serde_json::{json, Value};
use tauri::State;

use crate::commands::pagen::PaGenState;
use crate::pa::paloalto::PaloAltoClient;

// ============================================================================
// Operational commands
// ============================================================================

/// Current IP→user mappings held by the firewall.
const CMD_IP_USER_MAPPING: &str = "<show><user><ip-user-mapping><all></all></ip-user-mapping></user></show>";
/// Configured User-ID agents and their connection state.
const CMD_AGENT_STATE: &str =
    "<show><user><user-id-agent><state><all></all></state></user-id-agent></user></show>";
/// Group membership learned from the directory.
const CMD_GROUP_MAPPING: &str = "<show><user><group-mapping><all></all></group-mapping></user></show>";
/// Statistics on the mapping table (capacity, counts).
const CMD_IP_USER_MAPPING_STATS: &str =
    "<show><user><ip-user-mapping-mp><all></all></ip-user-mapping-mp></user></show>";

async fn client_for(
    state: &State<'_, Arc<PaGenState>>,
    connection_id: Option<&str>,
) -> Result<PaloAltoClient, String> {
    crate::commands::cntrl::get_client_for(state, connection_id).await
}

/// Parse PAN-OS `<entry>` rows into JSON objects.
///
/// Shares the approach used in `commands/routing.rs`: these operational
/// responses are flat tabular data, so a generic entry walker beats a bespoke
/// struct per command.
fn parse_entries(xml: &str) -> Vec<Value> {
    use quick_xml::events::Event;
    use quick_xml::Reader;

    let mut reader = Reader::from_str(xml);
    reader.trim_text(true);

    let mut entries = Vec::new();
    let mut current: Option<serde_json::Map<String, Value>> = None;
    let mut field: Option<String> = None;
    let mut depth = 0usize;
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if name == "entry" {
                    current = Some(serde_json::Map::new());
                    depth = 0;
                } else if current.is_some() {
                    depth += 1;
                    if depth == 1 {
                        field = Some(name);
                    }
                }
            }
            Ok(Event::Text(t)) => {
                if let (Some(map), Some(f)) = (current.as_mut(), field.as_ref()) {
                    let text = t.unescape().unwrap_or_default().to_string();
                    if !text.is_empty() {
                        map.insert(f.clone(), Value::String(text));
                    }
                }
            }
            Ok(Event::End(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if name == "entry" {
                    if let Some(map) = current.take() {
                        if !map.is_empty() {
                            entries.push(Value::Object(map));
                        }
                    }
                } else if current.is_some() {
                    if depth == 1 {
                        field = None;
                    }
                    depth = depth.saturating_sub(1);
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
        buf.clear();
    }
    entries
}

// ============================================================================
// Commands
// ============================================================================

/// Current IP→user mappings, with a breakdown by learning source.
///
/// The `source` field matters operationally: a mapping learned from a
/// captive portal expires differently from one learned via an agent or
/// syslog, and stale mappings are the usual cause of user-based rules
/// failing to match.
#[tauri::command]
pub async fn cntrl_userid_mappings(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: Option<String>,
) -> Result<Value, String> {
    let client = client_for(&state, connection_id.as_deref()).await?;

    let xml = match &device_serial {
        Some(serial) => client
            .execute_op_command_with_target(CMD_IP_USER_MAPPING, serial)
            .await
            .map_err(|e| format!("Failed to fetch IP-user mappings: {}", e))?,
        None => client
            .execute_op_command(CMD_IP_USER_MAPPING)
            .await
            .map_err(|e| format!("Failed to fetch IP-user mappings: {}", e))?,
    };

    let rows = parse_entries(&xml);

    let mut by_source: HashMap<String, usize> = HashMap::new();
    let mut domains: HashMap<String, usize> = HashMap::new();
    for r in &rows {
        let src = r
            .get("type")
            .or_else(|| r.get("source"))
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");
        *by_source.entry(src.to_string()).or_insert(0) += 1;

        // PAN-OS reports users as DOMAIN\user; the domain split shows whether
        // one directory is contributing everything.
        if let Some(user) = r.get("user").and_then(|v| v.as_str()) {
            let domain = user.split('\\').next().filter(|d| *d != user).unwrap_or("(none)");
            *domains.entry(domain.to_string()).or_insert(0) += 1;
        }
    }

    Ok(json!({
        "mappings": rows,
        "total": rows.len(),
        "by_source": by_source,
        "by_domain": domains,
    }))
}

/// User-ID agent state — which agents are configured and connected.
///
/// A disconnected agent is the single most common cause of user-based policy
/// silently ceasing to match.
#[tauri::command]
pub async fn cntrl_userid_agents(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: Option<String>,
) -> Result<Value, String> {
    let client = client_for(&state, connection_id.as_deref()).await?;

    let xml = match &device_serial {
        Some(serial) => client
            .execute_op_command_with_target(CMD_AGENT_STATE, serial)
            .await
            .map_err(|e| format!("Failed to fetch User-ID agent state: {}", e))?,
        None => client
            .execute_op_command(CMD_AGENT_STATE)
            .await
            .map_err(|e| format!("Failed to fetch User-ID agent state: {}", e))?,
    };

    let agents = parse_entries(&xml);
    let connected = agents
        .iter()
        .filter(|a| {
            a.get("status")
                .or_else(|| a.get("state"))
                .and_then(|v| v.as_str())
                .map(|s| {
                    let s = s.to_lowercase();
                    s.contains("conn") && !s.contains("not")
                })
                .unwrap_or(false)
        })
        .count();

    Ok(json!({
        "agents": agents,
        "total": agents.len(),
        "connected": connected,
        "disconnected": agents.len().saturating_sub(connected),
        // An empty list is not an error: User-ID can be fed by syslog or the
        // XML API with no agent configured at all.
        "agentless": agents.is_empty(),
    }))
}

/// Directory group mappings known to User-ID.
#[tauri::command]
pub async fn cntrl_userid_groups(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: Option<String>,
) -> Result<Value, String> {
    let client = client_for(&state, connection_id.as_deref()).await?;

    let xml = match &device_serial {
        Some(serial) => client
            .execute_op_command_with_target(CMD_GROUP_MAPPING, serial)
            .await
            .map_err(|e| format!("Failed to fetch group mappings: {}", e))?,
        None => client
            .execute_op_command(CMD_GROUP_MAPPING)
            .await
            .map_err(|e| format!("Failed to fetch group mappings: {}", e))?,
    };

    let groups = parse_entries(&xml);
    Ok(json!({ "groups": groups, "total": groups.len() }))
}

/// Every user and group User-ID knows about, aggregated across sources.
///
/// Delegates to the client's existing multi-source aggregation, which merges
/// IP mappings, group mappings, group lists and agent state.
#[tauri::command]
pub async fn cntrl_userid_directory(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let client = client_for(&state, connection_id.as_deref()).await?;

    let entries = client
        .get_user_id_entries()
        .await
        .map_err(|e| format!("Failed to fetch User-ID directory: {}", e))?;

    let mut by_type: HashMap<String, usize> = HashMap::new();
    for e in &entries {
        *by_type.entry(e.r#type.clone()).or_insert(0) += 1;
    }

    Ok(json!({
        "entries": entries,
        "total": entries.len(),
        "by_type": by_type,
    }))
}

/// Mapping-table statistics and overall User-ID health.
#[tauri::command]
pub async fn cntrl_userid_stats(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let client = client_for(&state, connection_id.as_deref()).await?;

    // Best-effort: a Panorama without User-ID configured answers with an error
    // for these, which is a legitimate state rather than a failure.
    let active_users = client.get_active_user_count().await.unwrap_or(0);
    let stats_rows = client
        .execute_op_command(CMD_IP_USER_MAPPING_STATS)
        .await
        .map(|x| parse_entries(&x))
        .unwrap_or_default();

    Ok(json!({
        "active_users": active_users,
        "mapping_table": stats_rows,
    }))
}

/// Security rules that depend on User-ID, i.e. carry a `source-user`.
///
/// This is what makes agent health actionable: it names the rules that stop
/// matching when User-ID degrades.
#[tauri::command]
pub async fn cntrl_userid_dependent_rules(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: Option<String>,
) -> Result<Value, String> {
    let client = client_for(&state, connection_id.as_deref()).await?;
    let device_group = device_group.unwrap_or_else(|| "shared".to_string());

    let rules = client
        .get_security_rules(Some(&device_group))
        .await
        .map_err(|e| format!("Failed to get security rules: {}", e))?;

    let mut dependent = Vec::new();
    for r in &rules {
        // `source-user` may be absent, `any`, or a member list. Only an explicit
        // non-`any` value creates a User-ID dependency.
        let users = r.get("source-user");
        let members: Vec<String> = match users {
            Some(v) => {
                let inner = v.get("member").unwrap_or(v);
                match inner {
                    Value::Array(a) => {
                        a.iter().filter_map(|x| x.as_str().map(String::from)).collect()
                    }
                    Value::String(s) => vec![s.clone()],
                    _ => Vec::new(),
                }
            }
            None => Vec::new(),
        };

        let meaningful: Vec<String> = members
            .into_iter()
            .filter(|m| !m.eq_ignore_ascii_case("any"))
            .collect();

        if !meaningful.is_empty() {
            dependent.push(json!({
                "name": r.get("@name").and_then(|v| v.as_str()).unwrap_or("unnamed"),
                "source_users": meaningful,
                "action": r.get("action").and_then(|v| v.as_str()).unwrap_or("—"),
                "disabled": r.get("disabled").and_then(|v| v.as_str()) == Some("yes"),
            }));
        }
    }

    Ok(json!({
        "device_group": device_group,
        "rules": dependent,
        "dependent_count": dependent.len(),
        "total_rules": rules.len(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAPPING_XML: &str = r#"
        <response status="success"><result>
          <entry><ip>10.1.1.5</ip><user>CORP\alice</user><type>AD</type></entry>
          <entry><ip>10.1.1.6</ip><user>CORP\bob</user><type>captive-portal</type></entry>
          <entry><ip>10.1.1.7</ip><user>standalone</user><type>AD</type></entry>
        </result></response>"#;

    #[test]
    fn parses_ip_user_mapping_entries() {
        let rows = parse_entries(MAPPING_XML);
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0]["ip"], "10.1.1.5");
        assert_eq!(rows[1]["type"], "captive-portal");
    }

    #[test]
    fn domain_split_handles_users_without_a_domain() {
        // `CORP\alice` yields CORP; a bare `standalone` must not be reported as
        // its own domain, or the breakdown implies directories that don't exist.
        let rows = parse_entries(MAPPING_XML);
        let mut domains: HashMap<String, usize> = HashMap::new();
        for r in &rows {
            if let Some(user) = r.get("user").and_then(|v| v.as_str()) {
                let d = user.split('\\').next().filter(|d| *d != user).unwrap_or("(none)");
                *domains.entry(d.to_string()).or_insert(0) += 1;
            }
        }
        assert_eq!(domains.get("CORP"), Some(&2));
        assert_eq!(domains.get("(none)"), Some(&1));
    }

    #[test]
    fn empty_response_is_not_an_error() {
        assert!(parse_entries("<response><result/></response>").is_empty());
        assert!(parse_entries("").is_empty());
    }
}
