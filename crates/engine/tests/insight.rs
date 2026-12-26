//! Questions, filters, audit, cleanup and tightening on whole configurations.
#![allow(clippy::unwrap_used, clippy::panic)]

mod support {
    pub mod policy;
}

use rustc_hash::FxHashSet;
use std::borrow::Cow;
use std::collections::BTreeSet;
use support::policy::{Rng, policy};
use vertex_engine::analysis::assess;
use vertex_engine::audit::{Audit, AuditReport, CheckState, Counts, Severity, Usage};
use vertex_engine::filter::Live;
use vertex_engine::reach::Openness;
use vertex_engine::*;
use vertex_estate::{Action, Estate, Name0, ScopeId, Section, XrefIndex};

const FIREWALL: &str = include_str!("../../estate/tests/fixtures/firewall.xml");
const PANORAMA: &str = include_str!("../../estate/tests/fixtures/panorama.xml");

fn estate(xml: &str) -> Estate {
    Estate::from_xml(xml.as_bytes()).unwrap()
}

fn view(e: &Estate) -> PolicyView<'_> {
    PolicyView::new(e, &Target::Scope(ScopeId(1))).unwrap()
}

fn select(e: &Estate, text: &str) -> Vec<String> {
    let v = view(e);
    let index = RuleIndex::new(&v);
    let filter = Filter::parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
    index
        .select(&v, &filter, Live::default())
        .into_iter()
        .map(|i| v.rules[i as usize].name().to_string())
        .collect()
}

#[test]
fn filters_understand_what_rules_mean() {
    let e = estate(FIREWALL);
    let defaults = ["intrazone-default", "interzone-default"];
    let without_defaults = |t: &str| -> Vec<String> {
        select(&e, t).into_iter().filter(|n| !defaults.contains(&n.as_str())).collect()
    };
    // The address is inside a group, which is inside the rule.
    assert_eq!(without_defaults("dst<=10.1.20.0/24"), ["publish web"], "a dynamic group could grow");
    assert_eq!(without_defaults("dst:10.1.20.11 -dst=any"), ["publish web", "temporary"]);
    assert_eq!(without_defaults("dst:10.1.20.12 -dst=any"), ["publish web"]);
    assert_eq!(without_defaults("src:10.1.10.99 -disabled -src=any"), ["temporary"]);
    // Ports come from predefined services and groups.
    assert_eq!(without_defaults("port:8443 -service=any -service:application-default"), ["publish web"]);
    // A container covers its members.
    assert_eq!(without_defaults("app:facebook-chat -app=any"), ["ghost-reference"]);
    assert_eq!(without_defaults("disabled OR schedule:change"), ["temporary", "ghost-reference"]);
    assert_eq!(without_defaults("tag:web log:forward profile:standard"), ["publish web"]);
    assert_eq!(without_defaults("action:block"), ["block-known-bad"]);
    assert_eq!(without_defaults("(name:publish OR name:temporary) -tag:web"), ["temporary"]);
    assert_eq!(without_defaults("\"publish web\""), ["publish web"]);
    assert_eq!(select(&e, "pos<=2"), ["block-known-bad", "publish web"]);
    assert_eq!(select(&e, "").len(), 6);
}

#[test]
fn questions_are_answered_by_the_rules_that_decide() {
    let e = estate(FIREWALL);
    let v = view(&e);
    let q = Question {
        from: vec!["untrust".into()],
        destination: vec!["web-servers".into()],
        applications: vec!["ssl".into()],
        services: vec!["service-https".into()],
        ..Question::default()
    };
    let a = ask(&v, &Context::default(), &q);
    let names: Vec<_> =
        a.decided.iter().map(|d| (d.rule.as_ref().unwrap().name.as_str(), d.regions.len())).collect();
    assert!(a.complete);
    assert_eq!(
        names,
        [("block-known-bad", 2), ("publish web", 1), ("intrazone-default", 1), ("interzone-default", 2)]
    );
    // One of the servers has a public address, which the rule leaves out.
    let public = a.decided[3].regions.iter().find(|r| r.destination == ["203.0.113.3"]).unwrap();
    assert_eq!(public.to, ["dmz"]);
    let web = &a.decided[1].regions[0];
    assert_eq!((&web.to[..], &web.services[..]), (&["dmz".to_owned()][..], &["tcp/443".to_owned()][..]));
    assert_eq!(web.source, ["any except blocklist (external list)"], "the list keeps its own part");
}

#[test]
fn exposure_follows_translation() {
    // The server is published by its public address, as PAN-OS requires.
    let xml = FIREWALL.replace(
        "<destination><member>web-servers</member></destination>",
        "<destination><member>203.0.113.3</member><member>10.1.20.12</member></destination>",
    );
    let e = estate(&xml);
    let v = view(&e);
    let (space, policies) = compile(&[&v], &Context::default());
    let x = exposure(&v, &policies[0], &space, Extent::SCREEN);
    assert_eq!(x.external, ["untrust"]);
    let translated: Vec<_> = x.exposed.iter().filter(|p| p.nat.is_some()).collect();
    assert_eq!(translated.len(), 1);
    assert_eq!(
        (&translated[0].server[..], translated[0].server_port),
        (&["10.1.20.11".to_owned()][..], Some(8443))
    );
    assert!(translated[0].inspected && translated[0].logged);
    let direct: Vec<_> = x.exposed.iter().filter(|p| p.nat.is_none() && p.service.is_none()).collect();
    assert_eq!(direct.len(), 1);
    assert_eq!(direct[0].regions[0].destination, ["10.1.20.12"]);
    // Everybody may come in except those on the block list.
    assert!(direct[0].anyone);
    assert_eq!(direct[0].regions[0].source, ["any except blocklist (external list)"]);
}

#[test]
fn nobody_on_the_internet_has_a_private_address() {
    let inside = "<source><member>10.0.0.0/8</member></source>";
    let i = FIREWALL.find("<entry name=\"publish web\"").unwrap();
    let rule = FIREWALL[i..].replacen("<source><member>any</member></source>", inside, 1);
    assert_ne!(rule, FIREWALL[i..], "the rule was changed");
    let e = estate(&format!("{}{rule}", &FIREWALL[..i]));
    let v = view(&e);
    let (space, policies) = compile(&[&v], &Context::default());
    assert!(exposure(&v, &policies[0], &space, Extent::SCREEN).exposed.iter().all(|x| x.service.is_some()));
}

#[test]
fn a_firewall_answers_outside_itself() {
    let found = |xml: &str| {
        let e = estate(xml);
        let v = view(&e);
        let (space, policies) = compile(&[&v], &Context::default());
        let all = exposure(&v, &policies[0], &space, Extent::SCREEN).exposed;
        all.into_iter().filter(|x| x.service.is_some()).collect::<Vec<_>>()
    };
    let with = |permitted: &str| {
        let profile = format!(
            "<network><profiles><interface-management-profile><entry name=\"ping-only\"><ping>yes</ping><ssh>yes</ssh><http>no</http><permitted-ip>{permitted}</permitted-ip></entry></interface-management-profile></profiles>"
        );
        FIREWALL.replacen("<network>", &profile, 1)
    };
    let console = |xml: &str| {
        let all = found(xml);
        all.into_iter().find(|x| x.service.as_deref() == Some("SSH administration"))
    };
    // The end of a tunnel, which no written rule speaks of.
    let tunnel = found(FIREWALL);
    assert_eq!(tunnel.len(), 1);
    assert_eq!(tunnel[0].service.as_deref(), Some("IPsec"));
    assert!(!tunnel[0].management && tunnel[0].anyone && !tunnel[0].inspected);
    assert_eq!(tunnel[0].rule.as_ref().unwrap().name, "intrazone-default");
    assert_eq!(tunnel[0].regions[0].destination, ["203.0.113.2"]);
    // A console somebody left open, for everybody or for some.
    let open = console(&with("")).unwrap();
    assert!(open.management && open.anyone);
    assert_eq!(open.regions[0].services, ["tcp/22"]);
    let some = console(&with("<entry name=\"198.51.100.0/24\"/>")).unwrap();
    assert!(!some.anyone && some.regions[0].source[0].starts_with("198.51.100.0/24"), "{:?}", some.regions);
    // Nobody out there has such an address.
    assert!(console(&with("<entry name=\"10.0.0.0/8\"/>")).is_none());
    // A rule can close it.
    let rule = "<entry name=\"no console\"><from><member>untrust</member></from><to><member>untrust</member></to><source><member>any</member></source><destination><member>any</member></destination><application><member>ssh</member></application><service><member>any</member></service><action>deny</action></entry>";
    let closed = with("").replacen("<security><rules>", &format!("<security><rules>{rule}"), 1);
    let left = console(&closed).unwrap();
    assert!(left.regions[0].applications.iter().all(|a| a != "ssh"), "{:?}", left.regions);
}

#[test]
fn a_device_group_knows_the_outside_of_its_firewalls() {
    // One rule for hosts with private addresses, one for everybody. Which of
    // them opens something is told by the interfaces of the firewalls below.
    let rule = |name: &str, src: &str| {
        format!(
            "<entry name=\"{name}\"><from><member>any</member></from><to><member>any</member></to><source><member>{src}</member></source><destination><member>10.0.0.9</member></destination><application><member>ssh</member></application><service><member>application-default</member></service><action>allow</action></entry>"
        )
    };
    let start = "<pre-rulebase><security><rules>";
    let xml = PANORAMA.replacen(
        start,
        &format!("{start}{}{}", rule("from inside", "10.0.0.0/8"), rule("from anywhere", "any")),
        1,
    );
    let e = estate(&xml);
    let group = ScopeId(e.scopes.iter().position(|s| &*s.name == "branches").unwrap() as u16);
    let v = PolicyView::new(&e, &Target::Scope(group)).unwrap();
    assert!(v.network.is_none() && !Outside::of(&v).internet.is_empty());
    let (space, policies) = compile(&[&v], &Context::default());
    let open = exposure(&v, &policies[0], &space, Extent::SCREEN).exposed;
    let names: Vec<_> = open.iter().map(|x| x.rule.as_ref().unwrap().name.as_str()).collect();
    // The shared rule of the fixture lets everybody in as well.
    assert!(names.contains(&"from anywhere") && !names.contains(&"from inside"), "{names:?}");
    let standings = assess(&policies[0], &space);
    let report = Audit::new(&v, &space, &policies[0], &standings, &XrefIndex::build(&e), None).run();
    let admin = report.checks.iter().find(|c| c.check.id == "policy.inbound-admin").unwrap();
    let found: Vec<_> = admin.findings.iter().map(|f| f.detail.as_str()).collect();
    assert!(found.contains(&"Anyone outside can reach SSH."), "{found:?}");
    assert!(!found.iter().any(|d| d.starts_with("Listed outside")), "{found:?}");
}

#[test]
fn a_new_rule_takes_its_place_among_all_rulebases() {
    let e = estate(PANORAMA);
    let mut tried = 0;
    for d in &e.devices {
        let (vsys, group) = &d.bindings[0];
        let whole = PolicyView::new(&e, &Target::Device { device: d.id, vsys: vsys.clone() }).unwrap();
        let up = e.lineage(*group);
        let mut order: Vec<(ScopeId, Section)> = up.iter().rev().map(|s| (*s, Section::Pre)).collect();
        order.push((*group, Section::Local));
        order.extend(up.iter().map(|s| (*s, Section::Post)));
        let mut new = whole.rules[0].rule.clone().into_owned();
        new.meta.name = Name0("New".into());
        for (rank, (scope, section)) in order.iter().enumerate() {
            let of =
                |r: &PolicyRule<'_>| r.at.and_then(|a| order.iter().position(|o| *o == (a.scope, a.section)));
            // At the end of its own rulebase, whatever is in the others.
            let mut v = whole.clone();
            let before = whole.rules.iter().filter(|r| of(r).is_some_and(|o| o <= rank)).count();
            assert_eq!(v.insert(*scope, *section, None, new.clone()), Some(before));
            assert!(v.rules[before].at.is_none() && v.len() == whole.len() + 1);
            // Or before one of its rules.
            for (i, r) in whole.rules.iter().enumerate().filter(|(_, r)| of(r) == Some(rank)) {
                let index = r.at.map(|a| a.index);
                assert_eq!(whole.clone().insert(*scope, *section, index, new.clone()), Some(i));
                tried += 1;
            }
        }
        for s in e.scopes.iter().filter(|s| !up.contains(&s.id)) {
            assert_eq!(whole.clone().insert(s.id, Section::Pre, None, new.clone()), None);
        }
    }
    assert!(tried >= 5, "{tried}");
}

#[test]
fn matrix_shows_how_open_zones_are() {
    let e = estate(FIREWALL);
    let v = view(&e);
    let (space, policies) = compile(&[&v], &Context::default());
    let m = zone_matrix(&v, &policies[0], &space);
    let at = |from: &str, to: &str| m.pairs.iter().find(|p| p.from == from && p.to == to).unwrap();
    assert_eq!(m.pairs.len(), 16);
    assert_eq!(at("untrust", "dmz").openness, Openness::Narrow);
    assert_eq!(at("dmz", "trust").openness, Openness::Closed);
    // The built-in rule for traffic within a zone allows everything.
    assert_eq!((at("trust", "trust").openness, at("trust", "trust").uninspected), (Openness::Open, true));
    // Blocked addresses are taken out before the default rule applies.
    assert_eq!(at("untrust", "untrust").rules.len(), 1);
}

#[test]
fn the_zone_matrix_names_exactly_the_rules_that_let_something_through() {
    let e = estate(&policy(400));
    let v = view(&e);
    let (space, policies) = compile(&[&v], &Context::default());
    let m = zone_matrix(&v, &policies[0], &space);
    assert_eq!(m.pairs.len(), 144);
    let mut several = 0;
    for p in &m.pairs {
        assert!(p.complete);
        let one = |z: &str| sets::ZoneSet::one(space.zone(z).unwrap());
        let region = Cube { from: one(&p.from), to: one(&p.to), ..space.everything() };
        // The same worked out session by session, which takes much longer.
        let allows =
            |rule: Option<usize>| rule.is_some_and(|i| policies[0].rules[i].effect.action.is_allow());
        let all = decide(&policies[0], &space, &[region], allows, usize::MAX);
        let through: BTreeSet<u32> = all.list.iter().filter_map(|d| d.rule).map(|i| i as u32).collect();
        assert_eq!(p.rules, through.into_iter().collect::<Vec<_>>(), "{} to {}", p.from, p.to);
        several += usize::from(p.rules.len() > 5);
    }
    assert!(several > 20);
}

#[test]
fn zones_are_judged_by_the_hosts_that_live_there() {
    // One host may do everything everywhere, but it only exists in "trust".
    let rule = "<entry name=\"scanner\"><from><member>any</member></from><to><member>any</member></to><source><member>10.1.10.5</member></source><destination><member>any</member></destination><application><member>any</member></application><service><member>any</member></service><action>allow</action></entry>";
    let start = "<security><rules>";
    let e = estate(&FIREWALL.replacen(start, &format!("{start}{rule}"), 1));
    let v = view(&e);
    let (space, policies) = compile(&[&v], &Context::default());
    let m = zone_matrix(&v, &policies[0], &space);
    let at = |from: &str, to: &str| m.pairs.iter().find(|p| p.from == from && p.to == to).unwrap();
    assert_eq!(at("dmz", "trust").openness, Openness::Closed);
    assert_eq!((at("trust", "dmz").openness, at("trust", "dmz").uninspected), (Openness::Broad, true));
    let asked = |from: &str, resident: bool| -> Vec<String> {
        let q =
            Question { from: vec![from.into()], to: vec!["untrust".into()], resident, ..Question::default() };
        let decided = ask(&v, &Context::default(), &q).decided;
        decided
            .iter()
            .filter(|d| d.action.unwrap().is_allow())
            .map(|d| d.regions[0].source.join(" "))
            .collect()
    };
    assert_eq!(asked("trust", true), ["10.1.10.5"]);
    // A forged address would still get through, so it is counted unless told otherwise.
    assert_eq!(asked("dmz", false), ["10.1.10.5"]);
    assert!(asked("dmz", true).is_empty());
}

/// The same policy with one rule more or less, or with one that is different.
fn variant<'e>(v: &PolicyView<'e>, r: &mut Rng) -> PolicyView<'e> {
    let mut out = v.clone();
    // The default rules stay where they are.
    let (i, j) = (r.below(v.len() - 2), r.below(v.len() - 2));
    let (mut own, other) = (v.rules[i].rule.clone().into_owned(), v.rules[j].rule.clone().into_owned());
    match r.below(6) {
        0 | 1 => {
            let action = if r.chance(50) { Action::Allow } else { Action::Deny };
            let mut rule = vertex_estate::SecurityRule { action, ..other };
            rule.meta.name = Name0("new".into());
            out.rules.insert(i, PolicyRule { at: None, rule: Cow::Owned(rule) });
        }
        2 => {
            own.on.source.extend(other.on.source.iter().cloned());
            out.rules[i].rule = Cow::Owned(own);
        }
        3 => {
            own.action = if own.action.is_allow() { Action::Deny } else { Action::Allow };
            out.rules[i].rule = Cow::Owned(own);
        }
        4 => out.rules.swap(i, j),
        _ => drop(out.rules.remove(i)),
    }
    out
}

#[test]
fn variants_are_judged_as_if_they_stood_alone() {
    let list = |l: &[&str]| -> Vec<String> { l.iter().map(|s| (*s).to_owned()).collect() };
    let of = |source: &[&str], destination: &[&str]| Question {
        source: list(source),
        destination: list(destination),
        resident: true,
        ..Question::default()
    };
    let questions = [
        of(&["10.1.0.0/16"], &["10.0.0.0/8"]),
        of(&["10.1.10.0/24"], &["10.1.20.0/24"]),
        Question { source_except: list(&["10.1.10.7"]), ..of(&["10.1.10.0/24"], &["any"]) },
        Question { from: list(&["dmz"]), to: list(&["trust"]), ..of(&[], &[]) },
        Question { services: list(&["tcp/23"]), ..of(&[], &[]) },
        Question { from: list(&["untrust"]), applications: list(&["ssh"]), ..of(&[], &["10.1.20.10"]) },
    ];
    let context = Context::default();
    // Who decides what, both ways to ask.
    let plain = |asked: &Asked<'_, '_>| {
        [false, true].map(|follow| {
            let found = asked.answer(follow).told(asked.space(), Extent::WHOLE);
            let parts = found.decided.iter().flat_map(|d| {
                let name = d.rule.as_ref().map_or("new", |r| &r.name);
                d.regions.iter().map(move |r| format!("{name} {:?} {r:?}", d.action))
            });
            (found.complete, found.nowhere, parts.collect::<BTreeSet<String>>())
        })
    };
    let alone = |v: &PolicyView<'_>| judge_all(v, &context, &questions, |_, asked| plain(asked));

    // What is allowed after a change and was not before, and the other way
    // round: told of what the change touches, and of everything.
    let news = |was: &Asked<'_, '_>, is: &Asked<'_, '_>, follow: bool| {
        let (old, new) = (was.allowed(follow).list, is.allowed(follow).list);
        (is.has_more(&new, &old), is.has_more(&old, &new))
    };

    let (mut same, mut asked, mut gains, mut losses) = (0, 0, 0, 0);
    let mut r = Rng(29);
    for (xml, rounds) in [(FIREWALL.to_owned(), 4), (policy(60), 4)] {
        let e = estate(&xml);
        let v = view(&e);
        let was = alone(&v);
        for _ in 0..rounds {
            let variants: Vec<PolicyView<'_>> = (0..12).map(|_| variant(&v, &mut r)).collect();
            let each: Vec<_> = variants.iter().map(alone).collect();
            let found = judge_variants(&v, &variants, &context, &questions, |_, each| {
                let told = |[was, is]: &Beside<'_, '_>| {
                    let told = [false, true].map(|follow| news(was, is, follow));
                    assert_eq!(told, [false, true].map(|follow| news(&was.whole(), &is.whole(), follow)));
                    (plain(&was.whole()), plain(&is.whole()), told)
                };
                each.iter().map(|two| two.as_ref().map(told)).collect::<Vec<_>>()
            });
            assert_eq!(found.len(), questions.len());
            for (q, found) in found.into_iter().enumerate() {
                assert_eq!(found.len(), variants.len());
                for (n, found) in found.into_iter().enumerate() {
                    let Some((before, after, told)) = found else {
                        // It was not asked, so nothing may be different.
                        same += 1;
                        assert_eq!(each[n][q], was[q], "question {q}, variant {n}");
                        continue;
                    };
                    asked += 1;
                    gains += told.iter().filter(|(more, _)| *more).count();
                    losses += told.iter().filter(|(_, less)| *less).count();
                    assert!((&before, &after) == (&was[q], &each[n][q]), "question {q}, variant {n}");
                }
            }
        }
    }
    assert!(same > 100 && asked > 50 && gains > 15 && losses > 15, "{same} {asked} {gains} {losses}");
    // Without a variant there is nothing to judge.
    let none = judge_variants(&view(&estate(FIREWALL)), &[], &context, &questions, |i, each| (i, each.len()));
    assert_eq!(none, (0..questions.len()).map(|i| (i, 0)).collect::<Vec<_>>());
}

#[test]
fn what_is_allowed_can_be_asked_alone() {
    let list = |l: &[&str]| -> Vec<String> { l.iter().map(|s| (*s).to_owned()).collect() };
    let of = |source: &[&str], destination: &[&str], resident: bool| Question {
        source: list(source),
        destination: list(destination),
        resident,
        ..Question::default()
    };
    let named =
        |from: &str, to: &str| Question { from: list(&[from]), to: list(&[to]), ..of(&[], &[], true) };
    let questions = [
        of(&["10.1.0.0/16"], &["10.0.0.0/8"], true),
        of(&["10.1.0.0/16"], &["10.0.0.0/8"], false),
        of(&["10.1.10.0/24"], &["10.1.20.0/24"], true),
        // Both within one zone, and both behind the same tunnel.
        of(&["10.1.10.7"], &["10.1.10.0/24"], true),
        of(&["10.50.1.0/24"], &["10.50.2.0/24"], true),
        of(&["10.50.1.0/24"], &["10.50.0.0/16", "10.1.20.0/24"], true),
        Question { services: list(&["tcp/23"]), ..of(&[], &[], true) },
        named("trust", "trust"),
        named("vpn", "vpn"),
        Question {
            source: list(&["10.50.1.0/24"]),
            destination: list(&["10.50.2.0/24"]),
            ..named("vpn", "vpn")
        },
        named("untrust", "dmz"),
        // A list of nobody asks for no traffic at all.
        Question { source_except: list(&["any"]), ..of(&["10.1.10.0/24"], &["any"], true) },
    ];
    let (mut local, mut aside, mut some) = (0, 0, 0);
    for xml in [FIREWALL.to_owned(), policy(60)] {
        let e = estate(&xml);
        let v = view(&e);
        judge_all(&v, &Context::default(), &questions, |i, asked| {
            [false, true].map(|follow| {
                let (all, allowed) = (asked.answer(follow), asked.allowed(follow));
                let words = |s: &Shares| {
                    let told = s.told(asked.space(), Extent::WHOLE).decided.into_iter();
                    told.filter(|d| d.action.is_some_and(Action::is_allow))
                        .map(|d| format!("{d:?}"))
                        .collect::<Vec<_>>()
                };
                assert_eq!(words(&all), words(&allowed), "question {i}, {follow}");
                assert_eq!(words(&allowed).len(), allowed.list.len(), "question {i}, {follow}");
                let parts = || all.list.iter().flat_map(|s| &s.parts);
                let own = parts().all(|p| p.from.len() == 1 && p.from == p.to);
                assert_eq!(asked.is_local(follow), own, "question {i}, {follow}");
                let passes = parts().next().is_some() && parts().all(|p| p.depends.passes_by);
                let zones: BTreeSet<String> = asked.passes_by(follow).into_iter().collect();
                let expected: BTreeSet<String> =
                    if passes { parts().flat_map(|p| p.from.clone()).collect() } else { BTreeSet::new() };
                assert_eq!(zones, expected, "question {i}, {follow}");
                [parts().next().is_some() && own, passes, !allowed.list.is_empty()]
            })
        })
        .into_iter()
        .flatten()
        .for_each(|found| {
            local += usize::from(found[0]);
            aside += usize::from(found[1]);
            some += usize::from(found[2]);
        });
    }
    assert!(local > 4 && aside > 2 && some > 10, "{local} {aside} {some}");
}

#[test]
fn addresses_are_asked_about_only_where_they_live() {
    let e = estate(FIREWALL);
    let v = view(&e);
    let ask = |source: &str, resident: bool| {
        let q = Question { source: vec![source.into()], resident, ..Question::default() };
        let decided = ask(&v, &Context::default(), &q).decided;
        let mut from: Vec<String> =
            decided.iter().flat_map(|d| d.regions.iter().map(|r| r.from.join(" "))).collect();
        from.sort();
        from.dedup();
        from
    };
    // The office network is connected to "trust", so nothing of it comes from anywhere else.
    assert_eq!(ask("10.1.10.0/24", true), ["trust"]);
    assert!(ask("10.1.10.0/24", false).len() > 1, "a forged source may come from every zone");
    // A statement about addresses stays literal: it is a promise, not a question.
    let said = Question { source: vec!["10.1.10.0/24".into()], resident: true, ..Question::default() };
    let found = judge_all(&v, &Context::default(), &[said], |_, asked| asked.answer(false)).remove(0);
    let from: BTreeSet<&str> =
        found.list.iter().flat_map(|s| &s.parts).flat_map(|p| &p.from).map(|z| &**z).collect();
    assert!(from.len() > 1, "{from:?}");
    let list = |l: &[&str]| -> Vec<String> { l.iter().map(|s| (*s).to_owned()).collect() };
    let (from, to) = zones_behind(&v, &list(&["10.1.10.0/24"]), &list(&["198.51.100.7"]));
    assert_eq!(
        (from.iter().map(|n| &**n).collect::<Vec<_>>(), to.iter().map(|n| &**n).collect::<Vec<_>>()),
        (vec!["trust"], vec!["untrust"])
    );
    // The default route tells where the internet is, not where a private address is.
    let to = |address: &str| -> Vec<String> {
        zones_behind(&v, &[], &list(&[address])).1.iter().map(ToString::to_string).collect()
    };
    assert_eq!(to("8.8.8.8"), ["untrust"]);
    // A published server is named by its public address and by its own zone.
    assert_eq!(to("203.0.113.3"), ["dmz"]);
    // Names that only a device can resolve may be anywhere.
    let (from, to) = zones_behind(&v, &[], &list(&["any"]));
    assert!(from.is_empty() && to.is_empty(), "{from:?} {to:?}");
}

#[test]
fn zones_no_rule_names_are_known_below_a_device_group() {
    let e = estate(PANORAMA);
    // No rule that "field" has names a zone, but both firewalls below it have two.
    let field = e.scope_named("field").unwrap().id;
    let v = PolicyView::new(&e, &Target::Scope(field)).unwrap();
    assert!(v.rules.iter().all(|r| r.rule.on.from.iter().chain(&r.rule.on.to).all(|z| &**z == "any")));
    let (space, policies) = compile(&[&v], &Context::default());
    assert_eq!(zone_matrix(&v, &policies[0], &space).zones, ["trust", "untrust"]);
    // Each firewall has another network behind the same zone.
    for source in ["10.77.0.9", "192.168.1.9"] {
        let (from, _) = zones_behind(&v, &[source.into()], &[]);
        assert_eq!(from.iter().map(|n| &**n).collect::<Vec<_>>(), ["trust"], "{source}");
    }
    let q = Question { source: vec!["10.77.0.9".into()], resident: true, ..Question::default() };
    let decided = ask(&v, &Context::default(), &q).decided;
    assert!(decided.iter().flat_map(|d| &d.regions).all(|r| r.from == ["trust"]), "{decided:?}");
}

#[test]
fn questions_leave_addresses_out() {
    let e = estate(FIREWALL);
    let v = view(&e);
    let list = |l: &[&str]| -> Vec<String> { l.iter().map(|s| (*s).to_owned()).collect() };
    let sources = |source: &[&str], except: &[&str]| -> Vec<String> {
        let q = Question {
            from: list(&["trust"]),
            to: list(&["untrust"]),
            source: list(source),
            source_except: list(except),
            ..Question::default()
        };
        let decided = ask(&v, &Context::default(), &q).decided;
        let mut all: Vec<String> =
            decided.iter().flat_map(|d| d.regions.iter().map(|r| r.source.join(" "))).collect();
        all.sort();
        all.dedup();
        all
    };
    // Out of a list, and out of everything.
    let half = sources(&["10.1.10.0/24"], &["10.1.10.128/25"]);
    assert!(half.iter().all(|s| s.contains("10.1.10.0/25") || !s.contains("10.1.10.")), "{half:?}");
    assert!(sources(&["10.1.10.5"], &["10.1.10.0/24"]).is_empty());
    let rest = sources(&[], &["10.1.10.0/24"]);
    assert!(!rest.is_empty() && rest.iter().all(|s| !s.contains("10.1.10.5")), "{rest:?}");
}

#[test]
fn addresses_live_where_routes_lead() {
    let e = estate(FIREWALL);
    let network = view(&e).network.unwrap();
    let homes = vertex_engine::route::homes(network);
    let lives = |zone: &str, ip: &str| homes[zone].contains(ip.parse().unwrap());
    assert!(lives("trust", "10.1.10.5") && !lives("dmz", "10.1.10.5"));
    assert!(lives("dmz", "10.1.20.11") && !lives("untrust", "10.1.20.11"));
    // The provider is a BGP neighbour, so more than the default route may be there.
    assert!(lives("untrust", "8.8.8.8") && !lives("trust", "8.8.8.8"));
}

/// The first rule that allows something.
fn first_open(e: &Estate) -> usize {
    let open = |r: &PolicyRule<'_>| r.rule.action.is_allow() && !r.rule.meta.disabled;
    view(e).rules.iter().position(open).unwrap()
}

/// The audit of a firewall where nothing blocks and one rule that allows
/// something never matched.
fn audit(e: &Estate) -> AuditReport {
    let v = view(e);
    let used = |i: usize| i != first_open(e) && v.rules[i].rule.action.is_allow();
    let of = |i: usize| Some(Usage { hits: used(i).into(), idle: None, sure: true });
    let rules: Vec<Option<Usage>> = (0..v.len()).map(of).collect();
    audit_with(e, Counts { rules: &rules, ..Counts::default() })
}

fn audit_with(e: &Estate, counts: Counts<'_>) -> AuditReport {
    let v = view(e);
    let late = Context { now: Some("2026/01/01@00:00".into()), ..Context::default() };
    let (space, policies) = compile(&[&v], &late);
    let standings = assess(&policies[0], &space);
    let xref = XrefIndex::build(e);
    Audit::new(&v, &space, &policies[0], &standings, &xref, Some(counts)).run()
}

fn state<'r>(r: &'r AuditReport, id: &str) -> (&'r CheckState, Vec<&'r str>) {
    let c = r.checks.iter().find(|c| c.check.id == id).unwrap_or_else(|| panic!("no check {id}"));
    (&c.state, c.findings.iter().map(|f| f.detail.as_str()).collect())
}

#[test]
fn audit_reports_what_is_wrong_and_skips_what_it_cannot_see() {
    let r = audit(&estate(FIREWALL));
    let failed = |id: &str| {
        let (s, f) = state(&r, id);
        assert_eq!(*s, CheckState::Failed, "{id}");
        f
    };
    assert_eq!(*state(&r, "policy.open").0, CheckState::Passed);
    assert_eq!(failed("policy.threat-lists"), ["Listed malicious addresses are only blocked as sources."]);
    assert_eq!(failed("hygiene.expired"), ["Its schedule ended 2025/01/11 at 02:00."]);
    assert_eq!(failed("hygiene.unused"), ["Has matched no session since the counter was last reset."]);
    assert!(failed("hygiene.unresolved").iter().any(|d| d.contains("nobody-defined-this")));
    assert!(failed("hygiene.unused-objects").iter().any(|d| d.contains("Address group")));
    assert!(failed("inspection.partial")[0].contains("Anti-Spyware"));
    assert_eq!(failed("logging.default-rules").len(), 2);
    assert_eq!(failed("crypto.ikev1"), ["Gateway gw-branch uses IKEv1 only."]);
    assert!(failed("crypto.ipsec")[0].starts_with("Tunnel to-branch accepts 3DES"));
    // The device settings in this file say nothing about high availability.
    assert_eq!(failed("resilience.ha"), ["This firewall has no partner."]);
    assert_eq!(
        state(&r, "management.tls").0,
        &CheckState::Skipped { reason: "There are no TLS service profiles.".into() }
    );
    let score = r.score.unwrap();
    assert!((20..70).contains(&score), "{score}");
}

#[test]
fn a_rule_is_only_unused_if_every_firewall_was_counted() {
    let e = estate(FIREWALL);
    let n = view(&e).len();
    let unused = |rules: Vec<Option<Usage>>, missing: &[String], half| {
        let r = audit_with(&e, Counts { rules: &rules, missing, half });
        let c = r.checks.into_iter().find(|c| c.check.id == "hygiene.unused").unwrap();
        (c.state, c.findings.first().map(|f| f.detail.clone()), c.note)
    };
    let why = |s: CheckState| if let CheckState::Skipped { reason } = s { reason } else { panic!("{s:?}") };
    let never = |sure| vec![Some(Usage { hits: 0, idle: None, sure }); n];
    let (s, told, note) = unused(never(true), &[], false);
    assert_eq!((s, told.unwrap().contains("partner"), note), (CheckState::Failed, false, None));
    // The other one of the pair may have done the work before.
    let (s, told, _) = unused(never(true), &[], true);
    assert_eq!((s, told.unwrap().contains("partner")), (CheckState::Failed, true));

    let away = ["br2-fw".to_owned()];
    let (s, told, _) = unused(never(false), &away, false);
    assert!(why(s).contains("not counted") && told.is_none());
    // What one firewall uses is in use, whatever the others say.
    let mut one = never(false);
    one[first_open(&e)] = Some(Usage { hits: 3, idle: Some(1), sure: false });
    let (s, told, note) = unused(one.clone(), &away, false);
    assert_eq!((s, told), (CheckState::Passed, None));
    assert_eq!(note.unwrap(), "1 rule cannot be judged. Not counted: br2-fw.");
    // It has not been used for long here, but perhaps there.
    one[first_open(&e)] = Some(Usage { hits: 3, idle: Some(200), sure: false });
    assert!(why(unused(one, &away, false).0).contains("not counted"));
    assert_eq!(why(unused(vec![None; n], &[], false).0), "No firewall has these rules yet.");
}

#[test]
fn a_rule_gets_time_before_it_counts_as_unused() {
    let e = estate(FIREWALL);
    let n = view(&e).len();
    let told = |hits: u64, idle: Option<u32>| {
        let rules = vec![Some(Usage { hits, idle, sure: true }); n];
        let r = audit_with(&e, Counts { rules: &rules, ..Counts::default() });
        state(&r, "hygiene.unused").1.first().map(ToString::to_string)
    };
    assert_eq!(told(0, Some(29)), None);
    assert_eq!(told(0, Some(540)).unwrap(), "Has matched no session for 540 days.");
    assert_eq!(told(0, None).unwrap(), "Has matched no session since the counter was last reset.");
    // Something that was in use once, and is not any more.
    assert_eq!(told(7, Some(89)), None);
    assert_eq!(told(7, Some(211)).unwrap(), "Last matched a session 211 days ago.");
    assert_eq!(told(7, None), None);
}

#[test]
fn what_panorama_sends_is_judged_but_not_changed_on_the_firewall() {
    let rule = |name: &str, from: &str, more: &str| {
        let any = ["source", "destination", "application", "service"]
            .map(|t| format!("<{t}><member>any</member></{t}>"))
            .concat();
        let zones = "<to><member>untrust</member></to>";
        format!(
            "<entry name=\"{name}\"><from>{from}</from>{zones}{any}<action>allow</action>\
             <log-setting>to-siem</log-setting>{more}</entry>"
        )
    };
    let [quiet, elsewhere] = [
        rule("quiet", "<member>dmz</member>", "<log-end>no</log-end>"),
        // Written for several sites, and only some have a warehouse.
        rule("sites", "<member>vpn</member><member>warehouse</member>", ""),
    ];
    let objects = "<address><entry name=\"idle\"><ip-netmask>10.9.9.9</ip-netmask></entry>\
        <entry name=\"web-2-again\"><ip-netmask>10.1.20.12</ip-netmask></entry>\
        <entry name=\"idle-again\"><ip-netmask>10.9.9.9</ip-netmask></entry></address>";
    let with = |own: &str, pushed: &str| {
        let sent = format!(
            "<panorama>{objects}<pre-rulebase><security><rules>{pushed}</rules></security></pre-rulebase></panorama></config>"
        );
        let own = format!("<security><rules>{own}");
        audit(&estate(&FIREWALL.replacen("</config>", &sent, 1).replacen("<security><rules>", &own, 1)))
    };
    let of = |r: &AuditReport, id: &str| {
        let c = r.checks.iter().find(|c| c.check.id == id).unwrap().clone();
        c.findings.into_iter().map(|f| (f.detail, f.pushed, f.commands)).collect::<Vec<_>>()
    };

    // The same two rules, once written here and once sent by Panorama.
    let here = with(&format!("{quiet}{elsewhere}"), "");
    let there = with("", &format!("{quiet}{elsewhere}"));
    let ours = of(&here, "logging.off");
    assert!(ours.iter().any(|(_, pushed, commands)| !pushed && commands.len() == 1), "{ours:?}");
    let theirs = of(&there, "logging.off");
    assert_eq!(theirs.len(), ours.len());
    assert!(theirs.iter().any(|(_, pushed, commands)| *pushed && commands.is_empty()), "{theirs:?}");
    assert!(theirs.iter().all(|(_, pushed, commands)| !pushed || commands.is_empty()));

    let zones = |r: &AuditReport| of(r, "hygiene.no-zone").iter().any(|(d, ..)| d.contains("warehouse"));
    assert!(zones(&here) && !zones(&there));

    // Whether something Panorama sends is of use shows on all its firewalls.
    let unused = of(&there, "hygiene.unused-objects");
    assert!(unused.iter().any(|(d, ..)| d.contains("Address group")), "{unused:?}");
    assert!(!unused.iter().any(|(d, pushed, _)| *pushed || d.contains("10.9.9.9")), "{unused:?}");
    let same = of(&there, "hygiene.duplicates");
    assert!(same.iter().any(|(d, pushed, _)| d.contains("web-2-again") && !pushed), "{same:?}");
    assert!(!same.iter().any(|(d, ..)| d.contains("idle")), "{same:?}");
    let details: Vec<_> = there.checks.iter().flat_map(|c| &c.findings).map(|f| &f.detail).collect();
    assert!(!details.iter().any(|d| d.ends_with(": ")), "{details:?}");
}

#[test]
fn tunnels_are_judged_by_what_they_really_use() {
    let with = |ciphers: &[&str], authentication: &str| {
        let ciphers: String = ciphers.iter().map(|c| format!("<member>{c}</member>")).collect();
        let profile = format!(
            "<ike><crypto-profiles><ipsec-crypto-profiles><entry name=\"site\"><esp><encryption>{ciphers}</encryption>\
             <authentication><member>{authentication}</member></authentication></esp><dh-group>group20</dh-group></entry>\
             </ipsec-crypto-profiles></crypto-profiles>"
        );
        let own = "<auto-key><ipsec-crypto-profile>site</ipsec-crypto-profile>";
        let xml = FIREWALL.replacen("<ike>", &profile, 1).replacen("<auto-key>", own, 1);
        let r = audit(&estate(&xml));
        let (s, f) = state(&r, "crypto.ipsec");
        (s.clone(), f.join(" "))
    };
    // AES-GCM leaves nothing for an authentication to do.
    for authentication in ["none", "sha1"] {
        assert_eq!(
            with(&["aes-256-gcm", "aes-128-gcm"], authentication),
            (CheckState::Passed, String::new())
        );
    }
    let (s, told) = with(&["aes-256-gcm", "aes-256-cbc"], "none");
    assert_eq!((s, &*told), (CheckState::Failed, "Tunnel to-branch accepts no authentication."));
    assert_eq!(with(&["aes-256-cbc"], "sha1").1, "Tunnel to-branch accepts SHA-1.");
    assert_eq!(with(&["aes-256-cbc"], "sha256").0, CheckState::Passed);
}

#[test]
fn a_careful_configuration_passes_the_device_checks() {
    let system = "<system><hostname>lab-fw-01</hostname><login-banner>Authorised use only</login-banner>\
        <server-verification>yes</server-verification><permitted-ip><entry name=\"10.1.10.0/24\"/></permitted-ip>\
        <service><disable-telnet>yes</disable-telnet><disable-http>yes</disable-http></service>\
        <ntp-servers><primary-ntp-server><ntp-server-address>10.0.0.1</ntp-server-address></primary-ntp-server>\
        <secondary-ntp-server><ntp-server-address>10.0.0.2</ntp-server-address></secondary-ntp-server></ntp-servers>\
        <dns-setting><servers><primary>10.0.0.53</primary></servers></dns-setting>\
        <update-schedule><threats><recurring><daily><at>02:00</at><action>download-and-install</action></daily></recurring></threats>\
        <anti-virus><recurring><hourly><at>4</at><action>download-only</action></hourly></recurring></anti-virus>\
        <wildfire><recurring><real-time/></recurring></wildfire></update-schedule></system>\
        <setting><management><idle-timeout>10</idle-timeout><admin-lockout><failed-attempts>5</failed-attempts></admin-lockout></management></setting>";
    let xml = FIREWALL.replace("<system><hostname>lab-fw-01</hostname></system>", system);
    let r = audit(&estate(&xml));
    for id in [
        "management.banner",
        "management.sources",
        "management.idle",
        "management.lockout",
        "management.cleartext",
        "management.update-identity",
        "resilience.time",
    ] {
        assert_eq!(*state(&r, id).0, CheckState::Passed, "{id}");
    }
    assert_eq!(state(&r, "resilience.dns").1, ["Only one DNS server is configured."]);
    assert_eq!(state(&r, "resilience.updates").1, ["Antivirus updates are downloaded but not installed."]);
    assert_eq!(state(&r, "management.passwords").1, ["Password rules are off."]);
}

/// The audit of a place in a configuration of Panorama.
fn audit_at(e: &Estate, target: &Target) -> AuditReport {
    let v = PolicyView::new(e, target).unwrap();
    let (space, policies) = compile(&[&v], &Context::default());
    let standings = assess(&policies[0], &space);
    Audit::new(&v, &space, &policies[0], &standings, &XrefIndex::build(e), None).run()
}

#[test]
fn a_device_group_is_judged_with_the_firewalls_in_it() {
    // One template gives both firewalls some settings, and an interface with
    // administration for everybody. The other settings are their own matter.
    let settings = "<deviceconfig><system><login-banner>Authorised use only</login-banner>\
        <service><disable-telnet>no</disable-telnet></service></system></deviceconfig>\
        <network><profiles><interface-management-profile><entry name=\"open\"><https>yes</https><ssh>yes</ssh></entry>\
        </interface-management-profile></profiles>";
    let profile = "<interface-management-profile>open</interface-management-profile>";
    let xml = PANORAMA
        .replacen(
            "<config><devices><entry name=\"localhost.localdomain\">\n          <network>",
            &format!("<config><devices><entry name=\"localhost.localdomain\">\n          {settings}"),
            1,
        )
        .replacen(
            "<entry name=\"203.0.113.9/30\"/></ip>",
            &format!("<entry name=\"203.0.113.9/30\"/></ip>{profile}"),
            1,
        );
    assert_eq!(xml.matches("open</interface").count(), 1);
    assert!(xml.contains("Authorised use only"));
    let e = estate(&xml);
    let both = ["branch-fw-a", "000000000702"];
    let group = Target::Scope(e.scope_named("field").unwrap().id);
    let one = e.device_by_serial("000000000701").unwrap();
    let one = Target::Device { device: one.id, vsys: "vsys1".into() };
    for (target, names) in [(&group, &both[..]), (&one, &both[..1])] {
        let r = audit_at(&e, target);
        let check = |id: &str| r.checks.iter().find(|c| c.check.id == id).unwrap();
        let of = |id: &str| check(id).findings.iter().filter_map(|f| f.firewall()).collect::<Vec<_>>();

        let open = check("management.interfaces");
        assert_eq!((of("management.interfaces"), open.examined as usize), (names.to_vec(), names.len()));
        for f in &open.findings {
            assert_eq!(f.severity, Severity::Critical);
            assert_eq!(f.detail, "HTTPS, SSH on ethernet1/1 in untrust accepts any address.");
        }
        assert_eq!(check("management.banner").state, CheckState::Passed);
        assert_eq!(check("management.banner").examined as usize, names.len());

        // It is changed where it is written, and nobody has said a word about HTTP.
        let clear = check("management.cleartext");
        assert_eq!(of("management.cleartext"), names);
        let command = "set template base config deviceconfig system service disable-telnet yes";
        assert!(clear.findings.iter().all(|f| f.commands == [command]), "{:?}", clear.findings);
        assert_eq!(clear.unknown, names);

        // The same firewalls answer there, now that no rule forbids it. For one of
        // them there is no question which one it is.
        let open = "<entry name=\"shared-post\"><disabled>yes</disabled>";
        let e = estate(&xml.replacen("<entry name=\"shared-post\">", open, 1));
        let v = PolicyView::new(&e, target).unwrap();
        let (space, policies) = compile(&[&v], &Context::default());
        let there = exposure(&v, &policies[0], &space, Extent::SCREEN).exposed;
        let there: Vec<_> = there.iter().filter(|x| x.management).collect();
        assert_eq!(there.len(), 2, "{there:?}");
        let named: &[&str] = if matches!(target, Target::Scope(_)) { names } else { &[] };
        assert!(there.iter().all(|x| x.firewalls == named), "{there:?}");

        // What no template sets is not known: it neither passes nor fails.
        for id in [
            "management.sources",
            "management.idle",
            "management.lockout",
            "management.passwords",
            "management.snmp",
            "management.tls",
            "management.update-identity",
            "resilience.time",
            "resilience.dns",
            "resilience.ha",
            "resilience.ha-monitoring",
            "resilience.updates",
        ] {
            let c = check(id);
            let CheckState::Skipped { reason } = &c.state else { panic!("{id}: {:?}", c.state) };
            assert!(reason.starts_with("No template sets this."), "{id}: {reason}");
            assert_eq!(c.unknown, names, "{id}");
        }
        // The interfaces are known, so it is known that no tunnel ends there.
        let reason = "There are no VPN tunnels.".into();
        assert_eq!(check("crypto.ipsec").state, CheckState::Skipped { reason });
        assert_eq!(of("network.zone-protection"), names);
    }

    // The firewall itself has the last word.
    let own = audit(&estate(FIREWALL));
    let ha = own.checks.iter().find(|c| c.check.id == "resilience.ha").unwrap();
    assert_eq!((ha.findings[0].firewall(), ha.unknown.len()), (None, 0));
    let idle = own.checks.iter().find(|c| c.check.id == "management.idle").unwrap();
    assert_eq!(idle.findings[0].commands, ["set deviceconfig setting management idle-timeout 10"]);

    // Where there is no firewall, there is nothing to check.
    let empty = xml.replacen("<device-group>", "<device-group><entry name=\"empty\"/>", 1);
    let e = estate(&empty);
    let r = audit_at(&e, &Target::Scope(e.scope_named("empty").unwrap().id));
    let reason = "There is no firewall here.".into();
    assert_eq!(*state(&r, "management.sources").0, CheckState::Skipped { reason });
}

#[test]
fn dangerous_inbound_rules_are_critical() {
    let rule = |name: &str, body: &str| {
        format!(
            "<entry name=\"{name}\"><from><member>untrust</member></from><to><member>dmz</member></to>{body}<action>allow</action></entry>"
        )
    };
    let any = |tag: &str| format!("<{tag}><member>any</member></{tag}>");
    let rdp = format!(
        "{}{}<application><member>ms-rdp</member></application><service><member>application-default</member></service>",
        any("source"),
        any("destination")
    );
    let open = format!("{}{}{}{}", any("source"), any("destination"), any("application"), any("service"));
    let start = "<security><rules>";
    let xml = FIREWALL.replacen(start, &format!("{start}{}{}", rule("rdp", &rdp), rule("open", &open)), 1);
    let r = audit(&estate(&xml));
    let find = |id: &str| r.checks.iter().find(|c| c.check.id == id).unwrap();
    let f = &find("policy.inbound-admin").findings[0];
    assert_eq!(
        (f.severity, f.detail.as_str()),
        (Severity::Critical, "Anyone outside can reach remote desktop.")
    );
    assert_eq!(find("policy.open").findings[0].severity, Severity::Critical);
    assert!(find("policy.inbound-wide").findings.iter().any(|f| f.detail.contains("dmz")));
    // "publish web" now sits behind a rule that allows everything.
    assert!(find("hygiene.shadowed").findings.iter().any(|f| f.detail.contains("‘open’")));
}

#[test]
fn cleanup_changes_nothing_and_can_be_undone() {
    // Every fourth rule comes back later under another name.
    let mut xml = policy(600);
    for i in (0..560).step_by(4) {
        let from = xml.find(&format!("<entry name=\"rule-{i}\">")).unwrap();
        let to = from + xml[from..].find("</entry>").unwrap() + "</entry>".len();
        let copy = xml[from..to].replace("rule-", "copy-");
        let at = xml.find(&format!("<entry name=\"rule-{}\">", i + 37)).unwrap();
        xml.insert_str(at, &copy);
    }
    let e = estate(&xml);
    let xref = XrefIndex::build(&e);
    let plan = plan_cleanup(
        &e,
        &[ScopeId(1)],
        &Context::default(),
        &xref,
        &CleanupOptions::default(),
        &FxHashSet::default(),
    );
    assert!(plan.proven && plan.rules.len() > 130, "{} rules", plan.rules.len());
    assert!(!plan.objects.is_empty());
    // Take the same rules out of the file itself and compare the two policies.
    let mut cut = xml.clone();
    for r in &plan.rules {
        let start = cut.find(&format!("<entry name=\"{}\">", r.rule.name)).unwrap();
        let end = start + cut[start..].find("</entry>").unwrap() + "</entry>".len();
        cut.replace_range(start..end, "");
    }
    let smaller = estate(&cut);
    let (a, b) = (view(&e), view(&smaller));
    let (space, policies) = compile(&[&a, &b], &Context::default());
    let diff = compare(&policies[0], &policies[1], &space);
    assert!(diff.is_equivalent(), "{:?}", diff.changes.first());
    // Nothing that could go was left behind.
    let after = assess(&policies[1], &space);
    let left =
        after.iter().filter(|s| matches!(s, Standing::Shadowed { .. } | Standing::Redundant { .. })).count();
    assert!(left <= plan.kept.len(), "{left} left, {} kept", plan.kept.len());
    let deletes = plan.commands.iter().filter(|c| c.contains("security rules")).count();
    let moves = plan.rollback.iter().filter(|c| c.starts_with("move")).count();
    assert_eq!((deletes, moves), (plan.rules.len(), plan.rules.len()));
}

#[test]
fn cleanup_respects_device_groups_below() {
    // Two shared rules: one is hidden in "field" by its own rule, but "branches"
    // overrides the address, so it is still needed there.
    let rule = |name: &str, dst: &str| {
        format!(
            "<entry name=\"{name}\"><from><member>any</member></from><to><member>any</member></to><source><member>any</member></source><destination><member>{dst}</member></destination><application><member>any</member></application><service><member>any</member></service><action>allow</action></entry>"
        )
    };
    let xml = PANORAMA.replacen(
        "<pre-rulebase><security><rules>",
        &format!("<pre-rulebase><security><rules>{}{}", rule("wide", "10.0.0.1"), rule("narrow", "server")),
        1,
    );
    let e = estate(&xml);
    let xref = XrefIndex::build(&e);
    let plan = plan_cleanup(
        &e,
        &[ScopeId(0)],
        &Context::default(),
        &xref,
        &CleanupOptions::default(),
        &FxHashSet::default(),
    );
    assert!(plan.rules.iter().all(|r| r.rule.name != "narrow"), "{:?}", plan.rules);
    let kept = plan.kept.iter().find(|k| k.rule.name == "narrow").unwrap();
    assert_eq!(kept.why, "Still needed in branches.");
    assert!(plan.proven && plan.checked.contains(&"branches".to_owned()));

    // Below, it is hidden, but it is not written there.
    let field = e.scope_named("field").unwrap().id;
    let options = CleanupOptions::default();
    let clean = |scopes: &[ScopeId]| {
        plan_cleanup(&e, scopes, &Context::default(), &xref, &options, &FxHashSet::default())
    };
    let plan = clean(&[field]);
    let names =
        |l: &[vertex_engine::CleanupRule]| -> Vec<String> { l.iter().map(|r| r.rule.name.clone()).collect() };
    assert!(names(&plan.elsewhere).contains(&"narrow".to_owned()), "{:?}", plan.elsewhere);
    assert!(!names(&plan.rules).contains(&"narrow".to_owned()));
    // Looking at every place at once finds what each of them finds, and is still proven.
    let every: Vec<ScopeId> = e.scopes.iter().map(|s| s.id).collect();
    let all = clean(&every);
    assert!(all.proven && all.elsewhere.is_empty() && all.kept.iter().any(|k| k.rule.name == "narrow"));
    let single: usize = every.iter().map(|s| clean(&[*s]).rules.len()).sum();
    assert_eq!(all.rules.len(), single);
}

#[test]
fn cleanup_leaves_what_panorama_has_sent() {
    let rule = |name: &str, dst: &str| {
        format!(
            "<entry name=\"{name}\"><from><member>any</member></from><to><member>any</member></to><source><member>any</member></source><destination><member>{dst}</member></destination><application><member>any</member></application><service><member>any</member></service><action>allow</action></entry>"
        )
    };
    let address = |name: &str| {
        format!("<address><entry name=\"{name}\"><ip-netmask>10.7.7.7</ip-netmask></entry></address>")
    };
    let e = estate(&format!(
        "<config version=\"11.1.0\"><shared>{}</shared><devices><entry name=\"localhost.localdomain\"><vsys><entry name=\"vsys1\"><rulebase><security><rules>{}{}</rules></security></rulebase></entry></vsys></entry></devices><panorama>{}<pre-rulebase><security><rules>{}{}{}</rules></security></pre-rulebase></panorama></config>",
        address("local-unused"),
        rule("local-part", "10.2.0.0/16"),
        rule("local-other", "192.0.2.0/24"),
        address("pushed-unused"),
        rule("all-ten", "10.0.0.0/8"),
        rule("part-of-ten", "10.1.0.0/16"),
        rule("other-first", "192.0.2.0/25"),
    ));
    let every: Vec<ScopeId> = e.scopes.iter().map(|s| s.id).collect();
    let xref = XrefIndex::build(&e);
    let options = CleanupOptions::default();
    let plan = plan_cleanup(&e, &every, &Context::default(), &xref, &options, &FxHashSet::default());
    let names =
        |l: &[vertex_engine::CleanupRule]| -> Vec<String> { l.iter().map(|r| r.rule.name.clone()).collect() };
    assert_eq!(names(&plan.rules), ["local-part"]);
    // The local rule does the same as this one, so it could go, but not here.
    assert_eq!(names(&plan.pushed), ["part-of-ten", "other-first"]);
    let objects: Vec<&str> = plan.objects.iter().map(|o| o.name.as_str()).collect();
    assert_eq!(objects, ["local-unused"]);
    assert!(plan.proven && plan.elsewhere.is_empty());
    assert!(plan.commands.iter().all(|c| !c.contains("panorama")), "{:?}", plan.commands);
}

#[test]
fn rules_can_be_narrowed_to_their_traffic() {
    let rule = "<entry name=\"wide\"><from><member>trust</member></from><to><member>untrust</member></to><source><member>any</member></source><destination><member>any</member></destination><application><member>any</member></application><service><member>any</member></service><action>allow</action></entry>";
    let start = "<security><rules>";
    let e = estate(&FIREWALL.replacen(start, &format!("{start}{rule}"), 1));
    let v = view(&e);
    let seen = |host: u8, app: &str, port: u16, sessions: u64| Observation {
        from: "trust".into(),
        to: "untrust".into(),
        source: format!("10.1.10.{host}").parse().unwrap(),
        destination: format!("198.51.100.{host}").parse().unwrap(),
        protocol: 6,
        port,
        application: app.into(),
        user: None,
        sessions,
    };
    let usual: Vec<_> = (1..=9).map(|h| seen(h, "ssl", 443, 10)).collect();
    let t = tighten(&v, &Context::default(), 0, &usual).unwrap();
    let field = |t: &Tightening, f: &str| -> Vec<String> {
        t.fields.iter().find(|x| x.field == f).unwrap().proposed.iter().map(|s| s.value.clone()).collect()
    };
    assert_eq!(field(&t, "service"), ["application-default"]);
    assert_eq!(field(&t, "source"), ["10.1.10.0/24"], "nine hosts of one network are that network");
    assert_eq!((t.sessions, t.still_allowed), (90, 90));
    // What is out there may move, what is in here does not.
    let caution = |f: &str| t.fields.iter().find(|x| x.field == f).unwrap().caution.as_deref();
    assert_eq!(caution("source"), None);
    assert!(caution("destination").unwrap().starts_with("These are public addresses. A service"));

    let mut odd = usual;
    odd.push(seen(20, "ssh", 2222, 3));
    odd.push(seen(21, "incomplete", 443, 5));
    let t = tighten(&v, &Context::default(), 0, &odd).unwrap();
    assert_eq!(field(&t, "service"), ["tcp-443", "tcp-2222"]);
    assert!(field(&t, "application").contains(&"ssh".to_owned()));
    let service = t.fields.iter().find(|f| f.field == "service").unwrap();
    assert_eq!(service.commands[0], "set service tcp-443 protocol tcp port 443");
    assert_eq!(service.commands[1], "set service tcp-2222 protocol tcp port 2222");
    assert_eq!(service.commands.len(), 4, "{service:#?}");
    assert_eq!((t.sessions, t.still_allowed), (98, 98));

    // Hosts from everywhere are no list. That is said, not left out.
    let mut far: Vec<_> = (0..200).map(|h| seen(h, "ssl", 443, 1)).collect();
    for (o, h) in far.iter_mut().zip(0..) {
        o.source = std::net::Ipv4Addr::new(10, h, h, h).into();
        o.destination = std::net::Ipv4Addr::new(172, 16 + h % 16, h, h).into();
    }
    let t = tighten(&v, &Context::default(), 0, &far).unwrap();
    assert!(t.untouched.iter().any(|u| u == "200 hosts were seen as source, too many to list."), "{t:#?}");
    assert!(t.fields.iter().all(|f| f.field != "source"));
    // One without a single ‘any’ is left as it is, with nothing to type.
    let mut own = v.clone();
    let mut rule = v.rules[0].rule.clone().into_owned();
    (rule.on.source, rule.on.destination) = (vec!["10.0.0.0/8".into()], vec!["10.0.0.0/8".into()]);
    (rule.on.applications, rule.on.services) = (vec!["ssl".into()], vec!["application-default".into()]);
    own.rules[0].rule = Cow::Owned(rule);
    let t = tighten(&own, &Context::default(), 0, &far).unwrap();
    assert_eq!((t.fields.len(), t.still_allowed), (0, 200));
}
