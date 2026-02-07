/**
 * GHOST Settings Service
 *
 * Frontend service for SSH keys, snippets, app settings, and session logging.
 * Calls the ghost_* prefixed Tauri commands.
 */

import type { SshKey, Snippet, SnippetInput, AppSettings, LogSettings } from './types';
import { DEFAULT_SETTINGS, DEFAULT_LOG_SETTINGS } from './types';

// Helper to check if we're in Tauri context
async function getTauriInvoke() {
  if (typeof window !== 'undefined' && '__TAURI__' in window) {
    const { invoke } = await import('@tauri-apps/api/core');
    return invoke;
  }
  return null;
}

// SSH Key Service
export const ghostKeyService = {
  async getSshKeys(): Promise<SshKey[]> {
    const invoke = await getTauriInvoke();
    if (!invoke) return [];

    try {
      const keys = await invoke<any[]>('ghost_get_ssh_keys');
      return keys.map(mapSshKey);
    } catch (e) {
      console.error('Failed to get SSH keys:', e);
      return [];
    }
  },

  async generateSshKey(
    name: string,
    keyType: string,
    passphrase?: string
  ): Promise<SshKey | null> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      const key = await invoke<any>('ghost_generate_ssh_key', {
        name,
        keyType,
        passphrase
      });
      return mapSshKey(key);
    } catch (e) {
      console.error('Failed to generate SSH key:', e);
      throw e;
    }
  },

  async importSshKey(path: string, passphrase?: string): Promise<SshKey | null> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      const key = await invoke<any>('ghost_import_ssh_key', { path, passphrase });
      return mapSshKey(key);
    } catch (e) {
      console.error('Failed to import SSH key:', e);
      throw e;
    }
  },

  async deleteSshKey(privateKeyPath: string): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('ghost_delete_ssh_key', { privateKeyPath });
    } catch (e) {
      console.error('Failed to delete SSH key:', e);
      throw e;
    }
  }
};

// Snippet Service
export const ghostSnippetService = {
  async getSnippets(): Promise<Snippet[]> {
    const invoke = await getTauriInvoke();
    if (!invoke) return [];

    try {
      const snippets = await invoke<any[]>('ghost_get_snippets');
      return snippets.map(mapSnippet);
    } catch (e) {
      console.error('Failed to get snippets:', e);
      return [];
    }
  },

  async saveSnippet(input: SnippetInput): Promise<Snippet | null> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      const snippet = await invoke<any>('ghost_save_snippet', {
        snippet: mapSnippetInput(input)
      });
      return mapSnippet(snippet);
    } catch (e) {
      console.error('Failed to save snippet:', e);
      throw e;
    }
  },

  async deleteSnippet(id: string): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('ghost_delete_snippet', { id });
    } catch (e) {
      console.error('Failed to delete snippet:', e);
      throw e;
    }
  }
};

// App Settings Service
export const ghostSettingsService = {
  async getAppSettings(): Promise<AppSettings> {
    const invoke = await getTauriInvoke();
    if (!invoke) return DEFAULT_SETTINGS;

    try {
      const settings = await invoke<any>('ghost_get_app_settings');
      return mapAppSettings(settings);
    } catch (e) {
      console.error('Failed to get app settings:', e);
      return DEFAULT_SETTINGS;
    }
  },

  async saveAppSettings(settings: AppSettings): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('ghost_save_app_settings', {
        settings: mapAppSettingsToRust(settings)
      });
    } catch (e) {
      console.error('Failed to save app settings:', e);
      throw e;
    }
  }
};

// Mapping functions
function mapSshKey(raw: any): SshKey {
  return {
    name: raw.name,
    keyType: raw.key_type,
    publicKey: raw.public_key,
    privateKeyPath: raw.private_key_path,
    fingerprint: raw.fingerprint,
    createdAt: raw.created_at
  };
}

function mapSnippet(raw: any): Snippet {
  return {
    id: raw.id,
    name: raw.name,
    command: raw.command,
    description: raw.description,
    tags: raw.tags ? JSON.parse(raw.tags) : undefined,
    createdAt: raw.created_at
  };
}

function mapSnippetInput(input: SnippetInput): any {
  return {
    id: input.id,
    name: input.name,
    command: input.command,
    description: input.description,
    tags: input.tags ? JSON.stringify(input.tags) : undefined
  };
}

function mapAppSettings(raw: any): AppSettings {
  return {
    theme: raw.theme || DEFAULT_SETTINGS.theme,
    fontSize: raw.font_size || DEFAULT_SETTINGS.fontSize,
    fontFamily: raw.font_family || DEFAULT_SETTINGS.fontFamily,
    cursorStyle: raw.cursor_style || DEFAULT_SETTINGS.cursorStyle,
    cursorBlink: raw.cursor_blink ?? DEFAULT_SETTINGS.cursorBlink,
    enableCrt: raw.enable_crt ?? DEFAULT_SETTINGS.enableCrt,
    enableScanlines: raw.enable_scanlines ?? DEFAULT_SETTINGS.enableScanlines,
    defaultShell: raw.default_shell,
    defaultAlgorithms: raw.default_algorithms,
    logging: raw.logging ? mapLogSettings(raw.logging) : DEFAULT_LOG_SETTINGS
  };
}

function mapAppSettingsToRust(settings: AppSettings): any {
  return {
    theme: settings.theme,
    font_size: settings.fontSize,
    font_family: settings.fontFamily,
    cursor_style: settings.cursorStyle,
    cursor_blink: settings.cursorBlink,
    enable_crt: settings.enableCrt,
    enable_scanlines: settings.enableScanlines,
    default_shell: settings.defaultShell,
    default_algorithms: settings.defaultAlgorithms,
    logging: settings.logging ? mapLogSettingsToRust(settings.logging) : undefined
  };
}

function mapLogSettings(raw: any): LogSettings {
  return {
    enabled: raw.enabled ?? DEFAULT_LOG_SETTINGS.enabled,
    logDirectory: raw.log_directory || DEFAULT_LOG_SETTINGS.logDirectory,
    nameFormat: raw.name_format || DEFAULT_LOG_SETTINGS.nameFormat,
    includeTimestamps: raw.include_timestamps ?? DEFAULT_LOG_SETTINGS.includeTimestamps,
    includeAnsiCodes: raw.include_ansi_codes ?? DEFAULT_LOG_SETTINGS.includeAnsiCodes,
    includeInput: raw.include_input ?? DEFAULT_LOG_SETTINGS.includeInput,
    maxFileSizeMb: raw.max_file_size_mb ?? DEFAULT_LOG_SETTINGS.maxFileSizeMb,
    maxRotatedFiles: raw.max_rotated_files ?? DEFAULT_LOG_SETTINGS.maxRotatedFiles
  };
}

function mapLogSettingsToRust(settings: LogSettings): any {
  return {
    enabled: settings.enabled,
    log_directory: settings.logDirectory,
    name_format: settings.nameFormat,
    include_timestamps: settings.includeTimestamps,
    include_ansi_codes: settings.includeAnsiCodes,
    include_input: settings.includeInput,
    max_file_size_mb: settings.maxFileSizeMb,
    max_rotated_files: settings.maxRotatedFiles
  };
}

// Session Logging Service
export const ghostLogService = {
  async getLogSettings(): Promise<LogSettings> {
    const invoke = await getTauriInvoke();
    if (!invoke) return DEFAULT_LOG_SETTINGS;

    try {
      const settings = await invoke<any>('ghost_get_log_settings');
      return mapLogSettings(settings);
    } catch (e) {
      console.error('Failed to get log settings:', e);
      return DEFAULT_LOG_SETTINGS;
    }
  },

  async saveLogSettings(settings: LogSettings): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('ghost_save_log_settings', {
        settings: mapLogSettingsToRust(settings)
      });
    } catch (e) {
      console.error('Failed to save log settings:', e);
      throw e;
    }
  },

  async getDefaultLogDirectory(): Promise<string> {
    const invoke = await getTauriInvoke();
    if (!invoke) return '';

    try {
      return await invoke<string>('ghost_get_default_log_directory');
    } catch (e) {
      console.error('Failed to get default log directory:', e);
      return '';
    }
  },

  async openLogDirectory(): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('ghost_open_log_directory');
    } catch (e) {
      console.error('Failed to open log directory:', e);
      throw e;
    }
  },

  async getSessionLogPath(sessionId: string): Promise<string | null> {
    const invoke = await getTauriInvoke();
    if (!invoke) return null;

    try {
      return await invoke<string | null>('ghost_get_session_log_path', { sessionId });
    } catch (e) {
      console.error('Failed to get session log path:', e);
      return null;
    }
  },

  async logInput(sessionId: string, input: string): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) return;

    try {
      await invoke('ghost_log_input', { sessionId, input });
    } catch (e) {
      // Silently fail - logging input is best-effort
      console.debug('Failed to log input:', e);
    }
  }
};

// ═══════════════════════════════════════════════════════════════════════════════
// EKLIPSE SESSION LOGGING SERVICE
// ═══════════════════════════════════════════════════════════════════════════════

export interface EklipseLogSettings {
  enabled: boolean;
  logDirectory: string;
  generateHtml: boolean;
  generateLog: boolean;
  logMetrics: boolean;
  logCommands: boolean;
  logFirewallLogs: boolean;
  logConsole: boolean;
  maxLogSizeMb: number;
}

export const DEFAULT_EKLIPSE_LOG_SETTINGS: EklipseLogSettings = {
  enabled: true,
  logDirectory: '',
  generateHtml: true,
  generateLog: true,
  logMetrics: true,
  logCommands: true,
  logFirewallLogs: true,
  logConsole: true,
  maxLogSizeMb: 50
};

function mapEklipseLogSettings(raw: any): EklipseLogSettings {
  return {
    enabled: raw.enabled ?? true,
    logDirectory: raw.log_directory ?? '',
    generateHtml: raw.generate_html ?? true,
    generateLog: raw.generate_log ?? true,
    logMetrics: raw.log_metrics ?? true,
    logCommands: raw.log_commands ?? true,
    logFirewallLogs: raw.log_firewall_logs ?? true,
    logConsole: raw.log_console ?? true,
    maxLogSizeMb: raw.max_log_size_mb ?? 50
  };
}

function mapEklipseLogSettingsToRust(settings: EklipseLogSettings): any {
  return {
    enabled: settings.enabled,
    log_directory: settings.logDirectory,
    generate_html: settings.generateHtml,
    generate_log: settings.generateLog,
    log_metrics: settings.logMetrics,
    log_commands: settings.logCommands,
    log_firewall_logs: settings.logFirewallLogs,
    log_console: settings.logConsole,
    max_log_size_mb: settings.maxLogSizeMb
  };
}

export const eklipseLogService = {
  async getLogSettings(): Promise<EklipseLogSettings> {
    const invoke = await getTauriInvoke();
    if (!invoke) return DEFAULT_EKLIPSE_LOG_SETTINGS;

    try {
      const settings = await invoke<any>('eklipse_get_session_logger_settings');
      return mapEklipseLogSettings(settings);
    } catch (e) {
      console.error('Failed to get Eklipse log settings:', e);
      return DEFAULT_EKLIPSE_LOG_SETTINGS;
    }
  },

  async saveLogSettings(settings: EklipseLogSettings): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('eklipse_save_session_logger_settings', {
        settings: mapEklipseLogSettingsToRust(settings)
      });
    } catch (e) {
      console.error('Failed to save Eklipse log settings:', e);
      throw e;
    }
  },

  async getDefaultLogDirectory(): Promise<string> {
    const invoke = await getTauriInvoke();
    if (!invoke) return '';

    try {
      return await invoke<string>('eklipse_get_default_session_log_directory');
    } catch (e) {
      console.error('Failed to get default Eklipse log directory:', e);
      return '';
    }
  },

  async openLogDirectory(): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('eklipse_open_session_logs_directory');
    } catch (e) {
      console.error('Failed to open Eklipse log directory:', e);
      throw e;
    }
  }
};

// ═══════════════════════════════════════════════════════════════════════════════
// OMNNIS SESSION LOGGING SERVICE
// ═══════════════════════════════════════════════════════════════════════════════

export interface OmnnisLogSettings {
  enabled: boolean;
  logDirectory: string;
  generateHtml: boolean;
  generateLog: boolean;
  logMetrics: boolean;
  logCommands: boolean;
  logWarnings: boolean;
  logConsole: boolean;
  logBaseline: boolean;
  logPatterns: boolean;
  maxLogSizeMb: number;
}

export const DEFAULT_OMNNIS_LOG_SETTINGS: OmnnisLogSettings = {
  enabled: true,
  logDirectory: '',
  generateHtml: true,
  generateLog: true,
  logMetrics: true,
  logCommands: true,
  logWarnings: true,
  logConsole: true,
  logBaseline: true,
  logPatterns: true,
  maxLogSizeMb: 50
};

function mapOmnnisLogSettings(raw: any): OmnnisLogSettings {
  return {
    enabled: raw.enabled ?? true,
    logDirectory: raw.log_directory ?? '',
    generateHtml: raw.generate_html ?? true,
    generateLog: raw.generate_log ?? true,
    logMetrics: raw.log_metrics ?? true,
    logCommands: raw.log_commands ?? true,
    logWarnings: raw.log_warnings ?? true,
    logConsole: raw.log_console ?? true,
    logBaseline: raw.log_baseline ?? true,
    logPatterns: raw.log_patterns ?? true,
    maxLogSizeMb: raw.max_log_size_mb ?? 50
  };
}

function mapOmnnisLogSettingsToRust(settings: OmnnisLogSettings): any {
  return {
    enabled: settings.enabled,
    log_directory: settings.logDirectory,
    generate_html: settings.generateHtml,
    generate_log: settings.generateLog,
    log_metrics: settings.logMetrics,
    log_commands: settings.logCommands,
    log_warnings: settings.logWarnings,
    log_console: settings.logConsole,
    log_baseline: settings.logBaseline,
    log_patterns: settings.logPatterns,
    max_log_size_mb: settings.maxLogSizeMb
  };
}

export const omnnisLogService = {
  async getLogSettings(): Promise<OmnnisLogSettings> {
    const invoke = await getTauriInvoke();
    if (!invoke) return DEFAULT_OMNNIS_LOG_SETTINGS;

    try {
      const settings = await invoke<any>('omnnis_get_session_logger_settings');
      return mapOmnnisLogSettings(settings);
    } catch (e) {
      console.error('Failed to get Omnnis log settings:', e);
      return DEFAULT_OMNNIS_LOG_SETTINGS;
    }
  },

  async saveLogSettings(settings: OmnnisLogSettings): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('omnnis_save_session_logger_settings', {
        settings: mapOmnnisLogSettingsToRust(settings)
      });
    } catch (e) {
      console.error('Failed to save Omnnis log settings:', e);
      throw e;
    }
  },

  async getDefaultLogDirectory(): Promise<string> {
    const invoke = await getTauriInvoke();
    if (!invoke) return '';

    try {
      return await invoke<string>('omnnis_get_default_session_log_directory');
    } catch (e) {
      console.error('Failed to get default Omnnis log directory:', e);
      return '';
    }
  },

  async openLogDirectory(): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('omnnis_open_session_logs_directory');
    } catch (e) {
      console.error('Failed to open Omnnis log directory:', e);
      throw e;
    }
  }
};

// ═══════════════════════════════════════════════════════════════════════════════
// PA-DIAG LOGGING SERVICE
// ═══════════════════════════════════════════════════════════════════════════════

export const paDiagLogService = {
  async getLogDirectory(): Promise<string> {
    const invoke = await getTauriInvoke();
    if (!invoke) return '';

    try {
      return await invoke<string>('pa_diag_get_log_directory');
    } catch (e) {
      console.error('Failed to get PA-DIAG log directory:', e);
      return '';
    }
  },

  async openLogDirectory(): Promise<void> {
    const invoke = await getTauriInvoke();
    if (!invoke) throw new Error('Not in Tauri context');

    try {
      await invoke('pa_diag_open_log_directory');
    } catch (e) {
      console.error('Failed to open PA-DIAG log directory:', e);
      throw e;
    }
  }
};
