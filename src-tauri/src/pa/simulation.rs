use crate::shared::models::*;
use crate::database::Database;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;
use tauri::State;
use tracing::info;

// Main simulation engine for Phase 4
#[derive(Debug, Clone)]
pub struct SimulationEngine {
    db: Database,
}

// ============================================================================
// PHANTOM — In-memory packet policy simulator
// (self-contained; no DB. Drives the Phantom frontend.)
// ============================================================================

/// A loaded firewall configuration held in memory for packet simulation.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PhantomConfig {
    pub hostname: String,
    pub security_rules: Vec<Value>,
    pub nat_rules: Vec<Value>,
    pub zones: Vec<Value>,
    pub address_objects: Vec<Value>,
    pub address_groups: Vec<Value>,
    pub service_objects: Vec<Value>,
}

/// Per-connection in-memory store of loaded Phantom configs.
/// Keyed by the PA-GEN connection id (so multi-firewall sims don't collide).
#[derive(Default)]
pub struct PhantomState {
    pub configs: RwLock<HashMap<String, PhantomConfig>>,
}

/// Evaluate a single packet against the loaded config, returning the full
/// processing-path result the Phantom frontend renders.
pub fn simulate_packet(config: &PhantomConfig, flow: &Value) -> Value {
    let start = std::time::Instant::now();
    let src_ip = flow.get("source_ip").and_then(|v| v.as_str()).unwrap_or("0.0.0.0");
    let dst_ip = flow.get("destination_ip").and_then(|v| v.as_str()).unwrap_or("0.0.0.0");
    let dport = flow.get("destination_port").and_then(|v| v.as_u64()).unwrap_or(0) as u16;
    let proto = flow.get("protocol").and_then(|v| v.as_str()).unwrap_or("tcp");
    let app = flow.get("application").and_then(|v| v.as_str()).unwrap_or("unknown");
    let src_zone_hint = flow.get("source_zone").and_then(|v| v.as_str());
    let dst_zone_hint = flow.get("destination_zone").and_then(|v| v.as_str());

    let mut processing_path: Vec<Value> = Vec::new();

    // ── Stage 1: Zone resolution ───────────────────────────────────────────
    let (src_zone, dst_zone) = resolve_zones(config, src_ip, dst_ip, src_zone_hint, dst_zone_hint);
    processing_path.push(json!({
        "order": 1,
        "stage": "ZoneResolution",
        "result": format!("{} -> {}", src_zone, dst_zone),
        "details": format!("Source {} in zone '{}', destination {} in zone '{}'", src_ip, src_zone, dst_ip, dst_zone),
    }));

    // ── Stage 2: Destination NAT (before security) ─────────────────────────
    let (nat_dst, nat_dport, dnat_rule) = evaluate_destination_nat(config, dst_ip, dport, &dst_zone);
    if dnat_rule.is_some() {
        processing_path.push(json!({
            "order": 2,
            "stage": "NatDestination",
            "result": format!("{}:{} -> {}:{}", dst_ip, dport, nat_dst, nat_dport),
            "details": format!("Matched DNAT rule: {}", dnat_rule.as_ref().unwrap()),
        }));
    } else {
        processing_path.push(json!({
            "order": 2,
            "stage": "NatDestination",
            "result": "No destination NAT",
            "details": null,
        }));
    }

    // ── Stage 3: Security policy evaluation ────────────────────────────────
    let (sec_match, sec_action, sec_rule, sec_index) =
        evaluate_security_policy(config, &src_zone, &dst_zone, src_ip, &nat_dst, proto, nat_dport, app);
    processing_path.push(json!({
        "order": 3,
        "stage": "SecurityPolicy",
        "result": if sec_match { format!("Matched rule '{}' -> {}", sec_rule, sec_action) } else { "Implicit deny".to_string() },
        "details": if sec_match { format!("Rule #{}: {}", sec_index, sec_rule) } else { "No rule matched; default deny".to_string() },
    }));

    // ── Stage 4: Source NAT (after security) ───────────────────────────────
    let (snat_ip, snat_rule) = if sec_action == "allow" {
        evaluate_source_nat(config, src_ip, &src_zone, &nat_dst)
    } else {
        (None, None)
    };
    if snat_rule.is_some() {
        processing_path.push(json!({
            "order": 4,
            "stage": "NatSource",
            "result": format!("{} -> {}", src_ip, snat_ip.as_ref().unwrap()),
            "details": format!("Matched SNAT rule: {}", snat_rule.as_ref().unwrap()),
        }));
    } else {
        processing_path.push(json!({
            "order": 4,
            "stage": "NatSource",
            "result": "No source NAT",
            "details": null,
        }));
    }

    // ── Stage 5: App-ID (heuristic — real App-ID needs DPI) ────────────────
    processing_path.push(json!({
        "order": 5,
        "stage": "AppIdLookup",
        "result": app.to_string(),
        "details": "Application inferred from port/flow input (DPI not available in simulation)",
    }));

    // ── Stage 6: Egress ────────────────────────────────────────────────────
    processing_path.push(json!({
        "order": 6,
        "stage": "Egress",
        "result": if sec_action == "allow" { "Forwarded" } else { "Dropped" },
        "details": if sec_action == "allow" { format!("Egress via {} zone", dst_zone) } else { "Packet dropped by security policy".to_string() },
    }));

    let verdict = if sec_action == "allow" { "ALLOW" } else { "DENY" };
    let elapsed_us = start.elapsed().as_micros() as u64;

    json!({
        "verdict": verdict,
        "simulation_time_us": elapsed_us,
        "source_zone": src_zone,
        "destination_zone": dst_zone,
        "security_result": {
            "matched": sec_match,
            "action": sec_action,
            "rule": if sec_match { Some(json!({"rule_name": sec_rule, "rule_index": sec_index})) } else { None },
        },
        "nat_result": {
            "has_snat": snat_rule.is_some(),
            "original_source": src_ip,
            "original_source_port": flow.get("source_port").and_then(|v| v.as_u64()).unwrap_or(0),
            "translated_source": snat_ip.unwrap_or_else(|| src_ip.to_string()),
            "translated_source_port": flow.get("source_port").and_then(|v| v.as_u64()).unwrap_or(0),
            "has_dnat": dnat_rule.is_some(),
            "original_destination": dst_ip,
            "original_destination_port": dport,
            "translated_destination": nat_dst,
            "translated_destination_port": nat_dport,
        },
        "app_id_result": {
            "application": app,
            "confidence": if app == "unknown" { 0 } else { 75 },
            "category": "simulated",
            "risk": 2,
        },
        "processing_path": processing_path,
    })
}

// ── Phantom helpers ────────────────────────────────────────────────────────

fn resolve_zones(
    config: &PhantomConfig,
    src_ip: &str,
    dst_ip: &str,
    src_hint: Option<&str>,
    dst_hint: Option<&str>,
) -> (String, String) {
    // Use hints if provided; otherwise first zone that lists the IP's subnet.
    let src_zone = src_hint.map(String::from)
        .or_else(|| find_zone_for_ip(&config.zones, src_ip))
        .unwrap_or_else(|| "untrust".to_string());
    let dst_zone = dst_hint.map(String::from)
        .or_else(|| find_zone_for_ip(&config.zones, dst_ip))
        .unwrap_or_else(|| "trust".to_string());
    (src_zone, dst_zone)
}

fn find_zone_for_ip(zones: &[Value], ip: &str) -> Option<String> {
    for zone in zones {
        let name = zone.get("@name").or_else(|| zone.get("name")).and_then(|v| v.as_str())?;
        // Zones may have a network entry; check if the IP is in any listed subnet.
        if let Some(network) = zone.get("network").and_then(|v| v.as_str()) {
            if network == ip || ip_in_cidr(ip, network) {
                return Some(name.to_string());
            }
        }
        if let Some(members) = zone.get("interface").and_then(|v| v.as_str()) {
            // Interface-only zone; we can't resolve IP→interface without routing,
            // so fall back to name match on the IP's first octet as a rough heuristic.
            let _ = members;
        }
    }
    None
}

fn ip_in_cidr(ip: &str, cidr: &str) -> bool {
    // Lightweight CIDR containment check (IPv4 only; tolerates bare IPs).
    let (net, prefix) = match cidr.split_once('/') {
        Some((n, p)) => (n, p.parse::<u8>().unwrap_or(32)),
        None => (cidr, 32),
    };
    let to_u32 = |s: &str| -> Option<u32> {
        let parts: Vec<&str> = s.split('.').collect();
        if parts.len() != 4 { return None; }
        let mut v = 0u32;
        for &p in &parts {
            v = (v << 8) | p.parse::<u32>().ok()?;
        }
        Some(v)
    };
    let (ip_i, net_i) = match (to_u32(ip), to_u32(net)) {
        (Some(a), Some(b)) => (a, b),
        _ => return false,
    };
    if prefix == 0 { return true; }
    let mask = if prefix == 32 { u32::MAX } else { (!0u32) << (32 - prefix) };
    (ip_i & mask) == (net_i & mask)
}

fn evaluate_destination_nat(
    config: &PhantomConfig,
    dst_ip: &str,
    dport: u16,
    _dst_zone: &str,
) -> (String, u16, Option<String>) {
    for rule in &config.nat_rules {
        let action = rule.get("type").and_then(|v| v.as_str()).unwrap_or("");
        if !action.contains("ipv4") && action != "static-ip" { continue; }
        let to_zone = rule.get("to").and_then(|v| v.as_str()).unwrap_or("any");
        let _ = to_zone;
        let dst_match = rule.get("destination").and_then(|v| v.as_str()).unwrap_or("any");
        let svc = rule.get("service").and_then(|v| v.as_str()).unwrap_or("any");
        if (dst_match == "any" || dst_match == dst_ip) && (svc == "any" || svc.contains(&dport.to_string())) {
            if let (Some(tl_ip), Some(tl_port)) = (
                rule.get("translated-address").or_else(|| rule.get("destination-translated-address")).and_then(|v| v.as_str()),
                rule.get("translated-port").or_else(|| rule.get("destination-translated-port")).and_then(|v| v.as_str()),
            ) {
                let name = rule.get("@name").and_then(|v| v.as_str()).unwrap_or("unnamed").to_string();
                return (tl_ip.to_string(), tl_port.parse::<u16>().unwrap_or(dport), Some(name));
            }
        }
    }
    (dst_ip.to_string(), dport, None)
}

fn evaluate_source_nat(config: &PhantomConfig, src_ip: &str, _src_zone: &str, _dst_ip: &str) -> (Option<String>, Option<String>) {
    for rule in &config.nat_rules {
        let action = rule.get("type").and_then(|v| v.as_str()).unwrap_or("");
        if action != "ipv4" { continue; }
        let from_match = rule.get("from").and_then(|v| v.as_str()).unwrap_or("any");
        let src_match = rule.get("source").and_then(|v| v.as_str()).unwrap_or("any");
        if (from_match == "any") && (src_match == "any" || src_match == src_ip) {
            if let Some(tl) = rule.get("translated-address").or_else(|| rule.get("source-translated-address")).and_then(|v| v.as_str()) {
                let name = rule.get("@name").and_then(|v| v.as_str()).unwrap_or("unnamed").to_string();
                return (Some(tl.to_string()), Some(name));
            }
        }
    }
    (None, None)
}

fn evaluate_security_policy(
    config: &PhantomConfig,
    src_zone: &str,
    dst_zone: &str,
    src_ip: &str,
    dst_ip: &str,
    _proto: &str,
    _dport: u16,
    _app: &str,
) -> (bool, String, String, usize) {
    for (idx, rule) in config.security_rules.iter().enumerate() {
        let disabled = rule.get("disabled").and_then(|v| v.as_str()) == Some("yes");
        if disabled { continue; }

        let from_match = match rule.get("from").and_then(|v| v.as_array()) {
            Some(zones) => zones.iter().any(|z| z.as_str() == Some("any") || z.as_str() == Some(src_zone)),
            None => true,
        };
        let to_match = match rule.get("to").and_then(|v| v.as_array()) {
            Some(zones) => zones.iter().any(|z| z.as_str() == Some("any") || z.as_str() == Some(dst_zone)),
            None => true,
        };
        let src_match = match rule.get("source").and_then(|v| v.as_array()) {
            Some(addrs) => addrs.iter().any(|a| a.as_str() == Some("any") || a.as_str() == Some(src_ip)),
            None => true,
        };
        let dst_match = match rule.get("destination").and_then(|v| v.as_array()) {
            Some(addrs) => addrs.iter().any(|a| a.as_str() == Some("any") || a.as_str() == Some(dst_ip)),
            None => true,
        };

        if from_match && to_match && src_match && dst_match {
            let name = rule.get("@name").and_then(|v| v.as_str()).unwrap_or("unnamed").to_string();
            let action = rule.get("action").and_then(|v| v.as_str()).unwrap_or("allow").to_string();
            return (true, action, name, idx + 1);
        }
    }
    (false, "deny".to_string(), String::new(), 0)
}

// ── Phantom Tauri commands ─────────────────────────────────────────────────

#[tauri::command]
pub async fn phantom_status(
    state: State<'_, Arc<PhantomState>>,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let conn = connection_id.unwrap_or_else(|| "default".to_string());
    let configs = state.configs.read();
    let loaded = configs.contains_key(&conn);
    Ok(json!({ "config_loaded": loaded, "engine_ready": true }))
}

#[tauri::command]
pub async fn phantom_load_config(
    state: State<'_, Arc<PhantomState>>,
    connection_id: Option<String>,
    config: Value,
) -> Result<Value, String> {
    let conn = connection_id.unwrap_or_else(|| "default".to_string());

    // Accept either the raw PAN-OS rule arrays directly, or a wrapper object.
    let hostname = config.get("hostname").and_then(|v| v.as_str()).unwrap_or("loaded-config").to_string();
    let security_rules = extract_array(&config, "security_rules");
    let nat_rules = extract_array(&config, "nat_rules");
    let zones = extract_array(&config, "zones");
    let address_objects = extract_array(&config, "address_objects");
    let address_groups = extract_array(&config, "address_groups");
    let service_objects = extract_array(&config, "service_objects");

    let zone_count = zones.len();
    let rule_count = security_rules.len();

    let phantom_cfg = PhantomConfig {
        hostname: hostname.clone(),
        security_rules,
        nat_rules,
        zones,
        address_objects,
        address_groups,
        service_objects,
    };

    state.configs.write().insert(conn, phantom_cfg);

    Ok(json!({
        "hostname": hostname,
        "security_rules": rule_count,
        "zones": zone_count,
        "status": "loaded",
    }))
}

#[tauri::command]
pub async fn phantom_config_stats(
    state: State<'_, Arc<PhantomState>>,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let conn = connection_id.unwrap_or_else(|| "default".to_string());
    let configs = state.configs.read();
    let cfg = configs.get(&conn);
    Ok(match cfg {
        Some(c) => json!({
            "hostname": c.hostname,
            "security_rules": c.security_rules.len(),
            "zones": c.zones.len(),
        }),
        None => json!({ "hostname": "", "security_rules": 0, "zones": 0 }),
    })
}

#[tauri::command]
pub async fn phantom_zones(
    state: State<'_, Arc<PhantomState>>,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let conn = connection_id.unwrap_or_else(|| "default".to_string());
    let configs = state.configs.read();
    let cfg = configs.get(&conn);
    Ok(match cfg {
        Some(c) => Value::Array(c.zones.iter().map(|z| json!({
            "name": z.get("@name").or_else(|| z.get("name")).and_then(|v| v.as_str()).unwrap_or("unknown"),
        })).collect()),
        None => Value::Array(vec![]),
    })
}

#[tauri::command]
pub async fn phantom_simulate(
    state: State<'_, Arc<PhantomState>>,
    connection_id: Option<String>,
    flow: Value,
) -> Result<Value, String> {
    let conn = connection_id.unwrap_or_else(|| "default".to_string());
    let cfg = {
        let configs = state.configs.read();
        configs.get(&conn).cloned()
    };
    match cfg {
        Some(c) => Ok(simulate_packet(&c, &flow)),
        None => Err("No configuration loaded. Upload a config file first.".to_string()),
    }
}

fn extract_array(config: &Value, key: &str) -> Vec<Value> {
    config.get(key).and_then(|v| v.as_array()).cloned().unwrap_or_default()
}

impl SimulationEngine {
    pub fn new(db: Database) -> Self {
        Self { db }
    }

    // Compile a proposal into candidate snapshots
    pub async fn compile_candidate(
        &self,
        _device_id: i64,
        _name: String,
        _source: String,
        _payload: String,
    ) -> Result<CompileSummary> {
        info!("Compiling candidate proposal '{}' for device {}", _name, _device_id);

        // TODO: Implement actual XML/JSON/Delta parsing
        return Err(anyhow::anyhow!("Compile candidate not yet implemented. Requires XML/JSON/Delta parsing."));
        
        // Real implementation would:
        // 1. Parse payload based on source type (xml/json/delta)
        // 2. Extract configuration objects (security rules, NAT rules, objects)
        // 3. Create proposal record in database
        // 4. Create candidate snapshots by scope and kind
        // 5. Calculate canonical JSON hashes
        // 6. Return compilation summary with actual counts
    }

    // Run simulation comparing current vs candidate
    pub async fn run_simulation(
        &self,
        _device_id: i64,
        proposal_id: i64,
        _sample_spec: SampleSpec,
    ) -> Result<SimSummary> {
        info!("Starting simulation for proposal {} on device {}", proposal_id, _device_id);

        // TODO: Implement actual flow sampling from logs/usage data
        return Err(anyhow::anyhow!("Simulation not yet implemented. Requires flow sampling and policy evaluation."));
        
        // Real implementation would:
        // 1. Sample flows from actual traffic logs or usage data
        // 2. Replay flows through current policy (using actual policy matching)
        // 3. Replay flows through candidate policy (using actual policy matching)
        // 4. Compare results and generate deltas
        // 5. Calculate risk scores based on actual changes
    }

    // Generate semantic diff between current and candidate
    pub async fn get_semantic_diff(&self, device_id: i64, proposal_id: i64) -> Result<SemanticDiff> {
        info!("Generating semantic diff for proposal {} on device {}", proposal_id, device_id);

        // TODO: Implement actual policy comparison logic
        return Err(anyhow::anyhow!("Semantic diff not yet implemented. Requires policy comparison logic."));
        
        // Real implementation would:
        // 1. Load current policy snapshots from database
        // 2. Load candidate policy snapshots from database
        // 3. Compare security rules (added/removed/changed)
        // 4. Compare NAT rules (added/removed/changed)
        // 5. Compare objects (added/removed/changed)
        // 6. Compare topology changes
        // 7. Generate risk highlights based on actual changes
    }

    // Private helper methods
    async fn create_proposal(&self, _device_id: i64, _name: String, _source: String, _payload: String) -> Result<Proposal> {
        // TODO: Implement actual database storage
        return Err(anyhow::anyhow!("Proposal creation not yet implemented. Requires database storage."));
        
        // Real implementation would:
        // 1. Compress payload (gzip)
        // 2. Store in database
        // 3. Return proposal with actual ID from database
    }

    async fn create_candidate_snapshots(&self, _proposal_id: i64) -> Result<Vec<CandidateSnapshot>> {
        // TODO: Implement actual snapshot creation
        return Err(anyhow::anyhow!("Candidate snapshot creation not yet implemented. Requires policy parsing."));
        
        // Real implementation would:
        // 1. Parse proposal payload
        // 2. Extract configuration by scope and kind
        // 3. Generate canonical JSON
        // 4. Calculate SHA256 hash
        // 5. Compress and store in database
        // 6. Return snapshots with actual IDs
    }

    async fn sample_flows(&self, _device_id: i64, _sample_spec: &SampleSpec) -> Result<Vec<PacketHint>> {
        // TODO: Implement actual flow sampling from logs
        return Err(anyhow::anyhow!("Flow sampling not yet implemented. Requires log parsing."));
        
        // Real implementation would:
        // 1. Query traffic logs from device/panorama
        // 2. Filter by sample_spec criteria (time range, zones, etc.)
        // 3. Sample flows according to max_flows limit
        // 4. Return actual PacketHint objects from real traffic
    }

    async fn replay_flows(&self, _flows: &[PacketHint], _device_id: i64, _proposal_id: i64) -> Result<Vec<SimFlowDelta>> {
        // TODO: Implement actual policy evaluation
        return Err(anyhow::anyhow!("Flow replay not yet implemented. Requires policy evaluation engine."));
        
        // Real implementation would:
        // 1. Load current policy from database
        // 2. Load candidate policy from database
        // 3. For each flow:
        //    a. Evaluate against current policy (zone matching, rule matching, action)
        //    b. Evaluate against candidate policy
        //    c. Compare results and create delta
        // 4. Return actual flow deltas
    }

    fn classify_deltas(&self, deltas: &[SimFlowDelta]) -> (usize, usize, usize, usize) {
        let mut newly_permitted = 0;
        let mut newly_denied = 0;
        let mut shifted_rules = 0;
        let mut unchanged = 0;
        
        for delta in deltas {
            match (&delta.cur_action, &delta.cand_action, &delta.cur_rule, &delta.cand_rule) {
                (Some(cur_action), Some(cand_action), Some(cur_rule), Some(cand_rule)) => {
                    if cur_action == "deny" && cand_action == "allow" {
                        newly_permitted += 1;
                    } else if cur_action == "allow" && cand_action == "deny" {
                        newly_denied += 1;
                    } else if cur_action == cand_action && cur_rule != cand_rule {
                        shifted_rules += 1;
                    } else {
                        unchanged += 1;
                    }
                }
                _ => unchanged += 1,
            }
        }
        
        (newly_permitted, newly_denied, shifted_rules, unchanged)
    }

    fn calculate_risk_score(&self, newly_permitted: f64, newly_denied: f64, shifted_rules: f64, total_flows: f64, deltas: &[SimFlowDelta]) -> f64 {
        let settings = SimulatorSettings::default();
        let weights = &settings.risk_weights;
        
        // Calculate ratios
        let permit_ratio = newly_permitted / total_flows;
        let deny_ratio = newly_denied / total_flows;
        let shift_ratio = shifted_rules / total_flows;
        
        // Calculate NAT change ratio
        let nat_changes = deltas.iter().filter(|d| d.nat_flag.as_ref() == Some(&"changed".to_string())).count() as f64;
        let nat_change_ratio = nat_changes / total_flows;
        
        // Base risk score
        let mut risk_score = weights.newly_permitted_weight * permit_ratio.min(1.0)
            + weights.newly_denied_weight * deny_ratio.min(1.0)
            + weights.shifted_rules_weight * shift_ratio.min(1.0)
            + weights.nat_change_weight * nat_change_ratio;
        
        // Apply zone boost for sensitive destinations
        let sensitive_flows = deltas.iter().filter(|d| {
            d.to_zone.as_ref().map_or(false, |zone| settings.sensitive_to_zones.contains(zone))
        }).count() as f64;
        
        if sensitive_flows > 0.0 {
            risk_score *= weights.zone_boost_factor;
        }
        
        // Clamp to 0-100 range
        risk_score.clamp(0.0, 100.0)
    }

    fn get_top_causes(&self, deltas: &[SimFlowDelta]) -> Vec<RuleCause> {
        let mut rule_counts: HashMap<String, (i64, FlowDeltaClass)> = HashMap::new();
        
        for delta in deltas {
            if let Some(cand_rule) = &delta.cand_rule {
                let delta_class = match (&delta.cur_action, &delta.cand_action) {
                    (Some(cur), Some(cand)) if cur == "deny" && cand == "allow" => FlowDeltaClass::NewlyPermitted,
                    (Some(cur), Some(cand)) if cur == "allow" && cand == "deny" => FlowDeltaClass::NewlyDenied,
                    (Some(cur), Some(cand)) if cur == cand => FlowDeltaClass::Shifted,
                    _ => FlowDeltaClass::Unchanged,
                };
                
                rule_counts.entry(cand_rule.clone())
                    .and_modify(|(count, _)| *count += 1)
                    .or_insert((1, delta_class.clone()));
            }
        }
        
        let mut causes: Vec<RuleCause> = rule_counts
            .into_iter()
            .map(|(rule_name, (count, delta_class))| RuleCause {
                rule_name,
                count,
                delta_class,
            })
            .collect();
        
        causes.sort_by(|a, b| b.count.cmp(&a.count));
        causes.truncate(10); // Top 10 causes
        
        causes
    }

    async fn create_sim_run(&self, _device_id: i64, _proposal_id: i64, _sample_spec: &SampleSpec) -> Result<SimRun> {
        // TODO: Implement actual database storage
        return Err(anyhow::anyhow!("Simulation run creation not yet implemented. Requires database storage."));
        
        // Real implementation would:
        // 1. Create record in database
        // 2. Return SimRun with actual ID from database
    }

    async fn store_flow_deltas(&self, _sim_run_id: i64, _deltas: &[SimFlowDelta]) -> Result<()> {
        // TODO: Implement actual database storage
        return Err(anyhow::anyhow!("Flow delta storage not yet implemented. Requires database batch insert."));
        
        // Real implementation would:
        // 1. Batch insert flow deltas to database
        // 2. Associate with sim_run_id
    }

    async fn update_sim_run_results(
        &self,
        _sim_run_id: i64,
        _flows_total: i64,
        _flows_evaluated: i64,
        _newly_permitted: i64,
        _newly_denied: i64,
        _shifted_rules: i64,
        _unchanged: i64,
        _risk_score: f64,
    ) -> Result<()> {
        // TODO: Implement actual database update
        return Err(anyhow::anyhow!("Simulation run update not yet implemented. Requires database update."));
        
        // Real implementation would:
        // 1. Update SimRun record in database
        // 2. Set finished_at timestamp
        // 3. Store all result metrics
    }
}
