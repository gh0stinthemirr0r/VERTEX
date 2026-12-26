//! Diagnostics against the simulated estate, over the real protocol.
#![allow(clippy::unwrap_used, clippy::panic)]

use secrecy::SecretString;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;
use vertex_diag::{
    Bundle, Difference, Facts, Grade, Health, Observer, Part, StepResult, capture, check, compare, conclude,
    from_bundle, run_command, run_step, runbook, runbooks, signatures,
};
use vertex_lab::{ACCOUNTS, Lab, Trouble};
use vertex_panos::{Client, Endpoint, Options, Trust, inspect_certificate};
use vertex_signal::{News, Watch};

async fn connect(lab: &Lab, name: &str) -> Client {
    let at: Endpoint = lab.endpoint(name).unwrap().address.to_string().parse().unwrap();
    let wait = Duration::from_secs(5);
    let seen = inspect_certificate(&at, wait).await.unwrap();
    let trust = Trust::Pinned(seen.fingerprint.parse().unwrap());
    let password = SecretString::from(ACCOUNTS[1].1);
    let key = Client::keygen(at.clone(), trust.clone(), ACCOUNTS[1].0, &password, wait).await.unwrap();
    Client::open(at, trust, key, Options { concurrency: 8, ..Options::default() }).unwrap()
}

fn grades(facts: &Facts) -> Vec<Health> {
    check(facts, jiff::ZonedDateTime::now().date())
}

fn grade(all: &[Health], id: &str) -> Grade {
    all.iter().find(|h| h.id == id).unwrap_or_else(|| panic!("no check {id}")).grade
}

#[tokio::test(flavor = "multi_thread")]
async fn healthy_devices_are_not_accused() {
    let lab = Lab::start(None).await.unwrap();
    // What is planted in the lab. Everything else would be a false alarm, apart
    // from releases, which grow old on their own.
    let planted = [
        ("br1-fw", "licences"),
        ("br2-fw", "content"),
        ("dc1-fw-a", "pair-links"),
        ("dc1-fw-b", "pair-links"),
        ("dc2-fw", "hardware"),
        ("dc2-fw", "licences"),
    ];
    let mut seen = BTreeSet::new();
    // At every time of day, because more is going on at some than at others.
    for hour in [0, 6, 12, 18] {
        for e in lab.endpoints() {
            let c = connect(&lab, e.name).await;
            let parts = if e.name.starts_with("panorama") { Part::PANORAMA } else { Part::ALL };
            let facts = capture(&c, parts).await;
            assert!(facts.missing.is_empty(), "{}: {:?}", e.name, facts.missing);
            // The clock of the lab is moved, which a check has to notice.
            let expected = |h: &Health| h.id == "release" || (h.id == "time" && hour > 0);
            for h in grades(&facts).iter().filter(|h| h.grade >= Grade::Attention && !expected(h)) {
                println!("{hour} h, {}: {} {:?} {} {:?}", e.name, h.id, h.grade, h.summary, h.details);
                assert!(!h.advice.is_empty());
                seen.insert((e.name.to_owned(), h.id.clone()));
            }
            assert!(compare(&facts, &facts).is_empty());
        }
        lab.advance(6.0 * 3600.0);
    }
    let seen: Vec<(&str, &str)> = seen.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    assert_eq!(seen, planted);
}

#[tokio::test(flavor = "multi_thread")]
async fn every_trouble_is_noticed_and_its_cause_named() {
    let lab = Lab::start(None).await.unwrap();
    // Trouble, the check that has to notice it, the procedure and the cause it has to end with.
    let expected = [
        (Trouble::Flood, "drops", "flood", "attack"),
        (Trouble::BufferLeak, "buffers", "packet-buffers", "leak"),
        (Trouble::MemoryLeak, "management-memory", "management-slow", "leak"),
        (Trouble::BadLink, "link-errors", "interface-errors", "cable"),
        (Trouble::UnstablePeer, "routing", "bgp-down", "timer"),
        (Trouble::TunnelDown, "tunnels", "tunnel-down", "phase1"),
        (Trouble::OutOfSync, "pair", "ha-out-of-sync", "failed-commit"),
        (Trouble::AgentDown, "agents", "users-unknown", "agent"),
    ];
    assert!(Trouble::ALL.iter().all(|t| *t == Trouble::CutOff || expected.iter().any(|e| e.0 == *t)));
    for (trouble, id, book, cause) in expected {
        let c = connect(&lab, trouble.device()).await;
        let before = capture(&c, Part::ALL).await;
        assert_eq!(grade(&grades(&before), id), Grade::Good, "{trouble:?} before");
        lab.begin(trouble, 5400.0);
        // An unstable peer is up now and then.
        let mut after = capture(&c, Part::ALL).await;
        for _ in 0..40 {
            if grade(&grades(&after), id) != Grade::Good {
                break;
            }
            lab.advance(30.0);
            after = capture(&c, Part::ALL).await;
        }
        let health = grades(&after);
        assert!(grade(&health, id) >= Grade::Attention, "{trouble:?}: {health:#?}");
        let found: Vec<Difference> = compare(&before, &after);
        println!(
            "{trouble:?}: {:?}",
            found.iter().map(|d| format!("{}: {} → {}", d.title, d.before, d.after)).collect::<Vec<_>>()
        );

        let runbook = runbook(book).unwrap();
        let mut facts = Facts::default();
        let mut results: Vec<StepResult> = Vec::new();
        for step in 0..runbook.steps.len() {
            results.push(run_step(&c, runbook, step, &BTreeMap::new(), &mut facts).await.unwrap());
        }
        let end = conclude(runbook, &results);
        println!(
            "  {:?}",
            end.suspects.iter().map(|s| (&s.cause.id, s.score, &s.evidence)).collect::<Vec<_>>()
        );
        let best = end.suspects.first().map_or(0, |s| s.score);
        let top = end.suspects.iter().filter(|s| s.score == best).map(|s| s.cause.id.as_str());
        assert!(top.collect::<Vec<_>>().contains(&cause), "{trouble:?}: {end:#?}");
        lab.end(trouble);
    }
}

/// Nothing is said about a device that does not answer, neither good nor bad.
#[tokio::test(flavor = "multi_thread")]
async fn a_device_that_is_cut_off_is_not_judged() {
    let lab = Lab::start(None).await.unwrap();
    let c = connect(&lab, Trouble::CutOff.device()).await;
    lab.begin(Trouble::CutOff, 0.0);
    let facts = capture(&c, Part::ALL).await;
    assert_eq!(facts.missing.len(), Part::ALL.len());
    assert!(grades(&facts).iter().all(|h| h.grade == Grade::Unknown), "{:?}", grades(&facts));
}

#[tokio::test(flavor = "multi_thread")]
async fn signatures_recognise_troubles_as_they_develop() {
    let lab = Lab::start(None).await.unwrap();
    let expected = [
        ("dc1-fw-a", Trouble::Flood, "syn-flood"),
        ("dc1-fw-a", Trouble::BufferLeak, "buffer-leak"),
        ("dc2-fw", Trouble::MemoryLeak, "memory-leak"),
        ("br1-fw", Trouble::BadLink, "damaged-link"),
        ("hq-fw-a", Trouble::UnstablePeer, "peer-unstable"),
        ("hq-fw-a", Trouble::TunnelDown, "tunnel-down"),
        ("hq-fw-a", Trouble::OutOfSync, "pair-out-of-step"),
        ("hq-fw-a", Trouble::AgentDown, "agent-away"),
    ];
    let mut at = jiff::Timestamp::now().as_millisecond();
    for (device, trouble, signature) in expected {
        let c = connect(&lab, device).await;
        let (mut watch, mut observer) = (Watch::default(), Observer::default());
        let mut raised = BTreeSet::new();
        let mut early = BTreeSet::new();
        // Half an hour of peace, then up to an hour and a half of trouble.
        for beat in 0..240 {
            if beat == 60 {
                early.append(&mut raised);
                lab.begin(trouble, 0.0);
            }
            let mut facts = capture(&c, Observer::VITAL).await;
            if beat % 2 == 0 {
                facts.absorb(capture(&c, Observer::NEIGHBOURS).await);
                facts.absorb(capture(&c, Observer::SLOW).await);
            }
            assert!(facts.missing.is_empty(), "{:?}", facts.missing);
            facts.at = at;
            watch.read(at, &observer.read(&facts));
            for n in watch.evaluate(at, signatures()) {
                if let News::Raised(a) = n {
                    raised.insert(a.signature.clone());
                }
            }
            if raised.contains(signature) {
                println!("{trouble:?}: {signature} after {} minutes, with {raised:?}", (beat - 60) / 2);
                break;
            }
            at += 30_000;
            lab.advance(30.0);
        }
        // What is broken in the lab from the beginning has to be noticed as well.
        for (_, s) in
            [("dc2-fw", "hardware-alarm"), ("dc1-fw-a", "pair-link")].iter().filter(|(d, _)| *d == device)
        {
            assert!(early.remove(*s), "{device}: {s} was not noticed");
        }
        assert!(early.is_empty(), "{device}: false alarms {early:?}");
        assert!(raised.contains(signature), "{trouble:?} was not recognised, only {raised:?}");
        lab.end(trouble);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_calm_day_raises_no_alarm() {
    let lab = Lab::start(None).await.unwrap();
    // From five o'clock on a Tuesday until seven on Wednesday, so that it starts
    // and ends with load that rises. The first of January 1970 was a Thursday.
    let now = jiff::Timestamp::now().as_second();
    let wait = ((5 * 24 + 5) * 3600 - now).rem_euclid(7 * 24 * 3600);
    lab.advance(wait as f64);
    let start = (now + wait) * 1000;
    let mut all = Vec::new();
    for name in ["dc1-fw-a", "hq-fw-a", "br1-fw"] {
        all.push((name, connect(&lab, name).await, Watch::default(), Observer::default()));
    }
    let mut raised = Vec::new();
    // Load goes up in the morning and down in the evening, and memory wanders.
    for minute in 0..26 * 60 {
        let at = start + minute * 60_000;
        let slow = minute % 15 == 0;
        let asked = all.iter().map(|(_, c, ..)| async move {
            let mut facts = capture(c, Observer::VITAL).await;
            if slow {
                facts.absorb(capture(c, Observer::NEIGHBOURS).await);
                facts.absorb(capture(c, Observer::SLOW).await);
            }
            facts
        });
        let answers = futures::future::join_all(asked).await;
        for ((name, _, watch, observer), mut facts) in all.iter_mut().zip(answers) {
            facts.at = at;
            watch.read(at, &observer.read(&facts));
            for n in watch.evaluate(at, signatures()) {
                if let News::Raised(a) = n {
                    raised.push((*name, a.signature));
                }
            }
            let ahead = watch.limits(at);
            assert!(ahead.is_empty(), "{name} after {minute} minutes: {ahead:?}");
        }
        lab.advance(60.0);
    }
    // This link is broken in the lab.
    assert_eq!(raised, [("dc1-fw-a", "pair-link".to_owned())]);
}

#[tokio::test(flavor = "multi_thread")]
async fn commands_answer_like_the_console() {
    let lab = Lab::start(None).await.unwrap();
    let c = connect(&lab, "hq-fw-a").await;
    let out = run_command(&c, "show interface all | match ethernet1/1").await;
    assert!(
        out.error.is_none() && out.text.lines().all(|l| l.contains("ethernet1/1")) && !out.text.is_empty(),
        "{out:?}"
    );
    let out = run_command(&c, "less mp-log ms.log").await;
    assert!(out.console && out.error.is_some());
    let out = run_command(&c, "clear session all").await;
    assert!(out.error.unwrap().contains("read-only"));
    // Procedures must not contain steps the lab has no answer for.
    let inputs: BTreeMap<String, String> = [
        ("source", "10.10.16.20"),
        ("destination", "198.51.100.10"),
        ("port", "443"),
        ("protocol", "6"),
        ("router", "default"),
        ("from", "users"),
        ("to", "outside"),
        ("address", "10.10.16.20"),
    ]
    .map(|(k, v)| (k.to_owned(), v.to_owned()))
    .into();
    let mut refused = BTreeSet::new();
    for r in runbooks() {
        let mut facts = Facts::default();
        for step in 0..r.steps.len() {
            let s = run_step(&c, r, step, &inputs, &mut facts).await.unwrap();
            for o in s.outputs.iter().filter(|o| !o.console) {
                if let Some(e) = &o.error {
                    refused.insert(format!("{}: {e}", o.command));
                }
            }
        }
    }
    assert!(refused.is_empty(), "{refused:#?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_support_file_tells_what_the_device_would() {
    let lab = Lab::start(None).await.unwrap();
    for name in ["dc1-fw-a", "dc2-fw", "br1-fw"] {
        let c = connect(&lab, name).await;
        let (mut file, mut steps, mut sent) = (Vec::new(), Vec::new(), 0);
        c.support_file(&mut file, |job| steps.push(job.progress), |done, _| sent = done).await.unwrap();
        assert!(steps.len() > 1 && steps.last() == Some(&100), "{steps:?}");
        assert_eq!(sent, file.len() as u64);

        let bundle = Bundle::read(&file[..]).unwrap();
        assert!(bundle.configuration().unwrap().contains("<config"));
        assert!(bundle.commands().count() > 15);
        let (live, kept) = (capture(&c, Part::ALL).await, from_bundle(&bundle));
        let (now, then) = (grades(&live), grades(&kept));
        // Whatever the file says anything about has to agree.
        let mut judged = 0;
        for h in then.iter().filter(|h| h.grade != Grade::Unknown) {
            assert_eq!(h.grade, grade(&now, &h.id), "{name}: {h:?}");
            judged += 1;
        }
        assert!(judged >= 6, "{name}: {judged}");
    }
}
