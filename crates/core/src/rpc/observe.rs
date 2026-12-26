//! Watching devices over time.

use super::Nothing;
use crate::app::Call;
use crate::fault::{Fault, Result};
use crate::watch::{PastAlert, start, stop};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;
use vertex_signal::{Alert, Bucket, Limit, Series, Shift, Signature};
use vertex_store::now;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WatchSwitch {
    pub sources: Vec<String>,
    pub on: bool,
}

pub async fn switch(call: &Call, q: WatchSwitch) -> Result<Nothing> {
    for s in &q.sources {
        if q.on { start(&call.app, s)? } else { stop(&call.app, s)? }
    }
    Ok(Nothing {})
}

/// Reads a device now, not at the next beat.
pub async fn hurry(call: &Call, source: String) -> Result<Nothing> {
    if let Some(w) = call.watches.get(&source) {
        w.hurry();
    }
    Ok(Nothing {})
}

/// The current value of a metric and where it usually is.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MetricNow {
    pub name: String,
    pub value: f32,
    pub at: i64,
    /// How far it is from normal, in usual deviations, once this hour was
    /// watched in an earlier week.
    pub deviation: Option<f64>,
    /// The last quarter of an hour, for a small chart.
    pub recent: Vec<f32>,
}

/// A state such as that of a peer or a tunnel.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StateNow {
    pub name: String,
    pub value: String,
    pub since: i64,
    /// How often it changed since watching began.
    pub changes: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Watching {
    pub source: String,
    pub name: String,
    pub since: i64,
    /// When it answered last since then.
    pub heard: Option<i64>,
    /// Why it cannot even be asked, such as a locked vault.
    pub held: Option<Fault>,
    /// What it did not tell although it answers, and why.
    pub missing: BTreeMap<String, String>,
    pub metrics: Vec<MetricNow>,
    pub states: Vec<StateNow>,
    pub alerts: Vec<Alert>,
    pub limits: Vec<Limit>,
}

pub async fn state(call: &Call, source: String) -> Result<Watching> {
    let w = call.watches.get(&source).ok_or_else(|| Fault::missing("This device is not being watched"))?;
    let name = call.source(&source).map_or_else(|_| source.clone(), |s| s.name);
    let at = now();
    let s = w.state.lock();
    let metrics = s.watch.metrics().into_iter().filter_map(|m| {
        let series = s.watch.series(m)?;
        let (when, value) = series.last()?;
        let deviation = s.watch.deviation(m, when, f64::from(value));
        let recent =
            series.buckets(at - 15 * vertex_signal::MINUTE, at, 60).into_iter().map(|b| b.mean).collect();
        Some(MetricNow { name: m.to_owned(), value, at: when, deviation, recent })
    });
    let metrics = metrics.collect();
    let mut states: Vec<StateNow> = s
        .watch
        .states()
        .map(|(n, since, v)| StateNow {
            name: n.to_owned(),
            value: v.to_owned(),
            since,
            changes: s.watch.state_history(n).count().saturating_sub(1) as u32,
        })
        .collect();
    states.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(Watching {
        source,
        name,
        since: w.since,
        heard: s.heard,
        held: s.held.clone(),
        missing: s.facts.missing.clone(),
        metrics,
        states,
        alerts: s.watch.alerts().into_iter().cloned().collect(),
        limits: s.watch.limits(at),
    })
}

/// Everything being watched, in a line each.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WatchLine {
    pub source: String,
    pub name: String,
    pub since: i64,
    /// When it answered last since then. Before that, no alert means nothing.
    pub heard: Option<i64>,
    /// Why it cannot even be asked, such as a locked vault.
    pub held: Option<Fault>,
    /// How many questions it does not answer.
    pub missing: u32,
    pub alerts: Vec<Alert>,
}

pub async fn all(call: &Call, _: Nothing) -> Result<Vec<WatchLine>> {
    let sources = call.sources()?;
    let mut out: Vec<WatchLine> = call
        .watches
        .all()
        .into_iter()
        .map(|w| {
            let state = w.state.lock();
            WatchLine {
                name: sources
                    .iter()
                    .find(|s| s.id == w.source)
                    .map_or_else(|| w.source.clone(), |s| s.name.clone()),
                source: w.source.clone(),
                since: w.since,
                heard: state.heard,
                held: state.held.clone(),
                missing: state.facts.missing.len() as u32,
                alerts: state.watch.alerts().into_iter().cloned().collect(),
            }
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(out)
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SeriesRequest {
    pub source: String,
    pub metrics: Vec<String>,
    pub from: i64,
    pub to: i64,
    pub points: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MetricSeries {
    pub metric: String,
    pub points: Vec<Bucket>,
}

pub async fn series(call: &Call, q: SeriesRequest) -> Result<Vec<MetricSeries>> {
    let app = call.app.clone();
    call.work(move || {
        let points = q.points.clamp(2, 2000) as usize;
        let watched = app.watches.get(&q.source);
        let mut out = Vec::new();
        for metric in q.metrics {
            // What is in memory reaches back two days, the rest is stored.
            let near = watched.as_ref().and_then(|w| {
                let s = w.state.lock();
                let series = s.watch.series(&metric)?;
                let first = series.first()?;
                Some((series.clone(), first))
            });
            let points = match near {
                Some((series, first)) if first <= q.from => series.buckets(q.from, q.to, points),
                near => {
                    let stored = app.store.series(&q.source, &metric, q.from, q.to)?;
                    let mut all = Series::default();
                    let old =
                        stored.iter().filter_map(|c| vertex_signal::Chunk::from_data(&c.data, c.points));
                    let limit = near.as_ref().map_or(i64::MAX, |n| n.1);
                    all.prepend(old.filter(|c| c.last < limit).collect());
                    if let Some((series, _)) = near {
                        for (t, v) in series.range(q.from, q.to) {
                            all.push(t, f64::from(v));
                        }
                    }
                    all.buckets(q.from, q.to, points)
                }
            };
            out.push(MetricSeries { metric, points });
        }
        Ok(out)
    })
    .await
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SpanRequest {
    pub source: String,
    pub from: i64,
    pub to: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct MetricShift {
    pub metric: String,
    pub shift: Shift,
}

/// What a time span has to do with the time before it.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Explanation {
    pub shifts: Vec<MetricShift>,
    /// States that changed during it: name, when, and the new value.
    pub changes: Vec<(String, f64, String)>,
}

pub async fn explain(call: &Call, q: SpanRequest) -> Result<Explanation> {
    let w = call.watches.get(&q.source).ok_or_else(|| Fault::missing("This device is not being watched"))?;
    call.work(move || {
        let s = w.state.lock();
        let shifts = s.watch.explain(q.from, q.to).into_iter();
        let shifts =
            shifts.filter(|(name, s)| (s.during - s.before).abs() >= vertex_diag::noticeable(name, s.before));
        let shifts = shifts.take(40);
        let shifts = shifts.map(|(metric, shift)| MetricShift { metric, shift }).collect();
        let names: Vec<String> = s.watch.states().map(|(n, ..)| n.to_owned()).collect();
        let mut changes = Vec::new();
        for n in names {
            for (at, v) in s.watch.state_history(&n).skip(1).filter(|(t, _)| (q.from..=q.to).contains(t)) {
                changes.push((n.clone(), at as f64, v.to_owned()));
            }
        }
        changes.sort_by(|a, b| a.1.total_cmp(&b.1));
        Ok(Explanation { shifts, changes })
    })
    .await
}

pub async fn signatures(_: &Call, _: Nothing) -> Result<Vec<Signature>> {
    Ok(vertex_diag::signatures().to_vec())
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AlertHistory {
    /// The latest first.
    pub alerts: Vec<PastAlert>,
    /// Older ones that are kept but not listed.
    pub more: u32,
}

/// Alerts that came and went.
pub async fn history(call: &Call, source: Option<String>) -> Result<AlertHistory> {
    let mut alerts: Vec<PastAlert> = call.store.all("alert")?;
    alerts.retain(|a| source.as_ref().is_none_or(|s| *s == a.source));
    alerts.sort_by_key(|a| std::cmp::Reverse(a.alert.since));
    let more = alerts.len().saturating_sub(2000) as u32;
    alerts.truncate(2000);
    Ok(AlertHistory { alerts, more })
}
