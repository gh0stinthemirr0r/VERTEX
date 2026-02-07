// ═══════════════════════════════════════════════════════════════════════════════
// BEHAVIOR BASELINE ENGINE - TypeScript Types & API Client
// Enterprise-Grade Type Definitions and Service Layer
// ═══════════════════════════════════════════════════════════════════════════════

import { apiCall } from '$lib/api/client';

// ═══════════════════════════════════════════════════════════════════════════════
// CORE TYPES
// ═══════════════════════════════════════════════════════════════════════════════

export type TrendDirection = 'StrongUp' | 'Up' | 'Stable' | 'Down' | 'StrongDown';
export type AnomalySeverity = 'Critical' | 'High' | 'Medium' | 'Low' | 'Info';
export type HealthGrade = 'Excellent' | 'Good' | 'Fair' | 'Poor' | 'Critical';
export type AlertType = 'AnomalyDetected' | 'ThresholdBreached' | 'TrendChange' | 'ForecastWarning' | 'CorrelationChange' | 'HealthDegraded';
export type CorrelationStrength = 'VeryStrong' | 'Strong' | 'Moderate' | 'Weak' | 'None';
export type CorrelationDirection = 'Positive' | 'Negative' | 'None';
export type ForecastModel = 'ExponentialSmoothing' | 'MovingAverage' | 'LinearRegression' | 'SeasonalDecomposition';

export type MetricCategory = 
  | 'authorization_rules'
  | 'vlan_assignments'
  | 'device_types'
  | 'authentication_volume'
  | 'posture_compliance'
  | 'profile_changes'
  | 'failed_authentications'
  | 'session_durations'
  | 'network_locations'
  | 'security_groups';

// ═══════════════════════════════════════════════════════════════════════════════
// DATA STRUCTURES
// ═══════════════════════════════════════════════════════════════════════════════

export interface BaselineMetric {
  id: string;
  name: string;
  category: MetricCategory;
  current_value: number;
  baseline_value: number;
  std_deviation: number;
  change_percentage: number;
  trend: TrendDirection;
  z_score: number;
  is_anomaly: boolean;
  anomaly_severity?: AnomalySeverity;
  percentile_rank: number;
  sparkline: number[];
  forecast_value?: number;
  forecast_confidence?: number;
  metadata: Record<string, unknown>;
  last_updated: string;
}

export interface CategorySummary {
  category: MetricCategory;
  display_name: string;
  icon: string;
  total_metrics: number;
  anomaly_count: number;
  critical_count: number;
  high_count: number;
  avg_change_percentage: number;
  dominant_trend: TrendDirection;
  health_score: number;
  metrics: BaselineMetric[];
}

export interface DetectedAnomaly {
  id: string;
  metric_id: string;
  metric_name: string;
  category: MetricCategory;
  severity: AnomalySeverity;
  detected_at: string;
  current_value: number;
  expected_value: number;
  deviation: number;
  z_score: number;
  description: string;
  possible_causes: string[];
  recommended_actions: string[];
  related_metrics: string[];
  acknowledged: boolean;
  acknowledged_at?: string;
  acknowledged_by?: string;
  resolved: boolean;
  resolved_at?: string;
}

export interface BaselineAlert {
  id: string;
  alert_type: AlertType;
  severity: AnomalySeverity;
  title: string;
  description: string;
  category: MetricCategory;
  metric_id?: string;
  metric_name?: string;
  created_at: string;
  acknowledged: boolean;
  acknowledged_at?: string;
  acknowledged_by?: string;
  dismissed: boolean;
  actions: AlertAction[];
}

export interface AlertAction {
  action_type: string;
  label: string;
  url?: string;
  data?: unknown;
}

export interface MetricCorrelation {
  metric_a_id: string;
  metric_a_name: string;
  metric_b_id: string;
  metric_b_name: string;
  correlation_coefficient: number;
  strength: CorrelationStrength;
  direction: CorrelationDirection;
  sample_size: number;
  p_value?: number;
  description: string;
}

export interface MetricForecast {
  metric_id: string;
  metric_name: string;
  category: MetricCategory;
  generated_at: string;
  horizon_hours: number;
  forecast_points: ForecastPoint[];
  model: ForecastModel;
  confidence: number;
  predicted_trend: TrendDirection;
  summary: string;
}

export interface ForecastPoint {
  timestamp: string;
  predicted_value: number;
  lower_bound: number;
  upper_bound: number;
  confidence: number;
}

export interface SeverityBreakdown {
  critical: number;
  high: number;
  medium: number;
  low: number;
  info: number;
}

export interface HistoricalComparison {
  previous_period_health: number;
  health_change: number;
  previous_anomaly_count: number;
  anomaly_change: number;
  trend_summary: string;
}

export interface TimeAnalysis {
  peak_activity_hour: number;
  lowest_activity_hour: number;
  business_hours_percentage: number;
  weekend_vs_weekday_ratio: number;
  hourly_distribution: HourlyDistribution[];
}

export interface HourlyDistribution {
  hour: number;
  avg_volume: number;
  baseline_volume: number;
  deviation_percentage: number;
}

export interface AnalysisRecommendation {
  id: string;
  priority: number;
  category: string;
  title: string;
  description: string;
  impact: string;
  effort: string;
  related_metrics: string[];
}

// ═══════════════════════════════════════════════════════════════════════════════
// ANALYSIS RESPONSE
// ═══════════════════════════════════════════════════════════════════════════════

export interface BaselineAnalysis {
  analysis_id: string;
  generated_at: string;
  baseline_window_days: number;
  comparison_window_days: number;
  connection_id?: string;
  overall_health_score: number;
  overall_health_grade: HealthGrade;
  overall_trend: TrendDirection;
  total_metrics_analyzed: number;
  total_anomalies: number;
  severity_breakdown: SeverityBreakdown;
  category_summaries: CategorySummary[];
  top_trending_up: BaselineMetric[];
  top_trending_down: BaselineMetric[];
  active_anomalies: DetectedAnomaly[];
  active_alerts: BaselineAlert[];
  correlations: MetricCorrelation[];
  forecasts: MetricForecast[];
  historical_comparison: HistoricalComparison;
  rule_metrics: BaselineMetric[];
  vlan_metrics: BaselineMetric[];
  device_type_metrics: BaselineMetric[];
  auth_volume_metrics: BaselineMetric[];
  time_analysis: TimeAnalysis;
  recommendations: AnalysisRecommendation[];
}

// ═══════════════════════════════════════════════════════════════════════════════
// CONFIGURATION
// ═══════════════════════════════════════════════════════════════════════════════

export interface BaselineEngineConfig {
  baseline_window_days: number;
  comparison_window_days: number;
  min_data_points: number;
  anomaly_z_threshold: number;
  significant_change_threshold: number;
  forecasting_enabled: boolean;
  forecast_horizon_hours: number;
  smoothing_alpha: number;
  streaming_enabled: boolean;
  streaming_interval_secs: number;
  correlation_enabled: boolean;
  correlation_threshold: number;
  history_retention_days: number;
  alert_cooldown_minutes: number;
  seasonal_adjustment_enabled: boolean;
  business_hours_start: number;
  business_hours_end: number;
}

export interface EngineStatus {
  healthy: boolean;
  analysis_in_progress: boolean;
  last_analysis_time?: string;
  active_anomaly_count: number;
  active_alert_count: number;
  config: BaselineEngineConfig;
}

// ═══════════════════════════════════════════════════════════════════════════════
// API REQUEST/RESPONSE TYPES
// ═══════════════════════════════════════════════════════════════════════════════

export interface AnalysisRequestParams {
  connectionId?: string;
  time_range_days?: number;
  include_forecasts?: boolean;
  include_correlations?: boolean;
}

export interface AnomalyQueryParams {
  severity?: AnomalySeverity;
  category?: MetricCategory;
  acknowledged?: boolean;
}

export interface ConfigUpdateRequest {
  baseline_window_days?: number;
  comparison_window_days?: number;
  anomaly_z_threshold?: number;
  significant_change_threshold?: number;
  forecasting_enabled?: boolean;
  correlation_enabled?: boolean;
  streaming_enabled?: boolean;
  alert_cooldown_minutes?: number;
}

export interface AnomaliesResponse {
  total: number;
  anomalies: DetectedAnomaly[];
}

export interface AlertsResponse {
  total: number;
  alerts: BaselineAlert[];
}

export interface ApiSuccessResponse {
  success: boolean;
  message: string;
}

export interface ConfigResponse {
  success: boolean;
  config: BaselineEngineConfig;
}

// ═══════════════════════════════════════════════════════════════════════════════
// STREAMING EVENTS
// ═══════════════════════════════════════════════════════════════════════════════

export type BaselineStreamEvent =
  | { event_type: 'metric_update'; metric: BaselineMetric; timestamp: string }
  | { event_type: 'anomaly_detected'; anomaly: DetectedAnomaly; timestamp: string }
  | { event_type: 'alert_triggered'; alert: BaselineAlert; timestamp: string }
  | { event_type: 'health_change'; previous_score: number; new_score: number; previous_grade: HealthGrade; new_grade: HealthGrade; timestamp: string }
  | { event_type: 'analysis_complete'; analysis_id: string; summary: AnalysisSummary; timestamp: string };

export interface AnalysisSummary {
  health_score: number;
  health_grade: HealthGrade;
  total_metrics: number;
  anomaly_count: number;
  alert_count: number;
}

// ═══════════════════════════════════════════════════════════════════════════════
// API CLIENT SERVICE
// ═══════════════════════════════════════════════════════════════════════════════

export class BaselineEngineService {
  private static readonly BASE_PATH = '/api/cisco/baseline';

  /**
   * Run baseline analysis
   */
  static async runAnalysis(params: AnalysisRequestParams): Promise<BaselineAnalysis> {
    const queryParams = new URLSearchParams();
    if (params.connectionId) queryParams.set('connectionId', params.connectionId);
    if (params.time_range_days) queryParams.set('time_range_days', params.time_range_days.toString());
    if (params.include_forecasts !== undefined) queryParams.set('include_forecasts', params.include_forecasts.toString());
    if (params.include_correlations !== undefined) queryParams.set('include_correlations', params.include_correlations.toString());
    
    const query = queryParams.toString();
    return apiCall<BaselineAnalysis>(`${this.BASE_PATH}${query ? `?${query}` : ''}`);
  }

  /**
   * Get last analysis result
   */
  static async getLastAnalysis(): Promise<BaselineAnalysis> {
    return apiCall<BaselineAnalysis>(`${this.BASE_PATH}/last`);
  }

  /**
   * Get engine status
   */
  static async getStatus(): Promise<EngineStatus> {
    return apiCall<EngineStatus>(`${this.BASE_PATH}/status`);
  }

  /**
   * Get active anomalies
   */
  static async getAnomalies(params?: AnomalyQueryParams): Promise<AnomaliesResponse> {
    const queryParams = new URLSearchParams();
    if (params?.severity) queryParams.set('severity', params.severity);
    if (params?.category) queryParams.set('category', params.category);
    if (params?.acknowledged !== undefined) queryParams.set('acknowledged', params.acknowledged.toString());
    
    const query = queryParams.toString();
    return apiCall<AnomaliesResponse>(`${this.BASE_PATH}/anomalies${query ? `?${query}` : ''}`);
  }

  /**
   * Get single anomaly by ID
   */
  static async getAnomaly(anomalyId: string): Promise<DetectedAnomaly> {
    return apiCall<DetectedAnomaly>(`${this.BASE_PATH}/anomaly/${anomalyId}`);
  }

  /**
   * Acknowledge an anomaly
   */
  static async acknowledgeAnomaly(anomalyId: string, acknowledgedBy?: string): Promise<ApiSuccessResponse> {
    return apiCall<ApiSuccessResponse>(`${this.BASE_PATH}/anomaly/${anomalyId}/acknowledge`, {
      method: 'POST',
      body: acknowledgedBy ? JSON.stringify({ acknowledged_by: acknowledgedBy }) : undefined,
    });
  }

  /**
   * Resolve an anomaly
   */
  static async resolveAnomaly(anomalyId: string): Promise<ApiSuccessResponse> {
    return apiCall<ApiSuccessResponse>(`${this.BASE_PATH}/anomaly/${anomalyId}/resolve`, {
      method: 'POST',
    });
  }

  /**
   * Get active alerts
   */
  static async getAlerts(): Promise<AlertsResponse> {
    return apiCall<AlertsResponse>(`${this.BASE_PATH}/alerts`);
  }

  /**
   * Acknowledge an alert
   */
  static async acknowledgeAlert(alertId: string): Promise<ApiSuccessResponse> {
    return apiCall<ApiSuccessResponse>(`${this.BASE_PATH}/alert/${alertId}/acknowledge`, {
      method: 'POST',
    });
  }

  /**
   * Dismiss an alert
   */
  static async dismissAlert(alertId: string): Promise<ApiSuccessResponse> {
    return apiCall<ApiSuccessResponse>(`${this.BASE_PATH}/alert/${alertId}/dismiss`, {
      method: 'POST',
    });
  }

  /**
   * Get engine configuration
   */
  static async getConfig(): Promise<BaselineEngineConfig> {
    return apiCall<BaselineEngineConfig>(`${this.BASE_PATH}/config`);
  }

  /**
   * Update engine configuration
   */
  static async updateConfig(config: ConfigUpdateRequest): Promise<ConfigResponse> {
    return apiCall<ConfigResponse>(`${this.BASE_PATH}/config`, {
      method: 'PUT',
      body: JSON.stringify(config),
    });
  }

  /**
   * Create WebSocket connection for real-time streaming
   */
  static createStreamConnection(onEvent: (event: BaselineStreamEvent) => void): WebSocket {
    const protocol = window.location.protocol === 'https:' ? 'wss:' : 'ws:';
    const ws = new WebSocket(`${protocol}//${window.location.host}${this.BASE_PATH}/stream`);
    
    ws.onmessage = (event) => {
      try {
        const data = JSON.parse(event.data) as BaselineStreamEvent;
        onEvent(data);
      } catch (e) {
        console.error('Failed to parse stream event:', e);
      }
    };
    
    ws.onerror = (error) => {
      console.error('WebSocket error:', error);
    };
    
    return ws;
  }
}

// ═══════════════════════════════════════════════════════════════════════════════
// UTILITY FUNCTIONS
// ═══════════════════════════════════════════════════════════════════════════════

/**
 * Get display color for severity
 */
export function getSeverityColor(severity: AnomalySeverity): string {
  const colors: Record<AnomalySeverity, string> = {
    Critical: '#ef4444',
    High: '#f97316',
    Medium: '#eab308',
    Low: '#3b82f6',
    Info: '#6b7280',
  };
  return colors[severity];
}

/**
 * Get display color for health grade
 */
export function getHealthGradeColor(grade: HealthGrade): string {
  const colors: Record<HealthGrade, string> = {
    Excellent: '#22c55e',
    Good: '#4ade80',
    Fair: '#eab308',
    Poor: '#f97316',
    Critical: '#ef4444',
  };
  return colors[grade];
}

/**
 * Get display color for trend
 */
export function getTrendColor(trend: TrendDirection): string {
  const colors: Record<TrendDirection, string> = {
    StrongUp: '#22c55e',
    Up: '#4ade80',
    Stable: '#6b7280',
    Down: '#f87171',
    StrongDown: '#ef4444',
  };
  return colors[trend];
}

/**
 * Format percentage with sign
 */
export function formatPercentage(value: number, decimals = 1): string {
  const sign = value >= 0 ? '+' : '';
  return `${sign}${value.toFixed(decimals)}%`;
}

/**
 * Format large numbers with K/M suffix
 */
export function formatNumber(value: number): string {
  if (value >= 1_000_000) {
    return `${(value / 1_000_000).toFixed(1)}M`;
  } else if (value >= 1_000) {
    return `${(value / 1_000).toFixed(1)}K`;
  }
  return value.toFixed(0);
}

/**
 * Format ISO date string to readable format
 */
export function formatDateTime(isoString: string): string {
  const date = new Date(isoString);
  return date.toLocaleString('en-US', {
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  });
}

/**
 * Format relative time (e.g., "5 minutes ago")
 */
export function formatRelativeTime(isoString: string): string {
  const date = new Date(isoString);
  const now = new Date();
  const diffMs = now.getTime() - date.getTime();
  const diffMins = Math.floor(diffMs / 60000);
  const diffHours = Math.floor(diffMs / 3600000);
  const diffDays = Math.floor(diffMs / 86400000);

  if (diffMins < 1) return 'Just now';
  if (diffMins < 60) return `${diffMins} minute${diffMins > 1 ? 's' : ''} ago`;
  if (diffHours < 24) return `${diffHours} hour${diffHours > 1 ? 's' : ''} ago`;
  if (diffDays < 7) return `${diffDays} day${diffDays > 1 ? 's' : ''} ago`;
  return formatDateTime(isoString);
}

/**
 * Generate SVG sparkline path
 */
export function generateSparklinePath(data: number[], width = 80, height = 24): string {
  if (!data || data.length < 2) return '';
  
  const min = Math.min(...data);
  const max = Math.max(...data);
  const range = max - min || 1;
  
  return data.map((value, index) => {
    const x = (index / (data.length - 1)) * width;
    const y = height - ((value - min) / range) * height;
    return `${x},${y}`;
  }).join(' ');
}

/**
 * Calculate severity badge classes
 */
export function getSeverityBadgeClasses(severity: AnomalySeverity): string {
  const classes: Record<AnomalySeverity, string> = {
    Critical: 'bg-red-500/20 text-red-400 border-red-500/40',
    High: 'bg-orange-500/20 text-orange-400 border-orange-500/40',
    Medium: 'bg-yellow-500/20 text-yellow-400 border-yellow-500/40',
    Low: 'bg-blue-500/20 text-blue-400 border-blue-500/40',
    Info: 'bg-gray-500/20 text-gray-400 border-gray-500/40',
  };
  return classes[severity];
}

/**
 * Get category display info
 */
export function getCategoryInfo(category: MetricCategory): { name: string; icon: string } {
  const info: Record<MetricCategory, { name: string; icon: string }> = {
    authorization_rules: { name: 'Authorization Rules', icon: 'shield-check' },
    vlan_assignments: { name: 'VLAN Assignments', icon: 'network' },
    device_types: { name: 'Device Types', icon: 'laptop' },
    authentication_volume: { name: 'Authentication Volume', icon: 'activity' },
    posture_compliance: { name: 'Posture Compliance', icon: 'clipboard-check' },
    profile_changes: { name: 'Profile Changes', icon: 'user-cog' },
    failed_authentications: { name: 'Failed Authentications', icon: 'alert-triangle' },
    session_durations: { name: 'Session Durations', icon: 'clock' },
    network_locations: { name: 'Network Locations', icon: 'map-pin' },
    security_groups: { name: 'Security Groups', icon: 'lock' },
  };
  return info[category] || { name: category, icon: 'layers' };
}

// ═══════════════════════════════════════════════════════════════════════════════
// SVELTE STORE HELPERS
// ═══════════════════════════════════════════════════════════════════════════════

import { writable, derived, type Writable, type Readable } from 'svelte/store';

/**
 * Create a baseline engine store with reactive state
 */
export function createBaselineStore() {
  const analysis: Writable<BaselineAnalysis | null> = writable(null);
  const loading: Writable<boolean> = writable(false);
  const error: Writable<string | null> = writable(null);
  const config: Writable<BaselineEngineConfig | null> = writable(null);
  
  // Derived stores
  const anomalies: Readable<DetectedAnomaly[]> = derived(
    analysis,
    ($analysis) => $analysis?.active_anomalies ?? []
  );
  
  const alerts: Readable<BaselineAlert[]> = derived(
    analysis,
    ($analysis) => $analysis?.active_alerts ?? []
  );
  
  const healthScore: Readable<number> = derived(
    analysis,
    ($analysis) => $analysis?.overall_health_score ?? 0
  );
  
  const healthGrade: Readable<HealthGrade | null> = derived(
    analysis,
    ($analysis) => $analysis?.overall_health_grade ?? null
  );

  // Actions
  async function runAnalysis(params: AnalysisRequestParams) {
    loading.set(true);
    error.set(null);
    
    try {
      const result = await BaselineEngineService.runAnalysis(params);
      analysis.set(result);
    } catch (e) {
      error.set(e instanceof Error ? e.message : String(e));
    } finally {
      loading.set(false);
    }
  }

  async function loadConfig() {
    try {
      const result = await BaselineEngineService.getConfig();
      config.set(result);
    } catch (e) {
      console.error('Failed to load config:', e);
    }
  }

  async function updateConfig(updates: ConfigUpdateRequest) {
    try {
      const result = await BaselineEngineService.updateConfig(updates);
      if (result.success) {
        config.set(result.config);
      }
    } catch (e) {
      console.error('Failed to update config:', e);
    }
  }

  async function acknowledgeAnomaly(anomalyId: string) {
    try {
      await BaselineEngineService.acknowledgeAnomaly(anomalyId);
      // Update local state
      analysis.update(($analysis) => {
        if (!$analysis) return null;
        return {
          ...$analysis,
          active_anomalies: $analysis.active_anomalies.map((a) =>
            a.id === anomalyId ? { ...a, acknowledged: true, acknowledged_at: new Date().toISOString() } : a
          ),
        };
      });
    } catch (e) {
      console.error('Failed to acknowledge anomaly:', e);
    }
  }

  async function resolveAnomaly(anomalyId: string) {
    try {
      await BaselineEngineService.resolveAnomaly(anomalyId);
      // Update local state
      analysis.update(($analysis) => {
        if (!$analysis) return null;
        return {
          ...$analysis,
          active_anomalies: $analysis.active_anomalies.map((a) =>
            a.id === anomalyId ? { ...a, resolved: true, resolved_at: new Date().toISOString() } : a
          ),
        };
      });
    } catch (e) {
      console.error('Failed to resolve anomaly:', e);
    }
  }

  return {
    // State
    analysis,
    loading,
    error,
    config,
    anomalies,
    alerts,
    healthScore,
    healthGrade,
    // Actions
    runAnalysis,
    loadConfig,
    updateConfig,
    acknowledgeAnomaly,
    resolveAnomaly,
  };
}

export type BaselineStore = ReturnType<typeof createBaselineStore>;

