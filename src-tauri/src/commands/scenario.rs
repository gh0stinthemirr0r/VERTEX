//! Scenario execution commands

use tauri::{Emitter, State};
use std::sync::Arc;
use parking_lot::RwLock;

use crate::core::scenario::{
    Scenario, ScenarioEngine, ScenarioExecution, ScenarioGroupId,
    ScenarioGroupSummary, ScenarioSummary,
};
use crate::commands::session::AppState;

/// Shared execution table. `Arc` because `run_scenario` drives the scenario on
/// a background task, which outlives the `State` borrow it was spawned from.
pub type ExecutionMap = Arc<RwLock<std::collections::HashMap<String, ScenarioExecution>>>;

/// Scenario state
pub struct ScenarioState {
    pub engine: Arc<ScenarioEngine>,
    pub executions: ExecutionMap,
}

impl Default for ScenarioState {
    fn default() -> Self {
        Self {
            engine: Arc::new(ScenarioEngine::new()),
            executions: Arc::new(RwLock::new(std::collections::HashMap::new())),
        }
    }
}

impl ScenarioState {
    /// Clone the execution map for use inside a spawned task.
    pub fn executions_handle(&self) -> ExecutionMap {
        Arc::clone(&self.executions)
    }
}

/// Get all scenario groups
#[tauri::command]
pub async fn get_scenario_groups(
    state: State<'_, ScenarioState>,
) -> std::result::Result<Vec<ScenarioGroupSummary>, String> {
    Ok(state.engine.get_groups())
}

/// Get scenarios for a group
#[tauri::command]
pub async fn get_group_scenarios(
    state: State<'_, ScenarioState>,
    group_id: String,
) -> std::result::Result<Vec<ScenarioSummary>, String> {
    let group = parse_group_id(&group_id)
        .ok_or_else(|| format!("Invalid group ID: {}", group_id))?;

    Ok(state.engine.get_group_scenarios(&group))
}

/// Get a specific scenario
#[tauri::command]
pub async fn get_scenario(
    state: State<'_, ScenarioState>,
    scenario_id: String,
) -> std::result::Result<Scenario, String> {
    state.engine.get_scenario(&scenario_id)
        .cloned()
        .ok_or_else(|| format!("Scenario not found: {}", scenario_id))
}

/// Search scenarios
#[tauri::command]
pub async fn search_scenarios(
    state: State<'_, ScenarioState>,
    query: String,
) -> std::result::Result<Vec<ScenarioSummary>, String> {
    Ok(state.engine.search_scenarios(&query))
}

/// Execute a scenario against a live session.
///
/// This previously created a `ScenarioExecution` record, inserted it, and
/// returned — **it never ran a single step** (docs/06 A2.4). `get_execution`
/// polling therefore reported the same zero-progress record forever, and the
/// 313-scenario catalogue in `core/scenario/engine.rs` was unreachable through
/// this command.
///
/// The loop now runs the scenario's diagnostic steps over the session's SSH
/// connection, updating the shared execution record as it goes and emitting
/// `scenario:step` / `scenario:progress` per the contract in
/// `src/lib/api/events.ts`.
///
/// Returns the execution id immediately; the run continues in the background so
/// the UI stays responsive. Poll `get_execution` or listen for the events.
#[tauri::command]
pub async fn run_scenario(
    app: tauri::AppHandle,
    scenario_state: State<'_, ScenarioState>,
    app_state: State<'_, AppState>,
    scenario_id: String,
    session_id: String,
) -> std::result::Result<String, String> {
    let scenario = scenario_state.engine.get_scenario(&scenario_id)
        .ok_or_else(|| format!("Scenario not found: {}", scenario_id))?;

    let session = app_state.session_manager.get_session(&session_id)
        .ok_or_else(|| format!("Session not found: {}", session_id))?;

    let total_steps = scenario.diagnostic_steps.len() as u8;
    let execution = ScenarioExecution::new(
        scenario_id.clone(),
        session_id.clone(),
        total_steps,
    );
    let execution_id = execution.id.clone();
    scenario_state.executions.write().insert(execution_id.clone(), execution);

    // Clone what the background task needs — `State` cannot cross the spawn.
    let executions = scenario_state.executions_handle();
    let steps = scenario.diagnostic_steps.clone();
    let exec_id = execution_id.clone();

    tokio::spawn(async move {
        use crate::core::scenario::ScenarioExecutionStatus;

        let started = std::time::Instant::now();
        if let Some(e) = executions.write().get_mut(&exec_id) {
            e.status = ScenarioExecutionStatus::Running;
        }

        let mut failed = false;

        for (idx, step) in steps.iter().enumerate() {
            // Stop immediately if the execution was cancelled externally.
            if executions
                .read()
                .get(&exec_id)
                .map(|e| e.status == ScenarioExecutionStatus::Cancelled)
                .unwrap_or(false)
            {
                return;
            }

            let step_number = (idx + 1) as u8;

            let _ = app.emit(
                "scenario:step",
                serde_json::json!({
                    "execution_id": exec_id,
                    "step_order": step_number,
                    "step_name": step.name,
                }),
            );

            let timeout_dur = std::time::Duration::from_secs(step.timeout_seconds.max(5));

            // Legacy `commands` and newer `scenario_commands` both carry the
            // CLI to run; a step may populate either.
            if !step.commands.is_empty() {
                for cmd in &step.commands {
                    let run = tokio::time::timeout(timeout_dur, session.execute_command(cmd)).await;
                    match run {
                        Ok(Ok(_output)) => {}
                        Ok(Err(e)) => {
                            tracing::warn!("scenario {} step {} command failed: {}", exec_id, step_number, e);
                            failed = true;
                        }
                        Err(_) => {
                            tracing::warn!(
                                "scenario {} step {} timed out after {}s",
                                exec_id, step_number, step.timeout_seconds
                            );
                            failed = true;
                        }
                    }
                }
            } else {
                use crate::core::scenario::ScenarioCommand;
                for scmd in &step.scenario_commands {
                    match scmd {
                        ScenarioCommand::Static(cmd) => {
                            let run = tokio::time::timeout(timeout_dur, session.execute_command(cmd)).await;
                            match run {
                                Ok(Ok(_)) => {}
                                Ok(Err(e)) => {
                                    tracing::warn!("scenario {} step {} command failed: {}", exec_id, step_number, e);
                                    failed = true;
                                }
                                Err(_) => {
                                    tracing::warn!("scenario {} step {} timed out after {}s", exec_id, step_number, step.timeout_seconds);
                                    failed = true;
                                }
                            }
                        }
                        ScenarioCommand::Parameterized { template, skippable, .. } => {
                            if *skippable && template.contains('{') && template.contains('}') {
                                tracing::info!("scenario {} step {} skipping unresolved parameterized command: {}", exec_id, step_number, template);
                                continue;
                            }
                            let run = tokio::time::timeout(timeout_dur, session.execute_command(template)).await;
                            match run {
                                Ok(Ok(_)) => {}
                                Ok(Err(e)) => {
                                    tracing::warn!("scenario {} step {} parameterized command failed: {}", exec_id, step_number, e);
                                    failed = true;
                                }
                                Err(_) => {
                                    tracing::warn!("scenario {} step {} timed out after {}s", exec_id, step_number, step.timeout_seconds);
                                    failed = true;
                                }
                            }
                        }
                        ScenarioCommand::Dynamic {
                            enumerate_command,
                            extract_pattern,
                            command_template,
                            ..
                        } => {
                            match tokio::time::timeout(timeout_dur, session.execute_command(enumerate_command)).await {
                                Ok(Ok(enum_output)) => {
                                    if let Ok(re) = regex::Regex::new(extract_pattern) {
                                        let items: Vec<String> = enum_output
                                            .lines()
                                            .filter_map(|line| {
                                                re.captures(line)
                                                    .and_then(|caps| caps.get(1).or_else(|| caps.get(0)))
                                                    .map(|m| m.as_str().to_string())
                                            })
                                            .take(20)
                                            .collect();
                                        for item in items {
                                            let cmd = command_template.replace("{item}", &item);
                                            let run = tokio::time::timeout(timeout_dur, session.execute_command(&cmd)).await;
                                            match run {
                                                Ok(Ok(_)) => {}
                                                Ok(Err(e)) => {
                                                    tracing::warn!("scenario {} step {} dynamic command '{}' failed: {}", exec_id, step_number, cmd, e);
                                                    failed = true;
                                                }
                                                Err(_) => {
                                                    tracing::warn!("scenario {} step {} dynamic command '{}' timed out", exec_id, step_number, cmd);
                                                    failed = true;
                                                }
                                            }
                                        }
                                    }
                                }
                                Ok(Err(e)) => {
                                    tracing::warn!("scenario {} step {} dynamic enumerate '{}' failed: {}", exec_id, step_number, enumerate_command, e);
                                    failed = true;
                                }
                                Err(_) => {
                                    tracing::warn!("scenario {} step {} dynamic enumerate '{}' timed out", exec_id, step_number, enumerate_command);
                                    failed = true;
                                }
                            }
                        }
                    }
                }
            }

            // Publish progress after each step so a long scenario is visibly
            // advancing rather than appearing hung.
            let was_cancelled = {
                let mut guard = executions.write();
                if let Some(e) = guard.get_mut(&exec_id) {
                    if e.status == ScenarioExecutionStatus::Cancelled {
                        true
                    } else {
                        e.current_step = step_number;
                        e.findings = session.get_findings();
                        false
                    }
                } else {
                    false
                }
            };
            if was_cancelled {
                return;
            }

            let percent = (step_number as f64 / total_steps.max(1) as f64) * 100.0;
            let _ = app.emit(
                "scenario:progress",
                serde_json::json!({
                    "execution_id": exec_id,
                    "current_step": step_number,
                    "total_steps": total_steps,
                    "percent_complete": percent,
                }),
            );
        }

        if let Some(e) = executions.write().get_mut(&exec_id) {
            if e.status != ScenarioExecutionStatus::Cancelled {
                e.status = if failed {
                    ScenarioExecutionStatus::Failed
                } else {
                    ScenarioExecutionStatus::Completed
                };
                e.completed_at = Some(chrono::Utc::now());
            }
            e.execution_duration_ms = started.elapsed().as_millis() as u64;
            e.findings = session.get_findings();
            // Confidence reflects how much of the scenario actually ran.
            e.confidence_score = if failed { 0.5 } else { 1.0 };
        }
    });

    Ok(execution_id)
}

/// Cancel a running scenario execution.
#[tauri::command]
pub async fn cancel_scenario(
    scenario_state: State<'_, ScenarioState>,
    execution_id: String,
) -> std::result::Result<(), String> {
    use crate::core::scenario::ScenarioExecutionStatus;
    let mut execs = scenario_state.executions.write();
    let e = execs
        .get_mut(&execution_id)
        .ok_or_else(|| format!("Execution {} not found", execution_id))?;
    e.status = ScenarioExecutionStatus::Cancelled;
    e.completed_at = Some(chrono::Utc::now());
    Ok(())
}

/// List all executions, newest first.
#[tauri::command]
pub async fn list_executions(
    scenario_state: State<'_, ScenarioState>,
) -> std::result::Result<Vec<ScenarioExecution>, String> {
    let mut all: Vec<ScenarioExecution> =
        scenario_state.executions.read().values().cloned().collect();
    all.sort_by(|a, b| b.started_at.cmp(&a.started_at));
    Ok(all)
}

/// Get execution status
#[tauri::command]
pub async fn get_execution(
    state: State<'_, ScenarioState>,
    execution_id: String,
) -> std::result::Result<ScenarioExecution, String> {
    state.executions.read()
        .get(&execution_id)
        .cloned()
        .ok_or_else(|| format!("Execution not found: {}", execution_id))
}

/// List all scenarios
#[tauri::command]
pub async fn list_scenarios(
    state: State<'_, ScenarioState>,
) -> std::result::Result<Vec<ScenarioSummary>, String> {
    let mut all_scenarios = Vec::new();
    for group in ScenarioGroupId::all() {
        all_scenarios.extend(state.engine.get_group_scenarios(&group));
    }
    Ok(all_scenarios)
}

/// Parse group ID string to enum
fn parse_group_id(id: &str) -> Option<ScenarioGroupId> {
    match id.to_lowercase().as_str() {
        "packetprocessingpcp" | "packet_processing_pcp" => Some(ScenarioGroupId::PacketProcessingPcp),
        "dataplanecpu" | "dataplane_cpu" => Some(ScenarioGroupId::DataplaneCpu),
        "packetbufferdescriptor" | "packet_buffer_descriptor" => Some(ScenarioGroupId::PacketBufferDescriptor),
        "sessiontablecps" | "session_table_cps" => Some(ScenarioGroupId::SessionTableCps),
        "natbehaviors" | "nat_behaviors" => Some(ScenarioGroupId::NatBehaviors),
        "appidcontentinspection" | "appid_content_inspection" => Some(ScenarioGroupId::AppIdContentInspection),
        "decryption" => Some(ScenarioGroupId::Decryption),
        "loggingimpact" | "logging_impact" => Some(ScenarioGroupId::LoggingImpact),
        "policyevaluation" | "policy_evaluation" => Some(ScenarioGroupId::PolicyEvaluation),
        "hatrafficeffects" | "ha_traffic_effects" => Some(ScenarioGroupId::HaTrafficEffects),
        "interfacehardware" | "interface_hardware" => Some(ScenarioGroupId::InterfaceHardware),
        "diagnosticpitfalls" | "diagnostic_pitfalls" => Some(ScenarioGroupId::DiagnosticPitfalls),
        "enttrafficperformance" | "ent_traffic_performance" => Some(ScenarioGroupId::EntTrafficPerformance),
        "entsessionmanagement" | "ent_session_management" => Some(ScenarioGroupId::EntSessionManagement),
        "entnattranslation" | "ent_nat_translation" => Some(ScenarioGroupId::EntNatTranslation),
        "entdataplanehealth" | "ent_dataplane_health" => Some(ScenarioGroupId::EntDataplaneHealth),
        "entloggingtelemetry" | "ent_logging_telemetry" => Some(ScenarioGroupId::EntLoggingTelemetry),
        "entapplicationpatterns" | "ent_application_patterns" => Some(ScenarioGroupId::EntApplicationPatterns),
        "entpolicybehavior" | "ent_policy_behavior" => Some(ScenarioGroupId::EntPolicyBehavior),
        "enthighavailability" | "ent_high_availability" => Some(ScenarioGroupId::EntHighAvailability),
        "entinterfacepath" | "ent_interface_path" => Some(ScenarioGroupId::EntInterfacePath),
        "entchangeinduced" | "ent_change_induced" => Some(ScenarioGroupId::EntChangeInduced),
        "entfailureamplification" | "ent_failure_amplification" => Some(ScenarioGroupId::EntFailureAmplification),
        "entdiagnosticconstraints" | "ent_diagnostic_constraints" => Some(ScenarioGroupId::EntDiagnosticConstraints),
        _ => None,
    }
}
