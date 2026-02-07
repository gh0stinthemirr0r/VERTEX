//! Tauri IPC command handlers

pub mod session;
pub mod diagnostic;
pub mod scenario;
pub mod report;
pub mod panorama;
pub mod pagen;
pub mod health;
pub mod cntrl;
pub mod routing;
pub mod identity;
pub mod transformations;
pub mod auth;

pub use session::*;
pub use diagnostic::*;
pub use scenario::*;
pub use report::*;
pub use panorama::*;
pub use pagen::*;
pub use cntrl::*;
pub use auth::*;

// Explicit re-exports for health module to avoid conflicts
pub use health::{
    health_check, health_ping, get_version_info, init_health,
    HealthCheckResult, ServiceCheck, SystemInfo, VersionInfo
};
// Re-export HealthStatus with a unique name to avoid conflicts
pub use health::HealthStatus as AppHealthStatus;
