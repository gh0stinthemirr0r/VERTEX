//! EKLIPSE - Firewall Intelligence Monitor
//!
//! Real-time monitoring and predictive analysis for Palo Alto Networks firewalls.
//! Provides dual-channel telemetry collection (API + SSH), continuous polling loops,
//! and early warning detection.

// Core modules
pub mod commands;
pub mod types;
pub mod api_collector;
pub mod telemetry;
pub mod ssh_channel;
pub mod output_parser;
pub mod syntax_highlighter;

// Intelligence modules
pub mod anomaly;
pub mod predictor;
pub mod correlator;
pub mod scenarios;

// OVERWATCH Phase 3 modules
pub mod engine;
pub mod channel_mux;
pub mod time_series;
pub mod websocket;
pub mod log_loop;
pub mod baseline;
pub mod signatures;

// FIRESIGHT Phase 4 modules
pub mod firesight_types;
pub mod firesight_loop;
pub mod firesight_commands;

// OMNNIS Phase 5 modules
pub mod omnnis;

// Session logging
pub mod session_logger;
pub mod session_logger_commands;

// Re-exports
pub use commands::*;
pub use types::*;
pub use ssh_channel::*;
pub use output_parser::*;
pub use syntax_highlighter::*;
pub use anomaly::*;
pub use predictor::{
    PredictionScenario, TriggerCondition, ConditionType, ActivePrediction,
    PredictionEngine,
};
pub use correlator::*;
pub use scenarios::{
    ScenarioConfig, ScenarioCategory, PollingProfileType,
    get_scenario, get_scenarios_by_category, get_scenario_summaries, ScenarioSummary,
};
pub use engine::{OverwatchEngine, EngineConfig, EngineState, EngineHealth, EngineEvent};
pub use channel_mux::{ChannelMultiplexer, ChannelPreference, DataQuality, QualifiedDataPoint, MuxConfig};
pub use time_series::{TimeSeriesStore, MetricSeries, BaselineProfile, RetentionPolicy, RollupInterval};
pub use websocket::{BroadcastHub, WsMessage, MetricUpdate, AlertMessage, PredictionMessage, broadcast_hub};
pub use log_loop::{LogLoopEngine, LogEntry, LogFilter, LogFilterType, LogPattern, LogLoopConfig};
pub use baseline::{BaselineManager, MetricBaseline, BaselineStats, DeviationAnalysis};
pub use signatures::{SignatureMatcher, FailureSignature, SignatureMatch, TelemetryContext};

// FIRESIGHT Phase 4 exports
pub use firesight_types::{
    FirewallIdentity, HaRole, FiresightMetricPoint, FiresightMetricUnit, DataChannel,
    ResourceSnapshot, DataplaneCpu, CounterMetric, CounterSeverity,
    PbpStatus, PbpZone, PbpBlockedIp, SessionMetrics, FiresightHaState,
    InterfaceMetric, InterfaceState, BgpPeer, BgpPeerState, IpsecTunnel, IpsecTunnelState,
    GpGatewayStats, FiresightAlert, FiresightAlertSeverity,
    FiresightScenario, LoopCommand, LoopTier, FiresightDashboardLayout, DashboardWidget,
    GridPosition, WidgetType, FiresightPrediction, TrendDirection, PredictionMethod,
    FiresightLogEntry, LogSourceType, LogSeverity, LoopStatus, FiresightConnectionStatus,
    EarlyWarningSignal, SignalCondition, ConditionOperator, ProcessInfo, ProcessTable,
    BuiltinScenario,
};
pub use firesight_loop::{
    FiresightLoopEngine, FiresightLoopConfig, LoopState, LoopEvent, LoopControlCommand,
    SshCommandDef, get_default_commands, get_builtin_signals, evaluate_signal,
};
pub use firesight_commands::{
    FiresightState, FiresightResponse, FiresightSnapshot, FirewallListEntry,
    get_firesight_handlers,
};

// OMNNIS Phase 5 exports
pub use omnnis::{
    OmnnisState, OmnnisError, OmnnisSessionInfo, OmnnisScenario,
    MetricSnapshot as OmnnisMetricSnapshot, EarlyWarning, WarningTier, ConsoleEntry,
    QuickCommand as OmnnisQuickCommand, get_omnnis_handlers,
};

// Session logging exports
pub use session_logger::{
    SessionLogger, SessionLoggerConfig, SessionLogEntry, SessionStats,
    session_logger, EKLIPSE_SESSION_LOGGER,
};
pub use session_logger_commands::{
    eklipse_get_session_logger_settings, eklipse_save_session_logger_settings,
    eklipse_get_default_session_log_directory, eklipse_start_session_log,
    eklipse_end_session_log, eklipse_is_session_logging, eklipse_get_session_log_stats,
    eklipse_get_active_log_sessions, eklipse_open_session_logs_directory,
    get_session_logger_handlers,
};
