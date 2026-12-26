//! Everything known about one device over time, and what follows from it.

use crate::baseline::Baseline;
use crate::series::{Chunk, Series};
use crate::signature::{Condition, Severity, Signature};
use crate::stats::{correlation, median};
use crate::trend::{Outlook, Shift, outlook, shift};
use crate::{DAY, HOUR, MINUTE};
use rustc_hash::{FxHashMap, FxHashSet};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, VecDeque};
use ts_rs::TS;
use vertex_net::grouped;

/// State changes remembered per state.
const REMEMBERED: usize = 200;

/// How long a value counts as the present one. What is asked every fifth
/// minute has to last until the next answer, for which a busy device takes its
/// time.
const FRESH: i64 = 7 * MINUTE;

/// How long something has to be quiet before it is over. Until then it may
/// only be a pause.
const QUIET: i64 = 2 * MINUTE;

#[derive(Debug, Clone, Default)]
struct Track {
    series: Series,
    baseline: Baseline,
}

/// What is measured and observed at one moment.
#[derive(Debug, Clone, Default)]
pub struct Reading {
    pub metrics: Vec<(String, f64)>,
    pub states: Vec<(String, String)>,
    /// How the names of those states begin that were told without exception.
    /// What is not among them any more was taken away.
    pub complete: Vec<&'static str>,
}

impl Reading {
    pub fn metric(&mut self, name: impl Into<String>, value: f64) {
        self.metrics.push((name.into(), value));
    }

    pub fn state(&mut self, name: impl Into<String>, value: impl Into<String>) {
        self.states.push((name.into(), value.into()));
    }
}

/// Why an alert was raised.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Evidence {
    /// The metric or state that was looked at.
    pub subject: String,
    /// What was seen of it, to stand behind its name and a colon.
    pub text: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Alert {
    pub signature: String,
    pub title: String,
    pub severity: Severity,
    /// The interface, peer or tunnel concerned, if it is about one.
    pub subject: Option<String>,
    #[ts(type = "number")]
    pub since: i64,
    #[ts(type = "number")]
    pub last_seen: i64,
    pub evidence: Vec<Evidence>,
    pub meaning: String,
    pub advice: Vec<String>,
    pub commands: Vec<String>,
    pub runbook: Option<String>,
}

/// A change in what is wrong.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", tag = "kind", content = "alert")]
pub enum News {
    Raised(Alert),
    Cleared(Alert),
}

/// A metric with a ceiling, and when it gets there.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Limit {
    pub metric: String,
    pub outlook: Outlook,
}

#[derive(Debug, Clone)]
struct Standing {
    alert: Alert,
    raised: bool,
    /// Since when nothing is seen of it, although somebody has looked.
    quiet_since: Option<i64>,
}

/// Whether something holds, as far as anybody can tell.
enum Known<T> {
    Yes(T),
    No,
    /// Nothing was heard about it lately. It may hold or not.
    Unknown,
}

#[derive(Debug, Default)]
pub struct Watch {
    tracks: FxHashMap<String, Track>,
    states: FxHashMap<String, VecDeque<(i64, String)>>,
    /// Beginnings of names under which every state is known.
    complete: BTreeSet<&'static str>,
    standing: FxHashMap<(String, Option<String>), Standing>,
}

/// Metrics given in percent, which cannot go beyond a hundred.
const PERCENT: &[&str] =
    &["cpu.data", "cpu.management", "memory", "swap", "buffers", "descriptors", "sessions.percent"];

/// Those of them that rise and fall with what is going on.
const LOAD: &[&str] = &["cpu.data", "cpu.management", "buffers", "descriptors", "sessions.percent"];

fn percent(metric: &str) -> bool {
    PERCENT.contains(&metric) || metric.starts_with("disk:")
}

/// Whether it was about the same a day ago, within `near`, and did not get far
/// towards the limit in the hours that followed.
fn as_yesterday(series: &Series, at: i64, o: &Outlook, near: f64) -> bool {
    let then = at - DAY;
    let Some(level) = median(&mut series.values(then - HOUR / 2, then + HOUR / 2)) else { return false };
    let highest = series.values(then, o.at - DAY).into_iter().fold(level, f64::max);
    (o.now - level).abs() <= near && highest - level < 0.5 * (o.limit - level)
}

/// What a metric counts, for the middle of a sentence.
fn spoken(metric: &str) -> &str {
    match metric {
        "sessions.new" => "new connections a second",
        "sessions" => "connections",
        "packets" => "packets a second",
        "traffic" => "bits a second",
        other => other,
    }
}

fn number(v: f64) -> String {
    match v.abs() {
        a if a >= 1000.0 => format!("{}{}", if v < 0.0 { "-" } else { "" }, grouped(a.round() as u64)),
        a if a >= 100.0 => format!("{v:.0}"),
        a if a >= 1.0 => format!("{v:.1}").trim_end_matches(".0").to_owned(),
        a if a > 0.0 => format!("{v:.2}"),
        _ => "0".to_owned(),
    }
}

/// A value of a metric with its unit.
fn told(metric: &str, v: f64) -> String {
    match metric.split(':').next().unwrap_or(metric) {
        "traffic" | "interface.in" | "interface.out" => match v.abs() {
            a if a >= 1e9 => format!("{} Gbit/s", number(v / 1e9)),
            a if a >= 1e6 => format!("{} Mbit/s", number(v / 1e6)),
            _ => format!("{} kbit/s", number(v / 1e3)),
        },
        "drops" | "interface.errors" | "interface.drops" => format!("{}/s", number(v)),
        kind if percent(metric) || kind.starts_with("cpu.") || kind == "logdisk" => {
            format!("{}%", number(v))
        }
        _ => number(v),
    }
}

impl Watch {
    /// Takes in one reading and returns the pieces of history it completed.
    pub fn read(&mut self, at: i64, reading: &Reading) -> Vec<(String, Chunk)> {
        let mut done = Vec::new();
        for (name, value) in &reading.metrics {
            let track = self.tracks.entry(name.clone()).or_default();
            if let Some((before, _)) = track.series.last() {
                let hour = before.div_euclid(HOUR);
                if at.div_euclid(HOUR) > hour {
                    track.baseline.learn(&track.series.range(hour * HOUR, before));
                }
            }
            if let Some(c) = track.series.push(at, *value) {
                done.push((name.clone(), c.clone()));
            }
        }
        for (name, value) in &reading.states {
            let history = self.states.entry(name.clone()).or_default();
            if history.back().is_none_or(|(_, v)| v != value) {
                history.push_back((at, value.clone()));
                if history.len() > REMEMBERED {
                    history.pop_front();
                }
            }
        }
        if !reading.complete.is_empty() {
            let told: FxHashSet<&str> = reading.states.iter().map(|(n, _)| n.as_str()).collect();
            let gone =
                |n: &str| !told.contains(n) && reading.complete.iter().any(|begins| n.starts_with(begins));
            self.states.retain(|n, _| !gone(n));
            self.complete.extend(&reading.complete);
        }
        done
    }

    pub fn metrics(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.tracks.keys().map(String::as_str).collect();
        names.sort_unstable();
        names
    }

    pub fn series(&self, metric: &str) -> Option<&Series> {
        self.tracks.get(metric).map(|t| &t.series)
    }

    pub fn baseline(&self, metric: &str) -> Option<&Baseline> {
        self.tracks.get(metric).map(|t| &t.baseline)
    }

    /// How far a metric is from what is usual at this hour, in standard
    /// deviations. Unknown until the same hour was watched in an earlier week.
    pub fn deviation(&self, metric: &str, at: i64, value: f64) -> Option<f64> {
        // Two percent of load instead of one is not worth a word.
        self.baseline(metric)?.deviation(at, value, if percent(metric) { 1.0 } else { 0.0 })
    }

    /// Fills in what was stored in an earlier session.
    pub fn restore(&mut self, metric: &str, older: Vec<Chunk>, baseline: Option<Baseline>) {
        let track = self.tracks.entry(metric.to_owned()).or_default();
        track.series.prepend(older);
        if let Some(b) = baseline {
            track.baseline = b;
        }
    }

    pub fn unfinished(&self) -> Vec<(String, Chunk)> {
        self.tracks.iter().filter_map(|(n, t)| Some((n.clone(), t.series.unfinished()?))).collect()
    }

    /// The current value of each state and since when it has it.
    pub fn states(&self) -> impl Iterator<Item = (&str, i64, &str)> {
        self.states.iter().filter_map(|(n, h)| h.back().map(|(t, v)| (n.as_str(), *t, v.as_str())))
    }

    /// The changes of one state, oldest first.
    pub fn state_history(&self, name: &str) -> impl Iterator<Item = (i64, &str)> {
        self.states.get(name).into_iter().flatten().map(|(t, v)| (*t, v.as_str()))
    }

    pub fn forget_before(&mut self, at: i64) {
        self.tracks.values_mut().for_each(|t| t.series.forget_before(at));
        self.tracks.retain(|_, t| !t.series.is_empty());
    }

    // -------------------------------------------------------------- alerts ---

    pub fn alerts(&self) -> Vec<&Alert> {
        let mut out: Vec<&Alert> = self.standing.values().filter(|s| s.raised).map(|s| &s.alert).collect();
        out.sort_by(|a, b| {
            b.severity.cmp(&a.severity).then(a.since.cmp(&b.since)).then(a.signature.cmp(&b.signature))
        });
        out
    }

    /// Goes on with alerts that were not over when watching was interrupted.
    pub fn resume(&mut self, alerts: impl IntoIterator<Item = Alert>) {
        for alert in alerts {
            let key = (alert.signature.clone(), alert.subject.clone());
            self.standing.insert(key, Standing { alert, raised: true, quiet_since: None });
        }
    }

    /// Compares the present with every signature.
    pub fn evaluate(&mut self, at: i64, signatures: &[Signature]) -> Vec<News> {
        let mut news = Vec::new();
        let mut seen = BTreeSet::new();
        for s in signatures {
            for subject in self.subjects(s) {
                let Known::Yes(evidence) = self.matches(at, s, subject.as_deref()) else { continue };
                let key = (s.id.clone(), subject.clone());
                let standing = self.standing.entry(key.clone()).or_insert_with(|| Standing {
                    raised: false,
                    quiet_since: None,
                    alert: Alert {
                        signature: s.id.clone(),
                        title: s.title.clone(),
                        severity: s.severity,
                        subject,
                        since: at,
                        last_seen: at,
                        evidence: Vec::new(),
                        meaning: s.meaning.clone(),
                        advice: s.advice.clone(),
                        commands: s.commands.clone(),
                        runbook: s.runbook.clone(),
                    },
                });
                standing.alert.last_seen = at;
                standing.alert.evidence = evidence;
                standing.quiet_since = Some(at);
                if !standing.raised && at - standing.alert.since >= i64::from(s.hold_seconds) * 1000 {
                    standing.raised = true;
                    news.push(News::Raised(standing.alert.clone()));
                }
                seen.insert(key);
            }
        }
        let mut unseen: Vec<_> = self.standing.keys().filter(|k| !seen.contains(k)).cloned().collect();
        unseen.sort_unstable();
        for key in unseen {
            let of = signatures.iter().find(|s| s.id == key.0);
            let now = of.map_or(Known::No, |s| self.matches(at, s, key.1.as_deref()));
            let Some(s) = self.standing.get_mut(&key) else { continue };
            // A device that does not answer has not recovered.
            s.quiet_since = match now {
                Known::Unknown => None,
                _ => s.quiet_since.or(Some(at)),
            };
            if s.raised && s.quiet_since.is_none_or(|since| at - since < QUIET) {
                continue;
            }
            if let Some(over) = self.standing.remove(&key).filter(|s| s.raised) {
                news.push(News::Cleared(over.alert));
            }
        }
        news
    }

    /// What `*` stands for in a signature: every name all its conditions know.
    fn subjects(&self, s: &Signature) -> Vec<Option<String>> {
        let mut found: Option<BTreeSet<&str>> = None;
        for prefix in s.when.iter().filter_map(|c| c.subject().strip_suffix('*')) {
            let names = self.tracks.keys().chain(self.states.keys());
            let these: BTreeSet<&str> = names.filter_map(|n| n.strip_prefix(prefix)).collect();
            found = Some(match found {
                Some(f) => f.intersection(&these).copied().collect(),
                None => these,
            });
        }
        match found {
            Some(f) => f.into_iter().map(|n| Some(n.to_owned())).collect(),
            None => vec![None],
        }
    }

    fn matches(&self, at: i64, s: &Signature, subject: Option<&str>) -> Known<Vec<Evidence>> {
        let mut all = Vec::with_capacity(s.when.len());
        for c in &s.when {
            match self.holds(at, c, subject) {
                Known::Yes(e) => all.push(e),
                Known::No => return Known::No,
                Known::Unknown => {}
            }
        }
        if all.len() == s.when.len() { Known::Yes(all) } else { Known::Unknown }
    }

    fn holds(&self, at: i64, c: &Condition, subject: Option<&str>) -> Known<Evidence> {
        let named = |n: &str| match (n.strip_suffix('*'), subject) {
            (Some(prefix), Some(s)) => format!("{prefix}{s}"),
            _ => n.to_owned(),
        };
        let name = named(c.subject());
        match self.seen(at, c, &name, &named) {
            Some(Some(text)) => Known::Yes(Evidence { subject: name, text }),
            Some(None) => Known::No,
            None => Known::Unknown,
        }
    }

    /// What is seen of a condition, or `Some(None)` if it does not hold, and
    /// `None` if nobody can tell.
    fn seen(
        &self,
        at: i64,
        c: &Condition,
        name: &str,
        named: &dyn Fn(&str) -> String,
    ) -> Option<Option<String>> {
        // A value from long ago says nothing about now.
        let latest = |name: &str| {
            let (t, v) = self.tracks.get(name)?.series.last()?;
            (at - t < FRESH).then_some(f64::from(v))
        };
        let current = || latest(name);
        // What is not in a complete list does not exist.
        let absent = || self.complete.iter().any(|begins| name.starts_with(begins)).then_some(None);
        let since = |minutes: u32| at - i64::from(minutes) * MINUTE;
        let covered =
            |series: &Series, minutes: u32| series.first().is_some_and(|f| f <= since(minutes) + MINUTE);
        Some(match c {
            Condition::Above { value, .. } => {
                let v = current()?;
                (v > *value).then(|| format!("{}, above {}", told(name, v), told(name, *value)))
            }
            Condition::Below { value, .. } => {
                let v = current()?;
                (v < *value).then(|| format!("{}, below {}", told(name, v), told(name, *value)))
            }
            Condition::Rising { per_hour, minutes, .. } => {
                current()?;
                let series = self.series(name).filter(|s| covered(s, *minutes))?;
                let found = outlook(series, since(*minutes), at, f64::INFINITY);
                found.filter(|o| o.per_hour >= *per_hour).map(|o| {
                    let pace = if percent(name) {
                        format!("{} percentage points", number(o.per_hour))
                    } else {
                        told(name, o.per_hour)
                    };
                    let time = span(i64::from(*minutes) * MINUTE);
                    format!("up to {} in {time}, by {pace} an hour", told(name, o.now))
                })
            }
            Condition::Steady { percent, minutes, .. } => {
                current()?;
                let series = self.series(name).filter(|s| covered(s, *minutes))?;
                let mut v: Vec<f64> =
                    series.buckets(since(*minutes), at, 60).iter().map(|b| f64::from(b.mean)).collect();
                let middle = median(&mut v)?;
                let room = middle.abs() * percent / 100.0;
                let outside = v.iter().filter(|x| (**x - middle).abs() > room).count();
                let time = span(i64::from(*minutes) * MINUTE);
                (outside * 10 <= v.len())
                    .then(|| format!("within {percent}% of {} for {time}", told(name, middle)))
            }
            Condition::Share { of, percent, .. } => {
                let of = named(of);
                let (part, whole) = (current()?, latest(&of)?);
                let hit = part > 0.0 && 100.0 * part >= percent * whole;
                hit.then(|| format!("{}, compared with {} {}", told(name, part), number(whole), spoken(&of)))
            }
            Condition::Unusual { deviations, percent, .. } => {
                let value = current()?;
                // Where nobody knows what is usual, nothing is unusual.
                let usual = self.baseline(name).and_then(|b| b.expected(at)).map(|(usual, _)| usual);
                let far = self
                    .deviation(name, at, value)
                    .is_some_and(|d| if *deviations < 0.0 { d < *deviations } else { d > *deviations });
                usual
                    .filter(|u| far && (value - u).abs() * 100.0 >= percent * u.abs())
                    .map(|usual| format!("{}, usually {} at this hour", told(name, value), told(name, usual)))
            }
            Condition::Together { with, minutes, correlation: least, .. } => {
                current()?;
                let of = |n: &str| -> Option<Vec<f64>> {
                    let s = self.series(n).filter(|s| covered(s, *minutes))?;
                    Some(s.buckets(since(*minutes), at, 60).iter().map(|b| f64::from(b.mean)).collect())
                };
                let found = correlation(&of(name)?, &of(&named(with))?);
                found
                    .filter(|r| r >= least)
                    .map(|r| format!("moves together with {} ({:.0}%)", spoken(&named(with)), r * 100.0))
            }
            Condition::State { equals, .. } | Condition::NotState { equals, .. } => {
                let Some((t, v)) = self.states.get(name).and_then(VecDeque::back) else { return absent() };
                let wanted = matches!(c, Condition::State { .. });
                let hit = equals.iter().any(|e| v.eq_ignore_ascii_case(e));
                (hit == wanted).then(|| format!("{v} for {}", span(at - t)))
            }
            Condition::Unstable { times, minutes, .. } => {
                let Some(history) = self.states.get(name) else { return absent() };
                // The first value is where it started, not a change.
                let changes = history.iter().skip(1).filter(|(t, _)| *t >= since(*minutes)).count();
                let enough = changes >= *times as usize;
                // Who has just begun to watch has not seen the changes before.
                if !enough && history.front().is_none_or(|(t, _)| *t > since(*minutes)) {
                    return None;
                }
                enough.then(|| format!("changed {changes} times in {}", span(i64::from(*minutes) * MINUTE)))
            }
        })
    }

    // ------------------------------------------------------------- insight ---

    /// Metrics on their way to a hundred percent within the next month, judged
    /// by the last hours and days, the soonest first.
    pub fn limits(&self, at: i64) -> Vec<Limit> {
        let mut out: Vec<Limit> = Vec::new();
        for (name, track) in self.tracks.iter().filter(|(n, _)| percent(n)) {
            let Some(first) = track.series.first() else { continue };
            // The last hour shows a fast leak, the last days a slow one.
            let found = [HOUR, 6 * HOUR, 3 * DAY].into_iter().filter_map(|span| {
                let o = outlook(&track.series, at - span, at, 100.0)?;
                let (seen, ahead) = (span.min(at - first), o.at - at);
                // Memory and load wander by a few points within the hour, and
                // moving by less than a point an hour from a low level is weather.
                let least = if name.starts_with("disk:") { 2.0 } else { 5.0 };
                let risen = o.per_hour * seen as f64 / HOUR as f64;
                if risen < least || (o.now <= 40.0 && o.per_hour <= 1.0) {
                    return None;
                }
                // A step is not a trend: some of the rise has to show all the time.
                o.latest.filter(|l| l - at <= 3 * ahead)?;
                // Nobody sees much further ahead than back.
                let mut far = 10 * seen;
                if span < DAY {
                    // Much is cleared at night, which a few hours do not show.
                    far = far.min(DAY);
                    // Load rises every morning. That says little about the hours
                    // after it, unless those are known from earlier weeks, and
                    // nothing if it was the same yesterday or in those weeks.
                    let load = LOAD.contains(&name.as_str());
                    let known = track.baseline.expected(o.at).is_some();
                    let near = if load { (o.now * 0.25).max(5.0) } else { 2.5 };
                    let usual = || {
                        let hour = track.baseline.expected(at);
                        hour.is_some_and(|(centre, spread)| o.now - centre < near.max(3.0 * spread))
                    };
                    if load && ahead >= HOUR && known && usual() || as_yesterday(&track.series, at, &o, near)
                    {
                        return None;
                    }
                    if load {
                        far = if known { span.max(2 * HOUR) } else { seen.min(2 * HOUR) };
                    }
                }
                (ahead < far).then_some(o)
            });
            if let Some(outlook) = found.min_by_key(|o| o.at) {
                out.push(Limit { metric: name.clone(), outlook });
            }
        }
        out.sort_by_key(|l| l.outlook.at);
        out
    }

    /// What was different between two moments, the clearest difference first.
    pub fn explain(&self, from: i64, to: i64) -> Vec<(String, Shift)> {
        let mut out: Vec<(String, Shift)> =
            self.tracks.iter().filter_map(|(n, t)| Some((n.clone(), shift(&t.series, from, to)?))).collect();
        out.sort_by(|a, b| b.1.strength.abs().total_cmp(&a.1.strength.abs()).then_with(|| a.0.cmp(&b.0)));
        out
    }
}

fn span(ms: i64) -> String {
    match ms / MINUTE {
        0 => "less than a minute".to_owned(),
        m if m < 120 => format!("{m} min"),
        m if m < 48 * 60 => format!("{} h", m / 60),
        m => format!("{} days", m / 1440),
    }
}
