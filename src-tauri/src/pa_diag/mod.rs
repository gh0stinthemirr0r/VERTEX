//! PA-DIAG Module - Iterative Diagnostics & Analysis Engine
//!
//! This module contains the complete PA-DIAGNOSTICS application backend,
//! integrated as a sub-application within PA-TACENG.

pub mod ssh;
pub mod diagnostics;
pub mod analysis_engine_v2;
pub mod analysis_integration_v2;
pub mod logger;
pub mod commands;
pub mod commands_v2;

// Re-export commonly used items
pub use commands::*;
pub use commands_v2::*;
