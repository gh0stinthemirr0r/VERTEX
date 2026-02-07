//! Zone Mapr Module
//!
//! Network Zone Intelligence & IP Address Mapping Engine for PA-TACENG.
//! Provides IP-to-zone lookup, zone browsing, and Infoblox IPAM integration.

pub mod types;
pub mod infoblox_data;
pub mod infoblox;
pub mod commands;

pub use types::*;
pub use infoblox::InfobloxService;
pub use commands::*;
