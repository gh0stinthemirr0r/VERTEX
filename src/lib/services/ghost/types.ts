// GHOST SSH Terminal Manager Types

// Connection Types

export interface Connection {
  id: string;
  name: string;
  host: string;
  port: number;
  username: string;
  authType: AuthType;
  encryptedPassword?: string;
  privateKeyPath?: string;
  passphraseEncrypted?: string;
  groupId?: string;
  jumpHostId?: string;
  startupCommand?: string;
  environmentVars?: [string, string][];
  colorTag?: string;
  notes?: string;
  algorithmPreferences?: AlgorithmPreferences;
  // SSH Compatibility Ladder settings
  compatProfile?: CompatProfile;
  legacyNxosTagged?: boolean;
  allowLegacyFallback?: boolean;
  refuseLegacyCrypto?: boolean;
  createdAt: string;
  updatedAt: string;
  lastConnectedAt?: string;
  connectionCount: number;
}

export type AuthType = 'password' | 'key' | 'agent';

/**
 * SSH Compatibility Profile
 * Determines which algorithms are offered during SSH negotiation
 */
export type CompatProfile = 'modern_strict' | 'mixed' | 'legacy_nxos_rsa_sha1';

/**
 * Compatibility profile definitions with display info
 */
export const COMPAT_PROFILES: Record<CompatProfile, { name: string; description: string; securityLevel: string }> = {
  modern_strict: {
    name: 'Modern Strict',
    description: 'Modern algorithms only - highest security (default)',
    securityLevel: 'High'
  },
  mixed: {
    name: 'Mixed Compatibility',
    description: 'Modern preferred with some older algorithms as fallback',
    securityLevel: 'Medium'
  },
  legacy_nxos_rsa_sha1: {
    name: 'Legacy NX-OS (RSA/SHA1)',
    description: 'For legacy Cisco Nexus/NX-OS devices requiring ssh-rsa + group14-sha1',
    securityLevel: 'Low (Legacy Crypto)'
  }
};

export interface ConnectionInput {
  id?: string;
  name: string;
  host: string;
  port?: number;
  username: string;
  authType: AuthType;
  password?: string;
  privateKeyPath?: string;
  passphrase?: string;
  groupId?: string;
  jumpHostId?: string;
  startupCommand?: string;
  environmentVars?: [string, string][];
  colorTag?: string;
  notes?: string;
  algorithmPreferences?: AlgorithmPreferences;
  // SSH Compatibility Ladder settings
  compatProfile?: CompatProfile;
  legacyNxosTagged?: boolean;
  allowLegacyFallback?: boolean;
  refuseLegacyCrypto?: boolean;
}

export interface ConnectionGroup {
  id: string;
  name: string;
  parentId?: string;
  icon?: string;
  color?: string;
  sortOrder: number;
  createdAt: string;
}

export interface GroupInput {
  id?: string;
  name: string;
  parentId?: string;
  icon?: string;
  color?: string;
  sortOrder?: number;
}

// Algorithm Types

export interface AlgorithmPreferences {
  ciphers: string[];
  kex: string[];
  macs: string[];
  hostKeys: string[];
}

export const DEFAULT_ALGORITHMS: AlgorithmPreferences = {
  ciphers: [
    'chacha20-poly1305@openssh.com',
    'aes256-gcm@openssh.com',
    'aes128-gcm@openssh.com',
    'aes256-ctr',
    'aes192-ctr',
    'aes128-ctr',
    'aes256-cbc',
    'aes192-cbc',
    'aes128-cbc',
    '3des-cbc'
  ],
  kex: [
    'curve25519-sha256',
    'curve25519-sha256@libssh.org',
    'ecdh-sha2-nistp256',
    'ecdh-sha2-nistp384',
    'ecdh-sha2-nistp521',
    'diffie-hellman-group-exchange-sha256',
    'diffie-hellman-group16-sha512',
    'diffie-hellman-group14-sha256',
    'diffie-hellman-group14-sha1',
    'diffie-hellman-group-exchange-sha1',
    'diffie-hellman-group1-sha1'
  ],
  macs: [
    'hmac-sha2-256-etm@openssh.com',
    'hmac-sha2-512-etm@openssh.com',
    'hmac-sha2-256',
    'hmac-sha2-512',
    'hmac-sha1',
    'hmac-sha1-96',
    'hmac-md5',
    'hmac-md5-96'
  ],
  hostKeys: [
    'ssh-ed25519',
    'ecdsa-sha2-nistp256',
    'ecdsa-sha2-nistp384',
    'ecdsa-sha2-nistp521',
    'rsa-sha2-512',
    'rsa-sha2-256',
    'ssh-rsa',
    'ssh-dss'
  ]
};

// SSH Key Types

export type KeyType = 'ed25519' | 'rsa-2048' | 'rsa-4096' | 'ecdsa-256' | 'ecdsa-384' | 'ecdsa-521';

export interface SshKey {
  name: string;
  keyType: string;
  publicKey: string;
  privateKeyPath: string;
  fingerprint: string;
  createdAt?: string;
}

// Session Types

export interface SSHSession {
  id: string;
  connectionId: string;
  connectionName: string;
  host: string;
  connectedAt: string;
  isConnected: boolean;
  logPath?: string;
}

export type SessionStatus = 'connecting' | 'connected' | 'disconnected' | 'error';

// Snippet Types

export interface Snippet {
  id: string;
  name: string;
  command: string;
  description?: string;
  tags?: string[];
  createdAt: string;
}

export interface SnippetInput {
  id?: string;
  name: string;
  command: string;
  description?: string;
  tags?: string[];
}

// History Types

export interface ConnectionHistory {
  id: string;
  connectionId: string;
  connectedAt: string;
  disconnectedAt?: string;
  durationSeconds?: number;
  status?: 'connected' | 'disconnected' | 'error' | 'timeout';
}

// Session Logging Types

export interface LogSettings {
  enabled: boolean;
  logDirectory: string;
  nameFormat: string; // "device_datetime", "datetime_device", or custom template
  includeTimestamps: boolean;
  includeAnsiCodes: boolean;
  includeInput: boolean;
  maxFileSizeMb: number;
  maxRotatedFiles: number;
}

export const DEFAULT_LOG_SETTINGS: LogSettings = {
  enabled: true,
  logDirectory: '', // Will be set by backend default
  nameFormat: 'device_datetime',
  includeTimestamps: true,
  includeAnsiCodes: false,
  includeInput: true,
  maxFileSizeMb: 0,
  maxRotatedFiles: 0
};

// Settings Types

export interface AppSettings {
  theme: 'cyberpunk' | 'dark' | 'light';
  fontSize: number;
  fontFamily: string;
  cursorStyle: 'block' | 'underline' | 'bar';
  cursorBlink: boolean;
  enableCrt: boolean;
  enableScanlines: boolean;
  defaultShell?: string;
  defaultAlgorithms?: AlgorithmPreferences;
  logging?: LogSettings;
}

export const DEFAULT_SETTINGS: AppSettings = {
  theme: 'cyberpunk',
  fontSize: 14,
  fontFamily: 'JetBrains Mono',
  cursorStyle: 'block',
  cursorBlink: true,
  enableCrt: false,
  enableScanlines: false,
  defaultAlgorithms: DEFAULT_ALGORITHMS,
  logging: DEFAULT_LOG_SETTINGS
};

// UI Types

export type ToastType = 'success' | 'error' | 'warning' | 'info';

export interface Toast {
  id: string;
  type: ToastType;
  message: string;
  duration?: number;
}

export interface ModalState {
  isOpen: boolean;
  component?: any;
  props?: Record<string, any>;
}

// Terminal Types

export interface TerminalTab {
  id: string;
  sessionId?: string;
  connectionId?: string;
  title: string;
  isActive: boolean;
  /** Whether this session is focused for OMNIS */
  isFocused?: boolean;
}

// ═══════════════════════════════════════════════════════════════════════════════
// Focus Session Types (for OMNIS integration)
// ═══════════════════════════════════════════════════════════════════════════════

/** Information about the focused GHOST SSH session for OMNIS */
export interface FocusedSessionInfo {
  /** The session ID */
  sessionId: string;
  /** The connection name/host */
  name: string;
  /** Whether OMNIS is actively using this session */
  omnisActive: boolean;
  /** Timestamp when focused (ISO string) */
  focusedAt: string;
}

export interface TerminalSplit {
  id: string;
  type: 'horizontal' | 'vertical';
  children: (TerminalTab | TerminalSplit)[];
  ratio: number;
}

// Color Tags

export const COLOR_TAGS = [
  { name: 'cyan', value: '#00f5ff' },
  { name: 'magenta', value: '#ff00ff' },
  { name: 'violet', value: '#8b5cf6' },
  { name: 'pink', value: '#f472b6' },
  { name: 'green', value: '#39ff14' },
  { name: 'yellow', value: '#ffff00' },
  { name: 'orange', value: '#ff6600' },
  { name: 'red', value: '#ff0040' }
] as const;

export type ColorTag = typeof COLOR_TAGS[number]['name'];

// ═══════════════════════════════════════════════════════════════════════════════
// Serial Console Types
// ═══════════════════════════════════════════════════════════════════════════════

/** Connection type discriminator */
export type ConnectionType = 'ssh' | 'serial';

/** Serial port parity setting */
export type SerialParity = 'none' | 'odd' | 'even';

/** Serial port flow control setting */
export type SerialFlowControl = 'none' | 'hardware' | 'software';

/** Serial port stop bits setting */
export type SerialStopBits = 1 | 2;

/** Serial port data bits setting */
export type SerialDataBits = 5 | 6 | 7 | 8;

/** Serial port line ending setting */
export type SerialLineEnding = 'none' | 'cr' | 'lf' | 'crlf';

/** Common baud rates */
export const COMMON_BAUD_RATES = [
  300, 1200, 2400, 4800, 9600, 19200, 38400, 57600, 115200, 230400, 460800, 921600
] as const;

/** Serial port information from system */
export interface SerialPortInfo {
  portName: string;
  portType: string;
  vid?: number;
  pid?: number;
  serialNumber?: string;
  manufacturer?: string;
  product?: string;
}

/** Serial connection configuration */
export interface SerialConnectionConfig {
  port: string;
  baudRate: number;
  dataBits: SerialDataBits;
  stopBits: SerialStopBits;
  parity: SerialParity;
  flowControl: SerialFlowControl;
  timeoutMs: number;
  dtrOnOpen: boolean;
  rtsOnOpen: boolean;
  lineEnding: SerialLineEnding;
  name: string;
}

/** Input for direct serial connection */
export interface DirectSerialConnectInput {
  port: string;
  baud_rate: number;
  data_bits?: number;
  stop_bits?: number;
  parity?: string;
  flow_control?: string;
  name?: string;
  dtr_on_open?: boolean;
  rts_on_open?: boolean;
  line_ending?: string;
}

/** Serial connection result */
export interface SerialConnectionResult {
  session_id: string;
  port_name: string;
  baud_rate: number;
}

/** Serial session information */
export interface SerialSession {
  id: string;
  portName: string;
  baudRate: number;
  name: string;
  connectedAt: string;
  isConnected: boolean;
}

/** Modem control signals */
export interface ModemSignals {
  cts: boolean;
  dsr: boolean;
  cd: boolean;
}

/** Default serial connection settings */
export const DEFAULT_SERIAL_CONFIG: Partial<DirectSerialConnectInput> = {
  baud_rate: 9600,
  data_bits: 8,
  stop_bits: 1,
  parity: 'none',
  flow_control: 'none',
  dtr_on_open: true,
  rts_on_open: true,
  line_ending: 'crlf'
};
