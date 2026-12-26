//! Facts from a support file instead of a live device.
//!
//! The file holds what commands print for people. Where the device would have
//! answered in XML, the text is put into that shape first, so that one reader
//! serves both.

use crate::bundle::Bundle;
use crate::facts::{Facts, Part};
use regex::Regex;
use std::sync::LazyLock;
use vertex_panos::read::{
    HaState, LinkState, ManagementPlane, Sensor, SessionStats, SystemInfo, licenses, panorama_links,
    partitions,
};
use vertex_xml::{Doc, escape};

/// `name: value` lines as elements, with names turned by `rename`.
fn elements(text: &str, rename: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    for (name, value) in text.lines().filter_map(|l| l.split_once(':')) {
        if let Some(tag) = rename(name.trim()) {
            out.push_str(&format!("<{tag}>{}</{tag}>", escape(value.trim())));
        }
    }
    out
}

fn is_name(text: &str) -> bool {
    text.starts_with(|c: char| c.is_ascii_alphabetic())
        && text.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
}

fn system_info(text: &str) -> Option<SystemInfo> {
    let inside = elements(text, |n| is_name(n).then(|| n.to_owned()));
    let doc = Doc::parse(format!("<result><system>{inside}</system></result>").as_bytes()).ok()?;
    let info = SystemInfo::parse(doc.root());
    (!info.version.is_empty()).then_some(info)
}

fn session_stats(text: &str) -> Option<SessionStats> {
    let tag = |n: &str| {
        let tag = match n {
            "Number of sessions supported" => "num-max",
            "Number of allocated sessions" | "Number of active sessions" => "num-active",
            "Number of active TCP sessions" => "num-tcp",
            "Number of active UDP sessions" => "num-udp",
            "Number of active ICMP sessions" => "num-icmp",
            "New connection establish rate" => "cps",
            "Packet rate" => "pps",
            "Throughput" => "kbps",
            _ => return None,
        };
        Some(tag.to_owned())
    };
    // Values carry a unit here, as in `1200/s` or `85 kbps`.
    let plain: String = text
        .lines()
        .filter_map(|l| l.split_once(':'))
        .map(|(n, v)| {
            let digits: String = v.trim().chars().take_while(char::is_ascii_digit).collect();
            format!("{n}:{digits}\n")
        })
        .collect();
    let doc = Doc::parse(format!("<result>{}</result>", elements(&plain, tag)).as_bytes()).ok()?;
    let stats = SessionStats::parse(doc.root());
    (stats.maximum > 0).then_some(stats)
}

/// Splits a report of repeated blocks, each starting with `first`.
fn blocks<'t>(text: &'t str, first: &'t str) -> impl Iterator<Item = &'t str> {
    let starts: Vec<usize> = text.match_indices(first).map(|(i, _)| i).collect();
    let ends = starts.iter().skip(1).copied().chain([text.len()]).collect::<Vec<_>>();
    starts.into_iter().zip(ends).map(move |(a, b)| &text[a..b])
}

fn pair(text: &str) -> Option<HaState> {
    if text.contains("not enabled") {
        return Some(HaState::default());
    }
    if !text.contains("Group ") {
        return None;
    }
    let mut out = HaState { enabled: true, ..HaState::default() };
    // Links are described for both halves. What counts is what reaches the peer.
    let (mut section, mut of_peer, mut link) = ("", false, None);
    for line in text.lines().map(str::trim) {
        // `Connection up; Primary HA1 link`
        if let Some(state) = line.strip_prefix("Connection ").filter(|_| of_peer)
            && let Some(name) = link.take()
        {
            out.links.push(LinkState { name, up: state.starts_with("up") });
            continue;
        }
        let Some((name, value)) = line.split_once(':') else { continue };
        let value = value.trim();
        if value.is_empty() {
            of_peer = match name {
                "Peer Information" => true,
                "Local Information" | "Configuration Synchronization" => false,
                _ => of_peer,
            };
            link = name.strip_suffix(" Link Information").and_then(|n| {
                let (which, rest) = n.split_once(' ')?;
                let backup = if rest.contains("Backup") { "-backup" } else { "" };
                which.starts_with("HA").then(|| format!("{which}{backup}"))
            });
            section = match name {
                "Local Information" => "local",
                "Peer Information" => "peer",
                "Configuration Synchronization" => "sync",
                "Election Option Information" => "election",
                other if other.contains("Information") || other.contains("Monitor") => "",
                _ => section,
            };
            continue;
        }
        // `active (last 5 days)`
        let word = || value.split('(').next().unwrap_or(value).trim().to_owned();
        match (section, name) {
            ("" | "local", "Mode") => out.mode = value.to_owned(),
            ("local", "State") => out.state = word(),
            ("peer", "State") => out.peer_state = Some(word()),
            ("peer", "Connection status") => out.peer_connected = value.starts_with("up"),
            ("local", "Last non-functional state reason" | "Last suspended state reason") => {
                out.last_reason = Some(value.to_owned());
            }
            ("sync", "Running Configuration") => out.sync = Some(value.to_owned()),
            _ => {}
        }
    }
    Some(out)
}

fn sensors(text: &str) -> Vec<Sensor> {
    static ROW: LazyLock<Option<Regex>> =
        LazyLock::new(|| Regex::new(r"^\s*(S\d+)\s+(.+?)\s+(True|False)\b\s*(.*)$").ok());
    let Some(row) = ROW.as_ref() else { return Vec::new() };
    let (mut kind, mut unit) = ("", "");
    let mut out = Vec::new();
    for line in text.lines() {
        if let Some(title) = line.trim().strip_prefix("----") {
            (kind, unit) = match title.trim_end_matches('-').trim() {
                "Thermal" => ("thermal", "°C"),
                "Fan RPMs" | "Fans" => ("fan", "rpm"),
                "Power Rails" | "Power" => ("power", "V"),
                "Power Supplies" => ("power-supply", ""),
                _ => ("", ""),
            };
        } else if let Some(c) = row.captures(line).filter(|_| !kind.is_empty()) {
            let value = c[4].split_whitespace().next().and_then(|v| v.parse().ok());
            out.push(Sensor {
                kind: kind.to_owned(),
                name: c[2].to_owned(),
                value: value.filter(|_| kind != "power-supply"),
                unit: unit.to_owned(),
                alarm: &c[3] == "True",
            });
        }
    }
    out
}

/// Everything a support file tells about the state of the device.
pub fn from_bundle(b: &Bundle) -> Facts {
    let mut f = Facts::default();
    let out = |command: &str| b.output(command).filter(|t| !t.trim().is_empty());
    f.info = out("show system info").and_then(system_info);
    f.sessions = out("show session info").and_then(session_stats);
    f.management = out("show system resources").map(ManagementPlane::parse).filter(|m| m.memory_total_mb > 0);
    f.partitions = out("show system disk-space").map(partitions).filter(|p| !p.is_empty());
    f.sensors = out("show system environmentals").map(sensors).filter(|s| !s.is_empty());
    f.panorama = out("show panorama-status").map(panorama_links);
    f.pair =
        ["show high-availability state", "show high-availability all"].iter().find_map(|c| pair(out(c)?));
    f.licenses = out("request license info").and_then(|t| {
        let entry = |block: &str| {
            let tag = |n: &str| {
                Some(n.trim_end_matches('?').to_lowercase().replace(' ', "-")).filter(|n| is_name(n))
            };
            format!("<entry>{}</entry>", elements(block, tag))
        };
        let all: String = blocks(t, "Feature:").map(entry).collect();
        let doc = Doc::parse(format!("<result><licenses>{all}</licenses></result>").as_bytes()).ok()?;
        Some(licenses(doc.root(), jiff::ZonedDateTime::now().date())).filter(|l| !l.is_empty())
    });
    // Its own clock says when the file was made, but not in which zone.
    f.at = jiff::Timestamp::now().as_millisecond();
    for p in [Part::Info, Part::Management, Part::Partitions, Part::Licenses] {
        if !f.knows(p) {
            f.missing.insert(p.name().to_owned(), "The support file does not contain it".to_owned());
        }
    }
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_becomes_facts() {
        let info = system_info("hostname: edge\nip-address: 192.0.2.1\nuptime: 12 days, 3:04:05\nmodel: PA-440\nserial: 000000000102\nsw-version: 11.1.6\napp-version: 8931-9120\n").unwrap();
        assert_eq!((info.hostname.as_str(), info.version.as_str()), ("edge", "11.1.6"));
        assert!(info.uptime_seconds > 12 * 86_400);

        let s = session_stats("Number of sessions supported:                    199998\nNumber of allocated sessions:                    1523\nNumber of active TCP sessions:                   1200\nPacket rate:                                     4312/s\nThroughput:                                      28540 kbps\nNew connection establish rate:                   31 cps\n").unwrap();
        assert_eq!(
            (s.maximum, s.active, s.packets_per_second, s.kilobits_per_second),
            (199_998, 1523, 4312, 28_540)
        );

        let p = pair("Group 1:\n  Mode: Active-Passive\n  Local Information:\n    Version: 1\n    State: active (last 5 days)\n  Peer Information:\n    Connection status: up\n    State: passive (last 5 days)\n    HA1 Control Link Information:\n      IP Address: 192.0.2.9\n      Connection up; Primary HA1 link\n    HA1 Backup Control Link Information:\n      IP Address: 192.0.2.10\n      Connection down\n    HA2 Data Link Information:\n      Connection up; Primary HA2 link\n  Configuration Synchronization:\n    Enabled: yes\n    Running Configuration: synchronized\n").unwrap();
        assert_eq!(
            (p.state.as_str(), p.peer_state.as_deref(), p.peer_connected),
            ("active", Some("passive"), true)
        );
        assert_eq!(p.sync.as_deref(), Some("synchronized"));
        let links: Vec<_> = p.links.iter().map(|l| (l.name.as_str(), l.up)).collect();
        assert_eq!(links, [("HA1", true), ("HA1-backup", false), ("HA2", true)]);
        assert!(!pair("HA not enabled").unwrap().enabled);

        let s = sensors(
            "----Thermal----\nSlot Description                 Alarm  Degrees C  Min C  Max C\nS1   Temperature near the CPU    False  41.5       0.0    60.0\n\n----Power Supplies----\nSlot Description                 Alarm  Inserted\nS1   Power Supply #2 (right)     True   True\n",
        );
        assert_eq!(s.len(), 2);
        assert_eq!((s[0].value, s[0].alarm), (Some(41.5), false));
        assert!(s[1].alarm && s[1].kind == "power-supply" && s[1].value.is_none());
    }
}
