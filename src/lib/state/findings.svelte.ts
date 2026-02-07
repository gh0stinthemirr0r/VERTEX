// ═══════════════════════════════════════════════════════════════════════════════
// Findings State Management with Svelte 5 Runes
// ═══════════════════════════════════════════════════════════════════════════════

import type { Finding, Severity, BucketType } from '$api/types';
import { SEVERITY_CONFIG } from '$api/types';

/**
 * Findings filter options
 */
export interface FindingsFilter {
	severity: Severity | null;
	bucket: BucketType | null;
	search: string;
}

/**
 * Findings state using Svelte 5 runes
 */
class FindingsState {
	// State
	findings = $state<Finding[]>([]);
	filter = $state<FindingsFilter>({
		severity: null,
		bucket: null,
		search: ''
	});
	selectedFindingId = $state<string | null>(null);

	// Derived
	filteredFindings = $derived(
		this.findings.filter(f => {
			if (this.filter.severity && f.severity !== this.filter.severity) {
				return false;
			}
			if (this.filter.bucket && f.bucket !== this.filter.bucket) {
				return false;
			}
			if (this.filter.search) {
				const search = this.filter.search.toLowerCase();
				return (
					f.title.toLowerCase().includes(search) ||
					f.description.toLowerCase().includes(search) ||
					f.category.toLowerCase().includes(search)
				);
			}
			return true;
		})
	);

	selectedFinding = $derived(
		this.selectedFindingId
			? this.findings.find(f => f.id === this.selectedFindingId)
			: null
	);

	countBySeverity = $derived({
		Critical: this.findings.filter(f => f.severity === 'Critical').length,
		High: this.findings.filter(f => f.severity === 'High').length,
		Medium: this.findings.filter(f => f.severity === 'Medium').length,
		Low: this.findings.filter(f => f.severity === 'Low').length,
		Info: this.findings.filter(f => f.severity === 'Info').length
	});

	totalCount = $derived(this.findings.length);

	criticalCount = $derived(this.countBySeverity.Critical);

	highCount = $derived(this.countBySeverity.High);

	hasFindings = $derived(this.findings.length > 0);

	hasCritical = $derived(this.countBySeverity.Critical > 0);

	/**
	 * Set findings
	 */
	setFindings(findings: Finding[]) {
		this.findings = findings;
	}

	/**
	 * Add a finding
	 */
	addFinding(finding: Finding) {
		this.findings = [...this.findings, finding];
	}

	/**
	 * Add multiple findings
	 */
	addFindings(findings: Finding[]) {
		this.findings = [...this.findings, ...findings];
	}

	/**
	 * Remove a finding
	 */
	removeFinding(findingId: string) {
		this.findings = this.findings.filter(f => f.id !== findingId);
		if (this.selectedFindingId === findingId) {
			this.selectedFindingId = null;
		}
	}

	/**
	 * Select a finding
	 */
	selectFinding(findingId: string | null) {
		this.selectedFindingId = findingId;
	}

	/**
	 * Update filter
	 */
	setFilter(filter: Partial<FindingsFilter>) {
		this.filter = { ...this.filter, ...filter };
	}

	/**
	 * Clear filter
	 */
	clearFilter() {
		this.filter = {
			severity: null,
			bucket: null,
			search: ''
		};
	}

	/**
	 * Clear all findings
	 */
	clearAll() {
		this.findings = [];
		this.selectedFindingId = null;
		this.clearFilter();
	}

	/**
	 * Get findings by severity
	 */
	getBySeverity(severity: Severity): Finding[] {
		return this.findings.filter(f => f.severity === severity);
	}

	/**
	 * Get findings by bucket
	 */
	getByBucket(bucket: BucketType): Finding[] {
		return this.findings.filter(f => f.bucket === bucket);
	}

	/**
	 * Sort findings by severity
	 */
	sortBySeverity(findings: Finding[]): Finding[] {
		const order: Severity[] = ['Critical', 'High', 'Medium', 'Low', 'Info'];
		return [...findings].sort((a, b) => {
			return order.indexOf(a.severity) - order.indexOf(b.severity);
		});
	}
}

export const findingsState = new FindingsState();
