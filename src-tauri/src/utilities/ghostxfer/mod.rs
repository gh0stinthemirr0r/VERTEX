//! GHOSTXFER - File Transfer, Compare & Sync Module
//!
//! Full implementation providing dual-pane file browsing, SFTP/FTP transfers,
//! folder comparison, synchronization, mirroring, P2P server mode, watch mode,
//! transfer history, and session management.

pub mod commands;
pub mod compare;
pub mod config;
pub mod error;
pub mod fs_ops;
pub mod history;
pub mod logging;
pub mod mirror;
pub mod p2p_server;
pub mod sync_engine;
pub mod transfer;
pub mod watch;

// Re-export commands for Tauri registration
pub use commands::*;
