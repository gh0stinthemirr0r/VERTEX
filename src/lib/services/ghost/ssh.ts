/**
 * GHOST SSH Service
 *
 * Frontend service for SSH session management.
 * Calls the ghost_* prefixed Tauri commands.
 */

import type { SSHSession } from './types';

// Helper to check if we're in Tauri context
async function getTauriInvoke() {
  if (typeof window !== 'undefined' && '__TAURI__' in window) {
    const { invoke } = await import('@tauri-apps/api/core');
    return invoke;
  }
  return null;
}

// SSH service
export const ghostSshService = {
  async connect(connectionId: string): Promise<string | null> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      const sessionId = await invoke<string>('ghost_connect_ssh', { connectionId });
      return sessionId;
    } catch (e) {
      console.error('Failed to connect:', e);
      throw e;
    }
  },

  async disconnect(sessionId: string): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('ghost_disconnect_ssh', { sessionId });
    } catch (e) {
      console.error('Failed to disconnect:', e);
      throw e;
    }
  },

  async sendInput(sessionId: string, data: string): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('ghost_send_input', { sessionId, data });
    } catch (e) {
      console.error('Failed to send input:', e);
      throw e;
    }
  },

  async resize(sessionId: string, cols: number, rows: number): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('ghost_resize_terminal', { sessionId, cols, rows });
    } catch (e) {
      console.error('Failed to resize terminal:', e);
      throw e;
    }
  },

  async getActiveSessions(): Promise<SSHSession[]> {
    const invoke = await getTauriInvoke();
    if (!invoke) return [];

    try {
      const sessions = await invoke<any[]>('ghost_get_active_sessions');
      return sessions.map(mapSession);
    } catch (e) {
      console.error('Failed to get active sessions:', e);
      throw e;
    }
  }
};

// Event listener setup for SSH events
export async function setupGhostSshEventListeners(
  onOutput: (connectionId: string, data: string) => void,
  onDisconnect: (connectionId: string, sessionId: string) => void
): Promise<() => void> {
  if (typeof window === 'undefined' || !('__TAURI__' in window)) {
    return () => {};
  }

  const { listen } = await import('@tauri-apps/api/event');

  const unlistenOutput = await listen<[string, string]>('ghost-ssh-output', (event) => {
    const [connectionId, data] = event.payload;
    onOutput(connectionId, data);
  });

  const unlistenDisconnect = await listen<[string, string]>('ghost-ssh-disconnected', (event) => {
    const [connectionId, sessionId] = event.payload;
    onDisconnect(connectionId, sessionId);
  });

  return () => {
    unlistenOutput();
    unlistenDisconnect();
  };
}

function mapSession(raw: any): SSHSession {
  return {
    id: raw.id,
    connectionId: raw.connection_id,
    connectionName: raw.connection_name,
    host: raw.host,
    connectedAt: raw.connected_at,
    isConnected: raw.is_connected,
    logPath: raw.log_path
  };
}
