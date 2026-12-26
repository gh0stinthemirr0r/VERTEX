//! One simulated device: its configuration, its jobs, and what it answers.

use crate::logs::{Filter, Record, Source};
use crate::traffic::{Crossing, Flow, crossings};
use crate::tree::{Node, Step, steps};
use crate::vitals::{Trouble, Troubles, since};
use crate::world::{self, Device};
use crate::{config, noise};
use parking_lot::{Mutex, RwLock};
use std::collections::{BTreeSet, HashMap};
use std::fmt::Write;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;
use vertex_engine::Context;
use vertex_estate::{Estate, PolicyKind, Referrer, XrefIndex};
use vertex_xml::{Doc, escape};

/// Everything the devices share.
pub struct World {
    pub flows: Vec<Flow>,
    pub troubles: RwLock<Troubles>,
    pub machines: Vec<Machine>,
    /// Seconds by which the clock of the lab was moved forward.
    pub ahead: RwLock<f64>,
    pub meddler: RwLock<Option<Meddler>>,
    /// Every device says that it is simulated.
    pub declared: AtomicBool,
}

/// What becomes of a request when a test gets in its way.
#[derive(Debug, Clone, Copy)]
pub enum Fate {
    /// It is carried out as usual, but later.
    Slow(Duration),
    /// The connection breaks before it is carried out.
    Lost,
    /// It is carried out, but the connection breaks before the answer.
    Unanswered,
    /// The answer is changed on its way.
    Altered(fn(String) -> String),
    /// Panorama answers it itself instead of the firewall it is meant for.
    NotPassedOn,
}

/// Decides about a request, given the name of the device and the fields.
pub type Meddler = Arc<dyn Fn(&str, &HashMap<String, String>) -> Option<Fate> + Send + Sync>;

impl World {
    /// The time in the lab, in seconds since 1970.
    pub fn now(&self) -> f64 {
        crate::server::now() + *self.ahead.read()
    }

    /// Whether nobody can reach a device at the moment.
    pub fn cut_off(&self, device: &str) -> bool {
        since(&self.troubles.read(), device, Trouble::CutOff, self.now()).is_some()
    }
}

/// Every rule of a configuration, with the rulebase it is in.
fn rules(config: Option<&Node>) -> BTreeSet<(String, String)> {
    fn walk(node: &Node, out: &mut BTreeSet<(String, String)>) {
        for c in &node.children {
            if !matches!(c.tag.as_str(), "rulebase" | "pre-rulebase" | "post-rulebase") {
                walk(c, out);
                continue;
            }
            for base in &c.children {
                let list = base.children.iter().filter(|n| n.tag == "rules").flat_map(|n| &n.children);
                out.extend(list.filter_map(Node::name).map(|n| (base.tag.clone(), n.to_owned())));
            }
        }
    }
    let mut out = BTreeSet::new();
    if let Some(config) = config {
        walk(config, &mut out);
    }
    out
}

/// A refusal in the words a device would use.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fault {
    pub code: u16,
    pub message: String,
}

impl Fault {
    pub fn new(code: u16, message: impl Into<String>) -> Self {
        Self { code, message: message.into() }
    }
}

pub type Answer = Result<String, Fault>;

/// What follows from a configuration, worked out once per commit.
pub struct Derived {
    pub estate: Estate,
    pub crossings: Vec<Crossing>,
}

pub struct Job {
    pub id: u64,
    pub kind: &'static str,
    pub user: String,
    pub started: f64,
    pub seconds: f64,
    pub note: String,
    /// The firewalls a push is for, and whether it reaches them.
    shares: Vec<(&'static Device, bool)>,
    /// What takes effect when it is done.
    effect: Option<Effect>,
}

enum Effect {
    /// The candidate configuration as it was when the commit began, and how
    /// many changes had been made until then.
    Commit(Node, usize),
    /// Firewalls that receive their policy, by name.
    Push(Vec<&'static str>),
}

#[derive(Clone)]
struct Query {
    kind: String,
    filter: Filter,
    limit: usize,
    skip: usize,
    oldest_first: bool,
    at: f64,
}

struct Inner {
    candidate: Node,
    running: Node,
    /// Who changed what since the last commit: administrator, action, place.
    journal: Vec<[String; 3]>,
    pushed: Option<Node>,
    /// Names without anything behind them that were there from the start.
    loose: Option<BTreeSet<Loose>>,
    /// When rules came that were not there from the start, by rulebase and name.
    written: HashMap<(String, String), f64>,
    derived: Option<Arc<Derived>>,
    jobs: Vec<Job>,
    queries: HashMap<u64, Query>,
    /// Support files being made, and since when.
    exports: HashMap<u64, f64>,
    next: u64,
    /// Totals that only ever grow, with the time they were last brought forward.
    totals: HashMap<String, (f64, Vec<f64>)>,
}

pub struct Machine {
    pub device: &'static Device,
    pub booted: f64,
    inner: Mutex<Inner>,
}

impl World {
    pub fn new(now: f64) -> Self {
        let panorama = config::panorama();
        let mut machines = vec![Machine::new(&world::PANORAMA, panorama.clone(), None, now)];
        for d in world::FIREWALLS {
            machines.push(Machine::new(d, config::effective(d), config::pushed(d, &panorama), now));
        }
        Self {
            flows: crate::traffic::flows(),
            troubles: RwLock::default(),
            machines,
            ahead: RwLock::default(),
            meddler: RwLock::default(),
            declared: AtomicBool::default(),
        }
    }

    pub fn machine(&self, name: &str) -> Option<&Machine> {
        self.machines.iter().find(|m| m.device.name == name || m.device.serial == name)
    }
}

impl Machine {
    fn new(device: &'static Device, config: Node, pushed: Option<Node>, now: f64) -> Self {
        let days = 9.0 + noise::unit(&[noise::key(device.name), 1]) * 180.0;
        let inner = Inner {
            candidate: config.clone(),
            running: config,
            journal: Vec::new(),
            pushed,
            loose: None,
            written: HashMap::new(),
            derived: None,
            jobs: Vec::new(),
            queries: HashMap::new(),
            exports: HashMap::new(),
            next: 400 + noise::key(device.name) % 300,
            totals: HashMap::new(),
        };
        Self { device, booted: now - days * 86_400.0, inner: Mutex::new(inner) }
    }

    pub fn is_panorama(&self) -> bool {
        self.device.name == world::PANORAMA.name
    }

    // ------------------------------------------------------- configuration ---

    /// The running configuration as an export would contain it.
    pub fn running(&self) -> String {
        self.inner.lock().running.to_xml()
    }

    /// Whether something was changed but not committed.
    pub fn pending(&self) -> bool {
        let inner = self.inner.lock();
        inner.candidate != inner.running
    }

    /// Who changed what since the last commit: administrator, action, place.
    pub fn journal(&self) -> Vec<[String; 3]> {
        self.inner.lock().journal.clone()
    }

    /// Only what this firewall was configured with itself.
    pub fn own(&self) -> String {
        if self.device.stack.is_some() { config::local(self.device).to_xml() } else { self.running() }
    }

    pub fn pushed(&self) -> Option<String> {
        self.inner.lock().pushed.as_ref().map(Node::to_xml)
    }

    pub fn derived(&self, world: &World) -> Result<Arc<Derived>, Fault> {
        let mut inner = self.inner.lock();
        if let Some(d) = &inner.derived {
            return Ok(d.clone());
        }
        let mut full = inner.running.clone();
        full.children.extend(inner.pushed.clone());
        let estate = Estate::from_xml(full.to_xml().as_bytes()).map_err(|e| Fault::new(13, e.to_string()))?;
        let now = jiff::Timestamp::now().strftime("%Y/%m/%d@%H:%M").to_string();
        let context = Context { now: Some(now), ..Context::default() };
        let name = self.device.name;
        let crossings =
            if self.device.active { crossings(&estate, name, &world.flows, &context) } else { Vec::new() };
        let made = Arc::new(Derived { estate, crossings });
        inner.derived = Some(made.clone());
        Ok(made)
    }

    /// `type=config`: reads and edits by XPath.
    pub fn configure(&self, user: &str, action: &str, get: impl Fn(&str) -> Option<String>) -> Answer {
        let xpath = get("xpath").ok_or_else(|| Fault::new(17, "xpath is missing"))?;
        let path = inside(&xpath)?;
        if path.starts_with(&steps("predefined/application")) {
            return Ok(applications());
        }
        let mut inner = self.inner.lock();
        if matches!(action, "get" | "show") {
            let tree = if action == "get" { &inner.candidate } else { &inner.running };
            return Ok(tree.find(&path).map(Node::to_xml).unwrap_or_default());
        }
        let element = || -> Result<Node, Fault> {
            let text = get("element").ok_or_else(|| Fault::new(17, "element is missing"))?;
            let wrapped = format!("<x>{text}</x>");
            let doc = Doc::parse(wrapped.as_bytes()).map_err(|e| Fault::new(17, format!("element: {e}")))?;
            Ok(Node::from_doc(doc.root()))
        };
        let mut candidate = inner.candidate.clone();
        change(&mut candidate, action, &path, element, &get)?;
        inner.hold_together(&candidate, action)?;
        inner.candidate = candidate;
        inner.journal.push([user.to_owned(), action.to_uppercase(), xpath]);
        Ok(String::new())
    }

    /// `action=multi-config`: several changes, all of them or none.
    pub fn configure_all(&self, user: &str, element: &str) -> Answer {
        let doc = Doc::parse(element.as_bytes()).map_err(|e| Fault::new(17, format!("element: {e}")))?;
        let mut inner = self.inner.lock();
        let mut candidate = inner.candidate.clone();
        let mut journal = Vec::new();
        let mut answers = String::new();
        for step in doc.root().children() {
            let get = |name: &str| step.attr(name).map(str::to_owned);
            let xpath = get("xpath").unwrap_or_default();
            let done = inside(&xpath)
                .and_then(|p| change(&mut candidate, step.tag(), &p, || Ok(Node::from_doc(step)), &get))
                .and_then(|()| inner.hold_together(&candidate, step.tag()));
            let id = step.attr("id").map(|i| format!(" id=\"{}\"", escape(i))).unwrap_or_default();
            if let Err(e) = done {
                let _ = write!(
                    answers,
                    "<response status=\"error\" code=\"{}\"{id}><msg><line>{}</line></msg></response>",
                    e.code,
                    escape(&e.message)
                );
                return Ok(format!("<response status=\"error\" code=\"{}\">{answers}</response>", e.code));
            }
            let _ = write!(
                answers,
                "<response status=\"success\" code=\"20\"{id}><msg>command succeeded</msg></response>"
            );
            journal.push([user.to_owned(), step.tag().to_uppercase(), xpath]);
        }
        inner.candidate = candidate;
        inner.journal.append(&mut journal);
        Ok(format!("<response status=\"success\" code=\"20\">{answers}</response>"))
    }

    // ---------------------------------------------------------------- jobs ---

    fn start(
        inner: &mut Inner,
        kind: &'static str,
        user: &str,
        seconds: f64,
        note: String,
        shares: Vec<(&'static Device, bool)>,
        effect: Effect,
        now: f64,
    ) -> u64 {
        inner.next += 1;
        let job = Job {
            id: inner.next,
            kind,
            user: user.to_owned(),
            started: now,
            seconds,
            note,
            shares,
            effect: Some(effect),
        };
        inner.jobs.push(job);
        inner.next
    }

    /// Starts a commit; `None` when nothing has changed.
    pub fn commit(&self, user: &str, note: &str, now: f64) -> Option<u64> {
        let mut inner = self.inner.lock();
        if inner.candidate == inner.running {
            return None;
        }
        let snapshot = Effect::Commit(inner.candidate.clone(), inner.journal.len());
        Some(Self::start(&mut inner, "Commit", user, 2.5, note.to_owned(), Vec::new(), snapshot, now))
    }

    /// Throws away what has not been committed.
    pub fn revert(&self) {
        let mut inner = self.inner.lock();
        inner.candidate = inner.running.clone();
        inner.journal.clear();
    }

    /// Sends policy from Panorama to the firewalls of some device groups.
    pub fn push(&self, world: &World, user: &str, groups: &[String], now: f64) -> u64 {
        let below = |d: &Device| {
            let lineage = d.group.map(world::lineage).unwrap_or_default();
            lineage.iter().any(|g| groups.iter().any(|x| x == g))
        };
        let to = world.machines.iter().map(|m| m.device).filter(|d| below(d));
        let shares: Vec<_> = to.map(|d| (d, !world.cut_off(d.name))).collect();
        let reached = shares.iter().filter(|s| s.1).map(|s| s.0.name).collect();
        let mut inner = self.inner.lock();
        Self::start(&mut inner, "CommitAll", user, 3.0, groups.join(", "), shares, Effect::Push(reached), now)
    }

    /// Lets finished jobs take effect. Called before anything is answered.
    pub fn settle(&self, world: &World, now: f64) {
        let mut push = Vec::new();
        {
            let mut inner = self.inner.lock();
            let done = |j: &&mut Job| j.effect.is_some() && now >= j.started + j.seconds;
            let effects: Vec<Effect> =
                inner.jobs.iter_mut().filter(done).filter_map(|j| j.effect.take()).collect();
            for e in effects {
                match e {
                    Effect::Commit(config, changes) => {
                        let new = &rules(Some(&config)) - &rules(Some(&inner.running));
                        inner.written.extend(new.into_iter().map(|r| (r, now)));
                        inner.running = config;
                        let done = changes.min(inner.journal.len());
                        inner.journal.drain(..done);
                        inner.derived = None;
                    }
                    Effect::Push(to) => push.push((to, inner.running.clone())),
                }
            }
        }
        for (to, panorama) in push {
            for m in world.machines.iter().filter(|m| to.contains(&m.device.name)) {
                let mut inner = m.inner.lock();
                let pushed = config::pushed(m.device, &panorama);
                let new = &rules(pushed.as_ref()) - &rules(inner.pushed.as_ref());
                inner.written.extend(new.into_iter().map(|r| (r, now)));
                inner.pushed = pushed;
                inner.derived = None;
            }
        }
    }

    /// When a rule came, if it was not there from the start.
    pub fn written(&self, base: &str, rule: &str) -> Option<f64> {
        self.inner.lock().written.get(&(base.to_owned(), rule.to_owned())).copied()
    }

    pub fn jobs(&self, only: Option<u64>, now: f64) -> String {
        let inner = self.inner.lock();
        let mut out = String::new();
        // What ran before anybody was looking.
        let past = [
            (
                inner.next.saturating_sub(300) % 300 + 60,
                "Downld",
                "Auto update agent",
                7.2,
                "Content downloaded",
            ),
            (
                inner.next.saturating_sub(300) % 300 + 61,
                "Content",
                "Auto update agent",
                7.1,
                "Content installed",
            ),
        ];
        let line = |s: &str| format!("<line>{}</line>", escape(s));
        for j in inner.jobs.iter().rev().filter(|j| only.is_none_or(|id| id == j.id)) {
            let share = ((now - j.started) / j.seconds).clamp(0.0, 1.0);
            let done = share >= 1.0;
            let (status, result) = if done { ("FIN", "OK") } else { ("ACT", "PEND") };
            let progress = if done {
                clock(j.started + j.seconds, "%H:%M:%S")
            } else {
                ((share * 100.0) as u32).to_string()
            };
            let text = if done { "Configuration committed successfully" } else { "" };
            // Panorama says OK of the job as a whole even if a firewall never got it.
            let share = |(d, reached): &(&Device, bool)| {
                let (result, status) = match (done, *reached) {
                    (false, _) => ("PEND", ""),
                    (true, true) => ("OK", "commit succeeded"),
                    (true, false) => ("FAIL", "Device is not connected"),
                };
                format!(
                    "<entry><serial-no>{}</serial-no><devicename>{}</devicename><result>{result}</result><status>{status}</status><details/></entry>",
                    d.serial, d.name
                )
            };
            let shares: String = j.shares.iter().map(share).collect();
            let devices = if shares.is_empty() { shares } else { format!("<devices>{shares}</devices>") };
            let _ = write!(
                out,
                "<job><tenq>{}</tenq><tdeq>{}</tdeq><id>{}</id><user>{}</user><type>{}</type><status>{status}</status><queued>NO</queued><stoppable>no</stoppable><result>{result}</result><tfin>{}</tfin><description>{}</description><positionInQ>0</positionInQ><progress>{progress}</progress><details>{}</details><warnings/>{devices}</job>",
                clock(j.started, "%Y/%m/%d %H:%M:%S"),
                clock(j.started, "%H:%M:%S"),
                j.id,
                escape(&j.user),
                j.kind,
                if done { clock(j.started + j.seconds, "%Y/%m/%d %H:%M:%S") } else { "Still Active".into() },
                escape(&j.note),
                line(text),
            );
        }
        for (id, kind, user, hours, text) in past {
            if only.is_some_and(|o| o != id) {
                continue;
            }
            let t = now - hours * 3600.0;
            let _ = write!(
                out,
                "<job><tenq>{0}</tenq><id>{id}</id><user>{user}</user><type>{kind}</type><status>FIN</status><result>OK</result><tfin>{0}</tfin><progress>{1}</progress><details>{2}</details><warnings/></job>",
                clock(t, "%Y/%m/%d %H:%M:%S"),
                clock(t, "%H:%M:%S"),
                line(text),
            );
        }
        out
    }

    // ---------------------------------------------------------------- logs ---

    pub fn start_query(
        &self,
        kind: &str,
        filter: &str,
        limit: usize,
        skip: usize,
        oldest_first: bool,
        now: f64,
    ) -> Result<u64, Fault> {
        let filter = Filter::parse(filter).map_err(|e| Fault::new(17, format!("Invalid query: {e}")))?;
        let mut inner = self.inner.lock();
        inner.next += 1;
        let id = inner.next;
        let query =
            Query { kind: kind.to_owned(), filter, limit: limit.clamp(1, 5000), skip, oldest_first, at: now };
        inner.queries.insert(id, query);
        Ok(id)
    }

    pub fn finish_query(&self, id: u64) {
        self.inner.lock().queries.remove(&id);
    }

    /// The records of a query, or `None` while it is still running.
    pub fn query(&self, world: &World, id: u64, now: f64) -> Result<Option<Vec<Record>>, Fault> {
        let known = self.inner.lock().queries.get(&id).cloned();
        let q = known.ok_or_else(|| Fault::new(17, format!("job {id} not found")))?;
        if now < q.at + 0.12 {
            return Ok(None);
        }
        let own = matches!(q.kind.as_str(), "system" | "config");
        if self.device.serial != world::PANORAMA.serial || own {
            return self.records(world, &q, q.limit, q.skip).map(Some);
        }
        // Its firewalls forward their logs, so Panorama has those of all of them.
        let mut all = Vec::new();
        let managed = world.machines.iter().filter(|m| m.device.group.is_some());
        for m in managed.filter(|m| q.filter.may_come_from(m.device.serial, m.device.name)) {
            all.extend(m.records(world, &q, q.limit + q.skip, 0)?);
        }
        let time = |r: &Record| r.first().map(|(_, t)| t.clone());
        if q.oldest_first {
            all.sort_by_key(time);
        } else {
            all.sort_by_key(|r| std::cmp::Reverse(time(r)));
        }
        Ok(Some(all.into_iter().skip(q.skip).take(q.limit).collect()))
    }

    fn records(&self, world: &World, q: &Query, limit: usize, skip: usize) -> Result<Vec<Record>, Fault> {
        let derived = self.derived(world)?;
        let troubles = world.troubles.read();
        let source = Source {
            device: self.device,
            flows: &world.flows,
            crossings: &derived.crossings,
            troubles: &troubles,
        };
        Ok(source.query(&q.kind, &q.filter, limit, skip, q.oldest_first, q.at))
    }

    // --------------------------------------------------------------- files ---

    /// The packet captures on its disk.
    pub fn captures(&self, world: &World, now: f64) -> Result<Vec<(&'static str, Vec<u8>)>, Fault> {
        let derived = self.derived(world)?;
        Ok(crate::captures::captures(self.device.name, &world.flows, &derived.crossings, now))
    }

    /// Begins to make a support file.
    pub fn start_export(&self, now: f64) -> u64 {
        let mut inner = self.inner.lock();
        inner.next += 1;
        let id = inner.next;
        inner.exports.insert(id, now);
        id
    }

    /// Percent done of a support file.
    pub fn export(&self, id: u64, now: f64) -> Result<u8, Fault> {
        let since = self.inner.lock().exports.get(&id).copied();
        let since = since.ok_or_else(|| Fault::new(7, format!("job {id} not found")))?;
        Ok(((now - since) / 3.0 * 100.0).clamp(0.0, 100.0) as u8)
    }

    pub fn finish_export(&self, id: u64) {
        self.inner.lock().exports.remove(&id);
    }

    // -------------------------------------------------------------- totals ---

    /// Adds what has accumulated at these rates since the last call.
    pub fn total(&self, name: &str, now: f64, rates: &[f64]) -> Vec<f64> {
        let mut inner = self.inner.lock();
        let entry = inner.totals.entry(name.to_owned()).or_insert_with(|| {
            // Before the first look, assume the usual pace since the last start.
            (now, rates.iter().map(|r| (r * (now - self.booted) * 0.4).floor()).collect())
        });
        let passed = (now - entry.0).max(0.0);
        for (sum, r) in entry.1.iter_mut().zip(rates) {
            *sum += (r * passed).floor();
        }
        entry.0 = now;
        entry.1.clone()
    }
}

fn clock(t: f64, format: &str) -> String {
    jiff::Timestamp::from_second(t as i64).map(|t| t.strftime(format).to_string()).unwrap_or_default()
}

/// Where a name is written that nothing stands behind, and the name.
type Loose = (String, String);

/// Names in rules and objects that nothing defines.
fn loose_ends(config: &Node, pushed: Option<&Node>) -> BTreeSet<Loose> {
    let mut full = config.clone();
    full.children.extend(pushed.cloned());
    let Ok(e) = Estate::from_xml(full.to_xml().as_bytes()) else { return BTreeSet::new() };
    let mut out = BTreeSet::new();
    for u in XrefIndex::build(&e).unresolved() {
        let by = match &u.by {
            Referrer::Rule { policy: PolicyKind::Security, rule } => {
                e.security_rule(*rule).map(|r| r.meta.name.to_string()).unwrap_or_default()
            }
            Referrer::Rule { policy, rule } => format!("{policy:?} rule {}", rule.index + 1),
            Referrer::Object(o) => o.name.to_string(),
            Referrer::Config(_) => "configuration".to_owned(),
        };
        out.insert((format!("{by} -> {}", u.field), u.name.to_string()));
    }
    for scope in &e.scopes {
        let missing = |t: &&vertex_estate::Name| e.find(scope.id, |o| &o.tags, t).is_none();
        for o in e.objects(scope.id) {
            let tags = o.tags.iter().filter(missing);
            out.extend(tags.map(|t| (format!("{} -> tag", o.key.name), t.to_string())));
        }
    }
    for (at, r) in e.security_rules() {
        let missing = |t: &&vertex_estate::Name| e.find(at.scope, |o| &o.tags, t).is_none();
        out.extend(
            r.meta.tags.iter().filter(missing).map(|t| (format!("{} -> tag", r.meta.name), t.to_string())),
        );
    }
    out
}

impl Inner {
    /// Refuses a change that uses a name nothing stands behind, or that takes
    /// away what is still in use.
    fn hold_together(&mut self, changed: &Node, action: &str) -> Result<(), Fault> {
        if action == "move" {
            return Ok(());
        }
        let pushed = self.pushed.as_ref();
        let before = self.loose.get_or_insert_with(|| loose_ends(&self.candidate, pushed));
        let now = loose_ends(changed, pushed);
        let Some((place, name)) = now.difference(before).next() else { return Ok(()) };
        Err(if action == "delete" {
            Fault::new(10, format!("{name} cannot be deleted because of references from: {place}"))
        } else {
            Fault::new(12, format!("{place} '{name}' is not a valid reference"))
        })
    }
}

/// The steps of a path below `/config`.
fn inside(xpath: &str) -> Result<Vec<Step>, Fault> {
    let mut path = steps(xpath);
    if path.first() != steps("config").first() {
        return Err(Fault::new(17, "Invalid xpath"));
    }
    path.remove(0);
    Ok(path)
}

/// One change to a candidate configuration.
fn change(
    candidate: &mut Node,
    action: &str,
    path: &[Step],
    element: impl Fn() -> Result<Node, Fault>,
    get: &impl Fn(&str) -> Option<String>,
) -> Result<(), Fault> {
    let missing = || Fault::new(7, "No such node");
    match action {
        "set" => candidate.ensure(path).merge(element()?),
        "edit" => {
            let new = element()?.children.into_iter().next();
            *candidate.ensure(path) = new.ok_or_else(|| Fault::new(12, "nothing to put there"))?;
        }
        "delete" => {
            if !candidate.remove(path) {
                return Err(missing());
            }
        }
        "rename" => {
            let name = get("newname").ok_or_else(|| Fault::new(17, "newname is missing"))?;
            candidate.find_mut(path).ok_or_else(missing)?.attrs = vec![("name".into(), name)];
        }
        "move" => reorder(candidate, path, &get("where").unwrap_or_default(), get("dst").as_deref())?,
        other => return Err(Fault::new(17, format!("{other} is not supported"))),
    }
    Ok(())
}

fn reorder(tree: &mut Node, path: &[Step], place: &str, other: Option<&str>) -> Result<(), Fault> {
    let missing = || Fault::new(7, "No such node");
    let (last, parents) = path.split_last().ok_or_else(missing)?;
    let list = tree.find_mut(parents).ok_or_else(missing)?;
    let wanted = std::slice::from_ref(last);
    let from = (0..list.children.len())
        .find(|i| list.find(wanted).is_some_and(|n| std::ptr::eq(n, &list.children[*i])))
        .ok_or_else(missing)?;
    let node = list.children.remove(from);
    let near = other.and_then(|o| list.children.iter().position(|c| c.name() == Some(o)));
    let to = match (place, near) {
        ("top", _) => 0,
        ("bottom", _) => list.children.len(),
        ("before", Some(i)) => i,
        ("after", Some(i)) => i + 1,
        _ => {
            list.children.insert(from, node);
            return Err(Fault::new(17, "Invalid position"));
        }
    };
    list.children.insert(to, node);
    Ok(())
}

/// Application definitions in the form of a content release.
fn applications() -> String {
    let catalog = vertex_estate::Catalog::builtin();
    let mut out = String::from("<application>");
    for a in catalog.iter() {
        let _ = write!(
            out,
            "<entry name=\"{}\"><category>{}</category><subcategory>{}</subcategory><technology>{}</technology><risk>{}</risk>",
            escape(&a.name),
            escape(&a.category),
            escape(&a.subcategory),
            escape(&a.technology),
            a.risk
        );
        if let Some(c) = &a.container {
            let _ = write!(out, "<application-container>{}</application-container>", escape(c));
        }
        if let Some(p) = &a.ports {
            let (ports, protocols): (Vec<String>, Vec<String>) =
                p.describe(64).into_iter().partition(|t| t.contains('/'));
            out.push_str("<default>");
            if a.name.as_ref() == "ping" {
                out.push_str("<ident-by-icmp-type><type>8</type></ident-by-icmp-type>");
            } else if let Some(number) = protocols.first().and_then(|p| vertex_net::proto_number(p)) {
                let _ = write!(out, "<ident-by-ip-protocol>{number}</ident-by-ip-protocol>");
            } else {
                let members: String =
                    ports.iter().map(|t| format!("<member>{}</member>", escape(t))).collect();
                let _ = write!(out, "<port>{members}</port>");
            }
            out.push_str("</default>");
        }
        let yes = |on: bool| if on { "yes" } else { "no" };
        let _ = write!(
            out,
            "<tunnel-other-application>{}</tunnel-other-application><evasive-behavior>{}</evasive-behavior><able-to-transfer-file>{}</able-to-transfer-file></entry>",
            yes(a.traits.tunnels),
            yes(a.traits.evasive),
            yes(a.traits.transfers_files)
        );
    }
    out.push_str("</application>");
    out
}
