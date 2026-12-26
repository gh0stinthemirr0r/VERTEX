//! What is normal at this hour of the week.

use crate::HOUR;
use crate::stats::{centre_and_spread, quantile};
use serde::{Deserialize, Serialize};

const WEEK: i64 = 168;

/// One hour of the week, as it was in the weeks before.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Normal {
    weeks: u32,
    centre: f64,
    spread: f64,
}

impl Normal {
    fn learn(&mut self, centre: f64, spread: f64) {
        self.weeks = self.weeks.saturating_add(1);
        if self.weeks == 1 {
            (self.centre, self.spread) = (centre, spread);
            return;
        }
        // An incident must not become the new normal at once.
        let most = 4.0 * self.room();
        let away = (centre - self.centre).clamp(-most, most);
        // Remembers about the last four weeks.
        let weight = (1.0 / f64::from(self.weeks)).max(0.25);
        self.centre += weight * away;
        self.spread += weight * (spread.hypot(away) - self.spread);
    }

    /// The spread, but not so small that any movement would look extreme.
    fn room(&self) -> f64 {
        self.spread.max(self.centre.abs() * 0.05).max(1e-3)
    }
}

/// Learned per hour of the week, each hour once it is over. What goes on now is
/// compared with earlier weeks and not with itself.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Baseline {
    hours: Vec<Normal>,
    /// The last hour that was taken in, counted since 1970.
    learned: Option<i64>,
}

/// The middle of some values and how far they usually go from there. Bursts
/// count once they take up more than a few minutes of an hour.
fn usual(values: &mut [f64]) -> Option<(f64, f64)> {
    let (low, high) = (quantile(values, 0.05)?, quantile(values, 0.95)?);
    let (centre, spread) = centre_and_spread(values)?;
    Some((centre, spread.max((high - centre) / 1.645).max((centre - low) / 1.645)))
}

impl Baseline {
    /// Takes in what was measured during an hour. An hour that was watched for
    /// less than half of its time says nothing about others.
    pub fn learn(&mut self, points: &[(i64, f32)]) {
        let (Some(first), Some(last)) = (points.first(), points.last()) else { return };
        let hour = first.0.div_euclid(HOUR);
        if points.len() < 6 || last.0 - first.0 < HOUR / 2 || self.learned.is_some_and(|l| l >= hour) {
            return;
        }
        let mut values: Vec<f64> = points.iter().map(|p| f64::from(p.1)).collect();
        let Some((centre, spread)) = usual(&mut values) else { return };
        if self.hours.len() != WEEK as usize {
            self.hours = vec![Normal::default(); WEEK as usize];
        }
        if let Some(h) = self.hours.get_mut(hour.rem_euclid(WEEK) as usize) {
            h.learn(centre, spread);
            self.learned = Some(hour);
        }
    }

    /// The usual value and its spread at this hour, once it was watched in an
    /// earlier week.
    pub fn expected(&self, at: i64) -> Option<(f64, f64)> {
        let hour = at.div_euclid(HOUR).rem_euclid(WEEK) as usize;
        let n = self.hours.get(hour).filter(|n| n.weeks > 0)?;
        Some((n.centre, n.room()))
    }

    /// Distance from normal, measured in spreads of at least `least`. The hours
    /// before and after count as well: load is on its way from one level to the
    /// next, and clocks are changed twice a year.
    pub fn deviation(&self, at: i64, value: f64, least: f64) -> Option<f64> {
        self.expected(at)?;
        let around = [at - HOUR, at, at + HOUR].into_iter().filter_map(|t| self.expected(t));
        let away = around.map(|(centre, spread)| (value - centre) / spread.max(least));
        let (low, high) =
            away.fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), d| (low.min(d), high.max(d)));
        // Between the levels of two hours nothing is unusual.
        (low <= high).then(|| 0f64.clamp(low, high))
    }
}
