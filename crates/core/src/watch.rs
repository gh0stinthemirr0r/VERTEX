//! Devices that are read all the time, and what is noticed about them.

use crate::app::App;
use crate::events::AppEvent;
use crate::fault::{Fault, FaultKind, Result};
use crate::links::SourceKind;
use crate::models::LISTS;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::Notify;
use tokio_util::sync::CancellationToken;
use ts_rs::TS;
use vertex_diag::{Facts, Observer, Part, signatures};
use vertex_signal::{Alert, Baseline, Chunk, News, Watch};
use vertex_store::now;

const DAY: i64 = 86_400_000;
/// How often it asks for neighbours and tunnels, and for what changes slowly.
const NEIGHBOURS: Duration = Duration::from_secs(60);
const SLOWLY: Duration = Duration::from_secs(300);
/// How much history is kept in memory for judging.
const MEMORY: i64 = 2 * DAY;

/// Settings of the application itself.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    /// Seconds between two readings of a watched device.
    pub every_seconds: u32,
    pub keep_history_days: u32,
    pub keep_snapshots_days: u32,
    /// Read the configuration whenever somebody has committed.
    pub follow_commits: bool,
    /// Lock the vault after this many minutes without use, or never with 0.
    pub lock_after_minutes: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            every_seconds: 15,
            keep_history_days: 30,
            keep_snapshots_days: 180,
            follow_commits: true,
            lock_after_minutes: 0,
        }
    }
}

/// An alert that was raised at some time.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PastAlert {
    pub source: String,
    pub name: String,
    pub alert: Alert,
    /// `None` while it still holds.
    pub cleared: Option<i64>,
}

impl PastAlert {
    pub fn id(&self) -> String {
        let a = &self.alert;
        format!("{}|{}|{}|{}", self.source, a.signature, a.subject.as_deref().unwrap_or(""), a.since)
    }
}

pub struct Watched {
    pub source: String,
    pub since: i64,
    stop: CancellationToken,
    again: Notify,
    pub(crate) state: Mutex<State>,
}

#[derive(Default)]
pub struct State {
    pub watch: Watch,
    /// The latest answer to each question, and what was not answered although
    /// the device is there.
    pub facts: Facts,
    /// When it answered last.
    pub heard: Option<i64>,
    /// Why it cannot even be asked, such as a locked vault.
    pub held: Option<Fault>,
    observer: Observer,
    last_commit: Option<u64>,
}

impl State {
    /// How much is known. Silence is only good news from somebody who answers,
    /// so that everybody has to hear when this changes.
    fn view(&self) -> (bool, Option<Fault>, Vec<String>) {
        (self.heard.is_some(), self.held.clone(), self.facts.missing.keys().cloned().collect())
    }
}

#[derive(Default)]
pub struct Watches(Mutex<HashMap<String, Arc<Watched>>>);

impl Watches {
    pub fn has(&self, source: &str) -> bool {
        self.0.lock().contains_key(source)
    }

    pub fn get(&self, source: &str) -> Option<Arc<Watched>> {
        self.0.lock().get(source).cloned()
    }

    pub fn all(&self) -> Vec<Arc<Watched>> {
        self.0.lock().values().cloned().collect()
    }

    /// Whether a connection, or a firewall behind it, is watched.
    pub fn any_of(&self, connection: &str) -> bool {
        self.0.lock().keys().any(|s| crate::links::split(s).0 == connection)
    }

    pub fn stop(&self, app: &App, source: &str) {
        let Some(w) = self.0.lock().remove(source) else { return };
        w.stop.cancel();
        if let Err(e) = save(app, &w, true).and_then(|()| finish(app, &w)) {
            tracing::warn!(error = %e, source, "history cannot be saved");
        }
    }

    /// Reads everything now, for example because the vault was opened.
    pub fn hurry(&self) {
        self.0.lock().values().for_each(|w| w.hurry());
    }
}

impl Watched {
    /// Reads the device now instead of at the next beat.
    pub fn hurry(&self) {
        self.again.notify_one();
    }
}

fn to_store(c: &Chunk) -> vertex_store::Chunk {
    vertex_store::Chunk { first: c.first, last: c.last, points: c.points, data: c.data.clone() }
}

fn save(app: &App, w: &Watched, unfinished: bool) -> Result<()> {
    if app.links.get(&w.source).is_ok_and(|c| c.lab) {
        return Ok(());
    }
    let (chunks, baselines) = {
        let state = w.state.lock();
        let chunks = if unfinished { state.watch.unfinished() } else { Vec::new() };
        let known = state
            .watch
            .metrics()
            .into_iter()
            .filter_map(|m| Some((m.to_owned(), state.watch.baseline(m)?.clone())));
        (chunks, known.collect::<BTreeMap<String, Baseline>>())
    };
    let chunks: Vec<(String, vertex_store::Chunk)> =
        chunks.iter().map(|(n, c)| (n.clone(), to_store(c))).collect();
    app.store.add_series(&w.source, chunks.iter().map(|(n, c)| (n.as_str(), c)))?;
    app.store.put("baseline", &w.source, &baselines)?;
    Ok(())
}

/// Ends the alerts of a device that nobody watches any more.
fn finish(app: &App, w: &Watched) -> Result<()> {
    let open: Vec<Alert> = w.state.lock().watch.alerts().into_iter().cloned().collect();
    for alert in open {
        note(app, &w.source, &alert, Some(now()))?;
    }
    Ok(())
}

fn note(app: &App, source: &str, alert: &Alert, cleared: Option<i64>) -> Result<()> {
    let name = app.source(source).map_or_else(|_| source.to_owned(), |s| s.name);
    let past = PastAlert { source: source.to_owned(), name, alert: alert.clone(), cleared };
    Ok(app.store.put("alert", &past.id(), &past)?)
}

/// Starts watching a device, with what is remembered about it.
pub fn start(app: &Arc<App>, source: &str) -> Result<()> {
    let found = app.source(source)?;
    if found.kind == SourceKind::File || app.watches.has(source) {
        return Ok(());
    }
    let mut state = State::default();
    let baselines: BTreeMap<String, Baseline> = app.store.get("baseline", source)?.unwrap_or_default();
    let from = now() - MEMORY;
    for metric in app.store.metrics(source)? {
        let old = app.store.series(source, &metric, from, i64::MAX)?;
        let old = old.iter().filter_map(|c| Chunk::from_data(&c.data, c.points)).collect();
        state.watch.restore(&metric, old, baselines.get(&metric).cloned());
    }
    // What was wrong when the application was closed is wrong until somebody
    // has looked again.
    let known: Vec<PastAlert> = app.store.all_of("alert", source)?;
    let open = known.into_iter().filter(|a| a.source == source && a.cleared.is_none());
    let open: Vec<Alert> = open.map(|a| a.alert).collect();
    state.observer.resume(&open);
    state.watch.resume(open);
    let watched = Arc::new(Watched {
        source: source.to_owned(),
        since: now(),
        stop: CancellationToken::new(),
        again: Notify::new(),
        state: Mutex::new(state),
    });
    app.watches.0.lock().insert(source.to_owned(), watched.clone());
    if !found.lab {
        app.store.put("watch", source, &source)?;
    }
    tokio::spawn(follow(app.clone(), watched, found.kind == SourceKind::Panorama));
    app.tell(AppEvent::Sources);
    Ok(())
}

pub fn stop(app: &App, source: &str) -> Result<()> {
    app.watches.stop(app, source);
    app.store.remove("watch", source)?;
    app.tell(AppEvent::Sources);
    Ok(())
}

/// Goes on watching what was watched when the application was closed.
pub(crate) fn resume(app: &Arc<App>) {
    for source in app.store.all::<String>("watch").unwrap_or_default() {
        if let Err(e) = start(app, &source) {
            tracing::info!(error = %e, source, "no longer watched");
            let _ = app.store.remove("watch", &source);
        }
    }
}

async fn follow(app: Arc<App>, w: Arc<Watched>, panorama: bool) {
    let mut asked: [Option<Instant>; 2] = [None, None];
    loop {
        let every = Duration::from_secs(u64::from(app.settings().every_seconds.clamp(5, 600)));
        let begun = Instant::now();
        let due = |last: Option<Instant>, every| last.is_none_or(|t| t.elapsed() >= every);
        let extra = [due(asked[0], NEIGHBOURS), due(asked[1], SLOWLY)];
        if read(&app, &w, panorama, extra).await {
            for (last, _) in asked.iter_mut().zip(extra).filter(|(_, e)| *e) {
                *last = Some(begun);
            }
        }
        let left = every.saturating_sub(begun.elapsed()).max(Duration::from_secs(1));
        tokio::select! {
            () = w.stop.cancelled() => return,
            () = w.again.notified() => {}
            () = tokio::time::sleep(left) => {}
        }
    }
}

/// Reads a device once and judges what it says. Returns whether it could be
/// asked.
async fn read(app: &Arc<App>, w: &Arc<Watched>, panorama: bool, extra: [bool; 2]) -> bool {
    let mut parts: Vec<Part> = if panorama { Part::PANORAMA.to_vec() } else { Observer::VITAL.to_vec() };
    let [neighbours, slow] = extra;
    if neighbours && !panorama {
        parts.extend_from_slice(Observer::NEIGHBOURS);
    }
    if slow && !panorama {
        parts.extend_from_slice(Observer::SLOW);
        parts.extend([Part::Jobs, Part::Licenses, Part::Time, Part::Pending]);
    }
    let client = match app.open_already(&w.source) {
        Ok(c) => c,
        Err(e) => {
            let before = w.state.lock().held.replace(e.clone());
            if before != Some(e) {
                app.tell(AppEvent::Alerts { source: w.source.clone(), news: Vec::new() });
            }
            return false;
        }
    };
    let facts = vertex_diag::capture(&client, &parts).await;
    // Nobody wants to know any more, and nothing may be stored for it.
    if w.stop.is_cancelled() {
        return true;
    }
    // Everything missing means that nobody answered.
    let answered = facts.missing.len() < parts.len();
    let at = now();
    let fault = (!answered).then(|| {
        let why = facts.missing.values().next().cloned().unwrap_or_default();
        Fault::new(FaultKind::Unreachable, why)
    });
    app.note_state(&w.source, fault.as_ref());

    let (done, news, metrics, committed, other) = {
        let mut state = w.state.lock();
        let known = state.view();
        let mut reading =
            if answered { state.observer.read(&facts) } else { vertex_signal::Reading::default() };
        reading.state("reachable", if answered { "yes" } else { "no" });
        state.held = None;
        if answered {
            state.heard = Some(at);
            state.facts.absorb(facts);
        }
        let done = state.watch.read(at, &reading);
        let news = state.watch.evaluate(at, signatures());
        state.watch.forget_before(at - MEMORY);
        let commits =
            state.facts.jobs.iter().flatten().filter(|j| j.done && j.kind.to_lowercase().contains("commit"));
        let newest = commits.max_by_key(|j| j.id).map(|j| (j.id, j.user.clone()));
        let before = state.last_commit;
        let committed = newest.filter(|(id, _)| before.is_some_and(|b| b < *id));
        state.last_commit = state.facts.jobs.as_ref().map(|jobs| {
            jobs.iter()
                .filter(|j| j.done && j.kind.to_lowercase().contains("commit"))
                .map(|j| j.id)
                .max()
                .unwrap_or(0)
        });
        let other = state.view() != known;
        (done, news, reading.metrics.into_iter().collect::<BTreeMap<_, _>>(), committed, other)
    };
    // It may have been removed by now.
    let Ok(link) = app.links.get(&w.source) else { return true };
    if !link.lab && !done.is_empty() {
        let done: Vec<(String, vertex_store::Chunk)> =
            done.iter().map(|(n, c)| (n.clone(), to_store(c))).collect();
        if let Err(e) = app.store.add_series(&w.source, done.iter().map(|(n, c)| (n.as_str(), c))) {
            tracing::error!(error = %e, "history cannot be stored");
        }
    }
    app.tell(AppEvent::Reading { source: w.source.clone(), at, metrics });
    for n in &news {
        let (what, alert, cleared) = match n {
            News::Raised(a) => ("alert.raised", a, None),
            News::Cleared(a) => ("alert.cleared", a, Some(at)),
        };
        tracing::info!(source = w.source, what, title = alert.title);
        if let Err(e) = note(app, &w.source, alert, cleared) {
            tracing::error!(error = %e, "an alert cannot be stored");
        }
    }
    if !news.is_empty() || other {
        app.tell(AppEvent::Alerts { source: w.source.clone(), news });
    }
    if let Some((id, user)) = committed.filter(|_| app.settings().follow_commits) {
        let reason = if user.is_empty() {
            format!("after commit {id}")
        } else {
            format!("after commit {id} by {user}")
        };
        if let Err(e) = read_commit(app, &w.source, &user, &reason).await {
            tracing::warn!(error = %e, "the configuration after a commit cannot be read");
        }
    }
    true
}

/// Reads the configuration somebody has just committed and tells when it breaks
/// a guardrail.
async fn read_commit(app: &Arc<App>, source: &str, user: &str, reason: &str) -> Result<()> {
    let before = app.store.snapshots(Some(source))?.first().map(|s| s.id);
    let (snapshot, new) = app.fetch(source, reason).await?;
    let Some(before) = before.filter(|_| new) else { return Ok(()) };
    let worse = crate::rpc::guards::after_change(app, source, before, snapshot.id).await?;
    if worse.is_empty() {
        return Ok(());
    }
    let name = app.source(source).map_or_else(|_| source.to_owned(), |s| s.name);
    for g in &worse {
        let detail = format!("{} in {}, {reason}", g.guard.name, g.place);
        app.record("guard.broken", &app.label_of(source), &detail, "broken");
    }
    let broken = worse.into_iter().map(|g| (g.guard.name, g.place)).collect();
    app.tell(AppEvent::Guards { source: source.to_owned(), name, by: user.to_owned(), broken });
    Ok(())
}

/// Saves what is held in memory, and clears what is too old.
pub(crate) fn tidy(app: &Arc<App>) {
    let app = Arc::downgrade(app);
    tokio::spawn(async move {
        // Who has just started the program has better things for it to do.
        let first = tokio::time::Instant::now() + Duration::from_secs(60);
        let mut minutes = tokio::time::interval_at(first, Duration::from_secs(600));
        let mut round = 0u32;
        loop {
            minutes.tick().await;
            let Some(app) = app.upgrade() else { return };
            round += 1;
            let clear = round % 36 == 1;
            let done = tokio::task::spawn_blocking(move || {
                for w in app.watches.all() {
                    save(&app, &w, true)?;
                }
                if clear {
                    let s = app.settings();
                    let oldest = now() - i64::from(s.keep_history_days.max(1)) * DAY;
                    app.store.clear_series(oldest)?;
                    for a in app.store.all::<PastAlert>("alert")?.iter().filter(|a| a.alert.since < oldest) {
                        app.store.remove("alert", &a.id())?;
                    }
                    app.store.clear_snapshots(now() - i64::from(s.keep_snapshots_days.max(1)) * DAY, 5)?;
                    app.store.drop_notes_without_snapshot(LISTS)?;
                    app.store.shrink()?;
                }
                Result::<()>::Ok(())
            });
            if let Ok(Err(e)) = done.await {
                tracing::error!(error = %e, "tidying up failed");
            }
        }
    });
}

impl App {
    pub fn settings(&self) -> Settings {
        self.store.get("settings", "app").ok().flatten().unwrap_or_default()
    }

    /// Saves what is still in memory, and removes the lab. Called when the
    /// application ends.
    pub fn close(&self) {
        self.store.hurry();
        for w in self.watches.all() {
            w.stop.cancel();
            if let Err(e) = save(self, &w, true) {
                tracing::warn!(error = %e, "history cannot be saved");
            }
        }
        // Not one where something is still being changed. That goes at the start.
        for c in self.links.all().iter().filter(|c| c.lab) {
            if let Err(e) = self.disconnect(&c.id) {
                tracing::warn!(error = %e, "a simulated device cannot be removed");
            }
        }
        if let Err(e) = self.clear_lab() {
            tracing::warn!(error = %e, "what the lab has left cannot be removed");
        }
        if let Err(e) = self.store.settle() {
            tracing::warn!(error = %e, "the database was not closed properly");
        }
    }
}
