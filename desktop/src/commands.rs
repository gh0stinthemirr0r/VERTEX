//! What the page in the window can ask for. The work itself goes through
//! `rpc`, which is the same as for a browser and the command line.

// Tauri hands every argument over by value.
#![allow(clippy::needless_pass_by_value)]

use parking_lot::Mutex;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::async_runtime::JoinHandle;
use tauri::ipc::{Channel, InvokeResponseBody, Response};
use tauri::{AppHandle, Manager, State, WebviewWindow};
use tauri_plugin_dialog::DialogExt;
use tokio::sync::broadcast::Receiver;
use tokio::sync::broadcast::error::{RecvError, TryRecvError};
use tokio::sync::oneshot;
use vertex_core::{App, AppEvent, Fault, FaultKind};

/// Events that follow each other faster than this travel together.
const PAUSE: Duration = Duration::from_millis(8);
const MOST: usize = 512;

/// Who hears what the application says.
pub struct Audience(Mutex<Inner>);

struct Inner {
    page: Option<JoinHandle<()>>,
    /// To be opened as soon as there is a page.
    files: Vec<String>,
}

impl Audience {
    pub fn new(files: Vec<String>) -> Self {
        Self(Mutex::new(Inner { page: None, files }))
    }
}

/// Runs one request. What it returns is JSON already.
#[tauri::command]
pub async fn rpc(
    core: State<'_, Arc<App>>,
    method: String,
    params: serde_json::Value,
    id: String,
) -> Result<Response, Fault> {
    let core = core.inner().clone();
    core.call(&method, params, Some(id)).await.map(Response::new)
}

/// Sends everything the application says to the page, as lists of events.
/// `null` tells that some were missed.
#[tauri::command]
pub fn listen(
    window: WebviewWindow,
    core: State<'_, Arc<App>>,
    audience: State<'_, Audience>,
    channel: Channel<InvokeResponseBody>,
) {
    let events = core.events();
    let mut inner = audience.0.lock();
    let files = std::mem::take(&mut inner.files);
    let page = tauri::async_runtime::spawn(async move {
        if !files.is_empty() {
            send(&channel, &[AppEvent::Open { files }]);
        }
        pass_on(events, &channel).await;
    });
    // A page that was loaded again asks anew, and nobody hears the old one.
    if let Some(old) = inner.page.replace(page) {
        old.abort();
    }
    drop(inner);
    show(&window);
}

fn send(channel: &Channel<InvokeResponseBody>, events: &[AppEvent]) {
    match serde_json::to_string(events) {
        Ok(text) => {
            let _ = channel.send(InvokeResponseBody::Json(text));
        }
        Err(e) => tracing::error!(error = %e, "an event cannot be written"),
    }
}

async fn pass_on(mut events: Receiver<AppEvent>, channel: &Channel<InvokeResponseBody>) {
    let mut last: Option<Instant> = None;
    loop {
        let mut all = Vec::new();
        let mut missed = false;
        match events.recv().await {
            Ok(e) => all.push(e),
            Err(RecvError::Lagged(_)) => missed = true,
            Err(RecvError::Closed) => return,
        }
        // The first one is not kept waiting. A console that talks without a
        // pause is heard in larger pieces.
        if last.is_some_and(|t| t.elapsed() < PAUSE) {
            tokio::time::sleep(PAUSE).await;
        }
        while all.len() < MOST {
            match events.try_recv() {
                Ok(e) => all.push(e),
                Err(TryRecvError::Lagged(_)) => missed = true,
                Err(_) => break,
            }
        }
        if missed {
            let _ = channel.send(InvokeResponseBody::Json("null".to_owned()));
        }
        send(channel, &all);
        last = Some(Instant::now());
    }
}

/// Asks where some text should go and writes it there.
#[tauri::command]
pub async fn save_text(window: WebviewWindow, name: String, text: String) -> Result<Option<String>, Fault> {
    let (tell, told) = oneshot::channel();
    window.dialog().file().set_parent(&window).set_file_name(name).save_file(move |chosen| {
        let _ = tell.send(chosen);
    });
    let Some(chosen) = told.await.ok().flatten() else { return Ok(None) };
    let path = chosen.into_path().map_err(|e| Fault::new(FaultKind::Refused, e.to_string()))?;
    tokio::fs::write(&path, text).await.map_err(|e| Fault::from(e).about(path.display()))?;
    Ok(Some(path.display().to_string()))
}

/// Shows a file or folder in the file manager.
#[tauri::command]
pub async fn reveal(path: PathBuf) -> Result<(), Fault> {
    tauri_plugin_opener::reveal_item_in_dir(&path)
        .map_err(|e| Fault::new(FaultKind::Refused, e.to_string()).about(path.display()))
}

/// Closes the program and starts it again.
#[tauri::command]
pub fn restart(app: AppHandle) {
    app.request_restart();
}

/// Brings the window to the front.
pub fn show(window: &WebviewWindow) {
    if window.is_minimized().unwrap_or(false) {
        let _ = window.unminimize();
    }
    let _ = window.show();
    let _ = window.set_focus();
}

/// Somebody started the program again, perhaps with files.
pub fn open(app: &AppHandle, files: Vec<String>) {
    if !files.is_empty() {
        let mut inner = app.state::<Audience>().inner().0.lock();
        match app.try_state::<Arc<App>>() {
            Some(core) if inner.page.is_some() => core.tell(AppEvent::Open { files }),
            _ => inner.files.extend(files),
        }
    }
    if let Some(window) = app.get_webview_window("main") {
        show(&window);
    }
}
