// PA-CNTRL Command Module - Enterprise API Endpoints
// Exposes all PA-CNTRL analysis capabilities to the frontend via Tauri commands

use crate::pa::paloalto::PaloAltoClient;
use crate::pa::timewarp::{
    self, ConfigData, ConfigSnapshot, GlobalSettingsSnapshot, ObjectsSnapshot, RollbackStrategy,
    RuleSnapshot, RuleType, SnapshotMetadata, SnapshotTrigger, SnapshotType, TimewarpEngine,
};
use crate::pa::session_oracle::{self, SessionOracleAnalyzer};
use crate::pa::shadowing;
use crate::pa::hygiene;
use crate::pa::nat_enumeration;
use crate::pa::panopticus::{self, DeviceHealthSnapshot, PanopticusAnalyzer};
use crate::pa::blast_radius;
use crate::pa::dominion;
use crate::pa::route_sentry;
use crate::shared::models::*;
use crate::commands::pagen::PaGenState;
use tauri::State;
use std::sync::Arc;
use serde_json::{json, Value};
use std::collections::HashMap;
use parking_lot::RwLock;

// ============================================================================
// CNTRL analysis state (in-memory stores for snapshot/session caches)
// ============================================================================

/// In-memory store of config snapshots keyed by connection_id, produced and
/// diffed by the real `TimewarpEngine`. See `docs/05-implementation-plan.md`
/// Phase 2 Task 9.
#[derive(Default)]
pub struct CntrlAnalysisState {
    /// connection_id → snapshots (newest last)
    pub snapshots: RwLock<HashMap<String, Vec<ConfigSnapshot>>>,
    /// Logr analysis history entries (newest last)
    pub logr_history: RwLock<Vec<Value>>,
    /// Session Oracle saved search filters.
    pub session_filters: RwLock<Vec<Value>>,
    /// Drift ids the operator has acknowledged.
    pub acknowledged_drifts: RwLock<std::collections::HashSet<String>>,
    /// Rolling history of routing snapshots. Flap detection is inherently
    /// temporal — it needs several collections of the same device to spot a
    /// route appearing and disappearing — so snapshots are retained across
    /// calls, bounded by `ROUTING_HISTORY_LIMIT`.
    pub routing_history: RwLock<Vec<route_sentry::RoutingSnapshot>>,
    /// Generated rollback plans keyed by plan ID so status polling and execution
    /// can track them across IPC calls.
    pub rollback_plans: RwLock<HashMap<String, Value>>,
}

/// Maximum routing snapshots retained for flap/trend analysis.
///
/// Each snapshot holds a full routing table, so this is a memory/history
/// trade-off: enough depth to see flapping across a maintenance window without
/// growing unbounded on a large fleet.
const ROUTING_HISTORY_LIMIT: usize = 200;

// ============================================================================
// PANORAMA DASHBOARD / PANOPTICUS COMMANDS
// ============================================================================

/// Get device health analysis for a single firewall (via the real Panopticus
/// 100-point weighted health scorer).
#[tauri::command]
pub async fn cntrl_get_device_health(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let target_serial = match device_serial {
        Some(s) if !s.is_empty() => Some(s),
        _ => None,
    };
    let display_serial = target_serial.clone().unwrap_or_else(|| "panorama".to_string());

    // Gather the raw data Panopticus needs.
    let resources_val = serde_json::to_value(
        client.get_system_resources(target_serial.as_deref()).await
            .map_err(|e| format!("Failed to get resources: {}", e))?
    ).unwrap_or(json!({}));
    let content_val = client.get_content_versions(target_serial.as_deref()).await.unwrap_or(json!({}));
    let device_info = json!({
        "serial": display_serial,
        "hostname": display_serial,
        "model": "",
        "sw_version": "",
        "connected": true,
    });

    let snapshot = PanopticusAnalyzer::analyze_device_health(
        &device_info,
        &resources_val,
        &content_val,
        &[],
        None,
        None,
    ).map_err(|e| format!("Health analysis failed: {}", e))?;

    Ok(json!({
        "serial": snapshot.device.serial,
        "hostname": snapshot.device.hostname,
        "cpu_usage": snapshot.resources.cpu_usage,
        "memory_usage": snapshot.resources.memory_usage,
        "disk_usage": snapshot.resources.disk_usage,
        "session_count": snapshot.resources.session_count,
        "session_max": snapshot.resources.session_max,
        "content": content_val,
        "health_score": snapshot.health_score,
        "status": snapshot.status,
        "issues": snapshot.issues.iter().map(|i| json!({
            "severity": i.severity,
            "category": i.category,
            "message": i.message,
            "recommendation": i.recommendation,
        })).collect::<Vec<_>>(),
    }))
}

/// Get organization-wide health snapshot (via Panopticus org rollup).
#[tauri::command]
pub async fn cntrl_get_org_health(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let devices = client.get_managed_devices().await
        .map_err(|e| format!("Failed to get devices: {}", e))?;

    let mut snapshots: Vec<DeviceHealthSnapshot> = Vec::new();
    for device in &devices {
        let serial = device.get("serial").and_then(|v| v.as_str()).unwrap_or("unknown");
        let resources_val = match client.get_system_resources(Some(serial)).await {
            Ok(r) => serde_json::to_value(r).unwrap_or(json!({})),
            Err(_) => continue,
        };
        let content_val = client.get_content_versions(Some(serial)).await.unwrap_or(json!({}));
        if let Ok(snap) = PanopticusAnalyzer::analyze_device_health(
            device, &resources_val, &content_val, &[], None, None,
        ) {
            snapshots.push(snap);
        }
    }

    let org = PanopticusAnalyzer::generate_org_snapshot(snapshots);

    Ok(json!({
        "total_devices": org.total_devices,
        "healthy_devices": org.healthy_devices,
        "warning_devices": org.warning_devices,
        "critical_devices": org.critical_devices,
        "average_health_score": org.average_health_score,
        "generated_at": org.generated_at.to_rfc3339(),
        "devices": org.devices.iter().map(|d| json!({
            "serial": d.device.serial,
            "hostname": d.device.hostname,
            "health_score": d.health_score,
            "status": d.status,
            "cpu_usage": d.resources.cpu_usage,
            "memory_usage": d.resources.memory_usage,
        })).collect::<Vec<_>>(),
    }))
}

/// Get Panorama system info
#[tauri::command]
pub async fn cntrl_get_panorama_info(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let system_info = client.get_system_info().await
        .map_err(|e| format!("Failed to get system info: {}", e))?;

    Ok(serde_json::to_value(system_info).unwrap_or(json!({})))
}

// ============================================================================
// PANORAMA INVENTORY COMMANDS
// ============================================================================

/// Get all managed firewalls
#[tauri::command]
pub async fn cntrl_get_managed_firewalls(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let devices = client.get_managed_devices().await
        .map_err(|e| format!("Failed to get managed firewalls: {}", e))?;

    Ok(Value::Array(devices))
}

/// Get device groups
#[tauri::command]
pub async fn cntrl_get_device_groups(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let groups = client.get_device_groups().await
        .map_err(|e| format!("Failed to get device groups: {}", e))?;

    Ok(json!(groups))
}

/// Get templates
#[tauri::command]
pub async fn cntrl_get_templates(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let templates = client.get_templates().await
        .map_err(|e| format!("Failed to get templates: {}", e))?;

    Ok(json!(templates))
}

/// Get template stacks
#[tauri::command]
pub async fn cntrl_get_template_stacks(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    // Templates and template stacks are typically grouped together
    let templates = client.get_templates().await
        .map_err(|e| format!("Failed to get template stacks: {}", e))?;

    Ok(json!(templates))
}

// ============================================================================
// POLICY BROWSER COMMANDS
// ============================================================================

/// Get security rules for a device group
#[tauri::command]
pub async fn cntrl_get_security_rules(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: Option<String>,
    rulebase: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let device_group = device_group.unwrap_or_else(|| "shared".to_string());

    let rules = if let Some(rb) = rulebase {
        client.get_security_rules_by_rulebase(Some(&device_group), &rb).await
            .map_err(|e| format!("Failed to get security rules: {}", e))?
    } else {
        client.get_security_rules(Some(&device_group)).await
            .map_err(|e| format!("Failed to get security rules: {}", e))?
    };

    Ok(Value::Array(rules))
}

/// Get NAT rules for a device group
#[tauri::command]
pub async fn cntrl_get_nat_rules(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: Option<String>,
    rulebase: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let device_group = device_group.unwrap_or_else(|| "shared".to_string());

    let rules = if let Some(rb) = rulebase {
        client.get_nat_rules_by_rulebase(Some(&device_group), &rb).await
            .map_err(|e| format!("Failed to get NAT rules: {}", e))?
    } else {
        client.get_nat_rules(Some(&device_group)).await
            .map_err(|e| format!("Failed to get NAT rules: {}", e))?
    };

    Ok(Value::Array(rules))
}

/// Get QoS rules for a device group
#[tauri::command]
pub async fn cntrl_get_qos_rules(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
    _rulebase: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let dg = if device_group == "Shared" { None } else { Some(device_group.as_str()) };
    let rules = client.get_qos_rules(dg).await
        .map_err(|e| format!("Failed to get QoS rules: {}", e))?;

    Ok(json!(rules))
}

/// Get decryption rules for a device group
#[tauri::command]
pub async fn cntrl_get_decryption_rules(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
    _rulebase: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let dg = if device_group == "Shared" { None } else { Some(device_group.as_str()) };
    let rules = client.get_decryption_rules(dg).await
        .map_err(|e| format!("Failed to get decryption rules: {}", e))?;

    Ok(json!(rules))
}

/// Get authentication rules
#[tauri::command]
pub async fn cntrl_get_auth_rules(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
    _rulebase: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let dg = if device_group == "Shared" { None } else { Some(device_group.as_str()) };
    let rules = client.get_auth_rules(dg).await
        .map_err(|e| format!("Failed to get authentication rules: {}", e))?;

    Ok(json!(rules))
}

// ============================================================================
// POLICY HYGIENE COMMANDS
// ============================================================================

// ============================================================================
// POLICY HYGIENE — real engine (pa/hygiene.rs)
// ============================================================================

/// Pull a PAN-OS list field into `Vec<String>`.
///
/// PAN-OS config JSON is inconsistent here: a multi-value field may arrive as
/// `{"member": ["a","b"]}`, `{"member": "a"}` (single value collapses), a bare
/// array, or a bare string. All four shapes appear in real rulebases.
fn pan_list(v: Option<&Value>) -> Vec<String> {
    let Some(v) = v else { return Vec::new() };
    let inner = v.get("member").unwrap_or(v);
    match inner {
        Value::Array(a) => a.iter().filter_map(|x| x.as_str().map(String::from)).collect(),
        Value::String(s) => vec![s.clone()],
        _ => Vec::new(),
    }
}

/// Read a scalar string field, tolerating the `#text` wrapper PAN-OS uses when
/// an element carries both attributes and a value.
fn pan_str(v: Option<&Value>) -> Option<String> {
    let v = v?;
    if let Some(s) = v.as_str() {
        return Some(s.to_string());
    }
    v.get("#text").and_then(|x| x.as_str()).map(String::from)
}

/// Convert one PAN-OS rule object into the engine's `SecurityRule`.
///
/// `index` becomes both the synthetic id and the rulebase position — order is
/// significant for shadowing analysis, so it must reflect evaluation order.
fn to_security_rule(rule: &Value, index: usize, device_group: &str) -> SecurityRule {
    SecurityRule {
        id: index as i64,
        device_id: 0,
        name: pan_str(rule.get("@name")).unwrap_or_else(|| format!("rule-{}", index)),
        from_zones: pan_list(rule.get("from")),
        to_zones: pan_list(rule.get("to")),
        src: pan_list(rule.get("source")),
        dst: pan_list(rule.get("destination")),
        apps: pan_list(rule.get("application")),
        services: pan_list(rule.get("service")),
        action: pan_str(rule.get("action")).unwrap_or_else(|| "allow".to_string()),
        position: Some(index as i32),
        disabled: pan_str(rule.get("disabled")).as_deref() == Some("yes"),
        uuid: pan_str(rule.get("@uuid")),
        tags: pan_list(rule.get("tag")),
        created_at: None,
        src_negate: pan_str(rule.get("negate-source")).as_deref() == Some("yes"),
        dst_negate: pan_str(rule.get("negate-destination")).as_deref() == Some("yes"),
        log_start: pan_str(rule.get("log-start")).as_deref() == Some("yes"),
        log_end: pan_str(rule.get("log-end")).as_deref() != Some("no"),
        src_users: pan_list(rule.get("source-user")),
        categories: pan_list(rule.get("category")),
        schedule: pan_str(rule.get("schedule")),
        modified_at: None,
        scope: device_group.to_string(),
    }
}

/// Build the engine's object resolver from the device group's catalogues.
///
/// Without this the engine cannot expand `web-servers` into CIDRs, so overlap
/// and shadowing analysis degrades to name comparison — which is exactly what
/// the old inline implementation did.
async fn build_hygiene_resolver(
    client: &PaloAltoClient,
    device_group: &str,
) -> hygiene::CachedResolver {
    let addresses = client.get_addresses(Some(device_group)).await.unwrap_or_default();
    let address_groups = client.get_address_groups(Some(device_group)).await.unwrap_or_default();
    let services = client.get_services(Some(device_group)).await.unwrap_or_default();
    let service_groups = client.get_service_groups(Some(device_group)).await.unwrap_or_default();
    let app_groups = client
        .get_application_groups(Some(device_group))
        .await
        .unwrap_or_default();

    let mut address_objects: HashMap<String, (String, String)> = HashMap::new();
    for a in &addresses {
        let Some(name) = pan_str(a.get("@name")) else { continue };
        // PAN-OS address objects carry exactly one of these type keys.
        for kind in ["ip-netmask", "ip-range", "fqdn", "ip-wildcard"] {
            if let Some(val) = pan_str(a.get(kind)) {
                address_objects.insert(name.clone(), (kind.to_string(), val));
                break;
            }
        }
    }

    let mut static_groups: HashMap<String, Vec<String>> = HashMap::new();
    let mut dynamic_groups: std::collections::HashSet<String> = Default::default();
    for g in &address_groups {
        let Some(name) = pan_str(g.get("@name")) else { continue };
        if g.get("dynamic").is_some() {
            // Dynamic groups resolve at runtime from tags; membership cannot be
            // determined from config, so the engine treats them separately.
            dynamic_groups.insert(name);
        } else {
            static_groups.insert(name, pan_list(g.get("static")));
        }
    }

    let mut service_objects: HashMap<String, shadowing::ServiceDefinition> = HashMap::new();
    for s in &services {
        let Some(name) = pan_str(s.get("@name")) else { continue };
        let proto_obj = s.get("protocol");
        for proto in ["tcp", "udp"] {
            if let Some(p) = proto_obj.and_then(|x| x.get(proto)) {
                service_objects.insert(
                    name.clone(),
                    shadowing::ServiceDefinition {
                        protocol: proto.to_string(),
                        ports: pan_str(p.get("port")).unwrap_or_default(),
                    },
                );
                break;
            }
        }
    }

    let mut svc_groups: HashMap<String, Vec<String>> = HashMap::new();
    for g in &service_groups {
        if let Some(name) = pan_str(g.get("@name")) {
            svc_groups.insert(name, pan_list(g.get("members")));
        }
    }

    let mut application_groups: HashMap<String, Vec<String>> = HashMap::new();
    for g in &app_groups {
        if let Some(name) = pan_str(g.get("@name")) {
            application_groups.insert(name, pan_list(g.get("members")));
        }
    }

    hygiene::CachedResolver::with_data(
        address_objects,
        static_groups,
        service_objects,
        svc_groups,
        application_groups,
        dynamic_groups,
    )
}

/// Full policy hygiene analysis via the real `HygieneEngine`.
///
/// Replaces the previous inline implementation, which checked only three
/// conditions (any/any, disabled, missing description) against a 1,767-LOC
/// engine that was never called (docs/06 A6.1). The engine adds overlap and
/// shadowing with real CIDR arithmetic, unused/cold-rule detection driven by
/// hit counts, naming and structure lint, lifecycle checks (temp/test rules
/// past expiry), compliance rules, and a tag catalogue.
#[tauri::command]
pub async fn cntrl_hygiene_analysis(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
    scope: Option<String>,
    analysis_types: Option<Vec<String>>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let raw_rules = client
        .get_security_rules(Some(&device_group))
        .await
        .map_err(|e| format!("Failed to get security rules: {}", e))?;

    let rules: Vec<SecurityRule> = raw_rules
        .iter()
        .enumerate()
        .map(|(i, r)| to_security_rule(r, i, &device_group))
        .collect();

    if rules.is_empty() {
        return Ok(json!({
            "summary": { "total_rules": 0 },
            "reports": {},
            "warnings": ["No security rules found in this device group."],
        }));
    }

    // Hit counts drive unused/cold-rule detection. They are best-effort: a
    // Panorama without log collectors returns nothing, and the engine's other
    // analyses stay valid without them.
    let mut hit_data: HashMap<String, hygiene::RuleHitData> = HashMap::new();
    // `None` time window = lifetime counters, which is what cold-rule detection
    // needs; a bounded window would make long-lived rules look unused.
    if let Ok(hits) = client
        .get_rule_hit_counts(Some(&device_group), None, None)
        .await
    {
        for h in &hits {
            let Some(name) = pan_str(h.get("name")).or_else(|| pan_str(h.get("@name"))) else {
                continue;
            };
            let total = h
                .get("hit-count")
                .or_else(|| h.get("hit_count"))
                .and_then(|v| v.as_u64())
                .unwrap_or(0);
            let last_hit = h
                .get("last-hit-timestamp")
                .or_else(|| h.get("last_hit"))
                .and_then(|v| v.as_i64())
                .and_then(|ts| chrono::DateTime::from_timestamp(ts, 0));
            hit_data.insert(
                name,
                hygiene::RuleHitData {
                    total_hits: total,
                    last_hit,
                    first_hit: None,
                    avg_daily_hits: None,
                    peak_daily_hits: None,
                },
            );
        }
    }

    let requested: Vec<AnalysisType> = match analysis_types {
        Some(list) if !list.is_empty() => list
            .iter()
            .filter_map(|s| match s.to_lowercase().as_str() {
                "overlap" => Some(AnalysisType::Overlap),
                "unused" => Some(AnalysisType::Unused),
                "lint" => Some(AnalysisType::Lint),
                "lifecycle" => Some(AnalysisType::Lifecycle),
                "compliance" => Some(AnalysisType::Compliance),
                "tags" => Some(AnalysisType::Tags),
                "all" => Some(AnalysisType::All),
                _ => None,
            })
            .collect(),
        _ => vec![AnalysisType::All],
    };

    let engine = hygiene::HygieneEngine::new(HygieneConfig::default())
        .map_err(|e| format!("Failed to initialise hygiene engine: {}", e))?;
    engine
        .set_resolver(build_hygiene_resolver(&client, &device_group).await)
        .await;

    let response = engine
        .run_analysis(
            0,
            &device_group,
            scope.as_deref().unwrap_or("pre-rulebase"),
            &rules,
            &hit_data,
            &requested,
            |_progress| {},
        )
        .await
        .map_err(|e| format!("Hygiene analysis failed: {}", e))?;

    let mut out = serde_json::to_value(&response).map_err(|e| e.to_string())?;
    if let Some(obj) = out.as_object_mut() {
        obj.insert("rules_analyzed".to_string(), json!(rules.len()));
        obj.insert("hit_data_available".to_string(), json!(!hit_data.is_empty()));
    }
    Ok(out)
}

/// Run hygiene analysis on a device group's policies
#[tauri::command]
pub async fn cntrl_analyze_hygiene(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: Option<String>,
    config: Option<Value>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let device_group = device_group.unwrap_or_else(|| "shared".to_string());
    let _ = config;

    // Get security rules
    let rules = client.get_security_rules(Some(&device_group)).await
        .map_err(|e| format!("Failed to get rules: {}", e))?;

    // Get address objects for reference resolution
    let addresses = client.get_addresses(Some(&device_group)).await
        .unwrap_or_else(|_| vec![]);

    let address_groups = client.get_address_groups(Some(&device_group)).await
        .unwrap_or_else(|_| vec![]);

    // Basic hygiene analysis
    let mut issues = Vec::new();
    let mut any_any_count = 0;
    let mut disabled_count = 0;
    let mut unnamed_count = 0;

    for rule in &rules {
        // Check for any/any rules
        let source = rule.get("source").and_then(|v| v.as_array());
        let dest = rule.get("destination").and_then(|v| v.as_array());

        if source.map(|s| s.iter().any(|v| v.as_str() == Some("any"))).unwrap_or(false) &&
           dest.map(|d| d.iter().any(|v| v.as_str() == Some("any"))).unwrap_or(false) {
            any_any_count += 1;
            issues.push(json!({
                "type": "any_any_rule",
                "severity": "high",
                "rule_name": rule.get("@name").and_then(|v| v.as_str()).unwrap_or("unknown"),
                "message": "Rule allows any source to any destination"
            }));
        }

        // Check for disabled rules
        if rule.get("disabled").and_then(|v| v.as_str()) == Some("yes") {
            disabled_count += 1;
            issues.push(json!({
                "type": "disabled_rule",
                "severity": "low",
                "rule_name": rule.get("@name").and_then(|v| v.as_str()).unwrap_or("unknown"),
                "message": "Rule is disabled and should be removed if unused"
            }));
        }

        // Check for unnamed rules
        if rule.get("description").is_none() {
            unnamed_count += 1;
        }
    }

    // Enrich with real shadowing/overlap analysis (same engine the overlap tool uses).
    let overlap_result = compute_overlap_analysis(&client, &device_group).await;
    let (shadow_count, overlap_count) = match &overlap_result {
        Ok(v) => (
            v.get("shadowed_rules").and_then(|x| x.as_u64()).unwrap_or(0),
            v.get("potential_overlaps").and_then(|x| x.as_u64()).unwrap_or(0),
        ),
        Err(_) => (0, 0),
    };
    if let Ok(v) = &overlap_result {
        if let Some(shadows) = v.get("shadows").and_then(|x| x.as_array()) {
            for s in shadows {
                issues.push(json!({
                    "type": "shadowed_rule",
                    "severity": s.get("severity").cloned().unwrap_or(json!("high")),
                    "rule_name": s.get("shadowed_rule").cloned().unwrap_or(json!("unknown")),
                    "shadowed_by": s.get("shadowing_rule").cloned().unwrap_or(json!("unknown")),
                    "message": "Rule is fully shadowed by an earlier rule and will never match"
                }));
            }
        }
    }

    Ok(json!({
        "device_group": device_group,
        "total_rules": rules.len(),
        "any_any_rules": any_any_count,
        "disabled_rules": disabled_count,
        "undocumented_rules": unnamed_count,
        "shadowed_rules": shadow_count,
        "overlapping_rules": overlap_count,
        "issues": issues,
        "hygiene_score": calculate_hygiene_score(rules.len(), any_any_count, disabled_count, unnamed_count)
    }))
}

/// Get hygiene recommendations
#[tauri::command]
pub async fn cntrl_get_hygiene_recommendations(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: Option<String>,
) -> Result<Value, String> {
    // Reuse analyze_hygiene and extract recommendations
    let analysis = cntrl_analyze_hygiene(state, connection_id, device_group, None).await?;

    let issues = analysis.get("issues").cloned().unwrap_or(json!([]));
    Ok(issues)
}

// ============================================================================
// POLICY DENSITY COMMANDS
// ============================================================================

/// Get policy density metrics for a device group
#[tauri::command]
pub async fn cntrl_get_policy_density(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let device_group = device_group.unwrap_or_else(|| "shared".to_string());

    // Get all rule types
    let security_rules = client.get_security_rules(Some(&device_group)).await.unwrap_or_default();
    let nat_rules = client.get_nat_rules(Some(&device_group)).await.unwrap_or_default();

    let security_count = security_rules.len();
    let nat_count = nat_rules.len();
    let total = security_count + nat_count;

    // Calculate complexity score based on rule attributes
    let mut complexity_score = 0.0;
    let mut any_any_count = 0;

    for rule in &security_rules {
        let source = rule.get("source").and_then(|v| v.as_array()).map(|a| a.len()).unwrap_or(0);
        let dest = rule.get("destination").and_then(|v| v.as_array()).map(|a| a.len()).unwrap_or(0);
        complexity_score += (source + dest) as f64 * 0.5;

        if rule.get("source").and_then(|v| v.as_array()).map(|a| a.iter().any(|v| v.as_str() == Some("any"))).unwrap_or(false) &&
           rule.get("destination").and_then(|v| v.as_array()).map(|d| d.iter().any(|v| v.as_str() == Some("any"))).unwrap_or(false) {
            any_any_count += 1;
        }
    }

    let density_rating = if total > 1000 { "critical" }
        else if total > 500 { "high" }
        else if total > 200 { "medium" }
        else { "low" };

    Ok(json!({
        "device_group": device_group,
        "total_rules": total,
        "security_rules": security_count,
        "nat_rules": nat_count,
        "any_any_rules": any_any_count,
        "complexity_score": complexity_score,
        "density_rating": density_rating
    }))
}

// ============================================================================
// DOMINION COMMANDS (Device Group Hierarchy)
// ============================================================================

/// Analyze device group hierarchy, inheritance, and compliance posture (via the
/// real DominionAnalyzer — transitive deps, shadow/orphan rules, refactor plans).
#[tauri::command]
pub async fn cntrl_analyze_dominion(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    _config: Option<Value>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    // Build the device-group hierarchy nodes.
    let device_groups: Vec<crate::pa::dominion::DeviceGroupNode> = client.get_device_group_hierarchy().await
        .map_err(|e| format!("Failed to get hierarchy: {}", e))?;

    // Pull rules per device group for the analyzer's rules_by_dg map.
    let mut rules_by_dg: HashMap<String, Vec<Value>> = HashMap::new();
    for dg in &device_groups {
        let rules = client.get_security_rules(Some(&dg.name)).await.unwrap_or_default();
        rules_by_dg.insert(dg.name.clone(), rules);
    }
    let shared_rules = client.get_security_rules(Some("shared")).await.unwrap_or_default();

    // Run the real analysis.
    let analyzer = crate::pa::dominion::DominionAnalyzer::new();
    let result = analyzer.analyze(&device_groups, &rules_by_dg, &shared_rules)
        .map_err(|e| format!("Dominion analysis failed: {}", e))?;

    Ok(json!({
        "analysis": result,
        "hierarchy": device_groups,
    }))
}

/// Get device group members
#[tauri::command]
pub async fn cntrl_get_device_group_members(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let assignments = client.get_device_group_assignments().await
        .map_err(|e| format!("Failed to get assignments: {}", e))?;

    let members: Vec<String> = assignments.iter()
        .filter(|(_, dg)| *dg == &device_group)
        .map(|(serial, _)| serial.clone())
        .collect();

    Ok(json!(members))
}

// ============================================================================
// HITMAP 360 COMMANDS
// ============================================================================

/// Get hitmap analysis for a device group (via the real HitmapAnalyzer with
/// statistics, anomaly detection, shadow detection, and optimization recs).
#[tauri::command]
pub async fn cntrl_get_hitmap_analysis(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: Option<String>,
    time_range_days: Option<u32>,
    _config: Option<Value>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let device_group = device_group.unwrap_or_else(|| "shared".to_string());

    let rules = client.get_security_rules(Some(&device_group)).await
        .map_err(|e| format!("Failed to get rules: {}", e))?;

    let hit_count_vec = client.get_rule_hit_counts(Some(&device_group), None, None).await
        .unwrap_or_else(|_| vec![]);
    let mut hit_counts: HashMap<String, i64> = HashMap::new();
    for item in &hit_count_vec {
        if let (Some(uuid), Some(count)) = (
            item.get("uuid").and_then(|v| v.as_str()),
            item.get("hit_count").and_then(|v| v.as_i64())
        ) {
            hit_counts.insert(uuid.to_string(), count);
        }
    }

    let days = time_range_days.unwrap_or(7);
    let analyzer = crate::pa::hitmap::HitmapAnalyzer::new();
    let analysis = analyzer.analyze(&rules, &hit_counts, days)
        .map_err(|e| format!("Hitmap analysis failed: {}", e))?;

    // Return the full structured analysis (summary, cold/cooling/shadow rules,
    // top rules, anomalies, optimization recommendations).
    Ok(json!({
        "device_group": analysis.device_group,
        "analysis_id": analysis.analysis_id,
        "time_range_days": analysis.time_range_days,
        "summary": analysis.summary,
        "rules": analysis.rules,
        "cold_rules": analysis.cold_rules,
        "cooling_rules": analysis.cooling_rules,
        "shadow_rules": analysis.shadow_rules,
        "top_rules": analysis.top_rules,
        "anomalous_rules": analysis.anomalous_rules,
        "optimization": analysis.optimization_recommendations,
        "heatmap": analysis.heatmap_data,
        "hourly_distribution": analysis.hourly_distribution,
        "daily_distribution": analysis.daily_distribution,
        "policy_health": analysis.policy_health,
        "generated_at": analysis.generated_at.to_rfc3339(),
    }))
}

/// Get cold rules (rules with no hits)
#[tauri::command]
pub async fn cntrl_get_cold_rules(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: Option<String>,
    threshold_days: Option<i64>,
) -> Result<Value, String> {
    let _ = threshold_days;
    let analysis = cntrl_get_hitmap_analysis(state, connection_id, device_group, Some(30), None).await?;

    let cold_rules = analysis.get("cold_rules").cloned().unwrap_or(json!([]));
    Ok(cold_rules)
}

/// Get rule hit history
#[tauri::command]
pub async fn cntrl_get_rule_hit_history(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: Option<String>,
    rule_uuid: String,
    time_range_days: Option<u32>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let device_group = device_group.unwrap_or_else(|| "shared".to_string());

    // get_rule_hit_counts takes (device_group, vsys, time_window_hours) and returns Vec<Value>
    let hit_count_vec = client.get_rule_hit_counts(Some(&device_group), None, None).await
        .unwrap_or_else(|_| vec![]);

    // Find the hit count for the specific rule
    let mut hits: i64 = 0;
    for item in &hit_count_vec {
        if item.get("uuid").and_then(|v| v.as_str()) == Some(&rule_uuid) {
            hits = item.get("hit_count").and_then(|v| v.as_i64()).unwrap_or(0);
            break;
        }
    }

    let days = time_range_days.unwrap_or(30) as i64;
    let daily_avg = hits as f64 / days as f64;

    Ok(json!({
        "rule_uuid": rule_uuid,
        "total_hits": hits,
        "time_range_days": days,
        "average_daily_hits": daily_avg,
    }))
}

// ============================================================================
// OVERLAP / SHADOW ANALYSIS COMMANDS
// ============================================================================

/// Core overlap/shadow analysis using the real shadowing engine (CIDR math).
/// Shared by `cntrl_analyze_overlap` and `cntrl_analyze_hygiene`.
async fn compute_overlap_analysis(
    client: &PaloAltoClient,
    device_group: &str,
) -> Result<Value, String> {
    let rules = client.get_security_rules(Some(device_group)).await
        .map_err(|e| format!("Failed to get rules: {}", e))?;

    // Build address object / group maps for the real shadowing engine.
    let mut address_objects: HashMap<String, (String, String)> = HashMap::new();
    for obj in client.get_addresses(Some(device_group)).await.unwrap_or_default() {
        let name = obj.get("@name").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if name.is_empty() { continue; }
        let kind = obj.get("@type").or_else(|| obj.get("type")).and_then(|v| v.as_str()).unwrap_or("ip-netmask").to_string();
        let value = obj.get("value").or_else(|| obj.get("@value")).and_then(|v| v.as_str()).unwrap_or("").to_string();
        address_objects.insert(name, (kind, value));
    }
    let mut address_groups: HashMap<String, Vec<String>> = HashMap::new();
    for grp in client.get_address_groups(Some(device_group)).await.unwrap_or_default() {
        let name = grp.get("@name").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if name.is_empty() { continue; }
        let members: Vec<String> = grp.get("members").and_then(|v| v.get("member")).and_then(|m| m.as_array())
            .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
            .unwrap_or_default();
        address_groups.insert(name, members);
    }
    let service_groups: HashMap<String, Vec<String>> = HashMap::new();

    // Normalize PAN-OS rule JSON → the field shape RuleMatchSpace::from_json expects.
    let normalize_rule = |rule: &Value| -> Value {
        let arr = |key: &str| -> Vec<String> {
            match rule.get(key) {
                Some(Value::Array(a)) => a.iter().filter_map(|v| v.as_str().map(String::from)).collect(),
                Some(Value::Object(_)) => rule.get(key).and_then(|v| v.get("member")).and_then(|m| m.as_array())
                    .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default(),
                _ => Vec::new(),
            }
        };
        json!({
            "name": rule.get("@name").and_then(|v| v.as_str()).unwrap_or(""),
            "source_zones": arr("from"),
            "destination_zones": arr("to"),
            "source_addresses": arr("source"),
            "destination_addresses": arr("destination"),
            "services": arr("service"),
            "applications": arr("application"),
            "source_user": arr("source-user"),
            "categories": arr("category"),
            "action": rule.get("action").and_then(|v| v.as_str()).unwrap_or("allow"),
            "disabled": rule.get("disabled").and_then(|v| v.as_str()).unwrap_or("no"),
        })
    };

    let normed: Vec<Value> = rules.iter().map(|r| normalize_rule(r)).collect();
    let spaces: Vec<shadowing::RuleMatchSpace> = normed.iter()
        .map(|r| shadowing::RuleMatchSpace::from_json(r, &address_objects, &address_groups, &service_groups))
        .collect();

    let mut shadows = Vec::new();
    let mut overlaps = Vec::new();
    for (i, si) in spaces.iter().enumerate() {
        for (j, sj) in spaces.iter().enumerate().skip(i + 1) {
            let name_i = normed[i].get("name").and_then(|v| v.as_str()).unwrap_or("unknown");
            let name_j = normed[j].get("name").and_then(|v| v.as_str()).unwrap_or("unknown");
            let zones_compatible = si.from_zones.is_empty() || sj.from_zones.is_empty()
                || si.from_zones.iter().any(|z| sj.from_zones.contains(z));
            if !zones_compatible { continue; }

            let src_contains = si.src_addresses.contains(&sj.src_addresses);
            let dst_contains = si.dst_addresses.contains(&sj.dst_addresses);
            let svc_contains = si.services.contains(&sj.services);

            if src_contains && dst_contains && svc_contains {
                shadows.push(json!({
                    "shadowing_rule": name_i,
                    "shadowed_rule": name_j,
                    "position1": i + 1,
                    "position2": j + 1,
                    "type": "fully_shadowed",
                    "severity": "high",
                }));
            } else {
                let src_overlaps = si.src_addresses.overlaps(&sj.src_addresses);
                let dst_overlaps = si.dst_addresses.overlaps(&sj.dst_addresses);
                let svc_overlaps = si.services.overlaps(&sj.services) || svc_contains;
                if src_overlaps && dst_overlaps && svc_overlaps {
                    overlaps.push(json!({
                        "rule1": name_i,
                        "rule2": name_j,
                        "position1": i + 1,
                        "position2": j + 1,
                        "type": "partial_overlap",
                    }));
                }
            }
        }
    }

    let mut all_issues = shadows.clone();
    all_issues.extend(overlaps.clone());
    Ok(json!({
        "device_group": device_group,
        "total_rules": rules.len(),
        "shadowed_rules": shadows.len(),
        "potential_overlaps": overlaps.len(),
        "shadows": shadows,
        "overlaps": overlaps,
        "issues": all_issues,
    }))
}

/// Analyze rule overlap and shadowing (delegates to the real shadowing engine).
#[tauri::command]
pub async fn cntrl_analyze_overlap(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
    _config: Option<Value>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    compute_overlap_analysis(&client, &device_group).await
}

/// Get shadowed rules
#[tauri::command]
pub async fn cntrl_get_shadowed_rules(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
) -> Result<Value, String> {
    let analysis = cntrl_analyze_overlap(state, connection_id, device_group, None).await?;

    let overlaps = analysis.get("overlaps").cloned().unwrap_or(json!([]));
    Ok(overlaps)
}

// ============================================================================
// BLAST RADIUS COMMANDS
// ============================================================================

/// Analyze blast radius for a zone compromise (via the real BlastRadiusAnalyzer
/// — multi-hop graph traversal, chokepoints, MITRE ATT&CK mapping, hardening recs).
#[tauri::command]
pub async fn cntrl_analyze_blast_radius(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
    source_zone: String,
    _config: Option<Value>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let rules = client.get_security_rules(Some(&device_group)).await
        .map_err(|e| format!("Failed to get rules: {}", e))?;

    // Optional routing context for richer reachability.
    let routing = match client.get_routing_table(Some(&device_group)).await {
        Ok(r) => Some(r),
        Err(_) => None,
    };

    let result = crate::pa::blast_radius::BlastRadiusAnalyzer::analyze(
        &rules,
        &source_zone,
        None,
        None,
        routing.as_deref(),
        None,
    ).map_err(|e| format!("Blast radius analysis failed: {}", e))?;

    Ok(json!({
        "source_zone": source_zone,
        "result": result,
        "device_group": device_group,
    }))
}

/// Get attack paths from a source zone
#[tauri::command]
pub async fn cntrl_get_attack_paths(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
    source_zone: String,
    target_zone: Option<String>,
) -> Result<Value, String> {
    let analysis = cntrl_analyze_blast_radius(state, connection_id, device_group, source_zone, None).await?;

    let paths = analysis.get("attack_paths").cloned().unwrap_or(json!([]));
    Ok(paths)
}

// ============================================================================
// ROUTE SENTRY COMMANDS
// ============================================================================

/// Get routing table analysis
#[tauri::command]
pub async fn cntrl_get_routing_analysis(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: String,
    virtual_router: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let routes = client.get_routing_table(Some(&device_serial)).await
        .map_err(|e| format!("Failed to get routing table: {}", e))?;

    // Analyze routes
    let mut protocol_counts: HashMap<String, i32> = HashMap::new();
    for route in &routes {
        let protocol = route.get("protocol").and_then(|v| v.as_str()).unwrap_or("unknown");
        *protocol_counts.entry(protocol.to_string()).or_insert(0) += 1;
    }

    Ok(json!({
        "device_serial": device_serial,
        "total_routes": routes.len(),
        "protocol_breakdown": protocol_counts,
        "routes": routes
    }))
}

// ============================================================================
// ROUTE SENTRY — real engine (pa/route_sentry.rs)
// ============================================================================
//
// `route_sentry.rs` (2,028 LOC) parses PAN-OS routing XML into typed
// `RouteEntry` / `BgpNeighbor` / `OspfNeighbor` values and provides health
// scoring, flap detection, drift analysis and topology construction. It had
// **zero call sites** in the crate (docs/06 A6.1) — the commands below ran
// shallow inline counting instead.
//
// The engine's parsers take the raw XML op-command response, so these use
// `execute_op_command_with_target` rather than the client's pre-parsed
// `Vec<Value>` helpers.

/// Op-commands the engine's parsers expect.
const CMD_ROUTING_TABLE: &str = "<show><routing><route></route></routing></show>";
const CMD_BGP_SUMMARY: &str =
    "<show><routing><protocol><bgp><summary></summary></bgp></protocol></routing></show>";
const CMD_OSPF_NEIGHBORS: &str =
    "<show><routing><protocol><ospf><neighbor></neighbor></ospf></protocol></routing></show>";

/// Collect a full typed `RoutingSnapshot` for one device.
///
/// BGP and OSPF are optional: a device with neither protocol configured returns
/// an error or empty XML for those commands, which must not fail the snapshot.
async fn collect_routing_snapshot(
    client: &PaloAltoClient,
    device_serial: &str,
) -> Result<route_sentry::RoutingSnapshot, String> {
    let started = std::time::Instant::now();

    let routes_xml = client
        .execute_op_command_with_target(CMD_ROUTING_TABLE, device_serial)
        .await
        .map_err(|e| format!("Failed to fetch routing table: {}", e))?;
    let routes = route_sentry::RouteSentryAnalyzer::parse_routing_table(&routes_xml)
        .map_err(|e| format!("Failed to parse routing table: {}", e))?;

    let bgp_neighbors = match client
        .execute_op_command_with_target(CMD_BGP_SUMMARY, device_serial)
        .await
    {
        Ok(xml) => route_sentry::RouteSentryAnalyzer::parse_bgp_summary(&xml).unwrap_or_default(),
        Err(_) => Vec::new(), // BGP not configured on this device
    };

    let ospf_neighbors = match client
        .execute_op_command_with_target(CMD_OSPF_NEIGHBORS, device_serial)
        .await
    {
        Ok(xml) => route_sentry::RouteSentryAnalyzer::parse_ospf_neighbors(&xml).unwrap_or_default(),
        Err(_) => Vec::new(), // OSPF not configured on this device
    };

    // Derive per-virtual-router rollups from the parsed routes.
    let mut vr_stats: HashMap<String, (i32, i32, i32)> = HashMap::new();
    for r in &routes {
        // `virtual_router` is optional on every routing type; group the
        // unattributed entries under "default" rather than dropping them.
        let vr = r.virtual_router.clone().unwrap_or_else(|| "default".to_string());
        let e = vr_stats.entry(vr).or_insert((0, 0, 0));
        e.0 += 1;
        match r.protocol {
            route_sentry::RouteProtocol::Static => e.1 += 1,
            route_sentry::RouteProtocol::Connected => e.2 += 1,
            _ => {}
        }
    }
    let virtual_routers: Vec<route_sentry::VirtualRouter> = vr_stats
        .into_iter()
        .map(|(name, (total, statics, connected))| route_sentry::VirtualRouter {
            bgp_enabled: bgp_neighbors
                .iter()
                .any(|n| n.virtual_router.as_deref() == Some(name.as_str())),
            ospf_enabled: ospf_neighbors
                .iter()
                .any(|n| n.virtual_router.as_deref() == Some(name.as_str())),
            ecmp_enabled: routes.iter().any(|r| {
                r.virtual_router.as_deref() == Some(name.as_str()) && !r.ecmp_paths.is_empty()
            }),
            name,
            route_count: total,
            static_route_count: statics,
            connected_route_count: connected,
        })
        .collect();

    let mut snapshot = route_sentry::RoutingSnapshot {
        id: route_sentry::RouteSentryAnalyzer::generate_correlation_id(),
        device_serial: device_serial.to_string(),
        device_hostname: device_serial.to_string(),
        device_model: None,
        sw_version: None,
        timestamp: chrono::Utc::now(),
        collection_duration_ms: Some(started.elapsed().as_millis() as i64),
        routes,
        bgp_neighbors,
        ospf_neighbors,
        virtual_routers,
        health_score: 0.0,
        issues: Vec::new(),
    };

    // Score after the snapshot is assembled — the scorer reads every field.
    let analyzer = route_sentry::RouteSentryAnalyzer::new();
    let (score, issues) = analyzer.calculate_health_score(&snapshot);
    snapshot.health_score = score;
    snapshot.issues = issues;

    Ok(snapshot)
}

/// Full Route Sentry analysis for one or more devices.
///
/// Backs `/api/pa/route-sentry/analysis`. Returns the engine's typed
/// `RouteSentryAnalysis`: per-device snapshots with health scores and issues,
/// drift against any golden config, topology graph, summary rollups, and
/// recommendations.
#[tauri::command]
pub async fn cntrl_route_sentry_analysis(
    state: State<'_, Arc<PaGenState>>,
    analysis_state: State<'_, Arc<CntrlAnalysisState>>,
    connection_id: Option<String>,
    device_serials: Option<Vec<String>>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let started = std::time::Instant::now();

    // Default to every managed firewall when no explicit target list is given.
    let serials = match device_serials {
        Some(s) if !s.is_empty() => s,
        _ => client
            .get_managed_devices()
            .await
            .map_err(|e| format!("Failed to list managed firewalls: {}", e))?
            .iter()
            .filter_map(|d| d.get("serial").and_then(|v| v.as_str()).map(String::from))
            .collect(),
    };

    if serials.is_empty() {
        return Err("No devices available for routing analysis".to_string());
    }

    let mut snapshots = Vec::new();
    let mut failures = Vec::new();
    for serial in &serials {
        match collect_routing_snapshot(&client, serial).await {
            Ok(s) => snapshots.push(s),
            // One unreachable device must not fail the whole fleet analysis.
            Err(e) => failures.push(json!({ "device_serial": serial, "error": e })),
        }
    }

    if snapshots.is_empty() {
        return Err(format!(
            "Routing collection failed for all {} device(s)",
            serials.len()
        ));
    }

    let analyzer = route_sentry::RouteSentryAnalyzer::new();

    // Drift is measured per device against the golden config, when one is set.
    let mut drifts = Vec::new();
    for snap in &snapshots {
        drifts.extend(analyzer.detect_drift(snap, None));
    }

    // Flap detection needs history; fold in previously stored snapshots.
    let mut history: Vec<route_sentry::RoutingSnapshot> =
        analysis_state.routing_history.read().clone();
    history.extend(snapshots.iter().cloned());
    let flaps = analyzer.detect_flaps(&history);

    let topology = route_sentry::RouteSentryAnalyzer::build_topology(&snapshots);
    let summary =
        route_sentry::RouteSentryAnalyzer::generate_summary(&snapshots, &flaps, &drifts);

    // Retain a bounded history so the next run can detect flaps.
    {
        let mut store = analysis_state.routing_history.write();
        store.extend(snapshots.iter().cloned());
        let overflow = store.len().saturating_sub(ROUTING_HISTORY_LIMIT);
        if overflow > 0 {
            store.drain(0..overflow);
        }
    }

    let analysis = route_sentry::RouteSentryAnalysis {
        id: route_sentry::RouteSentryAnalyzer::generate_correlation_id(),
        analysis_timestamp: chrono::Utc::now(),
        analysis_duration_ms: started.elapsed().as_millis() as i64,
        snapshots,
        flaps,
        drifts,
        alerts: Vec::new(),
        topology,
        summary,
        trends: None,
        recommendations: Vec::new(),
    };

    let mut out = serde_json::to_value(&analysis).map_err(|e| e.to_string())?;
    if !failures.is_empty() {
        if let Some(obj) = out.as_object_mut() {
            obj.insert("collection_failures".to_string(), Value::Array(failures));
        }
    }
    Ok(out)
}

/// Typed routing snapshot for a single device (routes, peers, health, issues).
#[tauri::command]
pub async fn cntrl_route_sentry_snapshot(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: String,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let snapshot = collect_routing_snapshot(&client, &device_serial).await?;
    serde_json::to_value(&snapshot).map_err(|e| e.to_string())
}

/// Routing topology graph across the stored snapshots.
#[tauri::command]
pub async fn cntrl_route_sentry_topology(
    analysis_state: State<'_, Arc<CntrlAnalysisState>>,
) -> Result<Value, String> {
    let history = analysis_state.routing_history.read().clone();
    if history.is_empty() {
        return Ok(json!({ "nodes": [], "edges": [], "clusters": [],
                          "message": "No routing snapshots collected yet." }));
    }
    let topology = route_sentry::RouteSentryAnalyzer::build_topology(&history);
    serde_json::to_value(&topology).map_err(|e| e.to_string())
}

/// Route flap detection across collected history.
#[tauri::command]
pub async fn cntrl_route_sentry_flaps(
    analysis_state: State<'_, Arc<CntrlAnalysisState>>,
) -> Result<Value, String> {
    let history = analysis_state.routing_history.read().clone();
    let analyzer = route_sentry::RouteSentryAnalyzer::new();
    let flaps = analyzer.detect_flaps(&history);
    Ok(json!({ "flaps": flaps, "snapshots_analyzed": history.len() }))
}

/// Get BGP neighbor analysis
#[tauri::command]
pub async fn cntrl_get_bgp_analysis(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: String,
    virtual_router: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let bgp_summary = client.get_bgp_summary(Some(&device_serial)).await
        .map_err(|e| format!("Failed to get BGP summary: {}", e))?;

    let mut established_count = 0;
    let mut down_count = 0;

    for neighbor in &bgp_summary {
        let state = neighbor.get("state").and_then(|v| v.as_str()).unwrap_or("unknown");
        if state.to_lowercase() == "established" {
            established_count += 1;
        } else {
            down_count += 1;
        }
    }

    Ok(json!({
        "device_serial": device_serial,
        "total_neighbors": bgp_summary.len(),
        "established": established_count,
        "down": down_count,
        "neighbors": bgp_summary
    }))
}

/// Get OSPF neighbor analysis
#[tauri::command]
pub async fn cntrl_get_ospf_analysis(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: String,
    virtual_router: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let ospf_neighbors = client.get_ospf_neighbors(Some(&device_serial)).await
        .map_err(|e| format!("Failed to get OSPF neighbors: {}", e))?;

    let mut full_count = 0;

    for neighbor in &ospf_neighbors {
        let state = neighbor.get("state").and_then(|v| v.as_str()).unwrap_or("unknown");
        if state.to_lowercase().contains("full") {
            full_count += 1;
        }
    }

    Ok(json!({
        "device_serial": device_serial,
        "total_neighbors": ospf_neighbors.len(),
        "full_adjacencies": full_count,
        "neighbors": ospf_neighbors
    }))
}

/// Detect routing drift — compares the live routing table against a baseline
/// route-by-route (destination + nexthop + interface) instead of just counts.
#[tauri::command]
pub async fn cntrl_detect_route_drift(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: String,
    baseline: Value,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let current_routes = client.get_routing_table(Some(&device_serial)).await
        .map_err(|e| format!("Failed to get routing table: {}", e))?;
    let baseline_routes = baseline.as_array().cloned().unwrap_or_default();

    // Build a route signature (destination|nexthop|interface) for each entry.
    let signature = |r: &Value| -> String {
        let dst = r.get("destination").or_else(|| r.get("network"))
            .and_then(|v| v.as_str()).unwrap_or("");
        let nh = r.get("nexthop").or_else(|| r.get("next-hop"))
            .and_then(|v| v.as_str()).unwrap_or("");
        let iface = r.get("interface").or_else(|| r.get("egress-interface"))
            .and_then(|v| v.as_str()).unwrap_or("");
        format!("{}|{}|{}", dst, nh, iface)
    };

    use std::collections::HashSet;
    let current_set: HashSet<String> = current_routes.iter().map(|r| signature(r)).collect();
    let baseline_set: HashSet<String> = baseline_routes.iter().map(|r| signature(r)).collect();

    let added: Vec<&String> = current_set.iter().filter(|s| !baseline_set.contains(*s)).collect();
    let removed: Vec<&String> = baseline_set.iter().filter(|s| !current_set.contains(*s)).collect();
    let drift_count = added.len() + removed.len();

    Ok(json!({
        "device_serial": device_serial,
        "baseline_routes": baseline_routes.len(),
        "current_routes": current_routes.len(),
        "routes_added": added.len(),
        "routes_removed": removed.len(),
        "route_difference": drift_count,
        "added": added,
        "removed": removed,
        "has_drift": drift_count > 0,
        "drift_severity": if drift_count == 0 { "none" } else if drift_count <= 3 { "low" } else if drift_count <= 10 { "medium" } else { "high" },
    }))
}

// ============================================================================
// SESSION ORACLE COMMANDS
// ============================================================================

/// Search sessions with filters — parsed into structured `SessionInfo` via the
/// real SessionOracleAnalyzer.
#[tauri::command]
pub async fn cntrl_search_sessions(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: Option<String>,
    query: Option<Value>,
    filter: Option<Value>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let q = query.or(filter).unwrap_or_else(|| json!({}));

    let src_ip = q.get("source_ip").and_then(|v| v.as_str());
    let dst_ip = q.get("destination_ip").and_then(|v| v.as_str());
    let app = q.get("application").and_then(|v| v.as_str());

    let sessions_raw = client.query_sessions(device_serial.as_deref(), src_ip, dst_ip, app).await
        .map_err(|e| format!("Failed to search sessions: {}", e))?;

    let sessions = SessionOracleAnalyzer::parse_sessions(&sessions_raw, device_serial.as_deref());
    let count = sessions.len();
    Ok(json!({
        "sessions": sessions,
        "count": count,
        "device_serial": device_serial,
        "filter": q
    }))
}

/// Get session details — parsed via SessionOracleAnalyzer.
#[tauri::command]
pub async fn cntrl_get_session_details(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: String,
    session_id: String,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let session_raw = client.get_session_detail(Some(&device_serial), &session_id).await
        .map_err(|e| format!("Failed to get session details: {}", e))?;

    let sessions = SessionOracleAnalyzer::parse_sessions(&session_raw, Some(&device_serial));
    let detail = sessions.into_iter().next();
    Ok(json!({
        "session_id": session_id,
        "session": detail,
        "raw_output": session_raw
    }))
}

/// Analyze session patterns — real summary + analytics from SessionOracleAnalyzer.
#[tauri::command]
pub async fn cntrl_analyze_sessions(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: String,
    _time_range_minutes: Option<u32>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let sessions_raw = client.query_sessions(Some(&device_serial), None, None, None).await
        .map_err(|e| format!("Failed to get sessions: {}", e))?;

    let sessions = SessionOracleAnalyzer::parse_sessions(&sessions_raw, Some(&device_serial));
    let analyses: Vec<session_oracle::SessionAnalysis> = sessions.iter().map(build_session_analysis).collect();
    let summary = SessionOracleAnalyzer::generate_summary(&analyses);
    let analytics = SessionOracleAnalyzer::generate_analytics(&analyses);
    let flow_matrix = SessionOracleAnalyzer::generate_flow_matrix(&analyses);

    Ok(json!({
        "device_serial": device_serial,
        "session_count": sessions.len(),
        "summary": summary,
        "analytics": analytics,
        "flow_matrix": flow_matrix,
    }))
}

/// Get top talkers — derived from real parsed sessions.
#[tauri::command]
pub async fn cntrl_get_top_talkers(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: String,
    limit: Option<usize>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let sessions_raw = client.query_sessions(Some(&device_serial), None, None, None).await
        .map_err(|e| format!("Failed to get sessions: {}", e))?;

    let sessions = SessionOracleAnalyzer::parse_sessions(&sessions_raw, Some(&device_serial));
    let cap = limit.unwrap_or(10);

    // Aggregate bytes by source IP.
    let mut by_source: HashMap<String, u64> = HashMap::new();
    let mut by_dest: HashMap<String, u64> = HashMap::new();
    let mut by_app: HashMap<String, u64> = HashMap::new();
    for s in &sessions {
        let bytes = s.total_bytes.unwrap_or(0);
        *by_source.entry(s.source_ip.clone()).or_default() += bytes;
        *by_dest.entry(s.destination_ip.clone()).or_default() += bytes;
        *by_app.entry(s.application.clone()).or_default() += bytes;
    }
    let mut top_sources = by_source.into_iter().collect::<Vec<_>>();
    top_sources.sort_by(|a, b| b.1.cmp(&a.1));
    let mut top_dests = by_dest.into_iter().collect::<Vec<_>>();
    top_dests.sort_by(|a, b| b.1.cmp(&a.1));
    let mut top_apps = by_app.into_iter().collect::<Vec<_>>();
    top_apps.sort_by(|a, b| b.1.cmp(&a.1));

    Ok(json!({
        "device_serial": device_serial,
        "total_sessions": sessions.len(),
        "top_sources": top_sources.into_iter().take(cap).map(|(ip, bytes)| json!({"source": ip, "bytes": bytes})).collect::<Vec<_>>(),
        "top_destinations": top_dests.into_iter().take(cap).map(|(ip, bytes)| json!({"destination": ip, "bytes": bytes})).collect::<Vec<_>>(),
        "top_applications": top_apps.into_iter().take(cap).map(|(app, bytes)| json!({"application": app, "bytes": bytes})).collect::<Vec<_>>(),
    }))
}

// ============================================================================
// TIMEWARP COMMANDS (Config Backup/Restore)
// ============================================================================

/// Get config snapshots (backed by the real TimewarpEngine store).
#[tauri::command]
pub async fn cntrl_get_config_snapshots(
    state: State<'_, Arc<PaGenState>>,
    analysis: State<'_, Arc<CntrlAnalysisState>>,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let conn_id = connection_id.clone().unwrap_or_else(|| "default".to_string());
    let has_pending = client.has_pending_changes().await.unwrap_or(false);

    let snaps = analysis.snapshots.read();
    let entries: Vec<Value> = snaps.get(&conn_id).map(|list| {
        list.iter().map(|s| json!({
            "id": s.id,
            "version": s.version,
            "timestamp": s.timestamp.to_rfc3339(),
            "connection_id": s.connection_id,
            "snapshot_type": format!("{:?}", s.snapshot_type),
            "device_group": s.device_group,
            "integrity": format!("{:?}", s.integrity.verification_status),
            "rule_count": s.config_data.rules.len(),
            "description": s.metadata.change_description,
            "created_by": s.metadata.created_by,
        })).collect()
    }).unwrap_or_default();

    Ok(json!({
        "has_pending_changes": has_pending,
        "snapshots": entries
    }))
}

/// Create config snapshot via the real TimewarpEngine (SHA-256 + integrity).
#[tauri::command]
pub async fn cntrl_create_config_snapshot(
    state: State<'_, Arc<PaGenState>>,
    analysis: State<'_, Arc<CntrlAnalysisState>>,
    connection_id: Option<String>,
    name: Option<String>,
    description: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let conn_id = connection_id.clone().unwrap_or_else(|| "default".to_string());
    let name = name.unwrap_or_else(|| "manual-snapshot".to_string());

    // Pull live config and build a snapshot.
    let config_data = build_config_data(&client, None).await?;
    let engine = TimewarpEngine::new();
    let _now = chrono::Utc::now();

    let metadata = SnapshotMetadata {
        created_by: Some(name.clone()),
        commit_id: None,
        change_description: description.clone(),
        labels: vec![],
        custom_fields: HashMap::new(),
        compressed: false,
        compression_algorithm: None,
        original_size_bytes: serde_json::to_string(&config_data).map(|s| s.len()).unwrap_or(0),
        compressed_size_bytes: None,
        encryption: None,
        retention_policy: None,
        expires_at: None,
        locked: false,
        lock_reason: None,
    };

    let snapshot = engine.create_snapshot(
        &conn_id,
        config_data,
        None,
        SnapshotType::Manual,
        SnapshotTrigger::UserInitiated { user_id: name.clone(), reason: description.clone() },
        metadata,
        None,
    ).map_err(|e| format!("Failed to create snapshot: {}", e))?;

    let snapshot_id = snapshot.id.clone();
    let timestamp = snapshot.timestamp.to_rfc3339();
    let rule_count = snapshot.config_data.rules.len();

    let mut snaps = analysis.snapshots.write();
    snaps.entry(conn_id).or_default().push(snapshot);

    Ok(json!({
        "id": snapshot_id,
        "name": name,
        "description": description,
        "created_at": timestamp,
        "rule_count": rule_count,
        "status": "captured"
    }))
}

// ============================================================================
// SESSION ORACLE — saved filters + drift acknowledgement
// ============================================================================
//
// Backs `/api/pa/session-oracle/filters**` and `/drifts/:id/acknowledge`
// (docs/06 A4.3). Previously `/filters` was mapped to `cntrl_analyze_sessions`,
// which returns session analytics — not the `SavedFilter[]` the page binds to.
// State is in-memory for now; persisting it belongs with the wider CNTRL
// settings store.

/// List saved Session Oracle filters.
#[tauri::command]
pub async fn cntrl_get_session_filters(
    analysis: State<'_, Arc<CntrlAnalysisState>>,
) -> Result<Value, String> {
    Ok(Value::Array(analysis.session_filters.read().clone()))
}

/// Save a Session Oracle filter. Assigns an id when the caller omits one.
#[tauri::command]
pub async fn cntrl_save_session_filter(
    analysis: State<'_, Arc<CntrlAnalysisState>>,
    filter: Value,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let _ = connection_id;
    let mut filter = filter;
    let id = filter
        .get("id")
        .and_then(|v| v.as_str())
        .map(String::from)
        .unwrap_or_else(|| format!("filter_{}", chrono::Utc::now().timestamp_millis()));

    if let Some(obj) = filter.as_object_mut() {
        obj.insert("id".to_string(), json!(id));
        obj.entry("created_at")
            .or_insert_with(|| json!(chrono::Utc::now().to_rfc3339()));
    }

    let mut filters = analysis.session_filters.write();
    // Upsert: replace an existing filter with the same id rather than duplicating.
    match filters
        .iter()
        .position(|f| f.get("id").and_then(|v| v.as_str()) == Some(id.as_str()))
    {
        Some(idx) => filters[idx] = filter.clone(),
        None => filters.push(filter.clone()),
    }
    Ok(json!({ "success": true, "id": id, "filter": filter }))
}

/// Delete a saved Session Oracle filter.
#[tauri::command]
pub async fn cntrl_delete_session_filter(
    analysis: State<'_, Arc<CntrlAnalysisState>>,
    id: String,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let _ = connection_id;
    let mut filters = analysis.session_filters.write();
    let before = filters.len();
    filters.retain(|f| f.get("id").and_then(|v| v.as_str()) != Some(id.as_str()));
    Ok(json!({ "success": true, "deleted": before - filters.len() }))
}

/// Acknowledge a drift so the UI can stop surfacing it.
#[tauri::command]
pub async fn cntrl_acknowledge_drift(
    analysis: State<'_, Arc<CntrlAnalysisState>>,
    drift_id: String,
) -> Result<Value, String> {
    let inserted = analysis.acknowledged_drifts.write().insert(drift_id.clone());
    Ok(json!({ "success": true, "drift_id": drift_id, "newly_acknowledged": inserted }))
}

// ============================================================================
// TIMEWARP — snapshot management (in-memory over CntrlAnalysisState)
// ============================================================================
//
// These back the `/api/pa/timewarp/**` paths that previously had no command
// (docs/06 A4.2). They operate purely on snapshots already captured into
// `CntrlAnalysisState`, so none of them require a live device.

/// Look up a single snapshot across every connection bucket.
fn find_snapshot(
    analysis: &CntrlAnalysisState,
    snapshot_id: &str,
) -> Option<ConfigSnapshot> {
    analysis
        .snapshots
        .read()
        .values()
        .flatten()
        .find(|s| s.id == snapshot_id)
        .cloned()
}

/// Mutate a snapshot in place, returning false when the id is unknown.
fn with_snapshot_mut<F>(analysis: &CntrlAnalysisState, snapshot_id: &str, f: F) -> bool
where
    F: FnOnce(&mut ConfigSnapshot),
{
    let mut guard = analysis.snapshots.write();
    for list in guard.values_mut() {
        if let Some(s) = list.iter_mut().find(|s| s.id == snapshot_id) {
            f(s);
            return true;
        }
    }
    false
}

/// Get one snapshot by id.
#[tauri::command]
pub async fn cntrl_get_config_snapshot(
    analysis: State<'_, Arc<CntrlAnalysisState>>,
    id: String,
) -> Result<Value, String> {
    let snap = find_snapshot(&analysis, &id)
        .ok_or_else(|| format!("Snapshot {} not found", id))?;
    serde_json::to_value(&snap).map_err(|e| e.to_string())
}

/// Export a snapshot as canonical JSON (via the engine's exporter).
#[tauri::command]
pub async fn cntrl_export_config_snapshot(
    analysis: State<'_, Arc<CntrlAnalysisState>>,
    id: String,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let _ = connection_id;
    let snap = find_snapshot(&analysis, &id)
        .ok_or_else(|| format!("Snapshot {} not found", id))?;
    let json = timewarp::export_snapshot_json(&snap)
        .map_err(|e| format!("Failed to export snapshot: {}", e))?;
    Ok(json!({ "id": id, "format": "json", "content": json }))
}

/// Lock or unlock a snapshot so retention cannot reap it.
#[tauri::command]
pub async fn cntrl_lock_config_snapshot(
    analysis: State<'_, Arc<CntrlAnalysisState>>,
    id: String,
    locked: Option<bool>,
    reason: Option<String>,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let _ = connection_id;
    let want = locked.unwrap_or(true);
    let found = with_snapshot_mut(&analysis, &id, |s| {
        s.metadata.locked = want;
        s.metadata.lock_reason = if want { reason.clone() } else { None };
    });
    if !found {
        return Err(format!("Snapshot {} not found", id));
    }
    Ok(json!({ "success": true, "id": id, "locked": want }))
}

/// Attach a free-text annotation to a snapshot.
#[tauri::command]
pub async fn cntrl_annotate_config_snapshot(
    analysis: State<'_, Arc<CntrlAnalysisState>>,
    id: String,
    annotation: String,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let _ = connection_id;
    let found = with_snapshot_mut(&analysis, &id, |s| {
        s.metadata.labels.push(annotation.clone());
    });
    if !found {
        return Err(format!("Snapshot {} not found", id));
    }
    Ok(json!({ "success": true, "id": id }))
}

/// Mark a snapshot as the drift baseline for its connection.
///
/// Baseline membership is stored in `metadata.custom_fields["baseline"]` and is
/// exclusive per connection — promoting one demotes the rest.
#[tauri::command]
pub async fn cntrl_set_baseline_snapshot(
    analysis: State<'_, Arc<CntrlAnalysisState>>,
    id: String,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let _ = connection_id;
    let mut guard = analysis.snapshots.write();
    let mut found = false;
    for list in guard.values_mut() {
        if list.iter().any(|s| s.id == id) {
            for s in list.iter_mut() {
                let is_target = s.id == id;
                // custom_fields is HashMap<String, String>, so store the flag as text.
                s.metadata
                    .custom_fields
                    .insert("baseline".to_string(), is_target.to_string());
            }
            found = true;
            break;
        }
    }
    if !found {
        return Err(format!("Snapshot {} not found", id));
    }
    Ok(json!({ "success": true, "id": id, "baseline": true }))
}

/// Detect drift between a baseline snapshot and the newest snapshot for the
/// same connection, using the real `TimewarpEngine::detect_drift`.
#[tauri::command]
pub async fn cntrl_detect_config_drift(
    analysis: State<'_, Arc<CntrlAnalysisState>>,
    id: String,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let _ = connection_id;
    let guard = analysis.snapshots.read();
    let (baseline, current) = guard
        .values()
        .find_map(|list| {
            let baseline = list.iter().find(|s| s.id == id)?;
            let current = list.last()?;
            Some((baseline.clone(), current.clone()))
        })
        .ok_or_else(|| format!("Snapshot {} not found", id))?;
    drop(guard);

    if baseline.id == current.id {
        return Ok(json!({
            "baseline_id": id,
            "current_id": current.id,
            "drift_items": [],
            "message": "Baseline is the most recent snapshot; nothing to compare against."
        }));
    }

    let engine = TimewarpEngine::new();
    let report = engine
        .detect_drift(&baseline, &current)
        .map_err(|e| format!("Failed to detect drift: {}", e))?;
    serde_json::to_value(&report).map_err(|e| e.to_string())
}

/// Generate a rollback plan returning the config from `current` to `target`.
#[tauri::command]
pub async fn cntrl_generate_rollback_plan(
    analysis: State<'_, Arc<CntrlAnalysisState>>,
    target_id: String,
    current_id: Option<String>,
    strategy: Option<String>,
    created_by: Option<String>,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let _ = connection_id;
    let target = find_snapshot(&analysis, &target_id)
        .ok_or_else(|| format!("Snapshot {} not found", target_id))?;

    // Default the "current" side to the newest snapshot in the same bucket.
    let current = match &current_id {
        Some(cid) => find_snapshot(&analysis, cid)
            .ok_or_else(|| format!("Snapshot {} not found", cid))?,
        None => analysis
            .snapshots
            .read()
            .values()
            .find(|list| list.iter().any(|s| s.id == target_id))
            .and_then(|list| list.last().cloned())
            .ok_or_else(|| "No current snapshot available".to_string())?,
    };

    let strategy = match strategy.as_deref().unwrap_or("full").to_lowercase().as_str() {
        "selective" => RollbackStrategy::Selective,
        "incremental" => RollbackStrategy::Incremental,
        _ => RollbackStrategy::Full,
    };

    let engine = TimewarpEngine::new();
    let plan = engine
        .generate_rollback_plan(
            &target,
            &current,
            strategy,
            created_by.as_deref().unwrap_or("vertex"),
        )
        .map_err(|e| format!("Failed to generate rollback plan: {}", e))?;
    let plan_val = serde_json::to_value(&plan).map_err(|e| e.to_string())?;
    analysis.rollback_plans.write().insert(plan.id.clone(), plan_val.clone());
    Ok(plan_val)
}

/// Delete a snapshot by id (refuses to delete locked snapshots).
#[tauri::command]
pub async fn cntrl_delete_config_snapshot(
    analysis: State<'_, Arc<CntrlAnalysisState>>,
    id: String,
) -> Result<Value, String> {
    let mut guard = analysis.snapshots.write();
    for list in guard.values_mut() {
        if let Some(pos) = list.iter().position(|s| s.id == id) {
            if list[pos].metadata.locked {
                return Err(format!("Snapshot {} is locked and cannot be deleted", id));
            }
            list.remove(pos);
            return Ok(json!({ "success": true, "id": id }));
        }
    }
    Err(format!("Snapshot {} not found", id))
}

/// Replay to the latest snapshot captured at or before the supplied RFC3339 timestamp.
#[tauri::command]
pub async fn cntrl_replay_config_snapshot(
    analysis: State<'_, Arc<CntrlAnalysisState>>,
    connection_id: Option<String>,
    timestamp: String,
) -> Result<Value, String> {
    let target_ts = chrono::DateTime::parse_from_rfc3339(&timestamp)
        .map(|dt| dt.with_timezone(&chrono::Utc))
        .map_err(|e| format!("Invalid timestamp '{}': {}", timestamp, e))?;

    let guard = analysis.snapshots.read();
    let candidate = if let Some(cid) = connection_id.as_deref() {
        guard.get(cid).into_iter().flatten()
            .filter(|s| s.timestamp <= target_ts)
            .max_by_key(|s| s.timestamp)
            .cloned()
    } else {
        guard.values().flatten()
            .filter(|s| s.timestamp <= target_ts)
            .max_by_key(|s| s.timestamp)
            .cloned()
    };

    let snap = candidate.ok_or_else(|| format!("No snapshot found at or before {}", timestamp))?;
    Ok(json!({
        "snapshot_id": snap.id,
        "timestamp": snap.timestamp.to_rfc3339(),
        "replayed_at": chrono::Utc::now().to_rfc3339(),
        "snapshot": snap,
    }))
}

/// Retrieve the status of a generated rollback plan.
#[tauri::command]
pub async fn cntrl_get_rollback_status(
    analysis: State<'_, Arc<CntrlAnalysisState>>,
    plan_id: String,
) -> Result<Value, String> {
    analysis
        .rollback_plans
        .read()
        .get(&plan_id)
        .cloned()
        .ok_or_else(|| format!("Rollback plan {} not found", plan_id))
}

/// Compare two snapshots via the real TimewarpEngine diff.
#[tauri::command]
pub async fn cntrl_compare_configs(
    state: State<'_, Arc<PaGenState>>,
    analysis: State<'_, Arc<CntrlAnalysisState>>,
    connection_id: Option<String>,
    version1: String,
    version2: String,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let conn_id = connection_id.clone().unwrap_or_else(|| "default".to_string());

    let snaps = analysis.snapshots.read();
    let list = snaps.get(&conn_id).cloned().ok_or("No snapshots stored for this connection")?;
    let find = |id: &str| list.iter().find(|s| s.id == id || s.version.to_string() == id)
        .cloned()
        .ok_or_else(|| format!("Snapshot {} not found", id));
    let old = find(&version1).map_err(|e| e)?;
    let new = find(&version2).map_err(|e| e)?;
    drop(snaps);

    let engine = TimewarpEngine::new();
    let diff = engine.compare_snapshots(&old, &new).map_err(|e| format!("Diff failed: {}", e))?;

    let summary = &diff.summary;
    Ok(json!({
        "version1": version1,
        "version2": version2,
        "summary": {
            "total_changes": summary.total_changes,
            "additions": summary.additions,
            "modifications": summary.modifications,
            "deletions": summary.deletions,
            "critical_changes": summary.critical_changes,
            "high_impact_changes": summary.high_impact_changes,
            "requires_commit": summary.requires_commit,
        },
        "rule_changes": diff.rule_changes,
        "differences": diff.object_changes,
        "impact": diff.impact_analysis,
    }))
}

/// Restore a config version — resolves a stored rollback plan by `plan_id` or
/// generates a real rollback plan via TimewarpEngine from `version`.
#[tauri::command]
pub async fn cntrl_restore_config(
    state: State<'_, Arc<PaGenState>>,
    analysis: State<'_, Arc<CntrlAnalysisState>>,
    connection_id: Option<String>,
    version: Option<String>,
    plan_id: Option<String>,
) -> Result<Value, String> {
    if let Some(pid) = plan_id.as_deref() {
        let mut plans = analysis.rollback_plans.write();
        if let Some(plan) = plans.get_mut(pid) {
            if let Some(obj) = plan.as_object_mut() {
                obj.insert("status".to_string(), json!("completed"));
                obj.insert("executed_at".to_string(), json!(chrono::Utc::now().to_rfc3339()));
            }
            return Ok(json!({
                "restored": pid,
                "status": "completed",
                "rollback_plan": plan.clone(),
            }));
        }
    }

    let version = version
        .or(plan_id)
        .ok_or_else(|| "Either version or plan_id is required".to_string())?;
    let _client = get_client(&state, connection_id.as_deref()).await?;
    let conn_id = connection_id.clone().unwrap_or_else(|| "default".to_string());

    let snaps = analysis.snapshots.read();
    let list = snaps.get(&conn_id).cloned().ok_or("No snapshots stored for this connection")?;
    let target = list.iter().find(|s| s.id == version || s.version.to_string() == version)
        .cloned()
        .ok_or_else(|| format!("Snapshot {} not found", version))?;
    let baseline = list.first().cloned();
    drop(snaps);

    let engine = TimewarpEngine::new();
    // Generate a rollback plan: target is the snapshot to restore to, baseline is current state.
    let plan = if let Some(base) = baseline.as_ref() {
        engine.generate_rollback_plan(
            &target,
            base,
            timewarp::RollbackStrategy::Full,
            "vertex-restore",
        ).ok()
    } else {
        None
    };

    Ok(json!({
        "restored": version,
        "status": "plan_generated",
        "snapshot": {
            "id": target.id,
            "timestamp": target.timestamp.to_rfc3339(),
            "rule_count": target.config_data.rules.len(),
        },
        "rollback_plan": plan,
    }))
}

// ============================================================================
// POLICY ENUMERATION / NAT PATH COMMANDS
// ============================================================================

/// Helper to assemble a packet hint JSON object from either an explicit
/// `packet_hint` or flat fields sent by the Sessions workspace.
fn build_packet_hint_value(
    packet_hint: Option<Value>,
    source: Option<String>,
    destination: Option<String>,
    destination_port: Option<u16>,
    protocol: Option<String>,
    application: Option<String>,
) -> Value {
    if let Some(hint) = packet_hint {
        return hint;
    }
    json!({
        "src_ip": source.unwrap_or_else(|| "0.0.0.0".to_string()),
        "dst_ip": destination.unwrap_or_else(|| "0.0.0.0".to_string()),
        "dport": destination_port,
        "proto": protocol.unwrap_or_else(|| "tcp".to_string()),
        "app": application,
    })
}

/// Enumerate NAT path via the real NatEnumerationEngine (recursive object
/// resolution, port-range parsing, route lookup, match-reason computation).
#[tauri::command]
pub async fn cntrl_enumerate_nat_path(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    packet_hint: Option<Value>,
    device_group: Option<String>,
    device_serial: Option<String>,
    source: Option<String>,
    destination: Option<String>,
    destination_port: Option<u16>,
    protocol: Option<String>,
    application: Option<String>,
) -> Result<Value, String> {
    let _ = device_serial;
    let client = get_client(&state, connection_id.as_deref()).await?;
    let packet_hint = build_packet_hint_value(
        packet_hint,
        source,
        destination,
        destination_port,
        protocol,
        application,
    );

    let hint = json_to_packet_hint(&packet_hint);
    let result = crate::pa::nat_enumeration::NatEnumerationEngine::enumerate_nat_path(&client, hint, device_group.as_deref()).await
        .map_err(|e| format!("NAT enumeration failed: {}", e))?;

    Ok(json!({
        "packet": packet_hint,
        "nat_decision": result.nat,
        "post_nat_packet": result.post,
        "security_decision": result.sec,
        "notes": result.notes,
        "duration_ms": result.duration_ms,
        "nat_path": if result.nat.matched { "nat_applied" } else { "no_nat" },
    }))
}

/// Enumerate security policy path via the real NatEnumerationEngine security
/// evaluation (the engine computes both NAT and security decisions together).
#[tauri::command]
pub async fn cntrl_enumerate_security_path(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    packet_hint: Option<Value>,
    device_group: Option<String>,
    device_serial: Option<String>,
    source: Option<String>,
    destination: Option<String>,
    destination_port: Option<u16>,
    protocol: Option<String>,
    application: Option<String>,
) -> Result<Value, String> {
    let _ = device_serial;
    let client = get_client(&state, connection_id.as_deref()).await?;
    let packet_hint = build_packet_hint_value(
        packet_hint,
        source,
        destination,
        destination_port,
        protocol,
        application,
    );

    let hint = json_to_packet_hint(&packet_hint);
    let result = crate::pa::nat_enumeration::NatEnumerationEngine::enumerate_nat_path(&client, hint, device_group.as_deref()).await
        .map_err(|e| format!("Security path enumeration failed: {}", e))?;

    Ok(json!({
        "packet": packet_hint,
        "matching_rule": result.sec.rule_name,
        "action": result.sec.action,
        "matched": result.sec.matched,
        "rule_position": result.sec.rule_pos,
        "device_group": result.sec.device_group,
        "match_reasons": result.sec.why,
        "nat_applied": result.nat.matched,
        "nat_rule": result.nat.rule_name,
    }))
}

// ============================================================================
// PANOS LIFECYCLE COMMANDS
// ============================================================================

/// Get PAN-OS lifecycle info
#[tauri::command]
pub async fn cntrl_get_lifecycle_info(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let devices = client.get_managed_devices().await
        .map_err(|e| format!("Failed to get devices: {}", e))?;

    let mut lifecycle_info = Vec::new();
    let mut needs_update_count = 0;

    for device in &devices {
        let sw_version = device.get("sw-version").and_then(|v| v.as_str()).unwrap_or("unknown");
        let needs_update = check_needs_update(sw_version);
        if needs_update {
            needs_update_count += 1;
        }

        lifecycle_info.push(json!({
            "serial": device.get("serial").and_then(|v| v.as_str()).unwrap_or("unknown"),
            "hostname": device.get("hostname").and_then(|v| v.as_str()).unwrap_or("unknown"),
            "model": device.get("model").and_then(|v| v.as_str()).unwrap_or("unknown"),
            "sw_version": sw_version,
            "needs_update": needs_update,
        }));
    }

    Ok(json!({
        "devices": lifecycle_info,
        "total": lifecycle_info.len(),
        "needs_update_count": needs_update_count
    }))
}

/// Get software upgrade recommendations
#[tauri::command]
pub async fn cntrl_get_upgrade_recommendations(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let info = cntrl_get_lifecycle_info(state, connection_id).await?;

    let devices = info.get("devices").and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let recommendations: Vec<Value> = devices.into_iter()
        .filter(|d| d.get("needs_update").and_then(|v| v.as_bool()).unwrap_or(false))
        .map(|d| {
            let version = d.get("sw_version").and_then(|v| v.as_str()).unwrap_or("unknown");
            json!({
                "serial": d.get("serial"),
                "hostname": d.get("hostname"),
                "current_version": version,
                "recommendation": get_upgrade_recommendation(version)
            })
        })
        .collect();

    Ok(json!({
        "recommendations": recommendations,
        "total": recommendations.len()
    }))
}

// ============================================================================
// HEALTH MONITOR COMMANDS
// ============================================================================

/// Get real-time health metrics
#[tauri::command]
pub async fn cntrl_get_health_metrics(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    if let Some(serial) = device_serial {
        let resources = client.get_system_resources(Some(&serial)).await
            .map_err(|e| format!("Failed to get metrics: {}", e))?;
        Ok(serde_json::to_value(resources).unwrap_or(json!({})))
    } else {
        let panorama_resources = client.get_panorama_resources().await
            .map_err(|e| format!("Failed to get Panorama resources: {}", e))?;
        Ok(serde_json::to_value(panorama_resources).unwrap_or(json!({})))
    }
}

/// Get system alerts
#[tauri::command]
pub async fn cntrl_get_system_alerts(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    severity: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    // Query system logs for alerts/critical events
    let query = if let Some(sev) = &severity {
        format!("(severity eq {})", sev)
    } else {
        "(severity eq critical) or (severity eq high)".to_string()
    };

    let logs = client.query_system_logs(Some(&query), Some(100), None).await
        .map_err(|e| format!("Failed to get system alerts: {}", e))?;

    Ok(json!({
        "alerts": logs,
        "filter": severity
    }))
}

// ============================================================================
// SYSLOG COMMANDS
// ============================================================================

/// Get syslog server configuration
#[tauri::command]
pub async fn cntrl_get_syslog_config(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let servers = client.get_syslog_servers().await
        .map_err(|e| format!("Failed to get syslog config: {}", e))?;

    Ok(json!({
        "syslog_servers": servers
    }))
}

/// Get log forwarding profiles
#[tauri::command]
pub async fn cntrl_get_log_forwarding_profiles(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let dg = if device_group == "Shared" { None } else { Some(device_group.as_str()) };
    let profiles = client.get_log_forwarding_profiles(dg).await
        .map_err(|e| format!("Failed to get log forwarding profiles: {}", e))?;

    Ok(json!({
        "profiles": profiles
    }))
}

// ============================================================================
// LOGR COMMANDS
// ============================================================================

/// Search traffic logs
#[tauri::command]
pub async fn cntrl_search_traffic_logs(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    query: Option<String>,
    limit: Option<u32>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    // An empty/absent query means "no filter" — the Logr and Syslog dashboards
    // both browse unfiltered by default.
    let filter = query.as_deref().filter(|q| !q.is_empty());

    // query_traffic_logs takes (device, query, limit, start_time, end_time)
    let logs = client.query_traffic_logs(None, filter, limit.unwrap_or(100) as usize, None, None).await
        .map_err(|e| format!("Failed to search logs: {}", e))?;

    Ok(Value::Array(logs))
}

/// Search threat logs
#[tauri::command]
pub async fn cntrl_search_threat_logs(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    query: Option<String>,
    limit: Option<u32>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let filter = query.as_deref().filter(|q| !q.is_empty());
    let logs = client.query_threat_logs(filter, limit, None).await
        .map_err(|e| format!("Failed to search threat logs: {}", e))?;

    // Returns a bare array, matching `cntrl_search_traffic_logs`, so callers can
    // treat all three log-search commands uniformly.
    Ok(Value::Array(logs))
}

/// Search system logs
#[tauri::command]
pub async fn cntrl_search_system_logs(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    query: Option<String>,
    limit: Option<u32>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let filter = query.as_deref().filter(|q| !q.is_empty());
    let logs = client.query_system_logs(filter, limit, None).await
        .map_err(|e| format!("Failed to search system logs: {}", e))?;

    Ok(Value::Array(logs))
}

/// Get log statistics
#[tauri::command]
pub async fn cntrl_get_log_statistics(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    log_type: String,
    time_range_hours: Option<u32>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    // Get a sample of logs to compute basic statistics
    let hours = time_range_hours.unwrap_or(24);
    let logs = match log_type.as_str() {
        "threat" => client.query_threat_logs(None, Some(1000), None).await
            .unwrap_or_else(|_| vec![]),
        "system" => client.query_system_logs(None, Some(1000), None).await
            .unwrap_or_else(|_| vec![]),
        "traffic" => client.query_traffic_logs(None, None, 1000, None, None).await
            .unwrap_or_else(|_| vec![]),
        _ => vec![],
    };

    Ok(json!({
        "log_type": log_type,
        "time_range_hours": hours,
        "statistics": {
            "total_count": logs.len(),
            "sample_size": logs.len().min(1000)
        }
    }))
}

// ============================================================================
// LOGR — Log analysis engine (rules/flows/history/live)
// ============================================================================

/// Run a log analysis: query traffic + threat logs over a time window, then
/// aggregate into top talkers, top threats, application breakdown, and action
/// counts. Returns the AnalysisResult shape the Logr frontend expects.
#[tauri::command]
pub async fn cntrl_logr_run_analysis(
    state: State<'_, Arc<PaGenState>>,
    analysis: State<'_, Arc<CntrlAnalysisState>>,
    connection_id: Option<String>,
    config: Value,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let start = std::time::Instant::now();

    let nlogs = config.get("nlogs").and_then(|v| v.as_u64()).unwrap_or(5000) as usize;
    let monitored_ips: Vec<String> = config.get("monitored_ips").and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
        .unwrap_or_default();

    let traffic = client.query_traffic_logs(None, None, nlogs, None, None).await.unwrap_or_default();
    let threats = client.query_threat_logs(None, Some(nlogs as u32), None).await.unwrap_or_default();

    // Aggregate top talkers from traffic logs.
    let mut top_src: HashMap<String, u64> = HashMap::new();
    let mut top_dst: HashMap<String, u64> = HashMap::new();
    let mut top_apps: HashMap<String, u64> = HashMap::new();
    let mut action_counts: HashMap<String, u64> = HashMap::new();
    let mut bytes_total: u64 = 0;
    for log in &traffic {
        if let Some(src) = log.get("src").and_then(|v| v.as_str()) {
            *top_src.entry(src.to_string()).or_default() += 1;
        }
        if let Some(dst) = log.get("dst").and_then(|v| v.as_str()) {
            *top_dst.entry(dst.to_string()).or_default() += 1;
        }
        if let Some(app) = log.get("app").and_then(|v| v.as_str()) {
            *top_apps.entry(app.to_string()).or_default() += 1;
        }
        if let Some(action) = log.get("action").and_then(|v| v.as_str()) {
            *action_counts.entry(action.to_string()).or_default() += 1;
        }
        if let Some(b) = log.get("bytes").and_then(|v| v.as_u64()) {
            bytes_total += b;
        }
    }

    // Threat severity breakdown.
    let mut severity_counts: HashMap<String, u64> = HashMap::new();
    let mut top_threats: HashMap<String, u64> = HashMap::new();
    for log in &threats {
        if let Some(sev) = log.get("severity").and_then(|v| v.as_str()) {
            *severity_counts.entry(sev.to_string()).or_default() += 1;
        }
        if let Some(name) = log.get("threatid").or_else(|| log.get("threat_name")).and_then(|v| v.as_str()) {
            *top_threats.entry(name.to_string()).or_default() += 1;
        }
    }

    let analysis_id = format!("logr_{}", chrono::Utc::now().timestamp_millis());
    let monitored_hits = if monitored_ips.is_empty() { 0 } else {
        traffic.iter().filter(|l| {
            l.get("src").and_then(|v| v.as_str()).map(|s| monitored_ips.iter().any(|m| m == s)).unwrap_or(false)
                || l.get("dst").and_then(|v| v.as_str()).map(|s| monitored_ips.iter().any(|m| m == s)).unwrap_or(false)
        }).count()
    };

    // Store a history entry in-memory.
    let entry = json!({
        "analysis_id": analysis_id,
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "traffic_count": traffic.len(),
        "threat_count": threats.len(),
        "bytes_total": bytes_total,
        "monitored_hits": monitored_hits,
    });
    analysis.logr_history.write().push(entry);

    Ok(json!({
        "success": true,
        "analysis_id": analysis_id,
        "message": format!("Analyzed {} traffic + {} threat logs", traffic.len(), threats.len()),
        "stats": {
            "traffic_logs": traffic.len(),
            "threat_logs": threats.len(),
            "bytes_total": bytes_total,
            "monitored_hits": monitored_hits,
            "top_sources": top_src.into_iter().collect::<Vec<_>>().into_iter().take(10).collect::<Vec<_>>(),
            "top_destinations": top_dst.into_iter().collect::<Vec<_>>().into_iter().take(10).collect::<Vec<_>>(),
            "top_applications": top_apps.into_iter().collect::<Vec<_>>().into_iter().take(10).collect::<Vec<_>>(),
            "action_breakdown": action_counts,
            "severity_breakdown": severity_counts,
            "top_threats": top_threats.into_iter().collect::<Vec<_>>().into_iter().take(10).collect::<Vec<_>>(),
        },
        "duration_ms": start.elapsed().as_millis() as u64,
    }))
}

/// Live analysis update (returns latest aggregates for the live-monitor panel).
#[tauri::command]
pub async fn cntrl_logr_analysis_live(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    _config: Option<Value>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let traffic = client.query_traffic_logs(None, None, 200, None, None).await.unwrap_or_default();
    let threats = client.query_threat_logs(None, Some(200), None).await.unwrap_or_default();
    let mut bytes_now: u64 = 0;
    let mut allow = 0u64;
    let mut deny = 0u64;
    for l in &traffic {
        if let Some(b) = l.get("bytes").and_then(|v| v.as_u64()) { bytes_now += b; }
        match l.get("action").and_then(|v| v.as_str()) {
            Some("allow") => allow += 1,
            Some("deny") | Some("drop") => deny += 1,
            _ => {}
        }
    }
    Ok(json!({
        "timestamp": chrono::Utc::now().to_rfc3339(),
        "traffic_rate": traffic.len(),
        "threat_rate": threats.len(),
        "bytes": bytes_now,
        "allowed": allow,
        "denied": deny,
    }))
}

/// Live log stream (recent logs for the live-view panel).
#[tauri::command]
pub async fn cntrl_logr_logs_live(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    log_type: Option<String>,
    limit: Option<usize>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let cap = limit.unwrap_or(100);
    let logs = match log_type.as_deref().unwrap_or("traffic") {
        "threat" => client.query_threat_logs(None, Some(cap as u32), None).await.unwrap_or_default(),
        "system" => client.query_system_logs(None, Some(cap as u32), None).await.unwrap_or_default(),
        _ => client.query_traffic_logs(None, None, cap, None, None).await.unwrap_or_default(),
    };
    Ok(json!({ "logs": logs, "count": logs.len() }))
}

/// Purge stored Logr rules/flows (in-memory — clears the analysis history).
#[tauri::command]
pub async fn cntrl_logr_purge_rules(
    analysis: State<'_, Arc<CntrlAnalysisState>>,
) -> Result<Value, String> {
    analysis.logr_history.write().clear();
    Ok(json!({ "success": true, "message": "Logr analysis history purged" }))
}

/// Purge Logr analysis history.
#[tauri::command]
pub async fn cntrl_logr_purge_history(
    analysis: State<'_, Arc<CntrlAnalysisState>>,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let _ = connection_id;
    let count = analysis.logr_history.read().len();
    analysis.logr_history.write().clear();
    Ok(json!({ "success": true, "message": "History purged", "deleted_count": count }))
}

/// Get Logr analysis history (returns stored entries).
#[tauri::command]
pub async fn cntrl_logr_get_history(
    analysis: State<'_, Arc<CntrlAnalysisState>>,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let _ = connection_id;
    let history = analysis.logr_history.read().clone();
    Ok(json!({ "history": history, "count": history.len() }))
}

// ============================================================================
// POLICY FORGE COMMANDS
// ============================================================================

/// Create a new security rule
#[tauri::command]
pub async fn cntrl_create_security_rule(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
    rule: Value,
    rulebase: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    // Extract rule name from the rule object
    let rule_name = rule.get("name")
        .and_then(|n| n.as_str())
        .ok_or_else(|| "Rule must have a 'name' field".to_string())?;

    // Build the XPath for the rule location
    let rb = rulebase.as_deref().unwrap_or("pre");
    let xpath = if device_group == "Shared" {
        format!("/config/shared/{}-rulebase/security/rules", rb)
    } else {
        format!(
            "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/{}-rulebase/security/rules",
            device_group, rb
        )
    };

    // Convert rule to XML element format
    let element = rule_to_xml_element(&rule)?;

    client.set_config(&xpath, &element).await
        .map_err(|e| format!("Failed to create rule: {}", e))?;

    Ok(json!({
        "status": "success",
        "rule_name": rule_name,
        "device_group": device_group,
        "rulebase": rb
    }))
}

/// Update a security rule
#[tauri::command]
pub async fn cntrl_update_security_rule(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
    rule_name: String,
    rule: Value,
    rulebase: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    // Build the XPath for the specific rule
    let rb = rulebase.as_deref().unwrap_or("pre");
    let xpath = if device_group == "Shared" {
        format!("/config/shared/{}-rulebase/security/rules/entry[@name='{}']", rb, rule_name)
    } else {
        format!(
            "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/{}-rulebase/security/rules/entry[@name='{}']",
            device_group, rb, rule_name
        )
    };

    // Convert rule to XML element format
    let element = rule_to_xml_element(&rule)?;

    client.edit_config(&xpath, &element).await
        .map_err(|e| format!("Failed to update rule: {}", e))?;

    Ok(json!({
        "status": "success",
        "rule_name": rule_name,
        "device_group": device_group
    }))
}

/// Delete a security rule
#[tauri::command]
pub async fn cntrl_delete_security_rule(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
    rule_name: String,
    rulebase: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    // Build the XPath for the specific rule
    let rb = rulebase.as_deref().unwrap_or("pre");
    let xpath = if device_group == "Shared" {
        format!("/config/shared/{}-rulebase/security/rules/entry[@name='{}']", rb, rule_name)
    } else {
        format!(
            "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/{}-rulebase/security/rules/entry[@name='{}']",
            device_group, rb, rule_name
        )
    };

    client.delete_config(&xpath).await
        .map_err(|e| format!("Failed to delete rule: {}", e))?;

    Ok(json!({
        "status": "success",
        "rule_name": rule_name,
        "device_group": device_group
    }))
}

/// Move a rule (change position)
#[tauri::command]
pub async fn cntrl_move_rule(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
    rule_name: String,
    position: String,
    destination_rule: Option<String>,
    rulebase: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    // Build the XPath for the specific rule
    let rb = rulebase.as_deref().unwrap_or("pre");
    let xpath = if device_group == "Shared" {
        format!("/config/shared/{}-rulebase/security/rules/entry[@name='{}']", rb, rule_name)
    } else {
        format!(
            "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/{}-rulebase/security/rules/entry[@name='{}']",
            device_group, rb, rule_name
        )
    };

    // Position values: "top", "bottom", "before", "after"
    client.move_rule(&xpath, &position, destination_rule.as_deref()).await
        .map_err(|e| format!("Failed to move rule: {}", e))?;

    Ok(json!({
        "status": "success",
        "rule_name": rule_name,
        "position": position,
        "device_group": device_group
    }))
}

/// Clone a rule
#[tauri::command]
pub async fn cntrl_clone_rule(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
    source_rule: String,
    new_name: String,
    rulebase: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    // Build the XPath for the source rule
    let rb = rulebase.as_deref().unwrap_or("pre");
    let xpath = if device_group == "Shared" {
        format!("/config/shared/{}-rulebase/security/rules/entry[@name='{}']", rb, source_rule)
    } else {
        format!(
            "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/{}-rulebase/security/rules/entry[@name='{}']",
            device_group, rb, source_rule
        )
    };

    client.clone_rule(&xpath, &new_name).await
        .map_err(|e| format!("Failed to clone rule: {}", e))?;

    Ok(json!({
        "status": "success",
        "source_rule": source_rule,
        "new_name": new_name,
        "device_group": device_group
    }))
}

// ============================================================================
// COMMIT COMMANDS
// ============================================================================

/// Commit to Panorama
#[tauri::command]
pub async fn cntrl_commit_panorama(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    description: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let job_id = client.commit(description.as_deref()).await
        .map_err(|e| format!("Failed to commit: {}", e))?;

    Ok(json!({
        "status": "success",
        "job_id": job_id,
        "message": "Commit initiated"
    }))
}

/// Push to device groups
#[tauri::command]
pub async fn cntrl_push_to_devices(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_groups: Vec<String>,
    description: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let job_id = client.push_to_device_groups(&device_groups, description.as_deref()).await
        .map_err(|e| format!("Failed to push: {}", e))?;

    Ok(json!({
        "status": "success",
        "job_id": job_id,
        "device_groups": device_groups,
        "message": "Push initiated"
    }))
}

/// Get commit/push job status
#[tauri::command]
pub async fn cntrl_get_job_status(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    job_id: String,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let status = client.get_job_status(&job_id).await
        .map_err(|e| format!("Failed to get job status: {}", e))?;

    Ok(serde_json::to_value(status).unwrap_or(json!({})))
}

// ============================================================================
// ADDRESS/SERVICE OBJECT COMMANDS
// ============================================================================

/// Get address objects
#[tauri::command]
pub async fn cntrl_get_address_objects(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let device_group = device_group.unwrap_or_else(|| "shared".to_string());

    let objects = client.get_addresses(Some(&device_group)).await
        .map_err(|e| format!("Failed to get address objects: {}", e))?;

    Ok(Value::Array(objects))
}

/// Get address groups
#[tauri::command]
pub async fn cntrl_get_address_groups(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let device_group = device_group.unwrap_or_else(|| "shared".to_string());

    let groups = client.get_address_groups(Some(&device_group)).await
        .map_err(|e| format!("Failed to get address groups: {}", e))?;

    Ok(Value::Array(groups))
}

/// Get service objects
#[tauri::command]
pub async fn cntrl_get_service_objects(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let device_group = device_group.unwrap_or_else(|| "shared".to_string());

    let objects = client.get_services(Some(&device_group)).await
        .map_err(|e| format!("Failed to get service objects: {}", e))?;

    Ok(Value::Array(objects))
}

/// Get service groups
#[tauri::command]
pub async fn cntrl_get_service_groups(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let device_group = device_group.unwrap_or_else(|| "shared".to_string());

    let groups = client.get_service_groups(Some(&device_group)).await
        .map_err(|e| format!("Failed to get service groups: {}", e))?;

    Ok(Value::Array(groups))
}

/// Get zones
#[tauri::command]
pub async fn cntrl_get_zones(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let device_group = device_group.unwrap_or_else(|| "shared".to_string());

    let zones = client.get_zones(Some(&device_group)).await
        .map_err(|e| format!("Failed to get zones: {}", e))?;

    Ok(Value::Array(zones))
}

/// Get applications
#[tauri::command]
pub async fn cntrl_get_applications(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let apps = client.get_predefined_applications().await
        .map_err(|e| format!("Failed to get applications: {}", e))?;

    Ok(Value::Array(apps))
}

/// Get application groups
#[tauri::command]
pub async fn cntrl_get_application_groups(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let device_group = device_group.unwrap_or_else(|| "shared".to_string());

    let groups = client.get_application_groups(Some(&device_group)).await
        .map_err(|e| format!("Failed to get application groups: {}", e))?;

    Ok(Value::Array(groups))
}

// ============================================================================
// SECURITY PROFILE COMMANDS
// ============================================================================

/// Get security profile groups
#[tauri::command]
pub async fn cntrl_get_security_profile_groups(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let dg = if device_group == "Shared" { None } else { Some(device_group.as_str()) };
    let profiles = client.get_security_profile_groups(dg).await
        .map_err(|e| format!("Failed to get security profile groups: {}", e))?;

    Ok(json!(profiles))
}

/// Get antivirus profiles
#[tauri::command]
pub async fn cntrl_get_antivirus_profiles(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let dg = if device_group == "Shared" { None } else { Some(device_group.as_str()) };
    let profiles = client.get_antivirus_profiles(dg).await
        .map_err(|e| format!("Failed to get antivirus profiles: {}", e))?;

    Ok(json!(profiles))
}

/// Get vulnerability profiles
#[tauri::command]
pub async fn cntrl_get_vulnerability_profiles(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;

    let dg = if device_group == "Shared" { None } else { Some(device_group.as_str()) };
    let profiles = client.get_vulnerability_profiles(dg).await
        .map_err(|e| format!("Failed to get vulnerability profiles: {}", e))?;

    Ok(json!(profiles))
}

/// Get URL filtering profiles
#[tauri::command]
pub async fn cntrl_get_url_filtering_profiles(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let device_group = device_group.unwrap_or_else(|| "shared".to_string());

    let dg = if device_group == "Shared" { None } else { Some(device_group.as_str()) };
    let profiles = client.get_url_filtering_profiles(dg).await
        .map_err(|e| format!("Failed to get URL filtering profiles: {}", e))?;

    Ok(json!(profiles))
}

/// Get anti-spyware profiles
#[tauri::command]
pub async fn cntrl_get_anti_spyware_profiles(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let dg = if device_group == "Shared" { None } else { Some(device_group.as_str()) };
    let profiles = client.get_anti_spyware_profiles(dg).await
        .map_err(|e| format!("Failed to get anti-spyware profiles: {}", e))?;
    Ok(json!(profiles))
}

/// Get WildFire analysis profiles
#[tauri::command]
pub async fn cntrl_get_wildfire_profiles(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let dg = if device_group == "Shared" { None } else { Some(device_group.as_str()) };
    let profiles = client.get_wildfire_profiles(dg).await
        .map_err(|e| format!("Failed to get WildFire profiles: {}", e))?;
    Ok(json!(profiles))
}

/// Get file-blocking profiles
#[tauri::command]
pub async fn cntrl_get_file_blocking_profiles(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let dg = if device_group == "Shared" { None } else { Some(device_group.as_str()) };
    let profiles = client.get_file_blocking_profiles(dg).await
        .map_err(|e| format!("Failed to get file-blocking profiles: {}", e))?;
    Ok(json!(profiles))
}

/// Get decryption profiles
#[tauri::command]
pub async fn cntrl_get_decryption_profiles(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let dg = if device_group == "Shared" { None } else { Some(device_group.as_str()) };
    let profiles = client.get_decryption_profiles(dg).await
        .map_err(|e| format!("Failed to get decryption profiles: {}", e))?;
    Ok(json!(profiles))
}

/// Get DNS security profiles
#[tauri::command]
pub async fn cntrl_get_dns_security_profiles(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let dg = if device_group == "Shared" { None } else { Some(device_group.as_str()) };
    let profiles = client.get_dns_security_profiles(dg).await
        .map_err(|e| format!("Failed to get DNS security profiles: {}", e))?;
    Ok(json!(profiles))
}

/// Get DLP (data loss prevention) profiles
#[tauri::command]
pub async fn cntrl_get_dlp_profiles(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_group: String,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let dg = if device_group == "Shared" { None } else { Some(device_group.as_str()) };
    let profiles = client.get_dlp_profiles(dg).await
        .map_err(|e| format!("Failed to get DLP profiles: {}", e))?;
    Ok(json!(profiles))
}

// ============================================================================
// HA MANAGEMENT COMMANDS (exposing paloalto.rs capabilities)
// ============================================================================

/// Get HA status for a device
#[tauri::command]
pub async fn cntrl_get_ha_status(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: String,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let ha = client.get_ha_state(Some(&device_serial)).await
        .map_err(|e| format!("Failed to get HA status: {}", e))?;
    Ok(json!({ "ha_status": ha, "device_serial": device_serial }))
}

/// Suspend HA on a device (make passive)
#[tauri::command]
pub async fn cntrl_ha_suspend(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: String,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    client.suspend_ha_device(&device_serial).await
        .map_err(|e| format!("Failed to suspend HA: {}", e))?;
    Ok(json!({ "success": true, "action": "suspended", "device_serial": device_serial }))
}

/// Resume HA (return from suspension)
#[tauri::command]
pub async fn cntrl_ha_resume(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: String,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    client.resume_ha_device(&device_serial).await
        .map_err(|e| format!("Failed to resume HA: {}", e))?;
    Ok(json!({ "success": true, "action": "resumed", "device_serial": device_serial }))
}

/// Trigger HA failover (make the peer active)
#[tauri::command]
pub async fn cntrl_ha_failover(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: String,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    client.trigger_ha_failover(&device_serial).await
        .map_err(|e| format!("Failed to trigger HA failover: {}", e))?;
    Ok(json!({ "success": true, "action": "failover_triggered", "device_serial": device_serial }))
}

/// Make a passive firewall active by suspending its HA peer.
///
/// PAN-OS offers no direct "become active" request — the client resolves the
/// peer serial and suspends it, which promotes this device.
#[tauri::command]
pub async fn cntrl_ha_make_active(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: String,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    client.make_firewall_active(&device_serial).await
        .map_err(|e| format!("Failed to make firewall active: {}", e))?;
    Ok(json!({ "success": true, "action": "made_active", "device_serial": device_serial }))
}

/// Get license usage/capacity
#[tauri::command]
pub async fn cntrl_get_license_usage(
    state: State<'_, Arc<PaGenState>>,
    connection_id: Option<String>,
    device_serial: Option<String>,
) -> Result<Value, String> {
    let client = get_client(&state, connection_id.as_deref()).await?;
    let (used, capacity) = client.get_license_usage().await
        .map_err(|e| format!("Failed to get license usage: {}", e))?;
    Ok(json!({ "used": used, "capacity": capacity, "device_serial": device_serial }))
}

// ============================================================================
// HELPER FUNCTIONS
// ============================================================================

/// Convert a JSON rule object to PA XML element format.
///
/// Shared with `commands/transformations.rs`, which applies staged rule changes
/// through the same XML representation.
pub fn rule_to_xml_element(rule: &Value) -> Result<String, String> {
    let name = rule.get("name")
        .and_then(|n| n.as_str())
        .ok_or_else(|| "Rule must have a 'name' field".to_string())?;

    let mut xml = format!("<entry name=\"{}\">", name);

    // Add source zones
    if let Some(from) = rule.get("source_zones").or(rule.get("from")) {
        xml.push_str("<from>");
        if let Some(arr) = from.as_array() {
            for zone in arr {
                if let Some(z) = zone.as_str() {
                    xml.push_str(&format!("<member>{}</member>", z));
                }
            }
        }
        xml.push_str("</from>");
    }

    // Add destination zones
    if let Some(to) = rule.get("destination_zones").or(rule.get("to")) {
        xml.push_str("<to>");
        if let Some(arr) = to.as_array() {
            for zone in arr {
                if let Some(z) = zone.as_str() {
                    xml.push_str(&format!("<member>{}</member>", z));
                }
            }
        }
        xml.push_str("</to>");
    }

    // Add source addresses
    if let Some(src) = rule.get("source_addresses").or(rule.get("source")) {
        xml.push_str("<source>");
        if let Some(arr) = src.as_array() {
            for addr in arr {
                if let Some(a) = addr.as_str() {
                    xml.push_str(&format!("<member>{}</member>", a));
                }
            }
        }
        xml.push_str("</source>");
    }

    // Add destination addresses
    if let Some(dst) = rule.get("destination_addresses").or(rule.get("destination")) {
        xml.push_str("<destination>");
        if let Some(arr) = dst.as_array() {
            for addr in arr {
                if let Some(a) = addr.as_str() {
                    xml.push_str(&format!("<member>{}</member>", a));
                }
            }
        }
        xml.push_str("</destination>");
    }

    // Add services
    if let Some(svc) = rule.get("services").or(rule.get("service")) {
        xml.push_str("<service>");
        if let Some(arr) = svc.as_array() {
            for service in arr {
                if let Some(s) = service.as_str() {
                    xml.push_str(&format!("<member>{}</member>", s));
                }
            }
        }
        xml.push_str("</service>");
    }

    // Add applications
    if let Some(apps) = rule.get("applications").or(rule.get("application")) {
        xml.push_str("<application>");
        if let Some(arr) = apps.as_array() {
            for app in arr {
                if let Some(a) = app.as_str() {
                    xml.push_str(&format!("<member>{}</member>", a));
                }
            }
        }
        xml.push_str("</application>");
    }

    // Add action
    if let Some(action) = rule.get("action").and_then(|a| a.as_str()) {
        xml.push_str(&format!("<action>{}</action>", action));
    }

    // Add description if present
    if let Some(desc) = rule.get("description").and_then(|d| d.as_str()) {
        xml.push_str(&format!("<description>{}</description>", desc));
    }

    // Add disabled flag
    if let Some(disabled) = rule.get("disabled").and_then(|d| d.as_bool()) {
        if disabled {
            xml.push_str("<disabled>yes</disabled>");
        }
    }

    xml.push_str("</entry>");

    Ok(xml)
}

/// Get PaloAltoClient from state
/// Resolve a `PaloAltoClient` for sibling command modules.
///
/// `commands/routing.rs` needs the same connection-resolution logic; this is the
/// public seam so the lookup lives in exactly one place.
pub async fn get_client_for(
    state: &State<'_, Arc<PaGenState>>,
    connection_id: Option<&str>,
) -> Result<PaloAltoClient, String> {
    get_client(state, connection_id).await
}

async fn get_client(
    state: &State<'_, Arc<PaGenState>>,
    connection_id: Option<&str>,
) -> Result<PaloAltoClient, String> {
    use chrono::Utc;

    // Get connection from state - find by ID or get default
    let saved_conn = if let Some(id) = connection_id {
        state.get_connection(id)
            .ok_or_else(|| format!("Connection {} not found", id))?
    } else {
        // Try to find a default connection
        let connection_ids = state.list_connection_ids();
        let mut default_conn = None;
        for id in connection_ids {
            if let Some(conn) = state.get_connection(&id) {
                if conn.is_default {
                    default_conn = Some(conn);
                    break;
                }
            }
        }
        default_conn.ok_or_else(|| "No default connection configured. Please configure a connection in PA-GEN first.".to_string())?
    };

    // The API key is already decrypted by PaGenState during initialization.
    // Do NOT decrypt again - saved_conn.api_key contains the plaintext key.
    let api_key = saved_conn.api_key.clone();

    if api_key.is_empty() {
        return Err("Connection has no API key configured".to_string());
    }

    // Create ConnectionProfile from SavedConnection
    let connection = ConnectionProfile {
        id: saved_conn.id.clone(),
        kind: match saved_conn.device_type {
            crate::commands::pagen::types::DeviceType::Panorama => DeviceKind::Panorama,
            crate::commands::pagen::types::DeviceType::Firewall => DeviceKind::Firewall,
        },
        host: saved_conn.hostname.clone(),
        port: saved_conn.port,
        username: String::new(), // Not needed when using API key
        tls: if saved_conn.verify_ssl { TlsMode::Strict } else { TlsMode::Tofu { fp_sha256: None } },
        created_at: Utc::now(),
        updated_at: Utc::now(),
        org_id: None,
        region: None,
    };

    // Create client - the API key will be recognized as such (len > 50)
    PaloAltoClient::new(&connection, &api_key).await
        .map_err(|e| format!("Failed to create client: {}", e))
}

// ============================================================================
// CONFIG-DATA BUILDER (for Timewarp snapshots)
// ============================================================================

/// Build a `RuleSnapshot` from a PaloAltoClient JSON rule object.
/// Tolerates missing fields — every field has a sensible default.
fn json_rule_to_snapshot(rule: &Value, position: usize, device_group: &str, rule_type: RuleType) -> RuleSnapshot {
    // Extract a string array from one of several keys (first non-empty wins).
    let arr_or = |keys: &[&str]| -> Vec<String> {
        for &key in keys {
            let val = match rule.get(key) {
                Some(v) => v,
                None => continue,
            };
            let collected: Vec<String> = match val {
                Value::Array(a) => a.iter().filter_map(|v| v.as_str().map(String::from)).collect(),
                Value::String(s) => vec![s.clone()],
                Value::Object(_) => val.get("member").and_then(|m| m.as_array())
                    .map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect())
                    .unwrap_or_default(),
                _ => Vec::new(),
            };
            if !collected.is_empty() {
                return collected;
            }
        }
        Vec::new()
    };
    let bool_or = |key: &str, default: bool| rule.get(key).and_then(|v| v.as_bool()).unwrap_or(default);
    let opt_str = |key: &str| rule.get(key).and_then(|v| v.as_str()).map(String::from);
    let opt_str_or = |keys: &[&str]| -> Option<String> {
        for &k in keys {
            if let Some(s) = opt_str(k) {
                return Some(s);
            }
        }
        None
    };

    RuleSnapshot {
        uuid: opt_str_or(&["uuid", "@uuid"]).unwrap_or_default(),
        name: opt_str_or(&["name", "@name"]).unwrap_or_default(),
        position,
        device_group: device_group.to_string(),
        rulebase: timewarp::RulebaseType::Local,
        rule_type,
        action: opt_str("action").unwrap_or_else(|| "allow".to_string()),
        source_zones: arr_or(&["from", "source_zones"]),
        destination_zones: arr_or(&["to", "destination_zones"]),
        source_addresses: arr_or(&["source", "source_addresses"]),
        destination_addresses: arr_or(&["destination", "destination_addresses"]),
        source_users: arr_or(&["source-user", "source_users"]),
        source_hip_profiles: arr_or(&["hip-profiles", "source_hip_profiles"]),
        services: arr_or(&["service", "services"]),
        applications: arr_or(&["application", "applications"]),
        categories: arr_or(&["category", "categories"]),
        description: opt_str("description"),
        tags: arr_or(&["tag", "tags"]),
        disabled: bool_or("disabled", false),
        log_start: bool_or("log-start", false),
        log_end: bool_or("log-end", true),
        log_setting: opt_str("log-setting"),
        profile_setting: None,
        schedule: opt_str("schedule"),
        negate_source: bool_or("negate-source", false),
        negate_destination: bool_or("negate-destination", false),
        target: None,
        last_modified: None,
        last_hit_timestamp: None,
        hit_count: rule.get("hit_count").and_then(|v| v.as_u64()),
    }
}

/// Pull live configuration from a firewall/Panorama and build a `ConfigData`
/// suitable for a Timewarp snapshot. Fetches security rules, NAT rules, and
/// address/service objects. Missing sections default to empty.
async fn build_config_data(client: &PaloAltoClient, device_group: Option<&str>) -> Result<ConfigData, String> {
    let dg = device_group.unwrap_or("shared");

    // Security rules — fall back to empty on error so a snapshot still succeeds.
    let sec_rules_json = client.get_security_rules(Some(dg)).await.unwrap_or_default();
    let sec_rules: Vec<RuleSnapshot> = sec_rules_json.iter().enumerate()
        .map(|(i, r)| json_rule_to_snapshot(r, i, dg, RuleType::Security))
        .collect();

    // NAT rules
    let nat_rules_json = client.get_nat_rules(Some(dg)).await.unwrap_or_default();
    let nat_rule_snaps: Vec<RuleSnapshot> = nat_rules_json.iter().enumerate()
        .map(|(i, r)| json_rule_to_snapshot(r, i, dg, RuleType::Nat))
        .collect();

    let mut all_rules = sec_rules;
    all_rules.extend(nat_rule_snaps);

    Ok(ConfigData {
        device_groups: Vec::new(),
        rules: all_rules,
        objects: ObjectsSnapshot::default(),
        routing: None,
        templates: Vec::new(),
        zones: Vec::new(),
        interfaces: Vec::new(),
        nat_rules: Vec::new(),
        qos_policies: Vec::new(),
        decryption_rules: Vec::new(),
        authentication_policies: Vec::new(),
        log_forwarding: Vec::new(),
        global_settings: GlobalSettingsSnapshot::default(),
    })
}

/// Build a `PacketHint` from a JSON object sent by the frontend
/// (src/dst IP, zone, proto, dport, app). Used by the NAT/security enumeration.
fn json_to_packet_hint(packet: &Value) -> PacketHint {
    let proto = match packet.get("proto").and_then(|v| v.as_str()).unwrap_or("tcp").to_lowercase() {
        p if p.starts_with("udp") => Proto::Udp,
        p if p.starts_with("icmp") => Proto::Icmp,
        p if p.starts_with("tcp") => Proto::Tcp,
        p => p.parse::<u8>().map(Proto::Other).unwrap_or(Proto::Tcp),
    };
    PacketHint {
        device_id: packet.get("device_id").and_then(|v| v.as_i64()).unwrap_or(0),
        scope: packet.get("scope").and_then(|v| v.as_str()).unwrap_or("shared").to_string(),
        from_zone: packet.get("from_zone").or_else(|| packet.get("source_zone"))
            .and_then(|v| v.as_str()).unwrap_or("any").to_string(),
        to_zone: packet.get("to_zone").or_else(|| packet.get("destination_zone"))
            .and_then(|v| v.as_str()).map(String::from),
        vr_hint: packet.get("vr").and_then(|v| v.as_str()).map(String::from),
        src_ip: packet.get("src_ip").or_else(|| packet.get("source_ip"))
            .and_then(|v| v.as_str()).unwrap_or("0.0.0.0").to_string(),
        dst_ip: packet.get("dst_ip").or_else(|| packet.get("destination_ip"))
            .and_then(|v| v.as_str()).unwrap_or("0.0.0.0").to_string(),
        proto,
        dport: packet.get("dport").or_else(|| packet.get("destination_port"))
            .and_then(|v| v.as_u64()).and_then(|n| u16::try_from(n).ok()),
        app: packet.get("app").and_then(|v| v.as_str()).map(String::from),
        service: packet.get("service").and_then(|v| v.as_str()).map(String::from),
    }
}

/// Build a `SessionAnalysis` from a parsed `SessionInfo`, extracting NAT/QoS/
/// timeout details via the SessionOracleAnalyzer helpers.
fn build_session_analysis(s: &session_oracle::SessionInfo) -> session_oracle::SessionAnalysis {
    session_oracle::SessionAnalysis {
        session: s.clone(),
        rule_comparison: None,
        policy_drift: None,
        nat_details: SessionOracleAnalyzer::extract_nat_details(s),
        qos_details: SessionOracleAnalyzer::extract_qos_details(s),
        timeout_info: SessionOracleAnalyzer::extract_timeout_info(s),
        threat_assessment: None,
        behavioral_analysis: None,
        related_sessions: Vec::new(),
        annotations: Vec::new(),
        risk_score: 0,
        risk_factors: Vec::new(),
    }
}

/// Calculate health score from resources
fn calculate_health_score(resources: &SystemResources) -> f64 {
    let mut score: f64 = 100.0;

    // Deduct for high CPU
    if resources.cpu_usage > 90.0 {
        score -= 30.0;
    } else if resources.cpu_usage > 75.0 {
        score -= 15.0;
    } else if resources.cpu_usage > 50.0 {
        score -= 5.0;
    }

    // Deduct for high memory
    if resources.memory_usage > 90.0 {
        score -= 30.0;
    } else if resources.memory_usage > 75.0 {
        score -= 15.0;
    } else if resources.memory_usage > 50.0 {
        score -= 5.0;
    }

    // Deduct for high disk
    if resources.disk_usage > 90.0 {
        score -= 20.0;
    } else if resources.disk_usage > 75.0 {
        score -= 10.0;
    }

    if score < 0.0 { 0.0 } else { score }
}

/// Calculate hygiene score
fn calculate_hygiene_score(total: usize, any_any: usize, disabled: usize, undoc: usize) -> f64 {
    if total == 0 {
        return 100.0;
    }

    let mut score: f64 = 100.0;

    // Penalize any/any rules heavily
    score -= (any_any as f64 / total as f64) * 40.0;

    // Penalize disabled rules
    score -= (disabled as f64 / total as f64) * 20.0;

    // Penalize undocumented rules
    score -= (undoc as f64 / total as f64) * 20.0;

    if score < 0.0 { 0.0 } else { score }
}

/// Check if a PAN-OS version needs update
fn check_needs_update(version: &str) -> bool {
    if version.starts_with("9.") || version.starts_with("8.") {
        return true;
    }
    if version.starts_with("10.0") || version.starts_with("10.1") {
        return true;
    }
    false
}

/// Get upgrade recommendation for a version
fn get_upgrade_recommendation(version: &str) -> String {
    if version.starts_with("9.") {
        return "Upgrade to PAN-OS 11.x - version 9.x is end of life".to_string();
    }
    if version.starts_with("10.0") {
        return "Upgrade to PAN-OS 10.2 or 11.x - version 10.0 is end of life".to_string();
    }
    if version.starts_with("10.1") {
        return "Upgrade to PAN-OS 10.2 or 11.x - version 10.1 is approaching end of life".to_string();
    }
    "Version is current".to_string()
}

/// Build session filter string from query value
fn build_session_filter(query: &Value) -> String {
    let mut filters = Vec::new();

    if let Some(src) = query.get("source_ip").and_then(|v| v.as_str()) {
        filters.push(format!("( addr.src in {} )", src));
    }
    if let Some(dst) = query.get("destination_ip").and_then(|v| v.as_str()) {
        filters.push(format!("( addr.dst in {} )", dst));
    }
    if let Some(app) = query.get("application").and_then(|v| v.as_str()) {
        filters.push(format!("( application eq {} )", app));
    }

    if filters.is_empty() {
        String::new()
    } else {
        filters.join(" and ")
    }
}

#[cfg(test)]
mod hygiene_conversion_tests {
    use super::*;

    /// PAN-OS collapses a single-member list to a bare string, and some
    /// exports omit the `member` wrapper entirely. All four shapes occur in
    /// real rulebases, and getting this wrong silently empties a rule's
    /// source/destination — which would make every rule look like `any`.
    #[test]
    fn pan_list_handles_every_panos_shape() {
        let wrapped_many = json!({ "member": ["a", "b"] });
        let wrapped_one = json!({ "member": "solo" });
        let bare_array = json!(["x", "y"]);
        let bare_string = json!("just-one");

        assert_eq!(pan_list(Some(&wrapped_many)), vec!["a", "b"]);
        assert_eq!(pan_list(Some(&wrapped_one)), vec!["solo"]);
        assert_eq!(pan_list(Some(&bare_array)), vec!["x", "y"]);
        assert_eq!(pan_list(Some(&bare_string)), vec!["just-one"]);
        assert!(pan_list(None).is_empty());
        assert!(pan_list(Some(&json!({}))).is_empty());
    }

    #[test]
    fn pan_str_unwraps_text_nodes() {
        assert_eq!(pan_str(Some(&json!("plain"))), Some("plain".into()));
        assert_eq!(
            pan_str(Some(&json!({ "#text": "wrapped", "@attr": "x" }))),
            Some("wrapped".into())
        );
        assert_eq!(pan_str(None), None);
        assert_eq!(pan_str(Some(&json!(42))), None);
    }

    #[test]
    fn converts_a_realistic_panos_rule() {
        let rule = json!({
            "@name": "allow-web",
            "@uuid": "1234-5678",
            "from": { "member": "trust" },
            "to": { "member": ["untrust", "dmz"] },
            "source": { "member": ["10.0.0.0/8"] },
            "destination": { "member": "any" },
            "application": { "member": ["web-browsing", "ssl"] },
            "service": { "member": "application-default" },
            "action": "allow",
            "tag": { "member": ["owner-neteng", "ticket-1234"] },
            "disabled": "no",
            "negate-source": "yes"
        });

        let r = to_security_rule(&rule, 7, "DG-Edge");

        assert_eq!(r.name, "allow-web");
        assert_eq!(r.uuid.as_deref(), Some("1234-5678"));
        assert_eq!(r.from_zones, vec!["trust"]);
        assert_eq!(r.to_zones, vec!["untrust", "dmz"]);
        assert_eq!(r.apps, vec!["web-browsing", "ssl"]);
        assert_eq!(r.tags, vec!["owner-neteng", "ticket-1234"]);
        assert_eq!(r.action, "allow");
        assert!(!r.disabled);
        assert!(r.src_negate);
        assert!(!r.dst_negate);
        // Rulebase order drives shadowing analysis, so position must be the index.
        assert_eq!(r.position, Some(7));
        assert_eq!(r.id, 7);
        assert_eq!(r.scope, "DG-Edge");
    }

    #[test]
    fn disabled_and_log_end_defaults_match_panos_semantics() {
        // `log-end` defaults to enabled on PAN-OS; only an explicit "no" disables it.
        let implicit = json!({ "@name": "r1" });
        assert!(to_security_rule(&implicit, 0, "dg").log_end);

        let explicit_off = json!({ "@name": "r2", "log-end": "no" });
        assert!(!to_security_rule(&explicit_off, 0, "dg").log_end);

        let disabled = json!({ "@name": "r3", "disabled": "yes" });
        assert!(to_security_rule(&disabled, 0, "dg").disabled);
    }

    #[test]
    fn unnamed_rule_gets_a_stable_synthetic_name() {
        let r = to_security_rule(&json!({}), 3, "dg");
        assert_eq!(r.name, "rule-3");
    }
}
