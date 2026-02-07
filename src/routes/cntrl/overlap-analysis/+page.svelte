<script lang="ts">
  import { onMount, onDestroy } from 'svelte';
  import { fade, fly, slide, scale } from 'svelte/transition';
	import { cubicOut, backOut, elasticOut } from 'svelte/easing';
	import { apiClient } from '$lib/api/client';
  import { activeConnection, connectionService } from '$lib/stores/connections';
  import {
		ZONE_CATEGORIES, 
		ALL_ZONES, 
		DEFAULT_CRITERIA,
		isValidNetworkInput,
		type SearchCriteria,
		type MatchingRule,
		type ZoneCategory,
		type FieldName,
		type AddressObject,
		type AddressGroup,
		type ServiceObject,
		type ServiceGroup,
		type ApplicationObject,
		type ApplicationGroup
	} from '$lib/types/overlap-analysis';
	import {
    loadAllPolicyObjects,
		searchRules,
		formatAddressValue,
		formatServiceValue,
		type PolicyObjects,
		type SearchResult,
		type FetchProgress
  } from '$lib/api/overlap-analysis-api';

	// ═══════════════════════════════════════════════════════════════════════════════
	// STATE
	// ═══════════════════════════════════════════════════════════════════════════════

	// Connection & Device Groups
	let deviceGroups: string[] = [];
	let selectedDeviceGroup = '';
	let connectionError: string | null = null;
	let loadingDeviceGroups = false;

	// Policy Objects (loaded from Panorama)
	let policyObjects: PolicyObjects | null = null;
  let loadingObjects = false;
	let objectsError: string | null = null;

	// Zones - Using static ZONE_CATEGORIES for consistency
	// Dynamic zone loading was inconsistent, so we now use the well-defined static list
	let loadingZones = false;

	// Search Criteria
	let criteria: SearchCriteria = { ...DEFAULT_CRITERIA };
	let fieldInputs: Record<FieldName, string> = {
		sourceZones: '',
		sourceAddresses: '',
		sourceUsers: '',
		destinationZones: '',
		destinationAddresses: '',
		applications: '',
		services: ''
	};

	// Dropdown State
	let activeDropdown: FieldName | null = null;

	// Search Results
	let matchingRules: MatchingRule[] = [];
	let searchResult: SearchResult | null = null;
	let isSearching = false;
	let searchComplete = false;
	let searchError: string | null = null;
	let searchProgress: FetchProgress | null = null;

	// Rule Detail Modal
  let selectedRule: MatchingRule | null = null;
	let showRuleModal = false;

  // UI State
	let mounted = false;

	// ═══════════════════════════════════════════════════════════════════════════════
	// COMPUTED VALUES
	// ═══════════════════════════════════════════════════════════════════════════════

	// Check if any criteria is set
	$: hasCriteria = 
		criteria.sourceZones.length > 0 ||
		criteria.sourceAddresses.length > 0 ||
		criteria.sourceUsers.length > 0 ||
		criteria.destinationZones.length > 0 ||
		criteria.destinationAddresses.length > 0 ||
		criteria.applications.length > 0 ||
		criteria.services.length > 0 ||
		criteria.action !== 'any';

	// Filtered zones based on search - always use static ZONE_CATEGORIES
	$: filteredSourceZones = filterZoneCategories(fieldInputs.sourceZones);
	$: filteredDestZones = filterZoneCategories(fieldInputs.destinationZones);

	// Filtered policy objects based on search
	$: filteredAddresses = filterAddresses(
		activeDropdown === 'sourceAddresses' ? fieldInputs.sourceAddresses : fieldInputs.destinationAddresses
	);
	$: filteredServices = filterServices(fieldInputs.services);
	$: filteredApplications = filterApplications(fieldInputs.applications);
	$: filteredUsers = filterUsers(fieldInputs.sourceUsers);

	// ═══════════════════════════════════════════════════════════════════════════════
	// LIFECYCLE
	// ═══════════════════════════════════════════════════════════════════════════════

  onMount(async () => {
		mounted = true;
		document.addEventListener('click', handleClickOutside);
		document.addEventListener('keydown', handleGlobalKeydown);
      await connectionService.ensurePrimaryPanorama();
		if ($activeConnection) await loadDeviceGroups();
	});

	// Load device groups when connection becomes available
	$: if ($activeConnection && !loadingDeviceGroups && deviceGroups.length === 0 && mounted) {
		loadDeviceGroups();
	}

	onDestroy(() => {
		document.removeEventListener('click', handleClickOutside);
		document.removeEventListener('keydown', handleGlobalKeydown);
	});

	// ═══════════════════════════════════════════════════════════════════════════════
	// DATA LOADING
	// ═══════════════════════════════════════════════════════════════════════════════

	async function loadDeviceGroups() {
		// Ensure connection is loaded first
		if (!$activeConnection) {
			await connectionService.ensurePrimaryPanorama();
			if (!$activeConnection) {
				connectionError = 'No active Palo Alto Panorama connection. Please configure a connection first.';
        return;
      }
		}
		
		if (loadingDeviceGroups) {
			return;
		}
		
		loadingDeviceGroups = true;
		connectionError = null;
		
		try {
			// Use direct REST API call like Policy Browser
			const groups = await apiClient.get<string[]>('/api/pa/device-groups');
			
			// Ensure groups is an array
			if (Array.isArray(groups)) {
				deviceGroups = groups;
				if (deviceGroups.length > 0) {
					selectedDeviceGroup = deviceGroups[0];
					await loadPolicyObjects();
				}
			} else {
				deviceGroups = [];
				connectionError = 'Invalid device groups response format';
			}
		} catch (err: any) {
			console.error('[OverlapAnalysis] Failed to load device groups:', err);
			const errorMsg = err?.message || err?.error || 'Unknown error';
			if (errorMsg.includes('No active Panorama connection')) {
				connectionError = 'No active Panorama connection. Please configure a connection first.';
			} else if (!errorMsg.includes('timeout')) {
				connectionError = `Failed to load device groups: ${errorMsg}`;
			}
			deviceGroups = [];
    } finally {
			loadingDeviceGroups = false;
		}
	}

	// Track current device group being loaded to prevent stale data from race conditions
	let loadingForDeviceGroup: string | null = null;

	async function loadPolicyObjects() {
		if (!selectedDeviceGroup) return;

		// Prevent concurrent loading - if already loading for this device group, skip
		if (loadingObjects && loadingForDeviceGroup === selectedDeviceGroup) {
			console.log(`[OverlapAnalysis] Already loading policy objects for ${selectedDeviceGroup}, skipping`);
			return;
		}

		// Store which device group we're loading for (to detect stale responses)
		const deviceGroupToLoad = selectedDeviceGroup;
		loadingForDeviceGroup = deviceGroupToLoad;
		loadingObjects = true;
		objectsError = null;

		try {
			// Load policy objects (zones use static ZONE_CATEGORIES now)
			const objects = await loadAllPolicyObjects(deviceGroupToLoad);

			// Only update state if we're still on the same device group (prevent stale data)
			if (selectedDeviceGroup === deviceGroupToLoad) {
				policyObjects = objects;
				console.log(`[OverlapAnalysis] Loaded policy objects for ${deviceGroupToLoad}, users: ${objects.users?.length ?? 0}`);
			} else {
				console.log(`[OverlapAnalysis] Discarding stale results for ${deviceGroupToLoad}, now on ${selectedDeviceGroup}`);
			}
		} catch (err) {
			// Only show error if still on same device group
			if (selectedDeviceGroup === deviceGroupToLoad) {
				objectsError = err instanceof Error ? err.message : 'Failed to load policy objects';
			}
		} finally {
			// Only clear loading state if this was the active load
			if (loadingForDeviceGroup === deviceGroupToLoad) {
				loadingObjects = false;
				loadingForDeviceGroup = null;
			}
		}
	}

	// Reload objects when device group changes
	$: if (selectedDeviceGroup && mounted) {
		loadPolicyObjects();
	}

	// ═══════════════════════════════════════════════════════════════════════════════
	// FILTERING FUNCTIONS
	// ═══════════════════════════════════════════════════════════════════════════════

	// Filter zones using static ZONE_CATEGORIES for consistent, reliable zone display
	function filterZoneCategories(search: string): ZoneCategory[] {
		if (!search || typeof search !== 'string' || !search.trim()) return ZONE_CATEGORIES;
		const term = search.toLowerCase();
		return ZONE_CATEGORIES
			.map(cat => ({
				...cat,
				zones: cat.zones.filter(z => z && typeof z === 'string' && z.toLowerCase().includes(term))
			}))
			.filter(cat => cat.zones.length > 0);
	}

	function filterAddresses(search: string): Array<{ name: string; value: string; type: 'address' | 'group' }> {
		if (!policyObjects) return [];
		
		const results: Array<{ name: string; value: string; type: 'address' | 'group' }> = [];
		const term = (search && typeof search === 'string') ? search.toLowerCase() : '';

		// Add predefined 'any'
		if (!search || 'any'.includes(term)) {
			results.push({ name: 'any', value: 'Any address', type: 'address' });
		}

		// Filter addresses
		for (const addr of policyObjects.addresses) {
			const addrName = addr['@name'];
			// Skip items with undefined or empty names
			if (!addrName || typeof addrName !== 'string' || addrName.trim() === '') continue;
			if (!search || addrName.toLowerCase().includes(term)) {
				results.push({
					name: addrName,
					value: formatAddressValue(addr),
					type: 'address'
				});
			}
		}

		// Filter address groups
		for (const grp of policyObjects.addressGroups) {
			const grpName = grp['@name'];
			// Skip items with undefined or empty names
			if (!grpName || typeof grpName !== 'string' || grpName.trim() === '') continue;
			if (!search || grpName.toLowerCase().includes(term)) {
				const memberCount = grp.static?.member?.length ?? 0;
				results.push({
					name: grpName,
					value: grp.dynamic ? 'Dynamic group' : `${memberCount} members`,
					type: 'group'
				});
			}
		}

		return results.slice(0, 100); // Limit for performance
	}

	function filterServices(search: string): Array<{ name: string; value: string; type: 'service' | 'group' | 'predefined' }> {
		const results: Array<{ name: string; value: string; type: 'service' | 'group' | 'predefined' }> = [];
		const term = (search && typeof search === 'string') ? search.toLowerCase() : '';

		// Predefined service values - these are special values used in Palo Alto policies
		const predefinedServices = [
			{ name: 'any', value: 'Any service/port' },
			{ name: 'application-default', value: 'App default ports' }
		];

		// Common well-known services (available as predefined in Palo Alto)
		const commonServices = [
			{ name: 'service-http', value: 'tcp/80' },
			{ name: 'service-https', value: 'tcp/443' },
			{ name: 'service-dns', value: 'udp/53, tcp/53' },
			{ name: 'service-smtp', value: 'tcp/25' },
			{ name: 'service-ldap', value: 'tcp/389' },
			{ name: 'service-ldaps', value: 'tcp/636' },
			{ name: 'service-ssh', value: 'tcp/22' },
			{ name: 'service-rdp', value: 'tcp/3389' },
			{ name: 'service-ftp', value: 'tcp/21' },
			{ name: 'service-ntp', value: 'udp/123' },
			{ name: 'service-snmp', value: 'udp/161-162' },
			{ name: 'service-syslog', value: 'udp/514' }
		];

		// Add predefined services
		for (const p of predefinedServices) {
			if (!search || p.name.includes(term) || p.value.toLowerCase().includes(term)) {
				results.push({ name: p.name, value: p.value, type: 'predefined' });
			}
		}

		// Add common services
		for (const svc of commonServices) {
			if (!search || svc.name.includes(term) || svc.value.includes(term)) {
				results.push({ name: svc.name, value: svc.value, type: 'predefined' });
			}
		}

		// Services from Panorama
		if (policyObjects?.services) {
			for (const svc of policyObjects.services) {
				const svcName = svc['@name'];
				// Skip items with undefined or empty names
				if (!svcName || typeof svcName !== 'string' || svcName.trim() === '') continue;
				// Skip if already in predefined list
				if (commonServices.some(p => p.name === svcName) || predefinedServices.some(p => p.name === svcName)) continue;
				if (!search || svcName.toLowerCase().includes(term)) {
					results.push({
						name: svcName,
						value: formatServiceValue(svc),
						type: 'service'
					});
				}
			}
		}

		// Service Groups from Panorama
		if (policyObjects?.serviceGroups) {
			for (const grp of policyObjects.serviceGroups) {
				const grpName = grp['@name'];
				// Skip items with undefined or empty names
				if (!grpName || typeof grpName !== 'string' || grpName.trim() === '') continue;
				if (!search || grpName.toLowerCase().includes(term)) {
					results.push({
						name: grpName,
						value: `${grp.members?.member?.length ?? 0} members`,
						type: 'group'
					});
				}
			}
		}

		return results.slice(0, 100);
	}

	function filterApplications(search: string): Array<{ name: string; category: string; risk?: number }> {
		const results: Array<{ name: string; category: string; risk?: number }> = [];
		const term = (search && typeof search === 'string') ? search.toLowerCase() : '';

		// Common APP-IDs that users frequently search for
		const commonAppIds = [
			{ name: 'any', category: 'predefined' },
			{ name: 'web-browsing', category: 'general-internet', risk: 3 },
			{ name: 'ssl', category: 'networking', risk: 1 },
			{ name: 'dns', category: 'networking', risk: 2 },
			{ name: 'icmp', category: 'networking', risk: 2 },
			{ name: 'ping', category: 'networking', risk: 2 },
			{ name: 'ssh', category: 'networking', risk: 2 },
			{ name: 'rdp', category: 'remote-access', risk: 4 },
			{ name: 'ms-rdp', category: 'remote-access', risk: 4 },
			{ name: 'ftp', category: 'file-sharing', risk: 3 },
			{ name: 'sftp', category: 'file-sharing', risk: 2 },
			{ name: 'smtp', category: 'email', risk: 2 },
			{ name: 'imap', category: 'email', risk: 2 },
			{ name: 'pop3', category: 'email', risk: 2 },
			{ name: 'ldap', category: 'networking', risk: 2 },
			{ name: 'active-directory', category: 'networking', risk: 2 },
			{ name: 'kerberos', category: 'networking', risk: 2 },
			{ name: 'ntp', category: 'networking', risk: 1 },
			{ name: 'snmp', category: 'networking', risk: 2 },
			{ name: 'syslog', category: 'networking', risk: 2 },
			{ name: 'mysql', category: 'database', risk: 3 },
			{ name: 'mssql-db', category: 'database', risk: 3 },
			{ name: 'oracle', category: 'database', risk: 3 },
			{ name: 'http-proxy', category: 'proxy', risk: 3 },
			{ name: 'microsoft-365', category: 'collaboration', risk: 2 },
			{ name: 'ms-teams', category: 'collaboration', risk: 2 },
			{ name: 'zoom', category: 'collaboration', risk: 2 },
			{ name: 'citrix', category: 'remote-access', risk: 3 },
			{ name: 'vmware', category: 'infrastructure', risk: 3 },
			{ name: 'github', category: 'software-development', risk: 2 },
			{ name: 'docker-base', category: 'infrastructure', risk: 3 }
		];

		// Add common APP-IDs first if they match
		for (const app of commonAppIds) {
			if (!search || app.name.includes(term) || app.category.includes(term)) {
				results.push(app);
			}
		}

		// Applications from Panorama API
		if (policyObjects?.applications) {
			const commonNames = new Set(commonAppIds.map(a => a.name));
			for (const app of policyObjects.applications) {
				const appName = app['@name'];
				// Skip items with undefined or empty names
				if (!appName || appName.trim() === '') continue;
				// Skip if already in common list
				if (commonNames.has(appName)) continue;
				if (!search || appName.toLowerCase().includes(term)) {
					results.push({
						name: appName,
						category: app.category ?? 'unknown',
						risk: app.risk
					});
				}
			}
		}

		// Application Groups from Panorama
		if (policyObjects?.applicationGroups) {
			for (const grp of policyObjects.applicationGroups) {
				const grpName = grp['@name'];
				// Skip items with undefined or empty names
				if (!grpName || grpName.trim() === '') continue;
				if (!search || grpName.toLowerCase().includes(term)) {
					results.push({
						name: grpName,
						category: 'group'
					});
				}
			}
		}

		return results.slice(0, 100);
	}

	function filterUsers(search: string): Array<{ name: string; type: 'user' | 'group' | 'predefined'; description?: string }> {
		const results: Array<{ name: string; type: 'user' | 'group' | 'predefined'; description?: string }> = [];
		const term = (search && typeof search === 'string') ? search.toLowerCase() : '';

		// Predefined special user values used in Palo Alto security policies
		const predefinedUsers = [
			{ name: 'any', description: 'All users (authenticated and unauthenticated)' },
			{ name: 'known-user', description: 'Any authenticated user' },
			{ name: 'unknown', description: 'Unauthenticated users' },
			{ name: 'pre-logon', description: 'Pre-logon GlobalProtect users' }
		];

		// Add matching predefined users
		for (const pu of predefinedUsers) {
			if (!search || pu.name.includes(term) || pu.description?.toLowerCase().includes(term)) {
				results.push({ name: pu.name, type: 'predefined', description: pu.description });
			}
		}

		// Add users from User-ID entries (now UserIdEntry objects with enhanced metadata)
		if (policyObjects?.users) {
			const userResults: Array<{ name: string; type: 'user' | 'group' | 'predefined'; description?: string }> = [];
			for (const entry of policyObjects.users) {
				// Skip items with undefined or empty names
				if (!entry || !entry.name || typeof entry.name !== 'string' || entry.name.trim() === '') continue;
				// Skip if already in predefined list
				if (predefinedUsers.some(p => p.name === entry.name)) continue;
				if (!search || entry.name.toLowerCase().includes(term)) {
					// Map entry.type to our display type
					// 'department' maps to 'group', others map directly
					const displayType = entry.type === 'department' ? 'group' : 
					                   (entry.type === 'predefined' ? 'predefined' : 
					                   (entry.type === 'group' ? 'group' : 'user')) as 'user' | 'group' | 'predefined';
					
					// Build description from available metadata
					let description = entry.description;
					if (entry.domain) {
						description = description 
							? `${description} (${entry.domain})`
							: `Domain: ${entry.domain}`;
					}
					
					userResults.push({
						name: entry.name,
						type: displayType,
						description
					});
				}
			}

			// Sort users alphabetically by name
			userResults.sort((a, b) => a.name.localeCompare(b.name));
			results.push(...userResults);
		}

		return results.slice(0, 100);
	}

	// ═══════════════════════════════════════════════════════════════════════════════
	// VALUE MANAGEMENT
	// ═══════════════════════════════════════════════════════════════════════════════

	function addValue(field: FieldName, value: string) {
		const arr = criteria[field] as string[];
		if (!arr.includes(value)) {
			criteria[field] = [...arr, value] as any;
		}
		fieldInputs[field] = '';
		activeDropdown = null;
	}

	function addCustomValue(field: FieldName) {
		const value = fieldInputs[field]?.trim();
		if (!value) return;
		
		const arr = criteria[field] as string[];
		if (!arr.includes(value)) {
			criteria[field] = [...arr, value] as any;
		}
		fieldInputs[field] = '';
		activeDropdown = null;
	}

	function removeValue(field: FieldName, value: string) {
		criteria[field] = (criteria[field] as string[]).filter(v => v !== value) as any;
	}

	function clearAll() {
		criteria = { ...DEFAULT_CRITERIA };
		fieldInputs = {
			sourceZones: '',
			sourceAddresses: '',
			sourceUsers: '',
			destinationZones: '',
			destinationAddresses: '',
			applications: '',
			services: ''
		};
		matchingRules = [];
		searchComplete = false;
		searchError = null;
	}

	// ═══════════════════════════════════════════════════════════════════════════════
	// SEARCH EXECUTION
	// ═══════════════════════════════════════════════════════════════════════════════

	async function executeSearch() {
		if (!selectedDeviceGroup) {
			searchError = 'No device group selected';
			return;
		}
		
		isSearching = true;
		searchError = null;
		searchComplete = false;
		searchResult = null;
		searchProgress = null;

		try {
			const result = await searchRules(
				selectedDeviceGroup, 
				criteria,
				(progress) => {
					searchProgress = progress;
				}
			);
			
			searchResult = result;
			matchingRules = result.rules;
			searchComplete = true;
			
			// Show errors if any
			if (result.errors.length > 0) {
				searchError = result.errors.join('\n');
			}
			
			// Log stats if available
			if (result.stats) {
				console.log('[OverlapAnalysis] Search complete:', {
					rulesFound: result.rules.length,
					totalScanned: result.stats.totalRulesScanned,
					duration: result.stats.searchDuration,
					errors: result.errors.length,
					warnings: result.warnings.length
				});
			}
		} catch (err) {
			console.error('[OverlapAnalysis] Search failed:', err);
			searchError = err instanceof Error ? err.message : 'Search failed unexpectedly';
			searchResult = null;
			matchingRules = [];
		} finally {
			isSearching = false;
			searchProgress = null;
		}
	}

	// ═══════════════════════════════════════════════════════════════════════════════
	// EVENT HANDLERS
	// ═══════════════════════════════════════════════════════════════════════════════

	function handleClickOutside(e: MouseEvent) {
		const target = e.target as HTMLElement;
		if (!target.closest('.dropdown-container')) {
			activeDropdown = null;
		}
	}

	function handleGlobalKeydown(e: KeyboardEvent) {
		// Ctrl+Enter to search
		if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') {
			e.preventDefault();
			executeSearch();
		}
		// Escape to close dropdown/modal
		if (e.key === 'Escape') {
			if (showRuleModal) {
				showRuleModal = false;
			} else {
				activeDropdown = null;
			}
		}
	}

	function handleFieldKeydown(e: KeyboardEvent, field: FieldName) {
		if (e.key === 'Enter' && fieldInputs[field]?.trim()) {
			e.preventDefault();
			addCustomValue(field);
		}
	}

	function toggleDropdown(field: FieldName) {
		activeDropdown = activeDropdown === field ? null : field;
	}

	function viewRuleDetail(rule: MatchingRule) {
		selectedRule = rule;
		showRuleModal = true;
	}

	// ═══════════════════════════════════════════════════════════════════════════════
	// UTILITIES
	// ═══════════════════════════════════════════════════════════════════════════════

	function formatNumber(n: number): string {
		return new Intl.NumberFormat().format(n);
	}

	function formatDate(d: Date): string {
		return d.toLocaleString();
	}

	function getRiskColor(risk?: number): string {
		if (!risk) return 'slate';
		if (risk <= 2) return 'emerald';
		if (risk <= 3) return 'amber';
		return 'rose';
	}
</script>

<!-- ═══════════════════════════════════════════════════════════════════════════════
     MAIN TEMPLATE
     ═══════════════════════════════════════════════════════════════════════════════ -->

<div class="overlap-analysis" class:mounted>
	<!-- Animated Background -->
	<div class="bg-container">
		<div class="bg-gradient"></div>
		<div class="bg-orb bg-orb-1"></div>
		<div class="bg-orb bg-orb-2"></div>
		<div class="bg-orb bg-orb-3"></div>
		<div class="bg-orb bg-orb-4"></div>
		<div class="bg-mesh"></div>
		<div class="bg-noise"></div>
          </div>

	<!-- Content -->
	<div class="main-content">
		<!-- Header -->
		<header class="page-header" in:fly={{ y: -30, duration: 600, easing: backOut }}>
			<div class="header-left">
				<div class="header-icon">
					<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
						<path d="M9 3H5a2 2 0 00-2 2v4m6-6h10a2 2 0 012 2v4M9 3v18m0 0h10a2 2 0 002-2v-4M9 21H5a2 2 0 01-2-2v-4m0-6v6m18-6v6" stroke-linecap="round" stroke-linejoin="round"/>
					</svg>
        </div>
				<div class="header-text">
					<h1>Overlap Analysis</h1>
					<p>Search and analyze security policy rules across your infrastructure</p>
        </div>
      </div>

			<div class="header-right">
				<div class="device-group-selector">
					<label>
						<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
							<rect x="2" y="3" width="20" height="14" rx="2"/>
							<path d="M8 21h8m-4-4v4"/>
						</svg>
						Device Group
					</label>
					<select bind:value={selectedDeviceGroup} disabled={deviceGroups.length === 0}>
						{#if deviceGroups.length === 0}
							<option value="">Loading...</option>
						{:else}
							{#each deviceGroups as dg}
								<option value={dg}>{dg}</option>
							{/each}
  {/if}
					</select>
				</div>

				{#if loadingObjects}
					<div class="loading-indicator">
						<div class="spinner-sm"></div>
						<span>Loading objects...</span>
              </div>
				{/if}
            </div>
		</header>

		<!-- Search Criteria Panel -->
		<section class="criteria-panel" in:fly={{ y: 30, duration: 600, delay: 100, easing: backOut }}>
			<div class="panel-glow"></div>
			
			<!-- Source Section -->
			<div class="criteria-row source-row">
				<div class="row-indicator">
					<div class="indicator-line"></div>
					<div class="indicator-dot"></div>
					<span class="indicator-label">SOURCE</span>
				</div>

				<div class="row-fields">
					<!-- Source Zone -->
					<div class="field-wrapper dropdown-container">
						<label class="field-label">Zone</label>
						<div class="field-input-wrapper">
							<div class="field-input" class:has-values={criteria.sourceZones.length > 0} class:active={activeDropdown === 'sourceZones'}>
								<div class="selected-values">
									{#each criteria.sourceZones as zone (zone)}
										<span class="value-chip source" in:scale={{ duration: 200 }} out:scale={{ duration: 150 }}>
											{zone}
											<button type="button" on:click|stopPropagation={() => removeValue('sourceZones', zone)}>
												<svg viewBox="0 0 24 24"><path d="M18 6L6 18M6 6l12 12"/></svg>
											</button>
										</span>
									{/each}
								</div>
								<input
									type="text"
									placeholder={criteria.sourceZones.length ? 'Add more...' : 'Select or type zone...'}
									bind:value={fieldInputs.sourceZones}
									on:focus={() => activeDropdown = 'sourceZones'}
									on:keydown={(e) => handleFieldKeydown(e, 'sourceZones')}
								/>
								<button type="button" class="dropdown-toggle" on:click|stopPropagation={() => toggleDropdown('sourceZones')}>
									<svg viewBox="0 0 24 24" class:rotated={activeDropdown === 'sourceZones'}><path d="M6 9l6 6 6-6"/></svg>
								</button>
							</div>

							{#if activeDropdown === 'sourceZones'}
								<div class="dropdown-panel zone-dropdown" transition:slide={{ duration: 200, easing: cubicOut }}>
								{#if fieldInputs.sourceZones.trim()}
									<button type="button" class="add-custom-option" on:click={() => addCustomValue('sourceZones')}>
										<svg viewBox="0 0 24 24"><path d="M12 5v14m-7-7h14"/></svg>
										<span>Add "<strong>{fieldInputs.sourceZones}</strong>"</span>
                </button>
								{/if}

								<div class="dropdown-scroll">
									<!-- Static zone categories for consistent, reliable zone selection -->
									{#each filteredSourceZones as category (category.id)}
										<div class="zone-category">
											<div class="category-header">
												<span class="category-icon">{category.icon}</span>
												<span class="category-name">{category.name}</span>
												<span class="category-count">{category.zones.length}</span>
											</div>
											<div class="category-zones">
												{#each category.zones as zone (zone)}
													<button
														type="button"
														class="zone-option"
														class:selected={criteria.sourceZones.includes(zone)}
														on:click={() => addValue('sourceZones', zone)}
													>
														<span class="zone-name">{zone}</span>
														{#if criteria.sourceZones.includes(zone)}
															<svg class="check-icon" viewBox="0 0 24 24"><path d="M5 13l4 4L19 7"/></svg>
														{/if}
													</button>
												{/each}
											</div>
										</div>
									{/each}
								</div>
							</div>
						{/if}
						</div>
					</div>

					<!-- Source Address -->
					<div class="field-wrapper dropdown-container">
						<label class="field-label">Address</label>
						<div class="field-input-wrapper">
							<div class="field-input" class:has-values={criteria.sourceAddresses.length > 0} class:active={activeDropdown === 'sourceAddresses'}>
							<div class="selected-values">
								{#each criteria.sourceAddresses as addr (addr)}
									<span class="value-chip source" in:scale={{ duration: 200 }} out:scale={{ duration: 150 }}>
										{addr}
										<button type="button" on:click|stopPropagation={() => removeValue('sourceAddresses', addr)}>
											<svg viewBox="0 0 24 24"><path d="M18 6L6 18M6 6l12 12"/></svg>
          </button>
									</span>
								{/each}
        </div>
							<input
								type="text"
								placeholder={criteria.sourceAddresses.length ? 'Add more...' : 'IP, CIDR, or object name...'}
								bind:value={fieldInputs.sourceAddresses}
								on:focus={() => activeDropdown = 'sourceAddresses'}
								on:keydown={(e) => handleFieldKeydown(e, 'sourceAddresses')}
							/>
							<button type="button" class="dropdown-toggle" on:click|stopPropagation={() => toggleDropdown('sourceAddresses')}>
								<svg viewBox="0 0 24 24" class:rotated={activeDropdown === 'sourceAddresses'}><path d="M6 9l6 6 6-6"/></svg>
							</button>
      </div>

						{#if activeDropdown === 'sourceAddresses'}
							<div class="dropdown-panel" transition:slide={{ duration: 200, easing: cubicOut }}>
								{#if fieldInputs.sourceAddresses.trim()}
									<button type="button" class="add-custom-option" on:click={() => addCustomValue('sourceAddresses')}>
										<svg viewBox="0 0 24 24"><path d="M12 5v14m-7-7h14"/></svg>
										<span>Add "<strong>{fieldInputs.sourceAddresses}</strong>"</span>
										{#if isValidNetworkInput(fieldInputs.sourceAddresses)}
											<span class="valid-badge">✓ Valid IP/CIDR</span>
              {/if}
                </button>
              {/if}

								<div class="dropdown-scroll">
									{#if !policyObjects}
										<div class="dropdown-loading">
											<div class="spinner-sm"></div>
											<span>Loading addresses...</span>
										</div>
									{:else}
										{#each filteredAddresses as item, i (`source-${item.name || i}-${item.type}`)}
              <button
												type="button"
												class="object-option"
												class:selected={criteria.sourceAddresses.includes(item.name)}
												on:click={() => addValue('sourceAddresses', item.name)}
											>
												<div class="object-info">
													<span class="object-name">{item.name}</span>
													{#if item.value}
														<span class="object-value">{item.value}</span>
													{/if}
												</div>
												<span class="object-type" class:group={item.type === 'group'}>{item.type}</span>
              </button>
										{/each}
									{/if}
            </div>
							</div>
						{/if}
						</div>
					</div>

					<!-- Source User -->
					<div class="field-wrapper dropdown-container">
						<label class="field-label">User</label>
						<div class="field-input-wrapper">
							<div class="field-input" class:has-values={criteria.sourceUsers.length > 0} class:active={activeDropdown === 'sourceUsers'}>
							<div class="selected-values">
								{#each criteria.sourceUsers as user (user)}
									<span class="value-chip source" in:scale={{ duration: 200 }} out:scale={{ duration: 150 }}>
										{user}
										<button type="button" on:click|stopPropagation={() => removeValue('sourceUsers', user)}>
											<svg viewBox="0 0 24 24"><path d="M18 6L6 18M6 6l12 12"/></svg>
										</button>
									</span>
                {/each}
							</div>
							<input
								type="text"
								placeholder={criteria.sourceUsers.length ? 'Add more...' : 'User or group...'}
								bind:value={fieldInputs.sourceUsers}
								on:focus={() => activeDropdown = 'sourceUsers'}
								on:keydown={(e) => handleFieldKeydown(e, 'sourceUsers')}
							/>
							<button type="button" class="dropdown-toggle" on:click|stopPropagation={() => toggleDropdown('sourceUsers')}>
								<svg viewBox="0 0 24 24" class:rotated={activeDropdown === 'sourceUsers'}><path d="M6 9l6 6 6-6"/></svg>
							</button>
            </div>

						{#if activeDropdown === 'sourceUsers'}
							<div class="dropdown-panel" transition:slide={{ duration: 200, easing: cubicOut }}>
								{#if fieldInputs.sourceUsers.trim()}
									<button type="button" class="add-custom-option" on:click={() => addCustomValue('sourceUsers')}>
										<svg viewBox="0 0 24 24"><path d="M12 5v14m-7-7h14"/></svg>
										<span>Add "<strong>{fieldInputs.sourceUsers}</strong>"</span>
									</button>
								{/if}

								<div class="dropdown-scroll">
									{#each filteredUsers as item (item.name)}
										<button
											type="button"
											class="object-option"
											class:selected={criteria.sourceUsers.includes(item.name)}
											on:click={() => addValue('sourceUsers', item.name)}
										>
											<div class="object-info">
												<span class="object-name">{item.name}</span>
												{#if item.description}
													<span class="object-value">{item.description}</span>
												{/if}
											</div>
											<span class="object-type" class:group={item.type === 'group'}>{item.type}</span>
										</button>
									{/each}
								</div>
							</div>
						{/if}
						</div>
					</div>
				</div>
			</div>

			<!-- Destination Section -->
			<div class="criteria-row destination-row">
				<div class="row-indicator">
					<div class="indicator-line"></div>
					<div class="indicator-dot"></div>
					<span class="indicator-label">DESTINATION</span>
              </div>

				<div class="row-fields">
					<!-- Destination Zone -->
					<div class="field-wrapper dropdown-container">
						<label class="field-label">Zone</label>
						<div class="field-input-wrapper">
							<div class="field-input" class:has-values={criteria.destinationZones.length > 0} class:active={activeDropdown === 'destinationZones'}>
							<div class="selected-values">
								{#each criteria.destinationZones as zone (zone)}
									<span class="value-chip destination" in:scale={{ duration: 200 }} out:scale={{ duration: 150 }}>
										{zone}
										<button type="button" on:click|stopPropagation={() => removeValue('destinationZones', zone)}>
											<svg viewBox="0 0 24 24"><path d="M18 6L6 18M6 6l12 12"/></svg>
										</button>
									</span>
                  {/each}
              </div>
							<input
								type="text"
								placeholder={criteria.destinationZones.length ? 'Add more...' : 'Select or type zone...'}
								bind:value={fieldInputs.destinationZones}
								on:focus={() => activeDropdown = 'destinationZones'}
								on:keydown={(e) => handleFieldKeydown(e, 'destinationZones')}
							/>
							<button type="button" class="dropdown-toggle" on:click|stopPropagation={() => toggleDropdown('destinationZones')}>
								<svg viewBox="0 0 24 24" class:rotated={activeDropdown === 'destinationZones'}><path d="M6 9l6 6 6-6"/></svg>
							</button>
            </div>

						{#if activeDropdown === 'destinationZones'}
							<div class="dropdown-panel zone-dropdown" transition:slide={{ duration: 200, easing: cubicOut }}>
								{#if fieldInputs.destinationZones.trim()}
									<button type="button" class="add-custom-option" on:click={() => addCustomValue('destinationZones')}>
										<svg viewBox="0 0 24 24"><path d="M12 5v14m-7-7h14"/></svg>
										<span>Add "<strong>{fieldInputs.destinationZones}</strong>"</span>
									</button>
								{/if}

								<div class="dropdown-scroll">
									<!-- Static zone categories for consistent, reliable zone selection -->
									{#each filteredDestZones as category (category.id)}
										<div class="zone-category">
											<div class="category-header">
												<span class="category-icon">{category.icon}</span>
												<span class="category-name">{category.name}</span>
												<span class="category-count">{category.zones.length}</span>
											</div>
											<div class="category-zones">
												{#each category.zones as zone (zone)}
													<button
														type="button"
														class="zone-option"
														class:selected={criteria.destinationZones.includes(zone)}
														on:click={() => addValue('destinationZones', zone)}
													>
														<span class="zone-name">{zone}</span>
														{#if criteria.destinationZones.includes(zone)}
															<svg class="check-icon" viewBox="0 0 24 24"><path d="M5 13l4 4L19 7"/></svg>
														{/if}
													</button>
												{/each}
											</div>
										</div>
									{/each}
								</div>
							</div>
						{/if}
						</div>
					</div>

					<!-- Destination Address -->
					<div class="field-wrapper dropdown-container">
						<label class="field-label">Address</label>
						<div class="field-input-wrapper">
							<div class="field-input" class:has-values={criteria.destinationAddresses.length > 0} class:active={activeDropdown === 'destinationAddresses'}>
							<div class="selected-values">
								{#each criteria.destinationAddresses as addr (addr)}
									<span class="value-chip destination" in:scale={{ duration: 200 }} out:scale={{ duration: 150 }}>
										{addr}
										<button type="button" on:click|stopPropagation={() => removeValue('destinationAddresses', addr)}>
											<svg viewBox="0 0 24 24"><path d="M18 6L6 18M6 6l12 12"/></svg>
                  </button>
									</span>
                {/each}
              </div>
							<input
								type="text"
								placeholder={criteria.destinationAddresses.length ? 'Add more...' : 'IP, CIDR, or object name...'}
								bind:value={fieldInputs.destinationAddresses}
								on:focus={() => activeDropdown = 'destinationAddresses'}
								on:keydown={(e) => handleFieldKeydown(e, 'destinationAddresses')}
							/>
							<button type="button" class="dropdown-toggle" on:click|stopPropagation={() => toggleDropdown('destinationAddresses')}>
								<svg viewBox="0 0 24 24" class:rotated={activeDropdown === 'destinationAddresses'}><path d="M6 9l6 6 6-6"/></svg>
							</button>
            </div>

						{#if activeDropdown === 'destinationAddresses'}
							<div class="dropdown-panel" transition:slide={{ duration: 200, easing: cubicOut }}>
								{#if fieldInputs.destinationAddresses.trim()}
									<button type="button" class="add-custom-option" on:click={() => addCustomValue('destinationAddresses')}>
										<svg viewBox="0 0 24 24"><path d="M12 5v14m-7-7h14"/></svg>
										<span>Add "<strong>{fieldInputs.destinationAddresses}</strong>"</span>
										{#if isValidNetworkInput(fieldInputs.destinationAddresses)}
											<span class="valid-badge">✓ Valid IP/CIDR</span>
                  {/if}
              </button>
								{/if}

								<div class="dropdown-scroll">
									{#if !policyObjects}
										<div class="dropdown-loading">
											<div class="spinner-sm"></div>
											<span>Loading addresses...</span>
										</div>
									{:else}
										{#each filteredAddresses as item, i (`dest-${item.name || i}-${item.type}`)}
                <button
												type="button"
												class="object-option"
												class:selected={criteria.destinationAddresses.includes(item.name)}
												on:click={() => addValue('destinationAddresses', item.name)}
											>
												<div class="object-info">
													<span class="object-name">{item.name}</span>
													{#if item.value}
														<span class="object-value">{item.value}</span>
													{/if}
												</div>
												<span class="object-type" class:group={item.type === 'group'}>{item.type}</span>
                </button>
										{/each}
              {/if}
            </div>
							</div>
						{/if}
						</div>
					</div>
				</div>
			</div>

			<!-- Application & Service Section -->
			<div class="criteria-row app-service-row">
				<div class="row-indicator">
					<div class="indicator-line"></div>
					<div class="indicator-dot"></div>
					<span class="indicator-label">APP / SERVICE</span>
          </div>

				<div class="row-fields">
					<!-- Application -->
					<div class="field-wrapper dropdown-container">
						<label class="field-label">Application (APP-ID)</label>
						<div class="field-input-wrapper">
							<div class="field-input" class:has-values={criteria.applications.length > 0} class:active={activeDropdown === 'applications'}>
							<div class="selected-values">
								{#each criteria.applications as app (app)}
									<span class="value-chip app" in:scale={{ duration: 200 }} out:scale={{ duration: 150 }}>
										{app}
										<button type="button" on:click|stopPropagation={() => removeValue('applications', app)}>
											<svg viewBox="0 0 24 24"><path d="M18 6L6 18M6 6l12 12"/></svg>
										</button>
									</span>
								{/each}
              </div>
							<input
								type="text"
								placeholder={criteria.applications.length ? 'Add more...' : 'Search applications...'}
								bind:value={fieldInputs.applications}
								on:focus={() => activeDropdown = 'applications'}
								on:keydown={(e) => handleFieldKeydown(e, 'applications')}
							/>
							<button type="button" class="dropdown-toggle" on:click|stopPropagation={() => toggleDropdown('applications')}>
								<svg viewBox="0 0 24 24" class:rotated={activeDropdown === 'applications'}><path d="M6 9l6 6 6-6"/></svg>
							</button>
          </div>

						{#if activeDropdown === 'applications'}
							<div class="dropdown-panel" transition:slide={{ duration: 200, easing: cubicOut }}>
								{#if fieldInputs.applications.trim()}
									<button type="button" class="add-custom-option" on:click={() => addCustomValue('applications')}>
										<svg viewBox="0 0 24 24"><path d="M12 5v14m-7-7h14"/></svg>
										<span>Add "<strong>{fieldInputs.applications}</strong>"</span>
									</button>
								{/if}

								<div class="dropdown-scroll">
									{#if !policyObjects}
										<div class="dropdown-loading">
											<div class="spinner-sm"></div>
											<span>Loading applications...</span>
              </div>
									{:else}
										{#each filteredApplications as item, index (`${item.name || 'unnamed'}-${item.category || 'unknown'}-${index}`)}
											<button
												type="button"
												class="object-option"
												class:selected={criteria.applications.includes(item.name)}
												on:click={() => addValue('applications', item.name)}
											>
												<div class="object-info">
													<span class="object-name">{item.name}</span>
													<span class="object-category">{item.category}</span>
            </div>
												{#if item.risk}
													<span class="risk-indicator risk-{getRiskColor(item.risk)}">{item.risk}</span>
												{/if}
											</button>
										{/each}
									{/if}
								</div>
							</div>
						{/if}
						</div>
					</div>

					<!-- Service -->
					<div class="field-wrapper dropdown-container">
						<label class="field-label">Service</label>
						<div class="field-input-wrapper">
							<div class="field-input" class:has-values={criteria.services.length > 0} class:active={activeDropdown === 'services'}>
							<div class="selected-values">
								{#each criteria.services as svc (svc)}
									<span class="value-chip service" in:scale={{ duration: 200 }} out:scale={{ duration: 150 }}>
										{svc}
										<button type="button" on:click|stopPropagation={() => removeValue('services', svc)}>
											<svg viewBox="0 0 24 24"><path d="M18 6L6 18M6 6l12 12"/></svg>
										</button>
									</span>
								{/each}
							</div>
                <input
                  type="text"
								placeholder={criteria.services.length ? 'Add more...' : 'Service or port...'}
								bind:value={fieldInputs.services}
								on:focus={() => activeDropdown = 'services'}
								on:keydown={(e) => handleFieldKeydown(e, 'services')}
							/>
							<button type="button" class="dropdown-toggle" on:click|stopPropagation={() => toggleDropdown('services')}>
								<svg viewBox="0 0 24 24" class:rotated={activeDropdown === 'services'}><path d="M6 9l6 6 6-6"/></svg>
							</button>
              </div>

						{#if activeDropdown === 'services'}
							<div class="dropdown-panel" transition:slide={{ duration: 200, easing: cubicOut }}>
								{#if fieldInputs.services.trim()}
									<button type="button" class="add-custom-option" on:click={() => addCustomValue('services')}>
										<svg viewBox="0 0 24 24"><path d="M12 5v14m-7-7h14"/></svg>
										<span>Add "<strong>{fieldInputs.services}</strong>"</span>
                </button>
								{/if}

								<div class="dropdown-scroll">
									{#if !policyObjects}
										<div class="dropdown-loading">
											<div class="spinner-sm"></div>
											<span>Loading services...</span>
										</div>
									{:else}
										{#each filteredServices as item (item.name)}
                <button
												type="button"
												class="object-option"
												class:selected={criteria.services.includes(item.name)}
												on:click={() => addValue('services', item.name)}
											>
												<div class="object-info">
													<span class="object-name">{item.name}</span>
													{#if item.value}
														<span class="object-value">{item.value}</span>
													{/if}
												</div>
												<span class="object-type" class:group={item.type === 'group'}>{item.type}</span>
                </button>
										{/each}
									{/if}
								</div>
							</div>
						{/if}
              </div>

					<!-- Action -->
					<div class="field-wrapper">
						<label class="field-label">Action</label>
						<div class="action-selector">
							{#each ['any', 'allow', 'deny', 'drop'] as action}
								<button
									type="button"
									class="action-button action-{action}"
									class:active={criteria.action === action}
									on:click={() => criteria.action = action}
								>
									<span class="action-indicator"></span>
									<span class="action-label">{action}</span>
								</button>
							{/each}
						</div>
					</div>
            </div>
          </div>

			<!-- Action Bar -->
			<div class="action-bar">
				<div class="keyboard-hints">
					<span class="hint"><kbd>Ctrl</kbd><span>+</span><kbd>Enter</kbd> Search</span>
					<span class="hint"><kbd>Enter</kbd> Add value</span>
					<span class="hint"><kbd>Esc</kbd> Close</span>
				</div>

				<div class="action-buttons">
					{#if hasCriteria}
						<button type="button" class="btn-clear" on:click={clearAll} transition:scale={{ duration: 200 }}>
							<svg viewBox="0 0 24 24"><path d="M18 6L6 18M6 6l12 12"/></svg>
							<span>Clear All</span>
						</button>
					{/if}
					
					<button type="button" class="btn-search" on:click={executeSearch} disabled={isSearching || !selectedDeviceGroup}>
						{#if isSearching}
							<div class="spinner-btn"></div>
							<span>Searching...</span>
						{:else}
							<svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="8"/><path d="M21 21l-4.35-4.35"/></svg>
							<span>Search Rules</span>
                        {/if}
                      </button>
				</div>
			</div>
		</section>

		<!-- Results Section -->
		<section class="results-panel" in:fly={{ y: 30, duration: 600, delay: 200, easing: backOut }}>
			<div class="panel-glow"></div>

			{#if isSearching}
				<div class="results-state loading-state">
					<div class="state-spinner"></div>
					<h3>Searching Security Policy</h3>
					<p>Analyzing rules in {selectedDeviceGroup}...</p>
				</div>
			{:else if searchError}
				<div class="results-state error-state">
					<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="10"/><path d="M12 8v4m0 4h.01"/></svg>
					<h3>Search Failed</h3>
					<p>{searchError}</p>
					<button type="button" on:click={executeSearch}>Retry Search</button>
				</div>
			{:else if searchComplete && matchingRules.length === 0}
				<div class="results-state empty-state">
					<svg viewBox="0 0 24 24"><path d="M9 5H7a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2V7a2 2 0 00-2-2h-2M9 5a2 2 0 002 2h2a2 2 0 002-2M9 5a2 2 0 012-2h2a2 2 0 012 2"/></svg>
					<h3>No Matching Rules</h3>
					<p>No rules match your search criteria in {selectedDeviceGroup}.</p>
					{#if searchResult?.stats}
						<p class="stats-info">Scanned {searchResult.stats.totalRulesScanned} rules ({searchResult.stats.preRulesScanned} pre-rulebase, {searchResult.stats.postRulesScanned} post-rulebase)</p>
					{/if}
					<div class="empty-tips">
						<p><strong>Tips:</strong></p>
						<ul>
							<li>Search matches by <em>object names</em>, not resolved IP values</li>
							<li>Use the exact address/service object names as they appear in Panorama</li>
							<li>Try searching with fewer criteria to broaden results</li>
							<li>Check if the rule exists in a different device group</li>
						</ul>
					</div>
					{#if searchResult?.debug?.matchDetails && searchResult.debug.matchDetails.length > 0}
						<details class="debug-details">
							<summary>Debug Information (first {Math.min(searchResult.debug.matchDetails.length, 10)} skip reasons)</summary>
							<pre>{searchResult.debug.matchDetails.slice(0, 10).join('\n')}</pre>
						</details>
					{/if}
				</div>
			{:else if searchComplete && matchingRules.length > 0}
				<div class="results-header">
					<div class="results-title">
						<svg viewBox="0 0 24 24"><path d="M9 5H7a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2V7a2 2 0 00-2-2h-2"/><rect x="9" y="3" width="6" height="4" rx="1"/></svg>
						<h2>Matching Rules</h2>
						<span class="results-count">{matchingRules.length}</span>
					</div>
				</div>

				<div class="results-table-container">
					<table class="results-table">
						<thead>
							<tr>
								<th class="col-name">Rule Name</th>
								<th class="col-source">Source</th>
								<th class="col-dest">Destination</th>
								<th class="col-app">Application</th>
								<th class="col-service">Service</th>
								<th class="col-action">Action</th>
								<th class="col-hits">Hit Count</th>
								<th class="col-actions"></th>
                  </tr>
                </thead>
						<tbody>
							{#each matchingRules as rule, i (`${rule.uuid || rule.name || 'rule'}-${rule.location || 'unknown'}-${i}`)}
								<tr
									class:disabled={rule.disabled}
									in:fly={{ x: -20, duration: 300, delay: i * 30, easing: cubicOut }}
								>
									<td class="col-name">
										<div class="rule-name-cell">
											<span class="rule-name">{rule.name}</span>
											{#if rule.disabled}
												<span class="status-badge disabled">Disabled</span>
                        {/if}
											<span class="rule-location">{rule.location}</span>
										</div>
                      </td>
									<td class="col-source">
										<div class="cell-content">
											<div class="zone-chips">
												{#each rule.sourceZones.slice(0, 2) as z}
													<span class="mini-chip source">{z}</span>
												{/each}
												{#if rule.sourceZones.length > 2}
													<span class="more-indicator">+{rule.sourceZones.length - 2}</span>
												{/if}
											</div>
											<div class="addr-text">{rule.sourceAddresses.join(', ')}</div>
										</div>
                      </td>
									<td class="col-dest">
										<div class="cell-content">
											<div class="zone-chips">
												{#each rule.destinationZones.slice(0, 2) as z}
													<span class="mini-chip destination">{z}</span>
												{/each}
												{#if rule.destinationZones.length > 2}
													<span class="more-indicator">+{rule.destinationZones.length - 2}</span>
												{/if}
											</div>
											<div class="addr-text">{rule.destinationAddresses.join(', ')}</div>
										</div>
                      </td>
									<td class="col-app">
										<div class="app-chips">
											{#each rule.applications.slice(0, 3) as app}
												<span class="mini-chip app">{app}</span>
											{/each}
											{#if rule.applications.length > 3}
												<span class="more-indicator">+{rule.applications.length - 3}</span>
											{/if}
										</div>
                      </td>
									<td class="col-service">
										<div class="service-chips">
											{#each rule.services.slice(0, 2) as svc}
												<span class="mini-chip service">{svc}</span>
											{/each}
											{#if rule.services.length > 2}
												<span class="more-indicator">+{rule.services.length - 2}</span>
											{/if}
										</div>
									</td>
									<td class="col-action">
										<span class="action-badge action-{rule.action}">{rule.action}</span>
									</td>
									<td class="col-hits">
										{#if rule.hitCount !== undefined}
											<span class="hit-count">{formatNumber(rule.hitCount)}</span>
                        {:else}
											<span class="no-data">—</span>
                        {/if}
                      </td>
									<td class="col-actions">
										<button type="button" class="btn-view" title="View Details" on:click={() => viewRuleDetail(rule)}>
											<svg viewBox="0 0 24 24"><path d="M15 12a3 3 0 11-6 0 3 3 0 016 0z"/><path d="M2.458 12C3.732 7.943 7.523 5 12 5c4.478 0 8.268 2.943 9.542 7-1.274 4.057-5.064 7-9.542 7-4.477 0-8.268-2.943-9.542-7z"/></svg>
                          </button>
                      </td>
                    </tr>
                  {/each}
                </tbody>
              </table>
            </div>
			{:else}
				<div class="results-state initial-state">
					<div class="initial-icon">
						<svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="8"/><path d="M21 21l-4.35-4.35"/></svg>
                    </div>
					<h3>Search Security Policy</h3>
					<p>Enter search criteria above to find matching firewall rules</p>
					
					<div class="tips-grid">
						<div class="tip">
							<span class="tip-icon">🎯</span>
							<span>Select zones from the categorized dropdowns or type custom values</span>
                  </div>
						<div class="tip">
							<span class="tip-icon">🌐</span>
							<span>Enter IP addresses, CIDR notation, or search policy objects by name</span>
                  </div>
						<div class="tip">
							<span class="tip-icon">📦</span>
							<span>Multiple values per field are supported for comprehensive searches</span>
                </div>
						<div class="tip">
							<span class="tip-icon">⌨️</span>
							<span>Press Enter in a field to add typed values, Ctrl+Enter to search</span>
						</div>
					</div>
            </div>
          {/if}
		</section>
	</div>

	<!-- Rule Detail Modal -->
	{#if showRuleModal && selectedRule}
		<div class="modal-backdrop" on:click={() => showRuleModal = false} transition:fade={{ duration: 200 }}>
			<div class="modal-container" on:click|stopPropagation transition:fly={{ y: 30, duration: 300, easing: backOut }}>
				<div class="modal-header">
					<h2>{selectedRule.name}</h2>
					<button type="button" class="modal-close" on:click={() => showRuleModal = false}>
						<svg viewBox="0 0 24 24"><path d="M18 6L6 18M6 6l12 12"/></svg>
                </button>
                </div>

				<div class="modal-body">
					<div class="detail-grid">
						<!-- General Info -->
						<div class="detail-section">
							<h4>General Information</h4>
							<div class="detail-row">
								<span class="detail-label">Status</span>
								<span class="detail-value">
									<span class="status-badge" class:disabled={selectedRule.disabled}>
										{selectedRule.disabled ? 'Disabled' : 'Enabled'}
									</span>
								</span>
              </div>
							<div class="detail-row">
								<span class="detail-label">Location</span>
								<span class="detail-value">{selectedRule.location}</span>
							</div>
							{#if selectedRule.deviceGroup}
								<div class="detail-row">
									<span class="detail-label">Device Group</span>
									<span class="detail-value">{selectedRule.deviceGroup}</span>
            </div>
          {/if}
							<div class="detail-row">
								<span class="detail-label">Rule Type</span>
								<span class="detail-value">{selectedRule.ruleType}</span>
        </div>
							<div class="detail-row">
								<span class="detail-label">Action</span>
								<span class="detail-value">
									<span class="action-badge action-{selectedRule.action}">{selectedRule.action}</span>
								</span>
              </div>
							{#if selectedRule.description}
								<div class="detail-row">
									<span class="detail-label">Description</span>
									<span class="detail-value">{selectedRule.description}</span>
        </div>
      {/if}
</div>

						<!-- Source -->
						<div class="detail-section">
							<h4>Source</h4>
							<div class="detail-row">
								<span class="detail-label">Zones</span>
								<div class="detail-chips">
									{#each selectedRule.sourceZones as z}
										<span class="detail-chip source">{z}</span>
									{/each}
            </div>
              </div>
							<div class="detail-row">
								<span class="detail-label">Addresses</span>
								<div class="detail-chips">
									{#each selectedRule.sourceAddresses as a}
										<span class="detail-chip">{a}</span>
									{/each}
            </div>
          </div>
							<div class="detail-row">
								<span class="detail-label">Users</span>
								<div class="detail-chips">
									{#each selectedRule.sourceUsers as u}
										<span class="detail-chip">{u}</span>
									{/each}
        </div>
      </div>
							{#if selectedRule.negateSource}
								<div class="detail-row">
									<span class="detail-label">Negate Source</span>
									<span class="detail-value">Yes</span>
        </div>
							{/if}
          </div>

						<!-- Destination -->
						<div class="detail-section">
							<h4>Destination</h4>
							<div class="detail-row">
								<span class="detail-label">Zones</span>
								<div class="detail-chips">
									{#each selectedRule.destinationZones as z}
										<span class="detail-chip destination">{z}</span>
									{/each}
              </div>
              </div>
							<div class="detail-row">
								<span class="detail-label">Addresses</span>
								<div class="detail-chips">
									{#each selectedRule.destinationAddresses as a}
										<span class="detail-chip">{a}</span>
									{/each}
            </div>
          </div>
							{#if selectedRule.negateDestination}
								<div class="detail-row">
									<span class="detail-label">Negate Destination</span>
									<span class="detail-value">Yes</span>
								</div>
							{/if}
        </div>

						<!-- Application & Service -->
						<div class="detail-section">
							<h4>Application & Service</h4>
							<div class="detail-row">
								<span class="detail-label">Applications</span>
								<div class="detail-chips">
									{#each selectedRule.applications as app}
										<span class="detail-chip app">{app}</span>
              {/each}
            </div>
          </div>
							<div class="detail-row">
								<span class="detail-label">Services</span>
								<div class="detail-chips">
									{#each selectedRule.services as svc}
										<span class="detail-chip service">{svc}</span>
              {/each}
          </div>
        </div>
      </div>

						<!-- Statistics -->
						<div class="detail-section">
							<h4>Statistics</h4>
							<div class="detail-row">
								<span class="detail-label">Hit Count</span>
								<span class="detail-value">{selectedRule.hitCount !== undefined ? formatNumber(selectedRule.hitCount) : 'N/A'}</span>
      </div>
							<div class="detail-row">
								<span class="detail-label">Last Hit</span>
								<span class="detail-value">{selectedRule.lastHit ? formatDate(selectedRule.lastHit) : 'N/A'}</span>
    </div>
							<div class="detail-row">
								<span class="detail-label">First Hit</span>
								<span class="detail-value">{selectedRule.firstHit ? formatDate(selectedRule.firstHit) : 'N/A'}</span>
  </div>
      </div>

						<!-- Tags -->
						{#if selectedRule.tags.length > 0}
							<div class="detail-section">
								<h4>Tags</h4>
								<div class="detail-chips">
									{#each selectedRule.tags as tag}
										<span class="detail-chip tag">{tag}</span>
									{/each}
        </div>
        </div>
						{/if}
      </div>
      </div>
    </div>
  </div>
{/if}
</div>

<style>
	/* ═══════════════════════════════════════════════════════════════════════════════
	   CSS CUSTOM PROPERTIES
	   ═══════════════════════════════════════════════════════════════════════════════ */
	
	:root {
		/* Colors - Dark Theme */
		--color-bg-primary: #050810;
		--color-bg-secondary: #0a0f1c;
		--color-bg-tertiary: #111827;
		--color-bg-elevated: #1a2234;
		
		/* Border colors */
		--color-border: rgba(255, 255, 255, 0.06);
		--color-border-hover: rgba(255, 255, 255, 0.12);
		--color-border-active: rgba(255, 255, 255, 0.2);
		
		/* Text colors */
		--color-text-primary: #f8fafc;
		--color-text-secondary: #94a3b8;
		--color-text-muted: #64748b;
		--color-text-dim: #475569;
		
		/* Accent colors */
		--color-cyan: #22d3ee;
		--color-cyan-bright: #67e8f9;
		--color-cyan-dim: rgba(34, 211, 238, 0.15);
		--color-cyan-glow: rgba(34, 211, 238, 0.4);
		
		--color-violet: #a78bfa;
		--color-violet-bright: #c4b5fd;
		--color-violet-dim: rgba(167, 139, 250, 0.15);
		--color-violet-glow: rgba(167, 139, 250, 0.4);
		
		--color-emerald: #34d399;
		--color-emerald-dim: rgba(52, 211, 153, 0.15);
		
		--color-amber: #fbbf24;
		--color-amber-dim: rgba(251, 191, 36, 0.15);
		
		--color-rose: #fb7185;
		--color-rose-dim: rgba(251, 113, 133, 0.15);
		
		--color-blue: #60a5fa;
		--color-blue-dim: rgba(96, 165, 250, 0.15);
		
		/* Glass effect */
		--glass-bg: rgba(10, 15, 28, 0.85);
		--glass-border: rgba(255, 255, 255, 0.08);
		--glass-blur: 24px;
		
		/* Spacing */
		--space-xs: 4px;
		--space-sm: 8px;
		--space-md: 16px;
		--space-lg: 24px;
		--space-xl: 32px;
		--space-2xl: 48px;
		
		/* Border radius */
		--radius-sm: 6px;
		--radius-md: 10px;
		--radius-lg: 14px;
		--radius-xl: 20px;
		--radius-2xl: 28px;
		
		/* Shadows */
		--shadow-sm: 0 2px 8px rgba(0, 0, 0, 0.3);
		--shadow-md: 0 4px 20px rgba(0, 0, 0, 0.4);
		--shadow-lg: 0 8px 40px rgba(0, 0, 0, 0.5);
		--shadow-glow-cyan: 0 0 40px rgba(34, 211, 238, 0.2);
		--shadow-glow-violet: 0 0 40px rgba(167, 139, 250, 0.2);
		
		/* Transitions */
		--transition-fast: 150ms cubic-bezier(0.4, 0, 0.2, 1);
		--transition-normal: 250ms cubic-bezier(0.4, 0, 0.2, 1);
		--transition-slow: 400ms cubic-bezier(0.4, 0, 0.2, 1);
	}

	/* ═══════════════════════════════════════════════════════════════════════════════
	   BASE STYLES
	   ═══════════════════════════════════════════════════════════════════════════════ */

	.overlap-analysis {
		position: relative;
		min-height: 100vh;
		background: var(--color-bg-primary);
		color: var(--color-text-primary);
		font-family: 'Inter', -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
		overflow-x: hidden;
	}

	/* ═══════════════════════════════════════════════════════════════════════════════
	   ANIMATED BACKGROUND
	   ═══════════════════════════════════════════════════════════════════════════════ */

	.bg-container {
		position: fixed;
		inset: 0;
		pointer-events: none;
		z-index: 0;
		overflow: hidden;
	}

	.bg-gradient {
		position: absolute;
		inset: 0;
		background:
			radial-gradient(ellipse 80% 50% at 20% 20%, rgba(34, 211, 238, 0.12) 0%, transparent 50%),
			radial-gradient(ellipse 60% 40% at 80% 80%, rgba(167, 139, 250, 0.12) 0%, transparent 50%),
			radial-gradient(ellipse 50% 30% at 50% 50%, rgba(52, 211, 153, 0.06) 0%, transparent 50%);
		animation: gradientPulse 30s ease-in-out infinite;
	}

	@keyframes gradientPulse {
		0%, 100% { opacity: 1; transform: scale(1); }
		50% { opacity: 0.8; transform: scale(1.05); }
	}

	.bg-orb {
		position: absolute;
		border-radius: 50%;
		filter: blur(120px);
		animation: orbFloat 25s ease-in-out infinite;
	}

	.bg-orb-1 {
		width: 600px;
		height: 600px;
		background: radial-gradient(circle, rgba(34, 211, 238, 0.2) 0%, transparent 70%);
		top: -10%;
		left: -5%;
	}

	.bg-orb-2 {
		width: 500px;
		height: 500px;
		background: radial-gradient(circle, rgba(167, 139, 250, 0.2) 0%, transparent 70%);
		bottom: -10%;
		right: -5%;
		animation-delay: -8s;
	}

	.bg-orb-3 {
		width: 400px;
		height: 400px;
		background: radial-gradient(circle, rgba(52, 211, 153, 0.15) 0%, transparent 70%);
		top: 40%;
		left: 30%;
		animation-delay: -16s;
	}

	.bg-orb-4 {
		width: 350px;
		height: 350px;
		background: radial-gradient(circle, rgba(251, 191, 36, 0.1) 0%, transparent 70%);
		top: 20%;
		right: 20%;
		animation-delay: -12s;
	}

	@keyframes orbFloat {
		0%, 100% { transform: translate(0, 0) scale(1); }
		25% { transform: translate(40px, -40px) scale(1.05); }
		50% { transform: translate(-30px, 30px) scale(0.95); }
		75% { transform: translate(30px, 40px) scale(1.02); }
	}

	.bg-mesh {
		position: absolute;
		inset: 0;
		background-image:
			linear-gradient(rgba(255, 255, 255, 0.015) 1px, transparent 1px),
			linear-gradient(90deg, rgba(255, 255, 255, 0.015) 1px, transparent 1px);
		background-size: 80px 80px;
		mask-image: radial-gradient(ellipse at center, black 0%, transparent 80%);
	}

	.bg-noise {
		position: absolute;
		inset: 0;
		opacity: 0.02;
		background-image: url("data:image/svg+xml,%3Csvg viewBox='0 0 256 256' xmlns='http://www.w3.org/2000/svg'%3E%3Cfilter id='noise'%3E%3CfeTurbulence type='fractalNoise' baseFrequency='0.9' numOctaves='4' stitchTiles='stitch'/%3E%3C/filter%3E%3Crect width='100%25' height='100%25' filter='url(%23noise)'/%3E%3C/svg%3E");
	}

	/* ═══════════════════════════════════════════════════════════════════════════════
	   MAIN CONTENT
	   ═══════════════════════════════════════════════════════════════════════════════ */

	.main-content {
		position: relative;
		z-index: 1;
		max-width: 1800px;
		margin: 0 auto;
		padding: var(--space-lg);
	}

	/* ═══════════════════════════════════════════════════════════════════════════════
	   HEADER
	   ═══════════════════════════════════════════════════════════════════════════════ */

	.page-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		flex-wrap: wrap;
		gap: var(--space-lg);
		margin-bottom: var(--space-xl);
		padding-bottom: var(--space-lg);
		border-bottom: 1px solid var(--color-border);
	}

	.header-left {
		display: flex;
		align-items: center;
		gap: var(--space-lg);
	}

	.header-icon {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 64px;
		height: 64px;
		background: linear-gradient(135deg, var(--color-cyan-dim), var(--color-violet-dim));
		border-radius: var(--radius-xl);
		border: 1px solid var(--glass-border);
		box-shadow: var(--shadow-glow-cyan);
	}

	.header-icon svg {
		width: 32px;
		height: 32px;
		stroke: var(--color-cyan);
	}

	.header-text h1 {
		font-size: 32px;
		font-weight: 800;
		letter-spacing: -0.02em;
		margin: 0;
		background: linear-gradient(135deg, var(--color-cyan), var(--color-violet));
		-webkit-background-clip: text;
		-webkit-text-fill-color: transparent;
		background-clip: text;
	}

	.header-text p {
		margin: var(--space-xs) 0 0;
		font-size: 14px;
		color: var(--color-text-secondary);
	}

	.header-right {
		display: flex;
		align-items: center;
		gap: var(--space-lg);
	}

	.device-group-selector {
		display: flex;
		flex-direction: column;
		gap: var(--space-xs);
	}

	.device-group-selector label {
		display: flex;
		align-items: center;
		gap: var(--space-xs);
		font-size: 11px;
		font-weight: 600;
		text-transform: uppercase;
		letter-spacing: 0.05em;
		color: var(--color-text-muted);
	}

	.device-group-selector label svg {
		width: 14px;
		height: 14px;
		stroke: var(--color-text-muted);
		fill: none;
		stroke-width: 2;
	}

	.device-group-selector select {
		min-width: 220px;
		padding: var(--space-sm) var(--space-xl) var(--space-sm) var(--space-md);
		background: var(--color-bg-secondary);
		border: 1px solid var(--color-border);
		border-radius: var(--radius-md);
		color: var(--color-text-primary);
		font-size: 14px;
		font-weight: 500;
		cursor: pointer;
		appearance: none;
		background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' width='20' height='20' viewBox='0 0 24 24' fill='none' stroke='%2394a3b8' stroke-width='2'%3E%3Cpath d='M6 9l6 6 6-6'/%3E%3C/svg%3E");
		background-repeat: no-repeat;
		background-position: right 12px center;
		transition: border-color var(--transition-fast), box-shadow var(--transition-fast);
	}

	.device-group-selector select:hover {
		border-color: var(--color-border-hover);
	}

	.device-group-selector select:focus {
		outline: none;
		border-color: var(--color-cyan);
		box-shadow: 0 0 0 3px var(--color-cyan-dim);
	}

	.loading-indicator {
		display: flex;
		align-items: center;
		gap: var(--space-sm);
		padding: var(--space-sm) var(--space-md);
		background: var(--color-bg-tertiary);
		border-radius: var(--radius-md);
		font-size: 13px;
		color: var(--color-text-secondary);
	}

	.spinner-sm {
		width: 16px;
		height: 16px;
		border: 2px solid var(--color-border);
		border-top-color: var(--color-cyan);
		border-radius: 50%;
		animation: spin 0.8s linear infinite;
	}

	@keyframes spin {
		to { transform: rotate(360deg); }
	}

	/* ═══════════════════════════════════════════════════════════════════════════════
	   CRITERIA PANEL
	   ═══════════════════════════════════════════════════════════════════════════════ */

	.criteria-panel {
		position: relative;
		background: var(--glass-bg);
		backdrop-filter: blur(var(--glass-blur));
		-webkit-backdrop-filter: blur(var(--glass-blur));
		border: 1px solid var(--glass-border);
		border-radius: var(--radius-2xl);
		padding: var(--space-xl);
		margin-bottom: var(--space-xl);
		box-shadow: var(--shadow-lg);
		overflow: hidden;
	}

	.panel-glow {
		position: absolute;
		top: 0;
		left: 50%;
		transform: translateX(-50%);
		width: 60%;
		height: 1px;
		background: linear-gradient(90deg, transparent, var(--color-cyan), var(--color-violet), transparent);
		opacity: 0.6;
	}

	/* Criteria Rows */
	.criteria-row {
		display: flex;
		gap: var(--space-lg);
		padding: var(--space-lg);
		margin-bottom: var(--space-md);
		background: rgba(0, 0, 0, 0.2);
		border-radius: var(--radius-lg);
		border: 1px solid var(--color-border);
		transition: border-color var(--transition-fast);
	}

	.criteria-row:hover {
		border-color: var(--color-border-hover);
	}

	.source-row {
		border-left: 3px solid var(--color-cyan);
	}

	.destination-row {
		border-left: 3px solid var(--color-violet);
	}

	.app-service-row {
		border-left: 3px solid var(--color-amber);
		margin-bottom: 0;
	}

	.row-indicator {
		display: flex;
		flex-direction: column;
		align-items: center;
		min-width: 100px;
		padding-top: var(--space-lg);
	}

	.indicator-line {
		width: 2px;
		height: 20px;
		background: linear-gradient(to bottom, transparent, var(--color-text-dim));
		border-radius: 1px;
	}

	.indicator-dot {
		width: 10px;
		height: 10px;
		background: var(--color-text-dim);
		border-radius: 50%;
		margin: var(--space-xs) 0;
	}

	.source-row .indicator-dot { background: var(--color-cyan); box-shadow: 0 0 10px var(--color-cyan-glow); }
	.destination-row .indicator-dot { background: var(--color-violet); box-shadow: 0 0 10px var(--color-violet-glow); }
	.app-service-row .indicator-dot { background: var(--color-amber); }

	.indicator-label {
		font-size: 10px;
		font-weight: 700;
		letter-spacing: 0.1em;
		color: var(--color-text-muted);
		writing-mode: vertical-rl;
		text-orientation: mixed;
		transform: rotate(180deg);
		margin-top: var(--space-sm);
	}

	.row-fields {
		flex: 1;
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(260px, 1fr));
		gap: var(--space-md);
	}

	/* ═══════════════════════════════════════════════════════════════════════════════
	   FIELD WRAPPER & INPUT
	   ═══════════════════════════════════════════════════════════════════════════════ */

	.field-wrapper {
		display: flex;
		flex-direction: column;
		gap: var(--space-xs);
	}

	.field-wrapper.dropdown-container {
		position: relative;
	}

	.field-input-wrapper {
		position: relative;
	}

	.field-label {
		font-size: 12px;
		font-weight: 600;
		color: var(--color-text-secondary);
		text-transform: uppercase;
		letter-spacing: 0.03em;
	}

	.field-input {
		position: relative;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: var(--space-xs);
		min-height: 48px;
		padding: var(--space-sm) 44px var(--space-sm) var(--space-md);
		background: var(--color-bg-secondary);
		border: 1px solid var(--color-border);
		border-radius: var(--radius-md);
		transition: all var(--transition-fast);
	}

	.field-wrapper.dropdown-container .field-input {
		margin-bottom: 0;
	}

	.field-input:hover {
		border-color: var(--color-border-hover);
	}

	.field-input.active {
		border-color: var(--color-cyan);
		box-shadow: 0 0 0 3px var(--color-cyan-dim), var(--shadow-glow-cyan);
	}

	.field-input input {
		flex: 1;
		min-width: 100px;
		padding: var(--space-xs) 0;
		background: transparent;
		border: none;
		outline: none;
		color: var(--color-text-primary);
		font-size: 14px;
	}

	.field-input input::placeholder {
		color: var(--color-text-dim);
	}

	.dropdown-toggle {
		position: absolute;
		right: var(--space-sm);
		top: 50%;
		transform: translateY(-50%);
		display: flex;
		align-items: center;
		justify-content: center;
		width: 32px;
		height: 32px;
		background: transparent;
		border: none;
		border-radius: var(--radius-sm);
		color: var(--color-text-muted);
		cursor: pointer;
		transition: all var(--transition-fast);
	}

	.dropdown-toggle:hover {
		background: rgba(255, 255, 255, 0.05);
		color: var(--color-text-primary);
	}

	.dropdown-toggle svg {
		width: 18px;
		height: 18px;
		stroke: currentColor;
		fill: none;
		stroke-width: 2;
		transition: transform var(--transition-fast);
	}

	.dropdown-toggle svg.rotated {
		transform: rotate(180deg);
	}

	/* ═══════════════════════════════════════════════════════════════════════════════
	   VALUE CHIPS
	   ═══════════════════════════════════════════════════════════════════════════════ */

	.selected-values {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-xs);
	}

	.value-chip {
		display: inline-flex;
		align-items: center;
		gap: var(--space-xs);
		padding: 4px 8px;
		background: var(--color-bg-tertiary);
		border: 1px solid var(--color-border);
		border-radius: var(--radius-sm);
		font-size: 12px;
		font-weight: 500;
		color: var(--color-text-primary);
		white-space: nowrap;
	}

	.value-chip.source {
		background: var(--color-cyan-dim);
		border-color: rgba(34, 211, 238, 0.3);
		color: var(--color-cyan-bright);
	}

	.value-chip.destination {
		background: var(--color-violet-dim);
		border-color: rgba(167, 139, 250, 0.3);
		color: var(--color-violet-bright);
	}

	.value-chip.app {
		background: var(--color-amber-dim);
		border-color: rgba(251, 191, 36, 0.3);
		color: var(--color-amber);
	}

	.value-chip.service {
		background: var(--color-blue-dim);
		border-color: rgba(96, 165, 250, 0.3);
		color: var(--color-blue);
	}

	.value-chip button {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 16px;
		height: 16px;
		padding: 0;
		background: rgba(255, 255, 255, 0.1);
		border: none;
		border-radius: 50%;
		color: inherit;
		cursor: pointer;
		transition: background var(--transition-fast);
	}

	.value-chip button:hover {
		background: rgba(255, 255, 255, 0.2);
	}

	.value-chip button svg {
		width: 10px;
		height: 10px;
		stroke: currentColor;
		fill: none;
		stroke-width: 2.5;
	}

	/* ═══════════════════════════════════════════════════════════════════════════════
	   DROPDOWN PANEL
	   ═══════════════════════════════════════════════════════════════════════════════ */

	.field-input-wrapper {
		position: relative;
	}

	.dropdown-panel {
		position: absolute;
		top: calc(100% + 4px);
		left: 0;
		right: 0;
		z-index: 100;
		background: var(--color-bg-secondary);
		border: 1px solid var(--color-border);
		border-radius: var(--radius-lg);
		box-shadow: var(--shadow-lg);
		overflow: hidden;
	}

	.dropdown-panel.zone-dropdown {
		max-height: 400px;
	}

	.dropdown-scroll {
		max-height: 320px;
		overflow-y: auto;
		scrollbar-width: thin;
		scrollbar-color: var(--color-bg-tertiary) transparent;
	}

	.dropdown-scroll::-webkit-scrollbar {
		width: 6px;
	}

	.dropdown-scroll::-webkit-scrollbar-track {
		background: transparent;
	}

	.dropdown-scroll::-webkit-scrollbar-thumb {
		background: var(--color-bg-tertiary);
		border-radius: 3px;
	}

	.add-custom-option {
		display: flex;
		align-items: center;
		gap: var(--space-sm);
		width: 100%;
		padding: var(--space-md);
		background: linear-gradient(135deg, var(--color-cyan-dim), var(--color-violet-dim));
		border: none;
		border-bottom: 1px solid var(--color-border);
		color: var(--color-cyan);
		font-size: 13px;
		text-align: left;
		cursor: pointer;
		transition: background var(--transition-fast);
	}

	.add-custom-option:hover {
		background: linear-gradient(135deg, rgba(34, 211, 238, 0.25), rgba(167, 139, 250, 0.25));
	}

	.add-custom-option svg {
		width: 16px;
		height: 16px;
		stroke: currentColor;
		fill: none;
		stroke-width: 2;
	}

	.add-custom-option strong {
		font-weight: 600;
	}

	.valid-badge {
		margin-left: auto;
		padding: 3px 8px;
		background: var(--color-emerald-dim);
		border-radius: var(--radius-sm);
		font-size: 11px;
		font-weight: 600;
		color: var(--color-emerald);
	}

	/* Zone Category */
	.zone-category {
		border-bottom: 1px solid var(--color-border);
	}

	.zone-category:last-child {
		border-bottom: none;
	}

	.category-header {
		display: flex;
		align-items: center;
		gap: var(--space-sm);
		padding: var(--space-sm) var(--space-md);
		background: rgba(0, 0, 0, 0.3);
		font-size: 11px;
		font-weight: 700;
		text-transform: uppercase;
		letter-spacing: 0.05em;
		color: var(--color-text-muted);
	}

	.category-icon {
		font-size: 14px;
	}

	.category-name {
		flex: 1;
	}

	.category-count {
		padding: 2px 6px;
		background: var(--color-bg-tertiary);
		border-radius: var(--radius-sm);
		font-size: 10px;
		color: var(--color-text-dim);
	}

	.category-zones {
		display: flex;
		flex-direction: column;
	}

	.zone-option {
		display: flex;
		align-items: center;
		justify-content: space-between;
		width: 100%;
		padding: var(--space-sm) var(--space-md);
		background: transparent;
		border: none;
		color: var(--color-text-primary);
		font-size: 13px;
		text-align: left;
		cursor: pointer;
		transition: background var(--transition-fast);
	}

	.zone-option:hover {
		background: rgba(255, 255, 255, 0.03);
	}

	.zone-option.selected {
		background: var(--color-cyan-dim);
	}

	.check-icon {
		width: 16px;
		height: 16px;
		stroke: var(--color-cyan);
		fill: none;
		stroke-width: 2.5;
	}

	/* Object Option */
	.object-option {
		display: flex;
		align-items: center;
		justify-content: space-between;
		width: 100%;
		padding: var(--space-sm) var(--space-md);
		background: transparent;
		border: none;
		border-bottom: 1px solid var(--color-border);
		color: var(--color-text-primary);
		font-size: 13px;
		text-align: left;
		cursor: pointer;
		transition: background var(--transition-fast);
	}

	.object-option:last-child {
		border-bottom: none;
	}

	.object-option:hover {
		background: rgba(255, 255, 255, 0.03);
	}

	.object-option.selected {
		background: var(--color-cyan-dim);
	}

	.object-info {
		display: flex;
		flex-direction: column;
		gap: 2px;
	}

	.object-name {
		font-weight: 500;
	}

	.object-value {
		font-size: 11px;
		font-family: 'JetBrains Mono', 'Fira Code', monospace;
		color: var(--color-cyan);
	}

	.object-category {
		font-size: 11px;
		color: var(--color-text-muted);
	}

	.object-type {
		padding: 2px 6px;
		background: var(--color-bg-tertiary);
		border-radius: var(--radius-sm);
		font-size: 10px;
		font-weight: 600;
		text-transform: uppercase;
		color: var(--color-text-dim);
	}

	.object-type.group {
		background: var(--color-violet-dim);
		color: var(--color-violet);
	}

	.risk-indicator {
		padding: 2px 8px;
		border-radius: var(--radius-sm);
		font-size: 11px;
		font-weight: 700;
	}

	.risk-indicator.risk-emerald {
		background: var(--color-emerald-dim);
		color: var(--color-emerald);
	}

	.risk-indicator.risk-amber {
		background: var(--color-amber-dim);
		color: var(--color-amber);
	}

	.risk-indicator.risk-rose {
		background: var(--color-rose-dim);
		color: var(--color-rose);
	}

	.dropdown-loading {
		display: flex;
		align-items: center;
		justify-content: center;
		gap: var(--space-sm);
		padding: var(--space-xl);
		color: var(--color-text-secondary);
		font-size: 13px;
	}

	/* ═══════════════════════════════════════════════════════════════════════════════
	   ACTION SELECTOR
	   ═══════════════════════════════════════════════════════════════════════════════ */

	.action-selector {
		display: flex;
		gap: var(--space-sm);
		flex-wrap: wrap;
	}

	.action-button {
		display: flex;
		align-items: center;
		gap: var(--space-sm);
		padding: var(--space-sm) var(--space-md);
		background: var(--color-bg-secondary);
		border: 1px solid var(--color-border);
		border-radius: var(--radius-md);
		color: var(--color-text-secondary);
		font-size: 13px;
		font-weight: 500;
		cursor: pointer;
		transition: all var(--transition-fast);
	}

	.action-button:hover {
		border-color: var(--color-border-hover);
		color: var(--color-text-primary);
	}

	.action-button.active {
		border-color: var(--color-cyan);
		background: var(--color-cyan-dim);
		color: var(--color-cyan);
	}

	.action-indicator {
		width: 10px;
		height: 10px;
		border-radius: 50%;
		background: var(--color-text-dim);
	}

	.action-button.action-any .action-indicator { background: var(--color-text-muted); }
	.action-button.action-allow .action-indicator { background: var(--color-emerald); }
	.action-button.action-deny .action-indicator { background: var(--color-rose); }
	.action-button.action-drop .action-indicator { background: var(--color-amber); }

	.action-button.active.action-allow { border-color: var(--color-emerald); background: var(--color-emerald-dim); color: var(--color-emerald); }
	.action-button.active.action-deny { border-color: var(--color-rose); background: var(--color-rose-dim); color: var(--color-rose); }
	.action-button.active.action-drop { border-color: var(--color-amber); background: var(--color-amber-dim); color: var(--color-amber); }

	/* ═══════════════════════════════════════════════════════════════════════════════
	   ACTION BAR
	   ═══════════════════════════════════════════════════════════════════════════════ */

	.action-bar {
		display: flex;
		justify-content: space-between;
		align-items: flex-start;
		margin-top: var(--space-lg);
		padding-top: var(--space-lg);
		padding-bottom: var(--space-sm);
		border-top: 1px solid var(--color-border);
		gap: var(--space-lg);
	}

	.keyboard-hints {
		display: flex;
		gap: var(--space-lg);
		flex-wrap: wrap;
		margin-top: 2px;
	}

	.hint {
		display: flex;
		align-items: center;
		gap: var(--space-xs);
		font-size: 12px;
		color: var(--color-text-muted);
	}

	.hint kbd {
		padding: 3px 8px;
		background: var(--color-bg-tertiary);
		border: 1px solid var(--color-border);
		border-radius: var(--radius-sm);
		font-family: 'JetBrains Mono', monospace;
		font-size: 11px;
		color: var(--color-text-secondary);
	}

	.action-buttons {
		display: flex;
		gap: var(--space-md);
		align-items: center;
		margin-top: 0;
	}

	.btn-clear {
		display: flex;
		align-items: center;
		gap: var(--space-sm);
		padding: var(--space-sm) var(--space-lg);
		background: transparent;
		border: 1px solid var(--color-border);
		border-radius: var(--radius-md);
		color: var(--color-text-secondary);
		font-size: 14px;
		font-weight: 500;
		cursor: pointer;
		transition: all var(--transition-fast);
	}

	.btn-clear:hover {
		border-color: var(--color-rose);
		color: var(--color-rose);
	}

	.btn-clear svg {
		width: 16px;
		height: 16px;
		stroke: currentColor;
		fill: none;
		stroke-width: 2;
	}

	.btn-search {
		display: flex;
		align-items: center;
		gap: var(--space-sm);
		padding: var(--space-sm) var(--space-xl);
		background: linear-gradient(135deg, var(--color-cyan), var(--color-violet));
		border: none;
		border-radius: var(--radius-md);
		color: white;
		font-size: 14px;
		font-weight: 600;
		cursor: pointer;
		transition: all var(--transition-fast);
		box-shadow: 0 4px 20px rgba(34, 211, 238, 0.3);
	}

	.btn-search:hover:not(:disabled) {
		transform: translateY(-2px);
		box-shadow: 0 6px 24px rgba(34, 211, 238, 0.4);
	}

	.btn-search:disabled {
		opacity: 0.6;
		cursor: not-allowed;
	}

	.btn-search svg {
		width: 18px;
		height: 18px;
		stroke: currentColor;
		fill: none;
		stroke-width: 2;
	}

	.spinner-btn {
		width: 18px;
		height: 18px;
		border: 2px solid rgba(255, 255, 255, 0.3);
		border-top-color: white;
		border-radius: 50%;
		animation: spin 0.8s linear infinite;
	}

	/* ═══════════════════════════════════════════════════════════════════════════════
	   RESULTS PANEL
	   ═══════════════════════════════════════════════════════════════════════════════ */

	.results-panel {
		position: relative;
		background: var(--glass-bg);
		backdrop-filter: blur(var(--glass-blur));
		-webkit-backdrop-filter: blur(var(--glass-blur));
		border: 1px solid var(--glass-border);
		border-radius: var(--radius-2xl);
		padding: var(--space-xl);
		min-height: 400px;
		box-shadow: var(--shadow-lg);
		overflow: hidden;
	}

	.results-header {
		margin-bottom: var(--space-lg);
		padding-bottom: var(--space-md);
		border-bottom: 1px solid var(--color-border);
	}

	.results-title {
		display: flex;
		align-items: center;
		gap: var(--space-sm);
	}

	.results-title svg {
		width: 22px;
		height: 22px;
		stroke: var(--color-violet);
		fill: none;
		stroke-width: 2;
	}

	.results-title h2 {
		font-size: 18px;
		font-weight: 700;
		margin: 0;
	}

	.results-count {
		padding: 4px 12px;
		background: var(--color-violet-dim);
		border-radius: var(--radius-sm);
		font-size: 13px;
		font-weight: 600;
		color: var(--color-violet);
	}

	/* Results States */
	.results-state {
		display: flex;
		flex-direction: column;
		align-items: center;
		justify-content: center;
		min-height: 350px;
		text-align: center;
	}

	.results-state svg {
		width: 64px;
		height: 64px;
		stroke: var(--color-text-dim);
		fill: none;
		stroke-width: 1.5;
		margin-bottom: var(--space-lg);
	}

	.results-state h3 {
		font-size: 20px;
		font-weight: 700;
		margin: 0 0 var(--space-sm);
	}

	.results-state p {
		color: var(--color-text-secondary);
		margin: 0;
		max-width: 400px;
	}

	.loading-state .state-spinner {
		width: 56px;
		height: 56px;
		border: 3px solid var(--color-border);
		border-top-color: var(--color-cyan);
		border-radius: 50%;
		animation: spin 1s linear infinite;
		margin-bottom: var(--space-lg);
	}

	.error-state svg {
		stroke: var(--color-rose);
	}

	.error-state button {
		margin-top: var(--space-lg);
		padding: var(--space-sm) var(--space-lg);
		background: var(--color-rose-dim);
		border: 1px solid var(--color-rose);
		border-radius: var(--radius-md);
		color: var(--color-rose);
		font-size: 13px;
		font-weight: 500;
		cursor: pointer;
		transition: all var(--transition-fast);
	}

	.error-state button:hover {
		background: var(--color-rose);
		color: white;
	}

	/* Empty state enhancements for better diagnostics */
	.empty-state .stats-info {
		font-size: 12px;
		color: var(--color-text-dim);
		margin-top: var(--space-sm);
	}

	.empty-tips {
		margin-top: var(--space-lg);
		padding: var(--space-md);
		background: var(--color-surface-raised);
		border: 1px solid var(--color-border);
		border-radius: var(--radius-md);
		text-align: left;
		max-width: 500px;
	}

	.empty-tips p {
		margin: 0 0 var(--space-sm);
		font-size: 13px;
	}

	.empty-tips ul {
		margin: 0;
		padding-left: var(--space-lg);
	}

	.empty-tips li {
		font-size: 12px;
		color: var(--color-text-secondary);
		margin-bottom: var(--space-xs);
	}

	.empty-tips em {
		color: var(--color-amber);
		font-style: normal;
	}

	.debug-details {
		margin-top: var(--space-lg);
		max-width: 600px;
		text-align: left;
	}

	.debug-details summary {
		cursor: pointer;
		font-size: 12px;
		color: var(--color-text-dim);
		padding: var(--space-sm);
		border: 1px solid var(--color-border);
		border-radius: var(--radius-md);
		background: var(--color-surface);
	}

	.debug-details summary:hover {
		background: var(--color-surface-raised);
	}

	.debug-details pre {
		font-size: 11px;
		padding: var(--space-md);
		background: var(--color-surface);
		border: 1px solid var(--color-border);
		border-radius: var(--radius-md);
		overflow-x: auto;
		white-space: pre-wrap;
		word-break: break-word;
		margin-top: var(--space-sm);
		max-height: 200px;
		overflow-y: auto;
	}

	.initial-icon {
		width: 80px;
		height: 80px;
		display: flex;
		align-items: center;
		justify-content: center;
		background: linear-gradient(135deg, var(--color-cyan-dim), var(--color-violet-dim));
		border-radius: 50%;
		margin-bottom: var(--space-lg);
	}

	.initial-icon svg {
		width: 40px;
		height: 40px;
		stroke: var(--color-cyan);
		margin-bottom: 0;
	}

	.tips-grid {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
		gap: var(--space-md);
		margin-top: var(--space-xl);
		max-width: 800px;
	}

	.tip {
		display: flex;
		align-items: flex-start;
		gap: var(--space-sm);
		padding: var(--space-md);
		background: rgba(0, 0, 0, 0.2);
		border-radius: var(--radius-md);
		font-size: 13px;
		color: var(--color-text-secondary);
		text-align: left;
	}

	.tip-icon {
		font-size: 18px;
	}

	/* Results Table */
	.results-table-container {
		overflow-x: auto;
		border-radius: var(--radius-lg);
		border: 1px solid var(--color-border);
	}

	.results-table {
		width: 100%;
		border-collapse: collapse;
		font-size: 13px;
	}

	.results-table th {
		padding: var(--space-md);
		background: rgba(0, 0, 0, 0.3);
		text-align: left;
		font-weight: 600;
		font-size: 11px;
		text-transform: uppercase;
		letter-spacing: 0.05em;
		color: var(--color-text-muted);
		white-space: nowrap;
		border-bottom: 1px solid var(--color-border);
	}

	.results-table td {
		padding: var(--space-md);
		vertical-align: top;
		border-bottom: 1px solid var(--color-border);
	}

	.results-table tbody tr {
		transition: background var(--transition-fast);
	}

	.results-table tbody tr:hover {
		background: rgba(255, 255, 255, 0.02);
	}

	.results-table tbody tr.disabled {
		opacity: 0.5;
	}

	.results-table tbody tr:last-child td {
		border-bottom: none;
	}

	.rule-name-cell {
		display: flex;
		flex-direction: column;
		gap: 4px;
	}

	.rule-name {
		font-weight: 600;
		color: var(--color-text-primary);
	}

	.rule-location {
		font-size: 11px;
		color: var(--color-text-muted);
	}

	.status-badge {
		display: inline-block;
		padding: 2px 6px;
		border-radius: var(--radius-sm);
		font-size: 10px;
		font-weight: 600;
		text-transform: uppercase;
		background: var(--color-emerald-dim);
		color: var(--color-emerald);
	}

	.status-badge.disabled {
		background: var(--color-amber-dim);
		color: var(--color-amber);
	}

	.cell-content {
		display: flex;
		flex-direction: column;
		gap: 6px;
	}

	.zone-chips, .app-chips, .service-chips {
		display: flex;
		flex-wrap: wrap;
		gap: 4px;
	}

	.mini-chip {
		padding: 2px 6px;
		background: var(--color-bg-tertiary);
		border-radius: 4px;
		font-size: 11px;
		white-space: nowrap;
	}

	.mini-chip.source {
		background: var(--color-cyan-dim);
		color: var(--color-cyan);
	}

	.mini-chip.destination {
		background: var(--color-violet-dim);
		color: var(--color-violet);
	}

	.mini-chip.app {
		background: var(--color-amber-dim);
		color: var(--color-amber);
	}

	.mini-chip.service {
		background: var(--color-blue-dim);
		color: var(--color-blue);
	}

	.more-indicator {
		padding: 2px 6px;
		background: rgba(255, 255, 255, 0.05);
		border-radius: 4px;
		font-size: 10px;
		color: var(--color-text-muted);
	}

	.addr-text {
		font-size: 11px;
		color: var(--color-text-secondary);
	}

	.action-badge {
		display: inline-block;
		padding: 4px 12px;
		border-radius: var(--radius-sm);
		font-size: 11px;
		font-weight: 600;
		text-transform: uppercase;
	}

	.action-badge.action-allow {
		background: var(--color-emerald-dim);
		color: var(--color-emerald);
	}

	.action-badge.action-deny {
		background: var(--color-rose-dim);
		color: var(--color-rose);
	}

	.action-badge.action-drop {
		background: var(--color-amber-dim);
		color: var(--color-amber);
	}

	.hit-count {
		font-family: 'JetBrains Mono', monospace;
		font-size: 12px;
		color: var(--color-text-secondary);
	}

	.no-data {
		color: var(--color-text-dim);
	}

	.btn-view {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 34px;
		height: 34px;
		background: transparent;
		border: 1px solid var(--color-border);
		border-radius: var(--radius-sm);
		color: var(--color-text-muted);
		cursor: pointer;
		transition: all var(--transition-fast);
	}

	.btn-view:hover {
		border-color: var(--color-cyan);
		color: var(--color-cyan);
		background: var(--color-cyan-dim);
	}

	.btn-view svg {
		width: 16px;
		height: 16px;
		stroke: currentColor;
		fill: none;
		stroke-width: 2;
	}

	/* ═══════════════════════════════════════════════════════════════════════════════
	   MODAL
	   ═══════════════════════════════════════════════════════════════════════════════ */

	.modal-backdrop {
		position: fixed;
		inset: 0;
		z-index: 1000;
		display: flex;
		align-items: center;
		justify-content: center;
		padding: var(--space-lg);
		background: rgba(0, 0, 0, 0.85);
		backdrop-filter: blur(8px);
	}

	.modal-container {
		width: 100%;
		max-width: 800px;
		max-height: 90vh;
		overflow-y: auto;
		background: var(--color-bg-secondary);
		border: 1px solid var(--glass-border);
		border-radius: var(--radius-xl);
		box-shadow: var(--shadow-lg);
	}

	.modal-header {
		display: flex;
		justify-content: space-between;
		align-items: center;
		padding: var(--space-lg) var(--space-xl);
		border-bottom: 1px solid var(--color-border);
	}

	.modal-header h2 {
		font-size: 20px;
		font-weight: 700;
		margin: 0;
	}

	.modal-close {
		display: flex;
		align-items: center;
		justify-content: center;
		width: 40px;
		height: 40px;
		background: transparent;
		border: 1px solid var(--color-border);
		border-radius: var(--radius-md);
		color: var(--color-text-muted);
		cursor: pointer;
		transition: all var(--transition-fast);
	}

	.modal-close:hover {
		border-color: var(--color-rose);
		color: var(--color-rose);
		background: var(--color-rose-dim);
	}

	.modal-close svg {
		width: 18px;
		height: 18px;
		stroke: currentColor;
		fill: none;
		stroke-width: 2;
	}

	.modal-body {
		padding: var(--space-xl);
	}

	.detail-grid {
		display: grid;
		gap: var(--space-lg);
	}

	.detail-section {
		padding: var(--space-md);
		background: rgba(0, 0, 0, 0.2);
		border-radius: var(--radius-md);
		border: 1px solid var(--color-border);
	}

	.detail-section h4 {
		margin: 0 0 var(--space-md);
		font-size: 12px;
		font-weight: 700;
		text-transform: uppercase;
		letter-spacing: 0.05em;
		color: var(--color-text-muted);
	}

	.detail-row {
		display: flex;
		flex-direction: column;
		gap: var(--space-xs);
		padding: var(--space-sm) 0;
		border-bottom: 1px solid var(--color-border);
	}

	.detail-row:last-child {
		border-bottom: none;
		padding-bottom: 0;
	}

	.detail-label {
		font-size: 11px;
		text-transform: uppercase;
		letter-spacing: 0.03em;
		color: var(--color-text-muted);
	}

	.detail-value {
		font-size: 14px;
		color: var(--color-text-primary);
	}

	.detail-chips {
		display: flex;
		flex-wrap: wrap;
		gap: var(--space-xs);
	}

	.detail-chip {
		padding: 4px 10px;
		background: var(--color-bg-tertiary);
		border: 1px solid var(--color-border);
		border-radius: var(--radius-sm);
		font-size: 12px;
	}

	.detail-chip.source {
		background: var(--color-cyan-dim);
		border-color: rgba(34, 211, 238, 0.3);
		color: var(--color-cyan);
	}

	.detail-chip.destination {
		background: var(--color-violet-dim);
		border-color: rgba(167, 139, 250, 0.3);
		color: var(--color-violet);
	}

	.detail-chip.app {
		background: var(--color-amber-dim);
		border-color: rgba(251, 191, 36, 0.3);
		color: var(--color-amber);
	}

	.detail-chip.service {
		background: var(--color-blue-dim);
		border-color: rgba(96, 165, 250, 0.3);
		color: var(--color-blue);
	}

	.detail-chip.tag {
		background: var(--color-emerald-dim);
		border-color: rgba(52, 211, 153, 0.3);
		color: var(--color-emerald);
	}

	/* ═══════════════════════════════════════════════════════════════════════════════
	   RESPONSIVE
	   ═══════════════════════════════════════════════════════════════════════════════ */

	@media (max-width: 1200px) {
		.criteria-row {
			flex-direction: column;
		}

		.row-indicator {
			flex-direction: row;
			min-width: auto;
			padding: 0;
			margin-bottom: var(--space-md);
		}

		.indicator-line {
			width: 20px;
			height: 2px;
			background: linear-gradient(to right, transparent, var(--color-text-dim));
		}

		.indicator-label {
			writing-mode: horizontal-tb;
			transform: none;
			margin-top: 0;
			margin-left: var(--space-sm);
		}
	}

	@media (max-width: 768px) {
		.main-content {
			padding: var(--space-md);
		}

		.page-header {
			flex-direction: column;
			align-items: flex-start;
		}

		.header-right {
			width: 100%;
		}

		.device-group-selector select {
			width: 100%;
		}

		.row-fields {
			grid-template-columns: 1fr;
		}

		.action-bar {
			flex-direction: column;
			gap: var(--space-md);
		}

		.keyboard-hints {
			display: none;
		}

		.action-buttons {
			width: 100%;
			flex-direction: column;
		}

		.btn-search, .btn-clear {
			width: 100%;
			justify-content: center;
		}

		.tips-grid {
			grid-template-columns: 1fr;
		}
	}
</style>