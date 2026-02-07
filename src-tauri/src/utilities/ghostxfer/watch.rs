// GHOSTXFER - File Watch Module
// Provides real-time file system monitoring for live sync

use notify::{Config, Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Event types for file changes
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WatchEventType {
    Created,
    Modified,
    Deleted,
    Renamed,
}

/// A file change event
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchEvent {
    pub path: String,
    pub event_type: WatchEventType,
    pub is_dir: bool,
    pub timestamp: String,
}

/// Status of the watch service
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchStatus {
    pub active: bool,
    pub watching_path: Option<String>,
    pub events_pending: usize,
    pub last_event: Option<String>,
}

/// Global watch state
pub struct WatchState {
    watcher: Option<RecommendedWatcher>,
    watching_path: Option<PathBuf>,
    events: Vec<WatchEvent>,
    last_event_time: Option<Instant>,
    debounce_ms: u64,
}

impl WatchState {
    pub fn new() -> Self {
        Self {
            watcher: None,
            watching_path: None,
            events: Vec::new(),
            last_event_time: None,
            debounce_ms: 500, // 500ms debounce by default
        }
    }
}

lazy_static::lazy_static! {
    pub static ref WATCH_STATE: Arc<RwLock<WatchState>> = Arc::new(RwLock::new(WatchState::new()));
    static ref EVENT_BUFFER: Arc<RwLock<HashMap<String, (WatchEvent, Instant)>>> =
        Arc::new(RwLock::new(HashMap::new()));
}

/// Start watching a directory for changes
pub fn start_watch(path: &str) -> Result<(), String> {
    let mut state = WATCH_STATE.write();

    // Stop any existing watcher
    state.watcher = None;
    state.events.clear();

    let watch_path = PathBuf::from(path);
    if !watch_path.exists() {
        return Err(format!("Path does not exist: {}", path));
    }

    // Create the watcher
    let config = Config::default()
        .with_poll_interval(Duration::from_millis(500));

    let watcher = RecommendedWatcher::new(
        move |res: Result<Event, notify::Error>| {
            if let Ok(event) = res {
                handle_watch_event(event);
            }
        },
        config,
    ).map_err(|e| format!("Failed to create watcher: {}", e))?;

    // Start watching
    let mut watcher = watcher;
    watcher.watch(&watch_path, RecursiveMode::Recursive)
        .map_err(|e| format!("Failed to watch directory: {}", e))?;

    state.watcher = Some(watcher);
    state.watching_path = Some(watch_path);

    log::info!("Started watching: {}", path);

    Ok(())
}

/// Stop watching
pub fn stop_watch() {
    let mut state = WATCH_STATE.write();
    state.watcher = None;
    state.watching_path = None;
    state.events.clear();

    log::info!("Stopped file watching");
}

/// Get current watch status
pub fn get_watch_status() -> WatchStatus {
    let state = WATCH_STATE.read();

    WatchStatus {
        active: state.watcher.is_some(),
        watching_path: state.watching_path.as_ref().map(|p| p.to_string_lossy().to_string()),
        events_pending: state.events.len(),
        last_event: state.events.last().map(|e| e.timestamp.clone()),
    }
}

/// Get and clear pending events
pub fn get_pending_events() -> Vec<WatchEvent> {
    let mut state = WATCH_STATE.write();
    let events = state.events.clone();
    state.events.clear();
    events
}

/// Handle incoming watch events
fn handle_watch_event(event: Event) {
    let event_type = match event.kind {
        EventKind::Create(_) => WatchEventType::Created,
        EventKind::Modify(_) => WatchEventType::Modified,
        EventKind::Remove(_) => WatchEventType::Deleted,
        EventKind::Other => return, // Ignore other events
        _ => return,
    };

    let timestamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    for path in event.paths {
        let is_dir = path.is_dir();
        let path_str = path.to_string_lossy().to_string();

        // Debounce: check if we've seen this path recently
        let should_add = {
            let mut buffer = EVENT_BUFFER.write();
            let now = Instant::now();

            if let Some((_, last_time)) = buffer.get(&path_str) {
                if now.duration_since(*last_time) < Duration::from_millis(500) {
                    // Update the timestamp but don't add a new event
                    buffer.insert(path_str.clone(), (
                        WatchEvent {
                            path: path_str.clone(),
                            event_type: event_type.clone(),
                            is_dir,
                            timestamp: timestamp.clone(),
                        },
                        now,
                    ));
                    false
                } else {
                    buffer.insert(path_str.clone(), (
                        WatchEvent {
                            path: path_str.clone(),
                            event_type: event_type.clone(),
                            is_dir,
                            timestamp: timestamp.clone(),
                        },
                        now,
                    ));
                    true
                }
            } else {
                buffer.insert(path_str.clone(), (
                    WatchEvent {
                        path: path_str.clone(),
                        event_type: event_type.clone(),
                        is_dir,
                        timestamp: timestamp.clone(),
                    },
                    now,
                ));
                true
            }
        };

        if should_add {
            let watch_event = WatchEvent {
                path: path_str,
                event_type: event_type.clone(),
                is_dir,
                timestamp: timestamp.clone(),
            };

            let mut state = WATCH_STATE.write();
            state.events.push(watch_event);
            state.last_event_time = Some(Instant::now());

            // Keep only the last 100 events
            if state.events.len() > 100 {
                state.events.remove(0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_watch_status() {
        let status = get_watch_status();
        assert!(!status.active);
        assert!(status.watching_path.is_none());
    }
}
