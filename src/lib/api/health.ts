/**
 * VERTEX Health Check API
 *
 * Frontend API for application health monitoring.
 */

import { invoke } from '@tauri-apps/api/core';

export type HealthStatus = 'healthy' | 'degraded' | 'unhealthy';

export interface ServiceCheck {
  name: string;
  status: HealthStatus;
  latency_ms: number | null;
  message: string | null;
}

export interface SystemInfo {
  os: string;
  arch: string;
  memory_total_mb: number;
  memory_used_mb: number;
  memory_usage_percent: number;
  cpu_count: number;
}

export interface HealthCheckResult {
  status: HealthStatus;
  version: string;
  uptime_seconds: number;
  timestamp: string;
  checks: ServiceCheck[];
  system: SystemInfo;
}

export interface VersionInfo {
  version: string;
  name: string;
  description: string;
  authors: string;
  build_timestamp: string;
}

/**
 * Perform a comprehensive health check
 */
export async function healthCheck(): Promise<HealthCheckResult> {
  return invoke<HealthCheckResult>('health_check');
}

/**
 * Quick health ping
 */
export async function healthPing(): Promise<string> {
  return invoke<string>('health_ping');
}

/**
 * Get application version information
 */
export async function getVersionInfo(): Promise<VersionInfo> {
  return invoke<VersionInfo>('get_version_info');
}

/**
 * Format uptime in human-readable format
 */
export function formatUptime(seconds: number): string {
  const days = Math.floor(seconds / 86400);
  const hours = Math.floor((seconds % 86400) / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  const secs = seconds % 60;

  const parts: string[] = [];
  if (days > 0) parts.push(`${days}d`);
  if (hours > 0) parts.push(`${hours}h`);
  if (minutes > 0) parts.push(`${minutes}m`);
  if (secs > 0 || parts.length === 0) parts.push(`${secs}s`);

  return parts.join(' ');
}

/**
 * Format bytes to human-readable size
 */
export function formatMemory(mb: number): string {
  if (mb >= 1024) {
    return `${(mb / 1024).toFixed(1)} GB`;
  }
  return `${mb} MB`;
}

/**
 * Get status color for health status
 */
export function getStatusColor(status: HealthStatus): string {
  switch (status) {
    case 'healthy':
      return '#00ffaa';
    case 'degraded':
      return '#ffaa00';
    case 'unhealthy':
      return '#ff3366';
    default:
      return '#6b7280';
  }
}

export default {
  healthCheck,
  healthPing,
  getVersionInfo,
  formatUptime,
  formatMemory,
  getStatusColor
};
