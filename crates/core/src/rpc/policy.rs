//! Rules: reading them, judging them and asking what they let through.

use super::{Nothing, names};
use crate::app::{App, Call};
use crate::events::AppEvent;
use crate::fault::{Fault, FaultKind, Result};
use crate::links::split;
use crate::models::{Counter, Look, Matches, OUTSIDE, On, OnInFull, TargetRef};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::net::IpAddr;
use ts_rs::TS;
use vertex_engine::audit::ObjectLink;
use vertex_engine::filter::{FieldHelp, fields};
use vertex_engine::{
    Answer, EffectChange, Exposure, Extent, Filter, Inactive, Overlap, Question, RuleLink, Standing,
    ZoneMatrix, ask_with as put, exposure as exposed, limits_text, neighbours, options_text, reachable_from,
};
use vertex_estate::{
    Action, DestinationNat, Estate, EstateKind, Expansion, Inspection, Name, NatRule, ObjectKind, PbfAction,
    PolicyKind, Resolver, RuleMatch, RuleMeta, RuleRef, RuleTarget, ScopeKind, Section, SecurityRule,
    SourceNat, ZoneScope, rule_settings, set_commands,
};
use vertex_net::grouped;
use vertex_panos::read::RuleHits;
use vertex_xml::NodeRef;

// ----------------------------------------------------------------- outline ---

/// A device group, `shared` or a virtual system.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ScopeInfo {
    pub name: String,
    /// The name people know it by, if there is another one.
    pub label: Option<String>,
    pub kind: ScopeKind,
    pub parent: Option<String>,
    pub description: Option<String>,
    /// Rules written here, for each kind of policy.
    pub rules: Vec<(PolicyKind, u32)>,
    pub objects: u32,
    /// Firewalls it applies to, those of its children included.
    pub devices: u32,
    pub target: TargetRef,
}

/// A firewall in the configuration.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DeviceInfo {
    pub serial: String,
    pub name: String,
    pub template: Option<String>,
    /// Virtual system and the scope with its rules.
    pub systems: Vec<(String, String)>,
    pub zones: Vec<String>,
}

/// What a configuration contains, at a glance.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Outline {
    pub snapshot: vertex_store::Snapshot,
    pub kind: EstateKind,
    pub hostname: Option<String>,
    pub version: Option<String>,
    pub scopes: Vec<ScopeInfo>,
    pub devices: Vec<DeviceInfo>,
    /// Where to look first.
    pub first: TargetRef,
    /// Places with a policy of their own to look at, one after the other:
    /// those with firewalls, and those with nothing below them.
    pub places: Vec<(String, TargetRef)>,
    /// Parts that could not be understood.
    pub notes: Vec<String>,
    /// Where application definitions come from.
    pub applications: Option<String>,
    pub application_count: u32,
    pub lines: u32,
}

pub async fn outline(call: &Call, on: On) -> Result<Outline> {
    let model = call.app.model(&on).await?;
    call.work(move || {
        let e = &model.estate;
        let own = |t: &Option<Name>| t.as_ref().map(ToString::to_string);
        let scopes = e.scopes.iter().map(|s| {
            let count = |k: PolicyKind| {
                let of = |rb: &vertex_estate::Rulebase| match k {
                    PolicyKind::Security => rb.security.len(),
                    PolicyKind::Nat => rb.nat.len(),
                    PolicyKind::Pbf => rb.pbf.len(),
                    PolicyKind::Decryption => rb.decryption.len(),
                    other => rb.other.iter().filter(|r| r.kind == other).count(),
                };
                (k, (of(&s.pre) + of(&s.local) + of(&s.post)) as u32)
            };
            ScopeInfo {
                name: s.name.to_string(),
                label: own(&s.label),
                kind: s.kind,
                parent: s.parent.map(|p| e.scope(p).name.to_string()),
                description: own(&s.description),
                rules: PolicyKind::ALL.iter().map(|k| count(*k)).filter(|(_, n)| *n > 0).collect(),
                objects: e.objects(s.id).len() as u32,
                devices: e.devices_under(s.id).count() as u32,
                target: TargetRef::Scope { name: s.name.to_string() },
            }
        });
        let devices = e.devices.iter().map(|d| DeviceInfo {
            serial: d.serial.to_string(),
            name: d.label().to_string(),
            template: own(&d.template_stack),
            systems: d.bindings.iter().map(|(v, s)| (v.to_string(), e.scope(*s).name.to_string())).collect(),
            zones: d
                .network
                .map(|n| names_of(e.network(n).zones.iter().map(|z| &z.name)))
                .unwrap_or_default(),
        });
        let first = match model.target(None)? {
            vertex_engine::Target::Scope(s) => TargetRef::Scope { name: e.scope(s).name.to_string() },
            vertex_engine::Target::Device { device, vsys } => {
                TargetRef::Device { serial: e.device(device).serial.to_string(), vsys: vsys.to_string() }
            }
        };
        Ok(Outline {
            snapshot: model.snapshot.clone(),
            kind: e.kind,
            hostname: own(&e.hostname),
            version: own(&e.config_version),
            scopes: scopes.collect(),
            devices: devices.collect(),
            first,
            places: super::change::all_places(&model),
            notes: e.notes.iter().map(|n| n.message.clone()).collect(),
            applications: e.catalog.version.clone(),
            application_count: e.catalog.len() as u32,
            lines: e.doc.root().descend().map(|n| n.line()).max().unwrap_or(0),
        })
    })
    .await
}

fn names_of<'a>(list: impl Iterator<Item = &'a Name>) -> Vec<String> {
    list.map(ToString::to_string).collect()
}

// ------------------------------------------------------------------- rules ---

/// The beginning of a list, and how long it really is.
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Names {
    pub first: Vec<String>,
    pub count: u32,
}

impl Names {
    pub fn of(list: &[Name], shown: usize) -> Self {
        Self { first: names(&list[..list.len().min(shown)]), count: list.len() as u32 }
    }
}

/// Whether a rule does anything, in the words of a table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Verdict {
    Needed,
    /// Rules above it take everything it could match.
    Shadowed,
    /// Without it, the same would happen.
    Redundant,
    Disabled,
    /// It can never match for another reason.
    Dead,
    /// Too intricate to be sure.
    Undecided,
}

impl Verdict {
    pub fn of(standing: &Standing, inactive: Option<&Inactive>) -> Self {
        match standing {
            Standing::Needed { .. } => Self::Needed,
            Standing::Shadowed { .. } => Self::Shadowed,
            Standing::Redundant { .. } => Self::Redundant,
            Standing::Inactive if inactive == Some(&Inactive::Disabled) => Self::Disabled,
            Standing::Inactive => Self::Dead,
            Standing::Undecided => Self::Undecided,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RuleRow {
    /// Counted from zero, in the order of evaluation.
    pub position: u32,
    /// `None` for the rules PAN-OS adds at the end.
    pub rule: Option<RuleLink>,
    pub name: String,
    pub scope: String,
    pub section: Section,
    pub disabled: bool,
    pub action: Action,
    pub from: Names,
    pub to: Names,
    pub zones: ZoneScope,
    pub source: Names,
    pub negate_source: bool,
    pub destination: Names,
    pub negate_destination: bool,
    pub users: Names,
    pub applications: Names,
    pub services: Names,
    pub categories: Names,
    /// What else has to be so, such as an active schedule.
    pub only_if: Vec<String>,
    /// Security profiles or their group.
    pub inspection: Vec<String>,
    pub grouped: bool,
    pub log_start: bool,
    pub log_end: bool,
    pub log_forwarding: Option<String>,
    pub tags: Vec<String>,
    pub description: Option<String>,
    pub verdict: Option<Verdict>,
    pub hits: Option<f64>,
    #[ts(type = "number | null")]
    pub last_hit: Option<i64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct RuleQuery {
    pub on: On,
    #[serde(default)]
    pub filter: Option<String>,
    pub offset: u32,
    pub limit: u32,
    /// Every name in every field, instead of the first ones.
    #[serde(default)]
    pub whole: Option<bool>,
}

/// A window into the policy.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RulePage {
    pub total: u32,
    pub matched: u32,
    pub rows: Vec<RuleRow>,
    /// Whether verdicts are known already.
    pub assessed: bool,
    /// When matches were counted, if they were.
    pub counted: Option<i64>,
    /// Firewalls that were not. A rule that matched nothing elsewhere may be in
    /// use there.
    pub uncounted: Vec<String>,
}

const SHOWN: usize = 12;

fn inspection_names(i: &Inspection) -> (Vec<String>, bool) {
    match i {
        Inspection::None => (Vec::new(), false),
        Inspection::Group(g) => (vec![g.to_string()], true),
        Inspection::Profiles(list) => {
            (list.iter().map(|(k, n)| format!("{}: {n}", k.label())).collect(), false)
        }
    }
}

/// The firewalls a rule is limited to, or not meant for.
fn limited_to(m: &RuleMeta) -> Vec<String> {
    let places = m.target.iter().flat_map(RuleTarget::places).map(|p| p.to_string());
    places.chain(m.target_tags.iter().map(|t| format!("tag {t}"))).collect()
}

/// What limits a rule besides the things every rule names.
fn only_if(meta: &RuleMeta, on: &RuleMatch) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    out.extend(meta.schedule.iter().map(|s| format!("schedule {s} is active")));
    for (side, posture) in [("source", &on.source_hip), ("destination", &on.destination_hip)] {
        let named: Vec<&str> = posture.iter().map(|n| &**n).filter(|n| *n != "any").collect();
        if !named.is_empty() {
            out.push(format!("the {side} device matches {}", named.join(" or ")));
        }
    }
    let places = limited_to(meta);
    if !places.is_empty() {
        let not = if meta.target_negate { "not " } else { "" };
        out.push(format!("the firewall is {not}{}", places.join(" or ")));
    }
    out.extend(limits_text(on));
    out
}

/// The same for a security rule, whose type limits it, too.
fn only_if_secure(r: &SecurityRule) -> Vec<String> {
    let zones = match r.zones {
        ZoneScope::Universal => None,
        ZoneScope::Intrazone => Some("both ends are in the same zone"),
        ZoneScope::Interzone => Some("the zones are different"),
    };
    zones.map(str::to_owned).into_iter().chain(only_if(&r.meta, &r.on)).collect()
}

impl Look<'_> {
    pub fn row(&self, i: usize, hits: Option<&Matches>, shown: usize) -> RuleRow {
        let r = &self.view.rules[i];
        let rule = &r.rule;
        let on = &rule.on;
        let section = r.at.map_or(Section::Default, |a| a.section);
        let (inspection, grouped) = inspection_names(&rule.inspection);
        let verdict = self
            .known_standings()
            .and_then(|s| Some(Verdict::of(s.get(i)?, self.built.policy.rules.get(i)?.inactive.as_ref())));
        RuleRow {
            position: i as u32,
            rule: self.link(i),
            name: r.name().to_string(),
            scope: r.at.map(|a| self.view.estate.scope(a.scope).name.to_string()).unwrap_or_default(),
            section,
            disabled: rule.meta.disabled,
            action: rule.action,
            from: Names::of(&on.from, shown),
            to: Names::of(&on.to, shown),
            zones: rule.zones,
            source: Names::of(&on.source, shown),
            negate_source: on.negate_source,
            destination: Names::of(&on.destination, shown),
            negate_destination: on.negate_destination,
            users: Names::of(&on.users, shown),
            applications: Names::of(&on.applications, shown),
            services: Names::of(&on.services, shown),
            categories: Names::of(&on.categories, shown),
            // The default rules say in their names which zones they are about.
            only_if: if section == Section::Default { Vec::new() } else { only_if_secure(rule) },
            inspection,
            grouped,
            log_start: rule.log_start,
            log_end: rule.log_end,
            log_forwarding: rule.log_forwarding.as_ref().map(ToString::to_string),
            tags: names(&rule.meta.tags),
            description: rule.meta.description.as_ref().map(ToString::to_string),
            verdict,
            hits: hits.and_then(|h| h.count.get(i).copied().flatten()).map(|n| n as f64),
            last_hit: hits.and_then(|h| h.last.get(i).copied().flatten()),
        }
    }

    /// The positions a filter selects, in order.
    pub fn select(&self, filter: Option<&str>, hits: Option<&Matches>) -> Result<Vec<u32>> {
        let text = filter.map(str::trim).unwrap_or_default();
        if text.is_empty() {
            return Ok((0..self.view.len() as u32).collect());
        }
        let filter =
            Filter::parse(text).map_err(|e| Fault::input(format!("{} (at {})", e.message, e.at + 1)))?;
        if filter.asks_verdicts() {
            self.standings();
        }
        if filter.asks_hits() && hits.is_none() {
            return Err(Fault::input(
                "How often rules have matched is not known here. A firewall has to be asked for it first.",
            ));
        }
        Ok(self.index().select(&self.view, &filter, self.live(hits)))
    }
}

/// A page of the rules, as much as a table shows at once.
pub async fn rules(call: &Call, mut q: RuleQuery) -> Result<RulePage> {
    q.limit = q.limit.min(1000);
    page(call, q, false).await
}

/// Every rule that fits, with the verdict on it, for a report. Lists in it
/// are complete, or cut so that a page can be read.
pub(crate) async fn all_rules(
    call: &Call,
    on: On,
    filter: Option<String>,
    complete: bool,
) -> Result<RulePage> {
    page(call, RuleQuery { on, filter, offset: 0, limit: u32::MAX, whole: Some(complete) }, true).await
}

async fn page(call: &Call, q: RuleQuery, judged: bool) -> Result<RulePage> {
    let shown = if q.whole.unwrap_or_default() { usize::MAX } else { SHOWN };
    let app = call.app.clone();
    let source = q.on.source.clone();
    call.look(&q.on.clone(), move |l| {
        if judged {
            l.standings();
        }
        let hits = l.hits(&app, &source)?;
        let chosen = l.select(q.filter.as_deref(), hits.as_ref())?;
        let rows = chosen.iter().skip(q.offset as usize).take(q.limit as usize);
        Ok(RulePage {
            total: l.view.len() as u32,
            matched: chosen.len() as u32,
            rows: rows.map(|i| l.row(*i as usize, hits.as_ref(), shown)).collect(),
            assessed: l.known_standings().is_some(),
            counted: hits.as_ref().map(|h| h.at),
            uncounted: hits.map(|h| h.missing).unwrap_or_default(),
        })
    })
    .await
}

pub async fn filter_help(_: &Call, _: super::Nothing) -> Result<Vec<FieldHelp>> {
    Ok(fields())
}

/// How many rules there are of each verdict.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Assessment {
    pub rules: u32,
    pub verdicts: Vec<(Verdict, u32)>,
    /// Rules without a single match, where every firewall was counted.
    pub unused: Option<u32>,
}

pub async fn assess(call: &Call, on: On) -> Result<Assessment> {
    let app = call.app.clone();
    let source = on.source.clone();
    call.look(&on, move |l| {
        let standings = l.standings();
        let of = |i: usize| Verdict::of(&standings[i], l.built.policy.rules[i].inactive.as_ref());
        let real: Vec<usize> = (0..l.view.len()).filter(|i| l.view.rules[*i].at.is_some()).collect();
        let kinds = [
            Verdict::Needed,
            Verdict::Shadowed,
            Verdict::Redundant,
            Verdict::Disabled,
            Verdict::Dead,
            Verdict::Undecided,
        ];
        let count = |k: Verdict| (k, real.iter().filter(|i| of(**i) == k).count() as u32);
        let unused = l.hits(&app, &source)?.filter(|h| h.missing.is_empty()).map(|h| {
            let never = |i: &&usize| h.count[**i] == Some(0) && !l.view.rules[**i].rule.meta.disabled;
            real.iter().filter(never).count() as u32
        });
        Ok(Assessment { rules: real.len() as u32, verdicts: kinds.into_iter().map(count).collect(), unused })
    })
    .await
}

/// When matches were read, and firewalls that did not answer.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct HitsRead {
    pub at: i64,
    pub missing: Vec<String>,
}

/// Whose matches to count.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct HitsWanted {
    #[serde(flatten)]
    pub on: On,
    /// On every firewall that has one of the rules, also those of other places.
    /// Only that tells whether a rule is of any use.
    #[serde(default)]
    pub everywhere: Option<bool>,
}

pub async fn read_hits(call: &Call, q: HitsWanted) -> Result<HitsRead> {
    let (at, missing) = call.app.read_hits(call, &q.on, q.everywhere.unwrap_or_default()).await?;
    Ok(HitsRead { at, missing })
}

// ---------------------------------------------------------------- one rule ---

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RuleQuestion {
    pub on: On,
    pub at: RuleRef,
}

/// A rule nearby in terms of what it matches.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Near {
    pub rule: Option<RuleLink>,
    pub name: String,
    pub position: u32,
    pub overlap: Overlap,
    /// What the rule that was asked about does differently from this one where
    /// both match, so `opened` if only the former allows.
    pub differs: Option<EffectChange>,
}

/// How a name in a rule unfolds.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Unfolded {
    pub name: String,
    /// Its definition. Nothing for what stands there as such.
    pub object: Option<ObjectLink>,
    pub value: Option<String>,
    pub problem: Option<String>,
    pub children: Vec<Unfolded>,
}

impl Unfolded {
    pub fn of(e: &Expansion) -> Self {
        Self {
            name: e.name.to_string(),
            object: e.object.as_ref().map(ObjectLink::from),
            value: e.value.clone(),
            problem: e.problem.map(str::to_owned),
            children: e.children.iter().map(Self::of).collect(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RuleDetail {
    pub row: RuleRow,
    pub uuid: Option<String>,
    pub schedule: Option<String>,
    pub group_tag: Option<String>,
    /// Firewalls it is limited to, or kept from.
    pub limited_to: Vec<String>,
    pub limit_inverted: bool,
    /// Nowhere for a rule that decides last without being written.
    pub line: Option<u32>,
    pub source: Vec<Unfolded>,
    pub destination: Vec<Unfolded>,
    pub applications: Vec<Unfolded>,
    pub services: Vec<Unfolded>,
    pub categories: Vec<Unfolded>,
    pub users: Vec<String>,
    pub from: Vec<String>,
    pub to: Vec<String>,
    pub source_hip: Vec<String>,
    pub destination_hip: Vec<String>,
    /// What else limits it, such as a mobile subscriber.
    pub limits: Vec<String>,
    /// What else it sets, such as marking.
    pub options: Vec<String>,
    /// Addresses it covers in the end, joined and sorted, then by name what only
    /// the firewall can resolve.
    pub source_addresses: Vec<String>,
    pub destination_addresses: Vec<String>,
    /// Why it is needed or not, in a sentence.
    pub explanation: String,
    pub others: Vec<Near>,
    /// Others that are not listed.
    pub more_others: u32,
    /// On each firewall that has the rule, also those of other places.
    pub hits_by_device: Vec<DeviceHits>,
    /// Firewalls that have it and were not counted.
    pub uncounted: Vec<String>,
    pub written: AsWritten,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DeviceHits {
    pub device: String,
    pub vsys: String,
    pub hits: f64,
    #[ts(type = "number | null")]
    pub last: Option<i64>,
    #[ts(type = "number | null")]
    pub first: Option<i64>,
}

fn list(l: &Look<'_>, rules: &[usize]) -> String {
    let shown: Vec<String> = rules.iter().take(4).map(|i| format!("‘{}’", l.view.rules[*i].name())).collect();
    match rules.len() {
        n if n > 4 => format!("{} and {} more", shown.join(", "), grouped(n as u64 - 4)),
        _ => shown.join(", "),
    }
}

/// Says why a rule stands as it does.
pub fn explain(l: &Look<'_>, i: usize, standing: &Standing) -> String {
    match standing {
        Standing::Needed { witness, falls_to } => {
            let example = vertex_engine::Region::of(witness, &l.built.space, 2).sentence();
            let then = match falls_to {
                Some(n) => {
                    let r = &l.view.rules[*n];
                    format!("‘{}’ would {} it", r.name(), r.rule.action.as_str())
                }
                None => "nothing would match it".to_owned(),
            };
            format!(
                "It decides traffic no other rule decides the same way, for example {example}. Without this rule, {then}."
            )
        }
        Standing::Shadowed { by, differs } => {
            let but = match differs {
                Some(EffectChange::Opened | EffectChange::Closed) => {
                    ", and they do the opposite, so this rule does not do what it says"
                }
                Some(_) => ", and they treat the traffic differently",
                None => "",
            };
            format!("It never matches. Everything it could match is taken by {} above it{but}.", list(l, by))
        }
        Standing::Redundant { by } => {
            format!("Without it the same would happen, because {} below it does the same.", list(l, by))
        }
        Standing::Inactive => match l.built.policy.rules[i].inactive.as_ref() {
            Some(Inactive::Disabled) => "It is disabled.".to_owned(),
            Some(Inactive::Expired(end)) => format!("Its schedule ended {}.", end.replace('@', " at ")),
            Some(Inactive::NoZone(z)) => {
                format!("It never matches, because no firewall here has the zone {}.", names(z).join(", "))
            }
            Some(Inactive::Empty(what)) => format!("It never matches, because its {what} is empty."),
            None => "It never matches.".to_owned(),
        },
        Standing::Undecided => "It is too intricate to say for certain whether it is needed.".to_owned(),
    }
}

/// The addresses a field covers in the end. One for all but some covers the rest.
fn covered(r: &Resolver<'_>, list: &[Name], all_but: bool) -> Vec<String> {
    let m = r.addresses(list);
    if !all_but {
        return m.describe(200);
    }
    let mut out = m.ips.complement().describe(200);
    out.extend(m.symbols.iter().map(|s| format!("except {s}")));
    out
}

/// How often a rule matched on each firewall that has it, and which of them were
/// not counted.
fn by_device(
    l: &Look<'_>,
    app: &App,
    source: &str,
    kind: PolicyKind,
    at: Option<RuleRef>,
    rule: &RuleMeta,
) -> Result<(Vec<DeviceHits>, Vec<String>)> {
    let (counted, missing) = l.each_count(app, source, kind.tag(), at, rule)?;
    let one = |(on, h): (Counter, RuleHits)| DeviceHits {
        device: on.name,
        vsys: on.vsys,
        hits: h.hits as f64,
        last: h.last,
        first: h.first,
    };
    Ok((counted.into_iter().map(one).collect(), missing))
}

fn unfold(r: &Resolver<'_>, kinds: &[ObjectKind], list: &[Name]) -> Vec<Unfolded> {
    r.expand_all(kinds, list).iter().map(Unfolded::of).collect()
}

pub async fn rule(call: &Call, q: RuleQuestion) -> Result<RuleDetail> {
    let app = call.app.clone();
    let source = q.on.source.clone();
    call.look(&q.on.clone(), move |l| {
        let i =
            l.view.position(q.at).ok_or_else(|| Fault::missing("This rule is not in this configuration"))?;
        let r = &l.view.rules[i];
        let (rule, on, e) = (&r.rule, &r.rule.on, l.view.estate);
        let resolver = Resolver::new(e, l.view.scope);
        let hits = l.hits(&app, &source)?;
        // One rule alone is quick to judge, all of them may still be under way.
        let alone;
        let standing = match l.known_standings() {
            Some(s) => &s[i],
            None => {
                alone = vertex_engine::assess_one(&l.built.policy, &l.built.space, i);
                &alone
            }
        };
        let mut row = l.row(i, hits.as_ref(), SHOWN);
        row.verdict = Some(Verdict::of(standing, l.built.policy.rules[i].inactive.as_ref()));
        let near = neighbours(&l.built.policy, &l.built.space, i);
        let more_others = near.len().saturating_sub(60) as u32;
        let near = near.into_iter().take(60).map(|n| Near {
            rule: l.link(n.rule),
            name: l.view.rules[n.rule].name().to_string(),
            position: n.rule as u32,
            overlap: n.overlap,
            differs: n.differs,
        });
        let (hits_by_device, uncounted) =
            by_device(l, &app, &source, PolicyKind::Security, r.at, &rule.meta)?;
        let node = e.written(&rule.meta);
        Ok(RuleDetail {
            uuid: rule.meta.uuid.as_ref().map(ToString::to_string),
            schedule: rule.meta.schedule.as_ref().map(ToString::to_string),
            group_tag: rule.meta.group_tag.as_ref().map(ToString::to_string),
            limited_to: limited_to(&rule.meta),
            limit_inverted: rule.meta.target_negate,
            line: node.map(|n| n.line()),
            source: unfold(&resolver, ObjectKind::ADDRESSES, &on.source),
            destination: unfold(&resolver, ObjectKind::ADDRESSES, &on.destination),
            applications: unfold(&resolver, ObjectKind::APPLICATIONS, &on.applications),
            services: unfold(&resolver, ObjectKind::SERVICES, &on.services),
            categories: unfold(&resolver, ObjectKind::CATEGORIES, &on.categories),
            users: names(&on.users),
            from: names(&on.from),
            to: names(&on.to),
            source_hip: names(&on.source_hip),
            destination_hip: names(&on.destination_hip),
            limits: limits_text(on),
            options: options_text(rule),
            source_addresses: covered(&resolver, &on.source, on.negate_source),
            destination_addresses: covered(&resolver, &on.destination, on.negate_destination),
            explanation: explain(l, i, standing),
            others: near.collect(),
            more_others,
            hits_by_device,
            uncounted,
            written: AsWritten::of(e, node),
            row,
        })
    })
    .await
}

/// How something is written in a configuration.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AsWritten {
    /// Empty for what counts without being written.
    pub xml: String,
    /// Those that make it. None for what comes from Panorama, because they work
    /// only there.
    pub commands: Vec<String>,
    /// A firewall has it from Panorama.
    pub pushed: bool,
}

impl AsWritten {
    pub fn of(e: &Estate, node: Option<NodeRef<'_>>) -> Self {
        let pushed = node.is_some_and(|n| e.is_pushed(n.id()));
        let own = node.filter(|_| !pushed);
        Self {
            xml: node.map(|n| n.to_xml()).unwrap_or_default(),
            commands: own.map(set_commands).unwrap_or_default(),
            pushed,
        }
    }
}

/// A rule as a log entry or a session of a firewall names it.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct NamedRule {
    /// The firewall that says so.
    pub source: String,
    /// Its virtual system, if that is known.
    #[serde(default)]
    pub vsys: Option<String>,
    /// A security rule if absent.
    #[serde(default)]
    pub kind: Option<PolicyKind>,
    pub name: String,
}

/// Where such a rule is written.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FoundRule {
    /// The policy of this firewall.
    pub on: On,
    pub rule: RuleLink,
}

/// Finds a rule by the name a firewall gave. What Panorama knows about the
/// firewall comes first, then the firewall's own configuration.
pub async fn named(call: &Call, q: NamedRule) -> Result<FoundRule> {
    let firewall = call.source(&q.source)?.name;
    let place = |source: &str, target| On { source: source.to_owned(), snapshot: None, target };
    let (connection, serial) = split(&q.source);
    let vsys = q.vsys.filter(|v| !v.is_empty());
    let managed = serial.map(|serial| {
        let vsys = vsys.clone().unwrap_or_else(|| "vsys1".to_owned());
        place(connection, Some(TargetRef::Device { serial: serial.to_owned(), vsys }))
    });
    let own = place(&q.source, vsys.map(|name| TargetRef::Scope { name }));
    let kind = q.kind.unwrap_or(PolicyKind::Security);
    for on in managed.into_iter().chain([own]) {
        let name = q.name.clone();
        let found = call.look(&on, move |l| {
            let rule = if kind == PolicyKind::Security {
                l.view.position_of(&name).and_then(|i| l.link(i))
            } else {
                let mut all = plain_rules(l, kind, SHOWN).into_iter();
                all.find(|p| *p.meta.name.0 == *name).map(|p| RuleLink { policy: kind, at: p.at, name })
            };
            Ok(rule.map(|rule| (l.model.snapshot.id, rule)))
        });
        match found.await {
            Ok(Some((id, rule))) => return Ok(FoundRule { on: On { snapshot: Some(id), ..on }, rule }),
            Err(f) if f.kind != FaultKind::Missing => return Err(f),
            Ok(None) | Err(_) => {}
        }
    }
    Err(Fault::missing(format!(
        "The policy of {firewall} has no rule ‘{}’. It may have been renamed or removed since.",
        q.name
    )))
}

// ------------------------------------------------------------ other policy ---

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct OtherQuery {
    pub on: On,
    pub kind: PolicyKind,
    #[serde(default)]
    pub text: Option<String>,
    /// Lists with everything in them instead of the beginning, for a file.
    #[serde(default)]
    pub whole: Option<bool>,
    pub offset: u32,
    pub limit: u32,
}

/// A rule of any other kind of policy, such as NAT.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OtherRow {
    pub position: u32,
    pub rule: RuleLink,
    pub scope: String,
    pub section: Section,
    pub disabled: bool,
    pub from: Names,
    pub to: Names,
    pub source: Names,
    pub negate_source: bool,
    pub destination: Names,
    pub negate_destination: bool,
    pub applications: Names,
    pub services: Names,
    pub users: Names,
    pub categories: Names,
    /// What else limits it, such as a schedule.
    pub only_if: Vec<String>,
    /// What it does, one thing per line.
    pub does: Vec<String>,
    pub tags: Vec<String>,
    pub description: Option<String>,
    pub hits: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OtherQuestion {
    pub on: On,
    pub kind: PolicyKind,
    pub at: RuleRef,
}

/// Such a rule with everything it names.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OtherDetail {
    pub row: OtherRow,
    pub from: Vec<String>,
    pub to: Vec<String>,
    pub source: Vec<Unfolded>,
    pub destination: Vec<Unfolded>,
    pub applications: Vec<Unfolded>,
    pub services: Vec<Unfolded>,
    pub categories: Vec<Unfolded>,
    pub users: Vec<String>,
    /// Addresses it puts in the place of others, or sends traffic to.
    pub becomes: Vec<Unfolded>,
    pub hits_by_device: Vec<DeviceHits>,
    /// Firewalls that have it and were not counted.
    pub uncounted: Vec<String>,
    pub written: AsWritten,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OtherPage {
    pub total: u32,
    pub matched: u32,
    pub rows: Vec<OtherRow>,
}

fn nat_does(n: &NatRule) -> Vec<String> {
    let mut out = Vec::new();
    match &n.source_nat {
        SourceNat::None => {}
        SourceNat::DynamicIpPort { pool, interface } => out.push(match interface {
            Some(i) => format!("Source becomes the address of {i}"),
            None => format!("Source becomes {}, with other ports", names(pool).join(", ")),
        }),
        SourceNat::DynamicIp { pool } => {
            out.push(format!("Source becomes one of {}", names(pool).join(", ")))
        }
        SourceNat::StaticIp { to, bidirectional } => {
            let both = if *bidirectional { ", in both directions" } else { "" };
            out.push(format!("Source becomes {to}{both}"));
        }
    }
    match &n.destination_nat {
        DestinationNat::None => {}
        DestinationNat::Static { to, port } | DestinationNat::Dynamic { to, port } => {
            let port = port.map(|p| format!(", port {p}")).unwrap_or_default();
            out.push(format!("Destination becomes {to}{port}"));
        }
    }
    if out.is_empty() {
        out.push("No translation".to_owned());
    }
    out
}

/// Settings of a rule that are put into words one by one.
fn in_own_words(kind: PolicyKind) -> &'static [&'static str] {
    match kind {
        PolicyKind::Nat => &[
            "to-interface",
            "source-translation/dynamic-ip-and-port/translated-address",
            "source-translation/dynamic-ip-and-port/interface-address/interface",
            "source-translation/dynamic-ip/translated-address",
            "source-translation/static-ip",
            "destination-translation/translated-address",
            "destination-translation/translated-port",
            "dynamic-destination-translation/translated-address",
            "dynamic-destination-translation/translated-port",
        ],
        PolicyKind::Pbf => &[
            "action/forward/egress-interface",
            "action/forward/nexthop",
            "action/forward/monitor/ip-address",
            "action/forward/monitor/disable-if-unreachable",
            "action/forward-to-vsys",
            "action/discard",
            "action/no-pbf",
            "enforce-symmetric-return/enabled",
        ],
        PolicyKind::Decryption => &["action", "type", "profile"],
        _ => &[],
    }
}

/// Every other setting as its path says it, such as `protection/aggregate/profile`.
fn in_words((path, value): &(String, String)) -> Option<String> {
    // What it is where nobody chose anything says nothing.
    if path == "nat-type" && value == "ipv4" {
        return None;
    }
    let what = path.strip_prefix("action/").unwrap_or(path).replace(['/', '-'], " ");
    let what: String =
        what.chars().take(1).flat_map(char::to_uppercase).chain(what.chars().skip(1)).collect();
    Some(if value == "yes" { what } else { format!("{what} {value}") })
}

/// A rule of another kind, in the terms they have in common.
struct Plain<'a> {
    at: RuleRef,
    meta: &'a RuleMeta,
    on: RuleMatch,
    only_if: Vec<String>,
    does: Vec<String>,
    /// Addresses it puts in the place of others, or sends traffic to.
    becomes: Vec<Name>,
}

impl<'a> Plain<'a> {
    fn new(at: RuleRef, meta: &'a RuleMeta, on: RuleMatch, does: Vec<String>) -> Self {
        Self { at, meta, only_if: only_if(meta, &on), on, does, becomes: Vec::new() }
    }

    /// Adds what else the rule sets, and takes away conditions it does not name.
    /// Rules of this kind may not even have them.
    fn and(mut self, l: &Look<'_>, known: &[&str]) -> Self {
        let Some(node) = l.view.estate.node(self.meta.node) else { return self };
        self.does.extend(rule_settings(node, known).iter().filter_map(in_words));
        let on = &mut self.on;
        let lists = [
            ("application", &mut on.applications),
            ("source-user", &mut on.users),
            ("category", &mut on.categories),
        ];
        for (tag, list) in lists {
            if node.child(tag).is_none() {
                list.clear();
            }
        }
        self
    }

    fn row(&self, l: &Look<'_>, kind: PolicyKind, position: usize, shown: usize) -> OtherRow {
        OtherRow {
            position: position as u32,
            rule: RuleLink { policy: kind, at: self.at, name: self.meta.name.0.to_string() },
            scope: l.view.estate.scope(self.at.scope).name.to_string(),
            section: self.at.section,
            disabled: self.meta.disabled,
            from: Names::of(&self.on.from, shown),
            to: Names::of(&self.on.to, shown),
            source: Names::of(&self.on.source, shown),
            negate_source: self.on.negate_source,
            destination: Names::of(&self.on.destination, shown),
            negate_destination: self.on.negate_destination,
            applications: Names::of(&self.on.applications, shown),
            services: Names::of(&self.on.services, shown),
            users: Names::of(&self.on.users, shown),
            categories: Names::of(&self.on.categories, shown),
            only_if: self.only_if.clone(),
            does: self.does.clone(),
            tags: names(&self.meta.tags),
            description: self.meta.description.as_ref().map(ToString::to_string),
            hits: None,
        }
    }
}

fn plain_rules<'a>(l: &'a Look<'_>, kind: PolicyKind, shown: usize) -> Vec<Plain<'a>> {
    let v = &l.view;
    let known = in_own_words(kind);
    match kind {
        PolicyKind::Nat => {
            let one = |(at, n): (RuleRef, &'a NatRule)| {
                let on = RuleMatch {
                    from: n.from.clone(),
                    to: n.to.clone(),
                    source: n.source.clone(),
                    destination: n.destination.clone(),
                    services: vec![n.service.clone()],
                    ..RuleMatch::default()
                };
                let mut p = Plain::new(at, &n.meta, on, nat_does(n));
                p.only_if.extend(n.to_interface.iter().map(|i| format!("it leaves through {i}")));
                match &n.source_nat {
                    SourceNat::DynamicIpPort { pool, .. } | SourceNat::DynamicIp { pool } => {
                        p.becomes.extend(pool.iter().cloned());
                    }
                    SourceNat::StaticIp { to, .. } => p.becomes.push(to.clone()),
                    SourceNat::None => {}
                }
                if let DestinationNat::Static { to, .. } | DestinationNat::Dynamic { to, .. } =
                    &n.destination_nat
                {
                    p.becomes.push(to.clone());
                }
                p.and(l, known)
            };
            v.nat().into_iter().map(one).collect()
        }
        PolicyKind::Pbf => {
            let does = |a: &PbfAction| match a {
                PbfAction::Forward { interface, next_hop, watched } => {
                    let out = interface.as_ref().map(|i| format!("Leaves through {i}"));
                    let hop = next_hop.as_ref().map(|h| format!("Next hop {h}"));
                    let watched = watched.as_ref().map(|w| {
                        let what = w.address.as_ref().map_or("the next hop", |a| a);
                        let then = match w.skipped {
                            true => "the rules after it are tried",
                            false => "the routing table decides",
                        };
                        format!("Only while {what} answers, otherwise {then}")
                    });
                    out.into_iter().chain(hop).chain(watched).collect()
                }
                PbfAction::Discard => vec!["Is dropped".to_owned()],
                PbfAction::ToVsys(vsys) => vec![format!("Goes to virtual system {vsys}")],
                PbfAction::None => vec!["Follows the routing table".to_owned()],
            };
            v.pbf()
                .into_iter()
                .map(|(at, r)| {
                    let on = RuleMatch { from: r.from.clone(), ..r.on.clone() };
                    let mut p = Plain::new(at, &r.meta, on, does(&r.action));
                    if r.symmetric {
                        p.does.push("Answers go back the way they came".to_owned());
                    }
                    if let PbfAction::Forward { next_hop, watched, .. } = &r.action {
                        let watched = watched.as_ref().and_then(|w| w.address.as_ref());
                        p.becomes.extend(next_hop.iter().chain(watched).cloned());
                        p.becomes.dedup();
                    }
                    p.and(l, known)
                })
                .collect()
        }
        PolicyKind::Decryption => v
            .decryption()
            .into_iter()
            .map(|(at, r)| {
                let what = if r.decrypt { "Decrypts" } else { "Does not decrypt" };
                let mut does = vec![format!("{what} ({})", r.kind)];
                does.extend(r.profile.as_ref().map(|p| format!("Profile {p}")));
                Plain::new(at, &r.meta, r.on.clone(), does).and(l, known)
            })
            .collect(),
        PolicyKind::Security => Vec::new(),
        kind => v
            .rules(|rb| &rb.other)
            .into_iter()
            .filter(|(_, r)| r.kind == kind)
            .map(|(at, r)| {
                let mut on = r.on.clone();
                if let Some(ports) = &r.ports {
                    on.services = ports.describe(shown).iter().map(|p| p.as_str().into()).collect();
                }
                let counts = kind == PolicyKind::AppOverride;
                let counts = counts.then(|| format!("Counts as {}", on.applications.join(", ")));
                let known: &[&str] = if r.ports.is_some() { &["protocol", "port"] } else { &[] };
                Plain::new(at, &r.meta, on, counts.into_iter().collect()).and(l, known)
            })
            .collect(),
    }
}

pub async fn other(call: &Call, q: OtherQuery) -> Result<OtherPage> {
    let app = call.app.clone();
    let source = q.on.source.clone();
    call.look(&q.on.clone(), move |l| {
        let shown = if q.whole.unwrap_or_default() { usize::MAX } else { SHOWN };
        let all = plain_rules(l, q.kind, shown);
        let words: Vec<String> = q
            .text
            .as_deref()
            .unwrap_or_default()
            .to_lowercase()
            .split_whitespace()
            .map(str::to_owned)
            .collect();
        let fits = |p: &Plain<'_>| {
            let on = &p.on;
            let mut all = vec![p.meta.name.0.to_lowercase()];
            let lists = [&on.from, &on.to, &on.source, &on.destination, &on.applications, &on.services];
            for list in lists.into_iter().chain([&on.users, &on.categories, &p.meta.tags]) {
                all.extend(list.iter().map(|n| n.to_lowercase()));
            }
            all.extend(p.does.iter().chain(&p.only_if).map(|d| d.to_lowercase()));
            all.extend(p.meta.description.iter().map(|d| d.to_lowercase()));
            words.iter().all(|w| all.iter().any(|t| t.contains(w)))
        };
        let total = all.len() as u32;
        let chosen: Vec<(usize, Plain<'_>)> = all.into_iter().enumerate().filter(|(_, p)| fits(p)).collect();
        let window: Vec<&(usize, Plain<'_>)> =
            chosen.iter().skip(q.offset as usize).take(q.limit.min(1000) as usize).collect();
        let named = window.iter().map(|(_, p)| &*p.meta.name.0);
        let hits = l.matches(&app, &source, q.kind.tag(), named)?;
        let count = |n: usize| hits.as_ref().and_then(|h| h.count[n]).map(|n| n as f64);
        let rows = window
            .iter()
            .enumerate()
            .map(|(n, (i, p))| OtherRow { hits: count(n), ..p.row(l, q.kind, *i, shown) });
        Ok(OtherPage { total, matched: chosen.len() as u32, rows: rows.collect() })
    })
    .await
}

/// One rule of another kind in detail.
pub async fn other_rule(call: &Call, q: OtherQuestion) -> Result<OtherDetail> {
    let app = call.app.clone();
    let source = q.on.source.clone();
    call.look(&q.on.clone(), move |l| {
        let kind = q.kind;
        let all = plain_rules(l, kind, SHOWN);
        let i = all.iter().position(|p| p.at == q.at);
        let i = i.ok_or_else(|| Fault::missing("This rule is not in this configuration"))?;
        let (p, e) = (&all[i], l.view.estate);
        let on = &p.on;
        let r = Resolver::new(e, l.view.scope);
        let (hits_by_device, uncounted) = by_device(l, &app, &source, kind, Some(p.at), p.meta)?;
        Ok(OtherDetail {
            row: p.row(l, kind, i, SHOWN),
            from: names(&on.from),
            to: names(&on.to),
            source: unfold(&r, ObjectKind::ADDRESSES, &on.source),
            destination: unfold(&r, ObjectKind::ADDRESSES, &on.destination),
            applications: unfold(&r, ObjectKind::APPLICATIONS, &on.applications),
            services: unfold(&r, ObjectKind::SERVICES, &on.services),
            categories: unfold(&r, ObjectKind::CATEGORIES, &on.categories),
            users: names(&on.users),
            becomes: unfold(&r, ObjectKind::ADDRESSES, &p.becomes),
            hits_by_device,
            uncounted,
            written: AsWritten::of(e, e.written(p.meta)),
        })
    })
    .await
}

// --------------------------------------------------------------- questions ---

pub async fn matrix(call: &Call, on: On) -> Result<ZoneMatrix> {
    call.look(&on, |l| Ok(vertex_engine::reach::zone_matrix(&l.view, &l.built.policy, &l.built.space))).await
}

pub async fn exposure(call: &Call, q: OnInFull) -> Result<Exposure> {
    let whole = q.whole.unwrap_or_default();
    exposure_with(call, q.on, if whole { Extent::WHOLE } else { Extent::SCREEN }).await
}

/// The same, with as much spelled out as wanted.
pub(crate) async fn exposure_with(call: &Call, on: On, extent: Extent) -> Result<Exposure> {
    call.look(&on, move |l| Ok(exposed(&l.view, &l.built.policy, &l.built.space, extent))).await
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct ZoneSide {
    pub zone: String,
    /// Whether it leads outside. Left out, the configuration tells.
    #[serde(default)]
    pub outside: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ZoneSides {
    pub source: String,
    pub zones: Vec<ZoneSide>,
}

/// Says which zones lead outside, where that was not recognised.
pub async fn outside(call: &Call, q: ZoneSides) -> Result<Nothing> {
    let source = call.source(&q.source)?;
    let mut said: BTreeMap<String, bool> = call.store.get(OUTSIDE, &q.source)?.unwrap_or_default();
    for z in q.zones {
        match z.outside {
            Some(outside) => said.insert(z.zone, outside),
            None => said.remove(&z.zone),
        };
    }
    call.store.put(OUTSIDE, &q.source, &said)?;
    call.forget_models(&q.source)?;
    let one =
        |(zone, outside): (&String, &bool)| format!("{zone} {}", if *outside { "outside" } else { "inside" });
    let details = said.iter().map(one).collect::<Vec<_>>().join(", ");
    call.record("policy.outside", &source.label(), &details, "ok");
    call.tell(AppEvent::Sources);
    Ok(Nothing {})
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AskPolicy {
    pub on: On,
    pub question: Question,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WhereQuestion {
    pub on: On,
    /// Addresses, networks, ranges or object names.
    pub source: Vec<String>,
    pub destination: Vec<String>,
}

/// Zones that addresses belong to. Empty when that is not known.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ZonesBehind {
    pub from: Vec<String>,
    pub to: Vec<String>,
}

/// Which zones belong to the addresses somebody names.
pub async fn zones_behind(call: &Call, q: WhereQuestion) -> Result<ZonesBehind> {
    call.look(&q.on.clone(), move |l| {
        let (from, to) = vertex_engine::zones_behind(&l.view, &q.source, &q.destination);
        let text = |l: Vec<vertex_estate::Name>| l.iter().map(ToString::to_string).collect();
        Ok(ZonesBehind { from: text(from), to: text(to) })
    })
    .await
}

/// What happens to a kind of traffic.
pub async fn ask(call: &Call, q: AskPolicy) -> Result<Answer> {
    ask_with(call, q, Extent::SCREEN).await
}

pub(crate) async fn ask_with(call: &Call, q: AskPolicy, extent: Extent) -> Result<Answer> {
    call.look(&q.on.clone(), move |l| Ok(put(&l.view, &l.model.context, &q.question, extent))).await
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct ReachQuestion {
    pub on: On,
    pub host: IpAddr,
    #[serde(default)]
    pub zone: Option<String>,
}

/// Everything one address can reach.
pub async fn reachable(call: &Call, q: ReachQuestion) -> Result<Answer> {
    reachable_with(call, q, Extent::SCREEN).await
}

pub(crate) async fn reachable_with(call: &Call, q: ReachQuestion, extent: Extent) -> Result<Answer> {
    call.look(&q.on.clone(), move |l| {
        Ok(reachable_from(&l.view, &l.built.policy, &l.built.space, q.host, q.zone.as_deref(), extent))
    })
    .await
}
