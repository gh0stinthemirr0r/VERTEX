<script lang="ts">
	/**
	 * VERTEX Toast Container
	 *
	 * Renders toast notifications with animations and styling.
	 * Place this component once in your root layout.
	 */

	import { fly, fade } from 'svelte/transition';
	import { flip } from 'svelte/animate';
	import { toasts, type Toast } from '$lib/stores/toasts';
	import { CheckCircle, XCircle, AlertTriangle, Info, X } from 'lucide-svelte';

	const icons = {
		success: CheckCircle,
		error: XCircle,
		warning: AlertTriangle,
		info: Info
	};

	const colors = {
		success: { bg: 'rgba(0, 255, 170, 0.15)', border: 'rgba(0, 255, 170, 0.4)', icon: '#00ffaa' },
		error: { bg: 'rgba(255, 51, 102, 0.15)', border: 'rgba(255, 51, 102, 0.4)', icon: '#ff3366' },
		warning: { bg: 'rgba(255, 170, 0, 0.15)', border: 'rgba(255, 170, 0, 0.4)', icon: '#ffaa00' },
		info: { bg: 'rgba(0, 245, 255, 0.15)', border: 'rgba(0, 245, 255, 0.4)', icon: '#00f5ff' }
	};

	function handleDismiss(id: string) {
		toasts.dismiss(id);
	}

	function handleAction(toast: Toast) {
		toast.action?.onClick();
		toasts.dismiss(toast.id);
	}
</script>

<div class="toast-container" aria-live="polite" aria-label="Notifications">
	{#each $toasts as toast (toast.id)}
		<div
			class="toast"
			style="--toast-bg: {colors[toast.type].bg}; --toast-border: {colors[toast.type].border}; --toast-icon: {colors[toast.type].icon}"
			role="alert"
			in:fly={{ x: 300, duration: 300 }}
			out:fade={{ duration: 200 }}
			animate:flip={{ duration: 300 }}
		>
			<div class="toast-icon">
				<svelte:component this={icons[toast.type]} size={20} />
			</div>

			<div class="toast-content">
				<div class="toast-title">{toast.title}</div>
				{#if toast.message}
					<div class="toast-message">{toast.message}</div>
				{/if}
				{#if toast.action}
					<button class="toast-action" onclick={() => handleAction(toast)}>
						{toast.action.label}
					</button>
				{/if}
			</div>

			{#if toast.dismissible}
				<button
					class="toast-close"
					onclick={() => handleDismiss(toast.id)}
					aria-label="Dismiss notification"
				>
					<X size={16} />
				</button>
			{/if}

			{#if toast.duration && toast.duration > 0}
				<div
					class="toast-progress"
					style="animation-duration: {toast.duration}ms"
				></div>
			{/if}
		</div>
	{/each}
</div>

<style>
	.toast-container {
		position: fixed;
		top: 80px;
		right: 20px;
		z-index: 10000;
		display: flex;
		flex-direction: column;
		gap: 12px;
		max-width: 400px;
		pointer-events: none;
	}

	.toast {
		position: relative;
		display: flex;
		align-items: flex-start;
		gap: 12px;
		padding: 14px 16px;
		background: var(--toast-bg);
		backdrop-filter: blur(20px);
		border: 1px solid var(--toast-border);
		border-radius: 12px;
		box-shadow:
			0 4px 20px rgba(0, 0, 0, 0.3),
			0 0 40px var(--toast-bg);
		pointer-events: auto;
		overflow: hidden;
	}

	.toast-icon {
		flex-shrink: 0;
		color: var(--toast-icon);
		filter: drop-shadow(0 0 6px var(--toast-icon));
	}

	.toast-content {
		flex: 1;
		min-width: 0;
	}

	.toast-title {
		font-size: 14px;
		font-weight: 600;
		color: var(--text-primary, #fff);
		line-height: 1.4;
	}

	.toast-message {
		font-size: 13px;
		color: var(--text-secondary, rgba(255, 255, 255, 0.7));
		margin-top: 4px;
		line-height: 1.4;
	}

	.toast-action {
		margin-top: 8px;
		padding: 4px 10px;
		background: rgba(255, 255, 255, 0.1);
		border: 1px solid rgba(255, 255, 255, 0.2);
		border-radius: 6px;
		color: var(--toast-icon);
		font-size: 12px;
		font-weight: 500;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.toast-action:hover {
		background: rgba(255, 255, 255, 0.15);
		border-color: var(--toast-icon);
	}

	.toast-close {
		flex-shrink: 0;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		background: transparent;
		border: none;
		border-radius: 6px;
		color: var(--text-tertiary, rgba(255, 255, 255, 0.5));
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.toast-close:hover {
		background: rgba(255, 255, 255, 0.1);
		color: var(--text-primary, #fff);
	}

	.toast-progress {
		position: absolute;
		bottom: 0;
		left: 0;
		height: 3px;
		background: var(--toast-icon);
		animation: progress linear forwards;
		opacity: 0.6;
	}

	@keyframes progress {
		from {
			width: 100%;
		}
		to {
			width: 0%;
		}
	}

	/* Responsive */
	@media (max-width: 480px) {
		.toast-container {
			left: 12px;
			right: 12px;
			max-width: none;
		}
	}
</style>
