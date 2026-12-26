//! Network tools that work without a firewall connection.
//!
//! Nothing here runs on its own: every packet sent and every port opened is
//! something the person asked for.

pub mod address;
pub mod capture;
pub mod certificate;
pub mod dns;
pub mod reach;
pub mod scan;
pub mod snmp;
pub mod syslog;
pub mod tls;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ToolError {
    /// Something was entered that cannot be used.
    #[error("{0}")]
    Input(String),
    #[error("{0} has no address")]
    Unresolved(String),
    #[error("No answer from {host} within {seconds} seconds")]
    Timeout { host: String, seconds: u64 },
    #[error("{host}: {reason}")]
    Failed { host: String, reason: String },
}

impl ToolError {
    fn failed(host: impl std::fmt::Display, reason: impl std::fmt::Display) -> Self {
        Self::Failed { host: host.to_string(), reason: reason.to_string() }
    }
}

pub type Result<T, E = ToolError> = std::result::Result<T, E>;

/// `host:port`, with brackets around IPv6 addresses.
fn joined(host: &str, port: u16) -> String {
    if host.contains(':') { format!("[{host}]:{port}") } else { format!("{host}:{port}") }
}
