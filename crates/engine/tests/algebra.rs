//! Checks cube algebra against brute force over a tiny universe.
#![allow(clippy::unwrap_used)]

use proptest::prelude::*;
use std::sync::Arc;
use vertex_engine::*;
use vertex_net::{IpSet, ServiceSet};

/// One session in the tiny universe, with everything only a firewall knows.
#[derive(Clone, Copy, Debug)]
struct Point {
    from: usize,
    src: u8,
    /// Which of two lists hold the source.
    src_in: [bool; 2],
    dst: u8,
    dst_in: bool,
    app: u32,
    port: u16,
    /// 0 has no name, 1 has one, 2 also belongs to the group.
    user: u8,
    cond: [bool; 2],
}

const ZONES: usize = 2;
const APPS: u32 = 4;
const COND: u32 = 100;
const LIST: u32 = 200;
const NAMELESS: u32 = 300;
const GROUP: u32 = 301;

fn space() -> Space {
    let mut s = Space::new((0..ZONES).map(|z| format!("z{z}").as_str().into()), false);
    for a in 0..APPS {
        let id = s.intern(Key::App(format!("app{a}").as_str().into()));
        assert_eq!(id, a);
    }
    // Apps 0 and 1 share defaults, app 2 differs, app 3 is unknown to the space.
    s.set_defaults(0, ServiceSet::ports(6, 1, 1));
    s.set_defaults(1, ServiceSet::ports(6, 1, 1));
    s.set_defaults(2, ServiceSet::ports(6, 2, 3));
    s
}

fn ip(n: u8) -> std::net::IpAddr {
    std::net::IpAddr::from([10, 0, 0, n])
}

fn points() -> Vec<Point> {
    let mut out = Vec::new();
    for n in 0..2 * 2 * 4 * 2 * 2 * 3 * 2 * 3 * 4u32 {
        let mut n = n;
        let mut next = |of: u32| {
            let v = n % of;
            n /= of;
            v
        };
        out.push(Point {
            from: next(2) as usize,
            src: next(2) as u8,
            src_in: [next(2) == 1, next(2) == 1],
            dst: next(2) as u8,
            dst_in: next(2) == 1,
            app: next(3),
            port: next(2) as u16 + 1,
            user: next(3) as u8,
            cond: [next(2) == 1, next(2) == 1],
        });
    }
    out
}

fn listed<S: Values>(set: &Listed<S>, value: impl Fn(&S) -> bool, is_in: impl Fn(Atom) -> bool) -> bool {
    value(&set.values)
        && !set.refused().iter().any(|a| is_in(*a))
        && set.needed().iter().all(|e| value(&e.values) || e.lists.iter().any(|a| is_in(*a)))
}

fn holds(c: &Cube, p: &Point, s: &Space) -> bool {
    let port = vertex_net::ProtoPort::new(6, p.port);
    let is_default = s.defaults(p.app).unwrap().contains(port);
    let ports = if is_default { &c.ports.default } else { &c.ports.other };
    c.from.contains(p.from)
        && listed(&c.src, |v| v.contains(ip(p.src)), |a| p.src_in[(a - LIST) as usize])
        && listed(&c.dst, |v| v.contains(ip(p.dst)), |_| p.dst_in)
        && c.apps.contains(p.app)
        && ports.contains(port)
        && listed(&c.users, |v| v.contains(if p.user == 0 { NAMELESS } else { 999 }), |_| p.user == 2)
        && listed(&c.when, |v| v.is_any(), |a| p.cond[(a - COND) as usize])
}

fn zones() -> impl Strategy<Value = ZoneSet> {
    (1u8..4).prop_map(|m| {
        let mut z = ZoneSet::none();
        (0..ZONES).filter(|b| m & (1 << b) != 0).for_each(|b| z.insert(b));
        z
    })
}

/// Addresses as rules name them: by value, by lists, or all but those.
fn addr(lists: u32) -> impl Strategy<Value = Arc<AddrSet>> {
    let ips = prop_oneof![
        1 => Just(IpSet::empty()),
        3 => (0u8..2, 0u8..2).prop_map(|(a, b)| {
            IpSet::parse(&format!("10.0.0.{}-10.0.0.{}", a.min(b), a.max(b))).unwrap()
        }),
    ];
    let named = prop::collection::vec(0..lists, 0..3);
    prop_oneof![
        1 => Just(Arc::new(AddrSet::any())),
        4 => (ips, named, prop::bool::weighted(0.3)).prop_filter_map("empty", |(ips, named, negated)| {
            let lists = named.into_iter().map(|l| LIST + l);
            let set = if negated {
                AddrSet::none_of(&ips, lists, &IpSet::any())
            } else {
                AddrSet::one_of(ips, lists, &IpSet::any())
            };
            (!set.is_empty()).then(|| Arc::new(set))
        }),
    ]
}

fn users() -> impl Strategy<Value = UserSet> {
    let known = AtomSet::except([NAMELESS]);
    prop_oneof![
        4 => Just(UserSet::any()),
        1 => Just(UserSet::from(known.clone())),
        1 => Just(UserSet::from(AtomSet::one(NAMELESS))),
        1 => Just(UserSet::one_of(AtomSet::none(), [GROUP], &known)),
        1 => Just(UserSet::one_of(AtomSet::one(NAMELESS), [GROUP], &known)),
    ]
}

fn apps() -> impl Strategy<Value = AtomSet> {
    prop_oneof![
        2 => Just(AtomSet::any()),
        4 => prop::collection::vec(0u32..3, 1..3).prop_map(AtomSet::of),
        1 => prop::collection::vec(0u32..3, 1..2).prop_map(AtomSet::except),
    ]
}

fn ports() -> impl Strategy<Value = Arc<Ports>> {
    prop_oneof![
        2 => Just(Arc::new(Ports::application_default())),
        1 => Just(Arc::new(Ports::any())),
        4 => (1u16..3, 1u16..4).prop_map(|(a, b)| Arc::new(Ports::of(ServiceSet::ports(6, a.min(b), a.max(b))))),
    ]
}

fn when() -> impl Strategy<Value = Facts> {
    let one_of = |l: Vec<u32>| Facts::one_of(Whole::none(), l, &Whole::any());
    prop_oneof![
        4 => Just(Facts::any()),
        1 => prop::collection::vec(COND..COND + 2, 1..3).prop_map(one_of),
        1 => (COND..COND + 2).prop_map(|c| Facts::none_of(&Whole::none(), [c], &Whole::any())),
    ]
}

fn cube() -> impl Strategy<Value = Cube> {
    (zones(), addr(2), addr(1), apps(), ports(), users(), when()).prop_map(
        |(from, src, dst, apps, ports, users, when)| Cube {
            from,
            to: ZoneSet::one(0),
            src,
            dst,
            apps,
            ports,
            users,
            urls: Facts::any(),
            when,
        },
    )
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1500))]

    #[test]
    fn subtraction_is_exact_and_disjoint(a in cube(), b in cube(), c in cube()) {
        let s = space();
        let mut left = Vec::new();
        a.subtract(&b, &s, &mut left);
        // A second subtraction exercises already-reduced cubes.
        let left2 = subtract(&left, &c, &s);
        for p in points() {
            let expect = holds(&a, &p, &s) && !holds(&b, &p, &s);
            let hits = left.iter().filter(|x| holds(x, &p, &s)).count();
            prop_assert_eq!(hits, usize::from(expect), "{:?}", p);
            let hits2 = left2.iter().filter(|x| holds(x, &p, &s)).count();
            prop_assert_eq!(hits2, usize::from(expect && !holds(&c, &p, &s)), "{:?}", p);
        }
    }

    #[test]
    fn intersection_is_exact(a in cube(), b in cube()) {
        let s = space();
        let both = a.intersect(&b, &s);
        prop_assert_eq!(both.is_some(), a.overlaps(&b, &s));
        for p in points() {
            let expect = holds(&a, &p, &s) && holds(&b, &p, &s);
            prop_assert_eq!(both.as_ref().is_some_and(|x| holds(x, &p, &s)), expect, "{:?}", p);
        }
    }

    #[test]
    fn subset_is_never_claimed_wrongly(a in cube(), b in cube()) {
        let s = space();
        if a.is_subset(&b, &s) {
            for p in points() {
                prop_assert!(!holds(&a, &p, &s) || holds(&b, &p, &s), "{:?}", p);
            }
        }
    }

    #[test]
    fn empty_cubes_hold_nothing(a in cube(), b in cube()) {
        let s = space();
        let mut left = Vec::new();
        a.subtract(&b, &s, &mut left);
        for c in left.iter().filter(|c| c.is_empty(&s)) {
            prop_assert!(points().iter().all(|p| !holds(c, p, &s)));
        }
    }
}

fn subtract(from: &[Cube], by: &Cube, s: &Space) -> Vec<Cube> {
    vertex_engine::space::subtract_all(from, by, s)
}

#[test]
fn a_listed_application_on_its_default_port_fits_application_default() {
    let s = space();
    let any_default = Cube { ports: Arc::new(Ports::application_default()), ..s.everything() };
    let explicit = Cube {
        apps: AtomSet::one(2),
        ports: Arc::new(Ports::of(ServiceSet::ports(6, 2, 2))),
        ..s.everything()
    };
    assert!(explicit.is_subset(&any_default, &s));
    let wrong_port = Cube { ports: Arc::new(Ports::of(ServiceSet::ports(6, 1, 2))), ..explicit.clone() };
    assert!(!wrong_port.is_subset(&any_default, &s));
    // An application with unknown defaults proves nothing.
    let unknown = Cube { apps: AtomSet::one(3), ..explicit };
    assert!(!unknown.is_subset(&any_default, &s));
}
