//! What devices report, as typed values.
//!
//! Fields come and go between releases, so every reader takes what is there
//! and leaves the rest empty instead of failing.

use crate::client::{Client, JobStatus};
use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vertex_xml::NodeRef;

fn text(n: NodeRef<'_>, path: &str) -> String {
    n.text_at(path).unwrap_or_default().trim().to_owned()
}

fn some(n: NodeRef<'_>, path: &str) -> Option<String> {
    let t = n.text_at(path)?.trim();
    (!t.is_empty() && !matches!(t, "unknown" | "N/A" | "none" | "[n/a]")).then(|| t.to_owned())
}

/// The number at the start of a value such as `1000/full` or `12 %`.
fn number(n: NodeRef<'_>, path: &str) -> u64 {
    let t = n.text_at(path).unwrap_or_default().trim();
    let end = t.find(|c: char| !c.is_ascii_digit()).unwrap_or(t.len());
    t[..end].parse().unwrap_or(0)
}

fn yes(n: NodeRef<'_>, path: &str) -> bool {
    matches!(n.text_at(path), Some("yes" | "True" | "true" | "on"))
}

/// Entries of the nearest list below `node`, wherever this version nests it.
fn entries<'a>(node: NodeRef<'a>) -> Vec<NodeRef<'a>> {
    if node.entries().next().is_some() {
        return node.entries().collect();
    }
    let list = node.descend().find(|n| n.entries().next().is_some());
    list.into_iter().flat_map(|l| l.entries()).collect()
}

/// A report that has one constructor and derives everything it needs.
macro_rules! record {
    ($(#[$doc:meta])* $name:ident { $($(#[$attr:meta])* $field:ident : $ty:ty),* $(,)? }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, TS)]
        #[serde(rename_all = "camelCase")]
        pub struct $name { $($(#[$attr])* pub $field: $ty),* }
    };
}

// ------------------------------------------------------------------ system ---

record!(SystemInfo {
    hostname: String,
    model: String,
    family: String,
    serial: String,
    version: String,
    address: String,
    uptime: String,
    #[ts(type = "number")]
    uptime_seconds: u64,
    applications: Option<String>,
    /// When that release was published, as `2026-12-18`.
    applications_from: Option<String>,
    threats: Option<String>,
    antivirus: Option<String>,
    wildfire: Option<String>,
    url_filtering: Option<String>,
    is_panorama: bool,
    multi_vsys: bool,
    advanced_routing: bool,
    mode: String,
    certificate: Option<String>,
    /// It belongs to the lab of VERTEX. No real device says that.
    #[serde(default)]
    simulated: bool,
});

/// `12 days, 3:04:05` in seconds.
fn duration(text: &str) -> u64 {
    let (days, clock) = match text.split_once("day") {
        Some((d, rest)) => {
            (d.trim().parse().unwrap_or(0), rest.trim_start_matches('s').trim_start_matches(','))
        }
        None => (0, text),
    };
    let clock = clock.trim().split(':').fold(0u64, |acc, p| acc * 60 + p.trim().parse::<u64>().unwrap_or(0));
    days * 86_400 + clock
}

impl SystemInfo {
    pub fn parse(result: NodeRef<'_>) -> Self {
        let s = result.child("system").unwrap_or(result);
        let model = text(s, "model");
        Self {
            hostname: text(s, "hostname"),
            is_panorama: model.starts_with("Panorama")
                || model.starts_with("M-")
                || text(s, "family") == "pc",
            model,
            family: text(s, "family"),
            serial: text(s, "serial"),
            version: text(s, "sw-version"),
            address: text(s, "ip-address"),
            uptime_seconds: duration(&text(s, "uptime")),
            uptime: text(s, "uptime"),
            applications: some(s, "app-version"),
            applications_from: some(s, "app-release-date")
                .and_then(|d| d.get(..10).map(|d| d.replace('/', "-")))
                .filter(|d| d.starts_with("20")),
            threats: some(s, "threat-version").filter(|v| v != "0"),
            antivirus: some(s, "av-version").filter(|v| v != "0"),
            wildfire: some(s, "wildfire-version").filter(|v| v != "0"),
            url_filtering: some(s, "url-filtering-version"),
            multi_vsys: yes(s, "multi-vsys"),
            advanced_routing: yes(s, "advanced-routing"),
            mode: text(s, "operational-mode"),
            certificate: some(s, "device-certificate-status"),
            simulated: yes(s, "vertex-lab"),
        }
    }
}

record!(LinkState { name: String, up: bool });

record!(HaState {
    enabled: bool,
    mode: String,
    state: String,
    peer_state: Option<String>,
    peer_address: Option<String>,
    peer_connected: bool,
    /// `synchronized`, or what is wrong with it.
    sync: Option<String>,
    priority: Option<u32>,
    preemptive: bool,
    #[ts(type = "number")]
    seconds_in_state: u64,
    last_reason: Option<String>,
    /// Control and data links towards the peer.
    links: Vec<LinkState>,
    /// Interfaces and paths that decide about failover.
    monitored: Vec<LinkState>,
});

impl HaState {
    /// Whether it leaves the work to its partner.
    pub fn stands_by(&self) -> bool {
        self.enabled && !self.state.to_ascii_lowercase().starts_with("active")
    }

    pub fn parse(result: NodeRef<'_>) -> Self {
        if !yes(result, "enabled") {
            return Self::default();
        }
        // Panorama reports without a group.
        let g = result.child("group").unwrap_or(result);
        let peer = g.child("peer-info");
        let up = |n: NodeRef<'_>, path: &str| n.text_at(path) == Some("up");
        let links = peer.into_iter().flat_map(|p| {
            ["conn-ha1", "conn-ha1-backup", "conn-ha2", "conn-ha2-backup"].into_iter().filter_map(
                move |tag| {
                    let status = p.child(tag)?;
                    let name = tag.trim_start_matches("conn-").replace("ha", "HA");
                    Some(LinkState { name, up: status.text_at("conn-status") == Some("up") })
                },
            )
        });
        let watched = ["link-monitoring", "path-monitoring"].into_iter().filter_map(|t| g.child(t));
        let monitored = watched.flat_map(|w| {
            let all: Vec<NodeRef<'_>> =
                w.descend().filter(|n| n.tag() == "entry" && n.child("status").is_some()).collect();
            all.into_iter().map(|e| LinkState { name: text(e, "name"), up: up(e, "status") })
        });
        Self {
            enabled: true,
            mode: text(g, "mode"),
            state: text(g, "local-info/state"),
            peer_state: some(g, "peer-info/state"),
            peer_address: some(g, "peer-info/mgmt-ip")
                .map(|a| a.split('/').next().unwrap_or_default().to_owned()),
            peer_connected: peer.is_some_and(|p| up(p, "conn-status")),
            sync: some(g, "running-sync"),
            priority: g.parse_at("local-info/priority"),
            preemptive: yes(g, "local-info/preemptive"),
            seconds_in_state: number(g, "local-info/state-duration"),
            last_reason: some(g, "local-info/state-reason").filter(|r| r != "User requested"),
            links: links.collect(),
            monitored: monitored.collect(),
        }
    }
}

record!(SessionStats {
    #[ts(type = "number")]
    active: u64,
    #[ts(type = "number")]
    maximum: u64,
    #[ts(type = "number")]
    tcp: u64,
    #[ts(type = "number")]
    udp: u64,
    #[ts(type = "number")]
    icmp: u64,
    #[ts(type = "number")]
    per_second: u64,
    #[ts(type = "number")]
    packets_per_second: u64,
    #[ts(type = "number")]
    kilobits_per_second: u64,
});

impl SessionStats {
    pub fn parse(r: NodeRef<'_>) -> Self {
        Self {
            active: number(r, "num-active"),
            maximum: number(r, "num-max"),
            tcp: number(r, "num-tcp"),
            udp: number(r, "num-udp"),
            icmp: number(r, "num-icmp"),
            per_second: number(r, "cps"),
            packets_per_second: number(r, "pps"),
            kilobits_per_second: number(r, "kbps"),
        }
    }
}

record!(Core {
    processor: String,
    id: u32,
    /// Percent, newest first.
    load: Vec<u8>,
});

record!(DataPlane {
    cores: Vec<Core>,
    /// Percent, newest first. The busiest processor counts.
    sessions: Vec<u8>,
    buffers: Vec<u8>,
    descriptors: Vec<u8>,
});

fn series(n: NodeRef<'_>) -> Vec<u8> {
    n.text_at("value").unwrap_or_default().split(',').filter_map(|v| v.trim().parse().ok()).collect()
}

/// The higher of two series, point by point.
fn highest(into: &mut Vec<u8>, other: &[u8]) {
    into.resize(into.len().max(other.len()), 0);
    for (a, b) in into.iter_mut().zip(other) {
        *a = (*a).max(*b);
    }
}

impl DataPlane {
    /// Reads `show running resource-monitor`, whichever period was asked for.
    pub fn parse(result: NodeRef<'_>) -> Self {
        let mut out = Self::default();
        let processors = result.descend().find(|n| n.tag() == "data-processors");
        for dp in processors.into_iter().flat_map(|p| p.children()) {
            let Some(period) = dp.children().next() else { continue };
            for e in period.child("cpu-load-average").into_iter().flat_map(|c| c.entries()) {
                let id = number(e, "coreid") as u32;
                out.cores.push(Core { processor: dp.tag().to_owned(), id, load: series(e) });
            }
            for e in period.child("resource-utilization").into_iter().flat_map(|c| c.entries()) {
                let name = text(e, "name");
                if name.contains("maximum") {
                    continue;
                }
                let into = match name.split(" (").next().unwrap_or_default() {
                    "session" => &mut out.sessions,
                    "packet buffer" => &mut out.buffers,
                    "packet descriptor" => &mut out.descriptors,
                    _ => continue,
                };
                highest(into, &series(e));
            }
        }
        out
    }

    /// Load averaged over the cores that forward traffic, newest first.
    pub fn load(&self) -> Vec<f32> {
        // Core 0 runs the data plane's own housekeeping and reads zero.
        let working: Vec<&Core> = self.cores.iter().filter(|c| c.id != 0 || self.cores.len() == 1).collect();
        let len = working.iter().map(|c| c.load.len()).max().unwrap_or(0);
        let at = |i: usize| working.iter().filter_map(|c| c.load.get(i)).map(|v| f32::from(*v)).sum::<f32>();
        (0..len).map(|i| at(i) / working.len().max(1) as f32).collect()
    }
}

record!(ManagementPlane {
    cpu: f32,
    memory: f32,
    swap: f32,
    load: f32,
    #[ts(type = "number")]
    memory_total_mb: u64,
});

impl ManagementPlane {
    /// Reads the output of `show system resources`, old and new formats.
    pub fn parse(report: &str) -> Self {
        let mut out = Self::default();
        let figure = |line: &str, unit: &str| -> Option<f64> {
            let at = line.find(unit)?;
            let before = line[..at].trim_end().trim_end_matches('%');
            let start = before.rfind(|c: char| !c.is_ascii_digit() && c != '.').map_or(0, |i| i + 1);
            before[start..].parse().ok()
        };
        for line in report.lines() {
            if let Some((_, rest)) = line.split_once("load average:") {
                out.load = rest.split(',').next().and_then(|v| v.trim().parse().ok()).unwrap_or(0.0);
            } else if line.contains("Cpu(s)") {
                let idle = figure(line, " id").or_else(|| figure(line, "id")).unwrap_or(100.0);
                out.cpu = (100.0 - idle).clamp(0.0, 100.0) as f32;
            // This line also mentions memory, so it has to be recognised first.
            } else if line.contains("Swap") && line.contains("total") {
                let total = figure(line, "k total").or_else(|| figure(line, " total")).unwrap_or(0.0);
                let used = figure(line, "k used").or_else(|| figure(line, " used")).unwrap_or(0.0);
                if total > 0.0 {
                    out.swap = (100.0 * used / total) as f32;
                }
            } else if line.contains("Mem") && line.contains("total") {
                let kb = line.contains("k total") || line.contains("KiB");
                let total = figure(line, "k total").or_else(|| figure(line, " total")).unwrap_or(0.0);
                let free = figure(line, "k free").or_else(|| figure(line, " free")).unwrap_or(0.0);
                let cache = figure(line, " buff/cache").unwrap_or(0.0);
                out.memory_total_mb = if kb { total / 1024.0 } else { total } as u64;
                if total > 0.0 {
                    out.memory = (100.0 * (total - free - cache) / total).clamp(0.0, 100.0) as f32;
                }
            }
        }
        out
    }
}

record!(Partition { mount: String, size: String, used: String, percent: u8 });

/// Reads the output of `show system disk-space`.
pub fn partitions(report: &str) -> Vec<Partition> {
    let rows = report.lines().filter_map(|l| {
        let f: Vec<&str> = l.split_whitespace().collect();
        let percent = f.get(4)?.strip_suffix('%')?.parse().ok()?;
        Some(Partition {
            mount: (*f.get(5)?).to_owned(),
            size: f[1].to_owned(),
            used: f[2].to_owned(),
            percent,
        })
    });
    rows.filter(|p| !p.mount.starts_with("/dev") && !p.mount.starts_with("/sys")).collect()
}

record!(Sensor {
    /// `thermal`, `fan`, `power` or `power-supply`.
    kind: String,
    name: String,
    value: Option<f32>,
    unit: String,
    alarm: bool,
});

pub fn sensors(result: NodeRef<'_>) -> Vec<Sensor> {
    let mut out = Vec::new();
    for group in result.children() {
        for e in group.descend().filter(|n| n.tag() == "entry") {
            let (tag, unit) = match group.tag() {
                "thermal" => ("DegreesC", "°C"),
                "fan" => ("RPMs", "rpm"),
                "power" => ("Volts", "V"),
                _ => ("", ""),
            };
            out.push(Sensor {
                kind: group.tag().to_owned(),
                name: text(e, "description"),
                value: e.parse_at(tag),
                unit: unit.to_owned(),
                alarm: yes(e, "alarm") || e.text_at("Inserted") == Some("False"),
            });
        }
    }
    out
}

record!(TimeServer { name: String, status: String, reachable: bool });

record!(TimeSync {
    /// The server the clock follows, if any.
    source: Option<String>,
    servers: Vec<TimeServer>,
});

pub fn time_sync(result: NodeRef<'_>) -> TimeSync {
    let servers = result.children().filter(|n| n.tag().starts_with("ntp-server"));
    TimeSync {
        source: some(result, "synched").filter(|s| !s.eq_ignore_ascii_case("local")),
        servers: servers
            .map(|n| TimeServer {
                name: text(n, "name"),
                status: text(n, "status"),
                reachable: yes(n, "reachable"),
            })
            .collect(),
    }
}

record!(PanoramaLink { server: String, connected: bool });

/// Reads the output of `show panorama-status`.
pub fn panorama_links(report: &str) -> Vec<PanoramaLink> {
    let mut out: Vec<PanoramaLink> = Vec::new();
    for (key, value) in report.lines().filter_map(|l| l.split_once(':')) {
        let (key, value) = (key.trim(), value.trim());
        if key.starts_with("Panorama Server") {
            out.push(PanoramaLink { server: value.to_owned(), connected: false });
        } else if let Some(last) = out.last_mut().filter(|_| key == "Connected") {
            last.connected = value == "yes";
        }
    }
    out
}

record!(License {
    feature: String,
    description: String,
    expires: Option<String>,
    expired: bool,
    /// Negative once it has run out; empty for perpetual licences.
    #[ts(type = "number | null")]
    days_left: Option<i64>,
});

record!(
    /// Something that was changed but is not committed yet.
    Uncommitted {
        /// The administrator who did it.
        owner: String,
        /// Such as `SET`, `EDIT` or `DELETE`.
        action: String,
        /// Where, in the words of the command line.
        place: String,
    }
);

/// `show config list changes`: who changed what since the last commit.
pub fn uncommitted(result: NodeRef<'_>) -> Vec<Uncommitted> {
    let entries = result.descend().filter(|n| n.tag() == "entry" && n.text_at("owner").is_some());
    let read = |n: NodeRef<'_>| {
        let place = words_of(&text(n, "xpath"));
        let place = if place.is_empty() { text(n, "component-type") } else { place };
        Uncommitted { owner: text(n, "owner"), action: text(n, "action"), place }
    };
    entries.map(read).collect()
}

/// `/config/devices/entry[@name='localhost.localdomain']/vsys/entry[@name='vsys1']`
/// as `vsys vsys1`, which is how the command line names the place.
fn words_of(xpath: &str) -> String {
    let mut out: Vec<&str> = Vec::new();
    let mut rest = xpath;
    while !rest.is_empty() {
        rest = rest.trim_start_matches('/');
        let end = rest.find(['/', '[']).unwrap_or(rest.len());
        let (step, after) = rest.split_at(end);
        rest = after;
        // A name may contain a slash, so it is read up to its quotation mark.
        let quoted = rest.strip_prefix('[').and_then(|r| {
            let start = r.find(['\'', '"'])?;
            let mark = r[start..].chars().next()?;
            let (name, after) = r[start + 1..].split_once(mark)?;
            Some((name, after.strip_prefix(']').unwrap_or(after)))
        });
        match quoted {
            Some((name, after)) => {
                out.extend((step != "entry").then_some(step));
                out.push(name);
                rest = after;
            }
            None if rest.starts_with('[') => break,
            None => out.push(step),
        }
    }
    out.retain(|w| !matches!(*w, "" | "config" | "devices" | "localhost.localdomain"));
    out.join(" ")
}

pub fn licenses(result: NodeRef<'_>, today: jiff::civil::Date) -> Vec<License> {
    let read = |e: NodeRef<'_>| {
        let expires = some(e, "expires").filter(|d| d != "Never");
        let date = expires.as_deref().and_then(|d| jiff::civil::Date::strptime("%B %d, %Y", d).ok());
        License {
            feature: text(e, "feature"),
            description: text(e, "description"),
            expired: yes(e, "expired"),
            days_left: date.map(|d| (d - today).get_days().into()),
            expires: date.map(|d| d.to_string()).or(expires),
        }
    };
    entries(result).into_iter().map(read).collect()
}

record!(Counter {
    name: String,
    #[ts(type = "number")]
    value: u64,
    #[ts(type = "number")]
    rate: u64,
    severity: String,
    category: String,
    aspect: String,
    description: String,
});

pub fn counters(result: NodeRef<'_>) -> Vec<Counter> {
    let list = result.descend().find(|n| n.tag() == "counters");
    let read = |e: NodeRef<'_>| Counter {
        name: text(e, "name"),
        value: number(e, "value"),
        rate: number(e, "rate"),
        severity: text(e, "severity"),
        category: text(e, "category"),
        aspect: text(e, "aspect"),
        description: text(e, "desc"),
    };
    list.into_iter().flat_map(|l| l.entries()).map(read).collect()
}

// -------------------------------------------------------------- interfaces ---

record!(InterfaceState {
    name: String,
    /// `None` for logical interfaces, which have no link of their own.
    up: Option<bool>,
    speed: Option<u32>,
    duplex: Option<String>,
    mac: Option<String>,
    zone: Option<String>,
    address: Option<String>,
    router: Option<String>,
    vlan: Option<u16>,
});

/// Reads `show interface all`, joining the physical and logical tables.
pub fn interfaces(result: NodeRef<'_>) -> Vec<InterfaceState> {
    let mut out: Vec<InterfaceState> = Vec::new();
    for e in result.child("hw").into_iter().flat_map(|h| h.entries()) {
        out.push(InterfaceState {
            name: text(e, "name"),
            up: Some(e.text_at("state") == Some("up")),
            speed: e.parse_at("speed"),
            duplex: some(e, "duplex"),
            mac: some(e, "mac"),
            ..InterfaceState::default()
        });
    }
    for e in result.child("ifnet").into_iter().flat_map(|h| h.entries()) {
        let name = text(e, "name");
        let at = out.iter().position(|i| i.name == name).unwrap_or_else(|| {
            out.push(InterfaceState { name, ..InterfaceState::default() });
            out.len() - 1
        });
        let i = &mut out[at];
        i.zone = some(e, "zone");
        i.address = some(e, "ip");
        i.router = some(e, "fwd")
            .and_then(|f| f.strip_prefix("vr:").or_else(|| f.strip_prefix("lr:")).map(str::to_owned));
        i.vlan = e.parse_at("tag").filter(|t| *t != 0);
    }
    out
}

record!(InterfaceCounters {
    name: String,
    #[ts(type = "number")]
    received: u64,
    #[ts(type = "number")]
    sent: u64,
    #[ts(type = "number")]
    packets_received: u64,
    #[ts(type = "number")]
    packets_sent: u64,
    #[ts(type = "number")]
    errors: u64,
    #[ts(type = "number")]
    drops: u64,
});

pub fn interface_counters(result: NodeRef<'_>) -> Vec<InterfaceCounters> {
    let mut out: Vec<InterfaceCounters> = Vec::new();
    // `ifnet` is nested twice; physical counters come first and win.
    let lists = result.descend().filter(|n| matches!(n.tag(), "hw" | "ifnet"));
    for e in lists.flat_map(|l| l.entries()) {
        let name = text(e, "name");
        if name.is_empty() || out.iter().any(|c| c.name == name) {
            continue;
        }
        out.push(InterfaceCounters {
            name,
            received: number(e, "ibytes"),
            sent: number(e, "obytes"),
            packets_received: number(e, "ipackets"),
            packets_sent: number(e, "opackets"),
            errors: number(e, "ierrors"),
            drops: number(e, "idrops"),
        });
    }
    out
}

record!(ArpEntry {
    address: String,
    mac: Option<String>,
    interface: String,
    port: String,
    status: String,
    #[ts(type = "number")]
    expires: u64,
});

pub fn arp(result: NodeRef<'_>) -> Vec<ArpEntry> {
    let status = |s: String| match s.trim() {
        "c" => "complete".to_owned(),
        "s" => "static".to_owned(),
        "i" => "incomplete".to_owned(),
        "e" => "expiring".to_owned(),
        _ => s,
    };
    let read = |e: NodeRef<'_>| ArpEntry {
        address: text(e, "ip"),
        mac: some(e, "mac").filter(|m| !m.contains("incomplete")),
        interface: text(e, "interface"),
        port: text(e, "port"),
        status: status(text(e, "status")),
        expires: number(e, "ttl"),
    };
    entries(result).into_iter().map(read).collect()
}

// ----------------------------------------------------------------- routing ---

record!(RouteState {
    router: String,
    destination: String,
    next_hop: String,
    interface: Option<String>,
    metric: u32,
    /// `connected`, `static`, `ospf`, `bgp`, `rip` or `other`.
    source: String,
    active: bool,
    #[ts(type = "number | null")]
    age: Option<u64>,
});

pub fn routes(result: NodeRef<'_>) -> Vec<RouteState> {
    let read = |e: NodeRef<'_>| {
        let flags = text(e, "flags");
        let has = |f: char| flags.split_whitespace().any(|w| w.starts_with(f));
        let source = match () {
            () if has('C') || has('H') => "connected",
            () if has('S') => "static",
            () if has('O') => "ospf",
            () if has('B') => "bgp",
            () if has('R') => "rip",
            () => "other",
        };
        RouteState {
            router: text(e, "virtual-router"),
            destination: text(e, "destination"),
            next_hop: text(e, "nexthop"),
            interface: some(e, "interface"),
            metric: number(e, "metric") as u32,
            source: source.to_owned(),
            active: has('A'),
            age: e.parse_at("age"),
        }
    };
    result.entries().map(read).filter(|r| !r.destination.is_empty()).collect()
}

/// Routes of the newer routing engine, which answers in JSON: prefixes by
/// logical router, each with one record per source.
pub fn advanced_routes(json: &str) -> Vec<RouteState> {
    use serde_json::Value;
    let Ok(Value::Object(routers)) = serde_json::from_str(json) else { return Vec::new() };
    let mut out = Vec::new();
    for (router, prefixes) in &routers {
        let Some(prefixes) = prefixes.as_object() else { continue };
        for (prefix, records) in prefixes {
            for r in records.as_array().into_iter().flatten() {
                let word =
                    |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
                let source = match word(r, "protocol").as_str() {
                    "connected" | "local" | "kernel" => "connected",
                    "static" => "static",
                    "ospf" | "ospf6" => "ospf",
                    "bgp" => "bgp",
                    "rip" | "ripng" => "rip",
                    _ => "other",
                };
                let empty = Vec::new();
                let hops = r.get("nexthops").and_then(Value::as_array).unwrap_or(&empty);
                for hop in hops.iter().chain(hops.is_empty().then_some(&Value::Null)) {
                    out.push(RouteState {
                        router: router.clone(),
                        destination: prefix.clone(),
                        next_hop: word(hop, "ip"),
                        interface: Some(word(hop, "interfaceName")).filter(|i| !i.is_empty()),
                        metric: r.get("metric").and_then(Value::as_u64).unwrap_or(0) as u32,
                        source: source.to_owned(),
                        active: r.get("selected").and_then(Value::as_bool).unwrap_or(false),
                        age: None,
                    });
                }
            }
        }
    }
    out
}

record!(BgpPeerState {
    router: String,
    name: String,
    group: String,
    state: String,
    address: String,
    local_address: String,
    remote_as: String,
    #[ts(type = "number")]
    seconds_in_state: u64,
    received: u32,
    accepted: u32,
    advertised: u32,
    flaps: u32,
    last_error: Option<String>,
});

pub fn bgp_peers(result: NodeRef<'_>) -> Vec<BgpPeerState> {
    let host = |s: String| match s.rsplit_once(':') {
        Some((h, p)) if p.parse::<u16>().is_ok() => h.trim_matches(['[', ']']).to_owned(),
        _ => s,
    };
    let read = |e: NodeRef<'_>| {
        let counts: Vec<NodeRef<'_>> =
            e.child("prefix-counter").into_iter().flat_map(|p| p.entries()).collect();
        let sum = |tag: &str| counts.iter().map(|c| number(*c, tag) as u32).sum();
        BgpPeerState {
            router: e.attr("vr").unwrap_or_default().to_owned(),
            name: e.attr("peer").unwrap_or_default().to_owned(),
            group: text(e, "peer-group"),
            state: text(e, "status"),
            address: host(text(e, "peer-address")),
            local_address: host(text(e, "local-address")),
            remote_as: text(e, "remote-as"),
            seconds_in_state: number(e, "status-duration"),
            received: sum("incoming-total"),
            accepted: sum("incoming-accepted"),
            advertised: sum("outgoing-advertised"),
            flaps: number(e, "status-flap-counts") as u32,
            last_error: some(e, "last-error"),
        }
    };
    result.entries().map(read).collect()
}

record!(BgpRoute {
    router: String,
    prefix: String,
    next_hop: String,
    peer: String,
    as_path: String,
    local_preference: u32,
    med: u32,
    origin: String,
    best: bool,
    flaps: u32,
});

/// Reads any of the BGP tables: local, received or advertised.
pub fn bgp_routes(result: NodeRef<'_>) -> Vec<BgpRoute> {
    let mut out = Vec::new();
    for router in result.entries() {
        let name = router.attr("vr").or_else(|| router.name()).unwrap_or_default();
        for m in router.descend().filter(|n| n.child("prefix").is_some()) {
            out.push(BgpRoute {
                router: name.to_owned(),
                prefix: text(m, "prefix"),
                next_hop: text(m, "nexthop"),
                peer: some(m, "peer").or_else(|| some(m, "from-peer")).unwrap_or_default(),
                as_path: text(m, "as-path"),
                local_preference: number(m, "local-preference") as u32,
                med: number(m, "med") as u32,
                origin: text(m, "origin"),
                best: m.text_at("flag").is_some_and(|f| f.contains('*')),
                flaps: number(m, "flap-count") as u32,
            });
        }
    }
    out
}

record!(OspfNeighbour {
    router: String,
    address: String,
    router_id: String,
    area: String,
    state: String,
    priority: u32,
    dead_in: u32,
});

pub fn ospf_neighbours(result: NodeRef<'_>) -> Vec<OspfNeighbour> {
    let read = |e: NodeRef<'_>| OspfNeighbour {
        router: text(e, "virtual-router"),
        address: text(e, "neighbor-address"),
        router_id: text(e, "neighbor-router-id"),
        area: text(e, "area-id"),
        state: text(e, "status"),
        priority: number(e, "neighbor-priority") as u32,
        dead_in: number(e, "lifetime-remain") as u32,
    };
    result.entries().map(read).collect()
}

record!(OspfLsa {
    router: String,
    area: String,
    kind: String,
    link_id: String,
    advertised_by: String,
    age: u32,
    sequence: String,
});

pub fn ospf_database(result: NodeRef<'_>) -> Vec<OspfLsa> {
    let read = |e: NodeRef<'_>| OspfLsa {
        router: text(e, "virtual-router"),
        area: text(e, "area-id"),
        kind: text(e, "lsa-type"),
        link_id: text(e, "link-state-id"),
        advertised_by: text(e, "originating-router-id"),
        age: number(e, "age") as u32,
        sequence: text(e, "sequence-number"),
    };
    result.entries().map(read).collect()
}

// --------------------------------------------------------- VPN and identity ---

record!(TunnelState {
    name: String,
    gateway: String,
    interface: Option<String>,
    peer: String,
    /// `active`, `init` or `inactive`.
    state: String,
    monitored: Option<bool>,
    encryption: Option<String>,
    hash: Option<String>,
    /// Seconds until the keys are renewed.
    #[ts(type = "number | null")]
    lifetime: Option<u64>,
});

/// Devices abbreviate: `G256` is AES with 256 bits in Galois counter mode.
fn cipher(short: String) -> String {
    let mode = match short.chars().next() {
        Some('A') => "CBC",
        Some('G') => "GCM",
        Some('C') => "CCM",
        _ => return short,
    };
    match short.get(1..) {
        Some(bits @ ("128" | "192" | "256")) => format!("AES-{bits}-{mode}"),
        _ => short,
    }
}

/// Joins `show vpn flow`, which knows the state, with `show vpn ipsec-sa`.
pub fn tunnels(flow: NodeRef<'_>, associations: NodeRef<'_>) -> Vec<TunnelState> {
    let keys = entries(associations);
    let flows = flow.child("IPSec").into_iter().flat_map(|i| i.entries());
    flows
        .map(|e| {
            let name = text(e, "name");
            let sa = keys.iter().find(|k| k.text_at("name") == Some(&name));
            let mon = some(e, "mon").filter(|m| m != "off");
            TunnelState {
                gateway: sa.map(|k| text(*k, "gateway")).unwrap_or_default(),
                interface: some(e, "inner-if"),
                peer: text(e, "peerip"),
                state: text(e, "state"),
                monitored: mon.map(|m| m == "up"),
                encryption: sa.and_then(|k| some(*k, "enc")).map(cipher),
                hash: sa.and_then(|k| some(*k, "hash")),
                lifetime: sa.and_then(|k| k.parse_at("life")),
                name,
            }
        })
        .collect()
}

record!(RemoteUser {
    user: String,
    domain: Option<String>,
    computer: String,
    client: String,
    version: Option<String>,
    address: String,
    public_address: String,
    region: Option<String>,
    tunnel: String,
    /// Seconds since 1970.
    #[ts(type = "number | null")]
    since: Option<i64>,
});

pub fn remote_users(result: NodeRef<'_>) -> Vec<RemoteUser> {
    let read = |e: NodeRef<'_>| RemoteUser {
        user: text(e, "username"),
        domain: some(e, "domain"),
        computer: text(e, "computer"),
        client: text(e, "client"),
        version: some(e, "app-version"),
        address: text(e, "virtual-ip"),
        public_address: text(e, "public-ip"),
        region: some(e, "source-region"),
        tunnel: text(e, "tunnel-type"),
        since: e.parse_at("login-time-utc"),
    };
    result.entries().map(read).collect()
}

record!(UserMapping {
    address: String,
    user: String,
    source: String,
    #[ts(type = "number")]
    expires: u64,
    vsys: String,
});

pub fn user_mappings(result: NodeRef<'_>) -> Vec<UserMapping> {
    let read = |e: NodeRef<'_>| UserMapping {
        address: text(e, "ip"),
        user: text(e, "user"),
        source: text(e, "type"),
        expires: number(e, "timeout"),
        vsys: text(e, "vsys"),
    };
    result.entries().map(read).collect()
}

record!(UserAgent { name: String, host: String, state: String, version: Option<String> });

pub fn user_agents(result: NodeRef<'_>) -> Vec<UserAgent> {
    let read = |e: NodeRef<'_>| UserAgent {
        name: some(e, "name").or_else(|| e.name().map(str::to_owned)).unwrap_or_default(),
        host: text(e, "host"),
        state: text(e, "state"),
        version: some(e, "version"),
    };
    entries(result).into_iter().map(read).collect()
}

// ------------------------------------------------------- policy at run time ---

record!(RuleHits {
    vsys: String,
    rulebase: String,
    name: String,
    #[ts(type = "number")]
    hits: u64,
    /// Seconds since 1970.
    #[ts(type = "number | null")]
    last: Option<i64>,
    #[ts(type = "number | null")]
    first: Option<i64>,
    #[ts(type = "number | null")]
    reset: Option<i64>,
    #[ts(type = "number | null")]
    created: Option<i64>,
});

impl RuleHits {
    /// Since when it is counted, in seconds since 1970.
    pub fn since(&self) -> Option<i64> {
        self.reset.max(self.created)
    }
}

pub fn rule_hits(result: NodeRef<'_>) -> Vec<RuleHits> {
    let mut out = Vec::new();
    for vsys in result.at("rule-hit-count/vsys").into_iter().flat_map(|v| v.entries()) {
        for base in vsys.child("rule-base").into_iter().flat_map(|b| b.entries()) {
            for r in base.child("rules").into_iter().flat_map(|r| r.entries()) {
                let time = |tag| r.parse_at(tag).filter(|t: &i64| *t != 0);
                out.push(RuleHits {
                    vsys: vsys.name().unwrap_or_default().to_owned(),
                    rulebase: base.name().unwrap_or_default().to_owned(),
                    name: r.name().unwrap_or_default().to_owned(),
                    hits: number(r, "hit-count"),
                    last: time("last-hit-timestamp"),
                    first: time("first-hit-timestamp"),
                    reset: time("last-reset-timestamp"),
                    created: time("rule-creation-timestamp"),
                });
            }
        }
    }
    out
}

record!(SessionState {
    #[ts(type = "number")]
    id: u64,
    source: String,
    destination: String,
    source_port: u16,
    destination_port: u16,
    protocol: u8,
    application: String,
    from: String,
    to: String,
    rule: String,
    state: String,
    #[ts(type = "number")]
    bytes: u64,
    /// Addresses after translation, when they differ.
    translated_source: Option<String>,
    translated_destination: Option<String>,
    ingress: String,
    egress: String,
    started: String,
});

pub fn sessions(result: NodeRef<'_>) -> Vec<SessionState> {
    let read = |e: NodeRef<'_>| {
        let (source, destination) = (text(e, "source"), text(e, "dst"));
        SessionState {
            id: number(e, "idx"),
            translated_source: some(e, "xsource").filter(|x| *x != source && yes(e, "nat")),
            translated_destination: some(e, "xdst").filter(|x| *x != destination && yes(e, "nat")),
            source,
            destination,
            source_port: number(e, "sport") as u16,
            destination_port: number(e, "dport") as u16,
            protocol: number(e, "proto") as u8,
            application: text(e, "application"),
            from: text(e, "from"),
            to: text(e, "to"),
            rule: text(e, "security-rule"),
            state: text(e, "state"),
            bytes: number(e, "total-byte-count"),
            ingress: text(e, "ingress"),
            egress: text(e, "egress"),
            started: text(e, "start-time"),
        }
    };
    result.entries().map(read).collect()
}

// ---------------------------------------------------------------- Panorama ---

record!(ManagedVsys { name: String, device_group: Option<String>, policy: Option<String> });

record!(ManagedDevice {
    serial: String,
    hostname: String,
    address: String,
    model: String,
    version: String,
    connected: bool,
    uptime: String,
    ha_state: Option<String>,
    ha_peer: Option<String>,
    applications: Option<String>,
    threats: Option<String>,
    template_status: Option<String>,
    systems: Vec<ManagedVsys>,
});

pub fn managed_devices(result: NodeRef<'_>) -> Vec<ManagedDevice> {
    let list = result.child("devices").unwrap_or(result);
    let read = |e: NodeRef<'_>| ManagedDevice {
        serial: some(e, "serial").or_else(|| e.name().map(str::to_owned)).unwrap_or_default(),
        hostname: text(e, "hostname"),
        address: text(e, "ip-address"),
        model: text(e, "model"),
        version: text(e, "sw-version"),
        connected: yes(e, "connected"),
        uptime: text(e, "uptime"),
        ha_state: some(e, "ha/state"),
        ha_peer: some(e, "ha/peer/serial"),
        applications: some(e, "app-version"),
        threats: some(e, "threat-version"),
        template_status: some(e, "template-status"),
        systems: e
            .child("vsys")
            .into_iter()
            .flat_map(|v| v.entries())
            .map(|v| ManagedVsys {
                name: v.name().unwrap_or_default().to_owned(),
                device_group: some(v, "device-group"),
                policy: some(v, "shared-policy-status"),
            })
            .collect(),
    };
    list.entries().map(read).collect()
}

// ----------------------------------------------------------------- queries ---

/// Rule bases with hit counters.
pub const COUNTED: &[&str] = &["security", "nat", "pbf", "decryption"];

impl Client {
    pub async fn system_info(&self) -> Result<SystemInfo> {
        Ok(SystemInfo::parse(self.op("<show><system><info></info></system></show>").await?.result()))
    }

    pub async fn ha_state(&self) -> Result<HaState> {
        let reply = self.op("<show><high-availability><state></state></high-availability></show>").await?;
        Ok(HaState::parse(reply.result()))
    }

    pub async fn session_stats(&self) -> Result<SessionStats> {
        Ok(SessionStats::parse(self.op("<show><session><info></info></session></show>").await?.result()))
    }

    /// Load of the data plane for each of the last `seconds` seconds, up to 60.
    pub async fn data_plane(&self, seconds: u8) -> Result<DataPlane> {
        let last = seconds.clamp(1, 60);
        let cmd = format!(
            "<show><running><resource-monitor><second><last>{last}</last></second></resource-monitor></running></show>"
        );
        Ok(DataPlane::parse(self.op(&cmd).await?.result()))
    }

    pub async fn management_plane(&self) -> Result<ManagementPlane> {
        let reply = self.op("<show><system><resources></resources></system></show>").await?;
        Ok(ManagementPlane::parse(&reply.text()))
    }

    pub async fn partitions(&self) -> Result<Vec<Partition>> {
        let reply = self.op("<show><system><disk-space></disk-space></system></show>").await?;
        Ok(partitions(&reply.text()))
    }

    pub async fn sensors(&self) -> Result<Vec<Sensor>> {
        let reply = self.op("<show><system><environmentals></environmentals></system></show>").await?;
        Ok(sensors(reply.result()))
    }

    pub async fn time_sync(&self) -> Result<TimeSync> {
        Ok(time_sync(self.op("<show><ntp></ntp></show>").await?.result()))
    }

    pub async fn panorama_links(&self) -> Result<Vec<PanoramaLink>> {
        let reply = self.op("<show><panorama-status></panorama-status></show>").await?;
        Ok(panorama_links(&reply.text()))
    }

    /// Whether somebody has changes that are not committed.
    pub async fn pending_changes(&self) -> Result<bool> {
        let reply = self.op("<check><pending-changes></pending-changes></check>").await?;
        Ok(reply.text().trim() == "yes")
    }

    /// Who changed what since the last commit. Releases that cannot tell
    /// answer with an error or nothing.
    pub async fn uncommitted(&self) -> Result<Vec<Uncommitted>> {
        let reply = self.op("<show><config><list><changes></changes></list></config></show>").await?;
        Ok(uncommitted(reply.result()))
    }

    pub async fn licenses(&self) -> Result<Vec<License>> {
        let reply = self.op("<request><license><info></info></license></request>").await?;
        Ok(licenses(reply.result(), jiff::ZonedDateTime::now().date()))
    }

    pub async fn jobs(&self) -> Result<Vec<JobStatus>> {
        let reply = self.op("<show><jobs><all></all></jobs></show>").await?;
        Ok(reply.result().children().filter_map(JobStatus::parse).collect())
    }

    /// Counters that changed since they were last read by this command.
    pub async fn drop_counters(&self) -> Result<Vec<Counter>> {
        let cmd = "<show><counter><global><filter><delta>yes</delta><severity>drop</severity></filter></global></counter></show>";
        let mut all = counters(self.op(cmd).await?.result());
        // Older releases ignore part of the filter.
        all.retain(|c| c.severity == "drop" || c.severity == "error");
        Ok(all)
    }

    pub async fn interfaces(&self) -> Result<Vec<InterfaceState>> {
        Ok(interfaces(self.op("<show><interface>all</interface></show>").await?.result()))
    }

    pub async fn interface_counters(&self) -> Result<Vec<InterfaceCounters>> {
        let reply = self.op("<show><counter><interface>all</interface></counter></show>").await?;
        Ok(interface_counters(reply.result()))
    }

    pub async fn arp(&self) -> Result<Vec<ArpEntry>> {
        Ok(arp(self.op("<show><arp><entry name='all'/></arp></show>").await?.result()))
    }

    /// The routing table of either routing engine.
    pub async fn routes(&self) -> Result<Vec<RouteState>> {
        let classic = self.op("<show><routing><route></route></routing></show>").await;
        let found = classic.as_ref().map(|r| routes(r.result())).unwrap_or_default();
        if !found.is_empty() || matches!(&classic, Err(e) if !matches!(e, Error::Device { .. })) {
            return classic.map(|_| found);
        }
        match self.op("<show><advanced-routing><route></route></advanced-routing></show>").await {
            Ok(r) => Ok(r
                .result()
                .descend()
                .find(|n| n.tag() == "json")
                .map_or(found, |j| advanced_routes(j.text()))),
            Err(Error::Device { .. }) => classic.map(|_| found),
            Err(e) => Err(e),
        }
    }

    /// Asks the older routing engine about a protocol. The newer one says
    /// nothing or refuses, which must not look as if there were no neighbours.
    async fn protocol(&self, cmd: &str, what: &str) -> Result<crate::Reply> {
        let answer = self.op(cmd).await;
        let nothing = match &answer {
            Ok(r) => !r.result().has_children(),
            Err(e) => matches!(e, Error::Device { .. }),
        };
        if nothing && self.system_info().await?.advanced_routing {
            return Err(Error::Unsupported(format!(
                "This firewall uses the advanced routing engine. VERTEX can read its routes, but not its {what}"
            )));
        }
        answer
    }

    pub async fn bgp_peers(&self) -> Result<Vec<BgpPeerState>> {
        let cmd = "<show><routing><protocol><bgp><peer></peer></bgp></protocol></routing></show>";
        Ok(bgp_peers(self.protocol(cmd, "BGP peers").await?.result()))
    }

    /// One of the BGP tables: `loc-rib`, `rib-in` or `rib-out`.
    pub async fn bgp_routes(&self, table: BgpTable) -> Result<Vec<BgpRoute>> {
        let tag = table.tag();
        let cmd = format!("<show><routing><protocol><bgp><{tag}></{tag}></bgp></protocol></routing></show>");
        Ok(bgp_routes(self.protocol(&cmd, "BGP tables").await?.result()))
    }

    pub async fn ospf_neighbours(&self) -> Result<Vec<OspfNeighbour>> {
        let cmd = "<show><routing><protocol><ospf><neighbor></neighbor></ospf></protocol></routing></show>";
        Ok(ospf_neighbours(self.protocol(cmd, "OSPF neighbours").await?.result()))
    }

    pub async fn ospf_database(&self) -> Result<Vec<OspfLsa>> {
        let cmd = "<show><routing><protocol><ospf><dumplsdb></dumplsdb></ospf></protocol></routing></show>";
        Ok(ospf_database(self.protocol(cmd, "OSPF database").await?.result()))
    }

    pub async fn tunnels(&self) -> Result<Vec<TunnelState>> {
        let flow = self.op("<show><vpn><flow></flow></vpn></show>").await?;
        let keys = self.op("<show><vpn><ipsec-sa></ipsec-sa></vpn></show>").await?;
        Ok(tunnels(flow.result(), keys.result()))
    }

    pub async fn remote_users(&self) -> Result<Vec<RemoteUser>> {
        let cmd =
            "<show><global-protect-gateway><current-user></current-user></global-protect-gateway></show>";
        Ok(remote_users(self.op(cmd).await?.result()))
    }

    pub async fn user_mappings(&self) -> Result<Vec<UserMapping>> {
        let cmd = "<show><user><ip-user-mapping><all></all></ip-user-mapping></user></show>";
        Ok(user_mappings(self.op(cmd).await?.result()))
    }

    pub async fn user_agents(&self) -> Result<Vec<UserAgent>> {
        let cmd = "<show><user><user-id-agent><state>all</state></user-id-agent></user></show>";
        Ok(user_agents(self.op(cmd).await?.result()))
    }

    pub async fn rule_hits(&self, vsys: &str, rulebase: &str) -> Result<Vec<RuleHits>> {
        let vsys = vertex_xml::escape(vsys);
        let cmd = format!(
            "<show><rule-hit-count><vsys><vsys-name><entry name='{vsys}'><rule-base><entry name='{rulebase}'><rules><all/></rules></entry></rule-base></entry></vsys-name></vsys></rule-hit-count></show>"
        );
        Ok(rule_hits(self.op(&cmd).await?.result()))
    }

    /// Sessions that pass a filter such as `[("source", "10.1.1.1")]`.
    pub async fn sessions(&self, filter: &[(&str, &str)]) -> Result<Vec<SessionState>> {
        let mut body = String::new();
        for (key, value) in filter {
            body.push_str(&format!("<{key}>{}</{key}>", vertex_xml::escape(value)));
        }
        let body = if body.is_empty() { body } else { format!("<filter>{body}</filter>") };
        let reply = self.op(&format!("<show><session><all>{body}</all></session></show>")).await?;
        Ok(sessions(reply.result()))
    }

    pub async fn managed_devices(&self) -> Result<Vec<ManagedDevice>> {
        Ok(managed_devices(self.op("<show><devices><all></all></devices></show>").await?.result()))
    }

    /// What an external address list contains at the moment.
    pub async fn external_list(&self, name: &str) -> Result<Vec<String>> {
        let name = vertex_xml::escape(name);
        let cmd = format!(
            "<request><system><external-list><show><type><ip><name>{name}</name></ip></type></show></external-list></system></request>"
        );
        let reply = self.op(&cmd).await?;
        let list = reply.result().descend().find(|n| n.tag() == "valid-members");
        Ok(list.into_iter().flat_map(|l| l.members()).map(str::to_owned).collect())
    }

    /// Members of every dynamic address group, by group name.
    pub async fn dynamic_groups(&self) -> Result<Vec<(String, Vec<String>)>> {
        let cmd = "<show><object><dynamic-address-group><all></all></dynamic-address-group></object></show>";
        let reply = self.op(cmd).await?;
        let groups = reply.result().descend().filter(|n| n.child("group-name").is_some()).map(|g| {
            let members = g.child("member-list").into_iter().flat_map(|m| m.entries());
            (text(g, "group-name"), members.filter_map(|m| m.name()).map(str::to_owned).collect())
        });
        Ok(groups.collect())
    }

    /// Asks the device itself which rule it would apply.
    pub async fn policy_match(&self, test: PolicyTest, fields: &[(&str, String)]) -> Result<Option<String>> {
        let tag = test.command();
        let body: String =
            fields.iter().map(|(k, v)| format!("<{k}>{}</{k}>", vertex_xml::escape(v))).collect();
        let reply = self.op(&format!("<test><{tag}>{body}</{tag}></test>")).await?;
        Ok(matching_rule(reply.result()))
    }
}

/// A policy that can be asked which of its rules it would apply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolicyTest {
    Security,
    Nat,
    Forwarding,
}

impl PolicyTest {
    /// Its name among the `test` commands.
    pub fn command(self) -> &'static str {
        match self {
            Self::Security => "security-policy-match",
            Self::Nat => "nat-policy-match",
            Self::Forwarding => "pbf-policy-match",
        }
    }
}

/// The rule an answer names first. Kinds of policy and releases differ in how
/// they write it: as the name of an entry, as its text, or the way the console
/// prints it, which is `"Guests; index: 12" {`.
fn matching_rule(answer: NodeRef<'_>) -> Option<String> {
    let entry = entries(answer).first().map(|e| e.name().unwrap_or_else(|| e.text()));
    let printed = || answer.text().trim_start().strip_prefix('"')?.split('"').next();
    let name = entry.or_else(printed)?.split(';').next()?.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum BgpTable {
    Local,
    Received,
    Advertised,
}

impl BgpTable {
    fn tag(self) -> &'static str {
        match self {
            Self::Local => "loc-rib",
            Self::Received => "rib-in",
            Self::Advertised => "rib-out",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_the_rule_an_answer_names() {
        let named = |text: &str| matching_rule(vertex_xml::Doc::parse(text.as_bytes()).unwrap().root());
        let is = |text: &str, name: &str| assert_eq!(named(text).as_deref(), Some(name), "{text}");
        is("<result><rules><entry name=\"Web out\"><index>4</index></entry></rules></result>", "Web out");
        is("<result><rules><entry name=\"Web; index: 4\"/></rules></result>", "Web");
        is("<result><rules><entry>Source NAT</entry></rules></result>", "Source NAT");
        is("<result>\n\"Guests; index: 1\" {\n  from guest;\n}</result>", "Guests");
        assert_eq!(named("<result><msg><line>No rule matched</line></msg></result>"), None);
        assert_eq!(named("<result/>"), None);
    }

    #[test]
    fn reads_connections_to_panorama_and_time_servers() {
        let text = "\nPanorama Server 1 : 10.1.1.1\n    Connected     : yes\n    HA state      : disconnected\n\nPanorama Server 2 : 10.1.1.2\n    Connected     : no\n";
        let links = panorama_links(text);
        assert_eq!(
            links.iter().map(|l| (l.server.as_str(), l.connected)).collect::<Vec<_>>(),
            [("10.1.1.1", true), ("10.1.1.2", false)]
        );
        let xml = "<result><synched>LOCAL</synched><ntp-server-1><status>rejected</status><reachable>no</reachable><name>10.0.0.5</name></ntp-server-1></result>";
        let doc = vertex_xml::Doc::parse(xml.as_bytes()).unwrap();
        let t = time_sync(doc.root());
        assert_eq!((t.source.as_deref(), t.servers.len(), t.servers[0].reachable), (None, 1, false));
    }

    #[test]
    fn reads_who_changed_what() {
        let xml = r#"<result><journal version="11.1.0">
            <entry><xpath>/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name="A/B [1]"]/pre-rulebase/security/rules/entry[@name='Web']/source</xpath><owner>anna</owner><action>EDIT</action></entry>
            <entry><owner>ben</owner><action>SET</action><component-type>address</component-type></entry>
            <entry><name>no owner</name></entry></journal></result>"#;
        let doc = vertex_xml::Doc::parse(xml.as_bytes()).unwrap();
        let all = uncommitted(doc.root());
        let all: Vec<(&str, &str, &str)> =
            all.iter().map(|c| (c.owner.as_str(), c.action.as_str(), c.place.as_str())).collect();
        assert_eq!(
            all,
            [
                ("anna", "EDIT", "device-group A/B [1] pre-rulebase security rules Web source"),
                ("ben", "SET", "address"),
            ]
        );
        assert_eq!(words_of("/config/shared/address/entry[@name='broken"), "shared address");
        assert_eq!(words_of(""), "");
    }

    #[test]
    fn reads_the_table_of_the_newer_routing_engine() {
        let json = r#"{"default": {"0.0.0.0/0": [{"prefix": "0.0.0.0/0", "protocol": "static", "selected": true,
            "metric": 10, "nexthops": [{"ip": "192.0.2.1", "interfaceName": "ethernet1/1", "active": true}]}],
            "10.1.0.0/16": [{"protocol": "bgp", "selected": true, "metric": 0,
            "nexthops": [{"ip": "10.0.0.1"}, {"ip": "10.0.0.2"}]}], "10.9.0.0/16": [{"protocol": "static"}]}}"#;
        let r = advanced_routes(json);
        assert_eq!(r.len(), 4);
        let default = r.iter().find(|r| r.destination == "0.0.0.0/0").unwrap();
        assert_eq!((default.source.as_str(), default.active, default.metric), ("static", true, 10));
        assert_eq!(default.interface.as_deref(), Some("ethernet1/1"));
        assert_eq!(r.iter().filter(|r| r.source == "bgp").count(), 2);
        assert!(advanced_routes("not json").is_empty());
    }

    #[test]
    fn reads_both_formats_of_top() {
        let new = "top - 10:11:12 up 12 days,  3:04,  0 users,  load average: 0.24, 0.30, 0.28\n\
            %Cpu(s):  5.6 us,  1.9 sy,  0.0 ni, 92.1 id,  0.3 wa\n\
            MiB Mem :   8000.0 total,   1000.0 free,   4000.0 used,   3000.0 buff/cache\n\
            MiB Swap:   4096.0 total,   3072.0 free,   1024.0 used.   2921.7 avail Mem";
        let m = ManagementPlane::parse(new);
        assert_eq!((m.cpu.round(), m.memory, m.swap, m.load), (8.0, 50.0, 25.0, 0.24));
        assert_eq!(m.memory_total_mb, 8000);
        let old = "Cpu(s):  3.4%us,  1.0%sy,  0.0%ni, 95.0%id,  0.2%wa\n\
            Mem:   4096000k total,  3072000k used,  1024000k free,   180572k buffers";
        let m = ManagementPlane::parse(old);
        assert_eq!((m.cpu, m.memory, m.memory_total_mb), (5.0, 75.0, 4000));
    }

    #[test]
    fn reads_uptimes() {
        assert_eq!(duration("12 days, 3:04:05"), 12 * 86_400 + 3 * 3600 + 4 * 60 + 5);
        assert_eq!(duration("1 day, 0:00:01"), 86_401);
        assert_eq!(duration("0:10:00"), 600);
    }

    #[test]
    fn reads_licences() {
        let xml = "<result><licenses><entry><feature>Threat Prevention</feature><description>x</description><expires>January 10, 2027</expires><expired>no</expired></entry><entry><feature>PA-VM</feature><expires>Never</expires><expired>no</expired></entry></licenses></result>";
        let doc = vertex_xml::Doc::parse(xml.as_bytes()).unwrap();
        let all = licenses(doc.root(), jiff::civil::date(2026, 12, 31));
        assert_eq!((all[0].days_left, all[0].expires.as_deref()), (Some(10), Some("2027-01-10")));
        assert_eq!((all[1].days_left, &all[1].expires), (None, &None));
    }
}
