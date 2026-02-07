<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { fade, fly } from 'svelte/transition';
	import {
		Maximize2, Minimize2, GripVertical, GripHorizontal,
		LayoutGrid, Columns, Rows, Square
	} from 'lucide-svelte';

	// Props
	interface Props {
		layout?: 'quad' | 'horizontal' | 'vertical' | 'focus';
		focusPanel?: 'dashboard' | 'charts' | 'console' | 'logs';
		resizable?: boolean;
		children?: import('svelte').Snippet;
		dashboardSlot?: import('svelte').Snippet;
		chartsSlot?: import('svelte').Snippet;
		consoleSlot?: import('svelte').Snippet;
		logsSlot?: import('svelte').Snippet;
		timelineSlot?: import('svelte').Snippet;
	}

	let {
		layout = 'quad',
		focusPanel = 'dashboard',
		resizable = true,
		dashboardSlot,
		chartsSlot,
		consoleSlot,
		logsSlot,
		timelineSlot
	}: Props = $props();

	// State
	let container: HTMLDivElement;
	let horizontalSplit = $state(50); // percentage
	let verticalSplitTop = $state(50);
	let verticalSplitBottom = $state(50);
	let isDragging = $state<'h' | 'vt' | 'vb' | null>(null);
	let fullscreenPanel = $state<string | null>(null);

	// Layout presets
	const layouts = [
		{ id: 'quad', label: 'Quad View', icon: LayoutGrid },
		{ id: 'horizontal', label: 'Horizontal Split', icon: Columns },
		{ id: 'vertical', label: 'Vertical Split', icon: Rows },
		{ id: 'focus', label: 'Focus Mode', icon: Square },
	] as const;

	// Handle resize drag
	function startDrag(type: 'h' | 'vt' | 'vb') {
		if (!resizable) return;
		isDragging = type;
		document.body.style.cursor = type === 'h' ? 'row-resize' : 'col-resize';
		document.body.style.userSelect = 'none';
	}

	function onMouseMove(e: MouseEvent) {
		if (!isDragging || !container) return;

		const rect = container.getBoundingClientRect();

		if (isDragging === 'h') {
			const percent = ((e.clientY - rect.top) / rect.height) * 100;
			horizontalSplit = Math.max(20, Math.min(80, percent));
		} else if (isDragging === 'vt') {
			const topHeight = (horizontalSplit / 100) * rect.height;
			const percent = ((e.clientX - rect.left) / rect.width) * 100;
			verticalSplitTop = Math.max(20, Math.min(80, percent));
		} else if (isDragging === 'vb') {
			const percent = ((e.clientX - rect.left) / rect.width) * 100;
			verticalSplitBottom = Math.max(20, Math.min(80, percent));
		}
	}

	function onMouseUp() {
		isDragging = null;
		document.body.style.cursor = '';
		document.body.style.userSelect = '';
	}

	function toggleFullscreen(panel: string) {
		fullscreenPanel = fullscreenPanel === panel ? null : panel;
	}

	onMount(() => {
		window.addEventListener('mousemove', onMouseMove);
		window.addEventListener('mouseup', onMouseUp);
	});

	onDestroy(() => {
		window.removeEventListener('mousemove', onMouseMove);
		window.removeEventListener('mouseup', onMouseUp);
	});

	// Computed styles for grid layout
	let gridStyle = $derived(() => {
		if (fullscreenPanel) {
			return 'grid-template-rows: 1fr auto; grid-template-columns: 1fr;';
		}

		switch (layout) {
			case 'horizontal':
				return `grid-template-rows: ${horizontalSplit}% ${100 - horizontalSplit}% auto; grid-template-columns: 1fr;`;
			case 'vertical':
				return `grid-template-rows: 1fr auto; grid-template-columns: ${verticalSplitTop}% ${100 - verticalSplitTop}%;`;
			case 'focus':
				return 'grid-template-rows: 1fr auto; grid-template-columns: 1fr;';
			case 'quad':
			default:
				return `
					grid-template-rows: ${horizontalSplit}% ${100 - horizontalSplit}% auto;
					grid-template-columns: ${verticalSplitTop}% ${100 - verticalSplitTop}%;
				`;
		}
	});
</script>

<div class="monitor-layout" bind:this={container} style={gridStyle()}>
	<!-- Dashboard Panel (Top-Left) -->
	{#if !fullscreenPanel || fullscreenPanel === 'dashboard'}
		<div
			class="panel panel-dashboard"
			class:fullscreen={fullscreenPanel === 'dashboard'}
			class:hidden={layout === 'focus' && focusPanel !== 'dashboard'}
			style={layout === 'quad' ? 'grid-area: 1 / 1 / 2 / 2;' : ''}
			transition:fade={{ duration: 150 }}
		>
			<div class="panel-header">
				<span class="panel-title">Health Dashboard</span>
				<button class="fullscreen-btn" onclick={() => toggleFullscreen('dashboard')}>
					{#if fullscreenPanel === 'dashboard'}
						<Minimize2 size={14} />
					{:else}
						<Maximize2 size={14} />
					{/if}
				</button>
			</div>
			<div class="panel-content">
				{#if dashboardSlot}
					{@render dashboardSlot()}
				{:else}
					<div class="panel-placeholder">Dashboard</div>
				{/if}
			</div>
		</div>
	{/if}

	<!-- Charts Panel (Top-Right) -->
	{#if !fullscreenPanel || fullscreenPanel === 'charts'}
		<div
			class="panel panel-charts"
			class:fullscreen={fullscreenPanel === 'charts'}
			class:hidden={layout === 'focus' && focusPanel !== 'charts'}
			style={layout === 'quad' ? 'grid-area: 1 / 2 / 2 / 3;' : ''}
			transition:fade={{ duration: 150 }}
		>
			<div class="panel-header">
				<span class="panel-title">Time-Series Charts</span>
				<button class="fullscreen-btn" onclick={() => toggleFullscreen('charts')}>
					{#if fullscreenPanel === 'charts'}
						<Minimize2 size={14} />
					{:else}
						<Maximize2 size={14} />
					{/if}
				</button>
			</div>
			<div class="panel-content">
				{#if chartsSlot}
					{@render chartsSlot()}
				{:else}
					<div class="panel-placeholder">Charts</div>
				{/if}
			</div>
		</div>
	{/if}

	<!-- Horizontal Resize Handle -->
	{#if layout === 'quad' && !fullscreenPanel && resizable}
		<div
			class="resize-handle resize-horizontal"
			class:active={isDragging === 'h'}
			onmousedown={() => startDrag('h')}
			style="grid-area: 1 / 1 / 2 / 3; align-self: end;"
		>
			<GripHorizontal size={14} />
		</div>
	{/if}

	<!-- Console Panel (Bottom-Left) -->
	{#if !fullscreenPanel || fullscreenPanel === 'console'}
		<div
			class="panel panel-console"
			class:fullscreen={fullscreenPanel === 'console'}
			class:hidden={layout === 'focus' && focusPanel !== 'console'}
			style={layout === 'quad' ? 'grid-area: 2 / 1 / 3 / 2;' : ''}
			transition:fade={{ duration: 150 }}
		>
			<div class="panel-header">
				<span class="panel-title">Live Console</span>
				<button class="fullscreen-btn" onclick={() => toggleFullscreen('console')}>
					{#if fullscreenPanel === 'console'}
						<Minimize2 size={14} />
					{:else}
						<Maximize2 size={14} />
					{/if}
				</button>
			</div>
			<div class="panel-content">
				{#if consoleSlot}
					{@render consoleSlot()}
				{:else}
					<div class="panel-placeholder">Console</div>
				{/if}
			</div>
		</div>
	{/if}

	<!-- Vertical Resize Handle (Top) -->
	{#if layout === 'quad' && !fullscreenPanel && resizable}
		<div
			class="resize-handle resize-vertical resize-top"
			class:active={isDragging === 'vt'}
			onmousedown={() => startDrag('vt')}
			style="grid-area: 1 / 1 / 2 / 3; justify-self: center; margin-left: calc({verticalSplitTop}% - 10px);"
		>
			<GripVertical size={14} />
		</div>
	{/if}

	<!-- Logs Panel (Bottom-Right) -->
	{#if !fullscreenPanel || fullscreenPanel === 'logs'}
		<div
			class="panel panel-logs"
			class:fullscreen={fullscreenPanel === 'logs'}
			class:hidden={layout === 'focus' && focusPanel !== 'logs'}
			style={layout === 'quad' ? 'grid-area: 2 / 2 / 3 / 3;' : ''}
			transition:fade={{ duration: 150 }}
		>
			<div class="panel-header">
				<span class="panel-title">Log Stream</span>
				<button class="fullscreen-btn" onclick={() => toggleFullscreen('logs')}>
					{#if fullscreenPanel === 'logs'}
						<Minimize2 size={14} />
					{:else}
						<Maximize2 size={14} />
					{/if}
				</button>
			</div>
			<div class="panel-content">
				{#if logsSlot}
					{@render logsSlot()}
				{:else}
					<div class="panel-placeholder">Logs</div>
				{/if}
			</div>
		</div>
	{/if}

	<!-- Vertical Resize Handle (Bottom) -->
	{#if layout === 'quad' && !fullscreenPanel && resizable}
		<div
			class="resize-handle resize-vertical resize-bottom"
			class:active={isDragging === 'vb'}
			onmousedown={() => startDrag('vb')}
			style="grid-area: 2 / 1 / 3 / 3; justify-self: center; margin-left: calc({verticalSplitBottom}% - 10px);"
		>
			<GripVertical size={14} />
		</div>
	{/if}

	<!-- Timeline Panel (Bottom Strip) -->
	{#if !fullscreenPanel}
		<div
			class="panel panel-timeline"
			style={layout === 'quad' ? 'grid-area: 3 / 1 / 4 / 3;' : 'grid-area: -1 / 1 / -1 / -1;'}
		>
			{#if timelineSlot}
				{@render timelineSlot()}
			{:else}
				<div class="timeline-placeholder">Alert Timeline</div>
			{/if}
		</div>
	{/if}
</div>

<style>
	.monitor-layout {
		display: grid;
		gap: 0.75rem;
		height: 100%;
		min-height: 0;
		position: relative;
	}

	/* Panel Base */
	.panel {
		display: flex;
		flex-direction: column;
		background: rgba(10, 15, 30, 0.7);
		backdrop-filter: blur(20px);
		border: 1px solid rgba(0, 255, 136, 0.15);
		border-radius: 12px;
		overflow: hidden;
		min-height: 0;
		transition: all 0.3s ease;
	}

	.panel.fullscreen {
		position: absolute;
		inset: 0;
		z-index: 100;
		border-radius: 16px;
		border-color: rgba(0, 255, 136, 0.3);
	}

	.panel.hidden {
		display: none;
	}

	.panel:hover {
		border-color: rgba(0, 255, 136, 0.25);
	}

	/* Panel Header */
	.panel-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: 0.5rem 0.75rem;
		background: rgba(0, 0, 0, 0.2);
		border-bottom: 1px solid rgba(255, 255, 255, 0.05);
		flex-shrink: 0;
	}

	.panel-title {
		font-size: 0.75rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.6);
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.fullscreen-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		background: transparent;
		border: none;
		border-radius: 4px;
		color: rgba(255, 255, 255, 0.4);
		cursor: pointer;
		transition: all 0.15s ease;
	}

	.fullscreen-btn:hover {
		background: rgba(0, 255, 136, 0.1);
		color: #00ff88;
	}

	/* Panel Content */
	.panel-content {
		flex: 1;
		min-height: 0;
		overflow: auto;
	}

	.panel-placeholder {
		display: flex;
		align-items: center;
		justify-content: center;
		height: 100%;
		color: rgba(255, 255, 255, 0.2);
		font-size: 0.875rem;
	}

	/* Resize Handles */
	.resize-handle {
		position: absolute;
		display: flex;
		align-items: center;
		justify-content: center;
		color: rgba(255, 255, 255, 0.2);
		z-index: 10;
		transition: all 0.15s ease;
	}

	.resize-handle:hover,
	.resize-handle.active {
		color: #00ff88;
	}

	.resize-horizontal {
		width: 100%;
		height: 20px;
		cursor: row-resize;
		transform: translateY(10px);
	}

	.resize-vertical {
		width: 20px;
		height: 100%;
		cursor: col-resize;
	}

	.resize-top {
		align-self: stretch;
	}

	.resize-bottom {
		align-self: stretch;
	}

	/* Timeline Panel */
	.panel-timeline {
		background: rgba(10, 15, 30, 0.5);
		border: 1px solid rgba(0, 255, 136, 0.1);
		border-radius: 10px;
		padding: 0.5rem;
		min-height: 60px;
	}

	.timeline-placeholder {
		display: flex;
		align-items: center;
		justify-content: center;
		height: 100%;
		color: rgba(255, 255, 255, 0.2);
		font-size: 0.75rem;
	}

	/* Panel-specific styling */
	.panel-dashboard {
		--panel-accent: #00ff88;
	}

	.panel-charts {
		--panel-accent: #00c8ff;
	}

	.panel-console {
		--panel-accent: #00ff88;
	}

	.panel-logs {
		--panel-accent: #ffaa00;
	}

	.panel:hover .panel-title {
		color: var(--panel-accent, #00ff88);
	}

	/* Scrollbar styling */
	.panel-content::-webkit-scrollbar {
		width: 6px;
		height: 6px;
	}

	.panel-content::-webkit-scrollbar-track {
		background: rgba(0, 0, 0, 0.2);
	}

	.panel-content::-webkit-scrollbar-thumb {
		background: rgba(0, 255, 136, 0.3);
		border-radius: 3px;
	}

	.panel-content::-webkit-scrollbar-thumb:hover {
		background: rgba(0, 255, 136, 0.5);
	}
</style>
