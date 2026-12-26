//! Measures every stage on a large synthetic policy.
//!
//! `cargo run --profile fast -p vertex-engine --example scale -- 10000`
//!
//! A file name after the number of rules keeps the configuration, to try it in
//! the program itself.
#![allow(clippy::unwrap_used)]

use std::time::Instant;
use vertex_engine::audit::Audit;
use vertex_engine::*;
use vertex_estate::{Estate, ScopeId, XrefIndex};

/// As in the program itself.
#[global_allocator]
static MEMORY: mimalloc::MiMalloc = mimalloc::MiMalloc;

#[path = "../tests/support/policy.rs"]
mod support;
use support::{Rng, policy};

fn main() {
    let n: usize = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(10_000);
    let xml = policy(n);
    if let Some(file) = std::env::args_os().nth(2) {
        std::fs::write(file, &xml).unwrap();
    }
    let timed =
        |what: &str, start: Instant| println!("{what:<34}{:>10.1} ms", start.elapsed().as_secs_f64() * 1e3);
    println!("{n} rules, {:.1} MB of XML", xml.len() as f64 / 1e6);

    let t = Instant::now();
    let estate = Estate::from_xml(xml.as_bytes()).unwrap();
    timed("read configuration", t);
    let t = Instant::now();
    let view = PolicyView::new(&estate, &Target::Scope(ScopeId(1))).unwrap();
    let (space, mut compiled) = compile(&[&view, &view], &Context::default());
    timed("compile policy (twice)", t);
    let mut after = compiled.pop().unwrap();
    let before = compiled.pop().unwrap();
    let t = Instant::now();
    let standings = assess(&before, &space);
    timed("assess every rule", t);
    let count = |f: fn(&Standing) -> bool| standings.iter().filter(|s| f(s)).count();
    println!(
        "  needed {}, shadowed {}, redundant {}, undecided {}",
        count(|s| matches!(s, Standing::Needed { .. })),
        count(|s| matches!(s, Standing::Shadowed { .. })),
        count(|s| matches!(s, Standing::Redundant { .. })),
        count(|s| matches!(s, Standing::Undecided)),
    );

    let t = Instant::now();
    let xref = XrefIndex::build(&estate);
    timed("find where everything is used", t);
    let t = Instant::now();
    let report = Audit::new(&view, &space, &before, &standings, &xref, None).run();
    timed("audit", t);
    println!("  {} findings", report.checks.iter().map(|c| c.findings.len()).sum::<usize>());
    let t = Instant::now();
    let open = exposure(&view, &before, &space, Extent::SCREEN);
    timed("what can be reached from outside", t);
    println!("  {} ways in, complete: {}", open.exposed.len(), open.complete);
    let t = Instant::now();
    let matrix = zone_matrix(&view, &before, &space);
    timed("what passes between zones", t);
    println!("  {} zones, complete: {}", matrix.zones.len(), matrix.pairs.iter().all(|p| p.complete));
    let t = Instant::now();
    let options = CleanupOptions::default();
    let plan =
        plan_cleanup(&estate, &[ScopeId(1)], &Context::default(), &xref, &options, &Default::default());
    timed("what can go, with its proof", t);
    println!("  {} rules, {} objects, proven: {}", plan.rules.len(), plan.objects.len(), plan.proven);

    // Two statements, as guardrails are, and one of them put into words.
    let list = |l: &[&str]| l.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    let statements = [
        Question {
            source: list(&["10.1.0.0/16"]),
            destination: list(&["10.0.0.0/8"]),
            resident: true,
            ..Question::default()
        },
        Question { services: list(&["tcp/23"]), resident: true, ..Question::default() },
    ];
    let t = Instant::now();
    let found = judge_all(&view, &Context::default(), &statements, |_, asked| asked.answer(false));
    timed("hold two statements against it", t);
    let parts = |s: &Shares| s.list.iter().map(|s| s.parts.len()).sum::<usize>();
    println!("  {} rules in {} parts", found[0].list.len(), parts(&found[0]));
    println!("  {} rules in {} parts", found[1].list.len(), parts(&found[1]));
    let t = Instant::now();
    let found = judge_all(&view, &Context::default(), &statements, |_, asked| asked.allowed(false));
    timed("the same for what is allowed", t);
    println!("  {} and {} rules", found[0].list.len(), found[1].list.len());

    // Four ways to let somebody in, as they are tried out for a request.
    let way = |at: usize| {
        let mut with = view.clone();
        let mut rule = with.rules[at].rule.clone().into_owned();
        rule.on.source.push("10.1.2.0/24".into());
        rule.on.destination.push("10.2.3.4".into());
        with.rules[at].rule = std::borrow::Cow::Owned(rule);
        with
    };
    let ways: Vec<PolicyView<'_>> = (1..5).map(|i| way(n * i / 5)).collect();
    let t = Instant::now();
    let more = |[was, is]: &Beside<'_, '_>| is.has_more(&is.allowed(false).list, &was.allowed(false).list);
    let found = judge_variants(&view, &ways, &Context::default(), &statements, |_, each| {
        each.iter().flatten().map(more).collect::<Vec<bool>>()
    });
    timed("hold them against four variants", t);
    let told = found.concat();
    println!("  {} of 8 are touched, {} get worse", told.len(), told.iter().filter(|m| **m).count());
    let t = Instant::now();
    let answer = ask(&view, &Context::default(), &statements[0]);
    timed("answer one of them in words", t);
    println!("  {} rules, complete: {}", answer.decided.len(), answer.complete);

    // As if somebody added a network to a rule.
    let t = Instant::now();
    let mut wider = view.rules[n / 3].rule.clone().into_owned();
    wider.on.source.push("10.1.2.0/24".into());
    let (space_too, policy_too, tried) = compile_with(&view, &Context::default(), vec![wider]);
    let mut with = policy_too.clone();
    with.rules[n / 3] = tried.into_iter().next().unwrap();
    let c = compare_within(&policy_too, &with, &space_too, 3000);
    timed("try out a wider rule", t);
    println!("  {} changes, complete: {}", c.changes.len(), c.complete);

    let t = Instant::now();
    let classifier = Classifier::new(&before, &space);
    timed("build classifier", t);
    let mut r = Rng(7);
    let names: Vec<String> = space.zones().iter().map(|z| z.to_string()).collect();
    let sessions: Vec<Session> = (0..1_000_000)
        .map(|_| {
            let ip = |r: &mut Rng| {
                std::net::IpAddr::from([10, r.below(64) as u8, r.below(256) as u8, r.below(256) as u8])
            };
            let flow = Flow {
                from: &names[r.below(names.len())],
                to: &names[r.below(names.len())],
                source: ip(&mut r),
                destination: ip(&mut r),
                protocol: 6,
                port: 443,
                application: Some("ssl"),
                user: None,
                category: None,
            };
            Classifier::session(&space, &flow, &estate.catalog).unwrap()
        })
        .collect();
    let t = Instant::now();
    let hits: usize = sessions[..100_000].iter().filter(|s| classifier.find(s).rule.is_some()).count();
    println!("one lookup, one thread{:>22.0} ns", t.elapsed().as_secs_f64() * 1e9 / 1e5);
    assert_eq!(hits, 100_000);
    let t = Instant::now();
    let all = classifier.find_all(&sessions);
    timed("replay 1,000,000 sessions", t);
    assert_eq!(all.len(), sessions.len());

    // A small edit near the top, a removal and a move.
    after.rules.swap(100, 4000.min(n - 2));
    after.rules.remove(n / 2);
    let t = Instant::now();
    let c = compare(&before, &after, &space);
    timed("compare with an edited policy", t);
    let t = Instant::now();
    let aside = beside(&view, &view, false);
    timed("compare everything else", t);
    assert!(aside.is_empty());
    println!("  {} changes, complete: {}", c.changes.len(), c.complete);

    // The hardest there is: hardly a rule in its place, and one for everything.
    let mut turned = policy_too.clone();
    turned.rules[..n].reverse();
    let t = Instant::now();
    let c = compare(&policy_too, &turned, &space_too);
    timed("compare with all rules reversed", t);
    let parts = c.changes.iter().map(|c| c.regions.len()).sum::<usize>();
    println!("  {} changes in {parts} parts, complete: {}", c.changes.len(), c.complete);
    let mut wide = policy_too.clone();
    let mut rule = policy_too.rules.iter().find(|r| r.effect.action.is_allow()).unwrap().clone();
    rule.cubes = vec![space_too.everything()];
    wide.rules.insert(20, rule);
    let t = Instant::now();
    let c = compare(&policy_too, &wide, &space_too);
    timed("compare with everything allowed", t);
    let parts = c.changes.iter().map(|c| c.regions.len()).sum::<usize>();
    println!("  {} changes in {parts} parts, complete: {}", c.changes.len(), c.complete);
}
