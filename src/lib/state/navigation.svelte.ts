/**
 * Navigation State - Tracks recently accessed pages
 */

import { browser } from '$app/environment';
import { untrack } from 'svelte';

const STORAGE_KEY = 'vortex_recent_pages';
const MAX_RECENT = 6;

interface RecentPage {
	href: string;
	label: string;
	timestamp: number;
}

// Page metadata mapping
const pageMetadata: Record<string, { label: string; category: string }> = {
	'/': { label: 'Dashboard', category: 'vortex' },
	'/taceng': { label: 'TacEng Home', category: 'tactical' },
	'/diagnostics': { label: 'Diagnostics', category: 'tactical' },
	'/scenarios': { label: 'Scenarios', category: 'tactical' },
	'/findings': { label: 'Findings', category: 'tactical' },
	'/reports': { label: 'Reports', category: 'tactical' },
	'/settings': { label: 'Settings', category: 'vortex' },
	'/iterative-analysis': { label: 'PA-DIAG', category: 'analysis' },
	'/tech-analyzer': { label: 'Tech Analyzer', category: 'analysis' },
	'/pa-gen': { label: 'Connection Manager', category: 'api' },
	'/zone-mapr': { label: 'Zone Mapr', category: 'zone' },
	'/cntrl': { label: 'CNTRL Platform', category: 'cntrl' },
	'/cntrl/panorama-dashboard': { label: 'Panorama Dashboard', category: 'cntrl' },
	'/cntrl/panorama-inventory': { label: 'Panorama Inventory', category: 'cntrl' },
	'/cntrl/health-monitor': { label: 'Health Monitor', category: 'cntrl' },
	'/cntrl/policy-browser': { label: 'Policy Browser', category: 'cntrl' },
	'/cntrl/policy-forge': { label: 'Policy Forge', category: 'cntrl' },
	'/cntrl/policy-density': { label: 'Policy Density', category: 'cntrl' },
	'/cntrl/policy-hygiene': { label: 'Policy Hygiene', category: 'cntrl' },
	'/cntrl/policy-enumeration': { label: 'Policy Enumeration', category: 'cntrl' },
	'/cntrl/overlap-analysis': { label: 'Overlap Analysis', category: 'cntrl' },
	'/cntrl/hitmap-360': { label: 'Hitmap 360', category: 'cntrl' },
	'/cntrl/blast-radius': { label: 'Blast Radius', category: 'cntrl' },
	'/cntrl/route-sentry': { label: 'Route Sentry', category: 'cntrl' },
	'/cntrl/session-oracle': { label: 'Session Oracle', category: 'cntrl' },
	'/cntrl/dominion': { label: 'Dominion', category: 'cntrl' },
	'/cntrl/phantom': { label: 'Phantom', category: 'cntrl' },
	'/cntrl/specter': { label: 'Specter', category: 'cntrl' },
	'/cntrl/logr': { label: 'Logr', category: 'cntrl' },
	'/cntrl/syslog': { label: 'Syslog', category: 'cntrl' },
	'/cntrl/panos-lifecycle': { label: 'PAN-OS Lifecycle', category: 'cntrl' },
	'/cntrl/panorama-timewarp': { label: 'Panorama Timewarp', category: 'cntrl' },
	'/cntrl/request-engine': { label: 'Request Engine', category: 'cntrl' },
	'/ghostsuite': { label: 'GHOSTSUITE', category: 'ghostsuite' },
	'/ghostsuite/ghostdns': { label: 'GhostDNS', category: 'ghostsuite' },
	'/ghostsuite/ghostprobe': { label: 'GhostProbe', category: 'ghostsuite' },
	'/ghostsuite/ghostsnmp': { label: 'GhostSNMP', category: 'ghostsuite' },
	'/ghostsuite/ghostcalc': { label: 'GhostCalc', category: 'ghostsuite' },
	'/ghostsuite/layers': { label: 'Layers', category: 'ghostsuite' },
	'/ghostsuite/surveyor': { label: 'Surveyor', category: 'ghostsuite' },
	'/ghostsuite/ghostmap': { label: 'GhostMap', category: 'ghostsuite' },
	'/ghostsuite/ghostperf': { label: 'GhostPerf', category: 'ghostsuite' },
	'/ghostsuite/ghostapi': { label: 'GhostAPI', category: 'ghostsuite' },
	'/ghostsuite/ghostauto': { label: 'GhostAuto', category: 'ghostsuite' },
	'/ghostsuite/ghostcert': { label: 'GhostCert', category: 'ghostsuite' },
	'/ghostsuite/ghostflow': { label: 'GhostFlow', category: 'ghostsuite' },
	'/ghostsuite/ghostipam': { label: 'GhostIPAM', category: 'ghostsuite' },
	'/ghostsuite/ghostlog': { label: 'GhostLog', category: 'ghostsuite' },
	'/ghostsuite/ghostpcap': { label: 'GhostPCAP', category: 'ghostsuite' },
	'/ghostsuite/ghostssh': { label: 'GhostSSH', category: 'ghostsuite' },
	'/ghostsuite/ghosttopo': { label: 'GhostTopo', category: 'ghostsuite' },
	'/ghostsuite/ghostvault': { label: 'GhostVault', category: 'ghostsuite' },
	'/ghostsuite/ghostwake': { label: 'GhostWake', category: 'ghostsuite' },
	'/ghostsuite/explorer': { label: 'Explorer', category: 'ghostsuite' },
	'/utilities': { label: 'Utilities', category: 'utilities' },
	'/utilities/ev-trackr': { label: 'EV-TRACKR', category: 'utilities' },
	'/utilities/ghostxfer': { label: 'GHOSTXFER', category: 'utilities' },
	'/utilities/rsat-vision': { label: 'RSAT-VISION', category: 'utilities' },
	'/utilities/ghost-usb-repair': { label: 'GHOST-USB-REPAIR', category: 'utilities' },
};

function createNavigationState() {
	let recentPages = $state<RecentPage[]>([]);

	// Load from localStorage on init
	function load() {
		if (!browser) return;
		try {
			const stored = localStorage.getItem(STORAGE_KEY);
			if (stored) {
				recentPages = JSON.parse(stored);
			}
		} catch (e) {
			console.warn('Failed to load recent pages:', e);
			recentPages = [];
		}
	}

	// Save to localStorage
	function save() {
		if (!browser) return;
		try {
			localStorage.setItem(STORAGE_KEY, JSON.stringify(recentPages));
		} catch (e) {
			console.warn('Failed to save recent pages:', e);
		}
	}

	// Record a page visit
	function recordVisit(pathname: string) {
		// Skip the main dashboard from being recorded
		if (pathname === '/') return;

		const metadata = pageMetadata[pathname];
		if (!metadata) return; // Only track known pages

		// Use untrack to prevent infinite effect loops when this is called from an effect
		untrack(() => {
			// Remove existing entry for this page
			const filtered = recentPages.filter(p => p.href !== pathname);

			// Add new entry at the beginning
			const newEntry: RecentPage = {
				href: pathname,
				label: metadata.label,
				timestamp: Date.now()
			};

			recentPages = [newEntry, ...filtered].slice(0, MAX_RECENT);
			save();
		});
	}

	// Get recent pages (excluding current page)
	function getRecent(excludePath?: string): RecentPage[] {
		if (excludePath) {
			return recentPages.filter(p => p.href !== excludePath);
		}
		return recentPages;
	}

	// Format relative time
	function formatRelativeTime(timestamp: number): string {
		const now = Date.now();
		const diff = now - timestamp;
		const minutes = Math.floor(diff / 60000);
		const hours = Math.floor(diff / 3600000);
		const days = Math.floor(diff / 86400000);

		if (minutes < 1) return 'Just now';
		if (minutes < 60) return `${minutes}m ago`;
		if (hours < 24) return `${hours}h ago`;
		if (days < 7) return `${days}d ago`;
		return new Date(timestamp).toLocaleDateString();
	}

	// Clear history
	function clear() {
		recentPages = [];
		save();
	}

	// Initialize on creation
	load();

	return {
		get recentPages() { return recentPages; },
		get hasRecent() { return recentPages.length > 0; },
		recordVisit,
		getRecent,
		formatRelativeTime,
		clear,
		load
	};
}

export const navigationState = createNavigationState();
