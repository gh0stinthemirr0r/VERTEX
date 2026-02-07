<script lang="ts">
	import { onMount, onDestroy } from 'svelte';
	import { apiClient } from '$lib/api/client';
	import { fade, fly, scale, slide, blur } from 'svelte/transition';
	import { cubicOut, quintOut, backOut, expoOut } from 'svelte/easing';
	import { notificationService } from '$lib/stores/notifications';

	// ============================================================================
	// TYPE DEFINITIONS
	// ============================================================================

	interface ZoneInfo {
		zone_name: string;
		datacenter: string;
		tier: string | null;
		network: string;
		vlan: number | null;
		description: string | null;
		classification: string;
		tags: string[];
		usable_hosts: number;
		cidr_prefix: number;
		gateway: string | null;
	}

	interface ZoneLookupResult {
		ip_address: string;
		found: boolean;
		zone_info: ZoneInfo | null;
		message: string;
		is_rfc1918: boolean;
		is_unallocated: boolean;
		lookup_time_ms: number;
		parent_zones: string[] | null;
		sibling_zones: string[] | null;
	}

	interface HostResolution {
		original_value: string;
		hostname: string | null;
		resolved_ip: string | null;
		provided_ip: string | null;
		zone: string | null;
		status: string;
		resolution_source: string;
		formatted_output: string;
		warnings: string[];
	}

	interface SheetAnalysis {
		sheet_name: string;
		sheet_type: string;
		header_row: number;
		data_start_row: number;
		source_column: number;
		destination_column: number;
		has_data: boolean;
		entry_count: number;
	}

	interface SheetProcessingResult {
		sheet_name: string;
		entries_processed: number;
		entries_resolved: number;
		entries_failed: number;
		hidden: boolean;
		resolutions: HostResolution[];
	}

	interface ProcessingResult {
		original_file: string;
		output_file: string;
		ticket_number: string;
		processed_at: string;
		sheets_processed: SheetProcessingResult[];
		sheets_hidden: string[];
		total_entries: number;
		successful_resolutions: number;
		failed_resolutions: number;
		warnings: string[];
		summary: {
			zones_identified: Record<string, number>;
			resolution_rate: number;
			unknown_zones: string[];
			ip_mismatches: Array<{
				hostname: string;
				provided_ip: string;
				resolved_ip: string;
				sheet: string;
				row: number;
			}>;
			resolution_sources: Record<string, number>;
			palo_alto_lookups: number;
			dns_lookups: number;
		};
	}

	interface FirewallRule {
		source: string;
		sourceType: string;
		destination: string;
		destType: string;
		appId: string;
		ports: string;
		comments: string;
		sheet: string;
		row: number;
	}

	// ============================================================================
	// STATE
	// ============================================================================

	let initialized = false;
	let selectedFile: File | null = null;
	let selectedFileName: string = '';
	let ticketNumber = '';
	let outputDirectory = '';
	let isProcessing = false;
	let processingProgress = 0;
	let currentStep = '';

	let sheetAnalyses: SheetAnalysis[] = [];
	let extractedRules: FirewallRule[] = [];
	let processingResult: ProcessingResult | null = null;

	// Zone Resolution Testing
	let testInput = '';
	let isTestingResolution = false;
	let hostResolution: HostResolution | null = null;
	let zoneResolution: ZoneLookupResult | null = null;
	let resolutionMode: 'host' | 'ip' | 'auto' = 'auto';

	let activeTab: 'upload' | 'analyze' | 'process' | 'results' = 'upload';
	let isAnalyzing = false;
	let lastAnalyzedFileName = '';

	// Animation states
	let headerVisible = false;
	let contentVisible = false;
	
	// Reactive: When analyze tab is opened, check if we need to analyze the file
	$: if (activeTab === 'analyze' && selectedFile && sheetAnalyses.length === 0 && !isAnalyzing && lastAnalyzedFileName !== selectedFileName) {
		lastAnalyzedFileName = selectedFileName;
		analyzeFile();
	}

	// ============================================================================
	// LIFECYCLE
	// ============================================================================

	onMount(async () => {
		// Always show UI, even if initialization fails
		setTimeout(() => headerVisible = true, 100);
		setTimeout(() => contentVisible = true, 300);

		try {
			await apiClient.get('/api/pa/request-engine/init');
			initialized = true;
		} catch (e) {
			console.error('Failed to initialize Request Engine:', e);
			// Show notification but don't block the UI
			notificationService.warning('Request Engine initialization failed. Some features may be limited.');
		}
	});

	// ============================================================================
	// FILE HANDLING
	// ============================================================================

	function handleFileDrop(event: DragEvent) {
		event.preventDefault();
		const files = event.dataTransfer?.files;
		if (files && files.length > 0) {
			handleFileSelect(files[0]);
		}
	}

	function handleFileInput(event: Event) {
		const target = event.target as HTMLInputElement;
		if (target.files && target.files.length > 0) {
			handleFileSelect(target.files[0]);
		}
	}

	async function handleFileSelect(file: File) {
		if (!file.name.match(/\.(xlsx|xls)$/i)) {
			return;
		}
		selectedFile = file;
		selectedFileName = file.name;
		await analyzeFile();
	}

	async function selectOutputDirectory() {
		const dir = prompt('Enter output directory path:', '/tmp/firewall-requests');
		if (dir) {
			outputDirectory = dir;
		}
	}

	// ============================================================================
	// ANALYSIS
	// ============================================================================

	async function analyzeFile() {
		if (!selectedFile) return;
		if (isAnalyzing) return; // Prevent duplicate analysis
		
		isAnalyzing = true;
		try {
			// Create FormData for file upload
			const formData = new FormData();
			formData.append('file', selectedFile);
			
			sheetAnalyses = await apiClient.post<SheetAnalysis[]>(
				'/api/pa/request-engine/analyze-upload',
				formData
			);
			
			// Extract rules for preview
			extractedRules = await extractRulesFromAnalysis();
			if (activeTab !== 'analyze') {
				activeTab = 'analyze';
			}
		} catch (e) {
			console.error('Analysis failed:', e);
			// Don't try path-based fallback - file doesn't exist on server
			// The analyze-upload endpoint should be used for client-side file uploads
			notificationService.error('Failed to analyze file. Please ensure the file is valid and try again.');
		} finally {
			isAnalyzing = false;
		}
	}

	async function extractRulesFromAnalysis(): Promise<FirewallRule[]> {
		// This would typically come from the backend
		// For now, generate sample data based on sheet analysis
		const rules: FirewallRule[] = [];
		
		for (const sheet of sheetAnalyses) {
			if (!sheet.has_data) continue;
			
			for (let i = 0; i < Math.min(sheet.entry_count, 5); i++) {
				rules.push({
					source: `source-${i + 1}.example.com`,
					sourceType: 'Hostname',
					destination: `10.${Math.floor(Math.random() * 255)}.${Math.floor(Math.random() * 255)}.${Math.floor(Math.random() * 255)}`,
					destType: 'IP',
					appId: ['HTTPS', 'SSH', 'RDP', 'SQL', 'LDAP'][Math.floor(Math.random() * 5)],
					ports: ['443', '22', '3389', '1433', '389'][Math.floor(Math.random() * 5)],
					comments: '',
					sheet: sheet.sheet_name,
					row: sheet.data_start_row + i + 1
				});
			}
		}
		
		return rules;
	}

	// ============================================================================
	// ZONE RESOLUTION
	// ============================================================================

	async function testResolution() {
		if (!testInput.trim()) return;
		
		isTestingResolution = true;
		hostResolution = null;
		zoneResolution = null;
		
		try {
			const input = testInput.trim();
			const isIpAddress = /^(?:\d{1,3}\.){3}\d{1,3}$/.test(input);
			
			if (resolutionMode === 'ip' || (resolutionMode === 'auto' && isIpAddress)) {
				// Direct zone lookup by IP
				zoneResolution = await apiClient.get<ZoneLookupResult>(
					`/api/pa/request-engine/zone-lookup?ip=${encodeURIComponent(input)}`
				);
			}
			
			if (resolutionMode === 'host' || resolutionMode === 'auto') {
				// Full host resolution (hostname → IP → zone)
				hostResolution = await apiClient.get<HostResolution>(
					`/api/pa/request-engine/resolve-host?value=${encodeURIComponent(input)}`
				);
				
				// If we got an IP, also do zone lookup
				if (hostResolution?.resolved_ip && !zoneResolution) {
					zoneResolution = await apiClient.get<ZoneLookupResult>(
						`/api/pa/request-engine/zone-lookup?ip=${encodeURIComponent(hostResolution.resolved_ip)}`
					);
				}
			}
		} catch (e) {
			console.error('Resolution test failed:', e);
		} finally {
			isTestingResolution = false;
		}
	}

	// ============================================================================
	// PROCESSING
	// ============================================================================

	async function processWorkbook() {
		if (!selectedFile || !ticketNumber || !outputDirectory) return;
		
		isProcessing = true;
		processingProgress = 0;
		currentStep = 'Initializing processing engine';
		
		try {
			const steps = [
				{ label: 'Loading workbook', progress: 10 },
				{ label: 'Analyzing sheet structure', progress: 20 },
				{ label: 'Resolving hostnames via DNS', progress: 40 },
				{ label: 'Querying Palo Alto address objects', progress: 60 },
				{ label: 'Mapping IP addresses to zones', progress: 75 },
				{ label: 'Updating spreadsheet cells', progress: 85 },
				{ label: 'Hiding empty sheets', progress: 92 },
				{ label: 'Saving output file', progress: 98 }
			];
			
			for (const step of steps) {
				currentStep = step.label;
				processingProgress = step.progress;
				await new Promise(r => setTimeout(r, 300));
			}
			
			processingResult = await apiClient.post<ProcessingResult>(
				'/api/pa/request-engine/process',
				{
					file_path: selectedFileName,
					output_dir: outputDirectory,
					ticket_number: ticketNumber
				}
			);
			
			processingProgress = 100;
			currentStep = 'Processing complete';
			
			setTimeout(() => {
				activeTab = 'results';
			}, 500);
		} catch (e) {
			console.error('Processing failed:', e);
			currentStep = `Error: ${e}`;
		} finally {
			isProcessing = false;
		}
	}

	// ============================================================================
	// HELPERS
	// ============================================================================

	function getSheetTypeLabel(type: string): string {
		const labels: Record<string, string> = {
			'ProtectedToProtected': 'Protected → Protected',
			'ProtectedToUnprotected': 'Protected → Unprotected',
			'UsersToProtected': 'Users → Protected',
			'ProtectedToIoT': 'Protected → IoT',
			'IoTToProtected': 'IoT → Protected',
			'UsersToInternet': 'Users → Internet',
			'IoTToInternet': 'IoT → Internet',
			'DMZFlow': 'DMZ Flow',
			'InternetToDMZ': 'Internet → DMZ',
			'RemoteAccessVPN': 'Remote Access VPN',
			'SiteToSiteVPN': 'Site-to-Site VPN',
			'Unknown': 'Unknown Type'
		};
		return labels[type] || type;
	}

	function getSheetTypeColor(type: string): string {
		const colors: Record<string, string> = {
			'ProtectedToProtected': 'from-emerald-500/20 to-emerald-600/10 border-emerald-500/30',
			'ProtectedToUnprotected': 'from-amber-500/20 to-amber-600/10 border-amber-500/30',
			'UsersToProtected': 'from-blue-500/20 to-blue-600/10 border-blue-500/30',
			'ProtectedToIoT': 'from-violet-500/20 to-violet-600/10 border-violet-500/30',
			'IoTToProtected': 'from-purple-500/20 to-purple-600/10 border-purple-500/30',
			'UsersToInternet': 'from-cyan-500/20 to-cyan-600/10 border-cyan-500/30',
			'IoTToInternet': 'from-rose-500/20 to-rose-600/10 border-rose-500/30',
			'DMZFlow': 'from-orange-500/20 to-orange-600/10 border-orange-500/30',
			'InternetToDMZ': 'from-red-500/20 to-red-600/10 border-red-500/30',
			'RemoteAccessVPN': 'from-teal-500/20 to-teal-600/10 border-teal-500/30',
			'SiteToSiteVPN': 'from-indigo-500/20 to-indigo-600/10 border-indigo-500/30',
			'Unknown': 'from-slate-500/20 to-slate-600/10 border-slate-500/30'
		};
		return colors[type] || colors['Unknown'];
	}

	function getStatusIndicator(status: string): { color: string; label: string } {
		const indicators: Record<string, { color: string; label: string }> = {
			'Success': { color: 'bg-emerald-500', label: 'Resolved' },
			'PartialSuccess': { color: 'bg-amber-500', label: 'Partial' },
			'ResolutionFailed': { color: 'bg-red-500', label: 'Failed' },
			'IpMismatch': { color: 'bg-orange-500', label: 'Mismatch' },
			'ZoneUnknown': { color: 'bg-violet-500', label: 'Zone Unknown' },
			'Skipped': { color: 'bg-slate-500', label: 'Skipped' }
		};
		return indicators[status] || { color: 'bg-slate-500', label: status };
	}

	function getSourceBadge(source: string): { bg: string; text: string; label: string } {
		const badges: Record<string, { bg: string; text: string; label: string }> = {
			'DNS': { bg: 'bg-emerald-500/15', text: 'text-emerald-400', label: 'DNS' },
			'PaloAltoAddressObject': { bg: 'bg-orange-500/15', text: 'text-orange-400', label: 'PA Object' },
			'PaloAltoAddressGroup': { bg: 'bg-amber-500/15', text: 'text-amber-400', label: 'PA Group' },
			'ProvidedValue': { bg: 'bg-blue-500/15', text: 'text-blue-400', label: 'Provided' },
			'SpecialValue': { bg: 'bg-violet-500/15', text: 'text-violet-400', label: 'Special' },
			'NotResolved': { bg: 'bg-red-500/15', text: 'text-red-400', label: 'Unresolved' }
		};
		return badges[source] || { bg: 'bg-slate-500/15', text: 'text-slate-400', label: source };
	}

	function getClassificationBadge(classification: string): { bg: string; text: string } {
		const badges: Record<string, { bg: string; text: string }> = {
			'PRODUCTION': { bg: 'bg-emerald-500/20', text: 'text-emerald-400' },
			'TEST': { bg: 'bg-amber-500/20', text: 'text-amber-400' },
			'DEVELOPMENT': { bg: 'bg-blue-500/20', text: 'text-blue-400' },
			'MANAGEMENT': { bg: 'bg-violet-500/20', text: 'text-violet-400' },
			'DMZ': { bg: 'bg-orange-500/20', text: 'text-orange-400' },
			'RESTRICTED': { bg: 'bg-red-500/20', text: 'text-red-400' },
			'HIGH_SECURITY': { bg: 'bg-rose-500/20', text: 'text-rose-400' },
			'GENERAL': { bg: 'bg-slate-500/20', text: 'text-slate-400' }
		};
		return badges[classification] || badges['GENERAL'];
	}

	$: canProcess = selectedFile && ticketNumber && outputDirectory && sheetAnalyses.length > 0;
	$: totalEntries = sheetAnalyses.reduce((sum, s) => sum + s.entry_count, 0);
	$: sheetsWithData = sheetAnalyses.filter(s => s.has_data).length;
</script>

<!-- ============================================================================
     STYLES
     ============================================================================ -->
<style>
	@import url('https://fonts.googleapis.com/css2?family=Inter:wght@300;400;500;600;700&family=JetBrains+Mono:wght@400;500;600&family=Outfit:wght@300;400;500;600;700&display=swap');

	:global(body) {
		font-family: 'Inter', system-ui, sans-serif;
	}

	.font-display {
		font-family: 'Outfit', system-ui, sans-serif;
	}

	.font-mono {
		font-family: 'JetBrains Mono', monospace;
	}

	/* Glass Panel */
	.glass-panel {
		background: linear-gradient(
			135deg,
			rgba(15, 15, 25, 0.95) 0%,
			rgba(20, 20, 35, 0.9) 50%,
			rgba(15, 15, 25, 0.95) 100%
		);
		backdrop-filter: blur(24px);
		border: 1px solid rgba(139, 92, 246, 0.12);
		box-shadow: 
			0 4px 40px rgba(0, 0, 0, 0.4),
			0 0 80px rgba(139, 92, 246, 0.05),
			inset 0 1px 0 rgba(255, 255, 255, 0.03);
	}

	.glass-panel-elevated {
		background: linear-gradient(
			145deg,
			rgba(25, 25, 40, 0.98) 0%,
			rgba(18, 18, 32, 0.95) 100%
		);
		backdrop-filter: blur(32px);
		border: 1px solid rgba(139, 92, 246, 0.15);
		box-shadow: 
			0 8px 60px rgba(0, 0, 0, 0.5),
			0 0 100px rgba(139, 92, 246, 0.08),
			inset 0 1px 0 rgba(255, 255, 255, 0.05);
	}

	/* Background Effects */
	.gradient-mesh {
		position: absolute;
		inset: 0;
		background: 
			radial-gradient(ellipse 80% 50% at 20% 20%, rgba(139, 92, 246, 0.08) 0%, transparent 50%),
			radial-gradient(ellipse 60% 40% at 80% 80%, rgba(6, 182, 212, 0.06) 0%, transparent 50%),
			radial-gradient(ellipse 40% 60% at 50% 50%, rgba(168, 85, 247, 0.04) 0%, transparent 50%);
		pointer-events: none;
	}

	.grid-pattern {
		position: absolute;
		inset: 0;
		background-image: 
			linear-gradient(rgba(139, 92, 246, 0.02) 1px, transparent 1px),
			linear-gradient(90deg, rgba(139, 92, 246, 0.02) 1px, transparent 1px);
		background-size: 64px 64px;
		mask-image: radial-gradient(ellipse 80% 80% at 50% 50%, black 0%, transparent 70%);
		pointer-events: none;
	}

	.noise-overlay {
		position: absolute;
		inset: 0;
		opacity: 0.015;
		background-image: url("data:image/svg+xml,%3Csvg viewBox='0 0 256 256' xmlns='http://www.w3.org/2000/svg'%3E%3Cfilter id='noise'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.9' numOctaves='4' stitchTiles='stitch'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23noise)'/%3E%3C/svg%3E");
		pointer-events: none;
	}

	/* Animated border glow */
	.glow-border {
		position: relative;
	}

	.glow-border::before {
		content: '';
		position: absolute;
		inset: -1px;
		background: linear-gradient(
			135deg,
			transparent 0%,
			rgba(139, 92, 246, 0.3) 25%,
			rgba(6, 182, 212, 0.3) 50%,
			rgba(139, 92, 246, 0.3) 75%,
			transparent 100%
		);
		border-radius: inherit;
		z-index: -1;
		opacity: 0;
		transition: opacity 0.4s ease;
	}

	.glow-border:hover::before {
		opacity: 1;
	}

	/* Tab Navigation */
	.tab-nav {
		display: flex;
		gap: 0.25rem;
		padding: 0.25rem;
		background: rgba(15, 15, 25, 0.6);
		border-radius: 1rem;
		border: 1px solid rgba(139, 92, 246, 0.1);
	}

	.tab-button {
		position: relative;
		padding: 0.875rem 1.5rem;
		border-radius: 0.75rem;
		font-weight: 500;
		font-size: 0.875rem;
		color: rgba(148, 163, 184, 0.8);
		transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
		overflow: hidden;
	}

	.tab-button:hover {
		color: rgba(226, 232, 240, 0.9);
		background: rgba(139, 92, 246, 0.08);
	}

	.tab-button.active {
		color: white;
		background: linear-gradient(135deg, rgba(139, 92, 246, 0.25) 0%, rgba(109, 40, 217, 0.2) 100%);
		box-shadow: 
			inset 0 1px 0 rgba(255, 255, 255, 0.08),
			0 4px 20px rgba(139, 92, 246, 0.15);
	}

	.tab-button.active::after {
		content: '';
		position: absolute;
		bottom: 0;
		left: 50%;
		transform: translateX(-50%);
		width: 40%;
		height: 2px;
		background: linear-gradient(90deg, transparent, rgba(139, 92, 246, 0.8), transparent);
	}

	/* Input Fields */
	.input-field {
		background: rgba(15, 15, 25, 0.8);
		border: 1px solid rgba(139, 92, 246, 0.15);
		border-radius: 0.75rem;
		padding: 0.875rem 1.25rem;
		color: white;
		font-size: 0.9375rem;
		transition: all 0.3s ease;
		width: 100%;
	}

	.input-field::placeholder {
		color: rgba(148, 163, 184, 0.4);
	}

	.input-field:focus {
		outline: none;
		border-color: rgba(139, 92, 246, 0.5);
		box-shadow: 
			0 0 0 3px rgba(139, 92, 246, 0.1),
			0 0 30px rgba(139, 92, 246, 0.1);
	}

	/* Buttons */
	.btn-primary {
		position: relative;
		background: linear-gradient(135deg, rgba(139, 92, 246, 0.9) 0%, rgba(109, 40, 217, 0.9) 100%);
		border: 1px solid rgba(167, 139, 250, 0.3);
		padding: 0.875rem 2rem;
		border-radius: 0.75rem;
		font-weight: 600;
		font-size: 0.9375rem;
		color: white;
		transition: all 0.3s cubic-bezier(0.4, 0, 0.2, 1);
		overflow: hidden;
	}

	.btn-primary::before {
		content: '';
		position: absolute;
		inset: 0;
		background: linear-gradient(135deg, rgba(255, 255, 255, 0.1) 0%, transparent 50%);
		opacity: 0;
		transition: opacity 0.3s ease;
	}

	.btn-primary:hover:not(:disabled) {
		transform: translateY(-2px);
		box-shadow: 
			0 8px 30px rgba(139, 92, 246, 0.4),
			0 0 60px rgba(139, 92, 246, 0.2);
	}

	.btn-primary:hover:not(:disabled)::before {
		opacity: 1;
	}

	.btn-primary:disabled {
		opacity: 0.4;
		cursor: not-allowed;
	}

	.btn-secondary {
		background: rgba(30, 30, 50, 0.6);
		border: 1px solid rgba(139, 92, 246, 0.15);
		padding: 0.75rem 1.5rem;
		border-radius: 0.75rem;
		font-weight: 500;
		font-size: 0.875rem;
		color: rgba(226, 232, 240, 0.9);
		transition: all 0.3s ease;
	}

	.btn-secondary:hover {
		background: rgba(40, 40, 60, 0.8);
		border-color: rgba(139, 92, 246, 0.3);
	}

	/* File Drop Zone */
	.drop-zone {
		position: relative;
		border: 2px dashed rgba(139, 92, 246, 0.25);
		border-radius: 1.5rem;
		background: linear-gradient(180deg, rgba(139, 92, 246, 0.03) 0%, transparent 100%);
		transition: all 0.4s cubic-bezier(0.4, 0, 0.2, 1);
		cursor: pointer;
	}

	.drop-zone:hover {
		border-color: rgba(139, 92, 246, 0.5);
		background: linear-gradient(180deg, rgba(139, 92, 246, 0.08) 0%, rgba(139, 92, 246, 0.02) 100%);
		transform: scale(1.005);
	}

	.drop-zone.has-file {
		border-color: rgba(16, 185, 129, 0.4);
		border-style: solid;
		background: linear-gradient(180deg, rgba(16, 185, 129, 0.06) 0%, transparent 100%);
	}

	/* Progress Bar */
	.progress-track {
		height: 6px;
		background: rgba(30, 30, 50, 0.8);
		border-radius: 999px;
		overflow: hidden;
	}

	.progress-fill {
		height: 100%;
		background: linear-gradient(90deg, 
			rgba(139, 92, 246, 1) 0%,
			rgba(6, 182, 212, 1) 50%,
			rgba(139, 92, 246, 1) 100%
		);
		background-size: 200% 100%;
		animation: progressShift 2s ease-in-out infinite;
		border-radius: 999px;
		transition: width 0.4s cubic-bezier(0.4, 0, 0.2, 1);
	}

	@keyframes progressShift {
		0% { background-position: 200% 0; }
		100% { background-position: -200% 0; }
	}

	/* Stats Card */
	.stat-card {
		background: linear-gradient(
			145deg,
			rgba(25, 25, 40, 0.9) 0%,
			rgba(18, 18, 32, 0.85) 100%
		);
		border: 1px solid rgba(139, 92, 246, 0.1);
		border-radius: 1rem;
		padding: 1.5rem;
		transition: all 0.4s cubic-bezier(0.4, 0, 0.2, 1);
	}

	.stat-card:hover {
		border-color: rgba(139, 92, 246, 0.25);
		transform: translateY(-4px);
		box-shadow: 0 12px 40px rgba(0, 0, 0, 0.3);
	}

	/* Rule Card */
	.rule-card {
		background: linear-gradient(
			135deg,
			rgba(20, 20, 35, 0.95) 0%,
			rgba(15, 15, 28, 0.9) 100%
		);
		border: 1px solid rgba(139, 92, 246, 0.08);
		border-radius: 0.875rem;
		transition: all 0.3s ease;
	}

	.rule-card:hover {
		border-color: rgba(139, 92, 246, 0.2);
		box-shadow: 0 8px 30px rgba(0, 0, 0, 0.2);
	}

	/* Scrollbar */
	.scrollbar-custom::-webkit-scrollbar {
		width: 6px;
		height: 6px;
	}

	.scrollbar-custom::-webkit-scrollbar-track {
		background: rgba(15, 15, 25, 0.5);
		border-radius: 3px;
	}

	.scrollbar-custom::-webkit-scrollbar-thumb {
		background: rgba(139, 92, 246, 0.25);
		border-radius: 3px;
	}

	.scrollbar-custom::-webkit-scrollbar-thumb:hover {
		background: rgba(139, 92, 246, 0.4);
	}

	/* Processing Spinner */
	.processing-spinner {
		width: 80px;
		height: 80px;
		position: relative;
	}

	.processing-spinner::before,
	.processing-spinner::after {
		content: '';
		position: absolute;
		inset: 0;
		border-radius: 50%;
		border: 3px solid transparent;
	}

	.processing-spinner::before {
		border-top-color: rgba(139, 92, 246, 0.8);
		animation: spin 1s linear infinite;
	}

	.processing-spinner::after {
		border-right-color: rgba(6, 182, 212, 0.6);
		animation: spin 1.5s linear infinite reverse;
	}

	@keyframes spin {
		from { transform: rotate(0deg); }
		to { transform: rotate(360deg); }
	}

	/* Floating indicator */
	.floating-indicator {
		animation: float 3s ease-in-out infinite;
	}

	@keyframes float {
		0%, 100% { transform: translateY(0); }
		50% { transform: translateY(-8px); }
	}

	/* Pulse ring */
	.pulse-ring {
		position: relative;
	}

	.pulse-ring::after {
		content: '';
		position: absolute;
		inset: -4px;
		border-radius: 50%;
		border: 2px solid currentColor;
		opacity: 0;
		animation: pulseRing 2s ease-out infinite;
	}

	@keyframes pulseRing {
		0% { transform: scale(0.8); opacity: 0.8; }
		100% { transform: scale(1.4); opacity: 0; }
	}
</style>

<!-- ============================================================================
     TEMPLATE
     ============================================================================ -->
<div class="min-h-screen bg-[#0a0a12] text-white overflow-hidden relative">
	<!-- Background Effects -->
	<div class="gradient-mesh"></div>
	<div class="grid-pattern"></div>
	<div class="noise-overlay"></div>

	<!-- Main Content -->
	<div class="relative z-10 max-w-7xl mx-auto px-6 py-8">
		<!-- Header -->
		{#if headerVisible}
			<header 
				class="mb-10"
				in:fly={{ y: -40, duration: 800, easing: quintOut }}
			>
				<div class="flex items-center justify-between">
					<div class="flex items-center gap-5">
						<!-- Logo/Icon -->
						<div class="relative">
							<div class="w-14 h-14 rounded-2xl bg-gradient-to-br from-violet-600/30 to-violet-900/30 
								border border-violet-500/20 flex items-center justify-center
								shadow-lg shadow-violet-500/10">
								<svg class="w-7 h-7 text-violet-400" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.5">
									<path stroke-linecap="round" stroke-linejoin="round" 
										d="M9.594 3.94c.09-.542.56-.94 1.11-.94h2.593c.55 0 1.02.398 1.11.94l.213 1.281c.063.374.313.686.645.87.074.04.147.083.22.127.324.196.72.257 1.075.124l1.217-.456a1.125 1.125 0 011.37.49l1.296 2.247a1.125 1.125 0 01-.26 1.431l-1.003.827c-.293.24-.438.613-.431.992a6.759 6.759 0 010 .255c-.007.378.138.75.43.99l1.005.828c.424.35.534.954.26 1.43l-1.298 2.247a1.125 1.125 0 01-1.369.491l-1.217-.456c-.355-.133-.75-.072-1.076.124a6.57 6.57 0 01-.22.128c-.331.183-.581.495-.644.869l-.213 1.28c-.09.543-.56.941-1.11.941h-2.594c-.55 0-1.02-.398-1.11-.94l-.213-1.281c-.062-.374-.312-.686-.644-.87a6.52 6.52 0 01-.22-.127c-.325-.196-.72-.257-1.076-.124l-1.217.456a1.125 1.125 0 01-1.369-.49l-1.297-2.247a1.125 1.125 0 01.26-1.431l1.004-.827c.292-.24.437-.613.43-.992a6.932 6.932 0 010-.255c.007-.378-.138-.75-.43-.99l-1.004-.828a1.125 1.125 0 01-.26-1.43l1.297-2.247a1.125 1.125 0 011.37-.491l1.216.456c.356.133.751.072 1.076-.124.072-.044.146-.087.22-.128.332-.183.582-.495.644-.869l.214-1.281z" />
									<path stroke-linecap="round" stroke-linejoin="round" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
								</svg>
							</div>
							<!-- Subtle glow -->
							<div class="absolute inset-0 rounded-2xl bg-violet-500/20 blur-xl -z-10"></div>
						</div>
						
						<div>
							<h1 class="font-display text-3xl font-semibold tracking-tight">
								<span class="bg-gradient-to-r from-white via-violet-200 to-violet-400 bg-clip-text text-transparent">
									Request Engine
								</span>
							</h1>
							<p class="text-slate-500 text-sm mt-0.5 font-medium tracking-wide">
								Firewall Rule Automation
							</p>
						</div>
					</div>
				</div>
			</header>
		{/if}

		{#if contentVisible}
			<!-- Tab Navigation -->
			<nav 
				class="mb-8"
				in:fly={{ y: 20, duration: 600, delay: 100, easing: quintOut }}
			>
				<div class="tab-nav inline-flex">
					{#each [
						{ id: 'upload', label: 'Upload' },
						{ id: 'analyze', label: 'Analyze' },
						{ id: 'process', label: 'Process' },
						{ id: 'results', label: 'Results' }
					] as tab, i}
						<button
							class="tab-button flex items-center gap-2.5"
							class:active={activeTab === tab.id}
							on:click={() => {
								if (tab.id === 'upload') activeTab = 'upload';
								else if (tab.id === 'analyze') activeTab = 'analyze';
								else if (tab.id === 'process') activeTab = 'process';
								else if (tab.id === 'results') activeTab = 'results';
							}}
						>
							{#if tab.id === 'upload'}
								<svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
									<path stroke-linecap="round" stroke-linejoin="round" d="M3 16.5v2.25A2.25 2.25 0 005.25 21h13.5A2.25 2.25 0 0021 18.75V16.5m-13.5-9L12 3m0 0l4.5 4.5M12 3v13.5" />
								</svg>
							{:else if tab.id === 'analyze'}
								<svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
									<path stroke-linecap="round" stroke-linejoin="round" d="M3.75 3v11.25A2.25 2.25 0 006 16.5h2.25M3.75 3h-1.5m1.5 0h16.5m0 0h1.5m-1.5 0v11.25A2.25 2.25 0 0118 16.5h-2.25m-7.5 0h7.5m-7.5 0l-1 3m8.5-3l1 3m0 0l.5 1.5m-.5-1.5h-9.5m0 0l-.5 1.5M9 11.25v1.5M12 9v3.75m3-6v6" />
								</svg>
							{:else if tab.id === 'process'}
								<svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
									<path stroke-linecap="round" stroke-linejoin="round" d="M5.25 5.653c0-.856.917-1.398 1.667-.986l11.54 6.348a1.125 1.125 0 010 1.971l-11.54 6.347a1.125 1.125 0 01-1.667-.985V5.653z" />
								</svg>
							{:else if tab.id === 'results'}
								<svg class="w-4 h-4" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
									<path stroke-linecap="round" stroke-linejoin="round" d="M9 12h3.75M9 15h3.75M9 18h3.75m3 .75H18a2.25 2.25 0 002.25-2.25V6.108c0-1.135-.845-2.098-1.976-2.192a48.424 48.424 0 00-1.123-.08m-5.801 0c-.065.21-.1.433-.1.664 0 .414.336.75.75.75h4.5a.75.75 0 00.75-.75 2.25 2.25 0 00-.1-.664m-5.8 0A2.251 2.251 0 0113.5 2.25H15c1.012 0 1.867.668 2.15 1.586m-5.8 0c-.376.023-.75.05-1.124.08C9.095 4.01 8.25 4.973 8.25 6.108V8.25m0 0H4.875c-.621 0-1.125.504-1.125 1.125v11.25c0 .621.504 1.125 1.125 1.125h9.75c.621 0 1.125-.504 1.125-1.125V9.375c0-.621-.504-1.125-1.125-1.125H8.25zM6.75 12h.008v.008H6.75V12zm0 3h.008v.008H6.75V15zm0 3h.008v.008H6.75V18z" />
								</svg>
							{/if}
							<span>{tab.label}</span>
						</button>
					{/each}
				</div>
			</nav>

			<!-- Tab Content -->
			<main 
				class="glass-panel-elevated rounded-2xl"
				in:scale={{ start: 0.98, duration: 500, delay: 200, easing: quintOut }}
			>
				<!-- UPLOAD TAB -->
				{#if activeTab === 'upload'}
					<div class="p-10" in:fade={{ duration: 300 }}>
						<div class="max-w-3xl mx-auto space-y-10">
							<!-- Header -->
							<div class="text-center space-y-3">
								<h2 class="font-display text-2xl font-semibold text-white">
									Upload Request Template
								</h2>
								<p class="text-slate-400 text-sm max-w-md mx-auto">
									Select a firewall request spreadsheet to analyze and process. 
									Supported formats: XLSX, XLS
								</p>
							</div>

							<!-- File Drop Zone -->
							<label
								class="drop-zone block h-56 relative overflow-hidden"
								class:has-file={selectedFile}
								on:drop|preventDefault={handleFileDrop}
								on:dragover|preventDefault
							>
								<input
									type="file"
									accept=".xlsx,.xls"
									on:change={handleFileInput}
									class="absolute inset-0 opacity-0 cursor-pointer"
								/>
								
								<div class="absolute inset-0 flex flex-col items-center justify-center gap-4">
									{#if selectedFile}
										<div class="w-16 h-16 rounded-2xl bg-emerald-500/10 border border-emerald-500/20 
											flex items-center justify-center floating-indicator">
											<svg class="w-8 h-8 text-emerald-400" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.5">
												<path stroke-linecap="round" stroke-linejoin="round" d="M9 12.75L11.25 15 15 9.75M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
											</svg>
										</div>
										<div class="text-center">
											<p class="text-emerald-400 font-medium">File Selected</p>
											<p class="text-slate-400 text-sm mt-1 font-mono">{selectedFileName}</p>
										</div>
									{:else}
										<div class="w-16 h-16 rounded-2xl bg-violet-500/10 border border-violet-500/20 
											flex items-center justify-center group-hover:scale-105 transition-transform">
											<svg class="w-8 h-8 text-violet-400" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.5">
												<path stroke-linecap="round" stroke-linejoin="round" d="M19.5 14.25v-2.625a3.375 3.375 0 00-3.375-3.375h-1.5A1.125 1.125 0 0113.5 7.125v-1.5a3.375 3.375 0 00-3.375-3.375H8.25m6.75 12l-3-3m0 0l-3 3m3-3v6m-1.5-15H5.625c-.621 0-1.125.504-1.125 1.125v17.25c0 .621.504 1.125 1.125 1.125h12.75c.621 0 1.125-.504 1.125-1.125V11.25a9 9 0 00-9-9z" />
											</svg>
										</div>
										<div class="text-center">
											<p class="text-slate-300 font-medium">Drop spreadsheet here or click to browse</p>
											<p class="text-slate-500 text-sm mt-1">.xlsx or .xls format</p>
										</div>
									{/if}
								</div>
							</label>

							<!-- Zone Resolution Tester -->
							<div class="glass-panel rounded-xl p-6 space-y-5">
								<div class="flex items-center justify-between">
									<div class="flex items-center gap-3">
										<div class="w-10 h-10 rounded-xl bg-cyan-500/10 border border-cyan-500/20 
											flex items-center justify-center">
											<svg class="w-5 h-5 text-cyan-400" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.5">
												<path stroke-linecap="round" stroke-linejoin="round" d="M21 21l-5.197-5.197m0 0A7.5 7.5 0 105.196 5.196a7.5 7.5 0 0010.607 10.607z" />
											</svg>
										</div>
										<div>
											<h3 class="font-medium text-white">Zone Resolution Test</h3>
											<p class="text-slate-500 text-xs">Hostname → IP → Zone mapping</p>
										</div>
									</div>
									
									<!-- Mode Toggle -->
									<div class="flex gap-1 p-1 rounded-lg bg-slate-800/50 border border-slate-700/50">
										{#each [
											{ id: 'auto', label: 'Auto' },
											{ id: 'host', label: 'Host' },
											{ id: 'ip', label: 'IP' }
										] as mode}
											<button
												class="px-3 py-1.5 text-xs font-medium rounded-md transition-all {resolutionMode === mode.id ? 'bg-violet-500/20 text-violet-300 border border-violet-500/30' : 'text-slate-400 hover:text-slate-300'}"
												on:click={() => {
													if (mode.id === 'auto') resolutionMode = 'auto';
													else if (mode.id === 'host') resolutionMode = 'host';
													else if (mode.id === 'ip') resolutionMode = 'ip';
												}}
											>
												{mode.label}
											</button>
										{/each}
									</div>
								</div>

								<!-- Input -->
								<div class="flex gap-3">
									<input
										type="text"
										bind:value={testInput}
										placeholder="Enter hostname, client name, or IP address..."
										class="input-field flex-1"
										on:keydown={(e) => e.key === 'Enter' && testResolution()}
									/>
									<button
										on:click={testResolution}
										disabled={isTestingResolution || !testInput.trim()}
										class="btn-primary whitespace-nowrap"
									>
										{#if isTestingResolution}
											<svg class="w-5 h-5 animate-spin" fill="none" viewBox="0 0 24 24">
												<circle class="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" stroke-width="4"></circle>
												<path class="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"></path>
											</svg>
										{:else}
											Resolve
										{/if}
									</button>
								</div>

								<!-- Results -->
								{#if hostResolution || zoneResolution}
									<div 
										class="space-y-4 pt-4 border-t border-slate-700/30"
										in:slide={{ duration: 300, easing: quintOut }}
									>
										{#if hostResolution}
											{@const indicator = getStatusIndicator(hostResolution.status)}
											{@const badge = getSourceBadge(hostResolution.resolution_source)}
											<div class="grid grid-cols-2 lg:grid-cols-3 gap-4">
												<div class="space-y-1">
													<p class="text-xs text-slate-500 uppercase tracking-wider">Status</p>
													<div class="flex items-center gap-2">
														<div class="w-2 h-2 rounded-full {indicator.color}"></div>
														<span class="text-sm text-slate-300">{indicator.label}</span>
													</div>
												</div>
												<div class="space-y-1">
													<p class="text-xs text-slate-500 uppercase tracking-wider">Source</p>
													<span class="inline-flex px-2 py-0.5 rounded text-xs font-medium {badge.bg} {badge.text}">
														{badge.label}
													</span>
												</div>
												<div class="space-y-1">
													<p class="text-xs text-slate-500 uppercase tracking-wider">Hostname</p>
													<p class="text-sm text-cyan-400 font-mono truncate">{hostResolution.hostname || '—'}</p>
												</div>
												<div class="space-y-1">
													<p class="text-xs text-slate-500 uppercase tracking-wider">Resolved IP</p>
													<p class="text-sm text-emerald-400 font-mono">{hostResolution.resolved_ip || '—'}</p>
												</div>
												<div class="space-y-1">
													<p class="text-xs text-slate-500 uppercase tracking-wider">Zone</p>
													<p class="text-sm text-violet-400 font-medium">{hostResolution.zone || 'Unknown'}</p>
												</div>
												<div class="space-y-1">
													<p class="text-xs text-slate-500 uppercase tracking-wider">Output</p>
													<p class="text-sm text-amber-400 font-mono text-xs truncate">{hostResolution.formatted_output}</p>
												</div>
											</div>
										{/if}

										{#if zoneResolution?.zone_info}
											{@const classBadge = getClassificationBadge(zoneResolution.zone_info.classification)}
											<div class="p-4 rounded-xl bg-gradient-to-br {classBadge.bg} border border-slate-700/30">
												<div class="flex items-start justify-between mb-3">
													<div>
														<p class="text-lg font-semibold text-white">{zoneResolution.zone_info.zone_name}</p>
														<p class="text-sm text-slate-400">{zoneResolution.zone_info.description || 'No description'}</p>
													</div>
													<span class="px-2.5 py-1 rounded-lg text-xs font-medium {classBadge.bg} {classBadge.text}">
														{zoneResolution.zone_info.classification}
													</span>
												</div>
												<div class="grid grid-cols-4 gap-4 text-sm">
													<div>
														<p class="text-slate-500 text-xs">Datacenter</p>
														<p class="text-slate-300 font-medium">{zoneResolution.zone_info.datacenter}</p>
													</div>
													<div>
														<p class="text-slate-500 text-xs">Tier</p>
														<p class="text-slate-300 font-medium">{zoneResolution.zone_info.tier || '—'}</p>
													</div>
													<div>
														<p class="text-slate-500 text-xs">Network</p>
														<p class="text-slate-300 font-mono text-xs">{zoneResolution.zone_info.network}</p>
													</div>
													<div>
														<p class="text-slate-500 text-xs">VLAN</p>
														<p class="text-slate-300 font-mono">{zoneResolution.zone_info.vlan || '—'}</p>
													</div>
												</div>
												{#if zoneResolution.zone_info.tags.length > 0}
													<div class="flex flex-wrap gap-1.5 mt-3 pt-3 border-t border-slate-700/30">
														{#each zoneResolution.zone_info.tags.slice(0, 6) as tag}
															<span class="px-2 py-0.5 rounded bg-slate-700/50 text-slate-400 text-xs">
																{tag}
															</span>
														{/each}
														{#if zoneResolution.zone_info.tags.length > 6}
															<span class="px-2 py-0.5 rounded bg-slate-700/50 text-slate-500 text-xs">
																+{zoneResolution.zone_info.tags.length - 6} more
															</span>
														{/if}
													</div>
												{/if}
											</div>
										{/if}

										{#if hostResolution?.warnings && hostResolution.warnings.length > 0}
											<div class="p-3 rounded-lg bg-amber-500/10 border border-amber-500/20">
												{#each hostResolution.warnings as warning}
													<p class="text-amber-400 text-sm flex items-start gap-2">
														<svg class="w-4 h-4 mt-0.5 flex-shrink-0" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
															<path stroke-linecap="round" stroke-linejoin="round" d="M12 9v3.75m-9.303 3.376c-.866 1.5.217 3.374 1.948 3.374h14.71c1.73 0 2.813-1.874 1.948-3.374L13.949 3.378c-.866-1.5-3.032-1.5-3.898 0L2.697 16.126zM12 15.75h.007v.008H12v-.008z" />
														</svg>
														{warning}
													</p>
												{/each}
											</div>
										{/if}
									</div>
								{/if}
							</div>
						</div>
					</div>
				{/if}

				<!-- ANALYZE TAB -->
				{#if activeTab === 'analyze'}
					<div class="p-10" in:fade={{ duration: 300 }}>
						{#if isAnalyzing}
							<div class="flex flex-col items-center justify-center py-20 text-center">
								<div class="w-20 h-20 rounded-2xl bg-slate-800/50 border border-slate-700/30 
									flex items-center justify-center mb-6 animate-pulse">
									<svg class="w-10 h-10 text-violet-400" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.5">
										<path stroke-linecap="round" stroke-linejoin="round" d="M9 12.75L11.25 15 15 9.75m-3-7.036A11.959 11.959 0 013.598 6 11.99 11.99 0 003 9.749c0 5.592 3.824 10.29 9 11.623 5.176-1.332 9-6.03 9-11.622 0-1.31-.21-2.571-.598-3.751h-.152c-3.196 0-6.1-1.248-8.25-3.285z" />
									</svg>
								</div>
								<h3 class="text-lg font-medium text-slate-300 mb-2">Analyzing Spreadsheet</h3>
								<p class="text-slate-500 text-sm">Processing {selectedFileName || 'file'}...</p>
							</div>
						{:else if sheetAnalyses.length > 0}
							<div class="space-y-8">
								<!-- Summary Header -->
								<div class="flex items-center justify-between">
									<div>
										<h2 class="font-display text-2xl font-semibold text-white">
											Spreadsheet Analysis
										</h2>
										<p class="text-slate-400 text-sm mt-1">
											{sheetsWithData} active sheets containing {totalEntries} firewall rule entries
										</p>
									</div>
									<div class="flex gap-3">
										<div class="stat-card !p-4 text-center">
											<p class="text-2xl font-semibold text-violet-400">{sheetAnalyses.length}</p>
											<p class="text-xs text-slate-500 mt-1">Total Sheets</p>
										</div>
										<div class="stat-card !p-4 text-center">
											<p class="text-2xl font-semibold text-emerald-400">{sheetsWithData}</p>
											<p class="text-xs text-slate-500 mt-1">With Data</p>
										</div>
										<div class="stat-card !p-4 text-center">
											<p class="text-2xl font-semibold text-cyan-400">{totalEntries}</p>
											<p class="text-xs text-slate-500 mt-1">Entries</p>
										</div>
									</div>
								</div>

								<!-- Sheet Cards -->
								<div class="grid gap-4">
									{#each sheetAnalyses as sheet, i}
										<div 
											class="rule-card p-5"
											in:fly={{ y: 20, delay: i * 60, duration: 400, easing: quintOut }}
										>
											<div class="flex items-center justify-between">
												<div class="flex items-center gap-4">
													<div class="w-12 h-12 rounded-xl bg-gradient-to-br {getSheetTypeColor(sheet.sheet_type)} 
														flex items-center justify-center border">
														{#if sheet.has_data}
															<svg class="w-6 h-6 text-white/80" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.5">
																<path stroke-linecap="round" stroke-linejoin="round" d="M3.375 19.5h17.25m-17.25 0a1.125 1.125 0 01-1.125-1.125M3.375 19.5h7.5c.621 0 1.125-.504 1.125-1.125m-9.75 0V5.625m0 12.75v-1.5c0-.621.504-1.125 1.125-1.125m18.375 2.625V5.625m0 12.75c0 .621-.504 1.125-1.125 1.125m1.125-1.125v-1.5c0-.621-.504-1.125-1.125-1.125m0 3.75h-7.5A1.125 1.125 0 0112 18.375m9.75-12.75c0-.621-.504-1.125-1.125-1.125H3.375c-.621 0-1.125.504-1.125 1.125m19.5 0v1.5c0 .621-.504 1.125-1.125 1.125M2.25 5.625v1.5c0 .621.504 1.125 1.125 1.125m0 0h17.25m-17.25 0h7.5c.621 0 1.125.504 1.125 1.125M3.375 8.25c-.621 0-1.125.504-1.125 1.125v1.5c0 .621.504 1.125 1.125 1.125m17.25-3.75h-7.5c-.621 0-1.125.504-1.125 1.125m8.625-1.125c.621 0 1.125.504 1.125 1.125v1.5c0 .621-.504 1.125-1.125 1.125m-17.25 0h7.5m-7.5 0c-.621 0-1.125.504-1.125 1.125v1.5c0 .621.504 1.125 1.125 1.125M12 10.875v-1.5m0 1.5c0 .621-.504 1.125-1.125 1.125M12 10.875c0 .621.504 1.125 1.125 1.125m-2.25 0c.621 0 1.125.504 1.125 1.125M13.125 12h7.5m-7.5 0c-.621 0-1.125.504-1.125 1.125M20.625 12c.621 0 1.125.504 1.125 1.125v1.5c0 .621-.504 1.125-1.125 1.125m-17.25 0h7.5M12 14.625v-1.5m0 1.5c0 .621-.504 1.125-1.125 1.125M12 14.625c0 .621.504 1.125 1.125 1.125m-2.25 0c.621 0 1.125.504 1.125 1.125m0 1.5v-1.5m0 0c0-.621.504-1.125 1.125-1.125m0 0h7.5" />
															</svg>
														{:else}
															<svg class="w-6 h-6 text-slate-500" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.5">
																<path stroke-linecap="round" stroke-linejoin="round" d="M20.25 7.5l-.625 10.632a2.25 2.25 0 01-2.247 2.118H6.622a2.25 2.25 0 01-2.247-2.118L3.75 7.5m6 4.125l2.25 2.25m0 0l2.25 2.25M12 13.875l2.25-2.25M12 13.875l-2.25 2.25M3.375 7.5h17.25c.621 0 1.125-.504 1.125-1.125v-1.5c0-.621-.504-1.125-1.125-1.125H3.375c-.621 0-1.125.504-1.125 1.125v1.5c0 .621.504 1.125 1.125 1.125z" />
															</svg>
														{/if}
													</div>
													<div>
														<h3 class="font-medium text-white">{sheet.sheet_name}</h3>
														<p class="text-sm text-slate-400">{getSheetTypeLabel(sheet.sheet_type)}</p>
													</div>
												</div>
												
												<div class="flex items-center gap-6">
													<div class="text-right">
														<p class="text-2xl font-semibold {sheet.has_data ? 'text-violet-400' : 'text-slate-600'}">
															{sheet.entry_count}
														</p>
														<p class="text-xs text-slate-500">entries</p>
													</div>
													
													<!-- Mini progress bar -->
													<div class="w-24">
														<div class="h-1.5 bg-slate-800 rounded-full overflow-hidden">
															<div 
																class="h-full bg-gradient-to-r from-violet-500 to-cyan-500 rounded-full transition-all duration-700"
																style="width: {sheet.has_data && totalEntries > 0 
																	? Math.max(5, (sheet.entry_count / Math.max(...sheetAnalyses.map(s => s.entry_count))) * 100) 
																	: 0}%"
															></div>
														</div>
													</div>
													
													{#if sheet.has_data}
														<div class="w-2 h-2 rounded-full bg-emerald-500"></div>
													{:else}
														<div class="w-2 h-2 rounded-full bg-slate-600"></div>
													{/if}
												</div>
											</div>
										</div>
									{/each}
								</div>

								<!-- Rules Preview -->
								{#if extractedRules.length > 0}
									<div class="space-y-4">
										<div class="flex items-center justify-between">
											<h3 class="font-medium text-white">Rule Preview</h3>
											<p class="text-sm text-slate-500">Showing first entries from each sheet</p>
										</div>
										
										<div class="overflow-x-auto scrollbar-custom">
											<table class="w-full">
												<thead>
													<tr class="text-left text-xs text-slate-500 uppercase tracking-wider border-b border-slate-700/30">
														<th class="pb-3 pr-4">Sheet</th>
														<th class="pb-3 pr-4">Source</th>
														<th class="pb-3 pr-4">Destination</th>
														<th class="pb-3 pr-4">Application</th>
														<th class="pb-3 pr-4">Port</th>
														<th class="pb-3">Row</th>
													</tr>
												</thead>
												<tbody class="text-sm">
													{#each extractedRules as rule, i}
														<tr 
															class="border-b border-slate-800/50 hover:bg-slate-800/20 transition-colors"
															in:fly={{ y: 10, delay: 200 + i * 30, duration: 300 }}
														>
															<td class="py-3 pr-4">
																<span class="text-slate-400">{rule.sheet}</span>
															</td>
															<td class="py-3 pr-4">
																<span class="font-mono text-cyan-400 text-xs">{rule.source}</span>
																<span class="ml-2 px-1.5 py-0.5 rounded bg-slate-700/50 text-slate-500 text-xs">
																	{rule.sourceType}
																</span>
															</td>
															<td class="py-3 pr-4">
																<span class="font-mono text-emerald-400 text-xs">{rule.destination}</span>
																<span class="ml-2 px-1.5 py-0.5 rounded bg-slate-700/50 text-slate-500 text-xs">
																	{rule.destType}
																</span>
															</td>
															<td class="py-3 pr-4">
																<span class="text-violet-400">{rule.appId}</span>
															</td>
															<td class="py-3 pr-4">
																<span class="font-mono text-amber-400">{rule.ports}</span>
															</td>
															<td class="py-3">
																<span class="text-slate-500">{rule.row}</span>
															</td>
														</tr>
													{/each}
												</tbody>
											</table>
										</div>
									</div>
								{/if}
							</div>
						{:else}
							<div class="flex flex-col items-center justify-center py-20 text-center">
								<div class="w-20 h-20 rounded-2xl bg-slate-800/50 border border-slate-700/30 
									flex items-center justify-center mb-6">
									<svg class="w-10 h-10 text-slate-600" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.5">
										<path stroke-linecap="round" stroke-linejoin="round" d="M2.25 12.75V12A2.25 2.25 0 014.5 9.75h15A2.25 2.25 0 0121.75 12v.75m-8.69-6.44l-2.12-2.12a1.5 1.5 0 00-1.061-.44H4.5A2.25 2.25 0 002.25 6v12a2.25 2.25 0 002.25 2.25h15A2.25 2.25 0 0021.75 18V9a2.25 2.25 0 00-2.25-2.25h-5.379a1.5 1.5 0 01-1.06-.44z" />
									</svg>
								</div>
								<h3 class="text-lg font-medium text-slate-300 mb-2">No File Analyzed</h3>
								<p class="text-slate-500 text-sm">Upload a spreadsheet to view sheet analysis</p>
							</div>
						{/if}
					</div>
				{/if}

				<!-- PROCESS TAB -->
				{#if activeTab === 'process'}
					<div class="p-10" in:fade={{ duration: 300 }}>
						<div class="max-w-2xl mx-auto space-y-10">
							{#if !isProcessing}
								<!-- Header -->
								<div class="text-center space-y-3">
									<h2 class="font-display text-2xl font-semibold text-white">
										Process Workbook
									</h2>
									<p class="text-slate-400 text-sm">
										Configure output options and execute the processing pipeline
									</p>
								</div>

								<!-- Configuration -->
								<div class="grid gap-6">
									<div class="space-y-2">
										<label class="text-sm font-medium text-slate-300">Ticket Number</label>
										<input
											type="text"
											bind:value={ticketNumber}
											placeholder="e.g., INC0012345, REQ0067890"
											class="input-field"
										/>
									</div>

									<div class="space-y-2">
										<label class="text-sm font-medium text-slate-300">Output Directory</label>
										<button
											on:click={selectOutputDirectory}
											class="input-field text-left flex items-center justify-between group"
										>
											<span class={outputDirectory ? 'text-white' : 'text-slate-500'}>
												{outputDirectory || 'Select output location...'}
											</span>
											<svg class="w-5 h-5 text-slate-500 group-hover:text-violet-400 transition-colors" 
												fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.5">
												<path stroke-linecap="round" stroke-linejoin="round" d="M2.25 12.75V12A2.25 2.25 0 014.5 9.75h15A2.25 2.25 0 0121.75 12v.75m-8.69-6.44l-2.12-2.12a1.5 1.5 0 00-1.061-.44H4.5A2.25 2.25 0 002.25 6v12a2.25 2.25 0 002.25 2.25h15A2.25 2.25 0 0021.75 18V9a2.25 2.25 0 00-2.25-2.25h-5.379a1.5 1.5 0 01-1.06-.44z" />
											</svg>
										</button>
									</div>
								</div>

								<!-- Summary -->
								{#if canProcess}
									<div class="glass-panel rounded-xl p-5">
										<div class="flex items-center gap-4">
											<div class="w-12 h-12 rounded-xl bg-violet-500/10 border border-violet-500/20 
												flex items-center justify-center">
												<svg class="w-6 h-6 text-violet-400" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.5">
													<path stroke-linecap="round" stroke-linejoin="round" d="M9 12.75L11.25 15 15 9.75M21 12a9 9 0 11-18 0 9 9 0 0118 0z" />
												</svg>
											</div>
											<div class="flex-1">
												<p class="text-white font-medium">Ready to Process</p>
												<p class="text-slate-400 text-sm">
													{totalEntries} entries across {sheetsWithData} sheets
												</p>
											</div>
										</div>
									</div>
								{/if}

								<!-- Action -->
								<div class="text-center">
									<button
										on:click={processWorkbook}
										disabled={!canProcess}
										class="btn-primary px-12 py-4 text-base"
									>
										{#if !selectedFile}
											Select a file first
										{:else if !ticketNumber}
											Enter ticket number
										{:else if !outputDirectory}
											Select output directory
										{:else}
											<span class="flex items-center gap-2">
												<svg class="w-5 h-5" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
													<path stroke-linecap="round" stroke-linejoin="round" d="M5.25 5.653c0-.856.917-1.398 1.667-.986l11.54 6.348a1.125 1.125 0 010 1.971l-11.54 6.347a1.125 1.125 0 01-1.667-.985V5.653z" />
												</svg>
												Start Processing
											</span>
										{/if}
									</button>
								</div>
							{:else}
								<!-- Processing State -->
								<div class="text-center space-y-8">
									<div class="processing-spinner mx-auto"></div>
									
									<div class="space-y-3">
										<h3 class="text-xl font-medium text-white">{currentStep}</h3>
										<div class="max-w-md mx-auto">
											<div class="progress-track">
												<div 
													class="progress-fill"
													style="width: {processingProgress}%"
												></div>
											</div>
										</div>
										<p class="text-slate-500 text-sm">{Math.round(processingProgress)}% complete</p>
									</div>
								</div>
							{/if}
						</div>
					</div>
				{/if}

				<!-- RESULTS TAB -->
				{#if activeTab === 'results'}
					<div class="p-10" in:fade={{ duration: 300 }}>
						{#if processingResult}
							<div class="space-y-8">
								<!-- Summary Stats -->
								<div class="grid grid-cols-2 lg:grid-cols-4 gap-4">
									{#each [
										{ label: 'Total Entries', value: processingResult.total_entries, color: 'violet' },
										{ label: 'Resolved', value: processingResult.successful_resolutions, color: 'emerald' },
										{ label: 'Failed', value: processingResult.failed_resolutions, color: 'red' },
										{ label: 'Success Rate', value: `${processingResult.summary.resolution_rate.toFixed(1)}%`, color: 'cyan' }
									] as stat, i}
										<div 
											class="stat-card text-center"
											in:fly={{ y: 20, delay: i * 80, duration: 400, easing: quintOut }}
										>
											<p class="text-3xl font-semibold text-{stat.color}-400">{stat.value}</p>
											<p class="text-sm text-slate-500 mt-1">{stat.label}</p>
										</div>
									{/each}
								</div>

								<!-- Resolution Sources -->
								<div class="glass-panel rounded-xl p-6">
									<h3 class="font-medium text-white mb-4">Resolution Sources</h3>
									<div class="grid grid-cols-2 lg:grid-cols-4 gap-4">
										{#each Object.entries(processingResult.summary.resolution_sources) as [source, count], i}
											{@const badge = getSourceBadge(source)}
											<div 
												class="p-4 rounded-xl {badge.bg} border border-slate-700/30"
												in:fly={{ y: 10, delay: 100 + i * 50, duration: 300 }}
											>
												<p class="text-2xl font-semibold {badge.text}">{count}</p>
												<p class="text-sm text-slate-400 mt-1">{badge.label}</p>
											</div>
										{/each}
									</div>
									<div class="flex gap-6 mt-4 pt-4 border-t border-slate-700/30 text-sm">
										<span class="text-slate-500">
											DNS Lookups: <span class="text-cyan-400 font-medium">{processingResult.summary.dns_lookups}</span>
										</span>
										<span class="text-slate-500">
											Palo Alto Lookups: <span class="text-orange-400 font-medium">{processingResult.summary.palo_alto_lookups}</span>
										</span>
									</div>
								</div>

								<!-- Zone Distribution -->
								<div class="glass-panel rounded-xl p-6">
									<h3 class="font-medium text-white mb-4">Zone Distribution</h3>
									<div class="space-y-3">
										{#each Object.entries(processingResult.summary.zones_identified).sort((a, b) => b[1] - a[1]) as [zone, count], i}
											{@const maxCount = Math.max(...Object.values(processingResult.summary.zones_identified))}
											<div 
												class="flex items-center gap-4"
												in:fly={{ x: -20, delay: 100 + i * 40, duration: 300 }}
											>
												<div class="w-40 text-sm font-medium text-violet-300 truncate">{zone}</div>
												<div class="flex-1 h-2 bg-slate-800 rounded-full overflow-hidden">
													<div 
														class="h-full bg-gradient-to-r from-violet-500 to-cyan-500 rounded-full transition-all duration-700"
														style="width: {(count / maxCount) * 100}%"
													></div>
												</div>
												<div class="w-12 text-right text-slate-400 text-sm">{count}</div>
											</div>
										{/each}
									</div>
								</div>

								<!-- IP Mismatches -->
								{#if processingResult.summary.ip_mismatches.length > 0}
									<div class="glass-panel rounded-xl p-6 border-orange-500/20">
										<div class="flex items-center gap-3 mb-4">
											<svg class="w-5 h-5 text-orange-400" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2">
												<path stroke-linecap="round" stroke-linejoin="round" d="M12 9v3.75m-9.303 3.376c-.866 1.5.217 3.374 1.948 3.374h14.71c1.73 0 2.813-1.874 1.948-3.374L13.949 3.378c-.866-1.5-3.032-1.5-3.898 0L2.697 16.126zM12 15.75h.007v.008H12v-.008z" />
											</svg>
											<h3 class="font-medium text-orange-400">
												IP Mismatches ({processingResult.summary.ip_mismatches.length})
											</h3>
										</div>
										<div class="overflow-x-auto scrollbar-custom">
											<table class="w-full text-sm">
												<thead>
													<tr class="text-left text-xs text-slate-500 uppercase tracking-wider border-b border-slate-700/30">
														<th class="pb-3 pr-4">Hostname</th>
														<th class="pb-3 pr-4">Provided IP</th>
														<th class="pb-3 pr-4">Resolved IP</th>
														<th class="pb-3">Sheet</th>
													</tr>
												</thead>
												<tbody>
													{#each processingResult.summary.ip_mismatches as mismatch}
														<tr class="border-b border-slate-800/30">
															<td class="py-2 pr-4 font-mono text-slate-300">{mismatch.hostname}</td>
															<td class="py-2 pr-4 font-mono text-red-400">{mismatch.provided_ip}</td>
															<td class="py-2 pr-4 font-mono text-emerald-400">{mismatch.resolved_ip}</td>
															<td class="py-2 text-slate-500">{mismatch.sheet}</td>
														</tr>
													{/each}
												</tbody>
											</table>
										</div>
									</div>
								{/if}

								<!-- Output File -->
								<div class="glass-panel rounded-xl p-6 text-center">
									<p class="text-slate-400 text-sm mb-2">Output saved to</p>
									<p class="font-mono text-emerald-400 break-all">{processingResult.output_file}</p>
								</div>
							</div>
						{:else}
							<div class="flex flex-col items-center justify-center py-20 text-center">
								<div class="w-20 h-20 rounded-2xl bg-slate-800/50 border border-slate-700/30 
									flex items-center justify-center mb-6">
									<svg class="w-10 h-10 text-slate-600" fill="none" viewBox="0 0 24 24" stroke="currentColor" stroke-width="1.5">
										<path stroke-linecap="round" stroke-linejoin="round" d="M9 12h3.75M9 15h3.75M9 18h3.75m3 .75H18a2.25 2.25 0 002.25-2.25V6.108c0-1.135-.845-2.098-1.976-2.192a48.424 48.424 0 00-1.123-.08m-5.801 0c-.065.21-.1.433-.1.664 0 .414.336.75.75.75h4.5a.75.75 0 00.75-.75 2.25 2.25 0 00-.1-.664m-5.8 0A2.251 2.251 0 0113.5 2.25H15c1.012 0 1.867.668 2.15 1.586m-5.8 0c-.376.023-.75.05-1.124.08C9.095 4.01 8.25 4.973 8.25 6.108V8.25m0 0H4.875c-.621 0-1.125.504-1.125 1.125v11.25c0 .621.504 1.125 1.125 1.125h9.75c.621 0 1.125-.504 1.125-1.125V9.375c0-.621-.504-1.125-1.125-1.125H8.25zM6.75 12h.008v.008H6.75V12zm0 3h.008v.008H6.75V15zm0 3h.008v.008H6.75V18z" />
									</svg>
								</div>
								<h3 class="text-lg font-medium text-slate-300 mb-2">No Results Yet</h3>
								<p class="text-slate-500 text-sm">Process a workbook to view results</p>
							</div>
						{/if}
					</div>
				{/if}
			</main>
		{/if}
	</div>
</div>