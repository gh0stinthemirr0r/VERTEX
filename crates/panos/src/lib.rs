//! Client for the PAN-OS and Panorama XML API.
//!
//! Connections are read-only unless opened otherwise, credentials never appear
//! in a URL, and a certificate is checked before anything is sent to it.

mod client;
mod command;
pub mod config;
mod endpoint;
mod error;
mod export;
pub mod logs;
pub mod read;
mod tls;

pub use client::{Access, Client, JobStatus, Options, Refusal, Reply, Step};
pub use command::{cli_to_xml, is_read_only, only_reads};
pub use endpoint::Endpoint;
pub use error::{Error, Result};
pub use tls::{Certificate, Fingerprint, Trust, crypto_provider, inspect_certificate};
