//! OMNNIS — Predictive Firewall Intelligence & Monitoring Platform
//!
//! Phase 5 of VERTEX EKLIPSE module providing:
//! - Dual-channel data acquisition (API + SSH)
//! - Real-time metrics streaming via WebSocket
//! - Predictive intelligence with trend analysis
//! - Multi-tier early warning system
//! - Scenario-driven monitoring profiles
//! - Embedded SSH terminal with PAN-OS syntax highlighting

pub mod types;
pub mod session;
pub mod commands;
pub mod api_poller;
pub mod metric_store;
pub mod parsers;
pub mod log_loop;
pub mod websocket;
pub mod patterns;
pub mod baseline;
pub mod ews;

// Intelligence submodules
pub mod intelligence;

// Warning submodules
pub mod warnings;

// Session logging
pub mod session_logger;
pub mod session_logger_commands;

// Re-exports
pub use types::*;
pub use session::*;
pub use commands::*;

// Session logging exports
pub use session_logger::{
    OmnnisSessionLogger, OmnnisLoggerConfig, OmnnisLogEntry, OmnnisSessionStats,
    omnnis_session_logger, OMNNIS_SESSION_LOGGER,
};
pub use session_logger_commands::{
    omnnis_get_session_logger_settings, omnnis_save_session_logger_settings,
    omnnis_get_default_session_log_directory, omnnis_start_session_log,
    omnnis_end_session_log, omnnis_is_session_logging, omnnis_get_session_log_stats,
    omnnis_get_active_log_sessions, omnnis_open_session_logs_directory,
    get_omnnis_session_logger_handlers,
};
