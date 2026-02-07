<script lang="ts">
	/**
	 * VERTEX Confirmation Dialog
	 *
	 * Reusable confirmation dialog for dangerous actions.
	 */

	import { fade, scale } from 'svelte/transition';
	import { AlertTriangle, Info, CheckCircle, XCircle } from 'lucide-svelte';

	type DialogVariant = 'danger' | 'warning' | 'info' | 'success';

	interface Props {
		open?: boolean;
		title: string;
		message: string;
		confirmText?: string;
		cancelText?: string;
		variant?: DialogVariant;
		onConfirm: () => void | Promise<void>;
		onCancel?: () => void;
	}

	let {
		open = $bindable(false),
		title,
		message,
		confirmText = 'Confirm',
		cancelText = 'Cancel',
		variant = 'warning',
		onConfirm,
		onCancel
	}: Props = $props();

	let isLoading = $state(false);

	const icons = {
		danger: XCircle,
		warning: AlertTriangle,
		info: Info,
		success: CheckCircle
	};

	const colors = {
		danger: {
			icon: '#ff3366',
			bg: 'rgba(255, 51, 102, 0.15)',
			border: 'rgba(255, 51, 102, 0.4)',
			btnBg: 'rgba(255, 51, 102, 0.2)',
			btnBorder: 'rgba(255, 51, 102, 0.5)',
			btnHover: 'rgba(255, 51, 102, 0.3)'
		},
		warning: {
			icon: '#ffaa00',
			bg: 'rgba(255, 170, 0, 0.15)',
			border: 'rgba(255, 170, 0, 0.4)',
			btnBg: 'rgba(255, 170, 0, 0.2)',
			btnBorder: 'rgba(255, 170, 0, 0.5)',
			btnHover: 'rgba(255, 170, 0, 0.3)'
		},
		info: {
			icon: '#00f5ff',
			bg: 'rgba(0, 245, 255, 0.15)',
			border: 'rgba(0, 245, 255, 0.4)',
			btnBg: 'rgba(0, 245, 255, 0.2)',
			btnBorder: 'rgba(0, 245, 255, 0.5)',
			btnHover: 'rgba(0, 245, 255, 0.3)'
		},
		success: {
			icon: '#00ffaa',
			bg: 'rgba(0, 255, 170, 0.15)',
			border: 'rgba(0, 255, 170, 0.4)',
			btnBg: 'rgba(0, 255, 170, 0.2)',
			btnBorder: 'rgba(0, 255, 170, 0.5)',
			btnHover: 'rgba(0, 255, 170, 0.3)'
		}
	};

	async function handleConfirm() {
		isLoading = true;
		try {
			await onConfirm();
			open = false;
		} finally {
			isLoading = false;
		}
	}

	function handleCancel() {
		onCancel?.();
		open = false;
	}

	function handleKeydown(e: KeyboardEvent) {
		if (e.key === 'Escape') {
			handleCancel();
		} else if (e.key === 'Enter' && !isLoading) {
			handleConfirm();
		}
	}

	$effect(() => {
		if (open) {
			window.addEventListener('keydown', handleKeydown);
			return () => window.removeEventListener('keydown', handleKeydown);
		}
	});

	const color = $derived(colors[variant]);
	const Icon = $derived(icons[variant]);
</script>

{#if open}
	<div
		class="dialog-backdrop"
		onclick={handleCancel}
		onkeydown={() => {}}
		role="button"
		tabindex="-1"
		transition:fade={{ duration: 200 }}
	>
		<div
			class="dialog"
			onclick={(e) => e.stopPropagation()}
			onkeydown={() => {}}
			role="alertdialog"
			aria-modal="true"
			aria-labelledby="dialog-title"
			aria-describedby="dialog-message"
			style="--dialog-border: {color.border}"
			transition:scale={{ duration: 200, start: 0.95 }}
		>
			<div class="dialog-icon" style="--icon-color: {color.icon}; --icon-bg: {color.bg}">
				<svelte:component this={Icon} size={28} />
			</div>

			<h2 id="dialog-title" class="dialog-title">{title}</h2>
			<p id="dialog-message" class="dialog-message">{message}</p>

			<div class="dialog-actions">
				<button
					class="dialog-btn cancel"
					onclick={handleCancel}
					disabled={isLoading}
				>
					{cancelText}
				</button>
				<button
					class="dialog-btn confirm"
					onclick={handleConfirm}
					disabled={isLoading}
					style="
						--btn-bg: {color.btnBg};
						--btn-border: {color.btnBorder};
						--btn-hover: {color.btnHover};
						--btn-color: {color.icon};
					"
				>
					{#if isLoading}
						<span class="spinner"></span>
					{/if}
					{confirmText}
				</button>
			</div>
		</div>
	</div>
{/if}

<style>
	.dialog-backdrop {
		position: fixed;
		inset: 0;
		background: rgba(0, 0, 0, 0.7);
		backdrop-filter: blur(4px);
		display: flex;
		align-items: center;
		justify-content: center;
		z-index: 10002;
	}

	.dialog {
		display: flex;
		flex-direction: column;
		align-items: center;
		width: 100%;
		max-width: 400px;
		padding: 32px;
		background: rgba(15, 20, 35, 0.95);
		border: 1px solid var(--dialog-border);
		border-radius: 16px;
		text-align: center;
		box-shadow:
			0 20px 60px rgba(0, 0, 0, 0.5),
			0 0 60px rgba(0, 0, 0, 0.2);
	}

	.dialog-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 64px;
		height: 64px;
		background: var(--icon-bg);
		border-radius: 50%;
		color: var(--icon-color);
		margin-bottom: 20px;
	}

	.dialog-title {
		font-size: 18px;
		font-weight: 600;
		color: var(--text-primary, #fff);
		margin: 0 0 12px 0;
	}

	.dialog-message {
		font-size: 14px;
		color: var(--text-secondary, rgba(255, 255, 255, 0.7));
		margin: 0 0 24px 0;
		line-height: 1.5;
	}

	.dialog-actions {
		display: flex;
		gap: 12px;
		width: 100%;
	}

	.dialog-btn {
		flex: 1;
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 8px;
		padding: 12px 20px;
		border-radius: 8px;
		font-size: 14px;
		font-weight: 500;
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.dialog-btn:disabled {
		opacity: 0.6;
		cursor: not-allowed;
	}

	.dialog-btn.cancel {
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.15);
		color: var(--text-secondary, rgba(255, 255, 255, 0.7));
	}

	.dialog-btn.cancel:hover:not(:disabled) {
		background: rgba(255, 255, 255, 0.1);
		border-color: rgba(255, 255, 255, 0.25);
	}

	.dialog-btn.confirm {
		background: var(--btn-bg);
		border: 1px solid var(--btn-border);
		color: var(--btn-color);
	}

	.dialog-btn.confirm:hover:not(:disabled) {
		background: var(--btn-hover);
		box-shadow: 0 0 20px var(--btn-bg);
	}

	.spinner {
		width: 14px;
		height: 14px;
		border: 2px solid transparent;
		border-top-color: currentColor;
		border-radius: 50%;
		animation: spin 0.8s linear infinite;
	}

	@keyframes spin {
		to {
			transform: rotate(360deg);
		}
	}
</style>
