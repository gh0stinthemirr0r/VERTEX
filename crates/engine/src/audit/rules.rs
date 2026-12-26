//! Checks on rules and objects.

use super::{Audit, Finding, ObjectLink, Outcome, Row, Severity, Subject, Usage};
use crate::analysis::Standing;
use crate::compile::{EffectChange, Inactive};
use crate::reach::Crowd;
use crate::sets::AtomSet;
use crate::space::{AddrSet, Cube, Key};
use rustc_hash::{FxHashMap, FxHashSet};
use vertex_estate::catalog::is_predefined_ip_list;
use vertex_estate::{
    AddressValue, EstateKind, ExternalListKind, Name, ObjectKind, ProfileKind, Referrer, Section, set_path,
};
use vertex_net::{IpSet, ProtoPort, plural};
use vertex_xml::NodeRef;

fn checked(examined: usize, findings: Vec<Finding>) -> Outcome {
    Outcome::Checked { examined, findings, unknown: Vec::new(), note: None }
}

/// Applies one test to every live rule that allows traffic.
fn on_allowing(a: &Audit<'_>, test: impl Fn(&Row<'_>) -> Option<Finding>) -> Outcome {
    let rows = a.allowing();
    checked(rows.len(), rows.iter().filter_map(test).collect())
}

fn crowd(who: &AddrSet) -> Crowd {
    Crowd::of(who, &IpSet::any())
}

fn is_open(c: &Cube) -> bool {
    c.apps.is_any() && c.ports.is_any() && crowd(&c.src).is_open() && crowd(&c.dst).is_open()
}

pub(super) fn open(a: &Audit<'_>, severity: Severity) -> Outcome {
    on_allowing(a, |r| {
        let c = r.compiled.cubes.iter().find(|c| is_open(c))?;
        let outside = a.comes_in(c);
        let detail = format!(
            "Allows any application on any port from {} to {}, between {} addresses.",
            a.zone_names(&c.from),
            a.zone_names(&c.to),
            if crowd(&c.src).min(crowd(&c.dst)) == Crowd::All { "any" } else { "almost any" }
        );
        Some(a.on_rule(r.i, if outside { severity } else { Severity::High }, detail))
    })
}

pub(super) fn any_port(a: &Audit<'_>, severity: Severity) -> Outcome {
    on_allowing(a, |r| {
        let named = r.compiled.cubes.iter().any(|c| c.ports.is_any() && !c.apps.is_any());
        let detail = format!("{} may use any port.", a.joined(&r.rule.on.applications));
        named.then(|| {
            let f = a.on_rule(r.i, severity, detail);
            match a.path(r) {
                Some(p) => f
                    .with(format!("delete {p} service any"))
                    .with(format!("set {p} service application-default")),
                None => f,
            }
        })
    })
}

pub(super) fn port_based(a: &Audit<'_>, severity: Severity) -> Outcome {
    on_allowing(a, |r| {
        let c = r.compiled.cubes.iter().find(|c| c.apps.is_any() && !is_open(c))?;
        let on = if c.ports.is_any() {
            "any port".to_owned()
        } else if c.ports.is_relative() {
            "its default ports".to_owned()
        } else {
            c.ports.concrete().describe(a.most(4)).join(", ")
        };
        Some(a.on_rule(r.i, severity, format!("Allows any application on {on}.")))
    })
}

pub(super) fn inbound_wide(a: &Audit<'_>, severity: Severity) -> Outcome {
    if a.external.is_empty() {
        return Outcome::Skipped("No outside zone could be identified.");
    }
    on_allowing(a, |r| {
        let c = r.compiled.cubes.iter().find(|c| {
            a.comes_in(c) && crowd(&c.dst).is_open() && !c.to.is_subset(&a.external) && !is_open(c)
        })?;
        let inside = a.zone_names(&c.to.subtract(&a.external));
        let every = if crowd(&c.dst) == Crowd::All { "Every" } else { "Almost every" };
        let detail = format!("{every} address in {inside} can be reached from outside.");
        Some(a.on_rule(r.i, severity, detail))
    })
}

/// Services attackers look for, by application and port.
const ADMIN: &[(&str, u16, &str)] = &[
    ("ms-rdp", 3389, "remote desktop"),
    ("telnet", 23, "Telnet"),
    ("ssh", 22, "SSH"),
    ("ms-ds-smb", 445, "file sharing"),
    ("vnc", 5900, "VNC"),
    ("ms-wmi", 135, "WMI"),
    ("ms-winrm", 5985, "WinRM"),
    ("mssql-db", 1433, "SQL Server"),
    ("mysql", 3306, "MySQL"),
    ("postgres", 5432, "PostgreSQL"),
    ("oracle", 1521, "Oracle"),
    ("mongodb", 27017, "MongoDB"),
    ("redis", 6379, "Redis"),
    ("elasticsearch", 9200, "Elasticsearch"),
    ("ldap", 389, "LDAP"),
];

pub(super) fn inbound_admin(a: &Audit<'_>, severity: Severity) -> Outcome {
    if a.external.is_empty() {
        return Outcome::Skipped("No outside zone could be identified.");
    }
    on_allowing(a, |r| {
        let mut open: Vec<&str> = Vec::new();
        let mut from = Crowd::Some;
        for c in
            r.compiled.cubes.iter().filter(|c| a.comes_in(c) && !c.to.is_subset(&a.external) && !is_open(c))
        {
            for (app, port, label) in ADMIN {
                let named = match a.space.lookup(&Key::App((*app).into())) {
                    Some(atom) => c.apps.contains(atom),
                    None => c.apps.is_any(),
                };
                // The usual port counts as the default one for these applications.
                if named && c.ports.default.contains(ProtoPort::new(6, *port)) && !open.contains(label) {
                    open.push(label);
                    from = from.max(a.lets_in(c));
                }
            }
        }
        if open.is_empty() {
            return None;
        }
        let (who, severity) = match from {
            Crowd::All => ("Anyone outside", severity),
            Crowd::Most => ("Almost anyone outside", severity),
            Crowd::Some => ("Listed outside addresses", Severity::Medium),
        };
        Some(a.on_rule(r.i, severity, format!("{who} can reach {}.", open.join(", "))))
    })
}

/// Applications a rule names, one by one or through groups.
fn listed_apps<'a>(a: &'a Audit<'_>, r: &Row<'_>) -> Vec<&'a Name> {
    let mut out: Vec<&Name> = Vec::new();
    for atom in r.compiled.cubes.iter().filter_map(|c| c.apps.listed()).flatten() {
        if let Some(Key::App(name)) = a.space.key(*atom)
            && !out.contains(&name)
        {
            out.push(name);
        }
    }
    out
}

fn naming(a: &Audit<'_>, severity: Severity, what: &str, bad: impl Fn(&str) -> bool) -> Outcome {
    on_allowing(a, |r| {
        let found: Vec<Name> = listed_apps(a, r).into_iter().filter(|n| bad(n)).cloned().collect();
        (!found.is_empty()).then(|| a.on_rule(r.i, severity, format!("{what}: {}.", a.joined(&found))))
    })
}

pub(super) fn cleartext(a: &Audit<'_>, severity: Severity) -> Outcome {
    let catalog = &a.view.estate.catalog;
    naming(a, severity, "Allows unencrypted protocols", |n| {
        catalog.get(n).is_some_and(|i| i.traits.cleartext)
    })
}

pub(super) fn high_risk(a: &Audit<'_>, severity: Severity) -> Outcome {
    let catalog = &a.view.estate.catalog;
    naming(a, severity, "Allows high-risk applications", |n| catalog.get(n).is_some_and(|i| i.risk >= 5))
}

pub(super) fn threat_lists(a: &Audit<'_>, severity: Severity) -> Outcome {
    if a.external.is_empty() {
        return Outcome::Skipped("No outside zone could be identified.");
    }
    let lineage = a.view.estate.lineage(a.view.scope);
    let is_list = |n: &Name| {
        is_predefined_ip_list(n)
            || lineage.iter().any(|s| {
                let lists = &a.view.estate.scope(*s).objects.external_lists;
                lists
                    .get(n)
                    .is_some_and(|l| matches!(l.kind, ExternalListKind::Ip | ExternalListKind::Predefined))
            })
    };
    let (mut inbound, mut outbound) = (false, false);
    for r in a.live().filter(|r| !r.rule.action.is_allow()) {
        inbound |= r.rule.on.source.iter().any(is_list);
        outbound |= r.rule.on.destination.iter().any(is_list);
    }
    let missing = match (inbound, outbound) {
        (true, true) => return checked(2, Vec::new()),
        (false, false) => "No rule blocks listed malicious addresses.",
        (false, true) => "Listed malicious addresses are only blocked as destinations.",
        (true, false) => "Listed malicious addresses are only blocked as sources.",
    };
    let finding = Finding::new(Subject::Policy, severity, missing);
    checked(2, vec![finding])
}

// -------------------------------------------------------------- inspection ---

fn has(r: &Row<'_>, kind: ProfileKind) -> bool {
    r.compiled.effect.inspection.iter().any(|(k, _)| *k == kind)
}

fn crosses_outside(a: &Audit<'_>, r: &Row<'_>) -> bool {
    r.compiled.cubes.iter().any(|c| a.comes_in(c) || a.goes_out(c))
}

pub(super) fn not_inspected(a: &Audit<'_>, severity: Severity) -> Outcome {
    on_allowing(a, |r| {
        r.compiled.effect.inspection.is_empty().then(|| {
            let outside = a.external.is_empty() || crosses_outside(a, r);
            let (severity, where_) =
                if outside { (severity, "to or from outside ") } else { (Severity::Medium, "") };
            a.on_rule(r.i, severity, format!("Traffic {where_}passes without any security profile."))
        })
    })
}

pub(super) fn partly_inspected(a: &Audit<'_>, severity: Severity) -> Outcome {
    let rows: Vec<Row<'_>> =
        a.allowing().into_iter().filter(|r| !r.compiled.effect.inspection.is_empty()).collect();
    let findings = rows.iter().filter_map(|r| {
        let missing: Vec<&str> = [ProfileKind::Virus, ProfileKind::Spyware, ProfileKind::Vulnerability]
            .into_iter()
            .filter(|k| !has(r, *k))
            .map(ProfileKind::label)
            .collect();
        (!missing.is_empty()).then(|| a.on_rule(r.i, severity, format!("Missing: {}.", missing.join(", "))))
    });
    checked(rows.len(), findings.collect())
}

/// Whether a rule lets people browse.
fn is_web(a: &Audit<'_>, apps: &AtomSet) -> bool {
    apps.is_any()
        || ["web-browsing", "ssl"].iter().any(|n| {
            a.space.lookup(&Key::App((*n).into())).map_or(apps.exceptions().is_some(), |x| apps.contains(x))
        })
}

pub(super) fn no_url_filtering(a: &Audit<'_>, severity: Severity) -> Outcome {
    if a.external.is_empty() {
        return Outcome::Skipped("No outside zone could be identified.");
    }
    // How much of the web a rule opens.
    let web = |r: &Row<'_>| {
        let out = |c: &&Cube| c.to.overlaps(&a.external) && !c.from.is_subset(&a.external);
        let cubes = r.compiled.cubes.iter().filter(out).filter(|c| is_web(a, &c.apps));
        cubes.map(|c| crowd(&c.dst)).max().unwrap_or(Crowd::Some)
    };
    let rows: Vec<Row<'_>> = a.allowing().into_iter().filter(|r| web(r).is_open()).collect();
    let bad = rows.iter().filter(|r| !has(r, ProfileKind::UrlFiltering));
    let findings = bad.map(|r| {
        let to = if web(r) == Crowd::All { "any" } else { "almost any" };
        a.on_rule(r.i, severity, format!("Web access to {to} address without URL filtering."))
    });
    checked(rows.len(), findings.collect())
}

pub(super) fn no_wildfire(a: &Audit<'_>, severity: Severity) -> Outcome {
    let rows: Vec<Row<'_>> =
        a.allowing().into_iter().filter(|r| !r.compiled.effect.inspection.is_empty()).collect();
    let bad = rows.iter().filter(|r| !has(r, ProfileKind::Wildfire));
    let detail = "Files are not sent for analysis.";
    checked(rows.len(), bad.map(|r| a.on_rule(r.i, severity, detail.to_owned())).collect())
}

/// What a threat profile does with the most serious signatures.
fn lets_through(profile: NodeRef<'_>, level: &str) -> Option<String> {
    for rule in profile.child("rules").into_iter().flat_map(|r| r.entries()) {
        let covers = |path: &str| {
            let mut all = rule.members_at(path).peekable();
            all.peek().is_none() || all.any(|m| m == "any" || m == level)
        };
        let broad = |path: &str| rule.text_at(path).is_none_or(|t| t == "any");
        if !covers("severity") || !broad("threat-name") || !broad("category") || !covers("cve") {
            continue;
        }
        let action = rule.child("action").and_then(|n| n.children().next()).map(|n| n.tag());
        return match action {
            Some("alert") => Some(format!("only alerts on {level} threats")),
            Some("allow") => Some(format!("allows {level} threats")),
            _ => None,
        };
    }
    Some(format!("has no rule for {level} threats"))
}

pub(super) fn weak_profiles(a: &Audit<'_>, severity: Severity) -> Outcome {
    let mut used: FxHashMap<(ProfileKind, Name), usize> = FxHashMap::default();
    for r in a.allowing() {
        for (kind, name) in r.compiled.effect.inspection.iter() {
            *used.entry((*kind, name.clone())).or_default() += 1;
        }
    }
    let lineage = a.view.estate.lookup_order(a.view.scope);
    let (mut findings, mut examined) = (Vec::new(), 0);
    for ((kind, name), rules) in used {
        let found = lineage.iter().find_map(|s| {
            let profiles = &a.view.estate.scope(*s).objects.profiles;
            profiles.iter().find(|p| p.kind == kind && p.name == name).map(|p| (*s, p.node))
        });
        // Built-in profiles are not part of the configuration.
        let Some((scope, node)) = found.and_then(|(s, n)| Some((s, a.view.estate.node(n)?))) else {
            continue;
        };
        let mut problems: Vec<String> = Vec::new();
        match kind {
            ProfileKind::Virus => {
                let weak: Vec<&str> = node
                    .child("decoder")
                    .into_iter()
                    .flat_map(|d| d.entries())
                    // Mail retrieval cannot be reset without losing the message.
                    .filter(|d| !matches!(d.name(), Some("imap" | "pop3")))
                    .filter(|d| matches!(d.text_at("action"), Some("alert" | "allow")))
                    .filter_map(|d| d.name())
                    .collect();
                if !weak.is_empty() {
                    problems.push(format!("lets infected files through over {}", weak.join(", ")));
                }
            }
            ProfileKind::Spyware | ProfileKind::Vulnerability => {
                problems.extend(["critical", "high"].iter().filter_map(|l| lets_through(node, l)));
                let dns = node.child("botnet-domains");
                let sinks = dns.is_some_and(|d| {
                    d.descend()
                        .any(|n| n.tag() == "sinkhole" && n.parent().is_some_and(|p| p.tag() == "action"))
                });
                if kind == ProfileKind::Spyware && !sinks {
                    problems.push("does not sinkhole malicious domains".to_owned());
                }
            }
            _ => continue,
        }
        examined += 1;
        if !problems.is_empty() {
            let object = ObjectLink {
                kind: ObjectKind::Profile(kind).slug().to_owned(),
                scope,
                name: name.to_string(),
            };
            let users = plural(rules, "rule", "rules");
            let detail = format!("{} ‘{name}’, used by {users}, {}.", kind.label(), problems.join(" and "));
            let pushed = !a.is_own(node.id());
            findings.push(Finding { pushed, ..Finding::new(Subject::Object { object }, severity, detail) });
        }
    }
    findings.sort_by(|a, b| a.detail.cmp(&b.detail));
    match examined {
        0 => Outcome::Skipped("Only built-in profiles are in use."),
        n => checked(n, findings),
    }
}

pub(super) fn no_decryption(a: &Audit<'_>, severity: Severity) -> Outcome {
    if a.external.is_empty() {
        return Outcome::Skipped("No outside zone could be identified.");
    }
    let outside = |names: &[Name]| {
        names.iter().any(|n| &**n == "any" || a.space.zone(n).is_some_and(|z| a.external.contains(z)))
    };
    let rules = a.view.decryption();
    let covered = rules.iter().any(|(_, r)| r.decrypt && !r.meta.disabled && outside(&r.on.to));
    if covered {
        return checked(1, Vec::new());
    }
    let detail = "No decryption rule covers traffic to the outside.";
    checked(1, vec![Finding::new(Subject::Policy, severity, detail)])
}

// ----------------------------------------------------------------- logging ---

pub(super) fn not_logged(a: &Audit<'_>, severity: Severity) -> Outcome {
    let rows: Vec<Row<'_>> = a.live().filter(|r| !r.is_default).collect();
    let bad = rows.iter().filter(|r| !r.rule.log_end).map(|r| {
        let only_start = r.rule.log_start;
        let detail = if only_start { "Logs at session start only." } else { "Leaves no log." };
        let f = a.on_rule(r.i, if only_start { Severity::Low } else { severity }, detail.to_owned());
        match a.path(r) {
            Some(p) => f.with(format!("set {p} log-end yes")),
            None => f,
        }
    });
    checked(rows.len(), bad.collect())
}

pub(super) fn default_not_logged(a: &Audit<'_>, severity: Severity) -> Outcome {
    let rows: Vec<Row<'_>> = a.rows().filter(|r| r.is_default).collect();
    let bad = rows.iter().filter(|r| !r.rule.log_end && !r.rule.log_start).map(|r| {
        let name = &r.rule.meta.name;
        let f = a.on_rule(r.i, severity, format!("‘{name}’ leaves no log."));
        // The implicit rules have no place in the configuration until overridden.
        match a.path(r) {
            Some(p) => f.with(format!("set {p} log-end yes")),
            None => f,
        }
    });
    checked(rows.len(), bad.collect())
}

pub(super) fn not_forwarded(a: &Audit<'_>, severity: Severity) -> Outcome {
    let logs = |r: &Row<'_>| !r.is_default && (r.rule.log_end || r.rule.log_start);
    let rows: Vec<Row<'_>> = a.live().filter(logs).collect();
    let bad = rows.iter().filter(|r| r.rule.log_forwarding.is_none());
    let detail = "Its logs stay on the firewall.";
    checked(rows.len(), bad.map(|r| a.on_rule(r.i, severity, detail.to_owned())).collect())
}

pub(super) fn logs_start(a: &Audit<'_>, severity: Severity) -> Outcome {
    let rows: Vec<Row<'_>> = a.live().filter(|r| !r.is_default).collect();
    let bad = rows.iter().filter(|r| r.rule.log_start && r.rule.log_end).map(|r| {
        let f = a.on_rule(r.i, severity, "Writes two records for each session.".to_owned());
        match a.path(r) {
            Some(p) => f.with(format!("set {p} log-start no")),
            None => f,
        }
    });
    checked(rows.len(), bad.collect())
}

// ----------------------------------------------------------------- hygiene ---

pub(super) fn shadowed(a: &Audit<'_>, severity: Severity) -> Outcome {
    let rows: Vec<Row<'_>> = a.rows().filter(|r| !r.is_default && r.compiled.inactive.is_none()).collect();
    let bad = rows.iter().filter_map(|r| {
        let Standing::Shadowed { by, differs } = &a.standings[r.i] else { return None };
        let names = a.names(by);
        let (severity, detail) = match differs {
            Some(EffectChange::Opened) => {
                // Removing it changes nothing, but someone meant to allow this.
                (Severity::High, format!("Meant to allow traffic that {names} already blocks."))
            }
            Some(EffectChange::Closed) => {
                (Severity::High, format!("Meant to block traffic that {names} already allows."))
            }
            Some(EffectChange::Inspection) => {
                (severity, format!("{names} takes its traffic with different security profiles."))
            }
            Some(_) => {
                (Severity::Low, format!("{names} takes its traffic, with different logging or reply."))
            }
            None => (Severity::Low, format!("{names} already does the same for all its traffic.")),
        };
        Some(a.on_rule(r.i, severity, detail))
    });
    checked(rows.len(), bad.collect())
}

pub(super) fn redundant(a: &Audit<'_>, severity: Severity) -> Outcome {
    let rows: Vec<Row<'_>> = a.rows().filter(|r| !r.is_default && r.compiled.inactive.is_none()).collect();
    let bad = rows.iter().filter_map(|r| {
        let Standing::Redundant { by } = &a.standings[r.i] else { return None };
        Some(a.on_rule(r.i, severity, format!("Without it, {} would do the same.", a.names(by))))
    });
    checked(rows.len(), bad.collect())
}

/// Days without any match before a rule counts as unused. What happens once a
/// month has had its chance by then.
const TRIED: u32 = 30;
/// Days since the last match before a rule counts as left over.
const LEFT: u32 = 90;

pub(super) fn unused(a: &Audit<'_>, severity: Severity) -> Outcome {
    let Some(counts) = a.counts else {
        return Outcome::Skipped("Matches were not counted. Only a connected firewall knows them.");
    };
    // What one firewall uses is in use. Anything else takes all that have the rule.
    let used = |u: &Usage| u.hits > 0 && u.idle.is_some_and(|d| d < LEFT);
    let told = |r: &Row<'_>| counts.rules[r.i].filter(|u| u.sure || used(u));
    // One that blocks does no harm while it waits. Those from Panorama are judged
    // there, with everybody who has them.
    let open = |r: &Row<'_>| !r.is_default && !r.rule.meta.disabled && r.rule.action.is_allow();
    let (mut examined, mut left, mut findings) = (0, 0, Vec::new());
    for r in a.rows().filter(|r| open(r) && a.is_own(r.rule.meta.node)) {
        let Some(u) = told(&r) else {
            left += 1;
            continue;
        };
        examined += 1;
        let mut detail = match (u.hits, u.idle) {
            (0, None) => "Has matched no session since the counter was last reset.".to_owned(),
            (0, Some(d)) if d >= TRIED => format!("Has matched no session for {d} days."),
            (1.., Some(d)) if d >= LEFT => format!("Last matched a session {d} days ago."),
            _ => continue,
        };
        if counts.half {
            detail.push_str(" The partner of this firewall has counters of its own.");
        }
        findings.push(a.on_rule(r.i, severity, detail));
    }
    let rules = plural(left, "rule", "rules");
    let note = match (left, counts.missing) {
        (0, _) => None,
        (_, []) if examined == 0 => return Outcome::Skipped("No firewall has these rules yet."),
        (_, []) => {
            let them = if left == 1 { "it" } else { "them" };
            Some(format!("{rules} cannot be judged, because no firewall has {them} yet."))
        }
        _ if examined == 0 => {
            return Outcome::Skipped(
                "A rule without matches may be in use on a firewall that was not counted.",
            );
        }
        (_, missing) => {
            let names = a.listed(missing.iter().cloned());
            Some(format!("{rules} cannot be judged. Not counted: {names}."))
        }
    };
    Outcome::Checked { examined, findings, unknown: Vec::new(), note }
}

fn inactive(a: &Audit<'_>, severity: Severity, test: impl Fn(&Inactive) -> Option<String>) -> Outcome {
    let rows: Vec<Row<'_>> = a.rows().filter(|r| !r.is_default).collect();
    let bad = rows.iter().filter_map(|r| {
        let detail = test(r.compiled.inactive.as_ref()?)?;
        let f = a.on_rule(r.i, severity, detail);
        Some(match a.path(r) {
            Some(p) => f.with(format!("delete {p}")),
            None => f,
        })
    });
    checked(rows.len(), bad.collect())
}

pub(super) fn expired(a: &Audit<'_>, severity: Severity) -> Outcome {
    inactive(a, severity, |i| match i {
        Inactive::Expired(end) => Some(format!("Its schedule ended {}.", end.replace('@', " at "))),
        _ => None,
    })
}

pub(super) fn disabled(a: &Audit<'_>, severity: Severity) -> Outcome {
    inactive(a, severity, |i| (*i == Inactive::Disabled).then(|| "Disabled.".to_owned()))
}

pub(super) fn missing_zones(a: &Audit<'_>, severity: Severity) -> Outcome {
    // A rule from Panorama may be written for several firewalls.
    let own = |r: &Row<'_>| !r.is_default && !r.rule.meta.disabled && a.is_own(r.rule.meta.node);
    let rows: Vec<Row<'_>> = a.rows().filter(own).collect();
    if a.view.estate.kind == EstateKind::Panorama || a.space.has_open_zones() {
        return missing_below(a, severity, &rows);
    }
    let bad = rows.iter().filter(|r| !r.compiled.missing_zones.is_empty()).map(|r| {
        let zones = a.joined(&r.compiled.missing_zones);
        let dead = matches!(r.compiled.inactive, Some(Inactive::NoZone(_)));
        let (severity, tail) = if dead { (severity, ", so it never matches") } else { (Severity::Low, "") };
        a.on_rule(r.i, severity, format!("This firewall has no zone {zones}{tail}."))
    });
    checked(rows.len(), bad.collect())
}

/// The same in Panorama. A rule may be meant for another firewall or group, so
/// it is held against all firewalls below the place it is in.
fn missing_below(a: &Audit<'_>, severity: Severity, rows: &[Row<'_>]) -> Outcome {
    let mut below = FxHashMap::default();
    let (mut looked, mut bad) = (0, Vec::new());
    for r in rows {
        let Some(at) = a.view.rules[r.i].at else { continue };
        let zones = below.entry(at.scope).or_insert_with(|| a.view.zones_below(at.scope));
        let Some(zones) = zones else { continue };
        looked += 1;
        let missing = |l: &[Name]| -> Vec<Name> {
            let named = l.iter().filter(|z| !matches!(&***z, "any" | "multicast"));
            named.filter(|z| !zones.contains(z)).cloned().collect()
        };
        let (from, to) = (missing(&r.rule.on.from), missing(&r.rule.on.to));
        let mut all: Vec<Name> = from.iter().chain(&to).cloned().collect();
        all.sort();
        all.dedup();
        if all.is_empty() {
            continue;
        }
        let dead = from.len() == r.rule.on.from.len() || to.len() == r.rule.on.to.len();
        let (severity, tail) = if dead { (severity, ", so it never matches") } else { (Severity::Low, "") };
        let place = &a.view.estate.scope(at.scope).name;
        let text = format!("As far as is known, no firewall in {place} has a zone {}{tail}.", a.joined(&all));
        bad.push(a.on_rule(r.i, severity, text));
    }
    if looked == 0 {
        return Outcome::Skipped("Not every firewall of this group is known with its zones.");
    }
    checked(looked, bad)
}

pub(super) fn unresolved(a: &Audit<'_>, severity: Severity) -> Outcome {
    let estate = a.view.estate;
    let lineage = estate.lineage(a.view.scope);
    let mut findings = Vec::new();
    for u in a.xref.unresolved() {
        let (subject, scope, own) = match &u.by {
            Referrer::Rule { policy, rule } => {
                let name = a.view.rules.iter().find(|r| r.at == Some(*rule)).map(|r| r.name().to_string());
                let rule_link =
                    crate::trace::RuleLink { policy: *policy, at: *rule, name: name.unwrap_or_default() };
                // A firewall has nothing before or after its own rules but these.
                let sent = matches!(rule.section, Section::Pre | Section::Post);
                let own = estate.kind == EstateKind::Panorama || !sent;
                (Subject::Rule { rule: rule_link }, Some(rule.scope), own)
            }
            Referrer::Object(key) => {
                let own = estate.object_node(key).is_none_or(|n| a.is_own(n));
                (Subject::Object { object: key.into() }, Some(key.scope), own)
            }
            Referrer::Config(id) => {
                let node = estate.node(*id);
                let path = node.map(|n| n.path()).unwrap_or_default();
                let line = node.map(|n| n.line());
                (Subject::Setting { path, line, firewall: None }, None, a.is_own(*id))
            }
        };
        if scope.is_none_or(|s| lineage.contains(&s)) {
            let detail = format!("{} refers to ‘{}’, which is not defined.", capitalized(u.field), u.name);
            findings.push(Finding { pushed: !own, ..Finding::new(subject, severity, detail) });
        }
    }
    checked(a.view.rules.len(), findings)
}

fn capitalized(field: &str) -> String {
    let mut c = field.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
}

pub(super) fn unused_objects(a: &Audit<'_>, severity: Severity) -> Outcome {
    let estate = a.view.estate;
    let (mut examined, mut findings) = (0, Vec::new());
    for scope in estate.lineage(a.view.scope) {
        for o in estate.objects(scope) {
            // Tags mark things for people as much as for policy.
            if o.key.kind == ObjectKind::Tag || !a.is_own(o.node) {
                continue;
            }
            examined += 1;
            if a.xref.is_live(&o.key) {
                continue;
            }
            let label = o.key.kind.label();
            let detail = if o.value.is_empty() { label.to_owned() } else { format!("{label}: {}", o.value) };
            let f = Finding::new(Subject::Object { object: (&o.key).into() }, severity, detail);
            findings.push(match estate.node(o.node) {
                Some(node) => f.with(format!("delete {}", set_path(node).join(" "))),
                None => f,
            });
        }
    }
    checked(examined, findings)
}

pub(super) fn duplicates(a: &Audit<'_>, severity: Severity) -> Outcome {
    let estate = a.view.estate;
    let mut same: FxHashMap<(ObjectKind, Vec<String>), Vec<(ObjectLink, bool)>> = FxHashMap::default();
    let mut examined = 0;
    // An override shares its name with what it overrides, on purpose.
    let mut names: FxHashSet<(ObjectKind, Name)> = FxHashSet::default();
    for scope in estate.lineage(a.view.scope) {
        let o = &estate.scope(scope).objects;
        let addresses = o.addresses.iter().filter(|x| x.value != AddressValue::Invalid).map(|x| {
            let value = match &x.value {
                AddressValue::Ip(ips) => ips.describe(usize::MAX),
                _ => vec![x.text.to_string()],
            };
            (ObjectKind::Address, &x.name, value, x.node)
        });
        let services = o.services.iter().map(|x| {
            let mut value = x.ports.describe(usize::MAX);
            value.extend(x.source_ports.as_ref().map(|p| format!("source port {p}")));
            (ObjectKind::Service, &x.name, value, x.node)
        });
        for (kind, name, value, node) in addresses.chain(services) {
            let own = a.is_own(node);
            examined += usize::from(own);
            if names.insert((kind, name.clone())) {
                let link = ObjectLink { kind: kind.slug().to_owned(), scope, name: name.to_string() };
                same.entry((kind, value)).or_default().push((link, own));
            }
        }
    }
    let mut findings: Vec<Finding> = same
        .into_iter()
        .filter(|(_, links)| links.len() > 1)
        .filter_map(|((_, value), links)| {
            // The one that can go is one that is written here.
            let (object, _) = links.iter().find(|(_, own)| *own)?.clone();
            let names: Vec<Name> = links.iter().map(|(l, _)| l.name.as_str().into()).collect();
            let detail = format!("{} all mean {}.", a.joined(&names), a.listed(value.into_iter()));
            Some(Finding::new(Subject::Object { object }, severity, detail))
        })
        .collect();
    findings.sort_by(|a, b| a.detail.cmp(&b.detail));
    checked(examined, findings)
}

pub(super) fn undocumented(a: &Audit<'_>, severity: Severity) -> Outcome {
    let rows: Vec<Row<'_>> = a.rows().filter(|r| !r.is_default && !r.rule.meta.disabled).collect();
    let bare = |r: &&Row<'_>| {
        let m = &r.rule.meta;
        m.description.as_ref().is_none_or(|d| d.trim().is_empty())
            && m.tags.is_empty()
            && m.group_tag.is_none()
    };
    let detail = "Nothing says why this rule exists.";
    let bad = rows.iter().filter(bare).map(|r| a.on_rule(r.i, severity, detail.to_owned()));
    checked(rows.len(), bad.collect())
}
