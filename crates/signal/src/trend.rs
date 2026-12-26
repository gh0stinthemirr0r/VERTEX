//! When something changed, how it differs from before, and where it is going.

use crate::stats::{centre_and_spread, median, noise, quantile};
use crate::{HOUR, Series};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Positions at which the level of a series changes.
///
/// The strongest split is found first, then both sides are searched again. A
/// split has to stand out from the noise by more than chance allows in a
/// series of this length.
pub fn changes(values: &[f64]) -> Vec<usize> {
    let mut out = Vec::new();
    let sigma = noise(values).max(1e-9);
    let threshold = 1.6 * (2.0 * (values.len().max(3) as f64).ln()).sqrt();
    let mut todo = vec![(0, values.len())];
    while let Some((a, b)) = todo.pop() {
        let part = &values[a..b];
        let n = part.len();
        if n < 8 {
            continue;
        }
        let total: f64 = part.iter().sum();
        let (mut sum, mut best, mut at) = (0.0, 0.0, 0);
        for (i, v) in part.iter().enumerate().take(n - 1) {
            sum += v;
            let left = (i + 1) as f64;
            let right = (n - i - 1) as f64;
            let gap = (sum / left - (total - sum) / right).abs();
            let strength = gap * (left * right / n as f64).sqrt() / sigma;
            if strength > best && i >= 3 && i + 4 < n {
                (best, at) = (strength, i + 1);
            }
        }
        if best > threshold {
            out.push(a + at);
            todo.push((a, a + at));
            todo.push((a + at, b));
        }
    }
    out.sort_unstable();
    out
}

/// How a metric during some time differs from the time before.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Shift {
    pub before: f64,
    pub during: f64,
    /// The difference measured against the usual movement from one measurement
    /// to the next.
    pub strength: f64,
}

/// Compares some time with the time before it. Two times differ when nearly
/// every value of one lies on the same side of the values of the other, which
/// holds for a jump as well as for a steady climb, but not for something that
/// wanders up and down.
pub fn shift(series: &Series, from: i64, to: i64) -> Option<Shift> {
    let mut before = series.values(from - (to - from).max(10 * crate::MINUTE) * 3, from - 1);
    let mut during = series.values(from, to);
    if before.len() < 5 || during.is_empty() {
        return None;
    }
    let usual = noise(&before);
    before.sort_unstable_by(f64::total_cmp);
    let apart: f64 = during
        .iter()
        .map(|d| {
            let below = before.partition_point(|b| b < d);
            let above = before.len() - before.partition_point(|b| b <= d);
            below as f64 - above as f64
        })
        .sum();
    let (centre, now) = (median(&mut before)?, median(&mut during)?);
    let strength = (now - centre) / usual.max(centre.abs() * 0.02).max(1e-3);
    let clear = apart.abs() >= 0.85 * (before.len() * during.len()) as f64 && strength.abs() >= 3.0;
    clear.then_some(Shift { before: centre, during: now, strength })
}

/// Where a metric is heading.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Outlook {
    pub now: f64,
    pub per_hour: f64,
    pub limit: f64,
    /// When the limit is reached if the trend holds.
    #[ts(type = "number")]
    pub at: i64,
    /// The range eight out of ten pairs of measurements agree on.
    #[ts(type = "number")]
    pub earliest: i64,
    #[ts(type = "number | null")]
    pub latest: Option<i64>,
}

/// Follows a rise towards `limit`, if there is a clear one. The slope is the
/// median over all pairs of points, so a few outliers do not bend it.
pub fn outlook(series: &Series, from: i64, to: i64, limit: f64) -> Option<Outlook> {
    let points: Vec<(f64, f64)> = series
        .buckets(from, to, 120)
        .into_iter()
        .map(|b| ((b.at - from) as f64 / HOUR as f64, f64::from(b.mean)))
        .collect();
    let (first, last) = (points.first()?, points.last()?);
    // A trend has to be seen over most of the time it is claimed for.
    if points.len() < 20 || last.0 - first.0 < 0.5 * (to - from) as f64 / HOUR as f64 {
        return None;
    }
    let mut slopes = Vec::with_capacity(points.len() * points.len() / 2);
    let mut agreement = 0i64;
    for (i, a) in points.iter().enumerate() {
        for b in &points[i + 1..] {
            slopes.push((b.1 - a.1) / (b.0 - a.0));
            agreement += (b.1 > a.1) as i64 - (b.1 < a.1) as i64;
        }
    }
    if (agreement as f64) < 0.5 * slopes.len() as f64 {
        return None;
    }
    let (slow, per_hour, fast) =
        (quantile(&mut slopes, 0.1)?, quantile(&mut slopes, 0.5)?, quantile(&mut slopes, 0.9)?);
    let level: Vec<f64> = points.iter().map(|(t, v)| v - per_hour * t).collect();
    let (start, spread) = centre_and_spread(&level)?;
    let now = start + per_hour * last.0;
    // What wanders up and down is not on its way anywhere.
    let rise = per_hour * (last.0 - first.0);
    if per_hour <= 0.0 || now >= limit || rise <= 4.0 * spread {
        return None;
    }
    // And once the last measurements have left the line, it says nothing any
    // more about where this goes.
    let values = series.values(from, to);
    let tail = |n: usize| &values[values.len().saturating_sub(n)..];
    let away = median(&mut tail(5).to_vec())? - now;
    // Below it the rise is over. Above it, it may only be getting faster.
    let part = if away < 0.0 { 0.1 } else { 0.2 };
    if away.abs() > (4.0 * spread).max(2.5 * noise(tail(60))).max(part * rise) {
        return None;
    }
    let reach = |slope: f64| to + ((limit - now) / slope * HOUR as f64).min(1e15) as i64;
    Some(Outlook {
        now,
        per_hour,
        limit,
        at: reach(per_hour),
        earliest: reach(fast.max(per_hour)),
        latest: (slow > 0.0).then(|| reach(slow)),
    })
}
