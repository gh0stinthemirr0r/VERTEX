//! Interfaces, zones and routing, from one configuration or a template stack.

use super::layers::Layered;
use super::{Builder, Variables};
use crate::model::*;
use rustc_hash::FxHashMap;
use std::collections::BTreeSet;
use std::net::IpAddr;
use vertex_net::{Cidr, IpSet};
use vertex_xml::NodeRef;

const MODES: [(&str, InterfaceMode); 4] = [
    ("layer3", InterfaceMode::Layer3),
    ("layer2", InterfaceMode::Layer2),
    ("virtual-wire", InterfaceMode::VirtualWire),
    ("tap", InterfaceMode::Tap),
];

/// What addresses in a network can refer to.
#[derive(Clone, Copy)]
struct Known<'a> {
    vars: &'a Variables<'a>,
    objects: &'a [&'a Objects],
}

impl Builder {
    /// Builds one network from configuration layers, later layers overriding.
    pub(super) fn network(
        &mut self,
        name: Name,
        layers: &[NodeRef<'_>],
        vars: &Variables<'_>,
        objects: &[&Objects],
    ) -> Network {
        let mut net = Network { name: Name0(name), ..Network::default() };
        let known = Known { vars, objects };
        let device = Layered::new(layers.iter().rev().filter_map(|l| l.at("devices/entry")));
        let Some(device) = device else { return net };
        if let Some(n) = device.at("network") {
            self.interfaces(&n, known, &mut net);
            self.routers(&n, known, &mut net);
            self.vpn(&n, known, &mut net);
            self.management_profiles(&n, known, &mut net);
        }
        let mut owner_of: FxHashMap<Name, Name> = FxHashMap::default();
        for vsys in device.entries_at("vsys") {
            let owner = self.name(vsys.name().unwrap_or("vsys1"));
            for i in vsys.members_at("import/network/interface") {
                owner_of.insert(self.name(i), owner.clone());
            }
            self.zones(&vsys, &owner, &mut net);
            self.remote_access(&vsys, &mut net);
        }
        let zones = net.zones.iter().flat_map(|z| z.interfaces.iter().map(move |i| (i.clone(), z)));
        let zone_of: FxHashMap<Name, &Zone> = zones.collect();
        let routers = net.routers.iter().flat_map(|r| r.interfaces.iter().map(move |i| (i.clone(), r)));
        let router_of: FxHashMap<Name, &Router> = routers.collect();
        for i in &mut net.interfaces {
            let zone = zone_of.get(&i.name);
            i.zone = zone.map(|z| z.name.clone());
            i.vsys = zone.and_then(|z| z.vsys.clone()).or_else(|| owner_of.get(&i.name).cloned());
            i.router = router_of.get(&i.name).map(|r| r.name.0.clone());
        }
        net
    }

    fn interfaces(&mut self, network: &Layered<'_>, known: Known<'_>, net: &mut Network) {
        for (tag, group) in network.at("interface").into_iter().flat_map(|i| i.children()) {
            let kind = match tag {
                "ethernet" => InterfaceKind::Ethernet,
                "aggregate-ethernet" => InterfaceKind::Aggregate,
                "loopback" => InterfaceKind::Loopback,
                "tunnel" => InterfaceKind::Tunnel,
                "vlan" => InterfaceKind::Vlan,
                "sdwan" => InterfaceKind::Sdwan,
                "cellular" => InterfaceKind::Cellular,
                _ => continue,
            };
            let ports = [InterfaceKind::Ethernet, InterfaceKind::Aggregate, InterfaceKind::Cellular];
            if !ports.contains(&kind) {
                // The one without a number is written next to the list of the others.
                if group.children().iter().any(|(t, _)| *t != "units") {
                    net.interfaces.push(self.interface(
                        tag,
                        &group,
                        &group,
                        kind,
                        InterfaceMode::Layer3,
                        known,
                    ));
                }
                for n in group.entries_at("units") {
                    let name = n.name().unwrap_or_default();
                    net.interfaces.push(self.interface(name, &n, &n, kind, InterfaceMode::Layer3, known));
                }
                continue;
            }
            for n in group.entries() {
                let tags = ["layer3", "layer2", "virtual-wire", "tap", "ha", "aggregate-group"];
                let (mode, body) = match n.choice(&tags) {
                    Some(("ha", body)) => (InterfaceMode::Ha, body),
                    Some(("aggregate-group", _)) => (InterfaceMode::AggregateMember, n.clone()),
                    Some((tag, body)) => (mode(tag), body),
                    None => (InterfaceMode::Unconfigured, n.clone()),
                };
                let name = n.name().unwrap_or_default();
                net.interfaces.push(self.interface(name, &n, &body, kind, mode, known));
                for unit in body.entries_at("units") {
                    let name = unit.name().unwrap_or_default();
                    let kind = InterfaceKind::Subinterface;
                    net.interfaces.push(self.interface(name, &unit, &unit, kind, mode, known));
                }
            }
        }
    }

    fn interface(
        &mut self,
        name: &str,
        n: &Layered<'_>,
        body: &Layered<'_>,
        kind: InterfaceKind,
        mode: InterfaceMode,
        known: Known<'_>,
    ) -> Interface {
        let lists = ["ip", "ipv6/address"].map(|path| body.entries_at(path));
        let addresses = lists.iter().flatten().filter_map(|a| known.interface_address(a.name()?)).collect();
        // Providers hand out an address, and with it the way to everywhere else.
        let mut providers = ["dhcp-client", "pppoe"].iter().filter_map(|t| body.at(t));
        let provider = providers.find(|p| p.text_at("enable") != Some("no"));
        let default_route = provider.as_ref().filter(|p| p.text_at("create-default-route") != Some("no"));
        Interface {
            name: self.name(name),
            kind,
            mode,
            addresses,
            dhcp: provider.is_some(),
            default_route: default_route.map(|p| p.parse_at("default-route-metric").unwrap_or(10)),
            vlan: n.parse_at("tag"),
            zone: None,
            vsys: None,
            router: None,
            management_profile: body.text_at("interface-management-profile").map(|t| self.name(t)),
            aggregate: (mode == InterfaceMode::AggregateMember)
                .then(|| n.text_at("aggregate-group").map(|t| self.name(t)))
                .flatten(),
            comment: n.text_at("comment").map(|t| self.name(t)),
            node: n.id(),
        }
    }

    fn zones(&mut self, vsys: &Layered<'_>, owner: &Name, net: &mut Network) {
        for n in vsys.entries_at("zone") {
            let body = n.at("network");
            let found = body.as_ref().and_then(|b| b.choice(&MODES.map(|(tag, _)| tag)));
            let interfaces = found.iter().flat_map(|(tag, _)| n.members_at(&format!("network/{tag}")));
            net.zones.push(Zone {
                name: self.name(n.name().unwrap_or_default()),
                vsys: Some(owner.clone()),
                mode: found.as_ref().map_or(InterfaceMode::Layer3, |(tag, _)| mode(tag)),
                interfaces: interfaces.map(|m| self.name(m)).collect(),
                protection: n.text_at("network/zone-protection-profile").map(|t| self.name(t)),
                user_id: n.flag("enable-user-identification"),
                packet_buffer_protection: n.flag("network/enable-packet-buffer-protection"),
                node: n.id(),
            });
        }
    }

    fn remote_access(&mut self, vsys: &Layered<'_>, net: &mut Network) {
        for (tag, portal) in [("global-protect-gateway", false), ("global-protect-portal", true)] {
            for n in vsys.entries_at(&format!("global-protect/{tag}")) {
                let paths = ["local-address/interface", "portal-config/local-address/interface"];
                let interface = paths.iter().find_map(|p| n.text_at(p)).map(|t| self.name(t));
                let name = self.name(n.name().unwrap_or_default());
                net.remote_access.push(RemoteAccess { name, portal, interface, node: n.id() });
            }
        }
    }

    fn routers(&mut self, network: &Layered<'_>, known: Known<'_>, net: &mut Network) {
        for n in network.entries_at("virtual-router") {
            let protocols = n.at("protocol").unwrap_or_else(|| n.clone());
            let router = self.router(n.name().unwrap_or("default"), &n, &protocols, known);
            net.routers.push(router);
        }
        for lr in network.entries_at("logical-router") {
            for vrf in lr.entries_at("vrf") {
                let (lr, vrf_name) = (lr.name().unwrap_or("default"), vrf.name().unwrap_or("default"));
                let name = if vrf_name == "default" { lr.to_owned() } else { format!("{lr}/{vrf_name}") };
                let router = self.router(&name, &vrf, &vrf, known);
                net.routers.push(router);
            }
        }
    }

    fn router(&mut self, name: &str, n: &Layered<'_>, protocols: &Layered<'_>, known: Known<'_>) -> Router {
        let mut static_routes = Vec::new();
        for (family, distance) in [("ip", "static"), ("ipv6", "static-ipv6")] {
            let usual: Option<u32> = n.parse_at(&format!("admin-dists/{distance}"));
            for r in n.entries_at(&format!("routing-table/{family}/static-route")) {
                let text = r.text_at("destination").map(|d| known.value(d)).unwrap_or_default();
                let Some(destination) = known.prefix(text) else {
                    let name = r.name().unwrap_or_default();
                    self.note(r.top(), format!("Static route ‘{name}’ has no usable destination."));
                    continue;
                };
                let hops = ["ip-address", "ipv6-address", "discard", "next-vr", "next-lr"];
                let hop = r.at("nexthop").and_then(|h| h.choice(&hops));
                let next_hop = match hop {
                    Some(("discard", _)) => NextHop::Discard,
                    Some(("next-vr" | "next-lr", to)) => NextHop::Router(self.name(to.text())),
                    Some((_, to)) => known
                        .interface_address(known.value(to.text()))
                        .map_or(NextHop::Unspecified, |(ip, _)| NextHop::Address(ip)),
                    None => NextHop::Unspecified,
                };
                let table = r.at("route-table").and_then(|t| t.choice(&["no-install", "multicast"]));
                static_routes.push(StaticRoute {
                    name: self.name(r.name().unwrap_or_default()),
                    destination,
                    next_hop,
                    interface: r.text_at("interface").map(|t| self.name(t)),
                    metric: r.parse_at("metric").unwrap_or(10),
                    distance: r.parse_at("admin-dist").or(usual),
                    installed: table.is_none(),
                    monitored: r.flag("path-monitor/enable"),
                    node: r.id(),
                });
            }
        }
        Router {
            name: Name0(self.name(name)),
            interfaces: n.members_at("interface").into_iter().map(|m| self.name(m)).collect(),
            static_routes,
            bgp: protocols.at("bgp").map(|b| self.bgp(&b, known)).unwrap_or_default(),
            ospf: protocols.at("ospf").map(|o| self.ospf(&o)).unwrap_or_default(),
            others: self.other_protocols(protocols),
            node: n.id(),
        }
    }

    fn bgp(&mut self, b: &Layered<'_>, known: Known<'_>) -> BgpConfig {
        let mut peers = Vec::new();
        for group in b.entries_at("peer-group") {
            let name = self.name(group.name().unwrap_or_default());
            for p in group.entries_at("peer") {
                peers.push(BgpPeer {
                    name: self.name(p.name().unwrap_or_default()),
                    group: name.clone(),
                    address: p.text_at("peer-address/ip").map(|a| self.name(known.value(a))),
                    remote_as: p.text_at("peer-as").map(|t| self.name(t)),
                    enabled: p.text_at("enable") != Some("no"),
                });
            }
        }
        BgpConfig {
            enabled: b.flag("enable"),
            router_id: b.text_at("router-id").map(|t| self.name(t)),
            local_as: b.text_at("local-as").map(|t| self.name(t)),
            peers,
        }
    }

    fn ospf(&mut self, o: &Layered<'_>) -> OspfConfig {
        let mut areas = Vec::new();
        for a in o.entries_at("area") {
            let interfaces = self.names_of(&a.entries_at("interface"));
            areas.push((self.name(a.name().unwrap_or_default()), interfaces));
        }
        let router_id = o.text_at("router-id").map(|t| self.name(t));
        OspfConfig { enabled: o.flag("enable"), router_id, areas }
    }

    /// Protocols this model says nothing about, except that they are on.
    fn other_protocols(&mut self, protocols: &Layered<'_>) -> Vec<(Name, Vec<Name>)> {
        let mut out = Vec::new();
        for (tag, name) in [("rip", "RIP"), ("ospfv3", "OSPFv3")] {
            let Some(p) = protocols.at(tag).filter(|p| p.flag("enable")) else { continue };
            let areas = p.entries_at("area");
            let mut on = p.entries_at("interface");
            on.extend(areas.iter().flat_map(|a| a.entries_at("interface")));
            out.push((self.name(name), self.names_of(&on)));
        }
        out
    }

    fn names_of(&mut self, entries: &[Layered<'_>]) -> Vec<Name> {
        entries.iter().map(|e| self.name(e.name().unwrap_or_default())).collect()
    }

    fn vpn(&mut self, network: &Layered<'_>, known: Known<'_>, net: &mut Network) {
        for n in network.entries_at("tunnel/ipsec") {
            let gateway = n.entries_at("auto-key/ike-gateway").first().and_then(|g| g.name());
            net.ipsec_tunnels.push(IpsecTunnel {
                name: self.name(n.name().unwrap_or_default()),
                interface: n.text_at("tunnel-interface").map(|t| self.name(t)),
                gateway: gateway.map(|g| self.name(g)),
                crypto_profile: n.text_at("auto-key/ipsec-crypto-profile").map(|t| self.name(t)),
                node: n.id(),
            });
        }
        for n in network.entries_at("ike/gateway") {
            let peer = ["peer-address/ip", "peer-address/fqdn"].iter().find_map(|p| n.text_at(p));
            net.ike_gateways.push(IkeGateway {
                name: self.name(n.name().unwrap_or_default()),
                peer: peer.map(|p| self.name(known.value(p))),
                interface: n.text_at("local-address/interface").map(|t| self.name(t)),
                version: n.text_at("protocol/version").map(|t| self.name(t)),
                node: n.id(),
            });
        }
    }

    fn management_profiles(&mut self, network: &Layered<'_>, known: Known<'_>, net: &mut Network) {
        for n in network.entries_at("profiles/interface-management-profile") {
            let listed = n.entries_at("permitted-ip");
            let permitted: Vec<IpSet> =
                listed.iter().filter_map(|e| IpSet::parse(known.value(e.name()?)).ok()).collect();
            let on = n.children().into_iter().filter(|(_, c)| c.text() == "yes");
            net.management_profiles.push(ManagementProfile {
                name: self.name(n.name().unwrap_or_default()),
                services: on.map(|(tag, _)| self.name(tag)).collect(),
                permitted: IpSet::union_all(&permitted),
                node: n.id(),
            });
        }
    }
}

fn mode(tag: &str) -> InterfaceMode {
    MODES.iter().find(|(t, _)| *t == tag).map_or(InterfaceMode::Unconfigured, |(_, m)| *m)
}

impl Known<'_> {
    /// Text with a variable in its place filled in, if there is one.
    fn value<'t>(&'t self, text: &'t str) -> &'t str {
        if text.starts_with('$') { self.vars.get(text).copied().unwrap_or(text) } else { text }
    }

    /// An interface address: literal, `$variable`, or the name of an address object.
    fn interface_address(&self, text: &str) -> Option<(IpAddr, Cidr)> {
        let text = if text.starts_with('$') { self.vars.get(text).copied()? } else { text };
        let literal = |t: &str| {
            let host: IpAddr = t.split('/').next()?.trim().parse().ok()?;
            Some((host, t.parse::<Cidr>().ok()?))
        };
        literal(text).or_else(|| literal(&self.objects.iter().find_map(|o| o.addresses.get(text))?.text))
    }

    fn prefix(&self, text: &str) -> Option<Cidr> {
        let named = || self.objects.iter().find_map(|o| o.addresses.get(text))?.text.parse().ok();
        text.parse().ok().or_else(named)
    }
}

impl Device {
    /// Gives the firewall its network. Where it has several virtual systems,
    /// each gets the part that is its own as well.
    pub(super) fn takes(&mut self, whole: Network, networks: &mut Vec<Network>) {
        let zones = whole.zones.iter().filter_map(|z| z.vsys.clone());
        let vsys: BTreeSet<Name> = zones.chain(self.bindings.iter().map(|(v, _)| v.clone())).collect();
        let mut add = |n: Network| {
            networks.push(n);
            NetworkId((networks.len() - 1) as u16)
        };
        if vsys.len() > 1 {
            self.parts = vsys.into_iter().map(|v| (v.clone(), add(whole.part_of(&v)))).collect();
        }
        self.network = Some(add(whole));
    }
}

impl Network {
    /// What concerns one virtual system. Interfaces of the others are there
    /// where they share a router, but their zones mean nothing in its policy.
    fn part_of(&self, vsys: &Name) -> Self {
        let own = |v: &Option<Name>| v.as_ref().is_none_or(|v| v == vsys);
        let mine = self.interfaces.iter().filter(|i| i.vsys.as_ref() == Some(vsys));
        let mut routers: BTreeSet<Name> = mine.filter_map(|i| i.router.clone()).collect();
        loop {
            let before = routers.len();
            let reached = self.routers.iter().filter(|r| routers.contains(&r.name.0));
            let next = reached.flat_map(|r| &r.static_routes).filter_map(|r| match &r.next_hop {
                NextHop::Router(name) => Some(name.clone()),
                _ => None,
            });
            let next: Vec<Name> = next.collect();
            routers.extend(next);
            if routers.len() == before {
                break;
            }
        }
        let here = |i: &&Interface| own(&i.vsys) || i.router.as_ref().is_some_and(|r| routers.contains(r));
        let interfaces: Vec<Interface> = self
            .interfaces
            .iter()
            .filter(here)
            .map(|i| Interface { zone: i.zone.clone().filter(|_| own(&i.vsys)), ..i.clone() })
            .collect();
        let has = |name: &Option<Name>| name.as_ref().is_none_or(|n| interfaces.iter().any(|i| i.name == *n));
        Self {
            name: self.name.clone(),
            zones: self.zones.iter().filter(|z| own(&z.vsys)).cloned().collect(),
            routers: self.routers.iter().filter(|r| routers.contains(&r.name.0)).cloned().collect(),
            ipsec_tunnels: self.ipsec_tunnels.iter().filter(|t| has(&t.interface)).cloned().collect(),
            ike_gateways: self.ike_gateways.iter().filter(|g| has(&g.interface)).cloned().collect(),
            remote_access: self.remote_access.iter().filter(|r| has(&r.interface)).cloned().collect(),
            management_profiles: self.management_profiles.clone(),
            interfaces,
        }
    }
}
