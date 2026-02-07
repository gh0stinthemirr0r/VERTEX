// GHOSTXFER - Formatting Utilities
// Provides consistent formatting for sizes, dates, durations, and more

/**
 * Format bytes into human-readable size
 */
export function formatSize(bytes: number, decimals = 1): string {
	if (bytes === 0) return '0 B';
	if (bytes < 0) return '-' + formatSize(-bytes, decimals);

	const k = 1024;
	const sizes = ['B', 'KB', 'MB', 'GB', 'TB', 'PB'];
	const i = Math.floor(Math.log(bytes) / Math.log(k));

	if (i === 0) return bytes + ' B';
	return (bytes / Math.pow(k, i)).toFixed(decimals) + ' ' + sizes[i];
}

/**
 * Format bytes into size with full precision for tooltips
 */
export function formatSizeExact(bytes: number): string {
	return bytes.toLocaleString() + ' bytes';
}

/**
 * Format transfer speed (bytes per second)
 */
export function formatSpeed(bytesPerSecond: number): string {
	if (bytesPerSecond <= 0) return '0 B/s';
	return formatSize(bytesPerSecond) + '/s';
}

/**
 * Format duration in milliseconds to human-readable string
 */
export function formatDuration(ms: number): string {
	if (ms < 1000) return ms + 'ms';

	const seconds = Math.floor(ms / 1000);
	const minutes = Math.floor(seconds / 60);
	const hours = Math.floor(minutes / 60);
	const days = Math.floor(hours / 24);

	if (days > 0) {
		return `${days}d ${hours % 24}h`;
	}
	if (hours > 0) {
		return `${hours}h ${minutes % 60}m`;
	}
	if (minutes > 0) {
		return `${minutes}m ${seconds % 60}s`;
	}
	return `${seconds}s`;
}

/**
 * Format remaining time for transfers
 */
export function formatETA(bytesRemaining: number, bytesPerSecond: number): string {
	if (bytesPerSecond <= 0) return '--:--';

	const secondsRemaining = Math.ceil(bytesRemaining / bytesPerSecond);

	if (secondsRemaining < 60) {
		return `${secondsRemaining}s`;
	}

	const minutes = Math.floor(secondsRemaining / 60);
	const seconds = secondsRemaining % 60;

	if (minutes < 60) {
		return `${minutes}:${seconds.toString().padStart(2, '0')}`;
	}

	const hours = Math.floor(minutes / 60);
	const remainingMinutes = minutes % 60;

	return `${hours}:${remainingMinutes.toString().padStart(2, '0')}:${seconds.toString().padStart(2, '0')}`;
}

/**
 * Format a date relative to now (e.g., "2 hours ago")
 */
export function formatRelativeTime(date: Date | string): string {
	const now = new Date();
	const then = typeof date === 'string' ? new Date(date) : date;
	const diffMs = now.getTime() - then.getTime();

	const seconds = Math.floor(diffMs / 1000);
	const minutes = Math.floor(seconds / 60);
	const hours = Math.floor(minutes / 60);
	const days = Math.floor(hours / 24);
	const weeks = Math.floor(days / 7);
	const months = Math.floor(days / 30);
	const years = Math.floor(days / 365);

	if (seconds < 60) return 'just now';
	if (minutes < 60) return `${minutes} minute${minutes !== 1 ? 's' : ''} ago`;
	if (hours < 24) return `${hours} hour${hours !== 1 ? 's' : ''} ago`;
	if (days < 7) return `${days} day${days !== 1 ? 's' : ''} ago`;
	if (weeks < 4) return `${weeks} week${weeks !== 1 ? 's' : ''} ago`;
	if (months < 12) return `${months} month${months !== 1 ? 's' : ''} ago`;
	return `${years} year${years !== 1 ? 's' : ''} ago`;
}

/**
 * Format a date in a consistent format
 */
export function formatDate(date: Date | string, format: 'short' | 'medium' | 'long' = 'medium'): string {
	const d = typeof date === 'string' ? new Date(date) : date;

	switch (format) {
		case 'short':
			return d.toLocaleDateString();
		case 'long':
			return d.toLocaleString();
		case 'medium':
		default:
			return d.toLocaleDateString() + ' ' + d.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' });
	}
}

/**
 * Format a timestamp string from backend (ISO format)
 */
export function formatTimestamp(timestamp: string | null | undefined): string {
	if (!timestamp) return '-';
	try {
		return formatDate(timestamp, 'medium');
	} catch {
		return timestamp;
	}
}

/**
 * Format a file path for display (truncate if too long)
 */
export function formatPath(path: string, maxLength = 50): string {
	if (path.length <= maxLength) return path;

	// Try to keep the filename visible
	const parts = path.replace(/\\/g, '/').split('/');
	const filename = parts.pop() || '';

	if (filename.length >= maxLength - 3) {
		return '...' + filename.slice(-(maxLength - 3));
	}

	const remaining = maxLength - filename.length - 4; // 4 for ".../"
	const dirPath = parts.join('/');

	if (dirPath.length <= remaining) {
		return dirPath + '/' + filename;
	}

	return '.../' + dirPath.slice(-remaining) + '/' + filename;
}

/**
 * Format a percentage
 */
export function formatPercent(value: number, decimals = 1): string {
	return value.toFixed(decimals) + '%';
}

/**
 * Format a number with thousands separators
 */
export function formatNumber(n: number): string {
	return n.toLocaleString();
}

/**
 * Format file count with proper pluralization
 */
export function formatFileCount(count: number, singular = 'file', plural = 'files'): string {
	return `${formatNumber(count)} ${count === 1 ? singular : plural}`;
}

/**
 * Truncate text with ellipsis
 */
export function truncate(text: string, maxLength: number): string {
	if (text.length <= maxLength) return text;
	return text.slice(0, maxLength - 3) + '...';
}

/**
 * Get file extension from path
 */
export function getExtension(path: string): string {
	const parts = path.split('.');
	if (parts.length < 2) return '';
	return parts.pop()?.toLowerCase() || '';
}

/**
 * Get filename from path
 */
export function getFilename(path: string): string {
	const normalized = path.replace(/\\/g, '/');
	const parts = normalized.split('/');
	return parts.pop() || path;
}

/**
 * Get directory from path
 */
export function getDirectory(path: string): string {
	const normalized = path.replace(/\\/g, '/');
	const parts = normalized.split('/');
	parts.pop();
	return parts.join('/') || '/';
}

/**
 * Join paths correctly
 */
export function joinPath(...parts: string[]): string {
	return parts
		.map((part, i) => {
			if (i === 0) return part.replace(/\/+$/, '');
			return part.replace(/^\/+|\/+$/g, '');
		})
		.filter(Boolean)
		.join('/');
}
