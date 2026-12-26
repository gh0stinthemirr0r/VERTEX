//! Checks every engine claim against a complete enumeration of a tiny universe.
#![allow(clippy::unwrap_used)]

use proptest::prelude::*;
use std::sync::Arc;
use vertex_engine::*;
use vertex_estate::{Action, Name, ProfileKind};
use vertex_net::{IpSet, ProtoPort, ServiceSet};

const ZONES: usize = 2;
const COND: u32 = 50;
const LIST: u32 = 60;
/// Stands for every application no rule names. Its default ports are unknown.
const OTHER_APP: u32 = 40;

#[derive(Clone, Copy, Debug)]
struct Point {
    from: usize,
    to: usize,
    src: u8,
    dst: u8,
    app: u32,
    port: u16,
    is_default: bool,
    /// What only the firewall knows: whether a list has the source, whether
    /// one has the destination, and whether the condition is met.
    known: [bool; 3],
}

fn space() -> Space {
    let mut s = Space::new((0..ZONES).map(|z| Name::from(format!("z{z}").as_str())), false);
    for a in 0..3 {
        s.intern(Key::App(format!("app{a}").as_str().into()));
    }
    s.set_defaults(0, ServiceSet::ports(6, 1, 1));
    s.set_defaults(1, ServiceSet::ports(6, 1, 2));
    s
}

/// Address 9 and port 9 stand for everything the rules leave out.
fn sessions(s: &Space) -> Vec<Point> {
    let mut out = Vec::new();
    for from in 0..ZONES {
        for to in 0..ZONES {
            for src in [0, 1, 9] {
                for dst in [0, 1, 9] {
                    for app in [0, 1, 2, OTHER_APP] {
                        for port in [1, 2, 9] {
                            for w in 0..8 {
                                let known = [w & 1 != 0, w & 2 != 0, w & 4 != 0];
                                let fixed = s.defaults(app).map(|d| d.contains(ProtoPort::new(6, port)));
                                let answers = fixed.map_or(vec![false, true], |k| vec![k]);
                                for is_default in answers {
                                    out.push(Point { from, to, src, dst, app, port, is_default, known });
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

fn ip(n: u8) -> std::net::IpAddr {
    std::net::IpAddr::from([10, 0, 0, n])
}

fn listed<S: Values>(set: &Listed<S>, value: impl Fn(&S) -> bool, is_in: bool) -> bool {
    value(&set.values)
        && (set.refused().is_empty() || !is_in)
        && set.needed().iter().all(|e| value(&e.values) || is_in)
}

fn holds(c: &Cube, p: &Point) -> bool {
    let ports = if p.is_default { &c.ports.default } else { &c.ports.other };
    c.from.contains(p.from)
        && c.to.contains(p.to)
        && listed(&c.src, |v| v.contains(ip(p.src)), p.known[0])
        && listed(&c.dst, |v| v.contains(ip(p.dst)), p.known[1])
        && c.apps.contains(p.app)
        && ports.contains(ProtoPort::new(6, p.port))
        && listed(&c.when, |v| v.is_any(), p.known[2])
}

fn matches(r: &CompiledRule, p: &Point) -> bool {
    r.cubes.iter().any(|c| holds(c, p))
}

fn first(policy: &Policy, p: &Point, skip: Option<usize>) -> Option<usize> {
    policy.rules.iter().enumerate().find(|(i, r)| Some(*i) != skip && matches(r, p)).map(|(i, _)| i)
}

fn effect(kind: u8) -> Effect {
    let action = if kind == 0 { Action::Deny } else { Action::Allow };
    let inspection: Vec<(ProfileKind, Name)> =
        if kind == 2 { vec![(ProfileKind::Virus, "av".into())] } else { vec![] };
    Effect {
        action,
        inspection: inspection.into(),
        log_start: false,
        log_end: true,
        log_forwarding: None,
        options: [].into(),
    }
}

/// A cube that constrains only some dimensions, so that several together often
/// cover another one.
fn cube() -> impl Strategy<Value = Cube> {
    let zones = || prop_oneof![3 => Just(3u8), 1 => Just(1u8), 1 => Just(2u8)];
    // By value, by a list, by either, or all but those.
    let addr = || {
        let named = (0u8..2, 0u8..4);
        prop_oneof![5 => Just(None), 2 => (0u8..2).prop_map(|n| Some((n, 9))), 1 => named.prop_map(Some)]
    };
    let apps = prop_oneof![
        4 => Just(AtomSet::any()),
        3 => prop::collection::vec(0u32..3, 1..3).prop_map(AtomSet::of),
        1 => (0u32..3).prop_map(|a| AtomSet::except([a])),
    ];
    let ports = prop_oneof![
        3 => Just(Ports::application_default()),
        3 => Just(Ports::any()),
        1 => (1u16..3, 1u16..3).prop_map(|(a, b)| Ports::of(ServiceSet::ports(6, a.min(b), a.max(b)))),
    ];
    (zones(), zones(), addr(), addr(), apps, ports, prop::bool::weighted(0.1)).prop_map(
        |(from, to, src, dst, apps, ports, cond)| {
            let set = |m: u8| {
                let mut z = ZoneSet::none();
                (0..ZONES).filter(|b| m & (1 << b) != 0).for_each(|b| z.insert(b));
                z
            };
            let addr = |a: Option<(u8, u8)>| {
                let Some((n, kind)) = a else { return Arc::new(AddrSet::any()) };
                let (one, all) = (IpSet::host(ip(n)), IpSet::any());
                Arc::new(match kind {
                    0 => AddrSet::one_of(IpSet::empty(), [LIST], &all),
                    1 => AddrSet::one_of(one, [LIST], &all),
                    2 => AddrSet::none_of(&one, [LIST], &all),
                    3 => AddrSet::none_of(&IpSet::empty(), [LIST], &all),
                    _ => one.into(),
                })
            };
            let when = if cond { Facts::one_of(Whole::none(), [COND], &Whole::any()) } else { Facts::any() };
            Cube {
                from: set(from),
                to: set(to),
                src: addr(src),
                dst: addr(dst),
                apps,
                ports: Arc::new(ports),
                users: UserSet::any(),
                urls: Facts::any(),
                when,
            }
        },
    )
}

fn rule() -> impl Strategy<Value = CompiledRule> {
    (prop::collection::vec(cube(), 1..3), 0u8..3).prop_map(|(cubes, kind)| CompiledRule {
        cubes,
        effect: effect(kind),
        inactive: None,
        missing_zones: vec![],
    })
}

/// Random rules, then a default deny, as every real policy ends.
fn policy() -> impl Strategy<Value = Policy> {
    prop::collection::vec(rule(), 2..9).prop_map(|mut rules| {
        rules.push(CompiledRule {
            cubes: vec![space().everything()],
            effect: effect(0),
            inactive: None,
            missing_zones: vec![],
        });
        Policy { rules }
    })
}

/// Edits a policy the way people do: drop, move, change, add.
fn edited() -> impl Strategy<Value = (Policy, Policy)> {
    (
        policy(),
        prop::collection::vec(
            (0u8..6, any::<prop::sample::Index>(), any::<prop::sample::Index>(), rule()),
            0..6,
        ),
    )
        .prop_map(|(before, edits)| {
            let mut after = before.clone();
            for (kind, a, b, new) in edits {
                let n = after.rules.len() - 1;
                if n == 0 {
                    continue;
                }
                match kind {
                    0 => drop(after.rules.remove(a.index(n))),
                    1 => {
                        let r = after.rules.remove(a.index(n));
                        after.rules.insert(b.index(n), r);
                    }
                    2 => after.rules[a.index(n)] = new,
                    // It does the same for other traffic, or for more of it.
                    3 => after.rules[a.index(n)].cubes = new.cubes,
                    4 => after.rules[a.index(n)].cubes.extend(new.cubes),
                    _ => after.rules.insert(b.index(n), new),
                }
            }
            (before, after)
        })
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(500))]

    #[test]
    fn standings_are_true_and_complete(policy in policy()) {
        let s = space();
        let all = sessions(&s);
        for (i, standing) in assess(&policy, &s).into_iter().enumerate() {
            let reached: Vec<_> = all.iter().filter(|p| first(&policy, p, None) == Some(i)).collect();
            let changed = reached.iter().any(|p| {
                let next = first(&policy, p, Some(i));
                next.is_none_or(|j| policy.rules[j].effect.compare(&policy.rules[i].effect).is_some())
            });
            match standing {
                Standing::Shadowed { by, .. } => {
                    prop_assert!(reached.is_empty(), "rule {i} is reachable");
                    let covered = |by: &[usize]| all.iter().filter(|p| matches(&policy.rules[i], p))
                        .all(|p| by.iter().any(|j| matches(&policy.rules[*j], p)));
                    prop_assert!(by.iter().all(|j| *j < i) && covered(&by), "cover of {i} has a hole");
                    for skip in 0..by.len() {
                        let mut fewer = by.clone();
                        fewer.remove(skip);
                        prop_assert!(!covered(&fewer), "cover of {i} is not minimal");
                    }
                }
                Standing::Needed { witness, falls_to } => {
                    prop_assert!(changed, "removing rule {i} changes nothing");
                    let shown: Vec<_> = all.iter().filter(|p| holds(&witness, p)).collect();
                    prop_assert!(!shown.is_empty(), "witness of {i} is empty");
                    for p in shown {
                        prop_assert_eq!(first(&policy, p, None), Some(i));
                        prop_assert_eq!(first(&policy, p, Some(i)), falls_to);
                    }
                }
                Standing::Redundant { .. } => {
                    prop_assert!(!reached.is_empty() && !changed, "rule {i} is not redundant");
                }
                other => prop_assert!(false, "unexpected {:?}", other),
            }
        }
    }

    #[test]
    fn decisions_partition_the_space(policy in policy()) {
        let s = space();
        let d = decide(&policy, &s, &[s.everything()], |_| true, usize::MAX);
        prop_assert!(d.complete);
        for p in sessions(&s) {
            let hits: Vec<_> = d.list.iter().filter(|x| holds(&x.region, &p)).collect();
            prop_assert_eq!(hits.len(), 1, "{:?}", p);
            prop_assert_eq!(hits[0].rule, first(&policy, &p, None));
        }
    }

    #[test]
    fn decisions_can_be_asked_for_one_by_one(mut policy in policy(), odd in any::<bool>(), open in any::<bool>()) {
        let s = space();
        // Without its last rule there is traffic that no rule matches.
        if open {
            policy.rules.pop();
        }
        // A question may say the same twice.
        let twice = [s.everything(), s.everything()];
        let half = |rule: Option<usize>| rule.map_or(odd, |i| (i % 2 == 1) == odd);
        let all = decide(&policy, &s, &twice, |_| true, usize::MAX);
        let some = decide(&policy, &s, &twice, half, usize::MAX);
        prop_assert!(all.complete && some.complete);
        for p in sessions(&s) {
            let rule = first(&policy, &p, None);
            let hits = |d: &Decisions| -> Vec<Option<usize>> {
                d.list.iter().filter(|x| holds(&x.region, &p)).map(|x| x.rule).collect()
            };
            prop_assert_eq!(hits(&all), [rule], "{:?}", p);
            let wanted: &[Option<usize>] = if half(rule) { &[rule] } else { &[] };
            prop_assert_eq!(hits(&some), wanted, "{:?}", p);
        }
        // Cut short, what is there is still right.
        let part = decide(&policy, &s, &twice, |_| true, 2);
        for d in &part.list {
            let p = sessions(&s).into_iter().find(|p| holds(&d.region, p));
            prop_assert_eq!(p.and_then(|p| first(&policy, &p, None)), d.rule);
        }
    }

    #[test]
    fn comparison_finds_exactly_the_sessions_that_change(
        (mut before, mut after) in edited(),
        open in (prop::bool::weighted(0.1), prop::bool::weighted(0.1)),
    ) {
        let s = space();
        // Without a last rule for everything, what no rule matches is dropped.
        if open.0 {
            before.rules.pop();
        }
        if open.1 {
            after.rules.pop();
        }
        let c = compare(&before, &after, &s);
        prop_assert!(c.complete);
        for p in sessions(&s) {
            let (i, j) = (first(&before, &p, None), first(&after, &p, None));
            let (a, b) = (i.map(|i| &before.rules[i].effect), j.map(|j| &after.rules[j].effect));
            let allows = |e: &Effect| e.action.is_allow();
            let expect = match (a, b) {
                (Some(a), Some(b)) => a.compare(b),
                (Some(a), None) => allows(a).then_some(EffectChange::Closed),
                (None, Some(b)) => allows(b).then_some(EffectChange::Opened),
                (None, None) => None,
            };
            let hits: Vec<_> = c.changes.iter().filter(|x| x.regions.iter().any(|r| holds(r, &p))).collect();
            prop_assert_eq!(hits.len(), usize::from(expect.is_some()), "{:?}", p);
            if let Some(kind) = expect {
                prop_assert_eq!((hits[0].kind, hits[0].before, hits[0].after), (kind, i, j));
            }
        }
        // Cut short, what is there is still right, and nothing is told twice.
        for limit in [1, 3] {
            let some = compare_within(&before, &after, &s, limit);
            for p in sessions(&s) {
                let hits = some.changes.iter().flat_map(|x| x.regions.iter().map(move |r| (x, r)));
                let hits: Vec<_> = hits.filter(|(_, r)| holds(r, &p)).map(|(x, _)| x).collect();
                let whole = c.changes.iter().find(|x| x.regions.iter().any(|r| holds(r, &p)));
                let least = usize::from(some.complete && whole.is_some());
                prop_assert!((least..=1).contains(&hits.len()), "{:?}: {} with {}", p, hits.len(), limit);
                if let Some(x) = hits.first() {
                    let whole = whole.map(|w| (w.kind, w.before, w.after));
                    prop_assert_eq!(Some((x.kind, x.before, x.after)), whole, "{:?}", p);
                }
            }
        }
    }
}

/// The properties above only mean something if the generator produces every
/// kind of rule, including ones hidden by several others together.
#[test]
fn generated_policies_exercise_every_case() {
    use proptest::strategy::ValueTree;
    use proptest::test_runner::TestRunner;
    let s = space();
    let mut runner = TestRunner::deterministic();
    let mut seen = [0usize; 4];
    for _ in 0..600 {
        let policy = policy().new_tree(&mut runner).unwrap().current();
        for standing in assess(&policy, &s) {
            match standing {
                Standing::Shadowed { by, .. } if by.len() > 1 => seen[0] += 1,
                Standing::Shadowed { .. } => seen[1] += 1,
                Standing::Redundant { .. } => seen[2] += 1,
                Standing::Needed { .. } => seen[3] += 1,
                other => panic!("unexpected {other:?}"),
            }
        }
    }
    assert!(seen.iter().all(|n| *n >= 20), "joint cover, single cover, redundant, needed: {seen:?}");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(200))]

    #[test]
    fn lookup_agrees_with_reading_the_rules_in_order(policy in policy()) {
        let s = space();
        let classifier = Classifier::new(&policy, &s);
        for p in sessions(&s).into_iter().filter(|p| p.known == [false; 3]) {
            let found = classifier.find(&Session {
                from: p.from,
                to: p.to,
                src: ip(p.src),
                dst: ip(p.dst),
                apps: [p.app].into_iter().collect(),
                port: ProtoPort::new(6, p.port),
                is_default: Some(p.is_default),
                user: None,
                url: None,
                app_known: true,
            });
            // A match is certain when it does not depend on anything unknown.
            // Rules before it that match in some world are flagged.
            let worlds = |r: &CompiledRule, all: bool| {
                r.cubes.iter().any(|c| {
                    let mut each = (0..8).map(|w| {
                        holds(c, &Point { known: [w & 1 != 0, w & 2 != 0, w & 4 != 0], ..p })
                    });
                    if all { each.all(|h| h) } else { each.any(|h| h) }
                })
            };
            let sure = policy.rules.iter().position(|r| worlds(r, true));
            prop_assert_eq!(found.rule, sure, "{:?}", p);
            let expect: Vec<usize> =
                (0..sure.unwrap()).filter(|i| worlds(&policy.rules[*i], false)).collect();
            prop_assert_eq!(found.maybe.to_vec(), expect, "{:?}", p);
        }
    }
}
