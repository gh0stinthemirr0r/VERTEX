/**
 * GHOST Connections Store
 *
 * Svelte stores for managing SSH connections and groups.
 */

import { writable, derived, get } from 'svelte/store';
import type { Connection, ConnectionGroup, ConnectionInput, GroupInput } from '$lib/services/ghost';
import { ghostConnectionService } from '$lib/services/ghost';

// Connection stores
export const ghostConnections = writable<Connection[]>([]);
export const ghostGroups = writable<ConnectionGroup[]>([]);
export const ghostSelectedConnection = writable<Connection | null>(null);
export const ghostIsLoading = writable(false);
export const ghostError = writable<string | null>(null);

// Search and filter
export const ghostSearchQuery = writable('');
export const ghostSelectedGroupId = writable<string | null>(null);

// Derived stores
export const ghostFilteredConnections = derived(
  [ghostConnections, ghostSearchQuery, ghostSelectedGroupId],
  ([$connections, $searchQuery, $selectedGroupId]) => {
    let filtered = $connections;

    // Filter by group
    if ($selectedGroupId) {
      filtered = filtered.filter(c => c.groupId === $selectedGroupId);
    }

    // Filter by search query
    if ($searchQuery) {
      const query = $searchQuery.toLowerCase();
      filtered = filtered.filter(
        c =>
          c.name.toLowerCase().includes(query) ||
          c.host.toLowerCase().includes(query) ||
          c.username.toLowerCase().includes(query) ||
          c.notes?.toLowerCase().includes(query)
      );
    }

    return filtered;
  }
);

// Connections by group
export const ghostConnectionsByGroup = derived(
  [ghostConnections, ghostGroups],
  ([$connections, $groups]) => {
    const byGroup = new Map<string | null, Connection[]>();

    // Initialize with null for ungrouped
    byGroup.set(null, []);

    // Initialize groups
    for (const group of $groups) {
      byGroup.set(group.id, []);
    }

    // Assign connections to groups
    for (const conn of $connections) {
      const groupId = conn.groupId || null;
      const existing = byGroup.get(groupId) || [];
      byGroup.set(groupId, [...existing, conn]);
    }

    return byGroup;
  }
);

// Recently used connections
export const ghostRecentConnections = derived(ghostConnections, ($connections) => {
  return [...$connections]
    .filter(c => c.lastConnectedAt)
    .sort((a, b) => {
      const aDate = a.lastConnectedAt ? new Date(a.lastConnectedAt).getTime() : 0;
      const bDate = b.lastConnectedAt ? new Date(b.lastConnectedAt).getTime() : 0;
      return bDate - aDate;
    })
    .slice(0, 5);
});

// Actions
export async function loadGhostConnections(): Promise<void> {
  console.log('loadGhostConnections called');
  ghostIsLoading.set(true);
  ghostError.set(null);

  try {
    console.log('Calling ghostConnectionService.getConnections()...');
    const connList = await ghostConnectionService.getConnections();
    console.log('Got connections:', connList.length);

    console.log('Calling ghostConnectionService.getConnectionGroups()...');
    const groupList = await ghostConnectionService.getConnectionGroups();
    console.log('Got groups:', groupList.length);

    ghostConnections.set(connList);
    ghostGroups.set(groupList);
    console.log('Connections loaded successfully');
  } catch (e) {
    console.error('Failed to load connections:', e);
    ghostError.set(e instanceof Error ? e.message : 'Failed to load connections');
    // Set empty arrays on error to prevent UI from breaking
    ghostConnections.set([]);
    ghostGroups.set([]);
  } finally {
    ghostIsLoading.set(false);
  }
}

export async function saveGhostConnection(input: ConnectionInput): Promise<Connection | null> {
  ghostIsLoading.set(true);
  ghostError.set(null);

  try {
    const saved = await ghostConnectionService.saveConnection(input);

    // Update store
    ghostConnections.update(conns => {
      const index = conns.findIndex(c => c.id === saved.id);
      if (index >= 0) {
        conns[index] = saved;
        return [...conns];
      }
      return [...conns, saved];
    });

    return saved;
  } catch (e) {
    ghostError.set(e instanceof Error ? e.message : 'Failed to save connection');
    console.error('Failed to save connection:', e);
    return null;
  } finally {
    ghostIsLoading.set(false);
  }
}

export async function deleteGhostConnection(id: string): Promise<boolean> {
  ghostIsLoading.set(true);
  ghostError.set(null);

  try {
    await ghostConnectionService.deleteConnection(id);

    ghostConnections.update(conns => conns.filter(c => c.id !== id));

    // Clear selection if deleted
    ghostSelectedConnection.update(selected =>
      selected?.id === id ? null : selected
    );

    return true;
  } catch (e) {
    ghostError.set(e instanceof Error ? e.message : 'Failed to delete connection');
    console.error('Failed to delete connection:', e);
    return false;
  } finally {
    ghostIsLoading.set(false);
  }
}

export async function saveGhostGroup(input: GroupInput): Promise<ConnectionGroup | null> {
  try {
    const saved = await ghostConnectionService.saveConnectionGroup(input);

    ghostGroups.update(grps => {
      const index = grps.findIndex(g => g.id === saved.id);
      if (index >= 0) {
        grps[index] = saved;
        return [...grps];
      }
      return [...grps, saved];
    });

    return saved;
  } catch (e) {
    ghostError.set(e instanceof Error ? e.message : 'Failed to save group');
    console.error('Failed to save group:', e);
    return null;
  }
}

export async function deleteGhostGroup(id: string): Promise<boolean> {
  try {
    await ghostConnectionService.deleteConnectionGroup(id);

    ghostGroups.update(grps => grps.filter(g => g.id !== id));

    // Clear group filter if deleted
    ghostSelectedGroupId.update(selected =>
      selected === id ? null : selected
    );

    return true;
  } catch (e) {
    ghostError.set(e instanceof Error ? e.message : 'Failed to delete group');
    console.error('Failed to delete group:', e);
    return false;
  }
}

export function selectGhostConnection(connection: Connection | null): void {
  ghostSelectedConnection.set(connection);
}

export async function duplicateGhostConnection(id: string): Promise<Connection | null> {
  ghostIsLoading.set(true);
  ghostError.set(null);

  try {
    // Get the connection to duplicate
    const currentConnections = get(ghostConnections);
    const connection = currentConnections.find(c => c.id === id);
    if (!connection) {
      ghostError.set('Connection not found');
      return null;
    }

    // Create a duplicate with a new name
    const duplicateInput: ConnectionInput = {
      name: `${connection.name} (Copy)`,
      host: connection.host,
      port: connection.port,
      username: connection.username,
      authType: connection.authType,
      privateKeyPath: connection.privateKeyPath,
      groupId: connection.groupId,
      jumpHostId: connection.jumpHostId,
      startupCommand: connection.startupCommand,
      environmentVars: connection.environmentVars,
      colorTag: connection.colorTag,
      notes: connection.notes,
      algorithmPreferences: connection.algorithmPreferences,
      compatProfile: connection.compatProfile,
      legacyNxosTagged: connection.legacyNxosTagged,
      allowLegacyFallback: connection.allowLegacyFallback,
      refuseLegacyCrypto: connection.refuseLegacyCrypto
    };

    const duplicated = await saveGhostConnection(duplicateInput);
    return duplicated;
  } catch (e) {
    ghostError.set(e instanceof Error ? e.message : 'Failed to duplicate connection');
    console.error('Failed to duplicate connection:', e);
    return null;
  } finally {
    ghostIsLoading.set(false);
  }
}
