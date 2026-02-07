<script lang="ts">
    import { onMount, onDestroy } from 'svelte';
    import { invoke } from '@tauri-apps/api/core';
    import {
      Search, MapPin, Network, Building2, Server, AlertCircle, CheckCircle, XCircle,
      Info, Loader2, BarChart3, Download, Filter, RefreshCw, Globe, Shield, Layers,
      Calculator, Copy, ChevronDown, ChevronUp, Zap, Database, Activity, Box,
      Grid3X3, List, Map, Settings, ArrowUpDown, Tag, Hash, Gauge, TrendingUp,
      FileJson, FileText, Table2, Clipboard, Plus, Minus, Eye, EyeOff, X, Check
    } from 'lucide-svelte';

    // ============================================================================
    // Notification Service (simple toast-style notifications)
    // ============================================================================
    let notifications: Array<{id: number, type: string, message: string}> = $state([]);
    let notificationId = 0;

    const notificationService = {
      show: (type: string, msg: string) => {
        const id = ++notificationId;
        notifications = [...notifications, { id, type, message: msg }];
        setTimeout(() => {
          notifications = notifications.filter(n => n.id !== id);
        }, 4000);
      },
      success: (msg: string) => notificationService.show('success', msg),
      error: (msg: string) => notificationService.show('error', msg),
      warning: (msg: string) => notificationService.show('warning', msg),
      info: (msg: string) => notificationService.show('info', msg)
    };

    // ============================================================================
    // Tauri API Wrapper
    // ============================================================================
    async function tauriCall<T>(command: string, args?: Record<string, unknown>): Promise<T> {
      try {
        return await invoke<T>(command, args);
      } catch (error: any) {
        console.error(`[Zone Mapr] Command ${command} failed:`, error);
        throw error;
      }
    }
  
    // ============================================================================
    // Type Definitions
    // ============================================================================
  
    interface ZoneInfo {
      zone_name: string;
      datacenter: string;
      tier?: string;
      network: string;
      vlan?: number;
      description?: string;
      classification: string;
      tags: string[];
      usable_hosts: number;
      cidr_prefix: number;
      gateway?: string;
    }
  
    interface InfobloxRecord {
      network: string;
      comment: string;
      ipam_utilization?: string;
      discover_now?: string;
      discovery_engine?: string;
      discovered_vlan_id?: string;
      discovered_vlan_name?: string;
      assigned_vlan_id?: string;
      assigned_vlan_name?: string;
      vrf_name?: string;
      vrf_description?: string;
      vrf_rd?: string;
      bgp_as?: string;
    }

    interface ZoneLookupResult {
      ip_address: string;
      found: boolean;
      zone_info?: ZoneInfo;
      message: string;
      is_rfc1918: boolean;
      is_unallocated: boolean;
      lookup_time_ms: number;
      parent_zones?: string[];
      sibling_zones?: string[];
      infoblox?: InfobloxRecord;
      all_infoblox?: InfobloxRecord[];
    }
  
    interface BulkLookupSummary {
      total_ips: number;
      found: number;
      not_found: number;
      unallocated: number;
      invalid: number;
      by_datacenter: Record<string, number>;
      by_tier: Record<string, number>;
      unique_zones: number;
    }
  
    interface ZoneStatistics {
      total_zones: number;
      total_networks: number;
      total_usable_ips: number;
      by_datacenter: Record<string, DatacenterStats>;
      by_tier: Record<string, TierStats>;
      by_classification: Record<string, number>;
      vlan_range?: VlanRange;
      network_size_distribution: NetworkSizeGroup[];
    }
  
    interface DatacenterStats {
      zone_count: number;
      network_count: number;
      total_ips: number;
      vlan_count: number;
      tiers: string[];
    }
  
    interface TierStats {
      zone_count: number;
      total_ips: number;
      datacenters: string[];
      avg_network_size: number;
    }
  
    interface VlanRange {
      min: number;
      max: number;
      count: number;
      gaps: [number, number][];
    }
  
    interface NetworkSizeGroup {
      prefix_length: number;
      count: number;
      total_hosts: number;
      percentage: number;
    }
  
    interface SubnetCalculation {
      input: string;
      network_address: string;
      broadcast_address: string;
      first_usable: string;
      last_usable: string;
      subnet_mask: string;
      wildcard_mask: string;
      prefix_length: number;
      total_addresses: number;
      usable_hosts: number;
      binary_network: string;
      binary_mask: string;
      ip_class: string;
      is_private: boolean;
    }
  
    interface SearchResult {
      zone: ZoneInfo;
      relevance_score: number;
      match_fields: string[];
      highlighted_name: string;
    }
  
    interface ZoneFilter {
      datacenters?: string[];
      tiers?: string[];
      vlan_min?: number;
      vlan_max?: number;
      classifications?: string[];
      tags?: string[];
      search_term?: string;
      network_prefix?: string;
      min_hosts?: number;
      max_hosts?: number;
    }

    interface EndpointLookupResult {
      hostname: string;
      ip_address: string | null;
      zone: string | null;
      found: boolean;
      source: 'Dns' | 'Panorama' | 'Direct' | 'NotResolved';
      message: string;
      zone_info: ZoneInfo | null;
      infoblox: InfobloxRecord | null;
      formatted: string | null;
      lookup_time_ms: number;
      panorama_available: boolean;
    }

    // ============================================================================
    // State Management (Svelte 5 Runes)
    // ============================================================================

    // View mode and navigation
    let activeTab: 'lookup' | 'bulk' | 'browse' | 'stats' | 'calculator' = $state('lookup');
    let viewMode: 'grid' | 'list' = $state('grid');

    // Search state
    let searchMode: 'ip' | 'zone' | 'cidr' | 'endpoint' = $state('ip');
    let ipAddress = $state('');
    let zoneName = $state('');
    let cidrInput = $state('');
    let endpointName = $state('');
    let loading = $state(false);

    // Results state
    let lookupResult: ZoneLookupResult | null = $state(null);
    let searchResults: SearchResult[] = $state([]);
    let ipSearchResults: ZoneLookupResult[] = $state([]);
    let isExactMatch = $state(false);
    let endpointResult: EndpointLookupResult | null = $state(null);

    // Bulk lookup state
    let bulkIpInput = $state('');
    let bulkResults: ZoneLookupResult[] = $state([]);
    let bulkSummary: BulkLookupSummary | null = $state(null);
    let bulkLoading = $state(false);

    // Zone browser state
    let allZones: ZoneInfo[] = $state([]);
    let filteredZones: ZoneInfo[] = $state([]);
    let statistics: ZoneStatistics | null = $state(null);
    let subnetCalc: SubnetCalculation | null = $state(null);

    // Filter state
    let filterOpen = $state(false);
    let activeFilter: ZoneFilter = $state({});
    let selectedDatacenters: Set<string> = $state(new Set());
    let selectedTiers: Set<string> = $state(new Set());
    let selectedClassifications: Set<string> = $state(new Set());
    let vlanMin = $state('');
    let vlanMax = $state('');
    let searchTerm = $state('');
    let networkPrefix = $state('');

    // Quick actions
    let recentLookups: string[] = $state([]);
    let favoriteZones: string[] = $state([]);

    // Page animation state
    let pageReady = $state(false);
  
    // Display helpers
    let sortField: 'zone_name' | 'datacenter' | 'tier' | 'network' | 'vlan' | 'usable_hosts' = $state('zone_name');
    let sortDirection: 'asc' | 'desc' = $state('asc');
    let expandedZones: Set<string> = $state(new Set());

    // Clipboard
    let copiedField = $state('');
  
    // ============================================================================
    // Lifecycle
    // ============================================================================
  
    onMount(async () => {
      await loadInitialData();
      loadFromLocalStorage();
      // Trigger page entry animation
      setTimeout(() => pageReady = true, 100);
    });
    
    async function loadInitialData() {
      loading = true;
      try {
        // Initialize Zone Mapr
        await tauriCall('zonemapr_initialize').catch(() => {
          console.log('Zone Mapr already initialized or init failed, continuing...');
        });

        const [zonesResponse, statsResponse] = await Promise.all([
          tauriCall<ZoneInfo[]>('zonemapr_get_zones', {}),
          tauriCall<ZoneStatistics>('zonemapr_get_statistics').catch(() => null)
        ]);

        allZones = zonesResponse || [];
        filteredZones = [...allZones];
        statistics = statsResponse;

        if (allZones.length > 0) {
          notificationService.success(`Loaded ${allZones.length} zones`);
        }

      } catch (error: any) {
        console.error('Failed to load zone data:', error);
        notificationService.error('Failed to load zone data: ' + (error?.message || error));
      } finally {
        loading = false;
      }
    }
  
    function loadFromLocalStorage() {
      try {
        const stored = localStorage.getItem('zonemapr_recent');
        if (stored) recentLookups = JSON.parse(stored).slice(0, 10);
        
        const favorites = localStorage.getItem('zonemapr_favorites');
        if (favorites) favoriteZones = JSON.parse(favorites);
      } catch (e) {
        console.error('Failed to load from localStorage:', e);
      }
    }
  
    function saveRecentLookup(ip: string) {
      if (!ip) return;
      recentLookups = [ip, ...recentLookups.filter(r => r !== ip)].slice(0, 10);
      try {
        localStorage.setItem('zonemapr_recent', JSON.stringify(recentLookups));
      } catch (e) {}
    }
  
    function toggleFavorite(zoneName: string) {
      if (favoriteZones.includes(zoneName)) {
        favoriteZones = favoriteZones.filter(z => z !== zoneName);
      } else {
        favoriteZones = [...favoriteZones, zoneName];
      }
      try {
        localStorage.setItem('zonemapr_favorites', JSON.stringify(favoriteZones));
      } catch (e) {}
    }
  
    // ============================================================================
    // API Operations
    // ============================================================================
  
    async function lookupByIp() {
      if (!ipAddress.trim()) {
        notificationService.error('Please enter an IP address');
        return;
      }
  
      loading = true;
      lookupResult = null;
      ipSearchResults = [];
      isExactMatch = false;

      try {
        // Use Tauri command for IP lookup
        const result = await tauriCall<ZoneLookupResult>('zonemapr_lookup_ip', { ip: ipAddress.trim() });

        lookupResult = result;
        ipSearchResults = [result];
        isExactMatch = result.found;

        if (result.found) {
          const infobloxMsg = result.infoblox ? ` (Infoblox: ${result.infoblox.comment})` : '';
          notificationService.success(`Zone found: ${result.zone_info?.zone_name}${infobloxMsg}`);
        } else if (result.is_unallocated) {
          notificationService.warning('IP is in unallocated RFC1918 range');
        } else {
          notificationService.info(result.message || 'IP not found in any defined zone');
        }

        saveRecentLookup(ipAddress.trim());
      } catch (error: any) {
        console.error('Zone lookup failed:', error);
        notificationService.error(`Lookup failed: ${error?.message || 'Unknown error'}`);
      } finally {
        loading = false;
      }
    }
  
    async function searchByZoneName() {
      if (!zoneName.trim()) {
        notificationService.error('Please enter a zone name to search');
        return;
      }
  
      loading = true;
      searchResults = [];
  
      try {
        const response = await tauriCall<SearchResult[]>('zonemapr_search_zones', { query: zoneName.trim() });

        searchResults = response || [];
        
        if (searchResults.length > 0) {
          notificationService.success(`Found ${searchResults.length} matching zone(s)`);
        } else {
          notificationService.info('No zones match the search criteria');
        }
      } catch (error: any) {
        // Fallback to simple name search
        const query = zoneName.trim().toUpperCase();
        searchResults = allZones
          .filter(z => z.zone_name.toUpperCase().includes(query))
          .map(zone => ({
            zone,
            relevance_score: zone.zone_name.toUpperCase() === query ? 100 : 50,
            match_fields: ['zone_name'],
            highlighted_name: zone.zone_name
          }));
        
        if (searchResults.length > 0) {
          notificationService.success(`Found ${searchResults.length} matching zone(s)`);
        } else {
          notificationService.info('No zones match the search criteria');
        }
      } finally {
        loading = false;
      }
    }

    async function lookupEndpoint() {
      if (!endpointName.trim()) {
        notificationService.error('Please enter a client name or hostname');
        return;
      }

      loading = true;
      endpointResult = null;

      try {
        // Call the endpoint lookup command (uses DNS, then Panorama if configured)
        const result = await tauriCall<EndpointLookupResult>('zonemapr_endpoint_lookup', {
          hostname: endpointName.trim()
        });

        endpointResult = result;

        if (result.found && result.formatted) {
          notificationService.success(`Found: ${result.formatted}`);
        } else if (result.ip_address && !result.found) {
          notificationService.warning(`Resolved ${result.hostname} → ${result.ip_address}, but no zone found in Infoblox`);
        } else {
          const pagenMsg = result.panorama_available ? '' : ' (Configure PA-GEN for Panorama fallback)';
          notificationService.error(`Could not resolve: ${result.message}${pagenMsg}`);
        }
      } catch (error: any) {
        console.error('Endpoint lookup failed:', error);
        notificationService.error(`Lookup failed: ${error?.message || 'Unknown error'}`);
      } finally {
        loading = false;
      }
    }

    async function performBulkLookup() {
      const ips = bulkIpInput
        .split(/[\n,;]/)
        .map(ip => ip.trim())
        .filter(ip => ip.length > 0);
  
      if (ips.length === 0) {
        notificationService.error('Please enter at least one IP address');
        return;
      }
  
      if (ips.length > 500) {
        notificationService.warning('Maximum 500 IPs per batch. Truncating list.');
        ips.length = 500;
      }
  
      bulkLoading = true;
      bulkResults = [];
      bulkSummary = null;
  
      try {
        const response = await tauriCall<{ results: ZoneLookupResult[]; summary: BulkLookupSummary }>(
          'zonemapr_bulk_lookup',
          { ip_addresses: ips }
        );

        bulkResults = response.results || [];
        bulkSummary = response.summary;

        notificationService.success(
          `Processed ${bulkSummary.total_ips} IPs: ${bulkSummary.found} found, ${bulkSummary.not_found} not found`
        );
      } catch (error: any) {
        console.error('Bulk lookup failed:', error);
        notificationService.error(`Bulk lookup failed: ${error?.message || 'Unknown error'}`);
      } finally {
        bulkLoading = false;
      }
    }
  

    async function calculateSubnet() {
      if (!cidrInput.trim()) {
        notificationService.error('Please enter a CIDR notation (e.g., 10.0.0.0/24)');
        return;
      }

      loading = true;
      subnetCalc = null;

      try {
        const response = await tauriCall<SubnetCalculation>(
          'zonemapr_calculate_subnet',
          { cidr: cidrInput.trim() }
        );
        subnetCalc = response;
        notificationService.success('Subnet calculated successfully');
      } catch (error: any) {
        // Client-side calculation fallback
        try {
          const [ip, prefix] = cidrInput.trim().split('/');
          const prefixNum = parseInt(prefix, 10);
          
          if (prefixNum < 0 || prefixNum > 32) {
            throw new Error('Invalid prefix length');
          }
          
          const ipParts = ip.split('.').map(p => parseInt(p, 10));
          if (ipParts.length !== 4 || ipParts.some(p => isNaN(p) || p < 0 || p > 255)) {
            throw new Error('Invalid IP address');
          }
          
          const ipNum = (ipParts[0] << 24) | (ipParts[1] << 16) | (ipParts[2] << 8) | ipParts[3];
          const maskNum = ~((1 << (32 - prefixNum)) - 1) >>> 0;
          const networkNum = (ipNum & maskNum) >>> 0;
          const broadcastNum = (networkNum | (~maskNum >>> 0)) >>> 0;
          
          const numToIp = (n: number) => [
            (n >>> 24) & 255,
            (n >>> 16) & 255,
            (n >>> 8) & 255,
            n & 255
          ].join('.');
          
          const totalAddresses = Math.pow(2, 32 - prefixNum);
          const usableHosts = prefixNum >= 31 ? totalAddresses : totalAddresses - 2;
          
          subnetCalc = {
            input: cidrInput.trim(),
            network_address: numToIp(networkNum),
            broadcast_address: numToIp(broadcastNum),
            first_usable: prefixNum >= 31 ? numToIp(networkNum) : numToIp(networkNum + 1),
            last_usable: prefixNum >= 31 ? numToIp(broadcastNum) : numToIp(broadcastNum - 1),
            subnet_mask: numToIp(maskNum),
            wildcard_mask: numToIp(~maskNum >>> 0),
            prefix_length: prefixNum,
            total_addresses: totalAddresses,
            usable_hosts: usableHosts,
            binary_network: networkNum.toString(2).padStart(32, '0').match(/.{8}/g)?.join('.') || '',
            binary_mask: maskNum.toString(2).padStart(32, '0').match(/.{8}/g)?.join('.') || '',
            ip_class: ipParts[0] < 128 ? 'Class A' : ipParts[0] < 192 ? 'Class B' : ipParts[0] < 224 ? 'Class C' : 'Class D/E',
            is_private: (ipParts[0] === 10) || 
                        (ipParts[0] === 172 && ipParts[1] >= 16 && ipParts[1] <= 31) ||
                        (ipParts[0] === 192 && ipParts[1] === 168)
          };
          
          notificationService.success('Subnet calculated successfully');
        } catch (e: any) {
          notificationService.error(`Invalid CIDR notation: ${e.message}`);
        }
      } finally {
        loading = false;
      }
    }
  
    // ============================================================================
    // Filter and Sort Functions
    // ============================================================================
  
    function applyFilters() {
      let result = [...allZones];
  
      // Datacenter filter
      if (selectedDatacenters.size > 0) {
        result = result.filter(z => selectedDatacenters.has(z.datacenter));
      }
  
      // Tier filter
      if (selectedTiers.size > 0) {
        result = result.filter(z => z.tier && selectedTiers.has(z.tier));
      }
  
      // Classification filter
      if (selectedClassifications.size > 0) {
        result = result.filter(z => selectedClassifications.has(z.classification));
      }
  
      // VLAN range filter
      const minVlan = vlanMin ? parseInt(vlanMin, 10) : null;
      const maxVlan = vlanMax ? parseInt(vlanMax, 10) : null;
      if (minVlan !== null || maxVlan !== null) {
        result = result.filter(z => {
          if (!z.vlan) return false;
          if (minVlan !== null && z.vlan < minVlan) return false;
          if (maxVlan !== null && z.vlan > maxVlan) return false;
          return true;
        });
      }
  
      // Search term filter
      if (searchTerm) {
        const term = searchTerm.toLowerCase();
        result = result.filter(z =>
          z.zone_name.toLowerCase().includes(term) ||
          z.description?.toLowerCase().includes(term) ||
          z.tier?.toLowerCase().includes(term) ||
          (z.tags || []).some(t => t.toLowerCase().includes(term))
        );
      }
  
      // Network prefix filter
      if (networkPrefix) {
        result = result.filter(z => z.network.startsWith(networkPrefix));
      }
  
      // Apply sorting
      result.sort((a, b) => {
        let comparison = 0;
        switch (sortField) {
          case 'zone_name':
            comparison = a.zone_name.localeCompare(b.zone_name);
            break;
          case 'datacenter':
            comparison = a.datacenter.localeCompare(b.datacenter);
            break;
          case 'tier':
            comparison = (a.tier || '').localeCompare(b.tier || '');
            break;
          case 'network':
            comparison = a.network.localeCompare(b.network);
            break;
          case 'vlan':
            comparison = (a.vlan || 0) - (b.vlan || 0);
            break;
          case 'usable_hosts':
            comparison = (a.usable_hosts || 0) - (b.usable_hosts || 0);
            break;
        }
        return sortDirection === 'asc' ? comparison : -comparison;
      });
  
      filteredZones = result;
    }
  
    function toggleSort(field: typeof sortField) {
      if (sortField === field) {
        sortDirection = sortDirection === 'asc' ? 'desc' : 'asc';
      } else {
        sortField = field;
        sortDirection = 'asc';
      }
      applyFilters();
    }
  
    function clearFilters() {
      selectedDatacenters.clear();
      selectedTiers.clear();
      selectedClassifications.clear();
      vlanMin = '';
      vlanMax = '';
      searchTerm = '';
      networkPrefix = '';
      selectedDatacenters = selectedDatacenters;
      selectedTiers = selectedTiers;
      selectedClassifications = selectedClassifications;
      applyFilters();
    }
  
    $effect(() => {
      // React to filter changes - track all dependencies
      selectedDatacenters;
      selectedTiers;
      selectedClassifications;
      vlanMin;
      vlanMax;
      searchTerm;
      networkPrefix;
      applyFilters();
    });
  
    // ============================================================================
    // Export Functions
    // ============================================================================
  
    function exportResults(format: 'csv' | 'json') {
      const data = activeTab === 'bulk' ? bulkResults : filteredZones;
      
      let content: string;
      let filename: string;
      let mimeType: string;
  
      if (format === 'csv') {
        const headers = activeTab === 'bulk' 
          ? ['IP Address', 'Found', 'Zone Name', 'Datacenter', 'Tier', 'Network', 'VLAN']
          : ['Zone Name', 'Datacenter', 'Tier', 'Network', 'VLAN', 'Description', 'Classification', 'Usable Hosts'];
        
        const rows = activeTab === 'bulk'
          ? bulkResults.map(r => [
              r.ip_address,
              r.found ? 'Yes' : 'No',
              r.zone_info?.zone_name || '',
              r.zone_info?.datacenter || '',
              r.zone_info?.tier || '',
              r.zone_info?.network || '',
              r.zone_info?.vlan?.toString() || ''
            ])
          : filteredZones.map(z => [
              z.zone_name,
              z.datacenter,
              z.tier || '',
              z.network,
              z.vlan?.toString() || '',
              z.description || '',
              z.classification,
              z.usable_hosts.toString()
            ]);
  
        content = [headers.join(','), ...rows.map(r => r.map(c => `"${c}"`).join(','))].join('\n');
        filename = `zone-mapr-export-${Date.now()}.csv`;
        mimeType = 'text/csv';
      } else {
        content = JSON.stringify(activeTab === 'bulk' ? { results: bulkResults, summary: bulkSummary } : filteredZones, null, 2);
        filename = `zone-mapr-export-${Date.now()}.json`;
        mimeType = 'application/json';
      }
  
      const blob = new Blob([content], { type: mimeType });
      const url = URL.createObjectURL(blob);
      const a = document.createElement('a');
      a.href = url;
      a.download = filename;
      document.body.appendChild(a);
      a.click();
      document.body.removeChild(a);
      URL.revokeObjectURL(url);
      
      notificationService.success(`Exported ${format.toUpperCase()} file`);
    }
  
    // ============================================================================
    // Utility Functions
    // ============================================================================
  
    async function copyToClipboard(text: string, field: string) {
      try {
        await navigator.clipboard.writeText(text);
        copiedField = field;
        setTimeout(() => copiedField = '', 2000);
        notificationService.success('Copied to clipboard');
      } catch (e) {
        notificationService.error('Failed to copy');
      }
    }

    async function copyEndpointToClipboard() {
      if (!endpointResult || !endpointResult.ip_address || !endpointResult.zone) {
        notificationService.error('No endpoint data to copy');
        return;
      }

      // Use pre-formatted result from backend: hostname  ip  zone (two spaces between each)
      const formatted = endpointResult.formatted || `${endpointResult.hostname}  ${endpointResult.ip_address}  ${endpointResult.zone}`;
      await copyToClipboard(formatted, 'endpoint');
    }
  
    function handleKeyPress(event: KeyboardEvent, action: () => void) {
      if (event.key === 'Enter') {
        action();
      }
    }
  
    function formatNumber(num: number | undefined | null): string {
      if (num === undefined || num === null || isNaN(num)) {
        return '0';
      }
      return num.toLocaleString();
    }
  
    function getDatacenterColor(dc: string): string {
      const colors: Record<string, string> = {
        'ADC': 'from-blue-500 to-cyan-500',
        'SDSC': 'from-violet-500 to-purple-500'
      };
      return colors[dc] || 'from-slate-500 to-slate-600';
    }
  
    function getDatacenterBadgeClass(dc: string): string {
      const classes: Record<string, string> = {
        'ADC': 'bg-blue-500/20 text-blue-300 border-blue-500/30',
        'SDSC': 'bg-violet-500/20 text-violet-300 border-violet-500/30'
      };
      return classes[dc] || 'bg-slate-500/20 text-slate-300 border-slate-500/30';
    }
  
    function getTierColor(tier?: string): string {
      if (!tier) return 'text-slate-400';
      const t = tier.toLowerCase();
      if (t.includes('frontend')) return 'text-emerald-400';
      if (t.includes('backend') || t.includes('back-end')) return 'text-orange-400';
      if (t.includes('middleware')) return 'text-cyan-400';
      if (t.includes('iot')) return 'text-amber-400';
      if (t.includes('management') || t.includes('it')) return 'text-blue-400';
      if (t.includes('endpoint')) return 'text-pink-400';
      if (t.includes('genomics')) return 'text-indigo-400';
      return 'text-slate-300';
    }
  
    function getTierBadgeClass(tier?: string): string {
      if (!tier) return 'bg-slate-500/20 border-slate-500/30 text-slate-300';
      const t = tier.toLowerCase();
      if (t.includes('frontend')) return 'bg-emerald-500/20 border-emerald-500/30 text-emerald-300';
      if (t.includes('backend') || t.includes('back-end')) return 'bg-orange-500/20 border-orange-500/30 text-orange-300';
      if (t.includes('middleware')) return 'bg-cyan-500/20 border-cyan-500/30 text-cyan-300';
      if (t.includes('iot')) return 'bg-amber-500/20 border-amber-500/30 text-amber-300';
      if (t.includes('management') || t.includes('it')) return 'bg-blue-500/20 border-blue-500/30 text-blue-300';
      if (t.includes('endpoint')) return 'bg-pink-500/20 border-pink-500/30 text-pink-300';
      if (t.includes('genomics')) return 'bg-indigo-500/20 border-indigo-500/30 text-indigo-300';
      return 'bg-slate-500/20 border-slate-500/30 text-slate-300';
    }
  
    function getClassificationIcon(classification: string) {
      switch (classification) {
        case 'Production': return Activity;
        case 'Test': return Zap;
        case 'Development': return Box;
        case 'Management': return Settings;
        case 'HighSecurity': return Shield;
        case 'Restricted': return Shield;
        default: return Globe;
      }
    }
  
    function getClassificationColor(classification: string): string {
      switch (classification) {
        case 'Production': return 'text-emerald-400';
        case 'Test': return 'text-amber-400';
        case 'Development': return 'text-blue-400';
        case 'Management': return 'text-cyan-400';
        case 'HighSecurity': return 'text-red-400';
        case 'Restricted': return 'text-orange-400';
        default: return 'text-slate-400';
      }
    }
  
    // Unique values for filters
    let uniqueDatacenters = $derived([...new Set(allZones.map(z => z.datacenter))].sort());
    let uniqueTiers = $derived([...new Set(allZones.map(z => z.tier).filter(Boolean) as string[])].sort());
    let uniqueClassifications = $derived([...new Set(allZones.map(z => z.classification))].sort());
    let activeFilterCount = $derived(selectedDatacenters.size + selectedTiers.size + selectedClassifications.size +
      (vlanMin ? 1 : 0) + (vlanMax ? 1 : 0) + (searchTerm ? 1 : 0) + (networkPrefix ? 1 : 0));
  </script>
  
  <svelte:head>
    <title>Zone Mapr - Network Zone Intelligence | PA-TACENG</title>
  </svelte:head>

  <div class="zone-mapr-page" class:ready={pageReady}>
    <!-- Notification Toasts -->
    {#if notifications.length > 0}
      <div class="notifications-container">
        {#each notifications as notification (notification.id)}
          <div class="notification-toast {notification.type}">
            <div class="notification-icon">
              {#if notification.type === 'success'}
                <CheckCircle size={18} />
              {:else if notification.type === 'error'}
                <XCircle size={18} />
              {:else if notification.type === 'warning'}
                <AlertCircle size={18} />
              {:else}
                <Info size={18} />
              {/if}
            </div>
            <span class="notification-message">{notification.message}</span>
          </div>
        {/each}
      </div>
    {/if}
    <!-- Ambient Background Effects -->
    <div class="ambient-layer">
      <div class="ambient-orb orb-1"></div>
      <div class="ambient-orb orb-2"></div>
      <div class="ambient-orb orb-3"></div>
      <div class="grid-overlay"></div>
      <div class="scanline"></div>
    </div>

    <!-- Page Header -->
    <header class="page-header glass-panel racing-border">
      <div class="header-left">
        <div class="title-row">
          <div class="icon-wrapper pulse-neon">
            <MapPin size={28} strokeWidth={1.5} />
            <div class="icon-glow"></div>
          </div>
          <div class="title-content">
            <h1 class="page-title"><span class="title-gradient">Zone Mapr</span></h1>
            <p class="page-subtitle">Network Zone Intelligence & IP Address Mapping Engine</p>
          </div>
        </div>
      </div>
      <div class="header-right">
        <div class="quick-stats">
          <div class="stat-chip cyan">
            <Database size={16} />
            <span class="stat-value">{allZones.length}</span>
            <span class="stat-label">Zones</span>
          </div>
          <div class="stat-chip violet">
            <Building2 size={16} />
            <span class="stat-value">{uniqueDatacenters.length}</span>
            <span class="stat-label">DCs</span>
          </div>
          {#if statistics}
            <div class="stat-chip electric">
              <Network size={16} />
              <span class="stat-value">{formatNumber(statistics.total_usable_ips)}</span>
              <span class="stat-label">IPs</span>
            </div>
          {/if}
        </div>
      </div>
      <div class="racing-light-top"></div>
    </header>
  
    <!-- Navigation Tabs -->
    <nav class="tab-navigation glass-panel">
      <div class="tabs-container">
        <button
          class="tab-item"
          class:active={activeTab === 'lookup'}
          onclick={() => activeTab = 'lookup'}
        >
          <div class="tab-icon"><Search size={18} /></div>
          <span class="tab-label">IP Lookup</span>
          {#if activeTab === 'lookup'}<div class="tab-active-indicator"></div>{/if}
        </button>
        <button
          class="tab-item"
          class:active={activeTab === 'bulk'}
          onclick={() => activeTab = 'bulk'}
        >
          <div class="tab-icon"><Layers size={18} /></div>
          <span class="tab-label">Bulk Lookup</span>
          {#if activeTab === 'bulk'}<div class="tab-active-indicator"></div>{/if}
        </button>
        <button
          class="tab-item"
          class:active={activeTab === 'browse'}
          onclick={() => activeTab = 'browse'}
        >
          <div class="tab-icon"><Grid3X3 size={18} /></div>
          <span class="tab-label">Zone Browser</span>
          {#if activeTab === 'browse'}<div class="tab-active-indicator"></div>{/if}
        </button>
        <button
          class="tab-item"
          class:active={activeTab === 'stats'}
          onclick={() => activeTab = 'stats'}
        >
          <div class="tab-icon"><BarChart3 size={18} /></div>
          <span class="tab-label">Analytics</span>
          {#if activeTab === 'stats'}<div class="tab-active-indicator"></div>{/if}
        </button>
        <button
          class="tab-item"
          class:active={activeTab === 'calculator'}
          onclick={() => activeTab = 'calculator'}
        >
          <div class="tab-icon"><Calculator size={18} /></div>
          <span class="tab-label">Subnet Calculator</span>
          {#if activeTab === 'calculator'}<div class="tab-active-indicator"></div>{/if}
        </button>
      </div>
      <div class="racing-light-bottom"></div>
    </nav>
  
    <!-- Main Content -->
    <main class="main-content">
      <!-- IP LOOKUP TAB -->
      {#if activeTab === 'lookup'}
        <div class="tab-content">
          <section class="glass-panel search-panel racing-border">
            <div class="panel-header">
              <div class="search-mode-toggle">
                <button
                  class="mode-btn"
                  class:active={searchMode === 'ip'}
                  onclick={() => { searchMode = 'ip'; lookupResult = null; searchResults = []; ipSearchResults = []; endpointResult = null; }}
                >
                  <Network size={16} /><span>IP Address</span>
                </button>
                <button
                  class="mode-btn"
                  class:active={searchMode === 'zone'}
                  onclick={() => { searchMode = 'zone'; lookupResult = null; searchResults = []; ipSearchResults = []; endpointResult = null; }}
                >
                  <MapPin size={16} /><span>Zone Name</span>
                </button>
                <button
                  class="mode-btn"
                  class:active={searchMode === 'endpoint'}
                  onclick={() => { searchMode = 'endpoint'; lookupResult = null; searchResults = []; ipSearchResults = []; endpointResult = null; }}
                >
                  <Server size={16} /><span>Endpoint</span>
                </button>
              </div>
            </div>

            <div class="search-input-wrapper">
              {#if searchMode === 'ip'}
                <div class="neon-input-group">
                  <div class="input-icon"><Network size={20} /></div>
                  <input
                    type="text"
                    bind:value={ipAddress}
                    placeholder="Enter IP address (e.g., 10.212.20.1) or CIDR"
                    onkeypress={(e) => handleKeyPress(e, lookupByIp)}
                    class="neon-input"
                    disabled={loading}
                  />
                  <button class="search-btn" onclick={lookupByIp} disabled={loading || !ipAddress.trim()}>
                    {#if loading}<Loader2 size={18} class="spin" />{:else}<Search size={18} />{/if}
                    <span>Lookup</span>
                  </button>
                </div>
                <p class="input-hint">Supports exact IP or partial prefix search</p>
              {:else if searchMode === 'zone'}
                <div class="neon-input-group">
                  <div class="input-icon"><MapPin size={20} /></div>
                  <input
                    type="text"
                    bind:value={zoneName}
                    placeholder="Search by zone name (e.g., FE-CLINICAL)"
                    onkeypress={(e) => handleKeyPress(e, searchByZoneName)}
                    class="neon-input"
                    disabled={loading}
                  />
                  <button class="search-btn" onclick={searchByZoneName} disabled={loading || !zoneName.trim()}>
                    {#if loading}<Loader2 size={18} class="spin" />{:else}<Search size={18} />{/if}
                    <span>Search</span>
                  </button>
                </div>
                <p class="input-hint">Search by zone name, tier, or description</p>
              {:else if searchMode === 'endpoint'}
                <div class="neon-input-group">
                  <div class="input-icon"><Server size={20} /></div>
                  <input
                    type="text"
                    bind:value={endpointName}
                    placeholder="Search by client name or hostname"
                    onkeypress={(e) => handleKeyPress(e, lookupEndpoint)}
                    class="neon-input"
                    disabled={loading}
                  />
                  <button class="search-btn" onclick={lookupEndpoint} disabled={loading || !endpointName.trim()}>
                    {#if loading}<Loader2 size={18} class="spin" />{:else}<Search size={18} />{/if}
                    <span>Lookup</span>
                  </button>
                </div>
                <p class="input-hint">Resolves via DNS, falls back to Panorama</p>
              {/if}
            </div>
            <div class="racing-light-bottom"></div>
          </section>
  
          <!-- IP Lookup Results -->
          {#if searchMode === 'ip' && (lookupResult || ipSearchResults.length > 0)}
            <section class="glass-panel results-panel">
              <div class="results-header">
                <div class="result-status" class:found={lookupResult?.found} class:unallocated={lookupResult?.is_unallocated}>
                  {#if ipSearchResults.length > 1}
                    <Search size={24} /><span>Found {ipSearchResults.length} Zone(s)</span>
                  {:else if lookupResult?.found}
                    <CheckCircle size={24} /><span>Zone Found</span>
                  {:else if lookupResult?.is_unallocated}
                    <AlertCircle size={24} /><span>Unallocated</span>
                  {:else if lookupResult?.infoblox}
                    <Database size={24} /><span>Infoblox Data</span>
                  {:else}
                    <XCircle size={24} /><span>Not Found</span>
                  {/if}
                </div>
                {#if lookupResult?.lookup_time_ms}
                  <span class="lookup-time"><Zap size={14} />{lookupResult.lookup_time_ms.toFixed(2)}ms</span>
                {/if}
              </div>
  
              {#if ipSearchResults.length > 1}
                <div class="space-y-3">
                  {#each ipSearchResults.filter(r => r.found && r.zone_info) as result}
                    {@const zone = result.zone_info}
                    <div class="zone-card">
                      <div class="flex items-start justify-between mb-3">
                        <div>
                          <h4 class="text-lg font-semibold text-slate-100">{zone?.zone_name}</h4>
                          <p class="text-sm text-slate-400">{zone?.description || 'No description'}</p>
                        </div>
                        <span class="px-3 py-1 rounded-lg text-xs font-medium border {getDatacenterBadgeClass(zone?.datacenter || '')}">
                          {zone?.datacenter}
                        </span>
                      </div>
                      <div class="grid grid-cols-2 md:grid-cols-4 gap-3">
                        <div class="info-cell">
                          <span class="info-label">Network</span>
                          <span class="info-value font-mono">{zone?.network}</span>
                        </div>
                        <div class="info-cell">
                          <span class="info-label">Tier</span>
                          <span class="info-value {getTierColor(zone?.tier)}">{zone?.tier || 'N/A'}</span>
                        </div>
                        <div class="info-cell">
                          <span class="info-label">VLAN</span>
                          <span class="info-value text-cyan-400">{zone?.vlan || 'N/A'}</span>
                        </div>
                        <div class="info-cell">
                          <span class="info-label">Usable Hosts</span>
                          <span class="info-value">{formatNumber(zone?.usable_hosts || 0)}</span>
                        </div>
                      </div>
                      {#if result.infoblox}
                        {@const ib = result.infoblox}
                        <div class="mt-3 p-3 bg-gradient-to-r from-cyan-500/10 to-blue-500/10 border border-cyan-500/30 rounded-lg">
                          <div class="flex items-center gap-2 mb-2">
                            <Database class="w-4 h-4 text-cyan-400" />
                            <span class="text-sm font-medium text-cyan-300">Infoblox</span>
                          </div>
                          {#if ib.comment}
                            <div class="text-cyan-200 text-sm mb-2">{ib.comment}</div>
                          {/if}
                          <div class="flex flex-wrap gap-3 text-xs">
                            <span class="text-slate-400">Network: <span class="text-slate-200 font-mono">{ib.network}</span></span>
                            {#if ib.ipam_utilization}
                              <span class="text-slate-400">Utilization: <span class="text-slate-200">{ib.ipam_utilization}</span></span>
                            {/if}
                            {#if ib.assigned_vlan_name}
                              <span class="text-slate-400">VLAN: <span class="text-slate-200">{ib.assigned_vlan_name}</span></span>
                            {/if}
                          </div>
                        </div>
                      {/if}
                    </div>
                  {/each}
                </div>
              {:else if lookupResult?.found && lookupResult.zone_info}
                {@const zone = lookupResult.zone_info}
                <div class="zone-card-detailed">
                  <div class="flex items-start justify-between mb-4">
                    <div>
                      <h4 class="text-xl font-bold text-slate-100">{zone.zone_name}</h4>
                      <p class="text-slate-400 mt-1">{zone.description || 'No description available'}</p>
                    </div>
                    <div class="flex items-center gap-2">
                      <span class="px-3 py-1.5 rounded-lg text-sm font-medium border {getDatacenterBadgeClass(zone.datacenter)}">
                        {zone.datacenter}
                      </span>
                      <button
                        onclick={() => toggleFavorite(zone.zone_name)}
                        class="p-2 rounded-lg hover:bg-slate-700/50 transition-colors"
                        title={favoriteZones.includes(zone.zone_name) ? 'Remove from favorites' : 'Add to favorites'}
                      >
                        <svg class="w-5 h-5 {favoriteZones.includes(zone.zone_name) ? 'text-amber-400 fill-amber-400' : 'text-slate-400'}" viewBox="0 0 24 24" stroke="currentColor" stroke-width="2" fill="none">
                          <polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2" />
                        </svg>
                      </button>
                    </div>
                  </div>
  
                  <div class="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-4 gap-4 mb-4">
                    <div class="info-cell-lg">
                      <span class="info-label">Network CIDR</span>
                      <div class="flex items-center gap-2">
                        <span class="info-value font-mono text-cyan-300">{zone.network}</span>
                        <button onclick={() => copyToClipboard(zone.network, 'network')} class="copy-btn">
                          {#if copiedField === 'network'}
                            <Check class="w-3.5 h-3.5 text-emerald-400" />
                          {:else}
                            <Copy class="w-3.5 h-3.5" />
                          {/if}
                        </button>
                      </div>
                    </div>
                    <div class="info-cell-lg">
                      <span class="info-label">Tier</span>
                      <span class="px-2.5 py-1 rounded-md text-sm font-medium border {getTierBadgeClass(zone.tier)}">
                        {zone.tier || 'Unassigned'}
                      </span>
                    </div>
                    <div class="info-cell-lg">
                      <span class="info-label">VLAN ID</span>
                      <span class="info-value text-violet-400 font-semibold">{zone.vlan || 'N/A'}</span>
                    </div>
                    <div class="info-cell-lg">
                      <span class="info-label">Usable Hosts</span>
                      <span class="info-value text-emerald-400 font-semibold">{formatNumber(zone.usable_hosts)}</span>
                    </div>
                    <div class="info-cell-lg">
                      <span class="info-label">Prefix Length</span>
                      <span class="info-value">/{zone.cidr_prefix}</span>
                    </div>
                    <div class="info-cell-lg">
                      <span class="info-label">Classification</span>
                      <span class="info-value {getClassificationColor(zone.classification)}">{zone.classification}</span>
                    </div>
                    {#if zone.gateway}
                      <div class="info-cell-lg">
                        <span class="info-label">Gateway</span>
                        <span class="info-value font-mono">{zone.gateway}</span>
                      </div>
                    {/if}
                  </div>
  
                  {#if zone.tags && zone.tags.length > 0}
                    <div class="zone-tags">
                      {#each zone.tags as tag}
                        <span class="tag-chip"><Tag size={12} />{tag}</span>
                      {/each}
                    </div>
                  {/if}

                  {#if lookupResult.infoblox}
                    {@const ib = lookupResult.infoblox}
                    <div class="infoblox-card">
                      <div class="infoblox-header"><Database size={18} /><span>Infoblox Data</span></div>
                      {#if ib.comment}
                        <div class="infoblox-comment">{ib.comment}</div>
                      {/if}
                      <div class="infoblox-grid">
                        <div class="ib-item"><span class="ib-label">Network</span><span class="ib-value mono">{ib.network}</span></div>
                        {#if ib.ipam_utilization}<div class="ib-item"><span class="ib-label">Utilization</span><span class="ib-value">{ib.ipam_utilization}</span></div>{/if}
                        {#if ib.assigned_vlan_name}<div class="ib-item"><span class="ib-label">VLAN</span><span class="ib-value">{ib.assigned_vlan_name}</span></div>{/if}
                        {#if ib.vrf_name}<div class="ib-item"><span class="ib-label">VRF</span><span class="ib-value">{ib.vrf_name}</span></div>{/if}
                      </div>
                    </div>
                  {/if}
  
                  {#if lookupResult.parent_zones && lookupResult.parent_zones.length > 0}
                    <div class="p-3 bg-blue-500/10 border border-blue-500/30 rounded-lg">
                      <div class="flex items-center gap-2 text-blue-300 text-sm">
                        <Info class="w-4 h-4" />
                        <span>Parent zones: {lookupResult.parent_zones.join(', ')}</span>
                      </div>
                    </div>
                  {/if}
                </div>
              {:else}
                <div class="space-y-4">
                  {#if lookupResult?.is_unallocated}
                    <div class="p-6 rounded-xl bg-amber-500/10 border border-amber-500/30">
                      <div class="flex items-start gap-3">
                        <AlertCircle class="w-6 h-6 text-amber-400 flex-shrink-0" />
                        <div>
                          <h4 class="font-semibold text-amber-300">Unallocated RFC1918 Range</h4>
                          <p class="text-amber-200/80 text-sm mt-1">{lookupResult.message}</p>
                        </div>
                      </div>
                    </div>
                  {:else if !lookupResult?.infoblox}
                    <div class="p-6 rounded-xl bg-red-500/10 border border-red-500/30">
                      <div class="flex items-start gap-3">
                        <XCircle class="w-6 h-6 text-red-400 flex-shrink-0" />
                        <div>
                          <h4 class="font-semibold text-red-300">Zone Not Found</h4>
                          <p class="text-red-200/80 text-sm mt-1">{lookupResult?.message || 'The IP address was not found in any defined zone or Infoblox.'}</p>
                        </div>
                      </div>
                    </div>
                  {/if}

                  {#if lookupResult?.infoblox}
                    {@const ib = lookupResult.infoblox}
                    {@const allInfoblox = lookupResult['all_infoblox']}
                    <div class="p-4 bg-gradient-to-r from-cyan-500/10 to-blue-500/10 border border-cyan-500/30 rounded-xl">
                      <div class="flex items-center gap-2 mb-3">
                        <Database class="w-5 h-5 text-cyan-400" />
                        <h5 class="text-lg font-semibold text-cyan-300">Infoblox Network Data</h5>
                        {#if allInfoblox && allInfoblox.length > 1}
                          <span class="text-xs text-slate-400">({allInfoblox.length} networks found)</span>
                        {/if}
                      </div>

                      {#if allInfoblox && allInfoblox.length > 1}
                        <!-- Multiple Infoblox records -->
                        <div class="space-y-3">
                          {#each allInfoblox as ibRecord}
                            <div class="bg-slate-800/50 p-3 rounded-lg border border-slate-700/50">
                              <div class="flex items-center justify-between mb-2">
                                <span class="font-mono text-cyan-200">{ibRecord.network}</span>
                                {#if ibRecord.ipam_utilization}
                                  <span class="text-xs text-slate-400">Utilization: {ibRecord.ipam_utilization}</span>
                                {/if}
                              </div>
                              {#if ibRecord.comment}
                                <div class="text-slate-200 text-sm">{ibRecord.comment}</div>
                              {/if}
                              <div class="flex flex-wrap gap-3 mt-2 text-xs">
                                {#if ibRecord.assigned_vlan_name}
                                  <span class="text-slate-400">VLAN: <span class="text-slate-200">{ibRecord.assigned_vlan_name}</span></span>
                                {/if}
                                {#if ibRecord.vrf_name}
                                  <span class="text-slate-400">VRF: <span class="text-slate-200">{ibRecord.vrf_name}</span></span>
                                {/if}
                              </div>
                            </div>
                          {/each}
                        </div>
                      {:else}
                        <!-- Single Infoblox record -->
                        <div class="space-y-3">
                          {#if ib.comment}
                            <div class="bg-slate-800/50 p-3 rounded-lg border border-slate-700/50">
                              <div class="text-xs text-slate-400 uppercase tracking-wider mb-1">Comment</div>
                              <div class="text-cyan-200 font-medium">{ib.comment}</div>
                            </div>
                          {/if}
                          <div class="grid grid-cols-2 md:grid-cols-3 gap-3">
                            <div>
                              <div class="text-xs text-slate-400 mb-1">Network</div>
                              <div class="text-slate-200 font-mono text-sm">{ib.network}</div>
                            </div>
                            {#if ib.ipam_utilization}
                              <div>
                                <div class="text-xs text-slate-400 mb-1">IPAM Utilization</div>
                                <div class="text-slate-200 text-sm">{ib.ipam_utilization}</div>
                              </div>
                            {/if}
                            {#if ib.assigned_vlan_name}
                              <div>
                                <div class="text-xs text-slate-400 mb-1">VLAN</div>
                                <div class="text-slate-200 text-sm">{ib.assigned_vlan_name}</div>
                              </div>
                            {/if}
                            {#if ib.vrf_name}
                              <div>
                                <div class="text-xs text-slate-400 mb-1">VRF</div>
                                <div class="text-slate-200 text-sm">{ib.vrf_name}</div>
                              </div>
                            {/if}
                          </div>
                        </div>
                      {/if}
                    </div>
                  {/if}
                </div>
              {/if}
            </section>
          {/if}

          <!-- Endpoint Lookup Results -->
          {#if searchMode === 'endpoint' && endpointResult}
            {@const result = endpointResult}
            <div class="glass-card p-6 space-y-4">
              <div class="flex items-center justify-between">
                <h3 class="text-lg font-semibold text-slate-100 flex items-center gap-2">
                  {#if result.found}
                    <CheckCircle class="w-5 h-5 text-emerald-400" />
                    <span>Endpoint Found</span>
                  {:else if result.ip_address}
                    <AlertCircle class="w-5 h-5 text-amber-400" />
                    <span>IP Resolved</span>
                  {:else}
                    <XCircle class="w-5 h-5 text-red-400" />
                    <span>Not Found</span>
                  {/if}
                </h3>
                {#if result.found && result.ip_address && result.zone}
                  <button
                    onclick={copyEndpointToClipboard}
                    class="btn-secondary"
                    title="Copy to clipboard: clientname  IP  ZONE"
                  >
                    <Clipboard class="w-4 h-4" />
                    <span>Copy</span>
                  </button>
                {/if}
              </div>

              <!-- Formatted Output Display -->
              {#if result.formatted}
                <div class="bg-slate-900/70 border border-emerald-500/30 rounded-lg p-4 mb-4">
                  <div class="flex items-center justify-between">
                    <div>
                      <span class="text-xs text-slate-400 block mb-1">Result (hostname  ip  zone)</span>
                      <code class="font-mono text-lg text-emerald-300">{result.formatted}</code>
                    </div>
                    <button
                      onclick={copyEndpointToClipboard}
                      class="btn-secondary"
                      title="Copy to clipboard"
                    >
                      {#if copiedField === 'endpoint'}
                        <Check class="w-4 h-4 text-emerald-400" />
                        <span>Copied!</span>
                      {:else}
                        <Clipboard class="w-4 h-4" />
                        <span>Copy</span>
                      {/if}
                    </button>
                  </div>
                </div>
              {/if}

              <div class="zone-card-detailed">
                <div class="grid grid-cols-1 md:grid-cols-2 gap-4 mb-4">
                  <div class="info-cell-lg">
                    <span class="info-label">Hostname</span>
                    <span class="info-value font-semibold text-cyan-300">{result.hostname}</span>
                  </div>
                  <div class="info-cell-lg">
                    <span class="info-label">IP Address</span>
                    {#if result.ip_address}
                      <div class="flex items-center gap-2">
                        <span class="info-value font-mono text-emerald-300">{result.ip_address}</span>
                        <button onclick={() => copyToClipboard(result.ip_address || '', 'endpoint-ip')} class="copy-btn">
                          {#if copiedField === 'endpoint-ip'}
                            <Check class="w-3.5 h-3.5 text-emerald-400" />
                          {:else}
                            <Copy class="w-3.5 h-3.5" />
                          {/if}
                        </button>
                      </div>
                    {:else}
                      <span class="info-value text-slate-500">Not resolved</span>
                    {/if}
                  </div>
                  <div class="info-cell-lg">
                    <span class="info-label">Zone</span>
                    {#if endpointResult.zone}
                      <span class="info-value font-semibold text-violet-300">{endpointResult.zone}</span>
                    {:else}
                      <span class="info-value text-slate-500">Not found</span>
                    {/if}
                  </div>
                  <div class="info-cell-lg">
                    <span class="info-label">Source</span>
                    <span class="px-2.5 py-1 rounded-md text-sm font-medium border {
                      result.source === 'Dns'
                        ? 'bg-blue-500/20 border-blue-500/30 text-blue-300'
                        : result.source === 'Panorama'
                        ? 'bg-purple-500/20 border-purple-500/30 text-purple-300'
                        : result.source === 'Direct'
                        ? 'bg-emerald-500/20 border-emerald-500/30 text-emerald-300'
                        : 'bg-slate-500/20 border-slate-500/30 text-slate-400'
                    }">
                      {result.source === 'Dns' ? 'DNS' : result.source === 'Panorama' ? 'Panorama' : result.source === 'Direct' ? 'Direct IP' : 'Not Resolved'}
                    </span>
                  </div>
                </div>

                <!-- Status Message -->
                {#if result.message}
                  <div class="mt-3 p-3 rounded-lg {result.found ? 'bg-emerald-500/10 border border-emerald-500/20' : 'bg-amber-500/10 border border-amber-500/20'}">
                    <p class="text-sm {result.found ? 'text-emerald-300' : 'text-amber-300'}">{result.message}</p>
                    {#if !result.found && !result.panorama_available}
                      <p class="text-xs text-slate-400 mt-1">Configure PA-GEN connection to enable Panorama address object lookup as fallback.</p>
                    {/if}
                  </div>
                {/if}

                <!-- Lookup Time -->
                {#if result.lookup_time_ms}
                  <div class="mt-2 text-xs text-slate-500">
                    Lookup completed in {result.lookup_time_ms}ms
                  </div>
                {/if}

                {#if result.zone_info}
                  {@const z = result.zone_info}
                  <div class="mt-4 pt-4 border-t border-slate-700">
                    <h4 class="text-sm font-semibold text-slate-300 mb-3">Zone Details</h4>
                    <div class="grid grid-cols-2 md:grid-cols-3 gap-3">
                      <div class="info-cell">
                        <span class="info-label">Datacenter</span>
                        <span class="info-value">{z.datacenter}</span>
                      </div>
                      <div class="info-cell">
                        <span class="info-label">Tier</span>
                        <span class="info-value {getTierColor(z.tier)}">{z.tier || 'N/A'}</span>
                      </div>
                      <div class="info-cell">
                        <span class="info-label">Network</span>
                        <span class="info-value font-mono text-sm">{z.network}</span>
                      </div>
                    </div>
                  </div>
                {/if}

                {#if result.infoblox}
                  {@const ib = result.infoblox}
                  {@const allInfoblox = result['all_infoblox']}
                  <div class="mt-4 pt-4 border-t border-slate-700">
                    <div class="flex items-center gap-2 mb-3">
                      <Database class="w-4 h-4 text-cyan-400" />
                      <h4 class="text-sm font-semibold text-cyan-300">Infoblox Data</h4>
                      {#if allInfoblox && allInfoblox.length > 1}
                        <span class="text-xs text-slate-400">({allInfoblox.length} networks)</span>
                      {/if}
                    </div>

                    {#if allInfoblox && allInfoblox.length > 1}
                      <!-- Multiple Infoblox records -->
                      <div class="space-y-3">
                        {#each allInfoblox as ibRecord}
                          <div class="bg-slate-800/50 p-3 rounded-lg border border-slate-700/50">
                            <div class="flex items-center justify-between mb-2">
                              <span class="font-mono text-cyan-200">{ibRecord.network}</span>
                              {#if ibRecord.ipam_utilization}
                                <span class="text-xs text-slate-400">Utilization: {ibRecord.ipam_utilization}</span>
                              {/if}
                            </div>
                            {#if ibRecord.comment}
                              <div class="text-slate-200 text-sm">{ibRecord.comment}</div>
                            {/if}
                            <div class="flex flex-wrap gap-3 mt-2 text-xs">
                              {#if ibRecord.assigned_vlan_name}
                                <span class="text-slate-400">VLAN: <span class="text-slate-200">{ibRecord.assigned_vlan_name}</span></span>
                              {/if}
                              {#if ibRecord.vrf_name}
                                <span class="text-slate-400">VRF: <span class="text-slate-200">{ibRecord.vrf_name}</span></span>
                              {/if}
                            </div>
                          </div>
                        {/each}
                      </div>
                    {:else}
                      <!-- Single Infoblox record -->
                      <div class="space-y-3">
                        {#if ib.comment}
                          <div class="bg-slate-800/50 p-3 rounded-lg border border-slate-700/50">
                            <div class="text-xs text-slate-400 uppercase tracking-wider mb-1">Comment</div>
                            <div class="text-cyan-200 font-medium">{ib.comment}</div>
                          </div>
                        {/if}
                        <div class="grid grid-cols-2 md:grid-cols-3 gap-3">
                          {#if ib.network}
                            <div class="info-cell">
                              <span class="info-label">Network</span>
                              <span class="info-value font-mono text-sm">{ib.network}</span>
                            </div>
                          {/if}
                          {#if ib.ipam_utilization}
                            <div class="info-cell">
                              <span class="info-label">IPAM Utilization</span>
                              <span class="info-value text-sm">{ib.ipam_utilization}</span>
                            </div>
                          {/if}
                          {#if ib.assigned_vlan_name}
                            <div class="info-cell">
                              <span class="info-label">VLAN</span>
                              <span class="info-value text-sm">{ib.assigned_vlan_name}</span>
                            </div>
                          {/if}
                          {#if ib.vrf_name}
                            <div class="info-cell">
                              <span class="info-label">VRF</span>
                              <span class="info-value text-sm">{ib.vrf_name}</span>
                            </div>
                          {/if}
                        </div>
                      </div>
                    {/if}
                  </div>
                {/if}

                {#if result.message}
                  <div class="mt-4 p-3 bg-amber-500/10 border border-amber-500/30 rounded-lg">
                    <p class="text-sm text-amber-300">{result.message}</p>
                  </div>
                {/if}
              </div>
            </div>
          {/if}

          <!-- Zone Search Results -->
          {#if searchMode === 'zone' && searchResults.length > 0}
            <div class="glass-card p-6 space-y-4">
              <div class="flex items-center justify-between">
                <h3 class="text-lg font-semibold text-slate-100 flex items-center gap-2">
                  <MapPin class="w-5 h-5 text-cyan-400" />
                  <span>Search Results</span>
                  <span class="text-sm font-normal text-slate-400">({searchResults.length} zones)</span>
                </h3>
              </div>
              <div class="space-y-3">
                {#each searchResults as { zone, relevance_score, match_fields }}
                  {@const z = zone}
                  <div class="zone-card">
                    <div class="flex items-start justify-between mb-3">
                      <div>
                        <h4 class="text-lg font-semibold text-slate-100">{z.zone_name}</h4>
                        <p class="text-sm text-slate-400">{z.description || 'No description'}</p>
                      </div>
                      <div class="flex items-center gap-2">
                        <span class="text-xs text-slate-500">Score: {relevance_score.toFixed(0)}</span>
                        <span class="px-3 py-1 rounded-lg text-xs font-medium border {getDatacenterBadgeClass(z.datacenter)}">
                          {z.datacenter}
                        </span>
                      </div>
                    </div>
                    <div class="grid grid-cols-2 md:grid-cols-4 gap-3">
                      <div class="info-cell">
                        <span class="info-label">Network</span>
                        <span class="info-value font-mono">{z.network}</span>
                      </div>
                      <div class="info-cell">
                        <span class="info-label">Tier</span>
                        <span class="info-value {getTierColor(z.tier)}">{z.tier || 'N/A'}</span>
                      </div>
                      <div class="info-cell">
                        <span class="info-label">VLAN</span>
                        <span class="info-value text-cyan-400">{z.vlan || 'N/A'}</span>
                      </div>
                      <div class="info-cell">
                        <span class="info-label">Usable Hosts</span>
                        <span class="info-value">{formatNumber(z.usable_hosts)}</span>
                      </div>
                    </div>
                  </div>
                {/each}
              </div>
            </div>
          {/if}
        </div>
    {/if}

    <!-- BULK LOOKUP TAB -->
    {#if activeTab === 'bulk'}
      <div class="tab-content">
        <section class="glass-panel search-panel racing-border">
          <div class="panel-header">
            <h2 class="panel-title"><Layers size={22} />Bulk IP Lookup</h2>
            <p class="panel-subtitle">Process multiple IPs (max 500)</p>
          </div>
          <div class="bulk-input-wrapper">
            <textarea
              bind:value={bulkIpInput}
              placeholder="Enter IPs (one per line or comma separated)"
              class="neon-textarea"
              rows="8"
              disabled={bulkLoading}
            ></textarea>
            <div class="bulk-actions">
              <button
                class="action-btn primary"
                onclick={performBulkLookup}
                disabled={bulkLoading || !bulkIpInput.trim()}
              >
                {#if bulkLoading}
                  <Loader2 size={18} class="spin" /><span>Processing...</span>
                {:else}
                  <Zap size={18} /><span>Run Bulk Lookup</span>
                {/if}
              </button>
              {#if bulkResults.length > 0}
                <div class="export-buttons">
                  <button class="action-btn secondary" onclick={() => exportResults('csv')}><Download size={16} />CSV</button>
                  <button class="action-btn secondary" onclick={() => exportResults('json')}><FileJson size={16} />JSON</button>
                </div>
              {/if}
            </div>
          </div>
          <div class="racing-light-bottom"></div>
        </section>
  
        {#if bulkSummary}
          <section class="glass-panel summary-panel">
            <h3 class="section-title"><BarChart3 size={18} />Summary</h3>
            <div class="summary-grid">
              <div class="summary-stat">
                <span class="stat-value">{bulkSummary.total_ips}</span>
                <span class="stat-label">Total</span>
              </div>
              <div class="summary-stat success">
                <span class="stat-value">{bulkSummary.found}</span>
                <span class="stat-label">Found</span>
              </div>
              <div class="summary-stat error">
                <span class="stat-value">{bulkSummary.not_found}</span>
                <span class="stat-label">Not Found</span>
              </div>
              <div class="summary-stat warning">
                <span class="stat-value">{bulkSummary.unallocated}</span>
                <span class="stat-label">Unallocated</span>
              </div>
              <div class="summary-stat">
                <span class="stat-value">{bulkSummary.unique_zones}</span>
                <span class="stat-label">Unique Zones</span>
              </div>
            </div>
  
            <!-- Distribution Charts -->
            {#if Object.keys(bulkSummary.by_datacenter).length > 0}
              <div class="grid grid-cols-1 md:grid-cols-2 gap-6">
                <div>
                  <h4 class="text-sm font-semibold text-slate-300 mb-3">By Datacenter</h4>
                  <div class="space-y-2">
                    {#each Object.entries(bulkSummary.by_datacenter) as [dc, count]}
                      <div class="flex items-center gap-3">
                        <span class="w-16 text-sm text-slate-400">{dc}</span>
                        <div class="flex-1 h-6 bg-slate-800 rounded-full overflow-hidden">
                          <div 
                            class="h-full bg-gradient-to-r {getDatacenterColor(dc)} rounded-full transition-all"
                            style="width: {(count / bulkSummary.found) * 100}%"
                          ></div>
                        </div>
                        <span class="w-12 text-right text-sm text-slate-300">{count}</span>
                      </div>
                    {/each}
                  </div>
                </div>
                <div>
                  <h4 class="text-sm font-semibold text-slate-300 mb-3">By Tier</h4>
                  <div class="space-y-2">
                    {#each Object.entries(bulkSummary.by_tier).slice(0, 6) as [tier, count]}
                      <div class="flex items-center gap-3">
                        <span class="w-24 text-sm {getTierColor(tier)} truncate">{tier}</span>
                        <div class="flex-1 h-6 bg-slate-800 rounded-full overflow-hidden">
                          <div 
                            class="h-full bg-gradient-to-r from-cyan-500 to-blue-500 rounded-full transition-all"
                            style="width: {(count / bulkSummary.found) * 100}%"
                          ></div>
                        </div>
                        <span class="w-12 text-right text-sm text-slate-300">{count}</span>
                      </div>
                    {/each}
                  </div>
                </div>
              </div>
            {/if}
          </section>
        {/if}

        {#if bulkResults.length > 0}
          <section class="glass-panel results-panel">
            <h3 class="section-title"><Table2 size={18} />Results ({bulkResults.length})</h3>
            <div class="results-table-wrapper">
              <table class="results-table">
                <thead>
                  <tr class="border-b border-slate-700">
                    <th class="text-left py-3 px-4 text-xs uppercase tracking-wider text-slate-400">IP Address</th>
                    <th class="text-left py-3 px-4 text-xs uppercase tracking-wider text-slate-400">Status</th>
                    <th class="text-left py-3 px-4 text-xs uppercase tracking-wider text-slate-400">Zone</th>
                    <th class="text-left py-3 px-4 text-xs uppercase tracking-wider text-slate-400">Datacenter</th>
                    <th class="text-left py-3 px-4 text-xs uppercase tracking-wider text-slate-400">Tier</th>
                    <th class="text-left py-3 px-4 text-xs uppercase tracking-wider text-slate-400">Network</th>
                  </tr>
                </thead>
                <tbody class="divide-y divide-slate-700/50">
                  {#each bulkResults as result}
                    <tr class="hover:bg-slate-800/30 transition-colors">
                      <td class="py-3 px-4 font-mono text-sm text-slate-300">{result.ip_address}</td>
                      <td class="py-3 px-4">
                        {#if result.found}
                          <span class="inline-flex items-center gap-1 text-xs px-2 py-1 rounded-full bg-emerald-500/20 text-emerald-300">
                            <CheckCircle class="w-3 h-3" /> Found
                          </span>
                        {:else if result.is_unallocated}
                          <span class="inline-flex items-center gap-1 text-xs px-2 py-1 rounded-full bg-amber-500/20 text-amber-300">
                            <AlertCircle class="w-3 h-3" /> Unallocated
                          </span>
                        {:else}
                          <span class="inline-flex items-center gap-1 text-xs px-2 py-1 rounded-full bg-red-500/20 text-red-300">
                            <XCircle class="w-3 h-3" /> Not Found
                          </span>
                        {/if}
                      </td>
                      <td class="py-3 px-4 text-sm text-slate-300">{result.zone_info?.zone_name || '-'}</td>
                      <td class="py-3 px-4">
                        {#if result.zone_info?.datacenter}
                          <span class="px-2 py-0.5 rounded text-xs border {getDatacenterBadgeClass(result.zone_info.datacenter)}">
                            {result.zone_info.datacenter}
                          </span>
                        {:else}
                          <span class="text-slate-500">-</span>
                        {/if}
                      </td>
                      <td class="py-3 px-4 text-sm {getTierColor(result.zone_info?.tier)}">{result.zone_info?.tier || '-'}</td>
                      <td class="py-3 px-4 font-mono text-sm text-slate-400">{result.zone_info?.network || '-'}</td>
                    </tr>
                  {/each}
                </tbody>
              </table>
            </div>
          </section>
        {/if}
      </div>
    {/if}

    <!-- ZONE BROWSER TAB -->
    {#if activeTab === 'browse'}
      <div class="tab-content">
        <!-- Filter Bar -->
        <section class="glass-panel toolbar-panel">
          <div class="flex items-center justify-between flex-wrap gap-4">
            <div class="flex items-center gap-3 flex-1">
              <div class="relative flex-1 max-w-md">
                <Search class="absolute left-3 top-1/2 -translate-y-1/2 w-4 h-4 text-slate-400" />
                <input
                  type="text"
                  bind:value={searchTerm}
                  placeholder="Search zones..."
                  class="w-full pl-10 pr-4 py-2 bg-slate-800/50 border border-slate-700 rounded-lg text-slate-200 placeholder-slate-500 focus:outline-none focus:border-cyan-500/50"
                />
              </div>
              <button
                onclick={() => filterOpen = !filterOpen}
                class="btn-secondary relative"
              >
                <Filter class="w-4 h-4" />
                <span>Filters</span>
                {#if activeFilterCount > 0}
                  <span class="absolute -top-1 -right-1 w-5 h-5 rounded-full bg-cyan-500 text-xs flex items-center justify-center text-white">
                    {activeFilterCount}
                  </span>
                {/if}
              </button>
              {#if activeFilterCount > 0}
                <button onclick={clearFilters} class="text-sm text-slate-400 hover:text-cyan-400">
                  Clear all
                </button>
              {/if}
            </div>
  
            <div class="flex items-center gap-3">
              <div class="flex items-center bg-slate-800/50 rounded-lg p-1 border border-slate-700">
                <button
                  onclick={() => viewMode = 'grid'}
                  class="p-2 rounded-md transition-colors {viewMode === 'grid' ? 'bg-cyan-500/20 text-cyan-400' : 'text-slate-400 hover:text-slate-300'}"
                >
                  <Grid3X3 class="w-4 h-4" />
                </button>
                <button
                  onclick={() => viewMode = 'list'}
                  class="p-2 rounded-md transition-colors {viewMode === 'list' ? 'bg-cyan-500/20 text-cyan-400' : 'text-slate-400 hover:text-slate-300'}"
                >
                  <List class="w-4 h-4" />
                </button>
              </div>
              <button onclick={() => exportResults('csv')} class="btn-mini">
                <Download class="w-4 h-4" />
                Export
              </button>
            </div>
          </div>
  
          <!-- Expanded Filters -->
          {#if filterOpen}
            <div class="mt-4 pt-4 border-t border-slate-700 grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
              <!-- Datacenter Filter -->
              <div>
                <div class="text-xs text-slate-400 uppercase tracking-wider mb-2 block" role="group" aria-label="Datacenter">Datacenter</div>
                <div class="flex flex-wrap gap-2">
                  {#each uniqueDatacenters as dc}
                    <button
                      onclick={() => {
                        if (selectedDatacenters.has(dc)) {
                          selectedDatacenters.delete(dc);
                        } else {
                          selectedDatacenters.add(dc);
                        }
                        selectedDatacenters = selectedDatacenters;
                      }}
                      class="px-3 py-1.5 rounded-lg text-xs font-medium border transition-colors {
                        selectedDatacenters.has(dc)
                          ? getDatacenterBadgeClass(dc)
                          : 'border-slate-600 text-slate-400 hover:border-slate-500'
                      }"
                    >
                      {dc}
                    </button>
                  {/each}
                </div>
              </div>
  
              <!-- Tier Filter -->
              <div>
                <div class="text-xs text-slate-400 uppercase tracking-wider mb-2 block" role="group" aria-label="Tier">Tier</div>
                <div class="flex flex-wrap gap-2 max-h-32 overflow-y-auto">
                  {#each uniqueTiers as tier}
                    <button
                      onclick={() => {
                        if (selectedTiers.has(tier)) {
                          selectedTiers.delete(tier);
                        } else {
                          selectedTiers.add(tier);
                        }
                        selectedTiers = selectedTiers;
                      }}
                      class="px-3 py-1.5 rounded-lg text-xs font-medium border transition-colors {
                        selectedTiers.has(tier)
                          ? getTierBadgeClass(tier)
                          : 'border-slate-600 text-slate-400 hover:border-slate-500'
                      }"
                    >
                      {tier}
                    </button>
                  {/each}
                </div>
              </div>
  
              <!-- VLAN Range -->
              <div>
                <div class="text-xs text-slate-400 uppercase tracking-wider mb-2 block" role="group" aria-label="VLAN Range">VLAN Range</div>
                <div class="flex items-center gap-2">
                  <input
                    type="number"
                    bind:value={vlanMin}
                    placeholder="Min"
                    class="w-20 px-3 py-1.5 bg-slate-800/50 border border-slate-700 rounded-lg text-sm text-slate-300"
                    aria-label="VLAN Min"
                  />
                  <span class="text-slate-500">-</span>
                  <input
                    type="number"
                    bind:value={vlanMax}
                    placeholder="Max"
                    class="w-20 px-3 py-1.5 bg-slate-800/50 border border-slate-700 rounded-lg text-sm text-slate-300"
                    aria-label="VLAN Max"
                  />
                </div>
              </div>
  
              <!-- Network Prefix -->
              <div>
                <label for="network-prefix-input" class="text-xs text-slate-400 uppercase tracking-wider mb-2 block">Network Prefix</label>
                <input
                  id="network-prefix-input"
                  type="text"
                  bind:value={networkPrefix}
                  placeholder="e.g., 10.212."
                  class="w-full px-3 py-1.5 bg-slate-800/50 border border-slate-700 rounded-lg text-sm text-slate-300"
                />
              </div>
            </div>
          {/if}
        </section>

        <!-- Results Count -->
        <div class="flex items-center justify-between">
          <p class="text-sm text-slate-400">
            Showing <span class="text-slate-200 font-medium">{filteredZones.length}</span> of {allZones.length} zones
          </p>
          <div class="flex items-center gap-2 text-sm text-slate-400">
            Sort by:
            <select
              bind:value={sortField}
              onchange={() => applyFilters()}
              class="bg-slate-800/50 border border-slate-700 rounded-lg px-3 py-1.5 text-slate-300"
            >
              <option value="zone_name">Name</option>
              <option value="datacenter">Datacenter</option>
              <option value="tier">Tier</option>
              <option value="network">Network</option>
              <option value="vlan">VLAN</option>
              <option value="usable_hosts">Size</option>
            </select>
            <button
              onclick={() => { sortDirection = sortDirection === 'asc' ? 'desc' : 'asc'; applyFilters(); }}
              class="p-1.5 rounded hover:bg-slate-700/50"
            >
              <ArrowUpDown class="w-4 h-4 {sortDirection === 'desc' ? 'rotate-180' : ''}" />
            </button>
          </div>
        </div>
  
        <!-- Zone Grid/List -->
        {#if viewMode === 'grid'}
          <div class="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
            {#each filteredZones as zone (zone.zone_name + zone.network)}
              <div class="zone-card group">
                <div class="flex items-start justify-between mb-3">
                  <div class="flex-1 min-w-0">
                    <h4 class="font-semibold text-slate-100 truncate">{zone.zone_name}</h4>
                    <p class="text-xs text-slate-400 truncate">{zone.description || 'No description'}</p>
                  </div>
                  <span class="flex-shrink-0 ml-2 px-2 py-0.5 rounded text-xs border {getDatacenterBadgeClass(zone.datacenter)}">
                    {zone.datacenter}
                  </span>
                </div>
                <div class="space-y-2">
                  <div class="flex items-center justify-between text-sm">
                    <span class="text-slate-400">Network</span>
                    <span class="font-mono text-cyan-300">{zone.network}</span>
                  </div>
                  <div class="flex items-center justify-between text-sm">
                    <span class="text-slate-400">Tier</span>
                    <span class="{getTierColor(zone.tier)}">{zone.tier || 'N/A'}</span>
                  </div>
                  <div class="flex items-center justify-between text-sm">
                    <span class="text-slate-400">VLAN</span>
                    <span class="text-violet-400">{zone.vlan || 'N/A'}</span>
                  </div>
                  <div class="flex items-center justify-between text-sm">
                    <span class="text-slate-400">Hosts</span>
                    <span class="text-emerald-400">{formatNumber(zone.usable_hosts)}</span>
                  </div>
                </div>
                {#if zone.tags && zone.tags.length > 0}
                  <div class="mt-3 pt-3 border-t border-slate-700/50 flex flex-wrap gap-1">
                    {#each zone.tags.slice(0, 3) as tag}
                      <span class="px-1.5 py-0.5 rounded text-xs bg-slate-700/50 text-slate-400">{tag}</span>
                    {/each}
                    {#if zone.tags.length > 3}
                      <span class="px-1.5 py-0.5 rounded text-xs bg-slate-700/50 text-slate-400">+{zone.tags.length - 3}</span>
                    {/if}
                  </div>
                {/if}
              </div>
            {/each}
          </div>
        {:else}
          <div class="glass-card overflow-hidden">
            <table class="w-full">
              <thead>
                <tr class="bg-slate-800/50">
                  <th class="text-left py-3 px-4 text-xs uppercase tracking-wider text-slate-400 cursor-pointer hover:text-cyan-400" onclick={() => toggleSort('zone_name')}>
                    <div class="flex items-center gap-1">Zone Name {#if sortField === 'zone_name'}<ArrowUpDown class="w-3 h-3" />{/if}</div>
                  </th>
                  <th class="text-left py-3 px-4 text-xs uppercase tracking-wider text-slate-400 cursor-pointer hover:text-cyan-400" onclick={() => toggleSort('datacenter')}>
                    <div class="flex items-center gap-1">DC {#if sortField === 'datacenter'}<ArrowUpDown class="w-3 h-3" />{/if}</div>
                  </th>
                  <th class="text-left py-3 px-4 text-xs uppercase tracking-wider text-slate-400 cursor-pointer hover:text-cyan-400" onclick={() => toggleSort('tier')}>
                    <div class="flex items-center gap-1">Tier {#if sortField === 'tier'}<ArrowUpDown class="w-3 h-3" />{/if}</div>
                  </th>
                  <th class="text-left py-3 px-4 text-xs uppercase tracking-wider text-slate-400 cursor-pointer hover:text-cyan-400" onclick={() => toggleSort('network')}>
                    <div class="flex items-center gap-1">Network {#if sortField === 'network'}<ArrowUpDown class="w-3 h-3" />{/if}</div>
                  </th>
                  <th class="text-left py-3 px-4 text-xs uppercase tracking-wider text-slate-400 cursor-pointer hover:text-cyan-400" onclick={() => toggleSort('vlan')}>
                    <div class="flex items-center gap-1">VLAN {#if sortField === 'vlan'}<ArrowUpDown class="w-3 h-3" />{/if}</div>
                  </th>
                  <th class="text-left py-3 px-4 text-xs uppercase tracking-wider text-slate-400 cursor-pointer hover:text-cyan-400" onclick={() => toggleSort('usable_hosts')}>
                    <div class="flex items-center gap-1">Hosts {#if sortField === 'usable_hosts'}<ArrowUpDown class="w-3 h-3" />{/if}</div>
                  </th>
                </tr>
              </thead>
              <tbody class="divide-y divide-slate-700/50">
                {#each filteredZones as zone (zone.zone_name + zone.network)}
                  <tr class="hover:bg-slate-800/30 transition-colors">
                    <td class="py-3 px-4">
                      <div class="font-medium text-slate-200">{zone.zone_name}</div>
                      <div class="text-xs text-slate-500 truncate max-w-xs">{zone.description || ''}</div>
                    </td>
                    <td class="py-3 px-4">
                      <span class="px-2 py-0.5 rounded text-xs border {getDatacenterBadgeClass(zone.datacenter)}">
                        {zone.datacenter}
                      </span>
                    </td>
                    <td class="py-3 px-4 text-sm {getTierColor(zone.tier)}">{zone.tier || '-'}</td>
                    <td class="py-3 px-4 font-mono text-sm text-cyan-300">{zone.network}</td>
                    <td class="py-3 px-4 text-sm text-violet-400">{zone.vlan || '-'}</td>
                    <td class="py-3 px-4 text-sm text-emerald-400">{formatNumber(zone.usable_hosts)}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
        {/if}
      </div>
    {/if}

  
    <!-- ========================================================================
         ANALYTICS TAB
         ======================================================================== -->
    {#if activeTab === 'stats'}
      <div class="space-y-6">
        <!-- Overview Stats -->
        <div class="grid grid-cols-2 md:grid-cols-4 gap-4">
          <div class="stat-card-lg bg-gradient-to-br from-cyan-500/10 to-blue-500/10 border-cyan-500/20">
            <Database class="w-8 h-8 text-cyan-400 mb-2" />
            <div class="stat-value-lg">{allZones.length}</div>
            <div class="stat-label">Total Zones</div>
          </div>
          <div class="stat-card-lg bg-gradient-to-br from-violet-500/10 to-purple-500/10 border-violet-500/20">
            <Building2 class="w-8 h-8 text-violet-400 mb-2" />
            <div class="stat-value-lg">{uniqueDatacenters.length}</div>
            <div class="stat-label">Datacenters</div>
          </div>
          <div class="stat-card-lg bg-gradient-to-br from-emerald-500/10 to-green-500/10 border-emerald-500/20">
            <Network class="w-8 h-8 text-emerald-400 mb-2" />
            <div class="stat-value-lg">{statistics ? formatNumber(statistics.total_usable_ips) : '-'}</div>
            <div class="stat-label">Total Usable IPs</div>
          </div>
          <div class="stat-card-lg bg-gradient-to-br from-amber-500/10 to-orange-500/10 border-amber-500/20">
            <Layers class="w-8 h-8 text-amber-400 mb-2" />
            <div class="stat-value-lg">{uniqueTiers.length}</div>
            <div class="stat-label">Network Tiers</div>
          </div>
        </div>
  
        <!-- Datacenter Distribution -->
        <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
          <div class="glass-card p-6">
            <h3 class="text-lg font-semibold text-slate-100 mb-4 flex items-center gap-2">
              <Building2 class="w-5 h-5 text-cyan-400" />
              Zones by Datacenter
            </h3>
            <div class="space-y-4">
              {#each uniqueDatacenters as dc}
                {@const dcZones = allZones.filter(z => z.datacenter === dc)}
                {@const dcIps = dcZones.reduce((sum, z) => sum + z.usable_hosts, 0)}
                <div class="p-4 rounded-xl bg-gradient-to-r {dc === 'ADC' ? 'from-blue-500/10 to-cyan-500/10 border-blue-500/20' : 'from-violet-500/10 to-purple-500/10 border-violet-500/20'} border">
                  <div class="flex items-center justify-between mb-2">
                    <span class="font-semibold {dc === 'ADC' ? 'text-blue-300' : 'text-violet-300'}">{dc}</span>
                    <span class="text-sm text-slate-400">{dcZones.length} zones</span>
                  </div>
                  <div class="h-3 bg-slate-800 rounded-full overflow-hidden">
                    <div 
                      class="h-full bg-gradient-to-r {getDatacenterColor(dc)} rounded-full"
                      style="width: {(dcZones.length / allZones.length) * 100}%"
                    ></div>
                  </div>
                  <div class="mt-2 text-xs text-slate-400">
                    {formatNumber(dcIps)} usable IPs
                  </div>
                </div>
              {/each}
            </div>
          </div>
  
          <div class="glass-card p-6">
            <h3 class="text-lg font-semibold text-slate-100 mb-4 flex items-center gap-2">
              <Layers class="w-5 h-5 text-violet-400" />
              Zones by Tier
            </h3>
            <div class="space-y-3 max-h-80 overflow-y-auto custom-scrollbar">
              {#each uniqueTiers as tier}
                {@const tierZones = allZones.filter(z => z.tier === tier)}
                <div class="flex items-center gap-3">
                  <span class="w-32 text-sm {getTierColor(tier)} truncate">{tier}</span>
                  <div class="flex-1 h-6 bg-slate-800 rounded-full overflow-hidden">
                    <div 
                      class="h-full bg-gradient-to-r from-cyan-500 to-blue-500 rounded-full"
                      style="width: {(tierZones.length / allZones.length) * 100}%"
                    ></div>
                  </div>
                  <span class="w-12 text-right text-sm text-slate-300">{tierZones.length}</span>
                </div>
              {/each}
            </div>
          </div>
        </div>
  
        <!-- Classification Distribution -->
        <div class="glass-card p-6">
          <h3 class="text-lg font-semibold text-slate-100 mb-4 flex items-center gap-2">
            <Shield class="w-5 h-5 text-emerald-400" />
            Zone Classifications
          </h3>
          <div class="grid grid-cols-2 md:grid-cols-4 lg:grid-cols-6 gap-4">
            {#each uniqueClassifications as classification}
              {@const classZones = allZones.filter(z => z.classification === classification)}
              {@const IconComponent = getClassificationIcon(classification)}
              <div class="p-4 rounded-xl bg-slate-800/50 border border-slate-700/50 text-center">
                <svelte:component this={IconComponent} class="w-6 h-6 mx-auto mb-2 {getClassificationColor(classification)}" />
                <div class="text-2xl font-bold text-slate-100">{classZones.length}</div>
                <div class="text-xs text-slate-400">{classification}</div>
              </div>
            {/each}
          </div>
        </div>
  
        <!-- Network Size Distribution -->
        {#if statistics?.network_size_distribution}
          <div class="glass-card p-6">
            <h3 class="text-lg font-semibold text-slate-100 mb-4 flex items-center gap-2">
              <Gauge class="w-5 h-5 text-amber-400" />
              Network Size Distribution (by CIDR prefix)
            </h3>
            <div class="grid grid-cols-4 md:grid-cols-8 gap-3">
              {#each [...statistics.network_size_distribution].sort((a, b) => a.prefix_length - b.prefix_length) as group}
                <div class="text-center p-3 rounded-lg bg-slate-800/50 border border-slate-700/50">
                  <div class="text-lg font-bold text-cyan-400">/{group.prefix_length}</div>
                  <div class="text-sm text-slate-300">{group.count}</div>
                  <div class="text-xs text-slate-500">{group.percentage.toFixed(1)}%</div>
                </div>
              {/each}
            </div>
          </div>
        {/if}
  
        <!-- VLAN Analysis -->
        {#if statistics?.vlan_range}
          <div class="glass-card p-6">
            <h3 class="text-lg font-semibold text-slate-100 mb-4 flex items-center gap-2">
              <Hash class="w-5 h-5 text-violet-400" />
              VLAN Analysis
            </h3>
            <div class="grid grid-cols-2 md:grid-cols-4 gap-4 mb-4">
              <div class="info-cell-lg">
                <span class="info-label">Min VLAN</span>
                <span class="info-value text-cyan-400">{statistics.vlan_range.min}</span>
              </div>
              <div class="info-cell-lg">
                <span class="info-label">Max VLAN</span>
                <span class="info-value text-cyan-400">{statistics.vlan_range.max}</span>
              </div>
              <div class="info-cell-lg">
                <span class="info-label">Total VLANs</span>
                <span class="info-value text-emerald-400">{statistics.vlan_range.count}</span>
              </div>
              <div class="info-cell-lg">
                <span class="info-label">Gaps Found</span>
                <span class="info-value text-amber-400">{statistics.vlan_range.gaps.length}</span>
              </div>
            </div>
            {#if statistics.vlan_range.gaps.length > 0}
              <div class="p-3 bg-amber-500/10 border border-amber-500/30 rounded-lg">
                <div class="text-sm text-amber-300 flex items-center gap-2">
                  <AlertCircle class="w-4 h-4" />
                  VLAN gaps detected: {statistics.vlan_range.gaps.map(g => `${g[0]}-${g[1]}`).slice(0, 5).join(', ')}
                  {#if statistics.vlan_range.gaps.length > 5}
                    <span>and {statistics.vlan_range.gaps.length - 5} more</span>
                  {/if}
                </div>
              </div>
            {/if}
          </div>
        {/if}
      </div>
    {/if}
  
    <!-- ========================================================================
         SUBNET CALCULATOR TAB
         ======================================================================== -->
    {#if activeTab === 'calculator'}
      <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
        <div class="glass-card p-6">
          <h3 class="text-lg font-semibold text-slate-100 mb-4 flex items-center gap-2">
            <Calculator class="w-5 h-5 text-cyan-400" />
            Subnet Calculator
          </h3>
          
          <div class="space-y-4">
            <div>
              <label for="cidr-input" class="text-sm text-slate-400 mb-2 block">Enter CIDR Notation</label>
              <div class="relative">
                <input
                  id="cidr-input"
                  type="text"
                  bind:value={cidrInput}
                  placeholder="e.g., 10.0.0.0/24"
                  onkeypress={(e) => handleKeyPress(e, calculateSubnet)}
                  class="neon-input font-mono pr-24"
                  disabled={loading}
                />
                <button
                  onclick={calculateSubnet}
                  disabled={loading || !cidrInput.trim()}
                  class="absolute right-2 top-1/2 -translate-y-1/2 btn-primary px-4 py-1.5 text-sm"
                >
                  {#if loading}
                    <Loader2 class="w-4 h-4 animate-spin" />
                  {:else}
                    Calculate
                  {/if}
                </button>
              </div>
            </div>
  
            <div class="p-4 bg-slate-800/50 rounded-lg border border-slate-700/50">
              <h4 class="text-sm font-semibold text-slate-300 mb-3">Quick References</h4>
              <div class="grid grid-cols-4 gap-2 text-xs">
                {#each [
                  { prefix: '/32', hosts: '1' },
                  { prefix: '/30', hosts: '2' },
                  { prefix: '/29', hosts: '6' },
                  { prefix: '/28', hosts: '14' },
                  { prefix: '/27', hosts: '30' },
                  { prefix: '/26', hosts: '62' },
                  { prefix: '/25', hosts: '126' },
                  { prefix: '/24', hosts: '254' },
                  { prefix: '/23', hosts: '510' },
                  { prefix: '/22', hosts: '1,022' },
                  { prefix: '/21', hosts: '2,046' },
                  { prefix: '/20', hosts: '4,094' },
                ] as item}
                  <button
                    onclick={() => { cidrInput = `10.0.0.0${item.prefix}`; calculateSubnet(); }}
                    class="p-2 rounded bg-slate-700/50 hover:bg-slate-600/50 text-slate-300 transition-colors"
                  >
                    <div class="font-mono font-bold">{item.prefix}</div>
                    <div class="text-slate-400">{item.hosts}</div>
                  </button>
                {/each}
              </div>
            </div>
          </div>
        </div>
  
        {#if subnetCalc}
          <div class="glass-card p-6">
            <h3 class="text-lg font-semibold text-slate-100 mb-4 flex items-center gap-2">
              <Network class="w-5 h-5 text-emerald-400" />
              Calculation Results
            </h3>
  
            <div class="space-y-4">
              <div class="grid grid-cols-2 gap-4">
                <div class="info-cell-lg">
                  <span class="info-label">Network Address</span>
                  <div class="flex items-center gap-2">
                    <span class="info-value font-mono text-cyan-300">{subnetCalc.network_address}</span>
                    <button onclick={() => copyToClipboard(subnetCalc?.network_address || '', 'net')} class="copy-btn">
                      {#if copiedField === 'net'}<Check class="w-3.5 h-3.5 text-emerald-400" />{:else}<Copy class="w-3.5 h-3.5" />{/if}
                    </button>
                  </div>
                </div>
                <div class="info-cell-lg">
                  <span class="info-label">Broadcast Address</span>
                  <span class="info-value font-mono text-orange-300">{subnetCalc.broadcast_address}</span>
                </div>
                <div class="info-cell-lg">
                  <span class="info-label">First Usable IP</span>
                  <span class="info-value font-mono text-emerald-300">{subnetCalc.first_usable}</span>
                </div>
                <div class="info-cell-lg">
                  <span class="info-label">Last Usable IP</span>
                  <span class="info-value font-mono text-emerald-300">{subnetCalc.last_usable}</span>
                </div>
                <div class="info-cell-lg">
                  <span class="info-label">Subnet Mask</span>
                  <span class="info-value font-mono">{subnetCalc.subnet_mask}</span>
                </div>
                <div class="info-cell-lg">
                  <span class="info-label">Wildcard Mask</span>
                  <span class="info-value font-mono">{subnetCalc.wildcard_mask}</span>
                </div>
                <div class="info-cell-lg">
                  <span class="info-label">Total Addresses</span>
                  <span class="info-value text-violet-400">{formatNumber(subnetCalc.total_addresses)}</span>
                </div>
                <div class="info-cell-lg">
                  <span class="info-label">Usable Hosts</span>
                  <span class="info-value text-emerald-400 font-bold">{formatNumber(subnetCalc.usable_hosts)}</span>
                </div>
              </div>
  
              <div class="grid grid-cols-3 gap-4">
                <div class="info-cell-lg">
                  <span class="info-label">IP Class</span>
                  <span class="info-value">{subnetCalc.ip_class}</span>
                </div>
                <div class="info-cell-lg">
                  <span class="info-label">Prefix Length</span>
                  <span class="info-value text-cyan-400">/{subnetCalc.prefix_length}</span>
                </div>
                <div class="info-cell-lg">
                  <span class="info-label">Private Network</span>
                  <span class="info-value {subnetCalc.is_private ? 'text-emerald-400' : 'text-amber-400'}">
                    {subnetCalc.is_private ? 'Yes (RFC1918)' : 'No (Public)'}
                  </span>
                </div>
              </div>
  
              <div class="p-4 bg-slate-800/50 rounded-lg border border-slate-700/50">
                <h4 class="text-xs text-slate-400 uppercase tracking-wider mb-2">Binary Representation</h4>
                <div class="space-y-2 font-mono text-xs">
                  <div>
                    <span class="text-slate-500">Network: </span>
                    <span class="text-cyan-400">{subnetCalc.binary_network}</span>
                  </div>
                  <div>
                    <span class="text-slate-500">Mask:    </span>
                    <span class="text-violet-400">{subnetCalc.binary_mask}</span>
                  </div>
                </div>
              </div>
            </div>
          </div>
        {/if}
      </div>
    {/if}
    </main>
  </div>

<style>
  /* ═══════════════════════════════════════════════════════════════════════════
     CSS Custom Properties
     ═══════════════════════════════════════════════════════════════════════════ */
  :root {
    --neon-cyan: #00f5ff;
    --neon-violet: #bf00ff;
    --neon-electric: #00ffaa;
    --neon-orange: #ff6b35;
    --neon-pink: #ff0080;
    --bg-primary: #0a0e1a;
    --bg-secondary: #0f1424;
    --glass-bg: rgba(15, 20, 36, 0.8);
    --glass-border: rgba(0, 245, 255, 0.15);
    --text-primary: #f0f4ff;
    --text-secondary: #a0aec0;
    --text-tertiary: #64748b;
    --ease-luxury: cubic-bezier(0.19, 1, 0.22, 1);
  }

  /* ═══════════════════════════════════════════════════════════════════════════
     Page Container & Ambient Effects
     ═══════════════════════════════════════════════════════════════════════════ */
  .zone-mapr-page {
    position: relative;
    min-height: 100vh;
    padding: 1.5rem;
    display: flex;
    flex-direction: column;
    gap: 1.5rem;
    opacity: 0;
    transform: translateY(20px);
    transition: opacity 0.6s var(--ease-luxury), transform 0.6s var(--ease-luxury);
  }
  .zone-mapr-page.ready { opacity: 1; transform: translateY(0); }

  .ambient-layer {
    position: fixed;
    inset: 0;
    pointer-events: none;
    z-index: 0;
    overflow: hidden;
  }

  .ambient-orb {
    position: absolute;
    border-radius: 50%;
    filter: blur(100px);
    opacity: 0.4;
  }
  .orb-1 { width: 600px; height: 600px; background: radial-gradient(circle, var(--neon-cyan), transparent 70%); top: -200px; right: -100px; animation: orbFloat 20s ease-in-out infinite; }
  .orb-2 { width: 500px; height: 500px; background: radial-gradient(circle, var(--neon-violet), transparent 70%); bottom: -150px; left: -100px; animation: orbFloat 25s ease-in-out infinite reverse; }
  .orb-3 { width: 400px; height: 400px; background: radial-gradient(circle, var(--neon-electric), transparent 70%); top: 50%; left: 50%; transform: translate(-50%, -50%); animation: orbFloat 30s ease-in-out infinite; opacity: 0.2; }

  @keyframes orbFloat {
    0%, 100% { transform: translate(0, 0) scale(1); }
    25% { transform: translate(-50px, 30px) scale(1.1); }
    50% { transform: translate(-30px, -20px) scale(0.95); }
    75% { transform: translate(20px, 40px) scale(1.05); }
  }

  .grid-overlay {
    position: absolute;
    inset: 0;
    background-image: linear-gradient(rgba(0, 245, 255, 0.03) 1px, transparent 1px), linear-gradient(90deg, rgba(0, 245, 255, 0.03) 1px, transparent 1px);
    background-size: 50px 50px;
    animation: gridPulse 10s ease-in-out infinite;
  }
  @keyframes gridPulse { 0%, 100% { opacity: 0.5; } 50% { opacity: 0.8; } }

  .scanline {
    position: absolute;
    top: 0;
    left: 0;
    right: 0;
    height: 4px;
    background: linear-gradient(90deg, transparent, var(--neon-cyan), transparent);
    opacity: 0.1;
    animation: scanline 8s linear infinite;
  }
  @keyframes scanline { 0% { top: -4px; } 100% { top: 100%; } }

  /* ═══════════════════════════════════════════════════════════════════════════
     Glass Panels & Racing Lights
     ═══════════════════════════════════════════════════════════════════════════ */
  .glass-panel {
    position: relative;
    background: var(--glass-bg);
    backdrop-filter: blur(20px);
    border: 1px solid var(--glass-border);
    border-radius: 1rem;
    overflow: hidden;
    z-index: 1;
  }

  .glass-card {
    position: relative;
    background: var(--glass-bg);
    backdrop-filter: blur(20px);
    border: 1px solid var(--glass-border);
    border-radius: 1rem;
    overflow: hidden;
    z-index: 1;
  }

  .glass-card-mini {
    background: rgba(15, 20, 36, 0.6);
    backdrop-filter: blur(12px);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 0.75rem;
  }

  .racing-border {
    border-image: linear-gradient(135deg, var(--neon-cyan), transparent 30%, transparent 70%, var(--neon-violet)) 1;
  }

  .racing-light-top, .racing-light-bottom { position: absolute; left: 0; right: 0; height: 2px; overflow: hidden; }
  .racing-light-top { top: 0; }
  .racing-light-bottom { bottom: 0; }
  .racing-light-top::before, .racing-light-bottom::before {
    content: '';
    position: absolute;
    width: 30%;
    height: 100%;
    background: linear-gradient(90deg, transparent, var(--neon-violet), transparent);
    box-shadow: 0 0 15px var(--neon-violet);
    animation: racingLight 5s ease-in-out infinite;
  }
  .racing-light-top::before { background: linear-gradient(90deg, transparent, var(--neon-cyan), transparent); box-shadow: 0 0 20px var(--neon-cyan); animation-delay: 2s; }
  @keyframes racingLight { 0%, 100% { left: -30%; opacity: 0; } 20%, 80% { opacity: 1; } 50% { left: 100%; } }

  /* ═══════════════════════════════════════════════════════════════════════════
     Page Header
     ═══════════════════════════════════════════════════════════════════════════ */
  .page-header { display: flex; align-items: center; justify-content: space-between; padding: 1.5rem 2rem; gap: 2rem; flex-wrap: wrap; }
  .header-left, .header-right { display: flex; align-items: center; gap: 1rem; }
  .title-row { display: flex; align-items: center; gap: 1rem; }

  .icon-wrapper {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: center;
    width: 56px;
    height: 56px;
    background: linear-gradient(135deg, rgba(0, 245, 255, 0.2), rgba(191, 0, 255, 0.2));
    border: 1px solid rgba(0, 245, 255, 0.3);
    border-radius: 1rem;
    color: var(--neon-cyan);
  }

  .icon-wrapper.pulse-neon::before {
    content: '';
    position: absolute;
    inset: -4px;
    background: linear-gradient(135deg, var(--neon-cyan), var(--neon-violet));
    border-radius: 1.25rem;
    opacity: 0.5;
    filter: blur(10px);
    animation: pulseGlow 3s ease-in-out infinite;
  }
  @keyframes pulseGlow { 0%, 100% { opacity: 0.3; transform: scale(1); } 50% { opacity: 0.6; transform: scale(1.05); } }

  .icon-glow {
    position: absolute;
    inset: 0;
    background: radial-gradient(circle, var(--neon-cyan), transparent 70%);
    opacity: 0.3;
    animation: iconGlow 2s ease-in-out infinite;
  }
  @keyframes iconGlow { 0%, 100% { opacity: 0.2; } 50% { opacity: 0.4; } }

  .title-content { display: flex; flex-direction: column; gap: 0.25rem; }
  .page-title { font-size: 1.75rem; font-weight: 700; line-height: 1.2; margin: 0; }
  .title-gradient { background: linear-gradient(135deg, var(--neon-cyan), #60a5fa, var(--neon-violet)); -webkit-background-clip: text; -webkit-text-fill-color: transparent; background-clip: text; }
  .page-subtitle { font-size: 0.875rem; color: var(--text-tertiary); margin: 0; }

  .quick-stats { display: flex; gap: 0.75rem; }
  .stat-chip {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.5rem 1rem;
    background: rgba(255, 255, 255, 0.03);
    border: 1px solid rgba(255, 255, 255, 0.08);
    border-radius: 0.75rem;
    font-size: 0.875rem;
    transition: all 0.3s ease;
  }
  .stat-chip.cyan { color: var(--neon-cyan); }
  .stat-chip.violet { color: var(--neon-violet); }
  .stat-chip.electric { color: var(--neon-electric); }
  .stat-chip:hover { background: rgba(255, 255, 255, 0.06); box-shadow: 0 0 20px currentColor; }
  .stat-chip .stat-value { font-weight: 600; color: var(--text-primary); }
  .stat-chip .stat-label { color: var(--text-tertiary); font-size: 0.75rem; }

  /* ═══════════════════════════════════════════════════════════════════════════
     Tab Navigation
     ═══════════════════════════════════════════════════════════════════════════ */
  .tab-navigation { padding: 0.5rem; }
  .tabs-container { display: flex; gap: 0.25rem; overflow-x: auto; }
  .tab-button, .tab-item {
    position: relative;
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.75rem 1.25rem;
    background: transparent;
    border: 1px solid transparent;
    border-radius: 0.75rem;
    color: var(--text-tertiary);
    font-size: 0.875rem;
    font-weight: 500;
    cursor: pointer;
    transition: all 0.3s var(--ease-luxury);
    white-space: nowrap;
  }
  .tab-button:hover:not(.tab-active), .tab-item:hover:not(.active) { color: var(--text-secondary); background: rgba(255, 255, 255, 0.03); }
  .tab-button.tab-active, .tab-item.active { background: linear-gradient(135deg, rgba(0, 245, 255, 0.15), rgba(96, 165, 250, 0.15)); border-color: rgba(0, 245, 255, 0.3); color: var(--neon-cyan); box-shadow: 0 4px 20px rgba(0, 245, 255, 0.15); }
  .tab-icon { display: flex; align-items: center; }
  .tab-active-indicator { position: absolute; bottom: 0; left: 50%; transform: translateX(-50%); width: 60%; height: 2px; background: linear-gradient(90deg, transparent, var(--neon-cyan), transparent); }

  /* ═══════════════════════════════════════════════════════════════════════════
     Main Content & Panels
     ═══════════════════════════════════════════════════════════════════════════ */
  .main-content { flex: 1; position: relative; z-index: 1; }
  .tab-content { display: flex; flex-direction: column; gap: 1.5rem; }
  .search-panel, .results-panel, .summary-panel, .toolbar-panel, .recent-panel, .stats-section, .calculator-results { padding: 1.5rem; }
  .panel-header { margin-bottom: 1.5rem; }
  .panel-title { display: flex; align-items: center; gap: 0.75rem; font-size: 1.25rem; font-weight: 600; color: var(--text-primary); margin: 0 0 0.25rem 0; }
  .panel-subtitle { font-size: 0.875rem; color: var(--text-tertiary); margin: 0; }

  /* Search Mode Toggle */
  .search-mode-toggle { display: flex; gap: 0.5rem; padding: 0.25rem; background: rgba(0, 0, 0, 0.3); border-radius: 0.75rem; border: 1px solid rgba(255, 255, 255, 0.05); }
  .mode-btn { display: flex; align-items: center; gap: 0.5rem; padding: 0.625rem 1rem; background: transparent; border: 1px solid transparent; border-radius: 0.5rem; color: var(--text-tertiary); font-size: 0.875rem; font-weight: 500; cursor: pointer; transition: all 0.3s ease; }
  .mode-btn:hover:not(.active) { color: var(--text-secondary); background: rgba(255, 255, 255, 0.03); }
  .mode-btn.active { background: linear-gradient(135deg, rgba(0, 245, 255, 0.2), rgba(96, 165, 250, 0.2)); border-color: rgba(0, 245, 255, 0.3); color: var(--neon-cyan); box-shadow: 0 2px 10px rgba(0, 245, 255, 0.2); }

  /* Input Group */
  .search-input-wrapper { display: flex; flex-direction: column; gap: 0.75rem; }
  .neon-input-group { position: relative; display: flex; align-items: center; gap: 0.75rem; }
  .input-icon { position: absolute; left: 1rem; color: var(--text-tertiary); pointer-events: none; z-index: 2; }
  .neon-input { flex: 1; padding: 1rem 1rem 1rem 3rem; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(255, 255, 255, 0.1); border-radius: 0.75rem; color: var(--text-primary); font-size: 0.9375rem; transition: all 0.3s ease; }
  .neon-input::placeholder { color: var(--text-tertiary); }
  .neon-input:focus { outline: none; border-color: rgba(0, 245, 255, 0.5); box-shadow: 0 0 0 3px rgba(0, 245, 255, 0.1), 0 0 20px rgba(0, 245, 255, 0.1); }
  .neon-input:disabled { opacity: 0.5; cursor: not-allowed; }
  .neon-textarea { width: 100%; padding: 1rem; background: rgba(0, 0, 0, 0.3); border: 1px solid rgba(255, 255, 255, 0.1); border-radius: 0.75rem; color: var(--text-primary); font-family: 'JetBrains Mono', monospace; font-size: 0.875rem; resize: vertical; transition: all 0.3s ease; }
  .neon-textarea:focus { outline: none; border-color: rgba(0, 245, 255, 0.5); box-shadow: 0 0 0 3px rgba(0, 245, 255, 0.1); }

  /* Buttons */
  .btn-inline:hover { transform: translateY(-50%) !important; }
  .btn-primary, .search-btn { display: flex; align-items: center; gap: 0.5rem; padding: 1rem 1.5rem; background: linear-gradient(135deg, var(--neon-cyan), #3b82f6); border: none; border-radius: 0.75rem; color: var(--bg-primary); font-size: 0.875rem; font-weight: 600; cursor: pointer; transition: all 0.3s ease; white-space: nowrap; }
  .btn-primary:hover:not(:disabled), .search-btn:hover:not(:disabled) { transform: translateY(-2px); box-shadow: 0 8px 25px rgba(0, 245, 255, 0.3); }
  .btn-primary:disabled, .search-btn:disabled { opacity: 0.5; cursor: not-allowed; transform: none; }
  .btn-secondary, .action-btn.secondary { display: flex; align-items: center; gap: 0.5rem; padding: 0.75rem 1.25rem; background: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.1); border-radius: 0.75rem; color: var(--text-secondary); font-size: 0.875rem; font-weight: 500; cursor: pointer; transition: all 0.3s ease; }
  .btn-secondary:hover, .action-btn.secondary:hover { background: rgba(255, 255, 255, 0.1); border-color: rgba(255, 255, 255, 0.2); color: var(--text-primary); }
  .btn-mini { display: flex; align-items: center; gap: 0.375rem; padding: 0.5rem 0.875rem; background: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.1); border-radius: 0.5rem; color: var(--text-secondary); font-size: 0.8125rem; cursor: pointer; transition: all 0.2s ease; }
  .btn-mini:hover:not(:disabled) { background: rgba(0, 245, 255, 0.1); border-color: rgba(0, 245, 255, 0.3); color: var(--neon-cyan); }
  .btn-mini:disabled { opacity: 0.4; cursor: not-allowed; }
  .copy-btn { padding: 0.375rem; background: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.1); border-radius: 0.375rem; color: var(--text-tertiary); cursor: pointer; transition: all 0.2s ease; display: flex; }
  .copy-btn:hover { background: rgba(0, 245, 255, 0.1); border-color: rgba(0, 245, 255, 0.3); color: var(--neon-cyan); }

  /* Badges */
  .badge { padding: 0.375rem 0.75rem; border-radius: 0.5rem; font-size: 0.75rem; font-weight: 600; border: 1px solid; }
  .badge.mini { padding: 0.25rem 0.5rem; font-size: 0.6875rem; }
  .badge-adc { background: rgba(0, 245, 255, 0.2); color: var(--neon-cyan); border-color: rgba(0, 245, 255, 0.4); }
  .badge-sdsc { background: rgba(191, 0, 255, 0.2); color: var(--neon-violet); border-color: rgba(191, 0, 255, 0.4); }
  .badge-default { background: rgba(100, 116, 139, 0.2); color: var(--text-secondary); border-color: rgba(100, 116, 139, 0.4); }
  .badge-electric { background: rgba(0, 255, 170, 0.2); color: var(--neon-electric); border-color: rgba(0, 255, 170, 0.4); }
  .badge-cyan { background: rgba(0, 245, 255, 0.2); color: var(--neon-cyan); border-color: rgba(0, 245, 255, 0.4); }
  .badge-amber { background: rgba(251, 191, 36, 0.2); color: #fbbf24; border-color: rgba(251, 191, 36, 0.4); }
  .badge-violet { background: rgba(191, 0, 255, 0.2); color: var(--neon-violet); border-color: rgba(191, 0, 255, 0.4); }

  /* Results Header */
  .results-header { display: flex; align-items: center; justify-content: space-between; margin-bottom: 1.5rem; }
  .result-status { display: flex; align-items: center; gap: 0.75rem; font-size: 1.125rem; font-weight: 600; color: var(--text-secondary); }
  .result-status.found { color: var(--neon-electric); }
  .result-status.unallocated { color: #fbbf24; }
  .lookup-time { display: flex; align-items: center; gap: 0.375rem; font-size: 0.75rem; color: var(--text-tertiary); padding: 0.375rem 0.75rem; background: rgba(255, 255, 255, 0.03); border-radius: 0.5rem; }
  .input-hint { display: flex; align-items: center; gap: 0.375rem; font-size: 0.75rem; color: var(--text-tertiary); }

  /* Summary Grid */
  .section-title { display: flex; align-items: center; gap: 0.75rem; font-size: 1.125rem; font-weight: 600; color: var(--text-primary); margin-bottom: 1rem; }
  .summary-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(120px, 1fr)); gap: 1rem; }
  .summary-stat { text-align: center; padding: 1rem; background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 0.75rem; }
  .summary-stat.success { background: rgba(0, 255, 170, 0.1); border-color: rgba(0, 255, 170, 0.3); }
  .summary-stat.success .stat-value { color: var(--neon-electric); }
  .summary-stat.error { background: rgba(239, 68, 68, 0.1); border-color: rgba(239, 68, 68, 0.3); }
  .summary-stat.error .stat-value { color: #ef4444; }
  .summary-stat.warning { background: rgba(251, 191, 36, 0.1); border-color: rgba(251, 191, 36, 0.3); }
  .summary-stat.warning .stat-value { color: #fbbf24; }

  /* Bulk Input */
  .bulk-input-wrapper { display: flex; flex-direction: column; gap: 1rem; }
  .bulk-actions { display: flex; align-items: center; gap: 1rem; flex-wrap: wrap; }
  .export-buttons { display: flex; gap: 0.5rem; }
  .action-btn { display: flex; align-items: center; gap: 0.5rem; padding: 0.75rem 1.25rem; border-radius: 0.75rem; font-size: 0.875rem; font-weight: 500; cursor: pointer; transition: all 0.3s ease; border: none; }
  .action-btn.primary { background: linear-gradient(135deg, var(--neon-cyan), #3b82f6); color: var(--bg-primary); }
  .action-btn.primary:hover:not(:disabled) { transform: translateY(-2px); box-shadow: 0 8px 25px rgba(0, 245, 255, 0.3); }
  .action-btn.primary:disabled { opacity: 0.5; cursor: not-allowed; }
  .action-btn.secondary { background: rgba(255, 255, 255, 0.05); border: 1px solid rgba(255, 255, 255, 0.1); color: var(--text-secondary); }
  .action-btn.secondary:hover { background: rgba(255, 255, 255, 0.1); color: var(--text-primary); }

  /* Toolbar Panel */
  .toolbar-panel { padding: 1rem; display: flex; align-items: center; justify-content: space-between; flex-wrap: wrap; gap: 1rem; }

  /* Status Badges for Tables */
  .status-badge { display: inline-flex; align-items: center; gap: 0.25rem; padding: 0.25rem 0.5rem; border-radius: 9999px; font-size: 0.75rem; font-weight: 500; }
  .status-badge.success { background: rgba(0, 255, 170, 0.2); color: var(--neon-electric); }
  .status-badge.error { background: rgba(239, 68, 68, 0.2); color: #ef4444; }
  .status-badge.warning { background: rgba(251, 191, 36, 0.2); color: #fbbf24; }

  /* Results Table */
  .results-table { width: 100%; border-collapse: collapse; }
  .results-table th { background: rgba(0, 0, 0, 0.3); padding: 0.75rem 1rem; text-align: left; font-size: 0.75rem; font-weight: 600; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-secondary); border-bottom: 1px solid rgba(255, 255, 255, 0.05); }
  .results-table td { padding: 0.75rem 1rem; border-bottom: 1px solid rgba(255, 255, 255, 0.05); }
  .results-table tbody tr { transition: background 0.2s ease; }
  .results-table tbody tr:hover { background: rgba(0, 245, 255, 0.03); }
  .results-table tbody tr.found { background: rgba(0, 255, 170, 0.02); }

  /* Zone Cards */
  .zone-card { padding: 1.25rem; background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255, 255, 255, 0.06); border-radius: 0.75rem; transition: all 0.3s ease; }
  .zone-card:hover { border-color: rgba(0, 245, 255, 0.3); transform: translateY(-2px); box-shadow: 0 8px 30px rgba(0, 0, 0, 0.3), 0 0 20px rgba(0, 245, 255, 0.1); }
  .zone-card-detailed { padding: 1.5rem; background: rgba(0, 0, 0, 0.2); border: 1px solid rgba(255, 255, 255, 0.08); border-radius: 1rem; }

  /* Info cells */
  .info-cell { display: flex; flex-direction: column; gap: 0.25rem; padding: 0.75rem; background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 0.5rem; }
  .info-cell-lg { display: flex; flex-direction: column; gap: 0.375rem; padding: 1rem; background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 0.75rem; }
  .info-label { font-size: 0.6875rem; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-tertiary); }
  .info-value { font-size: 0.9375rem; font-weight: 500; color: var(--text-primary); }

  /* Stat cards */
  .stat-card { text-align: center; padding: 1.25rem; background: rgba(255, 255, 255, 0.02); border: 1px solid rgba(255, 255, 255, 0.05); border-radius: 0.75rem; }
  .stat-card-lg { position: relative; display: flex; align-items: center; gap: 1.5rem; padding: 2rem; overflow: hidden; background: var(--glass-bg); border: 1px solid var(--glass-border); border-radius: 1rem; }
  .stat-value { display: block; font-size: 1.75rem; font-weight: 700; color: var(--text-primary); margin-bottom: 0.25rem; }
  .stat-value-lg { font-size: 2.5rem; font-weight: 700; color: var(--text-primary); line-height: 1; }
  .stat-label { font-size: 0.75rem; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-tertiary); }

  /* Tables */
  .results-table-wrapper, .zones-table-wrapper { overflow-x: auto; border-radius: 0.75rem; border: 1px solid rgba(255, 255, 255, 0.05); }
  table { width: 100%; border-collapse: collapse; font-size: 0.875rem; }
  th, td { padding: 0.875rem 1rem; text-align: left; border-bottom: 1px solid rgba(255, 255, 255, 0.05); }
  th { background: rgba(0, 0, 0, 0.3); font-weight: 600; color: var(--text-secondary); text-transform: uppercase; font-size: 0.75rem; letter-spacing: 0.05em; }
  tbody tr { transition: background 0.2s ease; }
  tbody tr:hover { background: rgba(0, 245, 255, 0.03); }

  /* Zone Tags */
  .zone-tags { display: flex; flex-wrap: wrap; gap: 0.5rem; margin-top: 1rem; }
  .tag-chip { display: inline-flex; align-items: center; gap: 0.375rem; padding: 0.375rem 0.75rem; background: rgba(0, 245, 255, 0.1); border: 1px solid rgba(0, 245, 255, 0.3); border-radius: 9999px; font-size: 0.75rem; color: var(--neon-cyan); }


  /* Loading & Empty States */
  .loading-state, .empty-state { display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 1rem; padding: 4rem 2rem; color: var(--text-tertiary); }

  /* Notifications */
  .notifications-container { position: fixed; top: 1.5rem; right: 1.5rem; z-index: 9999; display: flex; flex-direction: column; gap: 0.75rem; max-width: 400px; }
  .notification-toast { position: relative; display: flex; align-items: center; gap: 0.75rem; padding: 1rem 1.25rem; background: var(--glass-bg); backdrop-filter: blur(20px); border: 1px solid; border-radius: 0.75rem; overflow: hidden; animation: slideIn 0.3s var(--ease-luxury); }
  @keyframes slideIn { from { transform: translateX(100%); opacity: 0; } to { transform: translateX(0); opacity: 1; } }
  .notification-toast.success { border-color: rgba(0, 255, 170, 0.4); color: var(--neon-electric); }
  .notification-toast.error { border-color: rgba(239, 68, 68, 0.4); color: #ef4444; }
  .notification-toast.warning { border-color: rgba(251, 191, 36, 0.4); color: #fbbf24; }
  .notification-toast.info { border-color: rgba(0, 245, 255, 0.4); color: var(--neon-cyan); }

  /* Tier colors */
  .tier-frontend { color: var(--neon-cyan); }
  .tier-backend { color: var(--neon-violet); }
  .tier-database { color: var(--neon-electric); }
  .tier-management { color: var(--neon-orange); }

  /* Utility Classes */
  .spin { animation: spin 1s linear infinite; }
  @keyframes spin { from { transform: rotate(0deg); } to { transform: rotate(360deg); } }
  .mono { font-family: 'JetBrains Mono', monospace; }
  .color-cyan { color: var(--neon-cyan) !important; }
  .color-violet { color: var(--neon-violet) !important; }
  .color-electric { color: var(--neon-electric) !important; }

  /* Custom Scrollbar */
  ::-webkit-scrollbar { width: 8px; height: 8px; }
  ::-webkit-scrollbar-track { background: rgba(0, 0, 0, 0.2); border-radius: 4px; }
  ::-webkit-scrollbar-thumb { background: rgba(0, 245, 255, 0.2); border-radius: 4px; }
  ::-webkit-scrollbar-thumb:hover { background: rgba(0, 245, 255, 0.4); }
  ::selection { background: rgba(0, 245, 255, 0.3); color: var(--text-primary); }

  /* Responsive */
  @media (max-width: 768px) {
    .zone-mapr-page { padding: 1rem; }
    .page-header { padding: 1.25rem; flex-direction: column; align-items: flex-start; }
    .icon-wrapper { width: 48px; height: 48px; }
    .page-title { font-size: 1.5rem; }
    .tab-button, .tab-item { padding: 0.625rem 0.875rem; font-size: 0.8125rem; }
  }

  /* Reduced Motion */
  @media (prefers-reduced-motion: reduce) {
    .zone-mapr-page { opacity: 1; transform: none; transition: none; }
    .ambient-orb, .scanline, .racing-light-top::before, .racing-light-bottom::before, .icon-wrapper.pulse-neon::before, .icon-glow { animation: none; }
  }
</style>