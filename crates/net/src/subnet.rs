//! Subnet planning: details, VLSM allocation and route summarisation.

use crate::cidr::{from_bits, host_mask, to_bits};
use crate::{Cidr, IpSet, ParseError};
use serde::Serialize;
use std::net::IpAddr;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SubnetDetails {
    pub network: String,
    pub netmask: String,
    pub wildcard: String,
    pub first_host: String,
    pub last_host: String,
    pub broadcast: Option<String>,
    pub addresses: f64,
    pub usable: f64,
    pub scope: &'static str,
    pub parent: Option<String>,
    pub reverse_zone: String,
}

/// What kind of address space a prefix sits in.
pub fn scope_of(ip: IpAddr) -> &'static str {
    match ip {
        IpAddr::V4(a) => {
            let o = a.octets();
            match o {
                _ if a.is_private() => "RFC 1918 private",
                _ if a.is_loopback() => "loopback",
                _ if a.is_link_local() => "link-local",
                _ if a.is_multicast() => "multicast",
                _ if a.is_documentation() => "RFC 5737 documentation",
                [100, 64..=127, ..] => "RFC 6598 carrier-grade NAT",
                [198, 18..=19, ..] => "RFC 2544 benchmarking",
                [0, ..] => "this network",
                [240..=255, ..] => "reserved",
                _ => "public",
            }
        }
        IpAddr::V6(a) => {
            let s = a.segments();
            match s {
                _ if a.is_loopback() => "loopback",
                _ if a.is_multicast() => "multicast",
                [0x2001, 0xdb8, ..] => "RFC 3849 documentation",
                _ if s[0] & 0xfe00 == 0xfc00 => "unique local",
                _ if s[0] & 0xffc0 == 0xfe80 => "link-local",
                _ if s[0] & 0xe000 == 0x2000 => "global unicast",
                _ => "reserved",
            }
        }
    }
}

pub fn details(net: Cidr) -> SubnetDetails {
    let v6 = net.is_ipv6();
    let host = host_mask(net.width(), net.prefix_len());
    let (lo, hi) = (to_bits(net.first()), to_bits(net.last()));
    // RFC 3021 point-to-point links and single hosts have no reserved addresses.
    let reserved = !v6 && net.prefix_len() < 31;
    let family = if v6 { u128::MAX } else { u32::MAX as u128 };
    SubnetDetails {
        network: net.to_string(),
        netmask: from_bits(v6, family & !host).to_string(),
        wildcard: from_bits(v6, host).to_string(),
        first_host: from_bits(v6, if reserved { lo + 1 } else { lo }).to_string(),
        last_host: from_bits(v6, if reserved { hi - 1 } else { hi }).to_string(),
        broadcast: reserved.then(|| net.last().to_string()),
        addresses: net.size(),
        usable: if reserved { net.size() - 2.0 } else { net.size() },
        scope: scope_of(net.first()),
        parent: net.parent().map(|p| p.to_string()),
        reverse_zone: reverse_zone(net),
    }
}

fn reverse_zone(net: Cidr) -> String {
    match net.first() {
        IpAddr::V4(a) => {
            let keep = (net.prefix_len() / 8).max(1) as usize;
            let labels: Vec<String> = a.octets()[..keep].iter().rev().map(u8::to_string).collect();
            format!("{}.in-addr.arpa", labels.join("."))
        }
        IpAddr::V6(a) => {
            let keep = (net.prefix_len() / 4).max(1) as usize;
            let nibbles: Vec<String> = a
                .octets()
                .iter()
                .flat_map(|b| [b >> 4, b & 0xf])
                .take(keep)
                .map(|n| format!("{n:x}"))
                .collect();
            let reversed: Vec<&str> = nibbles.iter().rev().map(String::as_str).collect();
            format!("{}.ip6.arpa", reversed.join("."))
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Allocation {
    pub name: String,
    pub requested: u32,
    pub subnet: String,
    pub usable: f64,
    pub utilisation: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VlsmPlan {
    pub allocations: Vec<Allocation>,
    pub free: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum PlanError {
    #[error("VLSM planning needs an IPv4 block")]
    NotIpv4,
    #[error("‘{name}’ needs {hosts} hosts, which does not fit in what is left of {block}")]
    Exhausted { name: String, hosts: u32, block: String },
}

/// Allocates the smallest fitting subnet to each request, largest first, so
/// alignment never wastes space between allocations.
pub fn vlsm(block: Cidr, requests: &[(String, u32)]) -> Result<VlsmPlan, PlanError> {
    if block.is_ipv6() {
        return Err(PlanError::NotIpv4);
    }
    let mut order: Vec<&(String, u32)> = requests.iter().collect();
    order.sort_by_key(|r| std::cmp::Reverse(r.1));
    let end = to_bits(block.last());
    let mut at = to_bits(block.first());
    let mut allocations = Vec::with_capacity(order.len());
    for (name, hosts) in order {
        let exhausted =
            || PlanError::Exhausted { name: name.clone(), hosts: *hosts, block: block.to_string() };
        let needed = match hosts {
            0 | 1 => 1u64,
            2 => 2,
            n => *n as u64 + 2,
        };
        let len = 32 - needed.next_power_of_two().trailing_zeros() as u8;
        let net = Cidr::new(from_bits(false, at), len).ok_or_else(exhausted)?;
        if at > end || to_bits(net.last()) > end {
            return Err(exhausted());
        }
        let info = details(net);
        allocations.push(Allocation {
            name: name.clone(),
            requested: *hosts,
            subnet: net.to_string(),
            usable: info.usable,
            utilisation: *hosts as f64 / info.usable,
        });
        at = to_bits(net.last()) + 1;
    }
    let free =
        if at > end { Vec::new() } else { Cidr::cover(false, at, end).iter().map(Cidr::to_string).collect() };
    Ok(VlsmPlan { allocations, free })
}

/// Fewest prefixes that cover exactly the given addresses and prefixes.
pub fn summarise(items: &[String]) -> Result<Vec<Cidr>, ParseError> {
    let sets = items.iter().map(|i| IpSet::parse(i)).collect::<Result<Vec<_>, _>>()?;
    Ok(IpSet::union_all(&sets).cidrs())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(s: &str) -> Cidr {
        s.parse().unwrap()
    }

    #[test]
    fn describes_a_subnet() {
        let d = details(c("192.168.10.0/26"));
        assert_eq!(d.netmask, "255.255.255.192");
        assert_eq!(d.wildcard, "0.0.0.63");
        assert_eq!((d.first_host.as_str(), d.last_host.as_str()), ("192.168.10.1", "192.168.10.62"));
        assert_eq!(d.broadcast.as_deref(), Some("192.168.10.63"));
        assert_eq!(d.usable, 62.0);
        assert_eq!(d.reverse_zone, "10.168.192.in-addr.arpa");
        assert_eq!(details(c("10.0.0.0/31")).usable, 2.0);
        assert_eq!(details(c("10.0.0.1/32")).usable, 1.0);
        assert_eq!(details(c("0.0.0.0/0")).netmask, "0.0.0.0");
        assert_eq!(details(c("2001:db8::/32")).reverse_zone, "8.b.d.0.1.0.0.2.ip6.arpa");
    }

    #[test]
    fn plans_variable_length_subnets_without_gaps() {
        let ask =
            [("printers", 12), ("users", 200), ("links", 2), ("voice", 60)].map(|(n, h)| (n.to_owned(), h));
        let plan = vlsm(c("10.0.0.0/23"), &ask).unwrap();
        let got: Vec<_> = plan.allocations.iter().map(|a| (a.name.as_str(), a.subnet.as_str())).collect();
        assert_eq!(
            got,
            vec![
                ("users", "10.0.0.0/24"),
                ("voice", "10.0.1.0/26"),
                ("printers", "10.0.1.64/28"),
                ("links", "10.0.1.80/31"),
            ]
        );
        assert_eq!(plan.free.first().map(String::as_str), Some("10.0.1.82/31"));
        let err = vlsm(c("10.0.0.0/28"), &ask).unwrap_err();
        assert!(matches!(err, PlanError::Exhausted { .. }));
    }

    #[test]
    fn summarises_adjacent_and_overlapping_routes() {
        let items = ["10.0.0.0/24", "10.0.1.0/24", "10.0.1.128/25", "10.0.4.0/24"].map(String::from);
        assert_eq!(summarise(&items).unwrap(), vec![c("10.0.0.0/23"), c("10.0.4.0/24")]);
    }
}
