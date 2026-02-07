<script lang="ts">
	import type { Snippet } from 'svelte';

	interface Props {
		variant?: 'primary' | 'secondary' | 'danger' | 'success' | 'ghost' | 'glass';
		size?: 'xs' | 'sm' | 'md' | 'lg' | 'xl';
		disabled?: boolean;
		loading?: boolean;
		fullWidth?: boolean;
		rounded?: boolean;
		iconOnly?: boolean;
		href?: string;
		type?: 'button' | 'submit' | 'reset';
		onclick?: (e: MouseEvent) => void;
		children: Snippet;
		/** Accessible label for icon-only buttons */
		ariaLabel?: string;
		/** ID of element that describes this button */
		ariaDescribedby?: string;
	}

	let {
		variant = 'primary',
		size = 'md',
		disabled = false,
		loading = false,
		fullWidth = false,
		rounded = false,
		iconOnly = false,
		href,
		type = 'button',
		onclick,
		children,
		ariaLabel,
		ariaDescribedby
	}: Props = $props();

	let buttonEl: HTMLButtonElement | HTMLAnchorElement;
	let ripples = $state<Array<{ id: number; x: number; y: number }>>([]);
	let rippleId = 0;

	function createRipple(e: MouseEvent) {
		if (disabled || loading) return;

		const rect = buttonEl.getBoundingClientRect();
		const x = e.clientX - rect.left;
		const y = e.clientY - rect.top;
		
		const newRipple = { id: rippleId++, x, y };
		ripples = [...ripples, newRipple];
		
		setTimeout(() => {
			ripples = ripples.filter(r => r.id !== newRipple.id);
		}, 600);
	}

	function handleClick(e: MouseEvent) {
		createRipple(e);
		onclick?.(e);
	}

	const baseClass = 'neon-btn';
</script>

{#if href && !disabled}
	<a
		bind:this={buttonEl}
		{href}
		class="{baseClass} {baseClass}--{variant} {baseClass}--{size}"
		class:full-width={fullWidth}
		class:rounded
		class:icon-only={iconOnly}
		class:disabled
		class:loading
		onclick={handleClick}
		role="button"
		aria-label={ariaLabel}
		aria-describedby={ariaDescribedby}
		aria-busy={loading}
		aria-disabled={disabled}
	>
		<span class="btn-bg"></span>
		<span class="btn-glow"></span>
		
		{#each ripples as ripple (ripple.id)}
			<span 
				class="ripple" 
				style="left: {ripple.x}px; top: {ripple.y}px;"
			></span>
		{/each}
		
		{#if loading}
			<span class="spinner"></span>
		{/if}
		
		<span class="btn-content" class:loading>
			{@render children()}
		</span>
	</a>
{:else}
	<button
		bind:this={buttonEl}
		{type}
		class="{baseClass} {baseClass}--{variant} {baseClass}--{size}"
		class:full-width={fullWidth}
		class:rounded
		class:icon-only={iconOnly}
		class:loading
		disabled={disabled || loading}
		onclick={handleClick}
		aria-label={ariaLabel}
		aria-describedby={ariaDescribedby}
		aria-busy={loading}
	>
		<span class="btn-bg"></span>
		<span class="btn-glow"></span>
		
		{#each ripples as ripple (ripple.id)}
			<span 
				class="ripple" 
				style="left: {ripple.x}px; top: {ripple.y}px;"
			></span>
		{/each}
		
		{#if loading}
			<span class="spinner"></span>
		{/if}
		
		<span class="btn-content" class:loading>
			{@render children()}
		</span>
	</button>
{/if}

<style>
	/* ═══════════════════════════════════════════════════════════════════════════
	   Base Button
	   ═══════════════════════════════════════════════════════════════════════════ */

	.neon-btn {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: var(--space-2, 0.5rem);
		font-family: var(--font-sans, system-ui, sans-serif);
		font-weight: 600;
		text-decoration: none;
		border-radius: var(--radius-lg, 0.5rem);
		cursor: pointer;
		overflow: hidden;
		isolation: isolate;
		transition: all 0.3s var(--ease-luxury, cubic-bezier(0.19, 1, 0.22, 1));
		-webkit-tap-highlight-color: transparent;
		user-select: none;
	}

	.neon-btn:focus-visible {
		outline: 2px solid var(--neon-cyan, #00f5ff);
		outline-offset: 2px;
	}

	.neon-btn:disabled,
	.neon-btn.disabled {
		opacity: 0.5;
		cursor: not-allowed;
		pointer-events: none;
	}

	/* Full width */
	.neon-btn.full-width {
		width: 100%;
	}

	/* Rounded pill */
	.neon-btn.rounded {
		border-radius: var(--radius-full, 9999px);
	}

	/* Icon only */
	.neon-btn.icon-only {
		aspect-ratio: 1;
		padding: 0 !important;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Sizes
	   ═══════════════════════════════════════════════════════════════════════════ */

	.neon-btn--xs {
		padding: var(--space-1, 0.25rem) var(--space-2, 0.5rem);
		font-size: var(--text-xs, 0.75rem);
		gap: var(--space-1, 0.25rem);
	}
	.neon-btn--xs.icon-only { width: 28px; height: 28px; }

	.neon-btn--sm {
		padding: var(--space-2, 0.5rem) var(--space-3, 0.75rem);
		font-size: var(--text-sm, 0.875rem);
	}
	.neon-btn--sm.icon-only { width: 36px; height: 36px; }

	.neon-btn--md {
		padding: var(--space-3, 0.75rem) var(--space-5, 1.25rem);
		font-size: var(--text-base, 1rem);
	}
	.neon-btn--md.icon-only { width: 44px; height: 44px; }

	.neon-btn--lg {
		padding: var(--space-4, 1rem) var(--space-6, 1.5rem);
		font-size: var(--text-lg, 1.125rem);
	}
	.neon-btn--lg.icon-only { width: 52px; height: 52px; }

	.neon-btn--xl {
		padding: var(--space-5, 1.25rem) var(--space-8, 2rem);
		font-size: var(--text-xl, 1.25rem);
	}
	.neon-btn--xl.icon-only { width: 60px; height: 60px; }

	/* ═══════════════════════════════════════════════════════════════════════════
	   Variants
	   ═══════════════════════════════════════════════════════════════════════════ */

	/* Primary - Gradient fill */
	.neon-btn--primary {
		background: linear-gradient(135deg, var(--neon-cyan, #00f5ff) 0%, var(--neon-violet, #bf00ff) 100%);
		color: var(--bg-primary, #0a0e1a);
		border: none;
		box-shadow: 
			0 2px 8px rgba(0, 245, 255, 0.3),
			0 4px 20px rgba(191, 0, 255, 0.2);
	}

	.neon-btn--primary .btn-bg {
		display: none;
	}

	.neon-btn--primary:hover:not(:disabled) {
		transform: translateY(-2px);
		box-shadow: 
			0 4px 15px rgba(0, 245, 255, 0.4),
			0 8px 30px rgba(191, 0, 255, 0.3),
			0 0 40px rgba(0, 245, 255, 0.2);
	}

	.neon-btn--primary:active:not(:disabled) {
		transform: translateY(0);
	}

	/* Secondary - Outlined */
	.neon-btn--secondary {
		background: transparent;
		color: var(--neon-cyan, #00f5ff);
		border: 1px solid var(--neon-cyan, #00f5ff);
	}

	.neon-btn--secondary .btn-bg {
		background: var(--neon-cyan, #00f5ff);
		opacity: 0;
	}

	.neon-btn--secondary:hover:not(:disabled) {
		border-color: var(--neon-cyan, #00f5ff);
		box-shadow: 
			0 0 20px rgba(0, 245, 255, 0.3),
			inset 0 0 20px rgba(0, 245, 255, 0.05);
	}

	.neon-btn--secondary:hover:not(:disabled) .btn-bg {
		opacity: 0.1;
	}

	/* Danger - Red themed */
	.neon-btn--danger {
		background: transparent;
		color: var(--neon-red, #ff3366);
		border: 1px solid var(--neon-red, #ff3366);
	}

	.neon-btn--danger .btn-bg {
		background: var(--neon-red, #ff3366);
		opacity: 0;
	}

	.neon-btn--danger:hover:not(:disabled) {
		box-shadow: 
			0 0 20px rgba(255, 51, 102, 0.3),
			inset 0 0 20px rgba(255, 51, 102, 0.05);
	}

	.neon-btn--danger:hover:not(:disabled) .btn-bg {
		opacity: 0.15;
	}

	/* Success - Green themed */
	.neon-btn--success {
		background: transparent;
		color: #00ffaa;
		border: 1px solid #00ffaa;
	}

	.neon-btn--success .btn-bg {
		background: #00ffaa;
		opacity: 0;
	}

	.neon-btn--success:hover:not(:disabled) {
		box-shadow: 
			0 0 20px rgba(0, 255, 170, 0.3),
			inset 0 0 20px rgba(0, 255, 170, 0.05);
	}

	.neon-btn--success:hover:not(:disabled) .btn-bg {
		opacity: 0.1;
	}

	/* Ghost - Minimal */
	.neon-btn--ghost {
		background: transparent;
		color: var(--text-secondary, #94a3b8);
		border: none;
	}

	.neon-btn--ghost .btn-bg {
		background: var(--neon-cyan, #00f5ff);
		opacity: 0;
	}

	.neon-btn--ghost:hover:not(:disabled) {
		color: var(--neon-cyan, #00f5ff);
	}

	.neon-btn--ghost:hover:not(:disabled) .btn-bg {
		opacity: 0.08;
	}

	/* Glass - Glassmorphism */
	.neon-btn--glass {
		background: rgba(255, 255, 255, 0.03);
		color: var(--text-primary, #f1f5f9);
		border: 1px solid rgba(255, 255, 255, 0.1);
		backdrop-filter: blur(10px);
		-webkit-backdrop-filter: blur(10px);
	}

	.neon-btn--glass .btn-bg {
		background: linear-gradient(135deg, 
			rgba(0, 245, 255, 0.1) 0%, 
			rgba(191, 0, 255, 0.1) 100%
		);
		opacity: 0;
	}

	.neon-btn--glass:hover:not(:disabled) {
		border-color: rgba(0, 245, 255, 0.3);
		box-shadow: 0 0 30px rgba(0, 245, 255, 0.15);
	}

	.neon-btn--glass:hover:not(:disabled) .btn-bg {
		opacity: 1;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Internal Elements
	   ═══════════════════════════════════════════════════════════════════════════ */

	.btn-bg {
		position: absolute;
		inset: 0;
		transition: opacity 0.3s ease;
		z-index: 0;
	}

	.btn-glow {
		position: absolute;
		inset: -50%;
		background: radial-gradient(circle, currentColor 0%, transparent 70%);
		opacity: 0;
		transition: opacity 0.3s ease;
		z-index: 0;
		pointer-events: none;
	}

	.neon-btn:hover .btn-glow {
		opacity: 0.05;
	}

	.btn-content {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: inherit;
		z-index: 1;
		transition: opacity 0.2s ease;
	}

	.btn-content.loading {
		opacity: 0.7;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Ripple Effect
	   ═══════════════════════════════════════════════════════════════════════════ */

	.ripple {
		position: absolute;
		width: 20px;
		height: 20px;
		background: currentColor;
		border-radius: 50%;
		transform: translate(-50%, -50%) scale(0);
		opacity: 0.3;
		animation: rippleExpand 0.6s ease-out forwards;
		pointer-events: none;
		z-index: 0;
	}

	@keyframes rippleExpand {
		to {
			transform: translate(-50%, -50%) scale(20);
			opacity: 0;
		}
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Spinner
	   ═══════════════════════════════════════════════════════════════════════════ */

	.spinner {
		position: relative;
		width: 18px;
		height: 18px;
		z-index: 1;
	}

	.spinner::before {
		content: '';
		position: absolute;
		inset: 0;
		border: 2px solid transparent;
		border-top-color: currentColor;
		border-right-color: currentColor;
		border-radius: 50%;
		animation: spin 0.7s linear infinite;
	}

	@keyframes spin {
		to { transform: rotate(360deg); }
	}

	/* Loading state adjustments */
	.neon-btn.loading {
		pointer-events: none;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Reduced Motion
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (prefers-reduced-motion: reduce) {
		.neon-btn {
			transition: none;
		}

		.ripple {
			animation: none;
			display: none;
		}

		.spinner::before {
			animation: none;
		}
	}
</style>