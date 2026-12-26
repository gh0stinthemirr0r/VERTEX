//! Following a session through one firewall, or through all of them, and
//! checking the answer against the real thing.

use crate::app::Call;
use crate::fault::{Fault, FaultKind, Result};
use crate::links::split;
use crate::models::On;
use rustc_hash::FxHashMap;
use serde::{Deserialize, Serialize};
use std::net::IpAddr;
use ts_rs::TS;
use vertex_engine::{
    Fib, Hop, Packet, Path, Route, RouteSource, RouteTable, RuleLink, Stage, Told, Trace, path as follow,
    trace as walk,
};
use vertex_estate::{EstateKind, Name};
use vertex_net::Cidr;
use vertex_panos::logs::{LogEntry, LogKind, LogQuery};
use vertex_panos::read::{PolicyTest, RouteState, SessionState};

/// A routing table as the device reports it, ready for lookups.
pub fn live_fib(routes: &[RouteState]) -> Fib {
    let mut tables: FxHashMap<Name, RouteTable> = FxHashMap::default();
    for r in routes.iter().filter(|r| r.active) {
        let Some(prefix) = cidr(&r.destination) else { continue };
        let hop = r.next_hop.trim();
        let source = match r.source.as_str() {
            "connected" => RouteSource::Connected,
            "static" => RouteSource::Static,
            "ospf" => RouteSource::Ospf,
            "bgp" => RouteSource::Bgp,
            "rip" => RouteSource::Rip,
            _ => RouteSource::Other,
        };
        let hop = if source == RouteSource::Connected {
            Hop::Direct
        } else if let Some(router) = hop.strip_prefix("vr ").or_else(|| hop.strip_prefix("lr ")) {
            Hop::Router(router.trim().into())
        } else if hop.eq_ignore_ascii_case("discard") {
            Hop::Discard
        } else {
            match hop.parse::<IpAddr>() {
                Ok(ip) if !ip.is_unspecified() => Hop::Address(ip),
                _ => Hop::Interface,
            }
        };
        let route = Route {
            prefix,
            hop,
            interface: r.interface.as_deref().map(Into::into),
            source,
            distance: source.distance(),
            metric: r.metric,
        };
        tables.entry(r.router.as_str().into()).or_default().insert(route);
    }
    Fib { tables, incomplete: Vec::new() }
}

fn cidr(text: &str) -> Option<Cidr> {
    let (ip, len) = text.split_once('/')?;
    Cidr::new(ip.parse().ok()?, len.parse().ok()?)
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct TraceRequest {
    pub on: On,
    pub packet: Packet,
    /// Use the routing table the firewall has now, not the one its
    /// configuration describes.
    pub live_routes: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Traced {
    pub trace: Trace,
    /// The firewall it was followed through, as a source.
    pub device: Option<String>,
    /// Whether routes came from the firewall itself.
    pub live_routes: bool,
}

/// Refuses what cannot be a session. Followed all the same, it would end at a
/// missing route, which is not the reason.
fn possible(p: &Packet) -> Result<()> {
    if p.source.is_ipv4() == p.destination.is_ipv4() {
        return Ok(());
    }
    Err(Fault::input("A session has two IPv4 addresses or two IPv6 addresses, not one of each"))
}

pub async fn packet(call: &Call, q: TraceRequest) -> Result<Traced> {
    possible(&q.packet)?;
    let source = q.on.source.clone();
    let device = call.look(&q.on, move |l| Ok(only(&l.devices(&source)))).await?;
    let fib = match (&device, q.live_routes) {
        (Some(d), true) => Some(live_fib(&call.ask(d, async |c| c.routes().await).await?)),
        _ => None,
    };
    let live_routes = fib.is_some();
    let trace = call
        .look(&q.on.clone(), move |l| Ok(walk(&l.view, &l.model.context, fib.as_ref(), &q.packet)))
        .await?;
    Ok(Traced { trace, device, live_routes })
}

/// The firewall, if the policy runs on just one.
fn only(devices: &[(String, String)]) -> Option<String> {
    match devices {
        [(source, _)] => Some(source.clone()),
        _ => None,
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct PathRequest {
    pub on: On,
    pub packet: Packet,
    /// Ask every firewall on the way for the routes it has now.
    pub live_routes: bool,
}

/// Follows a session from firewall to firewall.
pub async fn path(call: &Call, q: PathRequest) -> Result<Path> {
    possible(&q.packet)?;
    let model = call.app.model(&q.on).await?;
    let connection = split(&q.on.source).0.to_owned();
    let source_of = |serial: &str| match model.estate.kind {
        EstateKind::Firewall => q.on.source.clone(),
        EstateKind::Panorama => format!("{connection}/{serial}"),
    };
    // The half of a pair that stands by has the same addresses and does nothing.
    let standby =
        call.app.sources()?.into_iter().filter(|s| {
            s.parent.as_deref() == Some(connection.as_str()) && s.role.as_deref() == Some("passive")
        });
    let mut told = Told { standby: standby.map(|s| s.serial).collect(), ..Told::default() };
    let mut silent: Vec<(String, String)> = Vec::new();
    loop {
        let (model, packet) = (model.clone(), q.packet.clone());
        let (back, found) = call
            .work(move || {
                let found = follow(&model.estate, &model.context, &told, &packet);
                Ok((told, found))
            })
            .await?;
        told = back;
        let Some(mut path) = found else {
            let whom = q.packet.source;
            return Err(Fault::missing(format!(
                "No firewall in this configuration has a network with {whom}"
            )));
        };
        // Routes can lead to firewalls that were not on the way before.
        let asked = |serial: &str| silent.iter().any(|(s, _)| s == serial);
        let new = path.hops.iter().filter(|h| q.live_routes && !h.live_routes && !asked(&h.serial));
        let new: Vec<(String, String)> = new.map(|h| (h.serial.clone(), h.device.clone())).collect();
        if new.is_empty() {
            for h in &mut path.hops {
                let why = silent.iter().find(|(s, _)| *s == h.serial);
                h.trace.caveats.extend(why.map(|(_, why)| why.clone()));
            }
            return Ok(path);
        }
        let answers = new.into_iter().map(async |(serial, name)| {
            let routes = call.ask(&source_of(&serial), async |c| c.routes().await).await;
            (serial, name, routes)
        });
        for (serial, name, routes) in futures::future::join_all(answers).await {
            match routes {
                Ok(r) => drop(told.routes.insert(serial, live_fib(&r))),
                Err(f) => silent.push((
                    serial,
                    format!(
                        "{name} did not tell its routes, so those in the configuration count: {}",
                        f.message
                    ),
                )),
            }
        }
    }
}

// ------------------------------------------------------------ confirmation ---

/// One question put to the firewall, next to what was worked out here.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Checked {
    pub what: String,
    pub command: String,
    pub expected: String,
    pub got: String,
    /// `None` when the firewall could not say.
    pub agrees: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Confirmation {
    pub device: String,
    pub checks: Vec<Checked>,
}

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct ConfirmRequest {
    pub device: String,
    pub trace: Trace,
}

/// Asks the firewall itself what it would do.
pub async fn confirm(call: &Call, q: ConfirmRequest) -> Result<Confirmation> {
    let t = &q.trace;
    let p = &t.packet;
    let rule_at = |stage| t.steps.iter().find(|s| s.stage == stage).and_then(|s| s.rule.as_ref());
    let session = |to: &Option<String>| {
        let mut fields: Vec<(&'static str, String)> = Vec::new();
        let mut add = |name, value: Option<String>| fields.extend(value.map(|v| (name, v)));
        add("from", p.from.clone());
        add("to", to.clone());
        add("source", Some(p.source.to_string()));
        add("destination", Some(p.destination.to_string()));
        add("protocol", Some(p.protocol.to_string()));
        add("destination-port", Some(p.port).filter(|p| *p > 0).map(|p| p.to_string()));
        fields
    };

    // What each kind of policy is asked with.
    let mut security = session(&p.to);
    security.extend(p.application.clone().map(|a| ("application", a)));
    security.extend(p.category.clone().map(|c| ("category", c)));
    security.extend(p.user.clone().map(|u| ("source-user", u)));
    let mut forwarding = session(&None);
    forwarding.extend(p.application.clone().map(|a| ("application", a)));
    forwarding.extend(p.user.clone().map(|u| ("source-user", u)));

    // Forwarding and NAT rules are only worth a line where one side names one.
    let mut checks = Vec::new();
    let ask = async |test, what, fields, rule| matched(call, &q.device, test, what, fields, rule).await;
    let rule = rule_at(Stage::PolicyForwarding);
    let check = ask(PolicyTest::Forwarding, "Policy-based forwarding", forwarding, rule).await?;
    if rule.is_some() || check.agrees == Some(false) {
        checks.push(check);
    } else if let Some(check) = route(call, &q.device, t).await? {
        // The routing table decides when no rule sends the session elsewhere.
        checks.push(check);
    }
    if t.nat_zone.is_some() {
        let rule = rule_at(Stage::Nat);
        let check = ask(PolicyTest::Nat, "NAT", session(&t.nat_zone), rule).await?;
        if rule.is_some() || check.agrees == Some(false) {
            checks.push(check);
        }
    }
    checks.push(ask(PolicyTest::Security, "Security policy", security, t.rule.as_ref()).await?);
    Ok(Confirmation { device: q.device.clone(), checks })
}

/// Asks which rule a kind of policy would apply, and compares it with ours.
async fn matched(
    call: &Call,
    device: &str,
    test: PolicyTest,
    what: &str,
    fields: Vec<(&'static str, String)>,
    ours: Option<&RuleLink>,
) -> Result<Checked> {
    const NONE: &str = "no rule";
    let (got, agrees) = match call.ask(device, async |c| c.policy_match(test, &fields).await).await {
        Ok(Some(name)) => {
            let same = ours.is_some_and(|r| r.name == name);
            (name, Some(same))
        }
        // The default rules are not always reported.
        Ok(None) => (NONE.to_owned(), Some(ours.is_none_or(|r| r.name.ends_with("-default")))),
        Err(e) if e.kind == FaultKind::Refused => (e.message, None),
        Err(e) => return Err(e),
    };
    let words: Vec<String> = fields.iter().map(|(k, v)| format!("{k} {}", vertex_estate::quote(v))).collect();
    Ok(Checked {
        what: what.into(),
        command: format!("test {} {}", test.command(), words.join(" ")),
        expected: ours.map_or_else(|| NONE.to_owned(), |r| r.name.clone()),
        got,
        agrees,
    })
}

/// Asks where the routing table sends the session.
async fn route(call: &Call, device: &str, t: &Trace) -> Result<Option<Checked>> {
    let Some(egress) = &t.egress else { return Ok(None) };
    let Some((router, advanced)) = router_of(call, device, egress).await? else { return Ok(None) };
    let target = t.sent_destination;
    let (tree, kind) =
        if advanced { ("advanced-routing", "logical-router") } else { ("routing", "virtual-router") };
    let name = vertex_xml::escape(&router).into_owned();
    let cmd = format!(
        "<test><{tree}><fib-lookup><{kind}>{name}</{kind}><ip>{target}</ip></fib-lookup></{tree}></test>"
    );
    let (got, agrees) = match call.ask(device, async |c| c.op(&cmd).await).await {
        Ok(reply) => {
            let of = |tag: &str| {
                reply.result().descend().find(|n| n.tag() == tag).map(|n| n.text().trim().to_owned())
            };
            match of("interface").filter(|i| !i.is_empty()) {
                Some(i) => {
                    let via = of("ip").filter(|v| !v.is_empty()).map(|v| format!(" via {v}"));
                    (format!("{i}{}", via.unwrap_or_default()), Some(i == *egress))
                }
                None => (reply.text(), None),
            }
        }
        Err(e) if e.kind == FaultKind::Refused => (e.message, None),
        Err(e) => return Err(e),
    };
    let via = t.gateway.map(|g| format!(" via {g}")).unwrap_or_default();
    Ok(Some(Checked {
        what: "Route".into(),
        command: format!("test {tree} fib-lookup {kind} {} ip {target}", vertex_estate::quote(&router)),
        expected: format!("{egress}{via}"),
        got,
        agrees,
    }))
}

/// The router an interface belongs to, and whether it is a logical one.
async fn router_of(call: &Call, device: &str, interface: &str) -> Result<Option<(String, bool)>> {
    let (list, info) = call
        .ask(device, async |c| {
            let (list, info) = futures::join!(c.interfaces(), c.system_info());
            Ok((list?, info?))
        })
        .await?;
    let found = list.into_iter().find(|i| i.name == interface).and_then(|i| i.router);
    Ok(found.map(|r| (r, info.advanced_routing)))
}

// ---------------------------------------------------------------- evidence ---

#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EvidenceRequest {
    pub device: String,
    pub packet: Packet,
}

/// Real sessions like the one that was traced.
#[derive(Debug, Clone, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(rename = "SessionEvidence")]
pub struct Evidence {
    pub sessions: Vec<SessionState>,
    /// The latest first.
    pub logs: Vec<LogEntry>,
    /// There are older entries as well.
    pub older: bool,
    pub filter: String,
    pub problems: Vec<String>,
}

pub async fn evidence(call: &Call, q: EvidenceRequest) -> Result<Evidence> {
    let p = &q.packet;
    let (source, destination, port) = (p.source.to_string(), p.destination.to_string(), p.port.to_string());
    let mut wanted = vec![("source", source.as_str()), ("destination", destination.as_str())];
    let mut filter = format!("( addr.src in {source} ) and ( addr.dst in {destination} )");
    if p.port > 0 {
        wanted.push(("destination-port", port.as_str()));
        filter.push_str(&format!(" and ( port.dst eq {port} )"));
    }
    let query = LogQuery { kind: LogKind::Traffic, filter: filter.clone(), limit: 51, skip: 0 };
    let (sessions, logs) =
        call.ask(&q.device, async |c| Ok(futures::join!(c.sessions(&wanted), c.logs(&query)))).await?;
    let mut problems = Vec::new();
    let sessions = sessions.unwrap_or_else(|e| {
        problems.push(e.to_string());
        Vec::new()
    });
    let mut logs = logs.unwrap_or_else(|e| {
        problems.push(e.to_string());
        Vec::new()
    });
    let older = logs.len() > 50;
    logs.truncate(50);
    Ok(Evidence { sessions, logs, older, filter, problems })
}
