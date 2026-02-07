/**
 * GHOST Sessions Store
 *
 * Svelte stores for managing active SSH sessions and terminal tabs.
 */

import { writable, derived, get } from 'svelte/store';
import type { SSHSession, TerminalTab } from '$lib/services/ghost';
import { ghostSshService } from '$lib/services/ghost';

// Session stores
export const ghostActiveSessions = writable<Map<string, SSHSession>>(new Map());
export const ghostSessionOutputs = writable<Map<string, string[]>>(new Map());

// Tab management
export const ghostTabs = writable<TerminalTab[]>([]);
export const ghostActiveTabId = writable<string | null>(null);

// Derived stores
export const ghostActiveTab = derived(
  [ghostTabs, ghostActiveTabId],
  ([$tabs, $activeTabId]) => $tabs.find(t => t.id === $activeTabId) || null
);

export const ghostActiveSession = derived(
  [ghostActiveTab, ghostActiveSessions],
  ([$activeTab, $activeSessions]) => {
    if (!$activeTab?.sessionId) return null;
    return $activeSessions.get($activeTab.sessionId) || null;
  }
);

export const ghostSessionCount = derived(ghostActiveSessions, ($sessions) => $sessions.size);

// Actions
export async function connectToGhostServer(connectionId: string, connectionName: string): Promise<string | null> {
  try {
    const sessionId = await ghostSshService.connect(connectionId);

    if (sessionId) {
      // Add session to store
      const session: SSHSession = {
        id: sessionId,
        connectionId,
        connectionName,
        host: '',
        connectedAt: new Date().toISOString(),
        isConnected: true
      };

      ghostActiveSessions.update(sessions => {
        const newSessions = new Map(sessions);
        newSessions.set(sessionId, session);
        return newSessions;
      });

      // Initialize output buffer
      ghostSessionOutputs.update(outputs => {
        const newOutputs = new Map(outputs);
        newOutputs.set(sessionId, []);
        return newOutputs;
      });

      // Create tab
      const tabId = crypto.randomUUID();
      const tab: TerminalTab = {
        id: tabId,
        sessionId,
        connectionId,
        title: connectionName,
        isActive: true
      };

      ghostTabs.update(t => {
        // Deactivate other tabs
        const updated = t.map(tab => ({ ...tab, isActive: false }));
        return [...updated, tab];
      });

      ghostActiveTabId.set(tabId);

      return sessionId;
    }

    return null;
  } catch (e) {
    console.error('Failed to connect:', e);
    throw e;
  }
}

export async function disconnectGhostSession(sessionId: string): Promise<void> {
  try {
    await ghostSshService.disconnect(sessionId);

    // Update session status
    ghostActiveSessions.update(sessions => {
      const session = sessions.get(sessionId);
      if (session) {
        const updated = { ...session, isConnected: false };
        const newSessions = new Map(sessions);
        newSessions.set(sessionId, updated);
        return newSessions;
      }
      return sessions;
    });
  } catch (e) {
    console.error('Failed to disconnect:', e);
  }
}

export function closeGhostSession(sessionId: string): void {
  // Remove session
  ghostActiveSessions.update(sessions => {
    const newSessions = new Map(sessions);
    newSessions.delete(sessionId);
    return newSessions;
  });

  // Remove output buffer
  ghostSessionOutputs.update(outputs => {
    const newOutputs = new Map(outputs);
    newOutputs.delete(sessionId);
    return newOutputs;
  });

  // Remove associated tab
  const currentTabs = get(ghostTabs);
  const tabToRemove = currentTabs.find(t => t.sessionId === sessionId);

  if (tabToRemove) {
    closeGhostTab(tabToRemove.id);
  }
}

export async function sendGhostInput(sessionId: string, data: string): Promise<void> {
  try {
    await ghostSshService.sendInput(sessionId, data);
  } catch (e) {
    console.error('Failed to send input:', e);
  }
}

export async function resizeGhostTerminal(sessionId: string, cols: number, rows: number): Promise<void> {
  try {
    await ghostSshService.resize(sessionId, cols, rows);
  } catch (e) {
    console.error('Failed to resize terminal:', e);
  }
}

// Maximum number of output chunks per session to prevent memory bloat
const MAX_OUTPUT_CHUNKS = 1000;
// Maximum total size of output per session (50MB)
const MAX_OUTPUT_SIZE_BYTES = 50 * 1024 * 1024;

export function appendGhostOutput(sessionId: string, data: string): void {
  ghostSessionOutputs.update(outputs => {
    const newOutputs = new Map(outputs);
    const existing = newOutputs.get(sessionId) || [];
    let updated = [...existing, data];

    // Trim old chunks if exceeding limit
    if (updated.length > MAX_OUTPUT_CHUNKS) {
      // Keep the most recent chunks
      updated = updated.slice(-MAX_OUTPUT_CHUNKS);
    }

    // Also check total size
    let totalSize = updated.reduce((acc, chunk) => acc + chunk.length, 0);
    while (totalSize > MAX_OUTPUT_SIZE_BYTES && updated.length > 1) {
      const removed = updated.shift();
      if (removed) {
        totalSize -= removed.length;
      }
    }

    newOutputs.set(sessionId, updated);
    return newOutputs;
  });
}

/**
 * Clear output buffer for a session
 */
export function clearGhostOutput(sessionId: string): void {
  ghostSessionOutputs.update(outputs => {
    const newOutputs = new Map(outputs);
    newOutputs.set(sessionId, []);
    return newOutputs;
  });
}

/**
 * Remove output buffer for a session (cleanup on disconnect)
 */
export function removeGhostOutput(sessionId: string): void {
  ghostSessionOutputs.update(outputs => {
    const newOutputs = new Map(outputs);
    newOutputs.delete(sessionId);
    return newOutputs;
  });
}

// Tab management
export function createGhostTab(title: string = 'New Tab'): string {
  const tabId = crypto.randomUUID();
  const tab: TerminalTab = {
    id: tabId,
    title,
    isActive: true
  };

  ghostTabs.update(t => {
    const updated = t.map(tab => ({ ...tab, isActive: false }));
    return [...updated, tab];
  });

  ghostActiveTabId.set(tabId);
  return tabId;
}

export function closeGhostTab(tabId: string): void {
  ghostTabs.update(t => {
    const index = t.findIndex(tab => tab.id === tabId);
    if (index === -1) return t;

    const newTabs = t.filter(tab => tab.id !== tabId);

    // If closing active tab, activate another
    const closingTab = t[index];
    if (closingTab.isActive && newTabs.length > 0) {
      const newActiveIndex = Math.min(index, newTabs.length - 1);
      newTabs[newActiveIndex].isActive = true;
      ghostActiveTabId.set(newTabs[newActiveIndex].id);
    } else if (newTabs.length === 0) {
      ghostActiveTabId.set(null);
    }

    return newTabs;
  });
}

export function activateGhostTab(tabId: string): void {
  ghostTabs.update(t =>
    t.map(tab => ({ ...tab, isActive: tab.id === tabId }))
  );
  ghostActiveTabId.set(tabId);
}

export function renameGhostTab(tabId: string, title: string): void {
  ghostTabs.update(t =>
    t.map(tab => tab.id === tabId ? { ...tab, title } : tab)
  );
}

// Handle SSH events
export function handleGhostSshOutput(connectionId: string, data: string): void {
  // Find session by connection ID and append output
  const sessions = get(ghostActiveSessions);
  for (const [sessionId, session] of sessions) {
    if (session.connectionId === connectionId) {
      appendGhostOutput(sessionId, data);
      break;
    }
  }
}

export function handleGhostSshDisconnect(connectionId: string, sessionId: string): void {
  ghostActiveSessions.update(sessions => {
    const session = sessions.get(sessionId);
    if (session) {
      const updated = { ...session, isConnected: false };
      const newSessions = new Map(sessions);
      newSessions.set(sessionId, updated);
      return newSessions;
    }
    return sessions;
  });
}
