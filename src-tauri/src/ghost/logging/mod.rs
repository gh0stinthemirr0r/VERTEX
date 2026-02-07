//! GHOST Session Logging
//!
//! Dynamic, integrated logging for SSH sessions.
//! Each session creates a timestamped log file with configurable naming and location.

mod session_logger;
mod config;

pub use session_logger::SessionLogger;
pub use config::{LogConfig, LogNameFormat};
