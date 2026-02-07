//! EV-TRACKR - EasyVista Ticket Tracker
//!
//! A ticket management system for tracking support tickets with full-text search,
//! attachments, and export capabilities.

pub mod commands;
pub mod db;
pub mod docx_service;
pub mod models;
pub mod pdf_service;

pub use commands::*;
pub use db::*;
pub use models::*;
