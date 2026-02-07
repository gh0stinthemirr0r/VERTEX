// WebSocket client for real-time updates in web mode
import { isTauri } from './client';
import { listen } from '@tauri-apps/api/event';

export type WebSocketEventType = 
  | 'pull_progress'
  | 'pull_completed'
  | 'hygiene_progress'
  | 'hygiene_done'
  | 'hygiene_error'
  | 'hygiene_overlap_reports'
  | 'hygiene_unused_reports'
  | 'hygiene_lint_reports'
  | 'hygiene_lifecycle_reports'
  | 'hygiene_compliance_reports'
  | 'density_progress'
  | 'lifecycle_job_progress'
  | 'edl_progress'
  | 'edl_done'
  | 'edl_error'
  | 'ha_progress'
  | 'ha_done'
  | 'ha_error'
  | 'device_health_update';

type EventCallback = (payload: any) => void;

class WebSocketManager {
  private ws: WebSocket | null = null;
  private listeners: Map<WebSocketEventType, Set<EventCallback>> = new Map();
  private reconnectAttempts = 0;
  private maxReconnectAttempts = 5;
  private reconnectDelay = 1000;
  private isConnecting = false;
  private connectionPromise: Promise<void> | null = null;

  connect(url?: string): Promise<void> {
    // Auto-detect WebSocket URL based on current protocol
    if (!url) {
      if (typeof window !== 'undefined') {
        const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
        const hostname = window.location.hostname;
        url = `${protocol}//${hostname}:3000/ws`;
      } else {
        url = 'wss://localhost:3000/ws'; // Default to WSS for security
      }
    }
    if (isTauri()) {
      return Promise.resolve();
    }

    if (this.ws && this.ws.readyState === WebSocket.OPEN) {
      return Promise.resolve();
    }

    if (this.connectionPromise) {
      return this.connectionPromise;
    }

    this.isConnecting = true;
    this.connectionPromise = new Promise((resolve, reject) => {
      try {
        this.ws = new WebSocket(url);

        this.ws.onopen = () => {
          console.log('[WebSocket] Connected, readyState:', this.ws?.readyState);
          this.isConnecting = false;
          this.reconnectAttempts = 0;
          
          // Send authentication token if available
          const token = localStorage.getItem('jwt_token') || localStorage.getItem('auth_token');
          if (token) {
            console.log('[WebSocket] Sending auth token...');
            this.ws?.send(JSON.stringify({ type: 'auth', token }));
          } else {
            console.warn('[WebSocket] No auth token found in localStorage');
          }
          
          resolve();
        };

        this.ws.onmessage = (event) => {
          try {
            const data = JSON.parse(event.data);
            const eventType = data.type;
            
            // Handle auth responses
            if (eventType === 'auth_success') {
              console.log('[WebSocket] Authentication successful');
              return;
            }
            if (eventType === 'auth_error') {
              console.error('[WebSocket] Authentication failed:', data.error);
              return;
            }
            
            // Handle regular events
            const wsEventType = eventType as WebSocketEventType;
            const payload = data.payload;

            console.log('[WebSocket] Received event:', wsEventType, payload);

            // Notify all listeners for this event type
            const callbacks = this.listeners.get(wsEventType);
            if (callbacks) {
              callbacks.forEach(callback => {
                try {
                  callback(payload);
                } catch (error) {
                  console.error(`[WebSocket] Error in callback for ${wsEventType}:`, error);
                }
              });
            } else {
              console.warn(`[WebSocket] No listeners registered for event type: ${wsEventType}`);
            }
          } catch (error) {
            console.error('[WebSocket] Failed to parse message:', error, event.data);
          }
        };

        this.ws.onerror = (error) => {
          console.error('[WebSocket] Connection error:', error);
          console.error('[WebSocket] Error details:', {
            readyState: this.ws?.readyState,
            url: url
          });
          this.isConnecting = false;
          // Don't reject immediately - let onclose handle it if connection fails
        };

        this.ws.onclose = (event) => {
          console.log('[WebSocket] Disconnected', {
            code: event.code,
            reason: event.reason,
            wasClean: event.wasClean
          });
          this.isConnecting = false;
          
          // Only reject if connection was never established
          if (this.connectionPromise && !this.isConnected()) {
            this.connectionPromise = null;
            reject(new Error(`WebSocket connection closed: ${event.code} ${event.reason || ''}`));
          } else {
            this.connectionPromise = null;
          }
          
          this.ws = null;

          // Attempt to reconnect
          if (this.reconnectAttempts < this.maxReconnectAttempts) {
            this.reconnectAttempts++;
            setTimeout(() => {
              console.log(`[WebSocket] Reconnecting (attempt ${this.reconnectAttempts})...`);
              this.connect(url).catch(err => console.error('[WebSocket] Reconnect failed:', err));
            }, this.reconnectDelay * this.reconnectAttempts);
          }
        };
      } catch (error) {
        console.error('[WebSocket] Failed to connect:', error);
        this.isConnecting = false;
        this.connectionPromise = null;
        reject(error);
      }
    });

    return this.connectionPromise;
  }

  disconnect(): void {
    if (this.ws) {
      this.ws.close();
      this.ws = null;
    }
    this.listeners.clear();
  }

  isConnected(): boolean {
    return this.ws !== null && this.ws.readyState === WebSocket.OPEN;
  }

  async ensureConnected(): Promise<void> {
    if (isTauri()) {
      return Promise.resolve();
    }

    if (this.isConnected()) {
      return Promise.resolve();
    }

    // Auto-detect API URL based on current protocol
    let apiUrl: string;
    if (import.meta.env.VITE_API_URL) {
      apiUrl = import.meta.env.VITE_API_URL;
    } else if (typeof window !== 'undefined') {
      const protocol = window.location.protocol === 'https:' ? 'https:' : 'http:';
      const hostname = window.location.hostname;
      apiUrl = `${protocol}//${hostname}:3000`;
    } else {
      apiUrl = 'https://localhost:3000';
    }
    const wsUrl = apiUrl.replace(/^http/, 'ws') + '/ws';
    
    if (this.connectionPromise) {
      return this.connectionPromise;
    }

    return this.connect(wsUrl);
  }

  on(eventType: WebSocketEventType, callback: EventCallback): () => void {
    if (!this.listeners.has(eventType)) {
      this.listeners.set(eventType, new Set());
    }
    this.listeners.get(eventType)!.add(callback);

    // Return unsubscribe function
    return () => {
      const callbacks = this.listeners.get(eventType);
      if (callbacks) {
        callbacks.delete(callback);
      }
    };
  }

  off(eventType: WebSocketEventType, callback: EventCallback): void {
    const callbacks = this.listeners.get(eventType);
    if (callbacks) {
      callbacks.delete(callback);
    }
  }
}

export const wsManager = new WebSocketManager();

// Unified event listener that works in both Tauri and web modes
export function listenToEvent(
  eventType: WebSocketEventType,
  callback: EventCallback
): () => void {
  if (isTauri()) {
    // Use Tauri event system
    let unlisten: (() => void) | null = null;
    listen(eventType, (event) => {
      callback(event.payload);
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      if (unlisten) unlisten();
    };
  } else {
    // Use WebSocket - ensure connection is established before registering listener
    // Auto-detect API URL based on current protocol
    let apiUrl: string;
    if (import.meta.env.VITE_API_URL) {
      apiUrl = import.meta.env.VITE_API_URL;
    } else if (typeof window !== 'undefined') {
      const protocol = window.location.protocol === 'https:' ? 'https:' : 'http:';
      const hostname = window.location.hostname;
      apiUrl = `${protocol}//${hostname}:3000`;
    } else {
      apiUrl = 'https://localhost:3000';
    }
    const wsUrl = apiUrl.replace(/^http/, 'ws') + '/ws';
    
    // Register listener immediately (will receive events once connected)
    const unsubscribe = wsManager.on(eventType, callback);
    
    // Ensure connection is established
    if (!wsManager.isConnected()) {
      wsManager.connect(wsUrl).catch(err => {
        console.error(`[WebSocket] Failed to connect for ${eventType}:`, err);
      });
    }
    
    return unsubscribe;
  }
}

// Initialize WebSocket connection when in web mode
if (typeof window !== 'undefined' && !isTauri()) {
  // Only auto-connect if we're not in a route that might cause issues
  // Delay connection to avoid interfering with page load
  setTimeout(() => {
    let apiUrl: string;
    if (import.meta.env.VITE_API_URL) {
      apiUrl = import.meta.env.VITE_API_URL;
    } else if (typeof window !== 'undefined') {
      const protocol = window.location.protocol === 'https:' ? 'https:' : 'http:';
      const hostname = window.location.hostname;
      apiUrl = `${protocol}//${hostname}:3000`;
    } else {
      apiUrl = 'http://localhost:3000';
    }
    const wsUrl = apiUrl.replace(/^http/, 'ws') + '/ws';
    console.log('[WebSocket] Auto-connecting to:', wsUrl);
    wsManager.connect(wsUrl).then(() => {
      console.log('[WebSocket] Auto-connection successful');
    }).catch(err => {
      console.error('[WebSocket] Auto-connection failed:', err);
    });
  }, 1000);
}

