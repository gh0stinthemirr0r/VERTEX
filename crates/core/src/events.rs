//! What the application tells its windows without being asked.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::Arc;
use ts_rs::TS;
use vertex_signal::News;
use vertex_term::dropbox::Delivery;
use vertex_tools::syslog::SyslogMessage;
use vertex_vault::VaultStatus;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum AppEvent {
    /// How far a request has come that was sent with this number.
    Progress {
        call: String,
        done: f64,
        total: Option<f64>,
        note: String,
    },
    /// One result of a request that delivers them as they come.
    Item {
        call: String,
        #[ts(type = "unknown")]
        item: Value,
    },
    /// Connections, files or their state changed.
    Sources,
    /// A case was saved, or deleted if there is no time.
    Cases {
        id: String,
        #[ts(type = "number | null")]
        changed_at: Option<i64>,
    },
    Vault {
        status: VaultStatus,
    },
    /// A watched device was read.
    Reading {
        source: String,
        #[ts(type = "number")]
        at: i64,
        metrics: BTreeMap<String, f64>,
    },
    /// Something is wrong or over at a watched device, or there is no news but
    /// how much is known about it has changed.
    Alerts {
        source: String,
        news: Vec<News>,
    },
    /// Guardrails that a commit has broken, by name and place.
    Guards {
        source: String,
        name: String,
        by: String,
        broken: Vec<(String, String)>,
    },
    /// Base64, because a console may send anything.
    Terminal {
        id: String,
        data: String,
    },
    TerminalClosed {
        id: String,
        reason: String,
    },
    Syslog {
        messages: Vec<Arc<SyslogMessage>>,
    },
    Dropbox {
        delivery: Delivery,
    },
    /// Files on this computer that somebody wants to look at, such as those
    /// the program was started with.
    Open {
        files: Vec<String>,
    },
}
