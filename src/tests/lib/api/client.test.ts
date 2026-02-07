import { describe, it, expect, vi, beforeEach } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import {
  apiClient,
  apiCall,
  apiCallSafe,
  apiCallWithRetry,
  apiCallWithCircuitBreaker,
  resetCircuitBreaker,
  getCircuitBreakerStatus,
  isTauri,
} from '$lib/api/client';

const mockInvoke = vi.mocked(invoke);

describe('api client', () => {
  beforeEach(() => {
    mockInvoke.mockReset();
    resetCircuitBreaker('cbtest_op');
  });

  it('detects Tauri environment from mocked window.__TAURI__', () => {
    expect(isTauri()).toBe(true);
  });

  it('invokes regular commands directly via Tauri invoke', async () => {
    mockInvoke.mockResolvedValueOnce({ ok: true });
    const res = await apiClient.invoke('health_ping');
    expect(res).toEqual({ ok: true });
    expect(mockInvoke).toHaveBeenCalledWith('health_ping', undefined);
  });

  it('apiCallSafe returns success and error envelopes', async () => {
    mockInvoke.mockResolvedValueOnce('pong');
    expect(await apiCallSafe('health_ping')).toEqual({ success: true, data: 'pong' });

    const errSpy = vi.spyOn(console, 'error').mockImplementation(() => {});
    mockInvoke.mockRejectedValueOnce(new Error('boom'));
    const failed = await apiCallSafe('health_ping');
    expect(failed.success).toBe(false);
    expect(failed.error?.error).toBe('boom');
    errSpy.mockRestore();
  });

  it('apiCallWithRetry retries retryable errors and succeeds', async () => {
    const errSpy = vi.spyOn(console, 'error').mockImplementation(() => {});
    const warnSpy = vi.spyOn(console, 'warn').mockImplementation(() => {});
    mockInvoke
      .mockRejectedValueOnce(new Error('network timeout'))
      .mockResolvedValueOnce('recovered');

    const res = await apiCallWithRetry('retry_cmd', {}, { maxRetries: 2, initialDelay: 100 });
    expect(res).toBe('recovered');
    expect(mockInvoke).toHaveBeenCalledTimes(2);
    errSpy.mockRestore();
    warnSpy.mockRestore();
  });

  it('circuit breaker opens after repeated retryable failures and resets cleanly', async () => {
    const errSpy = vi.spyOn(console, 'error').mockImplementation(() => {});
    for (let i = 0; i < 5; i++) {
      mockInvoke.mockRejectedValueOnce(new Error('connection unavailable'));
      await expect(apiCallWithCircuitBreaker('cbtest_op')).rejects.toThrow('connection unavailable');
    }
    expect(getCircuitBreakerStatus()['cbtest']?.state).toBe('open');
    await expect(apiCallWithCircuitBreaker('cbtest_op')).rejects.toThrow(/Circuit breaker open/);
    resetCircuitBreaker('cbtest_op');
    expect(getCircuitBreakerStatus()['cbtest']?.state).toBe('closed');
    errSpy.mockRestore();
  });

  it('routes /api/ paths through cntrl-router instead of direct invoke', async () => {
    const res = await apiCall('/api/pa/pending-changes');
    expect(res).toEqual({ has_pending: false });
    expect(mockInvoke).not.toHaveBeenCalled();
  });
});
