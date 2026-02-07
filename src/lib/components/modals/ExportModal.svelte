<script lang="ts">
	import { fly, fade, scale } from 'svelte/transition';
	import { backOut } from 'svelte/easing';
	import { X, FileText, Table, FileJson, Download, CheckCircle, Sparkles, Zap, ExternalLink } from 'lucide-svelte';
	import NeonButton from '$components/atoms/NeonButton.svelte';
	import GlowText from '$components/atoms/GlowText.svelte';
	import { generatePdfReport, generateExcelReport, generateJsonReport } from '$api/commands';

	interface Props {
		isOpen: boolean;
		onClose: () => void;
		onExport?: (format: string, options: ExportOptions) => void;
	}

	interface ExportOptions {
		includeExecutiveSummary: boolean;
		includeHealthScore: boolean;
		includeFindings: boolean;
		includeRecommendations: boolean;
		includeRawOutput: boolean;
		includeTierBreakdown: boolean;
	}

	let { isOpen, onClose, onExport }: Props = $props();

	type ExportFormat = 'pdf' | 'excel' | 'json' | 'servicenow' | 'jira';

	let selectedFormat = $state<ExportFormat>('pdf');
	let isExporting = $state(false);
	let exportComplete = $state(false);
	let modalReady = $state(false);

	let options = $state<ExportOptions>({
		includeExecutiveSummary: true,
		includeHealthScore: true,
		includeFindings: true,
		includeRecommendations: true,
		includeRawOutput: false,
		includeTierBreakdown: true
	});

	$effect(() => {
		if (isOpen) {
			modalReady = false;
			setTimeout(() => modalReady = true, 50);
			document.body.style.overflow = 'hidden';
		} else {
			document.body.style.overflow = '';
		}
	});

	const formats = [
		{ id: 'pdf' as const, name: 'PDF Report', description: 'Professional document with charts', icon: FileText, color: '#ff3366' },
		{ id: 'excel' as const, name: 'Excel Spreadsheet', description: 'Tabular data for analysis', icon: Table, color: '#00ffaa' },
		{ id: 'json' as const, name: 'JSON Data', description: 'Raw structured data', icon: FileJson, color: '#ffaa00' }
	];

	const integrations = [
		{ id: 'servicenow' as const, name: 'ServiceNow', description: 'Create incident', logo: 'SN', color: '#62d377' },
		{ id: 'jira' as const, name: 'Jira', description: 'Create issues', logo: 'J', color: '#0052cc' }
	];

	const optionsList = [
		{ key: 'includeExecutiveSummary', label: 'Executive Summary' },
		{ key: 'includeHealthScore', label: 'Health Score Analysis' },
		{ key: 'includeFindings', label: 'All Findings' },
		{ key: 'includeRecommendations', label: 'Recommendations' },
		{ key: 'includeTierBreakdown', label: 'Tier Breakdown' },
		{ key: 'includeRawOutput', label: 'Raw Command Output' }
	] as const;

	async function handleExport() {
		isExporting = true;
		try {
			await new Promise(resolve => setTimeout(resolve, 2000));
			onExport?.(selectedFormat, options);
			exportComplete = true;
			setTimeout(() => { exportComplete = false; onClose(); }, 1500);
		} catch (e) {
			console.error('Export failed:', e);
		} finally {
			isExporting = false;
		}
	}

	function handleKeydown(event: KeyboardEvent) {
		if (event.key === 'Escape') onClose();
	}

	function handleOverlayClick(event: MouseEvent) {
		if (event.target === event.currentTarget) { exportComplete = false; onClose(); }
	}
</script>

<svelte:window on:keydown={handleKeydown} />

{#if isOpen}
	<div class="modal-overlay" class:ready={modalReady} onclick={handleOverlayClick} role="dialog" aria-modal="true" tabindex="-1" transition:fade={{ duration: 200 }}>
		<div class="ambient-layer">
			<div class="ambient-orb orb-1"></div>
			<div class="ambient-orb orb-2"></div>
		</div>

		<div class="modal-content glass-panel" onclick={(e) => e.stopPropagation()} transition:fly={{ y: 30, duration: 300, easing: backOut }}>
			<div class="racing-light-top"></div>

			{#if exportComplete}
				<div class="export-success" in:scale={{ duration: 300, easing: backOut }}>
					<div class="success-icon-wrapper">
						<CheckCircle size={72} strokeWidth={1} />
						<div class="success-ring"></div>
					</div>
					<GlowText as="h2" color="electric" size="xl">Export Complete</GlowText>
					<p class="success-text">Your report has been generated successfully</p>
					<div class="success-particles">
						{#each Array(12) as _, i}
							<span class="particle" style="--i: {i}"></span>
						{/each}
					</div>
				</div>
			{:else}
				<header class="modal-header">
					<div class="header-icon-wrapper">
						<Download size={24} strokeWidth={1.5} />
					</div>
					<GlowText as="h2" color="cyan" size="xl">Export Report</GlowText>
					<button class="close-btn" onclick={onClose} aria-label="Close"><X size={20} strokeWidth={1.5} /></button>
				</header>

				<div class="modal-body">
					<section class="section">
						<h3 class="section-title"><Sparkles size={16} />Export Format</h3>
						<div class="format-grid">
							{#each formats as format, i}
								<button class="format-card" class:selected={selectedFormat === format.id} style="--format-color: {format.color}; animation-delay: {i * 50}ms" onclick={() => selectedFormat = format.id}>
									<div class="format-icon"><svelte:component this={format.icon} size={24} strokeWidth={1.5} /></div>
									<div class="format-info">
										<span class="format-name">{format.name}</span>
										<span class="format-desc">{format.description}</span>
									</div>
									{#if selectedFormat === format.id}
										<span class="format-check"><CheckCircle size={18} /></span>
									{/if}
									<div class="format-glow"></div>
								</button>
							{/each}
						</div>
					</section>

					<section class="section">
						<h3 class="section-title"><Zap size={16} />Include Sections</h3>
						<div class="options-grid">
							{#each optionsList as opt, i}
								<label class="option-item" style="animation-delay: {i * 30}ms">
									<div class="checkbox-wrapper">
										<input type="checkbox" bind:checked={options[opt.key]} />
										<span class="checkbox-custom"></span>
									</div>
									<span class="option-label">{opt.label}</span>
								</label>
							{/each}
						</div>
					</section>

					<section class="section">
						<h3 class="section-title"><ExternalLink size={16} />Direct Integrations</h3>
						<div class="integrations-grid">
							{#each integrations as int, i}
								<button class="integration-card" class:selected={selectedFormat === int.id} style="--int-color: {int.color}; animation-delay: {i * 50}ms" onclick={() => selectedFormat = int.id}>
									<div class="integration-logo">{int.logo}</div>
									<div class="integration-info">
										<span class="integration-name">{int.name}</span>
										<span class="integration-desc">{int.description}</span>
									</div>
								</button>
							{/each}
						</div>
					</section>
				</div>

				<footer class="modal-footer">
					<NeonButton variant="ghost" onclick={onClose} disabled={isExporting}>Cancel</NeonButton>
					<NeonButton variant="primary" onclick={handleExport} loading={isExporting} disabled={isExporting}>
						<Download size={18} />
						{isExporting ? 'Exporting...' : 'Export'}
					</NeonButton>
				</footer>
			{/if}

			<div class="racing-light-bottom"></div>
		</div>
	</div>
{/if}

<style>
	.modal-overlay{position:fixed;inset:0;background:rgba(5,10,20,0.85);backdrop-filter:blur(8px);-webkit-backdrop-filter:blur(8px);display:flex;align-items:center;justify-content:center;z-index:1000;padding:var(--space-4);opacity:0;transition:opacity 0.2s ease}.modal-overlay.ready{opacity:1}
	.ambient-layer{position:fixed;inset:0;pointer-events:none;overflow:hidden}.ambient-orb{position:absolute;border-radius:50%;filter:blur(100px);opacity:0.25}.orb-1{width:350px;height:350px;background:radial-gradient(circle,#00f5ff 0%,transparent 70%);top:15%;right:25%;animation:orbFloat 8s ease-in-out infinite}.orb-2{width:280px;height:280px;background:radial-gradient(circle,#bf00ff 0%,transparent 70%);bottom:25%;left:20%;animation:orbFloat 10s ease-in-out infinite reverse}@keyframes orbFloat{0%,100%{transform:translate(0,0) scale(1);opacity:0.2}50%{transform:translate(30px,-20px) scale(1.1);opacity:0.3}}
	.modal-content{position:relative;width:100%;max-width:600px;background:rgba(10,15,30,0.9);border:1px solid rgba(0,245,255,0.2);border-radius:var(--radius-xl,1rem);overflow:hidden;box-shadow:0 0 40px rgba(0,245,255,0.15),0 25px 50px rgba(0,0,0,0.5)}.glass-panel::before{content:'';position:absolute;top:0;left:0;right:0;height:1px;background:linear-gradient(90deg,transparent 0%,rgba(0,245,255,0.5) 30%,rgba(191,0,255,0.5) 70%,transparent 100%)}
	.racing-light-top,.racing-light-bottom{position:absolute;left:0;right:0;height:2px;overflow:hidden}.racing-light-top{top:0}.racing-light-bottom{bottom:0}.racing-light-top::after,.racing-light-bottom::after{content:'';position:absolute;width:40%;height:100%;background:linear-gradient(90deg,transparent,var(--neon-cyan,#00f5ff),transparent);box-shadow:0 0 15px var(--neon-cyan,#00f5ff);animation:racingLight 4s ease-in-out infinite}.racing-light-bottom::after{animation-delay:-2s;background:linear-gradient(90deg,transparent,var(--neon-violet,#bf00ff),transparent);box-shadow:0 0 15px var(--neon-violet,#bf00ff)}@keyframes racingLight{0%,100%{left:-40%;opacity:0}10%,90%{opacity:1}50%{left:100%}}
	.export-success{display:flex;flex-direction:column;align-items:center;justify-content:center;gap:var(--space-4);padding:var(--space-12);text-align:center;position:relative}.success-icon-wrapper{position:relative;color:#00ffaa;animation:successPop 0.5s ease}.success-ring{position:absolute;inset:-12px;border:2px solid #00ffaa;border-radius:50%;animation:ringExpand 0.6s ease-out forwards}@keyframes successPop{0%{transform:scale(0)}50%{transform:scale(1.2)}100%{transform:scale(1)}}@keyframes ringExpand{from{transform:scale(0.8);opacity:1}to{transform:scale(1.4);opacity:0}}.success-text{color:var(--text-secondary,#94a3b8);margin:0}.success-particles{position:absolute;inset:0;pointer-events:none}.particle{position:absolute;top:50%;left:50%;width:6px;height:6px;background:#00ffaa;border-radius:50%;animation:particleBurst 0.8s ease-out forwards;animation-delay:calc(var(--i) * 0.05s)}@keyframes particleBurst{0%{transform:translate(-50%,-50%) scale(1);opacity:1}100%{transform:translate(calc(-50% + cos(var(--i) * 30deg) * 80px),calc(-50% + sin(var(--i) * 30deg) * 80px)) scale(0);opacity:0}}
	.modal-header{display:flex;align-items:center;gap:var(--space-3);padding:var(--space-5);border-bottom:1px solid rgba(255,255,255,0.05)}.header-icon-wrapper{display:flex;align-items:center;justify-content:center;width:44px;height:44px;background:linear-gradient(135deg,rgba(0,245,255,0.15),rgba(191,0,255,0.1));border:1px solid rgba(0,245,255,0.3);border-radius:var(--radius-lg);color:var(--neon-cyan,#00f5ff)}.close-btn{margin-left:auto;display:flex;align-items:center;justify-content:center;width:36px;height:36px;background:rgba(255,255,255,0.03);border:1px solid rgba(255,255,255,0.1);border-radius:var(--radius-md);color:var(--text-tertiary,#64748b);cursor:pointer;transition:all 0.2s ease}.close-btn:hover{background:rgba(255,51,102,0.1);border-color:#ff3366;color:#ff3366}
	.modal-body{padding:var(--space-5);display:flex;flex-direction:column;gap:var(--space-5);max-height:60vh;overflow-y:auto}.section{display:flex;flex-direction:column;gap:var(--space-3)}.section-title{display:flex;align-items:center;gap:var(--space-2);font-size:var(--text-xs);font-weight:600;text-transform:uppercase;letter-spacing:0.08em;color:var(--neon-cyan,#00f5ff);margin:0}
	.format-grid{display:flex;flex-direction:column;gap:var(--space-2)}.format-card{position:relative;display:flex;align-items:center;gap:var(--space-4);padding:var(--space-4);background:rgba(255,255,255,0.02);border:1px solid rgba(255,255,255,0.05);border-radius:var(--radius-lg);cursor:pointer;text-align:left;transition:all 0.3s ease;overflow:hidden;opacity:0;animation:cardIn 0.3s ease forwards}@keyframes cardIn{to{opacity:1}}.format-card:hover{border-color:color-mix(in srgb,var(--format-color) 50%,transparent);transform:translateX(4px)}.format-card.selected{border-color:var(--format-color);background:color-mix(in srgb,var(--format-color) 8%,transparent)}.format-icon{display:flex;align-items:center;justify-content:center;width:48px;height:48px;background:color-mix(in srgb,var(--format-color) 15%,transparent);border-radius:var(--radius-md);color:var(--format-color);flex-shrink:0}.format-info{flex:1;display:flex;flex-direction:column;gap:2px}.format-name{font-size:var(--text-sm);font-weight:600;color:var(--text-primary,#f1f5f9)}.format-desc{font-size:var(--text-xs);color:var(--text-tertiary,#64748b)}.format-check{color:var(--format-color)}.format-glow{position:absolute;inset:0;background:radial-gradient(circle at left,color-mix(in srgb,var(--format-color) 10%,transparent),transparent 50%);opacity:0;transition:opacity 0.3s ease}.format-card.selected .format-glow{opacity:1}
	.options-grid{display:grid;grid-template-columns:repeat(2,1fr);gap:var(--space-2)}.option-item{display:flex;align-items:center;gap:var(--space-3);padding:var(--space-3);background:rgba(255,255,255,0.02);border:1px solid rgba(255,255,255,0.05);border-radius:var(--radius-md);cursor:pointer;transition:all 0.2s ease;opacity:0;animation:cardIn 0.3s ease forwards}.option-item:hover{background:rgba(255,255,255,0.04);border-color:rgba(0,245,255,0.2)}.checkbox-wrapper{position:relative;width:20px;height:20px}.checkbox-wrapper input{position:absolute;opacity:0;width:100%;height:100%;cursor:pointer}.checkbox-custom{position:absolute;inset:0;background:rgba(255,255,255,0.05);border:1px solid rgba(255,255,255,0.15);border-radius:var(--radius-sm);transition:all 0.2s ease}.checkbox-custom::after{content:'✓';position:absolute;inset:0;display:flex;align-items:center;justify-content:center;font-size:12px;color:#00f5ff;opacity:0;transform:scale(0.5);transition:all 0.2s ease}.checkbox-wrapper input:checked+.checkbox-custom{background:rgba(0,245,255,0.15);border-color:var(--neon-cyan,#00f5ff)}.checkbox-wrapper input:checked+.checkbox-custom::after{opacity:1;transform:scale(1)}.option-label{font-size:var(--text-sm);color:var(--text-primary,#f1f5f9)}
	.integrations-grid{display:grid;grid-template-columns:repeat(2,1fr);gap:var(--space-3)}.integration-card{display:flex;align-items:center;gap:var(--space-3);padding:var(--space-3);background:rgba(255,255,255,0.02);border:1px solid rgba(255,255,255,0.05);border-radius:var(--radius-lg);cursor:pointer;text-align:left;transition:all 0.3s ease;opacity:0;animation:cardIn 0.3s ease forwards}.integration-card:hover{border-color:color-mix(in srgb,var(--int-color) 50%,transparent)}.integration-card.selected{border-color:var(--int-color);background:color-mix(in srgb,var(--int-color) 8%,transparent);box-shadow:0 0 20px color-mix(in srgb,var(--int-color) 20%,transparent)}.integration-logo{display:flex;align-items:center;justify-content:center;width:40px;height:40px;background:color-mix(in srgb,var(--int-color) 15%,transparent);border-radius:var(--radius-md);color:var(--int-color);font-weight:700;font-size:var(--text-sm)}.integration-info{display:flex;flex-direction:column;gap:2px}.integration-name{font-size:var(--text-sm);font-weight:600;color:var(--text-primary,#f1f5f9)}.integration-desc{font-size:var(--text-xs);color:var(--text-tertiary,#64748b)}
	.modal-footer{display:flex;justify-content:flex-end;gap:var(--space-3);padding:var(--space-4) var(--space-5);background:rgba(0,0,0,0.2);border-top:1px solid rgba(255,255,255,0.05)}
	@media(max-width:600px){.options-grid,.integrations-grid{grid-template-columns:1fr}}
	@media(prefers-reduced-motion:reduce){.modal-overlay,.format-card,.option-item,.integration-card{animation:none;opacity:1}.ambient-orb,.racing-light-top::after,.racing-light-bottom::after,.success-ring,.particle{animation:none}}
</style>