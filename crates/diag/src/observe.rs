//! Turning answers into measurements and states that can be watched.

use crate::facts::{Facts, Part};
use std::collections::{BTreeSet, HashMap};
use vertex_signal::{Alert, Rate, Reading};

/// Remembers the last totals, because devices count and do not measure.
#[derive(Debug, Default)]
pub struct Observer {
    rates: HashMap<String, Rate>,
    /// Every OSPF neighbour that was seen. One that fails is soon not told as
    /// down any more, but not told at all.
    neighbours: BTreeSet<String>,
}

/// Counters worth following even when they do not move.
const FOLLOWED: &[&str] = &[
    "flow_policy_deny",
    "flow_fwd_l3_noroute",
    "flow_fwd_l3_noarp",
    "flow_tcp_non_syn_drop",
    "flow_dos_syncookie_not_tcp_syn_ack",
    "nat_dynamic_port_xlat_failed",
    "tcp_drop_out_of_wnd",
    "flow_rcv_err",
    "pkt_alloc_failure",
];

/// The smallest difference from `before` that is worth a mention for a metric.
/// A few packets lost now and then, or a processor that is a point busier, are
/// different but tell nobody anything.
pub fn noticeable(metric: &str, before: f64) -> f64 {
    let before = before.abs();
    match metric.split(':').next().unwrap_or_default() {
        "buffers" | "descriptors" | "disk" | "logdisk" => 1.0,
        "sessions.percent" | "memory" | "swap" => 2.0,
        kind if kind.starts_with("cpu.") => 5.0,
        "drops" | "interface.errors" | "interface.drops" => (before * 0.25).max(1.0),
        "traffic" | "interface.in" | "interface.out" => (before * 0.1).max(100_000.0),
        _ => (before * 0.1).max(1.0),
    }
}

impl Observer {
    /// Asked at every beat.
    pub const VITAL: &[Part] = &[
        Part::Sessions,
        Part::DataPlane,
        Part::Management,
        Part::Drops,
        Part::Traffic,
        Part::Pair,
        Part::Interfaces,
    ];
    /// What leads to other devices. Whether it is there has to be known soon.
    pub const NEIGHBOURS: &[Part] = &[Part::Bgp, Part::Ospf, Part::Tunnels, Part::Agents, Part::Panorama];
    /// Asked now and then, because they change slowly or cost more.
    pub const SLOW: &[Part] =
        &[Part::Info, Part::Partitions, Part::Sensors, Part::RemoteUsers, Part::KnownUsers];

    /// Goes on waiting for what was missing when watching was interrupted.
    pub fn resume(&mut self, alerts: &[Alert]) {
        let lost = alerts.iter().filter(|a| a.signature == "neighbour-down");
        self.neighbours.extend(lost.filter_map(|a| a.subject.clone()));
    }

    fn rate(&mut self, name: String, at: i64, total: u64) -> Option<f64> {
        self.rates.entry(name).or_default().read(at, total as f64)
    }

    pub fn read(&mut self, facts: &Facts) -> Reading {
        let mut r = Reading::default();
        let at = facts.at;
        if let Some(s) = &facts.sessions {
            r.metric("sessions", s.active as f64);
            r.metric("sessions.new", s.per_second as f64);
            r.metric("packets", s.packets_per_second as f64);
            r.metric("traffic", s.kilobits_per_second as f64 * 1000.0);
            if s.maximum > 0 {
                r.metric("sessions.percent", 100.0 * s.active as f64 / s.maximum as f64);
            }
        }
        if let Some(d) = &facts.data_plane {
            // The latest ten seconds, so that single peaks do not decide.
            let recent = |v: &[f32]| v.iter().take(10).sum::<f32>() / v.len().clamp(1, 10) as f32;
            let small = |v: &[u8]| f64::from(recent(&v.iter().map(|x| f32::from(*x)).collect::<Vec<_>>()));
            r.metric("cpu.data", f64::from(recent(&d.load())));
            let cores: Vec<f64> = d.cores.iter().filter(|c| c.id != 0).map(|c| small(&c.load)).collect();
            if cores.len() > 1 {
                r.metric("cpu.data.max", cores.iter().copied().fold(0.0, f64::max));
                r.metric("cpu.data.min", cores.iter().copied().fold(100.0, f64::min));
            }
            r.metric("buffers", small(&d.buffers));
            r.metric("descriptors", small(&d.descriptors));
        }
        if let Some(m) = &facts.management {
            r.metric("cpu.management", f64::from(m.cpu));
            r.metric("memory", f64::from(m.memory));
            r.metric("swap", f64::from(m.swap));
        }
        if let Some(all) = &facts.drops {
            for c in all.iter().filter(|c| c.rate > 0) {
                r.metric(format!("drops:{}", c.name), c.rate as f64);
            }
            for name in FOLLOWED.iter().filter(|n| !all.iter().any(|c| c.name == **n && c.rate > 0)) {
                r.metric(format!("drops:{name}"), 0.0);
            }
        }
        let interfaces = facts.interfaces.as_deref().unwrap_or(&[]);
        let used = |name: &str| {
            let below = |n: &str| n.strip_prefix(name).is_some_and(|rest| rest.starts_with('.'));
            interfaces.iter().any(|i| i.zone.is_some() && (i.name == name || below(&i.name)))
        };
        for i in facts.traffic.iter().flatten().filter(|i| interfaces.is_empty() || used(&i.name)) {
            for (kind, total, scale) in [
                ("in", i.received, 8.0),
                ("out", i.sent, 8.0),
                ("errors", i.errors, 1.0),
                ("drops", i.drops, 1.0),
            ] {
                let name = format!("interface.{kind}:{}", i.name);
                if let Some(v) = self.rate(name.clone(), at, total) {
                    r.metric(name, v * scale);
                }
            }
        }
        for i in interfaces.iter().filter(|i| used(&i.name)) {
            if let Some(up) = i.up {
                r.state(format!("interface:{}", i.name), if up { "up" } else { "down" });
            }
        }
        if let Some(p) = facts.pair.as_ref().filter(|p| p.enabled) {
            r.state("ha.state", &p.state);
            r.state("ha.peer", p.peer_state.as_deref().unwrap_or("unknown"));
            r.state("ha.sync", p.sync.as_deref().unwrap_or("unknown"));
            for l in &p.links {
                r.state(format!("ha.link:{}", l.name), if l.up { "up" } else { "down" });
            }
        }
        for p in facts.bgp.iter().flatten() {
            r.state(format!("bgp:{}", p.name), &p.state);
            r.metric(format!("bgp.routes:{}", p.name), f64::from(p.accepted));
        }
        if let Some(all) = &facts.ospf {
            for n in all {
                r.state(format!("ospf:{}", n.address), n.state.to_lowercase());
            }
            self.neighbours.extend(all.iter().map(|n| n.address.clone()));
            for lost in self.neighbours.iter().filter(|n| !all.iter().any(|x| x.address == **n)) {
                r.state(format!("ospf:{lost}"), "gone");
            }
        }
        for t in facts.tunnels.iter().flatten() {
            r.state(format!("tunnel:{}", t.name), &t.state);
        }
        for a in facts.agents.iter().flatten() {
            r.state(
                format!("agent:{}", a.name),
                if a.state.starts_with("conn") { "connected" } else { "not connected" },
            );
        }
        for p in facts.panorama.iter().flatten() {
            r.state(
                format!("panorama:{}", p.server),
                if p.connected { "connected" } else { "not connected" },
            );
        }
        for s in facts.sensors.iter().flatten() {
            r.state(format!("alarm:{}", s.name), if s.alarm { "alarm" } else { "ok" });
        }
        for p in facts.partitions.iter().flatten() {
            // The log partition is meant to be nearly full.
            let kind = if p.mount.contains("panlogs") { "logdisk" } else { "disk" };
            r.metric(format!("{kind}:{}", p.mount), f64::from(p.percent));
        }
        if let Some(n) = facts.remote_users {
            r.metric("users.remote", f64::from(n));
        }
        if let Some(n) = facts.known_users {
            r.metric("users.known", f64::from(n));
        }
        if let Some(i) = &facts.info {
            r.state("version", &i.version);
        }
        // Each of these answers lists everything there is.
        r.complete = [
            ("interface:", facts.interfaces.is_some()),
            ("ha.", facts.pair.is_some()),
            ("bgp:", facts.bgp.is_some()),
            ("ospf:", facts.ospf.is_some()),
            ("tunnel:", facts.tunnels.is_some()),
            ("agent:", facts.agents.is_some()),
            ("panorama:", facts.panorama.is_some()),
            ("alarm:", facts.sensors.is_some()),
        ]
        .into_iter()
        .filter_map(|(begins, told)| told.then_some(begins))
        .collect();
        r
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ospf_neighbour_that_fails_is_missed() {
        let told = |all: &[&str]| {
            let one = |a: &&str| vertex_panos::read::OspfNeighbour {
                address: (*a).to_owned(),
                state: "Full".to_owned(),
                ..Default::default()
            };
            Facts { ospf: Some(all.iter().map(one).collect()), ..Facts::default() }
        };
        let states = |o: &mut Observer, f: &Facts| {
            let mut s = o.read(f).states;
            s.sort();
            s.into_iter().map(|(n, v)| format!("{n} {v}")).collect::<Vec<_>>()
        };
        let mut o = Observer::default();
        assert_eq!(
            states(&mut o, &told(&["10.0.0.1", "10.0.0.2"])),
            ["ospf:10.0.0.1 full", "ospf:10.0.0.2 full"]
        );
        assert_eq!(states(&mut o, &told(&["10.0.0.2"])), ["ospf:10.0.0.1 gone", "ospf:10.0.0.2 full"]);
        // Nobody was asked, so nothing is missed.
        assert!(states(&mut o, &Facts::default()).is_empty());
        let lost = r#"[{"signature": "neighbour-down", "title": "", "severity": "critical", "subject": "10.0.0.1",
            "since": 1, "lastSeen": 2, "evidence": [], "meaning": "", "advice": [], "commands": [], "runbook": null}]"#;
        let mut o = Observer::default();
        o.resume(&serde_json::from_str::<Vec<Alert>>(lost).unwrap());
        assert_eq!(states(&mut o, &told(&["10.0.0.2"])), ["ospf:10.0.0.1 gone", "ospf:10.0.0.2 full"]);
    }

    #[test]
    fn small_differences_are_not_worth_a_mention() {
        let says = |metric, before: f64, during: f64| (during - before).abs() >= noticeable(metric, before);
        assert!(!says("interface.drops:ethernet1/1", 0.0, 0.1) && says("drops:flow_policy_deny", 0.0, 40.0));
        assert!(!says("cpu.data", 7.0, 10.0) && says("cpu.data.max", 7.0, 60.0));
        assert!(!says("sessions", 26_000.0, 27_500.0) && says("sessions", 26_000.0, 12_000.0));
        assert!(!says("interface.in:ethernet1/9", 0.0, 9_000.0) && says("traffic", 1.1e9, 0.4e9));
        assert!(says("buffers", 14.0, 19.0));
    }
}
