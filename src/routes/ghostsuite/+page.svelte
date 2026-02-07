<script lang="ts">
	import { onMount } from 'svelte';
	import { fly, fade, scale } from 'svelte/transition';
	import { quintOut, backOut, elasticOut } from 'svelte/easing';
	import {
		Ghost, Server, Activity, Eye, Shield, Brain,
		Settings, Wrench, Database, Network, Layers, Search,
		TrendingUp, AlertTriangle, CheckCircle, Clock, ArrowRight,
		MonitorDot, FileSearch, Gauge, Target, Workflow, GitBranch,
		Timer, Cpu, HardDrive, Route, Crosshair, Map, Sparkles,
		Zap, Star, Wifi, Globe, Radio, ScanLine, Cable, Lock,
		Key, FolderOpen, Calculator, Send, Power
	} from 'lucide-svelte';

	let mounted = $state(false);
	let heroReady = $state(false);

	onMount(() => {
		setTimeout(() => mounted = true, 50);
		setTimeout(() => heroReady = true, 300);
	});

	// Feature categories for GHOSTSUITE
	const categories = [
		{
			id: 'network-tools',
			title: 'Network Tools',
			icon: Wifi,
			color: '#00ffaa',
			gradient: 'linear-gradient(135deg, #00ffaa 0%, #00d4aa 100%)',
			features: [
				{
					id: 'ghostdns',
					name: 'GhostDNS',
					description: 'DNS queries, reverse lookup, propagation & DNSSEC',
					icon: Globe,
					href: '/ghostsuite/ghostdns',
					status: 'available'
				},
				{
					id: 'ghostsnmp',
					name: 'GhostSNMP',
					description: 'SNMP device management and monitoring',
					icon: Radio,
					href: '/ghostsuite/ghostsnmp',
					status: 'available'
				},
				{
					id: 'ghostprobe',
					name: 'GhostProbe',
					description: 'Network probing and connectivity testing',
					icon: ScanLine,
					href: '/ghostsuite/ghostprobe',
					status: 'available'
				},
				{
					id: 'ghostmap',
					name: 'GhostMap',
					description: 'Network scanning and discovery',
					icon: Map,
					href: '/ghostsuite/ghostmap',
					status: 'available'
				},
				{
					id: 'ghostperf',
					name: 'GhostPerf',
					description: 'Bandwidth and performance testing',
					icon: Gauge,
					href: '/ghostsuite/ghostperf',
					status: 'available'
				},
				{
					id: 'layers',
					name: 'Layers',
					description: 'OSI layer diagnostics and analysis',
					icon: Layers,
					href: '/ghostsuite/layers',
					status: 'available'
				},
				{
					id: 'surveyor',
					name: 'Surveyor',
					description: 'Port scanning and service detection',
					icon: Crosshair,
					href: '/ghostsuite/surveyor',
					status: 'available'
				}
			]
		},
		{
			id: 'infrastructure',
			title: 'Infrastructure',
			icon: Server,
			color: '#00d4ff',
			gradient: 'linear-gradient(135deg, #00d4ff 0%, #00a8cc 100%)',
			features: [
				{
					id: 'ghosttopo',
					name: 'GhostTopo',
					description: 'Network topology mapping and visualization',
					icon: Network,
					href: '/ghostsuite/ghosttopo',
					status: 'available'
				},
				{
					id: 'ghostflow',
					name: 'GhostFlow',
					description: 'NetFlow/sFlow traffic analyzer',
					icon: Activity,
					href: '/ghostsuite/ghostflow',
					status: 'available'
				},
				{
					id: 'ghostpcap',
					name: 'GhostPCAP',
					description: 'Packet capture and analysis',
					icon: Cable,
					href: '/ghostsuite/ghostpcap',
					status: 'available'
				},
				{
					id: 'ghostlog',
					name: 'GhostLog',
					description: 'Log aggregation and analysis',
					icon: FileSearch,
					href: '/ghostsuite/ghostlog',
					status: 'available'
				},
				{
					id: 'ghostauto',
					name: 'GhostAuto',
					description: 'Network automation engine',
					icon: Workflow,
					href: '/ghostsuite/ghostauto',
					status: 'available'
				},
				{
					id: 'ghostipam',
					name: 'GhostIPAM',
					description: 'IP address management',
					icon: Database,
					href: '/ghostsuite/ghostipam',
					status: 'available'
				},
				{
					id: 'ghostcert',
					name: 'GhostCert',
					description: 'Certificate management and monitoring',
					icon: Shield,
					href: '/ghostsuite/ghostcert',
					status: 'available'
				},
				{
					id: 'ghostwake',
					name: 'GhostWake',
					description: 'Wake-on-LAN remote power management',
					icon: Power,
					href: '/ghostsuite/ghostwake',
					status: 'available'
				},
				{
					id: 'ghostvault',
					name: 'GhostVault',
					description: 'Secrets and credential management',
					icon: Lock,
					href: '/ghostsuite/ghostvault',
					status: 'available'
				}
			]
		},
		{
			id: 'utilities',
			title: 'Utilities',
			icon: Wrench,
			color: '#a855f7',
			gradient: 'linear-gradient(135deg, #a855f7 0%, #9333ea 100%)',
			features: [
				{
					id: 'ghostcalc',
					name: 'GhostCalc',
					description: 'Network calculator - subnetting, VLSM, bandwidth',
					icon: Calculator,
					href: '/ghostsuite/ghostcalc',
					status: 'available'
				},
				{
					id: 'ghostapi',
					name: 'GhostAPI',
					description: 'API testing and development tool',
					icon: Send,
					href: '/ghostsuite/ghostapi',
					status: 'available'
				},
				{
					id: 'explorer',
					name: 'Explorer',
					description: 'File manager and browser',
					icon: FolderOpen,
					href: '/ghostsuite/explorer',
					status: 'available'
				}
			]
		}
	];

	// Get total feature count
	const totalFeatures = categories.reduce((sum, cat) => sum + cat.features.length, 0);
</script>

<svelte:head>
	<title>GHOSTSUITE - VERTEX</title>
</svelte:head>

<div class="ghostsuite-dashboard" class:mounted>
	<!-- Ambient Layer - Ghost Realm -->
	<div class="ambient-layer">
		<!-- Spectral Orbs -->
		<div class="spectral-orb orb-green"></div>
		<div class="spectral-orb orb-cyan"></div>
		<div class="spectral-orb orb-purple"></div>

		<!-- Ghost Grid -->
		<div class="ghost-grid"></div>

		<!-- Spectral Scanline -->
		<div class="spectral-scanline"></div>

		<!-- Ghost Particles -->
		<div class="particle-field">
			{#each Array(20) as _, i}
				<div class="ghost-particle" style="--delay: {i * 0.5}s; --x: {Math.random() * 100}%; --duration: {15 + Math.random() * 10}s"></div>
			{/each}
		</div>

		<!-- Corner Accents -->
		<div class="corner-accent top-left"></div>
		<div class="corner-accent top-right"></div>
		<div class="corner-accent bottom-left"></div>
		<div class="corner-accent bottom-right"></div>
	</div>

	<!-- Header - The Ghost Throne -->
	<header class="dashboard-header glass-panel spectral-border" class:hero-ready={heroReady}>
		<div class="racing-light-top"></div>
		<div class="racing-light-bottom"></div>

		<div class="header-content">
			<div class="header-title">
				<div class="title-icon-wrapper">
					<div class="title-icon">
						<Ghost size={32} strokeWidth={1.5} />
					</div>
					<div class="icon-pulse"></div>
					<div class="icon-rings">
						<div class="ring ring-1"></div>
						<div class="ring ring-2"></div>
						<div class="ring ring-3"></div>
					</div>
				</div>
				<div class="title-text">
					<div class="title-row">
						<h1 class="spectral-title">
							<span class="title-char" style="--i: 0">G</span><span class="title-char" style="--i: 1">H</span><span class="title-char" style="--i: 2">O</span><span class="title-char" style="--i: 3">S</span><span class="title-char" style="--i: 4">T</span><span class="title-char" style="--i: 5">S</span><span class="title-char" style="--i: 6">U</span><span class="title-char" style="--i: 7">I</span><span class="title-char" style="--i: 8">T</span><span class="title-char" style="--i: 9">E</span>
						</h1>
						<div class="title-badge">
							<Sparkles size={12} />
							<span>VERTEX</span>
						</div>
					</div>
					<p class="subtitle">
						<span class="subtitle-icon"><Zap size={14} /></span>
						Network Administration Toolkit
					</p>
				</div>
			</div>

			<div class="header-stats glass-panel-mini">
				<div class="stat-item">
					<div class="stat-icon"><Database size={16} /></div>
					<span class="stat-value">{categories.length}</span>
					<span class="stat-label">Categories</span>
				</div>
				<div class="stat-divider"></div>
				<div class="stat-item">
					<div class="stat-icon"><Star size={16} /></div>
					<span class="stat-value">{totalFeatures}</span>
					<span class="stat-label">Tools</span>
				</div>
				<div class="stats-glow"></div>
			</div>
		</div>

		<div class="header-aura"></div>
	</header>

	<!-- Categories -->
	<div class="categories-container">
		{#each categories as category, categoryIndex}
			<section
				class="category-section glass-panel"
				in:fly={{ y: 40, duration: 500, delay: 200 + categoryIndex * 120, easing: backOut }}
				style="--category-color: {category.color}; --category-index: {categoryIndex}"
			>
				<div class="category-racing-top"></div>
				<div class="category-racing-bottom"></div>

				<div class="category-header">
					<div class="category-icon-wrapper">
						<div class="category-icon" style="background: {category.gradient}">
							<svelte:component this={category.icon} size={20} strokeWidth={1.5} />
						</div>
						<div class="category-icon-glow" style="background: {category.color}"></div>
					</div>
					<h2>{category.title}</h2>
					<span class="feature-count">{category.features.length}</span>
					<div class="header-line"></div>
				</div>

				<div class="features-grid">
					{#each category.features as feature, featureIndex}
						<a
							href={feature.href}
							class="feature-card"
							style="--feature-color: {category.color}; --delay: {(categoryIndex * 80) + (featureIndex * 40)}ms"
						>
							<div class="card-racing-light"></div>
							<div class="feature-icon" style="background: {category.gradient}">
								<svelte:component this={feature.icon} size={18} strokeWidth={1.5} />
							</div>
							<div class="feature-content">
								<h3>{feature.name}</h3>
								<p>{feature.description}</p>
							</div>
							<div class="feature-arrow">
								<ArrowRight size={16} strokeWidth={2} />
							</div>
							<div class="feature-glow"></div>
							<div class="feature-shine"></div>
						</a>
					{/each}
				</div>

				<div class="category-aura"></div>
			</section>
		{/each}
	</div>

	<!-- Footer Accent -->
	<div class="footer-accent">
		<div class="accent-line"></div>
		<div class="accent-orb"></div>
		<div class="accent-line"></div>
	</div>
</div>

<style>
	/* GHOSTSUITE CSS - Spectral Theme */

	.ghostsuite-dashboard {
		/* Use theme variables with fallbacks */
		--neon-green: var(--theme-racing-primary, #00ffaa);
		--neon-cyan: var(--theme-primary, #00d4ff);
		--neon-purple: var(--theme-racing-secondary, #a855f7);
		--neon-electric: var(--theme-accent, #00ffaa);
		--bg-void: var(--theme-bg-primary, #050810);
		--bg-primary: var(--theme-bg-secondary, #0a0e1a);
		--glass-bg: var(--theme-glass-bg, rgba(10, 15, 30, 0.7));
		--glass-border: var(--theme-glass-border, rgba(0, 255, 170, 0.2));
		--text-primary: var(--theme-text-primary, #f0f4ff);
		--text-secondary: var(--theme-text-secondary, #a0aec0);
		--text-tertiary: var(--theme-text-tertiary, #64748b);
		--ease-spectral: cubic-bezier(0.19, 1, 0.22, 1);
		--ease-bounce: cubic-bezier(0.68, -0.55, 0.265, 1.55);

		position: relative;
		min-height: 100%;
		padding: 2rem;
		opacity: 0;
		transform: translateY(20px);
		transition: opacity 0.6s var(--ease-spectral), transform 0.6s var(--ease-spectral);
		overflow-x: hidden;
	}

	.ghostsuite-dashboard.mounted {
		opacity: 1;
		transform: translateY(0);
	}

	/* Ambient Layer */
	.ambient-layer {
		position: fixed;
		inset: 0;
		pointer-events: none;
		z-index: 0;
		overflow: hidden;
	}

	/* Spectral Orbs */
	.spectral-orb {
		position: absolute;
		border-radius: 50%;
		filter: blur(120px);
		opacity: 0.5;
	}

	.orb-green {
		width: 800px;
		height: 800px;
		background: radial-gradient(circle, var(--neon-green), transparent 70%);
		top: -300px;
		right: -200px;
		animation: spectralFloat 25s ease-in-out infinite;
	}

	.orb-cyan {
		width: 600px;
		height: 600px;
		background: radial-gradient(circle, var(--neon-cyan), transparent 70%);
		bottom: -200px;
		left: -150px;
		animation: spectralFloat 30s ease-in-out infinite reverse;
	}

	.orb-purple {
		width: 400px;
		height: 400px;
		background: radial-gradient(circle, var(--neon-purple), transparent 70%);
		top: 40%;
		left: 50%;
		transform: translate(-50%, -50%);
		opacity: 0.2;
		animation: spectralPulse 8s ease-in-out infinite;
	}

	@keyframes spectralFloat {
		0%, 100% { transform: translate(0, 0) scale(1); }
		25% { transform: translate(-80px, 50px) scale(1.1); }
		50% { transform: translate(-40px, -30px) scale(0.95); }
		75% { transform: translate(60px, 20px) scale(1.05); }
	}

	@keyframes spectralPulse {
		0%, 100% { opacity: 0.15; transform: translate(-50%, -50%) scale(1); }
		50% { opacity: 0.3; transform: translate(-50%, -50%) scale(1.2); }
	}

	/* Ghost Grid */
	.ghost-grid {
		position: absolute;
		inset: 0;
		background-image:
			linear-gradient(rgba(0, 255, 170, 0.03) 1px, transparent 1px),
			linear-gradient(90deg, rgba(0, 255, 170, 0.03) 1px, transparent 1px),
			linear-gradient(rgba(0, 212, 255, 0.02) 1px, transparent 1px),
			linear-gradient(90deg, rgba(0, 212, 255, 0.02) 1px, transparent 1px);
		background-size: 100px 100px, 100px 100px, 20px 20px, 20px 20px;
		animation: gridBreathe 10s ease-in-out infinite;
	}

	@keyframes gridBreathe {
		0%, 100% { opacity: 0.5; }
		50% { opacity: 0.8; }
	}

	/* Spectral Scanline */
	.spectral-scanline {
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 3px;
		background: linear-gradient(90deg,
			transparent 0%,
			var(--neon-green) 20%,
			var(--neon-cyan) 50%,
			var(--neon-green) 80%,
			transparent 100%
		);
		opacity: 0.4;
		animation: spectralScan 6s linear infinite;
		box-shadow: 0 0 20px var(--neon-green), 0 0 40px var(--neon-cyan);
	}

	@keyframes spectralScan {
		0% { top: -3px; }
		100% { top: 100%; }
	}

	/* Ghost Particles */
	.particle-field {
		position: absolute;
		inset: 0;
	}

	.ghost-particle {
		position: absolute;
		width: 4px;
		height: 4px;
		background: var(--neon-cyan);
		border-radius: 50%;
		left: var(--x);
		bottom: -10px;
		opacity: 0;
		animation: particleRise var(--duration) ease-out infinite;
		animation-delay: var(--delay);
		box-shadow: 0 0 10px var(--neon-cyan), 0 0 20px var(--neon-green);
	}

	.ghost-particle:nth-child(odd) {
		background: var(--neon-green);
		box-shadow: 0 0 10px var(--neon-green), 0 0 20px var(--neon-cyan);
	}

	@keyframes particleRise {
		0% { transform: translateY(0) scale(0); opacity: 0; }
		10% { opacity: 0.8; transform: translateY(-10vh) scale(1); }
		90% { opacity: 0.6; }
		100% { transform: translateY(-110vh) scale(0); opacity: 0; }
	}

	/* Corner Accents */
	.corner-accent {
		position: absolute;
		width: 150px;
		height: 150px;
		pointer-events: none;
	}

	.corner-accent::before,
	.corner-accent::after {
		content: '';
		position: absolute;
		background: linear-gradient(135deg, var(--neon-green), var(--neon-cyan));
		opacity: 0.3;
	}

	.top-left { top: 0; left: 0; }
	.top-left::before { top: 0; left: 0; width: 100px; height: 2px; }
	.top-left::after { top: 0; left: 0; width: 2px; height: 100px; }

	.top-right { top: 0; right: 0; }
	.top-right::before { top: 0; right: 0; width: 100px; height: 2px; }
	.top-right::after { top: 0; right: 0; width: 2px; height: 100px; }

	.bottom-left { bottom: 0; left: 0; }
	.bottom-left::before { bottom: 0; left: 0; width: 100px; height: 2px; }
	.bottom-left::after { bottom: 0; left: 0; width: 2px; height: 100px; }

	.bottom-right { bottom: 0; right: 0; }
	.bottom-right::before { bottom: 0; right: 0; width: 100px; height: 2px; }
	.bottom-right::after { bottom: 0; right: 0; width: 2px; height: 100px; }

	/* Glass Panels */
	.glass-panel {
		position: relative;
		background: var(--glass-bg);
		backdrop-filter: blur(20px);
		border: 1px solid var(--glass-border);
		border-radius: 1.25rem;
		overflow: hidden;
	}

	.glass-panel-mini {
		background: rgba(10, 15, 30, 0.5);
		backdrop-filter: blur(12px);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 0.875rem;
	}

	.spectral-border {
		border-image: linear-gradient(135deg,
			var(--neon-green) 0%,
			rgba(0, 255, 170, 0.3) 25%,
			rgba(0, 212, 255, 0.3) 75%,
			var(--neon-cyan) 100%
		) 1;
	}

	/* Racing Lights */
	.racing-light-top,
	.racing-light-bottom {
		position: absolute;
		left: 0;
		right: 0;
		height: 2px;
		overflow: hidden;
		z-index: 10;
	}

	.racing-light-top { top: 0; }
	.racing-light-bottom { bottom: 0; }

	.racing-light-top::before,
	.racing-light-bottom::before {
		content: '';
		position: absolute;
		width: 40%;
		height: 100%;
	}

	.racing-light-top::before {
		background: linear-gradient(90deg, transparent, var(--neon-cyan), var(--neon-green), transparent);
		box-shadow: 0 0 30px var(--neon-cyan), 0 0 60px var(--neon-green);
		animation: racingLightTop 4s ease-in-out infinite;
	}

	.racing-light-bottom::before {
		background: linear-gradient(90deg, transparent, var(--neon-green), var(--neon-cyan), transparent);
		box-shadow: 0 0 30px var(--neon-green), 0 0 60px var(--neon-cyan);
		animation: racingLightBottom 4s ease-in-out infinite;
		animation-delay: 2s;
	}

	@keyframes racingLightTop {
		0%, 100% { left: -40%; opacity: 0; }
		10%, 90% { opacity: 1; }
		50% { left: 100%; }
	}

	@keyframes racingLightBottom {
		0%, 100% { right: -40%; left: auto; opacity: 0; }
		10%, 90% { opacity: 1; }
		50% { right: 100%; }
	}

	/* Header */
	.dashboard-header {
		position: relative;
		margin-bottom: 2.5rem;
		padding: 2rem 2.5rem;
		z-index: 10;
		transform: translateY(-10px);
		opacity: 0;
		transition: all 0.8s var(--ease-spectral);
	}

	.dashboard-header.hero-ready {
		transform: translateY(0);
		opacity: 1;
	}

	.header-content {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 2rem;
		flex-wrap: wrap;
		position: relative;
		z-index: 2;
	}

	.header-title {
		display: flex;
		align-items: center;
		gap: 1.5rem;
	}

	.title-icon-wrapper {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
	}

	.title-icon {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 72px;
		height: 72px;
		background: linear-gradient(135deg,
			rgba(0, 255, 170, 0.3) 0%,
			rgba(0, 212, 255, 0.2) 100%
		);
		border: 2px solid rgba(0, 255, 170, 0.5);
		border-radius: 1.25rem;
		color: var(--neon-green);
		z-index: 2;
		transition: all 0.4s var(--ease-spectral);
	}

	.title-icon:hover {
		transform: scale(1.05);
		box-shadow: 0 0 40px rgba(0, 255, 170, 0.5);
	}

	.icon-pulse {
		position: absolute;
		inset: -8px;
		background: linear-gradient(135deg, var(--neon-green), var(--neon-cyan));
		border-radius: 1.5rem;
		opacity: 0.4;
		filter: blur(15px);
		animation: iconPulse 3s ease-in-out infinite;
		z-index: 1;
	}

	@keyframes iconPulse {
		0%, 100% { opacity: 0.3; transform: scale(1); }
		50% { opacity: 0.6; transform: scale(1.1); }
	}

	.icon-rings {
		position: absolute;
		inset: -20px;
		pointer-events: none;
	}

	.ring {
		position: absolute;
		inset: 0;
		border: 1px solid var(--neon-green);
		border-radius: 50%;
		opacity: 0;
		animation: ringExpand 3s ease-out infinite;
	}

	.ring-1 { animation-delay: 0s; }
	.ring-2 { animation-delay: 1s; }
	.ring-3 { animation-delay: 2s; }

	@keyframes ringExpand {
		0% { transform: scale(0.5); opacity: 0.8; }
		100% { transform: scale(2); opacity: 0; }
	}

	/* Spectral Title */
	.title-text {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.title-row {
		display: flex;
		align-items: center;
		gap: 1rem;
	}

	.spectral-title {
		font-size: 2.5rem;
		font-weight: 800;
		margin: 0;
		letter-spacing: -0.02em;
	}

	.title-char {
		display: inline-block;
		background: linear-gradient(135deg,
			var(--neon-green) 0%,
			#22c55e 25%,
			var(--neon-cyan) 50%,
			#22d3ee 75%,
			var(--neon-green) 100%
		);
		background-size: 200% 200%;
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
		animation: shimmer 4s linear infinite;
		animation-delay: calc(var(--i) * 0.1s);
	}

	@keyframes shimmer {
		0% { background-position: 200% 50%; }
		100% { background-position: -200% 50%; }
	}

	.title-badge {
		display: flex;
		align-items: center;
		gap: 0.375rem;
		padding: 0.375rem 0.875rem;
		background: linear-gradient(135deg, rgba(0, 255, 170, 0.2), rgba(0, 212, 255, 0.2));
		border: 1px solid rgba(0, 255, 170, 0.4);
		border-radius: 2rem;
		font-size: 0.6875rem;
		font-weight: 700;
		text-transform: uppercase;
		letter-spacing: 0.1em;
		color: var(--neon-cyan);
		animation: badgePulse 2s ease-in-out infinite;
	}

	@keyframes badgePulse {
		0%, 100% { box-shadow: 0 0 10px rgba(0, 212, 255, 0.3); }
		50% { box-shadow: 0 0 25px rgba(0, 212, 255, 0.5), 0 0 40px rgba(0, 255, 170, 0.3); }
	}

	.subtitle {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin: 0;
		font-size: 0.9375rem;
		color: var(--text-secondary);
	}

	.subtitle-icon {
		display: flex;
		color: var(--neon-electric);
		animation: zapPulse 2s ease-in-out infinite;
	}

	@keyframes zapPulse {
		0%, 100% { opacity: 0.7; }
		50% { opacity: 1; filter: drop-shadow(0 0 8px var(--neon-electric)); }
	}

	/* Header Stats */
	.header-stats {
		position: relative;
		display: flex;
		align-items: center;
		gap: 2rem;
		padding: 1.25rem 2rem;
	}

	.stat-item {
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.375rem;
	}

	.stat-icon {
		display: flex;
		color: var(--neon-green);
		opacity: 0.7;
		margin-bottom: 0.25rem;
	}

	.stat-value {
		font-size: 2rem;
		font-weight: 800;
		color: var(--neon-cyan);
		text-shadow: 0 0 20px rgba(0, 212, 255, 0.6);
		line-height: 1;
	}

	.stat-label {
		font-size: 0.6875rem;
		color: var(--text-tertiary);
		text-transform: uppercase;
		letter-spacing: 0.08em;
	}

	.stat-divider {
		width: 1px;
		height: 48px;
		background: linear-gradient(180deg, transparent, rgba(0, 255, 170, 0.4), transparent);
	}

	.stats-glow {
		position: absolute;
		inset: 0;
		background: radial-gradient(ellipse at center, rgba(0, 212, 255, 0.1), transparent 70%);
		pointer-events: none;
	}

	.header-aura {
		position: absolute;
		inset: -50px;
		background: radial-gradient(ellipse at top center, rgba(0, 255, 170, 0.15), transparent 60%);
		pointer-events: none;
		z-index: 0;
	}

	/* Categories */
	.categories-container {
		display: flex;
		flex-direction: column;
		gap: 2rem;
		position: relative;
		z-index: 5;
	}

	.category-section {
		position: relative;
		padding: 1.75rem;
		border: 1px solid rgba(255, 255, 255, 0.08);
		transition: all 0.4s var(--ease-spectral);
	}

	.category-section:hover {
		border-color: color-mix(in srgb, var(--category-color) 40%, transparent);
		box-shadow: 0 10px 50px rgba(0, 0, 0, 0.3),
			0 0 30px color-mix(in srgb, var(--category-color) 15%, transparent);
	}

	/* Category Racing Lights */
	.category-racing-top,
	.category-racing-bottom {
		position: absolute;
		left: 0;
		right: 0;
		height: 1px;
		overflow: hidden;
	}

	.category-racing-top { top: 0; }
	.category-racing-bottom { bottom: 0; }

	.category-racing-top::before {
		content: '';
		position: absolute;
		width: 30%;
		height: 100%;
		background: linear-gradient(90deg, transparent, var(--category-color), transparent);
		box-shadow: 0 0 15px var(--category-color);
		animation: categoryRace 5s ease-in-out infinite;
		animation-delay: calc(var(--category-index) * 0.5s);
	}

	.category-racing-bottom::before {
		content: '';
		position: absolute;
		width: 30%;
		height: 100%;
		background: linear-gradient(90deg, transparent, var(--category-color), transparent);
		box-shadow: 0 0 15px var(--category-color);
		animation: categoryRaceReverse 5s ease-in-out infinite;
		animation-delay: calc(var(--category-index) * 0.5s + 2.5s);
	}

	@keyframes categoryRace {
		0%, 100% { left: -30%; opacity: 0; }
		10%, 90% { opacity: 1; }
		50% { left: 100%; }
	}

	@keyframes categoryRaceReverse {
		0%, 100% { right: -30%; left: auto; opacity: 0; }
		10%, 90% { opacity: 1; }
		50% { right: 100%; }
	}

	.category-header {
		display: flex;
		align-items: center;
		gap: 1rem;
		margin-bottom: 1.5rem;
		padding-bottom: 1rem;
		border-bottom: 1px solid rgba(255, 255, 255, 0.06);
		position: relative;
	}

	.category-icon-wrapper {
		position: relative;
	}

	.category-icon {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 42px;
		height: 42px;
		border-radius: 0.75rem;
		color: white;
		z-index: 2;
		transition: all 0.3s ease;
	}

	.category-section:hover .category-icon {
		transform: scale(1.1);
		box-shadow: 0 4px 20px rgba(0, 0, 0, 0.4);
	}

	.category-icon-glow {
		position: absolute;
		inset: -4px;
		border-radius: 1rem;
		opacity: 0;
		filter: blur(10px);
		transition: opacity 0.3s ease;
		z-index: 1;
	}

	.category-section:hover .category-icon-glow {
		opacity: 0.4;
	}

	.category-header h2 {
		margin: 0;
		font-size: 1.125rem;
		font-weight: 600;
		color: var(--text-primary);
		transition: color 0.3s ease;
	}

	.category-section:hover .category-header h2 {
		color: var(--category-color);
	}

	.feature-count {
		margin-left: auto;
		padding: 0.375rem 0.875rem;
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid color-mix(in srgb, var(--category-color) 30%, transparent);
		border-radius: 2rem;
		font-size: 0.75rem;
		font-weight: 600;
		color: var(--category-color);
		transition: all 0.3s ease;
	}

	.category-section:hover .feature-count {
		background: color-mix(in srgb, var(--category-color) 15%, transparent);
		border-color: color-mix(in srgb, var(--category-color) 50%, transparent);
	}

	.header-line {
		position: absolute;
		bottom: -1px;
		left: 0;
		width: 0;
		height: 1px;
		background: linear-gradient(90deg, var(--category-color), transparent);
		transition: width 0.5s var(--ease-spectral);
	}

	.category-section:hover .header-line {
		width: 100%;
	}

	.category-aura {
		position: absolute;
		inset: 0;
		background: radial-gradient(ellipse at bottom right,
			color-mix(in srgb, var(--category-color) 5%, transparent),
			transparent 60%
		);
		pointer-events: none;
		opacity: 0;
		transition: opacity 0.4s ease;
	}

	.category-section:hover .category-aura {
		opacity: 1;
	}

	/* Feature Cards */
	.features-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(340px, 1fr));
		gap: 1rem;
	}

	.feature-card {
		position: relative;
		display: flex;
		align-items: center;
		gap: 1rem;
		padding: 1.125rem 1.25rem;
		background: rgba(255, 255, 255, 0.02);
		border: 1px solid rgba(255, 255, 255, 0.06);
		border-radius: 0.875rem;
		text-decoration: none;
		transition: all 0.35s var(--ease-spectral);
		overflow: hidden;
		opacity: 0;
		animation: cardEmerge 0.5s var(--ease-spectral) forwards;
		animation-delay: var(--delay);
	}

	@keyframes cardEmerge {
		from {
			opacity: 0;
			transform: translateY(15px) scale(0.98);
		}
		to {
			opacity: 1;
			transform: translateY(0) scale(1);
		}
	}

	.feature-card:hover {
		background: rgba(255, 255, 255, 0.05);
		border-color: var(--feature-color);
		transform: translateX(6px) translateY(-2px);
		box-shadow:
			0 8px 30px rgba(0, 0, 0, 0.25),
			0 0 20px color-mix(in srgb, var(--feature-color) 20%, transparent),
			inset 0 1px 0 rgba(255, 255, 255, 0.1);
	}

	/* Card Racing Light */
	.card-racing-light {
		position: absolute;
		top: 0;
		left: 0;
		width: 100%;
		height: 1px;
		overflow: hidden;
	}

	.card-racing-light::before {
		content: '';
		position: absolute;
		width: 50%;
		height: 100%;
		background: linear-gradient(90deg, transparent, var(--feature-color), transparent);
		box-shadow: 0 0 10px var(--feature-color);
		left: -50%;
		opacity: 0;
		transition: opacity 0.3s ease;
	}

	.feature-card:hover .card-racing-light::before {
		animation: cardRace 1s ease-out forwards;
		opacity: 1;
	}

	@keyframes cardRace {
		0% { left: -50%; }
		100% { left: 100%; }
	}

	.feature-icon {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 44px;
		height: 44px;
		border-radius: 0.75rem;
		color: white;
		flex-shrink: 0;
		transition: all 0.35s var(--ease-spectral);
		z-index: 2;
	}

	.feature-card:hover .feature-icon {
		transform: scale(1.1) rotate(-3deg);
		box-shadow: 0 6px 20px rgba(0, 0, 0, 0.35);
	}

	.feature-content {
		flex: 1;
		min-width: 0;
		z-index: 2;
	}

	.feature-content h3 {
		margin: 0 0 0.375rem 0;
		font-size: 0.9375rem;
		font-weight: 600;
		color: var(--text-primary);
		transition: all 0.3s ease;
	}

	.feature-card:hover .feature-content h3 {
		color: var(--feature-color);
		text-shadow: 0 0 20px color-mix(in srgb, var(--feature-color) 40%, transparent);
	}

	.feature-content p {
		margin: 0;
		font-size: 0.8125rem;
		color: var(--text-tertiary);
		line-height: 1.4;
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
		transition: color 0.3s ease;
	}

	.feature-card:hover .feature-content p {
		color: var(--text-secondary);
	}

	.feature-arrow {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		background: rgba(255, 255, 255, 0.03);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 0.5rem;
		color: var(--text-tertiary);
		transition: all 0.35s var(--ease-spectral);
		flex-shrink: 0;
		z-index: 2;
	}

	.feature-card:hover .feature-arrow {
		background: var(--feature-color);
		border-color: var(--feature-color);
		color: white;
		transform: translateX(4px);
		box-shadow: 0 0 15px var(--feature-color);
	}

	.feature-glow {
		position: absolute;
		inset: 0;
		background: radial-gradient(
			ellipse at right center,
			color-mix(in srgb, var(--feature-color) 12%, transparent) 0%,
			transparent 60%
		);
		opacity: 0;
		transition: opacity 0.35s ease;
		pointer-events: none;
	}

	.feature-card:hover .feature-glow {
		opacity: 1;
	}

	.feature-shine {
		position: absolute;
		top: 0;
		left: -100%;
		width: 50%;
		height: 100%;
		background: linear-gradient(90deg,
			transparent,
			rgba(255, 255, 255, 0.05),
			transparent
		);
		transform: skewX(-20deg);
		pointer-events: none;
	}

	.feature-card:hover .feature-shine {
		animation: shine 0.6s ease-out;
	}

	@keyframes shine {
		0% { left: -100%; }
		100% { left: 150%; }
	}

	/* Footer Accent */
	.footer-accent {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: 1.5rem;
		margin-top: 3rem;
		padding: 2rem 0;
	}

	.accent-line {
		flex: 1;
		max-width: 200px;
		height: 1px;
		background: linear-gradient(90deg, transparent, rgba(0, 255, 170, 0.4), transparent);
	}

	.accent-orb {
		width: 8px;
		height: 8px;
		background: linear-gradient(135deg, var(--neon-green), var(--neon-cyan));
		border-radius: 50%;
		box-shadow: 0 0 20px var(--neon-green), 0 0 40px var(--neon-cyan);
		animation: orbPulse 2s ease-in-out infinite;
	}

	@keyframes orbPulse {
		0%, 100% { transform: scale(1); opacity: 0.8; }
		50% { transform: scale(1.3); opacity: 1; }
	}

	/* Responsive */
	@media (max-width: 1024px) {
		.features-grid {
			grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
		}
	}

	@media (max-width: 768px) {
		.ghostsuite-dashboard {
			padding: 1rem;
		}

		.dashboard-header {
			padding: 1.5rem;
		}

		.header-content {
			flex-direction: column;
			align-items: flex-start;
		}

		.header-title {
			flex-direction: column;
			align-items: flex-start;
			gap: 1rem;
		}

		.title-icon {
			width: 56px;
			height: 56px;
		}

		.spectral-title {
			font-size: 1.75rem;
		}

		.title-row {
			flex-direction: column;
			align-items: flex-start;
			gap: 0.75rem;
		}

		.header-stats {
			width: 100%;
			justify-content: center;
		}

		.features-grid {
			grid-template-columns: 1fr;
		}

		.category-section {
			padding: 1.25rem;
		}

		.ghost-particle:nth-child(n+10) {
			display: none;
		}
	}

	/* Reduced Motion */
	@media (prefers-reduced-motion: reduce) {
		.ghostsuite-dashboard {
			transition: opacity 0.3s ease;
			transform: none;
		}

		.spectral-orb,
		.spectral-scanline,
		.ghost-particle,
		.icon-pulse,
		.ring,
		.title-char,
		.title-badge,
		.subtitle-icon,
		.racing-light-top::before,
		.racing-light-bottom::before,
		.category-racing-top::before,
		.category-racing-bottom::before,
		.card-racing-light::before,
		.feature-shine,
		.accent-orb {
			animation: none !important;
		}

		.feature-card {
			opacity: 1;
			animation: none;
		}

		.dashboard-header {
			transform: none;
			opacity: 1;
		}

		.ghost-grid {
			animation: none;
		}
	}

	/* Scrollbar */
	::-webkit-scrollbar {
		width: 10px;
		height: 10px;
	}

	::-webkit-scrollbar-track {
		background: rgba(0, 0, 0, 0.2);
		border-radius: 5px;
	}

	::-webkit-scrollbar-thumb {
		background: linear-gradient(180deg, var(--neon-green), var(--neon-cyan));
		border-radius: 5px;
		border: 2px solid transparent;
		background-clip: padding-box;
	}

	::-webkit-scrollbar-thumb:hover {
		background: linear-gradient(180deg, #22c55e, #22d3ee);
		background-clip: padding-box;
	}

	::selection {
		background: rgba(0, 255, 170, 0.3);
		color: var(--text-primary);
	}
</style>
