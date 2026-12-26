//! Judging the state of a device.

use crate::facts::{Facts, Part};
use crate::knowledge::{counter, release};
use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vertex_net::{grouped, plural};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub enum Grade {
    Good,
    /// It could not be read, or does not apply.
    Unknown,
    Attention,
    Bad,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Health {
    pub id: String,
    pub area: String,
    pub title: String,
    pub grade: Grade,
    pub summary: String,
    /// The things concerned, one per line.
    pub details: Vec<String>,
    /// What to do. Empty when nothing has to be done.
    pub advice: String,
    /// A guided procedure for it.
    pub runbook: Option<String>,
}

struct Verdict {
    grade: Grade,
    summary: String,
    details: Vec<String>,
}

fn verdict(grade: Grade, summary: impl Into<String>) -> Option<Verdict> {
    Some(Verdict { grade, summary: summary.into(), details: Vec::new() })
}

/// The worst of several, and all of them in words.
fn listed(
    bad: Vec<String>,
    grade: Grade,
    good: impl Into<String>,
    some: impl FnOnce(usize) -> String,
) -> Option<Verdict> {
    if bad.is_empty() {
        return verdict(Grade::Good, good);
    }
    Some(Verdict { grade, summary: some(bad.len()), details: bad })
}

fn level(value: f64, attention: f64, bad: f64) -> Grade {
    match value {
        v if v >= bad => Grade::Bad,
        v if v >= attention => Grade::Attention,
        _ => Grade::Good,
    }
}

/// Drops of packets that belong to no connection any more.
pub(crate) const LATE: [&str; 2] = ["flow_tcp_non_syn_drop", "tcp_drop_out_of_wnd"];

struct Check {
    id: &'static str,
    area: &'static str,
    title: &'static str,
    needs: &'static [Part],
    advice: &'static str,
    runbook: Option<&'static str>,
    judge: fn(&Facts, Date) -> Option<Verdict>,
}

const CHECKS: &[Check] = &[
    Check {
        id: "release",
        area: "software",
        title: "PAN-OS release",
        needs: &[Part::Info],
        advice: "Plan an upgrade to a release that still receives corrections.",
        runbook: Some("upgrade-ready"),
        judge: |f, today| {
            let info = f.info.as_ref()?;
            let Some(r) = release(&info.version) else {
                return verdict(Grade::Unknown, format!("Nothing is known about release {}", info.version));
            };
            let last = r.last_day()?;
            let standard = r.standard_until.parse::<Date>().ok()?;
            let how = match r.grade(today) {
                Grade::Bad => format!("has not been maintained since {last}"),
                _ if standard < today => format!("is in extended support until {last}"),
                _ if standard < last => {
                    format!("has standard support until {standard}, and extended support until {last}")
                }
                _ => format!("has standard support until {last}"),
            };
            let how = format!("{} {how}", r.release);
            verdict(r.grade(today), format!("{how} (running {})", info.version))
        },
    },
    Check {
        id: "content",
        area: "software",
        title: "Application and threat definitions",
        needs: &[Part::Info],
        advice: "Check the update schedule and whether the firewall reaches the update servers.",
        runbook: Some("content-updates"),
        judge: |f, today| {
            let info = f.info.as_ref()?;
            let from: Date = info.applications_from.as_deref()?.parse().ok()?;
            let age = from.until(today).map_or(0, |s| s.get_days());
            let name = info.applications.as_deref().unwrap_or("installed");
            verdict(
                level(f64::from(age), 14.0, 45.0),
                format!("Release {name} is {}", plural(age.max(0) as usize, "day old", "days old")),
            )
        },
    },
    Check {
        id: "licences",
        area: "software",
        title: "Licences",
        needs: &[Part::Licenses],
        advice: "Renew what is still needed. Without a licence the matching protection stops being updated.",
        runbook: None,
        judge: |f, _| {
            let mut grade = Grade::Attention;
            let mut out = Vec::new();
            for l in f.licenses.as_ref()? {
                match l.days_left {
                    _ if l.expired => {
                        grade = Grade::Bad;
                        out.push(format!("{} expired", l.feature));
                    }
                    Some(d) if d <= 60 => {
                        if d <= 7 {
                            grade = Grade::Bad;
                        }
                        out.push(format!(
                            "{} expires in {}",
                            l.feature,
                            plural(d.max(0) as usize, "day", "days")
                        ));
                    }
                    _ => {}
                }
            }
            listed(out, grade, "All licences are valid for at least 60 days", |n| {
                plural(n, "licence needs attention", "licences need attention")
            })
        },
    },
    Check {
        id: "time",
        area: "management",
        title: "Clock",
        needs: &[Part::Time],
        advice: "Set two time servers. A wrong clock breaks certificates, sign-ins and the order of logs.",
        runbook: None,
        judge: |f, _| {
            let t = f.time.as_ref()?;
            let lost: Vec<String> = t
                .servers
                .iter()
                .filter(|s| !s.reachable)
                .map(|s| format!("{} cannot be reached", s.name))
                .collect();
            match &t.source {
                None if t.servers.is_empty() => verdict(Grade::Attention, "No time server is set"),
                None => Some(Verdict {
                    grade: Grade::Bad,
                    summary: "No time server is being followed".into(),
                    details: lost,
                }),
                Some(s) => listed(lost, Grade::Attention, format!("Follows {s}"), |n| {
                    format!("Follows {s}, but {}", plural(n, "server is missing", "servers are missing"))
                }),
            }
        },
    },
    Check {
        id: "pending",
        area: "management",
        title: "Uncommitted changes",
        needs: &[Part::Pending],
        advice: "Find out whose changes they are before committing. They would become part of the next commit.",
        runbook: None,
        judge: |f, _| match f.pending? {
            true => verdict(Grade::Attention, "The candidate configuration differs from the running one"),
            false => verdict(Grade::Good, "Everything is committed"),
        },
    },
    Check {
        id: "jobs",
        area: "management",
        title: "Recent jobs",
        needs: &[Part::Jobs],
        advice: "Open the job to see its messages. A failed commit leaves the previous configuration in force.",
        runbook: Some("commit-fails"),
        judge: |f, _| {
            let recent = f.jobs.as_ref()?.iter().take(20);
            let failed =
                recent.filter(|j| j.failed()).map(|j| format!("{} {} at {}", j.kind, j.id, j.queued));
            listed(failed.collect(), Grade::Attention, "None of the last 20 jobs failed", |n| {
                plural(n, "of the last 20 jobs failed", "of the last 20 jobs failed")
            })
        },
    },
    Check {
        id: "panorama",
        area: "management",
        title: "Connection to Panorama",
        needs: &[Part::Panorama],
        advice: "Without Panorama neither policy nor logs are passed on. Check the path on port 3978 and the certificates.",
        runbook: Some("panorama-lost"),
        judge: |f, _| {
            let links = f.panorama.as_ref()?;
            if links.is_empty() {
                return verdict(Grade::Good, "Managed on its own");
            }
            let lost: Vec<String> = links
                .iter()
                .filter(|l| !l.connected)
                .map(|l| format!("{} is not connected", l.server))
                .collect();
            let grade = if lost.len() == links.len() { Grade::Bad } else { Grade::Attention };
            listed(lost, grade, format!("Connected to {}", links[0].server), |n| {
                plural(n, "connection is down", "connections are down")
            })
        },
    },
    Check {
        id: "pair",
        area: "high availability",
        title: "High availability",
        needs: &[Part::Pair],
        advice: "Repair this before anything else is changed. Until then a failure would interrupt traffic.",
        runbook: Some("ha-out-of-sync"),
        judge: |f, _| {
            let p = f.pair.as_ref()?;
            if !p.enabled {
                return verdict(Grade::Good, "This firewall stands alone");
            }
            let mut out = Vec::new();
            if !p.peer_connected {
                out.push("The other firewall cannot be reached".to_owned());
            }
            let peer = p.peer_state.as_deref().unwrap_or("unknown");
            let expected = matches!(
                (p.state.as_str(), peer),
                ("active", "passive" | "active-secondary")
                    | ("passive", "active")
                    | ("active-primary", "active-secondary")
                    | ("active-secondary", "active-primary")
            );
            if !expected {
                out.push(format!("This firewall is {}, the other one is {peer}", p.state));
            }
            if let Some(s) = p.sync.as_deref().filter(|s| *s != "synchronized") {
                out.push(format!("Configurations: {s}"));
            }
            listed(
                out,
                Grade::Bad,
                format!("This firewall is {}, the other one {peer}, configurations are equal", p.state),
                |n| plural(n, "problem in the pair", "problems in the pair"),
            )
        },
    },
    Check {
        id: "pair-links",
        area: "high availability",
        title: "Links of the pair",
        needs: &[Part::Pair],
        advice: "Repair this before anything else is changed. If the last control link fails, both firewalls become active.",
        runbook: Some("ha-link"),
        judge: |f, _| {
            let p = f.pair.as_ref()?;
            if !p.enabled {
                return verdict(Grade::Good, "There is no pair");
            }
            // Without any control link they cannot agree on who is active.
            let mut control = p.links.iter().filter(|l| l.name.starts_with("HA1")).peekable();
            let blind = control.peek().is_some() && control.all(|l| !l.up);
            let own = p.links.iter().filter(|l| !l.up).map(|l| format!("{} is down", l.name));
            let watched = p.monitored.iter().filter(|l| !l.up);
            listed(
                own.chain(watched.map(|l| format!("{} is monitored and down", l.name))).collect(),
                if blind { Grade::Bad } else { Grade::Attention },
                "All of them are up",
                |n| plural(n, "link is down", "links are down"),
            )
        },
    },
    Check {
        id: "data-plane",
        area: "performance",
        title: "Data plane load",
        needs: &[Part::DataPlane],
        advice: "See which traffic causes the load, and whether it can bypass inspection or be spread out.",
        runbook: Some("data-plane-load"),
        judge: |f, _| {
            let d = f.data_plane.as_ref()?;
            let load = d.load();
            let mean = load.iter().sum::<f32>() / load.len().max(1) as f32;
            let busiest = d.cores.iter().filter_map(|c| {
                let own = c.load.iter().map(|v| f32::from(*v)).sum::<f32>() / c.load.len().max(1) as f32;
                (c.id != 0).then_some((c.id, own))
            });
            let top = busiest.max_by(|a, b| a.1.total_cmp(&b.1));
            let grade = level(f64::from(mean), 70.0, 85.0)
                .max(top.map_or(Grade::Good, |t| if t.1 >= 95.0 { Grade::Attention } else { Grade::Good }));
            let text = top.map_or(String::new(), |(c, l)| format!(", busiest core {c} at {l:.0}%"));
            verdict(grade, format!("{mean:.0}% over the last minute{text}"))
        },
    },
    Check {
        id: "buffers",
        area: "performance",
        title: "Packet buffers",
        needs: &[Part::DataPlane],
        advice: "Find the sessions that hold the buffers. When they are used up, packets of everybody are dropped.",
        runbook: Some("packet-buffers"),
        judge: |f, _| {
            let d = f.data_plane.as_ref()?;
            let high = |v: &[u8]| v.iter().copied().max().map(f64::from);
            let (buffers, descriptors) = (high(&d.buffers)?, high(&d.descriptors).unwrap_or(0.0));
            let grade = level(buffers, 50.0, 80.0).max(level(descriptors, 70.0, 90.0));
            verdict(
                grade,
                format!(
                    "Buffers up to {buffers:.0}%, descriptors up to {descriptors:.0}% in the last minute"
                ),
            )
        },
    },
    Check {
        id: "sessions",
        area: "performance",
        title: "Session table",
        needs: &[Part::Sessions],
        advice: "See who holds the sessions, and shorten timeouts only where that is safe.",
        runbook: Some("session-table"),
        judge: |f, _| {
            let s = f.sessions.as_ref().filter(|s| s.maximum > 0)?;
            let share = 100.0 * s.active as f64 / s.maximum as f64;
            verdict(
                level(share, 70.0, 85.0),
                format!("{} of {} sessions in use ({share:.0}%)", grouped(s.active), grouped(s.maximum)),
            )
        },
    },
    Check {
        id: "management-load",
        area: "performance",
        title: "Management plane load",
        needs: &[Part::Management],
        advice: "Look for reports, frequent API calls and heavy logging. Traffic is not affected at first, but commits and logs are.",
        runbook: Some("management-slow"),
        judge: |f, _| {
            let m = f.management.as_ref()?;
            verdict(
                level(f64::from(m.cpu), 80.0, 95.0),
                format!("Processor at {:.0}%, load average {:.1}", m.cpu, m.load),
            )
        },
    },
    Check {
        id: "management-memory",
        area: "performance",
        title: "Management plane memory",
        needs: &[Part::Management],
        advice: "Watch which process grows. Memory that only ever grows points to a defect, and ends in a restart.",
        runbook: Some("management-slow"),
        judge: |f, _| {
            let m = f.management.as_ref()?;
            let grade = level(f64::from(m.memory), 80.0, 92.0).max(level(f64::from(m.swap), 25.0, 60.0));
            verdict(
                grade,
                format!(
                    "{:.0}% of {} MB in use, {:.0}% of swap",
                    m.memory,
                    grouped(m.memory_total_mb),
                    m.swap
                ),
            )
        },
    },
    Check {
        id: "disks",
        area: "hardware",
        title: "Disk space",
        needs: &[Part::Partitions],
        advice: "Remove old software images, captures and core files. Log partitions are emptied on their own.",
        runbook: Some("disk-full"),
        judge: |f, _| {
            let parts = f.partitions.as_ref()?;
            // The log partition is meant to be nearly full.
            let limit = |p: &str| if p.contains("panlogs") { 97 } else { 85 };
            let full: Vec<_> = parts.iter().filter(|p| p.percent >= limit(&p.mount)).collect();
            let grade = if full.iter().any(|p| p.percent >= 97) { Grade::Bad } else { Grade::Attention };
            let top = parts.iter().filter(|p| !p.mount.contains("panlogs")).max_by_key(|p| p.percent);
            let good = top.map_or(String::new(), |p| format!("Fullest is {} at {}%", p.mount, p.percent));
            listed(
                full.iter().map(|p| format!("{} is {}% full", p.mount, p.percent)).collect(),
                grade,
                good,
                |n| plural(n, "partition is nearly full", "partitions are nearly full"),
            )
        },
    },
    Check {
        id: "hardware",
        area: "hardware",
        title: "Hardware",
        needs: &[Part::Sensors],
        advice: "Check the part on site. A single power supply or fan leaves no reserve.",
        runbook: None,
        judge: |f, _| {
            let all = f.sensors.as_ref()?;
            if all.is_empty() {
                return verdict(Grade::Unknown, "This model reports no sensors");
            }
            let alarms = all.iter().filter(|s| s.alarm).map(|s| s.name.clone()).collect();
            listed(
                alarms,
                Grade::Bad,
                format!("{} report normal values", plural(all.len(), "sensor", "sensors")),
                |n| plural(n, "alarm", "alarms"),
            )
        },
    },
    Check {
        id: "links",
        area: "network",
        title: "Interfaces",
        needs: &[Part::Interfaces],
        advice: "Check cable, transceiver and the port at the other end. Ports that are not needed should be switched off.",
        runbook: Some("interface-errors"),
        judge: |f, _| {
            let all = f.interfaces.as_ref()?;
            // A port counts as in use when it or a subinterface has a zone.
            let used = |name: &str| {
                all.iter().any(|i| {
                    i.zone.is_some()
                        && (i.name == name || i.name.strip_prefix(name).is_some_and(|r| r.starts_with('.')))
                })
            };
            let down: Vec<String> = all
                .iter()
                .filter(|i| i.up == Some(false) && used(&i.name))
                .map(|i| format!("{} is down", i.name))
                .collect();
            let up = all.iter().filter(|i| i.up == Some(true)).count();
            listed(down, Grade::Bad, format!("{} up", plural(up, "interface is", "interfaces are")), |n| {
                plural(n, "interface is down", "interfaces are down")
            })
        },
    },
    Check {
        id: "link-errors",
        area: "network",
        title: "Damaged packets",
        needs: &[Part::Traffic],
        advice: "Replace cable or transceiver, and compare speed and duplex with the other end.",
        runbook: Some("interface-errors"),
        judge: |f, _| {
            let share = |i: &vertex_panos::read::InterfaceCounters| {
                i.errors as f64 / i.packets_received.max(1) as f64
            };
            let hit = f.traffic.as_ref()?.iter().filter(|i| i.errors > 100 && share(i) > 1e-6);
            let list = hit.map(|i| {
                format!("{}: {} damaged packets ({:.4}%)", i.name, grouped(i.errors), 100.0 * share(i))
            });
            listed(list.collect(), Grade::Attention, "No interface reports damaged packets", |n| {
                plural(n, "interface receives damaged packets", "interfaces receive damaged packets")
            })
        },
    },
    Check {
        id: "drops",
        area: "network",
        title: "Dropped packets",
        needs: &[Part::Drops],
        advice: "Each reason has its own remedy, given next to it.",
        runbook: Some("slow-traffic"),
        judge: |f, _| {
            // Refused connections are the firewall doing its job.
            let intended = [
                "flow_policy_deny",
                "session_discard",
                "flow_fwd_l3_bcast_drop",
                "flow_fwd_l3_mcast_drop",
                "flow_ipv6_disabled",
                "flow_host_service_unknown",
            ];
            // These happen everywhere, and more often where more is going on.
            let common = ["flow_fwd_l3_noarp", "flow_fwd_l3_noroute", "flow_fwd_l3_ttl_zero"];
            let limit = |name: &str| {
                let usual = LATE.contains(&name) || common.contains(&name);
                if usual { f.usual_drops().max(25) } else { 25 }
            };
            let all = f.drops.as_ref()?.iter();
            let all = all.filter(|c| c.rate >= limit(&c.name) && !intended.contains(&c.name.as_str()));
            let text = |c: &vertex_panos::read::Counter| {
                let about = counter(&c.name).map_or(c.description.as_str(), |k| k.meaning.as_str());
                format!("{} per second: {} ({about})", grouped(c.rate), c.name)
            };
            let list: Vec<_> = all.collect();
            let worst = list.iter().map(|c| c.rate).max().unwrap_or(0);
            let grade = if worst >= 5000 { Grade::Bad } else { Grade::Attention };
            listed(list.into_iter().map(text).collect(), grade, "Nothing beyond what policy refuses", |n| {
                plural(n, "reason for drops stands out", "reasons for drops stand out")
            })
        },
    },
    Check {
        id: "routing",
        area: "network",
        title: "Routing neighbours",
        needs: &[Part::Bgp, Part::Ospf],
        advice: "Check the path to the neighbour, its address and system number, and the last error it reported.",
        runbook: Some("bgp-down"),
        judge: |f, _| {
            let (bgp, ospf) = (f.bgp.as_deref().unwrap_or(&[]), f.ospf.as_deref().unwrap_or(&[]));
            if f.bgp.is_none() && f.ospf.is_none() {
                return None;
            }
            let mut out: Vec<String> = bgp
                .iter()
                .filter(|p| p.state != "Established")
                .map(|p| format!("BGP peer {} is {}", p.name, p.state))
                .collect();
            // Routers that are neither of the two designated ones stay at 2-way.
            let fine = |s: &str| s.starts_with("full") || s.starts_with("2way") || s.starts_with("two");
            out.extend(
                ospf.iter()
                    .filter(|n| !fine(&n.state.to_lowercase()))
                    .map(|n| format!("OSPF neighbour {} is {}", n.address, n.state)),
            );
            let total = bgp.len() + ospf.len();
            let good = if total == 0 {
                "No routing neighbours".to_owned()
            } else {
                format!("{} up", plural(total, "neighbour is", "neighbours are"))
            };
            listed(out, Grade::Bad, good, |n| plural(n, "neighbour is down", "neighbours are down"))
        },
    },
    Check {
        id: "tunnels",
        area: "network",
        title: "VPN tunnels",
        needs: &[Part::Tunnels],
        advice: "Start with phase 1: addresses, identities, proposals and the shared key have to match on both ends.",
        runbook: Some("tunnel-down"),
        judge: |f, _| {
            let all = f.tunnels.as_ref()?;
            let down: Vec<String> = all
                .iter()
                .filter(|t| t.state != "active")
                .map(|t| format!("{} to {} is {}", t.name, t.peer, t.state))
                .collect();
            let good = if all.is_empty() {
                "No tunnels".to_owned()
            } else {
                format!("{} up", plural(all.len(), "tunnel is", "tunnels are"))
            };
            listed(down, Grade::Bad, good, |n| plural(n, "tunnel is down", "tunnels are down"))
        },
    },
    Check {
        id: "agents",
        area: "users",
        title: "User-ID agents",
        needs: &[Part::Agents],
        advice: "While an agent is away, rules for its users stop matching as mappings run out.",
        runbook: Some("users-unknown"),
        judge: |f, _| {
            let all = f.agents.as_ref()?;
            let lost: Vec<String> = all
                .iter()
                .filter(|a| !a.state.starts_with("conn"))
                .map(|a| format!("{} ({}): {}", a.name, a.host, a.state))
                .collect();
            let grade = if lost.len() == all.len() { Grade::Bad } else { Grade::Attention };
            let good = if all.is_empty() {
                "No agents are configured".to_owned()
            } else {
                format!("{} connected", plural(all.len(), "agent is", "agents are"))
            };
            listed(lost, grade, good, |n| plural(n, "agent is not connected", "agents are not connected"))
        },
    },
    Check {
        id: "restart",
        area: "hardware",
        title: "Time since the last restart",
        needs: &[Part::Info],
        advice: "If nobody planned it, look at the system log and for core files from that time.",
        runbook: None,
        judge: |f, _| {
            let up = f.info.as_ref()?.uptime_seconds;
            let text = if up < 172_800 {
                plural(up as usize / 3600, "hour", "hours")
            } else {
                plural(up as usize / 86_400, "day", "days")
            };
            verdict(if up < 86_400 { Grade::Attention } else { Grade::Good }, format!("Running for {text}"))
        },
    },
];

/// What has to be asked before a check can judge.
pub fn needs(id: &str) -> &'static [Part] {
    match id {
        // How much is dropped says little without how busy the device is.
        "drops" => &[Part::Drops, Part::Sessions],
        _ => CHECKS.iter().find(|c| c.id == id).map_or(&[], |c| c.needs),
    }
}

/// Judges everything the facts allow, the worst first.
pub fn check(facts: &Facts, today: Date) -> Vec<Health> {
    let mut out: Vec<Health> = CHECKS
        .iter()
        .filter(|c| c.needs.iter().any(|p| facts.knows(*p)))
        .map(|c| {
            let v = (c.judge)(facts, today).unwrap_or_else(|| {
                let why = c.needs.iter().find_map(|p| facts.missing.get(p.name()));
                Verdict {
                    grade: Grade::Unknown,
                    summary: why.cloned().unwrap_or_else(|| "The device did not say".into()),
                    details: Vec::new(),
                }
            });
            let act = v.grade >= Grade::Attention;
            Health {
                id: c.id.to_owned(),
                area: c.area.to_owned(),
                title: c.title.to_owned(),
                grade: v.grade,
                summary: v.summary,
                details: v.details,
                advice: if act { c.advice.to_owned() } else { String::new() },
                runbook: c.runbook.filter(|_| act).map(str::to_owned),
            }
        })
        .collect();
    out.sort_by_key(|h| std::cmp::Reverse(h.grade));
    out
}
