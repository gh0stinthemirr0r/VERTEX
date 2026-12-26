//! What a firewall itself answers on its interfaces.
//!
//! Traffic to its own address never leaves the zone it arrives from, so the
//! rules between zones say nothing about it. Portals, tunnels and forgotten
//! administration live here.

use vertex_estate::{Interface, Name, Network};
use vertex_net::{IpSet, ServiceSet};

const TCP: u8 = 6;
const UDP: u8 = 17;
const ESP: u8 = 50;

/// A service of the firewall itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    pub name: &'static str,
    /// Whoever gets in here can change the firewall.
    pub management: bool,
    pub zone: Name,
    pub addresses: IpSet,
    pub ports: ServiceSet,
    /// Who it listens to; empty means everybody.
    pub permitted: IpSet,
}

/// Services of management profiles by tag. An answer to a ping leads nowhere,
/// so it is not one of them.
const PROFILE: [(&str, &str, bool, u8, u16, u16); 10] = [
    ("https", "HTTPS administration", true, TCP, 443, 443),
    ("http", "HTTP administration", true, TCP, 80, 80),
    ("ssh", "SSH administration", true, TCP, 22, 22),
    ("telnet", "Telnet administration", true, TCP, 23, 23),
    ("snmp", "SNMP", true, UDP, 161, 161),
    ("http-ocsp", "OCSP responder", false, TCP, 80, 80),
    ("response-pages", "Response pages", false, TCP, 6080, 6083),
    ("userid-service", "User-ID", true, TCP, 5007, 5007),
    ("userid-syslog-listener-ssl", "User-ID syslog", false, TCP, 6514, 6514),
    ("userid-syslog-listener-udp", "User-ID syslog", false, UDP, 514, 514),
];

/// Everything a firewall answers on interfaces that are in a zone.
pub fn offers(network: &Network) -> Vec<Offer> {
    let tcp = |port| ServiceSet::ports(TCP, port, port);
    let udp = |port| ServiceSet::ports(UDP, port, port);
    let mut out: Vec<Offer> = Vec::new();
    let mut add = |i: &Interface, name, management, ports: ServiceSet, permitted: &IpSet| {
        let Some(zone) = i.zone.clone() else { return };
        let hosts: Vec<IpSet> = i.addresses.iter().map(|(a, _)| IpSet::host(*a)).collect();
        let addresses = IpSet::union_all(&hosts);
        let offer = Offer { name, management, zone, addresses, ports, permitted: permitted.clone() };
        if !offer.addresses.is_empty() && !out.contains(&offer) {
            out.push(offer);
        }
    };
    let on = |name: &Option<Name>| name.as_ref().and_then(|n| network.interface(n));
    let everybody = IpSet::empty();
    for r in &network.remote_access {
        let Some(i) = on(&r.interface) else { continue };
        if r.portal {
            add(i, "GlobalProtect portal", false, tcp(443), &everybody);
        } else {
            // Clients prefer IPsec inside UDP and fall back to TLS.
            add(i, "GlobalProtect gateway", false, tcp(443).union(&udp(4501)), &everybody);
        }
    }
    for i in network.ike_gateways.iter().filter_map(|g| on(&g.interface)) {
        let ports = udp(500).union(&udp(4500)).union(&ServiceSet::protocol(ESP));
        add(i, "IPsec", false, ports, &everybody);
    }
    for i in &network.interfaces {
        let used = i.management_profile.as_ref();
        let Some(p) = used.and_then(|n| network.management_profiles.iter().find(|p| p.name == *n)) else {
            continue;
        };
        for (tag, name, management, protocol, first, last) in PROFILE {
            if p.services.iter().any(|s| **s == *tag) {
                add(i, name, management, ServiceSet::ports(protocol, first, last), &p.permitted);
            }
        }
    }
    out
}
