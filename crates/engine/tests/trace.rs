#![allow(clippy::unwrap_used)]

mod support {
    pub mod policy;
}

use support::policy::{Rng, policy};
use vertex_engine::*;
use vertex_estate::{Estate, ScopeId, Symbol, SymbolKind};
use vertex_net::IpSet;

fn firewall() -> Estate {
    Estate::from_xml(include_bytes!("../../estate/tests/fixtures/firewall.xml")).unwrap()
}

fn run_with(context: &Context, packet: &str) -> Trace {
    let e = firewall();
    let view = PolicyView::new(&e, &Target::Scope(ScopeId(1))).unwrap();
    trace(&view, context, None, &packet.parse().unwrap())
}

fn run(packet: &str) -> Trace {
    run_with(&Context::default(), packet)
}

fn stages(t: &Trace) -> Vec<(Stage, StepStatus)> {
    t.steps.iter().map(|s| (s.stage, s.status)).collect()
}

#[test]
fn outbound_traffic_is_routed_translated_and_denied_by_default() {
    let t = run("10.1.10.5 -> 8.8.8.8:443");
    assert_eq!(
        stages(&t),
        [
            (Stage::Application, StepStatus::Passed),
            (Stage::Ingress, StepStatus::Passed),
            (Stage::Route, StepStatus::Passed),
            (Stage::Nat, StepStatus::Changed),
            (Stage::Security, StepStatus::Stopped),
        ]
    );
    assert_eq!((t.packet.from.as_deref(), t.packet.to.as_deref()), (Some("trust"), Some("untrust")));
    assert_eq!(t.packet.application.as_deref(), Some("ssl"), "assumed from the port");
    assert_eq!(
        (t.egress.as_deref(), t.gateway.unwrap().to_string()),
        (Some("ethernet1/1"), "203.0.113.1".into())
    );
    assert_eq!(t.sent_source.to_string(), "203.0.113.2", "translated to the egress interface address");
    assert_eq!((t.outcome, &*t.rule.unwrap().name), (Outcome::Blocked, "interzone-default"));
}

#[test]
fn security_policy_sees_the_original_address_and_the_final_zone() {
    // A classic mistake: the rule names the server's private address.
    let t = run("198.51.100.50 -> 203.0.113.3:443 ssl");
    assert_eq!((t.sent_destination.to_string(), t.sent_port), ("10.1.20.11".into(), 8443));
    assert_eq!(t.packet.to.as_deref(), Some("dmz"), "the zone after translation");
    assert_eq!(t.outcome, Outcome::Blocked);
    let miss = &t.near_misses[0];
    assert_eq!((&*miss.rule.name, &*miss.field), ("publish web", "destination"));
    assert_eq!((&*miss.wanted, &*miss.got), ("web-servers", "203.0.113.3"));
    let text = t.caveats.join(" ");
    assert!(
        !text.contains("block-known-bad"),
        "an uncertain block does not matter when it is blocked anyway"
    );
}

#[test]
fn run_time_lists_are_named_until_resolved() {
    let packet = "198.51.100.50 -> 10.1.20.12:443 ssl from=untrust to=dmz";
    let t = run(packet);
    assert_eq!((t.outcome, &*t.rule.as_ref().unwrap().name), (Outcome::Allowed, "publish web"));
    assert!(
        t.caveats.iter().any(|c| c.contains("block-known-bad") && c.contains("blocklist")),
        "{:?}",
        t.caveats
    );

    let blocklist = Symbol {
        kind: SymbolKind::ExternalList,
        name: "blocklist".into(),
        definition: "https://lists.example.com/bad.txt".into(),
    };
    let with = |list: &str| {
        let resolved = [(blocklist.clone(), IpSet::parse(list).unwrap())].into_iter().collect();
        run_with(&Context { resolved, ..Context::default() }, packet)
    };
    let listed = with("198.51.100.0/24");
    assert_eq!((listed.outcome, &*listed.rule.unwrap().name), (Outcome::Blocked, "block-known-bad"));
    let clear = with("192.0.2.0/24");
    assert!(clear.outcome == Outcome::Allowed && clear.caveats.is_empty(), "{:?}", clear.caveats);
}

#[test]
fn an_expired_schedule_explains_a_block() {
    let packet = "10.1.10.7 -> 10.1.20.11:443 ssl";
    let t = run(packet);
    assert!(
        t.caveats.iter().any(|c| c.contains("‘temporary’") && c.contains("change-window")),
        "{:?}",
        t.caveats
    );
    let late = Context { now: Some("2026/01/01@00:00".into()), ..Context::default() };
    let t = run_with(&late, packet);
    assert!(t.caveats.is_empty() && t.outcome == Outcome::Blocked);
    assert_eq!((&*t.near_misses[0].rule.name, &*t.near_misses[0].field), ("temporary", "schedule"));
}

#[test]
fn policy_based_forwarding_changes_the_zone() {
    let t = run("10.1.30.9 -> 1.1.1.1:53/udp dns");
    assert_eq!((t.egress.as_deref(), t.packet.to.as_deref()), (Some("tunnel.1"), Some("vpn")));
    assert_eq!(t.steps.iter().find(|s| s.stage == Stage::Nat).unwrap().status, StepStatus::Skipped);
    assert!(t.caveats.iter().any(|c| c.contains("monitored")));
}

#[test]
fn discarded_traffic_never_reaches_policy() {
    // The router also speaks BGP, but this route is specific and says drop.
    let t = run("10.1.10.5 -> 10.200.0.1:22 from=trust");
    assert_eq!(t.steps.last().unwrap().stage, Stage::Route);
    assert!(t.rule.is_none() && t.outcome != Outcome::Allowed);
}

#[test]
fn trace_and_bulk_lookup_agree() {
    let xml = policy(400);
    let e = Estate::from_xml(xml.as_bytes()).unwrap();
    let view = PolicyView::new(&e, &Target::Scope(ScopeId(1))).unwrap();
    let (space, compiled) = compile(&[&view], &Context::default());
    let classifier = Classifier::new(&compiled[0], &space);
    let zones: Vec<String> = space.zones().iter().map(|z| z.to_string()).collect();
    let mut r = Rng(42);
    let mut rules = std::collections::BTreeSet::new();
    for n in 0..4000 {
        // A session one rule describes, sometimes with one part changed.
        let cubes = &compiled[0].rules[n % compiled[0].rules.len()].cubes;
        let Some(cube) = cubes.get(r.below(cubes.len().max(1))) else { continue };
        let pick = |r: &mut Rng, set: &ZoneSet| {
            let all: Vec<usize> = set.iter().collect();
            zones[all[r.below(all.len())]].clone()
        };
        let address = |r: &mut Rng, set: &IpSet| {
            let ranges: Vec<(u32, u32)> = set.v4.iter().collect();
            let (lo, hi) = ranges[r.below(ranges.len())];
            std::net::IpAddr::from((lo + r.below((hi - lo) as usize + 1) as u32).to_be_bytes())
        };
        let app = match cube.apps.listed() {
            Some(l) => match space.key(l[r.below(l.len())]) {
                Some(Key::App(n)) => n.to_string(),
                _ => "ssl".into(),
            },
            None => ["ssl", "dns", "ssh", "not-in-any-table"][r.below(4)].into(),
        };
        let any_port = [443, 53, 22, 3306, 0, 9999][r.below(6)];
        let port =
            cube.ports.default.iter().next().map(|(lo, _)| lo).filter(|_| !cube.ports.default.is_full());
        let mut packet = Packet {
            source: address(&mut r, &cube.src.values),
            destination: address(&mut r, &cube.dst.values),
            protocol: port.map_or(6, |p| p.proto()),
            port: port.map_or(any_port, |p| p.port()),
            application: Some(app),
            user: None,
            category: None,
            from: Some(pick(&mut r, &cube.from)),
            to: Some(pick(&mut r, &cube.to)),
        };
        match r.below(8) {
            0 => packet.port = any_port,
            1 => packet.from = Some(zones[r.below(zones.len())].clone()),
            2 => packet.application = Some("ldap".into()),
            3 => packet.protocol = 17,
            _ => {}
        }
        let flow = Flow {
            from: packet.from.as_deref().unwrap(),
            to: packet.to.as_deref().unwrap(),
            source: packet.source,
            destination: packet.destination,
            protocol: packet.protocol,
            port: packet.port,
            application: packet.application.as_deref(),
            user: None,
            category: None,
        };
        let session = Classifier::session(&space, &flow, &e.catalog).unwrap();
        let fast = classifier.find(&session).rule.map(|i| view.rules[i].name().to_string());
        let slow = trace(&view, &Context::default(), None, &packet).rule.map(|l| l.name);
        assert_eq!(fast, slow, "{packet}");
        rules.extend(fast);
    }
    assert!(rules.len() > 200, "only {} rules were exercised", rules.len());
}
