//! `vertex`: the answers of the application, for scripts and pipelines.
//!
//! The program ends with 0 when all is well, 1 when a limit that was asked for
//! is broken, and 2 when it could not do its work.

mod desk;
mod print;
mod serve;

use clap::{Args, Parser, Subcommand, ValueEnum};
use desk::Desk;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;
use vertex_core::{App, Fault, Keys, Result};
use vertex_net::plural;
use vertex_report::Document;

/// The engines allocate a lot, on every processor at once.
#[global_allocator]
static MEMORY: mimalloc::MiMalloc = mimalloc::MiMalloc;

/// Analyses Palo Alto Networks firewalls and Panorama from their configuration.
#[derive(Parser)]
#[command(name = "vertex", version, arg_required_else_help = true)]
struct Cli {
    #[command(subcommand)]
    command: Command,
    /// Tell more about what goes on
    #[arg(short, long, global = true)]
    verbose: bool,
}

#[derive(Subcommand)]
enum Command {
    /// Check a configuration against good practice
    Audit(Audit),
    /// Compare two configurations: what was written differently, and what that means for traffic
    Diff(Diff),
    /// Follow one session through a firewall
    ///
    /// Write the session like `10.1.1.5 -> 8.8.8.8:443 ssl`.
    Trace(Trace),
    /// Hold a configuration against statements that have to stay true
    ///
    /// The file has one statement per line, such as `block zone guest -> 10.0.0.0/8` or
    /// `Staff may browse: allow zone inside -> zone outside ssl web-browsing`. Each is proven for
    /// all traffic there can be. `[Branches]` alone on a line says where the next ones apply.
    Test(Test),
    /// List security rules in the order they are applied
    Rules(Rules),
    /// List everything that can be reached from outside
    Exposure(Exposure),
    /// Find rules and objects that can go without changing any traffic
    Cleanup(Cleanup),
    /// Run a simulated Panorama with nine firewalls on this computer
    Lab(LabArgs),
    /// Open the application in a browser on this computer
    Serve(Serve),
    /// Print the licence of VERTEX and of everything it is made of
    Licences,
}

#[derive(Args)]
struct From {
    /// An exported configuration, a tech-support file, or `https://` and the address of a firewall or Panorama
    ///
    /// The API key of a device is taken from the variable VERTEX_API_KEY.
    config: String,
    /// Device group, virtual system or firewall to look at. Everything in the configuration if left out
    #[arg(short, long, value_name = "NAME")]
    target: Option<String>,
    /// SHA-256 fingerprint of the certificate a device presents, if no known authority issued it
    #[arg(long, value_name = "SHA256")]
    fingerprint: Option<String>,
    /// Zones that lead outside, such as `fiber,lte`, if the configuration does not tell
    #[arg(long, value_name = "ZONES", value_delimiter = ',')]
    outside: Vec<String>,
}

#[derive(Args)]
struct Out {
    /// How to write the result. Worked out from the name of the file if there is one
    #[arg(short, long)]
    format: Option<Style>,
    /// File to write to instead of the terminal
    #[arg(short, long, value_name = "FILE")]
    out: Option<PathBuf>,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Style {
    Text,
    Json,
    /// For code scanning services
    Sarif,
    Html,
    Pdf,
    Xlsx,
    Docx,
    Markdown,
    Csv,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
enum Severity {
    Info,
    Low,
    Medium,
    High,
    Critical,
}

#[derive(Args)]
struct Audit {
    #[command(flatten)]
    from: From,
    #[command(flatten)]
    out: Out,
    /// End with 1 if something at least this severe was found
    #[arg(long, value_name = "SEVERITY")]
    fail_on: Option<Severity>,
    /// Ask the firewalls how often their rules matched, to find rules nobody uses
    #[arg(long)]
    count: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Limit {
    /// Something that was blocked is allowed
    Opened,
    /// Any session is treated differently
    Traffic,
    /// Anything is written differently
    Any,
}

#[derive(Args)]
struct Diff {
    /// The configuration before the change
    before: String,
    /// The configuration after it
    after: String,
    /// Device group, virtual system or firewall to compare. All of them if left out
    #[arg(short, long, value_name = "NAME")]
    target: Option<String>,
    /// Statements that must still be true afterwards, in the form `vertex test` reads
    #[arg(long, value_name = "FILE")]
    guards: Option<PathBuf>,
    #[command(flatten)]
    out: Out,
    /// End with 1 if this much has changed. A guard that broke always counts
    #[arg(long, value_name = "WHAT")]
    fail_on: Option<Limit>,
}

#[derive(Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Expected {
    Allowed,
    Blocked,
}

#[derive(Args)]
struct Trace {
    #[command(flatten)]
    from: From,
    /// The session, such as `10.1.1.5 -> 8.8.8.8:443 ssl`
    session: String,
    /// The user who opens it
    #[arg(short, long)]
    user: Option<String>,
    /// The zone it comes from, if routing does not tell
    #[arg(short, long)]
    zone: Option<String>,
    /// Follow it from firewall to firewall
    #[arg(long)]
    path: bool,
    /// End with 1 if the outcome is another one
    #[arg(long, value_name = "OUTCOME")]
    expect: Option<Expected>,
    #[command(flatten)]
    out: Out,
}

#[derive(Args)]
struct Test {
    #[command(flatten)]
    from: From,
    /// The file with statements
    statements: PathBuf,
    #[command(flatten)]
    out: Out,
}

#[derive(Args)]
struct Rules {
    #[command(flatten)]
    from: From,
    /// Only rules that fit, such as `action:allow source:10.1.0.0/16 -tag:legacy`
    filter: Option<String>,
    #[command(flatten)]
    out: Out,
}

#[derive(Args)]
struct Exposure {
    #[command(flatten)]
    from: From,
    #[command(flatten)]
    out: Out,
}

#[derive(Args)]
struct Cleanup {
    #[command(flatten)]
    from: From,
    /// Print only the commands that do it
    #[arg(long, conflicts_with = "undo")]
    commands: bool,
    /// Print only the commands that take it back
    #[arg(long)]
    undo: bool,
    /// Switch rules off instead of deleting them
    #[arg(long)]
    disable: bool,
    #[command(flatten)]
    out: Out,
}

#[derive(Args)]
struct LabArgs {
    /// Something that goes wrong from the start. May be given more than once
    #[arg(long, value_name = "NAME")]
    trouble: Vec<String>,
}

#[derive(Args)]
struct Serve {
    /// Port to answer on. Any free one if left out
    #[arg(short, long, default_value_t = 0)]
    port: u16,
    /// Where data is kept, instead of the usual place
    #[arg(long, value_name = "FOLDER")]
    folder: Option<PathBuf>,
    /// Keep nothing when the program ends
    #[arg(long, conflicts_with = "folder")]
    temporary: bool,
    /// Start the simulated network as well
    #[arg(long)]
    lab: bool,
    /// Folder with the built interface, instead of the one in this program
    #[arg(long, value_name = "FOLDER")]
    ui: Option<PathBuf>,
}

impl Out {
    fn style(&self) -> Result<Style> {
        if let Some(f) = self.format {
            return Ok(f);
        }
        let Some(file) = &self.out else { return Ok(Style::Text) };
        let end = file.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
        Ok(match end.as_str() {
            "txt" | "" => Style::Text,
            "htm" => Style::Html,
            "md" => Style::Markdown,
            e => Style::from_str(e, true)
                .map_err(|_| Fault::input(format!("What kind of file is .{e}? Say so with --format")))?,
        })
    }

    fn write(&self, bytes: &[u8]) -> Result<()> {
        match &self.out {
            Some(f) => std::fs::write(f, bytes).map_err(|e| Fault::input(format!("{}: {e}", f.display()))),
            None => Ok(std::io::stdout().lock().write_all(bytes)?),
        }
    }

    /// Writes a result: as a report, or as it came from the core.
    async fn deliver(
        &self,
        desk: &Desk,
        subject: Value,
        raw: impl AsyncFnOnce() -> Result<Value>,
    ) -> Result<()> {
        let style = self.style()?;
        let format = match style {
            Style::Text => {
                let d: Document = desk.call("reports.preview", subject).await?;
                let d = d.marked();
                if self.out.is_some() {
                    let text = print::terminal(&d, 120);
                    return self.write(anstream::adapter::strip_str(&text).to_string().as_bytes());
                }
                return Ok(write!(anstream::stdout().lock(), "{}", print::terminal(&d, print::width()))?);
            }
            Style::Json => {
                let answer = desk.marked(raw().await?);
                return self.write(&[serde_json::to_vec_pretty(&answer)?, b"\n".to_vec()].concat());
            }
            Style::Sarif if subject["type"] == "audit" => {
                let request = json!({ "on": subject["on"], "everywhere": subject["everywhere"] });
                let f: Value = desk.call("reports.sarif", request).await?;
                return self.write(&Desk::contents(&f)?);
            }
            Style::Sarif => return Err(Fault::input("Only an audit can be written as SARIF")),
            Style::Pdf | Style::Xlsx | Style::Docx if self.out.is_none() => {
                return Err(Fault::input("Say where to write this with --out"));
            }
            Style::Html => "html",
            Style::Pdf => "pdf",
            Style::Xlsx => "xlsx",
            Style::Docx => "docx",
            Style::Markdown => "markdown",
            Style::Csv => "csv",
        };
        let f: Value = desk.call("reports.write", json!({ "what": subject, "format": format })).await?;
        self.write(&Desk::contents(&f)?)
    }
}

/// What a question is about.
struct Meant {
    on: Value,
    /// No place was named, and there is more than one.
    everywhere: bool,
    /// Every place that is looked at, by name.
    places: Vec<(String, Value)>,
}

impl Meant {
    /// The answer for the place that was named, or one for each place.
    async fn each(&self, ask: impl AsyncFn(Value) -> Result<Value>) -> Result<Value> {
        if !self.everywhere {
            return ask(self.on.clone()).await;
        }
        let mut out = Vec::new();
        for (name, on) in &self.places {
            out.push(json!({ "place": name, "result": ask(on.clone()).await? }));
        }
        Ok(Value::Array(out))
    }
}

impl From {
    /// Whether it is a device that can be asked, and not a file.
    fn is_device(&self) -> bool {
        self.config.starts_with("https://")
    }

    async fn open(&self, desk: &Desk) -> Result<Meant> {
        let source = desk.source(&self.config, self.fingerprint.as_deref()).await?;
        if !self.outside.is_empty() {
            let one = |zone: &String| json!({ "zone": zone, "outside": true });
            let zones: Vec<Value> = self.outside.iter().map(one).collect();
            let _: Value = desk.call("policy.outside", json!({ "source": source, "zones": zones })).await?;
        }
        let on = desk.on(&source, self.target.as_deref()).await?;
        let places = if self.target.is_some() { Vec::new() } else { desk.places(&source).await? };
        Ok(Meant { on, everywhere: places.len() > 1, places })
    }
}

/// The same question, for an answer that leaves nothing out.
fn in_full(question: &Value) -> Value {
    let mut out = question.clone();
    out["whole"] = json!(true);
    out
}

fn list(v: &Value) -> &[Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}

fn verdict(broken: bool, why: impl std::fmt::Display) -> ExitCode {
    if broken {
        eprintln!("{why}");
    }
    ExitCode::from(u8::from(broken))
}

/// Asks firewalls how often their rules matched, which nobody else knows. A
/// place on its own has rules that others have as well.
async fn count_matches(desk: &Desk, m: &Meant, others: bool) -> Result<()> {
    let missing = RefCell::new(BTreeSet::new());
    let count = async |mut on: Value| -> Result<Value> {
        on["everywhere"] = json!(others && !m.everywhere);
        let read: Value = desk.call("policy.readHits", on).await?;
        let names = list(&read["missing"]).iter().filter_map(Value::as_str);
        missing.borrow_mut().extend(names.map(str::to_owned));
        Ok(read)
    };
    m.each(count).await?;
    for name in missing.into_inner() {
        eprintln!("No counts from {name}. A rule may be in use there.");
    }
    Ok(())
}

async fn audit(a: &Audit) -> Result<ExitCode> {
    let desk = Desk::open()?;
    let m = a.from.open(&desk).await?;
    if a.count {
        if !a.from.is_device() {
            return Err(Fault::input("Only a connected device can say how often its rules matched"));
        }
        count_matches(&desk, &m, true).await?;
    }
    let subject = json!({ "type": "audit", "on": m.on, "everywhere": m.everywhere });
    let run = async |on| desk.call::<Value>("audit.run", on).await;
    a.out.deliver(&desk, subject, async || m.each(async |on| run(in_full(&on)).await).await).await?;
    let Some(limit) = a.fail_on else { return Ok(ExitCode::SUCCESS) };
    let r = m.each(run).await?;
    let severe = |f: &Value| {
        let s = f["severity"].as_str().unwrap_or_default();
        Severity::from_str(s, true).is_ok_and(|s| s >= limit)
    };
    // What a shared rule does wrong is one finding, however many places have the rule.
    let mut found = std::collections::BTreeSet::new();
    let results: Vec<&Value> =
        if m.everywhere { list(&r).iter().map(|p| &p["result"]).collect() } else { vec![&r] };
    for r in results {
        for (c, subjects) in list(&r["report"]["checks"]).iter().zip(list(&r["subjects"])) {
            for (f, subject) in list(&c["findings"]).iter().zip(list(subjects)).filter(|(f, _)| severe(f)) {
                found.insert((c["check"]["id"].to_string(), subject.to_string(), f["detail"].to_string()));
            }
        }
    }
    let n = found.len();
    let limit = limit.to_possible_value().map(|v| v.get_name().to_owned()).unwrap_or_default();
    Ok(verdict(n > 0, format!("{} at least of severity {limit}.", counted(n, "finding"))))
}

fn counted(n: usize, what: &str) -> String {
    plural(n, &format!("{what} is"), &format!("{what}s are"))
}

async fn save_guards(desk: &Desk, file: &std::path::Path) -> Result<Value> {
    let text = std::fs::read_to_string(file).map_err(|e| Fault::input(format!("{}: {e}", file.display())))?;
    desk.call("guards.read", json!(text)).await
}

async fn diff(d: &Diff) -> Result<ExitCode> {
    let desk = Desk::open()?;
    let (before, after) = (desk.source(&d.before, None).await?, desk.source(&d.after, None).await?);
    if let Some(file) = &d.guards {
        for g in list(&save_guards(&desk, file).await?) {
            let _: Value = desk.call("guards.save", g.clone()).await?;
        }
    }
    let target = d.target.as_deref();
    let request = json!({
        "before": desk.on(&before, target).await?,
        "after": desk.on(&after, target).await?,
        "everywhere": target.is_none(),
    });
    let subject = json!({ "type": "comparison", "request": request });
    let whole = in_full(&request);
    let r: Value = desk.call("change.compare", request).await?;
    d.out.deliver(&desk, subject, async || desk.call("change.compare", whole).await).await?;
    let broken =
        list(&r["guards"]).iter().filter(|g| g["state"] == "broken" && g["before"] != "broken").count();
    if broken > 0 {
        return Ok(verdict(true, format!("{} no longer true.", counted(broken, "statement"))));
    }
    let rows = || list(&r["policies"]).iter().flat_map(|p| list(&p["rows"]));
    let mut also: Vec<&str> = list(&r["also"]).iter().filter_map(|a| a["what"].as_str()).collect();
    also.dedup();
    if !also.is_empty() {
        eprintln!("Changed as well, but not compared session by session: {}.", also.join(", "));
    }
    let (over, why) = match d.fail_on {
        None => (false, ""),
        Some(Limit::Opened) => {
            (rows().any(|r| r["kind"] == "opened"), "Traffic that was blocked is allowed.")
        }
        Some(Limit::Traffic) => {
            let differs = list(&r["policies"]).iter().any(|p| p["equivalent"] == false);
            let why = if differs {
                "Some sessions are treated differently."
            } else {
                "Something else has changed that can matter for traffic."
            };
            (differs || !also.is_empty(), why)
        }
        Some(Limit::Any) => (!list(&r["changes"]).is_empty(), "The configurations differ."),
    };
    Ok(verdict(over, why))
}

/// The firewall that has a network with the source of a session.
async fn starts_at(desk: &Desk, m: &Meant, packet: &Value) -> Result<Value> {
    let request = json!({ "on": m.on, "packet": packet, "liveRoutes": false });
    let known = || m.places.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>().join(", ");
    let path: Value = desk
        .call("trace.path", request)
        .await
        .map_err(|f| Fault::input(format!("{}. Say where to look with --target: {}", f.message, known())))?;
    let first = &path["hops"][0];
    let mut on = m.on.clone();
    on["target"] = json!({ "type": "device", "serial": first["serial"], "vsys": first["vsys"] });
    eprintln!("Looking at {}, which has a network with the source.", first["device"].as_str().unwrap_or("?"));
    Ok(on)
}

async fn trace(t: &Trace) -> Result<ExitCode> {
    let desk = Desk::open()?;
    let m = t.from.open(&desk).await?;
    let meant: Value = desk.call("app.search", json!({ "text": t.session })).await?;
    let mut packet =
        list(&meant).iter().find(|s| s["type"] == "flow").map(|s| s["packet"].clone()).ok_or_else(|| {
            Fault::input(format!(
                "‘{}’ is not a session. Write it like 10.1.1.5 -> 8.8.8.8:443 ssl",
                t.session
            ))
        })?;
    if let Some(u) = &t.user {
        packet["user"] = json!(u);
    }
    if let Some(z) = &t.zone {
        packet["from"] = json!(z);
    }
    let on = if m.everywhere && !t.path { starts_at(&desk, &m, &packet).await? } else { m.on };
    let (kind, method) = if t.path { ("path", "trace.path") } else { ("trace", "trace.packet") };
    let request = json!({ "on": on, "packet": packet, "liveRoutes": false });
    let r: Value = desk.call(method, request.clone()).await?;
    let subject = json!({ "type": kind, "request": request });
    t.out.deliver(&desk, subject, async || Ok(r.clone())).await?;
    let Some(expected) = t.expect else { return Ok(ExitCode::SUCCESS) };
    let outcome = if t.path { &r["outcome"] } else { &r["trace"]["outcome"] };
    let right = match expected {
        Expected::Allowed => outcome == "allowed",
        Expected::Blocked => outcome == "blocked" || outcome == "dropped",
    };
    Ok(verdict(!right, format!("The outcome is {}.", outcome.as_str().unwrap_or("unknown"))))
}

async fn test(t: &Test) -> Result<ExitCode> {
    let desk = Desk::open()?;
    let guards = save_guards(&desk, &t.statements).await?;
    let m = t.from.open(&desk).await?;
    let request = json!({ "on": m.on, "everywhere": t.from.target.is_none(), "guards": &guards });
    let subject = json!({ "type": "guards", "request": request });
    let whole = in_full(&request);
    let r: Value = desk.call("guards.check", request).await?;
    t.out.deliver(&desk, subject, async || desk.call("guards.check", whole).await).await?;
    // With a zone that is mistyped, it would look as if all was well.
    for g in list(&guards) {
        let found: Vec<&Value> = list(&r).iter().filter(|x| x["guard"] == *g).collect();
        if found.iter().all(|x| x["state"] == "elsewhere") {
            let why = found.first().and_then(|x| x["note"].as_str());
            let name = g["name"].as_str().unwrap_or_default();
            eprintln!("‘{name}’ applies nowhere. {}", why.unwrap_or("None of its places is here."));
        }
    }
    let bad = list(&r).iter().filter(|g| g["state"] == "broken" || g["state"] == "unclear").count();
    Ok(verdict(bad > 0, format!("{} not true, or it cannot be said.", counted(bad, "statement"))))
}

async fn cleanup(c: &Cleanup) -> Result<ExitCode> {
    let desk = Desk::open()?;
    let m = c.from.open(&desk).await?;
    let options = json!({
        "shadowed": true, "redundant": true, "expired": true, "disabled": false,
        "objects": true, "disableOnly": c.disable,
    });
    let everywhere = c.from.target.is_none();
    let request = json!({ "on": m.on, "everywhere": everywhere, "options": options, "keep": [] });
    if c.commands || c.undo {
        if !matches!(c.out.style(), Ok(Style::Text) | Err(_)) {
            return Err(Fault::input(
                "--commands and --undo write plain text. Leave them out for a report, which lists the commands too",
            ));
        }
        let r: Value = desk.call("change.cleanup", request).await?;
        let lines = list(&r["plan"][if c.undo { "rollback" } else { "commands" }]);
        let text: String = lines.iter().filter_map(Value::as_str).map(|l| format!("{l}\n")).collect();
        c.out.write(text.as_bytes())?;
        return Ok(ExitCode::SUCCESS);
    }
    let subject = json!({ "type": "cleanup", "request": request });
    c.out.deliver(&desk, subject, async || desk.call("change.cleanup", request).await).await?;
    Ok(ExitCode::SUCCESS)
}

/// Waits until somebody presses Ctrl+C, closes the window, signs out or sends
/// the signal to end.
async fn until_stopped() {
    #[cfg(windows)]
    let ways = {
        use tokio::signal::windows as on;
        (on::ctrl_c(), on::ctrl_break(), on::ctrl_close(), on::ctrl_logoff(), on::ctrl_shutdown())
    };
    #[cfg(windows)]
    if let (Ok(mut a), Ok(mut b), Ok(mut c), Ok(mut d), Ok(mut e)) = ways {
        tokio::select! {
            _ = a.recv() => {}
            _ = b.recv() => {}
            _ = c.recv() => {}
            _ = d.recv() => {}
            _ = e.recv() => {}
        }
        return;
    }
    #[cfg(unix)]
    let ways = {
        use tokio::signal::unix::{SignalKind, signal};
        (signal(SignalKind::interrupt()), signal(SignalKind::terminate()), signal(SignalKind::hangup()))
    };
    #[cfg(unix)]
    if let (Ok(mut a), Ok(mut b), Ok(mut c)) = ways {
        tokio::select! {
            _ = a.recv() => {}
            _ = b.recv() => {}
            _ = c.recv() => {}
        }
        return;
    }
    // Without them, ending the program is up to whoever started it.
    std::future::pending::<()>().await;
}

async fn lab(l: &LabArgs) -> Result<ExitCode> {
    let desk = Desk::open()?;
    let mut status: Value = desk.call("lab.start", json!({})).await?;
    for t in &l.trouble {
        let known: Vec<&str> =
            list(&status["troubles"]).iter().filter_map(|t| t["trouble"].as_str()).collect();
        if !known.contains(&t.as_str()) {
            return Err(Fault::input(format!("There is no trouble ‘{t}’. Choose from {}", known.join(", "))));
        }
        status = desk.call("lab.trouble", json!({ "trouble": t, "on": true, "minutesAgo": 5.0 })).await?;
    }
    let mut out = anstream::stdout();
    writeln!(
        out,
        "Sign in as {} with {}. Everything here is simulated.\n",
        status["user"], status["password"]
    )?;
    for d in list(&status["devices"]) {
        let of = |f: &str| d[f].as_str().unwrap_or_default().to_owned();
        writeln!(out, "{:<14}{:<10}https://{:<22}ssh {}", of("name"), of("model"), of("api"), of("console"))?;
    }
    writeln!(out, "\nPress Ctrl+C to end it.")?;
    until_stopped().await;
    Ok(ExitCode::SUCCESS)
}

async fn serve(s: &Serve) -> Result<ExitCode> {
    let spare = if s.temporary { Some(desk::spare()?) } else { None };
    let app = match (&spare, &s.folder) {
        (Some(t), _) => App::open(t.path(), desk::in_memory())?,
        (None, Some(f)) => App::open(f, Keys::System)?,
        (None, None) => App::open(&vertex_core::data_folder()?, Keys::System)?,
    };
    app.start();
    if s.lab {
        app.call("lab.start", json!({}), None).await?;
    }
    let (address, run) = serve::open(app.clone(), s.port, s.ui.clone()).await?;
    let mut out = std::io::stdout();
    writeln!(out, "VERTEX is ready. Open this address in a browser on this computer:\n\n  {address}\n")?;
    writeln!(out, "Whoever has the address can use it, so keep it to yourself. Press Ctrl+C to end.")?;
    out.flush()?;
    tokio::select! {
        () = run => {}
        () = until_stopped() => {}
    }
    app.close();
    Ok(ExitCode::SUCCESS)
}

async fn run(cli: Cli) -> Result<ExitCode> {
    match &cli.command {
        Command::Audit(a) => audit(a).await,
        Command::Diff(d) => diff(d).await,
        Command::Trace(t) => trace(t).await,
        Command::Test(t) => test(t).await,
        Command::Rules(r) => {
            let desk = Desk::open()?;
            let m = r.from.open(&desk).await?;
            let filter = r.filter.as_deref().unwrap_or_default();
            // Only a device knows how often its rules have matched.
            if r.from.is_device() && ["hits", "idle"].iter().any(|field| filter.contains(field)) {
                count_matches(&desk, &m, false).await?;
            }
            let subject =
                json!({ "type": "rules", "on": m.on, "everywhere": m.everywhere, "filter": filter });
            let raw = async || m.each(async |on| desk.rules(on, filter).await).await;
            r.out.deliver(&desk, subject, raw).await?;
            Ok(ExitCode::SUCCESS)
        }
        Command::Exposure(e) => {
            let desk = Desk::open()?;
            let m = e.from.open(&desk).await?;
            let subject = json!({ "type": "exposure", "on": m.on, "everywhere": m.everywhere });
            let ask = async |on| desk.call::<Value>("policy.exposure", on).await;
            let raw = async || m.each(async |on| ask(in_full(&on)).await).await;
            e.out.deliver(&desk, subject, raw).await?;
            let found = m.each(ask).await?;
            let results =
                if m.everywhere { list(&found).iter().map(|p| &p["result"]).collect() } else { vec![&found] };
            if results.iter().any(|r| list(&r["external"]).is_empty()) {
                eprintln!("Name the zones that lead outside with --outside.");
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Cleanup(c) => cleanup(c).await,
        Command::Lab(l) => lab(l).await,
        Command::Serve(s) => serve(s).await,
        Command::Licences => {
            std::io::stdout().lock().write_all(vertex_core::licences()?.as_bytes())?;
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    // Certificates nobody knows are part of the work here, not an error.
    let level = if cli.verbose { "info" } else { "error,rustls_platform_verifier=off" };
    let filter = tracing_subscriber::EnvFilter::try_from_env("VERTEX_LOG").unwrap_or_else(|_| level.into());
    tracing_subscriber::fmt().with_env_filter(filter).with_writer(std::io::stderr).init();
    let done =
        tokio::runtime::Builder::new_multi_thread().enable_all().build().map_err(Fault::from).and_then(|r| {
            r.block_on(async {
                tokio::select! {
                    // Commands that only wait for this end well.
                    biased;
                    done = run(cli) => done,
                    // Everything in the temporary folder goes with the rest.
                    () = until_stopped() => Ok(ExitCode::from(130)),
                }
            })
        });
    done.unwrap_or_else(|f| {
        eprintln!("{}", f.message);
        if let Some(print) = &f.fingerprint {
            eprintln!(
                "The device presents the certificate {print}. If that is right, pass it with --fingerprint."
            );
        }
        ExitCode::from(2)
    })
}
