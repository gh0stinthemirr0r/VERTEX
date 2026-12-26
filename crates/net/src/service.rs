use crate::{ParseError, Point, RangeSet};
use std::fmt;

/// A protocol and destination port packed so that ports of one protocol are
/// adjacent: `tcp/1..=65535` is a single range.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ProtoPort(u32);

const PACKED_MAX: u32 = 0x00ff_ffff;

impl ProtoPort {
    pub const fn new(proto: u8, port: u16) -> Self {
        Self(((proto as u32) << 16) | port as u32)
    }

    pub const fn proto(self) -> u8 {
        (self.0 >> 16) as u8
    }

    pub const fn port(self) -> u16 {
        self.0 as u16
    }
}

impl fmt::Debug for ProtoPort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", proto_name(self.proto()), self.port())
    }
}

impl Point for ProtoPort {
    const MIN: Self = Self(0);
    const MAX: Self = Self(PACKED_MAX);
    fn succ(self) -> Option<Self> {
        (self.0 < PACKED_MAX).then(|| Self(self.0 + 1))
    }
    fn pred(self) -> Option<Self> {
        self.0.checked_sub(1).map(Self)
    }
    fn span(lo: Self, hi: Self) -> f64 {
        (hi.0 - lo.0) as f64 + 1.0
    }
}

pub type ServiceSet = RangeSet<ProtoPort>;

impl ServiceSet {
    pub fn ports(proto: u8, lo: u16, hi: u16) -> Self {
        Self::range(ProtoPort::new(proto, lo), ProtoPort::new(proto, hi))
    }

    pub fn protocol(proto: u8) -> Self {
        Self::ports(proto, 0, u16::MAX)
    }

    /// Parses a PAN-OS port list such as `80,443,8000-8099` for one protocol.
    pub fn parse_ports(proto: u8, list: &str) -> Result<Self, ParseError> {
        let bad = |t: &str| ParseError::Port(t.to_owned());
        let mut ranges = Vec::new();
        for part in list.split(',').map(str::trim).filter(|p| !p.is_empty()) {
            let (lo, hi) = part.split_once('-').unwrap_or((part, part));
            let lo: u16 = lo.trim().parse().map_err(|_| bad(part))?;
            let hi: u16 = hi.trim().parse().map_err(|_| bad(part))?;
            if lo > hi {
                return Err(bad(part));
            }
            ranges.push((ProtoPort::new(proto, lo), ProtoPort::new(proto, hi)));
        }
        if ranges.is_empty() {
            return Err(bad(list));
        }
        Ok(Self::from_ranges(ranges))
    }

    /// Parses `tcp/443`, `udp/53,5353`, `icmp` or `any`.
    pub fn parse(s: &str) -> Result<Self, ParseError> {
        let s = s.trim();
        if s.eq_ignore_ascii_case("any") {
            return Ok(Self::full());
        }
        let (proto, ports) = match s.split_once('/') {
            Some((p, l)) => (p, Some(l)),
            None => (s, None),
        };
        let number = proto_number(proto).ok_or_else(|| ParseError::Protocol(proto.to_owned()))?;
        match ports {
            None => Ok(Self::protocol(number)),
            Some(l) if l.eq_ignore_ascii_case("any") => Ok(Self::protocol(number)),
            Some(l) => Self::parse_ports(number, l),
        }
    }

    /// Readable members: `tcp/443`, `tcp/8000-8099`, `icmp`, `any`.
    pub fn describe(&self, limit: usize) -> Vec<String> {
        if self.is_full() {
            return vec!["any".to_owned()];
        }
        let mut out = Vec::new();
        // A range can span protocols, so split it at protocol boundaries.
        let mut parts = Vec::new();
        for (lo, hi) in self.iter() {
            let (first, last) = (lo.proto(), hi.proto());
            if last - first > 1 {
                let a = if lo.port() == 0 { first } else { first + 1 };
                let b = if hi.port() == u16::MAX { last } else { last - 1 };
                if a > first {
                    parts.push((first, lo.port(), u16::MAX));
                }
                parts.push((a, u16::MAX, b as u16));
                if b < last {
                    parts.push((last, 0, hi.port()));
                }
                continue;
            }
            if first == last {
                parts.push((first, lo.port(), hi.port()));
            } else {
                parts.push((first, lo.port(), u16::MAX));
                parts.push((last, 0, hi.port()));
            }
        }
        for (i, &(proto, lo, hi)) in parts.iter().enumerate() {
            if i == limit {
                out.push(format!("+{} more", parts.len() - limit));
                break;
            }
            let name = proto_name(proto);
            out.push(if lo == u16::MAX && hi < u16::MAX {
                format!("protocols {proto}-{hi}")
            } else if lo <= 1 && hi == u16::MAX {
                name
            } else if lo == hi {
                format!("{name}/{lo}")
            } else {
                format!("{name}/{lo}-{hi}")
            });
        }
        out
    }
}

const PROTOCOLS: &[(u8, &str)] = &[
    (0, "hopopt"),
    (1, "icmp"),
    (2, "igmp"),
    (4, "ipip"),
    (6, "tcp"),
    (17, "udp"),
    (41, "ipv6"),
    (47, "gre"),
    (50, "esp"),
    (51, "ah"),
    (58, "icmp6"),
    (88, "eigrp"),
    (89, "ospf"),
    (103, "pim"),
    (112, "vrrp"),
    (115, "l2tp"),
    (132, "sctp"),
];

/// The usual name for an IP protocol number, or `proto-N`.
pub fn proto_name(proto: u8) -> String {
    PROTOCOLS
        .iter()
        .find(|(n, _)| *n == proto)
        .map_or_else(|| format!("proto-{proto}"), |(_, name)| (*name).to_owned())
}

/// Protocol number for a name (`tcp`), a number (`6`) or `proto-N`.
pub fn proto_number(name: &str) -> Option<u8> {
    let name = name.trim();
    let lower = name.to_ascii_lowercase();
    PROTOCOLS
        .iter()
        .find(|(_, n)| *n == lower)
        .map(|(n, _)| *n)
        .or_else(|| (lower == "icmpv6" || lower == "ipv6-icmp").then_some(58))
        .or_else(|| lower.strip_prefix("proto-").unwrap_or(&lower).parse().ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_port_lists() {
        let s = ServiceSet::parse("tcp/80,443,8000-8099").unwrap();
        assert!(s.contains(ProtoPort::new(6, 443)) && s.contains(ProtoPort::new(6, 8050)));
        assert!(!s.contains(ProtoPort::new(17, 443)) && !s.contains(ProtoPort::new(6, 81)));
        assert_eq!(s.describe(8), vec!["tcp/80", "tcp/443", "tcp/8000-8099"]);
        for bad in ["tcp/", "tcp/99999", "tcp/90-80", "nope/80", "tcp/a"] {
            assert!(ServiceSet::parse(bad).is_err(), "{bad} should not parse");
        }
    }

    #[test]
    fn describes_protocols_and_gaps() {
        assert_eq!(ServiceSet::parse("icmp").unwrap().describe(4), vec!["icmp"]);
        assert_eq!(ServiceSet::full().describe(4), vec!["any"]);
        let not_tcp = ServiceSet::protocol(6).complement();
        assert_eq!(not_tcp.describe(4), vec!["protocols 0-5", "protocols 7-255"]);
        let not_https = ServiceSet::ports(6, 443, 443).complement();
        assert_eq!(
            not_https.describe(8),
            vec!["protocols 0-5", "tcp/0-442", "tcp/444-65535", "protocols 7-255"]
        );
    }

    #[test]
    fn names_round_trip() {
        for (n, name) in PROTOCOLS {
            assert_eq!(proto_number(name), Some(*n));
            assert_eq!(proto_name(*n), *name);
        }
        assert_eq!(proto_number(&proto_name(200)), Some(200));
        assert_eq!(proto_number("bogus"), None);
    }
}
