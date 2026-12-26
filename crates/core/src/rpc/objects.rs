//! Objects: what they are, where they are used, and what an address is.

use super::policy::{AsWritten, Unfolded};
use super::{Nothing, names};
use crate::app::Call;
use crate::fault::{Fault, Result};
use crate::models::On;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use ts_rs::TS;
use vertex_engine::audit::ObjectLink;
use vertex_engine::route::Egress;
use vertex_engine::{Fib, RuleLink};
use vertex_estate::{
    AddressValue, Estate, EstateKind, Name, ObjectInfo, ObjectKey, ObjectKind, PolicyKind, Referrer,
    Resolver, RuleRef, ScopeId, SymbolKind, set_path,
};
use vertex_net::IpSet;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct ObjectQuery {
    pub on: On,
    /// Kinds as in `ObjectLink`. All when empty.
    pub kinds: Vec<String>,
    /// Words that occur in the name, the value, a tag or the description, or
    /// an address the object has to contain.
    #[serde(default)]
    pub text: Option<String>,
    /// Only those nothing refers to.
    pub unused: bool,
    /// Every device group instead of what the open one can see.
    pub everywhere: bool,
    /// Every member of a group or list instead of the first few, for a file.
    #[serde(default)]
    pub whole: Option<bool>,
    pub offset: u32,
    pub limit: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ObjectRow {
    pub object: ObjectLink,
    pub label: String,
    pub scope_name: String,
    pub value: String,
    pub tags: Vec<String>,
    pub description: Option<String>,
    pub uses: u32,
    /// Whether something that is itself in use needs it.
    pub live: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ObjectPage {
    pub total: u32,
    pub matched: u32,
    pub rows: Vec<ObjectRow>,
    /// How many there are of each kind.
    pub kinds: Vec<(String, u32)>,
}

pub fn key_of(link: &ObjectLink) -> Result<ObjectKey> {
    let kind = ObjectKind::parse(&link.kind);
    let kind = kind.ok_or_else(|| Fault::input(format!("‘{}’ is not a kind of object", link.kind)))?;
    Ok(ObjectKey { kind, scope: link.scope, name: link.name.as_str().into() })
}

/// The addresses of an object, if it is about addresses.
fn addresses_of(r: &Resolver<'_>, key: &ObjectKey) -> Option<IpSet> {
    ObjectKind::ADDRESSES.contains(&key.kind).then(|| r.addresses(std::slice::from_ref(&key.name)).ips)
}

pub async fn list(call: &Call, q: ObjectQuery) -> Result<ObjectPage> {
    call.look(&q.on.clone(), move |l| {
        let e = l.view.estate;
        let kinds: Vec<ObjectKind> = q.kinds.iter().filter_map(|k| ObjectKind::parse(k)).collect();
        let scopes: Vec<ScopeId> =
            if q.everywhere { e.scopes.iter().map(|s| s.id).collect() } else { e.lineage(l.view.scope) };
        let text = q.text.as_deref().unwrap_or_default().trim().to_lowercase();
        let wanted = IpSet::parse(&text).ok().filter(|_| !text.is_empty() && text != "any");
        let words: Vec<&str> = text.split_whitespace().collect();
        let xref = l.model.xref();
        let resolver = Resolver::new(e, l.view.scope);
        let fits = |o: &ObjectInfo<'_>| {
            if let Some(ips) = &wanted {
                return addresses_of(&resolver, &o.key).is_some_and(|s| !s.is_any() && ips.is_subset(&s))
                    || o.value.contains(&text);
            }
            // The value shows only the first members of a group.
            let members = e.members(&o.key).unwrap_or_default();
            let hay = |w: &str| {
                o.key.name.to_lowercase().contains(w)
                    || o.value.to_lowercase().contains(w)
                    || members.iter().any(|m| m.to_lowercase().contains(w))
                    || o.tags.iter().any(|t| t.to_lowercase().contains(w))
                    || o.description.is_some_and(|d| d.to_lowercase().contains(w))
            };
            words.iter().all(|w| hay(w))
        };
        let mut counts: Vec<(ObjectKind, u32)> = Vec::new();
        let mut total = 0;
        let mut chosen: Vec<ObjectInfo<'_>> = Vec::new();
        let whole = q.whole.unwrap_or_default();
        for scope in scopes {
            for o in if whole { e.objects_with(scope, usize::MAX) } else { e.objects(scope) } {
                match counts.iter_mut().find(|(k, _)| *k == o.key.kind) {
                    Some((_, n)) => *n += 1,
                    None => counts.push((o.key.kind, 1)),
                }
                if !kinds.is_empty() && !kinds.contains(&o.key.kind) {
                    continue;
                }
                total += 1;
                if fits(&o) && !(q.unused && xref.is_live(&o.key)) {
                    chosen.push(o);
                }
            }
        }
        let window = chosen.iter().skip(q.offset as usize).take(q.limit.min(1000) as usize);
        let rows = window.map(|o| ObjectRow {
            object: ObjectLink::from(&o.key),
            label: o.key.kind.label().to_owned(),
            scope_name: e.scope(o.key.scope).name.to_string(),
            value: o.value.clone(),
            tags: names(o.tags),
            description: o.description.map(ToString::to_string),
            uses: xref.usages(&o.key).len() as u32,
            live: xref.is_live(&o.key),
        });
        Ok(ObjectPage {
            total,
            matched: chosen.len() as u32,
            rows: rows.collect(),
            kinds: counts.into_iter().map(|(k, n)| (k.slug().to_owned(), n)).collect(),
        })
    })
    .await
}

// -------------------------------------------------------------- completion ---

/// What a field of a form takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "CompletedField")]
pub enum Field {
    Zone,
    Address,
    Application,
    Service,
    User,
    Tag,
    ProfileGroup,
    LogForwarding,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CompleteQuery {
    pub on: On,
    pub field: Field,
    pub text: String,
}

/// A name that could be meant, and what it stands for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Completion {
    pub value: String,
    pub note: String,
}

/// Names that exist here and fit what was typed, the closest first.
pub async fn complete(call: &Call, q: CompleteQuery) -> Result<Vec<Completion>> {
    const MOST: usize = 40;
    call.look(&q.on.clone(), move |l| {
        let e = l.view.estate;
        let typed = q.text.trim().to_lowercase();
        let mut all: Vec<Completion> = Vec::new();
        let mut add = |value: &str, note: String| {
            if value.to_lowercase().contains(&typed) {
                all.push(Completion { value: value.to_owned(), note });
            }
        };
        let kinds: &[ObjectKind] = match q.field {
            Field::Address => ObjectKind::ADDRESSES,
            Field::Application => ObjectKind::APPLICATIONS,
            Field::Service => ObjectKind::SERVICES,
            Field::Tag => &[ObjectKind::Tag],
            Field::ProfileGroup => &[ObjectKind::ProfileGroup],
            Field::LogForwarding => &[ObjectKind::LogForwarding],
            Field::Zone | Field::User => &[],
        };
        if !kinds.is_empty() {
            for scope in e.lineage(l.view.scope) {
                for o in e.objects(scope).iter().filter(|o| kinds.contains(&o.key.kind)) {
                    let note =
                        if o.value.is_empty() { o.key.kind.label().to_owned() } else { o.value.clone() };
                    add(&o.key.name, note);
                }
            }
        }
        match q.field {
            Field::Zone => {
                let networks: Vec<_> = match l.view.network {
                    Some(n) => vec![n],
                    None => e.networks_under(l.view.scope),
                };
                let several = networks.len() > 1;
                let mut zones: Vec<(&Name, usize)> = Vec::new();
                for z in networks.iter().flat_map(|n| &n.zones) {
                    match zones.iter_mut().find(|(n, _)| **n == z.name) {
                        Some((_, n)) => *n += 1,
                        None => zones.push((&z.name, 1)),
                    }
                }
                for (z, n) in zones {
                    add(z, if several { format!("on {n} firewalls") } else { String::new() });
                }
            }
            Field::User => {
                let mut users: Vec<&Name> = l.view.rules.iter().flat_map(|r| &r.rule.on.users).collect();
                users.sort();
                users.dedup();
                users.into_iter().filter(|u| &***u != "any").for_each(|u| add(u, "named in rules".into()));
            }
            Field::Application => {
                e.catalog.iter().for_each(|a| add(&a.name, format!("{}, risk {}", a.subcategory, a.risk)));
            }
            Field::Service => {
                for s in ["application-default", "service-http", "service-https"] {
                    add(s, "built in".into());
                }
            }
            _ => {}
        }
        let rank = |c: &Completion| {
            let v = c.value.to_lowercase();
            (v != typed, !v.starts_with(&typed), v)
        };
        all.sort_by_cached_key(rank);
        all.dedup_by(|a, b| a.value == b.value);
        all.truncate(MOST);
        Ok(all)
    })
    .await
}

// -------------------------------------------------------------- one object ---

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ObjectQuestion {
    pub on: On,
    pub object: ObjectLink,
}

/// Something that refers to an object.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum UsedBy {
    Rule {
        rule: RuleLink,
        scope_name: String,
        field: String,
        disabled: bool,
    },
    Object {
        object: ObjectLink,
        scope_name: String,
        field: String,
    },
    /// Another place in the configuration.
    Setting {
        path: String,
        field: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ObjectDetail {
    pub object: ObjectLink,
    pub label: String,
    pub scope_name: String,
    pub value: String,
    pub tags: Vec<String>,
    pub description: Option<String>,
    pub unfolded: Unfolded,
    /// Addresses, ports, applications or sites it stands for in the end.
    pub covers: Vec<String>,
    /// How many addresses or applications these are for certain.
    pub cover_size: Option<f64>,
    /// It may stand for more, which only the firewall knows.
    pub cover_more: bool,
    /// What it held when it was read from the firewall.
    pub live_members: Option<Vec<String>>,
    pub used_by: Vec<UsedBy>,
    /// Objects that mean exactly the same.
    pub twins: Vec<ObjectLink>,
    /// Another definition that takes its place in the open device group.
    pub hidden_by: Option<ObjectLink>,
    pub written: AsWritten,
}

pub fn rule_link(e: &Estate, policy: PolicyKind, at: RuleRef) -> Option<(RuleLink, bool)> {
    let rb = e.rulebase(at.scope, at.section)?;
    let i = at.index as usize;
    let meta = match policy {
        PolicyKind::Security => &rb.security.get(i)?.meta,
        PolicyKind::Nat => &rb.nat.get(i)?.meta,
        PolicyKind::Pbf => &rb.pbf.get(i)?.meta,
        PolicyKind::Decryption => &rb.decryption.get(i)?.meta,
        _ => &rb.other.get(i)?.meta,
    };
    Some((RuleLink { policy, at, name: meta.name.0.to_string() }, meta.disabled))
}

fn used_by(e: &Estate, by: &Referrer, field: &str) -> Option<UsedBy> {
    let field = field.to_owned();
    Some(match by {
        Referrer::Rule { policy, rule } => {
            let (link, disabled) = rule_link(e, *policy, *rule)?;
            UsedBy::Rule { rule: link, scope_name: e.scope(rule.scope).name.to_string(), field, disabled }
        }
        Referrer::Object(key) => UsedBy::Object {
            object: ObjectLink::from(key),
            scope_name: e.scope(key.scope).name.to_string(),
            field,
        },
        Referrer::Config(node) => UsedBy::Setting { path: set_path(e.node(*node)?).join(" "), field },
    })
}

pub async fn get(call: &Call, q: ObjectQuestion) -> Result<ObjectDetail> {
    call.look(&q.on.clone(), move |l| {
        let e = l.view.estate;
        let key = key_of(&q.object)?;
        let gone = || Fault::missing(format!("There is no object called ‘{}’ here", key.name));
        let node = e.object_node(&key).ok_or_else(gone)?;
        // Members are listed below it. Everything else is told in full here.
        let shown = if key.kind.members().is_empty() { usize::MAX } else { 4 };
        let info = e.objects_with(key.scope, shown).into_iter().find(|o| o.key == key).ok_or_else(gone)?;
        // From its own scope, so that an override elsewhere does not hide it.
        let resolver = Resolver::new(e, key.scope);
        let one = std::slice::from_ref(&key.name);
        let (covers, cover_size, cover_more) = if ObjectKind::ADDRESSES.contains(&key.kind) {
            let mut m = resolver.addresses(one);
            let more = m.symbols.iter().any(|s| s.kind != SymbolKind::Missing);
            // What it is itself says nothing about what it covers.
            m.symbols.retain(|s| s.name != key.name);
            (m.describe(500), Some(m.ips.count()), more)
        } else if ObjectKind::SERVICES.contains(&key.kind) {
            (resolver.services(one).ports.describe(500), None, false)
        } else if ObjectKind::APPLICATIONS.contains(&key.kind) {
            let m = resolver.applications(one);
            let maybe: BTreeSet<&Name> = m.open_filters.iter().flat_map(|f| &f.maybe).collect();
            let maybe = maybe.into_iter().filter(|n| m.apps.binary_search(n).is_err());
            let all = names(&m.apps).into_iter().chain(maybe.map(|n| format!("{n} (perhaps)")));
            (all.collect(), Some(m.apps.len() as f64), !m.open_filters.is_empty())
        } else {
            (e.members(&key).map(names).unwrap_or_default(), None, false)
        };
        let members = |k: &ObjectKey| -> Option<Vec<&Name>> {
            let mut all: Vec<&Name> = e.members(k)?.iter().collect();
            all.sort();
            Some(all)
        };
        let own = members(&key);
        let same = |o: &ObjectInfo<'_>| {
            o.key != key
                && o.key.kind == key.kind
                && match key.kind {
                    ObjectKind::Address | ObjectKind::Service => o.value == info.value,
                    ObjectKind::AddressGroup
                    | ObjectKind::ServiceGroup
                    | ObjectKind::ApplicationGroup
                    | ObjectKind::UrlCategory => {
                        // Those that go by tags have no members, but a filter.
                        members(&o.key) == own && (own.is_some() || o.value == info.value)
                    }
                    _ => false,
                }
        };
        let twins = e.scopes.iter().flat_map(|s| e.objects(s.id)).filter(same);
        let twins = twins.map(|o| ObjectLink::from(&o.key)).collect();
        let seen = e.locate(l.view.scope, &[key.kind], &key.name);
        let uses = l.model.xref().usages(&key);
        Ok(ObjectDetail {
            object: q.object,
            label: key.kind.label().to_owned(),
            scope_name: e.scope(key.scope).name.to_string(),
            value: info.value,
            tags: names(info.tags),
            description: info.description.map(ToString::to_string),
            unfolded: Unfolded::of(&resolver.expand_object(&key)),
            covers,
            cover_size,
            cover_more,
            live_members: l.model.lists.iter().find(|x| *x.name == *key.name).map(|x| x.members.clone()),
            used_by: uses.iter().filter_map(|u| used_by(e, &u.by, u.field)).collect(),
            twins,
            hidden_by: seen.filter(|k| *k != key).map(|k| ObjectLink::from(&k)),
            written: AsWritten::of(e, e.node(node)),
        })
    })
    .await
}

// ---------------------------------------------------------- broken and same ---

/// A name nothing defines.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BrokenName {
    pub name: String,
    pub used_by: UsedBy,
}

/// Objects that mean the same.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Twins {
    pub label: String,
    pub value: String,
    pub objects: Vec<ObjectLink>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ObjectReview {
    pub broken: Vec<BrokenName>,
    pub twins: Vec<Twins>,
    pub unused: u32,
    pub total: u32,
}

pub async fn review(call: &Call, on: On) -> Result<ObjectReview> {
    call.look(&on, |l| {
        let e = l.view.estate;
        let xref = l.model.xref();
        let mut same: FxHashMap<(ObjectKind, String), Vec<ObjectLink>> = FxHashMap::default();
        let (mut total, mut unused) = (0, 0);
        for scope in &e.scopes {
            for o in e.objects(scope.id) {
                total += 1;
                unused += u32::from(!xref.is_live(&o.key));
                if matches!(o.key.kind, ObjectKind::Address | ObjectKind::Service) && !o.value.is_empty() {
                    same.entry((o.key.kind, o.value)).or_default().push(ObjectLink::from(&o.key));
                }
            }
        }
        let mut twins: Vec<Twins> = same
            .into_iter()
            .filter(|(_, list)| list.len() > 1)
            .map(|((kind, value), objects)| Twins { label: kind.label().to_owned(), value, objects })
            .collect();
        twins.sort_by(|a, b| b.objects.len().cmp(&a.objects.len()).then_with(|| a.value.cmp(&b.value)));
        let broken = xref.unresolved().iter().filter_map(|u| {
            Some(BrokenName { name: u.name.to_string(), used_by: used_by(e, &u.by, u.field)? })
        });
        Ok(ObjectReview { broken: broken.collect(), twins, unused, total })
    })
    .await
}

// ----------------------------------------------------------- where is this ---

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WhereIs {
    pub on: On,
    /// An address, a network or a range.
    pub address: String,
}

/// An interface or route that leads to an address.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "AddressPlace")]
pub struct Place {
    pub device: String,
    pub serial: String,
    pub router: String,
    pub interface: Option<String>,
    pub zone: Option<String>,
    /// The network it belongs to there.
    pub network: String,
    /// Directly connected, or by which kind of route.
    pub how: String,
    pub gateway: Option<String>,
    /// The device itself has this address.
    pub own: bool,
    /// Only the default route leads there, so this is not where it is.
    pub by_default: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Holder {
    pub object: ObjectLink,
    pub label: String,
    pub value: String,
    /// How many addresses it covers. The narrower, the more it says.
    pub size: f64,
    pub uses: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Whereabouts {
    pub address: String,
    /// It is more than one address, so something can concern a part of it.
    pub several: bool,
    /// Where each firewall sends it, or parts of it. Default routes are only
    /// named where nothing else leads to it.
    pub places: Vec<Place>,
    pub more_places: u32,
    /// Objects that contain all of it, the narrowest first.
    pub objects: Vec<Holder>,
    /// Wider ones that are not listed.
    pub more_objects: u32,
    /// Objects with a part of it.
    pub parts: Vec<Holder>,
    pub more_parts: u32,
    /// Rules that name it, or something that contains it, as source.
    pub as_source: Vec<RuleLink>,
    pub as_destination: Vec<RuleLink>,
    /// Rules that name only a part of it.
    pub in_part: Vec<RuleLink>,
    /// Rules that match it only because they match every address.
    pub by_any: u32,
}

/// How much of an address or network one side of a rule names.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Named {
    Not,
    /// Only because it takes every address.
    ByAny,
    InPart,
    Whole,
}

/// Of each list about an address, so many entries are told.
const MOST: usize = 200;

fn places(e: &Estate, ips: &IpSet) -> Vec<Place> {
    let (mut known, mut by_default) = (Vec::new(), Vec::new());
    for d in &e.devices {
        let Some(network) = d.network.map(|n| e.network(n)) else { continue };
        let fib = Fib::from_config(network);
        for (router, table) in &fib.tables {
            for (route, part) in table.split(ips) {
                let Some(ip) = part.sample() else { continue };
                let egress = fib.follow(router, route, ip).egress;
                let mut how = format!("{:?}", route.source).to_lowercase();
                let (name, gateway) = match egress {
                    Egress::Interface { name, gateway } => (Some(name), gateway),
                    Egress::Discarded => {
                        how += ", dropped";
                        (None, None)
                    }
                    Egress::Unclear | Egress::NoRoute => (route.interface.clone(), None),
                };
                let interface = name.as_ref().and_then(|n| network.interface(n));
                let alone = ips.count() == 1.0;
                let list = if route.is_wide() { &mut by_default } else { &mut known };
                list.push(Place {
                    device: d.label().to_string(),
                    serial: d.serial.to_string(),
                    router: router.to_string(),
                    zone: interface.and_then(|i| i.zone.as_ref()).map(ToString::to_string),
                    own: alone && interface.is_some_and(|i| i.addresses.iter().any(|(a, _)| *a == ip)),
                    interface: name.map(|n| n.to_string()),
                    network: route.prefix.to_string(),
                    how,
                    gateway: gateway.map(|g| g.to_string()),
                    by_default: route.is_wide(),
                });
            }
        }
    }
    // A default route says nothing about where an address is.
    let mut out = if known.is_empty() { by_default } else { known };
    out.sort_by(|a, b| {
        let far = |p: &Place| p.how != "connected";
        (far(a), &a.device, &a.router).cmp(&(far(b), &b.device, &b.router))
    });
    out
}

pub async fn where_is(call: &Call, q: WhereIs) -> Result<Whereabouts> {
    call.look(&q.on.clone(), move |l| {
        let e = l.view.estate;
        let ips = IpSet::parse(q.address.trim()).map_err(|e| Fault::input(e.to_string()))?;
        let resolver = Resolver::new(e, l.view.scope);
        let xref = l.model.xref();
        let (mut objects, mut parts): (Vec<Holder>, Vec<Holder>) = (Vec::new(), Vec::new());
        let scopes: Vec<ScopeId> = if e.kind == EstateKind::Panorama {
            e.scopes.iter().map(|s| s.id).collect()
        } else {
            e.lineage(l.view.scope)
        };
        for scope in scopes {
            let own = Resolver::new(e, scope);
            let objects_here = &e.scope(scope).objects;
            let fits = |s: &IpSet| (!s.is_any() && ips.overlaps(s)).then(|| (ips.is_subset(s), s.count()));
            let direct = objects_here.addresses.iter().filter_map(|a| match &a.value {
                AddressValue::Ip(s) => Some((ObjectKind::Address, &a.name, fits(s)?)),
                _ => None,
            });
            let groups = objects_here.address_groups.iter().filter_map(|g| {
                let s = own.addresses(std::slice::from_ref(&g.name)).ips;
                Some((ObjectKind::AddressGroup, &g.name, fits(&s)?))
            });
            let infos = e.objects(scope);
            for (kind, name, (whole, size)) in direct.chain(groups) {
                let key = ObjectKey { kind, scope, name: name.clone() };
                let value = infos.iter().find(|o| o.key == key).map(|o| o.value.clone()).unwrap_or_default();
                let uses = xref.usages(&key).len() as u32;
                let list = if whole { &mut objects } else { &mut parts };
                list.push(Holder {
                    object: ObjectLink::from(&key),
                    label: kind.label().to_owned(),
                    value,
                    size,
                    uses,
                });
            }
        }
        for list in [&mut objects, &mut parts] {
            list.sort_by(|a, b| a.size.total_cmp(&b.size).then_with(|| a.object.name.cmp(&b.object.name)));
        }
        let side = |list: &[Name], negated: bool| {
            let m = resolver.addresses(list);
            match (m.any || m.ips.is_whole_family(), negated) {
                (true, false) => Named::ByAny,
                (true, true) => Named::Not,
                (false, _) => {
                    let set = if negated { m.ips.complement() } else { m.ips };
                    match (ips.is_subset(&set), ips.overlaps(&set)) {
                        (true, _) => Named::Whole,
                        (false, true) => Named::InPart,
                        (false, false) => Named::Not,
                    }
                }
            }
        };
        let (mut as_source, mut as_destination, mut in_part) = (Vec::new(), Vec::new(), Vec::new());
        let mut by_any = 0;
        for (i, r) in l.view.rules.iter().enumerate() {
            let Some(link) = l.link(i) else { continue };
            let on = &r.rule.on;
            let source = side(&on.source, on.negate_source);
            let destination = side(&on.destination, on.negate_destination);
            if source == Named::Whole {
                as_source.push(link.clone());
            }
            if destination == Named::Whole {
                as_destination.push(link.clone());
            }
            match source.max(destination) {
                Named::InPart => in_part.push(link),
                Named::ByAny => by_any += 1,
                Named::Whole | Named::Not => {}
            }
        }
        let mut places = places(e, &ips);
        let more = |n: usize| n.saturating_sub(MOST) as u32;
        let (more_places, more_objects, more_parts) =
            (more(places.len()), more(objects.len()), more(parts.len()));
        places.truncate(MOST);
        objects.truncate(MOST);
        parts.truncate(MOST);
        Ok(Whereabouts {
            address: ips.describe(3).join(", "),
            several: ips.count() > 1.0,
            places,
            more_places,
            objects,
            more_objects,
            parts,
            more_parts,
            as_source,
            as_destination,
            in_part,
            by_any,
        })
    })
    .await
}

/// The kinds of objects there are, with their names.
pub async fn kinds(_: &Call, _: Nothing) -> Result<Vec<(String, String)>> {
    use vertex_estate::ProfileKind;
    let plain = [
        ObjectKind::Address,
        ObjectKind::AddressGroup,
        ObjectKind::Service,
        ObjectKind::ServiceGroup,
        ObjectKind::Application,
        ObjectKind::ApplicationGroup,
        ObjectKind::ApplicationFilter,
        ObjectKind::ExternalList,
        ObjectKind::UrlCategory,
        ObjectKind::Region,
        ObjectKind::Schedule,
        ObjectKind::Tag,
        ObjectKind::ProfileGroup,
        ObjectKind::LogForwarding,
    ];
    let profiles = ProfileKind::INSPECTION.iter().map(|k| ObjectKind::Profile(*k));
    Ok(plain.into_iter().chain(profiles).map(|k| (k.slug().to_owned(), k.label().to_owned())).collect())
}
