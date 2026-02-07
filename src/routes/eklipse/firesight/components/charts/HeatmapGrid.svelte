<script lang="ts">
	// Props
	interface CellData {
		value: number;
		label?: string;
	}

	interface Props {
		data: CellData[];
		columns?: number;
		cellSize?: number;
		gap?: number;
		maxValue?: number;
		showValues?: boolean;
		showLabels?: boolean;
		colorScale?: string[];
		thresholds?: number[];
	}

	let {
		data,
		columns = 4,
		cellSize = 48,
		gap = 4,
		maxValue = 100,
		showValues = true,
		showLabels = true,
		colorScale = ['#00ff88', '#00f0ff', '#ffa502', '#ff3366', '#ff0000'],
		thresholds = [25, 50, 75, 90]
	}: Props = $props();

	// Calculate rows
	let rows = $derived(() => Math.ceil(data.length / columns));

	// Calculate grid dimensions
	let gridWidth = $derived(() => columns * cellSize + (columns - 1) * gap);
	let gridHeight = $derived(() => rows() * cellSize + (rows() - 1) * gap);

	// Get color for value
	function getColor(value: number): string {
		const normalizedValue = Math.min(100, Math.max(0, (value / maxValue) * 100));

		for (let i = 0; i < thresholds.length; i++) {
			if (normalizedValue < thresholds[i]) {
				return colorScale[i];
			}
		}

		return colorScale[colorScale.length - 1];
	}

	// Get cell position
	function getCellPosition(index: number) {
		const col = index % columns;
		const row = Math.floor(index / columns);
		return {
			x: col * (cellSize + gap),
			y: row * (cellSize + gap)
		};
	}

	// Format value display
	function formatValue(value: number): string {
		if (value >= 100) return '100';
		if (value >= 10) return value.toFixed(0);
		return value.toFixed(1);
	}
</script>

<div class="heatmap-grid">
	<svg width={gridWidth()} height={gridHeight()} viewBox="0 0 {gridWidth()} {gridHeight()}">
		{#each data as cell, i (i)}
			{@const pos = getCellPosition(i)}
			{@const color = getColor(cell.value)}
			<g
				class="heatmap-cell"
				style="--cell-index: {i}"
				transform="translate({pos.x}, {pos.y})"
			>
				<!-- Cell background -->
				<rect
					width={cellSize}
					height={cellSize}
					rx="6"
					fill={color}
					fill-opacity="0.2"
					stroke={color}
					stroke-opacity="0.4"
					class="cell-bg"
				/>

				<!-- Cell fill based on value -->
				<rect
					y={cellSize - (cell.value / maxValue) * cellSize}
					width={cellSize}
					height={(cell.value / maxValue) * cellSize}
					rx="0"
					fill={color}
					fill-opacity="0.4"
					class="cell-fill"
				/>

				<!-- Cell border -->
				<rect
					width={cellSize}
					height={cellSize}
					rx="6"
					fill="none"
					stroke={color}
					stroke-opacity="0.6"
					stroke-width="1"
					class="cell-border"
				/>

				<!-- Value text -->
				{#if showValues}
					<text
						x={cellSize / 2}
						y={cellSize / 2 - (showLabels ? 4 : 0)}
						text-anchor="middle"
						dominant-baseline="middle"
						fill="#fff"
						font-size="12"
						font-weight="600"
						font-family="JetBrains Mono, monospace"
						class="cell-value"
					>
						{formatValue(cell.value)}
					</text>
				{/if}

				<!-- Label text -->
				{#if showLabels && cell.label}
					<text
						x={cellSize / 2}
						y={cellSize / 2 + 10}
						text-anchor="middle"
						dominant-baseline="middle"
						fill="rgba(255,255,255,0.5)"
						font-size="8"
						class="cell-label"
					>
						{cell.label}
					</text>
				{/if}
			</g>
		{/each}
	</svg>
</div>

<style>
	.heatmap-grid {
		display: inline-block;
	}

	.heatmap-grid svg {
		display: block;
	}

	.heatmap-cell {
		opacity: 0;
		animation: fadeIn 0.3s ease forwards;
		animation-delay: calc(var(--cell-index) * 0.03s);
	}

	@keyframes fadeIn {
		to {
			opacity: 1;
		}
	}

	.cell-bg {
		transition: fill 0.3s ease;
	}

	.cell-fill {
		transition: height 0.5s ease, y 0.5s ease;
	}

	.cell-border {
		transition: stroke 0.3s ease;
	}

	.heatmap-cell:hover .cell-border {
		stroke-opacity: 1;
		stroke-width: 2;
	}
</style>
