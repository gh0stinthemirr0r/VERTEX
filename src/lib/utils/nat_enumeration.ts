/**
 * NAT Enumeration Utilities
 * 
 * Helper functions and utilities for the NAT Enumeration feature
 * including IP validation, formatting, and common operations.
 * 
 * @version 2.0.0
 */

import type { 
  Proto, 
  PacketHint, 
  NatEnumerationResult,
  EnumerationHistoryEntry,
  ValidationResult,
  EnumerationFilter
} from '$lib/types/nat_enumeration';

// ============================================================================
// IP ADDRESS UTILITIES
// ============================================================================

/**
 * Validates an IPv4 address
 */
export function isValidIPv4(ip: string): boolean {
  const ipv4Regex = /^((25[0-5]|(2[0-4]|1\d|[1-9]|)\d)\.?\b){4}$/;
  return ipv4Regex.test(ip);
}

/**
 * Validates an IPv6 address
 */
export function isValidIPv6(ip: string): boolean {
  const ipv6Regex = /^(([0-9a-fA-F]{1,4}:){7,7}[0-9a-fA-F]{1,4}|([0-9a-fA-F]{1,4}:){1,7}:|([0-9a-fA-F]{1,4}:){1,6}:[0-9a-fA-F]{1,4}|([0-9a-fA-F]{1,4}:){1,5}(:[0-9a-fA-F]{1,4}){1,2}|([0-9a-fA-F]{1,4}:){1,4}(:[0-9a-fA-F]{1,4}){1,3}|([0-9a-fA-F]{1,4}:){1,3}(:[0-9a-fA-F]{1,4}){1,4}|([0-9a-fA-F]{1,4}:){1,2}(:[0-9a-fA-F]{1,4}){1,5}|[0-9a-fA-F]{1,4}:((:[0-9a-fA-F]{1,4}){1,6})|:((:[0-9a-fA-F]{1,4}){1,7}|:)|fe80:(:[0-9a-fA-F]{0,4}){0,4}%[0-9a-zA-Z]{1,}|::(ffff(:0{1,4}){0,1}:){0,1}((25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])\.){3,3}(25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])|([0-9a-fA-F]{1,4}:){1,4}:((25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9])\.){3,3}(25[0-5]|(2[0-4]|1{0,1}[0-9]){0,1}[0-9]))$/;
  return ipv6Regex.test(ip);
}

/**
 * Validates an IP address (IPv4 or IPv6)
 */
export function isValidIP(ip: string): boolean {
  return isValidIPv4(ip) || isValidIPv6(ip);
}

/**
 * Checks if an IP is in a private range (RFC 1918)
 */
export function isPrivateIP(ip: string): boolean {
  const parts = ip.split('.').map(Number);
  if (parts.length !== 4) return false;
  
  // 10.0.0.0/8
  if (parts[0] === 10) return true;
  // 172.16.0.0/12
  if (parts[0] === 172 && parts[1] >= 16 && parts[1] <= 31) return true;
  // 192.168.0.0/16
  if (parts[0] === 192 && parts[1] === 168) return true;
  // Loopback 127.0.0.0/8
  if (parts[0] === 127) return true;
  
  return false;
}

/**
 * Checks if an IP is a multicast address
 */
export function isMulticastIP(ip: string): boolean {
  const parts = ip.split('.').map(Number);
  if (parts.length !== 4) return false;
  return parts[0] >= 224 && parts[0] <= 239;
}

/**
 * Gets the IP class (A, B, C, D, E)
 */
export function getIPClass(ip: string): string {
  const parts = ip.split('.').map(Number);
  if (parts.length !== 4) return 'Invalid';
  
  const firstOctet = parts[0];
  if (firstOctet < 128) return 'A';
  if (firstOctet < 192) return 'B';
  if (firstOctet < 224) return 'C';
  if (firstOctet < 240) return 'D (Multicast)';
  return 'E (Reserved)';
}

/**
 * Extracts subnet from an IP address
 */
export function getSubnet(ip: string, mask: number = 24): string {
  const parts = ip.split('.').map(Number);
  if (parts.length !== 4) return ip;
  
  const binaryIP = parts.map(p => p.toString(2).padStart(8, '0')).join('');
  const subnetBinary = binaryIP.substring(0, mask).padEnd(32, '0');
  
  const octets = [];
  for (let i = 0; i < 4; i++) {
    octets.push(parseInt(subnetBinary.substring(i * 8, (i + 1) * 8), 2));
  }
  
  return `${octets.join('.')}/${mask}`;
}

// ============================================================================
// PORT UTILITIES
// ============================================================================

/**
 * Validates a port number
 */
export function isValidPort(port: number): boolean {
  return Number.isInteger(port) && port >= 1 && port <= 65535;
}

/**
 * Checks if a port is in the well-known range
 */
export function isWellKnownPort(port: number): boolean {
  return port >= 1 && port <= 1023;
}

/**
 * Gets common service name for a port
 */
export function getPortServiceName(port: number, proto: 'tcp' | 'udp' = 'tcp'): string {
  const services: Record<string, string> = {
    '20': 'FTP Data',
    '21': 'FTP',
    '22': 'SSH',
    '23': 'Telnet',
    '25': 'SMTP',
    '53': 'DNS',
    '67': 'DHCP Server',
    '68': 'DHCP Client',
    '80': 'HTTP',
    '88': 'Kerberos',
    '110': 'POP3',
    '123': 'NTP',
    '143': 'IMAP',
    '161': 'SNMP',
    '162': 'SNMP Trap',
    '389': 'LDAP',
    '443': 'HTTPS',
    '445': 'SMB',
    '465': 'SMTPS',
    '514': 'Syslog',
    '636': 'LDAPS',
    '993': 'IMAPS',
    '995': 'POP3S',
    '1433': 'SQL Server',
    '1521': 'Oracle',
    '3306': 'MySQL',
    '3389': 'RDP',
    '5432': 'PostgreSQL',
    '5900': 'VNC',
    '6379': 'Redis',
    '8080': 'HTTP Alt',
    '8443': 'HTTPS Alt',
    '27017': 'MongoDB'
  };
  
  return services[port.toString()] || 'Unknown';
}

// ============================================================================
// PROTOCOL UTILITIES
// ============================================================================

/**
 * Formats protocol for display
 */
export function formatProtocol(proto: Proto): string {
  if (typeof proto === 'string') {
    return proto.toUpperCase();
  }
  return `OTHER(${proto.Other})`;
}

/**
 * Gets protocol number
 */
export function getProtocolNumber(proto: Proto): number {
  if (typeof proto === 'string') {
    const numbers: Record<string, number> = {
      'Tcp': 6,
      'Udp': 17,
      'Icmp': 1
    };
    return numbers[proto] || 0;
  }
  return proto.Other;
}

/**
 * Gets protocol description
 */
export function getProtocolDescription(proto: Proto): string {
  if (typeof proto === 'string') {
    const descriptions: Record<string, string> = {
      'Tcp': 'Transmission Control Protocol - Connection-oriented, reliable delivery',
      'Udp': 'User Datagram Protocol - Connectionless, fast but unreliable',
      'Icmp': 'Internet Control Message Protocol - Network diagnostics and error reporting'
    };
    return descriptions[proto] || 'Unknown protocol';
  }
  return `Custom protocol number ${proto.Other}`;
}

// ============================================================================
// TIME & DURATION UTILITIES
// ============================================================================

/**
 * Formats duration in milliseconds to human-readable string
 */
export function formatDuration(ms: number): string {
  if (ms < 1000) return `${ms}ms`;
  if (ms < 60000) return `${(ms / 1000).toFixed(2)}s`;
  const mins = Math.floor(ms / 60000);
  const secs = ((ms % 60000) / 1000).toFixed(0);
  return `${mins}m ${secs}s`;
}

/**
 * Formats timestamp to relative time
 */
export function formatRelativeTime(timestamp: string | Date): string {
  const now = new Date();
  const then = new Date(timestamp);
  const diffMs = now.getTime() - then.getTime();
  const diffMins = Math.floor(diffMs / 60000);
  const diffHours = Math.floor(diffMs / 3600000);
  const diffDays = Math.floor(diffMs / 86400000);
  
  if (diffMins < 1) return 'Just now';
  if (diffMins < 60) return `${diffMins}m ago`;
  if (diffHours < 24) return `${diffHours}h ago`;
  if (diffDays < 7) return `${diffDays}d ago`;
  if (diffDays < 30) return `${Math.floor(diffDays / 7)}w ago`;
  return then.toLocaleDateString();
}

/**
 * Formats timestamp to ISO date string
 */
export function formatISODate(timestamp: string | Date): string {
  const date = new Date(timestamp);
  return date.toISOString().split('T')[0];
}

/**
 * Formats timestamp to local date/time string
 */
export function formatLocalDateTime(timestamp: string | Date): string {
  const date = new Date(timestamp);
  return date.toLocaleString();
}

// ============================================================================
// VALIDATION UTILITIES
// ============================================================================

/**
 * Validates a complete packet hint
 */
export function validatePacketHint(hint: Partial<PacketHint>): ValidationResult {
  const errors: string[] = [];
  const warnings: string[] = [];
  const suggestions: string[] = [];

  // Required fields
  if (!hint.device_id || hint.device_id <= 0) {
    errors.push('Device is required');
  }

  if (!hint.scope?.trim()) {
    errors.push('Scope is required');
  }

  if (!hint.from_zone?.trim()) {
    errors.push('From zone is required');
  }

  if (!hint.to_zone?.trim()) {
    errors.push('Destination zone is required');
  }

  if (!hint.src_ip?.trim()) {
    errors.push('Source IP is required');
  } else if (!isValidIP(hint.src_ip)) {
    errors.push('Source IP format is invalid');
  } else if (isPrivateIP(hint.src_ip) && hint.scope === 'post') {
    warnings.push('Using private source IP with post-NAT scope may not yield expected results');
  }

  if (!hint.dst_ip?.trim()) {
    errors.push('Destination IP is required');
  } else if (!isValidIP(hint.dst_ip)) {
    errors.push('Destination IP format is invalid');
  }

  if (!hint.proto) {
    errors.push('Protocol is required');
  }

  // Port validation
  if (hint.proto === 'Tcp' || hint.proto === 'Udp') {
    if (hint.dport !== undefined && hint.dport !== null) {
      if (!isValidPort(hint.dport)) {
        errors.push('Port must be between 1 and 65535');
      } else if (isWellKnownPort(hint.dport)) {
        suggestions.push(`Port ${hint.dport} (${getPortServiceName(hint.dport)}) is a well-known port`);
      }
    } else {
      suggestions.push('Consider specifying a destination port for more accurate analysis');
    }
  }

  // ICMP-specific
  if (hint.proto === 'Icmp' && hint.dport) {
    warnings.push('Destination port is not applicable for ICMP protocol');
  }

  return {
    valid: errors.length === 0,
    errors,
    warnings,
    suggestions
  };
}

// ============================================================================
// FILTER UTILITIES
// ============================================================================

/**
 * Filters history entries based on filter configuration
 */
export function filterHistory(
  history: EnumerationHistoryEntry[],
  filter: EnumerationFilter
): EnumerationHistoryEntry[] {
  return history.filter(entry => {
    // Protocol filter
    if (filter.protocols?.length) {
      if (!filter.protocols.includes(entry.hint.proto)) return false;
    }
    
    // Port range filter
    if (filter.portRange && entry.hint.dport) {
      if (entry.hint.dport < filter.portRange.min || 
          entry.hint.dport > filter.portRange.max) {
        return false;
      }
    }
    
    // Zone filter
    if (filter.zones?.length) {
      if (!filter.zones.includes(entry.hint.from_zone)) return false;
    }
    
    // Date range filter
    if (filter.dateRange) {
      const entryDate = new Date(entry.timestamp);
      const start = new Date(filter.dateRange.start);
      const end = new Date(filter.dateRange.end);
      if (entryDate < start || entryDate > end) return false;
    }
    
    // Status filter
    if (filter.status?.length) {
      if (!filter.status.includes(entry.status)) return false;
    }
    
    // Tags filter
    if (filter.tags?.length) {
      if (!entry.tags?.some(tag => filter.tags!.includes(tag))) return false;
    }
    
    // Search query
    if (filter.searchQuery) {
      const query = filter.searchQuery.toLowerCase();
      const searchableText = [
        entry.hint.src_ip,
        entry.hint.dst_ip,
        entry.hint.from_zone,
        entry.result.nat.rule_name,
        entry.result.sec.rule_name,
        entry.notes,
        ...(entry.tags || [])
      ].join(' ').toLowerCase();
      if (!searchableText.includes(query)) return false;
    }
    
    // Favorites only
    if (filter.favoritesOnly && !entry.isFavorite) return false;
    
    // NAT matched only
    if (filter.natMatchedOnly && !entry.result.nat.matched) return false;
    
    // Security matched only
    if (filter.secMatchedOnly && !entry.result.sec.matched) return false;
    
    return true;
  });
}

// ============================================================================
// EXPORT UTILITIES
// ============================================================================

/**
 * Generates a safe filename from a string
 */
export function generateSafeFilename(name: string, extension: string): string {
  const safeName = name
    .toLowerCase()
    .replace(/[^a-z0-9]/g, '-')
    .replace(/-+/g, '-')
    .replace(/^-|-$/g, '');
  
  const timestamp = new Date().toISOString().replace(/[:.]/g, '-');
  return `${safeName}-${timestamp}.${extension}`;
}

/**
 * Downloads content as a file
 */
export function downloadFile(content: string, filename: string, mimeType: string): void {
  const blob = new Blob([content], { type: mimeType });
  const url = URL.createObjectURL(blob);
  const link = document.createElement('a');
  link.href = url;
  link.download = filename;
  document.body.appendChild(link);
  link.click();
  document.body.removeChild(link);
  URL.revokeObjectURL(url);
}

/**
 * Copies text to clipboard
 */
export async function copyToClipboard(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch (error) {
    console.error('Failed to copy to clipboard:', error);
    return false;
  }
}

// ============================================================================
// ID GENERATION
// ============================================================================

/**
 * Generates a unique ID
 */
export function generateId(prefix: string = 'id'): string {
  return `${prefix}-${Date.now()}-${Math.random().toString(36).substr(2, 9)}`;
}

/**
 * Generates a short hash from a string
 */
export function hashString(str: string): string {
  let hash = 0;
  for (let i = 0; i < str.length; i++) {
    const char = str.charCodeAt(i);
    hash = ((hash << 5) - hash) + char;
    hash = hash & hash;
  }
  return Math.abs(hash).toString(36);
}

// ============================================================================
// COLOR UTILITIES
// ============================================================================

/**
 * Gets status color classes
 */
export function getStatusColors(status: 'success' | 'error' | 'warning' | 'info'): {
  text: string;
  bg: string;
  border: string;
} {
  const colors = {
    success: { text: 'text-green-400', bg: 'bg-green-500/10', border: 'border-green-500/30' },
    error: { text: 'text-red-400', bg: 'bg-red-500/10', border: 'border-red-500/30' },
    warning: { text: 'text-amber-400', bg: 'bg-amber-500/10', border: 'border-amber-500/30' },
    info: { text: 'text-blue-400', bg: 'bg-blue-500/10', border: 'border-blue-500/30' }
  };
  return colors[status];
}

/**
 * Gets severity color classes
 */
export function getSeverityColors(severity: 'critical' | 'warning' | 'info'): {
  text: string;
  bg: string;
  border: string;
} {
  const colors = {
    critical: { text: 'text-red-500', bg: 'bg-red-500/10', border: 'border-red-500/30' },
    warning: { text: 'text-amber-400', bg: 'bg-amber-500/10', border: 'border-amber-500/30' },
    info: { text: 'text-blue-400', bg: 'bg-blue-500/10', border: 'border-blue-500/30' }
  };
  return colors[severity];
}

// ============================================================================
// STATISTICS UTILITIES
// ============================================================================

/**
 * Calculates statistics from history entries
 */
export function calculateStatistics(history: EnumerationHistoryEntry[]): {
  total: number;
  successful: number;
  errors: number;
  warnings: number;
  successRate: number;
  avgDuration: number;
  natMatchRate: number;
  secMatchRate: number;
} {
  const total = history.length;
  
  if (total === 0) {
    return {
      total: 0,
      successful: 0,
      errors: 0,
      warnings: 0,
      successRate: 0,
      avgDuration: 0,
      natMatchRate: 0,
      secMatchRate: 0
    };
  }
  
  const successful = history.filter(e => e.status === 'success').length;
  const errors = history.filter(e => e.status === 'error').length;
  const warnings = history.filter(e => e.status === 'warning').length;
  
  const avgDuration = Number((history.reduce((sum, e) => sum + e.duration, 0) / total).toFixed(2));
  
  const natMatches = history.filter(e => e.result.nat.matched).length;
  const secMatches = history.filter(e => e.result.sec.matched).length;
  
  return {
    total,
    successful,
    errors,
    warnings,
    successRate: (successful / total) * 100,
    avgDuration,
    natMatchRate: (natMatches / total) * 100,
    secMatchRate: (secMatches / total) * 100
  };
}

// ============================================================================
// DEEP LINKING UTILITIES
// ============================================================================

/**
 * Builds a deep link URL for an enumeration
 */
export function buildDeepLink(hint: Partial<PacketHint>, autoRun: boolean = false): string {
  const params = new URLSearchParams();
  
  if (hint.src_ip) params.set('src', hint.src_ip);
  if (hint.dst_ip) params.set('dst', hint.dst_ip);
  if (hint.dport) params.set('port', hint.dport.toString());
  if (hint.proto) params.set('proto', typeof hint.proto === 'string' ? hint.proto : 'Other');
  if (hint.from_zone) params.set('zone', hint.from_zone);
  if (hint.scope) params.set('scope', hint.scope);
  if (autoRun) params.set('autorun', 'true');
  
  return `/troubleshoot?${params.toString()}`;
}

/**
 * Parses a deep link URL into a packet hint
 */
export function parseDeepLink(url: string): Partial<PacketHint> | null {
  try {
    const urlObj = new URL(url, window.location.origin);
    const params = urlObj.searchParams;
    
    return {
      src_ip: params.get('src') || undefined,
      dst_ip: params.get('dst') || undefined,
      dport: params.get('port') ? parseInt(params.get('port')!) : undefined,
      proto: (params.get('proto') as Proto) || undefined,
      from_zone: params.get('zone') || undefined,
      scope: params.get('scope') || 'pre'
    };
  } catch {
    return null;
  }
}

// ============================================================================
// DEBOUNCE UTILITY
// ============================================================================

/**
 * Creates a debounced version of a function
 */
export function debounce<T extends (...args: unknown[]) => unknown>(
  func: T,
  wait: number
): (...args: Parameters<T>) => void {
  let timeout: ReturnType<typeof setTimeout> | null = null;
  
  return (...args: Parameters<T>) => {
    if (timeout) clearTimeout(timeout);
    timeout = setTimeout(() => func(...args), wait);
  };
}

/**
 * Creates a throttled version of a function
 */
export function throttle<T extends (...args: unknown[]) => unknown>(
  func: T,
  limit: number
): (...args: Parameters<T>) => void {
  let inThrottle = false;
  
  return (...args: Parameters<T>) => {
    if (!inThrottle) {
      func(...args);
      inThrottle = true;
      setTimeout(() => (inThrottle = false), limit);
    }
  };
}

