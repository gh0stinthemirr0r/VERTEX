<script lang="ts">
	import { fade, fly, scale } from 'svelte/transition';
	import { cubicOut } from 'svelte/easing';
	import {
		AlertCircle, AlertTriangle, X, ExternalLink,
		Clock, TrendingUp, Zap, ChevronRight
	} from 'lucide-svelte';

	// Types
	interface Alert {
		id: string;
		severity: 'warning' | 'critical' | 'emergency';
		title: string;
		message: string;
		metric?: string;
		currentValue?: number;
		threshold?: number;
		trend?: string;
		projectedBreach?: string;
		recommendedAction?: string;
		timestamp: Date;
	}

	// Props
	interface Props {
		alert: Alert | null;
		onDismiss?: () => void;
		onAcknowledge?: (alertId: string) => void;
		onInvestigate?: (alertId: string) => void;
	}

	let {
		alert = null,
		onDismiss,
		onAcknowledge,
		onInvestigate
	}: Props = $props();

	function getSeverityConfig(severity: string) {
		switch (severity) {
			case 'emergency':
				return {
					icon: AlertCircle,
					color: '#ff0000',
					bgColor: 'rgba(255, 0, 0, 0.15)',
					borderColor: 'rgba(255, 0, 0, 0.5)',
					label: 'EMERGENCY'
				};
			case 'critical':
				return {
					icon: AlertCircle,
					color: '#ff3366',
					bgColor: 'rgba(255, 51, 102, 0.15)',
					borderColor: 'rgba(255, 51, 102, 0.5)',
					label: 'CRITICAL'
				};
			case 'warning':
			default:
				return {
					icon: AlertTriangle,
					color: '#ffaa00',
					bgColor: 'rgba(255, 170, 0, 0.1)',
					borderColor: 'rgba(255, 170, 0, 0.3)',
					label: 'WARNING'
				};
		}
	}

	function formatTime(date: Date): string {
		return date.toLocaleTimeString('en-US', {
			hour: '2-digit',
			minute: '2-digit',
			second: '2-digit',
			hour12: false
		});
	}
</script>

{#if alert}
	{@const config = getSeverityConfig(alert.severity)}

	<!-- Backdrop for emergency alerts -->
	{#if alert.severity === 'emergency'}
		<div
			class="alert-backdrop"
			transition:fade={{ duration: 200 }}
			onclick={onDismiss}
		></div>
	{/if}

	<div
		class="alert-banner severity-{alert.severity}"
		style="
			--alert-color: {config.color};
			--alert-bg: {config.bgColor};
			--alert-border: {config.borderColor};
		"
		transition:fly={{ y: -20, duration: 300, easing: cubicOut }}
	>
		<!-- Animated pulse border -->
		<div class="pulse-border"></div>

		<!-- Main Content -->
		<div class="banner-content">
			<!-- Icon -->
			<div class="alert-icon">
				<svelte:component this={config.icon} size={24} />
			</div>

			<!-- Text Content -->
			<div class="alert-text">
				<div class="alert-header">
					<span class="severity-badge">{config.label}</span>
					<span class="alert-title">{alert.title}</span>
					<span class="alert-time">
						<Clock size={12} />
						{formatTime(alert.timestamp)}
					</span>
				</div>

				<p class="alert-message">{alert.message}</p>

				<!-- Metric Details -->
				{#if alert.currentValue !== undefined || alert.projectedBreach}
					<div class="alert-details">
						{#if alert.currentValue !== undefined && alert.threshold}
							<span class="detail-item">
								<span class="detail-label">Current:</span>
								<span class="detail-value">{alert.currentValue.toFixed(1)}</span>
								<span class="detail-separator">/</span>
								<span class="detail-threshold">{alert.threshold}</span>
							</span>
						{/if}

						{#if alert.trend}
							<span class="detail-item trend">
								<TrendingUp size={12} />
								{alert.trend}
							</span>
						{/if}

						{#if alert.projectedBreach}
							<span class="detail-item projection">
								<Zap size={12} />
								Projected: {alert.projectedBreach}
							</span>
						{/if}
					</div>
				{/if}

				<!-- Recommended Action -->
				{#if alert.recommendedAction}
					<div class="recommended-action">
						<ChevronRight size={14} />
						<span>{alert.recommendedAction}</span>
					</div>
				{/if}
			</div>

			<!-- Actions -->
			<div class="alert-actions">
				<button
					class="action-btn acknowledge"
					onclick={() => onAcknowledge?.(alert.id)}
				>
					Acknowledge
				</button>
				<button
					class="action-btn investigate"
					onclick={() => onInvestigate?.(alert.id)}
				>
					Investigate
					<ExternalLink size={12} />
				</button>
				<button
					class="dismiss-btn"
					onclick={onDismiss}
					title="Dismiss"
				>
					<X size={18} />
				</button>
			</div>
		</div>

		<!-- Racing lights effect for critical/emergency -->
		{#if alert.severity === 'critical' || alert.severity === 'emergency'}
			<div class="racing-lights">
				<div class="light light-1"></div>
				<div class="light light-2"></div>
				<div class="light light-3"></div>
			</div>
		{/if}
	</div>
{/if}

<style>
	/* Backdrop */
	.alert-backdrop {
		position: fixed;
		inset: 0;
		background: rgba(255, 0, 0, 0.1);
		backdrop-filter: blur(4px);
		z-index: 999;
		animation: backdropPulse 2s ease-in-out infinite;
	}

	@keyframes backdropPulse {
		0%, 100% { background: rgba(255, 0, 0, 0.1); }
		50% { background: rgba(255, 0, 0, 0.15); }
	}

	/* Banner Base */
	.alert-banner {
		position: fixed;
		top: 1rem;
		left: 50%;
		transform: translateX(-50%);
		width: calc(100% - 2rem);
		max-width: 900px;
		background: var(--alert-bg);
		border: 2px solid var(--alert-border);
		border-radius: 12px;
		overflow: hidden;
		z-index: 1000;
		box-shadow: 0 8px 32px rgba(0, 0, 0, 0.3);
	}

	/* Pulse Border Effect */
	.pulse-border {
		position: absolute;
		inset: -2px;
		border: 2px solid var(--alert-color);
		border-radius: 14px;
		opacity: 0;
		pointer-events: none;
		animation: pulseBorder 2s ease-out infinite;
	}

	@keyframes pulseBorder {
		0% { opacity: 0.8; transform: scale(1); }
		100% { opacity: 0; transform: scale(1.02); }
	}

	/* Main Content */
	.banner-content {
		display: flex;
		align-items: flex-start;
		gap: 1rem;
		padding: 1rem 1.25rem;
		position: relative;
	}

	/* Icon */
	.alert-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 48px;
		height: 48px;
		background: var(--alert-bg);
		border: 1px solid var(--alert-border);
		border-radius: 10px;
		color: var(--alert-color);
		flex-shrink: 0;
		animation: iconPulse 1.5s ease-in-out infinite;
	}

	.severity-emergency .alert-icon {
		animation: iconPulse 0.75s ease-in-out infinite;
	}

	@keyframes iconPulse {
		0%, 100% { transform: scale(1); box-shadow: 0 0 0 0 var(--alert-color); }
		50% { transform: scale(1.05); box-shadow: 0 0 20px var(--alert-color); }
	}

	/* Text Content */
	.alert-text {
		flex: 1;
		min-width: 0;
	}

	.alert-header {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		margin-bottom: 0.5rem;
		flex-wrap: wrap;
	}

	.severity-badge {
		padding: 0.25rem 0.5rem;
		background: var(--alert-color);
		border-radius: 4px;
		font-size: 0.625rem;
		font-weight: 700;
		color: white;
		letter-spacing: 0.05em;
	}

	.alert-title {
		font-size: 1rem;
		font-weight: 600;
		color: white;
	}

	.alert-time {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		margin-left: auto;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.5);
		font-family: 'JetBrains Mono', monospace;
	}

	.alert-message {
		margin: 0 0 0.75rem;
		font-size: 0.875rem;
		color: rgba(255, 255, 255, 0.8);
		line-height: 1.5;
	}

	/* Details */
	.alert-details {
		display: flex;
		flex-wrap: wrap;
		gap: 1rem;
		margin-bottom: 0.75rem;
	}

	.detail-item {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.6);
	}

	.detail-label {
		color: rgba(255, 255, 255, 0.4);
	}

	.detail-value {
		color: var(--alert-color);
		font-weight: 600;
		font-family: 'JetBrains Mono', monospace;
	}

	.detail-separator {
		color: rgba(255, 255, 255, 0.3);
	}

	.detail-threshold {
		color: rgba(255, 255, 255, 0.5);
	}

	.detail-item.trend {
		color: var(--alert-color);
	}

	.detail-item.projection {
		color: #ff8800;
	}

	/* Recommended Action */
	.recommended-action {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 0.75rem;
		background: rgba(0, 0, 0, 0.2);
		border-radius: 6px;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.7);
	}

	.recommended-action :global(svg) {
		color: var(--alert-color);
	}

	/* Actions */
	.alert-actions {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		flex-shrink: 0;
	}

	.action-btn {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.5rem 1rem;
		border-radius: 6px;
		font-size: 0.75rem;
		font-weight: 600;
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.action-btn.acknowledge {
		background: rgba(255, 255, 255, 0.1);
		border: 1px solid rgba(255, 255, 255, 0.2);
		color: white;
	}

	.action-btn.acknowledge:hover {
		background: rgba(255, 255, 255, 0.15);
		border-color: rgba(255, 255, 255, 0.3);
	}

	.action-btn.investigate {
		background: var(--alert-color);
		border: none;
		color: white;
	}

	.action-btn.investigate:hover {
		filter: brightness(1.1);
	}

	.dismiss-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		background: transparent;
		border: none;
		border-radius: 6px;
		color: rgba(255, 255, 255, 0.4);
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.dismiss-btn:hover {
		background: rgba(255, 255, 255, 0.1);
		color: white;
	}

	/* Racing Lights */
	.racing-lights {
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		height: 2px;
		overflow: hidden;
	}

	.light {
		position: absolute;
		top: 0;
		width: 60px;
		height: 100%;
		background: linear-gradient(90deg, transparent, var(--alert-color), transparent);
		animation: racingLight 1.5s linear infinite;
	}

	.light-1 {
		animation-delay: 0s;
	}

	.light-2 {
		animation-delay: 0.5s;
	}

	.light-3 {
		animation-delay: 1s;
	}

	@keyframes racingLight {
		0% { left: -60px; }
		100% { left: 100%; }
	}

	/* Severity-specific animations */
	.severity-emergency {
		animation: emergencyShake 0.5s ease-in-out;
	}

	@keyframes emergencyShake {
		0%, 100% { transform: translateX(-50%) translateX(0); }
		10%, 30%, 50%, 70%, 90% { transform: translateX(-50%) translateX(-5px); }
		20%, 40%, 60%, 80% { transform: translateX(-50%) translateX(5px); }
	}
</style>
