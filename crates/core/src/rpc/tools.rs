//! Tools that need no firewall.

use super::Nothing;
use crate::app::Call;
use crate::events::AppEvent;
use crate::fault::{Fault, Result};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;
use ts_rs::TS;
use vertex_tools::address::{NetworkInfo, Plan, SetInfo};
use vertex_tools::certificate::Bundle;
use vertex_tools::dns::{DnsAnswer, Question};
use vertex_tools::reach::{Hop, Reachability};
use vertex_tools::scan::{ScanRequest, ScanSummary};
use vertex_tools::snmp::{SnmpOverview, SnmpTarget, SnmpWalk};
use vertex_tools::syslog::{Listener, SyslogMessage, SyslogStatus};
use vertex_tools::tls::TlsReport;
use vertex_tools::{address, certificate, dns, reach, scan as ports, snmp, tls};

// --------------------------------------------------------------- addresses ---

pub async fn describe_network(_: &Call, text: String) -> Result<NetworkInfo> {
    Ok(address::describe(&text)?)
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SplitRequest {
    pub network: String,
    pub length: u8,
}

pub async fn split_network(_: &Call, q: SplitRequest) -> Result<Vec<String>> {
    Ok(address::split(&q.network, q.length)?)
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SetRequest {
    pub first: String,
    pub second: String,
}

pub async fn compare_sets(_: &Call, q: SetRequest) -> Result<SetInfo> {
    Ok(address::compare_sets(&q.first, &q.second)?)
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PlanRequest {
    pub network: String,
    /// Names and how many hosts each needs.
    pub wanted: Vec<(String, u32)>,
}

pub async fn plan_networks(_: &Call, q: PlanRequest) -> Result<Plan> {
    Ok(address::plan(&q.network, &q.wanted)?)
}

pub async fn aggregate(_: &Call, text: String) -> Result<Vec<String>> {
    Ok(address::aggregate(&text)?)
}

// ------------------------------------------------------------------- names ---

pub async fn ask_dns(_: &Call, q: Question) -> Result<DnsAnswer> {
    Ok(dns::ask(&q).await?)
}

pub async fn dns_servers(_: &Call, _: Nothing) -> Result<Vec<String>> {
    Ok(dns::system_servers().iter().map(ToString::to_string).collect())
}

/// The same question put to several servers.
pub async fn compare_dns(_: &Call, questions: Vec<Question>) -> Result<Vec<DnsOutcome>> {
    if questions.len() > 20 {
        return Err(Fault::input("At most 20 servers can be asked at once"));
    }
    Ok(futures::future::join_all(questions.into_iter().map(outcome)).await)
}

async fn outcome(q: Question) -> DnsOutcome {
    match dns::ask(&q).await {
        Ok(answer) => DnsOutcome { server: q.server, answer: Some(answer), problem: None },
        Err(e) => DnsOutcome { server: q.server, answer: None, problem: Some(e.to_string()) },
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct DnsOutcome {
    pub server: String,
    pub answer: Option<DnsAnswer>,
    pub problem: Option<String>,
}

// ------------------------------------------------------------ reachability ---

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(optional_fields)]
pub struct PingRequest {
    pub host: String,
    /// With a port, connections are timed instead of echo requests.
    #[serde(default)]
    pub port: Option<u16>,
    pub count: u32,
}

pub async fn ping(call: &Call, q: PingRequest) -> Result<Reachability> {
    let count = q.count.clamp(1, 1000);
    let each = |r: &reach::Reply| call.item(r);
    Ok(match q.port {
        Some(p) => reach::connect(&q.host, p, count, each).await?,
        None => reach::ping(&q.host, count, each).await?,
    })
}

pub async fn trace_route(call: &Call, host: String) -> Result<Vec<Hop>> {
    Ok(reach::trace(&host, 30, |h| call.item(h)).await?)
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WakeRequest {
    pub mac: String,
    pub broadcast: String,
}

pub async fn wake(_: &Call, q: WakeRequest) -> Result<Nothing> {
    reach::wake(&q.mac, &q.broadcast)?;
    Ok(Nothing {})
}

pub async fn scan(call: &Call, q: ScanRequest) -> Result<ScanSummary> {
    let summary = ports::scan(
        &q,
        |done, all| call.progress(done as usize, Some(all as usize), "ports"),
        |p| call.item(p),
    )
    .await?;
    call.record("tool.scan", &q.hosts, &format!("ports {}", q.ports), "ok");
    Ok(summary)
}

// ------------------------------------------------------------ certificates ---

/// Certificates in any of the usual forms, as text or Base64 of a file.
pub async fn read_certificates(call: &Call, file: super::FileIn) -> Result<Bundle> {
    call.work(move || Ok(certificate::read_bundle(&file.read()?, jiff::Timestamp::now())?)).await
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TlsRequest {
    pub host: String,
    pub port: u16,
    /// The name to ask for, when it is not the host.
    pub name: String,
    /// Try every version and cipher, which takes longer.
    pub versions: bool,
}

pub async fn inspect_tls(_: &Call, q: TlsRequest) -> Result<TlsReport> {
    Ok(tls::inspect(&q.host, q.port, &q.name, q.versions).await?)
}

// -------------------------------------------------------------------- SNMP ---

pub async fn snmp_overview(_: &Call, target: SnmpTarget) -> Result<SnmpOverview> {
    Ok(snmp::overview(&target).await?)
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct WalkRequest {
    pub target: SnmpTarget,
    pub root: String,
}

pub async fn snmp_walk(call: &Call, q: WalkRequest) -> Result<SnmpWalk> {
    Ok(snmp::walk(&q.target, &q.root, |n| call.progress(n, None, "values")).await?)
}

// ------------------------------------------------------------------ syslog ---

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SyslogStart {
    /// Where to listen, such as `0.0.0.0:514`.
    pub address: String,
    /// Messages to keep.
    pub keep: u32,
}

pub async fn syslog_start(call: &Call, q: SyslogStart) -> Result<SyslogStatus> {
    let address: SocketAddr = match q.address.trim().parse() {
        Ok(a) => a,
        Err(_) => {
            let port = q.address.trim().trim_start_matches(':').parse::<u16>();
            let port = port.map_err(|_| Fault::input("Write where to listen as 0.0.0.0:514"))?;
            SocketAddr::from(([0, 0, 0, 0], port))
        }
    };
    let mut slot = call.desk.syslog.lock().await;
    // The old one has to let go of the port first.
    slot.take();
    let listener = Listener::start(address, q.keep.clamp(100, 200_000) as usize).await?;
    let mut news = listener.watch();
    let app = Arc::downgrade(&call.app);
    tokio::spawn(async move {
        use tokio::sync::broadcast::error::RecvError;
        let mut beat = tokio::time::interval(Duration::from_millis(250));
        let mut waiting: Vec<Arc<SyslogMessage>> = Vec::new();
        loop {
            tokio::select! {
                m = news.recv() => match m {
                    // Windows get at most this many between two beats.
                    Ok(m) if waiting.len() < 500 => waiting.push(m),
                    Ok(_) | Err(RecvError::Lagged(_)) => {}
                    Err(RecvError::Closed) => return,
                },
                _ = beat.tick() => if !waiting.is_empty() {
                    let Some(app) = app.upgrade() else { return };
                    app.tell(AppEvent::Syslog { messages: std::mem::take(&mut waiting) });
                },
            }
        }
    });
    let status = listener.status();
    *slot = Some(listener);
    Ok(status)
}

pub async fn syslog_stop(call: &Call, _: Nothing) -> Result<Nothing> {
    call.desk.syslog.lock().await.take();
    Ok(Nothing {})
}

pub async fn syslog_status(call: &Call, _: Nothing) -> Result<Option<SyslogStatus>> {
    Ok(call.desk.syslog.lock().await.as_ref().map(Listener::status))
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SyslogQuery {
    pub search: String,
    pub kind: String,
    pub limit: u32,
}

pub async fn syslog_messages(call: &Call, q: SyslogQuery) -> Result<Vec<SyslogMessage>> {
    let slot = call.desk.syslog.lock().await;
    let found = slot.as_ref().map(|l| l.messages(&q.search, &q.kind, q.limit.min(5000) as usize));
    Ok(found.unwrap_or_default().iter().map(|m| (**m).clone()).collect())
}

pub async fn syslog_clear(call: &Call, _: Nothing) -> Result<Nothing> {
    if let Some(l) = call.desk.syslog.lock().await.as_ref() {
        l.clear();
    }
    Ok(Nothing {})
}
