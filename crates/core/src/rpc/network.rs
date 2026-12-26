//! Networks: how firewalls hang together, routing in depth, who is where, and
//! the plan of addresses.

use super::{FileIn, Nothing};
use crate::app::Call;
use crate::fault::{Fault, Result};
use crate::links::split;
use crate::models::On;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::net::IpAddr;
use ts_rs::TS;
use vertex_estate::{AddressValue, EstateKind, InterfaceKind, Network, NextHop};
use vertex_net::{Cidr, IpSet};
use vertex_panos::read::{BgpRoute, BgpTable, OspfLsa, RemoteUser, UserMapping};

// -------------------------------------------------------------------- live ---

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BgpRequest {
    pub source: String,
    pub table: BgpTable,
}

pub async fn bgp_routes(call: &Call, q: BgpRequest) -> Result<Vec<BgpRoute>> {
    call.ask(&q.source, async |c| c.bgp_routes(q.table).await).await
}

pub async fn ospf_database(call: &Call, source: String) -> Result<Vec<OspfLsa>> {
    call.ask(&source, async |c| c.ospf_database().await).await
}

pub async fn user_mappings(call: &Call, source: String) -> Result<Vec<UserMapping>> {
    call.ask(&source, async |c| c.user_mappings().await).await
}

pub async fn remote_users(call: &Call, source: String) -> Result<Vec<RemoteUser>> {
    call.ask(&source, async |c| c.remote_users().await).await
}

/// Whether rules that name users can work at all.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct UserRules {
    /// Rules that name users or groups, with their matches if counted.
    pub rules: Vec<UserRule>,
    pub counted: bool,
    /// Firewalls that were not counted, where rules may match nonetheless.
    pub uncounted: Vec<String>,
    pub mapped: u32,
    /// Zones where users are not looked up although rules expect them there.
    pub blind_zones: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct UserRule {
    pub rule: vertex_engine::RuleLink,
    pub users: Vec<String>,
    pub from: Vec<String>,
    pub hits: Option<f64>,
    pub disabled: bool,
}

/// Are user-based rules really matching?
pub async fn user_rules(call: &Call, on: On) -> Result<UserRules> {
    let app = call.app.clone();
    let source = on.source.clone();
    let (rules, blind_zones, hits, device) = call
        .look(&on, move |l| {
            let hits = l.hits(&app, &source)?;
            let mut rules = Vec::new();
            let mut zones: Vec<String> = Vec::new();
            for (i, r) in l.view.rules.iter().enumerate() {
                let on = &r.rule.on;
                let general = |n: &str| matches!(n, "any" | "unknown" | "pre-logon");
                let Some(link) = l.link(i).filter(|_| on.users.iter().any(|u| !general(u))) else { continue };
                if !r.rule.meta.disabled {
                    zones.extend(on.from.iter().map(ToString::to_string));
                }
                rules.push(UserRule {
                    rule: link,
                    users: super::names(&on.users),
                    from: super::names(&on.from),
                    hits: hits.as_ref().and_then(|h| h.count[i]).map(|n| n as f64),
                    disabled: r.rule.meta.disabled,
                });
            }
            let all = zones.iter().any(|z| z == "any");
            let blind = l.view.zones().filter(|z| !z.user_id && zones.contains(&z.name.to_string()));
            let blind = if all { Vec::new() } else { blind.map(|z| z.name.to_string()).collect() };
            let devices = l.devices(&source);
            Ok((rules, blind, hits, devices.first().map(|d| d.0.clone())))
        })
        .await?;
    // A file has nobody to ask, which leaves the rules themselves.
    let mapped = match device {
        Some(d) if call.client(&d).is_ok() => {
            call.ask(&d, async |c| c.user_mappings().await).await.map_or(0, |m| m.len() as u32)
        }
        _ => 0,
    };
    let (counted, uncounted) = (hits.is_some(), hits.map(|h| h.missing).unwrap_or_default());
    Ok(UserRules { rules, counted, uncounted, mapped, blind_zones })
}

// ---------------------------------------------------------------- topology ---

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum NodeKind {
    Firewall,
    Network,
    /// Something on the other end that is not managed here.
    Outside,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TopologyNode {
    pub id: String,
    pub kind: NodeKind,
    pub name: String,
    pub detail: String,
    /// The firewalls behind it, as sources. Two for a pair.
    pub sources: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum LinkKind {
    Interface,
    Tunnel,
    Bgp,
    /// Where everything without a better route goes.
    Default,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TopologyLink {
    pub from: String,
    pub to: String,
    pub kind: LinkKind,
    pub label: String,
    pub interface: Option<String>,
    pub zone: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Topology {
    pub nodes: Vec<TopologyNode>,
    pub links: Vec<TopologyLink>,
}

/// A firewall or a pair, with its network.
struct Site<'e> {
    id: String,
    name: String,
    sources: Vec<String>,
    network: &'e Network,
}

/// Firewalls with the same addresses are two halves of one.
fn sites<'e>(models: &'e [(String, std::sync::Arc<crate::models::Model>)]) -> Vec<Site<'e>> {
    let mut out: Vec<(Site<'e>, Vec<IpAddr>)> = Vec::new();
    for (source, m) in models {
        let e = &m.estate;
        for d in &e.devices {
            let Some(network) = d.network.map(|n| e.network(n)) else { continue };
            let own = network.interfaces.iter().filter(|i| i.kind != InterfaceKind::Loopback);
            let mut addresses: Vec<IpAddr> = own.flat_map(|i| i.addresses.iter().map(|a| a.0)).collect();
            addresses.sort_unstable();
            let id = match e.kind {
                EstateKind::Panorama => format!("{}/{}", split(source).0, d.serial),
                EstateKind::Firewall => source.clone(),
            };
            let name = d.label().to_string();
            match out.iter_mut().find(|(_, a)| !addresses.is_empty() && *a == addresses) {
                Some((s, _)) if s.sources.contains(&id) => {}
                Some((s, _)) => {
                    s.name = format!("{} / {name}", s.name);
                    s.sources.push(id);
                }
                None => out.push((Site { id: id.clone(), name, sources: vec![id], network }, addresses)),
            }
        }
    }
    out.into_iter().map(|s| s.0).collect()
}

fn draw(sites: &[Site<'_>]) -> Topology {
    let mut t = Topology::default();
    let mut owner: FxHashMap<IpAddr, &str> = FxHashMap::default();
    for s in sites {
        for i in &s.network.interfaces {
            for (ip, _) in &i.addresses {
                owner.entry(*ip).or_insert(&s.id);
            }
        }
    }
    let mut seen: BTreeMap<String, TopologyNode> = BTreeMap::new();
    let mut outside = |name: String, detail: String| {
        let id = format!("outside:{name}");
        let node =
            TopologyNode { id: id.clone(), kind: NodeKind::Outside, name, detail, sources: Vec::new() };
        seen.entry(id.clone()).or_insert(node);
        id
    };
    let mut networks: BTreeMap<String, TopologyNode> = BTreeMap::new();
    let mut tunnels: Vec<(String, String)> = Vec::new();
    for s in sites {
        let n = s.network;
        let zones: Vec<&str> = n.zones.iter().map(|z| &*z.name).collect();
        t.nodes.push(TopologyNode {
            id: s.id.clone(),
            kind: NodeKind::Firewall,
            name: s.name.clone(),
            detail: zones.join(", "),
            sources: s.sources.clone(),
        });
        for i in &n.interfaces {
            for (_, net) in &i.addresses {
                // A single address leads nowhere else.
                if net.is_host() || i.kind == InterfaceKind::Tunnel {
                    continue;
                }
                let id = format!("network:{net}");
                networks.entry(id.clone()).or_insert_with(|| TopologyNode {
                    id: id.clone(),
                    kind: NodeKind::Network,
                    name: net.to_string(),
                    detail: i.zone.as_ref().map(ToString::to_string).unwrap_or_default(),
                    sources: Vec::new(),
                });
                t.links.push(TopologyLink {
                    from: s.id.clone(),
                    to: id,
                    kind: LinkKind::Interface,
                    label: i.name.to_string(),
                    interface: Some(i.name.to_string()),
                    zone: i.zone.as_ref().map(ToString::to_string),
                });
            }
        }
        for v in &n.ipsec_tunnels {
            let gateway = v.gateway.as_ref().and_then(|g| n.ike_gateways.iter().find(|x| x.name == *g));
            let Some(peer) = gateway.and_then(|g| g.peer.as_ref()) else { continue };
            let to = match peer.parse::<IpAddr>().ok().and_then(|ip| owner.get(&ip)) {
                Some(other) => (*other).to_owned(),
                None => outside(peer.to_string(), "VPN peer".into()),
            };
            // Both ends describe the same tunnel.
            let mut ends = (s.id.clone(), to.clone());
            if ends.0 > ends.1 {
                ends = (ends.1, ends.0);
            }
            if to == s.id || tunnels.contains(&ends) {
                continue;
            }
            tunnels.push(ends);
            t.links.push(TopologyLink {
                from: s.id.clone(),
                to,
                kind: LinkKind::Tunnel,
                label: v.name.to_string(),
                interface: v.interface.as_ref().map(ToString::to_string),
                zone: v
                    .interface
                    .as_ref()
                    .and_then(|i| n.interface(i)?.zone.as_ref())
                    .map(ToString::to_string),
            });
        }
        for r in &n.routers {
            for p in r.bgp.peers.iter().filter(|p| r.bgp.enabled && p.enabled) {
                let Some(address) = &p.address else { continue };
                let ip = address.split('/').next().and_then(|a| a.parse::<IpAddr>().ok());
                let known = ip.and_then(|ip| owner.get(&ip)).map(|o| (*o).to_owned());
                let remote = p.remote_as.as_ref().map(|a| format!("AS {a}")).unwrap_or_default();
                let to = known.unwrap_or_else(|| outside(address.to_string(), remote.clone()));
                let twice = t.links.iter().any(|l| l.kind == LinkKind::Bgp && l.from == to && l.to == s.id);
                if to != s.id && !twice {
                    t.links.push(TopologyLink {
                        from: s.id.clone(),
                        to,
                        kind: LinkKind::Bgp,
                        label: if remote.is_empty() {
                            p.name.to_string()
                        } else {
                            format!("{} ({remote})", p.name)
                        },
                        interface: None,
                        zone: None,
                    });
                }
            }
            for route in r.static_routes.iter().filter(|x| x.destination.is_default()) {
                let NextHop::Address(hop) = route.next_hop else { continue };
                let known = owner.get(&hop).map(|o| (*o).to_owned());
                let to =
                    known.unwrap_or_else(|| outside(hop.to_string(), "Next hop for everything else".into()));
                if to != s.id {
                    t.links.push(TopologyLink {
                        from: s.id.clone(),
                        to,
                        kind: LinkKind::Default,
                        label: route.name.to_string(),
                        interface: route.interface.as_ref().map(ToString::to_string),
                        zone: route
                            .interface
                            .as_ref()
                            .and_then(|i| n.interface(i)?.zone.as_ref())
                            .map(ToString::to_string),
                    });
                }
            }
        }
    }
    t.nodes.extend(networks.into_values());
    t.nodes.extend(seen.into_values());
    t
}

/// How the firewalls of some configurations are connected, from what is
/// configured on them.
pub async fn topology(call: &Call, sources: Vec<String>) -> Result<Topology> {
    let models = models_of(call, &sources).await?;
    call.work(move || Ok(draw(&sites(&models)))).await
}

async fn models_of(
    call: &Call,
    sources: &[String],
) -> Result<Vec<(String, std::sync::Arc<crate::models::Model>)>> {
    let mut out = Vec::new();
    let mut last = None;
    for s in sources {
        let on = On { source: s.clone(), snapshot: None, target: None };
        match call.app.model(&on).await {
            Ok(m) => out.push((s.clone(), m)),
            // One that cannot be read must not hide the others.
            Err(e) => last = Some(e),
        }
    }
    match last {
        Some(e) if out.is_empty() => Err(e),
        _ => Ok(out),
    }
}

// ------------------------------------------------------------ address plan ---

/// A network from a list somebody keeps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Planned {
    pub network: String,
    pub name: String,
    pub note: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Imported {
    pub added: u32,
    pub total: u32,
    /// Lines that could not be read.
    pub skipped: Vec<String>,
}

/// Splits a line of comma, semicolon or tab separated values.
fn fields(line: &str, by: char) -> Vec<String> {
    let mut out = vec![String::new()];
    let (mut quoted, mut chars) = (false, line.chars().peekable());
    while let Some(c) = chars.next() {
        let Some(last) = out.last_mut() else { break };
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                last.push('"');
                chars.next();
            }
            '"' => quoted = !quoted,
            c if c == by && !quoted => out.push(String::new()),
            c => last.push(c),
        }
    }
    out.into_iter().map(|f| f.trim().to_owned()).collect()
}

/// Reads a list of networks. Which column means what is told by its heading.
fn read_plan(text: &str) -> Result<(Vec<Planned>, Vec<String>)> {
    let text = text.trim_start_matches('\u{feff}');
    let mut lines = text.lines().filter(|l| !l.trim().is_empty());
    let head = lines.next().ok_or_else(|| Fault::input("The file is empty"))?;
    let by = [';', '\t', ','].into_iter().max_by_key(|c| head.matches(*c).count()).unwrap_or(',');
    let names: Vec<String> = fields(head, by).iter().map(|h| h.to_lowercase()).collect();
    let find = |words: &[&str]| {
        words
            .iter()
            .find_map(|w| names.iter().position(|n| n == w))
            .or_else(|| words.iter().find_map(|w| names.iter().position(|n| n.contains(w))))
    };
    let network = find(&["network", "subnet", "cidr", "prefix", "address"])
        .ok_or_else(|| Fault::input("One column has to be called network, subnet, prefix or address"))?;
    let mask = find(&["netmask", "mask", "cidr"]).filter(|m| *m != network);
    let name = find(&["name", "site", "location"]).filter(|n| *n != network);
    let note =
        find(&["comment", "description", "note", "vlan"]).filter(|n| *n != network && Some(*n) != name);
    let (mut out, mut skipped) = (Vec::new(), Vec::new());
    for (i, line) in lines.enumerate() {
        let f = fields(line, by);
        let get = |at: Option<usize>| at.and_then(|i| f.get(i)).cloned().unwrap_or_default();
        let mut text = get(Some(network));
        if !text.contains('/')
            && let Some(m) = Some(get(mask)).filter(|m| !m.is_empty())
        {
            text = format!("{text}/{}", m.trim_start_matches('/'));
        }
        match vertex_tools::address::parse_network(&text) {
            Ok((_, net)) => out.push(Planned { network: net.to_string(), name: get(name), note: get(note) }),
            Err(_) if skipped.len() < 20 => {
                skipped.push(format!("line {}: {}", i + 2, line.chars().take(80).collect::<String>()))
            }
            Err(_) => {}
        }
    }
    Ok((out, skipped))
}

pub async fn import_plan(call: &Call, file: FileIn) -> Result<Imported> {
    let app = call.app.clone();
    call.work(move || {
        let text = String::from_utf8_lossy(&file.read()?).into_owned();
        let (new, skipped) = read_plan(&text)?;
        if new.is_empty() {
            return Err(Fault::input("No networks were found in this file"));
        }
        let mut all: Vec<Planned> = app.store.get("plan", "networks")?.unwrap_or_default();
        let before = all.len();
        for p in new {
            match all.iter_mut().find(|o| o.network == p.network) {
                Some(old) => *old = p,
                None => all.push(p),
            }
        }
        app.store.put("plan", "networks", &all)?;
        Ok(Imported { added: (all.len() - before) as u32, total: all.len() as u32, skipped })
    })
    .await
}

pub async fn clear_plan(call: &Call, _: Nothing) -> Result<Nothing> {
    call.store.remove("plan", "networks")?;
    Ok(Nothing {})
}

/// A network and everything known about it.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct KnownNetwork {
    pub network: String,
    pub size: f64,
    /// How deep it lies inside other networks of the list.
    pub depth: u32,
    pub names: Vec<String>,
    /// Interfaces in it, as `firewall interface (zone)`.
    pub interfaces: Vec<String>,
    /// Static routes to it, as `firewall via next hop`.
    pub routes: Vec<String>,
    /// Address objects that mean exactly this network.
    pub objects: Vec<String>,
    /// Whether the imported list has it.
    pub planned: bool,
    pub remarks: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AddressPlan {
    pub networks: Vec<KnownNetwork>,
    pub planned: u32,
    /// Networks on firewalls that the imported list does not have.
    pub unplanned: u32,
    pub conflicts: u32,
}

/// Every network the configurations and the imported list know.
pub async fn plan(call: &Call, sources: Vec<String>) -> Result<AddressPlan> {
    let models = models_of(call, &sources).await?;
    let planned: Vec<Planned> = call.store.get("plan", "networks")?.unwrap_or_default();
    call.work(move || {
        let mut all: BTreeMap<Cidr, KnownNetwork> = BTreeMap::new();
        fn at(all: &mut BTreeMap<Cidr, KnownNetwork>, net: Cidr) -> &mut KnownNetwork {
            all.entry(net).or_insert_with(|| KnownNetwork {
                network: net.to_string(),
                size: net.size(),
                depth: 0,
                names: Vec::new(),
                interfaces: Vec::new(),
                routes: Vec::new(),
                objects: Vec::new(),
                planned: false,
                remarks: Vec::new(),
            })
        }
        let mut connected: Vec<(Cidr, String)> = Vec::new();
        for s in sites(&models) {
            for i in &s.network.interfaces {
                for (_, net) in i.addresses.iter().filter(|a| !a.1.is_host()) {
                    let zone = i.zone.as_ref().map(|z| format!(" ({z})")).unwrap_or_default();
                    at(&mut all, *net).interfaces.push(format!("{} {}{zone}", s.name, i.name));
                    connected.push((*net, s.name.clone()));
                }
            }
            for r in s.network.routers.iter().flat_map(|r| &r.static_routes) {
                if r.destination.is_default() {
                    continue;
                }
                let hop = match &r.next_hop {
                    NextHop::Address(a) => format!("via {a}"),
                    NextHop::Router(v) => format!("via router {v}"),
                    NextHop::Discard => "discarded".to_owned(),
                    NextHop::Unspecified => {
                        r.interface.as_ref().map(|i| format!("through {i}")).unwrap_or_default()
                    }
                };
                at(&mut all, r.destination).routes.push(format!("{} {hop}", s.name));
            }
        }
        for (_, m) in &models {
            for a in m.estate.scopes.iter().flat_map(|s| s.objects.addresses.iter()) {
                if let AddressValue::Ip(set) = &a.value
                    && let [net] = set.cidrs().as_slice()
                    && !net.is_host()
                {
                    let list = &mut at(&mut all, *net).objects;
                    if !list.contains(&a.name.to_string()) {
                        list.push(a.name.to_string());
                    }
                }
            }
        }
        for p in &planned {
            let Ok((_, net)) = vertex_tools::address::parse_network(&p.network) else { continue };
            let k = at(&mut all, net);
            k.planned = true;
            k.names.extend([&p.name, &p.note].into_iter().filter(|t| !t.is_empty()).cloned());
        }
        // Outer networks come right before the ones inside them.
        let mut open: Vec<Cidr> = Vec::new();
        let order: Vec<Cidr> = all.keys().copied().collect();
        for net in &order {
            while open.last().is_some_and(|o| !o.contains_net(net)) {
                open.pop();
            }
            if let Some(k) = all.get_mut(net) {
                k.depth = open.len() as u32;
            }
            open.push(*net);
        }
        let blocks: Vec<IpSet> = planned.iter().filter_map(|p| IpSet::parse(&p.network).ok()).collect();
        let covered = IpSet::union_all(&blocks);
        let (mut unplanned, mut conflicts) = (0, 0);
        for (net, name) in &connected {
            // The same or overlapping network behind two unrelated firewalls.
            let others: Vec<String> = connected
                .iter()
                .filter(|(n, o)| o != name && n != net && (n.contains_net(net) || net.contains_net(n)))
                .map(|(n, o)| format!("overlaps {n} on {o}"))
                .collect();
            if let Some(k) = all.get_mut(net) {
                conflicts += u32::from(!others.is_empty());
                for o in others {
                    if !k.remarks.contains(&o) {
                        k.remarks.push(o);
                    }
                }
                let known = IpSet::parse(&net.to_string()).is_ok_and(|n| n.is_subset(&covered));
                if !planned.is_empty() && !known && !k.remarks.iter().any(|r| r.starts_with("not in")) {
                    k.remarks.push("not in the imported list".to_owned());
                    unplanned += 1;
                }
            }
        }
        let networks = all.into_values().collect();
        Ok(AddressPlan { networks, planned: planned.len() as u32, unplanned, conflicts })
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_from_other_programs_are_read() {
        let (list, skipped) =
            read_plan("\u{feff}Site;Subnet;Netmask;Comment\nBerlin;10.1.0.0;255.255.0.0;\"main; office\"\nX;nonsense;;\n").unwrap();
        assert_eq!(
            list,
            [Planned { network: "10.1.0.0/16".into(), name: "Berlin".into(), note: "main; office".into() }]
        );
        assert_eq!(skipped.len(), 1);
        let (list, _) = read_plan("network,name\n192.0.2.0/24,\"a, \"\"b\"\"\"\n").unwrap();
        assert_eq!(list[0].name, "a, \"b\"");
        assert!(read_plan("a,b\n1,2").is_err());
    }
}
