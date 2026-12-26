//! Devices as they are now: facts, health, logs, sessions and commands.

use super::{Nothing, today};
use crate::app::Call;
use crate::fault::{Fault, FaultKind, Result};
use crate::links::{SourceKind, new_id};
use futures::StreamExt;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vertex_diag::{CommandInfo, Difference, Facts, Health, Output, Part, Release, command_reference};
use vertex_panos::logs::{LogEntry, LogKind, LogQuery};
use vertex_panos::read::SessionState;
use vertex_store::now;

/// Firewalls asked at the same time.
const AT_ONCE: usize = 12;

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct FactsRequest {
    pub source: String,
    /// Everything when absent.
    #[serde(default)]
    pub parts: Option<Vec<Part>>,
}

pub async fn facts(call: &Call, q: FactsRequest) -> Result<Facts> {
    let panorama = call.source(&q.source)?.kind == SourceKind::Panorama;
    let all = if panorama { Part::PANORAMA } else { Part::ALL };
    let parts = q.parts.unwrap_or_else(|| all.to_vec());
    let client = call.client(&q.source)?;
    let facts = vertex_diag::capture(&client, &parts).await;
    // Every single question failing means the device is not there.
    let fault = (facts.missing.len() >= parts.len() && !parts.is_empty()).then(|| {
        let why = facts.missing.values().next().cloned().unwrap_or_default();
        Fault::new(FaultKind::Unreachable, why)
    });
    call.note_state(&q.source, fault.as_ref());
    fault.map_or(Ok(facts), Err)
}

/// One device, examined.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DeviceCheck {
    pub source: String,
    pub name: String,
    pub facts: Option<Facts>,
    pub health: Vec<Health>,
    /// How long this PAN-OS release is looked after.
    pub release: Option<Release>,
    pub problem: Option<String>,
}

async fn examine(call: &Call, source: String) -> DeviceCheck {
    let name = call.source(&source).map_or_else(|_| source.clone(), |s| s.name);
    match facts(call, FactsRequest { source: source.clone(), parts: None }).await {
        Ok(f) => {
            let health = vertex_diag::check(&f, today());
            let release = f.info.as_ref().and_then(|i| vertex_diag::release(&i.version)).cloned();
            DeviceCheck { source, name, facts: Some(f), health, release, problem: None }
        }
        Err(e) => DeviceCheck {
            source,
            name,
            facts: None,
            health: Vec::new(),
            release: None,
            problem: Some(e.message),
        },
    }
}

pub async fn health(call: &Call, source: String) -> Result<DeviceCheck> {
    call.source(&source)?;
    Ok(examine(call, source).await)
}

/// Examines many devices. Each is delivered as soon as it has answered.
pub async fn check_fleet(call: &Call, sources: Vec<String>) -> Result<Vec<DeviceCheck>> {
    let total = sources.len();
    let mut work =
        futures::stream::iter(sources.into_iter().map(|s| examine(call, s))).buffer_unordered(AT_ONCE);
    let mut out = Vec::with_capacity(total);
    while let Some(d) = work.next().await {
        call.item(&d);
        call.progress(out.len() + 1, Some(total), d.name.clone());
        out.push(d);
    }
    Ok(out)
}

// -------------------------------------------------------- before and after ---

/// Facts somebody kept, for example before maintenance.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Keepsake {
    pub id: String,
    pub source: String,
    pub name: String,
    pub label: String,
    pub at: i64,
    pub facts: Facts,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct KeepRequest {
    pub source: String,
    pub label: String,
}

pub async fn keep(call: &Call, q: KeepRequest) -> Result<Keepsake> {
    let s = call.source(&q.source)?;
    let facts = facts(call, FactsRequest { source: q.source, parts: None }).await?;
    let k = Keepsake { id: new_id("k"), source: s.id, name: s.name, label: q.label, at: now(), facts };
    call.store.put("facts", &k.id, &k)?;
    Ok(k)
}

pub async fn kept(call: &Call, source: Option<String>) -> Result<Vec<Keepsake>> {
    let mut all: Vec<Keepsake> = call.store.all("facts")?;
    all.retain(|k| source.as_ref().is_none_or(|s| *s == k.source));
    all.sort_by_key(|k| std::cmp::Reverse(k.at));
    Ok(all)
}

pub async fn drop_kept(call: &Call, id: String) -> Result<Nothing> {
    call.store.remove("facts", &id)?;
    Ok(Nothing {})
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct CompareFacts {
    pub before: String,
    /// Another one that was kept, or the device as it is now.
    #[serde(default)]
    pub after: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ComparedFacts {
    pub before: Keepsake,
    pub after: Keepsake,
    pub differences: Vec<Difference>,
}

pub async fn compare_kept(call: &Call, q: CompareFacts) -> Result<ComparedFacts> {
    let get = |id: &str| -> Result<Keepsake> {
        call.store.get("facts", id)?.ok_or_else(|| Fault::missing("These facts are not kept any more"))
    };
    let before = get(&q.before)?;
    let after = match &q.after {
        Some(id) => get(id)?,
        None => {
            let facts = facts(call, FactsRequest { source: before.source.clone(), parts: None }).await?;
            Keepsake { id: String::new(), label: "Now".into(), at: facts.at, facts, ..before.clone() }
        }
    };
    let differences = vertex_diag::compare(&before.facts, &after.facts);
    Ok(ComparedFacts { before, after, differences })
}

// -------------------------------------------------------------------- logs ---

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LogRequest {
    pub source: String,
    pub query: LogQuery,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LogPage {
    pub entries: Vec<LogEntry>,
    /// Columns worth showing first.
    pub columns: Vec<String>,
    /// Whether there are probably older ones.
    pub more: bool,
}

pub async fn logs(call: &Call, q: LogRequest) -> Result<LogPage> {
    let entries = call.ask(&q.source, async |c| c.logs(&q.query).await).await?;
    let columns = q.query.kind.columns().iter().map(|c| (*c).to_owned()).collect();
    let more = entries.len() as u32 >= q.query.limit;
    Ok(LogPage { entries, columns, more })
}

pub async fn log_kinds(_: &Call, _: Nothing) -> Result<Vec<LogKind>> {
    Ok(LogKind::ALL.to_vec())
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SessionRequest {
    pub source: String,
    /// Name and value of each condition, such as `source` and an address.
    pub filter: Vec<(String, String)>,
}

pub async fn sessions(call: &Call, q: SessionRequest) -> Result<Vec<SessionState>> {
    const KNOWN: &[&str] = &[
        "source",
        "destination",
        "source-port",
        "destination-port",
        "application",
        "protocol",
        "from",
        "to",
        "rule",
        "nat-rule",
        "state",
        "type",
        "min-kb",
        "ingress-interface",
        "egress-interface",
        "source-user",
    ];
    if let Some((bad, _)) = q.filter.iter().find(|(k, _)| !KNOWN.contains(&k.as_str())) {
        return Err(Fault::input(format!("Sessions cannot be filtered by ‘{bad}’")));
    }
    let filter: Vec<(&str, &str)> = q.filter.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    call.ask(&q.source, async |c| c.sessions(&filter).await).await
}

// ---------------------------------------------------------------- commands ---

pub async fn commands(_: &Call, _: Nothing) -> Result<Vec<CommandInfo>> {
    Ok(command_reference().to_vec())
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RunRequest {
    pub sources: Vec<String>,
    pub commands: Vec<String>,
}

/// What a device printed.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Printout {
    pub source: String,
    pub name: String,
    pub outputs: Vec<Output>,
    pub problem: Option<String>,
}

async fn printout(call: &Call, source: String, commands: &[String]) -> Printout {
    let name = call.source(&source).map_or_else(|_| source.clone(), |s| s.name);
    let client = match call.client(&source) {
        Ok(c) => c,
        Err(e) => return Printout { source, name, outputs: Vec::new(), problem: Some(e.message) },
    };
    let mut outputs = Vec::with_capacity(commands.len());
    for c in commands {
        let out = vertex_diag::run_command(&client, c).await;
        if !vertex_panos::is_read_only(&vertex_panos::cli_to_xml(c)) && !out.console {
            call.record("command.run", &call.label_of(&source), c, out.error.as_deref().unwrap_or("ok"));
        }
        outputs.push(out);
    }
    Printout { source, name, outputs, problem: None }
}

/// Runs commands on one or many devices.
pub async fn run(call: &Call, q: RunRequest) -> Result<Vec<Printout>> {
    let commands: Vec<String> =
        q.commands.iter().map(|c| c.trim().to_owned()).filter(|c| !c.is_empty()).collect();
    if commands.is_empty() || q.sources.is_empty() {
        return Err(Fault::input("Choose at least one device and one command"));
    }
    let total = q.sources.len();
    let all = q.sources.into_iter().map(|s| printout(call, s, &commands));
    let mut work = futures::stream::iter(all).buffer_unordered(AT_ONCE);
    let mut out = Vec::with_capacity(total);
    while let Some(p) = work.next().await {
        call.item(&p);
        call.progress(out.len() + 1, Some(total), p.name.clone());
        out.push(p);
    }
    Ok(out)
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RawRequest {
    pub source: String,
    /// Names and values as the API takes them, without the key.
    pub form: Vec<(String, String)>,
    /// Somebody has agreed that it may change something.
    #[serde(default)]
    pub agreed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct RawReply {
    pub xml: String,
    pub milliseconds: f64,
}

/// A request to the XML API exactly as given.
pub async fn raw(call: &Call, q: RawRequest) -> Result<RawReply> {
    if q.form.iter().any(|(k, _)| matches!(k.as_str(), "key" | "password")) {
        return Err(Fault::input("Leave the key out. It is added on the way."));
    }
    let form: Vec<(&str, &str)> = q.form.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    let reads = vertex_panos::only_reads(&form);
    if !reads && !q.agreed {
        return Err(Fault::new(FaultKind::Unconfirmed, "This can change something on the device"));
    }
    let _turn = if reads { None } else { Some(call.turn(&q.source)?) };
    let begun = std::time::Instant::now();
    let reply = call.ask(&q.source, async |c| c.raw(&form).await).await;
    if !reads {
        let of = |k: &str| form.iter().find(|(n, _)| *n == k).map(|(_, v)| *v).unwrap_or_default();
        let what = format!("{} {} {}{}", of("type"), of("action"), of("xpath"), of("cmd"));
        call.record(
            "api.raw",
            &call.label_of(&q.source),
            &what,
            &reply.as_ref().map_or_else(ToString::to_string, |_| "ok".into()),
        );
    }
    Ok(RawReply { xml: reply?.doc().root().to_xml(), milliseconds: begun.elapsed().as_secs_f64() * 1000.0 })
}

/// What a command line becomes when it is sent through the API.
pub async fn translate(_: &Call, line: String) -> Result<String> {
    let known = command_reference().iter().find(|c| c.command == line.trim()).and_then(|c| c.xml.clone());
    Ok(known.unwrap_or_else(|| vertex_panos::cli_to_xml(&line)))
}
