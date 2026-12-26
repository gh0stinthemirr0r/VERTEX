//! What can talk to what.

use crate::analysis::{Outline, is_reached};
use crate::compile::{CompiledRule, Context, Policy, compile};
use crate::describe::{Extent, Region, atom, zones};
use crate::listed::{Listed, Values};
use crate::offers::{Offer, offers};
use crate::regions::{Decision, Decisions, Sieve, coalesce, common, decide};
use crate::route::{Egress, Fib, Leads, Ways, homes, leads};
use crate::sets::{Atom, ZoneSet};
use crate::space::{AddrSet, Condition, Cube, Key, Ports, Space, UserSet, is_placeholder, subtract_all};
use crate::trace::RuleLink;
use crate::view::{PolicyRule, PolicyView};
use rayon::prelude::*;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::net::IpAddr;
use std::sync::{Arc, OnceLock};
use ts_rs::TS;
use vertex_estate::{
    Action, AddressMatch, DestinationNat, Device, InterfaceKind, Name, Network, PolicyKind, Resolver,
    RuleMatch, RuleMeta, SecurityRule, SourceNat,
};
use vertex_net::IpSet;

/// Most pieces one question may break into.
const LIMIT: usize = 100_000;

/// Networks nobody here controls, as one policy sees them.
#[derive(Debug, Clone, Default)]
pub struct Outside {
    /// Zones that face them: where default routes lead, and zones whose names say so.
    pub zones: Vec<Name>,
    /// Those of them that lead to the internet, where nobody has a private address.
    pub internet: Vec<Name>,
}

impl Outside {
    pub fn of(view: &PolicyView<'_>) -> Self {
        let networks = networks(view);
        let mut zones: Vec<Name> = networks.iter().flat_map(|n| facing(n)).collect();
        let below = if view.network.is_none() { view.zones_below(view.scope) } else { None };
        // A name that none of the firewalls has leads nowhere.
        let real = |z: &Name| below.as_ref().is_none_or(|all| all.contains(&z));
        if view.network.is_none() {
            let named = view.rules.iter().flat_map(|r| r.rule.on.from.iter().chain(&r.rule.on.to));
            let between = |z: &Name| {
                let mut known = networks.iter().filter(|n| n.zones.iter().any(|x| x.name == *z)).peekable();
                known.peek().is_some() && known.all(|n| between_sites(n, z))
            };
            zones.extend(named.filter(|z| sounds_external(z) && real(z) && !between(z)).cloned());
        }
        let named =
            |z: &Name| view.rules.iter().any(|r| r.rule.on.from.contains(z) || r.rule.on.to.contains(z));
        for (zone, outside) in &view.estate.outside {
            zones.retain(|z| z != zone);
            let known = || networks.iter().any(|n| n.zones.iter().any(|z| z.name == *zone));
            if *outside && (known() || view.network.is_none() && named(zone) && real(zone)) {
                zones.push(zone.clone());
            }
        }
        zones.sort();
        zones.dedup();
        let public = |z: &&Name| {
            let own = networks.iter().flat_map(|n| &n.interfaces).filter(|i| i.zone.as_ref() == Some(*z));
            let mut addresses = own.flat_map(|i| &i.addresses).peekable();
            addresses.peek().is_some() && addresses.all(|(a, _)| !unroutable().contains(*a))
        };
        let internet = zones.iter().filter(public).cloned().collect();
        Self { zones, internet }
    }

    /// The zones as a set.
    pub fn set(&self, space: &Space) -> ZoneSet {
        let mut out = ZoneSet::none();
        for z in self.zones.iter().filter_map(|n| space.zone(n)) {
            out.insert(z);
        }
        out
    }

    /// Addresses somebody behind this zone can have.
    fn addresses(&self, zone: &Name) -> IpSet {
        if self.internet.contains(zone) { unroutable().complement() } else { IpSet::any() }
    }

    /// Who is out there: zones, and the addresses somebody behind them can have.
    pub(crate) fn sides(&self, space: &Space) -> Vec<(ZoneSet, IpSet)> {
        let (mut public, mut other) = (ZoneSet::none(), ZoneSet::none());
        for name in &self.zones {
            let Some(z) = space.zone(name) else { continue };
            if self.internet.contains(name) { public.insert(z) } else { other.insert(z) }
        }
        let sides = [(public, unroutable().complement()), (other, IpSet::any())];
        sides.into_iter().filter(|(zones, _)| !zones.is_empty()).collect()
    }
}

/// How many of the addresses there are a set lets in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Crowd {
    /// Those that are listed, or that something else has to hold for.
    Some,
    /// All but a few hosts, a list of bad addresses or some countries. Leaving
    /// them out makes nothing less open.
    Most,
    All,
}

impl Crowd {
    pub(crate) fn of(who: &AddrSet, all: &IpSet) -> Self {
        let ips = &who.values;
        if !who.needed().is_empty() || ips.share_of(all) < 0.5 {
            return Self::Some;
        }
        // To most people "all addresses" are all of IPv4.
        let whole = if ips.v4.is_empty() { all.v6.is_subset(&ips.v6) } else { all.v4.is_subset(&ips.v4) };
        if whole && !who.has_lists() { Self::All } else { Self::Most }
    }

    pub(crate) fn is_open(self) -> bool {
        self != Self::Some
    }
}

/// The firewalls a policy runs on. A device group has no interfaces of its own,
/// but the firewalls in it do.
fn networks<'e>(view: &PolicyView<'e>) -> Vec<&'e Network> {
    view.network.map_or_else(|| view.estate.networks_under(view.scope), |n| vec![n])
}

/// A server that is reached by another address than its own.
struct Published {
    nat: RuleLink,
    /// Zones where that address works. Empty means all of them.
    from: Vec<Name>,
    /// The address others use, which is the one rules name.
    public: IpSet,
    server: AddressMatch,
    port: Option<u16>,
}

impl Published {
    /// Whether the server may have one of these addresses. Where a name leads,
    /// only the firewall knows.
    fn may_be_in(&self, ips: &IpSet) -> bool {
        !self.server.symbols.is_empty() || self.server.ips.overlaps(ips)
    }

    /// The addresses others use for these servers.
    fn seen_as(&self, servers: &IpSet) -> IpSet {
        let one = |s: &IpSet| {
            let mut ranges = s.v4.iter();
            ranges.next().filter(|_| ranges.next().is_none() && s.v6.is_empty())
        };
        // Networks of one size are translated address by address.
        match (one(&self.public), one(&self.server.ips)) {
            (Some(p), Some(s)) if self.server.symbols.is_empty() && p.1 - p.0 == s.1 - s.0 => {
                let own = servers.intersect(&self.server.ips);
                let moved = own.v4.iter().map(|(a, b)| (a - s.0 + p.0, b - s.0 + p.0));
                IpSet { v4: moved.collect(), ..IpSet::empty() }
            }
            _ if self.may_be_in(servers) => self.public.clone(),
            _ => IpSet::empty(),
        }
    }
}

/// Every server the address translation of a firewall publishes.
fn published(view: &PolicyView<'_>) -> Vec<Published> {
    let resolver = Resolver::new(view.estate, view.scope);
    let mut out = Vec::new();
    for (at, r) in view.nat().into_iter().filter(|(_, r)| !r.meta.disabled) {
        let nat = RuleLink { policy: PolicyKind::Nat, at, name: r.meta.name.to_string() };
        if let DestinationNat::Static { to, port } | DestinationNat::Dynamic { to, port } = &r.destination_nat
        {
            let server = resolver.addresses(std::slice::from_ref(to));
            let public = resolver.addresses(&r.destination).ips;
            let any = r.from.iter().any(|z| &**z == "any");
            let from = if any { Vec::new() } else { r.from.clone() };
            out.push(Published { nat: nat.clone(), from, public, server, port: *port });
        }
        if let SourceNat::StaticIp { to, bidirectional: true } = &r.source_nat {
            let public = resolver.addresses(std::slice::from_ref(to)).ips;
            // The way back works from everywhere.
            let server = resolver.addresses(&r.source);
            out.push(Published { nat, from: Vec::new(), public, server, port: None });
        }
    }
    out.retain(|p| !p.public.is_empty());
    out
}

/// Addresses that live behind each zone, by its place in the space. Rules are
/// written for whole networks; this tells which part of them a zone can use.
struct Homes<'e> {
    from: Vec<IpSet>,
    /// With the public addresses of servers there, as rules name those.
    to: Vec<IpSet>,
    /// Whether a zone can exist here. Without knowing every firewall, any can.
    real: Vec<bool>,
    published: Vec<Published>,
    /// Of every firewall the policy runs on.
    ways: Vec<Ways<'e>>,
}

impl<'e> Homes<'e> {
    fn of(view: &PolicyView<'e>, space: &Space) -> Self {
        let known: Vec<FxHashMap<Name, IpSet>> = networks(view).into_iter().map(homes).collect();
        let roads: Vec<(Name, IpSet, Leads)> = networks(view).into_iter().flat_map(leads).collect();
        let there = Outside::of(view);
        let outside = there.set(space);
        let below = if view.network.is_none() { view.zones_below(view.scope) } else { None };
        let mut out = Self {
            from: Vec::new(),
            to: Vec::new(),
            real: Vec::new(),
            published: published(view),
            ways: networks(view).into_iter().map(Ways::of).collect(),
        };
        for (z, name) in space.zones().iter().enumerate() {
            let mut lists = known.iter().filter_map(|h| h.get(name)).peekable();
            let real = match &below {
                Some(all) => all.contains(&name),
                // A zone nobody has names nothing once some firewall is known.
                None => known.is_empty() || !is_placeholder(name),
            };
            let mut home = if lists.peek().is_some() {
                IpSet::union_all(lists)
            } else if real {
                IpSet::any()
            } else {
                IpSet::empty()
            };
            out.real.push(real);
            if outside.contains(z) {
                // Private networks are out there only where a route of their own leads to them.
                let led = roads.iter().filter(|(n, _, how)| n == name && *how == Leads::There);
                let led = IpSet::union_all(led.map(|(_, ips, _)| ips));
                home = home.intersect(&there.addresses(name)).union(&led);
            }
            let public = out.published.iter().filter(|p| p.may_be_in(&home)).map(|p| &p.public);
            let to = home.union(&IpSet::union_all(public));
            out.from.push(home);
            out.to.push(to);
        }
        out
    }

    /// Whether some traffic within a zone comes through none of the firewalls,
    /// because both ends are behind the same router.
    fn passes_by(&self, c: &Cube, space: &Space) -> bool {
        let mut zones = c.from.iter();
        let zone = zones.next().filter(|_| zones.next().is_none() && c.from == c.to);
        let Some(zone) = zone.and_then(|z| space.zones().get(z)) else { return false };
        let mut here = self.ways.iter().filter(|w| w.has(zone)).peekable();
        here.peek().is_some() && here.all(|w| !w.between(zone, &c.src.values, &c.dst.values))
    }

    /// Destinations with the servers behind public addresses in their place.
    fn translated(&self, asked: &AddrSet) -> AddrSet {
        let mut ips = asked.values.clone();
        for p in self.published.iter().filter(|p| p.public.overlaps(&asked.values)) {
            if !p.server.symbols.is_empty() {
                return AddrSet::any();
            }
            ips = ips.subtract(&p.public).union(&p.server.ips);
        }
        if ips == asked.values { asked.clone() } else { ips.into() }
    }

    /// Everything that can pass from one zone to another.
    fn between(&self, from: usize, to: usize, space: &Space) -> Cube {
        Cube {
            from: ZoneSet::one(from),
            to: ZoneSet::one(to),
            src: Arc::new(self.from[from].clone().into()),
            dst: Arc::new(self.to[to].clone().into()),
            ..space.everything()
        }
    }

    /// Rules name a published server by the address others use for it. Whoever
    /// asks for the server itself means that one too.
    fn with_published(&self, mut cubes: Vec<Cube>, question: &Question, space: &Space) -> Vec<Cube> {
        if question.destination.is_empty() {
            return cubes;
        }
        let mut more = Vec::new();
        for (c, p) in cubes.iter().flat_map(|c| self.published.iter().map(move |p| (c, p))) {
            let servers = c.dst.certain();
            let public = p.seen_as(&servers).subtract(&c.dst.values);
            let mut from = ZoneSet::none();
            p.from.iter().filter_map(|z| space.zone(z)).for_each(|z| from.insert(z));
            let from = if p.from.is_empty() { c.from.clone() } else { c.from.intersect(&from) };
            let mut to = ZoneSet::none();
            c.to.iter().filter(|z| p.may_be_in(&self.from[*z])).for_each(|z| to.insert(z));
            if !public.is_empty() && !from.is_empty() && !to.is_empty() {
                more.push(Cube { from, to, dst: Arc::new(public.into()), ..c.clone() });
            }
        }
        cubes.append(&mut more);
        cubes
    }

    /// Leaves out what cannot be: of the zones a question names, only the
    /// addresses behind them count, and of the addresses it names, only the
    /// zones they are behind. What is behind none of them is looked for in all,
    /// and returned as well.
    fn settle(&self, asked: &[Cube], question: &Question, follow: bool) -> (Vec<Cube>, Vec<String>) {
        let mut nowhere = Vec::new();
        let mut side = |homes: &[IpSet], of: fn(&Cube) -> Placed, zones: &[String], named: &[String]| {
            let as_said = || asked.iter().map(|c| vec![of(c)]).collect();
            if !settles(zones, named, follow) {
                return as_said();
            }
            let found: Vec<Vec<Placed>> = asked.iter().map(|c| behind(homes, &of(c))).collect();
            if found.iter().all(Vec::is_empty) {
                nowhere.extend(named.iter().filter(|_| !asked.is_empty()).cloned());
                return as_said();
            }
            found
        };
        let from = side(&self.from, |c| (c.from.clone(), c.src.clone()), &question.from, &question.source);
        let to = side(&self.to, |c| (c.to.clone(), c.dst.clone()), &question.to, &question.destination);
        let mut out = Vec::new();
        for ((c, from), to) in asked.iter().zip(&from).zip(&to) {
            for (from, src) in from {
                for (to, dst) in to {
                    let (from, to, src, dst) = (from.clone(), to.clone(), src.clone(), dst.clone());
                    out.push(Cube { from, to, src, dst, ..c.clone() });
                }
            }
        }
        (out, nowhere)
    }

    /// Everybody who lives in a zone is anybody there, which reads better than
    /// a list of its networks.
    fn widen(&self, c: Cube, question: &Question, asked: Option<&Cube>, follow: bool) -> Cube {
        let whole = |zones: &ZoneSet, homes: &[IpSet], held: &AddrSet, asked: &AddrSet, named: bool| {
            let home = homes.get(zones.iter().next()?)?;
            let part = asked.values.intersect(home);
            if part.is_empty() || !part.is_subset(&held.values) {
                return None;
            }
            Some(held.widened(&if !named {
                home.complement()
            } else if part.cidrs().len() <= SHORT {
                return None;
            } else {
                let there = asked.values.cidrs().into_iter().map(IpSet::from).filter(|c| c.overlaps(home));
                IpSet::union_all(&there.collect::<Vec<_>>())
            }))
        };
        let Some(asked) = asked else { return c };
        let src = settles(&question.from, &question.source, follow)
            .then(|| whole(&c.from, &self.from, &c.src, &asked.src, !question.source.is_empty()));
        let dst = settles(&question.to, &question.destination, follow)
            .then(|| whole(&c.to, &self.to, &c.dst, &asked.dst, !question.destination.is_empty()));
        Cube {
            src: src.flatten().map_or_else(|| c.src.clone(), Into::into),
            dst: dst.flatten().map_or_else(|| c.dst.clone(), Into::into),
            ..c
        }
    }
}

/// Whether a side names only one of zones and addresses, so that the other
/// follows from it. The zones only do where the addresses are followed.
fn settles(zones: &[String], addresses: &[String], follow: bool) -> bool {
    if zones.is_empty() { follow && !addresses.is_empty() } else { addresses.is_empty() }
}

/// As many networks as somebody still reads one by one.
const SHORT: usize = 4;

/// Zones, and addresses that are behind each of them.
type Placed = (ZoneSet, Arc<AddrSet>);

/// The zones some addresses are behind, each with its part of them. Zones with
/// the same part stay together.
fn behind(homes: &[IpSet], (zones, asked): &Placed) -> Vec<Placed> {
    let mut out: Vec<Placed> = Vec::new();
    for z in zones.iter() {
        let Some(home) = homes.get(z) else { continue };
        let part = asked.within(home);
        if part.is_empty() {
            continue;
        }
        match out.iter_mut().find(|(_, p)| **p == part) {
            Some((set, _)) => set.insert(z),
            None => out.push((ZoneSet::one(z), Arc::new(part))),
        }
    }
    out
}

/// The zones some addresses belong to, first as sources, then as destinations:
/// those the configured routes lead to or, where they do not tell, those the
/// addresses can be behind. Nothing for addresses that can be anywhere.
pub fn zones_behind(
    view: &PolicyView<'_>,
    source: &[String],
    destination: &[String],
) -> (Vec<Name>, Vec<Name>) {
    let question =
        Question { source: source.to_vec(), destination: destination.to_vec(), ..Question::default() };
    let mut asked = view.clone();
    asked.rules = vec![PolicyRule { at: None, rule: Cow::Owned(question.as_rule()) }];
    let (space, policies) = compile(&[&asked], &Context::default());
    let homes = Homes::of(view, &space);
    let roads: Vec<(Name, IpSet, Leads)> = networks(view).into_iter().flat_map(leads).collect();
    let cubes: Vec<&Cube> = policies.iter().flat_map(|p| &p.rules).flat_map(|r| &r.cubes).collect();
    let names = |homes: &[IpSet], asked: Vec<&Arc<AddrSet>>| -> Vec<Name> {
        if let Some(found) = by_route(&roads, &asked, &space) {
            return found;
        }
        let mut all = ZoneSet::none();
        for a in asked {
            let found = behind(homes, &(space.everything().from, a.clone()));
            if found.is_empty() {
                return Vec::new();
            }
            all = found.iter().fold(all, |all, (zones, _)| all.union(zones));
        }
        if all.len() >= space.zones().len() {
            return Vec::new();
        }
        all.iter().filter_map(|z| space.zones().get(z)).filter(|n| !is_placeholder(n)).cloned().collect()
    };
    let from = cubes.iter().map(|c| &c.src).filter(|_| !source.is_empty()).collect();
    // Rules name a published server by its public address, but by its own zone.
    let inside: Vec<Arc<AddrSet>> = cubes.iter().map(|c| Arc::new(homes.translated(&c.dst))).collect();
    let to = inside.iter().filter(|_| !destination.is_empty()).collect();
    (names(&homes.from, from), names(&homes.to, to))
}

/// Zones that routes lead to, when they tell for every one of the addresses.
/// A default route tells where the internet is, but not where a private
/// address is that nothing else is known about.
fn by_route(roads: &[(Name, IpSet, Leads)], asked: &[&Arc<AddrSet>], space: &Space) -> Option<Vec<Name>> {
    let mut out = Vec::new();
    for a in asked {
        if a.values.is_any() || a.has_lists() {
            return None;
        }
        let public = a.values.subtract(unroutable());
        let mut left = a.values.clone();
        for (zone, ips, how) in roads {
            let there = match how {
                Leads::There => a.values.intersect(ips),
                Leads::ByDefault => public.intersect(ips),
                Leads::Perhaps => continue,
            };
            if !there.is_empty() && space.zone(zone).is_some() {
                left = left.subtract(&there);
                out.push(zone.clone());
            }
        }
        if !left.is_empty() {
            return None;
        }
    }
    out.sort();
    out.dedup();
    (!out.is_empty()).then_some(out)
}

/// Zones of one firewall that lead outside.
fn facing(network: &Network) -> Vec<Name> {
    let mut out: Vec<Name> = Vec::new();
    let fib = Fib::from_config(network);
    let mut leads = |egress: Egress| {
        if let Egress::Interface { name, .. } = egress {
            let interface = network.interface(&name);
            // A default route into a tunnel leads to another site of the same estate.
            let zone = interface.filter(|i| i.kind != InterfaceKind::Tunnel).and_then(|i| i.zone.clone());
            out.extend(zone);
        }
    };
    for (router, table) in &fib.tables {
        // One that waits for another to fail leads out as well.
        for route in table.iter().filter(|r| r.is_wide()) {
            leads(fib.follow(router, route, route.prefix.first()).egress);
        }
    }
    // Who speaks BGP with a public address is a provider.
    for r in network.routers.iter().filter(|r| r.bgp.enabled) {
        let peers = r.bgp.peers.iter().filter(|p| p.enabled).filter_map(|p| p.address.as_ref()?.parse().ok());
        for peer in peers.filter(|p: &IpAddr| !unroutable().contains(*p)) {
            leads(fib.resolve(&r.name.0, peer).egress);
        }
    }
    let named =
        network.zones.iter().map(|z| &z.name).filter(|n| sounds_external(n) && !between_sites(network, n));
    out.extend(named.cloned());
    out
}

/// ‘WAN’ is as often the line between two sites as the one to the internet.
fn between_sites(network: &Network, zone: &Name) -> bool {
    let mut addresses =
        network.interfaces.iter().filter(|i| i.zone.as_ref() == Some(zone)).flat_map(|i| &i.addresses);
    words(zone).any(|w| w == "wan")
        && addresses.clone().next().is_some()
        && addresses.all(|(a, _)| unroutable().contains(*a))
}

fn words(zone: &str) -> impl Iterator<Item = String> {
    let words: Vec<String> =
        zone.to_lowercase().split(|c: char| !c.is_alphanumeric()).map(str::to_owned).collect();
    words.into_iter()
}

fn sounds_external(zone: &str) -> bool {
    let z = zone.to_lowercase();
    ["untrust", "outside", "internet", "external"].iter().any(|w| z.contains(w))
        || words(zone).any(|w| matches!(w.as_str(), "wan" | "isp" | "public" | "inet" | "ext"))
}

/// Addresses nobody on the internet can send from and get an answer to.
pub(crate) fn unroutable() -> &'static IpSet {
    static SET: OnceLock<IpSet> = OnceLock::new();
    SET.get_or_init(|| {
        const LIST: &str = "0.0.0.0/8, 10.0.0.0/8, 100.64.0.0/10, 127.0.0.0/8, 169.254.0.0/16, 172.16.0.0/12, \
            192.168.0.0/16, 224.0.0.0/3, ::/8, fc00::/7, fe80::/10, ff00::/8";
        LIST.split(',').filter_map(|p| IpSet::parse(p.trim()).ok()).fold(IpSet::empty(), |a, b| a.union(&b))
    })
}

// --------------------------------------------------------------- questions ---

/// A question about traffic, in the terms of a rule. Empty lists mean any.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
#[ts(rename = "TrafficQuestion")]
pub struct Question {
    pub from: Vec<String>,
    pub to: Vec<String>,
    /// Addresses, networks, ranges or object names.
    pub source: Vec<String>,
    pub destination: Vec<String>,
    /// Sources and destinations this is not about.
    pub source_except: Vec<String>,
    pub destination_except: Vec<String>,
    pub applications: Vec<String>,
    pub services: Vec<String>,
    pub users: Vec<String>,
    /// Only addresses count that live behind the zone they come from or go to,
    /// as far as interfaces and routes tell. A forged source is not found this
    /// way. Where a side names both, it is taken as it is written, and so are
    /// the addresses a guardrail names.
    pub resident: bool,
}

/// Traffic that one rule decides.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Decided {
    /// `None` when nothing matches, which only happens without default rules.
    pub rule: Option<RuleLink>,
    pub position: Option<u32>,
    pub action: Option<Action>,
    pub inspected: bool,
    pub logged: bool,
    pub regions: Vec<Region>,
    /// Regions beyond those listed.
    pub more: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Answer {
    pub decided: Vec<Decided>,
    pub complete: bool,
    /// What the question names without a zone, while nothing here tells where
    /// it is. The answer is about every zone then.
    pub nowhere: Vec<String>,
}

/// An answer that is not yet put into words. That takes longer than to find
/// it, so it is only done for what somebody reads.
#[derive(Debug, Clone)]
pub struct Shares {
    pub list: Vec<Share>,
    pub complete: bool,
    pub nowhere: Vec<String>,
}

/// What one rule decides, see [`Decided`].
#[derive(Debug, Clone)]
pub struct Share {
    pub rule: Option<RuleLink>,
    pub position: Option<u32>,
    pub action: Option<Action>,
    pub parts: Vec<Part>,
    inspected: bool,
    logged: bool,
}

/// One kind of traffic among it, with all that a verdict depends on.
#[derive(Debug, Clone)]
pub struct Part {
    pub from: Vec<String>,
    pub to: Vec<String>,
    pub depends: Depends,
    cube: Cube,
}

impl Question {
    /// What is left out of the addresses that are named, as rules of their
    /// own: one for each side.
    fn exceptions(&self) -> Vec<SecurityRule> {
        let of = |named: &[String], except: &[String]| -> Vec<String> {
            if named.is_empty() { Vec::new() } else { except.to_vec() }
        };
        let source = Self { source: of(&self.source, &self.source_except), ..Self::default() };
        let destination =
            Self { destination: of(&self.destination, &self.destination_except), ..Self::default() };
        let sides = [(!source.source.is_empty(), source), (!destination.destination.is_empty(), destination)];
        sides.into_iter().filter(|(any, _)| *any).map(|(_, q)| q.as_rule()).collect()
    }

    /// The question as a rule, so that names resolve exactly as in policy.
    /// A rule can name addresses or leave them out, not both: exceptions from
    /// a list of addresses are missing here.
    pub fn as_rule(&self) -> SecurityRule {
        let names = |l: &[String]| -> Vec<Name> {
            if l.is_empty() { vec!["any".into()] } else { l.iter().map(|s| s.as_str().into()).collect() }
        };
        let addresses = |named: &[String], except: &[String]| {
            let negate = named.is_empty() && !except.is_empty();
            (names(if negate { except } else { named }), negate)
        };
        let (source, negate_source) = addresses(&self.source, &self.source_except);
        let (destination, negate_destination) = addresses(&self.destination, &self.destination_except);
        SecurityRule {
            meta: RuleMeta::default(),
            on: RuleMatch {
                from: names(&self.from),
                to: names(&self.to),
                source,
                negate_source,
                destination,
                negate_destination,
                users: names(&self.users),
                applications: names(&self.applications),
                services: names(&self.services),
                categories: vec!["any".into()],
                source_hip: vec!["any".into()],
                destination_hip: vec!["any".into()],
                others: Vec::new(),
            },
            action: Action::Allow,
            zones: Default::default(),
            inspection: Default::default(),
            log_start: false,
            log_end: false,
            log_forwarding: None,
            options: Vec::new(),
        }
    }
}

/// Answers a question exactly: which rule decides which part of the traffic.
/// Addresses that are named without a zone are looked for where they live.
pub fn ask(view: &PolicyView<'_>, context: &Context, question: &Question) -> Answer {
    ask_with(view, context, question, Extent::SCREEN)
}

/// The same, with as much spelled out as wanted.
pub fn ask_with(view: &PolicyView<'_>, context: &Context, question: &Question, extent: Extent) -> Answer {
    let told = |_, asked: &Asked<'_, '_>| asked.answer(true).told(asked.space(), extent);
    let one = judge_all(view, context, std::slice::from_ref(question), told).pop();
    one.unwrap_or(Answer { decided: Vec::new(), complete: true, nowhere: Vec::new() })
}

/// The same for those who only want to know which rule it is.
pub fn sift(view: &PolicyView<'_>, context: &Context, question: &Question) -> Shares {
    let one = judge_all(view, context, std::slice::from_ref(question), |_, asked| asked.answer(true)).pop();
    one.unwrap_or(Shares { list: Vec::new(), complete: true, nowhere: Vec::new() })
}

/// A question that is put to one policy, and can be answered in several ways.
#[derive(Clone)]
pub struct Asked<'a, 'e> {
    view: &'a PolicyView<'e>,
    sieve: &'a Sieve<'a>,
    homes: &'a Homes<'e>,
    question: &'a Question,
    /// The traffic it is about.
    cubes: Vec<Cube>,
    /// Answers only tell of this much of it.
    only: Option<&'a [Cube]>,
}

impl<'a, 'e> Asked<'a, 'e> {
    pub fn space(&self) -> &'a Space {
        self.sieve.space
    }

    /// The policy it is put to.
    pub fn view(&self) -> &'a PolicyView<'e> {
        self.view
    }

    /// The same question, answered for all of its traffic.
    pub fn whole(&self) -> Self {
        Self { only: None, ..self.clone() }
    }

    /// Which rule decides which part of it. Addresses that are named without a
    /// zone count wherever a rule lets them in or, with `follow`, only where
    /// they live.
    pub fn answer(&self, follow: bool) -> Shares {
        self.decided(follow, |_| true)
    }

    /// The same for the rules that allow any of it. That is much quicker: what
    /// nobody lets in is left to the last rule in thousands of pieces.
    pub fn allowed(&self, follow: bool) -> Shares {
        let rules = &self.sieve.policy.rules;
        self.decided(follow, |rule| rule.is_some_and(|i| rules[i].effect.action.is_allow()))
    }

    /// Whether some of the first traffic is not among the second. If that takes
    /// too long to find out, some of it is.
    pub fn has_more(&self, now: &[Share], before: &[Share]) -> bool {
        fn cubes(list: &[Share]) -> impl Iterator<Item = &Cube> {
            list.iter().flat_map(|s| &s.parts).map(|p| &p.cube)
        }
        let Some(first) = self.sieve.policy.rules.first() else { return false };
        let like = CompiledRule { cubes: Vec::new(), ..first.clone() };
        let rule = |c: &Cube| CompiledRule { cubes: vec![c.clone()], ..like.clone() };
        let known = Policy { rules: cubes(before).map(rule).collect() };
        let (outlines, all) = (Outline::all(&known), (0..known.rules.len()).collect::<Vec<usize>>());
        let is_new = |c: &Cube| is_reached(&known, self.space(), &outlines, c, &all) != Some(false);
        cubes(now).collect::<Vec<_>>().into_par_iter().any(is_new)
    }

    /// Whether all of it stays within one zone.
    pub fn is_local(&self, follow: bool) -> bool {
        self.settled(follow).0.iter().all(|c| c.from == c.to && c.from.iter().nth(1).is_none())
    }

    /// The zones it stays in, if none of it comes through here because both ends
    /// are behind the same router.
    pub fn passes_by(&self, follow: bool) -> Vec<String> {
        let (settled, space) = (self.settled(follow).0, self.space());
        let all = settled.iter().all(|c| self.homes.passes_by(c, space));
        if all { settled.iter().flat_map(|c| zones(&c.from, space)).collect() } else { Vec::new() }
    }

    /// The traffic where it can be, and the addresses that are nowhere here.
    fn settled(&self, follow: bool) -> (Vec<Cube>, Vec<String>) {
        if !self.question.resident {
            return (self.cubes.clone(), Vec::new());
        }
        self.homes.settle(&self.cubes, self.question, follow)
    }

    fn decided(&self, follow: bool, wanted: impl Fn(Option<usize>) -> bool + Sync) -> Shares {
        let Self { view, sieve, homes, question: q, cubes, only } = self;
        let (mut settled, nowhere) = self.settled(follow);
        if let Some(only) = only {
            settled = common(&settled, only, sieve.space);
        }
        let mut found = sieve.decide(&settled, wanted, LIMIT);
        if q.resident {
            let widen =
                |d: Decision| Decision { region: homes.widen(d.region, q, cubes.first(), follow), ..d };
            found.list = found.list.into_par_iter().map(widen).collect();
        }
        Shares { nowhere, ..by_rule(view, sieve.policy, sieve.space, cubes, found, Some(homes)) }
    }
}

/// Policies of one place, and the traffic of questions about them, in one space.
fn read(
    view: &PolicyView<'_>,
    variants: &[PolicyView<'_>],
    context: &Context,
    questions: &[Question],
) -> (Space, Vec<Policy>, Vec<Vec<Cube>>) {
    // Each question, followed by what it leaves out.
    let rules: Vec<Vec<SecurityRule>> =
        questions.iter().map(|q| std::iter::once(q.as_rule()).chain(q.exceptions()).collect()).collect();
    let counts: Vec<usize> = rules.iter().map(Vec::len).collect();
    let mut first = view.clone();
    let made = rules.into_iter().flatten().map(|r| PolicyRule { at: None, rule: Cow::Owned(r) });
    first.rules.extend(made);
    let views: Vec<&PolicyView<'_>> = std::iter::once(&first).chain(variants).collect();
    let (space, mut policies) = compile(&views, context);
    let mut regions = policies[0].rules.split_off(view.len()).into_iter();
    let asked = counts.into_iter().map(|n| {
        let mut cubes = regions.next().map(|r| r.cubes).unwrap_or_default();
        for except in regions.by_ref().take(n - 1).flat_map(|r| r.cubes) {
            cubes = subtract_all(&cubes, &except, &space);
        }
        cubes
    });
    let asked = asked.collect();
    (space, policies, asked)
}

/// Holds many statements against one policy, which is read only once for them,
/// and returns what `judge` makes of each.
pub fn judge_all<T: Send>(
    view: &PolicyView<'_>,
    context: &Context,
    questions: &[Question],
    judge: impl Fn(usize, &Asked<'_, '_>) -> T + Sync,
) -> Vec<T> {
    if questions.is_empty() {
        return Vec::new();
    }
    let (space, policies, asked) = read(view, &[], context, questions);
    let (homes, sieve) = (Homes::of(view, &space), Sieve::new(&policies[0], &space));
    let one = |(i, (cubes, question)): (usize, (Vec<Cube>, &Question))| {
        let cubes = homes.with_published(cubes, question, &space);
        judge(i, &Asked { view, sieve: &sieve, homes: &homes, question, cubes, only: None })
    };
    asked.into_par_iter().zip(questions).enumerate().map(one).collect()
}

/// A question before and after a change to the rules. Both only tell of the
/// traffic that the change touches.
pub type Beside<'a, 'e> = [Asked<'a, 'e>; 2];

/// Holds many statements against a policy and against variants of it, in which
/// a few rules are others. `judge` gets one statement with what becomes of it in
/// each variant, or nothing where that has none of its traffic: whatever is true
/// of it stays true there.
pub fn judge_variants<'e, T: Send>(
    view: &PolicyView<'e>,
    variants: &[PolicyView<'e>],
    context: &Context,
    questions: &[Question],
    judge: impl Fn(usize, &[Option<Beside<'_, 'e>>]) -> T + Sync,
) -> Vec<T> {
    if questions.is_empty() || variants.is_empty() {
        return (0..questions.len()).map(|i| judge(i, &[])).collect();
    }
    let (space, policies, asked) = read(view, variants, context, questions);
    let views: Vec<&PolicyView<'e>> = std::iter::once(view).chain(variants).collect();
    let differs = |n: usize| changed([view, views[n]], [&policies[0], &policies[n]], &space);
    let differs: Vec<Vec<Cube>> = (1..views.len()).into_par_iter().map(differs).collect();
    let homes: Vec<Homes<'e>> = views.par_iter().map(|v| Homes::of(v, &space)).collect();
    let sieves: Vec<Sieve<'_>> = policies.par_iter().map(|p| Sieve::new(p, &space)).collect();
    let one = |(i, (named, question)): (usize, (Vec<Cube>, &Question))| {
        let cubes = |n: usize| homes[n].with_published(named.clone(), question, &space);
        let all = cubes(0);
        let beside = |n: usize| {
            let only = &differs[n];
            let of = |n: usize, cubes: Vec<Cube>| {
                let (view, sieve, homes) = (views[n], &sieves[n], &homes[n]);
                Asked { view, sieve, homes, question, cubes, only: Some(only) }
            };
            let touches = only.iter().any(|b| all.iter().any(|c| c.overlaps(b, &space)));
            touches.then(|| [of(0, all.clone()), of(n + 1, cubes(n + 1))])
        };
        judge(i, &(0..variants.len()).into_par_iter().map(beside).collect::<Vec<_>>())
    };
    asked.into_par_iter().zip(questions).enumerate().map(one).collect()
}

/// The traffic that two policies of one place may treat differently: whatever
/// those rules match that are not in both of them, or not in the same order.
fn changed(views: [&PolicyView<'_>; 2], policies: [&Policy; 2], space: &Space) -> Vec<Cube> {
    let [old, new] = views.map(|v| &v.rules);
    let same = |(a, b): &(&PolicyRule<'_>, &PolicyRule<'_>)| {
        a.at == b.at && a.origin().is_some_and(|o| b.origin() == Some(o))
    };
    let first = old.iter().zip(new).take_while(same).count();
    let last = old[first..].iter().rev().zip(new[first..].iter().rev()).take_while(same).count();
    let [old, new] = policies.map(|p| &p.rules[first..p.rules.len() - last]);
    let without = |a: &CompiledRule, b: &CompiledRule| {
        b.cubes.iter().fold(a.cubes.clone(), |left, c| subtract_all(&left, c, space))
    };
    match (old, new) {
        // What it matches either way is up to it as before.
        ([a], [b]) if a.effect == b.effect => [without(a, b), without(b, a)].concat(),
        _ => old.iter().chain(new).flat_map(|r| r.cubes.iter().cloned()).collect(),
    }
}

/// Splits regions by the rule that decides them.
pub fn shares(view: &PolicyView<'_>, policy: &Policy, space: &Space, regions: &[Cube]) -> Shares {
    let found = decide(policy, space, regions, |_| true, LIMIT);
    by_rule(view, policy, space, regions, found, None)
}

fn by_rule(
    view: &PolicyView<'_>,
    policy: &Policy,
    space: &Space,
    asked: &[Cube],
    found: Decisions,
    homes: Option<&Homes<'_>>,
) -> Shares {
    let mut by_rule: Vec<(Option<usize>, Vec<Cube>)> = Vec::new();
    let mut at: FxHashMap<Option<usize>, usize> = FxHashMap::default();
    for d in found.list {
        let i = *at.entry(d.rule).or_insert_with(|| {
            by_rule.push((d.rule, Vec::new()));
            by_rule.len() - 1
        });
        by_rule[i].1.push(d.region);
    }
    by_rule.sort_by_key(|(rule, _)| rule.unwrap_or(usize::MAX));
    let list = by_rule.into_par_iter().map(|(rule, cubes)| {
        let parts = coalesce(cubes).into_par_iter().with_min_len(256).map(|cube| {
            let passes_by = homes.is_some_and(|h| h.passes_by(&cube, space));
            let depends = Depends { passes_by, ..Depends::of(&cube, asked, space) };
            Part { from: zones(&cube.from, space), to: zones(&cube.to, space), depends, cube }
        });
        let mut parts: Vec<Part> = parts.collect();
        // What says the most to a reader comes first.
        parts.sort_by_cached_key(|Part { depends: d, cube: c, .. }| {
            let unnamed =
                [&c.from, &c.to].into_iter().any(|z| z.iter().all(|z| is_placeholder(&space.zones()[z])));
            (d.passes_by, d.unsure, unnamed, !d.only_in.is_empty())
        });
        let effect = rule.map(|i| &policy.rules[i].effect);
        Share {
            rule: rule.and_then(|i| link(view, i)),
            position: rule.map(|i| i as u32),
            action: effect.map(|e| e.action),
            parts,
            inspected: effect.is_some_and(|e| !e.inspection.is_empty()),
            logged: effect.is_some_and(|e| e.log_end || e.log_start),
        }
    });
    Shares { list: list.collect(), complete: found.complete, nowhere: Vec::new() }
}

impl Shares {
    pub fn told(&self, space: &Space, extent: Extent) -> Answer {
        Answer {
            decided: Share::told(&self.list, space, extent),
            complete: self.complete,
            nowhere: self.nowhere.clone(),
        }
    }
}

impl Share {
    /// Puts them into words, as far as the extent says, and counts the rest.
    pub fn told(list: &[Self], space: &Space, extent: Extent) -> Vec<Decided> {
        let shown = extent.each(list.len());
        let one = |s: &Self| Decided {
            rule: s.rule.clone(),
            position: s.position,
            action: s.action,
            inspected: s.inspected,
            logged: s.logged,
            more: s.parts.len().saturating_sub(shown) as u32,
            regions: s.parts.iter().take(shown).map(|p| p.told(space, extent.names)).collect(),
        };
        list.par_iter().map(one).collect()
    }

    /// Whether the rule decides only about what is in some list or group that
    /// the question does not name.
    pub fn by_list_only(&self) -> bool {
        self.parts.iter().all(|p| !p.depends.only_in.is_empty())
    }

    /// Whether it depends on such lists that the rule decides anything here.
    pub fn is_unsure(&self) -> bool {
        self.parts.iter().all(|p| p.depends.unsure)
    }
}

impl Part {
    fn told(&self, space: &Space, names: usize) -> Region {
        let d = self.depends.clone();
        Region {
            only_in: d.only_in,
            not_in: d.not_in,
            if_selected: d.if_selected,
            unless_selected: d.unless_selected,
            unsure: d.unsure,
            passes_by: d.passes_by,
            ..Region::of(&self.cube, space, names)
        }
    }
}

/// What only the firewall knows about some traffic. The fields are explained
/// at [`Region`].
#[derive(Debug, Clone, Default)]
pub struct Depends {
    pub only_in: Vec<String>,
    pub not_in: Vec<String>,
    pub if_selected: Vec<String>,
    pub unless_selected: Vec<String>,
    pub unsure: bool,
    pub passes_by: bool,
}

impl Depends {
    fn of(c: &Cube, asked: &[Cube], space: &Space) -> Self {
        let mut out = Self::default();
        for side in [|c: &Cube| c.src.clone(), |c: &Cube| c.dst.clone()] {
            let (own, asked): (_, Vec<Arc<AddrSet>>) = (side(c), asked.iter().map(side).collect());
            // Without an address to look for, some member of a list always does.
            let open = asked.iter().any(|q| !q.has_lists() && q.values.is_whole_family());
            let asked: Vec<&AddrSet> = asked.iter().map(|q| &**q).collect();
            out.add(&own, &asked, open, space);
        }
        // A question that names no user is about everybody, so about every group.
        let users: Vec<&UserSet> = asked.iter().map(|q| &q.users).collect();
        if users.iter().any(|q| q.needed().iter().any(|e| !e.lists.is_empty())) {
            out.add(&c.users, &users, false, space);
        }
        // Of all applications there are, a filter always selects some.
        if asked.iter().all(|q| q.apps.listed().is_some()) {
            let filter = |a: &Atom| match space.key(*a) {
                Some(Key::Condition(Condition::Filter(n))) => Some(n.to_string()),
                _ => None,
            };
            for need in c.when.needed() {
                // One of several conditions may be fulfilled without a filter.
                let filters: Option<Vec<String>> = need.lists.iter().map(filter).collect();
                out.if_selected.extend(filters.into_iter().flatten());
            }
            out.unless_selected = c.when.refused().iter().filter_map(filter).collect();
            out.unsure |= !out.if_selected.is_empty();
        }
        out
    }

    fn add<S: Values>(&mut self, own: &Listed<S>, asked: &[&Listed<S>], open: bool, space: &Space) {
        let named = |a: &Atom| asked.iter().any(|q| q.needed().iter().any(|e| e.lists.contains(a)));
        let needs = own.needed().iter().filter(|e| !e.lists.iter().any(named));
        let needs: Vec<Atom> = needs.flat_map(|e| e.lists.iter().copied()).collect();
        self.unsure |= !open && !needs.is_empty();
        self.only_in.extend(needs.iter().map(|a| atom(*a, space)));
        if !open {
            self.not_in.extend(own.refused().iter().map(|a| atom(*a, space)));
        }
    }
}

pub(crate) fn link(view: &PolicyView<'_>, i: usize) -> Option<RuleLink> {
    let r = view.rules.get(i)?;
    Some(RuleLink { policy: PolicyKind::Security, at: r.at?, name: r.name().to_string() })
}

// ------------------------------------------------------------------ matrix ---

/// How much traffic a pair of zones may exchange.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Openness {
    Closed,
    /// Every allowed flow is limited in address and in application or port.
    Narrow,
    /// Some flow has no limit on address, or none on application and port.
    /// Networks that no host of these zones is in are no limit, and neither is
    /// it to leave out a few hosts.
    Broad,
    /// Something is allowed without any limit.
    Open,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ZonePair {
    pub from: String,
    pub to: String,
    pub openness: Openness,
    /// Rules that allow something between them, by position.
    pub rules: Vec<u32>,
    /// Something is allowed without inspection.
    pub uninspected: bool,
    pub complete: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ZoneMatrix {
    pub zones: Vec<String>,
    pub external: Vec<String>,
    /// Row by row: every source zone against every destination zone.
    pub pairs: Vec<ZonePair>,
}

pub fn zone_matrix(view: &PolicyView<'_>, policy: &Policy, space: &Space) -> ZoneMatrix {
    let homes = Homes::of(view, space);
    let zones: Vec<usize> = (0..space.zones().len()).filter(|z| homes.real[*z]).collect();
    let sieve = Sieve::new(policy, space);
    let pair = |from: usize, to: usize| {
        let region = homes.between(from, to, space);
        let near = sieve.near(&sieve.all(), std::slice::from_ref(&region));
        let mut out = ZonePair {
            from: space.zones()[from].to_string(),
            to: space.zones()[to].to_string(),
            openness: Openness::Closed,
            rules: Vec::new(),
            uninspected: false,
            complete: true,
        };
        for (n, i) in near.iter().enumerate() {
            let rule = &policy.rules[*i];
            if !rule.effect.action.is_allow() {
                continue;
            }
            let mut counted = false;
            for c in &rule.cubes {
                // What the rule itself says, not what earlier rules left of it.
                let width = openness(c, &region);
                if counted && width <= out.openness {
                    continue;
                }
                let Some(part) = c.intersect(&region, space) else { continue };
                // One session that gets there is enough.
                match is_reached(policy, space, &sieve.outlines, &part, &near[..n]) {
                    Some(true) => {
                        counted = true;
                        out.openness = out.openness.max(width);
                    }
                    Some(false) => {}
                    None => out.complete = false,
                }
            }
            if counted {
                out.rules.push(*i as u32);
                out.uninspected |= rule.effect.inspection.is_empty();
            }
        }
        out
    };
    let pairs =
        zones.par_iter().flat_map_iter(|f| zones.iter().map(move |t| (*f, *t))).map(|(f, t)| pair(f, t));
    ZoneMatrix {
        zones: zones.iter().map(|z| space.zones()[*z].to_string()).collect(),
        external: Outside::of(view).zones.iter().map(|z| z.to_string()).collect(),
        pairs: pairs.collect(),
    }
}

/// How wide a rule is for the traffic there can be.
fn openness(c: &Cube, all: &Cube) -> Openness {
    let wide =
        |all: &AddrSet, own: &AddrSet| own.needed().is_empty() && own.values.share_of(&all.values) > 0.9;
    let addresses = wide(&all.src, &c.src) && wide(&all.dst, &c.dst);
    let content = c.apps.is_any() && c.ports.is_any();
    match (addresses, content) {
        (true, true) => Openness::Open,
        (false, false) => Openness::Narrow,
        _ => Openness::Broad,
    }
}

// ---------------------------------------------------------------- exposure ---

/// Something reachable from outside: all that one rule lets through to it.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Exposed {
    pub rule: Option<RuleLink>,
    /// The NAT rule that publishes it, when it is translated.
    pub nat: Option<RuleLink>,
    /// The traffic, with addresses as seen from outside.
    pub regions: Vec<Region>,
    /// Where translated traffic ends up.
    pub server: Vec<String>,
    pub server_port: Option<u16>,
    /// What answers there, when it is the firewall itself.
    pub service: Option<String>,
    /// Which firewalls do, in a configuration for several.
    pub firewalls: Vec<String>,
    /// Whoever gets in there can change the firewall.
    pub management: bool,
    /// Whether anybody may send it, or only those with certain addresses.
    pub anyone: bool,
    pub inspected: bool,
    pub logged: bool,
}

impl Exposed {
    /// Adds this to a list, as more of what is there already if it can be.
    fn join(self, list: &mut Vec<Self>) {
        let same = |x: &&mut Self| {
            (&x.rule, &x.nat, &x.server, x.server_port)
                == (&self.rule, &self.nat, &self.server, self.server_port)
                && x.service == self.service
                && x.anyone == self.anyone
        };
        match list.iter_mut().find(same) {
            Some(x) => {
                x.regions.extend(self.regions);
                add_new(&mut x.firewalls, &self.firewalls);
            }
            None => list.push(self),
        }
    }
}

fn add_new(list: &mut Vec<String>, more: &[String]) {
    for m in more {
        if !list.contains(m) {
            list.push(m.clone());
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Exposure {
    /// All zones there are, to say which of them lead outside.
    pub zones: Vec<String>,
    /// Those that do. Without any, nothing can be said.
    pub external: Vec<String>,
    pub exposed: Vec<Exposed>,
    pub complete: bool,
}

/// Everything that can be reached from outside, and what it leads to.
pub fn exposure(view: &PolicyView<'_>, policy: &Policy, space: &Space, extent: Extent) -> Exposure {
    let there = Outside::of(view);
    let outside = there.set(space);
    let names = there.zones.iter().map(|z| z.to_string()).collect();
    let zones = space.zones().iter().filter(|z| !is_placeholder(z)).map(|z| z.to_string()).collect();
    let inside = space.all_zones().subtract(&outside);
    if outside.is_empty() {
        return Exposure { zones, external: names, exposed: Vec::new(), complete: false };
    }
    let sides = there.sides(space);
    let anybody = IpSet::any();
    // Addresses nobody on the internet has would only make it harder to read.
    let readable = |c: Cube| {
        let side = sides.iter().find(|(zones, who)| c.from.is_subset(zones) && !who.is_any());
        match side {
            Some((_, who)) if Crowd::of(&c.src, who).is_open() => {
                let unheard = unroutable().clone().alike(&c.src.values);
                Cube { src: c.src.widened(&unheard).into(), ..c }
            }
            _ => c,
        }
    };
    let sieve = Sieve::new(policy, space);
    // Allowed traffic by the rule that allows it, and whether that is all of it.
    let allowed = |questions: &[Cube]| -> (Vec<(usize, Vec<Cube>)>, bool) {
        let allows = |rule: Option<usize>| rule.is_some_and(|i| policy.rules[i].effect.action.is_allow());
        let found = sieve.decide(questions, allows, LIMIT);
        let mut by_rule: FxHashMap<usize, Vec<Cube>> = FxHashMap::default();
        for d in found.list {
            by_rule.entry(d.rule.unwrap_or_default()).or_default().push(d.region);
        }
        let of = |cubes: Vec<Cube>| coalesce(coalesce(cubes).into_iter().map(readable).collect());
        let mut rules: Vec<_> = by_rule.into_par_iter().map(|(i, cubes)| (i, of(cubes))).collect();
        rules.sort_by_key(|(i, _)| *i);
        (rules, found.complete)
    };
    let questions = sides.iter().map(|(from, who)| {
        let src = Arc::new(who.clone().into());
        Cube { from: from.clone(), to: inside.clone(), src, ..space.everything() }
    });
    let (rules, mut complete) = allowed(&questions.collect::<Vec<_>>());
    let nat = published(view);
    let entry = |i: usize, cube: &Cube| {
        let effect = &policy.rules[i].effect;
        Exposed {
            rule: link(view, i),
            nat: None,
            regions: vec![Region::of(cube, space, extent.names)],
            server: Vec::new(),
            server_port: None,
            service: None,
            firewalls: Vec::new(),
            management: false,
            anyone: Crowd::of(&cube.src, &anybody).is_open(),
            inspected: !effect.inspection.is_empty(),
            logged: effect.log_end || effect.log_start,
        }
    };
    let mut exposed = Vec::new();
    for (i, cubes) in rules {
        for c in cubes {
            let mut rest = AddrSet::clone(&c.dst);
            for p in &nat {
                let hit = rest.within(&p.public);
                if hit.is_empty() {
                    continue;
                }
                rest = rest.without(&p.public);
                let part = entry(i, &Cube { dst: hit.into(), ..c.clone() });
                let mut server = p.server.ips.describe(extent.names);
                server.extend(p.server.symbols.iter().map(|s| s.to_string()));
                Exposed { nat: Some(p.nat.clone()), server, server_port: p.port, ..part }.join(&mut exposed);
            }
            if !rest.is_empty() {
                entry(i, &Cube { dst: rest.into(), ..c.clone() }).join(&mut exposed);
            }
        }
    }
    for (o, firewalls) in offered(view, &there) {
        let Some(zone) = space.zone(&o.zone) else { continue };
        let (dst, ports) = (Arc::new(o.addresses.into()), Arc::new(Ports::of(o.ports)));
        let questions = sides.iter().map(|(from, who)| {
            let listens = if o.permitted.is_empty() { who.clone() } else { who.intersect(&o.permitted) };
            Cube {
                from: from.clone(),
                to: ZoneSet::one(zone),
                src: Arc::new(listens.into()),
                dst: Arc::clone(&dst),
                ports: Arc::clone(&ports),
                ..space.everything()
            }
        });
        let (rules, all) = allowed(&questions.collect::<Vec<_>>());
        complete &= all;
        for (i, cubes) in rules {
            for c in &cubes {
                let (service, firewalls) = (Some(o.name.to_owned()), firewalls.clone());
                Exposed { service, firewalls, management: o.management, ..entry(i, c) }.join(&mut exposed);
            }
        }
    }
    Exposure { zones, external: names, exposed, complete }
}

/// What the firewalls themselves answer on their outside, once for a pair, and
/// which of them do. Where there is only one, it needs no name.
fn offered(view: &PolicyView<'_>, there: &Outside) -> Vec<(Offer, Vec<String>)> {
    let mut out: Vec<(Offer, Vec<String>)> = Vec::new();
    for network in networks(view) {
        let names = if view.network.is_some() { Vec::new() } else { firewalls_with(view, network) };
        for o in offers(network).into_iter().filter(|o| there.zones.contains(&o.zone)) {
            let same = |x: &&mut (Offer, _)| Offer { addresses: o.addresses.clone(), ..x.0.clone() } == o;
            match out.iter_mut().find(same) {
                Some((known, of)) => {
                    known.addresses = known.addresses.union(&o.addresses);
                    add_new(of, &names);
                }
                None => out.push((o, names.clone())),
            }
        }
    }
    out
}

/// The firewalls of a device group that have this network.
fn firewalls_with(view: &PolicyView<'_>, network: &Network) -> Vec<String> {
    let e = view.estate;
    let has = |d: &Device| {
        let mut here = d.bindings.iter().filter(|(_, s)| e.lineage(*s).contains(&view.scope));
        here.any(|(vsys, _)| d.network_of(vsys).is_some_and(|n| std::ptr::eq(e.network(n), network)))
    };
    e.devices.iter().filter(|d| has(d)).map(|d| d.label().to_string()).collect()
}

/// What a compromised host could reach through this firewall.
pub fn reachable_from(
    view: &PolicyView<'_>,
    policy: &Policy,
    space: &Space,
    host: IpAddr,
    zone: Option<&str>,
    extent: Extent,
) -> Answer {
    let back = |network: &Network| {
        let back = Fib::from_config(network).towards(host, None, |_| true)?.found;
        let Egress::Interface { name, .. } = back.egress else { return None };
        network.interface(&name)?.zone.clone()
    };
    let zones: Vec<Name> = match (zone, view.network) {
        (Some(z), _) => vec![z.into()],
        (None, Some(network)) => back(network).into_iter().collect(),
        (None, None) => zones_behind(view, &[host.to_string()], &[]).0,
    };
    let mut from = ZoneSet::none();
    zones.iter().filter_map(|z| space.zone(z)).for_each(|z| from.insert(z));
    let mut nowhere = Vec::new();
    if from.is_empty() {
        from = space.all_zones();
        nowhere.push(host.to_string());
    }
    let src = Arc::new(IpSet::host(host).into());
    let question = [Cube { from, src, ..space.everything() }];
    let mut found = shares(view, policy, space, &question);
    found.list.retain(|s| s.action.is_some_and(Action::is_allow));
    Answer { nowhere, ..found.told(space, extent) }
}
