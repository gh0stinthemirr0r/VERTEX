//! Log queries. The device runs each one as a job and hands out pages.

use crate::client::Client;
use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};
use ts_rs::TS;
use vertex_xml::NodeRef;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum LogKind {
    Traffic,
    Threat,
    Url,
    Wildfire,
    Decryption,
    GlobalProtect,
    UserId,
    System,
    Config,
}

impl LogKind {
    pub const ALL: [Self; 9] = [
        Self::Traffic,
        Self::Threat,
        Self::Url,
        Self::Wildfire,
        Self::Decryption,
        Self::GlobalProtect,
        Self::UserId,
        Self::System,
        Self::Config,
    ];

    pub fn tag(self) -> &'static str {
        match self {
            Self::Traffic => "traffic",
            Self::Threat => "threat",
            Self::Url => "url",
            Self::Wildfire => "wildfire",
            Self::Decryption => "decryption",
            Self::GlobalProtect => "globalprotect",
            Self::UserId => "userid",
            Self::System => "system",
            Self::Config => "config",
        }
    }

    pub fn parse(tag: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.tag() == tag)
    }

    /// Columns worth showing first.
    pub fn columns(self) -> &'static [&'static str] {
        match self {
            Self::Traffic => &[
                "receive_time",
                "action",
                "src",
                "dst",
                "dport",
                "app",
                "rule",
                "from",
                "to",
                "srcuser",
                "bytes",
                "session_end_reason",
            ],
            Self::Threat => {
                &["receive_time", "severity", "threatid", "action", "src", "dst", "app", "rule", "subtype"]
            }
            Self::Url => &["receive_time", "action", "category", "misc", "src", "dst", "rule", "srcuser"],
            Self::Wildfire => &["receive_time", "category", "misc", "filetype", "src", "dst", "app", "rule"],
            Self::Decryption => &["receive_time", "src", "dst", "sni", "tls_version", "error", "policy_name"],
            Self::GlobalProtect => {
                &["receive_time", "eventid", "status", "srcuser", "public_ip", "srcregion", "error"]
            }
            Self::UserId => &["receive_time", "ip", "user", "datasource", "subtype"],
            Self::System => &["receive_time", "severity", "subtype", "eventid", "opaque"],
            Self::Config => &["receive_time", "admin", "client", "cmd", "result", "path"],
        }
    }
}

/// Fields of one log record, in the device's own names.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
pub struct LogEntry(pub Vec<(String, String)>);

impl LogEntry {
    pub fn get(&self, field: &str) -> Option<&str> {
        self.0.iter().find(|(k, _)| k == field).map(|(_, v)| v.as_str())
    }

    pub fn number(&self, field: &str) -> u64 {
        self.get(field).and_then(|v| v.parse().ok()).unwrap_or(0)
    }

    fn parse(entry: NodeRef<'_>) -> Self {
        let fields = entry.children().filter(|c| !c.has_children() && !c.text().is_empty());
        Self(fields.map(|c| (c.tag().to_owned(), c.text().to_owned())).collect())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct LogQuery {
    pub kind: LogKind,
    /// The device's filter language, such as `( addr.src in 10.1.1.1 )`.
    pub filter: String,
    /// Records wanted, newest first. A device returns at most 5000 at a time.
    pub limit: u32,
    /// Newest records to pass over.
    #[serde(default)]
    pub skip: u32,
}

/// What a search in a log brought.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct LogPage {
    pub entries: Vec<LogEntry>,
    /// Whether the device had enough time to search all of it.
    pub complete: bool,
}

impl Client {
    pub async fn logs(&self, query: &LogQuery) -> Result<Vec<LogEntry>> {
        const PATIENCE: Duration = Duration::from_secs(90);
        let page = self.search_log(query, false, PATIENCE).await?;
        if page.complete {
            return Ok(page.entries);
        }
        Err(Error::Timeout { host: self.endpoint().to_string(), seconds: PATIENCE.as_secs() })
    }

    /// Searches a log from its newest entry, or from its oldest. For something
    /// rare a device goes through all of it, which can take minutes. What it
    /// has found when `patience` ends counts.
    ///
    /// Nothing says whether Panorama passes this on to a firewall. One that does
    /// not answers with the entries of all its firewalls, which would be wrong
    /// without a word. It is then asked for those of this one.
    pub async fn search_log(
        &self,
        query: &LogQuery,
        oldest_first: bool,
        patience: Duration,
    ) -> Result<LogPage> {
        let Some(serial) = self.target() else {
            return self.ask_log(query, oldest_first, patience).await;
        };
        let foreign = |e: &LogEntry| e.get("serial").is_some_and(|s| !s.is_empty() && s != serial);
        if !self.inner.collected.load(Ordering::Relaxed) {
            match self.ask_log(query, oldest_first, patience).await {
                Ok(page) if !page.entries.iter().any(foreign) => return Ok(page),
                Ok(_) => self.inner.collected.store(true, Ordering::Relaxed),
                // It may only refuse to pass it on, or have nobody to pass it
                // on to. It has what the firewall sent before.
                Err(Error::Device { .. } | Error::Away { .. }) => {}
                Err(e) => return Err(e),
            }
        }
        let own = format!("( serial eq {serial} )");
        let filter = match query.filter.trim() {
            "" => own,
            more => format!("{own} and ( {more} )"),
        };
        let panorama = Self { inner: self.inner.clone(), target: None };
        let query = LogQuery { filter, ..query.clone() };
        let mut page = panorama.ask_log(&query, oldest_first, patience).await?;
        page.entries.retain(|e| !foreign(e));
        Ok(page)
    }

    async fn ask_log(&self, query: &LogQuery, oldest_first: bool, patience: Duration) -> Result<LogPage> {
        let (count, skip) = (query.limit.clamp(1, 5000).to_string(), query.skip.to_string());
        let mut form = vec![
            ("type", "log"),
            ("log-type", query.kind.tag()),
            ("nlogs", count.as_str()),
            ("skip", skip.as_str()),
            ("dir", if oldest_first { "forward" } else { "backward" }),
        ];
        if !query.filter.trim().is_empty() {
            form.push(("query", query.filter.trim()));
        }
        let started = self.send(&form, true).await?;
        let job: u64 = started
            .result()
            .parse_at("job")
            .ok_or_else(|| Error::Malformed("no log job was started".into()))?;
        let id = job.to_string();
        let until = Instant::now() + patience;
        let mut pause = Duration::from_millis(150);
        let page = loop {
            let reply = self.send(&[("type", "log"), ("action", "get"), ("job-id", &id)], true).await?;
            let result = reply.result();
            let complete = result.text_at("job/status") == Some("FIN");
            if complete || Instant::now() >= until {
                let list = result.at("log/logs");
                let entries = list.into_iter().flat_map(|l| l.entries()).map(LogEntry::parse).collect();
                break LogPage { entries, complete };
            }
            tokio::time::sleep(pause).await;
            pause = (pause * 3 / 2).min(Duration::from_secs(2));
        };
        // Finished queries occupy a slot until they are dismissed.
        let _ = self.send(&[("type", "log"), ("action", "finish"), ("job-id", &id)], true).await;
        Ok(page)
    }
}
