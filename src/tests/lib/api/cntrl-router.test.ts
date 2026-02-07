import { describe, it, expect, vi, beforeEach } from 'vitest';
import { invoke } from '@tauri-apps/api/core';
import { executeRestCall, isRestPath, listKnownRestPaths } from '$lib/api/cntrl-router';

const mockInvoke = vi.mocked(invoke);

function assertCamelCaseKeys(obj: Record<string, unknown>, label: string): void {
  for (const key of Object.keys(obj)) {
    expect(key, `${label} sent non-camelCase key '${key}'`).not.toContain('_');
  }
}

describe('cntrl-router', () => {
  beforeEach(() => {
    mockInvoke.mockReset();
    mockInvoke.mockResolvedValue({});
  });

  it('recognises /api/ paths only', () => {
    expect(isRestPath('/api/pa/system-info')).toBe(true);
    expect(isRestPath('/api/logs/query')).toBe(true);
    expect(isRestPath('cntrl_get_panorama_info')).toBe(false);
    expect(isRestPath('')).toBe(false);
  });

  it('exposes known routes including exact, derived, and pattern routes', () => {
    const known = listKnownRestPaths();
    expect(known.length).toBeGreaterThan(60);
    expect(known).toContain('/api/pa/timewarp/replay');
    expect(known).toContain('/api/pa/route-sentry/analysis');
  });

  describe('derived defaults (no invoke)', () => {
    it.each([
      ['/api/pa/license-usage', { used: 0, capacity: 0 }],
      ['/api/pa/commit-time', { commit_time: null }],
      ['/api/pa/pending-changes', { has_pending: false }],
      ['/api/a-account/credential', null],
      ['/api/a-account/credential/cred-1/validate', { valid: false }],
    ])('%s returns default without invoking Tauri', async (path, expected) => {
      const res = await executeRestCall(path, 'get');
      expect(res).toEqual(expected);
      expect(mockInvoke).not.toHaveBeenCalled();
    });
  });

  describe('Syslog & Logr routing and normalization', () => {
    it('dispatches /api/logs/query by logType with camelCase args', async () => {
      mockInvoke.mockResolvedValueOnce([{ id: '1' }]);
      const res = await executeRestCall('/api/logs/query?connectionId=conn-1', 'post', {
        logType: 'threat',
        queryFilter: 'severity eq critical',
        limit: 50,
      });
      expect(res).toEqual([{ id: '1' }]);
      expect(mockInvoke).toHaveBeenCalledWith('cntrl_search_threat_logs', {
        connectionId: 'conn-1',
        query: 'severity eq critical',
        limit: 50,
      });
    });

    it('unwraps live logs object into bare array', async () => {
      mockInvoke.mockResolvedValueOnce({ logs: [{ msg: 'a' }], count: 1 });
      const res = await executeRestCall('/api/logr/logs/live?limit=500', 'get');
      expect(res).toEqual([{ msg: 'a' }]);
      expect(mockInvoke).toHaveBeenCalledWith('cntrl_logr_logs_live', { limit: 500 });
    });

    it('routes /api/logs/query to system logs', async () => {
      mockInvoke.mockResolvedValueOnce([]);
      await executeRestCall('/api/logs/query', 'post', { logType: 'system' });
      expect(mockInvoke).toHaveBeenCalledWith('cntrl_search_system_logs', {
        query: '',
        limit: 100,
      });
    });
  });

  describe('Timewarp routes + fetch-style unwrapping + ID_ROUTES normalizers', () => {
    it('unwraps fetch-style JSON body for snapshot create', async () => {
      mockInvoke.mockResolvedValueOnce({ id: 'snap-1' });
      await executeRestCall('/api/pa/timewarp/snapshots/create?connectionId=c1', 'post', {
        method: 'POST',
        body: JSON.stringify({ type: 'manual', description: 'pre-change' }),
        headers: { 'Content-Type': 'application/json' },
      });
      expect(mockInvoke).toHaveBeenCalledWith('cntrl_create_config_snapshot', {
        connectionId: 'c1',
        name: 'manual',
        description: 'pre-change',
      });
    });

    it('unwraps fetch-style PUT method on apiCall for snapshot lock', async () => {
      await executeRestCall('/api/pa/timewarp/snapshots/snap-42/lock', 'get', {
        method: 'PUT',
        body: JSON.stringify({ locked: true }),
        headers: { 'Content-Type': 'application/json' },
      });
      expect(mockInvoke).toHaveBeenCalledWith('cntrl_lock_config_snapshot', {
        id: 'snap-42',
        locked: true,
        reason: null,
      });
    });

    it('maps DELETE snapshot to cntrl_delete_config_snapshot', async () => {
      await executeRestCall('/api/pa/timewarp/snapshots/snap-42', 'delete');
      expect(mockInvoke).toHaveBeenCalledWith('cntrl_delete_config_snapshot', { id: 'snap-42' });
    });

    it('maps GET snapshot to cntrl_get_config_snapshot', async () => {
      await executeRestCall('/api/pa/timewarp/snapshots/snap-42', 'get');
      expect(mockInvoke).toHaveBeenCalledWith('cntrl_get_config_snapshot', { id: 'snap-42' });
    });

    it('maps annotations using content field', async () => {
      await executeRestCall('/api/pa/timewarp/snapshots/snap-42/annotations', 'post', {
        method: 'POST',
        body: JSON.stringify({ content: 'Before maintenance' }),
      });
      expect(mockInvoke).toHaveBeenCalledWith('cntrl_annotate_config_snapshot', {
        id: 'snap-42',
        annotation: 'Before maintenance',
      });
    });

    it('normalizes compare and drift responses to expose .diff and .drift', async () => {
      mockInvoke.mockResolvedValueOnce({ summary: { total_changes: 2 } });
      const cmp = await executeRestCall<Record<string, unknown>>(
        '/api/pa/timewarp/compare/s1/s2',
        'get'
      );
      expect(cmp['diff']).toEqual({ summary: { total_changes: 2 } });

      mockInvoke.mockResolvedValueOnce({ drift_items: [] });
      const drift = await executeRestCall<Record<string, unknown>>(
        '/api/pa/timewarp/drift/s1',
        'get'
      );
      expect(drift['drift']).toEqual({ drift_items: [] });
    });

    it('maps replay, rollback plan, execute, and status', async () => {
      await executeRestCall('/api/pa/timewarp/replay', 'post', {
        method: 'POST',
        body: JSON.stringify({ timestamp: '2026-01-01T00:00:00Z' }),
      });
      expect(mockInvoke).toHaveBeenCalledWith('cntrl_replay_config_snapshot', {
        timestamp: '2026-01-01T00:00:00Z',
      });

      mockInvoke.mockResolvedValueOnce({ id: 'plan-9', status: 'ready' });
      const planRes = await executeRestCall<Record<string, unknown>>(
        '/api/pa/timewarp/rollback/plan',
        'get',
        {
          method: 'POST',
          body: JSON.stringify({ target_snapshot_id: 's1', strategy: 'selective' }),
        }
      );
      expect(mockInvoke).toHaveBeenCalledWith('cntrl_generate_rollback_plan', {
        targetId: 's1',
        currentId: null,
        strategy: 'selective',
      });
      expect(planRes['plan']).toEqual({ id: 'plan-9', status: 'ready' });

      await executeRestCall('/api/pa/timewarp/rollback/plan-9/execute', 'post');
      expect(mockInvoke).toHaveBeenCalledWith('cntrl_restore_config', {
        planId: 'plan-9',
        version: 'plan-9',
      });

      mockInvoke.mockResolvedValueOnce({ id: 'plan-9', status: 'completed' });
      const statusRes = await executeRestCall<Record<string, unknown>>(
        '/api/pa/timewarp/rollback/plan-9/status',
        'get'
      );
      expect(mockInvoke).toHaveBeenCalledWith('cntrl_get_rollback_status', { planId: 'plan-9' });
      expect(statusRes['plan']).toEqual({ id: 'plan-9', status: 'completed' });
    });

    it('normalizes snapshot export into a Blob', async () => {
      mockInvoke.mockResolvedValueOnce({ content: '{"hello":"world"}' });
      const res = await executeRestCall<Blob>('/api/pa/timewarp/snapshots/s1/export', 'get');
      expect(res).toBeInstanceOf(Blob);
      expect(res.size).toBeGreaterThan(0);
    });
  });

  describe('Connections, HA, Policy Forge, Specter, Session Oracle, User-ID', () => {
    it('dispatches connection CRUD/test/active to pagen_* with camelCase id', async () => {
      await executeRestCall('/api/connections', 'get');
      expect(mockInvoke).toHaveBeenLastCalledWith('pagen_list_connections', {});

      await executeRestCall('/api/connections/conn-1/test', 'post');
      expect(mockInvoke).toHaveBeenLastCalledWith('pagen_validate_connection', { id: 'conn-1' });

      await executeRestCall('/api/connections/conn-1/active', 'post');
      expect(mockInvoke).toHaveBeenLastCalledWith('pagen_set_default', { id: 'conn-1' });

      await executeRestCall('/api/connections/conn-1', 'delete');
      expect(mockInvoke).toHaveBeenLastCalledWith('pagen_delete_connection', { id: 'conn-1' });

      await executeRestCall('/api/connections/conn-1', 'put', { name: 'Prod FW' });
      expect(mockInvoke).toHaveBeenLastCalledWith('pagen_update_connection', {
        id: 'conn-1',
        name: 'Prod FW',
      });
    });

    it('dispatches HA lifecycle routes with camelCase connectionId & deviceSerial', async () => {
      const cases: ReadonlyArray<[string, string]> = [
        ['/api/pa/ha/failover', 'cntrl_ha_failover'],
        ['/api/pa/ha/suspend', 'cntrl_ha_suspend'],
        ['/api/pa/ha/resume', 'cntrl_ha_resume'],
        ['/api/pa/ha/make-active', 'cntrl_ha_make_active'],
      ];
      for (const [path, cmd] of cases) {
        await executeRestCall(path, 'post', { panorama_connection_id: 'p1', serial: '012345' });
        const [, sentArgs] = mockInvoke.mock.calls.at(-1) as [string, Record<string, unknown>];
        expect(mockInvoke.mock.calls.at(-1)?.[0]).toBe(cmd);
        assertCamelCaseKeys(sentArgs, path);
        expect(sentArgs).toEqual({ connectionId: 'p1', deviceSerial: '012345' });
      }
    });

    it('routes /api/pa/route-sentry/analysis to the real engine', async () => {
      await executeRestCall('/api/pa/route-sentry/analysis?connectionId=p1', 'get');
      expect(mockInvoke).toHaveBeenCalledWith('cntrl_route_sentry_analysis', {
        connectionId: 'p1',
        deviceSerials: undefined,
      });
    });

    it('routes Policy Forge transformation sets with camelCase keys', async () => {
      await executeRestCall('/api/pa/policy-forge/transformation-sets/ts-1/transformations/t-2', 'delete');
      expect(mockInvoke).toHaveBeenLastCalledWith('forge_remove_transformation', {
        setId: 'ts-1',
        transformationId: 't-2',
      });

      await executeRestCall('/api/pa/policy-forge/transformation-sets/ts-1/merge', 'post', {
        sourceId: 'ts-2',
      });
      expect(mockInvoke).toHaveBeenLastCalledWith('forge_merge_transformation_sets', {
        id: 'ts-1',
        sourceId: 'ts-2',
      });
    });

    it('defaults deviceGroup to shared for policy/object routes', async () => {
      await executeRestCall('/api/pa/policies/security?connectionId=p1', 'get');
      expect(mockInvoke).toHaveBeenLastCalledWith('cntrl_get_security_rules', {
        connectionId: 'p1',
        deviceGroup: 'shared',
      });
    });

    it('returns null gracefully for truly unmapped paths', async () => {
      const warnSpy = vi.spyOn(console, 'warn').mockImplementation(() => {});
      const res = await executeRestCall('/api/does/not/exist', 'get');
      expect(res).toBeNull();
      expect(mockInvoke).not.toHaveBeenCalled();
      warnSpy.mockRestore();
    });
  });
});
