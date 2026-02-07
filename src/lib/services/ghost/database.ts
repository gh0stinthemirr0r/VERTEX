/**
 * GHOST Database Service
 *
 * Frontend service for GHOST connection management.
 * Calls the ghost_* prefixed Tauri commands.
 */

import type {
  Connection,
  ConnectionGroup,
  ConnectionInput,
  GroupInput,
  ConnectionHistory,
  SerialPortInfo,
  DirectSerialConnectInput,
  SerialConnectionResult,
  SerialSession,
  ModemSignals,
  FocusedSessionInfo
} from './types';

// Helper to check if we're in Tauri context
async function getTauriInvoke() {
  if (typeof window !== 'undefined' && '__TAURI__' in window) {
    const { invoke } = await import('@tauri-apps/api/core');
    return invoke;
  }
  return null;
}

// Connection service
export const ghostConnectionService = {
  async initialize(): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) return;

    try {
      await invoke('ghost_initialize');
    } catch (e) {
      console.error('Failed to initialize GHOST:', e);
      throw e;
    }
  },

  async isInitialized(): Promise<boolean> {
    const invoke = await getTauriInvoke();
    if (!invoke) return false;

    try {
      return await invoke<boolean>('ghost_is_initialized');
    } catch (e) {
      console.error('Failed to check GHOST initialization:', e);
      return false;
    }
  },

  async getConnections(): Promise<Connection[]> {
    console.log('getConnections called');
    const invoke = await getTauriInvoke();
    if (!invoke) {
      console.log('No Tauri invoke available, returning empty array');
      return [];
    }

    try {
      console.log('Invoking ghost_get_connections...');
      const connections = await invoke<any[]>('ghost_get_connections');
      console.log('Got connections from backend:', connections?.length || 0);
      return connections.map(mapConnection);
    } catch (e) {
      console.error('Failed to get connections:', e);
      // Return empty array instead of throwing to prevent UI crash
      return [];
    }
  },

  async getConnection(id: string): Promise<Connection | null> {
    const invoke = await getTauriInvoke();
    if (!invoke) return null;

    try {
      const connection = await invoke<any>('ghost_get_connection', { id });
      return connection ? mapConnection(connection) : null;
    } catch (e) {
      console.error('Failed to get connection:', e);
      throw e;
    }
  },

  async saveConnection(input: ConnectionInput): Promise<Connection> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      const connection = await invoke<any>('ghost_save_connection', {
        connection: mapConnectionInput(input)
      });
      return mapConnection(connection);
    } catch (e) {
      console.error('Failed to save connection:', e);
      throw e;
    }
  },

  async deleteConnection(id: string): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('ghost_delete_connection', { id });
    } catch (e) {
      console.error('Failed to delete connection:', e);
      throw e;
    }
  },

  async getConnectionGroups(): Promise<ConnectionGroup[]> {
    console.log('getConnectionGroups called');
    const invoke = await getTauriInvoke();
    if (!invoke) {
      console.log('No Tauri invoke available, returning empty array');
      return [];
    }

    try {
      console.log('Invoking ghost_get_connection_groups...');
      const groups = await invoke<any[]>('ghost_get_connection_groups');
      console.log('Got groups from backend:', groups?.length || 0);
      return groups.map(mapGroup);
    } catch (e) {
      console.error('Failed to get connection groups:', e);
      // Return empty array instead of throwing to prevent UI crash
      return [];
    }
  },

  async saveConnectionGroup(input: GroupInput): Promise<ConnectionGroup> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      const group = await invoke<any>('ghost_save_connection_group', {
        group: mapGroupInput(input)
      });
      return mapGroup(group);
    } catch (e) {
      console.error('Failed to save connection group:', e);
      throw e;
    }
  },

  async deleteConnectionGroup(id: string): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('ghost_delete_connection_group', { id });
    } catch (e) {
      console.error('Failed to delete connection group:', e);
      throw e;
    }
  },

  async getConnectionHistory(
    connectionId?: string,
    limit?: number
  ): Promise<ConnectionHistory[]> {
    const invoke = await getTauriInvoke();
    if (!invoke) return [];

    try {
      const history = await invoke<any[]>('ghost_get_connection_history', {
        connectionId,
        limit
      });
      return history.map(mapHistory);
    } catch (e) {
      console.error('Failed to get connection history:', e);
      throw e;
    }
  },

  async exportConnections(password: string): Promise<string> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      return await invoke<string>('ghost_export_connections', { password });
    } catch (e) {
      console.error('Failed to export connections:', e);
      throw e;
    }
  },

  async importConnections(encryptedData: string, password: string): Promise<number> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      return await invoke<number>('ghost_import_connections', {
        encryptedData,
        password
      });
    } catch (e) {
      console.error('Failed to import connections:', e);
      throw e;
    }
  }
};

// Mapping functions (snake_case from Rust to camelCase for TypeScript)
function mapConnection(raw: any): Connection {
  return {
    id: raw.id,
    name: raw.name,
    host: raw.host,
    port: raw.port,
    username: raw.username,
    authType: raw.auth_type,
    encryptedPassword: raw.encrypted_password,
    privateKeyPath: raw.private_key_path,
    passphraseEncrypted: raw.passphrase_encrypted,
    groupId: raw.group_id,
    jumpHostId: raw.jump_host_id,
    startupCommand: raw.startup_command,
    environmentVars: raw.environment_vars ? JSON.parse(raw.environment_vars) : undefined,
    colorTag: raw.color_tag,
    notes: raw.notes,
    algorithmPreferences: raw.algorithm_preferences
      ? JSON.parse(raw.algorithm_preferences)
      : undefined,
    compatProfile: raw.compat_profile,
    legacyNxosTagged: raw.legacy_nxos_tagged != null ? raw.legacy_nxos_tagged !== 0 : undefined,
    allowLegacyFallback: raw.allow_legacy_fallback != null ? raw.allow_legacy_fallback !== 0 : undefined,
    refuseLegacyCrypto: raw.refuse_legacy_crypto != null ? raw.refuse_legacy_crypto !== 0 : undefined,
    createdAt: raw.created_at,
    updatedAt: raw.updated_at,
    lastConnectedAt: raw.last_connected_at,
    connectionCount: raw.connection_count
  };
}

function mapConnectionInput(input: ConnectionInput): any {
  return {
    id: input.id,
    name: input.name,
    host: input.host,
    port: input.port,
    username: input.username,
    auth_type: input.authType,
    password: input.password,
    private_key_path: input.privateKeyPath,
    passphrase: input.passphrase,
    group_id: input.groupId,
    jump_host_id: input.jumpHostId,
    startup_command: input.startupCommand,
    environment_vars: input.environmentVars,
    color_tag: input.colorTag,
    notes: input.notes,
    algorithm_preferences: input.algorithmPreferences,
    compat_profile: input.compatProfile,
    legacy_nxos_tagged: input.legacyNxosTagged,
    allow_legacy_fallback: input.allowLegacyFallback,
    refuse_legacy_crypto: input.refuseLegacyCrypto
  };
}

function mapGroup(raw: any): ConnectionGroup {
  return {
    id: raw.id,
    name: raw.name,
    parentId: raw.parent_id,
    icon: raw.icon,
    color: raw.color,
    sortOrder: raw.sort_order,
    createdAt: raw.created_at
  };
}

function mapGroupInput(input: GroupInput): any {
  return {
    id: input.id,
    name: input.name,
    parent_id: input.parentId,
    icon: input.icon,
    color: input.color,
    sort_order: input.sortOrder
  };
}

function mapHistory(raw: any): ConnectionHistory {
  return {
    id: raw.id,
    connectionId: raw.connection_id,
    connectedAt: raw.connected_at,
    disconnectedAt: raw.disconnected_at,
    durationSeconds: raw.duration_seconds,
    status: raw.status
  };
}

// Panorama Sync Types
export interface PanoramaSyncResult {
  group_id: string;
  group_name: string;
  firewalls_synced: number;
  firewalls_updated: number;
  firewalls_skipped: number;
  panorama_connections_created: number;
}

export interface PanoramaSyncStatus {
  panorama_configured: boolean;
  panorama_host: string | null;
}

// Panorama Sync Service
export const ghostPanoramaSyncService = {
  /**
   * Initialize the "Palo Alto" group with Panorama servers
   */
  async initPaloAltoGroup(): Promise<PanoramaSyncResult> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      return await invoke<PanoramaSyncResult>('ghost_init_palo_alto_group');
    } catch (e) {
      console.error('Failed to init Palo Alto group:', e);
      throw e;
    }
  },

  /**
   * Sync managed firewalls from Panorama into GHOST connections
   * @param defaultUsername - Default username for new firewall connections
   */
  async syncPanoramaFirewalls(defaultUsername?: string): Promise<PanoramaSyncResult> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      return await invoke<PanoramaSyncResult>('ghost_sync_panorama_firewalls', {
        defaultUsername
      });
    } catch (e) {
      console.error('Failed to sync Panorama firewalls:', e);
      throw e;
    }
  },

  /**
   * Get Panorama sync status (check if Panorama is configured)
   */
  async getSyncStatus(): Promise<PanoramaSyncStatus> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      return await invoke<PanoramaSyncStatus>('ghost_get_panorama_sync_status');
    } catch (e) {
      console.error('Failed to get Panorama sync status:', e);
      throw e;
    }
  },

  /**
   * Initialize default groups including Test group with test lab devices
   */
  async initDefaultGroups(): Promise<{ groups_created: number; groups_existed: number; test_devices_created: number }> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      return await invoke<{ groups_created: number; groups_existed: number; test_devices_created: number }>('ghost_init_default_groups');
    } catch (e) {
      console.error('Failed to init default groups:', e);
      throw e;
    }
  }
};

// ═══════════════════════════════════════════════════════════════════════════════
// Serial Console Service
// ═══════════════════════════════════════════════════════════════════════════════

export const ghostSerialService = {
  /**
   * List available serial ports on the system
   */
  async listPorts(): Promise<SerialPortInfo[]> {
    const invoke = await getTauriInvoke();
    if (!invoke) return [];

    try {
      const ports = await invoke<any[]>('ghost_list_serial_ports');
      return ports.map(mapSerialPortInfo);
    } catch (e) {
      console.error('Failed to list serial ports:', e);
      return [];
    }
  },

  /**
   * Get common baud rates
   */
  async getCommonBaudRates(): Promise<number[]> {
    const invoke = await getTauriInvoke();
    if (!invoke) return [9600, 19200, 38400, 57600, 115200];

    try {
      return await invoke<number[]>('ghost_get_common_baud_rates');
    } catch (e) {
      console.error('Failed to get baud rates:', e);
      return [9600, 19200, 38400, 57600, 115200];
    }
  },

  /**
   * Connect to a serial port
   */
  async connect(input: DirectSerialConnectInput): Promise<SerialConnectionResult> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      const result = await invoke<any>('ghost_connect_serial', { input: mapSerialConnectInput(input) });
      return {
        session_id: result.session_id,
        port_name: result.port_name,
        baud_rate: result.baud_rate
      };
    } catch (e) {
      console.error('Failed to connect to serial port:', e);
      throw e;
    }
  },

  /**
   * Disconnect a serial session
   */
  async disconnect(sessionId: string): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('ghost_disconnect_serial', { sessionId });
    } catch (e) {
      console.error('Failed to disconnect serial session:', e);
      throw e;
    }
  },

  /**
   * Send input to a serial session
   */
  async sendInput(sessionId: string, data: string): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('ghost_serial_send_input', { sessionId, data });
    } catch (e) {
      console.error('Failed to send serial input:', e);
      throw e;
    }
  },

  /**
   * Send raw bytes to a serial session
   */
  async sendRaw(sessionId: string, data: number[]): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('ghost_serial_send_raw', { sessionId, data });
    } catch (e) {
      console.error('Failed to send raw serial data:', e);
      throw e;
    }
  },

  /**
   * Send a break signal
   */
  async sendBreak(sessionId: string): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('ghost_serial_send_break', { sessionId });
    } catch (e) {
      console.error('Failed to send break signal:', e);
      throw e;
    }
  },

  /**
   * Set DTR signal
   */
  async setDtr(sessionId: string, level: boolean): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('ghost_serial_set_dtr', { sessionId, level });
    } catch (e) {
      console.error('Failed to set DTR:', e);
      throw e;
    }
  },

  /**
   * Set RTS signal
   */
  async setRts(sessionId: string, level: boolean): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('ghost_serial_set_rts', { sessionId, level });
    } catch (e) {
      console.error('Failed to set RTS:', e);
      throw e;
    }
  },

  /**
   * Get modem control signals (CTS, DSR, CD)
   */
  async getModemSignals(sessionId: string): Promise<ModemSignals> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      return await invoke<ModemSignals>('ghost_serial_get_modem_signals', { sessionId });
    } catch (e) {
      console.error('Failed to get modem signals:', e);
      throw e;
    }
  },

  /**
   * Change baud rate on the fly
   */
  async setBaudRate(sessionId: string, baudRate: number): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('ghost_serial_set_baud_rate', { sessionId, baudRate });
    } catch (e) {
      console.error('Failed to set baud rate:', e);
      throw e;
    }
  },

  /**
   * Clear input/output buffers
   */
  async clearBuffers(sessionId: string): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('ghost_serial_clear_buffers', { sessionId });
    } catch (e) {
      console.error('Failed to clear buffers:', e);
      throw e;
    }
  },

  /**
   * Get all active serial sessions
   */
  async getActiveSessions(): Promise<SerialSession[]> {
    const invoke = await getTauriInvoke();
    if (!invoke) return [];

    try {
      const sessions = await invoke<any[]>('ghost_get_active_serial_sessions');
      return sessions.map(mapSerialSession);
    } catch (e) {
      console.error('Failed to get active serial sessions:', e);
      return [];
    }
  },

  /**
   * Check if a serial port is available (not busy)
   */
  async checkPortAvailable(portName: string): Promise<boolean> {
    const invoke = await getTauriInvoke();
    if (!invoke) return false;

    try {
      return await invoke<boolean>('ghost_check_serial_port_available', { portName });
    } catch (e) {
      console.error('Failed to check port availability:', e);
      return false;
    }
  }
};

// Serial mapping functions
function mapSerialPortInfo(raw: any): SerialPortInfo {
  return {
    portName: raw.port_name,
    portType: raw.port_type,
    vid: raw.vid,
    pid: raw.pid,
    serialNumber: raw.serial_number,
    manufacturer: raw.manufacturer,
    product: raw.product
  };
}

function mapSerialConnectInput(input: DirectSerialConnectInput): any {
  return {
    port: input.port,
    baud_rate: input.baud_rate,
    data_bits: input.data_bits ?? 8,
    stop_bits: input.stop_bits ?? 1,
    parity: input.parity ?? 'none',
    flow_control: input.flow_control ?? 'none',
    name: input.name ?? '',
    dtr_on_open: input.dtr_on_open ?? true,
    rts_on_open: input.rts_on_open ?? true,
    line_ending: input.line_ending ?? 'crlf'
  };
}

function mapSerialSession(raw: any): SerialSession {
  return {
    id: raw.id,
    portName: raw.port_name,
    baudRate: raw.baud_rate,
    name: raw.name,
    connectedAt: raw.connected_at,
    isConnected: raw.is_connected
  };
}

// ═══════════════════════════════════════════════════════════════════════════════
// Focus Session Service (for OMNIS integration)
// ═══════════════════════════════════════════════════════════════════════════════

export const ghostFocusSessionService = {
  /**
   * Focus a GHOST SSH session for OMNIS to use
   * @param sessionId - The session ID to focus
   * @returns The focused session info
   */
  async focusSession(sessionId: string): Promise<FocusedSessionInfo> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      const result = await invoke<any>('ghost_focus_session', { sessionId });
      return mapFocusedSessionInfo(result);
    } catch (e) {
      console.error('Failed to focus session:', e);
      throw e;
    }
  },

  /**
   * Unfocus the current session (clear focus)
   */
  async unfocusSession(): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('ghost_unfocus_session');
    } catch (e) {
      console.error('Failed to unfocus session:', e);
      throw e;
    }
  },

  /**
   * Get the currently focused session info
   * @returns The focused session info or null if no session is focused
   */
  async getFocusedSession(): Promise<FocusedSessionInfo | null> {
    const invoke = await getTauriInvoke();
    if (!invoke) return null;

    try {
      const result = await invoke<any | null>('ghost_get_focused_session');
      return result ? mapFocusedSessionInfo(result) : null;
    } catch (e) {
      console.error('Failed to get focused session:', e);
      return null;
    }
  },

  /**
   * Check if a specific session is the focused session
   * @param sessionId - The session ID to check
   * @returns True if the session is focused
   */
  async isSessionFocused(sessionId: string): Promise<boolean> {
    const invoke = await getTauriInvoke();
    if (!invoke) return false;

    try {
      return await invoke<boolean>('ghost_is_session_focused', { sessionId });
    } catch (e) {
      console.error('Failed to check if session is focused:', e);
      return false;
    }
  },

  /**
   * Execute a command on the focused session (used by OMNIS)
   * @param command - The command to execute
   * @returns The command output
   */
  async executeOnFocused(command: string): Promise<string> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      return await invoke<string>('ghost_execute_on_focused', { command });
    } catch (e) {
      console.error('Failed to execute command on focused session:', e);
      throw e;
    }
  }
};

// Mapping function for focused session info
function mapFocusedSessionInfo(raw: any): FocusedSessionInfo {
  return {
    sessionId: raw.session_id,
    name: raw.name,
    omnisActive: raw.omnis_active,
    focusedAt: raw.focused_at
  };
}
