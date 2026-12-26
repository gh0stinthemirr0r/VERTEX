//! Finding out what is wrong: guided procedures, support files and packet
//! captures.

use super::{FileIn, Nothing};
use crate::app::Call;
use crate::backup::Partial;
use crate::fault::{Fault, Result};
use crate::links::{ImportedFile, Source, new_id};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Arc;
use ts_rs::TS;
use vertex_diag::{
    Bundle, BundleFile, Conclusion, CounterInfo, Facts, FoundLines, Health, Runbook, StepResult,
    conclude as weigh, counters as known, run_step, runbook, runbooks as every,
};
use vertex_panos::JobStatus;
use vertex_store::now;
use vertex_tools::capture::{
    Capture, CaptureSummary, Conversation, PacketDetail, PacketPage, Stage, StageReport, compare_stages,
};

// ---------------------------------------------------------------- runbooks ---

pub async fn runbooks(_: &Call, _: Nothing) -> Result<Vec<Runbook>> {
    Ok(every().to_vec())
}

pub async fn counters(_: &Call, _: Nothing) -> Result<Vec<CounterInfo>> {
    Ok(known().to_vec())
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StepRequest {
    /// One name for the whole run, so that nothing is asked twice.
    pub run: String,
    pub source: String,
    pub runbook: String,
    pub step: u32,
    pub inputs: BTreeMap<String, String>,
}

fn find(id: &str) -> Result<&'static Runbook> {
    runbook(id).ok_or_else(|| Fault::missing(format!("There is no procedure called ‘{id}’")))
}

pub async fn step(call: &Call, q: StepRequest) -> Result<StepResult> {
    let book = find(&q.runbook)?;
    if q.step == 0 {
        let missing: Vec<&str> = book
            .inputs
            .iter()
            .filter(|i| !i.optional && q.inputs.get(&i.id).is_none_or(|v| v.trim().is_empty()))
            .map(|i| i.label.as_str())
            .collect();
        if !missing.is_empty() {
            return Err(Fault::input(format!("Fill in first: {}", missing.join(", "))));
        }
    }
    let client = call.client(&q.source)?;
    let known = {
        let mut runs = call.desk.procedures.lock().await;
        // Runs somebody walked away from must not pile up.
        if runs.len() > 50 {
            let old = now() - 6 * vertex_signal::HOUR;
            runs.retain(|_, f| f.at > old);
        }
        runs.remove(&q.run)
    };
    // The first step starts from the present, not from an earlier run.
    let mut facts: Facts = known.filter(|_| q.step > 0).unwrap_or_default();
    let done = run_step(&client, book, q.step as usize, &q.inputs, &mut facts).await;
    call.desk.procedures.lock().await.insert(q.run, facts);
    done.ok_or_else(|| Fault::input("This procedure has no such step"))
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ConcludeRequest {
    pub runbook: String,
    pub results: Vec<StepResult>,
}

pub async fn conclude(_: &Call, q: ConcludeRequest) -> Result<Conclusion> {
    Ok(weigh(find(&q.runbook)?, &q.results))
}

// ----------------------------------------------------------- support files ---

/// A tech-support file, opened.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BundleInfo {
    pub source: String,
    pub hostname: String,
    pub model: String,
    pub version: String,
    pub serial: String,
    pub commands: Vec<String>,
    pub files: Vec<BundleFile>,
    pub has_configuration: bool,
}

fn bundle(call: &Call, source: &str) -> Result<Arc<Bundle>> {
    if let Some(b) = call.desk.bundles.lock().get(source) {
        return Ok(b.clone());
    }
    let file: Option<ImportedFile> = call.store.get("file", source)?;
    let place = file.filter(|f| f.bundle).and_then(|f| f.place(&call.folder));
    let place = place.ok_or_else(|| Fault::missing("This is not a tech-support file"))?;
    let read = Bundle::read(std::fs::File::open(&place)?).map_err(|e| Fault::input(e.to_string()))?;
    let b = Arc::new(read);
    call.desk.bundles.lock().insert(source.to_owned(), b.clone());
    Ok(b)
}

/// Runs `f` on a support file, away from the threads that answer windows.
async fn in_bundle<R: Send + 'static>(
    call: &Call,
    source: String,
    f: impl FnOnce(&Bundle) -> Result<R> + Send + 'static,
) -> Result<R> {
    let own = call.clone();
    call.work(move || f(&*bundle(&own, &source)?)).await
}

pub async fn open_bundle(call: &Call, source: String) -> Result<BundleInfo> {
    let id = source.clone();
    in_bundle(call, source, move |b| {
        let get = |n: &str| b.info(n).unwrap_or_default().to_owned();
        let mut commands: Vec<String> = b.commands().map(str::to_owned).collect();
        commands.dedup();
        Ok(BundleInfo {
            source: id,
            hostname: get("hostname"),
            model: get("model"),
            version: get("sw-version"),
            serial: get("serial"),
            commands,
            files: b.files().cloned().collect(),
            has_configuration: b.configuration().is_some(),
        })
    })
    .await
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct BundleText {
    pub source: String,
    /// One of the two.
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub path: Option<String>,
    /// Lines to pass over, and lines wanted.
    pub offset: u32,
    pub limit: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TextPart {
    pub lines: Vec<String>,
    pub total: u32,
}

pub async fn bundle_text(call: &Call, q: BundleText) -> Result<TextPart> {
    in_bundle(call, q.source.clone(), move |b| {
        let text = match (&q.command, &q.path) {
            (Some(c), _) => b.output(c),
            (None, Some(p)) => b.text(p),
            (None, None) => None,
        };
        let text = text.ok_or_else(|| Fault::missing("The support file does not contain this"))?;
        let lines = text.lines().skip(q.offset as usize).take(q.limit.min(5000) as usize);
        Ok(TextPart { lines: lines.map(str::to_owned).collect(), total: text.lines().count() as u32 })
    })
    .await
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BundleSearch {
    pub source: String,
    /// A regular expression.
    pub pattern: String,
    /// Only files with this in their path.
    pub within: String,
}

pub async fn search_bundle(call: &Call, q: BundleSearch) -> Result<FoundLines> {
    in_bundle(call, q.source.clone(), move |b| {
        b.search(&q.pattern, &q.within).map_err(|e| Fault::input(format!("The pattern cannot be read: {e}")))
    })
    .await
}

/// What the support file says about the health of the firewall.
pub async fn bundle_health(call: &Call, source: String) -> Result<Vec<Health>> {
    in_bundle(call, source, |b| {
        let facts = vertex_diag::from_bundle(b);
        Ok(vertex_diag::check(&facts, super::today()))
    })
    .await
}

/// Has a firewall make a tech-support file, fetches it and opens it.
pub async fn fetch_bundle(call: &Call, source: String) -> Result<Source> {
    let from = call.source(&source)?;
    let client = call.client(&source)?;
    let _busy = call.app.busy(format!("The tech-support file of {} is being fetched", from.name));
    let folder = call.folder.join("files");
    std::fs::create_dir_all(&folder)?;
    let partial = Partial(folder.join(format!("{}.part", new_id("f"))));
    let mut file = std::fs::File::create(&partial.0)?;
    let made = |job: &JobStatus| {
        call.progress(usize::from(job.progress), Some(100), format!("{} collects", from.name));
    };
    let sent = |done: u64, size: Option<u64>| {
        call.progress(done as usize, size.map(|s| s as usize), "bytes");
    };
    let done = client.support_file(&mut file, made, sent).await;
    drop(file);
    call.record("support.fetch", &from.label(), "", if done.is_ok() { "ok" } else { "failed" });
    done?;
    let name = format!("{} {} tech-support.tgz", from.name, super::today());
    super::sources::add_file(call, name, from.lab, move || Ok(std::fs::read(&partial.0)?)).await
}

// ---------------------------------------------------------------- captures ---

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OpenCapture {
    pub id: String,
    pub name: String,
    /// It was made by a simulated device.
    pub lab: bool,
    pub summary: CaptureSummary,
}

fn capture(call: &Call, id: &str) -> Result<Arc<Capture>> {
    let found = call.desk.captures.lock().get(id).cloned();
    found.ok_or_else(|| Fault::missing("This capture is not open any more"))
}

pub async fn open_capture(call: &Call, file: FileIn) -> Result<OpenCapture> {
    keep_capture(call, file.name(), false, move || file.read()).await
}

/// Names of the captures on a firewall.
pub async fn remote_captures(call: &Call, source: String) -> Result<Vec<String>> {
    Ok(call.client(&source)?.captures().await?)
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RemoteCapture {
    pub source: String,
    pub name: String,
}

pub async fn fetch_capture(call: &Call, q: RemoteCapture) -> Result<OpenCapture> {
    let from = call.source(&q.source)?;
    let bytes = call.client(&q.source)?.capture(&q.name).await?;
    keep_capture(call, format!("{} {}", from.name, q.name), from.lab, move || Ok(bytes)).await
}

async fn keep_capture(
    call: &Call,
    name: String,
    lab: bool,
    bytes: impl FnOnce() -> Result<Vec<u8>> + Send + 'static,
) -> Result<OpenCapture> {
    let app = call.app.clone();
    call.work(move || {
        let read = Capture::read(bytes()?).map_err(|e| Fault::from(e).about(&name))?;
        let summary = read.summary();
        let id = new_id("p");
        app.desk.captures.lock().insert(id.clone(), Arc::new(read));
        Ok(OpenCapture { id, name, lab, summary })
    })
    .await
}

pub async fn close_capture(call: &Call, id: String) -> Result<Nothing> {
    call.desk.captures.lock().remove(&id);
    Ok(Nothing {})
}

pub async fn conversations(call: &Call, id: String) -> Result<Vec<Conversation>> {
    Ok(capture(call, &id)?.conversations().to_vec())
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PacketQuery {
    pub id: String,
    pub filter: String,
    pub offset: u32,
    pub limit: u32,
}

pub async fn packets(call: &Call, q: PacketQuery) -> Result<PacketPage> {
    let c = capture(call, &q.id)?;
    call.work(move || Ok(c.packets(&q.filter, q.offset as usize, q.limit.min(2000) as usize)?)).await
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct OnePacket {
    pub id: String,
    pub number: u32,
}

pub async fn packet(call: &Call, q: OnePacket) -> Result<PacketDetail> {
    capture(call, &q.id)?.packet(q.number).ok_or_else(|| Fault::missing("There is no such packet"))
}

/// What both sides of a conversation said. `true` for the client.
pub async fn stream(call: &Call, q: OnePacket) -> Result<Vec<(bool, String)>> {
    let c = capture(call, &q.id)?;
    call.work(move || Ok(c.stream(q.number, 200_000))).await
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct StageFile {
    pub stage: Stage,
    pub id: String,
}

/// Follows packets through the four stages a firewall can capture at.
pub async fn stages(call: &Call, files: Vec<StageFile>) -> Result<StageReport> {
    let open: Vec<(Stage, Arc<Capture>)> =
        files.iter().map(|f| Ok((f.stage, capture(call, &f.id)?))).collect::<Result<_>>()?;
    call.work(move || {
        let list: Vec<(Stage, &Capture)> = open.iter().map(|(s, c)| (*s, &**c)).collect();
        Ok(compare_stages(&list))
    })
    .await
}
