//! Narrower rules, worked out from the traffic a rule really carries.

use crate::classify::{Classifier, Flow};
use crate::cleanup::rule_node;
use crate::compile::{Context, compile};
use crate::reach::unroutable;
use crate::route::{Fib, RouteSource};
use crate::trace::RuleLink;
use crate::view::{PolicyRule, PolicyView};
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::net::IpAddr;
use ts_rs::TS;
use vertex_estate::{Name, ObjectKind, PolicyKind, Resolver, quote, set_path};
use vertex_net::{Cidr, IpSet, ProtoPort, ServiceSet, plural, proto_name};

/// Sessions seen in traffic logs, added up.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Observation {
    pub from: String,
    pub to: String,
    pub source: IpAddr,
    pub destination: IpAddr,
    pub protocol: u8,
    pub port: u16,
    pub application: String,
    pub user: Option<String>,
    #[ts(type = "number")]
    pub sessions: u64,
}

/// One value a rule has been seen to need.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Seen {
    pub value: String,
    #[ts(type = "number")]
    pub sessions: u64,
    /// Why it is proposed although it was not seen itself.
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Narrowed {
    /// The rule field, as PAN-OS names it.
    pub field: String,
    pub now: Vec<String>,
    pub proposed: Vec<Seen>,
    /// What speaks against it, although it fits what was seen.
    pub caution: Option<String>,
    /// Those that change this field alone.
    pub commands: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Tightening {
    pub rule: RuleLink,
    #[ts(type = "number")]
    pub sessions: u64,
    pub fields: Vec<Narrowed>,
    /// Fields left alone, and why.
    pub untouched: Vec<String>,
    /// Observed sessions the rule would still allow with every field narrowed.
    #[ts(type = "number")]
    pub still_allowed: u64,
}

/// What PAN-OS logs when it never got to see the application.
const UNIDENTIFIED: &[&str] = &[
    "incomplete",
    "insufficient-data",
    "not-applicable",
    "unknown-tcp",
    "unknown-udp",
    "unknown-p2p",
    "non-syn-tcp",
];

/// Most addresses worth writing into a rule.
const ADDRESSES: usize = 24;

/// Suggests a narrower form of rule `i` that still allows what was observed.
/// Only fields that say `any` are narrowed, so there may be none.
pub fn tighten(
    view: &PolicyView<'_>,
    context: &Context,
    i: usize,
    seen: &[Observation],
) -> Option<Tightening> {
    let current = view.rules.get(i)?;
    let rule = &*current.rule;
    if !rule.action.is_allow() || seen.is_empty() {
        return None;
    }
    let link = RuleLink { policy: PolicyKind::Security, at: current.at?, name: current.name().to_string() };
    let resolver = Resolver::new(view.estate, view.scope);
    let catalog = &view.estate.catalog;
    let any = |names: &[Name]| names.iter().any(|n| &**n == "any");
    let text = |names: &[Name]| -> Vec<String> { names.iter().map(|n| n.to_string()).collect() };
    let mut fields = Vec::new();
    let mut untouched = Vec::new();
    let mut proposal = rule.clone();
    let mut new_services: Vec<(String, ProtoPort)> = Vec::new();

    // Applications, with the ones they cannot work without.
    let mut apps: FxHashMap<&str, u64> = FxHashMap::default();
    for o in seen {
        *apps.entry(&o.application).or_default() += o.sessions;
    }
    let hidden: u64 = UNIDENTIFIED.iter().filter_map(|a| apps.remove(a)).sum();
    if any(&rule.on.applications) && !apps.is_empty() {
        let mut list = ranked(&apps);
        let needs: Vec<(String, String)> = apps
            .keys()
            .filter_map(|a| catalog.get(a))
            .flat_map(|a| a.depends_on.iter().map(move |d| (d.to_string(), a.name.to_string())))
            .collect();
        for (needed, by) in needs {
            if !list.iter().any(|s| s.value == needed) {
                list.push(Seen { value: needed, sessions: 0, note: Some(format!("{by} needs it")) });
            }
        }
        proposal.on.applications = list.iter().map(|s| s.value.as_str().into()).collect();
        fields.push(Narrowed::new("application", text(&rule.on.applications), list));
        if hidden > 0 {
            let sessions = plural(hidden as usize, "session", "sessions");
            untouched.push(format!("{sessions} ended before the application was known."));
        }
    }

    // Ports: the applications' own where that is enough.
    if any(&rule.on.services) {
        let usual = |o: &Observation| {
            let secure = || resolver.secure_ports(&o.application).filter(|_| view.decrypts());
            let at = ProtoPort::new(o.protocol, o.port);
            resolver.default_ports(&o.application).into_iter().chain(secure()).any(|d| d.contains(at))
        };
        let named: Vec<&Observation> =
            seen.iter().filter(|o| !UNIDENTIFIED.contains(&o.application.as_str())).collect();
        let total: u64 = seen.iter().map(|o| o.sessions).sum();
        let proposed = if !named.is_empty() && named.iter().all(|o| usual(o)) {
            vec![Seen { value: "application-default".into(), sessions: total, note: None }]
        } else {
            let mut ports: FxHashMap<(u8, u16), u64> = FxHashMap::default();
            for o in seen.iter().filter(|o| matches!(o.protocol, 6 | 17)) {
                *ports.entry((o.protocol, o.port)).or_default() += o.sessions;
            }
            let mut ports: Vec<_> = ports.into_iter().collect();
            ports.sort_by_key(|(p, n)| (std::cmp::Reverse(*n), *p));
            ports
                .into_iter()
                .map(|((p, port), sessions)| {
                    let at = ProtoPort::new(p, port);
                    let value = service_object(view, at).unwrap_or_else(|| {
                        let name = format!("{}-{port}", proto_name(p));
                        new_services.push((name.clone(), at));
                        name
                    });
                    Seen { value, sessions, note: None }
                })
                .collect()
        };
        if proposed.is_empty() || proposed.len() > ADDRESSES {
            untouched.push("Service: too many different ports were used to list them.".into());
            new_services.clear();
        } else {
            proposal.on.services = proposed.iter().map(|s| s.value.as_str().into()).collect();
            fields.push(Narrowed::new("service", text(&rule.on.services), proposed));
        }
    }

    // Addresses, summarised until the list is short enough to maintain.
    let fib = view.network.map(Fib::from_config);
    for (field, names, negate, of) in [
        ("source", &rule.on.source, rule.on.negate_source, (|o| o.source) as fn(&Observation) -> IpAddr),
        ("destination", &rule.on.destination, rule.on.negate_destination, |o| o.destination),
    ] {
        if !any(names) || negate {
            continue;
        }
        let mut hosts: FxHashMap<IpAddr, u64> = FxHashMap::default();
        for o in seen {
            *hosts.entry(of(o)).or_default() += o.sessions;
        }
        // Clients move within their network; servers are named one by one.
        let nets = (field == "source").then_some(fib.as_ref());
        match summarise(&hosts, nets) {
            Some(list) => {
                let names = list.iter().map(|s| s.value.as_str().into()).collect();
                match field {
                    "source" => proposal.on.source = names,
                    _ => proposal.on.destination = names,
                }
                let caution = caution(field, &hosts);
                fields.push(Narrowed { caution, ..Narrowed::new(field, vec!["any".into()], list) });
            }
            None => untouched.push(format!("{} hosts were seen as {field}, too many to list.", hosts.len())),
        }
    }
    let sessions = seen.iter().map(|o| o.sessions).sum();
    if fields.is_empty() {
        return Some(Tightening { rule: link, sessions, fields, untouched, still_allowed: sessions });
    }

    // Prove the proposal against the same sessions. New services are written
    // as literals here because they do not exist yet.
    let mut check = proposal;
    let fresh: FxHashMap<&str, ProtoPort> = new_services.iter().map(|(n, p)| (n.as_str(), *p)).collect();
    let extra = ServiceSet::from_ranges(fresh.values().map(|p| (*p, *p)).collect::<Vec<_>>());
    check.on.services.retain(|s| !fresh.contains_key(&**s));
    let only_new = check.on.services.is_empty();
    if only_new {
        check.on.services = vec!["any".into()];
    }
    let mut trial = view.clone();
    trial.rules = vec![PolicyRule { at: None, rule: Cow::Owned(check) }];
    let (space, policies) = compile(&[&trial], context);
    let classifier = Classifier::new(&policies[0], &space);
    let still_allowed = seen
        .iter()
        .filter(|o| {
            let flow = Flow {
                from: &o.from,
                to: &o.to,
                source: o.source,
                destination: o.destination,
                protocol: o.protocol,
                port: o.port,
                application: (!UNIDENTIFIED.contains(&o.application.as_str())).then_some(&*o.application),
                user: o.user.as_deref(),
                category: None,
            };
            let on_new = extra.contains(ProtoPort::new(o.protocol, o.port));
            let hit = Classifier::session(&space, &flow, catalog).map(|s| classifier.find(&s));
            let matched = hit.is_some_and(|m| m.rule == Some(0) || !m.maybe.is_empty());
            if only_new { matched && on_new } else { matched || on_new }
        })
        .map(|o| o.sessions)
        .sum();

    if let Some(node) = rule_node(view.estate, link.at) {
        let path = set_path(node).join(" ");
        let scope = &view.estate.scope(link.at.scope);
        let place =
            scope.node.and_then(|n| view.estate.node(n)).map(|n| set_path(n).join(" ")).unwrap_or_default();
        for f in &mut fields {
            for (name, at) in new_services.iter().filter(|_| f.field == "service") {
                let prefix = if place.is_empty() { String::new() } else { format!("{place} ") };
                f.commands.push(format!(
                    "set {prefix}service {} protocol {} port {}",
                    quote(name),
                    proto_name(at.proto()),
                    at.port()
                ));
            }
            f.commands.push(format!("delete {path} {}", f.field));
            let values: Vec<String> = f.proposed.iter().map(|s| quote(&s.value)).collect();
            f.commands.push(match values.as_slice() {
                [one] => format!("set {path} {} {one}", f.field),
                many => format!("set {path} {} [ {} ]", f.field, many.join(" ")),
            });
        }
    }
    Some(Tightening { rule: link, sessions, fields, untouched, still_allowed })
}

impl Narrowed {
    fn new(field: &str, now: Vec<String>, proposed: Vec<Seen>) -> Self {
        Self { field: field.into(), now, proposed, caution: None, commands: Vec::new() }
    }
}

/// Who is on the internet today may be somebody else tomorrow.
fn caution(field: &str, hosts: &FxHashMap<IpAddr, u64>) -> Option<String> {
    let public = hosts.keys().filter(|ip| !unroutable().contains(**ip)).count();
    let which = match public {
        0 => return None,
        n if n == hosts.len() => "These are",
        _ => "Some of these are",
    };
    Some(if field == "source" {
        format!(
            "{which} public addresses. If the rule is meant for everybody on the internet, leave its source \
             as it is."
        )
    } else {
        format!(
            "{which} public addresses. A service on the internet can move to others at any time, so an \
             address object by name or a URL category lasts longer."
        )
    })
}

fn ranked(counts: &FxHashMap<&str, u64>) -> Vec<Seen> {
    let mut list: Vec<Seen> =
        counts.iter().map(|(v, n)| Seen { value: (*v).to_owned(), sessions: *n, note: None }).collect();
    list.sort_by(|a, b| b.sessions.cmp(&a.sessions).then(a.value.cmp(&b.value)));
    list
}

/// An existing service object for exactly this port.
fn service_object(view: &PolicyView<'_>, at: ProtoPort) -> Option<String> {
    let wanted = ServiceSet::from_ranges(vec![(at, at)]);
    let found = view.estate.lineage(view.scope).into_iter().find_map(|s| {
        let services = &view.estate.scope(s).objects.services;
        services.iter().find(|o| o.ports == wanted && o.source_ports.is_none()).map(|o| o.name.to_string())
    });
    found.filter(|n| view.estate.locate(view.scope, &[ObjectKind::Service], n).is_some())
}

/// Groups hosts into networks until at most [`ADDRESSES`] remain. With `nets`,
/// four hosts of one network are taken to mean that network from the start.
fn summarise(hosts: &FxHashMap<IpAddr, u64>, nets: Option<Option<&Fib>>) -> Option<Vec<Seen>> {
    let connected = |ip: IpAddr| -> Option<Cidr> {
        let tables = nets.flatten()?.tables.values();
        let best = tables.filter_map(|t| t.lookup(ip)).max_by_key(|r| r.prefix.prefix_len())?;
        (best.source == RouteSource::Connected).then_some(best.prefix)
    };
    let steps = [(32, 128, 1), (24, 64, 4), (24, 64, 2), (20, 56, 2), (16, 48, 2)];
    for (v4, v6, crowd) in steps.into_iter().skip(usize::from(nets.is_some())) {
        let mut groups: FxHashMap<Cidr, (u64, Vec<IpAddr>)> = FxHashMap::default();
        for (ip, n) in hosts {
            let block = Cidr::new(*ip, if ip.is_ipv6() { v6 } else { v4 })?;
            let slot = groups.entry(connected(*ip).unwrap_or(block)).or_default();
            slot.0 += n;
            slot.1.push(*ip);
        }
        let mut out: Vec<Seen> = Vec::new();
        for (net, (sessions, members)) in groups {
            if members.len() >= crowd {
                let value = if net.is_host() { net.first().to_string() } else { net.to_string() };
                let note = (!net.is_host()).then(|| plural(members.len(), "host seen", "hosts seen"));
                out.push(Seen { value, sessions, note });
            } else {
                let host = |ip: &IpAddr| Seen { value: ip.to_string(), sessions: hosts[ip], note: None };
                out.extend(members.iter().map(host));
            }
        }
        if out.len() <= ADDRESSES {
            out.sort_by(|a, b| b.sessions.cmp(&a.sessions).then(a.value.cmp(&b.value)));
            return Some(out);
        }
    }
    None
}

/// The part of `wide` that `seen` never touched, as a share of its addresses.
pub fn unused_share(wide: &IpSet, seen: &IpSet) -> f64 {
    let all = wide.count();
    if all == 0.0 { 0.0 } else { 1.0 - wide.intersect(seen).count() / all }
}
