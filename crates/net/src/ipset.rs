use crate::cidr::{from_bits, to_bits};
use crate::{Cidr, ParseError, Point, RangeSet};
use std::fmt;
use std::net::{IpAddr, Ipv4Addr};

/// Wildcard masks that would expand to more ranges than this are rejected.
pub const WILDCARD_RANGE_LIMIT: usize = 4096;

/// A set of IPv4 and IPv6 addresses.
#[derive(Clone, PartialEq, Eq, Hash, Default)]
pub struct IpSet {
    pub v4: RangeSet<u32>,
    pub v6: RangeSet<u128>,
}

impl IpSet {
    pub fn empty() -> Self {
        Self::default()
    }

    pub fn any() -> Self {
        Self { v4: RangeSet::full(), v6: RangeSet::full() }
    }

    pub fn any_v4() -> Self {
        Self { v4: RangeSet::full(), v6: RangeSet::empty() }
    }

    pub fn host(ip: IpAddr) -> Self {
        Cidr::host(ip).into()
    }

    pub fn is_empty(&self) -> bool {
        self.v4.is_empty() && self.v6.is_empty()
    }

    pub fn is_any(&self) -> bool {
        self.v4.is_full() && self.v6.is_full()
    }

    pub fn contains(&self, ip: IpAddr) -> bool {
        match ip {
            IpAddr::V4(a) => self.v4.contains(u32::from(a)),
            IpAddr::V6(a) => self.v6.contains(u128::from(a)),
        }
    }

    /// All addresses of at least one family, such as `0.0.0.0/0`.
    pub fn is_whole_family(&self) -> bool {
        self.v4.is_full() || self.v6.is_full()
    }

    pub fn is_subset(&self, other: &Self) -> bool {
        self.v4.is_subset(&other.v4) && self.v6.is_subset(&other.v6)
    }

    /// How much of `whole` is in here, from 0 to 1, in the address family where
    /// that is more: many networks only ever see one of the two.
    pub fn share_of(&self, whole: &Self) -> f64 {
        fn share<T: Point>(part: &RangeSet<T>, whole: &RangeSet<T>) -> f64 {
            if part.is_empty() || whole.is_empty() {
                return 0.0;
            }
            if whole.is_subset(part) {
                return 1.0;
            }
            part.intersect(whole).count() / whole.count()
        }
        share(&self.v4, &whole.v4).max(share(&self.v6, &whole.v6))
    }

    /// The same without the address families that `other` has nothing of.
    pub fn alike(mut self, other: &Self) -> Self {
        if other.v4.is_empty() {
            self.v4 = RangeSet::empty();
        }
        if other.v6.is_empty() {
            self.v6 = RangeSet::empty();
        }
        self
    }

    pub fn overlaps(&self, other: &Self) -> bool {
        self.v4.overlaps(&other.v4) || self.v6.overlaps(&other.v6)
    }

    pub fn union(&self, other: &Self) -> Self {
        Self { v4: self.v4.union(&other.v4), v6: self.v6.union(&other.v6) }
    }

    pub fn intersect(&self, other: &Self) -> Self {
        Self { v4: self.v4.intersect(&other.v4), v6: self.v6.intersect(&other.v6) }
    }

    pub fn subtract(&self, other: &Self) -> Self {
        Self { v4: self.v4.subtract(&other.v4), v6: self.v6.subtract(&other.v6) }
    }

    pub fn complement(&self) -> Self {
        Self { v4: self.v4.complement(), v6: self.v6.complement() }
    }

    /// Union of many sets in one pass, which matters for groups of thousands.
    pub fn union_all<'a>(sets: impl IntoIterator<Item = &'a IpSet>) -> Self {
        let (mut v4, mut v6) = (Vec::new(), Vec::new());
        for s in sets {
            v4.extend(s.v4.iter());
            v6.extend(s.v6.iter());
        }
        Self { v4: RangeSet::from_ranges(v4), v6: RangeSet::from_ranges(v6) }
    }

    /// Members across both families. IPv6 dominates when present.
    pub fn count(&self) -> f64 {
        self.v4.count() + self.v6.count()
    }

    pub fn fragments(&self) -> usize {
        self.v4.fragments() + self.v6.fragments()
    }

    /// One address from the set, preferring IPv4: used to build example flows.
    pub fn sample(&self) -> Option<IpAddr> {
        if let Some(lo) = self.v4.first() {
            // Prefer a usable host over a network address when the range allows it.
            let hi = self.v4.iter().next().map_or(lo, |r| r.1);
            let pick = if lo & 0xff == 0 && hi > lo { lo + 1 } else { lo };
            return Some(IpAddr::V4(Ipv4Addr::from(pick)));
        }
        self.v6.first().map(|b| from_bits(true, b))
    }

    /// Parses one PAN-OS address: host, prefix, range, wildcard mask or `any`.
    pub fn parse(s: &str) -> Result<Self, ParseError> {
        let s = s.trim();
        if s.eq_ignore_ascii_case("any") {
            return Ok(Self::any());
        }
        if let Some((lo, hi)) = s.split_once('-') {
            let ip =
                |t: &str| t.trim().parse::<IpAddr>().map_err(|_| ParseError::Address(t.trim().to_owned()));
            let (lo, hi) = (ip(lo)?, ip(hi)?);
            if lo.is_ipv6() != hi.is_ipv6() || lo > hi {
                return Err(ParseError::Range(s.to_owned()));
            }
            return Ok(Self::from_bounds(lo.is_ipv6(), to_bits(lo), to_bits(hi)));
        }
        if let Some((addr, mask)) = s.split_once('/')
            && mask.contains('.')
            && s.parse::<Cidr>().is_err()
        {
            return Self::parse_wildcard(s, addr, mask);
        }
        Ok(s.parse::<Cidr>()?.into())
    }

    fn from_bounds(v6: bool, lo: u128, hi: u128) -> Self {
        if v6 {
            Self { v4: RangeSet::empty(), v6: RangeSet::range(lo, hi) }
        } else {
            Self { v4: RangeSet::range(lo as u32, hi as u32), v6: RangeSet::empty() }
        }
    }

    /// PAN-OS `ip-wildcard`: set bits in the mask are "don't care".
    fn parse_wildcard(s: &str, addr: &str, mask: &str) -> Result<Self, ParseError> {
        let v4 = |t: &str| {
            t.trim().parse::<Ipv4Addr>().map(u32::from).map_err(|_| ParseError::Address(t.trim().to_owned()))
        };
        let (addr, mask) = (v4(addr)?, v4(mask)?);
        let tail = mask.trailing_ones();
        let low = if tail == 32 { u32::MAX } else { (1u32 << tail) - 1 };
        let free = mask & !low;
        if free.count_ones() as usize > WILDCARD_RANGE_LIMIT.ilog2() as usize {
            return Err(ParseError::Wildcard(s.to_owned()));
        }
        let base = addr & !mask;
        // Enumerate every combination of the scattered free bits.
        let mut ranges = Vec::with_capacity(1 << free.count_ones());
        let mut sub = 0u32;
        loop {
            ranges.push((base | sub, base | sub | low));
            sub = sub.wrapping_sub(free) & free;
            if sub == 0 {
                break;
            }
        }
        Ok(Self { v4: RangeSet::from_ranges(ranges), v6: RangeSet::empty() })
    }

    /// The fewest networks that cover exactly these addresses.
    pub fn cidrs(&self) -> Vec<Cidr> {
        let v4 = self.v4.iter().flat_map(|(a, b)| Cidr::cover(false, u128::from(a), u128::from(b)));
        let v6 = self.v6.iter().flat_map(|(a, b)| Cidr::cover(true, a, b));
        v4.chain(v6).collect()
    }

    /// Readable members, `10.0.0.0/8` where a block fits and `a-b` otherwise.
    pub fn describe(&self, limit: usize) -> Vec<String> {
        if self.is_any() {
            return vec!["any".to_owned()];
        }
        let mut out: Vec<String> = Vec::new();
        let total = self.fragments();
        let v4 = self.v4.iter().map(|(a, b)| (false, a as u128, b as u128));
        let v6 = self.v6.iter().map(|(a, b)| (true, a, b));
        for (is6, lo, hi) in v4.chain(v6) {
            if out.len() == limit {
                out.push(format!("+{} more", total - limit));
                break;
            }
            let nets = Cidr::cover(is6, lo, hi);
            out.push(match nets.as_slice() {
                [one] if one.is_host() => one.first().to_string(),
                [one] => one.to_string(),
                _ => format!("{}-{}", from_bits(is6, lo), from_bits(is6, hi)),
            });
        }
        out
    }
}

impl From<Cidr> for IpSet {
    fn from(c: Cidr) -> Self {
        Self::from_bounds(c.is_ipv6(), to_bits(c.first()), to_bits(c.last()))
    }
}

impl fmt::Debug for IpSet {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{{{}}}", self.describe(8).join(", "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(t: &str) -> IpSet {
        IpSet::parse(t).unwrap()
    }

    #[test]
    fn parses_hosts_prefixes_and_ranges() {
        assert_eq!(s("10.0.0.0-10.0.0.255"), s("10.0.0.0/24"));
        assert_eq!(s("10.0.0.7/24"), s("10.0.0.0/24"));
        assert!(s("any").is_any());
        assert!(s("2001:db8::/32").contains("2001:db8:1::1".parse().unwrap()));
        assert!(IpSet::parse("10.0.0.9-10.0.0.1").is_err());
        assert!(IpSet::parse("10.0.0.1-::1").is_err());
        assert!(IpSet::parse("web-server").is_err());
    }

    #[test]
    fn expands_wildcard_masks_exactly() {
        // Third octet's low bit is free, fourth octet is fixed: two hosts.
        let w = s("10.1.0.5/0.0.1.0");
        assert_eq!(w.describe(8), vec!["10.1.0.5", "10.1.1.5"]);
        let brute = s("10.20.1.0/0.0.248.255");
        for ip in 0..=0xffffu32 {
            let addr = (10 << 24) | (20 << 16) | ip;
            let want = (addr ^ ((10 << 24) | (20 << 16) | (1 << 8))) & !0x0000_f8ff == 0;
            assert_eq!(brute.v4.contains(addr), want, "{}", Ipv4Addr::from(addr));
        }
        assert!(matches!(IpSet::parse("10.0.0.1/10.85.85.85"), Err(ParseError::Wildcard(_))));
    }

    #[test]
    fn tells_how_much_of_a_set_is_covered() {
        let any = IpSet::any();
        assert_eq!(any.share_of(&any), 1.0);
        // One family is enough, as most networks only see one.
        assert_eq!(s("0.0.0.0/0").share_of(&any), 1.0);
        assert_eq!(s("::/0").share_of(&any), 1.0);
        assert!(s("0.0.0.0/0").is_whole_family() && !s("0.0.0.0/1").is_whole_family());
        assert_eq!(s("0.0.0.0/1").share_of(&any), 0.5);
        let rest = IpSet::any_v4().subtract(&s("192.0.2.1"));
        assert!((0.999..1.0).contains(&rest.share_of(&any)));
        assert_eq!(s("10.0.0.0/8").share_of(&s("192.0.2.0/24")), 0.0);
        assert_eq!(s("10.0.0.0/8").share_of(&IpSet::empty()), 0.0);
        assert_eq!(IpSet::any().alike(&s("192.0.2.1")), IpSet::any_v4());
    }

    #[test]
    fn describes_sets_the_way_an_engineer_would_write_them() {
        assert_eq!(s("10.0.0.0/8").describe(4), vec!["10.0.0.0/8"]);
        assert_eq!(s("10.0.0.1-10.0.0.9").describe(4), vec!["10.0.0.1-10.0.0.9"]);
        let many = IpSet::union_all(&[s("10.0.0.1"), s("10.0.0.3"), s("10.0.0.5")]);
        assert_eq!(many.describe(2), vec!["10.0.0.1", "10.0.0.3", "+1 more"]);
        assert_eq!(IpSet::any().describe(4), vec!["any"]);
    }

    #[test]
    fn complement_keeps_families_separate() {
        let c = s("10.0.0.0/8").complement();
        assert!(c.contains("::1".parse().unwrap()));
        assert!(!c.contains("10.1.1.1".parse().unwrap()));
        assert_eq!(c.complement(), s("10.0.0.0/8"));
    }
}
