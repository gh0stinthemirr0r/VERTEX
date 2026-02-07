// ═══════════════════════════════════════════════════════════════════════════════
// Session State Management with Svelte 5 Runes
// ═══════════════════════════════════════════════════════════════════════════════

import type { DiagnosticSession, SessionStatus, SystemIdentity } from '$api/types';

/**
 * Session state using Svelte 5 runes
 */
class SessionState {
	// State
	sessions = $state<Map<string, DiagnosticSession>>(new Map());
	activeSessionId = $state<string | null>(null);
	isConnecting = $state(false);
	error = $state<string | null>(null);

	// Derived
	activeSession = $derived(
		this.activeSessionId ? this.sessions.get(this.activeSessionId) : null
	);

	sessionList = $derived(
		Array.from(this.sessions.values())
	);

	hasActiveSessions = $derived(
		this.sessions.size > 0
	);

	isRunning = $derived(
		this.activeSession?.status === 'Running'
	);

	/**
	 * Add or update a session
	 */
	setSession(session: DiagnosticSession) {
		this.sessions.set(session.id, session);
	}

	/**
	 * Remove a session
	 */
	removeSession(sessionId: string) {
		this.sessions.delete(sessionId);
		if (this.activeSessionId === sessionId) {
			this.activeSessionId = null;
		}
	}

	/**
	 * Set active session
	 */
	setActiveSession(sessionId: string | null) {
		this.activeSessionId = sessionId;
	}

	/**
	 * Update session status
	 */
	updateStatus(sessionId: string, status: SessionStatus) {
		const session = this.sessions.get(sessionId);
		if (session) {
			this.sessions.set(sessionId, { ...session, status });
		}
	}

	/**
	 * Update system identity
	 */
	updateSystemIdentity(sessionId: string, identity: SystemIdentity) {
		const session = this.sessions.get(sessionId);
		if (session) {
			this.sessions.set(sessionId, { ...session, system_identity: identity });
		}
	}

	/**
	 * Set connecting state
	 */
	setConnecting(value: boolean) {
		this.isConnecting = value;
		if (value) {
			this.error = null;
		}
	}

	/**
	 * Set error
	 */
	setError(error: string | null) {
		this.error = error;
	}

	/**
	 * Clear all sessions
	 */
	clearAll() {
		this.sessions.clear();
		this.activeSessionId = null;
		this.error = null;
	}
}

export const sessionState = new SessionState();
