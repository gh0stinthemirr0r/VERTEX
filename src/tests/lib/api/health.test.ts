import { describe, it, expect, vi, beforeEach } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import {
  healthCheck,
  healthPing,
  getVersionInfo,
  formatUptime,
  formatMemory,
  getStatusColor,
} from '$lib/api/health';

const mockInvoke = vi.mocked(invoke);

describe('health API', () => {
  beforeEach(() => {
    mockInvoke.mockReset();
  });

  it('calls the registered Tauri health commands', async () => {
    mockInvoke.mockResolvedValueOnce('pong');
    expect(await healthPing()).toBe('pong');
    expect(mockInvoke).toHaveBeenLastCalledWith('health_ping');

    mockInvoke.mockResolvedValueOnce({ status: 'healthy', checks: [] });
    expect((await healthCheck()).status).toBe('healthy');
    expect(mockInvoke).toHaveBeenLastCalledWith('health_check');

    mockInvoke.mockResolvedValueOnce({ version: '1.0.0', name: 'vertex' });
    expect((await getVersionInfo()).version).toBe('1.0.0');
    expect(mockInvoke).toHaveBeenLastCalledWith('get_version_info');
  });

  it('formats uptime, memory, and status colors correctly', () => {
    expect(formatUptime(0)).toBe('0s');
    expect(formatUptime(90061)).toBe('1d 1h 1m 1s');
    expect(formatMemory(512)).toBe('512 MB');
    expect(formatMemory(2048)).toBe('2.0 GB');
    expect(getStatusColor('healthy')).toBe('#00ffaa');
    expect(getStatusColor('degraded')).toBe('#ffaa00');
    expect(getStatusColor('unhealthy')).toBe('#ff3366');
  });
});
