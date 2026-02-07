// ═══════════════════════════════════════════════════════════════════════════════
// TacENG Execution WebSocket Client
// Real-time updates for scenario execution progress
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Event types pushed from the backend via WebSocket
 */
export type TacEngEventType =
	| 'execution_started'
	| 'step_started'
	| 'step_completed'
	| 'command_executing'
	| 'finding_detected'
	| 'pattern_matched'
	| 'progress'
	| 'execution_completed'
	| 'execution_failed'
	| 'execution_cancelled';

/**
 * WebSocket event structure from backend
 */
export interface TacEngExecutionEvent {
	execution_id: string;
	event_type: TacEngEventType;
	data: Record<string, unknown>;
	timestamp: string;
}

/**
 * Event handler callback type
 */
export type ExecutionEventHandler = (event: TacEngExecutionEvent) => void;

/**
 * Connection state
 */
export type ConnectionState = 'disconnected' | 'connecting' | 'connected' | 'reconnecting';

/**
 * Configuration options for the WebSocket client
 */
export interface ExecutionWebSocketConfig {
	/** Maximum reconnection attempts (default: 5) */
	maxReconnectAttempts?: number;
	/** Base delay between reconnection attempts in ms (default: 1000) */
	reconnectBaseDelay?: number;
	/** Maximum delay between reconnection attempts in ms (default: 30000) */
	reconnectMaxDelay?: number;
	/** Ping interval in ms to keep connection alive (default: 30000) */
	pingInterval?: number;
}

const DEFAULT_CONFIG: Required<ExecutionWebSocketConfig> = {
	maxReconnectAttempts: 5,
	reconnectBaseDelay: 1000,
	reconnectMaxDelay: 30000,
	pingInterval: 30000
};

/**
 * WebSocket client for real-time TacENG execution updates
 *
 * Usage:
 * ```typescript
 * const client = new ExecutionWebSocketClient();
 *
 * client.on('progress', (event) => {
 *   console.log('Progress:', event.data.percent_complete);
 * });
 *
 * client.on('execution_completed', (event) => {
 *   console.log('Done!', event.data);
 * });
 *
 * await client.connect(executionId);
 * ```
 */
export class ExecutionWebSocketClient {
	private ws: WebSocket | null = null;
	private executionId: string | null = null;
	private config: Required<ExecutionWebSocketConfig>;
	private eventHandlers: Map<TacEngEventType | 'all' | 'error' | 'close', ExecutionEventHandler[]> =
		new Map();
	private connectionState: ConnectionState = 'disconnected';
	private reconnectAttempts = 0;
	private reconnectTimeout: ReturnType<typeof setTimeout> | null = null;
	private pingIntervalId: ReturnType<typeof setInterval> | null = null;

	constructor(config: ExecutionWebSocketConfig = {}) {
		this.config = { ...DEFAULT_CONFIG, ...config };
	}

	/**
	 * Get current connection state
	 */
	get state(): ConnectionState {
		return this.connectionState;
	}

	/**
	 * Check if connected
	 */
	get isConnected(): boolean {
		return this.connectionState === 'connected';
	}

	/**
	 * Connect to the WebSocket endpoint for an execution
	 */
	async connect(executionId: string): Promise<void> {
		if (this.ws && this.connectionState === 'connected') {
			// Already connected to same execution
			if (this.executionId === executionId) {
				return;
			}
			// Different execution - disconnect first
			this.disconnect();
		}

		this.executionId = executionId;
		this.connectionState = 'connecting';
		this.reconnectAttempts = 0;

		return this.doConnect();
	}

	/**
	 * Internal connection logic
	 */
	private doConnect(): Promise<void> {
		return new Promise((resolve, reject) => {
			if (!this.executionId) {
				reject(new Error('No execution ID set'));
				return;
			}

			// Build WebSocket URL
			const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
			const host = window.location.host;
			const url = `${protocol}//${host}/api/taceng/scenarios/executions/${this.executionId}/ws`;

			console.log('[TacENG WS] Connecting to:', url);

			try {
				this.ws = new WebSocket(url);
			} catch (error) {
				console.error('[TacENG WS] Failed to create WebSocket:', error);
				this.connectionState = 'disconnected';
				reject(error);
				return;
			}

			// Connection opened
			this.ws.onopen = () => {
				console.log('[TacENG WS] Connected to execution:', this.executionId);
				this.connectionState = 'connected';
				this.reconnectAttempts = 0;
				this.startPingInterval();
				resolve();
			};

			// Message received
			this.ws.onmessage = (messageEvent) => {
				try {
					const event: TacEngExecutionEvent = JSON.parse(messageEvent.data);
					console.log('[TacENG WS] Event received:', event.event_type);
					this.dispatchEvent(event);
				} catch (error) {
					console.error('[TacENG WS] Failed to parse message:', error);
				}
			};

			// Connection closed
			this.ws.onclose = (closeEvent) => {
				console.log('[TacENG WS] Connection closed:', closeEvent.code, closeEvent.reason);
				this.stopPingInterval();

				// Check if this was a normal close (terminal event)
				if (closeEvent.code === 1000) {
					this.connectionState = 'disconnected';
					this.dispatchCloseEvent();
					return;
				}

				// Abnormal close - attempt reconnection
				if (this.shouldReconnect()) {
					this.scheduleReconnect();
				} else {
					this.connectionState = 'disconnected';
					this.dispatchCloseEvent();
				}
			};

			// Connection error
			this.ws.onerror = (errorEvent) => {
				console.error('[TacENG WS] Error:', errorEvent);

				// If we're still connecting, reject the promise
				if (this.connectionState === 'connecting') {
					reject(new Error('WebSocket connection failed'));
				}

				// Dispatch error to handlers
				this.dispatchErrorEvent(new Error('WebSocket error'));
			};
		});
	}

	/**
	 * Disconnect from the WebSocket
	 */
	disconnect(): void {
		console.log('[TacENG WS] Disconnecting');

		// Clear reconnection timeout
		if (this.reconnectTimeout) {
			clearTimeout(this.reconnectTimeout);
			this.reconnectTimeout = null;
		}

		// Stop ping interval
		this.stopPingInterval();

		// Close WebSocket
		if (this.ws) {
			this.ws.onclose = null; // Prevent reconnection attempts
			this.ws.onerror = null;
			this.ws.onmessage = null;
			this.ws.onopen = null;

			if (this.ws.readyState === WebSocket.OPEN || this.ws.readyState === WebSocket.CONNECTING) {
				this.ws.close(1000, 'Client disconnected');
			}
			this.ws = null;
		}

		this.connectionState = 'disconnected';
		this.executionId = null;
	}

	/**
	 * Register an event handler
	 * @param eventType - The event type to listen for, or 'all' for all events
	 * @param handler - The callback function
	 * @returns Unsubscribe function
	 */
	on(
		eventType: TacEngEventType | 'all' | 'error' | 'close',
		handler: ExecutionEventHandler
	): () => void {
		const handlers = this.eventHandlers.get(eventType) || [];
		handlers.push(handler);
		this.eventHandlers.set(eventType, handlers);

		// Return unsubscribe function
		return () => {
			const current = this.eventHandlers.get(eventType) || [];
			this.eventHandlers.set(
				eventType,
				current.filter((h) => h !== handler)
			);
		};
	}

	/**
	 * Remove all handlers for an event type
	 */
	off(eventType: TacEngEventType | 'all' | 'error' | 'close'): void {
		this.eventHandlers.delete(eventType);
	}

	/**
	 * Remove all event handlers
	 */
	removeAllListeners(): void {
		this.eventHandlers.clear();
	}

	/**
	 * Dispatch an event to registered handlers
	 */
	private dispatchEvent(event: TacEngExecutionEvent): void {
		// Dispatch to specific event type handlers
		const specificHandlers = this.eventHandlers.get(event.event_type) || [];
		specificHandlers.forEach((handler) => {
			try {
				handler(event);
			} catch (error) {
				console.error('[TacENG WS] Error in event handler:', error);
			}
		});

		// Dispatch to 'all' handlers
		const allHandlers = this.eventHandlers.get('all') || [];
		allHandlers.forEach((handler) => {
			try {
				handler(event);
			} catch (error) {
				console.error('[TacENG WS] Error in event handler:', error);
			}
		});
	}

	/**
	 * Dispatch error event
	 */
	private dispatchErrorEvent(error: Error): void {
		const errorHandlers = this.eventHandlers.get('error') || [];
		const errorEvent: TacEngExecutionEvent = {
			execution_id: this.executionId || '',
			event_type: 'execution_failed',
			data: { error: error.message },
			timestamp: new Date().toISOString()
		};
		errorHandlers.forEach((handler) => {
			try {
				handler(errorEvent);
			} catch (e) {
				console.error('[TacENG WS] Error in error handler:', e);
			}
		});
	}

	/**
	 * Dispatch close event
	 */
	private dispatchCloseEvent(): void {
		const closeHandlers = this.eventHandlers.get('close') || [];
		const closeEvent: TacEngExecutionEvent = {
			execution_id: this.executionId || '',
			event_type: 'execution_completed',
			data: {},
			timestamp: new Date().toISOString()
		};
		closeHandlers.forEach((handler) => {
			try {
				handler(closeEvent);
			} catch (error) {
				console.error('[TacENG WS] Error in close handler:', error);
			}
		});
	}

	/**
	 * Check if we should attempt reconnection
	 */
	private shouldReconnect(): boolean {
		return (
			this.reconnectAttempts < this.config.maxReconnectAttempts && this.executionId !== null
		);
	}

	/**
	 * Schedule a reconnection attempt
	 */
	private scheduleReconnect(): void {
		if (!this.shouldReconnect()) {
			return;
		}

		this.connectionState = 'reconnecting';
		this.reconnectAttempts++;

		// Exponential backoff with jitter
		const delay = Math.min(
			this.config.reconnectBaseDelay * Math.pow(2, this.reconnectAttempts - 1) +
				Math.random() * 1000,
			this.config.reconnectMaxDelay
		);

		console.log(
			`[TacENG WS] Reconnecting in ${Math.round(delay)}ms (attempt ${this.reconnectAttempts}/${this.config.maxReconnectAttempts})`
		);

		this.reconnectTimeout = setTimeout(async () => {
			try {
				await this.doConnect();
			} catch (error) {
				console.error('[TacENG WS] Reconnection failed:', error);
				// Will retry via onclose handler if attempts remain
			}
		}, delay);
	}

	/**
	 * Start ping interval to keep connection alive
	 */
	private startPingInterval(): void {
		this.stopPingInterval();
		this.pingIntervalId = setInterval(() => {
			if (this.ws && this.ws.readyState === WebSocket.OPEN) {
				// Send ping - the server will respond with pong automatically
				// Note: Browser WebSocket doesn't expose ping/pong frames directly,
				// but the connection will stay alive through normal traffic
			}
		}, this.config.pingInterval);
	}

	/**
	 * Stop ping interval
	 */
	private stopPingInterval(): void {
		if (this.pingIntervalId) {
			clearInterval(this.pingIntervalId);
			this.pingIntervalId = null;
		}
	}
}

/**
 * Create a new WebSocket client for execution updates
 */
export function createExecutionWebSocket(
	config?: ExecutionWebSocketConfig
): ExecutionWebSocketClient {
	return new ExecutionWebSocketClient(config);
}

export default ExecutionWebSocketClient;
