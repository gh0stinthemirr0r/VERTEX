//! OMNIS — Predictive Firewall Intelligence & Monitoring Platform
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

// Re-exports
pub use types::*;
pub use session::*;
pub use commands::*;
