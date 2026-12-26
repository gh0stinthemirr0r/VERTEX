use crate::ParseError;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::str::FromStr;

/// An IP prefix. Host bits are always zero.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cidr {
    addr: IpAddr,
    len: u8,
}

/// The low `width - len` bits, i.e. the host part of a prefix.
pub(crate) const fn host_mask(width: u8, len: u8) -> u128 {
    let host = (width - len) as u32;
    if host >= 128 { u128::MAX } else { (1u128 << host) - 1 }
}

pub(crate) fn to_bits(ip: IpAddr) -> u128 {
    match ip {
        IpAddr::V4(a) => u32::from(a) as u128,
        IpAddr::V6(a) => u128::from(a),
    }
}

pub(crate) fn from_bits(v6: bool, bits: u128) -> IpAddr {
    if v6 { IpAddr::V6(Ipv6Addr::from(bits)) } else { IpAddr::V4(Ipv4Addr::from(bits as u32)) }
}

impl Cidr {
    /// Masks off host bits. `None` when `len` exceeds the address width.
    pub fn new(addr: IpAddr, len: u8) -> Option<Self> {
        let width = if addr.is_ipv6() { 128 } else { 32 };
        if len > width {
            return None;
        }
        let bits = to_bits(addr) & !host_mask(width, len);
        Some(Self { addr: from_bits(addr.is_ipv6(), bits), len })
    }

    pub fn host(addr: IpAddr) -> Self {
        Self { addr, len: if addr.is_ipv6() { 128 } else { 32 } }
    }

    pub fn is_ipv6(&self) -> bool {
        self.addr.is_ipv6()
    }

    pub fn width(&self) -> u8 {
        if self.is_ipv6() { 128 } else { 32 }
    }

    /// Prefix length in bits.
    pub fn prefix_len(&self) -> u8 {
        self.len
    }

    pub fn is_default(&self) -> bool {
        self.len == 0
    }

    pub fn is_host(&self) -> bool {
        self.len == self.width()
    }

    pub fn first(&self) -> IpAddr {
        self.addr
    }

    pub fn last(&self) -> IpAddr {
        from_bits(self.is_ipv6(), to_bits(self.addr) | host_mask(self.width(), self.len))
    }

    pub(crate) fn bits(&self) -> u128 {
        to_bits(self.addr)
    }

    pub fn contains(&self, ip: IpAddr) -> bool {
        ip.is_ipv6() == self.is_ipv6() && to_bits(ip) & !host_mask(self.width(), self.len) == self.bits()
    }

    pub fn contains_net(&self, other: &Cidr) -> bool {
        self.len <= other.len && self.contains(other.addr)
    }

    /// Addresses in the prefix. Approximate above 2^53.
    pub fn size(&self) -> f64 {
        host_mask(self.width(), self.len) as f64 + 1.0
    }

    /// The next prefix of the same length, if there is one.
    pub fn next_sibling(&self) -> Option<Cidr> {
        let step = host_mask(self.width(), self.len).checked_add(1)?;
        let bits = self.bits().checked_add(step)?;
        if !self.is_ipv6() && bits > u32::MAX as u128 {
            return None;
        }
        Some(Cidr { addr: from_bits(self.is_ipv6(), bits), len: self.len })
    }

    pub fn parent(&self) -> Option<Cidr> {
        self.len.checked_sub(1).and_then(|len| Cidr::new(self.addr, len))
    }

    /// Fewest prefixes that exactly cover `lo..=hi`.
    pub fn cover(v6: bool, lo: u128, hi: u128) -> Vec<Cidr> {
        let width: u32 = if v6 { 128 } else { 32 };
        let mut out = Vec::new();
        let mut at = lo;
        loop {
            // The largest block that is aligned at `at` and does not run past `hi`.
            let align = if at == 0 { width } else { at.trailing_zeros().min(width) };
            let left = hi - at;
            let fit = match left.checked_add(1) {
                Some(n) => 127 - n.leading_zeros(),
                None => 128,
            };
            let host = align.min(fit);
            out.push(Cidr { addr: from_bits(v6, at), len: (width - host) as u8 });
            let mask = if host >= 128 { u128::MAX } else { (1u128 << host) - 1 };
            match (at | mask).checked_add(1) {
                Some(next) if next <= hi => at = next,
                _ => return out,
            }
        }
    }
}

impl fmt::Display for Cidr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}/{}", self.addr, self.len)
    }
}

impl fmt::Debug for Cidr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl FromStr for Cidr {
    type Err = ParseError;

    /// Accepts `a.b.c.d`, `a.b.c.d/len`, `a.b.c.d/m.a.s.k` and IPv6 equivalents.
    fn from_str(s: &str) -> Result<Self, ParseError> {
        let s = s.trim();
        let (addr, len) = match s.split_once('/') {
            Some((a, l)) => (a.trim(), Some(l.trim())),
            None => (s, None),
        };
        let ip: IpAddr = addr.parse().map_err(|_| ParseError::Address(addr.to_owned()))?;
        let Some(len) = len else { return Ok(Cidr::host(ip)) };
        let len = match len.parse::<u8>() {
            Ok(l) => l,
            Err(_) => dotted_mask_len(len).ok_or_else(|| ParseError::Prefix(s.to_owned()))?,
        };
        Cidr::new(ip, len).ok_or_else(|| ParseError::Prefix(s.to_owned()))
    }
}

/// `255.255.255.0` to `24`, or `None` when the mask is not contiguous.
fn dotted_mask_len(s: &str) -> Option<u8> {
    let mask = u32::from(s.parse::<Ipv4Addr>().ok()?);
    let ones = mask.leading_ones();
    (mask.checked_shl(ones).unwrap_or(0) == 0).then_some(ones as u8)
}

impl Serialize for Cidr {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Cidr {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let s = String::deserialize(d)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn c(s: &str) -> Cidr {
        s.parse().unwrap()
    }

    #[test]
    fn parses_every_accepted_form() {
        assert_eq!(c("10.1.2.3").to_string(), "10.1.2.3/32");
        assert_eq!(c("10.1.2.3/24").to_string(), "10.1.2.0/24");
        assert_eq!(c("10.1.2.3/255.255.0.0").to_string(), "10.1.0.0/16");
        assert_eq!(c("2001:db8::1/32").to_string(), "2001:db8::/32");
        assert_eq!(c("0.0.0.0/0").last().to_string(), "255.255.255.255");
        for bad in ["10.1.2", "10.1.2.3/33", "10.1.2.3/255.0.255.0", "::1/129", "", "x"] {
            assert!(bad.parse::<Cidr>().is_err(), "{bad} should not parse");
        }
    }

    #[test]
    fn walks_siblings_and_parents() {
        assert_eq!(c("10.0.0.0/24").next_sibling(), Some(c("10.0.1.0/24")));
        assert_eq!(c("255.255.255.0/24").next_sibling(), None);
        assert_eq!(c("10.0.1.0/24").parent(), Some(c("10.0.0.0/23")));
        assert_eq!(c("0.0.0.0/0").parent(), None);
        assert_eq!(c("::/0").next_sibling(), None);
    }

    #[test]
    fn covers_whole_domains() {
        assert_eq!(Cidr::cover(false, 0, u32::MAX as u128), vec![c("0.0.0.0/0")]);
        assert_eq!(Cidr::cover(true, 0, u128::MAX), vec![c("::/0")]);
    }

    proptest! {
        #[test]
        fn cover_is_exact_contiguous_and_aligned(a in any::<u32>(), b in any::<u32>()) {
            let (lo, hi) = (a.min(b) as u128, a.max(b) as u128);
            let nets = Cidr::cover(false, lo, hi);
            prop_assert!(nets.len() <= 62);
            let mut at = lo;
            for n in &nets {
                prop_assert_eq!(n.bits(), at);
                prop_assert_eq!(Cidr::new(n.first(), n.prefix_len()), Some(*n));
                at = to_bits(n.last()) + 1;
            }
            prop_assert_eq!(at, hi + 1);
        }
    }
}
