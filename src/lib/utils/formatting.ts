/**
 * Format bytes to human-readable size
 */
export function formatBytes(bytes: number, decimals = 2): string {
	if (bytes === 0) return '0 Bytes';

	const k = 1024;
	const dm = decimals < 0 ? 0 : decimals;
	const sizes = ['Bytes', 'KB', 'MB', 'GB', 'TB', 'PB'];

	const i = Math.floor(Math.log(bytes) / Math.log(k));

	return `${parseFloat((bytes / Math.pow(k, i)).toFixed(dm))} ${sizes[i]}`;
}

/**
 * Format duration in seconds to human-readable string
 */
export function formatDuration(seconds: number): string {
	if (seconds < 60) {
		return `${seconds}s`;
	}
	if (seconds < 3600) {
		const mins = Math.floor(seconds / 60);
		const secs = seconds % 60;
		return secs > 0 ? `${mins}m ${secs}s` : `${mins}m`;
	}
	const hours = Math.floor(seconds / 3600);
	const mins = Math.floor((seconds % 3600) / 60);
	return mins > 0 ? `${hours}h ${mins}m` : `${hours}h`;
}

/**
 * Format milliseconds to human-readable string
 */
export function formatMs(ms: number): string {
	if (ms < 1000) {
		return `${ms}ms`;
	}
	return formatDuration(Math.floor(ms / 1000));
}

/**
 * Format timestamp to locale string
 */
export function formatTimestamp(timestamp: string | Date, options?: Intl.DateTimeFormatOptions): string {
	const date = typeof timestamp === 'string' ? new Date(timestamp) : timestamp;
	const defaultOptions: Intl.DateTimeFormatOptions = {
		month: 'short',
		day: 'numeric',
		hour: '2-digit',
		minute: '2-digit'
	};
	return date.toLocaleString('en-US', options || defaultOptions);
}

/**
 * Format timestamp to time only
 */
export function formatTime(timestamp: string | Date): string {
	const date = typeof timestamp === 'string' ? new Date(timestamp) : timestamp;
	return date.toLocaleTimeString('en-US', {
		hour: '2-digit',
		minute: '2-digit',
		second: '2-digit'
	});
}

/**
 * Format timestamp to relative time (e.g., "2 minutes ago")
 */
export function formatRelativeTime(timestamp: string | Date): string {
	const date = typeof timestamp === 'string' ? new Date(timestamp) : timestamp;
	const now = new Date();
	const diffMs = now.getTime() - date.getTime();
	const diffSecs = Math.floor(diffMs / 1000);
	const diffMins = Math.floor(diffSecs / 60);
	const diffHours = Math.floor(diffMins / 60);
	const diffDays = Math.floor(diffHours / 24);

	if (diffSecs < 60) {
		return 'just now';
	}
	if (diffMins < 60) {
		return `${diffMins} minute${diffMins > 1 ? 's' : ''} ago`;
	}
	if (diffHours < 24) {
		return `${diffHours} hour${diffHours > 1 ? 's' : ''} ago`;
	}
	if (diffDays < 7) {
		return `${diffDays} day${diffDays > 1 ? 's' : ''} ago`;
	}
	return formatTimestamp(date);
}

/**
 * Format number with thousand separators
 */
export function formatNumber(num: number): string {
	return num.toLocaleString('en-US');
}

/**
 * Format percentage
 */
export function formatPercent(value: number, decimals = 0): string {
	return `${value.toFixed(decimals)}%`;
}

/**
 * Truncate text with ellipsis
 */
export function truncate(text: string, maxLength: number): string {
	if (text.length <= maxLength) return text;
	return `${text.slice(0, maxLength - 3)}...`;
}

/**
 * Capitalize first letter
 */
export function capitalize(text: string): string {
	if (!text) return '';
	return text.charAt(0).toUpperCase() + text.slice(1).toLowerCase();
}

/**
 * Convert camelCase or PascalCase to Title Case
 */
export function toTitleCase(text: string): string {
	return text
		.replace(/([A-Z])/g, ' $1')
		.replace(/^./, (str) => str.toUpperCase())
		.trim();
}

/**
 * Get severity color CSS variable
 */
export function getSeverityColor(severity: string): string {
	const colors: Record<string, string> = {
		Critical: 'var(--severity-critical)',
		High: 'var(--severity-high)',
		Medium: 'var(--severity-medium)',
		Low: 'var(--severity-low)',
		Info: 'var(--severity-info)'
	};
	return colors[severity] || 'var(--text-secondary)';
}

/**
 * Get tier color CSS variable
 */
export function getTierColor(tier: number): string {
	const colors: Record<number, string> = {
		1: 'var(--tier-1-color)',
		2: 'var(--tier-2-color)',
		3: 'var(--tier-3-color)',
		4: 'var(--tier-4-color)',
		5: 'var(--tier-5-color)',
		6: 'var(--tier-6-color)',
		7: 'var(--tier-7-color)',
		8: 'var(--tier-8-color)'
	};
	return colors[tier] || 'var(--neon-cyan)';
}

/**
 * Get grade color CSS variable
 */
export function getGradeColor(grade: string): string {
	const colors: Record<string, string> = {
		'A': 'var(--neon-green)',
		'B': 'var(--neon-cyan)',
		'C': 'var(--neon-yellow)',
		'D': 'var(--neon-orange)',
		'F': 'var(--neon-red)'
	};
	return colors[grade] || 'var(--text-secondary)';
}
