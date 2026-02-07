<script lang="ts">
	import { fade, slide } from 'svelte/transition';
	import {
		AlertTriangle,
		TrendingUp,
		Clock,
		Target,
		CheckCircle2,
		ChevronDown,
		ChevronUp,
		Skull,
		Zap,
		Shield,
		Activity
	} from 'lucide-svelte';

	// Types
	interface PredictedOutcome {
		scenario_id: string;
		scenario_name: string;
		description: string;
		confidence: number;
		estimated_time_to_impact: string | null;
		lead_time_minutes: number | null;
		trigger_conditions: string[];
		mitigation_steps: string[];
	}

	type Severity = 'info' | 'advisory' | 'warning' | 'critical' | 'emergency';

	// Props
	interface Props {
		prediction: PredictedOutcome;
		severity?: Severity;
		onAcknowledge?: (scenarioId: string) => void;
		onDismiss?: (scenarioId: string) => void;
		acknowledged?: boolean;
		compact?: boolean;
	}

	let {
		prediction,
		severity = 'warning',
		onAcknowledge,
		onDismiss,
		acknowledged = false,
		compact = false
	}: Props = $props();

	// State
	let expanded = $state(!compact);
	let showMitigation = $state(false);

	// Computed values
	let confidencePercent = $derived(Math.round(prediction.confidence * 100));
	let confidenceColor = $derived(getConfidenceColor(prediction.confidence));
	let severityColor = $derived(getSeverityColor(severity));
	let severityIcon = $derived(getSeverityIcon(severity));
	let urgencyLevel = $derived(getUrgencyLevel(prediction.lead_time_minutes));

	// Helper functions
	function getSeverityColor(sev: Severity): string {
		switch (sev) {
			case 'emergency': return '#ff0044';
			case 'critical': return '#ff3366';
			case 'warning': return '#ff8800';
			case 'advisory': return '#ffaa00';
			default: return '#00c8ff';
		}
	}

	function getSeverityIcon(sev: Severity) {
		switch (sev) {
			case 'emergency': return Skull;
			case 'critical': return AlertTriangle;
			case 'warning': return Zap;
			case 'advisory': return Shield;
			default: return Activity;
		}
	}

	function getConfidenceColor(conf: number): string {
		if (conf >= 0.8) return '#ff3366';
		if (conf >= 0.6) return '#ff8800';
		if (conf >= 0.4) return '#ffaa00';
		return '#00c8ff';
	}

	function getUrgencyLevel(minutes: number | null): { text: string; color: string } {
		if (minutes === null) {
			return { text: 'Unknown', color: 'rgba(255,255,255,0.4)' };
		}
		if (minutes <= 5) {
			return { text: 'IMMINENT', color: '#ff0044' };
		}
		if (minutes <= 15) {
			return { text: 'Urgent', color: '#ff3366' };
		}
		if (minutes <= 30) {
			return { text: 'Soon', color: '#ff8800' };
		}
		if (minutes <= 60) {
			return { text: 'Approaching', color: '#ffaa00' };
		}
		return { text: 'Trending', color: '#00c8ff' };
	}

	function formatTimeToImpact(text: string | null, minutes: number | null): string {
		if (text) return text;
		if (minutes === null) return 'Unknown';
		if (minutes < 5) return `~${minutes} min`;
		if (minutes < 60) return `~${minutes} minutes`;
		const hours = Math.floor(minutes / 60);
		const mins = minutes % 60;
		if (mins > 0) return `~${hours}h ${mins}m`;
		return `~${hours} hours`;
	}

	function handleAcknowledge() {
		if (onAcknowledge) {
			onAcknowledge(prediction.scenario_id);
		}
	}

	function handleDismiss() {
		if (onDismiss) {
			onDismiss(prediction.scenario_id);
		}
	}
</script>

<div
	class="prediction-card"
	class:compact
	class:acknowledged
	class:emergency={severity === 'emergency'}
	class:critical={severity === 'critical'}
	style="--card-color: {severityColor}; --confidence-color: {confidenceColor}"
	transition:fade={{ duration: 200 }}
>
	<!-- Header -->
	<button class="card-header" onclick={() => expanded = !expanded}>
		<div class="header-left">
			<div class="severity-badge" style="background: {severityColor}">
				<svelte:component this={severityIcon} size={14} />
			</div>
			<div class="scenario-info">
				<span class="scenario-id">{prediction.scenario_id}</span>
				<span class="scenario-name">{prediction.scenario_name}</span>
			</div>
		</div>
		<div class="header-right">
			<div class="confidence-badge" style="--conf-color: {confidenceColor}">
				<TrendingUp size={12} />
				<span>{confidencePercent}%</span>
			</div>
			{#if !compact}
				<div class="expand-icon">
					{#if expanded}
						<ChevronUp size={16} />
					{:else}
						<ChevronDown size={16} />
					{/if}
				</div>
			{/if}
		</div>
	</button>

	<!-- Time to Impact Banner -->
	<div class="impact-banner" style="border-color: {urgencyLevel.color}">
		<Clock size={14} style="color: {urgencyLevel.color}" />
		<span class="impact-label">Est. Time to Impact:</span>
		<span class="impact-time" style="color: {urgencyLevel.color}">
			{formatTimeToImpact(prediction.estimated_time_to_impact, prediction.lead_time_minutes)}
		</span>
		<span class="urgency-tag" style="background: {urgencyLevel.color}">
			{urgencyLevel.text}
		</span>
	</div>

	<!-- Expandable Content -->
	{#if expanded}
		<div class="card-content" transition:slide={{ duration: 200 }}>
			<!-- Description -->
			<div class="description">
				{prediction.description}
			</div>

			<!-- Trigger Conditions -->
			{#if prediction.trigger_conditions.length > 0}
				<div class="section">
					<div class="section-header">
						<Target size={14} />
						<span>Active Triggers</span>
					</div>
					<ul class="trigger-list">
						{#each prediction.trigger_conditions as condition}
							<li class="trigger-item">
								<span class="trigger-dot"></span>
								{condition}
							</li>
						{/each}
					</ul>
				</div>
			{/if}

			<!-- Mitigation Steps (Collapsible) -->
			{#if prediction.mitigation_steps.length > 0}
				<div class="section">
					<button class="section-header clickable" onclick={() => showMitigation = !showMitigation}>
						<Shield size={14} />
						<span>Mitigation Steps</span>
						<span class="step-count">({prediction.mitigation_steps.length})</span>
						<div class="section-expand">
							{#if showMitigation}
								<ChevronUp size={14} />
							{:else}
								<ChevronDown size={14} />
							{/if}
						</div>
					</button>
					{#if showMitigation}
						<ol class="mitigation-list" transition:slide={{ duration: 150 }}>
							{#each prediction.mitigation_steps as step, i}
								<li class="mitigation-item">
									<span class="step-number">{i + 1}</span>
									<span class="step-text">{step}</span>
								</li>
							{/each}
						</ol>
					{/if}
				</div>
			{/if}

			<!-- Actions -->
			<div class="card-actions">
				{#if !acknowledged}
					<button class="action-btn acknowledge" onclick={handleAcknowledge}>
						<CheckCircle2 size={14} />
						<span>Acknowledge</span>
					</button>
				{:else}
					<div class="acknowledged-badge">
						<CheckCircle2 size={14} />
						<span>Acknowledged</span>
					</div>
				{/if}
				{#if onDismiss}
					<button class="action-btn dismiss" onclick={handleDismiss}>
						Dismiss
					</button>
				{/if}
			</div>
		</div>
	{/if}

	<!-- Confidence Bar -->
	<div class="confidence-bar">
		<div
			class="confidence-fill"
			style="width: {confidencePercent}%; background: {confidenceColor}"
		></div>
	</div>

	<!-- Pulse animation for critical/emergency -->
	{#if severity === 'critical' || severity === 'emergency'}
		<div class="pulse-ring"></div>
	{/if}
</div>

<style>
	.prediction-card {
		position: relative;
		background: rgba(10, 15, 30, 0.85);
		backdrop-filter: blur(20px);
		border: 1px solid var(--card-color, rgba(255, 136, 0, 0.3));
		border-radius: 12px;
		overflow: hidden;
		transition: all 0.3s ease;
	}

	.prediction-card:hover {
		border-color: var(--card-color);
		box-shadow: 0 0 20px rgba(var(--card-color), 0.2);
	}

	.prediction-card.compact {
		font-size: 0.9em;
	}

	.prediction-card.acknowledged {
		opacity: 0.7;
		border-color: rgba(255, 255, 255, 0.1);
	}

	.prediction-card.critical,
	.prediction-card.emergency {
		animation: criticalGlow 2s ease-in-out infinite;
	}

	@keyframes criticalGlow {
		0%, 100% { box-shadow: 0 0 0 0 transparent; }
		50% { box-shadow: 0 0 25px rgba(255, 51, 102, 0.4); }
	}

	/* Pulse ring for urgent predictions */
	.pulse-ring {
		position: absolute;
		inset: -2px;
		border: 2px solid var(--card-color);
		border-radius: 14px;
		animation: pulseRing 2s ease-out infinite;
		pointer-events: none;
	}

	@keyframes pulseRing {
		0% { transform: scale(1); opacity: 0.8; }
		100% { transform: scale(1.02); opacity: 0; }
	}

	/* Header */
	.card-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.875rem 1rem;
		background: rgba(0, 0, 0, 0.2);
		cursor: pointer;
		width: 100%;
		border: none;
		color: inherit;
	}

	.card-header:hover {
		background: rgba(0, 0, 0, 0.3);
	}

	.header-left {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	.severity-badge {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
		border-radius: 6px;
		color: white;
	}

	.scenario-info {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
	}

	.scenario-id {
		font-size: 0.625rem;
		font-family: 'JetBrains Mono', monospace;
		color: var(--card-color);
		opacity: 0.8;
	}

	.scenario-name {
		font-size: 0.875rem;
		font-weight: 600;
		color: white;
	}

	.header-right {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	.confidence-badge {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		padding: 0.25rem 0.5rem;
		background: rgba(0, 0, 0, 0.3);
		border: 1px solid var(--conf-color);
		border-radius: 4px;
		font-size: 0.75rem;
		font-weight: 600;
		color: var(--conf-color);
	}

	.expand-icon {
		color: rgba(255, 255, 255, 0.4);
	}

	/* Impact Banner */
	.impact-banner {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: rgba(0, 0, 0, 0.2);
		border-left: 3px solid;
	}

	.impact-label {
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.impact-time {
		font-size: 0.875rem;
		font-weight: 600;
		font-family: 'JetBrains Mono', monospace;
	}

	.urgency-tag {
		margin-left: auto;
		padding: 0.125rem 0.5rem;
		border-radius: 4px;
		font-size: 0.625rem;
		font-weight: 700;
		text-transform: uppercase;
		color: black;
	}

	/* Content */
	.card-content {
		padding: 1rem;
	}

	.description {
		font-size: 0.8125rem;
		color: rgba(255, 255, 255, 0.7);
		line-height: 1.5;
		margin-bottom: 1rem;
	}

	/* Sections */
	.section {
		margin-bottom: 1rem;
	}

	.section-header {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.75rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.5);
		text-transform: uppercase;
		letter-spacing: 0.05em;
		margin-bottom: 0.5rem;
		padding: 0;
		background: none;
		border: none;
		width: 100%;
		text-align: left;
	}

	.section-header.clickable {
		cursor: pointer;
		padding: 0.5rem;
		margin: -0.5rem;
		margin-bottom: 0;
		border-radius: 4px;
	}

	.section-header.clickable:hover {
		background: rgba(255, 255, 255, 0.05);
	}

	.step-count {
		color: rgba(255, 255, 255, 0.3);
		font-weight: 400;
	}

	.section-expand {
		margin-left: auto;
		color: rgba(255, 255, 255, 0.3);
	}

	/* Trigger List */
	.trigger-list {
		list-style: none;
		padding: 0;
		margin: 0;
	}

	.trigger-item {
		display: flex;
		align-items: flex-start;
		gap: 0.5rem;
		padding: 0.375rem 0;
		font-size: 0.8125rem;
		color: rgba(255, 255, 255, 0.8);
	}

	.trigger-dot {
		flex-shrink: 0;
		width: 6px;
		height: 6px;
		margin-top: 0.375rem;
		border-radius: 50%;
		background: var(--card-color);
		box-shadow: 0 0 6px var(--card-color);
	}

	/* Mitigation List */
	.mitigation-list {
		list-style: none;
		padding: 0;
		margin: 0.5rem 0 0 0;
	}

	.mitigation-item {
		display: flex;
		align-items: flex-start;
		gap: 0.75rem;
		padding: 0.5rem 0;
		font-size: 0.8125rem;
		color: rgba(255, 255, 255, 0.7);
		border-bottom: 1px solid rgba(255, 255, 255, 0.05);
	}

	.mitigation-item:last-child {
		border-bottom: none;
	}

	.step-number {
		flex-shrink: 0;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 20px;
		height: 20px;
		background: rgba(0, 255, 136, 0.1);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 4px;
		font-size: 0.625rem;
		font-weight: 600;
		color: #00ff88;
	}

	.step-text {
		flex: 1;
		line-height: 1.4;
	}

	/* Actions */
	.card-actions {
		display: flex;
		gap: 0.5rem;
		margin-top: 1rem;
		padding-top: 1rem;
		border-top: 1px solid rgba(255, 255, 255, 0.1);
	}

	.action-btn {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.5rem 0.875rem;
		border: none;
		border-radius: 6px;
		font-size: 0.75rem;
		font-weight: 600;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.action-btn.acknowledge {
		background: rgba(0, 255, 136, 0.15);
		color: #00ff88;
		border: 1px solid rgba(0, 255, 136, 0.3);
	}

	.action-btn.acknowledge:hover {
		background: rgba(0, 255, 136, 0.25);
	}

	.action-btn.dismiss {
		background: rgba(255, 255, 255, 0.05);
		color: rgba(255, 255, 255, 0.5);
		border: 1px solid rgba(255, 255, 255, 0.1);
	}

	.action-btn.dismiss:hover {
		background: rgba(255, 255, 255, 0.1);
		color: rgba(255, 255, 255, 0.7);
	}

	.acknowledged-badge {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.5rem 0.875rem;
		background: rgba(0, 255, 136, 0.1);
		border: 1px solid rgba(0, 255, 136, 0.2);
		border-radius: 6px;
		font-size: 0.75rem;
		color: #00ff88;
	}

	/* Confidence Bar */
	.confidence-bar {
		height: 3px;
		background: rgba(255, 255, 255, 0.1);
	}

	.confidence-fill {
		height: 100%;
		transition: width 0.5s ease;
	}
</style>
