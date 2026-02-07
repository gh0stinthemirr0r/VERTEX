import { writable, derived, type Writable } from 'svelte/store';
import { browser } from '$app/environment';

// ══════════════════════════════════════════════════════════════════════════════
// LocalStorage Persistence Utilities
// ══════════════════════════════════════════════════════════════════════════════

const STORAGE_PREFIX = 'ghostxfer_';

/**
 * Creates a writable store that persists to localStorage
 */
function persistentWritable<T>(key: string, initialValue: T): Writable<T> {
	const storageKey = STORAGE_PREFIX + key;

	// Get initial value from localStorage if available
	let storedValue = initialValue;
	if (browser) {
		try {
			const item = localStorage.getItem(storageKey);
			if (item) {
				storedValue = JSON.parse(item);
			}
		} catch (e) {
			console.warn(`Failed to load ${key} from localStorage:`, e);
		}
	}

	const store = writable<T>(storedValue);

	// Subscribe to changes and persist to localStorage
	if (browser) {
		store.subscribe(value => {
			try {
				localStorage.setItem(storageKey, JSON.stringify(value));
			} catch (e) {
				console.warn(`Failed to save ${key} to localStorage:`, e);
			}
		});
	}

	return store;
}

/**
 * Helper to get a value from localStorage
 */
export function getStoredValue<T>(key: string, defaultValue: T): T {
	if (!browser) return defaultValue;
	try {
		const item = localStorage.getItem(STORAGE_PREFIX + key);
		return item ? JSON.parse(item) : defaultValue;
	} catch {
		return defaultValue;
	}
}

/**
 * Helper to save a value to localStorage
 */
export function setStoredValue<T>(key: string, value: T): void {
	if (!browser) return;
	try {
		localStorage.setItem(STORAGE_PREFIX + key, JSON.stringify(value));
	} catch (e) {
		console.warn(`Failed to save ${key} to localStorage:`, e);
	}
}

/**
 * Helper to remove a value from localStorage
 */
export function removeStoredValue(key: string): void {
	if (!browser) return;
	try {
		localStorage.removeItem(STORAGE_PREFIX + key);
	} catch (e) {
		console.warn(`Failed to remove ${key} from localStorage:`, e);
	}
}

// Types
export interface Connection {
	id: string;
	type: 'sftp' | 'ftp' | 'scp' | 'local';
	host: string;
	port: number;
	username: string;
	connected: boolean;
	lastUsed?: Date;
}

export interface CompareState {
	leftPath: string;
	rightPath: string;
	leftConnection: string | null;
	rightConnection: string | null;
	comparing: boolean;
	result: any | null;
}

export interface SyncState {
	leftPath: string;
	rightPath: string;
	leftConnection: string | null;
	rightConnection: string | null;
	direction: string;
	syncing: boolean;
	plan: any | null;
	progress: any | null;
}

export interface AppState {
	currentView: 'home' | 'compare' | 'sync' | 'p2p' | 'history';
	theme: 'dark' | 'light';
	statusMessage: string;
}

// Transfer History Types
export interface TransferSession {
	id: string;
	created_at: string;
	completed_at: string | null;
	source_path: string;
	source_type: string;
	source_host: string | null;
	source_port: number | null;
	source_username: string | null;
	target_path: string;
	target_type: string;
	target_host: string | null;
	target_port: number | null;
	target_username: string | null;
	sync_direction: string;
	compare_content: boolean;
	status: string;
	files_total: number;
	files_processed: number;
	bytes_total: number;
	bytes_processed: number;
	files_copied: number;
	files_updated: number;
	files_deleted: number;
	files_skipped: number;
	error_count: number;
}

export interface TransferError {
	id: string;
	session_id: string;
	timestamp: string;
	file_path: string;
	error_type: string;
	error_message: string;
}

export interface QuickRestartConfig {
	source_path: string;
	source_type: string;
	source_host: string | null;
	source_port: number | null;
	source_username: string | null;
	target_path: string;
	target_type: string;
	target_host: string | null;
	target_port: number | null;
	target_username: string | null;
	sync_direction: string;
	compare_content: boolean;
}

export interface HistoryState {
	sessions: TransferSession[];
	selectedSession: TransferSession | null;
	selectedSessionErrors: TransferError[];
	loading: boolean;
	error: string | null;
}

export interface P2pState {
	serverRunning: boolean;
	serverPort: number;
	sharedPassword: string;
	rootPath: string;
	localIp: string;
	connectedClients: number;
	// Peer connection
	peerIp: string;
	peerPort: number;
	peerConnected: boolean;
}

// Saved Session Types (WinSCP-style)
export interface SavedSession {
	id: string;
	name: string;
	protocol: 'sftp' | 'ftp';
	host: string;
	port: number;
	username: string;
	default_remote_path: string | null;
	private_key_path: string | null;
	created_at: string;
	last_connected_at: string | null;
}

export interface SavedSessionsState {
	sessions: SavedSession[];
	loading: boolean;
	error: string | null;
}

// Transfer Queue Types
export interface TransferItem {
	id: string;
	type: 'upload' | 'download';
	localPath: string;
	remotePath: string;
	fileName: string;
	size: number;
	transferred: number;
	status: 'queued' | 'active' | 'completed' | 'failed' | 'cancelled';
	error?: string;
	startedAt?: Date;
	completedAt?: Date;
	speedBps?: number;
}

export interface TransferQueueState {
	items: TransferItem[];
	activeCount: number;
	completedCount: number;
	failedCount: number;
}

// Browser View State
export interface BrowserState {
	localPath: string;
	remotePath: string;
	remoteConnected: boolean;
	remoteHost: string | null;
	remoteUsername: string | null;
	selectedLocalFiles: string[];
	selectedRemoteFiles: string[];
	showComparePanel: boolean;
	compareResult: any | null;
}

// Connections Store
function createConnectionsStore() {
	const { subscribe, update, set } = writable<Connection[]>([]);

	return {
		subscribe,
		add: (conn: Connection) => {
			update(connections => {
				// Remove existing connection with same id if exists
				const filtered = connections.filter(c => c.id !== conn.id);
				return [...filtered, conn];
			});
		},
		remove: (id: string) => {
			update(connections => connections.filter(c => c.id !== id));
		},
		updateConnection: (id: string, updates: Partial<Connection>) => {
			update(connections =>
				connections.map(c => c.id === id ? { ...c, ...updates } : c)
			);
		},
		getById: (id: string) => {
			let found: Connection | undefined;
			update(connections => {
				found = connections.find(c => c.id === id);
				return connections;
			});
			return found;
		},
		clear: () => set([])
	};
}

// Compare Store
function createCompareStore() {
	const { subscribe, update, set } = writable<CompareState>({
		leftPath: '',
		rightPath: '',
		leftConnection: null,
		rightConnection: null,
		comparing: false,
		result: null
	});

	return {
		subscribe,
		setLeftPath: (path: string, connectionId: string | null = null) => {
			update(state => ({ ...state, leftPath: path, leftConnection: connectionId }));
		},
		setRightPath: (path: string, connectionId: string | null = null) => {
			update(state => ({ ...state, rightPath: path, rightConnection: connectionId }));
		},
		setComparing: (comparing: boolean) => {
			update(state => ({ ...state, comparing }));
		},
		setResult: (result: any) => {
			update(state => ({ ...state, result }));
		},
		reset: () => set({
			leftPath: '',
			rightPath: '',
			leftConnection: null,
			rightConnection: null,
			comparing: false,
			result: null
		})
	};
}

// Sync Store
function createSyncStore() {
	const { subscribe, update, set } = writable<SyncState>({
		leftPath: '',
		rightPath: '',
		leftConnection: null,
		rightConnection: null,
		direction: 'left_to_right',
		syncing: false,
		plan: null,
		progress: null
	});

	return {
		subscribe,
		setLeftPath: (path: string, connectionId: string | null = null) => {
			update(state => ({ ...state, leftPath: path, leftConnection: connectionId }));
		},
		setRightPath: (path: string, connectionId: string | null = null) => {
			update(state => ({ ...state, rightPath: path, rightConnection: connectionId }));
		},
		setDirection: (direction: string) => {
			update(state => ({ ...state, direction }));
		},
		setSyncing: (syncing: boolean) => {
			update(state => ({ ...state, syncing }));
		},
		setPlan: (plan: any) => {
			update(state => ({ ...state, plan }));
		},
		setProgress: (progress: any) => {
			update(state => ({ ...state, progress }));
		},
		reset: () => set({
			leftPath: '',
			rightPath: '',
			leftConnection: null,
			rightConnection: null,
			direction: 'left_to_right',
			syncing: false,
			plan: null,
			progress: null
		})
	};
}

// App Store
function createAppStore() {
	const { subscribe, update, set } = writable<AppState>({
		currentView: 'home',
		theme: 'dark',
		statusMessage: 'Ready'
	});

	return {
		subscribe,
		setView: (view: AppState['currentView']) => {
			update(state => ({ ...state, currentView: view }));
		},
		setStatus: (message: string) => {
			update(state => ({ ...state, statusMessage: message }));
		},
		reset: () => set({
			currentView: 'home',
			theme: 'dark',
			statusMessage: 'Ready'
		})
	};
}

// P2P Store (with localStorage persistence for settings)
function createP2pStore() {
	// Load persisted settings
	const persistedPort = getStoredValue('p2p_server_port', 2222);
	const persistedRootPath = getStoredValue('p2p_root_path', '');
	const persistedPeerPort = getStoredValue('p2p_peer_port', 2222);

	const { subscribe, update, set } = writable<P2pState>({
		serverRunning: false,
		serverPort: persistedPort,
		sharedPassword: '',
		rootPath: persistedRootPath,
		localIp: '',
		connectedClients: 0,
		peerIp: '',
		peerPort: persistedPeerPort,
		peerConnected: false
	});

	return {
		subscribe,
		setServerRunning: (running: boolean) => {
			update(state => ({ ...state, serverRunning: running }));
		},
		setServerPort: (port: number) => {
			setStoredValue('p2p_server_port', port);
			update(state => ({ ...state, serverPort: port }));
		},
		setPassword: (password: string) => {
			update(state => ({ ...state, sharedPassword: password }));
		},
		setRootPath: (path: string) => {
			setStoredValue('p2p_root_path', path);
			update(state => ({ ...state, rootPath: path }));
		},
		setLocalIp: (ip: string) => {
			update(state => ({ ...state, localIp: ip }));
		},
		setConnectedClients: (count: number) => {
			update(state => ({ ...state, connectedClients: count }));
		},
		setPeerIp: (ip: string) => {
			update(state => ({ ...state, peerIp: ip }));
		},
		setPeerPort: (port: number) => {
			setStoredValue('p2p_peer_port', port);
			update(state => ({ ...state, peerPort: port }));
		},
		setPeerConnected: (connected: boolean) => {
			update(state => ({ ...state, peerConnected: connected }));
		},
		updateFromStatus: (status: { server_running: boolean; port: number; connected_clients: number; local_ip: string }) => {
			update(state => ({
				...state,
				serverRunning: status.server_running,
				serverPort: status.port,
				connectedClients: status.connected_clients,
				localIp: status.local_ip
			}));
		},
		reset: () => set({
			serverRunning: false,
			serverPort: 2222,
			sharedPassword: '',
			rootPath: '',
			localIp: '',
			connectedClients: 0,
			peerIp: '',
			peerPort: 2222,
			peerConnected: false
		})
	};
}

// Saved Sessions Store (WinSCP-style)
function createSavedSessionsStore() {
	const { subscribe, update, set } = writable<SavedSessionsState>({
		sessions: [],
		loading: false,
		error: null
	});

	return {
		subscribe,
		setSessions: (sessions: SavedSession[]) => {
			update(state => ({ ...state, sessions, error: null }));
		},
		addSession: (session: SavedSession) => {
			update(state => ({
				...state,
				sessions: [...state.sessions, session]
			}));
		},
		removeSession: (id: string) => {
			update(state => ({
				...state,
				sessions: state.sessions.filter(s => s.id !== id)
			}));
		},
		updateSession: (id: string, updates: Partial<SavedSession>) => {
			update(state => ({
				...state,
				sessions: state.sessions.map(s => s.id === id ? { ...s, ...updates } : s)
			}));
		},
		setLoading: (loading: boolean) => {
			update(state => ({ ...state, loading }));
		},
		setError: (error: string | null) => {
			update(state => ({ ...state, error }));
		},
		reset: () => set({
			sessions: [],
			loading: false,
			error: null
		})
	};
}

// Transfer Queue Store
function createTransferStore() {
	const { subscribe, update, set } = writable<TransferQueueState>({
		items: [],
		activeCount: 0,
		completedCount: 0,
		failedCount: 0
	});

	return {
		subscribe,
		addItem: (item: TransferItem) => {
			update(state => ({
				...state,
				items: [...state.items, item]
			}));
		},
		updateItem: (id: string, updates: Partial<TransferItem>) => {
			update(state => {
				const items = state.items.map(item =>
					item.id === id ? { ...item, ...updates } : item
				);
				return {
					...state,
					items,
					activeCount: items.filter(i => i.status === 'active').length,
					completedCount: items.filter(i => i.status === 'completed').length,
					failedCount: items.filter(i => i.status === 'failed').length
				};
			});
		},
		removeItem: (id: string) => {
			update(state => {
				const items = state.items.filter(item => item.id !== id);
				return {
					...state,
					items,
					activeCount: items.filter(i => i.status === 'active').length,
					completedCount: items.filter(i => i.status === 'completed').length,
					failedCount: items.filter(i => i.status === 'failed').length
				};
			});
		},
		clearCompleted: () => {
			update(state => {
				const items = state.items.filter(item => item.status !== 'completed');
				return {
					...state,
					items,
					completedCount: 0
				};
			});
		},
		clearAll: () => set({
			items: [],
			activeCount: 0,
			completedCount: 0,
			failedCount: 0
		}),
		reset: () => set({
			items: [],
			activeCount: 0,
			completedCount: 0,
			failedCount: 0
		})
	};
}

// Browser View Store (with localStorage persistence for paths)
function createBrowserStore() {
	// Load persisted paths
	const persistedLocalPath = getStoredValue('browser_local_path', '');
	const persistedRemotePath = getStoredValue('browser_remote_path', '/');

	const { subscribe, update, set } = writable<BrowserState>({
		localPath: persistedLocalPath,
		remotePath: persistedRemotePath,
		remoteConnected: false,
		remoteHost: null,
		remoteUsername: null,
		selectedLocalFiles: [],
		selectedRemoteFiles: [],
		showComparePanel: false,
		compareResult: null
	});

	return {
		subscribe,
		setLocalPath: (path: string) => {
			setStoredValue('browser_local_path', path);
			update(state => ({ ...state, localPath: path }));
		},
		setRemotePath: (path: string) => {
			setStoredValue('browser_remote_path', path);
			update(state => ({ ...state, remotePath: path }));
		},
		setRemoteConnected: (connected: boolean, host?: string, username?: string) => {
			update(state => ({
				...state,
				remoteConnected: connected,
				remoteHost: connected ? (host || state.remoteHost) : null,
				remoteUsername: connected ? (username || state.remoteUsername) : null
			}));
		},
		setSelectedLocalFiles: (files: string[]) => {
			update(state => ({ ...state, selectedLocalFiles: files }));
		},
		setSelectedRemoteFiles: (files: string[]) => {
			update(state => ({ ...state, selectedRemoteFiles: files }));
		},
		toggleLocalFile: (path: string) => {
			update(state => {
				const selected = state.selectedLocalFiles.includes(path)
					? state.selectedLocalFiles.filter(f => f !== path)
					: [...state.selectedLocalFiles, path];
				return { ...state, selectedLocalFiles: selected };
			});
		},
		toggleRemoteFile: (path: string) => {
			update(state => {
				const selected = state.selectedRemoteFiles.includes(path)
					? state.selectedRemoteFiles.filter(f => f !== path)
					: [...state.selectedRemoteFiles, path];
				return { ...state, selectedRemoteFiles: selected };
			});
		},
		clearSelections: () => {
			update(state => ({
				...state,
				selectedLocalFiles: [],
				selectedRemoteFiles: []
			}));
		},
		setShowComparePanel: (show: boolean) => {
			update(state => ({ ...state, showComparePanel: show }));
		},
		setCompareResult: (result: any) => {
			update(state => ({ ...state, compareResult: result }));
		},
		reset: () => set({
			localPath: '',
			remotePath: '/',
			remoteConnected: false,
			remoteHost: null,
			remoteUsername: null,
			selectedLocalFiles: [],
			selectedRemoteFiles: [],
			showComparePanel: false,
			compareResult: null
		})
	};
}

// History Store
function createHistoryStore() {
	const { subscribe, update, set } = writable<HistoryState>({
		sessions: [],
		selectedSession: null,
		selectedSessionErrors: [],
		loading: false,
		error: null
	});

	return {
		subscribe,
		setSessions: (sessions: TransferSession[]) => {
			update(state => ({ ...state, sessions, error: null }));
		},
		setSelectedSession: (session: TransferSession | null) => {
			update(state => ({ ...state, selectedSession: session }));
		},
		setSelectedSessionErrors: (errors: TransferError[]) => {
			update(state => ({ ...state, selectedSessionErrors: errors }));
		},
		setLoading: (loading: boolean) => {
			update(state => ({ ...state, loading }));
		},
		setError: (error: string | null) => {
			update(state => ({ ...state, error }));
		},
		removeSession: (id: string) => {
			update(state => ({
				...state,
				sessions: state.sessions.filter(s => s.id !== id),
				selectedSession: state.selectedSession?.id === id ? null : state.selectedSession,
				selectedSessionErrors: state.selectedSession?.id === id ? [] : state.selectedSessionErrors
			}));
		},
		clear: () => {
			set({
				sessions: [],
				selectedSession: null,
				selectedSessionErrors: [],
				loading: false,
				error: null
			});
		},
		reset: () => set({
			sessions: [],
			selectedSession: null,
			selectedSessionErrors: [],
			loading: false,
			error: null
		})
	};
}

// Export stores
export const connectionsStore = createConnectionsStore();
export const compareStore = createCompareStore();
export const syncStore = createSyncStore();
export const appStore = createAppStore();
export const p2pStore = createP2pStore();
export const historyStore = createHistoryStore();
export const savedSessionsStore = createSavedSessionsStore();
export const transferStore = createTransferStore();
export const browserStore = createBrowserStore();

// Derived stores
export const activeConnections = derived(connectionsStore, $connections =>
	$connections.filter(c => c.connected)
);

export const hasActiveConnections = derived(activeConnections, $active =>
	$active.length > 0
);
