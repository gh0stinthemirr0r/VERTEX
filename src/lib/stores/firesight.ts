/**
 * FIRESIGHT State Management Stores
 * Phase 4: Predictive Firewall Intelligence Monitor
 *
 * Centralized state management for FIRESIGHT dashboard using Svelte 5 runes.
 */

import { invoke } from '@tauri-apps/api/core';
import type {
	FirewallListEntry,
	FiresightSnapshot,
	FiresightScenario,
	FiresightAlert,
	FiresightPrediction,
	FiresightLogEntry,
	LoopStatus,
	CounterMetric,
	FiresightResponse,
	FiresightTab
} from '$lib/types/firesight';

// ═══════════════════════════════════════════════════════════════════════════════
// FIRESIGHT STORE
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Main FIRESIGHT store state
 */
export interface FiresightState {
	// Connection state
	firewalls: FirewallListEntry[];
	selectedFirewallId: string | null;

	// Data state
	snapshot: FiresightSnapshot | null;
	scenarios: FiresightScenario[];
	activeScenarioId: string;

	// UI state
	activeTab: FiresightTab;
	isLoading: boolean;
	error: string | null;
	isLogPanelExpanded: boolean;

	// Timestamps
	lastUpdated: Date | null;
}

/**
 * Create the main FIRESIGHT store
 */
export function createFiresightStore() {
	// Initial state
	let state = $state<FiresightState>({
		firewalls: [],
		selectedFirewallId: null,
		snapshot: null,
		scenarios: [],
		activeScenarioId: 'general_health',
		activeTab: 'overview',
		isLoading: false,
		error: null,
		isLogPanelExpanded: true,
		lastUpdated: null
	});

	// Polling interval reference
	let pollInterval: ReturnType<typeof setInterval> | null = null;

	// ─────────────────────────────────────────────────────────────────────────────
	// ACTIONS
	// ─────────────────────────────────────────────────────────────────────────────

	/**
	 * Initialize the store - load firewalls and scenarios
	 */
	async function initialize() {
		state.isLoading = true;
		state.error = null;

		try {
			// Load firewalls
			const fwResponse = await invoke<FiresightResponse<FirewallListEntry[]>>(
				'firesight_get_firewalls'
			);
			if (fwResponse.success && fwResponse.data) {
				state.firewalls = fwResponse.data;
				if (state.firewalls.length > 0 && !state.selectedFirewallId) {
					state.selectedFirewallId = state.firewalls[0].id;
				}
			}

			// Load scenarios
			const scenarioResponse = await invoke<FiresightResponse<FiresightScenario[]>>(
				'firesight_get_scenarios'
			);
			if (scenarioResponse.success && scenarioResponse.data) {
				state.scenarios = scenarioResponse.data;
			}

			// Load initial snapshot
			if (state.selectedFirewallId) {
				await loadSnapshot();
			}
		} catch (e) {
			state.error = `Failed to initialize FIRESIGHT: ${e}`;
			console.error('FIRESIGHT init error:', e);
		} finally {
			state.isLoading = false;
		}
	}

	/**
	 * Load snapshot for current firewall
	 */
	async function loadSnapshot() {
		if (!state.selectedFirewallId) return;

		try {
			const response = await invoke<FiresightResponse<FiresightSnapshot>>(
				'firesight_get_snapshot',
				{ firewallId: state.selectedFirewallId }
			);

			if (response.success && response.data) {
				state.snapshot = response.data;
				state.lastUpdated = new Date();
			}
		} catch (e) {
			console.error('Failed to load snapshot:', e);
		}
	}

	/**
	 * Select a firewall
	 */
	async function selectFirewall(id: string) {
		state.selectedFirewallId = id;
		state.snapshot = null;
		await loadSnapshot();
	}

	/**
	 * Change active scenario
	 */
	async function changeScenario(scenarioId: string) {
		state.activeScenarioId = scenarioId;

		if (state.selectedFirewallId) {
			try {
				await invoke('firesight_change_scenario', {
					firewallId: state.selectedFirewallId,
					scenarioId
				});
				await loadSnapshot();
			} catch (e) {
				console.error('Failed to change scenario:', e);
			}
		}
	}

	/**
	 * Set active tab
	 */
	function setActiveTab(tab: FiresightTab) {
		state.activeTab = tab;
	}

	/**
	 * Toggle log panel
	 */
	function toggleLogPanel() {
		state.isLogPanelExpanded = !state.isLogPanelExpanded;
	}

	/**
	 * Toggle monitoring loop
	 */
	async function toggleLoop() {
		if (!state.selectedFirewallId || !state.snapshot) return;

		try {
			if (state.snapshot.loop_status.running) {
				await invoke('firesight_pause_loop', { firewallId: state.selectedFirewallId });
			} else {
				await invoke('firesight_resume_loop', { firewallId: state.selectedFirewallId });
			}
			await loadSnapshot();
		} catch (e) {
			console.error('Failed to toggle loop:', e);
		}
	}

	/**
	 * Trigger immediate poll
	 */
	async function triggerPoll() {
		if (!state.selectedFirewallId) return;

		try {
			await invoke('firesight_trigger_poll', { firewallId: state.selectedFirewallId });
			await loadSnapshot();
		} catch (e) {
			console.error('Failed to trigger poll:', e);
		}
	}

	/**
	 * Start polling interval
	 */
	function startPolling(intervalMs = 5000) {
		stopPolling();
		pollInterval = setInterval(loadSnapshot, intervalMs);
	}

	/**
	 * Stop polling interval
	 */
	function stopPolling() {
		if (pollInterval) {
			clearInterval(pollInterval);
			pollInterval = null;
		}
	}

	/**
	 * Acknowledge an alert
	 */
	async function acknowledgeAlert(alertId: string) {
		if (!state.selectedFirewallId) return;

		try {
			await invoke('firesight_acknowledge_alert', {
				firewallId: state.selectedFirewallId,
				alertId
			});
			await loadSnapshot();
		} catch (e) {
			console.error('Failed to acknowledge alert:', e);
		}
	}

	// ─────────────────────────────────────────────────────────────────────────────
	// COMPUTED (derived)
	// ─────────────────────────────────────────────────────────────────────────────

	const connectionStatus = $derived(() => {
		if (!state.snapshot) return 'disconnected';
		const conn = state.snapshot.connection;
		if (conn.circuit_breaker_open) return 'disconnected';
		if (conn.api_healthy && conn.ssh_healthy) return 'connected';
		if (conn.api_healthy || conn.ssh_healthy) return 'degraded';
		return 'disconnected';
	});

	const selectedFirewall = $derived(() => {
		return state.firewalls.find(f => f.id === state.selectedFirewallId) || null;
	});

	const activeScenario = $derived(() => {
		return state.scenarios.find(s => s.id === state.activeScenarioId) || null;
	});

	const loopStatus = $derived(() => {
		return state.snapshot?.loop_status || null;
	});

	const alerts = $derived(() => {
		return state.snapshot?.active_alerts || [];
	});

	const predictions = $derived(() => {
		return state.snapshot?.predictions || [];
	});

	const resources = $derived(() => {
		return state.snapshot?.resources || null;
	});

	const sessions = $derived(() => {
		return state.snapshot?.sessions || null;
	});

	const pbp = $derived(() => {
		return state.snapshot?.pbp || null;
	});

	const ha = $derived(() => {
		return state.snapshot?.ha || null;
	});

	// ─────────────────────────────────────────────────────────────────────────────
	// RETURN
	// ─────────────────────────────────────────────────────────────────────────────

	return {
		// State (readonly access through getters)
		get state() { return state; },

		// Computed values
		get connectionStatus() { return connectionStatus; },
		get selectedFirewall() { return selectedFirewall; },
		get activeScenario() { return activeScenario; },
		get loopStatus() { return loopStatus; },
		get alerts() { return alerts; },
		get predictions() { return predictions; },
		get resources() { return resources; },
		get sessions() { return sessions; },
		get pbp() { return pbp; },
		get ha() { return ha; },

		// Actions
		initialize,
		loadSnapshot,
		selectFirewall,
		changeScenario,
		setActiveTab,
		toggleLogPanel,
		toggleLoop,
		triggerPoll,
		startPolling,
		stopPolling,
		acknowledgeAlert
	};
}

// ═══════════════════════════════════════════════════════════════════════════════
// METRICS STORE
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Metrics ring buffer store for time-series data
 */
export interface MetricSeries {
	id: string;
	name: string;
	data: { timestamp: Date; value: number }[];
	maxLength: number;
}

export function createMetricsStore(maxLength = 300) {
	let series = $state<Map<string, MetricSeries>>(new Map());

	function addDataPoint(metricId: string, value: number, timestamp = new Date()) {
		let s = series.get(metricId);

		if (!s) {
			s = {
				id: metricId,
				name: metricId,
				data: [],
				maxLength
			};
			series.set(metricId, s);
		}

		s.data.push({ timestamp, value });

		// Trim to max length (ring buffer)
		if (s.data.length > maxLength) {
			s.data = s.data.slice(-maxLength);
		}
	}

	function getSeries(metricId: string): MetricSeries | undefined {
		return series.get(metricId);
	}

	function getRecentData(metricId: string, count: number): { timestamp: Date; value: number }[] {
		const s = series.get(metricId);
		if (!s) return [];
		return s.data.slice(-count);
	}

	function clear(metricId?: string) {
		if (metricId) {
			series.delete(metricId);
		} else {
			series.clear();
		}
	}

	return {
		get series() { return series; },
		addDataPoint,
		getSeries,
		getRecentData,
		clear
	};
}

// ═══════════════════════════════════════════════════════════════════════════════
// ALERTS STORE
// ═══════════════════════════════════════════════════════════════════════════════

export function createAlertsStore() {
	let alerts = $state<FiresightAlert[]>([]);
	let history = $state<FiresightAlert[]>([]);

	function setAlerts(newAlerts: FiresightAlert[]) {
		alerts = newAlerts;
	}

	function addToHistory(alert: FiresightAlert) {
		history = [alert, ...history].slice(0, 1000); // Keep last 1000
	}

	function clearHistory() {
		history = [];
	}

	const criticalAlerts = $derived(() => alerts.filter(a => a.severity === 'critical'));
	const warningAlerts = $derived(() => alerts.filter(a => a.severity === 'warning'));
	const predictionAlerts = $derived(() => alerts.filter(a => a.severity === 'prediction'));

	return {
		get alerts() { return alerts; },
		get history() { return history; },
		get criticalAlerts() { return criticalAlerts; },
		get warningAlerts() { return warningAlerts; },
		get predictionAlerts() { return predictionAlerts; },
		setAlerts,
		addToHistory,
		clearHistory
	};
}

// ═══════════════════════════════════════════════════════════════════════════════
// LOGS STORE
// ═══════════════════════════════════════════════════════════════════════════════

export function createLogsStore(maxLength = 1000) {
	let logs = $state<FiresightLogEntry[]>([]);
	let pinnedLogs = $state<Set<string>>(new Set());
	let filter = $state<string>('');
	let sourceFilter = $state<string | null>(null);

	function addLogs(newLogs: FiresightLogEntry[]) {
		logs = [...newLogs, ...logs].slice(0, maxLength);
	}

	function togglePin(logId: string) {
		if (pinnedLogs.has(logId)) {
			pinnedLogs.delete(logId);
		} else {
			pinnedLogs.add(logId);
		}
		pinnedLogs = new Set(pinnedLogs);
	}

	function setFilter(f: string) {
		filter = f;
	}

	function setSourceFilter(source: string | null) {
		sourceFilter = source;
	}

	function clear() {
		logs = [];
	}

	const filteredLogs = $derived(() => {
		let result = logs;

		if (sourceFilter) {
			result = result.filter(l => l.source === sourceFilter);
		}

		if (filter) {
			const lowerFilter = filter.toLowerCase();
			result = result.filter(l =>
				l.message.toLowerCase().includes(lowerFilter) ||
				Object.values(l.fields).some(v => v.toLowerCase().includes(lowerFilter))
			);
		}

		return result;
	});

	return {
		get logs() { return logs; },
		get pinnedLogs() { return pinnedLogs; },
		get filter() { return filter; },
		get sourceFilter() { return sourceFilter; },
		get filteredLogs() { return filteredLogs; },
		addLogs,
		togglePin,
		setFilter,
		setSourceFilter,
		clear
	};
}

// ═══════════════════════════════════════════════════════════════════════════════
// PREDICTIONS STORE
// ═══════════════════════════════════════════════════════════════════════════════

export function createPredictionsStore() {
	let predictions = $state<FiresightPrediction[]>([]);

	function setPredictions(newPredictions: FiresightPrediction[]) {
		predictions = newPredictions;
	}

	const risingPredictions = $derived(() =>
		predictions.filter(p => p.trend === 'rising' && p.eta_seconds && p.eta_seconds > 0)
	);

	const concerningPredictions = $derived(() =>
		predictions.filter(p => {
			if (!p.eta_seconds) return false;
			return p.eta_seconds < 3600; // Less than 1 hour
		})
	);

	return {
		get predictions() { return predictions; },
		get risingPredictions() { return risingPredictions; },
		get concerningPredictions() { return concerningPredictions; },
		setPredictions
	};
}

// ═══════════════════════════════════════════════════════════════════════════════
// COUNTERS STORE
// ═══════════════════════════════════════════════════════════════════════════════

export function createCountersStore() {
	let counters = $state<CounterMetric[]>([]);
	let filter = $state<string>('');
	let severityFilter = $state<string | null>(null);

	function setCounters(newCounters: CounterMetric[]) {
		counters = newCounters;
	}

	function setFilter(f: string) {
		filter = f;
	}

	function setSeverityFilter(severity: string | null) {
		severityFilter = severity;
	}

	const filteredCounters = $derived(() => {
		let result = counters;

		if (severityFilter) {
			result = result.filter(c => c.severity === severityFilter);
		}

		if (filter) {
			const lowerFilter = filter.toLowerCase();
			result = result.filter(c =>
				c.name.toLowerCase().includes(lowerFilter) ||
				c.category.toLowerCase().includes(lowerFilter)
			);
		}

		return result;
	});

	const dropCounters = $derived(() => counters.filter(c => c.severity === 'drop'));
	const discardCounters = $derived(() => counters.filter(c => c.severity === 'discard'));
	const errorCounters = $derived(() => counters.filter(c => c.severity === 'error'));

	return {
		get counters() { return counters; },
		get filter() { return filter; },
		get severityFilter() { return severityFilter; },
		get filteredCounters() { return filteredCounters; },
		get dropCounters() { return dropCounters; },
		get discardCounters() { return discardCounters; },
		get errorCounters() { return errorCounters; },
		setCounters,
		setFilter,
		setSeverityFilter
	};
}

// ═══════════════════════════════════════════════════════════════════════════════
// SINGLETON INSTANCES
// ═══════════════════════════════════════════════════════════════════════════════

// Create singleton store instances for use across the app
export const firesightStore = createFiresightStore();
export const metricsStore = createMetricsStore();
export const alertsStore = createAlertsStore();
export const logsStore = createLogsStore();
export const predictionsStore = createPredictionsStore();
export const countersStore = createCountersStore();
