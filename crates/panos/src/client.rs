//! One connection to one management interface.

use crate::command::{is_read_only, only_reads};
use crate::endpoint::Endpoint;
use crate::error::{Error, Result, why};
use crate::tls::{Fingerprint, Presented, Trust, client_config};
use secrecy::{ExposeSecret, SecretString};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::error::Error as _;
use std::fmt::Write;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};
use tokio::sync::{Mutex, Semaphore};
use ts_rs::TS;
use vertex_xml::{Doc, NodeRef};

/// How long what Panorama says about its connections is taken as it is.
const KNOWN: Duration = Duration::from_secs(30);

/// What a connection may do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Access {
    #[default]
    ReadOnly,
    /// Changes, commits and operational commands that act on the device.
    Full,
}

#[derive(Debug, Clone)]
pub struct Options {
    /// Longest silence before giving up.
    pub timeout: Duration,
    /// Requests in flight at once. The management plane is easily overloaded.
    pub concurrency: usize,
    pub access: Access,
    /// How long a device may be gone while a job of it is followed. The
    /// management plane can restart in that time.
    pub patience: Duration,
    /// Bytes an answer may have. No configuration is that large.
    pub most: usize,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(30),
            concurrency: 4,
            access: Access::ReadOnly,
            patience: Duration::from_secs(15 * 60),
            most: 256 << 20,
        }
    }
}

pub(crate) struct Inner {
    endpoint: Endpoint,
    url: String,
    http: reqwest::Client,
    key: Option<SecretString>,
    trust: Trust,
    seen: Arc<Presented>,
    gate: Semaphore,
    options: Options,
    /// Panorama answers questions about the log of a firewall with what it has
    /// collected from all of them.
    pub(crate) collected: AtomicBool,
    /// Firewalls Panorama has no connection to, by serial number, and when it
    /// said so.
    away: Mutex<Option<(Instant, HashMap<String, String>)>>,
}

/// A connection. Clones share it, including its limits.
#[derive(Clone)]
pub struct Client {
    pub(crate) inner: Arc<Inner>,
    /// Serial number of the firewall that Panorama passes requests on to.
    pub(crate) target: Option<Arc<str>>,
}

/// A successful answer.
#[derive(Clone)]
pub struct Reply {
    doc: Arc<Doc>,
}

impl Reply {
    pub fn doc(&self) -> &Arc<Doc> {
        &self.doc
    }

    /// The `<result>` element, or the whole answer when there is none.
    pub fn result(&self) -> NodeRef<'_> {
        let root = self.doc.root();
        root.child("result").unwrap_or(root)
    }

    /// The answer as text, for commands that print a report.
    pub fn text(&self) -> String {
        let r = self.result();
        if r.has_children() { r.inner_xml() } else { r.text().to_owned() }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct JobStatus {
    #[ts(type = "number")]
    pub id: u64,
    pub kind: String,
    pub user: String,
    pub queued: String,
    pub finished: Option<String>,
    /// It has ended, on every firewall it was for.
    pub done: bool,
    /// It has ended and went well, on every firewall it was for.
    pub ok: bool,
    /// `OK`, `FAIL` or `PEND`, as the device says it of the job as a whole.
    /// That a firewall refused what Panorama sent does not always show here.
    pub result: String,
    pub progress: u8,
    pub details: Vec<String>,
    /// The firewalls Panorama sent something to.
    pub devices: Vec<JobShare>,
}

/// How a job of Panorama went on one of the firewalls it was for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct JobShare {
    pub serial: String,
    pub name: String,
    /// `OK`, `FAIL` or `PEND`.
    pub result: String,
    pub details: Vec<String>,
}

impl JobShare {
    fn parse(e: NodeRef<'_>) -> Self {
        let text = |tag| e.text_at(tag).unwrap_or_default().trim().to_owned();
        let serial = Some(text("serial-no")).filter(|s| !s.is_empty());
        let serial = serial.or_else(|| e.name().map(str::to_owned)).unwrap_or_default();
        let mut details: Vec<String> = Vec::new();
        for d in e.child("details").into_iter().flat_map(|d| d.descend()).filter(|d| !d.has_children()) {
            let line = d.text().trim();
            if !line.is_empty() && !details.iter().any(|x| x == line) {
                details.push(line.to_owned());
            }
        }
        if details.is_empty() {
            details.extend(Some(text("status")).filter(|s| !s.is_empty()));
        }
        let name = Some(text("devicename")).filter(|s| !s.is_empty()).unwrap_or_else(|| serial.clone());
        Self { serial, name, result: text("result"), details }
    }

    fn told(&self) -> String {
        let why = match (self.details.is_empty(), self.result.as_str()) {
            (_, "PEND") => "no result yet".to_owned(),
            (true, "") => "no result".to_owned(),
            (true, result) => result.to_owned(),
            (false, _) => self.details.join(" "),
        };
        format!("{}: {why}", self.name)
    }
}

impl JobStatus {
    pub fn parse(job: NodeRef<'_>) -> Option<Self> {
        let text = |tag| job.text_at(tag).unwrap_or_default().to_owned();
        let lines = |tag: &str| -> Vec<String> {
            let node = job.child(tag);
            node.into_iter()
                .flat_map(|d| d.children())
                .map(|l| l.text().to_owned())
                .filter(|l| !l.is_empty())
                .collect()
        };
        let over = job.text_at("status") == Some("FIN");
        let mut details = lines("details");
        details.extend(lines("warnings"));
        let devices: Vec<JobShare> =
            job.child("devices").into_iter().flat_map(|d| d.entries()).map(JobShare::parse).collect();
        // Panorama can be done while a firewall is still busy.
        let done = over && devices.iter().all(|d| d.result != "PEND");
        let result = text("result");
        Some(Self {
            id: job.parse_at("id")?,
            kind: text("type"),
            user: text("user"),
            queued: text("tenq"),
            finished: job.text_at("tfin").filter(|_| over).map(str::to_owned),
            done,
            ok: done && result == "OK" && devices.iter().all(|d| d.result == "OK"),
            result,
            // A finished job reports a time here on some versions.
            progress: if over { 100 } else { job.parse_at("progress").unwrap_or(0) },
            details,
            devices,
        })
    }

    /// It has ended, and something went wrong.
    pub fn failed(&self) -> bool {
        self.done && (self.result == "FAIL" || self.devices.iter().any(|d| d.result == "FAIL"))
    }

    /// What it said, with the firewalls that did not take what was sent.
    pub fn told(&self) -> String {
        let left = self.devices.iter().filter(|d| d.result != "OK").map(JobShare::told);
        let all: Vec<String> = self.details.iter().cloned().chain(left).collect();
        all.join(" ")
    }
}

/// One step of a change to the candidate configuration.
#[derive(Debug, Clone, Copy, Default)]
pub struct Step<'a> {
    /// `set`, `edit`, `delete` or `move`.
    pub action: &'a str,
    pub xpath: &'a str,
    pub element: Option<&'a str>,
    /// For a move: `before`, `after`, `top` or `bottom`, and next to what.
    pub place: Option<&'a str>,
    pub other: Option<&'a str>,
}

/// Why several steps did not take place, and which one it was because of,
/// counted from zero.
#[derive(Debug)]
pub struct Refusal {
    pub step: Option<usize>,
    pub error: Error,
}

impl From<Error> for Refusal {
    fn from(error: Error) -> Self {
        Self { step: None, error }
    }
}

/// Steps as one request.
fn transaction(steps: &[Step<'_>]) -> String {
    let mut out = String::from("<multi-configure-request>");
    for (n, s) in steps.iter().enumerate() {
        let _ = write!(out, "<{} id=\"{}\" xpath=\"{}\"", s.action, n + 1, vertex_xml::escape(s.xpath));
        for (name, value) in [("where", s.place), ("dst", s.other)] {
            if let Some(v) = value {
                let _ = write!(out, " {name}=\"{}\"", vertex_xml::escape(v));
            }
        }
        let _ = write!(out, ">{}</{}>", s.element.unwrap_or_default(), s.action);
    }
    out.push_str("</multi-configure-request>");
    out
}

/// The first step that did not work, from the answers to each of them.
fn refusal(root: NodeRef<'_>, steps: &[Step<'_>]) -> Option<Refusal> {
    root.children().filter(|n| n.tag() == "response").enumerate().find_map(|(at, one)| {
        let code = one.attr("code").and_then(|c| c.parse().ok());
        // The device calls it a success when there was nothing to change.
        let nothing = code == Some(7);
        if one.attr("status") == Some("success") && !nothing {
            return None;
        }
        let step = one.attr("id").and_then(|i| i.parse::<usize>().ok()?.checked_sub(1)).unwrap_or(at);
        let text = message(one);
        let message = match steps.get(step) {
            Some(s) if nothing => format!("there is nothing at {}", s.xpath),
            _ if text.is_empty() => format!("error {}", code.unwrap_or_default()),
            _ => text,
        };
        Some(Refusal { step: Some(step), error: Error::Device { code, message } })
    })
}

impl Client {
    pub fn open(endpoint: Endpoint, trust: Trust, key: SecretString, options: Options) -> Result<Self> {
        Self::build(endpoint, trust, Some(key), options)
    }

    fn build(endpoint: Endpoint, trust: Trust, key: Option<SecretString>, options: Options) -> Result<Self> {
        let (tls, seen) = client_config(&trust)?;
        let http = reqwest::Client::builder()
            .tls_backend_preconfigured(tls)
            .https_only(true)
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .connect_timeout(options.timeout.min(Duration::from_secs(10)))
            .read_timeout(options.timeout)
            .pool_max_idle_per_host(options.concurrency)
            .user_agent(concat!("vertex/", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|e| Error::Malformed(e.to_string()))?;
        let host =
            if endpoint.host.contains(':') { format!("[{}]", endpoint.host) } else { endpoint.host.clone() };
        let inner = Inner {
            url: format!("https://{host}:{}/api/", endpoint.port),
            gate: Semaphore::new(options.concurrency.max(1)),
            endpoint,
            http,
            key,
            trust,
            seen,
            options,
            collected: AtomicBool::new(false),
            away: Mutex::new(None),
        };
        Ok(Self { inner: Arc::new(inner), target: None })
    }

    /// Trades a password for an API key.
    pub async fn keygen(
        endpoint: Endpoint,
        trust: Trust,
        user: &str,
        password: &SecretString,
        timeout: Duration,
    ) -> Result<SecretString> {
        let options = Options { timeout, ..Options::default() };
        let client = Self::build(endpoint, trust, None, options)?;
        let form = [("type", "keygen"), ("user", user), ("password", password.expose_secret())];
        let reply = client.send(&form, false).await?;
        let key = reply.result().text_at("key").map(|k| SecretString::from(k.to_owned()));
        key.ok_or_else(|| Error::Malformed("no key in the answer".into()))
    }

    /// The same connection, with requests passed on to a managed firewall.
    pub fn via(&self, serial: &str) -> Self {
        Self { inner: self.inner.clone(), target: Some(serial.into()) }
    }

    pub fn endpoint(&self) -> &Endpoint {
        &self.inner.endpoint
    }

    pub fn target(&self) -> Option<&str> {
        self.target.as_deref()
    }

    pub fn access(&self) -> Access {
        self.inner.options.access
    }

    fn may_change(&self) -> Result<()> {
        match self.inner.options.access {
            Access::Full => Ok(()),
            Access::ReadOnly => Err(Error::ReadOnly),
        }
    }

    // ------------------------------------------------------------ requests ---

    /// Runs an operational command given as XML.
    pub async fn op(&self, command: &str) -> Result<Reply> {
        let reads = is_read_only(command);
        if !reads {
            self.may_change()?;
        }
        self.send(&[("type", "op"), ("cmd", command)], reads).await
    }

    /// The candidate configuration below `xpath`.
    pub async fn get(&self, xpath: &str) -> Result<Reply> {
        self.send(&[("type", "config"), ("action", "get"), ("xpath", xpath)], true).await
    }

    /// The running configuration below `xpath`.
    pub async fn show(&self, xpath: &str) -> Result<Reply> {
        self.send(&[("type", "config"), ("action", "show"), ("xpath", xpath)], true).await
    }

    /// Changes the candidate configuration. `action` is `set`, `edit`, `delete`
    /// or `move`; nothing takes effect before a commit.
    pub async fn change(&self, action: &str, xpath: &str, more: &[(&str, &str)]) -> Result<Reply> {
        self.may_change()?;
        let mut form = vec![("type", "config"), ("action", action), ("xpath", xpath)];
        form.extend_from_slice(more);
        let reply = self.send(&form, false).await?;
        // The device calls it a success when there was nothing to change.
        if reply.doc.root().attr("code") == Some("7") {
            return Err(Error::Device { code: Some(7), message: format!("there is nothing at {xpath}") });
        }
        Ok(reply)
    }

    /// Changes the candidate configuration in several steps that take place
    /// together or not at all. Since PAN-OS 10.2.
    pub async fn change_all(&self, steps: &[Step<'_>]) -> std::result::Result<(), Refusal> {
        self.may_change()?;
        match self.together(steps).await {
            Err(Refusal { step: None, error }) => Err(self.whose(error).await.into()),
            done => done,
        }
    }

    async fn together(&self, steps: &[Step<'_>]) -> std::result::Result<(), Refusal> {
        let element = transaction(steps);
        let form = [
            ("type", "config"),
            ("action", "multi-config"),
            ("strict-transactional", "yes"),
            ("element", element.as_str()),
        ];
        let _permit = self.inner.gate.acquire().await.map_err(|_| Error::Cancelled)?;
        let response = self.ask(&form).await?;
        let status = response.status().as_u16();
        let body = self.body(response).await?;
        if let Some(refusal) = Doc::parse(&body).ok().and_then(|d| refusal(d.root(), steps)) {
            return Err(refusal);
        }
        self.read(status, &body)?;
        Ok(())
    }

    /// Starts a commit. `None` when there was nothing to commit.
    pub async fn commit(&self, description: &str) -> Result<Option<u64>> {
        self.may_change()?;
        let cmd = format!("<commit><description>{}</description></commit>", vertex_xml::escape(description));
        let reply = self.send(&[("type", "commit"), ("cmd", &cmd)], false).await?;
        Ok(reply.result().parse_at("job"))
    }

    pub async fn job(&self, id: u64) -> Result<JobStatus> {
        let reply = self.op(&format!("<show><jobs><id>{id}</id></jobs></show>")).await?;
        let status = reply.result().child("job").and_then(JobStatus::parse);
        status.ok_or_else(|| Error::Malformed(format!("no status for job {id}")))
    }

    /// Follows a job to its end, reporting each step. A job that failed is an
    /// error.
    pub async fn wait(&self, id: u64, progress: impl FnMut(&JobStatus)) -> Result<JobStatus> {
        let done = self.follow(id, progress).await?;
        if done.ok { Ok(done) } else { Err(Error::Job { id, message: done.told() }) }
    }

    /// Follows a job to its end, reporting each step, and says how it ended.
    pub async fn follow(&self, id: u64, mut progress: impl FnMut(&JobStatus)) -> Result<JobStatus> {
        let mut pause = Duration::from_millis(500);
        let mut heard = Instant::now();
        let mut left_waiting: Option<Instant> = None;
        loop {
            match self.job(id).await {
                Ok(status) => {
                    heard = Instant::now();
                    progress(&status);
                    // A firewall may never say how it went. What the others
                    // said must not be lost over that.
                    if status.finished.is_some() {
                        left_waiting.get_or_insert(heard);
                    }
                    if status.done || left_waiting.is_some_and(|t| t.elapsed() >= self.inner.options.patience)
                    {
                        return Ok(status);
                    }
                }
                // The management plane pauses while it commits. But a commit
                // can also have cut it off.
                Err(e) if e.is_transient() => {
                    if heard.elapsed() >= self.inner.options.patience {
                        let minutes = heard.elapsed().as_secs().div_ceil(60);
                        return Err(Error::Lost { host: self.host(), id, minutes });
                    }
                }
                Err(e) => return Err(e),
            }
            tokio::time::sleep(pause).await;
            pause = (pause * 3 / 2).min(Duration::from_secs(5));
        }
    }

    /// Sends a request as given, for the API console.
    pub async fn raw(&self, form: &[(&str, &str)]) -> Result<Reply> {
        let reads = only_reads(form);
        if !reads {
            self.may_change()?;
        }
        self.send(form, reads).await
    }

    pub(crate) async fn send(&self, form: &[(&str, &str)], reads: bool) -> Result<Reply> {
        // Only a request that changes nothing may be repeated.
        let attempts = if reads { 3 } else { 1 };
        let mut pause = Duration::from_millis(300);
        for left in (0..attempts).rev() {
            match self.once(form).await {
                Err(e) if e.is_transient() && left > 0 => {
                    tracing::debug!(host = %self.inner.endpoint, error = %e, "trying again");
                    tokio::time::sleep(pause).await;
                    pause *= 3;
                }
                Err(e) => return Err(self.whose(e).await),
                done => return done,
            }
        }
        Err(Error::Cancelled)
    }

    /// Panorama answers in the place of a firewall it has no connection to.
    /// Whether that is why something was refused is asked of Panorama itself:
    /// what such an answer says is not documented.
    ///
    /// Nothing may be held here that another request waits for.
    async fn whose(&self, refusal: Error) -> Error {
        let (Some(serial), Error::Device { .. }) = (self.target(), &refusal) else { return refusal };
        let mut away = self.inner.away.lock().await;
        if away.as_ref().is_none_or(|(asked, _)| asked.elapsed() >= KNOWN) {
            let panorama = Self { inner: self.inner.clone(), target: None };
            let list = [("type", "op"), ("cmd", "<show><devices><all></all></devices></show>")];
            let Ok(reply) = panorama.once(&list).await else { return refusal };
            let all = crate::read::managed_devices(reply.result());
            let lost = all.into_iter().filter(|d| !d.connected).map(|d| (d.serial, d.hostname));
            *away = Some((Instant::now(), lost.collect()));
        }
        match away.as_ref().and_then(|(_, lost)| lost.get(serial)) {
            Some(name) if name.is_empty() => Error::Away { name: serial.to_owned() },
            Some(name) => Error::Away { name: name.clone() },
            None => refusal,
        }
    }

    async fn once(&self, form: &[(&str, &str)]) -> Result<Reply> {
        let _permit = self.inner.gate.acquire().await.map_err(|_| Error::Cancelled)?;
        let response = self.ask(form).await?;
        let status = response.status();
        let body = self.body(response).await?;
        self.read(status.as_u16(), &body)
    }

    /// All of an answer, unless it is so large that something must be wrong.
    /// What counts is its size once it is unpacked.
    async fn body(&self, mut response: reqwest::Response) -> Result<Vec<u8>> {
        let mut body = Vec::new();
        while let Some(c) = response.chunk().await.map_err(|e| self.failed(&e))? {
            if body.len() + c.len() > self.inner.options.most {
                let most = self.inner.options.most >> 20;
                return Err(Error::Malformed(format!("the answer is larger than {most} MB")));
            }
            body.extend_from_slice(&c);
        }
        Ok(body)
    }

    /// Writes a file the device sends to `out`, reporting bytes received and,
    /// when the device says so, how many there will be.
    pub(crate) async fn download(
        &self,
        form: &[(&str, &str)],
        out: &mut (dyn std::io::Write + Send),
        most: u64,
        progress: impl FnMut(u64, Option<u64>) + Send,
    ) -> Result<()> {
        match self.receive(form, out, most, progress).await {
            Err(e) => Err(self.whose(e).await),
            done => done,
        }
    }

    async fn receive(
        &self,
        form: &[(&str, &str)],
        out: &mut (dyn std::io::Write + Send),
        most: u64,
        mut progress: impl FnMut(u64, Option<u64>) + Send,
    ) -> Result<()> {
        let _permit = self.inner.gate.acquire().await.map_err(|_| Error::Cancelled)?;
        let mut response = self.ask(form).await?;
        let (status, size) = (response.status().as_u16(), response.content_length());
        let next = async |r: &mut reqwest::Response| r.chunk().await.map_err(|e| self.failed(&e));
        let mut chunk = next(&mut response).await?;
        // Where the file should be, a refusal comes as an answer in XML.
        if status != 200 || chunk.as_ref().is_none_or(|c| c.trim_ascii_start().starts_with(b"<")) {
            let mut body = Vec::new();
            while let Some(c) = chunk {
                body.extend_from_slice(&c);
                if body.len() > 1 << 20 {
                    break;
                }
                chunk = next(&mut response).await?;
            }
            self.read(status, &body)?;
            return Err(Error::Malformed("the answer is not a file".into()));
        }
        let mut done = 0;
        while let Some(c) = chunk {
            done += c.len() as u64;
            if done > most {
                return Err(Error::Malformed(format!("the file is larger than {} MB", most >> 20)));
            }
            out.write_all(&c).map_err(|e| Error::File(e.to_string()))?;
            progress(done, size);
            chunk = next(&mut response).await?;
        }
        out.flush().map_err(|e| Error::File(e.to_string()))
    }

    async fn ask(&self, form: &[(&str, &str)]) -> Result<reqwest::Response> {
        let mut fields: Vec<(&str, &str)> = form.to_vec();
        if let Some(serial) = &self.target {
            fields.push(("target", serial));
        }
        // Always in the body: addresses end up in proxy and server logs.
        let mut request = self.inner.http.post(&self.inner.url).form(&fields);
        if let Some(key) = &self.inner.key {
            let mut value = reqwest::header::HeaderValue::from_str(key.expose_secret())
                .map_err(|_| Error::Credentials { host: self.host() })?;
            value.set_sensitive(true);
            request = request.header("X-PAN-KEY", value);
        }
        request.send().await.map_err(|e| self.failed(&e))
    }

    fn host(&self) -> String {
        self.inner.endpoint.to_string()
    }

    fn read(&self, status: u16, body: &[u8]) -> Result<Reply> {
        let Ok(doc) = Doc::parse(body) else {
            return Err(match status {
                401 | 403 => Error::Credentials { host: self.host() },
                200 => Error::Malformed("the answer is not XML".into()),
                s => Error::Device { code: None, message: format!("HTTP status {s}") },
            });
        };
        let root = doc.root();
        if root.attr("status") == Some("success") || (root.tag() != "response" && status == 200) {
            return Ok(Reply { doc: Arc::new(doc) });
        }
        let code = root.attr("code").and_then(|c| c.parse().ok());
        let message = message(root);
        let lower = message.to_lowercase();
        if lower.contains("invalid credential") || (status == 403 && message.is_empty()) {
            return Err(Error::Credentials { host: self.host() });
        }
        if code == Some(16)
            || lower.contains("unauthorized")
            || lower.contains("not authorized")
            || status == 403
        {
            return Err(Error::Forbidden(message));
        }
        let message = if message.is_empty() { format!("error {}", code.unwrap_or(status)) } else { message };
        Err(Error::Device { code, message })
    }

    fn failed(&self, e: &reqwest::Error) -> Error {
        let host = self.host();
        if let Some(reason) = refused_certificate(e) {
            let presented = self.inner.seen.get().map(|der| Fingerprint::of(&der));
            return match (&self.inner.trust, presented) {
                (Trust::Pinned(expected), Some(presented)) => {
                    Error::CertificateChanged { host, expected: *expected, presented }
                }
                (_, fingerprint) => Error::Untrusted { host, reason, fingerprint },
            };
        }
        if e.is_timeout() {
            return Error::Timeout { host, seconds: self.inner.options.timeout.as_secs() };
        }
        Error::Unreachable { host, reason: why(e) }
    }
}

/// Finds a rejected certificate in a chain of causes.
fn refused_certificate(e: &reqwest::Error) -> Option<String> {
    let mut cause = e.source();
    while let Some(c) = cause {
        if let Some(rustls::Error::InvalidCertificate(why)) = c.downcast_ref() {
            return Some(explain(why));
        }
        // An I/O error reports the cause of what it wraps, not what it wraps.
        let wrapped = c.downcast_ref::<std::io::Error>().and_then(std::io::Error::get_ref);
        cause = wrapped.map(|w| w as &(dyn std::error::Error + 'static)).or_else(|| c.source());
    }
    None
}

fn explain(why: &rustls::CertificateError) -> String {
    use rustls::CertificateError as C;
    match why {
        C::Expired | C::ExpiredContext { .. } => "it has expired".into(),
        C::NotValidYet | C::NotValidYetContext { .. } => "it is not valid yet".into(),
        C::UnknownIssuer => "nobody this computer trusts has issued it".into(),
        C::NotValidForName | C::NotValidForNameContext { .. } => "it was issued for another name".into(),
        C::Revoked => "it has been revoked".into(),
        other => format!("{other:?}"),
    }
}

/// The text of an error answer, wherever this version puts it.
fn message(root: NodeRef<'_>) -> String {
    let node = root.child("msg").or_else(|| root.at("result/msg")).or_else(|| root.child("result"));
    let Some(node) = node else { return String::new() };
    let lines: Vec<&str> = node.descend().map(|n| n.text().trim()).filter(|t| !t.is_empty()).collect();
    lines.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(xml: &str) -> String {
        message(Doc::parse(xml.as_bytes()).unwrap().root())
    }

    #[test]
    fn several_steps_are_one_request() {
        let rule = "/config/shared/pre-rulebase/security/rules/entry[@name='A']";
        let set = Step { action: "set", xpath: rule, element: Some("<tag/>"), ..Step::default() };
        let (place, other) = (Some("before"), Some("B & C"));
        let to = Step { action: "move", xpath: rule, place, other, ..Step::default() };
        let text = transaction(&[set, to]);
        let doc = Doc::parse(text.as_bytes()).unwrap();
        let found: Vec<_> = doc.root().children().map(|n| (n.tag(), n.attr("id"), n.attr("xpath"))).collect();
        assert_eq!(found, [("set", Some("1"), Some(rule)), ("move", Some("2"), Some(rule))]);
        let last = doc.root().child("move").unwrap();
        assert_eq!((last.attr("where"), last.attr("dst")), (place, other));

        let answer = |inner: &str| {
            let doc = Doc::parse(format!("<response status='x'>{inner}</response>").as_bytes()).unwrap();
            refusal(doc.root(), &[set, to]).map(|r| (r.step, r.error.to_string()))
        };
        let fine = "<response status='success' code='20' id='1'><msg>command succeeded</msg></response>";
        assert_eq!(answer(fine), None);
        assert_eq!(answer("<msg><line>unknown action</line></msg>"), None);
        let bad = "<response status='error' code='12' id='2'><msg><line>no such rule</line></msg></response>";
        let (step, why) = answer(&format!("{fine}{bad}")).unwrap();
        assert!(step == Some(1) && why.ends_with("no such rule"), "{why}");
        // Nothing there to delete counts as a success on the device.
        let (step, why) = answer("<response status='success' code='7'/>").unwrap();
        assert!(step == Some(0) && why.contains("there is nothing at"), "{why}");
    }

    #[test]
    fn finds_the_message_in_every_shape() {
        assert_eq!(
            text("<response status='error'><msg><line>No such node</line></msg></response>"),
            "No such node"
        );
        assert_eq!(
            text(
                "<response status='error' code='403'><result><msg>Invalid Credential</msg></result></response>"
            ),
            "Invalid Credential"
        );
        assert_eq!(
            text("<response status='error'><msg><line><line>a</line><line>b</line></line></msg></response>"),
            "a b"
        );
        assert_eq!(text("<response status='error'/>"), "");
    }

    #[test]
    fn reads_jobs() {
        let xml = "<job><id>7</id><type>Commit</type><user>admin</user><tenq>2026/01/01 10:00:00</tenq><status>FIN</status><result>OK</result><progress>10:01:12</progress><details><line>Configuration committed successfully</line></details><warnings/></job>";
        let job = JobStatus::parse(Doc::parse(xml.as_bytes()).unwrap().root()).unwrap();
        assert!(job.done && job.ok && job.progress == 100 && job.details.len() == 1);
    }

    #[test]
    fn a_push_is_only_done_when_every_firewall_has_it() {
        let job = |second: &str| {
            let xml = format!(
                "<job><id>8</id><type>CommitAll</type><status>FIN</status><result>OK</result><tfin>2026/01/01 10:01:12</tfin><devices>\
                 <entry><serial-no>001</serial-no><devicename>one</devicename><result>OK</result></entry>\
                 <entry><serial-no>002</serial-no><devicename>two</devicename>{second}</entry></devices></job>"
            );
            JobStatus::parse(Doc::parse(xml.as_bytes()).unwrap().root()).unwrap()
        };
        let all = job("<result>OK</result><details><line>Committed</line></details>");
        assert_eq!((all.done, all.ok, all.failed(), all.told().as_str()), (true, true, false, ""));
        let refused = "<result>FAIL</result><status>commit failed</status><details><msg><errors><line>'web' is not valid</line></errors><warnings/></msg></details>";
        let one = job(refused);
        assert_eq!((one.done, one.ok, one.failed()), (true, false, true));
        assert_eq!(one.told(), "two: 'web' is not valid");
        let busy = job("<result>PEND</result>");
        assert_eq!((busy.done, busy.ok, busy.failed(), busy.progress), (false, false, false, 100));
        assert_eq!(busy.told(), "two: no result yet");
        // One that says nothing has not said that it went well.
        let mute = job("");
        assert_eq!((mute.done, mute.ok, mute.told().as_str()), (true, false, "two: no result"));
    }
}
