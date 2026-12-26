//! Weeks of an ordinary firewall, and what stands out from them.

#![allow(clippy::unwrap_used, clippy::panic)]

use std::collections::BTreeSet;
use vertex_diag::signatures;
use vertex_signal::{DAY, HOUR, MINUTE, News, Reading, Watch};

/// Repeatable noise between minus one and one.
fn jitter(i: i64) -> f64 {
    let mut x = (i as u64).wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 31;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    ((x >> 40) as f64 / (1u64 << 24) as f64) * 2.0 - 1.0
}

/// Something that wanders between minus one and one, with a new direction
/// every so many minutes.
fn wander(what: i64, minute: i64, every: i64) -> f64 {
    let (i, f) = (minute.div_euclid(every), minute.rem_euclid(every) as f64 / every as f64);
    jitter(what * 7_919 + i) * (1.0 - f) + jitter(what * 7_919 + i + 1) * f
}

/// One moment of a firewall that is well, in minutes since a Thursday at
/// midnight: working days with a morning and a break at noon, quiet weekends,
/// a backup and a report at night, and somebody who commits twice a day.
fn ordinary(minute: i64) -> Reading {
    // Summer time ends after three weeks.
    let local = if minute > 21 * 24 * 60 { minute + 60 } else { minute };
    let (day, hour) = (local.div_euclid(24 * 60), local.rem_euclid(24 * 60) as f64 / 60.0);
    let weekend = matches!(day.rem_euclid(7), 2 | 3);
    let slope = |from: f64, to: f64| ((hour - from) / (to - from)).clamp(0.0, 1.0);
    let working = slope(6.5, 9.5)
        * (1.0 - slope(16.0, 20.0))
        * (1.0 - 0.25 * slope(11.7, 12.2) * (1.0 - slope(12.8, 13.3)));
    let busy = 0.05 + working * if weekend { 0.12 } else { 0.95 };
    // For how many minutes something that began at `from` o'clock has gone on.
    let since = |from: f64, lasts: f64| {
        let m = (hour - from) * 60.0;
        (0.0..lasts).contains(&m).then_some(m)
    };
    let backup = if since(1.0 + 0.2 * jitter(day), 110.0).is_some() { 1.0 } else { 0.0 };
    let report = if since(5.0, 25.0).is_some() { 1.0 } else { 0.0 };
    let commits = [10.3, 15.6].map(|from| from + 0.7 * jitter(day * 31 + from as i64));
    let commit = if !weekend && commits.iter().any(|from| since(*from, 5.0).is_some()) { 1.0 } else { 0.0 };
    // Its memory comes back within half an hour.
    let held =
        commits.iter().filter_map(|from| since(*from, 35.0)).map(|m| 8.0 * (1.0 - m / 35.0)).sum::<f64>();
    // Now and then some program opens many connections at once.
    let burst = if jitter(minute + 77) > 0.985 { 1.8 } else { 1.0 };
    let sway = wander(1, minute, 9) * 0.08 + jitter(minute) * 0.06;
    let level = busy * (1.0 + sway);

    let mut r = Reading::default();
    r.metric("sessions.new", (30.0 + 1_400.0 * level) * burst * (1.0 + 0.1 * jitter(minute + 5)));
    r.metric("sessions", 3_000.0 + 64_000.0 * busy * (1.0 + 0.3 * sway));
    r.metric("sessions.percent", 0.8 + 32.0 * busy * (1.0 + 0.3 * sway));
    r.metric("traffic", 4e6 + 9e8 * level + 5e8 * backup * (1.0 + 0.2 * jitter(minute + 9)));
    r.metric("packets", 900.0 + 1.4e5 * level + 6e4 * backup);
    let load = 2.0 + 52.0 * level + 9.0 * backup;
    r.metric("cpu.data", load);
    r.metric("cpu.data.max", (load * 1.3).min(100.0));
    r.metric("cpu.data.min", load * 0.7);
    r.metric("buffers", 2.0 + 11.0 * level);
    r.metric("descriptors", 3.0 + 14.0 * level);
    let management = 14.0 + 9.0 * busy + 6.0 * wander(2, minute, 3);
    r.metric("cpu.management", (management + 65.0 * commit + 35.0 * report).clamp(1.0, 100.0));
    let own = if weekend { 0.0 } else { held };
    r.metric("memory", 61.0 + 1.6 * wander(3, minute, 15) + own + 5.0 * report);
    r.metric("swap", 1.5 + 0.2 * wander(4, minute, 40));
    // Logs grow by day and are cleared every night.
    let written = if hour < 3.0 { 21.0 + hour } else { hour - 3.0 };
    r.metric("disk:/opt/panlogs", 78.0 + 9.0 * written / 24.0);
    r.metric("disk:/", 63.0 + 0.4 * wander(5, minute, 600));
    r.metric("interface.errors:ethernet1/1", 0.0);
    for (state, value) in [
        ("interface:ethernet1/1", "up"),
        ("bgp:198.51.100.1", "Established"),
        ("tunnel:Branch-1", "active"),
        ("ha.state", "active"),
        ("ha.peer", "passive"),
        ("ha.sync", "synchronized"),
        ("reachable", "yes"),
    ] {
        r.state(state, value);
    }
    r
}

/// Watches from one minute to another, with something added to what is measured.
fn follow(
    w: &mut Watch,
    minutes: impl Iterator<Item = i64>,
    change: impl Fn(&mut Reading),
) -> Vec<(i64, bool, String)> {
    let mut out = Vec::new();
    for minute in minutes {
        let at = minute * MINUTE;
        let mut r = ordinary(minute);
        change(&mut r);
        w.read(at, &r);
        for n in w.evaluate(at, signatures()) {
            out.push(match n {
                News::Raised(a) => (minute, true, format!("{}: {:?}", a.signature, a.evidence)),
                News::Cleared(a) => (minute, false, a.signature),
            });
        }
        if minute % 10 == 0 {
            for l in w.limits(at) {
                out.push((minute, true, format!("full in {} hours: {l:?}", (l.outlook.at - at) / HOUR)));
            }
        }
    }
    out
}

const A_DAY: i64 = DAY / MINUTE;

#[test]
fn an_ordinary_week_raises_no_alarm_whenever_it_begins() {
    // Every fourteen hours of a week, so that each time of day and each day comes up.
    std::thread::scope(|s| {
        for start in (0..7 * 24).step_by(14) {
            s.spawn(move || {
                let from = start * 60;
                let news = follow(&mut Watch::default(), (from..from + 2 * A_DAY).step_by(2), |_| {});
                assert!(news.is_empty(), "started after {start} hours: {:#?}", &news[..news.len().min(3)]);
            });
        }
    });
}

#[test]
fn what_is_usual_is_known_after_a_week() {
    let mut w = Watch::default();
    // The clocks are changed on the way.
    let news = follow(&mut w, (0..25 * A_DAY).step_by(3), |_| {});
    assert!(news.is_empty(), "{:#?}", &news[..news.len().min(3)]);

    // Ten o'clock on a Tuesday.
    let from = 26 * A_DAY + 10 * 60;
    let news = follow(&mut w, 25 * A_DAY..from, |_| {});
    assert!(news.is_empty(), "{:#?}", &news[..news.len().min(3)]);
    let scaled = |r: &mut Reading, metric: &str, by: f64| {
        r.metrics.iter_mut().filter(|m| m.0 == metric).for_each(|m| m.1 *= by);
    };
    let kinds = |news: &[(i64, bool, String)]| -> BTreeSet<String> {
        news.iter().map(|n| n.2.split(':').next().unwrap_or_default().to_owned()).collect()
    };
    // Four times as many connections as usual, then peace again.
    let surge = follow(&mut w, from..from + 20, |r| scaled(r, "sessions.new", 4.0));
    assert_eq!(kinds(&surge), BTreeSet::from(["session-surge".to_owned()]), "{surge:#?}");
    assert!(surge[0].0 <= from + 3, "{surge:#?}");
    let over = follow(&mut w, from + 20..from + 60, |_| {});
    assert!(over.len() == 1 && !over[0].1, "{over:#?}");
    // Nearly no traffic any more, for the rest of the working day. That does
    // not become normal while it lasts.
    let gone = follow(&mut w, from + 60..from + 6 * 60, |r| scaled(r, "traffic", 0.04));
    assert_eq!(kinds(&gone), BTreeSet::from(["traffic-gone".to_owned()]), "{gone:#?}");
    assert!(gone.len() == 1 && gone[0].0 <= from + 60 + 8, "{gone:#?}");
}
