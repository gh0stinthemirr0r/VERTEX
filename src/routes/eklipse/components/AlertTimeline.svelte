<script lang="ts">
	import { onMount } from 'svelte';
	import { fade, scale } from 'svelte/transition';
	import { AlertCircle, AlertTriangle, Info, Zap, CheckCircle } from 'lucide-svelte';

	// Types
	interface Alert {
		id: string;
		timestamp: Date;
		severity: 'info' | 'advisory' | 'warning' | 'critical' | 'emergency' | 'resolved';
		title: string;
		message: string;
		metric?: string;
	}

	// Props
	interface Props {
		alerts?: Alert[];
		timeRangeMinutes?: number;
		onAlertClick?: (alert: Alert) => void;
	}

	let { alerts = [], timeRangeMinutes = 60, onAlertClick }: Props = $props();

	// State
	let hoveredAlert = $state<Alert | null>(null);
	let tooltipPosition = $state({ x: 0, y: 0 });
	let containerWidth = $state(0);
	let container: HTMLDivElement;

	// Computed: time bounds
	let timeBounds = $derived(() => {
		const now = new Date();
		const start = new Date(now.getTime() - timeRangeMinutes * 60 * 1000);
		return { start, end: now };
	});

	// Position calculation
	function getAlertPosition(alert: Alert): number {
		const { start, end } = timeBounds();
		const totalMs = end.getTime() - start.getTime();
		const alertMs = alert.timestamp.getTime() - start.getTime();
		return Math.max(0, Math.min(100, (alertMs / totalMs) * 100));
	}

	// Cluster alerts that are too close together
	let clusteredAlerts = $derived(() => {
		if (!containerWidth) return [];

		const minPixelGap = 20;
		const minPercentGap = (minPixelGap / containerWidth) * 100;

		const sorted = [...alerts].sort((a, b) =>
			a.timestamp.getTime() - b.timestamp.getTime()
		);

		const clusters: { alerts: Alert[], position: number }[] = [];
		let currentCluster: Alert[] = [];
		let lastPosition = -Infinity;

		for (const alert of sorted) {
			const pos = getAlertPosition(alert);

			if (pos - lastPosition < minPercentGap && currentCluster.length > 0) {
				currentCluster.push(alert);
			} else {
				if (currentCluster.length > 0) {
					const avgPos = currentCluster.reduce((sum, a) => sum + getAlertPosition(a), 0) / currentCluster.length;
					clusters.push({ alerts: currentCluster, position: avgPos });
				}
				currentCluster = [alert];
			}
			lastPosition = pos;
		}

		if (currentCluster.length > 0) {
			const avgPos = currentCluster.reduce((sum, a) => sum + getAlertPosition(a), 0) / currentCluster.length;
			clusters.push({ alerts: currentCluster, position: avgPos });
		}

		return clusters;
	});

	// Severity styling
	function getSeverityColor(severity: string): string {
		switch (severity) {
			case 'critical':
			case 'emergency': return '#ff3366';
			case 'warning': return '#ff8800';
			case 'advisory': return '#ffaa00';
			case 'resolved': return '#00ff88';
			default: return '#00c8ff';
		}
	}

	function getSeverityIcon(severity: string) {
		switch (severity) {
			case 'critical':
			case 'emergency': return AlertCircle;
			case 'warning': return AlertTriangle;
			case 'advisory': return Zap;
			case 'resolved': return CheckCircle;
			default: return Info;
		}
	}

	// Get highest severity in cluster
	function getClusterSeverity(cluster: Alert[]): string {
		const severityOrder = ['emergency', 'critical', 'warning', 'advisory', 'info', 'resolved'];
		let highest = cluster[0].severity;

		for (const alert of cluster) {
			if (severityOrder.indexOf(alert.severity) < severityOrder.indexOf(highest)) {
				highest = alert.severity;
			}
		}

		return highest;
	}

	function handleMouseEnter(event: MouseEvent, cluster: { alerts: Alert[], position: number }) {
		const rect = (event.target as HTMLElement).getBoundingClientRect();
		tooltipPosition = {
			x: rect.left + rect.width / 2,
			y: rect.top
		};
		hoveredAlert = cluster.alerts[0];
	}

	function handleClick(cluster: { alerts: Alert[], position: number }) {
		if (onAlertClick && cluster.alerts.length === 1) {
			onAlertClick(cluster.alerts[0]);
		}
	}

	// Resize observer
	onMount(() => {
		const observer = new ResizeObserver(entries => {
			containerWidth = entries[0].contentRect.width;
		});
		observer.observe(container);
		return () => observer.disconnect();
	});

	// Format time for display
	function formatTime(date: Date): string {
		return date.toLocaleTimeString('en-US', {
			hour: '2-digit',
			minute: '2-digit',
			hour12: false
		});
	}
</script>

<div class="alert-timeline" bind:this={container}>
	<!-- Time axis labels -->
	<div class="time-axis">
		<span class="time-label start">{formatTime(timeBounds().start)}</span>
		<span class="time-label end">NOW</span>
	</div>

	<!-- Timeline track -->
	<div class="timeline-track">
		<!-- Background grid lines -->
		<div class="track-grid">
			{#each Array(6) as _, i}
				<div class="grid-line" style="left: {(i / 5) * 100}%"></div>
			{/each}
		</div>

		<!-- Alert dots -->
		{#each clusteredAlerts() as cluster (cluster.alerts.map(a => a.id).join('-'))}
			{@const severity = getClusterSeverity(cluster.alerts)}
			{@const color = getSeverityColor(severity)}
			<button
				class="alert-dot"
				class:cluster={cluster.alerts.length > 1}
				class:critical={severity === 'critical' || severity === 'emergency'}
				class:warning={severity === 'warning'}
				style="left: {cluster.position}%; --dot-color: {color}"
				onmouseenter={(e) => handleMouseEnter(e, cluster)}
				onmouseleave={() => hoveredAlert = null}
				onclick={() => handleClick(cluster)}
			>
				{#if cluster.alerts.length > 1}
					<span class="cluster-count">{cluster.alerts.length}</span>
				{:else}
					<svelte:component this={getSeverityIcon(severity)} size={10} />
				{/if}
			</button>
		{/each}

		<!-- NOW marker -->
		<div class="now-marker">
			<div class="now-dot"></div>
			<div class="now-pulse"></div>
		</div>

		<!-- Timeline line -->
		<div class="track-line"></div>
	</div>

	<!-- Label row -->
	<div class="label-row">
		{#each clusteredAlerts() as cluster (cluster.alerts.map(a => a.id).join('-'))}
			<span
				class="alert-label"
				style="left: {cluster.position}%"
			>
				{cluster.alerts.length > 1 ? `${cluster.alerts.length} alerts` : cluster.alerts[0].title}
			</span>
		{/each}
	</div>
</div>

<!-- Tooltip -->
{#if hoveredAlert}
	<div
		class="timeline-tooltip"
		style="left: {tooltipPosition.x}px; top: {tooltipPosition.y}px"
		transition:fade={{ duration: 100 }}
	>
		<div class="tooltip-header" style="border-color: {getSeverityColor(hoveredAlert.severity)}">
			<svelte:component this={getSeverityIcon(hoveredAlert.severity)} size={14} />
			<span class="tooltip-severity">{hoveredAlert.severity.toUpperCase()}</span>
			<span class="tooltip-time">{formatTime(hoveredAlert.timestamp)}</span>
		</div>
		<div class="tooltip-title">{hoveredAlert.title}</div>
		<div class="tooltip-message">{hoveredAlert.message}</div>
		{#if hoveredAlert.metric}
			<div class="tooltip-metric">Metric: {hoveredAlert.metric}</div>
		{/if}
	</div>
{/if}

<style>
	.alert-timeline {
		position: relative;
		padding: 0.5rem 1rem 1.5rem;
		background: rgba(10, 15, 30, 0.7);
		backdrop-filter: blur(20px);
		border: 1px solid rgba(0, 255, 136, 0.15);
		border-radius: 12px;
	}

	/* Time axis */
	.time-axis {
		display: flex;
		justify-content: space-between;
		margin-bottom: 0.5rem;
	}

	.time-label {
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
		font-family: 'JetBrains Mono', monospace;
	}

	.time-label.end {
		color: #00ff88;
		font-weight: 600;
	}

	/* Timeline track */
	.timeline-track {
		position: relative;
		height: 24px;
		margin-bottom: 0.25rem;
	}

	.track-grid {
		position: absolute;
		inset: 0;
	}

	.grid-line {
		position: absolute;
		top: 0;
		bottom: 0;
		width: 1px;
		background: rgba(255, 255, 255, 0.05);
	}

	.track-line {
		position: absolute;
		top: 50%;
		left: 0;
		right: 0;
		height: 2px;
		background: linear-gradient(90deg,
			rgba(255, 255, 255, 0.1),
			rgba(0, 255, 136, 0.3),
			rgba(0, 255, 136, 0.5)
		);
		transform: translateY(-50%);
	}

	/* Alert dots */
	.alert-dot {
		position: absolute;
		top: 50%;
		transform: translate(-50%, -50%);
		width: 18px;
		height: 18px;
		background: var(--dot-color);
		border: 2px solid rgba(0, 0, 0, 0.5);
		border-radius: 50%;
		cursor: pointer;
		display: flex;
		align-items: center;
		justify-content: center;
		color: white;
		box-shadow: 0 0 10px var(--dot-color);
		transition: all 0.2s ease;
		z-index: 1;
	}

	.alert-dot:hover {
		transform: translate(-50%, -50%) scale(1.2);
		box-shadow: 0 0 20px var(--dot-color);
		z-index: 10;
	}

	.alert-dot.cluster {
		width: 22px;
		height: 22px;
	}

	.alert-dot.critical {
		animation: criticalPulse 2s ease-in-out infinite;
	}

	@keyframes criticalPulse {
		0%, 100% { box-shadow: 0 0 10px var(--dot-color); }
		50% { box-shadow: 0 0 25px var(--dot-color); }
	}

	.cluster-count {
		font-size: 0.5rem;
		font-weight: 700;
	}

	/* NOW marker */
	.now-marker {
		position: absolute;
		right: 0;
		top: 50%;
		transform: translateY(-50%);
		z-index: 5;
	}

	.now-dot {
		width: 12px;
		height: 12px;
		background: #00ff88;
		border-radius: 50%;
		box-shadow: 0 0 15px #00ff88;
	}

	.now-pulse {
		position: absolute;
		inset: -4px;
		border: 2px solid #00ff88;
		border-radius: 50%;
		animation: nowPulse 2s ease-out infinite;
	}

	@keyframes nowPulse {
		0% { transform: scale(1); opacity: 0.8; }
		100% { transform: scale(2); opacity: 0; }
	}

	/* Label row */
	.label-row {
		position: relative;
		height: 1rem;
		overflow: hidden;
	}

	.alert-label {
		position: absolute;
		transform: translateX(-50%);
		font-size: 0.5rem;
		color: rgba(255, 255, 255, 0.3);
		white-space: nowrap;
		max-width: 80px;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	/* Tooltip */
	.timeline-tooltip {
		position: fixed;
		transform: translate(-50%, -100%) translateY(-10px);
		background: rgba(10, 15, 30, 0.95);
		backdrop-filter: blur(20px);
		border: 1px solid rgba(255, 255, 255, 0.2);
		border-radius: 8px;
		padding: 0.75rem;
		min-width: 200px;
		max-width: 300px;
		z-index: 1000;
		pointer-events: none;
	}

	.tooltip-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding-bottom: 0.5rem;
		margin-bottom: 0.5rem;
		border-bottom: 1px solid;
	}

	.tooltip-severity {
		font-size: 0.625rem;
		font-weight: 700;
		text-transform: uppercase;
	}

	.tooltip-time {
		margin-left: auto;
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.4);
		font-family: 'JetBrains Mono', monospace;
	}

	.tooltip-title {
		font-size: 0.875rem;
		font-weight: 600;
		color: white;
		margin-bottom: 0.25rem;
	}

	.tooltip-message {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.7);
		line-height: 1.4;
	}

	.tooltip-metric {
		margin-top: 0.5rem;
		font-size: 0.625rem;
		color: #00c8ff;
	}
</style>
