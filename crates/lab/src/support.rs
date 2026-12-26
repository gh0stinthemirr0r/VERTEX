//! A tech-support file: what the console prints, the configuration and logs.

use crate::answers::operate;
use crate::logs::{Filter, Source};
use crate::machine::{Fault, Machine, World};
use flate2::{Compression, write::GzEncoder};
use std::collections::BTreeMap;
use std::fmt::Write;
use vertex_xml::{Doc, NodeRef};

/// What is asked, as it is typed and as the device understands it.
const COMMANDS: &[(&str, &str)] = &[
    ("show system info", "<show><system><info/></system></show>"),
    ("show clock", "<show><clock/></show>"),
    ("show ntp", "<show><ntp/></show>"),
    ("show system resources", "<show><system><resources/></system></show>"),
    ("show system disk-space", "<show><system><disk-space/></system></show>"),
    ("show system environmentals", "<show><system><environmentals/></system></show>"),
    ("request license info", "<request><license><info/></license></request>"),
    ("show panorama-status", "<show><panorama-status/></show>"),
    ("show high-availability state", "<show><high-availability><state/></high-availability></show>"),
    ("show session info", "<show><session><info/></session></show>"),
    ("show running resource-monitor", "<show><running><resource-monitor/></running></show>"),
    ("show counter global", "<show><counter><global/></counter></show>"),
    ("show interface all", "<show><interface>all</interface></show>"),
    ("show counter interface all", "<show><counter><interface>all</interface></counter></show>"),
    ("show arp all", "<show><arp><entry name='all'/></arp></show>"),
    ("show routing route", "<show><routing><route/></routing></show>"),
    (
        "show routing protocol bgp peer",
        "<show><routing><protocol><bgp><peer/></bgp></protocol></routing></show>",
    ),
    (
        "show routing protocol ospf neighbor",
        "<show><routing><protocol><ospf><neighbor/></ospf></protocol></routing></show>",
    ),
    ("show vpn flow", "<show><vpn><flow/></vpn></show>"),
    (
        "show user user-id-agent state all",
        "<show><user><user-id-agent><state>all</state></user-id-agent></user></show>",
    ),
    ("show jobs all", "<show><jobs><all/></jobs></show>"),
];

/// The names the console gives to session numbers.
const SESSIONS: &[(&str, &str, &str)] = &[
    ("Number of sessions supported", "num-max", ""),
    ("Number of allocated sessions", "num-active", ""),
    ("Number of active TCP sessions", "num-tcp", ""),
    ("Number of active UDP sessions", "num-udp", ""),
    ("Number of active ICMP sessions", "num-icmp", ""),
    ("Packet rate", "pps", "/s"),
    ("Throughput", "kbps", " kbps"),
    ("New connection establish rate", "cps", " cps"),
];

fn line(out: &mut String, depth: usize, name: &str, value: &str) {
    let _ = writeln!(out, "{:indent$}{name}: {value}", "", indent = depth * 2);
}

/// Prints an answer: names with values, and a table for each list of entries.
fn print(out: &mut String, node: NodeRef<'_>, depth: usize) {
    let entries: Vec<_> = node.entries().collect();
    let first = entries.first().map(|e| e.children().map(|c| c.tag().to_owned()).collect::<Vec<_>>());
    if let Some(columns) = first.filter(|c| !c.is_empty()) {
        let cell = |e: &NodeRef<'_>, c: &str| e.text_at(c).unwrap_or_default().trim().to_owned();
        let widths: Vec<usize> = columns
            .iter()
            .map(|c| entries.iter().map(|e| cell(e, c).len()).max().unwrap_or(0).max(c.len()) + 2)
            .collect();
        let row = |cells: Vec<String>| -> String {
            cells
                .iter()
                .zip(&widths)
                .map(|(c, w)| format!("{c:<w$}"))
                .collect::<String>()
                .trim_end()
                .to_owned()
        };
        let _ = writeln!(out, "{}", row(columns.clone()));
        let _ = writeln!(out, "{}", "-".repeat(widths.iter().sum()));
        for e in &entries {
            let _ = writeln!(out, "{}", row(columns.iter().map(|c| cell(e, c)).collect()));
        }
        return;
    }
    for c in node.children() {
        if c.has_children() {
            let _ = writeln!(out, "\n{:indent$}{}:", "", c.tag(), indent = depth * 2);
            print(out, c, depth + 1);
        } else {
            line(out, depth, c.tag(), c.text().trim());
        }
    }
}

fn sensors(out: &mut String, root: NodeRef<'_>) {
    for (tag, title, value) in [
        ("thermal", "Thermal", "DegreesC"),
        ("fan", "Fan RPMs", "RPMs"),
        ("power-supply", "Power Supplies", "Inserted"),
    ] {
        let Some(list) = root.at(&format!("{tag}/Slot1")) else { continue };
        let _ = writeln!(out, "----{title}----\nSlot Description                      Alarm      {value}");
        for e in list.entries() {
            let get = |k: &str| e.text_at(k).unwrap_or_default();
            let _ = writeln!(out, "S1   {:<32} {:<10} {}", get("description"), get("alarm"), get(value));
        }
        out.push('\n');
    }
}

fn pair(out: &mut String, root: NodeRef<'_>) {
    let Some(group) = root.child("group") else {
        out.push_str("HA not enabled\n");
        return;
    };
    let get = |path: &str| group.text_at(path).unwrap_or_default();
    let _ = writeln!(out, "Group 1:");
    line(out, 1, "Mode", get("mode"));
    let _ = writeln!(out, "  Local Information:");
    line(
        out,
        2,
        "State",
        &format!("{} (last {} seconds)", get("local-info/state"), get("local-info/state-duration")),
    );
    line(out, 2, "Priority", get("local-info/priority"));
    let _ = writeln!(out, "  Peer Information:");
    line(out, 2, "Connection status", get("peer-info/conn-status"));
    line(out, 2, "State", get("peer-info/state"));
    for (tag, title, short) in [
        ("conn-ha1", "HA1 Control", "HA1"),
        ("conn-ha1-backup", "HA1 Backup Control", ""),
        ("conn-ha2", "HA2 Data", "HA2"),
    ] {
        let state = get(&format!("peer-info/{tag}/conn-status"));
        let first = if short.is_empty() { String::new() } else { format!("; Primary {short} link") };
        let _ = writeln!(out, "    {title} Link Information:\n      Connection {state}{first}");
    }
    let _ = writeln!(out, "  Configuration Synchronization:");
    line(out, 2, "Enabled", get("running-sync-enabled"));
    line(out, 2, "Running Configuration", get("running-sync"));
}

fn licences(out: &mut String, root: NodeRef<'_>) {
    for e in root.at("licenses").into_iter().flat_map(|l| l.entries()) {
        let _ = writeln!(out, "License entry:");
        for (name, tag) in [
            ("Feature", "feature"),
            ("Description", "description"),
            ("Serial", "serial"),
            ("Issued", "issued"),
            ("Expires", "expires"),
            ("Expired?", "expired"),
        ] {
            line(out, 0, name, e.text_at(tag).unwrap_or_default());
        }
        out.push('\n');
    }
}

fn output(command: &str, answer: &str) -> String {
    let Ok(doc) = Doc::parse(format!("<result>{answer}</result>").as_bytes()) else {
        return answer.to_owned();
    };
    let root = doc.root();
    let mut out = String::new();
    match command {
        _ if !root.has_children() => out.push_str(root.text()),
        "show system info" => print(&mut out, root.child("system").unwrap_or(root), 0),
        "show system environmentals" => sensors(&mut out, root),
        "show high-availability state" => pair(&mut out, root),
        "request license info" => licences(&mut out, root),
        "show session info" => {
            for (name, tag, unit) in SESSIONS {
                line(&mut out, 0, name, &format!("{}{unit}", root.text_at(tag).unwrap_or("0")));
            }
        }
        _ => print(&mut out, root, 0),
    }
    out
}

/// Makes the archive as the device would.
pub fn support_file(machine: &Machine, world: &World, now: f64) -> Result<Vec<u8>, Fault> {
    let mut printed = String::new();
    for (command, xml) in COMMANDS {
        let doc = Doc::parse(xml.as_bytes()).map_err(|e| Fault::new(13, e.to_string()))?;
        // What this device does not know is left out, as on a real one.
        if let Ok(answer) = operate(machine, world, doc.root(), now) {
            let _ = write!(printed, "> {command}\n\n{}\n\n", output(command, &answer).trim_end());
        }
    }
    let mut logs: BTreeMap<&str, String> = BTreeMap::new();
    let troubles = world.troubles.read();
    let source = Source { device: machine.device, flows: &[], crossings: &[], troubles: &troubles };
    let mut entries = source.query("system", &Filter::All, 3000, 0, false, now);
    entries.reverse();
    drop(troubles);
    for entry in &entries {
        let get = |k: &str| entry.iter().find(|(n, _)| *n == k).map_or("", |(_, v)| v.as_str());
        let file = match get("subtype") {
            "vpn" => "ikemgr.log",
            "routing" => "routed.log",
            "ha" => "ha_agent.log",
            "userid" => "useridd.log",
            _ => "ms.log",
        };
        let severity = if matches!(get("severity"), "critical" | "high") { "Error" } else { "Info" };
        let _ = writeln!(
            logs.entry(file).or_default(),
            "{}.000 +0000 {severity}:  {}: {}",
            get("receive_time").replace('/', "-"),
            get("eventid"),
            get("opaque")
        );
    }

    let failed = |e: std::io::Error| Fault::new(13, e.to_string());
    let mut tar = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
    let mut add = |path: &str, data: &str| {
        let mut h = tar::Header::new_gnu();
        h.set_size(data.len() as u64);
        h.set_mode(0o644);
        h.set_mtime(now as u64);
        tar.append_data(&mut h, path, data.as_bytes())
    };
    add(&format!("tmp/cli/techsupport_{}.txt", machine.device.serial), &printed).map_err(failed)?;
    add("opt/pancfg/mgmt/saved-configs/running-config.xml", &machine.running()).map_err(failed)?;
    for (file, text) in &logs {
        add(&format!("var/log/pan/{file}"), text).map_err(failed)?;
    }
    tar.into_inner().and_then(GzEncoder::finish).map_err(failed)
}
