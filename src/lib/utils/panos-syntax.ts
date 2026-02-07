// ═══════════════════════════════════════════════════════════════════════════
// PAN-OS Output Syntax Highlighting
// ═══════════════════════════════════════════════════════════════════════════

import { DEFAULT_SYNTAX_THEME, type PanOsSyntaxTheme } from '$lib/types/overwatch';

// Token types
type TokenType =
	| 'command-verb'
	| 'command-noun'
	| 'command-modifier'
	| 'ip-address'
	| 'subnet'
	| 'mac-address'
	| 'number'
	| 'percentage'
	| 'status-up'
	| 'status-down'
	| 'status-warning'
	| 'critical-keyword'
	| 'warning-keyword'
	| 'info-keyword'
	| 'separator'
	| 'table-header'
	| 'timestamp'
	| 'pipe'
	| 'section-header'
	| 'counter-name'
	| 'counter-value'
	| 'text';

interface Token {
	type: TokenType;
	value: string;
	start: number;
	end: number;
}

// Pattern definitions
const PATTERNS = {
	// IP addresses (IPv4 and IPv6)
	ipv4: /\b(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\b/g,
	ipv6: /\b(?:[0-9a-fA-F]{1,4}:){7}[0-9a-fA-F]{1,4}\b|\b(?:[0-9a-fA-F]{1,4}:){1,7}:\b|\b(?:[0-9a-fA-F]{1,4}:){1,6}:[0-9a-fA-F]{1,4}\b/g,

	// Subnet notation
	subnet: /\/(?:3[0-2]|[12]?[0-9])\b/g,

	// MAC addresses
	macAddress: /\b(?:[0-9a-fA-F]{2}:){5}[0-9a-fA-F]{2}\b|\b(?:[0-9a-fA-F]{2}-){5}[0-9a-fA-F]{2}\b/g,

	// Percentages
	percentage: /\b\d+(?:\.\d+)?%/g,

	// Numbers (with units)
	numberWithUnit: /\b\d+(?:\.\d+)?(?:\s*(?:KB|MB|GB|TB|kbps|Mbps|Gbps|ms|s|min|hr|day)s?)\b/gi,
	number: /\b\d+(?:\.\d+)?\b/g,

	// Timestamps
	timestamp: /\b\d{4}[-/]\d{2}[-/]\d{2}(?:\s+\d{2}:\d{2}(?::\d{2})?)?\b/g,
	time: /\b\d{2}:\d{2}(?::\d{2})?\b/g,

	// Status keywords
	statusUp: /\b(?:up|active|enabled|yes|true|connected|established|functional|synced?|running|pass(?:ed)?|ok|success(?:ful)?)\b/gi,
	statusDown: /\b(?:down|inactive|disabled|no|false|disconnected|failed|error|non[_-]?functional|not[_-]?synced?|stopped|fail(?:ed)?)\b/gi,
	statusWarning: /\b(?:warning|degraded|pending|tentative|initial|limited|partial)\b/gi,

	// Critical/warning keywords
	criticalKeyword: /\b(?:critical|emergency|fatal|danger|blocked|dropped|discarded|overflow|exhausted|depleted)\b/gi,
	warningKeyword: /\b(?:warn(?:ing)?|caution|attention|notice|exceeded|threshold|high|elevated)\b/gi,
	infoKeyword: /\b(?:info(?:rmation)?|note|debug|trace)\b/gi,

	// PAN-OS command verbs
	commandVerb: /^(?:show|set|delete|edit|request|debug|test|run|configure|commit|load|save|export|import|clear|monitor)\b/i,

	// PAN-OS command nouns
	commandNoun: /\b(?:system|session|interface|routing|high-availability|counter|global|running|resource-monitor|license|vpn|ipsec|tunnel|zone|policy|rule|object|address|service|application|user|log|threat|traffic|config|certificate|vsys|template|device|panorama|wildfire|globalprotect|gateway|portal)\b/gi,

	// Command modifiers
	commandModifier: /\b(?:filter|match|delta|last|all|detail|wide|brief|summary|count|statistics|info|state|status|route|arp|neighbor|peer|member|entry|rule|name|id|from|to|source|destination|where|grep|less|more|head|tail)\b/gi,

	// Section headers (lines ending with colon or all caps)
	sectionHeader: /^[A-Z][A-Za-z\s]+:$/gm,

	// Table separators
	tableSeparator: /^[-=+]+$/gm,
	dashLine: /^-{3,}$/gm,

	// Pipe character (PAN-OS filter)
	pipe: /\|/g,

	// Counter names (snake_case identifiers)
	counterName: /\b[a-z][a-z0-9]*(?:_[a-z0-9]+)+\b/g
};

// PAN-OS command verbs for detection
const COMMAND_VERBS = [
	'show', 'set', 'delete', 'edit', 'request', 'debug',
	'test', 'run', 'configure', 'commit', 'load', 'save',
	'export', 'import', 'clear', 'monitor', 'less', 'tail'
];

/**
 * Tokenize a line of PAN-OS output
 */
function tokenizeLine(line: string): Token[] {
	const tokens: Token[] = [];
	const matches: { type: TokenType; match: RegExpMatchArray }[] = [];

	// Check if this is a command line
	const isCommand = COMMAND_VERBS.some(v =>
		line.trim().toLowerCase().startsWith(v + ' ') || line.trim().toLowerCase() === v
	);

	// Collect all pattern matches
	const addMatches = (pattern: RegExp, type: TokenType) => {
		const regex = new RegExp(pattern.source, pattern.flags);
		let match;
		while ((match = regex.exec(line)) !== null) {
			matches.push({ type, match });
		}
	};

	// Order matters - more specific patterns first
	addMatches(PATTERNS.timestamp, 'timestamp');
	addMatches(PATTERNS.time, 'timestamp');
	addMatches(PATTERNS.macAddress, 'mac-address');
	addMatches(PATTERNS.ipv4, 'ip-address');
	addMatches(PATTERNS.subnet, 'subnet');
	addMatches(PATTERNS.percentage, 'percentage');
	addMatches(PATTERNS.numberWithUnit, 'number');

	if (isCommand) {
		addMatches(PATTERNS.commandVerb, 'command-verb');
		addMatches(PATTERNS.commandNoun, 'command-noun');
		addMatches(PATTERNS.commandModifier, 'command-modifier');
	} else {
		addMatches(PATTERNS.counterName, 'counter-name');
	}

	addMatches(PATTERNS.statusUp, 'status-up');
	addMatches(PATTERNS.statusDown, 'status-down');
	addMatches(PATTERNS.statusWarning, 'status-warning');
	addMatches(PATTERNS.criticalKeyword, 'critical-keyword');
	addMatches(PATTERNS.warningKeyword, 'warning-keyword');
	addMatches(PATTERNS.infoKeyword, 'info-keyword');
	addMatches(PATTERNS.pipe, 'pipe');
	addMatches(PATTERNS.number, 'number');

	// Check for section headers
	if (PATTERNS.sectionHeader.test(line)) {
		return [{ type: 'section-header', value: line, start: 0, end: line.length }];
	}

	// Check for table separators
	if (PATTERNS.tableSeparator.test(line) || PATTERNS.dashLine.test(line)) {
		return [{ type: 'separator', value: line, start: 0, end: line.length }];
	}

	// Sort matches by position, then by specificity (longer matches first)
	matches.sort((a, b) => {
		const posA = a.match.index ?? 0;
		const posB = b.match.index ?? 0;
		if (posA !== posB) return posA - posB;
		return b.match[0].length - a.match[0].length;
	});

	// Remove overlapping matches (keep first/longer)
	const filtered: typeof matches = [];
	for (const m of matches) {
		const start = m.match.index ?? 0;
		const end = start + m.match[0].length;
		const overlaps = filtered.some(f => {
			const fStart = f.match.index ?? 0;
			const fEnd = fStart + f.match[0].length;
			return !(end <= fStart || start >= fEnd);
		});
		if (!overlaps) {
			filtered.push(m);
		}
	}

	// Build token list with gaps filled as 'text'
	let pos = 0;
	for (const m of filtered.sort((a, b) => (a.match.index ?? 0) - (b.match.index ?? 0))) {
		const start = m.match.index ?? 0;
		const end = start + m.match[0].length;

		// Add text token for gap
		if (start > pos) {
			tokens.push({
				type: 'text',
				value: line.slice(pos, start),
				start: pos,
				end: start
			});
		}

		// Add matched token
		tokens.push({
			type: m.type,
			value: m.match[0],
			start,
			end
		});

		pos = end;
	}

	// Add remaining text
	if (pos < line.length) {
		tokens.push({
			type: 'text',
			value: line.slice(pos),
			start: pos,
			end: line.length
		});
	}

	return tokens.length > 0 ? tokens : [{ type: 'text', value: line, start: 0, end: line.length }];
}

/**
 * Get the CSS color for a token type
 */
function getTokenColor(type: TokenType, theme: PanOsSyntaxTheme = DEFAULT_SYNTAX_THEME): string {
	switch (type) {
		case 'command-verb': return theme.commandVerb;
		case 'command-noun': return theme.commandNoun;
		case 'command-modifier': return theme.commandModifier;
		case 'ip-address': return theme.ipAddress;
		case 'subnet': return theme.subnet;
		case 'mac-address': return theme.macAddress;
		case 'number': return theme.number;
		case 'percentage': return theme.percentage;
		case 'status-up': return theme.statusUp;
		case 'status-down': return theme.statusDown;
		case 'status-warning': return theme.statusWarning;
		case 'critical-keyword': return theme.criticalKeyword;
		case 'warning-keyword': return theme.warningKeyword;
		case 'info-keyword': return theme.infoKeyword;
		case 'separator': return theme.separator;
		case 'table-header': return theme.tableHeader;
		case 'timestamp': return theme.timestamp;
		case 'pipe': return theme.pipe;
		case 'section-header': return theme.sectionHeader;
		case 'counter-name': return theme.counterName;
		case 'counter-value': return theme.counterValue;
		default: return 'inherit';
	}
}

/**
 * Highlight PAN-OS output and return HTML
 */
export function highlightPanOsOutput(
	text: string | undefined | null,
	theme: PanOsSyntaxTheme = DEFAULT_SYNTAX_THEME
): string {
	// Guard against undefined/null input
	if (text == null) {
		return '';
	}
	const lines = text.split('\n');
	const highlightedLines: string[] = [];

	for (const line of lines) {
		const tokens = tokenizeLine(line);
		const parts = tokens.map(token => {
			const color = getTokenColor(token.type, theme);
			const escapedValue = escapeHtml(token.value);

			if (color === 'inherit' || token.type === 'text') {
				return escapedValue;
			}

			// Add font-weight for important tokens
			const bold = ['command-verb', 'status-up', 'status-down', 'critical-keyword', 'section-header']
				.includes(token.type);
			const style = `color: ${color}${bold ? '; font-weight: 600' : ''}`;

			return `<span style="${style}" data-token="${token.type}">${escapedValue}</span>`;
		});

		highlightedLines.push(parts.join(''));
	}

	return highlightedLines.join('\n');
}

/**
 * Escape HTML special characters
 */
function escapeHtml(text: string): string {
	return text
		.replace(/&/g, '&amp;')
		.replace(/</g, '&lt;')
		.replace(/>/g, '&gt;')
		.replace(/"/g, '&quot;')
		.replace(/'/g, '&#039;');
}

/**
 * Detect if text appears to be PAN-OS output
 */
export function isPanOsOutput(text: string): boolean {
	const indicators = [
		// Common PAN-OS response patterns
		/hostname:/i,
		/model:\s*PA-/i,
		/sw-version:/i,
		/num-active/i,
		/num-max/i,
		/pkt-buf-prot/i,
		/<response/i,
		/<result/i,
		/\bvsys\d+\b/i,
		/ethernet\d+\/\d+/i,
		/\bHA\s+state\b/i,
		/\bActive\/Passive\b/i,
		/GlobalProtect/i
	];

	return indicators.some(pattern => pattern.test(text));
}

/**
 * Analyze text for severity based on keywords
 */
export function analyzeSeverity(text: string): 'normal' | 'warning' | 'error' {
	const criticalPatterns = [
		/critical/i,
		/emergency/i,
		/fatal/i,
		/non[_-]?functional/i,
		/blocked/i,
		/dropped/i,
		/overflow/i,
		/exhausted/i,
		/pkt-buf-prot.*yes/i,
		/\bdown\b/i,
		/\bfailed?\b/i,
		/\berror\b/i
	];

	const warningPatterns = [
		/warning/i,
		/degraded/i,
		/pending/i,
		/tentative/i,
		/exceeded/i,
		/threshold/i,
		/high/i
	];

	if (criticalPatterns.some(p => p.test(text))) {
		return 'error';
	}

	if (warningPatterns.some(p => p.test(text))) {
		return 'warning';
	}

	return 'normal';
}

/**
 * Extract key-value pairs from PAN-OS output
 */
export function extractKeyValues(text: string): Record<string, string> {
	const result: Record<string, string> = {};

	// Pattern: key: value or key = value
	const kvPattern = /^\s*([a-zA-Z][a-zA-Z0-9_-]*)\s*[:=]\s*(.+?)\s*$/gm;
	let match;

	while ((match = kvPattern.exec(text)) !== null) {
		const key = match[1].toLowerCase().replace(/-/g, '_');
		const value = match[2].trim();
		result[key] = value;
	}

	return result;
}

/**
 * Parse table output into rows
 */
export function parseTableOutput(text: string): { headers: string[]; rows: string[][] } {
	const lines = text.split('\n').filter(l => l.trim());
	const result: { headers: string[]; rows: string[][] } = { headers: [], rows: [] };

	if (lines.length === 0) return result;

	// Find header line (usually has separator below or is all caps/title case)
	let headerIndex = -1;
	for (let i = 0; i < Math.min(5, lines.length); i++) {
		const nextLine = lines[i + 1] || '';
		// Check if next line is a separator
		if (/^[-=+\s]+$/.test(nextLine) && nextLine.length > 10) {
			headerIndex = i;
			break;
		}
		// Or if current line looks like a header
		if (/^[A-Z][A-Za-z\s]+(?:\s{2,}[A-Z][A-Za-z\s]+)+$/.test(lines[i])) {
			headerIndex = i;
			break;
		}
	}

	if (headerIndex >= 0) {
		// Split by multiple spaces
		result.headers = lines[headerIndex].split(/\s{2,}/).map(h => h.trim());

		// Parse data rows (skip separator if present)
		const dataStart = /^[-=+\s]+$/.test(lines[headerIndex + 1] || '') ? headerIndex + 2 : headerIndex + 1;

		for (let i = dataStart; i < lines.length; i++) {
			if (/^[-=+\s]+$/.test(lines[i])) continue; // Skip separators
			const cells = lines[i].split(/\s{2,}/).map(c => c.trim());
			if (cells.some(c => c.length > 0)) {
				result.rows.push(cells);
			}
		}
	}

	return result;
}
