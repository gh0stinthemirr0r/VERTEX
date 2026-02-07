// ═══════════════════════════════════════════════════════════════════════════════
// PA-TACENG Tauri IPC Command Wrappers
// ═══════════════════════════════════════════════════════════════════════════════

import { invoke } from '@tauri-apps/api/core';
import type {
	StartSessionRequest,
	SessionResponse,
	DiagnosticSession,
	SystemIdentity,
	Finding,
	BucketInfo,
	CommandExecutionResult,
	ScenarioGroupSummary,
	ScenarioSummary,
	Scenario,
	ScenarioExecution,
	ReportResult
} from './types';

// ═══════════════════════════════════════════════════════════════════════════════
// Utility Functions
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Check if running in Tauri context
 */
function checkTauri(): void {
	if (typeof window === 'undefined' || !('__TAURI__' in window)) {
		throw new Error('Not running in Tauri. Please run the app with "npm run tauri:dev"');
	}
}

// ═══════════════════════════════════════════════════════════════════════════════
// Session Commands
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Connect to a firewall and start a diagnostic session
 */
export async function connect(request: StartSessionRequest): Promise<SessionResponse> {
	checkTauri();
	return invoke<SessionResponse>('connect', { request });
}

/**
 * Disconnect from a session
 */
export async function disconnect(sessionId: string): Promise<SessionResponse> {
	return invoke<SessionResponse>('disconnect', { sessionId });
}

/**
 * List all active sessions
 */
export async function listSessions(): Promise<DiagnosticSession[]> {
	return invoke<DiagnosticSession[]>('list_sessions');
}

/**
 * Get a specific session
 */
export async function getSession(sessionId: string): Promise<DiagnosticSession> {
	return invoke<DiagnosticSession>('get_session', { sessionId });
}

// ═══════════════════════════════════════════════════════════════════════════════
// Diagnostic Commands
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Execute a command on a session
 */
export async function executeCommand(
	sessionId: string,
	command: string
): Promise<CommandExecutionResult> {
	return invoke<CommandExecutionResult>('execute_command', { sessionId, command });
}

/**
 * Get system info for a session
 */
export async function getSystemInfo(sessionId: string): Promise<SystemIdentity> {
	return invoke<SystemIdentity>('get_system_info', { sessionId });
}

/**
 * Get findings for a session
 */
export async function getFindings(sessionId: string): Promise<Finding[]> {
	return invoke<Finding[]>('get_findings', { sessionId });
}

/**
 * List all diagnostic buckets
 */
export async function listBuckets(): Promise<BucketInfo[]> {
	return invoke<BucketInfo[]>('list_buckets');
}

// ═══════════════════════════════════════════════════════════════════════════════
// Scenario Commands
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Get all scenario groups
 */
export async function getScenarioGroups(): Promise<ScenarioGroupSummary[]> {
	return invoke<ScenarioGroupSummary[]>('get_scenario_groups');
}

/**
 * Get scenarios for a group
 */
export async function getGroupScenarios(groupId: string): Promise<ScenarioSummary[]> {
	return invoke<ScenarioSummary[]>('get_group_scenarios', { groupId });
}

/**
 * Get a specific scenario
 */
export async function getScenario(scenarioId: string): Promise<Scenario> {
	return invoke<Scenario>('get_scenario', { scenarioId });
}

/**
 * Search scenarios
 */
export async function searchScenarios(query: string): Promise<ScenarioSummary[]> {
	return invoke<ScenarioSummary[]>('search_scenarios', { query });
}

/**
 * Run a scenario
 */
export async function runScenario(
	scenarioId: string,
	sessionId: string
): Promise<string> {
	return invoke<string>('run_scenario', { scenarioId, sessionId });
}

/**
 * Get execution status
 */
export async function getExecution(executionId: string): Promise<ScenarioExecution> {
	return invoke<ScenarioExecution>('get_execution', { executionId });
}

/**
 * List all scenarios
 */
export async function listScenarios(): Promise<ScenarioSummary[]> {
	return invoke<ScenarioSummary[]>('list_scenarios');
}

// ═══════════════════════════════════════════════════════════════════════════════
// Report Commands
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Generate a PDF report
 */
export async function generatePdf(sessionId: string): Promise<ReportResult> {
	return invoke<ReportResult>('generate_pdf', { sessionId });
}

/**
 * Generate a PDF report (alias for backwards compatibility)
 */
export async function generatePdfReport(sessionId: string): Promise<ReportResult> {
	return invoke<ReportResult>('generate_pdf', { sessionId });
}

/**
 * Generate an Excel report
 */
export async function generateExcel(sessionId: string): Promise<ReportResult> {
	return invoke<ReportResult>('generate_excel', { sessionId });
}

/**
 * Generate an Excel report (alias for backwards compatibility)
 */
export async function generateExcelReport(sessionId: string): Promise<ReportResult> {
	return invoke<ReportResult>('generate_excel', { sessionId });
}

/**
 * Export to JSON
 */
export async function exportJson(sessionId: string): Promise<ReportResult> {
	return invoke<ReportResult>('export_json', { sessionId });
}

/**
 * Generate a JSON report (alias for backwards compatibility)
 */
export async function generateJsonReport(sessionId: string): Promise<ReportResult> {
	return invoke<ReportResult>('export_json', { sessionId });
}

/**
 * Export to ServiceNow format
 */
export async function exportServicenow(sessionId: string): Promise<ReportResult> {
	return invoke<ReportResult>('export_servicenow', { sessionId });
}

// ═══════════════════════════════════════════════════════════════════════════════
// Utility Functions
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Check if running in Tauri context
 */
export function isTauri(): boolean {
	return typeof window !== 'undefined' && '__TAURI__' in window;
}

/**
 * Download report data
 */
export function downloadReport(result: ReportResult): void {
	const binary = atob(result.data);
	const bytes = new Uint8Array(binary.length);
	for (let i = 0; i < binary.length; i++) {
		bytes[i] = binary.charCodeAt(i);
	}
	const blob = new Blob([bytes], { type: 'application/octet-stream' });
	const url = URL.createObjectURL(blob);
	const a = document.createElement('a');
	a.href = url;
	a.download = result.filename;
	a.click();
	URL.revokeObjectURL(url);
}
