//! What is different after a change.

use crate::facts::{Facts, Part};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use ts_rs::TS;
use vertex_net::{grouped, plural};
use vertex_signal::Severity;

/// Entries listed per kind of difference. The count is always complete.
const LISTED: usize = 1000;

/// The first entries, and how many more there are.
fn listed(mut all: Vec<String>) -> Vec<String> {
    let more = all.len().saturating_sub(LISTED);
    if more > 0 {
        all.truncate(LISTED);
        all.push(format!("and {} more", grouped(more as u64)));
    }
    all
}

/// Everything that is compared: the question, its area and what it is about.
const COMPARED: &[(Part, &str, &str)] = &[
    (Part::Info, "software", "Software and uptime"),
    (Part::Pair, "high availability", "State of the pair"),
    (Part::Interfaces, "interfaces", "Interfaces"),
    (Part::Routes, "routing", "Routes"),
    (Part::Bgp, "routing", "BGP peers"),
    (Part::Ospf, "routing", "OSPF neighbours"),
    (Part::Tunnels, "tunnels", "Tunnels"),
    (Part::Arp, "network", "Neighbours with a known hardware address"),
    (Part::Sessions, "traffic", "Sessions and throughput"),
    (Part::Drops, "traffic", "Dropped packets"),
    (Part::RemoteUsers, "users", "People connected remotely"),
    (Part::KnownUsers, "users", "Addresses with a known user"),
    (Part::Agents, "users", "User agents"),
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Difference {
    pub area: String,
    pub severity: Severity,
    pub title: String,
    pub before: String,
    pub after: String,
    pub details: Vec<String>,
}

struct Differences(Vec<Difference>);

impl Differences {
    fn add(
        &mut self,
        area: &str,
        severity: Severity,
        title: impl Into<String>,
        before: impl Into<String>,
        after: impl Into<String>,
    ) {
        self.0.push(Difference {
            area: area.to_owned(),
            severity,
            title: title.into(),
            before: before.into(),
            after: after.into(),
            details: Vec::new(),
        });
    }

    fn value(&mut self, area: &str, severity: Severity, title: &str, before: &str, after: &str) {
        if before != after {
            self.add(area, severity, title, before, after);
        }
    }

    /// A number that fell or rose by more than a share of itself.
    fn amount(&mut self, area: &str, title: &str, before: f64, after: f64, tolerance: f64) {
        let change = (after - before) / before.max(1.0);
        if change.abs() < tolerance || (after - before).abs() < 10.0 {
            return;
        }
        let severity = if change < -0.5 {
            Severity::Critical
        } else if change < 0.0 {
            Severity::Warning
        } else {
            Severity::Notice
        };
        let how = if change < 0.0 { "fewer" } else { "more" };
        self.add(
            area,
            severity,
            format!("{title}: {:.0}% {how}", change.abs() * 100.0),
            grouped(before as u64),
            grouped(after as u64),
        );
    }

    /// Things that are there only before or only after.
    fn lists(
        &mut self,
        area: &str,
        what: (&str, &str),
        lost: Severity,
        before: &BTreeMap<String, String>,
        after: &BTreeMap<String, String>,
    ) {
        let only = |a: &BTreeMap<String, String>, b: &BTreeMap<String, String>| -> Vec<String> {
            a.iter()
                .filter(|(k, _)| !b.contains_key(*k))
                .map(|(k, v)| if v.is_empty() { k.clone() } else { format!("{k} ({v})") })
                .collect()
        };
        for (list, severity, verb) in
            [(only(before, after), lost, "gone"), (only(after, before), Severity::Notice, "new")]
        {
            if list.is_empty() {
                continue;
            }
            let title = format!("{} {} {verb}", list.len(), if list.len() == 1 { what.0 } else { what.1 });
            let (a, b) = (before.len().to_string(), after.len().to_string());
            self.0.push(Difference {
                area: area.to_owned(),
                severity,
                title,
                before: a,
                after: b,
                details: listed(list),
            });
        }
    }

    /// What cannot be compared, because it was not told one time or both. It
    /// must not look as if it had stayed the same.
    fn unread(&mut self, before: &Facts, after: &Facts) {
        let mut never = Vec::new();
        for (part, area, what) in COMPARED {
            let why = |f: &Facts| f.missing.get(part.name()).cloned().unwrap_or_else(|| "Not asked".into());
            let (when, reason, a, b) = match (before.has(*part), after.has(*part)) {
                (true, true) => continue,
                (true, false) => ("afterwards", why(after), "read", "no answer"),
                (false, true) => ("before", why(before), "no answer", "read"),
                (false, false) => {
                    // Panorama has no interfaces, and nobody asks it for them.
                    if before.knows(*part) || after.knows(*part) {
                        never.push(format!(
                            "{what}: {}",
                            if after.knows(*part) { why(after) } else { why(before) }
                        ));
                    }
                    continue;
                }
            };
            self.0.push(Difference {
                area: (*area).to_owned(),
                severity: Severity::Warning,
                title: format!("Not compared: {what} could not be read {when}"),
                before: a.to_owned(),
                after: b.to_owned(),
                details: vec![reason],
            });
        }
        if !never.is_empty() {
            self.0.push(Difference {
                area: "not compared".to_owned(),
                severity: Severity::Notice,
                title: plural(
                    never.len(),
                    "thing could not be read either time",
                    "things could not be read either time",
                ),
                before: String::new(),
                after: String::new(),
                details: never,
            });
        }
    }

    /// Things that are there both times, but in another state.
    fn states(
        &mut self,
        area: &str,
        before: &BTreeMap<String, String>,
        after: &BTreeMap<String, String>,
        good: impl Fn(&str) -> bool,
    ) {
        for (name, was) in before {
            if let Some(is) = after.get(name).filter(|is| *is != was) {
                let severity = match (good(was), good(is)) {
                    (true, false) => Severity::Critical,
                    (false, true) => Severity::Notice,
                    _ => Severity::Warning,
                };
                self.add(area, severity, name, was, is);
            }
        }
    }
}

fn map<T>(list: &[T], entry: impl Fn(&T) -> (String, String)) -> BTreeMap<String, String> {
    list.iter().map(entry).collect()
}

/// Everything that matters about two moments of one device, the worst first.
pub fn compare(before: &Facts, after: &Facts) -> Vec<Difference> {
    let mut d = Differences(Vec::new());
    d.unread(before, after);
    if let (Some(a), Some(b)) = (&before.info, &after.info) {
        d.value("software", Severity::Notice, "PAN-OS version", &a.version, &b.version);
        let or = |v: &Option<String>| v.clone().unwrap_or_default();
        d.value(
            "software",
            Severity::Notice,
            "Application definitions",
            &or(&a.applications),
            &or(&b.applications),
        );
        if b.uptime_seconds + 60 < a.uptime_seconds {
            d.add(
                "software",
                Severity::Notice,
                "The device was restarted",
                a.uptime.as_str(),
                b.uptime.as_str(),
            );
        }
    }
    if let (Some(a), Some(b)) = (&before.pair, &after.pair) {
        d.value("high availability", Severity::Warning, "Role of this firewall", &a.state, &b.state);
        let or = |v: &Option<String>| v.clone().unwrap_or_else(|| "unknown".into());
        let sync =
            if b.sync.as_deref() == Some("synchronized") { Severity::Notice } else { Severity::Critical };
        d.value("high availability", sync, "Configurations of the pair", &or(&a.sync), &or(&b.sync));
        let word = |up: bool| if up { "up" } else { "down" };
        let links = |p: &vertex_panos::read::HaState| {
            map(&p.links, |l| (format!("Link {}", l.name), word(l.up).to_owned()))
        };
        d.states("high availability", &links(a), &links(b), |s| s == "up");
    }
    if let (Some(a), Some(b)) = (&before.interfaces, &after.interfaces) {
        let known = |list: &[vertex_panos::read::InterfaceState]| {
            let physical = list
                .iter()
                .filter_map(|i| Some((i.name.clone(), if i.up? { "up" } else { "down" }.to_owned())));
            physical.collect::<BTreeMap<_, _>>()
        };
        d.states("interfaces", &known(a), &known(b), |s| s == "up");
        d.lists("interfaces", ("interface", "interfaces"), Severity::Critical, &known(a), &known(b));
    }
    if let (Some(a), Some(b)) = (&before.routes, &after.routes) {
        // Next hops may change without a route being lost, so they are compared apart.
        let key = |r: &vertex_panos::read::RouteState| {
            (format!("{} in {}", r.destination, r.router), String::new())
        };
        let active = |l: &[vertex_panos::read::RouteState]| {
            l.iter().filter(|r| r.active).map(key).collect::<BTreeMap<_, _>>()
        };
        d.lists("routing", ("route", "routes"), Severity::Critical, &active(a), &active(b));
        let hops = |l: &[vertex_panos::read::RouteState]| {
            let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
            for r in l.iter().filter(|r| r.active) {
                out.entry(key(r).0).or_default().push(format!("{} ({})", r.next_hop, r.source));
            }
            out.into_iter()
                .map(|(k, mut v)| {
                    v.sort();
                    (k, v.join(", "))
                })
                .collect::<BTreeMap<_, _>>()
        };
        let (old, new) = (hops(a), hops(b));
        let moved: Vec<String> = old
            .iter()
            .filter_map(|(k, v)| new.get(k).filter(|n| *n != v).map(|n| format!("{k}: {v} → {n}")))
            .collect();
        if !moved.is_empty() {
            let text = plural(moved.len(), "route takes another path", "routes take another path");
            d.add("routing", Severity::Warning, text, "", "");
            if let Some(last) = d.0.last_mut() {
                last.details = listed(moved);
            }
        }
    }
    if let (Some(a), Some(b)) = (&before.bgp, &after.bgp) {
        let known = |l: &[vertex_panos::read::BgpPeerState]| {
            map(l, |p| (format!("BGP peer {}", p.name), p.state.clone()))
        };
        d.states("routing", &known(a), &known(b), |s| s == "Established");
        d.lists("routing", ("BGP peer", "BGP peers"), Severity::Critical, &known(a), &known(b));
        for p in a {
            if let Some(n) =
                b.iter().find(|n| n.name == p.name && n.state == "Established" && p.state == "Established")
            {
                d.amount(
                    "routing",
                    &format!("Routes from {}", p.name),
                    f64::from(p.accepted),
                    f64::from(n.accepted),
                    0.1,
                );
            }
        }
    }
    if let (Some(a), Some(b)) = (&before.ospf, &after.ospf) {
        let known = |l: &[vertex_panos::read::OspfNeighbour]| {
            map(l, |n| (format!("OSPF neighbour {}", n.address), n.state.clone()))
        };
        d.states("routing", &known(a), &known(b), |s| s.starts_with("full"));
        d.lists("routing", ("OSPF neighbour", "OSPF neighbours"), Severity::Critical, &known(a), &known(b));
    }
    if let (Some(a), Some(b)) = (&before.tunnels, &after.tunnels) {
        let known = |l: &[vertex_panos::read::TunnelState]| {
            map(l, |t| (format!("Tunnel {}", t.name), t.state.clone()))
        };
        d.states("tunnels", &known(a), &known(b), |s| s == "active");
        d.lists("tunnels", ("tunnel", "tunnels"), Severity::Critical, &known(a), &known(b));
    }
    if let (Some(a), Some(b)) = (&before.arp, &after.arp) {
        d.amount("network", "Neighbours with a known hardware address", a.len() as f64, b.len() as f64, 0.2);
    }
    if let (Some(a), Some(b)) = (&before.sessions, &after.sessions) {
        d.amount("traffic", "Sessions", a.active as f64, b.active as f64, 0.3);
        d.amount(
            "traffic",
            "Throughput in kbit/s",
            a.kilobits_per_second as f64,
            b.kilobits_per_second as f64,
            0.5,
        );
    }
    if let (Some(a), Some(b)) = (before.remote_users, after.remote_users) {
        d.amount("users", "People connected remotely", f64::from(a), f64::from(b), 0.2);
    }
    if let (Some(a), Some(b)) = (before.known_users, after.known_users) {
        d.amount("users", "Addresses with a known user", f64::from(a), f64::from(b), 0.2);
    }
    if let (Some(a), Some(b)) = (&before.agents, &after.agents) {
        let known = |l: &[vertex_panos::read::UserAgent]| {
            map(l, |x| {
                (
                    format!("User agent {}", x.name),
                    if x.state.starts_with("conn") { "connected" } else { "not connected" }.to_owned(),
                )
            })
        };
        d.states("users", &known(a), &known(b), |s| s == "connected");
    }
    if let (Some(a), Some(b)) = (&before.drops, &after.drops) {
        for c in b.iter().filter(|c| c.rate >= 25 && c.name != "flow_policy_deny") {
            let was = a.iter().find(|o| o.name == c.name).map_or(0, |o| o.rate);
            if c.rate > was * 3 {
                d.add(
                    "traffic",
                    Severity::Warning,
                    format!("More drops: {}", c.name),
                    format!("{} per second", grouped(was)),
                    format!("{} per second", grouped(c.rate)),
                );
            }
        }
    }
    d.0.sort_by_key(|x| std::cmp::Reverse(x.severity));
    d.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_could_not_be_read_is_not_called_unchanged() {
        let mut before = Facts {
            bgp: Some(Vec::new()),
            tunnels: Some(Vec::new()),
            remote_users: Some(3),
            ..Facts::default()
        };
        assert_eq!(compare(&before, &before), []);
        let mut after = before.clone();
        after.bgp = None;
        after.missing.insert("bgp".into(), "No answer within 20 s".into());
        before.tunnels = None;
        before.missing.insert("tunnels".into(), "Server error".into());
        for f in [&mut before, &mut after] {
            f.missing.insert("agents".into(), "Not allowed for this role".into());
        }
        let said: Vec<String> = compare(&before, &after)
            .into_iter()
            .map(|d| {
                format!("{:?}: {} ({} → {}) {}", d.severity, d.title, d.before, d.after, d.details.join(", "))
            })
            .collect();
        assert_eq!(
            said,
            [
                "Warning: Not compared: BGP peers could not be read afterwards (read → no answer) No answer within 20 s",
                "Warning: Not compared: Tunnels could not be read before (no answer → read) Server error",
                "Notice: 1 thing could not be read either time ( → ) User agents: Not allowed for this role",
            ]
        );
    }

    #[test]
    fn everything_that_is_compared_is_missed_when_it_cannot_be_read() {
        // A part that is compared below but not listed above would be skipped in silence.
        let text = include_str!("compare.rs");
        let (_, body) = text.split_once("pub fn compare(").unwrap_or_default();
        let (body, _) = body.split_once("mod tests").unwrap_or_default();
        for part in Part::ALL {
            let used = body.contains(&format!("before.{}", part.name()));
            assert_eq!(used, COMPARED.iter().any(|c| c.0 == *part), "{}", part.name());
        }
    }
}
