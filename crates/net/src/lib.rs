//! Exact set algebra for the things a firewall matches on.
//!
//! Everything above this crate (shadow analysis, semantic diff, reachability)
//! reduces to unions, intersections and differences of integer intervals. They
//! are kept here, dependency-light and property-tested, so the engines can treat
//! them as facts.

mod cidr;
#[cfg(feature = "dial")]
mod dial;
mod ipset;
mod lpm;
mod ranges;
mod service;
pub mod subnet;

pub use cidr::Cidr;
#[cfg(feature = "dial")]
pub use dial::dial;
pub use ipset::{IpSet, WILDCARD_RANGE_LIMIT};
pub use lpm::PrefixMap;
pub use ranges::{Point, RangeSet};
pub use service::{ProtoPort, ServiceSet, proto_name, proto_number};

/// A number that can be read at a glance, such as `12,900`.
pub fn grouped(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// A number with what it counts, for texts that people read.
pub fn plural(n: usize, one: &str, many: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{} {many}", grouped(n as u64)) }
}

/// Why a piece of address or service text could not be understood.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ParseError {
    #[error("‘{0}’ is not an IP address")]
    Address(String),
    #[error("‘{0}’ is not a valid prefix")]
    Prefix(String),
    #[error("range ‘{0}’ ends before it starts or mixes address families")]
    Range(String),
    #[error("wildcard mask ‘{0}’ is too fragmented to expand")]
    Wildcard(String),
    #[error("‘{0}’ is not a valid port or port range")]
    Port(String),
    #[error("‘{0}’ is not a known protocol")]
    Protocol(String),
}
