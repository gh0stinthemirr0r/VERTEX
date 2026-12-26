//! The requests a window can make, grouped by what they are about.

pub mod audit;
pub mod cases;
pub mod change;
pub mod device;
pub mod diagnose;
pub mod general;
pub mod guards;
pub mod network;
pub mod objects;
pub mod observe;
pub mod policy;
pub mod report;
pub mod sources;
pub mod terminal;
pub mod tools;
pub mod trace;

use crate::fault::{Fault, Result};
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use ts_rs::TS;

/// Things that stay open between requests.
#[derive(Default)]
pub struct Desk {
    pub captures: Mutex<HashMap<String, Arc<vertex_tools::capture::Capture>>>,
    pub bundles: Mutex<HashMap<String, Arc<vertex_diag::Bundle>>>,
    pub terminals: Mutex<HashMap<String, vertex_term::Terminal>>,
    /// Open file connections, and where they lead.
    pub files: tokio::sync::Mutex<HashMap<String, (String, Arc<vertex_term::files::Files>)>>,
    pub syslog: tokio::sync::Mutex<Option<vertex_tools::syslog::Listener>>,
    pub dropbox: tokio::sync::Mutex<Option<vertex_term::dropbox::Dropbox>>,
    /// Held while a case is written, so that no step gets lost in between.
    pub cases: tokio::sync::Mutex<()>,
    /// Files that went through the drop box, the newest first.
    pub deliveries: Mutex<VecDeque<vertex_term::dropbox::Delivery>>,
    /// Facts gathered by the procedures under way.
    pub procedures: tokio::sync::Mutex<HashMap<String, vertex_diag::Facts>>,
}

/// A request that needs nothing.
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
pub struct Nothing {}

/// A file, by its place on this computer or with its contents.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum FileIn {
    Path {
        path: String,
    },
    /// Base64, from a browser that knows no places.
    Data {
        name: String,
        data: String,
    },
}

impl FileIn {
    pub fn name(&self) -> String {
        match self {
            Self::Path { path } => {
                Path::new(path).file_name().map_or_else(|| path.clone(), |n| n.to_string_lossy().into_owned())
            }
            Self::Data { name, .. } => name.clone(),
        }
    }

    pub fn read(&self) -> Result<Vec<u8>> {
        match self {
            Self::Path { path } => std::fs::read(path).map_err(|e| Fault::from(e).about(path)),
            Self::Data { data, .. } => {
                STANDARD.decode(data).map_err(|_| Fault::input("The file did not arrive in one piece"))
            }
        }
    }
}

/// Where a result should go: a place on this computer, or back to the window.
#[derive(Debug, Clone, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct FileOut {
    pub name: String,
    /// Where it was written.
    pub path: Option<String>,
    /// Base64, when it was not written.
    pub data: Option<String>,
    pub size: u32,
}

impl FileOut {
    pub fn give(name: String, bytes: &[u8], to: Option<&str>) -> Result<Self> {
        let size = bytes.len() as u32;
        match to {
            Some(path) => {
                std::fs::write(path, bytes).map_err(|e| Fault::from(e).about(path))?;
                Ok(Self { name, path: Some(path.to_owned()), data: None, size })
            }
            None => Ok(Self { name, path: None, data: Some(STANDARD.encode(bytes)), size }),
        }
    }
}

impl Fault {
    /// Says which file or thing it is about.
    #[must_use]
    pub fn about(mut self, what: impl std::fmt::Display) -> Self {
        self.message = format!("{what}: {}", self.message);
        self
    }
}

pub(crate) fn names(list: &[vertex_estate::Name]) -> Vec<String> {
    list.iter().map(ToString::to_string).collect()
}

pub(crate) fn existing_folder(path: &str) -> Result<PathBuf> {
    let p = PathBuf::from(path);
    if p.is_dir() { Ok(p) } else { Err(Fault::input(format!("The folder {path} does not exist"))) }
}

pub(crate) fn today() -> jiff::civil::Date {
    jiff::ZonedDateTime::now().date()
}

/// `2026-12-22 14:05` in the time of this computer.
pub(crate) fn moment(ms: i64) -> String {
    written(ms, "%Y-%m-%d %H:%M")
}

/// The same to the second, for lists of what happened.
pub(crate) fn second(ms: i64) -> String {
    written(ms, "%Y-%m-%d %H:%M:%S")
}

fn written(ms: i64, form: &str) -> String {
    let at = jiff::Timestamp::from_millisecond(ms).ok();
    at.map(|t| t.to_zoned_datetime(jiff::tz::TimeZone::system()).strftime(form).to_string())
        .unwrap_or_default()
}
