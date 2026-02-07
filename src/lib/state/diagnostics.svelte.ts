// ═══════════════════════════════════════════════════════════════════════════════
// Diagnostics State Management with Svelte 5 Runes
// ═══════════════════════════════════════════════════════════════════════════════

import type { BucketInfo, BucketType, BucketExecution, CommandResult } from '$api/types';

/**
 * Bucket execution status
 */
export type BucketStatus = 'idle' | 'running' | 'completed' | 'failed';

/**
 * Diagnostics state using Svelte 5 runes
 */
class DiagnosticsState {
	// State
	buckets = $state<BucketInfo[]>([]);
	bucketStatuses = $state<Map<BucketType, BucketStatus>>(new Map());
	bucketExecutions = $state<Map<BucketType, BucketExecution>>(new Map());
	selectedBucket = $state<BucketType | null>(null);
	isRunningAll = $state(false);
	commandResults = $state<CommandResult[]>([]);

	// Derived
	bucketsByTier = $derived(
		this.buckets.reduce((acc, bucket) => {
			const tier = bucket.tier;
			if (!acc.has(tier)) {
				acc.set(tier, []);
			}
			acc.get(tier)!.push(bucket);
			return acc;
		}, new Map<number, BucketInfo[]>())
	);

	completedCount = $derived(
		Array.from(this.bucketStatuses.values()).filter(s => s === 'completed').length
	);

	runningCount = $derived(
		Array.from(this.bucketStatuses.values()).filter(s => s === 'running').length
	);

	failedCount = $derived(
		Array.from(this.bucketStatuses.values()).filter(s => s === 'failed').length
	);

	progress = $derived(
		this.buckets.length > 0
			? (this.completedCount / this.buckets.length) * 100
			: 0
	);

	/**
	 * Set buckets
	 */
	setBuckets(buckets: BucketInfo[]) {
		this.buckets = buckets;
		// Initialize statuses
		for (const bucket of buckets) {
			if (!this.bucketStatuses.has(bucket.bucket_type)) {
				this.bucketStatuses.set(bucket.bucket_type, 'idle');
			}
		}
	}

	/**
	 * Set bucket status
	 */
	setBucketStatus(bucketType: BucketType, status: BucketStatus) {
		this.bucketStatuses.set(bucketType, status);
	}

	/**
	 * Set bucket execution
	 */
	setBucketExecution(bucketType: BucketType, execution: BucketExecution) {
		this.bucketExecutions.set(bucketType, execution);
	}

	/**
	 * Add command result
	 */
	addCommandResult(result: CommandResult) {
		this.commandResults = [...this.commandResults, result];
	}

	/**
	 * Select a bucket
	 */
	selectBucket(bucketType: BucketType | null) {
		this.selectedBucket = bucketType;
	}

	/**
	 * Start running all buckets
	 */
	startRunAll() {
		this.isRunningAll = true;
		for (const bucket of this.buckets) {
			this.bucketStatuses.set(bucket.bucket_type, 'idle');
		}
	}

	/**
	 * Stop running all buckets
	 */
	stopRunAll() {
		this.isRunningAll = false;
	}

	/**
	 * Reset all bucket statuses
	 */
	resetStatuses() {
		for (const bucket of this.buckets) {
			this.bucketStatuses.set(bucket.bucket_type, 'idle');
		}
		this.bucketExecutions.clear();
		this.commandResults = [];
	}

	/**
	 * Get bucket info
	 */
	getBucket(bucketType: BucketType): BucketInfo | undefined {
		return this.buckets.find(b => b.bucket_type === bucketType);
	}
}

export const diagnosticsState = new DiagnosticsState();
