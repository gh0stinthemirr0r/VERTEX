//! Forwarding lookups, from a configuration or from a live table.

use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use std::net::IpAddr;
use ts_rs::TS;
use vertex_estate::{Interface, InterfaceKind, InterfaceMode, Name, Network, NextHop};
use vertex_net::{Cidr, IpSet, PrefixMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum RouteSource {
    Connected,
    Static,
    Bgp,
    Ospf,
    Rip,
    /// Installed on the device by something else, such as a VPN.
    Other,
}

impl RouteSource {
    /// The usual administrative distance on PAN-OS.
    pub fn distance(self) -> u32 {
        match self {
            Self::Connected => 0,
            Self::Static => 10,
            Self::Ospf => 30,
            Self::Rip => 120,
            Self::Bgp => 200,
            Self::Other => 250,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hop {
    /// The destination is on the interface's own network.
    Direct,
    Address(IpAddr),
    /// Continue in another virtual router.
    Router(Name),
    Discard,
    /// Through the interface, with no gateway given.
    Interface,
}

#[derive(Debug, Clone)]
pub struct Route {
    pub prefix: Cidr,
    pub hop: Hop,
    pub interface: Option<Name>,
    pub source: RouteSource,
    /// The route with the shortest distance counts, then the lowest metric.
    pub distance: u32,
    pub metric: u32,
}

impl Route {
    /// Whether it only says where everything else goes: a default route, or the
    /// halves some write in its place. `2000::/3` is all of the IPv6 internet.
    pub fn is_wide(&self) -> bool {
        self.prefix.prefix_len() <= 3
    }

    /// Whether two routes are as good as each other.
    fn equals(&self, other: &Self) -> bool {
        (self.distance, self.metric) == (other.distance, other.metric)
    }
}

/// One router's table.
#[derive(Default)]
pub struct RouteTable {
    routes: PrefixMap<Vec<Route>>,
}

impl RouteTable {
    pub fn insert(&mut self, route: Route) {
        let list = self.routes.entry_or_insert_with(route.prefix, Vec::new);
        list.push(route);
        list.sort_by_key(|r| (r.distance, r.metric));
    }

    /// The best route to `ip`.
    pub fn lookup(&self, ip: IpAddr) -> Option<&Route> {
        self.routes.lookup(ip)?.1.first()
    }

    /// Routes to `ip` that are as good as the best one, but lead elsewhere.
    pub fn alternatives(&self, ip: IpAddr) -> impl Iterator<Item = &Route> {
        let list = self.routes.lookup(ip).map(|(_, list)| list.as_slice()).unwrap_or_default();
        let best = list.first();
        list.iter().skip(1).filter(move |r| best.is_some_and(|b| b.equals(r) && b.interface != r.interface))
    }

    /// The routes some addresses take, each with those that take it.
    pub fn split(&self, ips: &IpSet) -> Vec<(&Route, IpSet)> {
        let best = self.routes.iter().filter_map(|(_, list)| list.first());
        let mut best: Vec<(&Route, IpSet)> =
            best.map(|r| (r, IpSet::from(r.prefix))).filter(|(_, whole)| whole.overlaps(ips)).collect();
        best.sort_by_key(|(r, _)| (std::cmp::Reverse(r.prefix.prefix_len()), r.prefix.first()));
        let mut rest = ips.clone();
        for (_, part) in &mut best {
            *part = rest.intersect(part);
            rest = rest.subtract(part);
        }
        best.retain(|(_, part)| !part.is_empty());
        best
    }

    /// Every route, those that wait for a better one to fail included.
    pub fn iter(&self) -> impl Iterator<Item = &Route> {
        self.routes.iter().flat_map(|(_, list)| list)
    }

    pub fn len(&self) -> usize {
        self.routes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.routes.is_empty()
    }
}

/// Every router of a firewall.
#[derive(Default)]
pub struct Fib {
    pub tables: FxHashMap<Name, RouteTable>,
    /// Routers that learn routes this table does not contain.
    pub incomplete: Vec<Name>,
}

/// Where a packet leaves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Egress {
    Interface {
        name: Name,
        gateway: Option<IpAddr>,
    },
    /// A route exists and says to drop the traffic.
    Discarded,
    /// A route exists, but where it leads cannot be worked out.
    Unclear,
    NoRoute,
}

/// A router that knows the way to an address.
#[derive(Debug, Clone)]
pub struct Towards {
    pub router: Name,
    pub found: Lookup,
    /// Routers that know it just as well.
    pub others: Vec<Name>,
}

#[derive(Debug, Clone)]
pub struct Lookup {
    pub egress: Egress,
    /// Each route followed, with the router it was found in.
    pub path: Vec<(Name, Route)>,
}

impl Fib {
    /// Connected and static routes. Learned routes need a live device.
    pub fn from_config(network: &Network) -> Self {
        let mut out = Self::default();
        for r in &network.routers {
            let mut table = RouteTable::default();
            for i in &network.interfaces {
                if i.router.as_ref() != Some(&r.name.0) {
                    continue;
                }
                for (_, net) in &i.addresses {
                    table.insert(Route {
                        prefix: *net,
                        hop: Hop::Direct,
                        interface: Some(i.name.clone()),
                        source: RouteSource::Connected,
                        distance: 0,
                        metric: 0,
                    });
                }
                // A provider that hands out an address says where the rest is.
                if let Some((metric, prefix)) = i.default_route.zip("0.0.0.0/0".parse().ok()) {
                    table.insert(Route {
                        prefix,
                        hop: Hop::Interface,
                        interface: Some(i.name.clone()),
                        source: RouteSource::Static,
                        distance: RouteSource::Static.distance(),
                        metric,
                    });
                }
            }
            for s in r.static_routes.iter().filter(|s| s.installed) {
                table.insert(Route {
                    prefix: s.destination,
                    hop: match &s.next_hop {
                        NextHop::Address(ip) => Hop::Address(*ip),
                        NextHop::Router(name) => Hop::Router(name.clone()),
                        NextHop::Discard => Hop::Discard,
                        NextHop::Unspecified => Hop::Interface,
                    },
                    interface: s.interface.clone(),
                    source: RouteSource::Static,
                    distance: s.distance.unwrap_or(RouteSource::Static.distance()),
                    metric: s.metric,
                });
            }
            if r.bgp.enabled || r.ospf.enabled || !r.others.is_empty() {
                out.incomplete.push(r.name.0.clone());
            }
            out.tables.insert(r.name.0.clone(), table);
        }
        out
    }

    /// Follows routes from `router` until an interface is known.
    pub fn resolve(&self, router: &Name, ip: IpAddr) -> Lookup {
        let table = self.tables.get(router);
        match table.and_then(|t| t.lookup(ip)) {
            Some(route) => self.follow(router, route, ip),
            None => {
                let egress = if table.is_some() { Egress::NoRoute } else { Egress::Unclear };
                Lookup { egress, path: Vec::new() }
            }
        }
    }

    /// Where one route of a router leads, whether it is the best one or not.
    pub fn follow(&self, router: &Name, route: &Route, ip: IpAddr) -> Lookup {
        let mut path = vec![(router.clone(), route.clone())];
        let (mut at, mut route) = (router, route);
        // Routers can point at each other; eight hops is more than any design uses.
        while let Hop::Router(next) = &route.hop {
            let Some((name, table)) = self.tables.get_key_value(next).filter(|_| path.len() < 8) else {
                return Lookup { egress: Egress::Unclear, path };
            };
            let Some(better) = table.lookup(ip) else { return Lookup { egress: Egress::NoRoute, path } };
            (at, route) = (name, better);
            path.push((at.clone(), route.clone()));
        }
        let egress = match (&route.hop, &route.interface) {
            (Hop::Discard, _) => Egress::Discarded,
            (Hop::Address(gw), Some(i)) => Egress::Interface { name: i.clone(), gateway: Some(*gw) },
            (Hop::Address(gw), None) => {
                // The gateway itself must be reachable over a connected network.
                let via = self.tables.get(at).and_then(|t| t.lookup(*gw)).filter(|r| r.hop == Hop::Direct);
                match via.and_then(|r| r.interface.clone()) {
                    Some(name) => Egress::Interface { name, gateway: Some(*gw) },
                    None => Egress::Unclear,
                }
            }
            (_, Some(i)) => Egress::Interface { name: i.clone(), gateway: None },
            (_, None) => Egress::Unclear,
        };
        Lookup { egress, path }
    }

    /// Which of some routers knows the way to `ip` best. Where several do, the
    /// other end of the session decides.
    pub fn towards(
        &self,
        ip: IpAddr,
        other_end: Option<IpAddr>,
        among: impl Fn(&Name) -> bool,
    ) -> Option<Towards> {
        let known = |name: &Name, ip| self.tables[name].lookup(ip).map(|r| r.prefix.prefix_len());
        let names = self.tables.keys().filter(|n| among(n));
        let mut names: Vec<(u8, &Name)> = names.filter_map(|n| Some((known(n, ip)?, n))).collect();
        let best = names.iter().map(|(l, _)| *l).max()?;
        names.retain(|(l, _)| *l == best);
        names.sort_by_key(|(_, n)| (std::cmp::Reverse(other_end.and_then(|o| known(n, o))), (*n).clone()));
        let mut names = names.into_iter().map(|(_, n)| n.clone());
        let router = names.next()?;
        Some(Towards { found: self.resolve(&router, ip), router, others: names.collect() })
    }
}

/// How sure a configured route leads to a zone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Leads {
    There,
    /// By the default route, which only says that nothing better is known.
    ByDefault,
    /// It leads somewhere, so every zone of this router may be it.
    Perhaps,
}

/// A configured way to some addresses.
#[derive(Debug, Clone)]
pub struct Road {
    pub zone: Name,
    pub interface: Name,
    /// The router behind the interface, if one is named.
    pub gateway: Option<IpAddr>,
    /// Whether these addresses are on the interface's own network.
    pub direct: bool,
    pub ips: IpSet,
    pub how: Leads,
}

/// The addresses each configured route is used for, with the zone behind it. A
/// route that waits for another one to fail leads there as well.
pub fn leads(network: &Network) -> Vec<(Name, IpSet, Leads)> {
    roads(network, &Fib::from_config(network)).into_iter().map(|r| (r.zone, r.ips, r.how)).collect()
}

fn roads(network: &Network, fib: &Fib) -> Vec<Road> {
    let mut out = Vec::new();
    let road = |i: &Interface, gateway, direct, ips: &IpSet, how| {
        let (zone, interface, ips) = (i.zone.clone()?, i.name.clone(), ips.clone());
        Some(Road { zone, interface, gateway, direct, ips, how })
    };
    for (router, table) in &fib.tables {
        let mut routes: Vec<&Route> = table.iter().collect();
        routes.sort_by_key(|r| (std::cmp::Reverse(r.prefix.prefix_len()), r.prefix.first()));
        let (mut taken, mut same) = (IpSet::empty(), IpSet::empty());
        let mut last = None;
        for route in routes {
            let whole = IpSet::from(route.prefix);
            if last != Some(route.prefix) {
                taken = taken.union(&same);
                (last, same) = (Some(route.prefix), whole.clone());
            }
            let own = whole.subtract(&taken);
            // Another router has a table of its own, which is read there.
            let Some(ip) = own.sample().filter(|_| !matches!(route.hop, Hop::Router(_))) else { continue };
            let found = fib.follow(router, route, ip);
            match found.egress {
                Egress::Interface { name, gateway } => {
                    let how = if route.is_wide() { Leads::ByDefault } else { Leads::There };
                    let direct = found.path.last().is_some_and(|(_, r)| r.hop == Hop::Direct);
                    out.extend(network.interface(&name).and_then(|i| road(i, gateway, direct, &own, how)));
                }
                Egress::Unclear => {
                    let here = network.interfaces.iter().filter(|i| i.router.as_ref() == Some(router));
                    out.extend(here.filter_map(|i| road(i, None, false, &own, Leads::Perhaps)));
                }
                Egress::Discarded | Egress::NoRoute => {}
            }
        }
    }
    out
}

/// The ways in and out of a firewall, to tell whether it is between two
/// networks at all.
pub struct Ways<'n> {
    network: &'n Network,
    roads: Vec<Road>,
    /// All that a route of its own leads to.
    known: IpSet,
    /// Interfaces behind which more can turn up than the configuration says.
    open: Vec<&'n Interface>,
}

impl<'n> Ways<'n> {
    pub fn of(network: &'n Network) -> Self {
        let fib = Fib::from_config(network);
        let roads = roads(network, &fib);
        let there = roads.iter().filter(|r| r.how == Leads::There).map(|r| &r.ips);
        let known = IpSet::union_all(there);
        let open = network.interfaces.iter().filter(|i| learns(network, &fib, i)).collect();
        Self { network, roads, known, open }
    }

    pub fn has(&self, zone: &Name) -> bool {
        self.network.zones.iter().any(|z| z.name == *zone)
    }

    /// Whether traffic from one end of a zone to another comes through this
    /// firewall. It does not where both ends are behind the same router or
    /// tunnel, as another site looks from here. In doubt it does.
    pub fn between(&self, zone: &Name, from: &IpSet, to: &IpSet) -> bool {
        let Some(z) = self.network.zones.iter().find(|z| z.name == *zone) else { return false };
        if z.mode != InterfaceMode::Layer3 {
            return true;
        }
        // Interface, router behind it, and whether the addresses are right there.
        let doors = |ips: &IpSet| -> Vec<(&Name, Option<IpAddr>, bool)> {
            let roads = self.roads.iter().filter(|r| r.zone == *zone && r.ips.overlaps(ips));
            let open = self.open.iter().filter(|i| i.zone.as_ref() == Some(zone));
            let open = open.filter(|_| !ips.is_subset(&self.known)).map(|i| (&i.name, None, false));
            roads.map(|r| (&r.interface, r.gateway, r.direct)).chain(open).collect()
        };
        let (from, to) = (doors(from), doors(to));
        let apart = |a: &(&Name, Option<IpAddr>, bool), b: &(&Name, Option<IpAddr>, bool)| {
            let routers = a.1.zip(b.1).is_some_and(|(x, y)| x != y);
            a.0 != b.0 || a.2 || b.2 || routers || self.joins(a.0)
        };
        from.is_empty() || to.is_empty() || from.iter().any(|a| to.iter().any(|b| apart(a, b)))
    }

    /// Whether several places are behind one interface, which only meet here.
    fn joins(&self, interface: &Name) -> bool {
        let n = self.network;
        let tunnels = n.ipsec_tunnels.iter().filter(|t| t.interface.as_ref() == Some(interface)).count();
        n.interface(interface).is_some_and(|i| match i.kind {
            InterfaceKind::Sdwan => true,
            InterfaceKind::Tunnel => tunnels > 1 || !n.remote_access.is_empty(),
            _ => false,
        })
    }
}

/// Where addresses live, as far as a configuration tells: the networks each
/// zone leads to. Where more can turn up than it knows, because routes are
/// learned or clients come and go, a zone gets everything that is not directly
/// connected to another one.
pub fn homes(network: &Network) -> FxHashMap<Name, IpSet> {
    let fib = Fib::from_config(network);
    let mut out: FxHashMap<Name, IpSet> = FxHashMap::default();
    let mut add = |zone: &Name, ips: &IpSet| {
        let known = out.entry(zone.clone()).or_insert_with(IpSet::empty);
        *known = known.union(ips);
    };
    for (zone, ips, _) in leads(network) {
        add(&zone, &ips);
    }
    for zone in &network.zones {
        let mut own = network.interfaces.iter().filter(|i| i.zone.as_ref() == Some(&zone.name)).peekable();
        let bridged = zone.mode != InterfaceMode::Layer3;
        if bridged {
            // Hosts on both sides of the firewall share their networks.
            add(&zone.name, &IpSet::any());
        } else if own.peek().is_none() || own.any(|i| learns(network, &fib, i)) {
            let others = network.interfaces.iter().filter(|i| i.zone.as_ref() != Some(&zone.name));
            let connected: Vec<IpSet> =
                others.flat_map(|i| &i.addresses).map(|(_, net)| IpSet::from(*net)).collect();
            add(&zone.name, &IpSet::any().subtract(&IpSet::union_all(&connected)));
        }
    }
    out
}

/// Whether more can be behind an interface than its configured routes say.
fn learns(network: &Network, fib: &Fib, i: &Interface) -> bool {
    let clients = i.kind == InterfaceKind::Tunnel && !network.remote_access.is_empty();
    let neighbour = network.routers.iter().filter(|r| Some(&r.name.0) == i.router.as_ref()).any(|r| {
        let ospf = r.ospf.enabled && r.ospf.areas.iter().any(|(_, list)| list.contains(&i.name));
        // Without a list of interfaces, it may be any of them.
        let other = r.others.iter().any(|(_, list)| list.is_empty() || list.contains(&i.name));
        let mut peers = r.bgp.peers.iter().filter(|p| r.bgp.enabled && p.enabled);
        ospf || other
            || peers.any(|p| match p.address.as_ref().and_then(|a| a.parse::<IpAddr>().ok()) {
                Some(ip) => matches!(
                    fib.resolve(&r.name.0, ip).egress,
                    Egress::Interface { ref name, .. } if *name == i.name
                ),
                None => true,
            })
    });
    i.dhcp || clients || neighbour
}

/// The interface that owns an address, if the firewall itself has it.
pub fn owner_of(network: &Network, ip: IpAddr) -> Option<&Name> {
    network.interfaces.iter().find(|i| i.addresses.iter().any(|(a, _)| *a == ip)).map(|i| &i.name)
}
