//! Configurations, compiled and ready to be asked.
//!
//! Reading a configuration takes a moment; asking it does not. The last few
//! that were used are kept, together with everything worked out from them.

use crate::app::{App, Call};
use crate::fault::{Fault, FaultKind, Result};
use crate::links::{Source, SourceKind, split};
use futures::StreamExt;
use parking_lot::Mutex;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::{Arc, OnceLock};
use tokio::sync::OnceCell;
use ts_rs::TS;
use vertex_engine::audit::Usage;
use vertex_engine::filter::Live;
use vertex_engine::{
    Classifier, Context, Placement, Policy, PolicyRule, PolicyView, RuleIndex, RuleLink, Space, Standing,
    Target, assess, compile,
};
use vertex_estate::{
    Catalog, Estate, EstateKind, Name, PolicyKind, Resolver, RuleMeta, RuleRef, ScopeId, ScopeKind, Symbol,
    SymbolKind, XrefIndex,
};
use vertex_net::IpSet;
use vertex_panos::Client;
use vertex_panos::read::{HaState, RuleHits};
use vertex_store::{Snapshot, now};

/// Models kept in memory.
const KEPT: usize = 6;

/// How long it still says something that a rule matched nothing, in milliseconds.
const COUNTED: i64 = 24 * 3600 * 1000;

/// What somebody said about zones of a source: that they lead outside, or do not.
pub(crate) const OUTSIDE: &str = "outside";
/// Kind of the documents with what run-time lists of a snapshot contained.
pub(crate) const LISTS: &str = "lists";

/// Whose policy to look at.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum TargetRef {
    /// A device group, `shared` or a virtual system.
    Scope { name: String },
    /// One virtual system of one firewall that Panorama manages.
    Device { serial: String, vsys: String },
}

/// Which configuration a question is about.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct On {
    pub source: String,
    /// The newest one if absent.
    #[serde(default)]
    pub snapshot: Option<i64>,
    /// The first place with rules if absent.
    #[serde(default)]
    pub target: Option<TargetRef>,
}

/// Which configuration a question is about, and how much is told.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct OnInFull {
    #[serde(flatten)]
    pub on: On,
    /// Every member of every list, for a file that others work with. Otherwise
    /// the first ones and how many more there are.
    #[serde(default)]
    pub whole: Option<bool>,
}

/// What an address list held when the configuration was read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LiveList {
    pub name: String,
    /// `externalList` or `dynamicGroup`.
    pub kind: String,
    pub members: Vec<String>,
}

/// A policy in the engine's own form, and what was worked out from it.
pub struct Built {
    pub space: Space,
    pub policy: Policy,
    standings: OnceLock<Vec<Standing>>,
    index: OnceLock<RuleIndex>,
    classifier: OnceLock<Classifier>,
}

pub struct Model {
    pub snapshot: Snapshot,
    pub estate: Estate,
    pub lists: Vec<LiveList>,
    pub context: Context,
    xref: OnceLock<XrefIndex>,
    built: Mutex<FxHashMap<Target, Arc<OnceLock<Built>>>>,
}

/// By rulebase and rule.
type Rows = HashMap<(String, String), RuleHits>;

/// How often rules of one firewall matched.
pub struct Hits {
    pub at: i64,
    /// It is one of a pair, and the one that does the work.
    working: bool,
    /// It is one of a pair, and leaves the work to its partner.
    standing_by: bool,
    rows: Rows,
}

/// A firewall that counts how often rules of a policy match.
pub struct Counter {
    pub source: String,
    pub vsys: String,
    pub name: String,
    /// Whether its partner in a pair is known here.
    paired: bool,
}

impl Counter {
    fn key(&self) -> String {
        format!("{}|{}", self.source, self.vsys)
    }
}

/// How often the rules of a policy matched, as far as its firewalls told.
pub struct Matches {
    /// When the first of them was counted.
    pub at: i64,
    /// One for each rule, `None` where it is not known. That a rule matched
    /// nothing is only known once every firewall was counted.
    pub count: Vec<Option<u64>>,
    /// When each matched last, in seconds.
    pub last: Vec<Option<i64>>,
    /// Days since then, or since it is counted if it never did. Only known once
    /// every firewall was counted, too.
    pub idle: Vec<Option<u32>>,
    /// Firewalls that were not counted.
    pub missing: Vec<String>,
}

/// How much use the rules of a policy are to all firewalls that have them.
pub struct Uses {
    pub rules: Vec<Option<Usage>>,
    /// Firewalls that were not counted.
    pub missing: Vec<String>,
    /// The only one of a pair that was counted is the one that does the work.
    pub half: bool,
}

/// What some firewalls told about how often their rules matched.
struct Told {
    counted: Vec<(Counter, Arc<Hits>)>,
    missing: Vec<String>,
}

/// One rule, as they see it together.
struct Sum {
    hits: u64,
    last: Option<i64>,
    /// Days since then, or since it is counted if it never matched.
    idle: Option<u32>,
}

impl Told {
    fn of(app: &App, counters: Vec<Counter>) -> Self {
        let known = app.models.hits.lock();
        let (mut counted, mut missing) = (Vec::new(), Vec::new());
        for c in counters {
            match known.get(&c.key()).filter(|h| now() - h.at < COUNTED) {
                None => missing.push(c.name),
                Some(h) => {
                    missing.extend(h.absent(&c));
                    counted.push((c, h.clone()));
                }
            }
        }
        Self { counted, missing }
    }

    /// `None` if none of them has the rule.
    fn rule(&self, base: &str, name: &str) -> Option<Sum> {
        let key = (base.to_owned(), name.to_owned());
        let found: Vec<&RuleHits> = self.counted.iter().filter_map(|(_, h)| h.rows.get(&key)).collect();
        let last = found.iter().filter_map(|h| h.last).max();
        let since = last.or_else(|| found.iter().filter_map(|h| h.since()).max());
        let days = |t: i64| u32::try_from((now() / 1000 - t).max(0) / 86_400).unwrap_or(u32::MAX);
        let hits = found.iter().map(|h| h.hits).sum();
        (!found.is_empty()).then(|| Sum { hits, last, idle: since.map(days) })
    }

    fn half(&self) -> bool {
        self.counted.iter().any(|(c, h)| h.working && !c.paired)
    }
}

/// A content release with the file its application definitions are kept in.
struct Release {
    version: String,
    file: String,
}

impl Release {
    /// How those of the lab start. They must never stand for a real device that
    /// has the same release.
    const LAB: &str = "lab-";

    fn of(s: &Source) -> Option<Self> {
        let version = s.applications.clone()?;
        let safe: String =
            version.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect();
        Some(Self { file: format!("{}{safe}.xml", if s.lab { Self::LAB } else { "" }), version })
    }
}

#[derive(Default)]
pub struct Models {
    list: Mutex<Vec<(i64, Arc<OnceCell<Arc<Model>>>)>>,
    pub(crate) hits: Mutex<HashMap<String, Arc<Hits>>>,
    catalogs: Mutex<HashMap<String, Arc<Catalog>>>,
}

impl Models {
    pub fn forget(&self, snapshot: i64) {
        self.list.lock().retain(|(id, _)| *id != snapshot);
    }

    fn cell(&self, snapshot: i64) -> Arc<OnceCell<Arc<Model>>> {
        let mut list = self.list.lock();
        let found = list.iter().position(|(id, _)| *id == snapshot).map(|i| list.remove(i));
        let entry = found.unwrap_or_else(|| (snapshot, Arc::default()));
        let cell = entry.1.clone();
        list.push(entry);
        if list.len() > KEPT {
            list.remove(0);
        }
        cell
    }
}

impl Model {
    fn read(
        snapshot: Snapshot,
        bytes: &[u8],
        lists: Vec<LiveList>,
        catalog: Option<Arc<Catalog>>,
        outside: BTreeMap<String, bool>,
        names: &HashMap<String, String>,
    ) -> Result<Self> {
        let estate = Estate::from_xml(bytes)
            .map_err(|e| Fault::new(FaultKind::Refused, format!("The configuration cannot be read: {e}")))?;
        let mut estate = match catalog {
            Some(c) => estate.with_catalog(c),
            None => estate,
        };
        estate.outside = outside.into_iter().map(|(zone, leads)| (zone.as_str().into(), leads)).collect();
        // The configuration of a Panorama lists its firewalls by serial number.
        for d in estate.devices.iter_mut().filter(|d| d.hostname.is_none()) {
            d.hostname = names.get(&*d.serial).map(|n| n.as_str().into());
        }
        let mut context = Context {
            now: Some(jiff::ZonedDateTime::now().strftime("%Y/%m/%d@%H:%M").to_string()),
            ..Context::default()
        };
        for scope in &estate.scopes {
            let resolver = Resolver::new(&estate, scope.id);
            for l in &lists {
                let set: Vec<IpSet> = l.members.iter().filter_map(|m| IpSet::parse(m).ok()).collect();
                let set = IpSet::union_all(&set);
                let found = resolver.addresses(&[l.name.as_str().into()]).symbols;
                let mine = |s: &Symbol| {
                    *s.name == *l.name
                        && matches!(s.kind, SymbolKind::ExternalList | SymbolKind::DynamicGroup)
                };
                for s in found.into_iter().filter(mine) {
                    context.resolved.insert(s, set.clone());
                }
            }
        }
        Ok(Self { snapshot, estate, lists, context, xref: OnceLock::new(), built: Mutex::default() })
    }

    pub fn xref(&self) -> &XrefIndex {
        self.xref.get_or_init(|| XrefIndex::build(&self.estate))
    }

    /// Finds the place a question is about.
    pub fn target(&self, wanted: Option<&TargetRef>) -> Result<Target> {
        let e = &self.estate;
        match wanted {
            Some(TargetRef::Scope { name }) => {
                let s = e.scope_named(name);
                s.map(|s| Target::Scope(s.id))
                    .ok_or_else(|| Fault::missing(format!("‘{name}’ does not exist in this configuration")))
            }
            Some(TargetRef::Device { serial, vsys }) => {
                let d = e.device_by_serial(serial).filter(|d| d.bindings.iter().any(|(v, _)| **v == **vsys));
                d.map(|d| Target::Device { device: d.id, vsys: vsys.as_str().into() }).ok_or_else(|| {
                    Fault::missing(format!("The firewall {serial} is not in this configuration"))
                })
            }
            None => {
                let kind =
                    if e.kind == EstateKind::Panorama { ScopeKind::DeviceGroup } else { ScopeKind::Vsys };
                let rules = |s: &vertex_estate::Scope| {
                    s.pre.security.len() + s.local.security.len() + s.post.security.len()
                };
                let mine = || e.scopes.iter().filter(|s| s.kind == kind);
                let first = mine().find(|s| rules(s) > 0).or_else(|| mine().next()).or(e.scopes.first());
                first.map(|s| Target::Scope(s.id)).ok_or_else(|| Fault::missing("The configuration is empty"))
            }
        }
    }

    /// Whose policy decides the sessions of a firewall, for each of its virtual
    /// systems that this is about. In a configuration of Panorama these are the
    /// firewall's own places, as far as they are `wanted` or below it.
    pub fn places_of(&self, f: &Source, wanted: Option<&TargetRef>) -> Result<Vec<(Target, Option<Name>)>> {
        let e = &self.estate;
        let panorama = e.kind == EstateKind::Panorama;
        let wanted = wanted.map(|t| self.target(Some(t))).transpose()?;
        let Some(d) = e.device_by_serial(&f.serial).filter(|_| panorama) else {
            let target = match wanted {
                Some(t) => t,
                None if panorama => {
                    return Err(Fault::input(format!("{} is not in this configuration", f.name)));
                }
                None => self.target(None)?,
            };
            let vsys = Placement::new(e, &target).and_then(|p| p.vsys);
            return Ok(vec![(target, vsys)]);
        };
        let (scope, own) = match &wanted {
            None => (None, None),
            Some(Target::Scope(s)) => (Some(*s), None),
            Some(Target::Device { device, vsys }) => {
                let bound = e.device(*device).bindings.iter().find(|(v, _)| v == vsys);
                (bound.map(|(_, s)| *s), (*device == d.id).then_some(vsys))
            }
        };
        let fits = |(v, s): &&(Name, ScopeId)| {
            scope.is_none_or(|w| e.lineage(*s).contains(&w)) && own.is_none_or(|o| o == v)
        };
        let place =
            |(v, _): &(Name, ScopeId)| (Target::Device { device: d.id, vsys: v.clone() }, Some(v.clone()));
        let places: Vec<_> = d.bindings.iter().filter(fits).map(place).collect();
        if places.is_empty() {
            let place = scope.map(|s| e.scope(s)).map(|s| s.label.as_ref().unwrap_or(&s.name).to_string());
            return Err(Fault::input(format!(
                "{} does not get its rules from {}. Choose a firewall that does",
                f.name,
                place.unwrap_or_else(|| "this Panorama".to_owned())
            )));
        }
        Ok(places)
    }

    fn built(&self, target: &Target, view: &PolicyView<'_>) -> Arc<OnceLock<Built>> {
        let cell = self.built.lock().entry(target.clone()).or_default().clone();
        cell.get_or_init(|| {
            let (space, mut policies) = compile(&[view], &self.context);
            Built {
                space,
                policy: policies.swap_remove(0),
                standings: OnceLock::new(),
                index: OnceLock::new(),
                classifier: OnceLock::new(),
            }
        });
        cell
    }

    /// Opens one place in the configuration for questions.
    pub fn look(self: &Arc<Self>, target: Option<&TargetRef>) -> Result<(Target, Arc<OnceLock<Built>>)> {
        let target = self.target(target)?;
        let view = PolicyView::new(&self.estate, &target)
            .ok_or_else(|| Fault::missing("This place does not exist"))?;
        let built = self.built(&target, &view);
        Ok((target, built))
    }
}

/// One policy with everything needed to ask it something.
pub struct Look<'m> {
    pub model: &'m Model,
    pub target: Target,
    pub view: PolicyView<'m>,
    pub built: &'m Built,
}

impl Look<'_> {
    pub fn standings(&self) -> &[Standing] {
        self.built.standings.get_or_init(|| assess(&self.built.policy, &self.built.space))
    }

    /// Only what is already known, for tables that should not wait.
    pub fn known_standings(&self) -> Option<&[Standing]> {
        self.built.standings.get().map(Vec::as_slice)
    }

    pub fn index(&self) -> &RuleIndex {
        self.built.index.get_or_init(|| RuleIndex::new(&self.view))
    }

    pub fn classifier(&self) -> &Classifier {
        self.built.classifier.get_or_init(|| Classifier::new(&self.built.policy, &self.built.space))
    }

    pub fn link(&self, i: usize) -> Option<RuleLink> {
        let r = self.view.rules.get(i)?;
        Some(RuleLink { policy: PolicyKind::Security, at: r.at?, name: r.name().to_string() })
    }

    /// The firewalls this policy runs on, as `(source, vsys)`.
    pub fn devices(&self, source: &str) -> Vec<(String, String)> {
        let e = self.view.estate;
        match &self.target {
            Target::Device { device, vsys } if e.kind == EstateKind::Panorama => {
                vec![(format!("{}/{}", split(source).0, e.device(*device).serial), vsys.to_string())]
            }
            _ => self.having(source, self.view.scope),
        }
    }

    /// The firewalls that have what is written in one place.
    fn having(&self, source: &str, scope: ScopeId) -> Vec<(String, String)> {
        let e = self.view.estate;
        if e.kind == EstateKind::Firewall {
            let vsys = self.view.vsys.as_ref().map_or_else(|| "vsys1".to_owned(), ToString::to_string);
            return vec![(source.to_owned(), vsys)];
        }
        let at = split(source).0;
        let mut out = Vec::new();
        for d in e.devices_under(scope) {
            for (vsys, _) in d.bindings.iter().filter(|(_, s)| e.lineage(*s).contains(&scope)) {
                out.push((format!("{at}/{}", d.serial), vsys.to_string()));
            }
        }
        out
    }

    /// The firewalls that have one rule, also those of other places.
    pub fn having_rule(&self, source: &str, at: RuleRef, rule: &RuleMeta) -> Vec<(String, String)> {
        let e = self.view.estate;
        let mut on = self.having(source, at.scope);
        on.retain(|(id, vsys)| {
            let Some(d) = split(id).1.and_then(|serial| e.device_by_serial(serial)) else { return true };
            let there = Target::Device { device: d.id, vsys: vsys.as_str().into() };
            Placement::new(e, &there).is_none_or(|p| p.applies_here(rule) != Some(false))
        });
        on
    }

    /// The places rules of this policy are written in.
    fn origins(&self) -> BTreeSet<ScopeId> {
        self.view.rules.iter().filter_map(|r| Some(r.at?.scope)).collect()
    }

    /// The firewalls that count for this policy, or for any of its rules if
    /// `everywhere`. Those of other places have some of them as well.
    pub fn counters(&self, app: &App, source: &str, everywhere: bool) -> Result<Vec<Counter>> {
        let mut on = self.devices(source);
        if everywhere {
            on.extend(self.origins().into_iter().flat_map(|s| self.having(source, s)));
        }
        app.counters(on)
    }

    /// Matches of each rule in the rulebase of a kind, by name, added up over the
    /// firewalls of this place.
    pub fn matches<'n>(
        &self,
        app: &App,
        source: &str,
        base: &str,
        rules: impl Iterator<Item = &'n str>,
    ) -> Result<Option<Matches>> {
        if app.models.hits.lock().is_empty() {
            return Ok(None);
        }
        let Told { counted, missing } = Told::of(app, self.counters(app, source, false)?);
        let Some(at) = counted.iter().map(|(_, h)| h.at).min() else { return Ok(None) };
        let told = Told { counted, missing };
        let all = told.missing.is_empty();
        let (mut count, mut last, mut idle) = (Vec::new(), Vec::new(), Vec::new());
        for name in rules {
            let r = told.rule(base, name);
            count.push(r.as_ref().map(|r| r.hits).filter(|n| *n > 0 || all));
            last.push(r.as_ref().and_then(|r| r.last));
            idle.push(r.and_then(|r| r.idle).filter(|_| all));
        }
        Ok(Some(Matches { at, count, last, idle, missing: told.missing }))
    }

    /// Of how much use the security rules are. That takes all firewalls that have
    /// them, also those of other places.
    pub fn uses(&self, app: &App, source: &str) -> Result<Option<Uses>> {
        let mut told: BTreeMap<ScopeId, Told> = BTreeMap::new();
        for scope in self.origins() {
            told.insert(scope, Told::of(app, app.counters(self.having(source, scope))?));
        }
        let missing: BTreeSet<&String> = told.values().flat_map(|t| &t.missing).collect();
        if !missing.is_empty() && told.values().all(|t| t.counted.is_empty()) {
            return Ok(None);
        }
        let of = |r: &PolicyRule<'_>| {
            let by = told.get(&r.at?.scope)?;
            let Sum { hits, idle, .. } = by.rule("security", r.name())?;
            Some(Usage { hits, idle, sure: by.missing.is_empty() })
        };
        Ok(Some(Uses {
            rules: self.view.rules.iter().map(of).collect(),
            missing: missing.into_iter().cloned().collect(),
            half: told.values().any(Told::half),
        }))
    }

    /// Matches of one rule of a rulebase on each firewall that has it, and those
    /// that were not counted.
    pub fn each_count(
        &self,
        app: &App,
        source: &str,
        base: &str,
        at: Option<RuleRef>,
        rule: &RuleMeta,
    ) -> Result<(Vec<(Counter, RuleHits)>, Vec<String>)> {
        let on = at.map_or_else(|| self.devices(source), |at| self.having_rule(source, at, rule));
        let told = Told::of(app, app.counters(on)?);
        let key = (base.to_owned(), rule.name.0.to_string());
        let of = |(c, h): (Counter, Arc<Hits>)| Some((c, h.rows.get(&key)?.clone()));
        Ok((told.counted.into_iter().filter_map(of).collect(), told.missing))
    }

    /// Matches of the security rules, in their order.
    pub fn hits(&self, app: &App, source: &str) -> Result<Option<Matches>> {
        self.matches(app, source, "security", self.view.rules.iter().map(|r| &**r.name()))
    }

    pub fn live<'a>(&'a self, hits: Option<&'a Matches>) -> Live<'a> {
        Live {
            hits: hits.map(|h| h.count.as_slice()),
            idle: hits.map(|h| h.idle.as_slice()),
            standings: self.known_standings(),
        }
    }
}

impl Hits {
    /// The partner that does the work, where nobody here knows it.
    fn absent(&self, c: &Counter) -> Option<String> {
        (self.standing_by && !c.paired).then(|| format!("the active partner of {}", c.name))
    }
}

impl App {
    /// Reads the configurations of a source anew when they are next asked.
    pub fn forget_models(&self, source: &str) -> Result<()> {
        for s in self.store.snapshots(Some(source))? {
            self.models.forget(s.id);
        }
        Ok(())
    }

    /// Reads a device's configuration and keeps it if it is new.
    pub async fn fetch(self: &Arc<Self>, source: &str, reason: &str) -> Result<(Snapshot, bool)> {
        let found = self.source(source)?;
        if found.kind == SourceKind::File {
            return Err(Fault::input("A file does not change. Import it again to replace it."));
        }
        let xml = self.ask(source, async |c| vertex_panos::config::running(&c).await).await?;
        // It may have been removed in the meantime.
        self.source(source)?;
        let (snapshot, new) = self.store.add_snapshot(source, xml.as_bytes(), reason)?;
        let client = self.client(source)?;
        // Address lists change without any commit, so they are read each time.
        let lists =
            if found.kind == SourceKind::Firewall { self.live_lists(&client, xml).await } else { Vec::new() };
        let before: Option<Vec<LiveList>> = self.store.get(LISTS, &snapshot.id.to_string())?;
        if before.as_ref() != Some(&lists) {
            self.store.put(LISTS, &snapshot.id.to_string(), &lists)?;
            self.models.forget(snapshot.id);
        }
        if let Some(release) = Release::of(&found) {
            self.learn_applications(&client, &release).await;
        }
        if self.store.get::<crate::links::Waiting>("waiting", source)?.is_some() {
            // The configuration is here either way.
            let _ = self.uncommitted(source).await;
        }
        self.tell(crate::events::AppEvent::Sources);
        Ok((snapshot, new))
    }

    async fn live_lists(&self, client: &Client, xml: String) -> Vec<LiveList> {
        let names = tokio::task::spawn_blocking(move || {
            let estate = Estate::from_xml(xml.as_bytes()).ok()?;
            let used = |l: &&vertex_estate::ExternalList| l.kind == vertex_estate::ExternalListKind::Ip;
            let all = estate.scopes.iter().flat_map(|s| s.objects.external_lists.iter().filter(used));
            Some(all.map(|l| l.name.to_string()).collect::<Vec<_>>())
        });
        let names = names.await.ok().flatten().unwrap_or_default();
        let mut out = Vec::new();
        for name in names {
            // A list that cannot be read stays a name, and the answers say so.
            if let Ok(members) = client.external_list(&name).await {
                out.push(LiveList { name, kind: "externalList".into(), members });
            }
        }
        let groups = client.dynamic_groups().await.unwrap_or_default();
        out.extend(groups.into_iter().map(|(name, members)| LiveList {
            name,
            kind: "dynamicGroup".into(),
            members,
        }));
        out
    }

    /// Keeps the application definitions of a content release once.
    async fn learn_applications(&self, client: &Client, release: &Release) {
        let file = self.folder.join("applications").join(&release.file);
        if file.exists() {
            return;
        }
        let Ok(doc) = vertex_panos::config::applications(client).await else { return };
        let saved = std::fs::create_dir_all(self.folder.join("applications"))
            .and_then(|()| std::fs::write(&file, doc.root().to_xml()));
        if let Err(e) = saved {
            tracing::warn!(error = %e, "application definitions cannot be kept");
        }
    }

    /// Removes the definitions that came from a lab.
    pub(crate) fn forget_applications_of_lab(&self) {
        let Ok(files) = std::fs::read_dir(self.folder.join("applications")) else { return };
        for f in files.flatten().filter(|f| f.file_name().to_string_lossy().starts_with(Release::LAB)) {
            let _ = std::fs::remove_file(f.path());
        }
    }

    fn catalog(&self, release: &Release) -> Option<Arc<Catalog>> {
        if let Some(c) = self.models.catalogs.lock().get(&release.file) {
            return Some(c.clone());
        }
        let bytes = std::fs::read(self.folder.join("applications").join(&release.file)).ok()?;
        let doc = vertex_xml::Doc::parse(&bytes).ok()?;
        let read = Arc::new(Catalog::from_predefined(doc.root(), Some(release.version.clone())));
        // Something went wrong with this file if it knows less than we do.
        if read.len() < Catalog::builtin().len() / 2 {
            return None;
        }
        self.models.catalogs.lock().insert(release.file.clone(), read.clone());
        Some(read)
    }

    /// The configuration a question is about, read from the device when
    /// nothing is stored yet.
    pub async fn model(self: &Arc<Self>, on: &On) -> Result<Arc<Model>> {
        let id = match on.snapshot {
            Some(id) => id,
            None => match self.store.snapshots(Some(&on.source))?.first() {
                Some(s) => s.id,
                None => self.fetch(&on.source, "first look").await?.0.id,
            },
        };
        let cell = self.models.cell(id);
        let app = self.clone();
        let load = async || {
            Call::own(self)
                .work(move || {
                    let snapshot = app.store.snapshot(id)?;
                    let bytes = app.store.snapshot_contents(id)?;
                    let lists = app.store.get(LISTS, &id.to_string())?.unwrap_or_default();
                    let release = app.source(&snapshot.source).ok().and_then(|s| Release::of(&s));
                    let catalog = release.and_then(|r| app.catalog(&r));
                    let outside = app.store.get(OUTSIDE, &snapshot.source)?.unwrap_or_default();
                    let names = app.names_of_firewalls();
                    Model::read(snapshot, &bytes, lists, catalog, outside, &names).map(Arc::new)
                })
                .await
        };
        cell.get_or_try_init(load).await.cloned()
    }

    async fn hits_of(&self, counter: Counter) -> (Counter, Result<Hits>) {
        let read = self.ask(&counter.source, async |c| {
            let mut rows = HashMap::new();
            for base in vertex_panos::read::COUNTED {
                for h in c.rule_hits(&counter.vsys, base).await? {
                    rows.insert(((*base).to_owned(), h.name.clone()), h);
                }
            }
            let pair = match c.ha_state().await {
                // What does not know pairs is not in one.
                Err(vertex_panos::Error::Device { .. }) => HaState::default(),
                pair => pair?,
            };
            let standing_by = pair.stands_by();
            Ok(Hits { at: now(), working: pair.enabled && !standing_by, standing_by, rows })
        });
        let read = read.await;
        (counter, read)
    }

    /// Firewalls that may tell how often rules matched, and their partners, which
    /// may have done the work until a moment ago.
    fn counters(&self, on: Vec<(String, String)>) -> Result<Vec<Counter>> {
        let known: HashMap<String, Source> = self.sources()?.into_iter().map(|s| (s.id.clone(), s)).collect();
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for (id, vsys) in on {
            let partner = known.get(&id).and_then(|s| s.peer.clone());
            for id in [Some(id), partner].into_iter().flatten() {
                if !seen.insert((id.clone(), vsys.clone())) {
                    continue;
                }
                let s = known.get(&id);
                let name = s.map_or_else(|| split(&id).1.unwrap_or(&id).to_owned(), |s| s.name.clone());
                let paired = s.is_some_and(|s| s.peer.is_some());
                out.push(Counter { source: id, vsys: vsys.clone(), name, paired });
            }
        }
        Ok(out)
    }

    /// Asks the firewalls of a place how often their rules matched, or all that
    /// have any of its rules if `everywhere`.
    pub async fn read_hits(
        self: &Arc<Self>,
        call: &Call,
        on: &On,
        everywhere: bool,
    ) -> Result<(i64, Vec<String>)> {
        let model = self.model(on).await?;
        let (app, source, target) = (self.clone(), on.source.clone(), on.target.clone());
        let ask = move || with(&model, target.as_ref(), |l| l.counters(&app, &source, everywhere));
        let counters = call.work(ask).await?;
        let total = counters.len();
        let (mut missing, mut absent) = (Vec::new(), Vec::new());
        let mut work =
            futures::stream::iter(counters.into_iter().map(|c| self.hits_of(c))).buffer_unordered(12);
        let mut n = 0;
        while let Some((counter, read)) = work.next().await {
            n += 1;
            call.progress(n, Some(total), counter.name.clone());
            match read {
                Ok(hits) => {
                    absent.extend(hits.absent(&counter).map(|p| format!("{p}: It is not known here")));
                    self.models.hits.lock().insert(counter.key(), Arc::new(hits));
                }
                Err(e) => {
                    // What it told before may no longer be right.
                    self.models.hits.lock().remove(&counter.key());
                    missing.push(format!("{}: {}", counter.name, e.message));
                }
            }
        }
        if missing.len() == total && total > 0 {
            return Err(Fault::new(FaultKind::Unreachable, missing.join("\n")));
        }
        missing.extend(absent);
        Ok((now(), missing))
    }
}

/// Opens a place in a model and asks it something.
pub fn with<R>(
    model: &Arc<Model>,
    target: Option<&TargetRef>,
    f: impl FnOnce(&Look<'_>) -> Result<R>,
) -> Result<R> {
    let (target, cell) = model.look(target)?;
    let view =
        PolicyView::new(&model.estate, &target).ok_or_else(|| Fault::missing("This place does not exist"))?;
    let built = cell.get().ok_or_else(|| Fault::internal("a policy was not compiled"))?;
    f(&Look { model, target, view, built })
}

impl Call {
    /// Asks a policy something, away from the threads that answer windows.
    pub async fn look<R: Send + 'static>(
        &self,
        on: &On,
        f: impl FnOnce(&Look<'_>) -> Result<R> + Send + 'static,
    ) -> Result<R> {
        let model = self.app.model(on).await?;
        let target = on.target.clone();
        self.work(move || with(&model, target.as_ref(), f)).await
    }
}
