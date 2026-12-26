//! What becomes of each file that is sent to the drop box or fetched from it.

use super::{Shared, name_of};
use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
use ts_rs::TS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum DeliveryState {
    Running,
    Complete,
    Failed,
}

/// One file that a device sent here or fetched from here.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Delivery {
    /// Later ones have higher numbers.
    pub id: u32,
    pub file: String,
    /// Where it is on this computer once it is complete.
    pub path: String,
    /// The address of the device.
    pub from: String,
    /// The device fetched it from here.
    pub fetched: bool,
    /// When it began, in milliseconds since 1970.
    #[ts(type = "number")]
    pub at: i64,
    #[ts(type = "number")]
    pub done: u64,
    /// 0 as long as nobody has said it.
    #[ts(type = "number")]
    pub size: u64,
    pub state: DeliveryState,
    /// Why it failed.
    pub problem: Option<String>,
}

/// Counts over all drop boxes, so that a number never comes back.
static LAST: AtomicU32 = AtomicU32::new(0);

/// A file on its way. It has failed when this is dropped before it is complete.
pub(super) struct Running {
    shared: Arc<Shared>,
    now: Delivery,
    told: u64,
}

impl Running {
    /// `size` is 0 when nobody knows it yet.
    pub(super) fn start(shared: &Arc<Shared>, file: String, from: &str, fetched: bool, size: u64) -> Self {
        let since = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        let now = Delivery {
            id: LAST.fetch_add(1, Ordering::Relaxed) + 1,
            path: shared.folder.join(&file).display().to_string(),
            file,
            from: from.to_owned(),
            fetched,
            at: i64::try_from(since.as_millis()).unwrap_or(i64::MAX),
            done: 0,
            size,
            state: DeliveryState::Running,
            problem: None,
        };
        (shared.tell)(&now);
        Self { shared: shared.clone(), now, told: 0 }
    }

    /// Tells how far it is, but not for every single piece.
    pub(super) fn reached(&mut self, done: u64) {
        self.now.done = done;
        let step = if self.now.size > 0 { self.now.size / 100 } else { 8 << 20 };
        if done > self.told + step {
            self.told = done;
            (self.shared.tell)(&self.now);
        }
    }

    pub(super) fn complete(mut self, at: &Path, size: u64) {
        (self.now.file, self.now.path) = (name_of(at), at.display().to_string());
        (self.now.done, self.now.size) = (size, size);
        self.end(DeliveryState::Complete, None);
    }

    pub(super) fn failed(mut self, reason: &str) {
        self.end(DeliveryState::Failed, Some(reason.to_owned()));
    }

    fn end(&mut self, state: DeliveryState, problem: Option<String>) {
        (self.now.state, self.now.problem) = (state, problem);
        (self.shared.tell)(&self.now);
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        if self.now.state == DeliveryState::Running {
            self.end(DeliveryState::Failed, Some("the connection ended early".to_owned()));
        }
    }
}
