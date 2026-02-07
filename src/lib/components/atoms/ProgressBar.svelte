<script lang="ts">
	interface Props {
		value: number;
		max?: number;
		color?: 'cyan' | 'green' | 'red' | 'yellow' | 'violet' | 'gradient' | 'electric' | 'rainbow';
		size?: 'xs' | 'sm' | 'md' | 'lg' | 'xl';
		variant?: 'default' | 'segmented' | 'striped' | 'glow';
		showLabel?: boolean;
		labelPosition?: 'right' | 'inside' | 'above';
		animated?: boolean;
		indeterminate?: boolean;
		segments?: number;
	}

	let {
		value,
		max = 100,
		color = 'cyan',
		size = 'md',
		variant = 'default',
		showLabel = false,
		labelPosition = 'right',
		animated = true,
		indeterminate = false,
		segments = 10
	}: Props = $props();

	const percent = $derived(Math.min(100, Math.max(0, (value / max) * 100)));
	const displayValue = $derived(Math.round(percent));
	
	// For segmented variant
	const segmentsFilled = $derived(Math.ceil((percent / 100) * segments));
</script>

<div 
	class="progress-container progress--{size} progress--{variant}"
	class:show-label-above={showLabel && labelPosition === 'above'}
	role="progressbar"
	aria-valuenow={value}
	aria-valuemin={0}
	aria-valuemax={max}
>
	{#if showLabel && labelPosition === 'above'}
		<div class="progress-header">
			<span class="progress-label">{displayValue}%</span>
		</div>
	{/if}

	{#if variant === 'segmented'}
		<!-- Segmented Progress -->
		<div class="progress-segments">
			{#each Array(segments) as _, i}
				<div 
					class="segment progress--{color}"
					class:filled={i < segmentsFilled}
					class:animated
					style="animation-delay: {i * 50}ms"
				></div>
			{/each}
		</div>
	{:else}
		<!-- Standard Progress Track -->
		<div class="progress-track">
			<div
				class="progress-fill progress--{color}"
				class:animated
				class:indeterminate
				class:striped={variant === 'striped'}
				class:glow={variant === 'glow'}
				style="width: {indeterminate ? '100%' : percent + '%'}"
			>
				{#if animated && !indeterminate}
					<div class="shine"></div>
				{/if}
				
				{#if variant === 'glow'}
					<div class="glow-effect"></div>
				{/if}

				{#if showLabel && labelPosition === 'inside' && percent > 15}
					<span class="label-inside">{displayValue}%</span>
				{/if}
			</div>
			
			<!-- Racing light effect -->
			{#if animated && percent > 0 && !indeterminate}
				<div 
					class="racing-light progress--{color}"
					style="left: {Math.min(percent, 98)}%"
				></div>
			{/if}
		</div>
	{/if}

	{#if showLabel && labelPosition === 'right'}
		<span class="progress-label progress--{color}">{displayValue}%</span>
	{/if}
</div>

<style>
	/* ═══════════════════════════════════════════════════════════════════════════
	   Container
	   ═══════════════════════════════════════════════════════════════════════════ */

	.progress-container {
		display: flex;
		align-items: center;
		gap: var(--space-3, 0.75rem);
		width: 100%;
	}

	.progress-container.show-label-above {
		flex-direction: column;
		align-items: stretch;
		gap: var(--space-2, 0.5rem);
	}

	.progress-header {
		display: flex;
		justify-content: flex-end;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Track
	   ═══════════════════════════════════════════════════════════════════════════ */

	.progress-track {
		flex: 1;
		position: relative;
		background: var(--bg-tertiary, rgba(255, 255, 255, 0.05));
		border-radius: var(--radius-full, 9999px);
		overflow: hidden;
	}

	/* Sizes */
	.progress--xs .progress-track { height: 3px; }
	.progress--sm .progress-track { height: 6px; }
	.progress--md .progress-track { height: 10px; }
	.progress--lg .progress-track { height: 14px; }
	.progress--xl .progress-track { height: 20px; }

	/* ═══════════════════════════════════════════════════════════════════════════
	   Fill
	   ═══════════════════════════════════════════════════════════════════════════ */

	.progress-fill {
		height: 100%;
		border-radius: var(--radius-full, 9999px);
		position: relative;
		overflow: hidden;
		transition: width 0.6s var(--ease-luxury, cubic-bezier(0.19, 1, 0.22, 1));
	}

	/* Colors */
	.progress-fill.progress--cyan {
		background: linear-gradient(90deg, 
			rgba(0, 200, 255, 0.8) 0%, 
			var(--neon-cyan, #00f5ff) 100%
		);
		box-shadow: 0 0 15px rgba(0, 245, 255, 0.5);
	}

	.progress-fill.progress--green {
		background: linear-gradient(90deg, 
			rgba(0, 200, 100, 0.8) 0%, 
			var(--neon-green, #00ff88) 100%
		);
		box-shadow: 0 0 15px rgba(0, 255, 136, 0.5);
	}

	.progress-fill.progress--electric {
		background: linear-gradient(90deg, 
			rgba(0, 200, 150, 0.8) 0%, 
			#00ffaa 100%
		);
		box-shadow: 0 0 15px rgba(0, 255, 170, 0.5);
	}

	.progress-fill.progress--red {
		background: linear-gradient(90deg, 
			rgba(200, 50, 80, 0.8) 0%, 
			var(--neon-red, #ff3366) 100%
		);
		box-shadow: 0 0 15px rgba(255, 51, 102, 0.5);
	}

	.progress-fill.progress--yellow {
		background: linear-gradient(90deg, 
			rgba(200, 150, 0, 0.8) 0%, 
			var(--neon-yellow, #ffaa00) 100%
		);
		box-shadow: 0 0 15px rgba(255, 170, 0, 0.5);
	}

	.progress-fill.progress--violet {
		background: linear-gradient(90deg, 
			rgba(150, 0, 200, 0.8) 0%, 
			var(--neon-violet, #bf00ff) 100%
		);
		box-shadow: 0 0 15px rgba(191, 0, 255, 0.5);
	}

	.progress-fill.progress--gradient {
		background: linear-gradient(90deg, 
			var(--neon-cyan, #00f5ff) 0%, 
			var(--neon-violet, #bf00ff) 100%
		);
		box-shadow: 
			0 0 15px rgba(0, 245, 255, 0.4),
			0 0 30px rgba(191, 0, 255, 0.3);
	}

	.progress-fill.progress--rainbow {
		background: linear-gradient(90deg, 
			#ff3366 0%,
			#ffaa00 25%,
			#00ff88 50%,
			#00f5ff 75%,
			#bf00ff 100%
		);
		box-shadow: 0 0 20px rgba(0, 245, 255, 0.4);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Variants
	   ═══════════════════════════════════════════════════════════════════════════ */

	/* Striped */
	.progress-fill.striped {
		background-size: 30px 30px;
		background-image: linear-gradient(
			45deg,
			rgba(255, 255, 255, 0.15) 25%,
			transparent 25%,
			transparent 50%,
			rgba(255, 255, 255, 0.15) 50%,
			rgba(255, 255, 255, 0.15) 75%,
			transparent 75%,
			transparent
		);
	}

	.progress-fill.striped.animated {
		animation: stripeMove 1s linear infinite;
	}

	@keyframes stripeMove {
		from { background-position: 0 0; }
		to { background-position: 30px 0; }
	}

	/* Glow variant */
	.progress-fill.glow {
		position: relative;
	}

	.glow-effect {
		position: absolute;
		inset: -4px;
		background: inherit;
		filter: blur(8px);
		opacity: 0.6;
		z-index: -1;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Indeterminate
	   ═══════════════════════════════════════════════════════════════════════════ */

	.progress-fill.indeterminate {
		width: 30% !important;
		animation: indeterminate 1.5s ease-in-out infinite;
	}

	@keyframes indeterminate {
		0% { 
			transform: translateX(-100%);
		}
		100% { 
			transform: translateX(400%);
		}
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Shine Effect
	   ═══════════════════════════════════════════════════════════════════════════ */

	.shine {
		position: absolute;
		top: 0;
		left: -100%;
		width: 60%;
		height: 100%;
		background: linear-gradient(
			90deg,
			transparent 0%,
			rgba(255, 255, 255, 0.4) 50%,
			transparent 100%
		);
		animation: shine 2.5s ease-in-out infinite;
	}

	@keyframes shine {
		0% { left: -60%; }
		100% { left: 160%; }
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Racing Light
	   ═══════════════════════════════════════════════════════════════════════════ */

	.racing-light {
		position: absolute;
		top: 50%;
		width: 4px;
		height: 150%;
		transform: translateY(-50%);
		border-radius: var(--radius-full);
		opacity: 0.8;
		animation: racingPulse 1s ease-in-out infinite;
		pointer-events: none;
	}

	.racing-light.progress--cyan { background: var(--neon-cyan, #00f5ff); box-shadow: 0 0 10px var(--neon-cyan, #00f5ff); }
	.racing-light.progress--green { background: var(--neon-green, #00ff88); box-shadow: 0 0 10px var(--neon-green, #00ff88); }
	.racing-light.progress--electric { background: #00ffaa; box-shadow: 0 0 10px #00ffaa; }
	.racing-light.progress--red { background: var(--neon-red, #ff3366); box-shadow: 0 0 10px var(--neon-red, #ff3366); }
	.racing-light.progress--yellow { background: var(--neon-yellow, #ffaa00); box-shadow: 0 0 10px var(--neon-yellow, #ffaa00); }
	.racing-light.progress--violet { background: var(--neon-violet, #bf00ff); box-shadow: 0 0 10px var(--neon-violet, #bf00ff); }
	.racing-light.progress--gradient { background: var(--neon-violet, #bf00ff); box-shadow: 0 0 10px var(--neon-violet, #bf00ff); }
	.racing-light.progress--rainbow { background: white; box-shadow: 0 0 10px white; }

	@keyframes racingPulse {
		0%, 100% { opacity: 0.6; transform: translateY(-50%) scaleY(1); }
		50% { opacity: 1; transform: translateY(-50%) scaleY(1.2); }
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Segmented Variant
	   ═══════════════════════════════════════════════════════════════════════════ */

	.progress-segments {
		flex: 1;
		display: flex;
		gap: 3px;
	}

	.segment {
		flex: 1;
		background: var(--bg-tertiary, rgba(255, 255, 255, 0.05));
		border-radius: var(--radius-sm, 0.25rem);
		transition: all 0.3s ease;
	}

	.progress--xs .segment { height: 6px; }
	.progress--sm .segment { height: 10px; }
	.progress--md .segment { height: 14px; }
	.progress--lg .segment { height: 18px; }
	.progress--xl .segment { height: 24px; }

	.segment.filled {
		transform: scaleY(1.1);
	}

	.segment.filled.progress--cyan { background: var(--neon-cyan, #00f5ff); box-shadow: 0 0 10px rgba(0, 245, 255, 0.5); }
	.segment.filled.progress--green { background: var(--neon-green, #00ff88); box-shadow: 0 0 10px rgba(0, 255, 136, 0.5); }
	.segment.filled.progress--electric { background: #00ffaa; box-shadow: 0 0 10px rgba(0, 255, 170, 0.5); }
	.segment.filled.progress--red { background: var(--neon-red, #ff3366); box-shadow: 0 0 10px rgba(255, 51, 102, 0.5); }
	.segment.filled.progress--yellow { background: var(--neon-yellow, #ffaa00); box-shadow: 0 0 10px rgba(255, 170, 0, 0.5); }
	.segment.filled.progress--violet { background: var(--neon-violet, #bf00ff); box-shadow: 0 0 10px rgba(191, 0, 255, 0.5); }

	.segment.filled.progress--gradient {
		background: linear-gradient(135deg, var(--neon-cyan, #00f5ff), var(--neon-violet, #bf00ff));
	}

	.segment.animated.filled {
		animation: segmentPop 0.3s ease-out backwards;
	}

	@keyframes segmentPop {
		from {
			opacity: 0;
			transform: scaleY(0.5);
		}
		to {
			opacity: 1;
			transform: scaleY(1.1);
		}
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Labels
	   ═══════════════════════════════════════════════════════════════════════════ */

	.progress-label {
		font-size: var(--text-sm, 0.875rem);
		font-weight: 600;
		min-width: 3.5em;
		text-align: right;
		font-variant-numeric: tabular-nums;
		transition: color 0.3s ease;
	}

	.progress-label.progress--cyan { color: var(--neon-cyan, #00f5ff); }
	.progress-label.progress--green { color: var(--neon-green, #00ff88); }
	.progress-label.progress--electric { color: #00ffaa; }
	.progress-label.progress--red { color: var(--neon-red, #ff3366); }
	.progress-label.progress--yellow { color: var(--neon-yellow, #ffaa00); }
	.progress-label.progress--violet { color: var(--neon-violet, #bf00ff); }
	.progress-label.progress--gradient { color: var(--neon-cyan, #00f5ff); }
	.progress-label.progress--rainbow { color: var(--text-primary, #f1f5f9); }

	.label-inside {
		position: absolute;
		right: 8px;
		top: 50%;
		transform: translateY(-50%);
		font-size: var(--text-xs, 0.75rem);
		font-weight: 700;
		color: var(--bg-primary, #0a0e1a);
		text-shadow: 0 1px 2px rgba(0, 0, 0, 0.3);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Reduced Motion
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (prefers-reduced-motion: reduce) {
		.progress-fill,
		.segment {
			transition: none;
		}

		.shine,
		.progress-fill.striped.animated,
		.progress-fill.indeterminate,
		.racing-light,
		.segment.animated.filled {
			animation: none;
		}
	}
</style>