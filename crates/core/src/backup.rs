//! Everything the application keeps in one file, and the way back.
//!
//! A restore never touches data that is in use. The backup is proven and
//! unpacked next to it, and takes its place when the application starts the
//! next time. What was there before is moved aside, not deleted.

use crate::app::{App, Call, private_file};
use crate::fault::{Fault, FaultKind, Result};
use crate::links::new_id;
use crate::rpc::FileIn;
use flate2::{Compression, read::GzDecoder, write::GzEncoder};
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, BufReader, BufWriter, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use ts_rs::TS;
use vertex_store::{Store, now};
use vertex_term::dropbox::safe_name;
use vertex_vault::Vault;

const FORMAT: u32 = 1;
const ABOUT: &str = "backup.json";
const DATABASE: &str = "vertex.db";
const VAULT: &str = "vault.json";
/// Files kept with cases, tech-support files, and lists of applications.
const FOLDERS: [&str; 3] = ["evidence", "files", "applications"];
/// Where a proven backup waits for the next start.
const READY: &str = "restore";
const ASIDE: &str = "replaced-";

/// What a backup says about itself.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Backup {
    pub format: u32,
    /// The version of VERTEX that wrote it.
    pub version: String,
    #[ts(type = "number")]
    pub at: i64,
}

/// A file that is still being written. Whatever is left of it goes when it is
/// dropped.
pub(crate) struct Partial(pub PathBuf);

impl Drop for Partial {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// How far a long copy is, and whether anybody still waits for it.
pub(crate) struct Watched {
    call: Call,
    stop: Arc<AtomicBool>,
    done: AtomicU64,
    told: AtomicU64,
    total: AtomicU64,
}

/// Ends the copy when it is dropped, as happens to a request that is stopped.
pub(crate) struct Waiting(Arc<AtomicBool>);

impl Drop for Waiting {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

impl Watched {
    pub fn new(call: &Call) -> (Self, Waiting) {
        let stop = Arc::new(AtomicBool::new(false));
        let zero = AtomicU64::default;
        let w = Self { call: call.clone(), stop: stop.clone(), done: zero(), told: zero(), total: zero() };
        (w, Waiting(stop))
    }

    fn expect(&self, bytes: u64) {
        self.total.store(bytes, Ordering::Relaxed);
    }

    fn reading<R: Read>(&self, from: R) -> Counted<'_, R> {
        Counted { from, watched: self }
    }
}

struct Counted<'a, R> {
    from: R,
    watched: &'a Watched,
}

impl<R: Read> Read for Counted<'_, R> {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        let w = self.watched;
        if w.stop.load(Ordering::Relaxed) {
            return Err(io::Error::other("stopped"));
        }
        let n = self.from.read(into)?;
        let done = w.done.fetch_add(n as u64, Ordering::Relaxed) + n as u64;
        if done - w.told.load(Ordering::Relaxed) > 1 << 23 {
            w.told.store(done, Ordering::Relaxed);
            let mega = |bytes: u64| (bytes / 1_000_000) as usize;
            w.call.progress(mega(done), Some(mega(w.total.load(Ordering::Relaxed))), "MB");
        }
        Ok(n)
    }
}

/// Every file besides the database, as it is called in a backup.
fn files(folder: &Path) -> io::Result<Vec<(String, u64)>> {
    fn walk(folder: &Path, below: &str, found: &mut Vec<(String, u64)>) -> io::Result<()> {
        for e in fs::read_dir(folder.join(below))? {
            let e = e?;
            let name = e.file_name();
            let Some(name) = name.to_str().filter(|n| !n.ends_with(".part")) else { continue };
            let path = format!("{below}/{name}");
            let kind = e.file_type()?;
            if kind.is_dir() {
                walk(folder, &path, found)?;
            } else if kind.is_file() {
                found.push((path, e.metadata()?.len()));
            }
        }
        Ok(())
    }
    let mut found = Vec::new();
    if let Ok(m) = fs::metadata(folder.join(VAULT)) {
        found.push((VAULT.to_owned(), m.len()));
    }
    for below in FOLDERS {
        if folder.join(below).is_dir() {
            walk(folder, below, &mut found)?;
        }
    }
    Ok(found)
}

/// Bytes of everything a backup would hold, before they are packed.
pub(crate) fn size(app: &App) -> Result<u64> {
    Ok(app.store.size()? + files(&app.folder)?.iter().map(|f| f.1).sum::<u64>())
}

// --------------------------------------------------------------- the way out ---

/// Writes everything into one file, also while the data is in use.
pub(crate) fn write(watched: &Watched, to: &Path) -> Result<()> {
    if to.exists() {
        return Err(
            Fault::new(FaultKind::Refused, "There is a file with this name already").about(to.display())
        );
    }
    let app = &watched.call.app;
    let copy = Partial(app.folder.join(format!("{}.part", new_id("b"))));
    app.store.back_up(&copy.0)?;
    let list = files(&app.folder)?;
    let database = fs::metadata(&copy.0)?.len();
    watched.expect(database + list.iter().map(|f| f.1).sum::<u64>());

    let mut part = to.as_os_str().to_owned();
    part.push(".part");
    let part = Partial(part.into());
    let file = private_file(&part.0).map_err(|e| Fault::from(e).about(to.display()))?;
    let mut out = tar::Builder::new(GzEncoder::new(BufWriter::new(file), Compression::fast()));
    let mut add = |name: &str, bytes: u64, from: &mut dyn Read| -> Result<()> {
        let mut header = tar::Header::new_gnu();
        header.set_size(bytes);
        header.set_mode(0o600);
        header.set_mtime((now() / 1000) as u64);
        out.append_data(&mut header, name, from.take(bytes)).map_err(|e| Fault::from(e).about(name))
    };
    let about = Backup { format: FORMAT, version: env!("CARGO_PKG_VERSION").to_owned(), at: now() };
    let text = serde_json::to_vec(&about)?;
    // It comes first, so that a stranger is told apart at once.
    add(ABOUT, text.len() as u64, &mut text.as_slice())?;
    add(DATABASE, database, &mut watched.reading(File::open(&copy.0)?))?;
    for (name, bytes) in &list {
        let from = File::open(app.folder.join(name)).map_err(|e| Fault::from(e).about(name))?;
        add(name, *bytes, &mut watched.reading(from))?;
    }
    let file = out.into_inner()?.finish()?.into_inner().map_err(io::IntoInnerError::into_error)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&part.0, to)?;
    Ok(())
}

// -------------------------------------------------------------- the way back ---

/// Whether a file of this name can be in a backup. Nothing else is unpacked,
/// so that no name leads out of the folder.
fn belongs(name: &str) -> bool {
    let mut way = name.split('/');
    let first = way.next().unwrap_or_default();
    let below: Vec<&str> = way.collect();
    match below.len() {
        0 => first == DATABASE || first == VAULT,
        1 | 2 => FOLDERS.contains(&first) && below.iter().all(|n| safe_name(n).as_deref() == Some(*n)),
        _ => false,
    }
}

fn clear(folder: &Path) -> io::Result<()> {
    match fs::remove_dir_all(folder) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Unpacks and proves a backup. It takes effect with the next start.
pub(crate) fn prepare(watched: &Watched, file: &FileIn) -> Result<Backup> {
    let folder = &watched.call.app.folder;
    let (from, size): (Box<dyn Read>, u64) = match file {
        FileIn::Path { path } => {
            let from = File::open(path).map_err(|e| Fault::from(e).about(path))?;
            let size = from.metadata()?.len();
            watched.expect(size);
            (Box::new(from), size)
        }
        FileIn::Data { .. } => {
            let data = file.read()?;
            let size = data.len() as u64;
            (Box::new(io::Cursor::new(data)), size)
        }
    };
    let part = folder.join(format!("{READY}.part"));
    clear(&part)?;
    fs::create_dir_all(&part)?;
    let ready = folder.join(READY);
    let done = unpack(watched.reading(from), size, &part).and_then(|about| {
        clear(&ready)?;
        fs::rename(&part, &ready)?;
        Ok(about)
    });
    if done.is_err() {
        let _ = clear(&part);
    }
    done.map_err(|e| e.about(file.name()))
}

/// Ends a file that unpacks to far more than anything real does, before it
/// fills the disk.
struct Bounded<R> {
    from: R,
    left: u64,
}

impl<R: Read> Read for Bounded<R> {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        let n = self.from.read(into)?;
        match self.left.checked_sub(n as u64) {
            Some(left) => self.left = left,
            None => return Err(io::Error::other("it unpacks to far more than its size")),
        }
        Ok(n)
    }
}

fn unpack(from: impl Read, size: u64, to: &Path) -> Result<Backup> {
    let strange = || Fault::input("This is not a backup of VERTEX");
    let from = GzDecoder::new(BufReader::new(from));
    let mut archive = tar::Archive::new(Bounded { from, left: size.saturating_mul(200).max(4 << 30) });
    let mut entries = archive.entries().map_err(|_| strange())?;
    let about = {
        let first = entries.next().and_then(io::Result::ok).ok_or_else(strange)?;
        if first.path().ok().as_deref() != Some(Path::new(ABOUT)) {
            return Err(strange());
        }
        let mut text = Vec::new();
        first.take(1 << 16).read_to_end(&mut text)?;
        let about: Backup = serde_json::from_slice(&text).map_err(|_| strange())?;
        if about.format > FORMAT {
            let text = format!("It was written by a newer version of VERTEX ({})", about.version);
            return Err(Fault::new(FaultKind::Refused, text));
        }
        fs::write(to.join(ABOUT), &text)?;
        about
    };
    for entry in entries {
        let mut entry = entry?;
        let name = entry.path()?.to_str().ok_or_else(strange)?.to_owned();
        if !entry.header().entry_type().is_file() || !belongs(&name) {
            return Err(strange());
        }
        let place = to.join(&name);
        if let Some(below) = place.parent() {
            fs::create_dir_all(below)?;
        }
        let mut out = File::create_new(&place)?;
        io::copy(&mut entry, &mut out)?;
        out.sync_all()?;
    }
    // The checksum over everything comes last.
    io::copy(&mut archive.into_inner(), &mut io::sink())?;

    let database = to.join(DATABASE);
    if !database.is_file() {
        return Err(strange());
    }
    // Proves the database and brings it to the present form.
    Store::open(&database, [0; 32])?.prove()?;
    Vault::open(to.join(VAULT))?;
    Ok(about)
}

/// The backup that takes effect with the next start.
pub(crate) fn prepared(folder: &Path) -> Option<Backup> {
    serde_json::from_slice(&fs::read(folder.join(READY).join(ABOUT)).ok()?).ok()
}

pub(crate) fn withdraw(folder: &Path) -> Result<()> {
    Ok(clear(&folder.join(READY))?)
}

/// Folders with data that a restore has replaced.
pub(crate) fn replaced(folder: &Path) -> Vec<String> {
    let all = fs::read_dir(folder).into_iter().flatten().flatten();
    let kept = all.filter(|e| e.file_name().to_string_lossy().starts_with(ASIDE) && e.path().is_dir());
    let mut found: Vec<String> = kept.map(|e| e.path().display().to_string()).collect();
    found.sort();
    found
}

/// Puts a prepared backup in the place of the present data. A start that was
/// interrupted in the middle of this is carried on by the next one.
pub(crate) fn take_effect(folder: &Path) -> Result<Option<(Backup, PathBuf)>> {
    let Some(about) = prepared(folder) else { return Ok(None) };
    let ready = folder.join(READY);
    let files = [DATABASE, "vertex.db-wal", "vertex.db-shm", VAULT];
    let names = || files.iter().chain(&FOLDERS);

    // The name is written down first, so that nothing ends up in two places.
    let chosen = ready.join("aside");
    let aside = match fs::read_to_string(&chosen) {
        Ok(name) => name,
        Err(_) => {
            let name = format!("{ASIDE}{}", jiff::ZonedDateTime::now().strftime("%Y-%m-%d-%H%M%S"));
            let mut file = File::create(&chosen)?;
            file.write_all(name.as_bytes())?;
            file.sync_all()?;
            name
        }
    };
    let aside = folder.join(aside);
    let moved = ready.join("moved");
    if !moved.exists() {
        fs::create_dir_all(&aside)?;
        for name in names() {
            let old = folder.join(name);
            if old.exists() {
                fs::rename(&old, aside.join(name))?;
            }
        }
        File::create(&moved)?.sync_all()?;
    }
    for name in names() {
        let new = ready.join(name);
        if new.exists() {
            fs::rename(&new, folder.join(name))?;
        }
    }
    clear(&ready)?;
    Ok(Some((about, aside)))
}

#[cfg(test)]
mod tests {
    use super::{Bounded, belongs};
    use std::io::{Read, Write};

    #[test]
    fn a_file_that_never_ends_is_given_up() {
        let mut packed = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
        packed.write_all(&vec![0; 1 << 20]).unwrap();
        let packed = packed.finish().unwrap();
        let read = |left| {
            let from = flate2::read::GzDecoder::new(packed.as_slice());
            std::io::copy(&mut Bounded { from, left }, &mut std::io::sink())
        };
        assert_eq!(read(1 << 20).unwrap(), 1 << 20);
        assert!(read((1 << 20) - 1).is_err());
        let mut all = Vec::new();
        assert!(Bounded { from: std::io::repeat(0), left: 5000 }.read_to_end(&mut all).is_err());
        assert!(all.len() <= 5000);
    }

    #[test]
    fn names_never_lead_out_of_the_folder() {
        for good in ["vertex.db", "vault.json", "evidence/00ff/capture.pcap", "files/f1.tgz"] {
            assert!(belongs(good), "{good}");
        }
        for bad in [
            "",
            "in-use",
            "evidence",
            "vertex.db/x",
            "../vertex.db",
            "/vertex.db",
            "evidence/../../x",
            "evidence/..",
            "evidence//x",
            "evidence/a\\..\\b",
            "evidence/a/b/c",
            "files/C:x",
            "files/NUL",
            "evidence/a./x",
        ] {
            assert!(!belongs(bad), "{bad}");
        }
    }
}
