<script lang="ts">
	import { onMount } from 'svelte';
	import { fade } from 'svelte/transition';
	import { Server, Shield, Globe, Database, Users, Wifi, AlertTriangle } from 'lucide-svelte';

	// Types
	interface Node {
		id: string;
		label: string;
		type: 'firewall' | 'zone' | 'internet' | 'server' | 'users' | 'ha-peer';
		x?: number;
		y?: number;
		status?: 'healthy' | 'warning' | 'critical' | 'unknown';
		metrics?: {
			throughput?: number;
			sessions?: number;
			cpu?: number;
		};
	}

	interface Edge {
		id: string;
		source: string;
		target: string;
		label?: string;
		traffic?: number; // bytes per second
		sessions?: number;
		status?: 'active' | 'idle' | 'blocked';
		bidirectional?: boolean;
	}

	interface Props {
		nodes?: Node[];
		edges?: Edge[];
		width?: number;
		height?: number;
		showTrafficAnimation?: boolean;
		onNodeClick?: (node: Node) => void;
		onEdgeClick?: (edge: Edge) => void;
	}

	let {
		nodes = [],
		edges = [],
		width = 800,
		height = 500,
		showTrafficAnimation = true,
		onNodeClick,
		onEdgeClick
	}: Props = $props();

	// State
	let hoveredNode = $state<string | null>(null);
	let hoveredEdge = $state<string | null>(null);
	let selectedNode = $state<string | null>(null);
	let container: HTMLDivElement;
	let mounted = $state(false);

	// Auto-layout nodes if positions not provided
	let layoutedNodes = $derived(() => {
		const centerX = width / 2;
		const centerY = height / 2;
		const radius = Math.min(width, height) * 0.35;

		return nodes.map((node, i) => {
			if (node.x !== undefined && node.y !== undefined) {
				return node;
			}

			// Position firewall at center, others around it
			if (node.type === 'firewall') {
				return { ...node, x: centerX, y: centerY };
			}

			// Position other nodes in a circle
			const otherNodes = nodes.filter(n => n.type !== 'firewall');
			const index = otherNodes.findIndex(n => n.id === node.id);
			const angle = (Math.PI * 2 * index) / otherNodes.length - Math.PI / 2;

			return {
				...node,
				x: centerX + radius * Math.cos(angle),
				y: centerY + radius * Math.sin(angle)
			};
		});
	});

	// Get node by ID
	function getNode(id: string): Node | undefined {
		return layoutedNodes().find(n => n.id === id);
	}

	// Get node icon
	function getNodeIcon(type: string) {
		switch (type) {
			case 'firewall': return Shield;
			case 'zone': return Database;
			case 'internet': return Globe;
			case 'server': return Server;
			case 'users': return Users;
			case 'ha-peer': return Shield;
			default: return Wifi;
		}
	}

	// Get status color
	function getStatusColor(status: string): string {
		switch (status) {
			case 'healthy': return '#00ff88';
			case 'warning': return '#ff8800';
			case 'critical': return '#ff3366';
			default: return '#00c8ff';
		}
	}

	// Get edge color based on traffic/status
	function getEdgeColor(edge: Edge): string {
		if (edge.status === 'blocked') return '#ff3366';
		if (edge.status === 'idle') return 'rgba(255, 255, 255, 0.2)';

		// Color based on traffic intensity
		if (edge.traffic) {
			if (edge.traffic > 1000000000) return '#ff3366'; // > 1 Gbps
			if (edge.traffic > 100000000) return '#ff8800'; // > 100 Mbps
			if (edge.traffic > 10000000) return '#ffaa00'; // > 10 Mbps
		}
		return '#00ff88';
	}

	// Get edge width based on traffic
	function getEdgeWidth(edge: Edge): number {
		if (!edge.traffic) return 2;
		if (edge.traffic > 1000000000) return 6;
		if (edge.traffic > 100000000) return 4;
		if (edge.traffic > 10000000) return 3;
		return 2;
	}

	// Format traffic
	function formatTraffic(bytes: number): string {
		if (bytes >= 1000000000) return (bytes / 1000000000).toFixed(1) + ' Gbps';
		if (bytes >= 1000000) return (bytes / 1000000).toFixed(1) + ' Mbps';
		if (bytes >= 1000) return (bytes / 1000).toFixed(1) + ' Kbps';
		return bytes + ' bps';
	}

	// Calculate edge path
	function getEdgePath(edge: Edge): string {
		const source = getNode(edge.source);
		const target = getNode(edge.target);
		if (!source || !target) return '';

		const x1 = source.x || 0;
		const y1 = source.y || 0;
		const x2 = target.x || 0;
		const y2 = target.y || 0;

		// Calculate control point for curved edge
		const midX = (x1 + x2) / 2;
		const midY = (y1 + y2) / 2;
		const dx = x2 - x1;
		const dy = y2 - y1;
		const len = Math.sqrt(dx * dx + dy * dy);

		// Slight curve
		const offset = len * 0.1;
		const cx = midX - (dy / len) * offset;
		const cy = midY + (dx / len) * offset;

		return `M ${x1} ${y1} Q ${cx} ${cy} ${x2} ${y2}`;
	}

	// Handle node click
	function handleNodeClick(node: Node) {
		selectedNode = selectedNode === node.id ? null : node.id;
		onNodeClick?.(node);
	}

	onMount(() => {
		mounted = true;
	});
</script>

<div class="graph-view" bind:this={container}>
	<svg {width} {height} viewBox="0 0 {width} {height}">
		<!-- Definitions -->
		<defs>
			<!-- Arrow marker -->
			<marker
				id="arrowhead"
				markerWidth="10"
				markerHeight="7"
				refX="9"
				refY="3.5"
				orient="auto"
			>
				<polygon
					points="0 0, 10 3.5, 0 7"
					fill="#00ff88"
				/>
			</marker>

			<!-- Glow filter -->
			<filter id="glow" x="-50%" y="-50%" width="200%" height="200%">
				<feGaussianBlur stdDeviation="3" result="coloredBlur"/>
				<feMerge>
					<feMergeNode in="coloredBlur"/>
					<feMergeNode in="SourceGraphic"/>
				</feMerge>
			</filter>

			<!-- Traffic animation -->
			<linearGradient id="trafficGradient" x1="0%" y1="0%" x2="100%" y2="0%">
				<stop offset="0%" stop-color="transparent" />
				<stop offset="50%" stop-color="#00ff88" />
				<stop offset="100%" stop-color="transparent" />
			</linearGradient>
		</defs>

		<!-- Grid background -->
		<g class="grid">
			{#each Array(Math.floor(width / 50)) as _, i}
				<line
					x1={i * 50}
					y1={0}
					x2={i * 50}
					y2={height}
					stroke="rgba(255, 255, 255, 0.03)"
				/>
			{/each}
			{#each Array(Math.floor(height / 50)) as _, i}
				<line
					x1={0}
					y1={i * 50}
					x2={width}
					y2={i * 50}
					stroke="rgba(255, 255, 255, 0.03)"
				/>
			{/each}
		</g>

		<!-- Edges -->
		<g class="edges">
			{#each edges as edge (edge.id)}
				{@const color = getEdgeColor(edge)}
				{@const strokeWidth = getEdgeWidth(edge)}
				{@const isHovered = hoveredEdge === edge.id}

				<!-- Edge path -->
				<path
					d={getEdgePath(edge)}
					fill="none"
					stroke={color}
					stroke-width={isHovered ? strokeWidth + 2 : strokeWidth}
					stroke-opacity={isHovered ? 1 : 0.6}
					marker-end={edge.bidirectional ? undefined : 'url(#arrowhead)'}
					class="edge-path"
					class:animated={showTrafficAnimation && edge.status === 'active'}
					onmouseenter={() => hoveredEdge = edge.id}
					onmouseleave={() => hoveredEdge = null}
					onclick={() => onEdgeClick?.(edge)}
				/>

				<!-- Traffic particles -->
				{#if showTrafficAnimation && edge.status === 'active' && edge.traffic && edge.traffic > 0}
					<circle r="3" fill="#00ff88" class="traffic-particle">
						<animateMotion
							dur="{Math.max(1, 5 - (edge.traffic / 200000000))}s"
							repeatCount="indefinite"
							path={getEdgePath(edge)}
						/>
					</circle>
				{/if}
			{/each}
		</g>

		<!-- Nodes -->
		<g class="nodes">
			{#each layoutedNodes() as node (node.id)}
				{@const Icon = getNodeIcon(node.type)}
				{@const statusColor = getStatusColor(node.status || 'unknown')}
				{@const isHovered = hoveredNode === node.id}
				{@const isSelected = selectedNode === node.id}
				{@const nodeSize = node.type === 'firewall' ? 50 : 40}

				<g
					class="node"
					class:hovered={isHovered}
					class:selected={isSelected}
					transform="translate({node.x}, {node.y})"
					onmouseenter={() => hoveredNode = node.id}
					onmouseleave={() => hoveredNode = null}
					onclick={() => handleNodeClick(node)}
				>
					<!-- Outer glow ring -->
					{#if isSelected || isHovered}
						<circle
							r={nodeSize + 10}
							fill="none"
							stroke={statusColor}
							stroke-width="2"
							stroke-opacity="0.3"
							class="glow-ring"
						/>
					{/if}

					<!-- Node background -->
					<circle
						r={nodeSize}
						fill="rgba(10, 15, 30, 0.9)"
						stroke={statusColor}
						stroke-width={isSelected ? 3 : 2}
						filter={isHovered ? 'url(#glow)' : undefined}
					/>

					<!-- Status indicator -->
					{#if node.status === 'warning' || node.status === 'critical'}
						<circle
							cx={nodeSize - 5}
							cy={-nodeSize + 5}
							r="8"
							fill={statusColor}
							class="status-badge"
						>
							<animate
								attributeName="r"
								values="8;10;8"
								dur="1s"
								repeatCount="indefinite"
							/>
						</circle>
					{/if}

					<!-- Icon -->
					<foreignObject
						x={-12}
						y={-12}
						width="24"
						height="24"
					>
						<div class="node-icon" style="color: {statusColor}">
							<Icon size={24} />
						</div>
					</foreignObject>

					<!-- Label -->
					<text
						y={nodeSize + 16}
						text-anchor="middle"
						fill="white"
						font-size="12"
						font-weight="500"
					>
						{node.label}
					</text>

					<!-- Metrics (when hovered) -->
					{#if isHovered && node.metrics}
						<foreignObject
							x={-60}
							y={-nodeSize - 60}
							width="120"
							height="50"
						>
							<div class="node-metrics" transition:fade={{ duration: 150 }}>
								{#if node.metrics.throughput}
									<div class="metric">
										<span class="metric-label">Traffic</span>
										<span class="metric-value">{formatTraffic(node.metrics.throughput)}</span>
									</div>
								{/if}
								{#if node.metrics.sessions}
									<div class="metric">
										<span class="metric-label">Sessions</span>
										<span class="metric-value">{node.metrics.sessions.toLocaleString()}</span>
									</div>
								{/if}
								{#if node.metrics.cpu}
									<div class="metric">
										<span class="metric-label">CPU</span>
										<span class="metric-value">{node.metrics.cpu}%</span>
									</div>
								{/if}
							</div>
						</foreignObject>
					{/if}
				</g>
			{/each}
		</g>
	</svg>

	<!-- Edge tooltip -->
	{#if hoveredEdge}
		{@const edge = edges.find(e => e.id === hoveredEdge)}
		{#if edge}
			<div class="edge-tooltip">
				<div class="tooltip-header">
					{getNode(edge.source)?.label} → {getNode(edge.target)?.label}
				</div>
				{#if edge.traffic}
					<div class="tooltip-row">
						<span>Traffic:</span>
						<span class="value">{formatTraffic(edge.traffic)}</span>
					</div>
				{/if}
				{#if edge.sessions}
					<div class="tooltip-row">
						<span>Sessions:</span>
						<span class="value">{edge.sessions.toLocaleString()}</span>
					</div>
				{/if}
				<div class="tooltip-row">
					<span>Status:</span>
					<span class="value status-{edge.status}">{edge.status || 'active'}</span>
				</div>
			</div>
		{/if}
	{/if}

	<!-- Legend -->
	<div class="graph-legend">
		<div class="legend-section">
			<div class="legend-title">Node Types</div>
			<div class="legend-items">
				<div class="legend-item">
					<Shield size={14} />
					<span>Firewall</span>
				</div>
				<div class="legend-item">
					<Database size={14} />
					<span>Zone</span>
				</div>
				<div class="legend-item">
					<Globe size={14} />
					<span>Internet</span>
				</div>
				<div class="legend-item">
					<Server size={14} />
					<span>Server</span>
				</div>
			</div>
		</div>
		<div class="legend-section">
			<div class="legend-title">Status</div>
			<div class="legend-items">
				<div class="legend-item">
					<span class="status-dot" style="background: #00ff88"></span>
					<span>Healthy</span>
				</div>
				<div class="legend-item">
					<span class="status-dot" style="background: #ff8800"></span>
					<span>Warning</span>
				</div>
				<div class="legend-item">
					<span class="status-dot" style="background: #ff3366"></span>
					<span>Critical</span>
				</div>
			</div>
		</div>
	</div>
</div>

<style>
	.graph-view {
		position: relative;
		background: rgba(10, 15, 30, 0.7);
		backdrop-filter: blur(20px);
		border: 1px solid rgba(0, 255, 136, 0.15);
		border-radius: 12px;
		overflow: hidden;
	}

	svg {
		display: block;
	}

	/* Nodes */
	.node {
		cursor: pointer;
		transition: transform 0.2s ease;
	}

	.node:hover {
		transform: scale(1.05);
	}

	.node.selected {
		transform: scale(1.1);
	}

	.node-icon {
		display: flex;
		align-items: center;
		justify-content: center;
	}

	.glow-ring {
		animation: glowPulse 2s ease-in-out infinite;
	}

	@keyframes glowPulse {
		0%, 100% { stroke-opacity: 0.3; }
		50% { stroke-opacity: 0.6; }
	}

	.status-badge {
		filter: drop-shadow(0 0 4px currentColor);
	}

	/* Edges */
	.edge-path {
		cursor: pointer;
		transition: stroke-width 0.2s ease, stroke-opacity 0.2s ease;
	}

	.edge-path.animated {
		stroke-dasharray: 10 5;
		animation: flowAnimation 1s linear infinite;
	}

	@keyframes flowAnimation {
		from { stroke-dashoffset: 15; }
		to { stroke-dashoffset: 0; }
	}

	.traffic-particle {
		filter: drop-shadow(0 0 4px #00ff88);
	}

	/* Node metrics tooltip */
	.node-metrics {
		background: rgba(10, 15, 30, 0.95);
		backdrop-filter: blur(10px);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 6px;
		padding: 0.5rem;
	}

	.metric {
		display: flex;
		justify-content: space-between;
		gap: 0.5rem;
		font-size: 0.625rem;
	}

	.metric-label {
		color: rgba(255, 255, 255, 0.5);
	}

	.metric-value {
		color: #00ff88;
		font-family: 'JetBrains Mono', monospace;
	}

	/* Edge tooltip */
	.edge-tooltip {
		position: absolute;
		top: 1rem;
		right: 1rem;
		background: rgba(10, 15, 30, 0.95);
		backdrop-filter: blur(10px);
		border: 1px solid rgba(0, 255, 136, 0.3);
		border-radius: 8px;
		padding: 0.75rem;
		min-width: 180px;
	}

	.tooltip-header {
		font-size: 0.875rem;
		font-weight: 600;
		color: white;
		margin-bottom: 0.5rem;
		padding-bottom: 0.5rem;
		border-bottom: 1px solid rgba(255, 255, 255, 0.1);
	}

	.tooltip-row {
		display: flex;
		justify-content: space-between;
		font-size: 0.75rem;
		color: rgba(255, 255, 255, 0.6);
		margin-top: 0.25rem;
	}

	.tooltip-row .value {
		font-family: 'JetBrains Mono', monospace;
		color: white;
	}

	.tooltip-row .status-active { color: #00ff88; }
	.tooltip-row .status-idle { color: rgba(255, 255, 255, 0.4); }
	.tooltip-row .status-blocked { color: #ff3366; }

	/* Legend */
	.graph-legend {
		position: absolute;
		bottom: 1rem;
		left: 1rem;
		display: flex;
		gap: 1.5rem;
		background: rgba(10, 15, 30, 0.8);
		backdrop-filter: blur(10px);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 8px;
		padding: 0.75rem 1rem;
	}

	.legend-section {
		display: flex;
		flex-direction: column;
		gap: 0.375rem;
	}

	.legend-title {
		font-size: 0.625rem;
		font-weight: 600;
		color: rgba(255, 255, 255, 0.4);
		text-transform: uppercase;
	}

	.legend-items {
		display: flex;
		gap: 0.75rem;
	}

	.legend-item {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		font-size: 0.625rem;
		color: rgba(255, 255, 255, 0.6);
	}

	.status-dot {
		width: 8px;
		height: 8px;
		border-radius: 50%;
	}
</style>
