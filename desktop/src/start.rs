//! What the program is started with, and where it writes down what goes wrong.

use std::path::{Path, PathBuf};
use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::EnvFilter;

/// `vertex-desktop [--folder PLACE] [FILE…]`
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Start {
    /// Where the data is, instead of the usual place.
    pub folder: Option<PathBuf>,
    /// What to open right away.
    pub files: Vec<String>,
}

impl Start {
    /// Relative names count from the folder `from`.
    pub fn read(args: impl IntoIterator<Item = String>, from: &Path) -> Self {
        let place = |name: &str| std::path::absolute(from.join(name)).unwrap_or_else(|_| from.join(name));
        let mut found = Self::default();
        let mut args = args.into_iter();
        while let Some(a) = args.next() {
            if a == "--folder" {
                found.folder = args.next().map(|f| place(&f));
            } else if let Some(f) = a.strip_prefix("--folder=") {
                found.folder = Some(place(f));
            } else if !a.starts_with('-') {
                found.files.push(place(&a).to_string_lossy().into_owned());
            }
        }
        found
    }
}

/// Keeps a log of two weeks in `folder`. It ends with what is returned.
pub fn log_into(folder: &Path) -> Option<WorkerGuard> {
    std::fs::create_dir_all(folder).ok()?;
    let files = RollingFileAppender::builder()
        .rotation(Rotation::DAILY)
        .filename_prefix("vertex")
        .filename_suffix("log")
        .max_log_files(14)
        .build(folder)
        .ok()?;
    let (writer, guard) = tracing_appender::non_blocking(files);
    // Certificates nobody knows are part of the work here, not an error.
    let usual = "warn,vertex_core=info,vertex_desktop=info,rustls_platform_verifier=off";
    let filter = EnvFilter::try_from_env("VERTEX_LOG").unwrap_or_else(|_| usual.into());
    let ready = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_ansi(false)
        .with_writer(writer)
        .try_init()
        .is_ok();
    std::panic::set_hook(Box::new(|p| tracing::error!("{p}")));
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "started");
    ready.then_some(guard)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_are_read() {
        let here = std::env::temp_dir();
        let read = |args: &[&str]| Start::read(args.iter().map(|a| (*a).to_owned()), &here);
        let file = |name: &str| here.join(name).to_string_lossy().into_owned();
        assert_eq!(read(&[]), Start::default());
        let both = Start { folder: Some(here.join("data")), files: vec![file("a.xml")] };
        assert_eq!(read(&["--folder", "data", "a.xml"]), both);
        assert_eq!(read(&["a.xml", "--folder=data"]), both);
        // Systems add options of their own.
        assert_eq!(read(&["-psn_0_1", "a.pcap"]).files, [file("a.pcap")]);
        assert_eq!(read(&["--folder"]), Start::default());
    }
}
