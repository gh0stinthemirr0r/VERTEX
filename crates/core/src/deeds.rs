//! What must not stop halfway: changes to a device, and files being written.

use crate::app::{App, Call};
use crate::fault::{Fault, FaultKind, Result};
use crate::links::{Waiting, new_id};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use vertex_panos::Client;
use vertex_store::{Store, now};

/// Something that changes a device. It is noted before it begins, so that the
/// log tells of it even when the application ends in between.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Deed {
    id: String,
    /// The three as in the activity log.
    action: String,
    target: String,
    detail: String,
    /// For a change to a candidate configuration, where it is and its title.
    change: Option<(String, String)>,
}

impl Deed {
    pub fn new(action: &str, target: &str, detail: &str) -> Self {
        Self {
            id: new_id("d"),
            action: action.to_owned(),
            target: target.to_owned(),
            detail: detail.to_owned(),
            change: None,
        }
    }

    pub fn changing(mut self, source: &str, title: &str) -> Self {
        self.change = Some((source.to_owned(), title.to_owned()));
        self
    }
}

/// Says what is going on until it is dropped.
pub(crate) struct Busy {
    app: Arc<App>,
    id: String,
}

impl Drop for Busy {
    fn drop(&mut self) {
        self.app.busy.lock().remove(&self.id);
    }
}

/// The turn to change a device. Nobody else can change it until this is
/// dropped. What has begun can always be finished, even if the vault is locked
/// or the connection becomes read-only in the meantime.
pub(crate) struct Turn {
    app: Arc<App>,
    source: String,
    device: String,
    client: Client,
}

impl Turn {
    /// Runs one conversation with the device, as `App::ask` does.
    pub async fn ask<R>(
        &self,
        work: impl AsyncFnOnce(Client) -> std::result::Result<R, vertex_panos::Error>,
    ) -> std::result::Result<R, vertex_panos::Error> {
        let out = work(self.client.clone()).await;
        let fault = out.as_ref().err().cloned().map(Fault::from);
        self.app.note_state(&self.source, fault.as_ref());
        out
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        self.app.turns.lock().remove(&self.device);
    }
}

fn taken(name: &str) -> Fault {
    let what = format!("Something else is changing {name} right now. Wait until it is finished.");
    Fault::new(FaultKind::Refused, what)
}

impl App {
    /// Takes the turn to change a device, whichever way leads there. Two
    /// changes at once would get mixed up.
    pub(crate) fn turn(self: &Arc<Self>, source: &str) -> Result<Turn> {
        let s = self.source(source)?;
        let client = self.client(source)?;
        let device = if s.serial.is_empty() { s.id } else { s.serial };
        if !self.turns.lock().insert(device.clone()) {
            return Err(taken(&s.name));
        }
        Ok(Turn { app: self.clone(), source: source.to_owned(), device, client })
    }

    /// Refuses when something is being changed on one of these devices.
    pub(crate) fn no_turn<'a>(&self, name: &str, devices: impl IntoIterator<Item = &'a str>) -> Result<()> {
        let turns = self.turns.lock();
        if devices.into_iter().any(|d| turns.contains(d)) { Err(taken(name)) } else { Ok(()) }
    }

    /// Notes in words what is going on, for whoever wants to close the window.
    pub(crate) fn busy(self: &Arc<Self>, what: impl Into<String>) -> Busy {
        let id = new_id("b");
        self.busy.lock().insert(id.clone(), what.into());
        Busy { app: self.clone(), id }
    }
}

impl Call {
    /// Runs something that has to come to an end, even when whoever asked for
    /// it no longer waits. `what` says in words what is going on.
    pub(crate) async fn to_the_end<R: Send + 'static>(
        &self,
        what: String,
        deed: Deed,
        work: impl Future<Output = Result<R>> + Send + 'static,
    ) -> Result<R> {
        let app = self.app.clone();
        let busy = app.busy(what);
        app.store.put("deed", &deed.id, &deed)?;
        let run = tokio::spawn(async move {
            let out = work.await;
            if let Err(e) = app.store.remove("deed", &deed.id) {
                tracing::error!(error = %e, "a finished change cannot be forgotten");
            }
            drop(busy);
            out
        });
        run.await.unwrap_or_else(|e| {
            tracing::error!(error = %e, "a change failed unexpectedly");
            Err(Fault::internal("Something unexpected went wrong. The log has the details."))
        })
    }
}

/// Tells of what was cut off when the application last ended.
pub(crate) fn settle(store: &Store, user: &str) -> Result<()> {
    for d in store.all::<Deed>("deed")? {
        store.record(user, &d.action, &d.target, &d.detail, "not known: VERTEX ended before it was done")?;
        if let Some((source, title)) = &d.change {
            store.put("waiting", source, &Waiting { title: title.clone(), at: now(), partial: true })?;
        }
        store.remove("deed", &d.id)?;
    }
    Ok(())
}
