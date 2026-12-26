//! What differs between two places besides their security rules.
//!
//! Security rules are compared session by session. Whatever else can change
//! what becomes of a session is found here: rules of other kinds, definitions
//! that rules use by name only, and the networks of the firewalls. Nothing is
//! worked out about it, but nobody should take a comparison for complete
//! because it kept silent about it.

use crate::view::PolicyView;
use rustc_hash::{FxHashMap, FxHashSet, FxHasher};
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{Hash, Hasher};
use vertex_estate::{Device, Estate, EstateKind, Name, Network, PolicyKind, Resolver, Section};
use vertex_net::grouped;
use vertex_xml::NodeRef;

/// Things of one kind that differ and can change what happens to traffic.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Aside {
    /// Their kind, such as "NAT rules".
    pub what: String,
    pub names: Vec<String>,
}

/// Parts of a rule or an object that say nothing about traffic.
const REMARKS: [&str; 15] = [
    "description",
    "comments",
    "comment",
    "color",
    "tag",
    "group-tag",
    "audit-comment",
    "disable-override",
    "log-setting",
    "log-start",
    "log-end",
    "log-successful-tls-handshakes",
    "log-failed-tls-handshakes",
    "log-suppression",
    "send-tcp-reset",
];

/// Lists what differs between two places, apart from their security rules.
/// With `whole`, everything that differs on a firewall is named.
pub fn beside(before: &PolicyView<'_>, after: &PolicyView<'_>, whole: bool) -> Vec<Aside> {
    let mut found: BTreeMap<(u8, String), Vec<String>> = BTreeMap::new();
    if !alike(before, after) {
        let (old, new) = (Place::new(before), Place::new(after));
        let (old_rules, new_rules) = (old.other_rules(before), new.other_rules(after));
        let kinds: Vec<&str> = {
            let mut seen = FxHashSet::default();
            old_rules.iter().chain(&new_rules).map(|(k, _)| *k).filter(|k| seen.insert(*k)).collect()
        };
        for kind in kinds {
            let of = |all: &[(&str, Vec<NodeRef<'_>>)]| -> Vec<(String, u64)> {
                let own = all.iter().filter(|(k, _)| *k == kind).flat_map(|(_, rules)| rules);
                own.map(|r| (r.name().unwrap_or_default().to_owned(), meaning(*r))).collect()
            };
            let names = rearranged(&of(&old_rules), &of(&new_rules));
            if !names.is_empty() {
                found.insert((0, rules_of(kind)), names);
            }
        }
        // What other rules use can matter in every respect; what security
        // rules use has been compared by value, unless only its name was.
        for by_name in [false, true] {
            let (a, b) = match by_name {
                false => (old.uses(all_of(&old_rules)), new.uses(all_of(&new_rules))),
                true => (old.uses(security(before)), new.uses(security(after))),
            };
            for (key, was) in &a {
                let Some(is) = b.get(key) else { continue };
                if by_name && old.known_by_value(key.0, *was) && new.known_by_value(key.0, *is) {
                    continue;
                }
                if old.definition(key.0, *was) != new.definition(key.0, *is) {
                    let names = found.entry((1, definitions_of(key.0))).or_default();
                    names.push(key.1.to_owned());
                }
            }
        }
    }
    let moved = networks(before, after, if whole { usize::MAX } else { 3 });
    if !moved.is_empty() {
        found.insert((2, "Interfaces, zones and routes".into()), moved);
    }
    let list = found.into_iter().map(|((order, what), mut names)| {
        if order > 0 {
            names.sort();
            names.dedup();
        }
        Aside { what, names }
    });
    list.collect()
}

/// Whether nothing outside the security rules was written differently in any
/// scope that counts here, which is quick to see.
fn alike(before: &PolicyView<'_>, after: &PolicyView<'_>) -> bool {
    let scopes = |v: &PolicyView<'_>| -> Vec<Vec<(String, u64)>> {
        let up = v.estate.lookup_order(v.scope);
        let nodes = up.into_iter().map(|s| v.estate.scope(s).node.and_then(|n| v.estate.node(n)));
        nodes.map(|n| n.map(rest_of).unwrap_or_default()).collect()
    };
    scopes(before) == scopes(after)
}

fn rest_of(scope: NodeRef<'_>) -> Vec<(String, u64)> {
    let mut out: Vec<(String, u64)> = Vec::new();
    for part in scope.children() {
        match part.tag() {
            "pre-rulebase" | "post-rulebase" | "rulebase" => {
                let kinds = part.children().filter(|k| !is_compared(k.tag()));
                out.extend(kinds.map(|k| (format!("{} {}", part.tag(), k.tag()), k.hash())));
            }
            "devices" | "description" => {}
            tag => out.push((tag.to_owned(), part.hash())),
        }
    }
    out.sort();
    out
}

fn all_of<'e>(rules: &[(&str, Vec<NodeRef<'e>>)]) -> Vec<NodeRef<'e>> {
    rules.iter().flat_map(|(_, rules)| rules.iter().copied()).collect()
}

/// Whether rules of this kind are compared session by session.
fn is_compared(kind: &str) -> bool {
    matches!(kind, "security" | "default-security-rules")
}

/// What an element says, apart from remarks.
fn meaning(node: NodeRef<'_>) -> u64 {
    let part = |c: NodeRef<'_>| {
        let mut members: Vec<&str> = c.members().collect();
        if members.len() < 2 || members.len() != c.children().count() {
            return c.hash();
        }
        // The order of members means nothing.
        members.sort_unstable();
        let mut h = FxHasher::default();
        members.hash(&mut h);
        h.finish()
    };
    let mut h = FxHasher::default();
    let mut parts: Vec<(&str, u64)> = node
        .children()
        .filter(|c| !REMARKS.contains(&c.tag()) && !(c.tag() == "disabled" && c.text() == "no"))
        .map(|c| (c.tag(), part(c)))
        .collect();
    parts.sort_unstable();
    parts.hash(&mut h);
    node.text().hash(&mut h);
    h.finish()
}

/// Names of what was added, removed, changed or put somewhere else in a list
/// whose order counts.
fn rearranged(before: &[(String, u64)], after: &[(String, u64)]) -> Vec<String> {
    let (old, new): (FxHashSet<_>, FxHashSet<_>) = (before.iter().collect(), after.iter().collect());
    let mut out: Vec<String> = Vec::new();
    let mut put = |name: &String| {
        if !out.contains(name) {
            out.push(name.clone());
        }
    };
    before.iter().filter(|r| !new.contains(r)).for_each(|r| put(&r.0));
    after.iter().filter(|r| !old.contains(r)).for_each(|r| put(&r.0));
    let stayed = before.iter().filter(|r| new.contains(r));
    let stays = after.iter().filter(|r| old.contains(r));
    stayed.zip(stays).filter(|(a, b)| a != b).for_each(|(a, _)| put(&a.0));
    out
}

/// Security rules that count here, as they are written.
fn security<'e>(view: &PolicyView<'e>) -> Vec<NodeRef<'e>> {
    let on = view.rules.iter().filter(|r| r.at.is_some() && !r.rule.meta.disabled);
    on.filter_map(|r| view.estate.written(&r.rule.meta)).collect()
}

/// Where something is defined: the tag of its list, and its name.
type Key<'e> = (&'e str, &'e str);

/// The definitions somebody can use in one place.
struct Place<'e> {
    estate: &'e Estate,
    resolver: Resolver<'e>,
    /// The definitions that count, by name.
    defined: FxHashMap<&'e str, Vec<(&'e str, NodeRef<'e>)>>,
}

impl<'e> Place<'e> {
    fn new(view: &PolicyView<'e>) -> Self {
        let estate = view.estate;
        let mut defined: FxHashMap<&'e str, Vec<(&'e str, NodeRef<'e>)>> = FxHashMap::default();
        let mut list = |list: NodeRef<'e>| {
            for e in list.entries() {
                let own = defined.entry(e.name().unwrap_or_default()).or_default();
                // The first scope that defines a name is the one that counts.
                if own.iter().all(|(kind, _)| *kind != list.tag()) {
                    own.push((list.tag(), e));
                }
            }
        };
        for scope in estate.lookup_order(view.scope) {
            let node = estate.scope(scope).node.and_then(|n| estate.node(n));
            for part in node.into_iter().flat_map(|n| n.children()) {
                match part.tag() {
                    "pre-rulebase" | "post-rulebase" | "rulebase" | "devices" | "zone" | "import"
                    | "log-settings" | "tag" => {}
                    "profiles" => part.children().for_each(&mut list),
                    _ => list(part),
                }
            }
        }
        Self { estate, resolver: Resolver::new(estate, view.scope), defined }
    }

    /// Rules of all kinds but security, in the order in which they are tried.
    fn other_rules(&self, view: &PolicyView<'e>) -> Vec<(&'e str, Vec<NodeRef<'e>>)> {
        let mut out: Vec<(&'e str, Vec<NodeRef<'e>>)> = Vec::new();
        for (scope, section) in view.order() {
            let tag = match section {
                Section::Pre => "pre-rulebase",
                Section::Local => "rulebase",
                Section::Post => "post-rulebase",
                Section::Default => continue,
            };
            let node = self.estate.scope(*scope).node.and_then(|n| self.estate.node(n));
            for kind in node.and_then(|n| n.child(tag)).into_iter().flat_map(|n| n.children()) {
                if is_compared(kind.tag()) {
                    continue;
                }
                let rules = kind.child("rules").into_iter().flat_map(|r| r.entries());
                let rules: Vec<_> = rules.filter(|r| !r.flag("disabled")).collect();
                match out.iter_mut().find(|(k, _)| *k == kind.tag()) {
                    Some((_, all)) => all.extend(rules),
                    None => out.push((kind.tag(), rules)),
                }
            }
        }
        out
    }

    /// Every definition these elements use, directly or through others.
    fn uses(&self, from: Vec<NodeRef<'e>>) -> FxHashMap<Key<'e>, NodeRef<'e>> {
        let mut out: FxHashMap<Key<'e>, NodeRef<'e>> = FxHashMap::default();
        let mut open = from;
        while let Some(at) = open.pop() {
            let parts = at.children().filter(|c| !REMARKS.contains(&c.tag()));
            for n in parts.flat_map(|c| c.descend()) {
                // Expressions name things in quotes.
                let quoted = n.text().split(['\'', '"']).filter(|_| n.text().contains(['\'', '"']));
                for name in [n.text()].into_iter().chain(n.name()).chain(quoted) {
                    for (kind, node) in self.defined.get(name).into_iter().flatten() {
                        if out.insert((*kind, name), *node).is_none() {
                            open.push(*node);
                        }
                    }
                }
            }
        }
        out
    }

    /// Whether the comparison of sessions sees what a definition says.
    fn known_by_value(&self, kind: &str, node: NodeRef<'_>) -> bool {
        match kind {
            "address" | "address-group" | "service-group" | "application-group" | "region"
            | "profile-group" => true,
            // Source ports are a condition with the name of the service.
            "service" => !node.descend().any(|n| n.tag() == "source-port"),
            // Without a list of all applications a filter counts by its name.
            "application-filter" => self.estate.catalog.version.is_some(),
            _ => false,
        }
    }

    /// What a definition stands for.
    fn definition(&self, kind: &str, node: NodeRef<'_>) -> u64 {
        let mut h = FxHasher::default();
        meaning(node).hash(&mut h);
        // Tags of addresses decide who belongs to a dynamic group.
        if kind == "address-group" && node.child("dynamic").is_some() {
            let name = Name::from(node.name().unwrap_or_default());
            format!("{:?}", self.resolver.addresses(&[name])).hash(&mut h);
        }
        h.finish()
    }
}

fn rules_of(kind: &str) -> String {
    let known = PolicyKind::ALL.into_iter().find(|k| k.tag() == kind);
    known.map_or_else(|| format!("Rules under {kind}"), |k| k.rules().to_owned())
}

fn definitions_of(kind: &str) -> String {
    let known = match kind {
        "address" => "Addresses",
        "address-group" => "Address groups",
        "service" => "Services",
        "service-group" => "Service groups",
        "application" => "Custom applications",
        "application-group" => "Application groups",
        "application-filter" => "Application filters",
        "external-list" => "External lists",
        "region" => "Regions",
        "schedule" => "Schedules",
        "custom-url-category" => "URL categories",
        "hip-objects" => "HIP objects",
        "hip-profiles" => "HIP profiles",
        "dynamic-user-group" => "User groups",
        "device-object" => "Device objects",
        "certificate" => "Certificates",
        "authentication-object" => "Authentication objects",
        "dos-protection" => "DoS protection profiles",
        "decryption" => "Decryption profiles",
        "profile-group" => "Profile groups",
        "virus" | "spyware" | "vulnerability" | "url-filtering" | "file-blocking" | "wildfire-analysis"
        | "data-filtering" | "data-objects" | "dns-security" | "gtp" | "sctp" | "ai-security" => {
            "Security profiles"
        }
        _ => return format!("Definitions under {kind}"),
    };
    known.to_owned()
}

/// What differs in the networks of the firewalls that both have. Where there are
/// several firewalls, each is named with up to `most` things that differ in it.
fn networks(before: &PolicyView<'_>, after: &PolicyView<'_>, most: usize) -> Vec<String> {
    if before.device.is_some() && after.device.is_some() {
        return differences(before.network, after.network);
    }
    let label = |d: &Device, vsys: &Name| match d.bindings.len() {
        0 | 1 => d.label().to_string(),
        _ => format!("{} {vsys}", d.label()),
    };
    let mut out = Vec::new();
    for d in &after.estate.devices {
        let Some(old) = before.estate.device_by_serial(&d.serial) else { continue };
        for (vsys, scope) in &d.bindings {
            let here = after.estate.lineage(*scope).contains(&after.scope);
            if !here || !old.bindings.iter().any(|(v, _)| v == vsys) {
                continue;
            }
            let was = old.network_of(vsys).map(|n| before.estate.network(n));
            let is = d.network_of(vsys).map(|n| after.estate.network(n));
            let mut parts = differences(was, is);
            if parts.is_empty() {
                continue;
            }
            let more = parts.len().saturating_sub(most);
            parts.truncate(most);
            let more = if more > 0 { format!(" and {} more", grouped(more as u64)) } else { String::new() };
            // A firewall on its own is the place that is compared.
            if after.estate.kind == EstateKind::Firewall && d.bindings.len() < 2 {
                out.extend(parts);
            } else {
                out.push(format!("{} ({}{more})", label(d, vsys), parts.join(", ")));
            }
        }
    }
    out
}

/// The parts of a network that are not the same.
fn differences(before: Option<&Network>, after: Option<&Network>) -> Vec<String> {
    let of = |n: Option<&Network>| n.map(ways).unwrap_or_default().into_iter().collect::<BTreeSet<_>>();
    let (was, is) = (of(before), of(after));
    let names: BTreeSet<&String> = was.symmetric_difference(&is).map(|(name, _)| name).collect();
    names.into_iter().cloned().collect()
}

/// All of a network that decides where a session goes, by the name of each part.
fn ways(n: &Network) -> Vec<(String, String)> {
    let sorted = |names: &[Name]| {
        let mut names: Vec<&str> = names.iter().map(|n| &**n).collect();
        names.sort_unstable();
        names.join(" ")
    };
    let mut out: Vec<(String, String)> = Vec::new();
    for z in &n.zones {
        let (on, protection) = (sorted(&z.interfaces), z.protection.as_deref().unwrap_or_default());
        out.push((format!("zone {}", z.name), format!("{:?} {on} {protection} {}", z.mode, z.user_id)));
    }
    for i in &n.interfaces {
        let mut addresses: Vec<String> = i.addresses.iter().map(|(a, net)| format!("{a} {net}")).collect();
        addresses.sort_unstable();
        // The zone and the router name it as well.
        let (addresses, dhcp) = (addresses.join(" "), i.dhcp.then_some(i.default_route));
        let is = format!("{:?} {addresses} {dhcp:?} {:?}", i.mode, i.management_profile);
        out.push((format!("interface {}", i.name), is));
    }
    for r in &n.routers {
        let is = format!("{} {:?} {:?} {:?}", sorted(&r.interfaces), r.bgp, r.ospf, r.others);
        out.push((format!("router {}", *r.name), is));
        for s in &r.static_routes {
            let is = format!(
                "{} {:?} {:?} {} {:?} {} {}",
                *r.name, s.next_hop, s.interface, s.metric, s.distance, s.installed, s.monitored
            );
            out.push((format!("route {}", s.destination), is));
        }
    }
    for m in &n.management_profiles {
        let is = format!("{} {}", sorted(&m.services), m.permitted.describe(1000).join(" "));
        out.push((format!("management profile {}", m.name), is));
    }
    out
}
