//! Making sense of measurements: compact history, what is normal for this hour
//! of the week, when something changed, where it is heading, and which known
//! failure it looks like.

mod baseline;
mod series;
mod signature;
pub mod stats;
mod trend;
mod watch;

pub use baseline::Baseline;
pub use series::{Bucket, Chunk, Series};
pub use signature::{Condition, Severity, Signature};
pub use trend::{Outlook, Shift, changes, outlook, shift};
pub use watch::{Alert, Evidence, Limit, News, Reading, Watch};

pub const SECOND: i64 = 1000;
pub const MINUTE: i64 = 60 * SECOND;
pub const HOUR: i64 = 60 * MINUTE;
pub const DAY: i64 = 24 * HOUR;

/// Turns ever growing counters into rates.
#[derive(Debug, Clone, Copy, Default)]
pub struct Rate {
    last: Option<(i64, f64)>,
}

impl Rate {
    /// Growth per second since the previous reading. A counter that went
    /// backwards was reset, and says nothing about the time in between.
    pub fn read(&mut self, at: i64, total: f64) -> Option<f64> {
        let before = self.last.replace((at, total));
        let (t, v) = before?;
        (at > t && total >= v).then(|| (total - v) * 1000.0 / (at - t) as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rates_survive_a_restart() {
        let mut r = Rate::default();
        assert_eq!(r.read(0, 100.0), None);
        assert_eq!(r.read(2000, 300.0), Some(100.0));
        assert_eq!(r.read(4000, 10.0), None);
        assert_eq!(r.read(5000, 20.0), Some(10.0));
        assert_eq!(r.read(5000, 30.0), None);
    }
}
