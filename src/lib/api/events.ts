// ═══════════════════════════════════════════════════════════════════════════════
// PA-TACENG Tauri Event Handlers
// ═══════════════════════════════════════════════════════════════════════════════

import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import type { Finding, HealthScore, BucketType } from './types';

// ═══════════════════════════════════════════════════════════════════════════════
// Event Types
// ═══════════════════════════════════════════════════════════════════════════════

export interface SessionConnectedEvent {
	host: string;
}

export interface BucketStartedEvent {
	bucket: BucketType;
}

export interface BucketCompletedEvent {
	bucket: BucketType;
	findings_count: number;
}

export interface CommandExecutedEvent {
	command: string;
	success: boolean;
}

export interface FindingDetectedEvent {
	finding: Finding;
}

export interface HealthScoreUpdatedEvent {
	score: HealthScore;
}

export interface SessionCompletedEvent {
	health_score: HealthScore;
}

export interface SessionFailedEvent {
	error: string;
}

export interface ScenarioProgressEvent {
	execution_id: string;
	current_step: number;
	total_steps: number;
	percent_complete: number;
}

export interface ScenarioStepEvent {
	execution_id: string;
	step_order: number;
	step_name: string;
}

// ═══════════════════════════════════════════════════════════════════════════════
// Event Listeners
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Listen for session connected events
 */
export async function onSessionConnected(
	callback: (event: SessionConnectedEvent) => void
): Promise<UnlistenFn> {
	return listen<SessionConnectedEvent>('session:connected', (e) => callback(e.payload));
}

/**
 * Listen for bucket started events
 */
export async function onBucketStarted(
	callback: (event: BucketStartedEvent) => void
): Promise<UnlistenFn> {
	return listen<BucketStartedEvent>('session:bucket_started', (e) => callback(e.payload));
}

/**
 * Listen for bucket completed events
 */
export async function onBucketCompleted(
	callback: (event: BucketCompletedEvent) => void
): Promise<UnlistenFn> {
	return listen<BucketCompletedEvent>('session:bucket_completed', (e) => callback(e.payload));
}

/**
 * Listen for command executed events
 */
export async function onCommandExecuted(
	callback: (event: CommandExecutedEvent) => void
): Promise<UnlistenFn> {
	return listen<CommandExecutedEvent>('session:command_executed', (e) => callback(e.payload));
}

/**
 * Listen for finding detected events
 */
export async function onFindingDetected(
	callback: (event: FindingDetectedEvent) => void
): Promise<UnlistenFn> {
	return listen<FindingDetectedEvent>('session:finding_detected', (e) => callback(e.payload));
}

/**
 * Listen for health score updated events
 */
export async function onHealthScoreUpdated(
	callback: (event: HealthScoreUpdatedEvent) => void
): Promise<UnlistenFn> {
	return listen<HealthScoreUpdatedEvent>('session:health_score_updated', (e) => callback(e.payload));
}

/**
 * Listen for session completed events
 */
export async function onSessionCompleted(
	callback: (event: SessionCompletedEvent) => void
): Promise<UnlistenFn> {
	return listen<SessionCompletedEvent>('session:completed', (e) => callback(e.payload));
}

/**
 * Listen for session failed events
 */
export async function onSessionFailed(
	callback: (event: SessionFailedEvent) => void
): Promise<UnlistenFn> {
	return listen<SessionFailedEvent>('session:failed', (e) => callback(e.payload));
}

/**
 * Listen for session cancelled events
 */
export async function onSessionCancelled(
	callback: () => void
): Promise<UnlistenFn> {
	return listen('session:cancelled', () => callback());
}

/**
 * Listen for scenario progress events
 */
export async function onScenarioProgress(
	callback: (event: ScenarioProgressEvent) => void
): Promise<UnlistenFn> {
	return listen<ScenarioProgressEvent>('scenario:progress', (e) => callback(e.payload));
}

/**
 * Listen for scenario step events
 */
export async function onScenarioStep(
	callback: (event: ScenarioStepEvent) => void
): Promise<UnlistenFn> {
	return listen<ScenarioStepEvent>('scenario:step', (e) => callback(e.payload));
}

// ═══════════════════════════════════════════════════════════════════════════════
// Event Manager
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Manages multiple event subscriptions with automatic cleanup
 */
export class EventManager {
	private listeners: UnlistenFn[] = [];

	/**
	 * Subscribe to an event and track the subscription
	 */
	async subscribe<T>(
		eventName: string,
		callback: (payload: T) => void
	): Promise<void> {
		const unlisten = await listen<T>(eventName, (e) => callback(e.payload));
		this.listeners.push(unlisten);
	}

	/**
	 * Unsubscribe from all tracked events
	 */
	unsubscribeAll(): void {
		for (const unlisten of this.listeners) {
			unlisten();
		}
		this.listeners = [];
	}
}
