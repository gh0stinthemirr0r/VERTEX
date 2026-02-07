//! Policy Forge transformation sets — staged batches of policy changes.
//!
//! A transformation set is a reviewable, validatable, reversible batch of rule
//! changes. Rather than mutating the rulebase one call at a time, changes are
//! staged, validated and simulated as a unit, then executed together with a
//! captured pre-state that makes rollback possible.
//!
//! This closes docs/06 A4.1 — the CNTRL frontend defined **12 REST paths** for
//! this workflow and no backend was ever written, so every button was inert.
//! The full TypeScript contract already existed in
//! `src/lib/types/policy-forge.ts`; these types mirror it exactly, including its
//! **camelCase** field naming (`#[serde(rename_all = "camelCase")]`) so the
//! existing UI binds without a translation layer.
//!
//! ## Execution model
//!
//! Execution applies transformations in `priority` order, honouring declared
//! `dependencies`. Each applied transformation is recorded so a rollback can
//! walk them in reverse. Execution stops at the first failure and reports what
//! was applied — a partially-applied set is a real state that must be visible
//! rather than hidden behind a generic error.
//!
//! Nothing here commits. Transformations write to the candidate configuration;
//! the commit is a separate, explicitly confirmed action.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use chrono::{DateTime, Utc};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::State;

use crate::commands::pagen::PaGenState;
use crate::pa::paloalto::PaloAltoClient;

// ============================================================================
// Types — mirror src/lib/types/policy-forge.ts
// ============================================================================

/// One staged change to the rulebase.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transformation {
    pub id: String,
    /// `create` | `update` | `delete` | `move` | `merge` | `split` | `reorder`
    #[serde(rename = "type")]
    pub kind: String,
    pub status: String,
    pub created_at: String,
    pub created_by: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub priority: i32,
    pub dependencies: Vec<String>,
    pub validation_errors: Vec<Value>,
    pub validation_warnings: Vec<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub executed_at: Option<String>,
    pub rollback_available: bool,
    /// The rule payload this transformation applies.
    #[serde(default)]
    pub payload: Value,
    /// Target rule name for update/delete/move.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule_name: Option<String>,
}

/// A reviewable batch of transformations.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransformationSet {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub device_group: String,
    pub location: String,
    pub transformations: Vec<Transformation>,
    pub status: String,
    pub created_at: String,
    pub created_by: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub modified_at: Option<String>,
    pub requires_approval: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approval_status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub executed_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub execution_result: Option<Value>,
    pub rollback_available: bool,
    /// Rules as they were immediately before execution — the rollback source.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_state: Option<Value>,
}

/// In-memory store for staged sets.
///
/// Deliberately not persisted: a transformation set describes pending changes
/// to a specific candidate configuration. Surviving a restart — during which
/// the candidate may have been committed or reverted by someone else — would
/// make the stored pre-state misleading.
#[derive(Default)]
pub struct TransformationState {
    pub sets: RwLock<HashMap<String, TransformationSet>>,
}

fn now() -> String {
    Utc::now().to_rfc3339()
}

fn new_id(prefix: &str) -> String {
    format!("{}_{}", prefix, Utc::now().timestamp_millis())
}

async fn client_for(
    state: &State<'_, Arc<PaGenState>>,
    connection_id: Option<&str>,
) -> Result<PaloAltoClient, String> {
    crate::commands::cntrl::get_client_for(state, connection_id).await
}

// ============================================================================
// CRUD
// ============================================================================

/// List transformation sets, newest first.
#[tauri::command]
pub async fn forge_list_transformation_sets(
    state: State<'_, Arc<TransformationState>>,
    device_group: Option<String>,
    status: Option<String>,
) -> Result<Value, String> {
    let sets = state.sets.read();
    let mut items: Vec<&TransformationSet> = sets
        .values()
        .filter(|s| device_group.as_ref().is_none_or(|dg| &s.device_group == dg))
        .filter(|s| status.as_ref().is_none_or(|st| &s.status == st))
        .collect();
    items.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    Ok(json!({ "items": items, "total": items.len() }))
}

/// Create an empty transformation set.
#[tauri::command]
pub async fn forge_create_transformation_set(
    state: State<'_, Arc<TransformationState>>,
    name: String,
    device_group: String,
    description: Option<String>,
    location: Option<String>,
    requires_approval: Option<bool>,
) -> Result<Value, String> {
    if name.trim().is_empty() {
        return Err("Transformation set name is required".to_string());
    }
    let requires = requires_approval.unwrap_or(false);
    let set = TransformationSet {
        id: new_id("tset"),
        name: name.trim().to_string(),
        description,
        device_group,
        location: location.unwrap_or_else(|| "pre-rulebase".to_string()),
        transformations: Vec::new(),
        status: "draft".to_string(),
        created_at: now(),
        created_by: "vertex".to_string(),
        modified_at: None,
        requires_approval: requires,
        approval_status: requires.then(|| "pending".to_string()),
        executed_at: None,
        execution_result: None,
        rollback_available: false,
        original_state: None,
    };
    state.sets.write().insert(set.id.clone(), set.clone());
    serde_json::to_value(&set).map_err(|e| e.to_string())
}

/// Fetch one set.
#[tauri::command]
pub async fn forge_get_transformation_set(
    state: State<'_, Arc<TransformationState>>,
    id: String,
) -> Result<Value, String> {
    let sets = state.sets.read();
    let set = sets.get(&id).ok_or_else(|| format!("Set {} not found", id))?;
    serde_json::to_value(set).map_err(|e| e.to_string())
}

/// Delete a set.
///
/// An executed set is retained: it holds the pre-state that makes rollback
/// possible, and discarding it would strand any applied change.
#[tauri::command]
pub async fn forge_delete_transformation_set(
    state: State<'_, Arc<TransformationState>>,
    id: String,
) -> Result<Value, String> {
    let mut sets = state.sets.write();
    match sets.get(&id) {
        Some(s) if s.status == "completed" && s.rollback_available => Err(
            "Cannot delete an executed set while rollback is still available. Roll back or archive it first."
                .to_string(),
        ),
        Some(_) => {
            sets.remove(&id);
            Ok(json!({ "success": true }))
        }
        None => Err(format!("Set {} not found", id)),
    }
}

/// Add a transformation to a set.
#[tauri::command]
pub async fn forge_add_transformation(
    state: State<'_, Arc<TransformationState>>,
    set_id: String,
    kind: String,
    payload: Value,
    rule_name: Option<String>,
    description: Option<String>,
    priority: Option<i32>,
    dependencies: Option<Vec<String>>,
) -> Result<Value, String> {
    let mut sets = state.sets.write();
    let set = sets
        .get_mut(&set_id)
        .ok_or_else(|| format!("Set {} not found", set_id))?;

    if set.status != "draft" && set.status != "validated" {
        return Err(format!(
            "Cannot modify a set in status '{}' — only draft or validated sets accept changes.",
            set.status
        ));
    }

    let t = Transformation {
        id: new_id("tf"),
        kind,
        status: "pending".to_string(),
        created_at: now(),
        created_by: "vertex".to_string(),
        description,
        // Default priority puts new transformations last, preserving insertion order.
        priority: priority.unwrap_or(set.transformations.len() as i32),
        dependencies: dependencies.unwrap_or_default(),
        validation_errors: Vec::new(),
        validation_warnings: Vec::new(),
        executed_at: None,
        rollback_available: false,
        payload,
        rule_name,
    };
    set.transformations.push(t.clone());
    set.modified_at = Some(now());
    // Any change invalidates a prior validation pass.
    if set.status == "validated" {
        set.status = "draft".to_string();
    }
    serde_json::to_value(&t).map_err(|e| e.to_string())
}

/// Remove a transformation from a set.
#[tauri::command]
pub async fn forge_remove_transformation(
    state: State<'_, Arc<TransformationState>>,
    set_id: String,
    transformation_id: String,
) -> Result<Value, String> {
    let mut sets = state.sets.write();
    let set = sets
        .get_mut(&set_id)
        .ok_or_else(|| format!("Set {} not found", set_id))?;
    let before = set.transformations.len();
    set.transformations.retain(|t| t.id != transformation_id);

    // Dangling dependency references would silently reorder execution.
    for t in set.transformations.iter_mut() {
        t.dependencies.retain(|d| d != &transformation_id);
    }
    set.modified_at = Some(now());
    if set.status == "validated" {
        set.status = "draft".to_string();
    }
    Ok(json!({ "success": true, "removed": before - set.transformations.len() }))
}

// ============================================================================
// Validation
// ============================================================================

/// Validate a set without touching the device.
///
/// Checks structural integrity (required fields, known transformation kinds),
/// dependency sanity (missing references, cycles), and intra-set conflicts —
/// two transformations targeting the same rule, which is order-dependent and
/// almost always a mistake.
#[tauri::command]
pub async fn forge_validate_transformation_set(
    state: State<'_, Arc<TransformationState>>,
    id: String,
) -> Result<Value, String> {
    let mut sets = state.sets.write();
    let set = sets.get_mut(&id).ok_or_else(|| format!("Set {} not found", id))?;

    let known_kinds: HashSet<&str> =
        ["create", "update", "delete", "move", "merge", "split", "reorder"].into();

    let ids: HashSet<String> = set.transformations.iter().map(|t| t.id.clone()).collect();
    let mut errors: Vec<Value> = Vec::new();
    let mut warnings: Vec<Value> = Vec::new();

    // Targets touched more than once, by rule name.
    let mut target_counts: HashMap<String, usize> = HashMap::new();
    for t in &set.transformations {
        if let Some(rn) = &t.rule_name {
            *target_counts.entry(rn.clone()).or_insert(0) += 1;
        }
    }

    for t in &set.transformations {
        if !known_kinds.contains(t.kind.as_str()) {
            errors.push(json!({
                "transformationId": t.id,
                "field": "type",
                "message": format!("Unknown transformation type '{}'", t.kind),
            }));
        }

        // create needs a payload; the others need a target.
        if t.kind == "create" && t.payload.get("name").is_none() {
            errors.push(json!({
                "transformationId": t.id,
                "field": "payload.name",
                "message": "A create transformation requires a rule name in its payload",
            }));
        }
        if matches!(t.kind.as_str(), "update" | "delete" | "move") && t.rule_name.is_none() {
            errors.push(json!({
                "transformationId": t.id,
                "field": "ruleName",
                "message": format!("A {} transformation requires a target rule name", t.kind),
            }));
        }

        for dep in &t.dependencies {
            if !ids.contains(dep) {
                errors.push(json!({
                    "transformationId": t.id,
                    "field": "dependencies",
                    "message": format!("Depends on '{}', which is not in this set", dep),
                }));
            }
            if dep == &t.id {
                errors.push(json!({
                    "transformationId": t.id,
                    "field": "dependencies",
                    "message": "A transformation cannot depend on itself",
                }));
            }
        }

        if let Some(rn) = &t.rule_name {
            if target_counts.get(rn).copied().unwrap_or(0) > 1 {
                warnings.push(json!({
                    "transformationId": t.id,
                    "field": "ruleName",
                    "message": format!(
                        "Rule '{}' is targeted by more than one transformation — the result depends on execution order",
                        rn
                    ),
                }));
            }
        }
    }

    if let Some(cycle) = detect_dependency_cycle(&set.transformations) {
        errors.push(json!({
            "field": "dependencies",
            "message": format!("Dependency cycle detected: {}", cycle.join(" → ")),
        }));
    }

    if set.transformations.is_empty() {
        warnings.push(json!({ "message": "This set contains no transformations" }));
    }

    let valid = errors.is_empty();
    set.status = if valid { "validated" } else { "draft" }.to_string();
    set.modified_at = Some(now());

    Ok(json!({ "valid": valid, "errors": errors, "warnings": warnings }))
}

/// Depth-first cycle detection over the dependency graph.
///
/// A cycle makes execution order undefined, so it is an error rather than a
/// warning — the set cannot be applied deterministically.
fn detect_dependency_cycle(transformations: &[Transformation]) -> Option<Vec<String>> {
    let graph: HashMap<&str, &Vec<String>> = transformations
        .iter()
        .map(|t| (t.id.as_str(), &t.dependencies))
        .collect();

    let mut visited: HashSet<&str> = HashSet::new();
    let mut stack: Vec<&str> = Vec::new();
    let mut on_stack: HashSet<&str> = HashSet::new();

    fn walk<'a>(
        node: &'a str,
        graph: &HashMap<&'a str, &'a Vec<String>>,
        visited: &mut HashSet<&'a str>,
        stack: &mut Vec<&'a str>,
        on_stack: &mut HashSet<&'a str>,
    ) -> Option<Vec<String>> {
        if on_stack.contains(node) {
            let start = stack.iter().position(|n| *n == node).unwrap_or(0);
            let mut cycle: Vec<String> = stack[start..].iter().map(|s| s.to_string()).collect();
            cycle.push(node.to_string());
            return Some(cycle);
        }
        if visited.contains(node) {
            return None;
        }
        visited.insert(node);
        on_stack.insert(node);
        stack.push(node);

        if let Some(deps) = graph.get(node) {
            for d in deps.iter() {
                if let Some(dep_node) = graph.keys().find(|k| **k == d.as_str()) {
                    if let Some(c) = walk(dep_node, graph, visited, stack, on_stack) {
                        return Some(c);
                    }
                }
            }
        }
        stack.pop();
        on_stack.remove(node);
        None
    }

    for t in transformations {
        if let Some(c) = walk(&t.id, &graph, &mut visited, &mut stack, &mut on_stack) {
            return Some(c);
        }
    }
    None
}

/// Execution order: dependencies first, then by priority.
///
/// Returns `Err` if the graph cannot be linearised, which validation should
/// already have caught.
fn execution_order(transformations: &[Transformation]) -> Result<Vec<Transformation>, String> {
    let mut remaining: Vec<Transformation> = transformations.to_vec();
    remaining.sort_by_key(|t| t.priority);

    let mut done: HashSet<String> = HashSet::new();
    let mut ordered: Vec<Transformation> = Vec::new();

    while !remaining.is_empty() {
        let before = remaining.len();
        let mut next_round = Vec::new();
        for t in remaining.into_iter() {
            if t.dependencies.iter().all(|d| done.contains(d)) {
                done.insert(t.id.clone());
                ordered.push(t);
            } else {
                next_round.push(t);
            }
        }
        remaining = next_round;
        if remaining.len() == before {
            return Err("Unresolvable dependency order — check for cycles".to_string());
        }
    }
    Ok(ordered)
}

// ============================================================================
// Diff / simulate
// ============================================================================

/// Diff the set against the live rulebase — what would change if applied.
#[tauri::command]
pub async fn forge_diff_transformation_set(
    pagen: State<'_, Arc<PaGenState>>,
    state: State<'_, Arc<TransformationState>>,
    connection_id: Option<String>,
    id: String,
) -> Result<Value, String> {
    let (device_group, transformations) = {
        let sets = state.sets.read();
        let set = sets.get(&id).ok_or_else(|| format!("Set {} not found", id))?;
        (set.device_group.clone(), set.transformations.clone())
    };

    let client = client_for(&pagen, connection_id.as_deref()).await?;
    let live = client
        .get_security_rules(Some(&device_group))
        .await
        .unwrap_or_default();
    let live_names: HashSet<String> = live
        .iter()
        .filter_map(|r| r.get("@name").and_then(|v| v.as_str()).map(String::from))
        .collect();

    let mut added = Vec::new();
    let mut modified = Vec::new();
    let mut removed = Vec::new();
    let mut conflicts = Vec::new();

    for t in &transformations {
        let target = t
            .rule_name
            .clone()
            .or_else(|| t.payload.get("name").and_then(|v| v.as_str()).map(String::from))
            .unwrap_or_default();

        match t.kind.as_str() {
            "create" => {
                if live_names.contains(&target) {
                    // Creating over an existing name is an overwrite, not an add.
                    conflicts.push(json!({
                        "transformationId": t.id,
                        "ruleName": target,
                        "message": "A rule with this name already exists — create would collide",
                    }));
                } else {
                    added.push(json!({ "name": target, "payload": t.payload }));
                }
            }
            "update" | "move" | "reorder" => {
                if live_names.contains(&target) {
                    modified.push(json!({ "name": target, "type": t.kind, "payload": t.payload }));
                } else {
                    conflicts.push(json!({
                        "transformationId": t.id,
                        "ruleName": target,
                        "message": "Target rule does not exist in the live rulebase",
                    }));
                }
            }
            "delete" => {
                if live_names.contains(&target) {
                    removed.push(json!({ "name": target }));
                } else {
                    conflicts.push(json!({
                        "transformationId": t.id,
                        "ruleName": target,
                        "message": "Target rule does not exist — delete would be a no-op",
                    }));
                }
            }
            _ => {}
        }
    }

    Ok(json!({
        "deviceGroup": device_group,
        "liveRuleCount": live.len(),
        "added": added,
        "modified": modified,
        "removed": removed,
        "conflicts": conflicts,
        "summary": {
            "added": added.len(),
            "modified": modified.len(),
            "removed": removed.len(),
            "conflicts": conflicts.len(),
        }
    }))
}

/// Simulate execution — resolves order and reports conflicts, applying nothing.
#[tauri::command]
pub async fn forge_simulate_transformation_set(
    pagen: State<'_, Arc<PaGenState>>,
    state: State<'_, Arc<TransformationState>>,
    connection_id: Option<String>,
    id: String,
) -> Result<Value, String> {
    let transformations = {
        let sets = state.sets.read();
        sets.get(&id)
            .ok_or_else(|| format!("Set {} not found", id))?
            .transformations
            .clone()
    };

    let ordered = execution_order(&transformations)?;
    let diff = forge_diff_transformation_set(pagen, state, connection_id, id).await?;
    let conflicts = diff.get("conflicts").and_then(|c| c.as_array()).map(|a| a.len()).unwrap_or(0);

    Ok(json!({
        "wouldSucceed": conflicts == 0,
        "executionOrder": ordered.iter().map(|t| json!({
            "id": t.id, "type": t.kind, "ruleName": t.rule_name, "priority": t.priority
        })).collect::<Vec<_>>(),
        "stepCount": ordered.len(),
        "diff": diff,
    }))
}

// ============================================================================
// Execute / rollback
// ============================================================================

/// Apply a set to the candidate configuration.
///
/// Captures the pre-state first so rollback is possible, then applies in
/// dependency/priority order. **Stops at the first failure** and reports what
/// was applied — a partially-applied set is a real state the operator must see.
#[tauri::command]
pub async fn forge_execute_transformation_set(
    pagen: State<'_, Arc<PaGenState>>,
    state: State<'_, Arc<TransformationState>>,
    connection_id: Option<String>,
    id: String,
) -> Result<Value, String> {
    let (device_group, location, transformations, requires_approval, approval_status, status) = {
        let sets = state.sets.read();
        let s = sets.get(&id).ok_or_else(|| format!("Set {} not found", id))?;
        (
            s.device_group.clone(),
            s.location.clone(),
            s.transformations.clone(),
            s.requires_approval,
            s.approval_status.clone(),
            s.status.clone(),
        )
    };

    if requires_approval && approval_status.as_deref() != Some("approved") {
        return Err("This set requires approval before it can be executed.".to_string());
    }
    if status == "completed" {
        return Err("This set has already been executed.".to_string());
    }

    let client = client_for(&pagen, connection_id.as_deref()).await?;

    // Capture the pre-state — without this, rollback is impossible.
    let original = client
        .get_security_rules(Some(&device_group))
        .await
        .map_err(|e| format!("Failed to capture pre-execution state: {}", e))?;

    let ordered = execution_order(&transformations)?;

    let mut applied = Vec::new();
    let mut failure: Option<Value> = None;

    for t in &ordered {
        let result = apply_one(&client, &device_group, &location, t).await;
        match result {
            Ok(()) => applied.push(json!({ "id": t.id, "type": t.kind, "ruleName": t.rule_name })),
            Err(e) => {
                failure = Some(json!({
                    "transformationId": t.id,
                    "type": t.kind,
                    "ruleName": t.rule_name,
                    "error": e,
                }));
                break;
            }
        }
    }

    let succeeded = failure.is_none();
    let execution_result = json!({
        "succeeded": succeeded,
        "appliedCount": applied.len(),
        "totalCount": ordered.len(),
        "applied": applied,
        "failure": failure,
        // Distinguish "nothing happened" from "some of it happened".
        "partiallyApplied": !succeeded && !applied.is_empty(),
    });

    {
        let mut sets = state.sets.write();
        if let Some(s) = sets.get_mut(&id) {
            s.status = if succeeded { "completed" } else { "failed" }.to_string();
            s.executed_at = Some(now());
            s.execution_result = Some(execution_result.clone());
            s.original_state = Some(Value::Array(original));
            // Rollback is meaningful whenever anything was applied.
            s.rollback_available = !applied.is_empty();
            s.modified_at = Some(now());
        }
    }

    Ok(execution_result)
}

/// XPath to a device group's security rules container.
///
/// `Shared` lives under `/config/shared`; everything else under its device
/// group. This mirrors the construction in `commands/cntrl.rs`.
fn rules_xpath(device_group: &str, rulebase: &str) -> String {
    if device_group == "Shared" {
        format!("/config/shared/{}-rulebase/security/rules", rulebase)
    } else {
        format!(
            "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='{}']/{}-rulebase/security/rules",
            device_group, rulebase
        )
    }
}

/// XPath to one named rule.
fn rule_xpath(device_group: &str, rulebase: &str, name: &str) -> String {
    format!("{}/entry[@name='{}']", rules_xpath(device_group, rulebase), name)
}

/// Apply a single transformation against the candidate config.
///
/// Uses the same `set_config` / `edit_config` / `delete_config` / `move_rule`
/// primitives as the individual Policy Forge commands, so a staged change and a
/// direct one produce identical results.
async fn apply_one(
    client: &PaloAltoClient,
    device_group: &str,
    location: &str,
    t: &Transformation,
) -> Result<(), String> {
    let rulebase = if location.starts_with("post") { "post" } else { "pre" };

    match t.kind.as_str() {
        "create" => {
            let element = crate::commands::cntrl::rule_to_xml_element(&t.payload)?;
            client
                .set_config(&rules_xpath(device_group, rulebase), &element)
                .await
                .map(|_| ())
                .map_err(|e| e.to_string())
        }
        "update" => {
            let name = t.rule_name.as_deref().ok_or("update requires ruleName")?;
            // `edit_config` replaces the element wholesale, which is what an
            // update of a full rule payload means. `set_config` would merge.
            let mut payload = t.payload.clone();
            if payload.get("name").is_none() {
                if let Some(obj) = payload.as_object_mut() {
                    obj.insert("name".into(), Value::String(name.to_string()));
                }
            }
            let element = crate::commands::cntrl::rule_to_xml_element(&payload)?;
            client
                .edit_config(&rule_xpath(device_group, rulebase, name), &element)
                .await
                .map(|_| ())
                .map_err(|e| e.to_string())
        }
        "delete" => {
            let name = t.rule_name.as_deref().ok_or("delete requires ruleName")?;
            client
                .delete_config(&rule_xpath(device_group, rulebase, name))
                .await
                .map(|_| ())
                .map_err(|e| e.to_string())
        }
        "move" | "reorder" => {
            let name = t.rule_name.as_deref().ok_or("move requires ruleName")?;
            let position = t
                .payload
                .get("where")
                .and_then(|v| v.as_str())
                .unwrap_or("bottom");
            let dst = t.payload.get("destination").and_then(|v| v.as_str());
            client
                .move_rule(&rule_xpath(device_group, rulebase, name), position, dst)
                .await
                .map(|_| ())
                .map_err(|e| e.to_string())
        }
        other => Err(format!(
            "Transformation type '{}' is not executable yet — validate should have rejected it",
            other
        )),
    }
}

/// Roll a set back by restoring the captured pre-execution rulebase.
///
/// Restores by re-applying the recorded rules rather than replaying inverse
/// operations: the pre-state is authoritative, whereas inverse replay compounds
/// any error made during execution.
#[tauri::command]
pub async fn forge_rollback_transformation_set(
    pagen: State<'_, Arc<PaGenState>>,
    state: State<'_, Arc<TransformationState>>,
    connection_id: Option<String>,
    id: String,
) -> Result<Value, String> {
    let (device_group, location, original, rollback_available) = {
        let sets = state.sets.read();
        let s = sets.get(&id).ok_or_else(|| format!("Set {} not found", id))?;
        (
            s.device_group.clone(),
            s.location.clone(),
            s.original_state.clone(),
            s.rollback_available,
        )
    };

    if !rollback_available {
        return Err("No rollback available for this set — it was never applied.".to_string());
    }
    let original = original.ok_or("No pre-execution state was captured for this set")?;
    let original_rules = original.as_array().cloned().unwrap_or_default();

    let client = client_for(&pagen, connection_id.as_deref()).await?;
    let rulebase = if location.starts_with("post") { "post" } else { "pre" };

    let current = client
        .get_security_rules(Some(&device_group))
        .await
        .map_err(|e| format!("Failed to read current rulebase: {}", e))?;

    let original_names: HashSet<String> = original_rules
        .iter()
        .filter_map(|r| r.get("@name").and_then(|v| v.as_str()).map(String::from))
        .collect();

    let mut restored = 0usize;
    let mut deleted = 0usize;
    let mut errors: Vec<Value> = Vec::new();

    // Remove rules that did not exist before execution.
    for r in &current {
        let Some(name) = r.get("@name").and_then(|v| v.as_str()) else { continue };
        if !original_names.contains(name) {
            match client
                .delete_config(&rule_xpath(&device_group, rulebase, name))
                .await
            {
                Ok(_) => deleted += 1,
                Err(e) => errors.push(json!({ "ruleName": name, "op": "delete", "error": e.to_string() })),
            }
        }
    }

    // Restore every rule to its pre-execution definition.
    //
    // The captured rules use PAN-OS config JSON (`@name`), whereas
    // `rule_to_xml_element` expects a `name` field — normalise before writing.
    for r in &original_rules {
        let Some(name) = r.get("@name").and_then(|v| v.as_str()) else { continue };
        let mut payload = r.clone();
        if let Some(obj) = payload.as_object_mut() {
            obj.insert("name".into(), Value::String(name.to_string()));
        }
        let element = match crate::commands::cntrl::rule_to_xml_element(&payload) {
            Ok(e) => e,
            Err(e) => {
                errors.push(json!({ "ruleName": name, "op": "encode", "error": e }));
                continue;
            }
        };
        match client
            .edit_config(&rule_xpath(&device_group, rulebase, name), &element)
            .await
        {
            Ok(_) => restored += 1,
            Err(e) => errors.push(json!({ "ruleName": name, "op": "restore", "error": e.to_string() })),
        }
    }

    {
        let mut sets = state.sets.write();
        if let Some(s) = sets.get_mut(&id) {
            s.status = "rolled_back".to_string();
            s.rollback_available = false;
            s.modified_at = Some(now());
        }
    }

    Ok(json!({
        "success": errors.is_empty(),
        "restored": restored,
        "deleted": deleted,
        "errors": errors,
    }))
}

// ============================================================================
// Import / export / merge / split
// ============================================================================

/// Export a set as JSON.
#[tauri::command]
pub async fn forge_export_transformation_set(
    state: State<'_, Arc<TransformationState>>,
    id: String,
    format: Option<String>,
) -> Result<Value, String> {
    let sets = state.sets.read();
    let set = sets.get(&id).ok_or_else(|| format!("Set {} not found", id))?;
    let data = serde_json::to_string_pretty(set).map_err(|e| e.to_string())?;
    Ok(json!({ "format": format.unwrap_or_else(|| "json".into()), "data": data }))
}

/// Import a set from exported JSON, assigning it a fresh id.
#[tauri::command]
pub async fn forge_import_transformation_set(
    state: State<'_, Arc<TransformationState>>,
    data: String,
) -> Result<Value, String> {
    let mut set: TransformationSet =
        serde_json::from_str(&data).map_err(|e| format!("Invalid transformation set JSON: {}", e))?;

    // A fresh id and draft status — an imported set has never been executed
    // *here*, whatever its origin recorded.
    set.id = new_id("tset");
    set.status = "draft".to_string();
    set.created_at = now();
    set.executed_at = None;
    set.execution_result = None;
    set.rollback_available = false;
    set.original_state = None;
    for t in set.transformations.iter_mut() {
        t.status = "pending".to_string();
        t.executed_at = None;
        t.rollback_available = false;
    }

    state.sets.write().insert(set.id.clone(), set.clone());
    Ok(json!({ "set": set }))
}

/// Merge another set's transformations into this one.
#[tauri::command]
pub async fn forge_merge_transformation_sets(
    state: State<'_, Arc<TransformationState>>,
    id: String,
    source_id: String,
) -> Result<Value, String> {
    let source = {
        let sets = state.sets.read();
        sets.get(&source_id)
            .ok_or_else(|| format!("Source set {} not found", source_id))?
            .clone()
    };

    let mut sets = state.sets.write();
    let target = sets.get_mut(&id).ok_or_else(|| format!("Set {} not found", id))?;

    if target.device_group != source.device_group {
        return Err(format!(
            "Cannot merge across device groups ({} vs {})",
            target.device_group, source.device_group
        ));
    }

    // Re-base priorities so merged transformations run after the existing ones.
    let offset = target.transformations.len() as i32;
    for mut t in source.transformations {
        t.priority += offset;
        target.transformations.push(t);
    }
    target.status = "draft".to_string();
    target.modified_at = Some(now());

    Ok(json!({ "success": true, "total": target.transformations.len() }))
}

/// Split selected transformations out into a new set.
#[tauri::command]
pub async fn forge_split_transformation_set(
    state: State<'_, Arc<TransformationState>>,
    id: String,
    transformation_ids: Vec<String>,
    name: Option<String>,
) -> Result<Value, String> {
    let mut sets = state.sets.write();
    let source = sets.get_mut(&id).ok_or_else(|| format!("Set {} not found", id))?;

    let wanted: HashSet<String> = transformation_ids.into_iter().collect();
    let moved: Vec<Transformation> = source
        .transformations
        .iter()
        .filter(|t| wanted.contains(&t.id))
        .cloned()
        .collect();

    if moved.is_empty() {
        return Err("No matching transformations to split".to_string());
    }

    // Refuse to split a transformation away from something that depends on it.
    let moved_ids: HashSet<&str> = moved.iter().map(|t| t.id.as_str()).collect();
    for t in &source.transformations {
        if moved_ids.contains(t.id.as_str()) {
            continue;
        }
        if t.dependencies.iter().any(|d| moved_ids.contains(d.as_str())) {
            return Err(format!(
                "Transformation '{}' depends on one being split out — split its dependencies too.",
                t.id
            ));
        }
    }

    source.transformations.retain(|t| !wanted.contains(&t.id));
    source.status = "draft".to_string();
    source.modified_at = Some(now());

    let new_set = TransformationSet {
        id: new_id("tset"),
        name: name.unwrap_or_else(|| format!("{} (split)", source.name)),
        description: source.description.clone(),
        device_group: source.device_group.clone(),
        location: source.location.clone(),
        transformations: moved,
        status: "draft".to_string(),
        created_at: now(),
        created_by: "vertex".to_string(),
        modified_at: None,
        requires_approval: source.requires_approval,
        approval_status: source.requires_approval.then(|| "pending".to_string()),
        executed_at: None,
        execution_result: None,
        rollback_available: false,
        original_state: None,
    };

    sets.insert(new_set.id.clone(), new_set.clone());
    Ok(json!({ "set": new_set }))
}

/// Approve or reject a set awaiting approval.
#[tauri::command]
pub async fn forge_set_approval(
    state: State<'_, Arc<TransformationState>>,
    id: String,
    approved: bool,
    reason: Option<String>,
) -> Result<Value, String> {
    let mut sets = state.sets.write();
    let set = sets.get_mut(&id).ok_or_else(|| format!("Set {} not found", id))?;
    if !set.requires_approval {
        return Err("This set does not require approval".to_string());
    }
    set.approval_status = Some(if approved { "approved" } else { "rejected" }.to_string());
    set.status = if approved { "approved" } else { "rejected" }.to_string();
    set.modified_at = Some(now());
    Ok(json!({ "success": true, "approvalStatus": set.approval_status, "reason": reason }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tf(id: &str, deps: &[&str], priority: i32) -> Transformation {
        Transformation {
            id: id.into(),
            kind: "create".into(),
            status: "pending".into(),
            created_at: now(),
            created_by: "t".into(),
            description: None,
            priority,
            dependencies: deps.iter().map(|s| s.to_string()).collect(),
            validation_errors: vec![],
            validation_warnings: vec![],
            executed_at: None,
            rollback_available: false,
            payload: json!({ "name": id }),
            rule_name: Some(id.into()),
        }
    }

    #[test]
    fn execution_order_respects_dependencies_over_priority() {
        // `b` has the lower priority number but depends on `a`, so `a` must run
        // first — dependencies outrank priority.
        let set = vec![tf("b", &["a"], 0), tf("a", &[], 5)];
        let ordered = execution_order(&set).expect("should linearise");
        assert_eq!(ordered[0].id, "a");
        assert_eq!(ordered[1].id, "b");
    }

    #[test]
    fn execution_order_uses_priority_when_independent() {
        let set = vec![tf("x", &[], 7), tf("y", &[], 2)];
        let ordered = execution_order(&set).unwrap();
        assert_eq!(ordered[0].id, "y");
    }

    #[test]
    fn detects_a_dependency_cycle() {
        let set = vec![tf("a", &["b"], 0), tf("b", &["a"], 1)];
        assert!(detect_dependency_cycle(&set).is_some());
        // A cycle cannot be linearised either.
        assert!(execution_order(&set).is_err());
    }

    #[test]
    fn no_cycle_reported_for_a_valid_chain() {
        let set = vec![tf("a", &[], 0), tf("b", &["a"], 1), tf("c", &["b"], 2)];
        assert!(detect_dependency_cycle(&set).is_none());
        let ordered = execution_order(&set).unwrap();
        assert_eq!(
            ordered.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(),
            vec!["a", "b", "c"]
        );
    }

    #[test]
    fn self_dependency_is_a_cycle() {
        let set = vec![tf("a", &["a"], 0)];
        assert!(detect_dependency_cycle(&set).is_some());
    }

    #[test]
    fn serialises_to_the_camelcase_frontend_contract() {
        let set = TransformationSet {
            id: "tset_1".into(),
            name: "n".into(),
            description: None,
            device_group: "DG".into(),
            location: "pre-rulebase".into(),
            transformations: vec![tf("a", &[], 0)],
            status: "draft".into(),
            created_at: now(),
            created_by: "vertex".into(),
            modified_at: None,
            requires_approval: false,
            approval_status: None,
            executed_at: None,
            execution_result: None,
            rollback_available: false,
            original_state: None,
        };
        let v = serde_json::to_value(&set).unwrap();
        // src/lib/types/policy-forge.ts uses camelCase; snake_case here would
        // silently bind to nothing in the UI.
        assert!(v.get("deviceGroup").is_some(), "expected camelCase deviceGroup");
        assert!(v.get("requiresApproval").is_some());
        assert!(v.get("rollbackAvailable").is_some());
        assert!(v.get("device_group").is_none(), "snake_case must not leak");
        // Transformation `type` must not be renamed to `kind`.
        assert_eq!(v["transformations"][0]["type"], "create");
    }
}
