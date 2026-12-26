//! The API over HTTPS, one listener and one certificate per device.

use crate::answers::operate;
use crate::logs::Record;
use crate::machine::{Fate, Fault, Machine, World};
use crate::support::support_file;
use http_body_util::{BodyExt, Full, Limited};
use hyper::body::{Bytes, Incoming};
use hyper::header::HeaderValue;
use hyper::service::service_fn;
use hyper::{Request, Response, StatusCode};
use hyper_util::rt::{TokioIo, TokioTimer};
use std::collections::HashMap;
use std::fmt::Write;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio_rustls::TlsAcceptor;
use vertex_xml::{Doc, escape};

/// Accounts of the lab. They exist nowhere else.
pub const ACCOUNTS: &[(&str, &str, bool)] = &[("admin", "vertex-lab", true), ("audit", "vertex-lab", false)];

pub fn now() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64())
}

fn key_for(user: &str, serial: &str) -> String {
    let h = crate::noise::hash(&[crate::noise::key(user), crate::noise::key(serial)]);
    format!("LABKEY{h:016x}{user}")
}

fn percent_decode(text: &str) -> String {
    let mut out = Vec::with_capacity(text.len());
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let hex = |b: u8| char::from(b).to_digit(16).map(|d| d as u8);
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' => match (bytes.get(i + 1).and_then(|b| hex(*b)), bytes.get(i + 2).and_then(|b| hex(*b))) {
                (Some(a), Some(b)) => {
                    out.push(a * 16 + b);
                    i += 2;
                }
                _ => out.push(b'%'),
            },
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn form(text: &str, into: &mut HashMap<String, String>) {
    for pair in text.split('&').filter(|p| !p.is_empty()) {
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        into.insert(percent_decode(k), percent_decode(v));
    }
}

fn fault(f: &Fault) -> String {
    format!(
        "<response status=\"error\" code=\"{}\"><msg><line>{}</line></msg></response>",
        f.code,
        escape(&f.message)
    )
}

fn success(result: &str) -> String {
    format!("<response status=\"success\"><result>{result}</result></response>")
}

/// What a device sends back.
enum Sent {
    Xml(String),
    File { name: String, data: Vec<u8> },
}

/// Carries out one request, given its fields and the key from the header.
fn answer(
    world: &World,
    machine: &Machine,
    fields: &HashMap<String, String>,
    key: Option<&str>,
) -> (u16, Sent) {
    let get = |k: &str| fields.get(k).map(String::as_str);
    let refuse = || {
        (403, Sent::Xml("<response status=\"error\" code=\"403\"><result><msg>Invalid Credential</msg></result></response>".to_owned()))
    };
    let t = world.now();
    if get("type") == Some("keygen") {
        let known = ACCOUNTS.iter().find(|(u, p, _)| get("user") == Some(*u) && get("password") == Some(*p));
        return match known {
            Some((user, ..)) => {
                (200, Sent::Xml(success(&format!("<key>{}</key>", key_for(user, machine.device.serial)))))
            }
            None => refuse(),
        };
    }
    let key = key.or_else(|| get("key")).unwrap_or_default();
    let Some((user, _, may_change)) =
        ACCOUNTS.iter().find(|(u, ..)| key == key_for(u, machine.device.serial))
    else {
        return refuse();
    };
    let machine = match get("target") {
        Some(serial) if machine.is_panorama() => match world
            .machine(serial)
            .filter(|m| !world.cut_off(m.device.name))
        {
            Some(m) => m,
            None => return (200, Sent::Xml(fault(&Fault::new(17, format!("{serial} is not connected"))))),
        },
        _ => machine,
    };
    for m in &world.machines {
        m.settle(world, t);
    }
    let done = if get("type") == Some("export") {
        export(world, machine, &get, t)
    } else {
        handle(world, machine, user, *may_change, &get, t).map(Sent::Xml)
    };
    let empty = || Sent::Xml("<response status=\"success\" code=\"7\"><result/></response>".into());
    (200, done.unwrap_or_else(|f| if f.code == 7 { empty() } else { Sent::Xml(fault(&f)) }))
}

/// Files a device hands out.
fn export<'f>(
    world: &World,
    machine: &Machine,
    get: &impl Fn(&str) -> Option<&'f str>,
    t: f64,
) -> Result<Sent, Fault> {
    let id = get("job-id").and_then(|v| v.parse().ok()).unwrap_or(0);
    match (get("category").unwrap_or_default(), get("action"), get("from")) {
        ("configuration", ..) => Ok(Sent::Xml(machine.running())),
        ("filters-pcap", _, None) => {
            let files: String =
                machine.captures(world, t)?.iter().map(|(name, _)| format!("<file>/{name}</file>")).collect();
            Ok(Sent::Xml(success(&format!("<dir-listing>{files}</dir-listing>"))))
        }
        ("filters-pcap", _, Some(wanted)) => {
            let found = machine.captures(world, t)?.into_iter().find(|(n, _)| *n == wanted);
            let (name, data) = found.ok_or_else(|| Fault::new(13, format!("{wanted}: No such file")))?;
            Ok(Sent::File { name: name.to_owned(), data })
        }
        ("tech-support", None, _) => {
            let id = machine.start_export(t);
            Ok(Sent::Xml(format!(
                "<response status=\"success\" code=\"19\"><result><msg><line>Exec job enqueued with jobid {id}</line></msg><job>{id}</job></result></response>"
            )))
        }
        ("tech-support", Some("status"), _) => {
            let done = machine.export(id, t)?;
            let (status, result) = if done == 100 { ("FIN", "OK") } else { ("ACT", "PEND") };
            Ok(Sent::Xml(success(&format!(
                "<job><id>{id}</id><user/><type>Exec</type><status>{status}</status><stoppable>no</stoppable><result>{result}</result><progress>{done}</progress><details/><warnings/><resultfile>//tmp/techsupport.tgz</resultfile></job>"
            ))))
        }
        ("tech-support", Some("get"), _) if machine.export(id, t)? == 100 => {
            let data = support_file(machine, world, t)?;
            machine.finish_export(id);
            Ok(Sent::File { name: format!("techsupport-{id}.tgz"), data })
        }
        ("tech-support", Some("finish"), _) => {
            machine.finish_export(id);
            Ok(Sent::Xml(format!("<response status=\"success\"><msg>Job {id} removed.</msg></response>")))
        }
        _ => Err(Fault::new(17, "category is not supported")),
    }
}

fn handle<'f>(
    world: &World,
    machine: &Machine,
    user: &str,
    may_change: bool,
    get: &impl Fn(&str) -> Option<&'f str>,
    t: f64,
) -> Result<String, Fault> {
    let denied = || Fault::new(16, "Unauthorized request");
    match get("type").unwrap_or_default() {
        "op" => {
            let cmd = get("cmd").ok_or_else(|| Fault::new(17, "cmd is missing"))?;
            let doc = Doc::parse(cmd.as_bytes()).map_err(|e| Fault::new(17, e.to_string()))?;
            let changes = doc.root().tag() == "load" || cmd.contains("<state>");
            if matches!(doc.root().tag(), "clear" | "load" | "request" | "set") && !may_change && changes {
                return Err(denied());
            }
            operate(machine, world, doc.root(), t).map(|r| success(&r))
        }
        "config" => {
            let action = get("action").unwrap_or("get");
            if !matches!(action, "get" | "show") && !may_change {
                return Err(denied());
            }
            if action == "multi-config" {
                let element = get("element").ok_or_else(|| Fault::new(17, "element is missing"))?;
                return machine.configure_all(user, element);
            }
            let body = machine.configure(user, action, |k| get(k).map(str::to_owned))?;
            Ok(match action {
                "get" | "show" if body.is_empty() => {
                    "<response status=\"success\" code=\"7\"><result/></response>".into()
                }
                "get" | "show" => format!(
                    "<response status=\"success\" code=\"19\"><result total-count=\"1\" count=\"1\">{body}</result></response>"
                ),
                _ => {
                    "<response status=\"success\" code=\"20\"><msg>command succeeded</msg></response>".into()
                }
            })
        }
        "commit" => {
            if !may_change {
                return Err(denied());
            }
            let doc = Doc::parse(get("cmd").unwrap_or("<commit/>").as_bytes())
                .map_err(|e| Fault::new(17, e.to_string()))?;
            let root = doc.root();
            let id = if get("action") == Some("all") {
                let groups = root.at("shared-policy/device-group").into_iter().flat_map(|g| g.entries());
                let groups: Vec<String> = groups.filter_map(|g| g.name()).map(str::to_owned).collect();
                Some(machine.push(world, user, &groups, t))
            } else {
                machine.commit(user, root.text_at("description").unwrap_or_default(), t)
            };
            Ok(match id {
                Some(id) => format!("<response status=\"success\" code=\"19\"><result><msg><line>Commit job enqueued with jobid {id}</line></msg><job>{id}</job></result></response>"),
                None => "<response status=\"success\" code=\"13\"><msg>There are no changes to commit.</msg></response>".into(),
            })
        }
        "log" => logs(world, machine, get, t),
        "version" => Ok(success(&format!(
            "<sw-version>{}</sw-version><multi-vsys>off</multi-vsys><model>{}</model><serial>{}</serial>",
            machine.device.version, machine.device.model, machine.device.serial
        ))),
        other => Err(Fault::new(17, format!("type '{other}' is not supported"))),
    }
}

fn logs<'f>(
    world: &World,
    machine: &Machine,
    get: &impl Fn(&str) -> Option<&'f str>,
    t: f64,
) -> Result<String, Fault> {
    let number = |k: &str, or: usize| get(k).and_then(|v| v.parse().ok()).unwrap_or(or);
    match get("action") {
        Some("get") => {
            let id = number("job-id", 0) as u64;
            Ok(match machine.query(world, id, t)? {
                None => format!(
                    "<response status=\"success\"><result><job><status>ACT</status><id>{id}</id></job><log><logs count=\"0\" progress=\"40\"/></log></result></response>"
                ),
                Some(list) => success(&format!(
                    "<job><status>FIN</status><id>{id}</id></job><log>{}</log>",
                    records(&list)
                )),
            })
        }
        Some("finish") => {
            machine.finish_query(number("job-id", 0) as u64);
            Ok(success("<msg><line>log retrieval job dismissed</line></msg>"))
        }
        _ => {
            let kind = get("log-type").ok_or_else(|| Fault::new(17, "log-type is missing"))?;
            let id = machine.start_query(
                kind,
                get("query").unwrap_or_default(),
                number("nlogs", 20),
                number("skip", 0),
                get("dir") == Some("forward"),
                t,
            )?;
            Ok(format!(
                "<response status=\"success\" code=\"19\"><result><msg><line>query job enqueued with jobid {id}</line></msg><job>{id}</job></result></response>"
            ))
        }
    }
}

fn records(list: &[Record]) -> String {
    let mut out = format!("<logs count=\"{}\" progress=\"100\">", list.len());
    for r in list {
        out.push_str("<entry>");
        for (k, v) in r {
            let _ = write!(out, "<{k}>{}</{k}>", escape(v));
        }
        out.push_str("</entry>");
    }
    out + "</logs>"
}

async fn serve_one(
    world: Arc<World>,
    device: usize,
    request: Request<Incoming>,
) -> std::io::Result<Response<Full<Bytes>>> {
    let mut fields = HashMap::new();
    form(request.uri().query().unwrap_or_default(), &mut fields);
    let key = request.headers().get("X-PAN-KEY").and_then(|v| v.to_str().ok()).map(str::to_owned);
    let known = request.uri().path().trim_end_matches('/') == "/api";
    let body = Limited::new(request.into_body(), 64 << 20).collect().await;
    let nothing = || Sent::Xml(String::new());
    let broken = || Err(std::io::Error::from(std::io::ErrorKind::ConnectionAborted));
    if world.cut_off(world.machines[device].device.name) {
        return broken();
    }
    let mut fate = None;
    let (status, mut sent) = match body {
        Ok(b) if known => {
            form(&String::from_utf8_lossy(&b.to_bytes()), &mut fields);
            let meddler = world.meddler.read().clone();
            fate = meddler.and_then(|m| m(world.machines[device].device.name, &fields));
            match fate {
                Some(Fate::Lost) => return broken(),
                Some(Fate::Slow(time)) => tokio::time::sleep(time).await,
                Some(Fate::NotPassedOn) => {
                    fields.remove("target");
                }
                _ => {}
            }
            // Policy questions take a while, and other devices should not wait.
            let work = move || answer(&world, &world.machines[device], &fields, key.as_deref());
            tokio::task::spawn_blocking(work).await.unwrap_or_else(|_| (500, nothing()))
        }
        Ok(_) => (404, nothing()),
        Err(_) => (413, nothing()),
    };
    match (fate, &mut sent) {
        (Some(Fate::Unanswered), _) => return broken(),
        (Some(Fate::Altered(change)), Sent::Xml(text)) => *text = change(std::mem::take(text)),
        _ => {}
    }
    let (kind, file, data) = match sent {
        Sent::Xml(text) => ("application/xml; charset=UTF-8", None, Bytes::from(text)),
        Sent::File { name, data } => ("application/octet-stream", Some(name), Bytes::from(data)),
    };
    let mut response = Response::new(Full::new(data));
    *response.status_mut() = StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);
    let headers = response.headers_mut();
    headers.insert("content-type", HeaderValue::from_static(kind));
    if let Some(v) = file.and_then(|f| HeaderValue::from_str(&format!("attachment; filename={f}")).ok()) {
        headers.insert("content-disposition", v);
    }
    Ok(response)
}

/// Answers connections until told to stop.
pub async fn listen(
    world: Arc<World>,
    device: usize,
    listener: TcpListener,
    tls: TlsAcceptor,
    mut stop: watch::Receiver<bool>,
) {
    loop {
        let accepted: std::io::Result<(tokio::net::TcpStream, SocketAddr)> = tokio::select! {
            a = listener.accept() => a,
            _ = stop.changed() => return,
        };
        let Ok((stream, _)) = accepted else { continue };
        if world.cut_off(world.machines[device].device.name) {
            continue;
        }
        let (world, tls, mut stop) = (world.clone(), tls.clone(), stop.clone());
        tokio::spawn(async move {
            let _ = stream.set_nodelay(true);
            let Ok(Ok(stream)) = tokio::time::timeout(Duration::from_secs(10), tls.accept(stream)).await
            else {
                return;
            };
            let service = service_fn(move |r| serve_one(world.clone(), device, r));
            let connection = hyper::server::conn::http1::Builder::new()
                .timer(TokioTimer::new())
                .serve_connection(TokioIo::new(stream), service);
            tokio::select! {
                r = connection => { let _ = r.map_err(|e| tracing::debug!(error = %e, "lab connection ended")); }
                _ = stop.changed() => {}
            }
        });
    }
}
