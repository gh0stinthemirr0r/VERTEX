//! What is wrong, why it matters, and how to fix it.
//!
//! Every check states what it looked at. A check that cannot be answered from
//! the configuration at hand is skipped with a reason, never passed.
//!
//! A device group is judged together with the firewalls in it. Panorama only
//! knows what its templates say about them, so whatever no template sets is
//! neither right nor wrong: the firewall may have it itself.

mod checks;
mod device;
mod rules;

use crate::analysis::Standing;
use crate::compile::{CompiledRule, Policy};
use crate::reach::{Crowd, Outside};
use crate::sets::ZoneSet;
use crate::space::{Cube, Space};
use crate::trace::RuleLink;
use crate::view::PolicyView;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vertex_estate::{
    Device, EstateKind, Name, Network, ObjectKey, PolicyKind, ScopeId, Section, SecurityRule, Settings,
    XrefIndex, Zone, set_path,
};
use vertex_net::{IpSet, grouped};
use vertex_xml::{NodeId, NodeRef};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Severity {
    Info,
    Low,
    Medium,
    High,
    Critical,
}

impl Severity {
    /// Share of the score a check carries.
    pub fn weight(self) -> f64 {
        match self {
            Self::Info => 0.0,
            Self::Low => 1.0,
            Self::Medium => 3.0,
            Self::High => 6.0,
            Self::Critical => 10.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Area {
    Policy,
    Inspection,
    Logging,
    Hygiene,
    Management,
    Resilience,
    Cryptography,
    Network,
}

impl Area {
    pub const ALL: [Self; 8] = [
        Self::Policy,
        Self::Inspection,
        Self::Logging,
        Self::Hygiene,
        Self::Management,
        Self::Resilience,
        Self::Cryptography,
        Self::Network,
    ];
}

/// A control in a published framework that a check relates to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Reference {
    pub framework: String,
    pub control: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CheckInfo {
    pub id: String,
    pub area: Area,
    pub severity: Severity,
    pub title: String,
    pub why: String,
    pub fix: String,
    pub references: Vec<Reference>,
}

/// An object a finding points at.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ObjectLink {
    pub kind: String,
    pub scope: ScopeId,
    pub name: String,
}

impl From<&ObjectKey> for ObjectLink {
    fn from(k: &ObjectKey) -> Self {
        Self { kind: k.kind.slug().to_owned(), scope: k.scope, name: k.name.to_string() }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
#[ts(rename = "FindingSubject")]
pub enum Subject {
    Rule {
        rule: RuleLink,
    },
    Object {
        object: ObjectLink,
    },
    /// A place in the configuration.
    Setting {
        path: String,
        line: Option<u32>,
        /// The firewall that has it, in a configuration for several.
        firewall: Option<String>,
    },
    /// The policy as a whole.
    Policy,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Finding {
    pub subject: Subject,
    pub severity: Severity,
    pub detail: String,
    /// Configuration commands that fix it, where that is mechanical.
    pub commands: Vec<String>,
    /// It is about something a firewall has from Panorama, where alone it can be
    /// changed.
    pub pushed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum CheckState {
    Passed,
    Failed,
    Skipped { reason: String },
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CheckResult {
    pub check: CheckInfo,
    pub state: CheckState,
    /// How many things were examined.
    pub examined: u32,
    pub findings: Vec<Finding>,
    /// Firewalls it says nothing about, because no template sets what it asks for.
    pub unknown: Vec<String>,
    /// What else it leaves out, and why.
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AreaScore {
    pub area: Area,
    /// `None` when every check in the area was skipped.
    pub score: Option<u8>,
    pub passed: u32,
    pub failed: u32,
    pub skipped: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AuditReport {
    /// Weighted share of checks that pass, 0 to 100.
    pub score: Option<u8>,
    pub areas: Vec<AreaScore>,
    pub checks: Vec<CheckResult>,
}

/// How often a rule matched, as far as the firewalls that have it told.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Usage {
    pub hits: u64,
    /// Days since it matched last, or since it is counted if it never did.
    pub idle: Option<u32>,
    /// All of them were counted.
    pub sure: bool,
}

/// How often the rules of a policy matched.
#[derive(Debug, Clone, Copy, Default)]
pub struct Counts<'a> {
    /// By position in the view, `None` if nobody who was counted has the rule.
    pub rules: &'a [Option<Usage>],
    /// Firewalls that have some of them and were not counted.
    pub missing: &'a [String],
    /// The partner in a pair was not counted, which has only stood by of late.
    pub half: bool,
}

/// What the checks look at, prepared once.
pub struct Audit<'a> {
    pub view: &'a PolicyView<'a>,
    pub space: &'a Space,
    pub policy: &'a Policy,
    pub standings: &'a [Standing],
    pub xref: &'a XrefIndex,
    pub counts: Option<Counts<'a>>,
    external: ZoneSet,
    /// The same by the addresses somebody there can have.
    outside: Vec<(ZoneSet, IpSet)>,
    machines: Vec<Machine<'a>>,
    whole: bool,
}

enum Outcome {
    /// It does not concern what is here.
    Skipped(&'static str),
    /// Only these firewalls themselves could tell.
    Unknown(Vec<String>),
    Checked {
        examined: usize,
        findings: Vec<Finding>,
        /// Firewalls that were not, or not completely.
        unknown: Vec<String>,
        note: Option<String>,
    },
}

/// Why a check of a setting cannot be made with what Panorama knows.
const UNSAID: &str = "No template sets this. Open the firewall itself to check it.";

/// A firewall whose settings are looked at.
struct Machine<'a> {
    /// What it is called, in a configuration for several.
    name: Option<String>,
    settings: Settings<'a>,
    /// Interfaces, zones and tunnels of the virtual systems looked at.
    networks: Vec<&'a Network>,
    systems: Vec<Name>,
}

impl<'a> Machine<'a> {
    /// The firewalls a place is about: the one it is, or all in a device group.
    fn all(view: &PolicyView<'a>) -> Vec<Self> {
        let e = view.estate;
        let one = |d: &'a Device, systems: Vec<Name>, networks: Vec<&'a Network>| Self {
            name: (e.kind == EstateKind::Panorama).then(|| d.label().to_string()),
            settings: e.settings(d),
            networks,
            systems,
        };
        if let Some(d) = view.device {
            return vec![one(d, view.vsys.iter().cloned().collect(), view.network.into_iter().collect())];
        }
        let below = |d: &'a Device| {
            let here = d.bindings.iter().filter(|(_, s)| e.lineage(*s).contains(&view.scope));
            let systems: Vec<Name> = here.map(|(v, _)| v.clone()).collect();
            let mut networks: Vec<_> = systems.iter().filter_map(|v| d.network_of(v)).collect();
            networks.sort_unstable();
            networks.dedup();
            one(d, systems, networks.into_iter().map(|n| e.network(n)).collect())
        };
        e.devices_under(view.scope).map(below).collect()
    }

    /// Whether this is known. What a template leaves out, the firewall may have
    /// itself. What a firewall leaves out has the value it always has.
    fn says(&self, path: &str) -> bool {
        self.name.is_none() || self.settings.node(path).is_some()
    }

    /// Whether its interfaces are known, and with them zones and tunnels.
    fn has_network(&self) -> bool {
        self.name.is_none() || self.networks.iter().any(|n| !n.interfaces.is_empty())
    }

    /// Things in its networks. Virtual systems can share some of them.
    fn of<T>(&self, list: impl Fn(&'a Network) -> &'a [T], name: impl Fn(&T) -> &str) -> Vec<&'a T> {
        let mut out: Vec<&'a T> = Vec::new();
        for (i, n) in self.networks.iter().enumerate() {
            let new = |x: &&T| i == 0 || !out.iter().any(|o| name(o) == name(x));
            let new: Vec<&'a T> = list(n).iter().filter(new).collect();
            out.extend(new);
        }
        out
    }

    fn zones(&self) -> Vec<&'a Zone> {
        let mut all = self.of(|n| &n.zones, |z| &z.name);
        all.retain(|z| z.vsys.as_ref().is_none_or(|v| self.systems.contains(v)));
        all
    }

    /// Something about a setting at `node`, called `path` on the firewall.
    fn finding(
        &self,
        node: Option<NodeRef<'_>>,
        path: &str,
        severity: Severity,
        detail: impl Into<String>,
    ) -> Finding {
        let (path, line) = (path.to_owned(), node.map(|n| n.line()));
        Finding::new(Subject::Setting { path, line, firewall: self.name.clone() }, severity, detail)
    }

    /// The command that changes a setting where it is made: on the firewall, or
    /// in the template that `node` is part of.
    fn set(&self, node: Option<NodeRef<'_>>, what: &str) -> String {
        let mut at = node;
        while let Some(n) = at.filter(|n| n.tag() != "config") {
            at = n.parent();
        }
        let template = at.map(|n| set_path(n).join(" ")).filter(|p| !p.is_empty());
        template.map_or_else(|| format!("set {what}"), |t| format!("set {t} {what}"))
    }

    fn unknown(&self) -> Outcome {
        Outcome::Unknown(self.name.iter().cloned().collect())
    }

    /// What one firewall has to say to a check. `sure` is whether that is all.
    fn answer(&self, examined: usize, findings: Vec<Finding>, sure: bool) -> Outcome {
        if examined == 0 && !sure {
            return self.unknown();
        }
        let unknown = if sure { Vec::new() } else { self.name.iter().cloned().collect() };
        Outcome::Checked { examined, findings, unknown, note: None }
    }
}

/// One row of the check table.
struct Check {
    id: &'static str,
    area: Area,
    severity: Severity,
    title: &'static str,
    why: &'static str,
    fix: &'static str,
    /// `framework control` pairs.
    references: &'static [(&'static str, &'static str)],
    run: fn(&Audit<'_>, Severity) -> Outcome,
}

impl Check {
    fn info(&self) -> CheckInfo {
        CheckInfo {
            id: self.id.to_owned(),
            area: self.area,
            severity: self.severity,
            title: self.title.to_owned(),
            why: self.why.to_owned(),
            fix: self.fix.to_owned(),
            references: self
                .references
                .iter()
                .map(|(f, c)| Reference { framework: (*f).to_owned(), control: (*c).to_owned() })
                .collect(),
        }
    }
}

/// The catalogue of checks, for documentation and filters.
pub fn catalogue() -> Vec<CheckInfo> {
    checks::CHECKS.iter().map(Check::info).collect()
}

/// A rule the audit looks at.
#[derive(Clone, Copy)]
struct Row<'a> {
    i: usize,
    rule: &'a SecurityRule,
    compiled: &'a CompiledRule,
    is_default: bool,
}

impl<'a> Audit<'a> {
    pub fn new(
        view: &'a PolicyView<'a>,
        space: &'a Space,
        policy: &'a Policy,
        standings: &'a [Standing],
        xref: &'a XrefIndex,
        counts: Option<Counts<'a>>,
    ) -> Self {
        let there = Outside::of(view);
        let (external, outside) = (there.set(space), there.sides(space));
        let machines = Machine::all(view);
        Self { view, space, policy, standings, xref, counts, external, outside, machines, whole: false }
    }

    /// Names everything there is in a finding, however much that is.
    pub fn in_full(self) -> Self {
        Self { whole: true, ..self }
    }

    /// Whether some of this can come from outside.
    fn comes_in(&self, c: &Cube) -> bool {
        self.outside.iter().any(|(zones, who)| c.from.overlaps(zones) && c.src.values.overlaps(who))
    }

    /// How many of those outside this lets in.
    fn lets_in(&self, c: &Cube) -> Crowd {
        let sides = self.outside.iter().filter(|(zones, _)| c.from.overlaps(zones));
        sides.map(|(_, who)| Crowd::of(&c.src, who)).max().unwrap_or(Crowd::Some)
    }

    /// Whether some of this can go outside.
    fn goes_out(&self, c: &Cube) -> bool {
        self.outside.iter().any(|(zones, who)| c.to.overlaps(zones) && c.dst.values.overlaps(who))
    }

    pub fn run(&self) -> AuditReport {
        let checks: Vec<CheckResult> = checks::CHECKS
            .iter()
            .map(|c| {
                let skipped = |reason: &str| CheckState::Skipped { reason: reason.to_owned() };
                let mut r = CheckResult {
                    check: c.info(),
                    state: CheckState::Passed,
                    examined: 0,
                    findings: Vec::new(),
                    unknown: Vec::new(),
                    note: None,
                };
                match (c.run)(self, c.severity) {
                    Outcome::Skipped(reason) => r.state = skipped(reason),
                    Outcome::Unknown(of) => (r.state, r.unknown) = (skipped(UNSAID), of),
                    Outcome::Checked { examined, findings, unknown, note } => {
                        if !findings.is_empty() {
                            r.state = CheckState::Failed;
                        }
                        r.examined = examined as u32;
                        (r.findings, r.unknown, r.note) = (findings, unknown, note);
                    }
                }
                r.findings.sort_by_key(|f| std::cmp::Reverse(f.severity));
                // No command on the firewall changes what Panorama sends it.
                r.findings.iter_mut().filter(|f| f.pushed).for_each(|f| f.commands.clear());
                r
            })
            .collect();
        let areas = Area::ALL.iter().map(|a| area_score(*a, &checks)).collect();
        AuditReport { score: score(checks.iter()), areas, checks }
    }

    // ------------------------------------------------------------- helpers ---

    /// Rules that can match something. Dead rules are reported once, as dead,
    /// rather than again by every other check.
    fn live(&self) -> impl Iterator<Item = Row<'_>> {
        self.rows().filter(|r| {
            r.compiled.inactive.is_none() && !matches!(self.standings[r.i], Standing::Shadowed { .. })
        })
    }

    fn rows(&self) -> impl Iterator<Item = Row<'_>> {
        self.view.rules.iter().zip(&self.policy.rules).enumerate().map(|(i, (r, compiled))| Row {
            i,
            rule: &r.rule,
            compiled,
            is_default: r.at.is_some_and(|a| a.section == Section::Default),
        })
    }

    /// Live rules somebody wrote that allow traffic.
    fn allowing(&self) -> Vec<Row<'_>> {
        self.live().filter(|r| !r.is_default && r.rule.action.is_allow()).collect()
    }

    fn link(&self, i: usize) -> Option<RuleLink> {
        let r = &self.view.rules[i];
        Some(RuleLink { policy: PolicyKind::Security, at: r.at?, name: r.name().to_string() })
    }

    fn on_rule(&self, i: usize, severity: Severity, detail: String) -> Finding {
        let subject = self.link(i).map_or(Subject::Policy, |rule| Subject::Rule { rule });
        let pushed = self.view.estate.is_pushed(self.view.rules[i].rule.meta.node);
        Finding { pushed, ..Finding::new(subject, severity, detail) }
    }

    /// Whether this is the place to change something. What a firewall has from
    /// Panorama may be of use on another one that gets it as well.
    fn is_own(&self, node: NodeId) -> bool {
        !self.view.estate.is_pushed(node)
    }

    /// Names in a sentence: all of them for a file, otherwise the first few and
    /// how many more there are.
    fn listed(&self, names: impl Iterator<Item = String>) -> String {
        let mut all: Vec<String> = names.collect();
        let more = all.len().saturating_sub(self.most(5));
        all.truncate(all.len() - more);
        let all = all.join(", ");
        if more > 0 { format!("{all} and {} more", grouped(more as u64)) } else { all }
    }

    fn most(&self, usual: usize) -> usize {
        if self.whole { usize::MAX } else { usual }
    }

    fn joined(&self, names: &[Name]) -> String {
        self.listed(names.iter().map(ToString::to_string))
    }

    fn names(&self, list: &[usize]) -> String {
        self.listed(list.iter().map(|i| format!("‘{}’", self.view.rules[*i].name())))
    }

    /// The configuration-mode path of a rule.
    fn path(&self, r: &Row<'_>) -> Option<String> {
        self.view.estate.written(&r.rule.meta).map(|node| set_path(node).join(" "))
    }

    /// Zones in words, for the zones a cube touches.
    fn zone_names(&self, zones: &ZoneSet) -> String {
        if zones.len() == self.space.zones().len() {
            return "any zone".to_owned();
        }
        self.listed(zones.iter().map(|z| self.space.zones()[z].to_string()))
    }

    /// Asks every firewall here, and puts their answers together. It is only
    /// skipped if that is what all of them say.
    fn each(&self, check: impl Fn(&Machine<'a>) -> Outcome) -> Outcome {
        let (mut examined, mut findings, mut unknown) = (0, Vec::new(), Vec::new());
        let (mut answered, mut why) = (false, None);
        for m in &self.machines {
            match check(m) {
                Outcome::Skipped(reason) => why = why.or(Some(reason)),
                Outcome::Unknown(of) => unknown.extend(of),
                Outcome::Checked { examined: n, findings: new, unknown: not, .. } => {
                    answered = true;
                    examined += n;
                    findings.extend(new);
                    unknown.extend(not);
                }
            }
        }
        match why {
            _ if answered => Outcome::Checked { examined, findings, unknown, note: None },
            // What nobody knows matters more than what concerns nobody.
            _ if !unknown.is_empty() => Outcome::Unknown(unknown),
            _ => Outcome::Skipped(why.unwrap_or("There is no firewall here.")),
        }
    }

    /// The same for checks that need more than a policy.
    fn each_with_settings(&self, check: impl Fn(&Machine<'a>) -> Outcome) -> Outcome {
        self.each(|m| {
            // A file can have the policy of a firewall alone.
            if m.name.is_none() && m.settings.node("devices/entry/deviceconfig").is_none() {
                return Outcome::Skipped("This configuration does not contain device settings.");
            }
            check(m)
        })
    }
}

impl Finding {
    fn new(subject: Subject, severity: Severity, detail: impl Into<String>) -> Self {
        Self { subject, severity, detail: detail.into(), commands: Vec::new(), pushed: false }
    }

    /// The firewall it is about, in a configuration for several.
    pub fn firewall(&self) -> Option<&str> {
        match &self.subject {
            Subject::Setting { firewall, .. } => firewall.as_deref(),
            _ => None,
        }
    }

    fn with(mut self, command: impl Into<String>) -> Self {
        self.commands.push(command.into());
        self
    }
}

/// How much of a check passes: any failure costs at least half of it.
fn credit(c: &CheckResult) -> f64 {
    if c.findings.is_empty() {
        return 1.0;
    }
    let mut subjects: Vec<&Subject> = c.findings.iter().map(|f| &f.subject).collect();
    subjects.dedup();
    let share = subjects.len() as f64 / f64::from(c.examined.max(1));
    0.5 * (1.0 - share.min(1.0))
}

/// Works out states and scores again after findings were taken out.
pub fn rescore(report: &mut AuditReport) {
    for c in &mut report.checks {
        if c.state == CheckState::Failed && c.findings.is_empty() {
            c.state = CheckState::Passed;
        }
    }
    report.areas = Area::ALL.iter().map(|a| area_score(*a, &report.checks)).collect();
    report.score = score(report.checks.iter());
}

fn score<'c>(checks: impl Iterator<Item = &'c CheckResult>) -> Option<u8> {
    let (mut got, mut of) = (0.0, 0.0);
    for c in checks.filter(|c| !matches!(c.state, CheckState::Skipped { .. })) {
        let weight = c.check.severity.weight();
        of += weight;
        got += weight * credit(c);
    }
    (of > 0.0).then(|| (100.0 * got / of).round() as u8)
}

fn area_score(area: Area, checks: &[CheckResult]) -> AreaScore {
    let own: Vec<&CheckResult> = checks.iter().filter(|c| c.check.area == area).collect();
    let count = |f: fn(&CheckState) -> bool| own.iter().filter(|c| f(&c.state)).count() as u32;
    AreaScore {
        area,
        score: score(own.iter().copied()),
        passed: count(|s| *s == CheckState::Passed),
        failed: count(|s| *s == CheckState::Failed),
        skipped: count(|s| matches!(s, CheckState::Skipped { .. })),
    }
}
