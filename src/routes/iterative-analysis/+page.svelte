<script lang="ts">
	import { onMount } from 'svelte';
	import PaDiagApp from '$components/organisms/PaDiagApp.svelte';

	let pageReady = $state(false);

	onMount(() => {
		setTimeout(() => pageReady = true, 100);
	});
</script>

<div class="iterative-analysis-page" class:ready={pageReady}>
	<PaDiagApp />
</div>

<style>
	.iterative-analysis-page {
		position: relative;
		width: 100%;
		height: 100%;
		min-height: 100vh;
		opacity: 0;
		transform: translateY(10px);
		transition: all 0.4s ease;

		/* PA-TACENG Theme Variable Overrides */
		--neon-cyan: #00f5ff;
		--neon-magenta: #bf00ff;
		--neon-orange: #ff6b35;
		--neon-green: #00ffaa;
		--neon-yellow: #ffd700;
		--neon-red: #ff3366;
		--bg-void: #050a15;
		--bg-deep: #0a0f1a;
		--bg-primary: #0d1320;
		--bg-secondary: #111827;
		--bg-elevated: #1a2332;
		--bg-glass: rgba(10, 15, 30, 0.65);
		--bg-glass-light: rgba(20, 30, 50, 0.55);
		--text-primary: #f0f6fc;
		--text-secondary: #9ca3af;
		--text-muted: #6b7280;
		--status-success: #00ffaa;
		--status-warning: #ffd700;
		--status-error: #ff3366;
		--glass-border: rgba(0, 245, 255, 0.15);
		--glass-border-hover: rgba(0, 245, 255, 0.35);
		--glass-blur: 20px;
		--radius-sm: 6px;
		--radius-md: 10px;
		--radius-lg: 16px;
		--gradient-primary: linear-gradient(135deg, #00f5ff 0%, #bf00ff 100%);
	}

	.iterative-analysis-page.ready {
		opacity: 1;
		transform: translateY(0);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   PA-TACENG Glassmorphism Overrides for PA-DIAG
	   ═══════════════════════════════════════════════════════════════════════════ */

	/* App Container */
	.iterative-analysis-page :global(.app-container) {
		min-height: calc(100vh - 2rem);
		background: transparent !important;
	}

	/* Hide PA-DIAG header since we're in PA-TACENG context */
	.iterative-analysis-page :global(.app-header) {
		display: none !important;
	}

	/* Hide particles - PA-TACENG has its own ambient effects */
	.iterative-analysis-page :global(.particles) {
		display: none !important;
	}

	/* Connection Panel - original SSH connection UI restored */

	/* App Body - Adjust for no header */
	.iterative-analysis-page :global(.app-body) {
		padding-top: 1rem;
		height: calc(100vh - 2rem);
	}

	/* ─────────────────────────────────────────────────────────────────────────────
	   Sidebar Glassmorphism
	   ───────────────────────────────────────────────────────────────────────────── */

	.iterative-analysis-page :global(.sidebar) {
		background: rgba(10, 15, 30, 0.65) !important;
		backdrop-filter: blur(20px) !important;
		-webkit-backdrop-filter: blur(20px) !important;
		border-right: 1px solid rgba(0, 245, 255, 0.15) !important;
		box-shadow:
			4px 0 30px rgba(0, 0, 0, 0.3),
			inset -1px 0 0 rgba(0, 245, 255, 0.1) !important;
	}

	/* Panels - Glassmorphism Cards */
	.iterative-analysis-page :global(.panel) {
		background: rgba(10, 15, 30, 0.5) !important;
		border: 1px solid rgba(0, 245, 255, 0.12) !important;
		border-radius: 12px !important;
		backdrop-filter: blur(15px) !important;
		-webkit-backdrop-filter: blur(15px) !important;
		overflow: hidden;
		position: relative;
	}

	.iterative-analysis-page :global(.panel)::before {
		content: '';
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 1px;
		background: linear-gradient(90deg, transparent 0%, rgba(0, 245, 255, 0.4) 50%, transparent 100%);
		opacity: 0.6;
	}

	.iterative-analysis-page :global(.panel.connected) {
		border-color: rgba(0, 255, 170, 0.25) !important;
	}

	.iterative-analysis-page :global(.panel.connected)::before {
		background: linear-gradient(90deg, transparent 0%, rgba(0, 255, 170, 0.5) 50%, transparent 100%);
	}

	.iterative-analysis-page :global(.panel-header) {
		background: rgba(0, 0, 0, 0.2) !important;
		border-bottom: 1px solid rgba(255, 255, 255, 0.05) !important;
		transition: all 0.3s ease !important;
	}

	.iterative-analysis-page :global(.panel-header:hover) {
		background: rgba(0, 245, 255, 0.05) !important;
	}

	.iterative-analysis-page :global(.panel-header h3) {
		color: var(--text-primary) !important;
		font-weight: 600 !important;
		letter-spacing: 0.02em !important;
	}

	.iterative-analysis-page :global(.panel-icon) {
		background: rgba(0, 245, 255, 0.15) !important;
		border: 1px solid rgba(0, 245, 255, 0.25) !important;
		box-shadow: 0 0 15px rgba(0, 245, 255, 0.2) !important;
	}

	.iterative-analysis-page :global(.panel-status) {
		backdrop-filter: blur(10px) !important;
	}

	.iterative-analysis-page :global(.panel-status.success) {
		background: rgba(0, 255, 170, 0.15) !important;
		border: 1px solid rgba(0, 255, 170, 0.3) !important;
		color: var(--status-success) !important;
		box-shadow: 0 0 10px rgba(0, 255, 170, 0.2) !important;
	}

	.iterative-analysis-page :global(.panel-status.warning) {
		background: rgba(255, 215, 0, 0.15) !important;
		border: 1px solid rgba(255, 215, 0, 0.3) !important;
		color: var(--status-warning) !important;
		box-shadow: 0 0 10px rgba(255, 215, 0, 0.2) !important;
	}

	/* ─────────────────────────────────────────────────────────────────────────────
	   Form Inputs - Glassmorphism Style
	   ───────────────────────────────────────────────────────────────────────────── */

	.iterative-analysis-page :global(input),
	.iterative-analysis-page :global(select) {
		background: rgba(10, 15, 30, 0.65) !important;
		border: 1px solid rgba(0, 245, 255, 0.15) !important;
		border-radius: 8px !important;
		color: var(--text-primary) !important;
		backdrop-filter: blur(10px) !important;
		-webkit-backdrop-filter: blur(10px) !important;
		transition: all 0.3s cubic-bezier(0.19, 1, 0.22, 1) !important;
	}

	.iterative-analysis-page :global(input:hover),
	.iterative-analysis-page :global(select:hover) {
		border-color: rgba(0, 245, 255, 0.3) !important;
		background: rgba(20, 30, 50, 0.55) !important;
	}

	.iterative-analysis-page :global(input:focus),
	.iterative-analysis-page :global(select:focus) {
		outline: none !important;
		border-color: var(--neon-cyan) !important;
		box-shadow:
			0 0 0 3px rgba(0, 245, 255, 0.15),
			0 0 20px rgba(0, 245, 255, 0.3),
			inset 0 0 20px rgba(0, 245, 255, 0.05) !important;
	}

	.iterative-analysis-page :global(input::placeholder) {
		color: var(--text-muted) !important;
	}

	.iterative-analysis-page :global(label) {
		color: var(--text-secondary) !important;
		font-weight: 500 !important;
		letter-spacing: 0.02em !important;
	}

	/* ─────────────────────────────────────────────────────────────────────────────
	   Buttons - Neon Glow Effects
	   ───────────────────────────────────────────────────────────────────────────── */

	.iterative-analysis-page :global(.btn-primary) {
		background: linear-gradient(135deg, #00d4ff 0%, #00f5ff 100%) !important;
		color: var(--bg-primary) !important;
		border: none !important;
		border-radius: 8px !important;
		font-weight: 600 !important;
		letter-spacing: 0.025em !important;
		box-shadow:
			0 0 20px rgba(0, 245, 255, 0.4),
			0 0 40px rgba(0, 245, 255, 0.2),
			inset 0 1px 0 rgba(255, 255, 255, 0.2) !important;
		transition: all 0.3s cubic-bezier(0.19, 1, 0.22, 1) !important;
		position: relative;
		overflow: hidden;
	}

	.iterative-analysis-page :global(.btn-primary::before) {
		content: '';
		position: absolute;
		top: 0;
		left: -100%;
		width: 100%;
		height: 100%;
		background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.4), transparent);
		transition: left 0.5s ease;
	}

	.iterative-analysis-page :global(.btn-primary:hover) {
		transform: translateY(-2px) !important;
		box-shadow:
			0 0 30px rgba(0, 245, 255, 0.6),
			0 0 60px rgba(0, 245, 255, 0.3),
			0 10px 40px rgba(0, 245, 255, 0.2),
			inset 0 1px 0 rgba(255, 255, 255, 0.3) !important;
	}

	.iterative-analysis-page :global(.btn-primary:hover::before) {
		left: 100%;
	}

	.iterative-analysis-page :global(.btn-primary:active) {
		transform: translateY(0) !important;
	}

	.iterative-analysis-page :global(.btn-primary:disabled) {
		opacity: 0.5 !important;
		cursor: not-allowed !important;
		box-shadow: none !important;
	}

	.iterative-analysis-page :global(.btn-secondary) {
		background: rgba(10, 15, 30, 0.65) !important;
		color: var(--neon-cyan) !important;
		border: 1px solid var(--neon-cyan) !important;
		border-radius: 8px !important;
		backdrop-filter: blur(10px) !important;
		-webkit-backdrop-filter: blur(10px) !important;
		box-shadow:
			0 0 15px rgba(0, 245, 255, 0.15),
			inset 0 0 20px rgba(0, 245, 255, 0.05) !important;
		transition: all 0.3s cubic-bezier(0.19, 1, 0.22, 1) !important;
		position: relative;
		overflow: hidden;
	}

	.iterative-analysis-page :global(.btn-secondary::before) {
		content: '';
		position: absolute;
		inset: 0;
		background: linear-gradient(135deg, var(--neon-cyan) 0%, var(--neon-magenta) 100%);
		opacity: 0;
		transition: opacity 0.3s ease;
		z-index: -1;
	}

	.iterative-analysis-page :global(.btn-secondary:hover) {
		color: var(--bg-primary) !important;
		border-color: transparent !important;
		box-shadow:
			0 0 25px rgba(0, 245, 255, 0.4),
			0 0 50px rgba(191, 0, 255, 0.2) !important;
	}

	.iterative-analysis-page :global(.btn-secondary:hover::before) {
		opacity: 1;
	}

	.iterative-analysis-page :global(.btn-danger) {
		background: linear-gradient(135deg, #ff3366 0%, #ff0044 100%) !important;
		color: white !important;
		border: none !important;
		border-radius: 8px !important;
		box-shadow:
			0 0 20px rgba(255, 51, 102, 0.4),
			0 0 40px rgba(255, 51, 102, 0.2) !important;
	}

	.iterative-analysis-page :global(.btn-danger:hover) {
		transform: translateY(-2px) !important;
		box-shadow:
			0 0 30px rgba(255, 51, 102, 0.6),
			0 0 60px rgba(255, 51, 102, 0.3),
			0 10px 40px rgba(255, 51, 102, 0.2) !important;
	}

	/* Iteration Control Buttons */
	.iterative-analysis-page :global(.iter-btn) {
		background: rgba(0, 245, 255, 0.1) !important;
		border: 1px solid rgba(0, 245, 255, 0.25) !important;
		color: var(--neon-cyan) !important;
		transition: all 0.2s ease !important;
	}

	.iterative-analysis-page :global(.iter-btn:hover) {
		background: rgba(0, 245, 255, 0.2) !important;
		border-color: var(--neon-cyan) !important;
		box-shadow: 0 0 15px rgba(0, 245, 255, 0.3) !important;
	}

	/* ─────────────────────────────────────────────────────────────────────────────
	   Mode Switcher
	   ───────────────────────────────────────────────────────────────────────────── */

	.iterative-analysis-page :global(.mode-switcher) {
		background: rgba(0, 0, 0, 0.3) !important;
		border: 1px solid rgba(0, 245, 255, 0.1) !important;
		border-radius: 10px !important;
		backdrop-filter: blur(10px) !important;
	}

	.iterative-analysis-page :global(.mode-btn) {
		background: transparent !important;
		color: var(--text-muted) !important;
		border-radius: 8px !important;
		transition: all 0.3s ease !important;
	}

	.iterative-analysis-page :global(.mode-btn:hover:not(:disabled)) {
		background: rgba(0, 245, 255, 0.1) !important;
		color: var(--text-primary) !important;
	}

	.iterative-analysis-page :global(.mode-btn.active) {
		background: linear-gradient(135deg, rgba(0, 245, 255, 0.2) 0%, rgba(191, 0, 255, 0.15) 100%) !important;
		color: var(--neon-cyan) !important;
		border: 1px solid rgba(0, 245, 255, 0.3) !important;
		box-shadow: 0 0 15px rgba(0, 245, 255, 0.2) !important;
	}

	.iterative-analysis-page :global(.mode-data-indicator) {
		background: var(--neon-cyan) !important;
		box-shadow: 0 0 8px var(--neon-cyan) !important;
	}

	/* ─────────────────────────────────────────────────────────────────────────────
	   Progress Bar
	   ───────────────────────────────────────────────────────────────────────────── */

	.iterative-analysis-page :global(.progress-bar) {
		background: rgba(0, 0, 0, 0.3) !important;
		border-radius: 10px !important;
		overflow: hidden;
	}

	.iterative-analysis-page :global(.progress-fill) {
		background: linear-gradient(90deg, var(--neon-cyan) 0%, var(--neon-magenta) 100%) !important;
		box-shadow: 0 0 20px rgba(0, 245, 255, 0.5) !important;
		position: relative;
	}

	.iterative-analysis-page :global(.progress-glow) {
		position: absolute;
		top: 0;
		right: 0;
		width: 50px;
		height: 100%;
		background: linear-gradient(90deg, transparent, rgba(255, 255, 255, 0.4));
		animation: progressShimmer 1.5s ease-in-out infinite;
	}

	@keyframes progressShimmer {
		0% { transform: translateX(-50px); }
		100% { transform: translateX(50px); }
	}

	.iterative-analysis-page :global(.phase-badge) {
		background: rgba(0, 245, 255, 0.15) !important;
		border: 1px solid rgba(0, 245, 255, 0.3) !important;
		color: var(--neon-cyan) !important;
		box-shadow: 0 0 10px rgba(0, 245, 255, 0.2) !important;
	}

	/* ─────────────────────────────────────────────────────────────────────────────
	   Status Badges
	   ───────────────────────────────────────────────────────────────────────────── */

	.iterative-analysis-page :global(.status-badge) {
		backdrop-filter: blur(10px) !important;
		border-radius: 20px !important;
	}

	.iterative-analysis-page :global(.status-badge.connected) {
		background: rgba(0, 255, 170, 0.15) !important;
		border: 1px solid rgba(0, 255, 170, 0.3) !important;
		box-shadow: 0 0 15px rgba(0, 255, 170, 0.2) !important;
	}

	.iterative-analysis-page :global(.status-badge.connected .status-dot) {
		background: var(--status-success) !important;
		box-shadow: 0 0 10px var(--status-success) !important;
	}

	.iterative-analysis-page :global(.status-badge.offline) {
		background: rgba(107, 114, 128, 0.15) !important;
		border: 1px solid rgba(107, 114, 128, 0.3) !important;
	}

	/* ─────────────────────────────────────────────────────────────────────────────
	   Main Content Area
	   ───────────────────────────────────────────────────────────────────────────── */

	.iterative-analysis-page :global(.main-content) {
		background: transparent !important;
	}

	.iterative-analysis-page :global(.results-panel) {
		background: rgba(10, 15, 30, 0.5) !important;
		border: 1px solid rgba(0, 245, 255, 0.12) !important;
		border-radius: 16px !important;
		backdrop-filter: blur(20px) !important;
		-webkit-backdrop-filter: blur(20px) !important;
		position: relative;
	}

	.iterative-analysis-page :global(.results-panel)::before {
		content: '';
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 1px;
		background: linear-gradient(90deg, transparent 0%, rgba(0, 245, 255, 0.4) 50%, transparent 100%);
	}

	.iterative-analysis-page :global(.results-header) {
		background: rgba(0, 0, 0, 0.2) !important;
		border-bottom: 1px solid rgba(255, 255, 255, 0.05) !important;
	}

	.iterative-analysis-page :global(.section-header) {
		color: var(--neon-cyan) !important;
		border-bottom-color: rgba(0, 245, 255, 0.2) !important;
	}

	/* Command Items */
	.iterative-analysis-page :global(.command-item) {
		background: rgba(0, 0, 0, 0.2) !important;
		border: 1px solid rgba(255, 255, 255, 0.05) !important;
		border-radius: 8px !important;
		transition: all 0.3s ease !important;
	}

	.iterative-analysis-page :global(.command-item:hover) {
		background: rgba(0, 245, 255, 0.05) !important;
		border-color: rgba(0, 245, 255, 0.2) !important;
		transform: translateX(4px);
	}

	.iterative-analysis-page :global(.command-item.selected) {
		background: rgba(0, 245, 255, 0.1) !important;
		border-color: rgba(0, 245, 255, 0.4) !important;
		box-shadow: 0 0 20px rgba(0, 245, 255, 0.15) !important;
	}

	.iterative-analysis-page :global(.command-item.success .status-indicator) {
		background: var(--status-success) !important;
		box-shadow: 0 0 8px var(--status-success) !important;
	}

	.iterative-analysis-page :global(.command-item.failed .status-indicator) {
		background: var(--status-error) !important;
		box-shadow: 0 0 8px var(--status-error) !important;
	}

	/* ─────────────────────────────────────────────────────────────────────────────
	   Detail Panel
	   ───────────────────────────────────────────────────────────────────────────── */

	.iterative-analysis-page :global(.detail-panel) {
		background: rgba(10, 15, 30, 0.7) !important;
		border-left: 1px solid rgba(0, 245, 255, 0.15) !important;
		backdrop-filter: blur(20px) !important;
		-webkit-backdrop-filter: blur(20px) !important;
	}

	.iterative-analysis-page :global(.detail-header) {
		background: rgba(0, 0, 0, 0.3) !important;
		border-bottom: 1px solid rgba(0, 245, 255, 0.15) !important;
	}

	.iterative-analysis-page :global(.output-content) {
		background: rgba(0, 0, 0, 0.3) !important;
		border: 1px solid rgba(0, 245, 255, 0.1) !important;
		border-radius: 10px !important;
	}

	.iterative-analysis-page :global(.output-content pre) {
		color: var(--text-primary) !important;
	}

	/* ─────────────────────────────────────────────────────────────────────────────
	   Analysis Dashboard V2
	   ───────────────────────────────────────────────────────────────────────────── */

	.iterative-analysis-page :global(.analysis-dashboard-v2) {
		background: transparent !important;
	}

	.iterative-analysis-page :global(.dashboard-section) {
		background: rgba(10, 15, 30, 0.5) !important;
		border: 1px solid rgba(0, 245, 255, 0.12) !important;
		border-radius: 14px !important;
		backdrop-filter: blur(15px) !important;
		-webkit-backdrop-filter: blur(15px) !important;
		position: relative;
		overflow: hidden;
	}

	.iterative-analysis-page :global(.dashboard-section)::before {
		content: '';
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 1px;
		background: linear-gradient(90deg, transparent 0%, rgba(0, 245, 255, 0.4) 50%, transparent 100%);
	}

	.iterative-analysis-page :global(.dashboard-section h3) {
		color: var(--text-primary) !important;
		border-bottom-color: rgba(0, 245, 255, 0.15) !important;
	}

	/* Metric Cards */
	.iterative-analysis-page :global(.metric-analysis-card) {
		background: rgba(0, 0, 0, 0.25) !important;
		border: 1px solid rgba(255, 255, 255, 0.06) !important;
		border-radius: 12px !important;
		transition: all 0.3s ease !important;
	}

	.iterative-analysis-page :global(.metric-analysis-card:hover) {
		background: rgba(0, 245, 255, 0.05) !important;
		border-color: rgba(0, 245, 255, 0.2) !important;
		transform: translateY(-2px);
		box-shadow: 0 10px 30px rgba(0, 0, 0, 0.3) !important;
	}

	.iterative-analysis-page :global(.metric-analysis-card.healthy) {
		border-left: 3px solid var(--status-success) !important;
	}

	.iterative-analysis-page :global(.metric-analysis-card.warning) {
		border-left: 3px solid var(--status-warning) !important;
	}

	.iterative-analysis-page :global(.metric-analysis-card.critical) {
		border-left: 3px solid var(--status-error) !important;
	}

	/* Health Score */
	.iterative-analysis-page :global(.health-score-ring) {
		filter: drop-shadow(0 0 10px currentColor);
	}

	.iterative-analysis-page :global(.score-value) {
		text-shadow: 0 0 20px currentColor;
	}

	/* TAC Escalation */
	.iterative-analysis-page :global(.tac-section) {
		background: rgba(255, 51, 102, 0.08) !important;
		border: 1px solid rgba(255, 51, 102, 0.2) !important;
	}

	.iterative-analysis-page :global(.tac-section.escalation-recommended) {
		animation: tacPulse 2s ease-in-out infinite;
	}

	@keyframes tacPulse {
		0%, 100% { box-shadow: 0 0 20px rgba(255, 51, 102, 0.2); }
		50% { box-shadow: 0 0 40px rgba(255, 51, 102, 0.4); }
	}

	/* ─────────────────────────────────────────────────────────────────────────────
	   Export Panel
	   ───────────────────────────────────────────────────────────────────────────── */

	.iterative-analysis-page :global(.export-format-options) {
		background: rgba(0, 0, 0, 0.2) !important;
		border-radius: 10px !important;
	}

	.iterative-analysis-page :global(.format-option) {
		background: rgba(0, 0, 0, 0.2) !important;
		border: 1px solid rgba(255, 255, 255, 0.08) !important;
		border-radius: 8px !important;
		transition: all 0.3s ease !important;
	}

	.iterative-analysis-page :global(.format-option:hover) {
		border-color: rgba(0, 245, 255, 0.3) !important;
		background: rgba(0, 245, 255, 0.05) !important;
	}

	.iterative-analysis-page :global(.format-option.selected) {
		border-color: var(--neon-cyan) !important;
		background: rgba(0, 245, 255, 0.1) !important;
		box-shadow: 0 0 15px rgba(0, 245, 255, 0.2) !important;
	}

	/* ─────────────────────────────────────────────────────────────────────────────
	   Connection History Dropdown
	   ───────────────────────────────────────────────────────────────────────────── */

	.iterative-analysis-page :global(.connection-history-dropdown) {
		background: rgba(10, 15, 30, 0.95) !important;
		border: 1px solid rgba(0, 245, 255, 0.2) !important;
		border-radius: 10px !important;
		backdrop-filter: blur(20px) !important;
		-webkit-backdrop-filter: blur(20px) !important;
		box-shadow:
			0 10px 40px rgba(0, 0, 0, 0.5),
			0 0 20px rgba(0, 245, 255, 0.1) !important;
	}

	.iterative-analysis-page :global(.history-item) {
		border-bottom-color: rgba(255, 255, 255, 0.05) !important;
		transition: all 0.2s ease !important;
	}

	.iterative-analysis-page :global(.history-item:hover) {
		background: rgba(0, 245, 255, 0.08) !important;
	}

	.iterative-analysis-page :global(.history-item.pinned) {
		background: rgba(255, 215, 0, 0.05) !important;
	}

	/* ─────────────────────────────────────────────────────────────────────────────
	   Settings Modal
	   ───────────────────────────────────────────────────────────────────────────── */

	.iterative-analysis-page :global(.settings-overlay) {
		background: rgba(0, 0, 0, 0.7) !important;
		backdrop-filter: blur(5px) !important;
	}

	.iterative-analysis-page :global(.settings-modal) {
		background: rgba(13, 19, 32, 0.95) !important;
		border: 1px solid rgba(0, 245, 255, 0.2) !important;
		border-radius: 16px !important;
		backdrop-filter: blur(30px) !important;
		-webkit-backdrop-filter: blur(30px) !important;
		box-shadow:
			0 25px 80px rgba(0, 0, 0, 0.6),
			0 0 40px rgba(0, 245, 255, 0.1),
			inset 0 1px 0 rgba(255, 255, 255, 0.05) !important;
	}

	.iterative-analysis-page :global(.settings-modal)::before {
		content: '';
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 1px;
		background: linear-gradient(90deg, transparent 0%, rgba(0, 245, 255, 0.5) 50%, transparent 100%);
	}

	.iterative-analysis-page :global(.settings-tabs button) {
		background: transparent !important;
		color: var(--text-muted) !important;
		transition: all 0.3s ease !important;
	}

	.iterative-analysis-page :global(.settings-tabs button:hover) {
		color: var(--text-primary) !important;
		background: rgba(0, 245, 255, 0.1) !important;
	}

	.iterative-analysis-page :global(.settings-tabs button.active) {
		color: var(--neon-cyan) !important;
		background: rgba(0, 245, 255, 0.15) !important;
		border-color: rgba(0, 245, 255, 0.3) !important;
	}

	/* Theme Cards */
	.iterative-analysis-page :global(.theme-card) {
		border: 2px solid rgba(255, 255, 255, 0.08) !important;
		border-radius: 10px !important;
		transition: all 0.3s ease !important;
	}

	.iterative-analysis-page :global(.theme-card:hover) {
		border-color: rgba(0, 245, 255, 0.3) !important;
		transform: translateY(-2px);
	}

	.iterative-analysis-page :global(.theme-card.selected) {
		border-color: var(--neon-cyan) !important;
		box-shadow: 0 0 20px rgba(0, 245, 255, 0.3) !important;
	}

	/* ─────────────────────────────────────────────────────────────────────────────
	   Error & Alert Styles
	   ───────────────────────────────────────────────────────────────────────────── */

	.iterative-analysis-page :global(.error-alert) {
		background: rgba(255, 51, 102, 0.1) !important;
		border: 1px solid rgba(255, 51, 102, 0.3) !important;
		border-radius: 8px !important;
		color: var(--status-error) !important;
	}

	.iterative-analysis-page :global(.success-alert) {
		background: rgba(0, 255, 170, 0.1) !important;
		border: 1px solid rgba(0, 255, 170, 0.3) !important;
		color: var(--status-success) !important;
	}

	/* ─────────────────────────────────────────────────────────────────────────────
	   Spinner
	   ───────────────────────────────────────────────────────────────────────────── */

	.iterative-analysis-page :global(.spinner) {
		border-color: rgba(0, 245, 255, 0.2) !important;
		border-top-color: var(--neon-cyan) !important;
		box-shadow: 0 0 15px rgba(0, 245, 255, 0.3) !important;
	}

	/* ─────────────────────────────────────────────────────────────────────────────
	   Scrollbar Styling
	   ───────────────────────────────────────────────────────────────────────────── */

	.iterative-analysis-page :global(::-webkit-scrollbar) {
		width: 8px;
		height: 8px;
	}

	.iterative-analysis-page :global(::-webkit-scrollbar-track) {
		background: rgba(0, 0, 0, 0.2);
		border-radius: 4px;
	}

	.iterative-analysis-page :global(::-webkit-scrollbar-thumb) {
		background: linear-gradient(180deg, var(--neon-cyan), var(--neon-magenta));
		border-radius: 4px;
		box-shadow: 0 0 8px rgba(0, 245, 255, 0.3);
	}

	.iterative-analysis-page :global(::-webkit-scrollbar-thumb:hover) {
		background: linear-gradient(180deg, #00f5ff, #bf00ff);
		box-shadow: 0 0 12px rgba(0, 245, 255, 0.5);
	}

	/* ─────────────────────────────────────────────────────────────────────────────
	   Empty State
	   ───────────────────────────────────────────────────────────────────────────── */

	.iterative-analysis-page :global(.empty-state) {
		color: var(--text-muted) !important;
	}

	.iterative-analysis-page :global(.empty-state svg) {
		color: rgba(0, 245, 255, 0.3) !important;
	}

	.iterative-analysis-page :global(.welcome-card) {
		background: rgba(10, 15, 30, 0.5) !important;
		border: 1px solid rgba(0, 245, 255, 0.15) !important;
		border-radius: 16px !important;
		backdrop-filter: blur(15px) !important;
	}

	.iterative-analysis-page :global(.welcome-card)::before {
		content: '';
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 1px;
		background: linear-gradient(90deg, transparent 0%, rgba(0, 245, 255, 0.4) 50%, transparent 100%);
	}
</style>
