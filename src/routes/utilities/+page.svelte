<script lang="ts">
	import { Wrench, Ticket, FolderSync, Monitor, Usb, ArrowRight, ExternalLink, Sparkles } from 'lucide-svelte';
	import { onMount } from 'svelte';

	interface UtilityTool {
		id: string;
		name: string;
		description: string;
		icon: typeof Wrench;
		href: string;
		color: string;
		status: 'available' | 'coming-soon';
	}

	const tools: UtilityTool[] = [
		{
			id: 'rsat-vision',
			name: 'RSAT-VISION',
			description: 'RSAT Dashboard - Remote Server Administration Tools management',
			icon: Monitor,
			href: '/utilities/rsat-vision',
			color: '#bf00ff',
			status: 'available'
		},
		{
			id: 'ghost-usb-repair',
			name: 'GHOST-USB-REPAIR',
			description: 'USB Manager - Repair, diagnose, and manage USB storage devices',
			icon: Usb,
			href: '/utilities/ghost-usb-repair',
			color: '#ffaa00',
			status: 'available'
		},
		{
			id: 'ev-trackr',
			name: 'EV-TRACKR',
			description: 'EasyVista Ticket Manager - Track and manage support tickets with ease',
			icon: Ticket,
			href: '/utilities/ev-trackr',
			color: '#00f5ff',
			status: 'available'
		},
		{
			id: 'ghostxfer',
			name: 'GHOSTXFER',
			description: 'SFTP/SCP and Local Transfer Client - Secure file transfers made simple',
			icon: FolderSync,
			href: '/utilities/ghostxfer',
			color: '#00ffaa',
			status: 'available'
		}
	];

	let mounted = false;
	onMount(() => {
		mounted = true;
	});
</script>

<div class="utilities-page" class:mounted>
	<!-- Ambient Background -->
	<div class="ambient-layer">
		<!-- Celestial Orbs -->
		<div class="celestial-orb orb-gold"></div>
		<div class="celestial-orb orb-orange"></div>
		<div class="celestial-orb orb-amber"></div>

		<!-- Sacred Grid -->
		<div class="sacred-grid"></div>

		<!-- Divine Scanline -->
		<div class="divine-scanline"></div>

		<!-- Particle Field -->
		<div class="particle-field">
			{#each Array(12) as _, i}
				<div class="particle" style="--delay: {i * 0.8}s; --x: {Math.random() * 100}%"></div>
			{/each}
		</div>

		<!-- Racing Lights -->
		<div class="racing-light top"></div>
		<div class="racing-light bottom"></div>
	</div>

	<!-- Corner Accents -->
	<div class="corner-accent top-left"></div>
	<div class="corner-accent top-right"></div>
	<div class="corner-accent bottom-left"></div>
	<div class="corner-accent bottom-right"></div>

	<!-- Main Content -->
	<div class="content-wrapper">
		<!-- Header -->
		<header class="page-header">
			<div class="header-aura"></div>
			<div class="header-content">
				<div class="header-icon">
					<div class="icon-ring"></div>
					<div class="icon-pulse"></div>
					<Wrench size={32} strokeWidth={1.5} />
				</div>
				<div class="header-text">
					<h1 class="title-shimmer">Utilities</h1>
					<p class="subtitle">System Tools & Managers</p>
				</div>
				<div class="header-badge">
					<Sparkles size={14} />
					<span>{tools.length} Tools</span>
				</div>
			</div>
			<div class="header-divider">
				<div class="divider-glow"></div>
			</div>
		</header>

		<!-- Tools Grid -->
		<div class="tools-grid">
			{#each tools as tool, index}
				<div
					class="tool-card"
					class:coming-soon={tool.status === 'coming-soon'}
					style="--tool-color: {tool.color}; --index: {index}"
				>
					<div class="card-shine"></div>
					<div class="card-border"></div>
					<div class="card-glow"></div>

					<div class="tool-header">
						<div class="tool-icon">
							<div class="icon-backdrop"></div>
							<svelte:component this={tool.icon} size={28} strokeWidth={1.5} />
						</div>
						<div class="tool-meta">
							<h3 class="tool-name">{tool.name}</h3>
							{#if tool.status === 'coming-soon'}
								<span class="status-badge">Coming Soon</span>
							{/if}
						</div>
					</div>

					<p class="tool-description">{tool.description}</p>

					{#if tool.status !== 'coming-soon'}
						<a href={tool.href} class="tool-action">
							<span>Launch Tool</span>
							<ArrowRight size={16} />
							<div class="action-glow"></div>
						</a>
					{/if}
				</div>
			{/each}
		</div>

		<!-- Info Section -->
		<div class="info-section">
			<div class="info-card">
				<div class="info-glow"></div>
				<div class="info-header">
					<Sparkles size={20} />
					<h3>About Utilities</h3>
				</div>
				<p>
					The Utilities section provides a collection of system tools and managers designed to
					streamline common administrative tasks. Each tool is built with the same high-quality
					interface and performance standards as the rest of the VERTEX suite.
				</p>
				<div class="info-grid">
					{#each tools as tool}
						<div class="info-item" style="--item-color: {tool.color}">
							<div class="item-icon">
								<svelte:component this={tool.icon} size={18} />
							</div>
							<div class="item-text">
								<strong>{tool.name}</strong>
								<span>{tool.description.split(' - ')[1] || tool.description}</span>
							</div>
						</div>
					{/each}
				</div>
			</div>
		</div>
	</div>
</div>

<style>
	/* ═══════════════════════════════════════════════════════════════════════════
	   UTILITIES PAGE - GOLDEN FORGE THEME
	   ═══════════════════════════════════════════════════════════════════════════ */

	.utilities-page {
		--neon-gold: #ffaa00;
		--neon-orange: #ff6400;
		--neon-amber: #ffd700;
		--neon-flame: #ff4400;
		--bg-void: #050810;
		--bg-primary: #0a0e1a;
		--glass-bg: rgba(10, 15, 30, 0.7);
		--ease-forge: cubic-bezier(0.19, 1, 0.22, 1);
		--ease-bounce: cubic-bezier(0.68, -0.55, 0.265, 1.55);

		position: relative;
		min-height: 100vh;
		background: linear-gradient(180deg, var(--bg-void) 0%, var(--bg-primary) 100%);
		overflow-x: hidden;
		opacity: 0;
		transform: translateY(10px);
		transition: opacity 0.6s ease, transform 0.6s ease;
	}

	.utilities-page.mounted {
		opacity: 1;
		transform: translateY(0);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   AMBIENT BACKGROUND
	   ═══════════════════════════════════════════════════════════════════════════ */

	.ambient-layer {
		position: fixed;
		inset: 0;
		pointer-events: none;
		overflow: hidden;
		z-index: 0;
	}

	/* Celestial Orbs */
	.celestial-orb {
		position: absolute;
		border-radius: 50%;
		filter: blur(120px);
		opacity: 0.4;
	}

	.orb-gold {
		width: 700px;
		height: 700px;
		top: -200px;
		right: -150px;
		background: radial-gradient(circle, var(--neon-gold), transparent 70%);
		animation: celestialFloat 25s ease-in-out infinite;
	}

	.orb-orange {
		width: 500px;
		height: 500px;
		bottom: -100px;
		left: -100px;
		background: radial-gradient(circle, var(--neon-orange), transparent 70%);
		animation: celestialFloat 30s ease-in-out infinite reverse;
		animation-delay: -8s;
	}

	.orb-amber {
		width: 400px;
		height: 400px;
		top: 40%;
		left: 30%;
		background: radial-gradient(circle, var(--neon-amber), transparent 70%);
		animation: celestialFloat 20s ease-in-out infinite;
		animation-delay: -15s;
		opacity: 0.25;
	}

	@keyframes celestialFloat {
		0%, 100% { transform: translate(0, 0) scale(1); }
		25% { transform: translate(-80px, 50px) scale(1.1); }
		50% { transform: translate(-40px, -30px) scale(0.95); }
		75% { transform: translate(60px, 20px) scale(1.05); }
	}

	/* Sacred Grid */
	.sacred-grid {
		position: absolute;
		inset: 0;
		background-image:
			linear-gradient(rgba(255, 170, 0, 0.03) 1px, transparent 1px),
			linear-gradient(90deg, rgba(255, 170, 0, 0.03) 1px, transparent 1px),
			linear-gradient(rgba(255, 100, 0, 0.02) 1px, transparent 1px),
			linear-gradient(90deg, rgba(255, 100, 0, 0.02) 1px, transparent 1px);
		background-size: 100px 100px, 100px 100px, 20px 20px, 20px 20px;
		animation: gridBreathe 10s ease-in-out infinite;
	}

	@keyframes gridBreathe {
		0%, 100% { opacity: 0.5; }
		50% { opacity: 0.8; }
	}

	/* Divine Scanline */
	.divine-scanline {
		position: absolute;
		left: 0;
		right: 0;
		height: 3px;
		background: linear-gradient(90deg,
			transparent 0%,
			var(--neon-gold) 20%,
			var(--neon-orange) 50%,
			var(--neon-gold) 80%,
			transparent 100%
		);
		animation: divineScan 6s linear infinite;
		box-shadow: 0 0 20px var(--neon-gold), 0 0 40px var(--neon-orange);
	}

	@keyframes divineScan {
		0% { top: -3px; }
		100% { top: 100%; }
	}

	/* Particle Field */
	.particle-field {
		position: absolute;
		inset: 0;
	}

	.particle {
		position: absolute;
		width: 4px;
		height: 4px;
		background: var(--neon-gold);
		border-radius: 50%;
		left: var(--x);
		bottom: -10px;
		opacity: 0;
		animation: particleRise 12s ease-out infinite;
		animation-delay: var(--delay);
		box-shadow: 0 0 6px var(--neon-gold);
	}

	@keyframes particleRise {
		0% { transform: translateY(0) scale(0); opacity: 0; }
		10% { opacity: 0.8; transform: translateY(-10vh) scale(1); }
		90% { opacity: 0.4; }
		100% { transform: translateY(-110vh) scale(0); opacity: 0; }
	}

	/* Racing Lights */
	.racing-light {
		position: absolute;
		left: -40%;
		width: 40%;
		height: 2px;
		background: linear-gradient(90deg,
			transparent,
			var(--neon-gold),
			var(--neon-orange),
			var(--neon-amber),
			transparent
		);
		opacity: 0;
		filter: blur(1px);
	}

	.racing-light.top {
		top: 0;
		animation: racingLightTop 8s ease-in-out infinite;
	}

	.racing-light.bottom {
		bottom: 0;
		animation: racingLightTop 8s ease-in-out infinite;
		animation-delay: -4s;
	}

	@keyframes racingLightTop {
		0%, 100% { left: -40%; opacity: 0; }
		10%, 90% { opacity: 1; }
		50% { left: 100%; }
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   CORNER ACCENTS
	   ═══════════════════════════════════════════════════════════════════════════ */

	.corner-accent {
		position: fixed;
		width: 150px;
		height: 150px;
		pointer-events: none;
		z-index: 1;
	}

	.corner-accent::before,
	.corner-accent::after {
		content: '';
		position: absolute;
		background: linear-gradient(135deg, var(--neon-gold), var(--neon-orange));
		opacity: 0.3;
	}

	.corner-accent.top-left {
		top: 0;
		left: 0;
	}
	.corner-accent.top-left::before {
		top: 20px;
		left: 20px;
		width: 60px;
		height: 2px;
	}
	.corner-accent.top-left::after {
		top: 20px;
		left: 20px;
		width: 2px;
		height: 60px;
	}

	.corner-accent.top-right {
		top: 0;
		right: 0;
	}
	.corner-accent.top-right::before {
		top: 20px;
		right: 20px;
		width: 60px;
		height: 2px;
	}
	.corner-accent.top-right::after {
		top: 20px;
		right: 20px;
		width: 2px;
		height: 60px;
	}

	.corner-accent.bottom-left {
		bottom: 0;
		left: 0;
	}
	.corner-accent.bottom-left::before {
		bottom: 20px;
		left: 20px;
		width: 60px;
		height: 2px;
	}
	.corner-accent.bottom-left::after {
		bottom: 20px;
		left: 20px;
		width: 2px;
		height: 60px;
	}

	.corner-accent.bottom-right {
		bottom: 0;
		right: 0;
	}
	.corner-accent.bottom-right::before {
		bottom: 20px;
		right: 20px;
		width: 60px;
		height: 2px;
	}
	.corner-accent.bottom-right::after {
		bottom: 20px;
		right: 20px;
		width: 2px;
		height: 60px;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   CONTENT WRAPPER
	   ═══════════════════════════════════════════════════════════════════════════ */

	.content-wrapper {
		position: relative;
		z-index: 10;
		max-width: 1400px;
		margin: 0 auto;
		padding: 2rem;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   HEADER
	   ═══════════════════════════════════════════════════════════════════════════ */

	.page-header {
		position: relative;
		margin-bottom: 3rem;
	}

	.header-aura {
		position: absolute;
		top: -50px;
		left: 50%;
		transform: translateX(-50%);
		width: 600px;
		height: 200px;
		background: radial-gradient(ellipse at center,
			rgba(255, 170, 0, 0.15) 0%,
			transparent 70%
		);
		pointer-events: none;
	}

	.header-content {
		display: flex;
		align-items: center;
		gap: 1.5rem;
		position: relative;
	}

	.header-icon {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 72px;
		height: 72px;
		background: linear-gradient(135deg,
			rgba(255, 170, 0, 0.2) 0%,
			rgba(255, 100, 0, 0.1) 100%
		);
		border: 2px solid rgba(255, 170, 0, 0.4);
		border-radius: 20px;
		color: var(--neon-gold);
	}

	.icon-ring {
		position: absolute;
		inset: -8px;
		border: 1px solid rgba(255, 170, 0, 0.3);
		border-radius: 24px;
		animation: ringPulse 3s ease-in-out infinite;
	}

	.icon-pulse {
		position: absolute;
		inset: -4px;
		border: 2px solid var(--neon-gold);
		border-radius: 22px;
		opacity: 0;
		animation: iconPulseExpand 2s ease-out infinite;
	}

	@keyframes ringPulse {
		0%, 100% { opacity: 0.3; transform: scale(1); }
		50% { opacity: 0.6; transform: scale(1.05); }
	}

	@keyframes iconPulseExpand {
		0% { transform: scale(1); opacity: 0.6; }
		100% { transform: scale(1.4); opacity: 0; }
	}

	.header-text h1 {
		font-size: 2.5rem;
		font-weight: 800;
		letter-spacing: 0.05em;
		margin: 0;
	}

	.title-shimmer {
		background: linear-gradient(135deg,
			var(--neon-gold) 0%,
			#ffc107 25%,
			var(--neon-orange) 50%,
			#ff8c00 75%,
			var(--neon-gold) 100%
		);
		background-size: 200% 200%;
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
		animation: shimmer 4s linear infinite;
	}

	@keyframes shimmer {
		0% { background-position: 200% 0; }
		100% { background-position: -200% 0; }
	}

	.subtitle {
		font-size: 0.9rem;
		color: rgba(255, 255, 255, 0.5);
		margin: 0.25rem 0 0 0;
		letter-spacing: 0.1em;
		text-transform: uppercase;
	}

	.header-badge {
		margin-left: auto;
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 1rem;
		background: rgba(255, 170, 0, 0.1);
		border: 1px solid rgba(255, 170, 0, 0.3);
		border-radius: 100px;
		color: var(--neon-gold);
		font-size: 0.8rem;
		font-weight: 600;
	}

	.header-divider {
		position: relative;
		height: 2px;
		margin-top: 1.5rem;
		background: linear-gradient(90deg,
			transparent 0%,
			rgba(255, 170, 0, 0.3) 20%,
			rgba(255, 170, 0, 0.5) 50%,
			rgba(255, 170, 0, 0.3) 80%,
			transparent 100%
		);
	}

	.divider-glow {
		position: absolute;
		top: -2px;
		left: 0;
		right: 0;
		height: 6px;
		background: linear-gradient(90deg,
			transparent 0%,
			rgba(255, 170, 0, 0.2) 50%,
			transparent 100%
		);
		filter: blur(4px);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   TOOLS GRID
	   ═══════════════════════════════════════════════════════════════════════════ */

	.tools-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(340px, 1fr));
		gap: 1.5rem;
		margin-bottom: 3rem;
	}

	.tool-card {
		position: relative;
		display: flex;
		flex-direction: column;
		gap: 1rem;
		padding: 1.5rem;
		background: var(--glass-bg);
		backdrop-filter: blur(20px);
		border: 1px solid rgba(255, 255, 255, 0.08);
		border-radius: 20px;
		overflow: hidden;
		transition: all 0.4s var(--ease-forge);
		animation: cardEnter 0.6s var(--ease-forge) backwards;
		animation-delay: calc(var(--index) * 0.1s);
	}

	@keyframes cardEnter {
		from {
			opacity: 0;
			transform: translateY(30px);
		}
	}

	.tool-card:hover {
		transform: translateY(-4px);
		border-color: color-mix(in srgb, var(--tool-color) 50%, transparent);
		box-shadow:
			0 20px 40px rgba(0, 0, 0, 0.3),
			0 0 60px color-mix(in srgb, var(--tool-color) 15%, transparent);
	}

	.tool-card.coming-soon {
		opacity: 0.6;
	}

	.tool-card.coming-soon:hover {
		transform: none;
	}

	/* Card Effects */
	.card-shine {
		position: absolute;
		top: 0;
		left: -100%;
		width: 50%;
		height: 100%;
		background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.05), transparent);
		transform: skewX(-20deg);
		pointer-events: none;
	}

	.tool-card:hover .card-shine {
		animation: shine 0.6s ease-out;
	}

	@keyframes shine {
		0% { left: -100%; }
		100% { left: 150%; }
	}

	.card-border {
		position: absolute;
		inset: 0;
		border-radius: 20px;
		padding: 1px;
		background: linear-gradient(135deg,
			color-mix(in srgb, var(--tool-color) 40%, transparent) 0%,
			transparent 50%,
			color-mix(in srgb, var(--tool-color) 20%, transparent) 100%
		);
		-webkit-mask: linear-gradient(#fff 0 0) content-box, linear-gradient(#fff 0 0);
		-webkit-mask-composite: xor;
		mask-composite: exclude;
		opacity: 0;
		transition: opacity 0.4s ease;
		pointer-events: none;
	}

	.tool-card:hover .card-border {
		opacity: 1;
	}

	.card-glow {
		position: absolute;
		top: 0;
		right: 0;
		width: 200px;
		height: 200px;
		background: radial-gradient(circle at top right,
			color-mix(in srgb, var(--tool-color) 15%, transparent) 0%,
			transparent 70%
		);
		pointer-events: none;
		transition: opacity 0.4s ease;
	}

	.tool-card:hover .card-glow {
		opacity: 1.5;
	}

	/* Tool Header */
	.tool-header {
		display: flex;
		align-items: center;
		gap: 1rem;
	}

	.tool-icon {
		position: relative;
		display: flex;
		align-items: center;
		justify-content: center;
		width: 56px;
		height: 56px;
		background: color-mix(in srgb, var(--tool-color) 15%, transparent);
		border: 1px solid color-mix(in srgb, var(--tool-color) 30%, transparent);
		border-radius: 16px;
		color: var(--tool-color);
		transition: all 0.3s ease;
		z-index: 1;
	}

	.icon-backdrop {
		position: absolute;
		inset: -4px;
		background: color-mix(in srgb, var(--tool-color) 10%, transparent);
		border-radius: 20px;
		opacity: 0;
		transition: opacity 0.3s ease;
	}

	.tool-card:hover .icon-backdrop {
		opacity: 1;
	}

	.tool-card:hover .tool-icon {
		box-shadow:
			0 0 20px color-mix(in srgb, var(--tool-color) 40%, transparent),
			inset 0 0 20px color-mix(in srgb, var(--tool-color) 10%, transparent);
	}

	.tool-meta {
		flex: 1;
	}

	.tool-name {
		font-size: 1.1rem;
		font-weight: 700;
		color: #fff;
		margin: 0;
		letter-spacing: 0.02em;
	}

	.status-badge {
		display: inline-flex;
		align-items: center;
		margin-top: 0.25rem;
		padding: 0.2rem 0.6rem;
		background: rgba(255, 255, 255, 0.05);
		border: 1px solid rgba(255, 255, 255, 0.1);
		border-radius: 100px;
		font-size: 0.7rem;
		font-weight: 500;
		color: rgba(255, 255, 255, 0.5);
		text-transform: uppercase;
		letter-spacing: 0.05em;
	}

	.tool-description {
		font-size: 0.875rem;
		color: rgba(255, 255, 255, 0.6);
		line-height: 1.6;
		margin: 0;
	}

	/* Tool Action Button */
	.tool-action {
		position: relative;
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.75rem 1.25rem;
		background: color-mix(in srgb, var(--tool-color) 15%, transparent);
		border: 1px solid color-mix(in srgb, var(--tool-color) 30%, transparent);
		border-radius: 12px;
		color: var(--tool-color);
		font-size: 0.875rem;
		font-weight: 600;
		text-decoration: none;
		transition: all 0.3s ease;
		width: fit-content;
		overflow: hidden;
	}

	.tool-action:hover {
		background: color-mix(in srgb, var(--tool-color) 25%, transparent);
		border-color: var(--tool-color);
		box-shadow: 0 0 25px color-mix(in srgb, var(--tool-color) 30%, transparent);
		transform: translateX(4px);
	}

	.action-glow {
		position: absolute;
		inset: 0;
		background: radial-gradient(circle at center,
			color-mix(in srgb, var(--tool-color) 20%, transparent) 0%,
			transparent 70%
		);
		opacity: 0;
		transition: opacity 0.3s ease;
	}

	.tool-action:hover .action-glow {
		opacity: 1;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   INFO SECTION
	   ═══════════════════════════════════════════════════════════════════════════ */

	.info-section {
		margin-top: 2rem;
	}

	.info-card {
		position: relative;
		background: var(--glass-bg);
		backdrop-filter: blur(20px);
		border: 1px solid rgba(255, 170, 0, 0.2);
		border-radius: 20px;
		padding: 2rem;
		overflow: hidden;
	}

	.info-glow {
		position: absolute;
		top: 0;
		left: 0;
		width: 300px;
		height: 300px;
		background: radial-gradient(circle,
			rgba(255, 170, 0, 0.1) 0%,
			transparent 70%
		);
		pointer-events: none;
	}

	.info-header {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		margin-bottom: 1rem;
		color: var(--neon-gold);
	}

	.info-header h3 {
		font-size: 1.25rem;
		font-weight: 700;
		margin: 0;
	}

	.info-card > p {
		font-size: 0.9rem;
		color: rgba(255, 255, 255, 0.6);
		line-height: 1.7;
		margin: 0 0 1.5rem 0;
		max-width: 800px;
	}

	.info-grid {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
		gap: 1rem;
	}

	.info-item {
		display: flex;
		align-items: flex-start;
		gap: 1rem;
		padding: 1rem;
		background: rgba(255, 255, 255, 0.02);
		border: 1px solid rgba(255, 255, 255, 0.06);
		border-radius: 12px;
		transition: all 0.3s ease;
	}

	.info-item:hover {
		background: rgba(255, 255, 255, 0.04);
		border-color: color-mix(in srgb, var(--item-color) 30%, transparent);
	}

	.item-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 40px;
		height: 40px;
		background: color-mix(in srgb, var(--item-color) 15%, transparent);
		border-radius: 10px;
		color: var(--item-color);
		flex-shrink: 0;
	}

	.item-text {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	.item-text strong {
		font-size: 0.9rem;
		font-weight: 600;
		color: #fff;
	}

	.item-text span {
		font-size: 0.8rem;
		color: rgba(255, 255, 255, 0.5);
		line-height: 1.4;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   RESPONSIVE
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (max-width: 768px) {
		.content-wrapper {
			padding: 1rem;
		}

		.tools-grid {
			grid-template-columns: 1fr;
		}

		.header-content {
			flex-direction: column;
			text-align: center;
		}

		.header-badge {
			margin-left: 0;
		}

		.header-text h1 {
			font-size: 2rem;
		}

		.corner-accent {
			display: none;
		}

		.info-grid {
			grid-template-columns: 1fr;
		}
	}

	/* Reduced Motion */
	@media (prefers-reduced-motion: reduce) {
		.celestial-orb,
		.divine-scanline,
		.particle,
		.racing-light,
		.card-shine,
		.icon-pulse {
			animation: none;
		}

		.tool-card {
			animation: none;
		}

		.title-shimmer {
			animation: none;
		}
	}
</style>
