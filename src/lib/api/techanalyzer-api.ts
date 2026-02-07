// ═══════════════════════════════════════════════════════════════════════════════
// Tech Analyzer API Client
// PA-TACENG - Tech Support File Analysis
// Uses Tauri invoke commands instead of HTTP API
// ═══════════════════════════════════════════════════════════════════════════════

import { invoke } from '@tauri-apps/api/core';
import type {
    SessionSummary,
    TechFinding,
    Severity,
    TechAnalysisScore,
    ComparisonResult,
} from '$lib/types/techanalyzer';

// ─────────────────────────────────────────────────────────────────────────────
// Response Types
// ─────────────────────────────────────────────────────────────────────────────

export interface AnalysisStartResponse {
    session_id: string;
    status: string;
    message: string;
}

export interface SessionListResponse {
    sessions: SessionSummary[];
    total: number;
}

export interface FindingsResponse {
    session_id: string;
    findings: TechFinding[];
    total: number;
}

export interface SessionResponse {
    session_id: string;
    filename: string;
    status: string;
    created_at: string;
    firewall_hostname?: string;
    score?: number;
    findings_summary: FindingsSummary;
    results?: SessionResults;
}

export interface FindingsSummary {
    critical: number;
    high: number;
    medium: number;
    low: number;
    info: number;
}

export interface SessionResults {
    completed_at?: string;
    score?: TechAnalysisScore;
}

// ─────────────────────────────────────────────────────────────────────────────
// API Client
// ─────────────────────────────────────────────────────────────────────────────

export const techAnalyzerApi = {
    /**
     * Analyze a tech support file from a local path
     */
    async analyzeFile(filePath: string): Promise<AnalysisStartResponse> {
        return invoke<AnalysisStartResponse>('techanalyzer_analyze_file', {
            filePath
        });
    },

    /**
     * List all analysis sessions
     */
    async listSessions(options?: { limit?: number }): Promise<SessionListResponse> {
        return invoke<SessionListResponse>('techanalyzer_list_sessions', {
            limit: options?.limit
        });
    },

    /**
     * Get session details
     */
    async getSession(sessionId: string): Promise<SessionResponse> {
        return invoke<SessionResponse>('techanalyzer_get_session', {
            sessionId
        });
    },

    /**
     * Get findings for a session
     */
    async getFindings(sessionId: string, severity?: Severity): Promise<FindingsResponse> {
        return invoke<FindingsResponse>('techanalyzer_get_findings', {
            sessionId,
            severity
        });
    },

    /**
     * Delete a session
     */
    async deleteSession(sessionId: string): Promise<boolean> {
        return invoke<boolean>('techanalyzer_delete_session', {
            sessionId
        });
    },

    /**
     * Generate a report
     */
    async generateReport(
        sessionId: string,
        format: 'html' | 'csv' | 'xlsx' | 'pdf',
        outputPath: string
    ): Promise<string> {
        return invoke<string>('techanalyzer_generate_report', {
            sessionId,
            format,
            outputPath
        });
    },

    /**
     * Compare two sessions
     */
    async compareSessions(baselineId: string, comparisonId: string): Promise<ComparisonResult> {
        return invoke<ComparisonResult>('techanalyzer_compare_sessions', {
            baselineId,
            comparisonId
        });
    },

    /**
     * Poll session status until completion
     */
    async waitForCompletion(
        sessionId: string,
        onProgress?: (session: SessionResponse) => void,
        pollInterval = 2000,
        timeout = 300000
    ): Promise<SessionResponse> {
        const startTime = Date.now();

        while (Date.now() - startTime < timeout) {
            const session = await this.getSession(sessionId);

            if (onProgress) {
                onProgress(session);
            }

            const status = session.status.toLowerCase();
            if (status === 'completed' || status === 'failed') {
                return session;
            }

            await new Promise(resolve => setTimeout(resolve, pollInterval));
        }

        throw new Error('Analysis timeout');
    },
};

// ─────────────────────────────────────────────────────────────────────────────
// Helper Functions
// ─────────────────────────────────────────────────────────────────────────────

/**
 * Format file size for display
 */
export function formatFileSize(bytes: number): string {
    if (bytes === 0) return '0 B';
    const k = 1024;
    const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
}

/**
 * Get severity badge class
 */
export function getSeverityClass(severity: Severity): string {
    return `severity-${severity}`;
}

/**
 * Get grade badge class
 */
export function getGradeClass(grade: string): string {
    return `grade-${grade.toLowerCase()}`;
}

/**
 * Calculate total findings count
 */
export function getTotalFindings(findings: TechFinding[]): number {
    return findings.length;
}

/**
 * Group findings by severity
 */
export function groupFindingsBySeverity(findings: TechFinding[]): Record<Severity, TechFinding[]> {
    const grouped: Record<Severity, TechFinding[]> = {
        critical: [],
        high: [],
        medium: [],
        low: [],
        info: [],
    };

    for (const finding of findings) {
        grouped[finding.severity].push(finding);
    }

    return grouped;
}

/**
 * Group findings by category
 */
export function groupFindingsByCategory(findings: TechFinding[]): Record<string, TechFinding[]> {
    const grouped: Record<string, TechFinding[]> = {};

    for (const finding of findings) {
        if (!grouped[finding.category]) {
            grouped[finding.category] = [];
        }
        grouped[finding.category].push(finding);
    }

    return grouped;
}

export default techAnalyzerApi;
