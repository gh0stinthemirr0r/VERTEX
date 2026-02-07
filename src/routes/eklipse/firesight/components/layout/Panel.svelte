<script lang="ts">
	import type { Snippet, Component } from 'svelte';

	// Props
	interface Props {
		title?: string;
		subtitle?: string;
		icon?: Component;
		collapsible?: boolean;
		collapsed?: boolean;
		headerAction?: Snippet;
		footer?: Snippet;
		children: Snippet;
		variant?: 'default' | 'outlined' | 'filled';
		padding?: 'none' | 'sm' | 'md' | 'lg';
	}

	let {
		title,
		subtitle,
		icon,
		collapsible = false,
		collapsed = $bindable(false),
		headerAction,
		footer,
		children,
		variant = 'default',
		padding = 'md'
	}: Props = $props();

	function toggleCollapsed() {
		if (collapsible) {
			collapsed = !collapsed;
		}
	}
</script>

<div class="panel {variant}" class:collapsed>
	{#if title || headerAction}
		<div class="panel-header" class:clickable={collapsible} onclick={toggleCollapsed}>
			<div class="header-content">
				{#if icon}
					<div class="header-icon">
						<svelte:component this={icon} size={18} />
					</div>
				{/if}
				<div class="header-text">
					{#if title}
						<h3 class="panel-title">{title}</h3>
					{/if}
					{#if subtitle}
						<span class="panel-subtitle">{subtitle}</span>
					{/if}
				</div>
			</div>

			<div class="header-actions">
				{#if headerAction}
					{@render headerAction()}
				{/if}
				{#if collapsible}
					<button class="collapse-btn" class:collapsed>
						<svg width="16" height="16" viewBox="0 0 16 16" fill="none">
							<path d="M4 6L8 10L12 6" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>
						</svg>
					</button>
				{/if}
			</div>
		</div>
	{/if}

	{#if !collapsed}
		<div class="panel-body padding-{padding}">
			{@render children()}
		</div>

		{#if footer}
			<div class="panel-footer">
				{@render footer()}
			</div>
		{/if}
	{/if}
</div>

<style>
	.panel {
		background: rgba(15, 23, 42, 0.4);
		border: 1px solid rgba(100, 116, 139, 0.2);
		border-radius: 12px;
		overflow: hidden;
	}

	.panel.outlined {
		background: transparent;
	}

	.panel.filled {
		background: rgba(15, 23, 42, 0.6);
	}

	.panel-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.75rem 1rem;
		background: rgba(0, 0, 0, 0.1);
		border-bottom: 1px solid rgba(100, 116, 139, 0.1);
	}

	.panel-header.clickable {
		cursor: pointer;
		user-select: none;
	}

	.panel-header.clickable:hover {
		background: rgba(0, 0, 0, 0.15);
	}

	.header-content {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	.header-icon {
		color: #00f0ff;
	}

	.header-text {
		display: flex;
		flex-direction: column;
		gap: 0.125rem;
	}

	.panel-title {
		margin: 0;
		font-size: 0.875rem;
		font-weight: 600;
		color: #fff;
	}

	.panel-subtitle {
		font-size: 0.6875rem;
		color: rgba(255, 255, 255, 0.5);
	}

	.header-actions {
		display: flex;
		align-items: center;
		gap: 0.5rem;
	}

	.collapse-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		background: none;
		border: none;
		color: rgba(255, 255, 255, 0.4);
		cursor: pointer;
		border-radius: 4px;
		transition: all 0.2s ease;
	}

	.collapse-btn:hover {
		color: #fff;
		background: rgba(255, 255, 255, 0.1);
	}

	.collapse-btn.collapsed svg {
		transform: rotate(-90deg);
	}

	.collapse-btn svg {
		transition: transform 0.2s ease;
	}

	.panel-body {
		overflow: auto;
	}

	.panel-body.padding-none {
		padding: 0;
	}

	.panel-body.padding-sm {
		padding: 0.75rem;
	}

	.panel-body.padding-md {
		padding: 1rem;
	}

	.panel-body.padding-lg {
		padding: 1.5rem;
	}

	.panel-footer {
		padding: 0.75rem 1rem;
		background: rgba(0, 0, 0, 0.05);
		border-top: 1px solid rgba(100, 116, 139, 0.1);
	}

	.panel.collapsed .panel-header {
		border-bottom: none;
	}
</style>
