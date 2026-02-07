//! PA Module - Palo Alto Analysis Tools
//!
//! Contains Tech Analyzer and PA-CNTRL platform modules for comprehensive
//! Palo Alto Networks firewall and Panorama management.

// Core Palo Alto client
pub mod paloalto;

// Strata Cloud Manager integration
pub mod strata;

// Policy analysis modules
pub mod hygiene;
pub mod shadowing;
pub mod blast_radius;
pub mod dominion;
pub mod hitmap;
pub mod nat_enumeration;
pub mod simulation;

// Health and monitoring
pub mod panopticus;

// Configuration and session management
pub mod timewarp;
pub mod route_sentry;
pub mod session_oracle;

// Request processing
pub mod request_engine;
pub mod request_engine_zone_mapper;

// Object search + impact analysis (CNTRL > Specter)
pub mod specter;

// Prisma SD-WAN (ION) integration
pub mod sdwan;

// Prisma Access integration
pub mod prisma_access;

// Tech Analyzer (primary feature)
pub mod techanalyzer;
pub mod techanalyzer_commands;

pub use techanalyzer_commands::TechAnalyzerState;
