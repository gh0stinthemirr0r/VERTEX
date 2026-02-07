<script lang="ts">
	/**
	 * VERTEX Error Boundary
	 *
	 * Catches JavaScript errors in child components and displays
	 * a friendly error message with retry functionality.
	 */

	import { onMount } from 'svelte';
	import type { Snippet } from 'svelte';
	import { AlertTriangle, RefreshCw, Home, Copy, ChevronDown, ChevronUp } from 'lucide-svelte';
	import { goto } from '$app/navigation';
	import { logger } from '$lib/services/logger';

	interface Props {
		children: Snippet;
		fallback?: Snippet<[{ error: Error; reset: () => void }]>;
	}

	let { children, fallback }: Props = $props();

	let error = $state<Error | null>(null);
	let showDetails = $state(false);
	let copied = $state(false);

	function handleError(e: ErrorEvent | PromiseRejectionEvent) {
		const err = 'reason' in e ? e.reason : e.error;
		if (err instanceof Error) {
			error = err;
			logger.error('Uncaught error in ErrorBoundary', err, 'ErrorBoundary');
		}
	}

	function reset() {
		error = null;
	}

	function goHome() {
		error = null;
		goto('/');
	}

	async function copyError() {
		if (!error) return;

		const errorText = `Error: ${error.message}\n\nStack:\n${error.stack || 'No stack trace available'}`;
		try {
			await navigator.clipboard.writeText(errorText);
			copied = true;
			setTimeout(() => (copied = false), 2000);
		} catch (e) {
			logger.error('Failed to copy error to clipboard', e, 'ErrorBoundary');
		}
	}

	onMount(() => {
		window.addEventListener('error', handleError);
		window.addEventListener('unhandledrejection', handleError);

		return () => {
			window.removeEventListener('error', handleError);
			window.removeEventListener('unhandledrejection', handleError);
		};
	});
</script>

{#if error}
	{#if fallback}
		{@render fallback({ error, reset })}
	{:else}
		<div class="error-boundary">
			<div class="error-card">
				<div class="error-icon">
					<AlertTriangle size={48} />
				</div>

				<h2 class="error-title">Something went wrong</h2>
				<p class="error-message">{error.message}</p>

				<div class="error-actions">
					<button class="action-btn primary" onclick={reset}>
						<RefreshCw size={16} />
						Try Again
					</button>
					<button class="action-btn secondary" onclick={goHome}>
						<Home size={16} />
						Go Home
					</button>
				</div>

				<div class="error-details-section">
					<button
						class="details-toggle"
						onclick={() => (showDetails = !showDetails)}
					>
						{#if showDetails}
							<ChevronUp size={16} />
							Hide Details
						{:else}
							<ChevronDown size={16} />
							Show Details
						{/if}
					</button>

					{#if showDetails}
						<div class="error-details">
							<div class="details-header">
								<span class="details-label">Stack Trace</span>
								<button class="copy-btn" onclick={copyError}>
									<Copy size={14} />
									{copied ? 'Copied!' : 'Copy'}
								</button>
							</div>
							<pre class="stack-trace">{error.stack || 'No stack trace available'}</pre>
						</div>
					{/if}
				</div>
			</div>
		</div>
	{/if}
{:else}
	{@render children()}
{/if}

<style>
	.error-boundary {
		display: flex;
		align-items: center;
		justify-content: center;
		min-height: 400px;
		padding: 40px;
	}

	.error-card {
		display: flex;
		flex-direction: column;
		align-items: center;
		max-width: 500px;
		padding: 40px;
		background: rgba(15, 20, 35, 0.95);
		border: 1px solid rgba(255, 51, 102, 0.3);
		border-radius: 16px;
		text-align: center;
		box-shadow:
			0 20px 60px rgba(0, 0, 0, 0.4),
			0 0 40px rgba(255, 51, 102, 0.1);
	}

	.error-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 80px;
		height: 80px;
		background: rgba(255, 51, 102, 0.15);
		border: 2px solid rgba(255, 51, 102, 0.3);
		border-radius: 50%;
		color: #ff3366;
		margin-bottom: 24px;
	}

	.error-title {
		font-size: 24px;
		font-weight: 700;
		color: var(--text-primary, #fff);
		margin: 0 0 12px 0;
	}

	.error-message {
		font-size: 14px;
		color: var(--text-secondary, rgba(255, 255, 255, 0.7));
		margin: 0 0 24px 0;
		line-height: 1.5;
	}

	.error-actions {
		display: flex;
		gap: 12px;
		margin-bottom: 24px;
	}

	.action-btn {
		display: flex;
		align-items: center;
		gap: 8px;
		padding: 10px 20px;
		border-radius: 8px;
		font-size: 14px;
		font-weight: 500;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.action-btn.primary {
		background: rgba(0, 245, 255, 0.15);
		border: 1px solid rgba(0, 245, 255, 0.4);
		color: var(--neon-cyan, #00f5ff);
	}

	.action-btn.primary:hover {
		background: rgba(0, 245, 255, 0.25);
		box-shadow: 0 0 20px rgba(0, 245, 255, 0.2);
	}

	.action-btn.secondary {
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.15);
		color: var(--text-secondary, rgba(255, 255, 255, 0.7));
	}

	.action-btn.secondary:hover {
		background: rgba(255, 255, 255, 0.1);
		border-color: rgba(255, 255, 255, 0.25);
	}

	.error-details-section {
		width: 100%;
	}

	.details-toggle {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 6px;
		width: 100%;
		padding: 10px;
		background: transparent;
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 8px;
		color: var(--text-tertiary, rgba(255, 255, 255, 0.5));
		font-size: 13px;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.details-toggle:hover {
		background: rgba(255, 255, 255, 0.05);
		color: var(--text-secondary, rgba(255, 255, 255, 0.7));
	}

	.error-details {
		margin-top: 16px;
		padding: 16px;
		background: rgba(0, 0, 0, 0.3);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 8px;
		text-align: left;
	}

	.details-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		margin-bottom: 12px;
	}

	.details-label {
		font-size: 12px;
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.05em;
		color: var(--text-tertiary, rgba(255, 255, 255, 0.5));
	}

	.copy-btn {
		display: flex;
		align-items: center;
		gap: 4px;
		padding: 4px 8px;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 4px;
		color: var(--text-tertiary, rgba(255, 255, 255, 0.5));
		font-size: 11px;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.copy-btn:hover {
		background: rgba(255, 255, 255, 0.1);
		color: var(--text-secondary, rgba(255, 255, 255, 0.7));
	}

	.stack-trace {
		margin: 0;
		padding: 12px;
		background: rgba(0, 0, 0, 0.3);
		border-radius: 6px;
		font-family: 'JetBrains Mono', monospace;
		font-size: 11px;
		color: var(--text-tertiary, rgba(255, 255, 255, 0.5));
		white-space: pre-wrap;
		word-break: break-all;
		max-height: 200px;
		overflow-y: auto;
	}
</style>
