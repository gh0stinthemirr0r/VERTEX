//! Known failures, described as data: what they look like in the metrics,
//! what they mean, and what to look at next.

use serde::{Deserialize, Serialize};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "AlertSeverity")]
pub enum Severity {
    Notice,
    Warning,
    Critical,
}

/// One thing that has to be true. A metric or state ending in `:*` stands for
/// every interface, peer or tunnel that has one, each judged separately.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "is", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Condition {
    Above {
        metric: String,
        value: f64,
    },
    Below {
        metric: String,
        value: f64,
    },
    /// Grows by at least this much per hour, over this many minutes.
    Rising {
        metric: String,
        per_hour: f64,
        minutes: u32,
    },
    /// Stays within this many percent of its middle.
    Steady {
        metric: String,
        percent: f64,
        minutes: u32,
    },
    /// At least this many percent of another metric at the same moment.
    Share {
        metric: String,
        of: String,
        percent: f64,
    },
    /// This far from what is normal at this hour, in standard deviations, and
    /// by at least this many percent of it.
    Unusual {
        metric: String,
        deviations: f64,
        percent: f64,
    },
    /// Changes together with another metric.
    Together {
        metric: String,
        with: String,
        minutes: u32,
        correlation: f64,
    },
    State {
        of: String,
        equals: Vec<String>,
    },
    NotState {
        of: String,
        equals: Vec<String>,
    },
    /// The state changed this often.
    Unstable {
        of: String,
        times: u32,
        minutes: u32,
    },
}

impl Condition {
    /// The metric or state it looks at.
    pub fn subject(&self) -> &str {
        match self {
            Self::Above { metric, .. }
            | Self::Below { metric, .. }
            | Self::Rising { metric, .. }
            | Self::Steady { metric, .. }
            | Self::Share { metric, .. }
            | Self::Unusual { metric, .. }
            | Self::Together { metric, .. } => metric,
            Self::State { of, .. } | Self::NotState { of, .. } | Self::Unstable { of, .. } => of,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Signature {
    pub id: String,
    pub title: String,
    pub severity: Severity,
    /// All of these have to hold.
    pub when: Vec<Condition>,
    /// For how long, before anybody is told.
    #[serde(default)]
    pub hold_seconds: u32,
    pub meaning: String,
    #[serde(default)]
    pub advice: Vec<String>,
    /// Commands that show more.
    #[serde(default)]
    pub commands: Vec<String>,
    /// A guided procedure that starts from here.
    #[serde(default)]
    pub runbook: Option<String>,
}
