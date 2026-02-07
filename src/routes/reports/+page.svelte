<script lang="ts">
	import { onMount } from 'svelte';
	import { fly, fade, slide, scale } from 'svelte/transition';
	import { cubicOut, backOut, elasticOut } from 'svelte/easing';
	import { flip } from 'svelte/animate';
	import { 
		FileText, Download, Calendar, Filter, ChevronRight, FileJson, Table, File,
		FileOutput, Check, X, Trash2, Clock, HardDrive, Sparkles, Link2, Settings,
		Mail, MessageSquare, TicketCheck, Send, Loader2, CheckCircle2, AlertCircle
	} from 'lucide-svelte';
	import NeonButton from '$components/atoms/NeonButton.svelte';
	import GlowText from '$components/atoms/GlowText.svelte';
	import StatusBadge from '$components/atoms/StatusBadge.svelte';
	import { generatePdfReport, generateExcelReport, generateJsonReport } from '$api/commands';

	interface Report {
		id: string;
		name: string;
		type: 'pdf' | 'excel' | 'json';
		createdAt: string;
		size: string;
		status: 'completed' | 'generating' | 'failed';
		sessionName?: string;
	}

	let reports = $state<Report[]>([]);

	let isGenerating = $state(false);
	let selectedReportType = $state<'pdf' | 'excel' | 'json'>('pdf');
	let pageReady = $state(false);

	// Section checkboxes
	let includeSections = $state({
		executiveSummary: true,
		healthScore: true,
		allFindings: true,
		recommendations: true,
		rawOutput: false
	});

	onMount(() => {
		setTimeout(() => pageReady = true, 100);
	});

	const reportTypes = [
		{
			id: 'pdf' as const,
			name: 'PDF Report',
			description: 'Full diagnostic report with charts and findings',
			icon: FileText,
			color: '#ff3366',
			gradient: 'linear-gradient(135deg, #ff3366 0%, #ff6b6b 100%)'
		},
		{
			id: 'excel' as const,
			name: 'Excel Export',
			description: 'Tabular data export for analysis',
			icon: Table,
			color: '#00ffaa',
			gradient: 'linear-gradient(135deg, #00ffaa 0%, #00d4aa 100%)'
		},
		{
			id: 'json' as const,
			name: 'JSON Export',
			description: 'Raw data export for integration',
			icon: FileJson,
			color: '#ffaa00',
			gradient: 'linear-gradient(135deg, #ffaa00 0%, #ff8800 100%)'
		}
	];

	const integrations = [
		{
			id: 'servicenow',
			name: 'ServiceNow',
			icon: TicketCheck,
			color: '#62d377',
			status: 'Not configured'
		},
		{
			id: 'jira',
			name: 'Jira',
			icon: CheckCircle2,
			color: '#0052cc',
			status: 'Not configured'
		},
		{
			id: 'slack',
			name: 'Slack',
			icon: MessageSquare,
			color: '#e01e5a',
			status: 'Not configured'
		},
		{
			id: 'email',
			name: 'Email',
			icon: Mail,
			color: '#00d4ff',
			status: 'Not configured'
		}
	];

	function getTypeIcon(type: string) {
		switch (type) {
			case 'pdf': return FileText;
			case 'excel': return Table;
			case 'json': return FileJson;
			default: return File;
		}
	}

	function getTypeConfig(type: string) {
		return reportTypes.find(t => t.id === type) || reportTypes[0];
	}

	function formatDate(dateString: string): string {
		return new Date(dateString).toLocaleDateString('en-US', {
			month: 'short',
			day: 'numeric',
			year: 'numeric',
			hour: '2-digit',
			minute: '2-digit'
		});
	}

	function formatRelativeTime(dateString: string): string {
		const now = Date.now();
		const then = new Date(dateString).getTime();
		const diff = now - then;
		
		if (diff < 60000) return 'Just now';
		if (diff < 3600000) return `${Math.floor(diff / 60000)}m ago`;
		if (diff < 86400000) return `${Math.floor(diff / 3600000)}h ago`;
		return `${Math.floor(diff / 86400000)}d ago`;
	}

	async function generateReport() {
		isGenerating = true;

		const typeConfig = getTypeConfig(selectedReportType);
		const newReport: Report = {
			id: Date.now().toString(),
			name: `${typeConfig.name} - ${new Date().toLocaleDateString()}`,
			type: selectedReportType,
			createdAt: new Date().toISOString(),
			size: 'Generating...',
			status: 'generating'
		};

		reports = [newReport, ...reports];

		try {
			await new Promise(resolve => setTimeout(resolve, 2500));
			
			reports = reports.map(r =>
				r.id === newReport.id
					? { ...r, status: 'completed' as const, size: '1.2 MB' }
					: r
			);
		} catch (e) {
			reports = reports.map(r =>
				r.id === newReport.id
					? { ...r, status: 'failed' as const, size: 'Error' }
					: r
			);
		} finally {
			isGenerating = false;
		}
	}

	function downloadReport(report: Report) {
		console.log('Downloading report:', report.id);
	}

	function deleteReport(report: Report) {
		reports = reports.filter(r => r.id !== report.id);
	}

	let selectedSectionCount = $derived(
		Object.values(includeSections).filter(Boolean).length
	);
</script>

<div class="reports-page" class:ready={pageReady}>
	<!-- Ambient Background -->
	<div class="ambient-layer">
		<div class="ambient-orb orb-1"></div>
		<div class="ambient-orb orb-2"></div>
		<div class="grid-overlay"></div>
	</div>

	<!-- Header -->
	<header class="page-header glass-panel racing-trail">
		<div class="header-left">
			<div class="title-row">
				<div class="icon-wrapper pulse-glow">
					<FileOutput size={28} strokeWidth={1.5} />
				</div>
				<div class="title-content">
					<GlowText as="h1" color="cyan" size="2xl">Reports</GlowText>
					<p class="subtitle">Generate and export diagnostic reports</p>
				</div>
			</div>
		</div>
		<div class="header-stats">
			<div class="stat-pill">
				<span class="stat-value">{reports.length}</span>
				<span class="stat-label">Reports</span>
			</div>
			<div class="stat-pill">
				<span class="stat-value">{reports.filter(r => r.status === 'completed').length}</span>
				<span class="stat-label">Completed</span>
			</div>
		</div>
	</header>

	<!-- Main Content Grid -->
	<div class="main-content">
		<!-- Generator Panel -->
		<section class="generator-panel glass-panel">
			<div class="panel-header">
				<div class="panel-title-row">
					<Sparkles size={20} />
					<h2>Generate New Report</h2>
				</div>
				<span class="type-indicator" style="--type-color: {getTypeConfig(selectedReportType).color}">
					{selectedReportType.toUpperCase()}
				</span>
			</div>

			<!-- Report Type Selection -->
			<div class="report-types">
				{#each reportTypes as type, i}
					<button
						class="type-card"
						class:selected={selectedReportType === type.id}
						style="
							--type-color: {type.color};
							--type-gradient: {type.gradient};
							animation-delay: {i * 100}ms;
						"
						onclick={() => selectedReportType = type.id}
					>
						<div class="type-icon">
							<svelte:component this={type.icon} size={24} />
						</div>
						<div class="type-info">
							<span class="type-name">{type.name}</span>
							<span class="type-description">{type.description}</span>
						</div>
						<div class="type-selector">
							{#if selectedReportType === type.id}
								<div class="check-circle" transition:scale={{ duration: 200, easing: backOut }}>
									<Check size={14} strokeWidth={3} />
								</div>
							{:else}
								<div class="empty-circle"></div>
							{/if}
						</div>
						{#if selectedReportType === type.id}
							<div class="selected-glow"></div>
						{/if}
					</button>
				{/each}
			</div>

			<!-- Options Section -->
			<div class="options-section">
				<div class="options-header">
					<span class="options-title">Include Sections</span>
					<span class="options-count">{selectedSectionCount} selected</span>
				</div>
				
				<div class="checkbox-grid">
					<label class="checkbox-item" class:checked={includeSections.executiveSummary}>
						<input type="checkbox" bind:checked={includeSections.executiveSummary} />
						<span class="checkbox-visual">
							{#if includeSections.executiveSummary}
								<Check size={12} strokeWidth={3} />
							{/if}
						</span>
						<span class="checkbox-label">Executive Summary</span>
					</label>
					
					<label class="checkbox-item" class:checked={includeSections.healthScore}>
						<input type="checkbox" bind:checked={includeSections.healthScore} />
						<span class="checkbox-visual">
							{#if includeSections.healthScore}
								<Check size={12} strokeWidth={3} />
							{/if}
						</span>
						<span class="checkbox-label">Health Score Analysis</span>
					</label>
					
					<label class="checkbox-item" class:checked={includeSections.allFindings}>
						<input type="checkbox" bind:checked={includeSections.allFindings} />
						<span class="checkbox-visual">
							{#if includeSections.allFindings}
								<Check size={12} strokeWidth={3} />
							{/if}
						</span>
						<span class="checkbox-label">All Findings</span>
					</label>
					
					<label class="checkbox-item" class:checked={includeSections.recommendations}>
						<input type="checkbox" bind:checked={includeSections.recommendations} />
						<span class="checkbox-visual">
							{#if includeSections.recommendations}
								<Check size={12} strokeWidth={3} />
							{/if}
						</span>
						<span class="checkbox-label">Recommendations</span>
					</label>
					
					<label class="checkbox-item" class:checked={includeSections.rawOutput}>
						<input type="checkbox" bind:checked={includeSections.rawOutput} />
						<span class="checkbox-visual">
							{#if includeSections.rawOutput}
								<Check size={12} strokeWidth={3} />
							{/if}
						</span>
						<span class="checkbox-label">Raw Command Output</span>
					</label>
				</div>
			</div>

			<!-- Generate Button -->
			<div class="generator-actions">
				<NeonButton
					variant="primary"
					onclick={generateReport}
					loading={isGenerating}
					disabled={isGenerating || selectedSectionCount === 0}
					fullWidth
				>
					{#if isGenerating}
						<Loader2 size={18} class="spin" />
						Generating Report...
					{:else}
						<Send size={18} />
						Generate {getTypeConfig(selectedReportType).name}
					{/if}
				</NeonButton>
			</div>
		</section>

		<!-- Reports List Panel -->
		<section class="reports-panel glass-panel">
			<div class="panel-header">
				<div class="panel-title-row">
					<Clock size={20} />
					<h2>Recent Reports</h2>
				</div>
				<span class="report-count">{reports.length} reports</span>
			</div>

			<div class="reports-list">
				{#each reports as report, i (report.id)}
					{@const config = getTypeConfig(report.type)}
					<div 
						class="report-card"
						class:generating={report.status === 'generating'}
						class:failed={report.status === 'failed'}
						style="--type-color: {config.color};"
						animate:flip={{ duration: 300 }}
						in:fly={{ y: 20, duration: 300, delay: i * 50, easing: cubicOut }}
						out:fade={{ duration: 200 }}
					>
						<!-- Type Indicator Edge -->
						<div class="type-edge"></div>
						
						<!-- Report Icon -->
						<div class="report-icon">
							{#if report.status === 'generating'}
								<Loader2 size={22} class="spin" />
							{:else if report.status === 'failed'}
								<AlertCircle size={22} />
							{:else}
								<svelte:component this={getTypeIcon(report.type)} size={22} />
							{/if}
						</div>

						<!-- Report Info -->
						<div class="report-info">
							<span class="report-name">{report.name}</span>
							<div class="report-meta">
								<span class="meta-item">
									<Calendar size={12} />
									{formatRelativeTime(report.createdAt)}
								</span>
								<span class="meta-divider">•</span>
								<span class="meta-item">
									<HardDrive size={12} />
									{report.size}
								</span>
								{#if report.sessionName}
									<span class="meta-divider">•</span>
									<span class="meta-item session">
										{report.sessionName}
									</span>
								{/if}
							</div>
						</div>

						<!-- Status -->
						<div class="report-status">
							{#if report.status === 'completed'}
								<span class="status-badge completed">
									<CheckCircle2 size={14} />
									Ready
								</span>
							{:else if report.status === 'generating'}
								<span class="status-badge generating">
									<Loader2 size={14} class="spin" />
									Generating
								</span>
							{:else}
								<span class="status-badge failed">
									<AlertCircle size={14} />
									Failed
								</span>
							{/if}
						</div>

						<!-- Actions -->
						<div class="report-actions">
							{#if report.status === 'completed'}
								<button 
									class="action-btn download"
									onclick={() => downloadReport(report)}
									aria-label="Download report"
								>
									<Download size={16} />
								</button>
							{/if}
							<button 
								class="action-btn delete"
								onclick={() => deleteReport(report)}
								aria-label="Delete report"
							>
								<Trash2 size={16} />
							</button>
						</div>

						{#if report.status === 'generating'}
							<div class="generating-overlay">
								<div class="progress-line"></div>
							</div>
						{/if}
					</div>
				{:else}
					<div class="empty-state" in:fade={{ duration: 300 }}>
						<div class="empty-icon-wrapper">
							<FileText size={56} strokeWidth={1} />
							<div class="empty-glow"></div>
						</div>
						<h3>No Reports Yet</h3>
						<p>Generate your first report using the panel on the left</p>
					</div>
				{/each}
			</div>
		</section>
	</div>

	<!-- Integrations Section -->
	<section class="integrations-section glass-panel">
		<div class="section-header">
			<div class="section-title-row">
				<Link2 size={20} />
				<h2>Export Integrations</h2>
			</div>
			<span class="integration-hint">Connect your tools to auto-export reports</span>
		</div>

		<div class="integrations-grid">
			{#each integrations as integration, i}
				<div 
					class="integration-card"
					style="
						--int-color: {integration.color};
						animation-delay: {i * 75}ms;
					"
				>
					<div class="integration-icon">
						<svelte:component this={integration.icon} size={22} />
					</div>
					<div class="integration-info">
						<span class="integration-name">{integration.name}</span>
						<span class="integration-status">{integration.status}</span>
					</div>
					<NeonButton variant="secondary" size="sm">
						<Settings size={14} />
						Configure
					</NeonButton>
				</div>
			{/each}
		</div>
	</section>
</div>

<style>
	/* ═══════════════════════════════════════════════════════════════════════════
	   Page Container
	   ═══════════════════════════════════════════════════════════════════════════ */
	
	.reports-page {
		position: relative;
		display: flex;
		flex-direction: column;
		gap: var(--space-6);
		min-height: 100%;
		opacity: 0;
		transform: translateY(20px);
		transition: all 0.6s var(--ease-luxury, cubic-bezier(0.19, 1, 0.22, 1));
	}

	.reports-page.ready {
		opacity: 1;
		transform: translateY(0);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Ambient Background
	   ═══════════════════════════════════════════════════════════════════════════ */

	.ambient-layer {
		position: fixed;
		inset: 0;
		pointer-events: none;
		z-index: -1;
		overflow: hidden;
	}

	.ambient-orb {
		position: absolute;
		border-radius: 50%;
		filter: blur(100px);
		opacity: 0.3;
		animation: ambientDrift 12s ease-in-out infinite;
	}

	.orb-1 {
		width: 500px;
		height: 500px;
		background: radial-gradient(circle, var(--neon-cyan, #00f5ff) 0%, transparent 70%);
		top: -150px;
		right: -150px;
	}

	.orb-2 {
		width: 400px;
		height: 400px;
		background: radial-gradient(circle, var(--neon-violet, #bf00ff) 0%, transparent 70%);
		bottom: -100px;
		left: -100px;
		animation-delay: -6s;
	}

	@keyframes ambientDrift {
		0%, 100% { 
			transform: translate(0, 0) scale(1);
			opacity: 0.25;
		}
		50% {
			transform: translate(30px, 20px) scale(1.1);
			opacity: 0.35;
		}
	}

	.grid-overlay {
		position: absolute;
		inset: 0;
		background-image: 
			linear-gradient(rgba(0, 245, 255, 0.02) 1px, transparent 1px),
			linear-gradient(90deg, rgba(0, 245, 255, 0.02) 1px, transparent 1px);
		background-size: 50px 50px;
		mask-image: radial-gradient(ellipse at center, black 0%, transparent 70%);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Glass Panel Base
	   ═══════════════════════════════════════════════════════════════════════════ */

	.glass-panel {
		background: var(--glass-bg, rgba(10, 15, 30, 0.65));
		border: 1px solid var(--glass-border, rgba(0, 245, 255, 0.15));
		border-radius: var(--radius-xl, 1rem);
		backdrop-filter: blur(var(--glass-blur, 20px));
		-webkit-backdrop-filter: blur(var(--glass-blur, 20px));
		position: relative;
		overflow: hidden;
	}

	.glass-panel::before {
		content: '';
		position: absolute;
		top: 0;
		left: 0;
		right: 0;
		height: 1px;
		background: linear-gradient(90deg, 
			transparent 0%, 
			var(--neon-cyan, #00f5ff) 20%, 
			var(--neon-violet, #bf00ff) 80%, 
			transparent 100%
		);
		opacity: 0.5;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Header
	   ═══════════════════════════════════════════════════════════════════════════ */

	.page-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		padding: var(--space-5) var(--space-6);
		gap: var(--space-6);
	}

	.header-left {
		display: flex;
		flex-direction: column;
		gap: var(--space-1);
	}

	.title-row {
		display: flex;
		align-items: center;
		gap: var(--space-4);
	}

	.icon-wrapper {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 52px;
		height: 52px;
		background: linear-gradient(135deg, 
			rgba(0, 245, 255, 0.15) 0%, 
			rgba(191, 0, 255, 0.1) 100%
		);
		border: 1px solid rgba(0, 245, 255, 0.3);
		border-radius: var(--radius-lg);
		color: var(--neon-cyan, #00f5ff);
	}

	.pulse-glow {
		animation: pulseGlow 3s ease-in-out infinite;
	}

	@keyframes pulseGlow {
		0%, 100% {
			box-shadow: 0 0 20px rgba(0, 245, 255, 0.2);
		}
		50% {
			box-shadow: 0 0 35px rgba(0, 245, 255, 0.4);
		}
	}

	.title-content {
		display: flex;
		flex-direction: column;
		gap: var(--space-1);
	}

	.subtitle {
		color: var(--text-tertiary, #64748b);
		font-size: var(--text-sm);
		margin: 0;
	}

	.header-stats {
		display: flex;
		gap: var(--space-3);
	}

	.stat-pill {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		padding: var(--space-2) var(--space-4);
		background: rgba(0, 245, 255, 0.05);
		border: 1px solid rgba(0, 245, 255, 0.15);
		border-radius: var(--radius-full);
	}

	.stat-pill .stat-value {
		font-size: var(--text-lg);
		font-weight: 700;
		color: var(--neon-cyan, #00f5ff);
	}

	.stat-pill .stat-label {
		font-size: var(--text-sm);
		color: var(--text-tertiary);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Main Content Grid
	   ═══════════════════════════════════════════════════════════════════════════ */

	.main-content {
		display: grid;
		grid-template-columns: 1fr 1.6fr;
		gap: var(--space-6);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Generator Panel
	   ═══════════════════════════════════════════════════════════════════════════ */

	.generator-panel {
		padding: var(--space-5);
		display: flex;
		flex-direction: column;
		gap: var(--space-5);
	}

	.panel-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}

	.panel-title-row {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		color: var(--neon-cyan, #00f5ff);
	}

	.panel-title-row h2 {
		font-size: var(--text-lg);
		font-weight: 600;
		margin: 0;
		color: var(--text-primary);
	}

	.type-indicator {
		padding: var(--space-1) var(--space-3);
		background: color-mix(in srgb, var(--type-color) 15%, transparent);
		border: 1px solid var(--type-color);
		border-radius: var(--radius-full);
		font-size: var(--text-xs);
		font-weight: 700;
		color: var(--type-color);
		letter-spacing: 0.05em;
	}

	/* Report Types */
	.report-types {
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
	}

	.type-card {
		position: relative;
		display: flex;
		align-items: center;
		gap: var(--space-4);
		padding: var(--space-4);
		background: var(--bg-secondary, #0f1424);
		border: 1px solid var(--border-secondary, rgba(255, 255, 255, 0.08));
		border-radius: var(--radius-lg);
		cursor: pointer;
		text-align: left;
		transition: all 0.3s var(--ease-luxury);
		overflow: hidden;
		opacity: 0;
		animation: fadeInUp 0.4s var(--ease-luxury) forwards;
	}

	@keyframes fadeInUp {
		from {
			opacity: 0;
			transform: translateY(10px);
		}
		to {
			opacity: 1;
			transform: translateY(0);
		}
	}

	.type-card:hover {
		border-color: var(--type-color);
		transform: translateX(4px);
	}

	.type-card.selected {
		border-color: var(--type-color);
		background: color-mix(in srgb, var(--type-color) 8%, var(--bg-secondary, #0f1424));
	}

	.selected-glow {
		position: absolute;
		inset: 0;
		background: radial-gradient(
			ellipse at top right,
			color-mix(in srgb, var(--type-color) 15%, transparent) 0%,
			transparent 70%
		);
		pointer-events: none;
	}

	.type-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 52px;
		height: 52px;
		background: color-mix(in srgb, var(--type-color) 15%, transparent);
		border: 1px solid color-mix(in srgb, var(--type-color) 30%, transparent);
		border-radius: var(--radius-md);
		color: var(--type-color);
		transition: all 0.3s ease;
	}

	.type-card.selected .type-icon {
		background: var(--type-gradient);
		border-color: transparent;
		color: var(--bg-primary, #0a0e1a);
		box-shadow: 0 0 25px color-mix(in srgb, var(--type-color) 40%, transparent);
	}

	.type-info {
		flex: 1;
		display: flex;
		flex-direction: column;
		gap: var(--space-1);
	}

	.type-name {
		font-size: var(--text-base);
		font-weight: 600;
		color: var(--text-primary);
	}

	.type-description {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
		line-height: 1.4;
	}

	.type-selector {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 28px;
		height: 28px;
	}

	.empty-circle {
		width: 20px;
		height: 20px;
		border: 2px solid var(--border-secondary);
		border-radius: 50%;
		transition: all 0.2s ease;
	}

	.type-card:hover .empty-circle {
		border-color: var(--type-color);
	}

	.check-circle {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 24px;
		height: 24px;
		background: var(--type-color);
		border-radius: 50%;
		color: var(--bg-primary);
	}

	/* Options Section */
	.options-section {
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
	}

	.options-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
	}

	.options-title {
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text-secondary);
	}

	.options-count {
		font-size: var(--text-xs);
		color: var(--neon-cyan);
		background: rgba(0, 245, 255, 0.1);
		padding: var(--space-1) var(--space-2);
		border-radius: var(--radius-full);
	}

	.checkbox-grid {
		display: flex;
		flex-direction: column;
		gap: var(--space-2);
	}

	.checkbox-item {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-2) var(--space-3);
		background: var(--bg-secondary);
		border: 1px solid var(--border-secondary);
		border-radius: var(--radius-md);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.checkbox-item:hover {
		border-color: rgba(0, 245, 255, 0.3);
		background: rgba(0, 245, 255, 0.03);
	}

	.checkbox-item.checked {
		border-color: rgba(0, 245, 255, 0.3);
		background: rgba(0, 245, 255, 0.05);
	}

	.checkbox-item input {
		display: none;
	}

	.checkbox-visual {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 20px;
		height: 20px;
		background: var(--bg-tertiary);
		border: 1px solid var(--border-secondary);
		border-radius: var(--radius-sm);
		color: var(--neon-cyan);
		transition: all 0.2s ease;
	}

	.checkbox-item.checked .checkbox-visual {
		background: var(--neon-cyan);
		border-color: var(--neon-cyan);
		color: var(--bg-primary);
	}

	.checkbox-label {
		font-size: var(--text-sm);
		color: var(--text-primary);
	}

	/* Generator Actions */
	.generator-actions {
		margin-top: auto;
		padding-top: var(--space-4);
		border-top: 1px solid var(--border-secondary);
	}

	/* Spinning animation */
	:global(.spin) {
		animation: spin 1s linear infinite;
	}

	@keyframes spin {
		to { transform: rotate(360deg); }
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Reports Panel
	   ═══════════════════════════════════════════════════════════════════════════ */

	.reports-panel {
		display: flex;
		flex-direction: column;
		max-height: 600px;
	}

	.reports-panel .panel-header {
		padding: var(--space-4) var(--space-5);
		border-bottom: 1px solid var(--glass-border);
	}

	.report-count {
		font-size: var(--text-sm);
		color: var(--text-tertiary);
	}

	.reports-list {
		flex: 1;
		padding: var(--space-4);
		display: flex;
		flex-direction: column;
		gap: var(--space-3);
		overflow-y: auto;
	}

	/* Report Card */
	.report-card {
		position: relative;
		display: flex;
		align-items: center;
		gap: var(--space-4);
		padding: var(--space-4);
		background: var(--bg-secondary);
		border: 1px solid var(--border-secondary);
		border-radius: var(--radius-lg);
		transition: all 0.3s var(--ease-luxury);
		overflow: hidden;
	}

	.report-card:hover {
		border-color: var(--type-color);
		transform: translateX(4px);
		box-shadow: 0 4px 20px rgba(0, 0, 0, 0.2);
	}

	.report-card.generating {
		border-color: rgba(0, 245, 255, 0.3);
	}

	.report-card.failed {
		border-color: rgba(255, 51, 102, 0.3);
	}

	.type-edge {
		position: absolute;
		left: 0;
		top: 0;
		bottom: 0;
		width: 3px;
		background: var(--type-color);
		border-radius: var(--radius-full) 0 0 var(--radius-full);
	}

	.report-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 44px;
		height: 44px;
		background: color-mix(in srgb, var(--type-color) 15%, transparent);
		border-radius: var(--radius-md);
		color: var(--type-color);
		flex-shrink: 0;
	}

	.report-card.failed .report-icon {
		color: #ff3366;
		background: rgba(255, 51, 102, 0.15);
	}

	.report-info {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: var(--space-1);
	}

	.report-name {
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text-primary);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.report-meta {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		font-size: var(--text-xs);
		color: var(--text-tertiary);
	}

	.meta-item {
		display: flex;
		align-items: center;
		gap: var(--space-1);
	}

	.meta-item.session {
		color: var(--neon-cyan);
	}

	.meta-divider {
		opacity: 0.3;
	}

	.report-status {
		flex-shrink: 0;
	}

	.status-badge {
		display: inline-flex;
		align-items: center;
		gap: var(--space-1);
		padding: var(--space-1) var(--space-2);
		border-radius: var(--radius-full);
		font-size: var(--text-xs);
		font-weight: 600;
	}

	.status-badge.completed {
		background: rgba(0, 255, 170, 0.1);
		color: #00ffaa;
	}

	.status-badge.generating {
		background: rgba(0, 245, 255, 0.1);
		color: var(--neon-cyan);
	}

	.status-badge.failed {
		background: rgba(255, 51, 102, 0.1);
		color: #ff3366;
	}

	.report-actions {
		display: flex;
		gap: var(--space-1);
		flex-shrink: 0;
	}

	.action-btn {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 36px;
		height: 36px;
		background: transparent;
		border: 1px solid var(--border-secondary);
		border-radius: var(--radius-md);
		color: var(--text-tertiary);
		cursor: pointer;
		transition: all 0.2s ease;
	}

	.action-btn.download:hover {
		background: rgba(0, 245, 255, 0.1);
		border-color: var(--neon-cyan);
		color: var(--neon-cyan);
	}

	.action-btn.delete:hover {
		background: rgba(255, 51, 102, 0.1);
		border-color: #ff3366;
		color: #ff3366;
	}

	.generating-overlay {
		position: absolute;
		bottom: 0;
		left: 0;
		right: 0;
		height: 3px;
		background: var(--bg-tertiary);
		overflow: hidden;
	}

	.progress-line {
		height: 100%;
		width: 40%;
		background: linear-gradient(90deg, var(--neon-cyan), var(--neon-violet));
		animation: progressSlide 1.5s ease-in-out infinite;
	}

	@keyframes progressSlide {
		0% { transform: translateX(-100%); }
		100% { transform: translateX(350%); }
	}

	/* Empty State */
	.empty-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		gap: var(--space-4);
		padding: var(--space-12);
		text-align: center;
	}

	.empty-icon-wrapper {
		position: relative;
		color: var(--neon-cyan);
		opacity: 0.5;
	}

	.empty-glow {
		position: absolute;
		inset: -20px;
		background: radial-gradient(circle, rgba(0, 245, 255, 0.2) 0%, transparent 70%);
		filter: blur(15px);
	}

	.empty-state h3 {
		font-size: var(--text-lg);
		font-weight: 600;
		color: var(--text-secondary);
		margin: 0;
	}

	.empty-state p {
		font-size: var(--text-sm);
		color: var(--text-tertiary);
		margin: 0;
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Integrations Section
	   ═══════════════════════════════════════════════════════════════════════════ */

	.integrations-section {
		padding: var(--space-5);
	}

	.section-header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		margin-bottom: var(--space-5);
	}

	.section-title-row {
		display: flex;
		align-items: center;
		gap: var(--space-2);
		color: var(--neon-cyan);
	}

	.section-title-row h2 {
		font-size: var(--text-lg);
		font-weight: 600;
		margin: 0;
		color: var(--text-primary);
	}

	.integration-hint {
		font-size: var(--text-sm);
		color: var(--text-tertiary);
	}

	.integrations-grid {
		display: grid;
		grid-template-columns: repeat(4, 1fr);
		gap: var(--space-4);
	}

	.integration-card {
		display: flex;
		align-items: center;
		gap: var(--space-3);
		padding: var(--space-4);
		background: var(--bg-secondary);
		border: 1px solid var(--border-secondary);
		border-radius: var(--radius-lg);
		transition: all 0.3s ease;
		opacity: 0;
		animation: fadeInUp 0.4s var(--ease-luxury) forwards;
	}

	.integration-card:hover {
		border-color: var(--int-color);
		transform: translateY(-2px);
		box-shadow: 0 8px 30px rgba(0, 0, 0, 0.2);
	}

	.integration-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 44px;
		height: 44px;
		background: color-mix(in srgb, var(--int-color) 15%, transparent);
		border-radius: var(--radius-md);
		color: var(--int-color);
		flex-shrink: 0;
	}

	.integration-info {
		flex: 1;
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: var(--space-0-5);
	}

	.integration-name {
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text-primary);
	}

	.integration-status {
		font-size: var(--text-xs);
		color: var(--text-tertiary);
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Racing Trail
	   ═══════════════════════════════════════════════════════════════════════════ */

	.racing-trail::after {
		content: '';
		position: absolute;
		bottom: 0;
		left: -30%;
		width: 30%;
		height: 2px;
		background: linear-gradient(90deg, 
			transparent 0%, 
			var(--neon-violet, #bf00ff) 50%,
			transparent 100%
		);
		box-shadow: 0 0 15px var(--neon-violet, #bf00ff);
		animation: racingLight 4s ease-in-out infinite;
		animation-delay: 2s;
	}

	@keyframes racingLight {
		0% { left: -30%; opacity: 0; }
		10% { opacity: 1; }
		90% { opacity: 1; }
		100% { left: 130%; opacity: 0; }
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Responsive
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (max-width: 1400px) {
		.integrations-grid {
			grid-template-columns: repeat(2, 1fr);
		}
	}

	@media (max-width: 1200px) {
		.main-content {
			grid-template-columns: 1fr;
		}

		.generator-panel {
			order: 2;
		}

		.reports-panel {
			order: 1;
			max-height: 400px;
		}
	}

	@media (max-width: 768px) {
		.page-header {
			flex-direction: column;
			align-items: flex-start;
			gap: var(--space-4);
		}

		.header-stats {
			width: 100%;
		}

		.stat-pill {
			flex: 1;
			justify-content: center;
		}

		.integrations-grid {
			grid-template-columns: 1fr;
		}

		.integration-card {
			flex-wrap: wrap;
		}
	}

	/* ═══════════════════════════════════════════════════════════════════════════
	   Reduced Motion
	   ═══════════════════════════════════════════════════════════════════════════ */

	@media (prefers-reduced-motion: reduce) {
		.reports-page,
		.type-card,
		.integration-card {
			opacity: 1;
			transform: none;
			animation: none;
		}

		.ambient-orb,
		.racing-trail::after,
		.pulse-glow,
		.progress-line,
		:global(.spin) {
			animation: none;
		}
	}
</style>