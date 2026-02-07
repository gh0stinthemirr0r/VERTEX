//! Deep routing inspection for the Routing workspace (W5).
//!
//! `pa/route_sentry.rs` provides typed routing tables, BGP/OSPF neighbour
//! parsing, health scoring, flap and drift detection. This module adds the
//! layers it does not cover — the detail a network engineer needs when the
//! firewalls *are* the routers:
//!
//!   * BGP  — per-peer detail, RIB-in / RIB-out (received vs advertised NLRI),
//!            peer-group configuration, and adjacency state transitions.
//!   * OSPF — interfaces, areas, and the link-state database.
//!   * Policy — route maps, redistribution profiles, filter lists, and the
//!            import/export rules that decide what actually gets advertised.
//!
//! Everything here is read-only. Routing changes go through Policy Forge.
//!
//! ## Why raw op-commands
//!
//! `PaloAltoClient` exposes only three routing helpers, all of which return
//! pre-parsed `Vec<Value>`. The detail below has no helper, so these issue the
//! PAN-OS operational commands directly via `execute_op_command_with_target`
//! and parse the XML here. Route maps and redistribution live in the *config*,
//! not the runtime state, so those use `config_get_xml` against an XPath.

use std::collections::HashMap;
use std::sync::Arc;

use serde_json::{json, Value};
use tauri::State;

use crate::commands::pagen::PaGenState;
use crate::pa::paloalto::PaloAltoClient;

// ============================================================================
// Operational commands
// ============================================================================

/// BGP peer detail — richer than `summary`, includes timers and capabilities.
const CMD_BGP_PEER: &str =
    "<show><routing><protocol><bgp><peer></peer></bgp></protocol></routing></show>";
/// Prefixes this device has *received* from its peers.
const CMD_BGP_RIB_IN: &str =
    "<show><routing><protocol><bgp><rib-in></rib-in></bgp></protocol></routing></show>";
/// Prefixes this device is *advertising*.
const CMD_BGP_RIB_OUT: &str =
    "<show><routing><protocol><bgp><rib-out></rib-out></bgp></protocol></routing></show>";
/// Local BGP RIB — the best-path table before FIB installation.
const CMD_BGP_LOC_RIB: &str =
    "<show><routing><protocol><bgp><loc-rib></loc-rib></bgp></protocol></routing></show>";
/// Peer-group membership and shared policy.
const CMD_BGP_PEER_GROUP: &str =
    "<show><routing><protocol><bgp><peer-group></peer-group></bgp></protocol></routing></show>";

/// OSPF interfaces — cost, type, state, hello/dead timers.
const CMD_OSPF_INTERFACE: &str =
    "<show><routing><protocol><ospf><interface></interface></ospf></protocol></routing></show>";
/// OSPF areas — type, LSA counts, border routers.
const CMD_OSPF_AREA: &str =
    "<show><routing><protocol><ospf><area></area></ospf></protocol></routing></show>";
/// OSPF link-state database.
const CMD_OSPF_LSDB: &str =
    "<show><routing><protocol><ospf><dumplsdb></dumplsdb></ospf></protocol></routing></show>";

/// Routing capacity/resource utilisation — FIB and RIB limits.
const CMD_ROUTING_RESOURCE: &str = "<show><routing><resource></resource></routing></show>";
/// Forwarding table as actually programmed.
const CMD_ROUTING_FIB: &str = "<show><routing><fib></fib></routing></show>";

// ============================================================================
// Helpers
// ============================================================================

async fn client_for(
    state: &State<'_, Arc<PaGenState>>,
    connection_id: Option<&str>,
) -> Result<PaloAltoClient, String> {
    crate::commands::cntrl::get_client_for(state, connection_id).await
}

/// Run an op-command against a device and return the raw XML.
///
/// A device with a protocol disabled answers with an error rather than an empty
/// result, so callers that treat "not configured" as normal use
/// [`op_optional`] instead.
async fn op(client: &PaloAltoClient, cmd: &str, serial: &str) -> Result<String, String> {
    client
        .execute_op_command_with_target(cmd, serial)
        .await
        .map_err(|e| format!("op-command failed: {}", e))
}

/// Like [`op`] but maps a failure to `None` — for protocols that may not be
/// configured on a given device.
async fn op_optional(client: &PaloAltoClient, cmd: &str, serial: &str) -> Option<String> {
    client.execute_op_command_with_target(cmd, serial).await.ok()
}

/// Flatten PAN-OS `<entry>` elements into JSON objects.
///
/// PAN-OS op-command responses nest results under
/// `<response><result><entry>…</entry></result></response>` with a flat set of
/// child elements per entry. This walks the XML and yields one map per entry,
/// which is sufficient for the tabular routing outputs and avoids a bespoke
/// struct per command.
fn parse_entries(xml: &str) -> Vec<Value> {
    use quick_xml::events::Event;
    use quick_xml::Reader;

    let mut reader = Reader::from_str(xml);
    // quick-xml 0.31 API — `config_mut()` arrived in 0.32.
    reader.trim_text(true);

    let mut entries = Vec::new();
    let mut current: Option<serde_json::Map<String, Value>> = None;
    let mut field: Option<String> = None;
    let mut depth_in_entry = 0usize;
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let name = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if name == "entry" {
                    current = Some(serde_json::Map::new());
                    depth_in_entry = 0;
                } else if current.is_some() {
                    depth_in_entry += 1;
                    // Only capture direct children; deeper nesting is rare in
                    // these outputs and would need a schema to model well.
                    if depth_in_entry == 1 {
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
                    if depth_in_entry == 1 {
                        field = None;
                    }
                    depth_in_entry = depth_in_entry.saturating_sub(1);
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

/// Case-insensitive field lookup across the naming variants PAN-OS uses
/// (`peer-address` vs `peer_address` vs `peerAddress`).
fn field<'a>(v: &'a Value, names: &[&str]) -> Option<&'a str> {
    let obj = v.as_object()?;
    for n in names {
        if let Some(s) = obj.get(*n).and_then(|x| x.as_str()) {
            return Some(s);
        }
        // Both sides must be lowercased, or a camelCase search term like
        // `peerAddress` never matches the `peer-address` key it is meant to find.
        let norm = n.to_lowercase().replace(['-', '_'], "");
        for (k, val) in obj.iter() {
            if k.to_lowercase().replace(['-', '_'], "") == norm {
                if let Some(s) = val.as_str() {
                    return Some(s);
                }
            }
        }
    }
    None
}

// ============================================================================
// BGP
// ============================================================================

/// Full BGP picture for a device: peers, peer-groups, and RIB counts.
#[tauri::command]
pub async fn routing_bgp_detail(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: String,
) -> Result<Value, String> {
    let client = client_for(&state, connection_id.as_deref()).await?;

    let peers_xml = op(&client, CMD_BGP_PEER, &device_serial).await?;
    let peers = parse_entries(&peers_xml);

    let peer_groups = op_optional(&client, CMD_BGP_PEER_GROUP, &device_serial)
        .await
        .map(|x| parse_entries(&x))
        .unwrap_or_default();

    // Adjacency health rollup — the number an operator checks first.
    let mut established = 0usize;
    let mut down = 0usize;
    let mut flapping = 0usize;
    for p in &peers {
        let st = field(p, &["status", "state"]).unwrap_or("").to_lowercase();
        if st.contains("establ") {
            established += 1;
        } else {
            down += 1;
        }
        // A peer with connection drops but currently up has flapped.
        let drops: i64 = field(p, &["connect-drop", "connection-drops", "flap-count"])
            .and_then(|s| s.parse().ok())
            .unwrap_or(0);
        if drops > 0 && st.contains("establ") {
            flapping += 1;
        }
    }

    Ok(json!({
        "device_serial": device_serial,
        "peers": peers,
        "peer_groups": peer_groups,
        "adjacency": {
            "total": peers.len(),
            "established": established,
            "down": down,
            "flapped": flapping,
        },
    }))
}

/// BGP RIB views: received (rib-in), advertised (rib-out), and best-path
/// (loc-rib). These are what prove whether a prefix is actually being exchanged.
#[tauri::command]
pub async fn routing_bgp_rib(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: String,
    view: Option<String>,
) -> Result<Value, String> {
    let client = client_for(&state, connection_id.as_deref()).await?;

    let which = view.as_deref().unwrap_or("all").to_lowercase();
    let mut out = serde_json::Map::new();
    out.insert("device_serial".into(), json!(device_serial));

    if which == "all" || which == "in" {
        let x = op_optional(&client, CMD_BGP_RIB_IN, &device_serial).await;
        let rows = x.map(|s| parse_entries(&s)).unwrap_or_default();
        out.insert("rib_in_count".into(), json!(rows.len()));
        out.insert("rib_in".into(), Value::Array(rows));
    }
    if which == "all" || which == "out" {
        let x = op_optional(&client, CMD_BGP_RIB_OUT, &device_serial).await;
        let rows = x.map(|s| parse_entries(&s)).unwrap_or_default();
        out.insert("rib_out_count".into(), json!(rows.len()));
        out.insert("rib_out".into(), Value::Array(rows));
    }
    if which == "all" || which == "loc" {
        let x = op_optional(&client, CMD_BGP_LOC_RIB, &device_serial).await;
        let rows = x.map(|s| parse_entries(&s)).unwrap_or_default();
        out.insert("loc_rib_count".into(), json!(rows.len()));
        out.insert("loc_rib".into(), Value::Array(rows));
    }

    Ok(Value::Object(out))
}

// ============================================================================
// OSPF
// ============================================================================

/// OSPF interfaces, areas, and adjacency rollup.
#[tauri::command]
pub async fn routing_ospf_detail(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: String,
) -> Result<Value, String> {
    let client = client_for(&state, connection_id.as_deref()).await?;

    let interfaces = op_optional(&client, CMD_OSPF_INTERFACE, &device_serial)
        .await
        .map(|x| parse_entries(&x))
        .unwrap_or_default();
    let areas = op_optional(&client, CMD_OSPF_AREA, &device_serial)
        .await
        .map(|x| parse_entries(&x))
        .unwrap_or_default();

    Ok(json!({
        "device_serial": device_serial,
        "interfaces": interfaces,
        "areas": areas,
        "interface_count": interfaces.len(),
        "area_count": areas.len(),
    }))
}

/// OSPF link-state database.
///
/// The LSDB is how you prove why a route is (or is not) present: a missing
/// Type-5 external or a summarised Type-3 explains most "route not appearing"
/// investigations.
#[tauri::command]
pub async fn routing_ospf_lsdb(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: String,
) -> Result<Value, String> {
    let client = client_for(&state, connection_id.as_deref()).await?;
    let rows = op_optional(&client, CMD_OSPF_LSDB, &device_serial)
        .await
        .map(|x| parse_entries(&x))
        .unwrap_or_default();

    // Group by LSA type so the UI can present the database by class.
    let mut by_type: HashMap<String, usize> = HashMap::new();
    for r in &rows {
        let t = field(r, &["type", "lsa-type"]).unwrap_or("unknown").to_string();
        *by_type.entry(t).or_insert(0) += 1;
    }

    Ok(json!({
        "device_serial": device_serial,
        "lsa_count": rows.len(),
        "by_type": by_type,
        "lsdb": rows,
    }))
}

// ============================================================================
// Routing policy — route maps, redistribution, filters
// ============================================================================

/// XPath to a virtual router's routing policy, where route maps live.
fn vr_policy_xpath(vr: &str) -> String {
    format!(
        "/config/devices/entry[@name='localhost.localdomain']\
         /network/virtual-router/entry[@name='{}']",
        vr
    )
}

/// Route maps, redistribution profiles, and BGP import/export rules.
///
/// These are configuration, not runtime state — they decide *what* is
/// advertised and redistributed, which is usually the actual cause when a
/// prefix is missing despite a healthy adjacency.
#[tauri::command]
pub async fn routing_policy(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    virtual_router: String,
) -> Result<Value, String> {
    let client = client_for(&state, connection_id.as_deref()).await?;

    let xml = client
        .config_get_xml(&vr_policy_xpath(&virtual_router))
        .await
        .map_err(|e| format!("Failed to read virtual-router config: {}", e))?;

    // Redistribution profiles control IGP<->BGP leaking.
    let redist = extract_section(&xml, "redist-profile");
    // BGP policy import/export rules are the route-map equivalent on PAN-OS.
    let import_rules = extract_section(&xml, "import");
    let export_rules = extract_section(&xml, "export");
    let filter_lists = extract_section(&xml, "filter-list");
    let aggregate = extract_section(&xml, "aggregate");

    Ok(json!({
        "virtual_router": virtual_router,
        "redistribution_profiles": redist,
        "bgp_import_rules": import_rules,
        "bgp_export_rules": export_rules,
        "filter_lists": filter_lists,
        "aggregation_rules": aggregate,
        "summary": {
            "redistribution_profiles": redist.len(),
            "import_rules": import_rules.len(),
            "export_rules": export_rules.len(),
            "filter_lists": filter_lists.len(),
        }
    }))
}

/// Pull the `<entry>` children of a named section out of a config XML blob.
fn extract_section(xml: &str, section: &str) -> Vec<Value> {
    // Locate `<section>` and take everything to its matching close tag, then
    // reuse the entry parser. Nested identically-named sections are not
    // expected inside a single virtual-router config.
    let open = format!("<{}>", section);
    let close = format!("</{}>", section);
    let Some(start) = xml.find(&open) else {
        return Vec::new();
    };
    let after = start + open.len();
    let Some(end_rel) = xml[after..].find(&close) else {
        return Vec::new();
    };
    parse_entries(&xml[after..after + end_rel])
}

// ============================================================================
// Capacity
// ============================================================================

/// Routing resource utilisation and the programmed forwarding table.
///
/// Platform FIB limits are a real operational ceiling when a firewall carries a
/// full or partial internet table; this surfaces headroom before it bites.
#[tauri::command]
pub async fn routing_capacity(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: String,
    include_fib: Option<bool>,
) -> Result<Value, String> {
    let client = client_for(&state, connection_id.as_deref()).await?;

    let resource = op_optional(&client, CMD_ROUTING_RESOURCE, &device_serial)
        .await
        .map(|x| parse_entries(&x))
        .unwrap_or_default();

    let fib = if include_fib.unwrap_or(false) {
        op_optional(&client, CMD_ROUTING_FIB, &device_serial)
            .await
            .map(|x| parse_entries(&x))
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    Ok(json!({
        "device_serial": device_serial,
        "resource": resource,
        "fib_entry_count": fib.len(),
        "fib": fib,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
        <response status="success"><result>
          <entry>
            <peer>edge-01</peer>
            <peer-address>203.0.113.5</peer-address>
            <status>Established</status>
            <connect-drop>2</connect-drop>
          </entry>
          <entry>
            <peer>edge-02</peer>
            <peer-address>203.0.113.6</peer-address>
            <status>Active</status>
            <connect-drop>0</connect-drop>
          </entry>
        </result></response>"#;

    #[test]
    fn parses_entries_from_panos_response() {
        let rows = parse_entries(SAMPLE);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0]["peer"], "edge-01");
        assert_eq!(rows[1]["status"], "Active");
    }

    #[test]
    fn field_lookup_tolerates_naming_variants() {
        let rows = parse_entries(SAMPLE);
        // `peer-address` should resolve via any of these spellings.
        assert_eq!(field(&rows[0], &["peer_address"]), Some("203.0.113.5"));
        assert_eq!(field(&rows[0], &["peerAddress"]), Some("203.0.113.5"));
        assert_eq!(field(&rows[0], &["peer-address"]), Some("203.0.113.5"));
    }

    #[test]
    fn empty_or_malformed_xml_yields_no_entries() {
        assert!(parse_entries("").is_empty());
        assert!(parse_entries("<response><result/></response>").is_empty());
        assert!(parse_entries("<not-xml").is_empty());
    }

    #[test]
    fn extract_section_returns_only_that_section() {
        let xml = r#"<vr><import><entry><name>a</name></entry></import>
                     <export><entry><name>b</name></entry></export></vr>"#;
        let imp = extract_section(xml, "import");
        let exp = extract_section(xml, "export");
        assert_eq!(imp.len(), 1);
        assert_eq!(imp[0]["name"], "a");
        assert_eq!(exp.len(), 1);
        assert_eq!(exp[0]["name"], "b");
        assert!(extract_section(xml, "missing").is_empty());
    }
}
