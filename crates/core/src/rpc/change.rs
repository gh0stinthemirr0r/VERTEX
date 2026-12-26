//! Changes: what one did, what one would do, and carrying one out.

use super::guards::{self, GuardResult};
use crate::app::{App, Call};
use crate::deeds::{Deed, Turn};
use crate::fault::{Fault, FaultKind, Result};
use crate::links::SourceKind;
use crate::models::{LiveList, Model, On, TargetRef};
use rayon::prelude::*;
use rustc_hash::{FxHashMap, FxHashSet};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;
use ts_rs::TS;
use vertex_engine::cleanup::rule_node;
use vertex_engine::{
    Answer, Aside, Asked, Classifier, CleanupOptions, CleanupPlan, CleanupReason, Comparison, Context, Cube,
    EffectChange, Extent, Flow, Observation, Policy, PolicyRule, PolicyView, Question, Region, RuleLink,
    Share, Shares, Space, Target, beside, compare as differences, compare_within, compile, compile_with,
    judge_all, plan_cleanup, shares, sift,
};
use vertex_estate::{
    Action, Catalog, Estate, EstateKind, Inspection, Name, Name0, Resolver, RuleRef, ScopeId, ScopeKind,
    Section, SecurityRule, quote, set_commands,
};
use vertex_net::{ProtoPort, ServiceSet, plural, proto_name, proto_number};
use vertex_panos::logs::{LogEntry, LogKind, LogQuery};
use vertex_panos::read::Uncommitted;
use vertex_panos::{Access, Client, JobStatus, Refusal, Step};
use vertex_xml::{ChangeKind, Detail, Doc, NodeRef, escape, xpath_literal};

// ----------------------------------------------------------------- compare ---

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Edit {
    Added,
    Removed,
    Changed,
    Moved,
}

/// One difference in the text of a configuration.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ConfigChange {
    pub edit: Edit,
    /// Policy, objects, network and so on.
    pub area: String,
    /// The rule, object or other named thing it belongs to.
    pub owner: String,
    /// The part of it that changed. Empty when all of it did.
    pub field: String,
    pub before: Option<String>,
    pub after: Option<String>,
    /// Members a list gained and lost.
    pub added: Vec<String>,
    pub removed: Vec<String>,
    pub line_before: Option<u32>,
    pub line_after: Option<u32>,
}

/// Traffic that is treated differently, by the rules responsible.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TrafficRow {
    pub kind: EffectChange,
    pub before: Option<RuleLink>,
    pub before_name: String,
    pub before_action: Option<Action>,
    pub after: Option<RuleLink>,
    pub after_name: String,
    pub after_action: Option<Action>,
    pub regions: Vec<Region>,
    pub more: u32,
}

/// What a change means for the traffic of one place.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PolicyChange {
    pub name: String,
    pub target: TargetRef,
    /// The security rules treat every session as before. Proven, not sampled.
    pub equivalent: bool,
    pub complete: bool,
    pub touched_before: u32,
    pub touched_after: u32,
    pub rows: Vec<TrafficRow>,
}

/// Things besides security rules that differ and can change what happens to
/// traffic. They were not compared session by session.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AlsoChanged {
    /// Their kind, such as "NAT rules".
    pub what: String,
    pub names: Vec<String>,
    /// How many there are beyond these.
    pub more: u32,
    /// The places where they count.
    pub places: Vec<String>,
}

/// An external list or dynamic group with other members than before.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ListChange {
    pub name: String,
    pub added: Vec<String>,
    pub removed: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Compared {
    pub before: vertex_store::Snapshot,
    pub after: vertex_store::Snapshot,
    /// What the two were read from.
    pub before_name: String,
    pub after_name: String,
    pub changes: Vec<ConfigChange>,
    /// Changes beyond those listed.
    pub more: u32,
    pub policies: Vec<PolicyChange>,
    pub also: Vec<AlsoChanged>,
    pub lists: Vec<ListChange>,
    /// Guardrails that hold no longer or again, and those that are broken.
    pub guards: Vec<GuardResult>,
    /// Places that exist on one side only.
    pub gone: Vec<String>,
    pub new: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct CompareRequest {
    pub before: On,
    pub after: On,
    /// Every device group or virtual system, not just the one that is open.
    pub everywhere: bool,
    /// Every change with every name in it, for a file that others work with.
    #[serde(default)]
    pub whole: Option<bool>,
}

/// How much of a comparison is spelled out on a screen.
const LISTED: usize = 5000;
const REGIONS: usize = 40;
const NAMED: usize = 20;

fn area(node: NodeRef<'_>) -> &'static str {
    let mut chain = vec![node];
    while let Some(p) = chain.last().and_then(|n| n.parent()) {
        chain.push(p);
    }
    let mut fallback = "Other";
    for n in chain.iter().rev() {
        match n.tag() {
            "rulebase" | "pre-rulebase" | "post-rulebase" => return "Policy",
            "network" | "zone" | "import" => return "Network",
            "profiles" | "profile-group" => return "Security profiles",
            "address" | "address-group" | "service" | "service-group" | "application"
            | "application-group" | "application-filter" | "tag" | "schedule" | "external-list"
            | "region" | "dynamic-user-group" => {
                return "Objects";
            }
            "log-settings" => return "Logging",
            "certificate" | "ssl-tls-service-profile" => return "Certificates",
            "deviceconfig"
            | "mgt-config"
            | "authentication-profile"
            | "server-profile"
            | "setting"
            | "certificate-profile"
            | "global-protect" => return "Device",
            "template" | "template-stack" => fallback = "Templates",
            "device-group" => fallback = "Device groups",
            _ => {}
        }
    }
    fallback
}

/// The nearest named thing around a node, and the way from there.
fn owner(node: NodeRef<'_>) -> (String, String) {
    let mut inside = Vec::new();
    let mut at = node;
    loop {
        if at.name().is_some() {
            inside.reverse();
            return (at.path(), inside.join(" "));
        }
        inside.push(at.tag().to_owned());
        match at.parent() {
            Some(p) => at = p,
            None => return (node.path(), String::new()),
        }
    }
}

fn cut(text: String) -> String {
    const LONGEST: usize = 20_000;
    if text.len() <= LONGEST {
        return text;
    }
    let mut end = LONGEST;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    let more = text[end..].chars().count();
    format!("{}\n… and {}", &text[..end], plural(more, "more character", "more characters"))
}

/// Whether this is a list with nothing in it. Deleting the last entry of a
/// list leaves one behind, and that is not a change worth showing.
fn says_nothing(n: NodeRef<'_>) -> bool {
    const LISTS: [&str; 29] = [
        "address",
        "address-group",
        "service",
        "service-group",
        "application",
        "application-group",
        "application-filter",
        "tag",
        "schedule",
        "external-list",
        "region",
        "dynamic-user-group",
        "profiles",
        "profile-group",
        "log-settings",
        "rulebase",
        "pre-rulebase",
        "post-rulebase",
        "security",
        "nat",
        "decryption",
        "pbf",
        "application-override",
        "authentication",
        "qos",
        "dos",
        "default-security-rules",
        "rules",
        "devices",
    ];
    LISTS.contains(&n.tag())
        && n.name().is_none()
        && n.text().trim().is_empty()
        && n.children().all(says_nothing)
}

fn in_a_rule(node: NodeRef<'_>) -> bool {
    std::iter::successors(node.parent(), NodeRef::parent).any(|p| p.tag() == "rules")
}

fn config_changes(before: &Doc, after: &Doc, whole: bool) -> (Vec<ConfigChange>, u32) {
    let cut = |text: String| if whole { text } else { cut(text) };
    let most = if whole { usize::MAX } else { LISTED };
    let mut all = vertex_xml::diff(before.root(), after.root());
    all.retain(|c| {
        let only = match (c.before.and_then(|n| before.node(n)), c.after.and_then(|n| after.node(n))) {
            (Some(n), None) | (None, Some(n)) => n,
            _ => return true,
        };
        !says_nothing(only) || in_a_rule(only)
    });
    let more = all.len().saturating_sub(most) as u32;
    let list = all.into_iter().take(most).filter_map(|c| {
        let old = c.before.and_then(|n| before.node(n));
        let new = c.after.and_then(|n| after.node(n));
        let at = new.or(old)?;
        let (owner, field) = owner(at);
        let edit = match c.kind {
            ChangeKind::Added => Edit::Added,
            ChangeKind::Removed => Edit::Removed,
            ChangeKind::Modified => Edit::Changed,
            ChangeKind::Moved => Edit::Moved,
        };
        let (mut was, mut is, mut added, mut removed) = (None, None, Vec::new(), Vec::new());
        match c.detail {
            Detail::Subtree => {
                was = old.map(|n| cut(n.to_xml()));
                is = new.map(|n| cut(n.to_xml()));
            }
            Detail::Value { before, after } => (was, is) = (Some(before), Some(after)),
            Detail::Members { added: a, removed: r } => (added, removed) = (a, r),
            Detail::Position { before, after } => {
                (was, is) =
                    (Some(format!("position {}", before + 1)), Some(format!("position {}", after + 1)));
            }
        }
        Some(ConfigChange {
            edit,
            area: area(at).to_owned(),
            owner,
            field,
            before: was,
            after: is,
            added,
            removed,
            line_before: old.map(|n| n.line()),
            line_after: new.map(|n| n.line()),
        })
    });
    (list.collect(), more)
}

impl PolicyChange {
    /// What is different for traffic, in words.
    fn of(
        found: &Comparison,
        [before, after]: [&PolicyView<'_>; 2],
        space: &Space,
        (name, target): (String, TargetRef),
        whole: bool,
    ) -> Self {
        let Extent { regions, names } =
            if whole { Extent::WHOLE } else { Extent { regions: REGIONS, ..Extent::SCREEN } };
        let link = |v: &PolicyView<'_>, i: Option<usize>| {
            let r = i.and_then(|i| v.rules.get(i))?;
            let at = r.at?;
            Some(RuleLink { policy: vertex_estate::PolicyKind::Security, at, name: r.name().to_string() })
        };
        let named = |v: &PolicyView<'_>, i: Option<usize>| {
            let r = i.and_then(|i| v.rules.get(i));
            r.map_or_else(|| "no rule".to_owned(), |r| r.name().to_string())
        };
        let action =
            |v: &PolicyView<'_>, i: Option<usize>| i.and_then(|i| v.rules.get(i)).map(|r| r.rule.action);
        let rows = found.changes.iter().map(|c| TrafficRow {
            kind: c.kind,
            before: link(before, c.before),
            before_name: named(before, c.before),
            before_action: action(before, c.before),
            after: link(after, c.after),
            after_name: named(after, c.after),
            after_action: action(after, c.after),
            regions: c.regions.iter().take(regions).map(|r| Region::of(r, space, names)).collect(),
            more: c.regions.len().saturating_sub(regions) as u32,
        });
        Self {
            name,
            target,
            equivalent: found.is_equivalent(),
            complete: found.complete,
            touched_before: found.touched.0 as u32,
            touched_after: found.touched.1 as u32,
            rows: rows.collect(),
        }
    }
}

/// Places whose policy is worth comparing: those with firewalls of their own,
/// and those with nothing below them. Rules from further up are part of both.
fn places(m: &Model) -> Vec<String> {
    let e = &m.estate;
    let kind = if e.kind == EstateKind::Panorama { ScopeKind::DeviceGroup } else { ScopeKind::Vsys };
    let own = |s: ScopeId| e.devices.iter().any(|d| d.bindings.iter().any(|(_, b)| *b == s));
    let above = |s: ScopeId| e.scopes.iter().any(|c| c.parent == Some(s));
    let of = e.scopes.iter().filter(|s| s.kind == kind && (own(s.id) || !above(s.id)));
    of.map(|s| s.name.to_string()).collect()
}

/// Firewalls of a Panorama that are not where they were.
#[derive(Default)]
struct Moves {
    /// Those that take their rules from another place than before.
    elsewhere: Vec<(String, TargetRef)>,
    gone: Vec<String>,
    new: Vec<String>,
}

fn moves(before: &Estate, after: &Estate) -> Moves {
    let mut out = Moves::default();
    if before.kind != EstateKind::Panorama || after.kind != EstateKind::Panorama {
        return out;
    }
    let every = |e: &Estate| -> Vec<(String, String, String, String)> {
        let of = |d: &vertex_estate::Device| {
            let several = d.bindings.len() > 1;
            let label = |v: &str| if several { format!("{} {v}", d.label()) } else { d.label().to_string() };
            let one = |(v, s): &(Name, ScopeId)| {
                (d.serial.to_string(), v.to_string(), label(v), e.scope(*s).name.to_string())
            };
            d.bindings.iter().map(one).collect::<Vec<_>>()
        };
        e.devices.iter().flat_map(of).collect()
    };
    let (old, now) = (every(before), every(after));
    for (serial, vsys, label, place) in &now {
        match old.iter().find(|(s, v, ..)| s == serial && v == vsys) {
            Some((.., was)) if was != place => {
                let target = TargetRef::Device { serial: serial.clone(), vsys: vsys.clone() };
                out.elsewhere.push((format!("{label}, which was in {was} and is in {place}"), target));
            }
            Some(_) => {}
            None => out.new.push(format!("{label} in {place}")),
        }
    }
    let left = old.iter().filter(|(s, v, ..)| !now.iter().any(|(t, w, ..)| s == t && v == w));
    out.gone.extend(left.map(|(.., label, place)| format!("{label} in {place}")));
    out
}

fn list_changes(before: &[LiveList], after: &[LiveList]) -> Vec<ListChange> {
    let mut out = Vec::new();
    for a in after {
        let Some(b) = before.iter().find(|b| b.name == a.name && b.kind == a.kind) else { continue };
        let (old, new): (FxHashSet<&str>, FxHashSet<&str>) =
            (b.members.iter().map(String::as_str).collect(), a.members.iter().map(String::as_str).collect());
        let only = |x: &FxHashSet<&str>, y: &FxHashSet<&str>| {
            let mut v: Vec<String> = x.difference(y).map(|s| (*s).to_owned()).collect();
            v.sort();
            v
        };
        let (added, removed) = (only(&new, &old), only(&old, &new));
        if !added.is_empty() || !removed.is_empty() {
            out.push(ListChange { name: a.name.clone(), added, removed });
        }
    }
    out
}

/// The place that is open, with the name people know it by.
pub(crate) fn place(m: &Model, t: Option<&TargetRef>) -> Result<(String, TargetRef)> {
    let e = &m.estate;
    Ok(match m.target(t)? {
        vertex_engine::Target::Scope(s) => {
            let n = e.scope(s).name.to_string();
            (n.clone(), TargetRef::Scope { name: n })
        }
        vertex_engine::Target::Device { device, vsys } => {
            let d = e.device(device);
            let t = TargetRef::Device { serial: d.serial.to_string(), vsys: vsys.to_string() };
            (format!("{} {vsys}", d.label()), t)
        }
    })
}

pub(crate) fn all_places(m: &Model) -> Vec<(String, TargetRef)> {
    places(m).into_iter().map(|n| (n.clone(), TargetRef::Scope { name: n })).collect()
}

/// The place that is open, or each one of the configuration, by name.
pub(crate) async fn each_place(call: &Call, on: &On, everywhere: bool) -> Result<Vec<(String, On)>> {
    let m = call.app.model(on).await?;
    let all = if everywhere { all_places(&m) } else { vec![place(&m, on.target.as_ref())?] };
    let at = |(name, target)| (name, On { target: Some(target), ..on.clone() });
    Ok(all.into_iter().map(at).collect())
}

/// Compares two configurations: what was written differently, and what that
/// means for traffic. With `whole`, nothing in it is shortened.
fn compare_models(
    call: &Call,
    before: &Arc<Model>,
    after: &Arc<Model>,
    q: &CompareRequest,
    whole: bool,
) -> Result<Compared> {
    let (changes, more) = config_changes(&before.estate.doc, &after.estate.doc, whole);
    let (mut gone, mut new) = (Vec::new(), Vec::new());
    let mut pairs: Vec<(String, TargetRef, TargetRef)> = Vec::new();
    if q.everywhere {
        let (old, now) = (places(before), places(after));
        gone.extend(old.iter().filter(|n| after.estate.scope_named(n).is_none()).cloned());
        new.extend(now.iter().filter(|n| before.estate.scope_named(n).is_none()).cloned());
        for n in now.into_iter().filter(|n| before.estate.scope_named(n).is_some()) {
            let t = TargetRef::Scope { name: n.clone() };
            pairs.push((n, t.clone(), t));
        }
        let moves = moves(&before.estate, &after.estate);
        gone.extend(moves.gone);
        new.extend(moves.new);
        pairs.extend(moves.elsewhere.into_iter().map(|(n, t)| (n, t.clone(), t)));
    } else {
        let (_, old) = place(before, q.before.target.as_ref())?;
        let (n, now) = place(after, q.after.target.as_ref())?;
        pairs.push((n, old, now));
    }
    let total = pairs.len();
    let done = std::sync::atomic::AtomicUsize::new(0);
    let rails = guards::saved(&call.app)?;
    let guards = if rails.is_empty() {
        Vec::new()
    } else {
        let was: Vec<_> = pairs.iter().map(|(n, old, _)| (n.clone(), old.clone())).collect();
        let is: Vec<_> = pairs.iter().map(|(n, _, now)| (n.clone(), now.clone())).collect();
        guards::compare(
            &guards::check_model(before, &was, &rails, whole),
            guards::check_model(after, &is, &rails, whole),
        )
    };
    // Without a single difference there is nothing to prove.
    let same = changes.is_empty() && before.estate.kind == after.estate.kind && q.everywhere;
    let found: Vec<(PolicyChange, Vec<Aside>)> = pairs
        .into_par_iter()
        .filter(|_| !same)
        .filter_map(|(name, old, now)| {
            let a = before.target(Some(&old)).ok()?;
            let b = after.target(Some(&now)).ok()?;
            let a = PolicyView::new(&before.estate, &a)?;
            let b = PolicyView::new(&after.estate, &b)?;
            // Lists as they are now, so that only the change itself shows.
            let mut context = after.context.clone();
            for (k, v) in &before.context.resolved {
                context.resolved.entry(k.clone()).or_insert_with(|| v.clone());
            }
            let (space, p) = compile(&[&a, &b], &context);
            let found = differences(&p[0], &p[1], &space);
            let out = PolicyChange::of(&found, [&a, &b], &space, (name, now), whole);
            let n = done.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
            call.progress(n, Some(total), out.name.clone());
            Some((out, beside(&a, &b, whole)))
        })
        .collect();
    // What is shared changes in many places at once, but is worth one line.
    let mut also: BTreeMap<Aside, Vec<String>> = BTreeMap::new();
    for (p, asides) in &found {
        for a in asides {
            also.entry(a.clone()).or_default().push(p.name.clone());
        }
    }
    let also = also.into_iter().map(|(Aside { what, mut names }, places)| {
        let most = if whole { usize::MAX } else { NAMED };
        let more = names.len().saturating_sub(most) as u32;
        names.truncate(most);
        AlsoChanged { what, names, more, places }
    });
    let policies = found.into_iter().map(|(p, _)| p).collect();
    let name =
        |m: &Model| call.source(&m.snapshot.source).map_or_else(|_| m.snapshot.source.clone(), |s| s.name);
    Ok(Compared {
        before: before.snapshot.clone(),
        after: after.snapshot.clone(),
        before_name: name(before),
        after_name: name(after),
        changes,
        more,
        policies,
        also: also.collect(),
        lists: list_changes(&before.lists, &after.lists),
        guards,
        gone,
        new,
    })
}

pub async fn compare(call: &Call, q: CompareRequest) -> Result<Compared> {
    let whole = q.whole.unwrap_or_default();
    compare_with(call, q, whole).await
}

/// The same for a file, where with `whole` nothing is shortened.
pub(crate) async fn compare_with(call: &Call, q: CompareRequest, whole: bool) -> Result<Compared> {
    let before = call.app.model(&q.before).await?;
    let after = call.app.model(&q.after).await?;
    let own = call.clone();
    call.work(move || compare_models(&own, &before, &after, &q, whole)).await
}

// ------------------------------------------------------------- logged data ---

/// A kind of session that was logged.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Logged {
    pub vsys: Option<String>,
    pub from: String,
    pub to: String,
    pub source: IpAddr,
    pub destination: IpAddr,
    pub protocol: u8,
    pub port: u16,
    pub application: String,
    pub user: Option<String>,
    pub category: Option<String>,
    pub rule: String,
}

/// Sessions from traffic logs, with alike ones counted together.
#[derive(Default)]
pub struct Sessions {
    pub list: FxHashMap<Logged, u64>,
    pub total: u32,
    pub oldest: Option<String>,
    pub newest: Option<String>,
}

/// The virtual system an entry is from, `vsys2` or only its number.
fn system_of(e: &LogEntry) -> Option<String> {
    let v = e.get("vsys").filter(|v| !v.is_empty())?;
    Some(if v.bytes().all(|b| b.is_ascii_digit()) { format!("vsys{v}") } else { v.to_owned() })
}

fn logged(e: &LogEntry) -> Option<Logged> {
    let text = |k: &str| e.get(k).filter(|v| !v.is_empty()).map(str::to_owned);
    let protocol = e.get("proto")?;
    Some(Logged {
        vsys: system_of(e),
        from: text("from")?,
        to: text("to")?,
        source: e.get("src")?.parse().ok()?,
        destination: e.get("dst")?.parse().ok()?,
        protocol: protocol.parse().ok().or_else(|| proto_number(protocol))?,
        port: e.number("dport") as u16,
        application: text("app").unwrap_or_default(),
        user: text("srcuser"),
        category: text("category").filter(|c| c != "any"),
        rule: text("rule").unwrap_or_default(),
    })
}

/// How far a search in a log got.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Searched {
    /// There were as many sessions as wanted. Older ones were not looked at.
    Enough,
    /// Everything the log holds.
    All,
    /// The firewall was not ready in time.
    Cut,
}

impl Sessions {
    /// Reads up to `limit` sessions from one firewall, the newest first, and
    /// only those of the virtual systems that are named.
    pub async fn read(
        &mut self,
        call: &Call,
        device: &str,
        systems: &[String],
        filter: &str,
        limit: u32,
        progress: impl Fn(u32),
    ) -> Result<Searched> {
        const PAGE: u32 = 5000;
        const PATIENCE: Duration = Duration::from_secs(300);
        let mut skip = 0;
        while skip < limit {
            let wanted = PAGE.min(limit - skip);
            progress(self.total);
            let query = LogQuery { kind: LogKind::Traffic, filter: filter.to_owned(), limit: wanted, skip };
            let page = call.ask(device, async |c| c.search_log(&query, false, PATIENCE).await).await?;
            let got = page.entries.len() as u32;
            let other =
                |s: &Logged| !systems.is_empty() && s.vsys.as_ref().is_some_and(|v| !systems.contains(v));
            // A session can be logged at its start as well as at its end.
            for e in page.entries.iter().filter(|e| e.get("subtype") != Some("start")) {
                if let Some(s) = logged(e).filter(|s| !other(s)) {
                    *self.list.entry(s).or_default() += 1;
                    self.total += 1;
                }
            }
            let time = |e: Option<&LogEntry>| e.and_then(|e| e.get("receive_time")).map(str::to_owned);
            if let Some(t) = time(page.entries.first()).filter(|t| self.newest.as_ref().is_none_or(|n| t > n))
            {
                self.newest = Some(t);
            }
            if let Some(t) = time(page.entries.last()).filter(|t| self.oldest.as_ref().is_none_or(|n| t < n))
            {
                self.oldest = Some(t);
            }
            skip += got;
            if !page.complete {
                return Ok(Searched::Cut);
            }
            if got < wanted {
                return Ok(Searched::All);
            }
        }
        Ok(Searched::Enough)
    }

    /// Adds those of another firewall.
    pub fn add(&mut self, more: Self) {
        for (s, n) in more.list {
            *self.list.entry(s).or_default() += n;
        }
        self.total += more.total;
        self.oldest = self.oldest.take().into_iter().chain(more.oldest).min();
        self.newest = self.newest.take().into_iter().chain(more.newest).max();
    }

    pub fn observations(self) -> Vec<Observation> {
        let one = |(s, sessions): (Logged, u64)| Observation {
            from: s.from,
            to: s.to,
            source: s.source,
            destination: s.destination,
            protocol: s.protocol,
            port: s.port,
            application: s.application,
            user: s.user,
            sessions,
        };
        self.list.into_iter().map(one).collect()
    }
}

// ------------------------------------------------------------------ replay ---

/// What logged sessions are held against.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum Trial {
    /// Two configurations.
    Between { before: On, after: On },
    /// One configuration with and without the rule somebody asks for. With
    /// `extend`, this rule is given what it lacks for that instead.
    Wish {
        wish: Box<Wish>,
        #[serde(default)]
        extend: Option<RuleRef>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ReplayRequest {
    pub trial: Trial,
    /// The firewall whose logs to use.
    pub device: String,
    pub filter: String,
    pub sessions: u32,
}

/// Logged sessions that would now be decided by another rule.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Replayed {
    pub before_name: String,
    pub before_action: Option<Action>,
    pub after_name: String,
    pub after_action: Option<Action>,
    pub sessions: f64,
    /// How many addresses and users they are from, and how many addresses they
    /// go to.
    pub sources: u32,
    pub users: u32,
    pub destinations: u32,
    /// Sessions of this kind, in words, the most frequent first.
    pub examples: Vec<(String, f64)>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Replay {
    pub sessions: f64,
    /// Sessions the change treats exactly as before, and the rules that do.
    pub same: f64,
    pub kept: Vec<Replayed>,
    /// Sessions between zones that only the log knows. They are not judged.
    pub strange: f64,
    /// Sessions whose rule depends on something not known here.
    pub unsure: f64,
    /// Sessions where the rule in the log is the one worked out here.
    pub agrees: f64,
    pub different: Vec<Replayed>,
    /// Sessions a new or changed rule may decide otherwise. The log does not
    /// tell, for example because the application was never found out.
    pub perhaps: Vec<Replayed>,
    pub oldest: Option<String>,
    pub newest: Option<String>,
    pub searched: Searched,
    /// The time of the oldest entry in the log, if all of it was searched.
    pub since: Option<String>,
}

fn session_text(s: &Logged) -> String {
    let user = s.user.as_ref().map(|u| format!(" by {u}")).unwrap_or_default();
    let port = if s.port > 0 {
        format!(":{}/{}", s.port, proto_name(s.protocol))
    } else {
        format!(" {}", proto_name(s.protocol))
    };
    format!("{} → {}{port} {}{user}", s.source, s.destination, s.application)
}

/// How a rule on one side relates to the rule of the same name on the other.
#[derive(Clone, Copy)]
enum Twin {
    /// It matches the same sessions.
    Same(usize),
    /// It matches all of them, and others.
    Wider(usize),
    None,
}

impl Twin {
    fn of(before: &Policy, after: &Policy, i: usize, j: usize, space: &Space) -> Self {
        let (Some(b), Some(a)) = (before.rules.get(i), after.rules.get(j)) else { return Self::None };
        if b.cubes == a.cubes {
            return Self::Same(i);
        }
        let inside = |c: &Cube| a.cubes.iter().any(|w| c.is_subset(w, space));
        if b.cubes.iter().all(inside) { Self::Wider(i) } else { Self::None }
    }
}

/// The rule that decides and what it does, before and after.
type Decision = [(String, Option<Action>); 2];
type Counted<'s> = Vec<(&'s Logged, u64)>;
type Kinds<'s> = FxHashMap<Decision, Counted<'s>>;

/// What becomes of logged sessions.
#[derive(Default)]
struct Tally<'s> {
    sessions: u64,
    strange: u64,
    unsure: u64,
    agrees: u64,
    kept: Kinds<'s>,
    different: Kinds<'s>,
    perhaps: Kinds<'s>,
}

impl<'s> Tally<'s> {
    /// Adds the sessions of one virtual system.
    fn add(
        &mut self,
        sessions: impl Iterator<Item = (&'s Logged, u64)>,
        [a, b]: [&PolicyView<'_>; 2],
        context: &Context,
        catalog: &Catalog,
    ) {
        let (space, policies) = compile(&[a, b], context);
        let (first, second) = (Classifier::new(&policies[0], &space), Classifier::new(&policies[1], &space));
        let named: FxHashMap<&str, usize> =
            a.rules.iter().enumerate().map(|(i, r)| (&**r.name(), i)).collect();
        let twin = |(j, r): (usize, &PolicyRule<'_>)| {
            let i = named.get(&**r.name());
            i.map_or(Twin::None, |i| Twin::of(&policies[0], &policies[1], *i, j, &space))
        };
        let twins: Vec<Twin> = b.rules.iter().enumerate().map(twin).collect();
        let decision = |x: Option<usize>, y: Option<usize>| -> Decision {
            [(a, x), (b, y)].map(|(v, i)| match i.and_then(|i| v.rules.get(i)) {
                Some(r) => (r.name().to_string(), Some(r.rule.action)),
                None => ("no rule".to_owned(), None),
            })
        };
        for (s, n) in sessions {
            self.sessions += n;
            let flow = Flow {
                from: &s.from,
                to: &s.to,
                source: s.source,
                destination: s.destination,
                protocol: s.protocol,
                port: s.port,
                application: Some(s.application.as_str()).filter(|a| !UNKNOWN.contains(a)),
                user: s.user.as_deref(),
                category: s.category.as_deref(),
            };
            let Some(session) = Classifier::session(&space, &flow, catalog) else {
                self.strange += n;
                continue;
            };
            let (x, y) = (first.find(&session), second.find(&session));
            // The log tells what only the firewall could know: every rule before
            // the one that decided did not match, whatever its lists contain.
            let mut possible = x.maybe.iter().copied().chain(x.rule);
            let logged = possible.find(|i| a.rules.get(*i).is_some_and(|r| **r.name() == *s.rule.as_str()));
            let known = |i: usize| match i.cmp(&logged?) {
                Ordering::Less => Some(false),
                Ordering::Equal => Some(true),
                Ordering::Greater => None,
            };
            let x = x.settle(known);
            let y = y.settle(|j| match twins[j] {
                Twin::Same(i) => known(i),
                Twin::Wider(i) => known(i).filter(|is| *is),
                Twin::None => None,
            });
            self.agrees += if logged.is_some() { n } else { 0 };
            let effect = |p: &Policy, i: Option<usize>| i.map(|i| p.rules[i].effect.clone());
            let was = effect(&policies[0], x.rule);
            let changes = |j: Option<usize>| match (&was, &effect(&policies[1], j)) {
                (Some(e), Some(f)) => e.compare(f).is_some(),
                (e, f) => e.is_some() != f.is_some(),
            };
            // New and changed rules that come first if they match at all.
            let open = || y.maybe.iter().copied().filter(|j| !matches!(twins[*j], Twin::Same(_)));
            let certain = changes(y.rule);
            let other = open().find(|j| changes(Some(*j)));
            if certain && open().all(|j| changes(Some(j))) {
                self.different.entry(decision(x.rule, y.rule)).or_default().push((s, n));
            } else if certain || other.is_some() {
                self.perhaps.entry(decision(x.rule, other.or(y.rule))).or_default().push((s, n));
                continue;
            } else {
                self.kept.entry(decision(x.rule, y.rule)).or_default().push((s, n));
            }
            if !x.maybe.is_empty() || !y.maybe.is_empty() {
                self.unsure += n;
            }
        }
    }
}

/// The most frequent kinds first, with examples in words.
fn in_order(kinds: Kinds<'_>) -> Vec<Replayed> {
    let kind = |([before, after], list): (Decision, Counted<'_>)| {
        let ((before_name, before_action), (after_name, after_action)) = (before, after);
        let mut examples: FxHashMap<String, u64> = FxHashMap::default();
        for (s, n) in &list {
            *examples.entry(session_text(s)).or_default() += n;
        }
        let sessions = examples.values().sum::<u64>() as f64;
        let mut examples: Vec<(String, f64)> = examples.into_iter().map(|(s, n)| (s, n as f64)).collect();
        examples.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        examples.truncate(8);
        let sources: FxHashSet<IpAddr> = list.iter().map(|(s, _)| s.source).collect();
        let users: FxHashSet<&str> = list.iter().filter_map(|(s, _)| s.user.as_deref()).collect();
        let destinations: FxHashSet<IpAddr> = list.iter().map(|(s, _)| s.destination).collect();
        Replayed {
            before_name,
            before_action,
            after_name,
            after_action,
            sessions,
            sources: sources.len() as u32,
            users: users.len() as u32,
            destinations: destinations.len() as u32,
            examples,
        }
    };
    let mut out: Vec<Replayed> = kinds.into_iter().map(kind).collect();
    out.sort_by(|a, b| {
        let names = |r: &Replayed| (r.before_name.clone(), r.after_name.clone());
        b.sessions.total_cmp(&a.sessions).then_with(|| names(a).cmp(&names(b)))
    });
    out
}

/// Runs real sessions through both policies.
pub async fn replay(call: &Call, q: ReplayRequest) -> Result<Replay> {
    let firewall = call.source(&q.device)?;
    // The sessions of a firewall are decided by all its rules, wherever they
    // are written, and in each of its virtual systems by others.
    let (before, after, places) = match &q.trial {
        Trial::Between { before: x, after: y } => {
            let (before, after) = (call.app.model(x).await?, call.app.model(y).await?);
            let own = |m: &Model, on: &On| m.places_of(&firewall, on.target.as_ref());
            // One of them can be another site, whose rules it would get.
            let other = |m: &Model, on: &On, e: Fault| match &on.target {
                Some(t) => Ok(vec![(m.target(Some(t))?, None)]),
                None => Err(e),
            };
            let (old, new) = match (own(&before, x), own(&after, y)) {
                (Ok(old), Ok(new)) => (old, new),
                (Ok(old), Err(e)) => (old, other(&after, y, e)?),
                (Err(e), Ok(new)) => (other(&before, x, e)?, new),
                (Err(_), Err(e)) => return Err(e),
            };
            // Each virtual system is held against itself.
            let alone = new.len() == 1 && old.len() == 1;
            let of = |l: &[(Target, Option<Name>)], vsys: &Option<Name>| {
                l.iter().find(|(_, v)| alone || v.is_none() || v == vsys).cloned()
            };
            let all = if new.len() < old.len() { &old } else { &new };
            let pair = |(_, vsys): &(Target, Option<Name>)| {
                let ((a, u), (b, v)) = (of(&old, vsys)?, of(&new, vsys)?);
                Some((a, b, v.or(u)))
            };
            let places: Vec<_> = all.iter().filter_map(pair).collect();
            if places.is_empty() {
                let text = format!("These places have no virtual system of {} in common", firewall.name);
                return Err(Fault::input(text));
            }
            (before, after, places)
        }
        Trial::Wish { wish, .. } => {
            wish.checked()?;
            let model = call.app.model(&wish.on).await?;
            let places = model.places_of(&firewall, wish.on.target.as_ref())?;
            let places = places.into_iter().map(|(p, v)| (p.clone(), p, v)).collect();
            (model.clone(), model, places)
        }
    };
    let systems: Option<Vec<String>> =
        places.iter().map(|(_, _, v)| v.as_ref().map(ToString::to_string)).collect();
    let mut seen = Sessions::default();
    let sessions = q.sessions.clamp(100, 100_000);
    let told = |n: u32| call.progress(n as usize, Some(sessions as usize), "sessions read");
    let systems = systems.unwrap_or_default();
    let searched = seen.read(call, &q.device, &systems, &q.filter, sessions, told).await?;
    let mut since = None;
    if searched == Searched::All {
        let first = LogQuery { kind: LogKind::Traffic, filter: String::new(), limit: 1, skip: 0 };
        let page = call.ask(&q.device, async |c| c.search_log(&first, true, Duration::from_secs(20)).await);
        // That is only worth a remark.
        let page = page.await.unwrap_or_default();
        since = page.entries.first().and_then(|e| e.get("receive_time")).map(str::to_owned);
        // While that was asked, the firewall may have dropped older ones.
        since = [since, seen.oldest.clone()].into_iter().flatten().min();
    }
    call.work(move || {
        let gone = || Fault::missing("This place does not exist");
        let mut tally = Tally::default();
        for (a, b, vsys) in &places {
            let a = PolicyView::new(&before.estate, a).ok_or_else(gone)?;
            let b = match &q.trial {
                Trial::Between { .. } => PolicyView::new(&after.estate, b).ok_or_else(gone)?,
                Trial::Wish { wish, extend } => wish.tried(&before, &a, *extend)?,
            };
            let own = |s: &Logged| match (&s.vsys, vsys) {
                (Some(of), Some(v)) if places.len() > 1 => **v == *of.as_str(),
                _ => true,
            };
            let sessions = seen.list.iter().filter(|(s, _)| own(s)).map(|(s, n)| (s, *n));
            tally.add(sessions, [&a, &b], &after.context, &after.estate.catalog);
        }
        let kept = in_order(tally.kept);
        Ok(Replay {
            sessions: tally.sessions as f64,
            same: kept.iter().map(|k| k.sessions).sum(),
            kept,
            strange: tally.strange as f64,
            unsure: tally.unsure as f64,
            agrees: tally.agrees as f64,
            different: in_order(tally.different),
            perhaps: in_order(tally.perhaps),
            oldest: seen.oldest.clone(),
            newest: seen.newest.clone(),
            searched,
            since,
        })
    })
    .await
}

/// What a log shows when the application was never known.
const UNKNOWN: &[&str] = &["", "incomplete", "insufficient-data", "not-applicable"];

// ----------------------------------------------------------------- propose ---

/// One step of a change, as the device's API takes it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Operation {
    /// `set`, `edit`, `delete` or `move`.
    pub action: String,
    pub xpath: String,
    pub element: Option<String>,
    /// For a move: `before`, `after`, `top` or `bottom`, and next to which rule.
    pub place: Option<String>,
    pub other: Option<String>,
    /// The same as a command for the console.
    pub command: String,
}

/// Traffic somebody wants to be allowed or blocked.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct Wish {
    pub on: On,
    pub question: Question,
    pub action: Action,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub profile_group: Option<String>,
    #[serde(default)]
    pub log_forwarding: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum WishState {
    /// All of it is treated this way already.
    Already,
    Partly,
    Missing,
}

/// An existing rule that needs one more value to do the same.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Extension {
    pub rule: RuleLink,
    pub field: String,
    pub values: Vec<String>,
    pub operations: Vec<Operation>,
    pub undo: Vec<Operation>,
    pub effect: PolicyChange,
    /// What speaks against it.
    pub advice: Vec<Advice>,
    /// Finds sessions in a traffic log that this may concern.
    pub log: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Advice {
    pub serious: bool,
    pub text: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Proposal {
    pub state: WishState,
    /// What happens to this traffic today.
    pub today: Answer,
    /// The device group or virtual system the rule goes into.
    pub scope: String,
    pub section: Section,
    /// The rule it has to come before, if its place matters.
    pub before: Option<RuleLink>,
    pub operations: Vec<Operation>,
    pub undo: Vec<Operation>,
    /// What the new rule changes, exactly.
    pub effect: PolicyChange,
    pub extend: Vec<Extension>,
    pub advice: Vec<Advice>,
    /// Finds sessions in a traffic log that the rule may concern.
    pub log: String,
}

/// A piece of configuration inside its surroundings, to make commands from.
struct Written {
    doc: Doc,
    xpath: String,
}

impl Written {
    /// `inside` is written at the end of `path`, below `anchor`.
    fn new(anchor: NodeRef<'_>, path: &str, inside: &str) -> Option<Self> {
        let mut chain = vec![anchor];
        while let Some(p) = chain.last().and_then(|n| n.parent()) {
            chain.push(p);
        }
        chain.reverse();
        let from = chain.iter().position(|n| n.tag() == "config")?;
        let (mut open, mut close) = (String::new(), String::new());
        for n in &chain[from..] {
            match n.name() {
                Some(name) => open.push_str(&format!("<{} name=\"{}\">", n.tag(), escape(name))),
                None => open.push_str(&format!("<{}>", n.tag())),
            }
            close.insert_str(0, &format!("</{}>", n.tag()));
        }
        for tag in path.split('/').filter(|t| !t.is_empty()) {
            open.push_str(&format!("<{tag}>"));
            close.insert_str(0, &format!("</{tag}>"));
        }
        let doc = Doc::parse(format!("{open}{inside}{close}").as_bytes()).ok()?;
        Some(Self { doc, xpath: format!("{}/{path}", anchor.xpath()) })
    }

    /// The entry that was written.
    fn entry(&self, name: &str) -> Option<NodeRef<'_>> {
        self.doc.root().descend().filter(|n| n.name() == Some(name) && !n.has_named_below(name)).last()
    }

    /// Sets the whole entry in one request.
    fn set(&self, name: &str, several: bool) -> Vec<Operation> {
        let Some(e) = self.entry(name) else { return Vec::new() };
        let commands = set_commands(e);
        vec![Operation {
            action: "set".into(),
            xpath: format!("{}/entry[@name={}]", self.xpath, literal(name)),
            element: Some(e.inner_xml()),
            place: None,
            other: None,
            command: if several {
                commands.join("\n")
            } else {
                commands.first().cloned().unwrap_or_default()
            },
        }]
    }
}

trait Below {
    fn has_named_below(&self, name: &str) -> bool;
}

impl Below for NodeRef<'_> {
    fn has_named_below(&self, name: &str) -> bool {
        self.descend().skip(1).any(|n| n.name() == Some(name))
    }
}

fn literal(name: &str) -> String {
    if name.contains('\'') { format!("\"{name}\"") } else { format!("'{name}'") }
}

fn members(tag: &str, list: &[Name]) -> String {
    let inside: String = list.iter().map(|m| format!("<member>{}</member>", escape(m))).collect();
    format!("<{tag}>{inside}</{tag}>")
}

fn rule_xml(r: &SecurityRule) -> String {
    let on = &r.on;
    let mut out = format!("<entry name=\"{}\">", escape(&r.meta.name));
    for (tag, list) in [
        ("from", &on.from),
        ("to", &on.to),
        ("source", &on.source),
        ("destination", &on.destination),
        ("source-user", &on.users),
        ("category", &on.categories),
        ("application", &on.applications),
        ("service", &on.services),
    ] {
        out.push_str(&members(tag, list));
    }
    out.push_str(&format!("<action>{}</action>", r.action.as_str()));
    if r.log_end {
        out.push_str("<log-end>yes</log-end>");
    }
    if let Some(l) = &r.log_forwarding {
        out.push_str(&format!("<log-setting>{}</log-setting>", escape(l)));
    }
    if let Inspection::Group(g) = &r.inspection {
        out.push_str(&format!(
            "<profile-setting>{}</profile-setting>",
            members("group", std::slice::from_ref(g))
        ));
    }
    if let Some(d) = &r.meta.description {
        out.push_str(&format!("<description>{}</description>", escape(d)));
    }
    if !r.meta.tags.is_empty() {
        out.push_str(&members("tag", &r.meta.tags));
    }
    out.push_str("</entry>");
    out
}

/// Replaces ports as people write them with service objects, new ones where
/// none exists. Returns the new ones as name and element.
fn services(view: &PolicyView<'_>, r: &Resolver<'_>, rule: &mut SecurityRule) -> Vec<(String, String)> {
    let mut new: Vec<(String, String)> = Vec::new();
    let everywhere = || view.estate.scopes.iter().map(|s| &s.objects);
    for s in &mut rule.on.services {
        let Some(wanted) = ServiceSet::parse(s).ok().filter(|_| s.contains('/')) else { continue };
        // A nearer object with the same name may hide the one that fits.
        let fits = |n: &Name| {
            let is = r.services(std::slice::from_ref(n));
            !is.any && !is.application_default && !is.source_ports && is.ports == wanted
        };
        let existing = view.estate.lineage(view.scope).into_iter().find_map(|scope| {
            let all = &view.estate.scope(scope).objects.services;
            all.iter().map(|o| &o.name).find(|n| fits(n)).cloned()
        });
        let predefined = || ["service-http", "service-https"].map(Name::from).into_iter().find(fits);
        if let Some(name) = existing.or_else(predefined) {
            *s = name;
            continue;
        }
        let Some((protocol, ports)) = as_object(&wanted) else { continue };
        let mut name = format!("{protocol}-{}", ports.replace(',', "-"));
        name.truncate(56);
        // A name that is taken means other ports, here or in a place below.
        let taken = |n: &str| {
            everywhere().any(|o| o.services.contains(n) || o.service_groups.contains(n))
                || new.iter().any(|(other, _)| other == n)
        };
        let plain = name.clone();
        let mut next = 2;
        while taken(&name) {
            name = format!("{plain}-{next}");
            next += 1;
        }
        let element = format!(
            "<entry name=\"{name}\"><protocol><{protocol}><port>{ports}</port></{protocol}></protocol></entry>"
        );
        *s = name.as_str().into();
        new.push((name, element));
    }
    new
}

/// Ports as a service object says them, with their protocol. Nothing when no
/// single object can.
fn as_object(ports: &ServiceSet) -> Option<(&'static str, String)> {
    let mut of = None;
    let mut list = Vec::new();
    for (first, last) in ports.iter() {
        let protocol = match (first.proto(), last.proto()) {
            (6, 6) => "tcp",
            (17, 17) => "udp",
            (132, 132) => "sctp",
            _ => return None,
        };
        if *of.get_or_insert(protocol) != protocol {
            return None;
        }
        let (first, last) = (first.port(), last.port());
        list.push(if first == last { first.to_string() } else { format!("{first}-{last}") });
    }
    Some((of?, list.join(",")))
}

/// Whether applications are asked for on exactly the ports they use anyway.
/// Services somebody has named stay what they are.
fn on_usual_ports(r: &Resolver<'_>, q: &Question) -> bool {
    let names = |l: &[String]| -> Vec<Name> { l.iter().map(|n| n.as_str().into()).collect() };
    if q.applications.is_empty() || !q.services.iter().all(|s| s.contains('/')) {
        return false;
    }
    let (apps, asked) = (r.applications(&names(&q.applications)), r.services(&names(&q.services)));
    let known = !apps.any && apps.open_filters.is_empty() && apps.unknown.is_empty();
    let usual =
        |a: &Name| r.secure_ports(a).is_none() && r.default_ports(a).is_some_and(|p| p == asked.ports);
    known && !apps.apps.is_empty() && asked.missing.is_empty() && apps.apps.iter().all(usual)
}

/// Rules that are tried out for how little they would have to be extended.
const CANDIDATES: usize = 48;
/// Parts of the traffic a rule may open besides, before it is no good advice to
/// extend it.
const TOO_MUCH: usize = 3000;

/// What one rule lacks of a wish. Nothing where it cannot be extended by that:
/// `any` and `application-default` stand alone in a list.
fn lacking(
    r: &Resolver<'_>,
    rule: &SecurityRule,
    want: &SecurityRule,
) -> Option<Vec<(&'static str, Vec<Name>)>> {
    let (has, w) = (&rule.on, &want.on);
    let any = |l: &[Name]| l.iter().any(|n| &**n == "any");
    let mut out = Vec::new();
    let mut plain = |field: &'static str, has: &[Name], want: &[Name]| {
        if !any(has) {
            let left: Vec<Name> = want.iter().filter(|n| !has.contains(n)).cloned().collect();
            if !left.is_empty() {
                out.push((field, left));
            }
        }
    };
    plain("from", &has.from, &w.from);
    plain("to", &has.to, &w.to);
    plain("source-user", &has.users, &w.users);
    for (field, has, want, all_but) in [
        ("source", &has.source, &w.source, w.negate_source),
        ("destination", &has.destination, &w.destination, w.negate_destination),
    ] {
        let m = r.addresses(has);
        if !m.any {
            if all_but {
                return None;
            }
            let inside = |n: &Name| {
                let one = r.addresses(std::slice::from_ref(n));
                has.contains(n) || (!one.any && one.symbols.is_empty() && one.ips.is_subset(&m.ips))
            };
            let left: Vec<Name> = want.iter().filter(|n| !inside(n)).cloned().collect();
            if !left.is_empty() {
                out.push((field, left));
            }
        }
    }
    let apps = r.applications(&has.applications);
    if !apps.any {
        let inside = |n: &Name| {
            let one = r.applications(std::slice::from_ref(n));
            has.applications.contains(n)
                || (!one.any
                    && !one.apps.is_empty()
                    && one.open_filters.is_empty()
                    && one.apps.iter().all(|a| apps.apps.contains(a)))
        };
        let left: Vec<Name> = w.applications.iter().filter(|n| !inside(n)).cloned().collect();
        if !left.is_empty() {
            out.push(("application", left));
        }
    }
    let (ports, asked) = (r.services(&has.services), r.services(&w.services));
    if !ports.any && (ports.application_default || asked.application_default) {
        let named = r.applications(&w.applications);
        let at_home = |a: &Name| {
            r.default_ports(a).is_some_and(|usual| match r.secure_ports(a) {
                _ if ports.application_default => asked.ports.is_subset(&usual),
                Some(secure) => usual.union(&secure).is_subset(&ports.ports),
                None => usual.is_subset(&ports.ports),
            })
        };
        let same = ports.application_default && asked.application_default;
        if !same && (asked.any || named.any || !named.apps.iter().all(at_home)) {
            return None;
        }
    } else if !ports.any {
        let inside = |n: &Name| {
            let one = r.services(std::slice::from_ref(n));
            has.services.contains(n) || (!one.any && one.ports.is_subset(&ports.ports))
        };
        let left: Vec<Name> = w.services.iter().filter(|n| !inside(n)).cloned().collect();
        if !left.is_empty() {
            out.push(("service", left));
        }
    }
    (!out.iter().any(|(_, left)| any(left))).then_some(out)
}

fn advice(view: &PolicyView<'_>, r: &Resolver<'_>, rule: &SecurityRule) -> Vec<Advice> {
    let mut out = Vec::new();
    let mut say = |serious: bool, text: String| out.push(Advice { serious, text });
    let on = &rule.on;
    let any = |l: &[Name]| l.iter().any(|n| &**n == "any");
    let group = view.network.is_none();
    let zones = if group { view.zones_below(view.scope) } else { None };
    let zones = zones.unwrap_or_else(|| view.zones().map(|z| &z.name).collect());
    if !zones.is_empty() {
        for z in on.from.iter().chain(&on.to).filter(|z| &***z != "any" && !zones.contains(z)) {
            say(true, format!("No firewall here has a zone {z}, as far as is known."));
        }
    }
    let every = match (any(&on.from), any(&on.to)) {
        (true, true) => "It names no zone, so it applies between all of them.",
        (true, false) => "It names no source zone, so it applies to traffic from all of them.",
        (false, true) => "It names no destination zone, so it applies to traffic to all of them.",
        (false, false) => "",
    };
    if !every.is_empty() {
        say(false, every.into());
    }
    for list in [&on.source, &on.destination] {
        for n in r.addresses(list).missing() {
            say(true, format!("{n} is neither an address nor an object that exists here."));
        }
    }
    for n in r.applications(&on.applications).unknown {
        say(true, format!("{n} is not a known application."));
    }
    for n in r.services(&on.services).missing {
        say(true, format!("{n} is neither a service that exists here nor a port such as tcp/443."));
    }
    if rule.action.is_allow() {
        let every = |list: &[Name]| any(list) || r.addresses(list).ips.is_whole_family();
        if every(&on.source) && every(&on.destination) {
            say(true, "It would allow this from every address to every address.".into());
        }
        if any(&on.applications) && any(&on.services) {
            say(true, "It would allow every application on every port.".into());
        } else if any(&on.applications) {
            say(false, "Without an application, anything may use these ports.".into());
        } else if any(&on.services) {
            say(
                false,
                "With any service, these applications may use every port. ‘application-default’ is safer."
                    .into(),
            );
        }
        if rule.inspection.is_none() {
            say(false, "Nothing inspects this traffic. Choose a security profile group.".into());
        }
        let catalog = &view.estate.catalog;
        let named = r.applications(&on.applications);
        for a in named.apps.iter().filter_map(|a| catalog.get(a)) {
            for d in a.depends_on.iter().filter(|d| !named.any && !named.apps.contains(d)) {
                say(false, format!("{} needs {d} as well.", a.name));
            }
        }
    }
    if !rule.action.is_allow() && !any(&on.applications) && !any(&on.services) {
        say(
            false,
            "On other ports these applications are not blocked by it. ‘any’ blocks them everywhere.".into(),
        );
    }
    out.dedup_by(|a, b| a.text == b.text);
    out
}

/// The members of a rule under the name they have in a configuration.
fn members_of<'r>(rule: &'r mut SecurityRule, field: &str) -> &'r mut Vec<Name> {
    let on = &mut rule.on;
    match field {
        "from" => &mut on.from,
        "to" => &mut on.to,
        "source" => &mut on.source,
        "destination" => &mut on.destination,
        "source-user" => &mut on.users,
        "application" => &mut on.applications,
        _ => &mut on.services,
    }
}

/// The one field in which a rule lacks something of a wish, and what. Nothing
/// when there are several, or when the rule says more than a plain one.
fn extended(r: &Resolver<'_>, rule: &SecurityRule, want: &SecurityRule) -> Option<(&'static str, Vec<Name>)> {
    let on = &rule.on;
    let plain = |l: &[Name]| l.is_empty() || l.iter().any(|n| &**n == "any");
    let simple = !rule.meta.disabled
        && rule.meta.schedule.is_none()
        && rule.meta.target.is_empty()
        && rule.meta.target_tags.is_empty()
        && on.others.is_empty()
        && !on.negate_source
        && !on.negate_destination
        && plain(&on.source_hip)
        && plain(&on.destination_hip)
        && plain(&on.categories);
    if !simple || rule.action.is_allow() != want.action.is_allow() {
        return None;
    }
    let [one] = lacking(r, rule, want)?.try_into().ok()?;
    Some(one)
}

fn with(rule: &SecurityRule, field: &str, values: &[Name]) -> SecurityRule {
    let mut wider = rule.clone();
    members_of(&mut wider, field).extend(values.iter().cloned());
    wider
}

/// A filter for the traffic log that leaves what a rule could match, as far as
/// a few words can say that.
fn log_filter(r: &Resolver<'_>, rule: &SecurityRule) -> String {
    const FEW: usize = 8;
    let on = &rule.on;
    let mut parts: Vec<String> = Vec::new();
    let mut one_of = |list: Vec<String>| match list.len() {
        0 => false,
        1 => {
            parts.extend(list);
            true
        }
        n if n <= FEW => {
            parts.push(format!("( {} )", list.join(" or ")));
            true
        }
        _ => false,
    };
    for (side, zones, list, all_but) in [
        ("src", &on.from, &on.source, on.negate_source),
        ("dst", &on.to, &on.destination, on.negate_destination),
    ] {
        let m = r.addresses(list);
        let known = !all_but && !m.any && m.symbols.is_empty() && !m.ips.is_whole_family();
        let networks = if known { m.ips.cidrs() } else { Vec::new() };
        let text = |n: &vertex_net::Cidr| {
            let n = n.to_string();
            let host = n.strip_suffix("/32").or_else(|| n.strip_suffix("/128")).unwrap_or(&n);
            format!("( addr.{side} in {host} )")
        };
        if !one_of(networks.iter().map(text).collect()) && !zones.iter().any(|z| &**z == "any") {
            let plain = |z: &Name| z.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c));
            let word = |z: &Name| if plain(z) { z.to_string() } else { format!("'{z}'") };
            one_of(zones.iter().map(|z| format!("( zone.{side} eq {} )", word(z))).collect());
        }
    }
    let (apps, services) = (r.applications(&on.applications), r.services(&on.services));
    let named = !apps.any && apps.open_filters.is_empty() && apps.unknown.is_empty();
    // What was dropped with its first packet has no application in the log.
    if named && !rule.action.is_allow() {
        one_of(apps.apps.iter().map(|a| format!("( app eq {a} )")).collect());
    }
    let ports = if services.application_default {
        let of = |a: &Name| {
            let usual = r.default_ports(a)?;
            Some(r.secure_ports(a).map_or_else(|| usual.clone(), |more| usual.union(&more)))
        };
        let all: Option<Vec<ServiceSet>> = if named { apps.apps.iter().map(of).collect() } else { None };
        all.map(|l| l.iter().fold(services.ports.clone(), |sum, p| sum.union(p)))
    } else {
        (!services.any && !services.source_ports && services.missing.is_empty()).then_some(services.ports)
    };
    let text = |(first, last): (ProtoPort, ProtoPort)| match (first.port(), last.port()) {
        _ if first.proto() == 1 && last.proto() == 1 => Some("( proto eq icmp )".to_owned()),
        _ if first.proto() != last.proto() || !matches!(first.proto(), 6 | 17 | 132) => None,
        (0, 65_535) => None,
        (a, b) if a == b => Some(format!("( port.dst eq {a} )")),
        (a, b) => Some(format!("( ( port.dst geq {a} ) and ( port.dst leq {b} ) )")),
    };
    // One that cannot be said leaves all of them out.
    let mut ports: Vec<String> =
        ports.and_then(|p| p.iter().map(text).collect::<Option<Vec<String>>>()).unwrap_or_default();
    ports.sort_unstable();
    ports.dedup();
    one_of(ports);
    parts.join(" and ")
}

impl Wish {
    /// Refuses what no rule can say, and tells the name the rule gets.
    fn checked(&self) -> Result<String> {
        let name = self.name.trim().to_owned();
        if name.is_empty() || name.len() > 63 {
            return Err(Fault::input("Give the rule a name of at most 63 characters"));
        }
        if let Some(c) = name.chars().find(|c| !c.is_ascii_alphanumeric() && !" ._-".contains(*c)) {
            return Err(Fault::input(format!(
                "The name of a rule cannot contain ‘{c}’, only letters, digits, blanks, dots, hyphens and underscores"
            )));
        }
        // A rule names addresses or everything but some addresses, never both.
        let q = &self.question;
        if (!q.source.is_empty() && !q.source_except.is_empty())
            || (!q.destination.is_empty() && !q.destination_except.is_empty())
        {
            return Err(Fault::input(
                "One rule cannot name addresses and leave some of them out. Name exactly the addresses it is meant for",
            ));
        }
        if q.services.len() > 1 && q.services.iter().any(|s| s == "application-default") {
            return Err(Fault::input(
                "‘application-default’ stands alone in a rule. Leave out the other services, or name the ports instead",
            ));
        }
        let no_object = |s: &&String| {
            s.contains('/') && ServiceSet::parse(s).is_ok_and(|ports| as_object(&ports).is_none())
        };
        if let Some(s) = q.services.iter().find(no_object) {
            return Err(Fault::input(format!(
                "A rule cannot name {s} as a service, only ports of TCP, UDP and SCTP. Name the application instead, such as ping"
            )));
        }
        Ok(name)
    }

    /// Whether this action is what somebody asks for.
    fn wanted(&self, a: Option<Action>) -> bool {
        a.is_some_and(|a| a.is_allow() == self.action.is_allow())
    }

    /// A list of hostile addresses does not stand in the way of a permission.
    /// Whatever is in it stays blocked, which is what it is for.
    fn aside(&self, d: &Share) -> bool {
        !self.wanted(d.action) && self.action.is_allow() && d.by_list_only()
    }

    /// The wish as a question and as a rule, and what the rule says in other
    /// words than somebody did.
    fn as_rule(&self, name: &str, r: &Resolver<'_>) -> (Question, SecurityRule, Option<Advice>) {
        let mut question = self.question.clone();
        let q = &mut question;
        for list in [
            &mut q.from,
            &mut q.to,
            &mut q.source,
            &mut q.destination,
            &mut q.applications,
            &mut q.services,
            &mut q.users,
        ] {
            // This says it all, and stands alone in a rule.
            if list.iter().any(|n| n == "any") {
                *list = vec!["any".to_owned()];
            }
        }
        // What is not wanted is not wanted on any port.
        let allow = self.action.is_allow();
        if question.services.is_empty() {
            let usual = allow && !question.applications.is_empty();
            question.services = vec![if usual { "application-default" } else { "any" }.to_owned()];
        }
        let mut usual = None;
        if allow && on_usual_ports(r, &question) {
            let (ports, apps) = (question.services.join(", "), question.applications.join(", "));
            let text = format!("The rule says ‘application-default’. For {apps} that is {ports}.");
            usual = Some(Advice { serious: false, text });
            question.services = vec!["application-default".to_owned()];
        }
        let mut rule = question.as_rule();
        rule.meta.name = Name0(name.into());
        rule.meta.description =
            self.description.as_deref().filter(|d| !d.trim().is_empty()).map(|d| d.trim().into());
        for t in self.tags.iter().map(|t| t.trim()).filter(|t| !t.is_empty()) {
            if !rule.meta.tags.iter().any(|n| &**n == t) {
                rule.meta.tags.push(t.into());
            }
        }
        rule.action = self.action;
        rule.log_end = true;
        rule.log_forwarding = self.log_forwarding.as_deref().map(Into::into);
        if let Some(g) = &self.profile_group {
            rule.inspection = Inspection::Group(g.as_str().into());
        }
        (question, rule, usual)
    }

    /// The policy of a firewall with this wish fulfilled, either by the rule
    /// it asks for or by one that is extended.
    fn tried<'e>(
        &self,
        model: &'e Model,
        firewall: &PolicyView<'e>,
        extend: Option<RuleRef>,
    ) -> Result<PolicyView<'e>> {
        let gone = || Fault::missing("This place does not exist");
        let view =
            PolicyView::new(&model.estate, &model.target(self.on.target.as_ref())?).ok_or_else(gone)?;
        let resolver = Resolver::new(&model.estate, view.scope);
        let (question, rule, _) = self.as_rule(&self.checked()?, &resolver);
        let elsewhere = || Fault::input("This rule does not apply to this firewall");
        let mut out = firewall.clone();
        if let Some(at) = extend {
            let old = view.position(at).map(|i| &view.rules[i].rule);
            let old = old.ok_or_else(|| Fault::missing("This rule is not in this configuration"))?;
            let (field, values) = extended(&resolver, old, &rule)
                .ok_or_else(|| Fault::input("Adding one thing to this rule is not enough for that"))?;
            let i = out.position(at).ok_or_else(elsewhere)?;
            out.rules[i].rule = Cow::Owned(with(old, field, &values));
        } else {
            let spot = Spot::find(&view, &sift(&view, &model.context, &question), self);
            let before = spot.before(&view).and_then(|r| r.at).map(|a| a.index);
            out.insert(view.scope, spot.section, before, rule).ok_or_else(elsewhere)?;
        }
        Ok(out)
    }
}

/// Where the rule for a wish belongs.
struct Spot {
    section: Section,
    /// Positions of the rules in the same rulebase.
    own: Vec<usize>,
    /// Rules that decide otherwise, in the order they are asked.
    against: Vec<usize>,
    /// Where that rulebase begins and ends.
    start: usize,
    end: usize,
    /// Where in it the rule goes.
    at: usize,
}

impl Spot {
    fn find(view: &PolicyView<'_>, today: &Shares, w: &Wish) -> Self {
        let panorama = view.estate.kind == EstateKind::Panorama;
        let section = if panorama { Section::Pre } else { Section::Local };
        let mut against: Vec<usize> = today
            .list
            .iter()
            .filter(|d| !w.wanted(d.action) && !w.aside(d))
            .filter_map(|d| d.position)
            .map(|p| p as usize)
            .collect();
        against.sort_unstable();
        against.dedup();
        let own: Vec<usize> = (0..view.len())
            .filter(|i| view.rules[*i].at.is_some_and(|a| a.scope == view.scope && a.section == section))
            .collect();
        let start = own.first().copied().unwrap_or_else(|| {
            view.rules
                .iter()
                .take_while(|r| r.at.is_some_and(|a| a.section < section || a.section == Section::Pre))
                .count()
        });
        let end = own.last().map_or(start, |i| i + 1);
        // As late as possible, so that no other rule loses more than it has to.
        let at = against.iter().copied().find(|o| *o >= start).filter(|o| *o < end).unwrap_or(end);
        Self { section, own, against, start, end, at }
    }

    /// The rule it has to come before, if its place matters.
    fn before<'v, 'e>(&self, view: &'v PolicyView<'e>) -> Option<&'v PolicyRule<'e>> {
        view.rules.get(self.at).filter(|_| self.at < self.end)
    }
}

pub async fn propose(call: &Call, w: Wish) -> Result<Proposal> {
    let name = w.checked()?;
    let rails = guards::saved(&call.app)?;
    call.look(&w.on.clone(), move |l| {
        let view = &l.view;
        let e = view.estate;
        let context = &l.model.context;
        let resolver = Resolver::new(e, view.scope);
        let (question, rule, usual) = w.as_rule(&name, &resolver);
        let advice_first = advice(view, &resolver, &rule);

        // What happens to this traffic now, and which rule stands in the way.
        let both = |_, asked: &Asked<'_, '_>| {
            let found = asked.answer(true);
            (found.told(asked.space(), Extent::SCREEN), found)
        };
        let (today, found) = judge_all(view, context, std::slice::from_ref(&question), both)
            .pop()
            .ok_or_else(|| Fault::internal("The question was not answered"))?;
        let good = found.list.iter().filter(|d| w.wanted(d.action)).count();
        let lists = guards::kept_out(found.list.iter().filter(|d| w.aside(d)));
        let lists = lists.map(|text| Advice { serious: false, text });
        let state = match good {
            n if n > 0 && found.list.iter().all(|d| w.wanted(d.action) || w.aside(d)) => WishState::Already,
            0 => WishState::Missing,
            _ => WishState::Partly,
        };
        let panorama = e.kind == EstateKind::Panorama;
        let spot = Spot::find(view, &found, &w);
        let section = spot.section;
        let scope = e.scope(view.scope).name.to_string();
        let log = log_filter(&resolver, &rule);
        if state == WishState::Already {
            let mut advice = advice_first;
            advice.retain(|a| a.serious);
            advice.extend(lists);
            // Nothing has to change, so nothing does.
            let effect = PolicyChange {
                name: scope.clone(),
                target: TargetRef::Scope { name: scope.clone() },
                equivalent: true,
                complete: true,
                touched_before: 0,
                touched_after: 0,
                rows: Vec::new(),
            };
            return Ok(Proposal {
                state,
                today,
                effect,
                scope,
                section,
                before: None,
                operations: Vec::new(),
                undo: Vec::new(),
                extend: Vec::new(),
                advice,
                log,
            });
        }
        // Groups above and below cannot have a rule of the same name either.
        let related = |s: ScopeId| e.lineage(view.scope).contains(&s) || e.lineage(s).contains(&view.scope);
        let twin = e.security_rules().find(|(at, r)| **r.meta.name == *name && related(at.scope));
        if let Some((at, r)) = twin {
            let place = e.scope(at.scope);
            let place = place.label.as_ref().unwrap_or(&place.name);
            let place = if e.is_pushed(r.meta.node) { "Panorama" } else { place };
            return Err(Fault::input(format!(
                "There is already a rule called ‘{name}’ in {place}. Choose another name"
            )));
        }
        let mut advice = advice_first;
        advice.extend(lists);
        advice.extend(usual);
        let mut unknown = |what: &str, name: &str| {
            let text = format!("There is no {what} ‘{name}’ here, so the rule would be refused.");
            advice.push(Advice { serious: true, text });
        };
        if let Some(g) = w.profile_group.as_deref()
            && e.find(view.scope, |o| &o.profile_groups, g).is_none()
        {
            unknown("security profile group", g);
        }
        if let Some(l) = w.log_forwarding.as_deref()
            && e.find(view.scope, |o| &o.log_forwarding, l).is_none()
        {
            unknown("log forwarding profile", l);
        }
        let new_tags = rule.meta.tags.iter().filter(|t| e.find(view.scope, |o| &o.tags, t).is_none());
        let new_tags: Vec<String> = new_tags.map(ToString::to_string).collect();
        if !new_tags.is_empty() {
            let names = guards::in_words(new_tags.iter().map(|t| format!("‘{t}’")).collect(), "and");
            let text = match new_tags.len() {
                1 => format!("The tag {names} does not exist yet, so it is made first."),
                _ => format!("The tags {names} do not exist yet, so they are made first."),
            };
            advice.push(Advice { serious: false, text });
        }
        let at = spot.at;
        let written = |o: &usize| {
            let r = view.rules.get(*o)?;
            r.at.filter(|a| a.section != Section::Default).map(|a| (*o, r, e.scope(a.scope).name.to_string()))
        };
        let written: Vec<_> = spot.against.iter().filter_map(written).collect();
        let more = written.len().saturating_sub(6);
        for (o, r, place) in written.into_iter().take(6) {
            advice.push(if o < spot.start {
                let place = if e.is_pushed(r.rule.meta.node) { "Panorama" } else { &place };
                let text = format!(
                    "‘{}’ in {place} comes first and decides part of it. That can only be changed there.",
                    r.name()
                );
                Advice { serious: true, text }
            } else {
                let does = if r.rule.action.is_allow() { "allows" } else { "blocks" };
                let text =
                    format!("‘{}’ {does} part of this on purpose. The new rule takes that over.", r.name());
                Advice { serious: false, text }
            });
        }
        if more > 0 {
            let text = plural(more, "more rule decides part of it.", "more rules decide parts of it.");
            advice.push(Advice { serious: false, text });
        }
        let before = spot.before(view).and_then(|r| {
            Some(RuleLink {
                policy: vertex_estate::PolicyKind::Security,
                at: r.at?,
                name: r.name().to_string(),
            })
        });

        // The change as the device takes it.
        let anchor = e.scope(view.scope).node.and_then(|n| e.node(n));
        let anchor = anchor.ok_or_else(|| Fault::input("Rules cannot be added in this place"))?;
        let mut operations = Vec::new();
        let mut undo = Vec::new();
        let mut written = rule.clone();
        for t in &new_tags {
            let entry = format!("<entry name=\"{}\"/>", escape(t));
            if let Some(x) = Written::new(anchor, "tag", &entry) {
                let made = x.set(t, true);
                undo.extend(made.iter().map(delete));
                // There is nothing inside a tag, so it is written into the list.
                operations.extend(made.into_iter().map(|o| Operation {
                    xpath: x.xpath.clone(),
                    element: Some(entry.clone()),
                    ..o
                }));
            }
        }
        for (name, element) in services(view, &resolver, &mut written) {
            if let Some(x) = Written::new(anchor, "service", &element) {
                let made = x.set(&name, true);
                undo.extend(made.iter().map(delete));
                operations.extend(made);
            }
        }
        let base = if panorama { "pre-rulebase/security/rules" } else { "rulebase/security/rules" };
        let made = Written::new(anchor, base, &rule_xml(&written)).map(|x| x.set(&written.meta.name, true));
        let made =
            made.filter(|m| !m.is_empty()).ok_or_else(|| Fault::internal("a rule could not be written"))?;
        undo.extend(made.iter().map(delete));
        operations.extend(made.iter().cloned());
        if let Some(b) = &before {
            let list = made[0]
                .command
                .split(" from ")
                .next()
                .unwrap_or_default()
                .trim_start_matches("set ")
                .to_owned();
            operations.push(Operation {
                action: "move".into(),
                xpath: made[0].xpath.clone(),
                element: None,
                place: Some("before".into()),
                other: Some(b.name.clone()),
                command: format!("move {list} before {}", quote(&b.name)),
            });
        }
        undo.reverse();

        // Rules that already do almost this.
        let candidate = |resolver: &mut Resolver<'_>, i: &usize| {
            let old = &view.rules[*i].rule;
            let (field, values) = extended(resolver, old, &rule)?;
            let wider = with(old, field, &values);
            Some((*i, field, values, wider))
        };
        // Each thread looks names up for itself.
        let own = || Resolver::new(e, view.scope);
        let mut candidates: Vec<(usize, &str, Vec<Name>, SecurityRule)> =
            spot.own.par_iter().map_init(own, candidate).flatten().collect();
        candidates.truncate(CANDIDATES);

        // All of them are tried out in the policy as it is.
        let tried = std::iter::once(&rule).chain(candidates.iter().map(|(.., wider)| wider));
        let (space, policy, tried) = compile_with(view, context, tried.cloned().collect());
        let told = |found: &Comparison, trial: &PolicyView<'_>| {
            let name = e.scope(view.scope).name.to_string();
            let target = TargetRef::Scope { name: name.clone() };
            PolicyChange::of(found, [view, trial], &space, (name, target), false)
        };
        let (mut trial, mut after) = (view.clone(), policy.clone());
        trial.rules.insert(at, PolicyRule { at: None, rule: Cow::Owned(rule.clone()) });
        after.rules.insert(at, tried[0].clone());
        let effect = told(&differences(&policy, &after, &space), &trial);

        let widened = candidates.into_par_iter().zip(&tried[1..]).filter_map(|(c, compiled)| {
            let (i, .., wider) = &c;
            let (mut trial, mut after) = (view.clone(), policy.clone());
            trial.rules[*i].rule = Cow::Owned(wider.clone());
            after.rules[*i] = compiled.clone();
            // A rule before it may still stand in the way of what was asked.
            let now = shares(&trial, &after, &space, &tried[0].cubes);
            if !now.complete || !now.list.iter().all(|d| w.wanted(d.action) || w.aside(d)) {
                return None;
            }
            let found = compare_within(&policy, &after, &space, TOO_MUCH);
            found.complete.then(|| (c, told(&found, &trial), trial))
        });
        let mut widened: Vec<_> = widened.collect();
        // The one that opens least beyond what was asked comes first.
        let size = |x: &PolicyChange| x.rows.iter().map(|r| r.regions.len() as u32 + r.more).sum::<u32>();
        widened.sort_by_key(|(_, effect, _)| size(effect));
        widened.truncate(4);

        // Guardrails are held against each way to do it.
        let mut trials = vec![trial];
        let mut ways = Vec::new();
        for (c, effect, trial) in widened {
            ways.push((c, effect));
            trials.push(trial);
        }
        let concerns = guards::concerns(&rails, view, &trials, context).into_iter();
        let mut concerns = concerns.map(|all| {
            all.into_iter().map(|(serious, text)| Advice { serious, text }).collect::<Vec<Advice>>()
        });
        advice.splice(0..0, concerns.next().unwrap_or_default());
        if effect.equivalent {
            advice.insert(0, Advice { serious: true, text: "The rule would change nothing.".into() });
        }

        let mut extend = Vec::new();
        for (((i, field, values, wider), effect), advice) in ways.into_iter().zip(concerns) {
            let place = l.link(i).and_then(|k| Some((k.clone(), rule_node(e, k.at)?)));
            let Some((link, node)) = place else { continue };
            // What it lets through besides is only that, on everything else it says.
            let mut added = wider.clone();
            members_of(&mut added, field).clone_from(&values);
            let log = log_filter(&resolver, &added);
            let mut named = wider;
            named.on.services = values.clone();
            let extra = if field == "service" { services(view, &resolver, &mut named) } else { Vec::new() };
            let values: Vec<Name> = if field == "service" { named.on.services } else { values };
            let mut operations: Vec<Operation> = Vec::new();
            for (name, element) in extra {
                operations.extend(
                    Written::new(anchor, "service", &element).map(|x| x.set(&name, true)).unwrap_or_default(),
                );
            }
            let path = vertex_estate::set_path(node).join(" ");
            let words: Vec<String> = values.iter().map(|v| quote(v)).collect();
            let undo = values.iter().zip(&words).map(|(v, word)| Operation {
                action: "delete".into(),
                xpath: format!("{}/{field}/member[text()={}]", node.xpath(), xpath_literal(v)),
                element: None,
                place: None,
                other: None,
                command: format!("delete {path} {field} {word}"),
            });
            let undo = undo.chain(operations.iter().map(delete)).collect();
            let shown = if words.len() == 1 { words[0].clone() } else { format!("[ {} ]", words.join(" ")) };
            operations.push(Operation {
                action: "set".into(),
                xpath: format!("{}/{field}", node.xpath()),
                element: Some(values.iter().map(|v| format!("<member>{}</member>", escape(v))).collect()),
                place: None,
                other: None,
                command: format!("set {path} {field} {shown}"),
            });
            extend.push(Extension {
                rule: link,
                field: field.to_owned(),
                values: values.iter().map(ToString::to_string).collect(),
                operations,
                undo,
                effect,
                advice,
                log,
            });
        }
        // What breaks no promise comes first.
        extend.sort_by_key(|x| x.advice.iter().any(|a| a.serious));

        Ok(Proposal { state, today, scope, section, before, operations, undo, effect, extend, advice, log })
    })
    .await
}

fn delete(o: &Operation) -> Operation {
    let path = o.command.lines().next().unwrap_or_default();
    let name =
        o.xpath.rsplit("[@name=").next().unwrap_or_default().trim_end_matches(']').trim_matches(['\'', '"']);
    let quoted = quote(name);
    let upto = path.find(&quoted).map_or(path.len(), |i| i + quoted.len());
    Operation {
        action: "delete".into(),
        xpath: o.xpath.clone(),
        element: None,
        place: None,
        other: None,
        command: format!("delete {}", path[..upto].trim_start_matches("set ")),
    }
}

// ----------------------------------------------------------------- cleanup ---

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CleanupRequest {
    pub on: On,
    /// What is written in any place, not just in the one that is open.
    #[serde(default)]
    pub everywhere: bool,
    pub options: CleanupOptions,
    /// Rules somebody wants to keep whatever happens.
    pub keep: Vec<RuleRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Cleanup {
    pub scope: String,
    /// Names of the places rules and objects are written in, by their number.
    pub places: Vec<String>,
    pub plan: CleanupPlan,
    pub operations: Vec<Operation>,
    /// The state the plan was made for.
    pub snapshot: i64,
}

pub async fn cleanup(call: &Call, q: CleanupRequest) -> Result<Cleanup> {
    call.look(&q.on.clone(), move |l| {
        let e = l.view.estate;
        let keep: FxHashSet<RuleRef> = q.keep.iter().copied().collect();
        let place_name = |s: ScopeId| {
            let s = e.scope(s);
            s.label.as_deref().unwrap_or(&s.name).to_owned()
        };
        let scopes: Vec<ScopeId> =
            if q.everywhere { e.scopes.iter().map(|s| s.id).collect() } else { vec![l.view.scope] };
        let plan = plan_cleanup(e, &scopes, &l.model.context, l.model.xref(), &q.options, &keep);
        let mut operations = Vec::new();
        for r in &plan.rules {
            let Some(node) = rule_node(e, r.rule.at) else { continue };
            let path = vertex_estate::set_path(node).join(" ");
            let off = q.options.disable_only;
            if off && r.reason == CleanupReason::Disabled {
                continue;
            }
            operations.push(Operation {
                action: if off { "set" } else { "delete" }.into(),
                xpath: node.xpath(),
                element: off.then(|| "<disabled>yes</disabled>".to_owned()),
                place: None,
                other: None,
                command: if off { format!("set {path} disabled yes") } else { format!("delete {path}") },
            });
        }
        for o in &plan.objects {
            let key = super::objects::key_of(o)?;
            let Some(node) = e.object_node(&key).and_then(|n| e.node(n)) else { continue };
            operations.push(Operation {
                action: "delete".into(),
                xpath: node.xpath(),
                element: None,
                place: None,
                other: None,
                command: format!("delete {}", vertex_estate::set_path(node).join(" ")),
            });
        }
        Ok(Cleanup {
            scope: if q.everywhere { "every place".into() } else { place_name(l.view.scope) },
            places: e.scopes.iter().map(|s| place_name(s.id)).collect(),
            plan,
            operations,
            snapshot: l.model.snapshot.id,
        })
    })
    .await
}

// ------------------------------------------------------------- carrying out ---

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ApplyRequest {
    pub source: String,
    /// The configuration the change was worked out for.
    pub snapshot: i64,
    pub title: String,
    pub operations: Vec<Operation>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Applied {
    pub done: u32,
    /// Why it stopped.
    pub problem: Option<String>,
    /// It stopped, and nothing of it is on the device. If it stopped without
    /// this, a part of it may be there.
    pub undone: bool,
}

/// Whether something may be changed there, and what the log calls it.
fn may_change(app: &App, source: &str) -> Result<String> {
    let s = app.source(source)?;
    if s.kind == SourceKind::File {
        return Err(Fault::input("A file cannot be changed. Copy the commands instead."));
    }
    if s.access != Access::Full {
        return Err(Fault::new(
            FaultKind::ReadOnly,
            "This connection may only read. Change that in its settings first.",
        ));
    }
    Ok(s.label())
}

/// Brings the candidate configuration back to what is running.
async fn put_back(turn: &Turn) -> Result<(), vertex_panos::Error> {
    let cmd = "<load><config><from>running-config.xml</from></config></load>";
    let Err(e) = turn.ask(async |c| c.op(cmd).await).await else { return Ok(()) };
    // It is as good if nothing is there.
    if matches!(turn.ask(async |c| c.pending_changes().await).await, Ok(false)) { Ok(()) } else { Err(e) }
}

/// Whether a release takes several steps as one, all of them or none.
fn takes_all_at_once(version: &str) -> bool {
    let mut parts = version.split(['.', '-']).map(|p| p.parse::<u32>().unwrap_or(0));
    (parts.next().unwrap_or(0), parts.next().unwrap_or(0)) >= (10, 2)
}

/// Writes a change into the candidate configuration. Nothing takes effect
/// before a commit.
pub async fn apply(call: &Call, q: ApplyRequest) -> Result<Applied> {
    let name = may_change(call, &q.source)?;
    if q.operations.is_empty() {
        return Err(Fault::input("There is nothing to change"));
    }
    let turn = call.turn(&q.source)?;
    let (current, _) = call.app.fetch(&q.source, "before a change").await?;
    if current.hash != call.store.snapshot(q.snapshot)?.hash {
        return Err(Fault::new(
            FaultKind::Refused,
            "The configuration on the device has changed since this was worked out. Work it out again first.",
        ));
    }
    if call.app.uncommitted(&q.source).await? {
        return Err(Fault::new(
            FaultKind::Refused,
            "Somebody has changes on the device that are not committed yet. Commit or discard them first, so that they do not get mixed up.",
        ));
    }
    let detail = q.operations.iter().map(|o| o.command.as_str()).collect::<Vec<_>>().join("\n");
    let deed = Deed::new("change.apply", &name, &detail).changing(&q.source, &q.title);
    let own = call.clone();
    call.to_the_end(format!("‘{}’ is being put on {name}", q.title), deed, async move {
        let Err(Stopped { at, error, begun }) = write(&own, &turn, &q).await else {
            own.record("change.apply", &name, &format!("{}\n{detail}", q.title), "ok");
            own.app.set_waiting(&q.source, Some((&q.title, false)))?;
            return Ok(Applied { done: q.operations.len() as u32, problem: None, undone: false });
        };
        let mut undone = true;
        let state = if begun {
            match put_back(&turn).await {
                Ok(()) => "Everything was put back.".to_owned(),
                Err(b) => {
                    undone = false;
                    own.app.set_waiting(&q.source, Some((&q.title, true)))?;
                    let why = b.to_string();
                    let why = why.trim_end_matches('.');
                    format!("Putting it back failed as well ({why}), so a part of it may be on the device.")
                }
            }
        } else {
            "Nothing was changed.".to_owned()
        };
        let step = q.operations.get(at).and_then(|o| o.command.lines().next()).unwrap_or_default();
        let problem = format!("{step} — {}. {state}", error.to_string().trim_end_matches('.'));
        own.record("change.apply", &name, &detail, &format!("failed: {problem}"));
        Ok(Applied { done: at as u32, problem: Some(problem), undone })
    })
    .await
}

/// Where a change stopped, and why.
struct Stopped {
    at: usize,
    error: vertex_panos::Error,
    /// Whether anything of it may be on the device.
    begun: bool,
}

/// Whether a request that failed may have been carried out all the same.
fn in_doubt(e: &vertex_panos::Error) -> bool {
    use vertex_panos::Error as E;
    matches!(e, E::Unreachable { .. } | E::Timeout { .. } | E::Malformed(_) | E::Cancelled)
}

/// Carries out the steps, together where the device can.
async fn write(call: &Call, turn: &Turn, q: &ApplyRequest) -> Result<(), Stopped> {
    let steps: Vec<Step<'_>> = q
        .operations
        .iter()
        .map(|o| Step {
            action: &o.action,
            xpath: &o.xpath,
            element: o.element.as_deref(),
            place: o.place.as_deref(),
            other: o.other.as_deref(),
        })
        .collect();
    let total = steps.len();
    let version = call.source(&q.source).map(|s| s.version).unwrap_or_default();
    if total > 1 && takes_all_at_once(&version) {
        call.progress(0, None, format!("{total} steps, all of them or none"));
        let together = async |c: Client| match c.change_all(&steps).await {
            Ok(()) => Ok(None),
            Err(r) if r.step.is_some() || matches!(r.error, vertex_panos::Error::Device { .. }) => {
                Ok(Some(r))
            }
            Err(r) => Err(r.error),
        };
        match turn.ask(together).await {
            Ok(None) => return Ok(()),
            Ok(Some(Refusal { step: Some(at), error })) => return Err(Stopped { at, error, begun: false }),
            Err(error) => return Err(Stopped { at: 0, begun: in_doubt(&error), error }),
            // It does not know such requests after all, so nothing has happened.
            Ok(Some(Refusal { step: None, error })) => {
                tracing::warn!(%error, "several steps at once were refused, going on one by one");
                put_back(turn).await.map_err(|error| Stopped { at: 0, error, begun: true })?;
            }
        }
    }
    for (n, s) in steps.iter().enumerate() {
        call.progress(n, Some(total), q.operations[n].command.lines().next().unwrap_or_default());
        let mut more: Vec<(&str, &str)> = Vec::new();
        more.extend(s.element.map(|e| ("element", e)));
        more.extend(s.place.map(|p| ("where", p)));
        more.extend(s.other.map(|d| ("dst", d)));
        let done = turn.ask(async |c| c.change(s.action, s.xpath, &more).await).await;
        done.map_err(|error| Stopped { at: n, begun: n > 0 || in_doubt(&error), error })?;
    }
    Ok(())
}

/// What a commit on a device would put into effect.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Pending {
    /// Whether the candidate configuration differs from the running one.
    pub any: bool,
    /// Who changed what, as far as the device tells.
    pub changes: Vec<Uncommitted>,
}

pub async fn pending(call: &Call, source: String) -> Result<Pending> {
    let any = call.app.uncommitted(&source).await?;
    // Not every release can say who it was.
    let told = if any { call.ask(&source, async |c| c.uncommitted().await).await.ok() } else { None };
    Ok(Pending { any, changes: told.unwrap_or_default() })
}

/// Discards what has not been committed.
pub async fn discard(call: &Call, source: String) -> Result<super::Nothing> {
    let name = may_change(call, &source)?;
    let turn = call.turn(&source)?;
    let own = call.clone();
    let deed = Deed::new("change.discard", &name, "");
    call.to_the_end(format!("Changes on {name} are being taken back"), deed, async move {
        let done = put_back(&turn).await;
        let outcome = done.as_ref().map_or_else(ToString::to_string, |()| "ok".to_owned());
        own.record("change.discard", &name, "", &outcome);
        done?;
        own.app.set_waiting(&source, None)?;
        Ok(super::Nothing {})
    })
    .await
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CommitRequest {
    pub source: String,
    pub description: String,
    /// Device groups to send policy to afterwards. Panorama only.
    pub push: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Committed {
    /// `None` when there was nothing to commit.
    pub commit: Option<JobStatus>,
    pub push: Option<JobStatus>,
}

/// Makes the candidate configuration the running one.
pub async fn commit(call: &Call, q: CommitRequest) -> Result<Committed> {
    let name = may_change(call, &q.source)?;
    let turn = call.turn(&q.source)?;
    let source = call.source(&q.source)?;
    if !q.push.is_empty() && source.kind != SourceKind::Panorama {
        return Err(Fault::input("Only Panorama can send policy to device groups"));
    }
    if source.waiting.as_ref().is_some_and(|w| w.partial) {
        return Err(Fault::new(
            FaultKind::Refused,
            "The change that is waiting may not be there completely. Take it back first.",
        ));
    }
    let mut detail = q.description.clone();
    if !q.push.is_empty() {
        detail += &format!("\nthen to {}", q.push.join(", "));
    }
    let own = call.clone();
    let deed = Deed::new("change.commit", &name, &detail);
    call.to_the_end(format!("The commit on {name} is not finished"), deed, async move {
        bring_into_force(&own, &turn, &name, q).await
    })
    .await
}

/// How a job ended, in words for the activity log.
fn ending(done: &Result<JobStatus, vertex_panos::Error>) -> String {
    match done {
        Ok(j) if j.ok => "ok".to_owned(),
        Ok(j) if j.done => format!("failed: {}", j.told()),
        Ok(j) => format!("not finished: {}", j.told()),
        Err(e) => e.to_string(),
    }
}

async fn bring_into_force(call: &Call, turn: &Turn, name: &str, q: CommitRequest) -> Result<Committed> {
    // From here on it goes on by itself, whatever becomes of the connection.
    let follow = async |id: u64, what: &str| {
        call.record("change.start", name, &format!("job {id}: {what}"), "ok");
        turn.ask(async |c| {
            c.follow(id, |s| call.progress(usize::from(s.progress), Some(100), format!("Job {}", s.kind)))
                .await
        })
        .await
    };
    let commit = match turn.ask(async |c| c.commit(&q.description).await).await {
        Ok(Some(id)) => {
            let done = follow(id, &format!("commit, {}", q.description)).await;
            call.record("change.commit", name, &q.description, &ending(&done));
            Some(done?)
        }
        Ok(None) => None,
        Err(e) => {
            call.record("change.commit", name, &q.description, &e.to_string());
            return Err(e.into());
        }
    };
    // A commit that failed leaves everything where it was.
    if commit.as_ref().is_some_and(|j| !j.ok) {
        return Ok(Committed { commit, push: None });
    }
    call.app.set_waiting(&q.source, None)?;
    let mut push = None;
    if !q.push.is_empty() {
        let groups: String = q.push.iter().map(|g| format!("<entry name=\"{}\"/>", escape(g))).collect();
        let cmd = format!(
            "<commit-all><shared-policy><device-group>{groups}</device-group></shared-policy></commit-all>"
        );
        let form = [("type", "commit"), ("action", "all"), ("cmd", cmd.as_str())];
        let to = q.push.join(", ");
        match turn.ask(async |c| c.raw(&form).await).await.map(|r| r.result().parse_at::<u64>("job")) {
            Ok(Some(id)) => {
                let done = follow(id, &format!("push to {to}")).await;
                call.record("change.push", name, &to, &ending(&done));
                push = Some(done?);
            }
            Ok(None) => call.record("change.push", name, &to, "the device found nothing to send"),
            Err(e) => {
                call.record("change.push", name, &to, &e.to_string());
                return Err(e.into());
            }
        }
    }
    // It is in force whether or not it can be read right now.
    if commit.is_some()
        && let Err(e) = call.app.fetch(&q.source, &format!("after a commit: {}", q.description)).await
    {
        tracing::warn!(error = %e, "the configuration cannot be read after a commit");
    }
    Ok(Committed { commit, push })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transactions_came_with_10_2() {
        for (version, can) in [
            ("10.2.0", true),
            ("10.2.13-h3", true),
            ("11.1.4", true),
            ("10.1.14", false),
            ("9.1.0", false),
            ("", false),
        ] {
            assert_eq!(takes_all_at_once(version), can, "{version}");
        }
    }
}
