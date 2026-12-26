//! Networks as people write them, taken apart and compared.

use crate::ToolError;
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, Ipv4Addr};
use ts_rs::TS;
use vertex_net::subnet::{SubnetDetails, details, vlsm};
use vertex_net::{Cidr, IpSet};

/// Most networks in one answer.
const LISTED: usize = 4096;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct NetworkInfo {
    /// The address as it was given.
    pub address: String,
    pub cidr: String,
    pub netmask: String,
    pub wildcard: String,
    pub first_host: String,
    pub last_host: String,
    pub broadcast: Option<String>,
    pub addresses: f64,
    pub usable: f64,
    pub scope: String,
    pub reverse_zone: String,
    pub parent: Option<String>,
    pub previous: Option<String>,
    pub next: Option<String>,
}

/// Reads `10.0.0.5/24`, `10.0.0.5 255.255.255.0`, `10.0.0.5 0.0.0.255` or a
/// single address. The address does not have to be the first of its network.
pub fn parse_network(text: &str) -> Result<(IpAddr, Cidr), ToolError> {
    let text = text.trim();
    let bad = || ToolError::Input(format!("\"{text}\" is not a network"));
    let parts = text.split_once('/').or_else(|| text.split_once(char::is_whitespace));
    let (ip, length) = parts.map_or((text, None), |(a, b)| (a.trim(), Some(b.trim())));
    let ip: IpAddr = ip.parse().map_err(|_| bad())?;
    let Some(length) = length else { return Ok((ip, Cidr::host(ip))) };
    let length = match length.parse::<u8>() {
        Ok(n) => n,
        Err(_) => {
            let mask = u32::from(length.parse::<Ipv4Addr>().map_err(|_| bad())?);
            // Either a mask or its inverse, both without gaps.
            let plain = |m: u32| m.leading_ones() + m.trailing_zeros() == 32;
            match (ip.is_ipv4(), plain(mask), plain(!mask)) {
                (true, true, _) => mask.leading_ones() as u8,
                (true, _, true) => (!mask).leading_ones() as u8,
                _ => return Err(bad()),
            }
        }
    };
    Ok((ip, Cidr::new(ip, length).ok_or_else(bad)?))
}

fn before(net: Cidr) -> Option<Cidr> {
    let last = match net.first() {
        IpAddr::V4(a) => IpAddr::V4(u32::from(a).checked_sub(1)?.into()),
        IpAddr::V6(a) => IpAddr::V6(u128::from(a).checked_sub(1)?.into()),
    };
    Cidr::new(last, net.prefix_len())
}

pub fn describe(text: &str) -> Result<NetworkInfo, ToolError> {
    let (ip, net) = parse_network(text)?;
    let SubnetDetails {
        netmask,
        wildcard,
        first_host,
        last_host,
        broadcast,
        addresses,
        usable,
        parent,
        reverse_zone,
        ..
    } = details(net);
    Ok(NetworkInfo {
        address: ip.to_string(),
        cidr: net.to_string(),
        netmask,
        wildcard,
        first_host,
        last_host,
        broadcast,
        addresses,
        usable,
        scope: vertex_net::subnet::scope_of(ip).to_owned(),
        reverse_zone,
        parent,
        previous: before(net).map(|c| c.to_string()),
        next: net.next_sibling().map(|c| c.to_string()),
    })
}

/// Divides a network into smaller ones of the same size.
pub fn split(text: &str, length: u8) -> Result<Vec<String>, ToolError> {
    let (_, net) = parse_network(text)?;
    if length < net.prefix_len() || length > net.width() {
        return Err(ToolError::Input(format!("/{length} does not fit into {net}")));
    }
    if length - net.prefix_len() > LISTED.ilog2() as u8 {
        return Err(ToolError::Input(format!(
            "That would be more than the {LISTED} networks that can be listed"
        )));
    }
    let first = Cidr::new(net.first(), length);
    let all = std::iter::successors(first, |c| c.next_sibling()).take_while(|c| net.contains_net(c));
    Ok(all.map(|c| c.to_string()).collect())
}

/// Every address, network and range in a text, whatever stands between them.
pub fn read_set(text: &str) -> Result<IpSet, ToolError> {
    let mut found = Vec::new();
    for line in text.lines() {
        // What follows a # is a remark.
        let line = line.split('#').next().unwrap_or_default().trim();
        // `10.0.0.0 255.0.0.0` is one network, `10.0.0.1 10.0.0.2` are two addresses.
        let mask = line.split_once(char::is_whitespace).and_then(|(_, m)| m.trim().parse::<Ipv4Addr>().ok());
        if mask.is_some_and(|m| m.octets()[0] == 255)
            && let Ok((_, net)) = parse_network(line)
        {
            found.push(net.into());
            continue;
        }
        let parts = line.split([',', ';', ' ', '\t']).map(|p| p.trim_matches(['"', '\'', '[', ']']));
        for p in parts.filter(|p| !p.is_empty()) {
            let bad = || ToolError::Input(format!("\"{p}\" is neither an address nor a network"));
            found.push(IpSet::parse(p).map_err(|_| bad())?);
        }
    }
    Ok(IpSet::union_all(&found))
}

/// Two lists of addresses compared, each with as few networks as possible.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SetInfo {
    pub first: Vec<String>,
    pub first_size: f64,
    pub second: Vec<String>,
    pub second_size: f64,
    pub both: Vec<String>,
    pub only_first: Vec<String>,
    pub only_second: Vec<String>,
    pub either: Vec<String>,
}

pub fn compare_sets(first: &str, second: &str) -> Result<SetInfo, ToolError> {
    let (a, b) = (read_set(first)?, read_set(second)?);
    let list = |s: &IpSet| s.cidrs().into_iter().take(LISTED).map(|c| c.to_string()).collect::<Vec<_>>();
    Ok(SetInfo {
        first: list(&a),
        first_size: a.count(),
        second: list(&b),
        second_size: b.count(),
        both: list(&a.intersect(&b)),
        only_first: list(&a.subtract(&b)),
        only_second: list(&b.subtract(&a)),
        either: list(&a.union(&b)),
    })
}

/// A part of the plan for a network.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Share {
    pub name: String,
    pub hosts: u32,
    pub network: String,
    pub usable: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub shares: Vec<Share>,
    pub free: Vec<String>,
}

/// Divides a network among groups of hosts, each as small as possible.
pub fn plan(text: &str, wanted: &[(String, u32)]) -> Result<Plan, ToolError> {
    let (_, net) = parse_network(text)?;
    let made = vlsm(net, wanted).map_err(|e| ToolError::Input(e.to_string()))?;
    let share = |a: vertex_net::subnet::Allocation| Share {
        name: a.name,
        hosts: a.requested,
        network: a.subnet,
        usable: a.usable,
    };
    Ok(Plan { shares: made.allocations.into_iter().map(share).collect(), free: made.free })
}

/// The fewest networks for a list of networks.
pub fn aggregate(text: &str) -> Result<Vec<String>, ToolError> {
    Ok(read_set(text)?.cidrs().iter().map(Cidr::to_string).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn networks_are_described() {
        let n = describe("10.20.30.40/22").unwrap();
        assert_eq!((n.address.as_str(), n.cidr.as_str()), ("10.20.30.40", "10.20.28.0/22"));
        assert_eq!((n.first_host.as_str(), n.last_host.as_str()), ("10.20.28.1", "10.20.31.254"));
        assert_eq!((n.addresses, n.usable), (1024.0, 1022.0));
        assert_eq!(
            (n.previous.as_deref(), n.next.as_deref()),
            (Some("10.20.24.0/22"), Some("10.20.32.0/22"))
        );
        for same in ["10.20.30.40 255.255.252.0", "10.20.30.40 0.0.3.255"] {
            assert_eq!(describe(same).unwrap(), n, "{same}");
        }
        let all = describe("0.0.0.0/0").unwrap();
        assert_eq!((all.next, all.previous, all.parent), (None, None, None));
        assert_eq!(describe("2001:db8::5").unwrap().usable, 1.0);
        for bad in ["", "10.0.0.0/33", "10.0.0/8", "10.0.0.1 255.0.255.0", "x", "::1 255.0.0.0"] {
            assert!(describe(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn networks_are_split_and_compared() {
        assert_eq!(
            split("10.0.0.0/22", 24).unwrap(),
            ["10.0.0.0/24", "10.0.1.0/24", "10.0.2.0/24", "10.0.3.0/24"]
        );
        assert_eq!(split("255.255.255.254/31", 32).unwrap().len(), 2);
        assert!(
            split("10.0.0.0/8", 32).is_err()
                && split("10.0.0.0/24", 8).is_err()
                && split("::/0", 128).is_err()
        );
        let c =
            compare_sets("10.0.0.0/25, 10.0.0.128/25 # one\n10.0.1.0 255.255.255.0", "10.0.1.0-10.0.1.127")
                .unwrap();
        assert_eq!((c.first, c.both), (vec!["10.0.0.0/23".to_owned()], vec!["10.0.1.0/25".to_owned()]));
        assert_eq!(c.only_first, ["10.0.0.0/24", "10.0.1.128/25"]);
        assert!(c.only_second.is_empty());
        assert_eq!(aggregate("10.0.0.1 10.0.0.0\n10.0.0.2/31").unwrap(), ["10.0.0.0/30"]);
        assert!(compare_sets("10.0.0.0/8 nonsense", "").is_err());
        let p = plan("10.0.0.0/24", &[("a".into(), 100), ("b".into(), 20)]).unwrap();
        assert_eq!((p.shares[1].network.as_str(), p.free.len()), ("10.0.0.128/27", 2));
    }
}
