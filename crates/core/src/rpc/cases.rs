//! Cases: what was found out about a problem, step by step.

use super::{FileIn, FileOut, Nothing};
use crate::app::Call;
use crate::events::AppEvent;
use crate::fault::{Fault, FaultKind, Result};
use crate::links::new_id;
use aws_lc_rs::digest;
use serde::{Deserialize, Serialize};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use ts_rs::TS;
use vertex_store::now;
use vertex_term::dropbox::safe_name;

/// One step of an investigation.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct CaseItem {
    pub at: i64,
    /// What kind of view it came from, such as `trace` or `alert`.
    pub kind: String,
    pub title: String,
    /// What it showed, in words.
    pub text: String,
    /// Something somebody wrote down about it.
    pub note: String,
    /// Where it can be opened again.
    pub link: String,
    /// It was seen on a simulated device.
    #[serde(default)]
    pub lab: bool,
    /// The file that is kept, for a step that is one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub file: Option<KeptFile>,
}

/// A copy of a file that is kept with a case, such as a capture.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct KeptFile {
    pub name: String,
    #[ts(type = "number")]
    pub bytes: u64,
    /// SHA-256 of the contents, which are checked against it at every use.
    pub sha256: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum CaseState {
    Open,
    Solved,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Case {
    /// Empty for a new one.
    pub id: String,
    pub title: String,
    /// The number it has elsewhere, such as in a ticket system.
    pub reference: String,
    /// Who reported it, or who else works on it.
    #[serde(default)]
    pub contact: String,
    pub state: CaseState,
    pub summary: String,
    pub created_at: i64,
    pub changed_at: i64,
    pub items: Vec<CaseItem>,
}

pub async fn list(call: &Call, _: Nothing) -> Result<Vec<Case>> {
    let mut all: Vec<Case> = call.store.all("case")?;
    all.sort_by_key(|c| std::cmp::Reverse(c.changed_at));
    Ok(all)
}

pub async fn get(call: &Call, id: String) -> Result<Case> {
    call.store.get("case", &id)?.ok_or_else(|| Fault::missing("This case does not exist any more"))
}

/// Saves what somebody has edited, unless it was changed elsewhere since they
/// read it.
pub async fn save(call: &Call, case: Case) -> Result<Case> {
    let _alone = call.desk.cases.lock().await;
    if !case.id.is_empty() && get(call, case.id.clone()).await?.changed_at != case.changed_at {
        return Err(Fault::new(FaultKind::Outdated, "This case was changed elsewhere in the meantime"));
    }
    write(call, case)
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct AddSteps {
    pub case: String,
    pub items: Vec<CaseItem>,
}

pub async fn add(call: &Call, q: AddSteps) -> Result<Case> {
    let _alone = call.desk.cases.lock().await;
    let mut case = get(call, q.case).await?;
    for i in q.items {
        if i.link.is_empty() || case.items.iter().all(|k| k.link != i.link) {
            case.items.push(i);
        }
    }
    write(call, case)
}

/// The lock of the desk has to be held.
fn write(call: &Call, mut case: Case) -> Result<Case> {
    if case.title.trim().is_empty() {
        return Err(Fault::input("Give the case a title"));
    }
    let before = call.store.get::<Case>("case", &case.id)?;
    // Every version has a time of its own.
    case.changed_at = now().max(before.as_ref().map_or(0, |b| b.changed_at + 1));
    case.items.sort_by_key(|i| i.at);
    if case.id.is_empty() {
        case.id = new_id("e");
        case.created_at = case.changed_at;
    }
    let mut text = format!("{} {} {}\n", case.reference, case.contact, case.summary);
    for i in &case.items {
        text.push_str(&format!("{}\n{}\n{}\n", i.title, i.text, i.note));
    }
    call.store.put_searchable("case", &case.id, &case, &case.title, &text)?;
    if let Some(b) = before {
        forget(call, &b)?;
    }
    call.tell(AppEvent::Cases { id: case.id.clone(), changed_at: Some(case.changed_at) });
    Ok(case)
}

pub async fn remove(call: &Call, id: String) -> Result<Nothing> {
    let _alone = call.desk.cases.lock().await;
    let case = get(call, id.clone()).await?;
    call.store.remove("case", &id)?;
    forget(call, &case)?;
    call.record("case.remove", &case.title, "", "ok");
    call.tell(AppEvent::Cases { id, changed_at: None });
    Ok(Nothing {})
}

// ---------------------------------------------------------------- evidence ---

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Attach {
    pub case: String,
    pub file: FileIn,
}

pub async fn attach(call: &Call, q: Attach) -> Result<Case> {
    // Before anything is copied for a case that is not there.
    get(call, q.case.clone()).await?;
    let folder = call.folder.join("evidence");
    let file = call.work(move || keep(&folder, &q.file)).await?;
    let _alone = call.desk.cases.lock().await;
    let mut case = get(call, q.case).await?;
    call.record("case.attach", &case.title, &format!("{} (SHA-256 {})", file.name, file.sha256), "ok");
    case.items.push(CaseItem {
        at: now(),
        kind: "file".into(),
        title: file.name.clone(),
        text: String::new(),
        note: String::new(),
        link: String::new(),
        lab: false,
        file: Some(file),
    });
    write(call, case)
}

pub async fn open_file(call: &Call, e: KeptFile) -> Result<FileIn> {
    let folder = call.folder.join("evidence");
    let path = call.work(move || proven(&folder, &e)).await?;
    Ok(FileIn::Path { path: path.display().to_string() })
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct SaveKeptFile {
    pub file: KeptFile,
    /// Sent back to the window if absent.
    #[serde(default)]
    pub path: Option<String>,
}

pub async fn save_file(call: &Call, q: SaveKeptFile) -> Result<FileOut> {
    let folder = call.folder.join("evidence");
    call.work(move || {
        let from = proven(&folder, &q.file)?;
        let Some(to) = q.path else {
            return FileOut::give(q.file.name, &fs::read(from)?, None);
        };
        fs::copy(from, &to).map_err(|e| Fault::from(e).about(&to))?;
        Ok(FileOut { name: q.file.name, path: Some(to), data: None, size: q.file.bytes as u32 })
    })
    .await
}

/// Where the copy is. Files with the same contents and name are kept once.
fn place(folder: &Path, e: &KeptFile) -> Result<PathBuf> {
    let known = e.sha256.len() == 64 && e.sha256.bytes().all(|b| b.is_ascii_hexdigit());
    match (known, safe_name(&e.name)) {
        // Half of it is enough for a name, and paths have to stay short.
        (true, Some(name)) if name == e.name => Ok(folder.join(e.sha256.split_at(32).0).join(name)),
        _ => Err(Fault::input("This is not a file that was kept here")),
    }
}

fn keep(folder: &Path, file: &FileIn) -> Result<KeptFile> {
    let name = safe_name(&file.name()).unwrap_or_else(|| "file".into());
    fs::create_dir_all(folder)?;
    let part = folder.join(format!("{}.part", new_id("p")));
    let kept = (|| {
        let mut from: Box<dyn Read> = match file {
            FileIn::Path { path } => Box::new(File::open(path).map_err(|e| Fault::from(e).about(path))?),
            FileIn::Data { .. } => Box::new(io::Cursor::new(file.read()?)),
        };
        let mut to = File::create(&part)?;
        let (bytes, sha256) = copy(&mut from, &mut to)?;
        to.sync_all()?;
        drop(to);
        let e = KeptFile { name, bytes, sha256 };
        let place = place(folder, &e)?;
        if let Some(parent) = place.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::rename(&part, &place)?;
        Ok(e)
    })();
    if part.exists() {
        let _ = fs::remove_file(&part);
    }
    kept
}

/// The place of the copy, if it is still what was put there.
fn proven(folder: &Path, e: &KeptFile) -> Result<PathBuf> {
    let path = place(folder, e)?;
    let mut file = File::open(&path)
        .map_err(|x| Fault::from(x).about(format!("The kept copy of {} cannot be read", e.name)))?;
    let (_, sha256) = copy(&mut file, &mut io::sink())?;
    if sha256 != e.sha256 {
        let text = format!("The kept copy of {} is not what it was when it was put into the case", e.name);
        return Err(Fault::new(FaultKind::Changed, text));
    }
    Ok(path)
}

/// Copies everything and says how much it was, with its checksum.
fn copy(from: &mut dyn Read, to: &mut dyn Write) -> io::Result<(u64, String)> {
    let mut sum = digest::Context::new(&digest::SHA256);
    let mut piece = vec![0; 1 << 17];
    let mut bytes = 0;
    loop {
        let n = match from.read(&mut piece) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        sum.update(&piece[..n]);
        to.write_all(&piece[..n])?;
        bytes += n as u64;
    }
    Ok((bytes, hex::encode(sum.finish())))
}

/// Deletes copies that no case has any more.
fn forget(call: &Call, before: &Case) -> Result<()> {
    let files = |c: &Case| c.items.iter().filter_map(|i| i.file.clone()).collect::<Vec<_>>();
    let had = files(before);
    if had.is_empty() {
        return Ok(());
    }
    let still: Vec<KeptFile> = call.store.all::<Case>("case")?.iter().flat_map(files).collect();
    let folder = call.folder.join("evidence");
    for e in had.iter().filter(|e| !still.contains(e)) {
        let path = place(&folder, e)?;
        if let Err(x) = fs::remove_file(&path)
            && x.kind() != io::ErrorKind::NotFound
        {
            return Err(Fault::from(x).about(path.display()));
        }
        // Stays as long as another name with the same contents is in it.
        if let Some(parent) = path.parent() {
            let _ = fs::remove_dir(parent);
        }
    }
    Ok(())
}
