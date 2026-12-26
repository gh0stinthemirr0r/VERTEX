use crate::Cidr;
use crate::cidr::{host_mask, to_bits};
use rustc_hash::FxHashMap;
use std::collections::hash_map::Entry;
use std::net::IpAddr;

/// Longest-prefix-match table for IPv4 and IPv6.
///
/// One hash table per distinct prefix length, probed longest first. Real FIBs use
/// a handful of lengths, so a lookup costs a few hashes regardless of route count.
#[derive(Clone, Debug)]
pub struct PrefixMap<V> {
    v4: Family<V>,
    v6: Family<V>,
    len: usize,
}

#[derive(Clone, Debug)]
struct Family<V> {
    width: u8,
    /// Sorted by prefix length, longest first.
    levels: Vec<(u8, FxHashMap<u128, V>)>,
}

impl<V> Family<V> {
    fn new(width: u8) -> Self {
        Self { width, levels: Vec::new() }
    }

    fn level_mut(&mut self, len: u8) -> &mut FxHashMap<u128, V> {
        let at = self.levels.partition_point(|(l, _)| *l > len);
        if self.levels.get(at).is_none_or(|(l, _)| *l != len) {
            self.levels.insert(at, (len, FxHashMap::default()));
        }
        &mut self.levels[at].1
    }

    fn matches(&self, bits: u128) -> impl Iterator<Item = (u8, &V)> {
        self.levels
            .iter()
            .filter_map(move |(len, map)| map.get(&(bits & !host_mask(self.width, *len))).map(|v| (*len, v)))
    }
}

impl<V> Default for PrefixMap<V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<V> PrefixMap<V> {
    pub fn new() -> Self {
        Self { v4: Family::new(32), v6: Family::new(128), len: 0 }
    }

    fn family(&self, v6: bool) -> &Family<V> {
        if v6 { &self.v6 } else { &self.v4 }
    }

    fn family_mut(&mut self, v6: bool) -> &mut Family<V> {
        if v6 { &mut self.v6 } else { &mut self.v4 }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Inserts a value, returning whatever the exact prefix held before.
    pub fn insert(&mut self, net: Cidr, value: V) -> Option<V> {
        let old = self.family_mut(net.is_ipv6()).level_mut(net.prefix_len()).insert(net.bits(), value);
        if old.is_none() {
            self.len += 1;
        }
        old
    }

    /// The value for exactly this prefix, created on first use.
    pub fn entry_or_insert_with(&mut self, net: Cidr, make: impl FnOnce() -> V) -> &mut V {
        let family = if net.is_ipv6() { &mut self.v6 } else { &mut self.v4 };
        match family.level_mut(net.prefix_len()).entry(net.bits()) {
            Entry::Occupied(slot) => slot.into_mut(),
            Entry::Vacant(slot) => {
                self.len += 1;
                slot.insert(make())
            }
        }
    }

    pub fn get_exact(&self, net: &Cidr) -> Option<&V> {
        let family = self.family(net.is_ipv6());
        let (_, map) = family.levels.iter().find(|(l, _)| *l == net.prefix_len())?;
        map.get(&net.bits())
    }

    /// The most specific prefix containing `ip`.
    pub fn lookup(&self, ip: IpAddr) -> Option<(Cidr, &V)> {
        self.covering(ip).next()
    }

    /// Every prefix containing `ip`, most specific first.
    pub fn covering(&self, ip: IpAddr) -> impl Iterator<Item = (Cidr, &V)> {
        self.family(ip.is_ipv6())
            .matches(to_bits(ip))
            .filter_map(move |(len, v)| Cidr::new(ip, len).map(|c| (c, v)))
    }

    pub fn iter(&self) -> impl Iterator<Item = (Cidr, &V)> {
        [&self.v4, &self.v6].into_iter().flat_map(|f| {
            f.levels.iter().flat_map(move |(len, map)| {
                map.iter().filter_map(move |(bits, v)| {
                    Cidr::new(crate::cidr::from_bits(f.width == 128, *bits), *len).map(|c| (c, v))
                })
            })
        })
    }
}

impl<V> FromIterator<(Cidr, V)> for PrefixMap<V> {
    fn from_iter<I: IntoIterator<Item = (Cidr, V)>>(iter: I) -> Self {
        let mut map = Self::new();
        for (net, v) in iter {
            map.insert(net, v);
        }
        map
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;
    use std::net::Ipv4Addr;

    #[test]
    fn prefers_the_longest_match() {
        let map: PrefixMap<&str> = [
            ("0.0.0.0/0", "default"),
            ("10.0.0.0/8", "corp"),
            ("10.1.0.0/16", "campus"),
            ("10.1.2.3/32", "host"),
            ("2001:db8::/32", "v6"),
        ]
        .into_iter()
        .map(|(n, v)| (n.parse().unwrap(), v))
        .collect();
        let at = |ip: &str| map.lookup(ip.parse().unwrap()).map(|(n, v)| (n.to_string(), *v));
        assert_eq!(at("10.1.2.3"), Some(("10.1.2.3/32".into(), "host")));
        assert_eq!(at("10.1.9.9"), Some(("10.1.0.0/16".into(), "campus")));
        assert_eq!(at("192.0.2.1"), Some(("0.0.0.0/0".into(), "default")));
        assert_eq!(at("2001:db8::5"), Some(("2001:db8::/32".into(), "v6")));
        assert_eq!(at("::1"), None);
        assert_eq!(map.covering("10.1.2.3".parse().unwrap()).count(), 4);
    }

    #[test]
    fn replaces_and_accumulates() {
        let mut map: PrefixMap<Vec<u8>> = PrefixMap::new();
        let net: Cidr = "10.0.0.0/8".parse().unwrap();
        map.entry_or_insert_with(net, Vec::new).push(1);
        map.entry_or_insert_with(net, Vec::new).push(2);
        assert_eq!(map.get_exact(&net), Some(&vec![1, 2]));
        assert_eq!(map.len(), 1);
        assert_eq!(map.insert(net, vec![9]), Some(vec![1, 2]));
        assert_eq!(map.iter().count(), 1);
    }

    proptest! {
        #[test]
        fn agrees_with_linear_scan(
            nets in prop::collection::vec((any::<u32>(), 0u8..=32), 1..60),
            probe in any::<u32>(),
        ) {
            let nets: Vec<Cidr> = nets.into_iter()
                .map(|(a, l)| Cidr::new(IpAddr::V4(Ipv4Addr::from(a)), l).unwrap()).collect();
            // Aim half the probes inside a known prefix, or almost none would hit.
            let probe = if probe & 1 == 0 { to_bits(nets[probe as usize % nets.len()].last()) as u32 } else { probe };
            let ip = IpAddr::V4(Ipv4Addr::from(probe));
            let map: PrefixMap<()> = nets.iter().map(|n| (*n, ())).collect();
            let want = nets.iter().filter(|n| n.contains(ip)).max_by_key(|n| n.prefix_len()).copied();
            prop_assert_eq!(map.lookup(ip).map(|(n, _)| n), want);
        }
    }
}
