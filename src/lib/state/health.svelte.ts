// ═══════════════════════════════════════════════════════════════════════════════
// Health Score State Management with Svelte 5 Runes
// ═══════════════════════════════════════════════════════════════════════════════

import type { HealthScore, HealthGrade, CategoryScore, ContributingFactor } from '$api/types';
import { TIER_CONFIG, GRADE_CONFIG } from '$api/types';

/**
 * Health state using Svelte 5 runes
 */
class HealthState {
	// State
	healthScore = $state<HealthScore | null>(null);
	isCalculating = $state(false);
	lastCalculated = $state<Date | null>(null);

	// Derived
	overallScore = $derived(this.healthScore?.overall ?? 100);

	grade = $derived(this.healthScore?.grade ?? 'A');

	gradeColor = $derived(GRADE_CONFIG[this.grade].color);

	tierScores = $derived(
		this.healthScore?.tier_scores ?? {}
	);

	categoryScores = $derived(
		this.healthScore?.category_scores ?? {}
	);

	contributingFactors = $derived(
		this.healthScore?.contributing_factors ?? []
	);

	hasScore = $derived(this.healthScore !== null);

	isHealthy = $derived(this.overallScore >= 80);

	isDegraded = $derived(this.overallScore >= 60 && this.overallScore < 80);

	isAtRisk = $derived(this.overallScore >= 40 && this.overallScore < 60);

	isCritical = $derived(this.overallScore < 40);

	statusLabel = $derived(
		this.isCritical ? 'Critical' :
		this.isAtRisk ? 'At Risk' :
		this.isDegraded ? 'Degraded' :
		'Healthy'
	);

	/**
	 * Set health score
	 */
	setHealthScore(score: HealthScore) {
		this.healthScore = score;
		this.lastCalculated = new Date();
		this.isCalculating = false;
	}

	/**
	 * Start calculating
	 */
	startCalculating() {
		this.isCalculating = true;
	}

	/**
	 * Clear health score
	 */
	clear() {
		this.healthScore = null;
		this.lastCalculated = null;
		this.isCalculating = false;
	}

	/**
	 * Get tier score
	 */
	getTierScore(tier: number): number {
		return this.tierScores[tier] ?? 100;
	}

	/**
	 * Get tier color
	 */
	getTierColor(tier: number): string {
		return TIER_CONFIG[tier as keyof typeof TIER_CONFIG]?.color ?? '#00d4ff';
	}

	/**
	 * Get tier name
	 */
	getTierName(tier: number): string {
		return TIER_CONFIG[tier as keyof typeof TIER_CONFIG]?.name ?? `Tier ${tier}`;
	}

	/**
	 * Get category score
	 */
	getCategoryScore(category: string): CategoryScore | undefined {
		return this.categoryScores[category];
	}

	/**
	 * Get radar chart data for 8 tiers
	 */
	getRadarData(): { tier: number; name: string; score: number; color: string }[] {
		return Array.from({ length: 8 }, (_, i) => {
			const tier = i + 1;
			return {
				tier,
				name: this.getTierName(tier),
				score: this.getTierScore(tier),
				color: this.getTierColor(tier)
			};
		});
	}
}

export const healthState = new HealthState();
