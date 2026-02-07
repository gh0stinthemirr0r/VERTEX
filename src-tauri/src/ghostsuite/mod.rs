//! GHOSTSUITE - Network Diagnostic Tools
//!
//! Comprehensive network diagnostic and management tools ported from GHOSTSHELL-TOOLBOX.
//!
//! ## Features
//! - GhostDNS: DNS querying, comparison, propagation checking
//! - GhostProbe: Ping, traceroute, MTU discovery, port testing
//! - GhostSNMP: SNMP operations and MIB browsing
//! - GhostCalc: Subnet calculator and network utilities
//! - GhostMap: Network discovery and mapping
//! - Layers: OSI layer diagnostics
//! - Surveyor: Infrastructure scanning

pub mod types;
pub mod state;
pub mod ghostdns;
pub mod ghostprobe;
pub mod ghostsnmp;
pub mod ghostcalc;
pub mod layers;
pub mod surveyor;
pub mod ghostmap;
pub mod ghostperf;
pub mod explorer;
pub mod vault_manager;
pub mod ghostwake;
pub mod ghostapi;
pub mod ghostipam;
pub mod ghostlog;
pub mod ghostcert;
pub mod ghosttopo;
pub mod ghostflow;
pub mod ghostpcap;
pub mod ghostauto;

pub use types::*;
pub use state::*;

// Re-export commands for registration
pub use ghostdns::*;
pub use ghostprobe::*;
pub use ghostsnmp::*;
pub use ghostcalc::*;
pub use layers::*;
pub use surveyor::*;
pub use ghostmap::*;
pub use ghostperf::*;
pub use explorer::*;
