//! The lab's configurations must read like real ones, and the analysis must
//! find what was planted in them.

#![allow(clippy::unwrap_used)]

use vertex_engine::audit::{Audit, CheckState};
use vertex_engine::{Context, PolicyView, Standing, Target, assess, compare, compile};
use vertex_estate::{Estate, XrefIndex};
use vertex_lab::{PLANTED, config, world};

fn estate(n: &vertex_lab::tree::Node) -> Estate {
    Estate::from_xml(n.to_xml().as_bytes()).unwrap()
}

fn context() -> Context {
    Context { now: Some("2026/12/22@12:00".into()), ..Context::default() }
}

fn target(e: &Estate, serial: &str) -> Target {
    let d = e.device_by_serial(serial).unwrap();
    Target::Device { device: d.id, vsys: d.bindings[0].0.clone() }
}

#[test]
fn panorama_reads_without_complaints() {
    let e = estate(&config::panorama());
    assert!(e.notes.is_empty(), "{:#?}", e.notes);
    let managed = world::FIREWALLS.iter().filter(|d| d.group.is_some()).count();
    assert_eq!((e.scopes.len(), e.devices.len()), (1 + world::GROUPS.len(), managed));
    let xref = XrefIndex::build(&e);
    let missing: Vec<&str> = xref.unresolved().iter().map(|u| u.name.as_ref()).collect();
    assert_eq!(missing, ["HOST-Proxy-01"]);
}

#[test]
fn firewalls_and_panorama_agree_on_the_policy() {
    let panorama = estate(&config::panorama());
    for d in world::FIREWALLS.iter().filter(|d| d.group.is_some()) {
        let mut own = config::effective(d);
        own.children.push(config::pushed(d, &config::panorama()).unwrap());
        let own = estate(&own);
        assert!(own.notes.is_empty(), "{}: {:#?}", d.name, own.notes);
        let a = PolicyView::new(&panorama, &target(&panorama, d.serial)).unwrap();
        let b = PolicyView::new(&own, &target(&own, "local")).unwrap();
        assert_eq!(a.len(), b.len(), "{}", d.name);
        let names = |v: &PolicyView<'_>| v.rules.iter().map(|r| r.name().to_string()).collect::<Vec<_>>();
        assert_eq!(names(&a), names(&b), "{}", d.name);
        let (space, policies) = compile(&[&a, &b], &context());
        let difference = compare(&policies[0], &policies[1], &space);
        assert!(difference.is_equivalent(), "{}: {difference:#?}", d.name);
    }
}

#[test]
fn the_analysis_finds_what_was_planted() {
    let e = estate(&config::panorama());
    let xref = XrefIndex::build(&e);
    let mut reported: Vec<(String, String)> = Vec::new();
    for d in world::FIREWALLS.iter().filter(|d| d.group.is_some() && d.active) {
        let view = PolicyView::new(&e, &target(&e, d.serial)).unwrap();
        let (space, policies) = compile(&[&view], &context());
        let standings = assess(&policies[0], &space);
        for (i, s) in standings.iter().enumerate() {
            assert!(!matches!(s, Standing::Undecided), "{} {}", d.name, view.rules[i].name());
        }
        let report = Audit::new(&view, &space, &policies[0], &standings, &xref, None).run();
        for check in &report.checks {
            if !matches!(check.state, CheckState::Failed) {
                continue;
            }
            for f in &check.findings {
                reported.push((check.check.id.to_string(), format!("{:?}", f.subject)));
            }
        }
    }
    let found = |check: &str, rule: &str| reported.iter().any(|(c, s)| c == check && s.contains(rule));
    for (check, rule) in [
        ("policy.open", "TMP-Migration"),
        ("policy.inbound-admin", "Vendor-Remote-Desktop"),
        ("hygiene.shadowed", "Warehouse-Scanners-Old"),
        ("hygiene.shadowed", "Deny-Printers-Internet"),
        ("hygiene.redundant", "Reports-Users-Copy"),
        ("hygiene.expired", "Contractors-Summer"),
        ("policy.cleartext", "Mainframe-Terminal"),
        ("inspection.none", "Partner-Files"),
        ("hygiene.no-zone", "Lab-Test-Net"),
        ("hygiene.unresolved", "Old-Proxy"),
    ] {
        assert!(found(check, rule), "{check} did not report {rule}");
        assert!(PLANTED.iter().any(|(r, _)| *r == rule));
    }
}
