#![allow(clippy::unwrap_used, clippy::panic)]

use proptest::prelude::*;
use vertex_signal::*;

/// Repeatable noise between minus one and one.
fn jitter(i: i64) -> f64 {
    let mut x = (i as u64).wrapping_add(1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    x ^= x >> 31;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    ((x >> 40) as f64 / (1u64 << 24) as f64) * 2.0 - 1.0
}

fn fill(every: i64, count: i64, f: impl Fn(i64) -> f64) -> Series {
    let mut s = Series::default();
    for i in 0..count {
        s.push(i * every, f(i));
    }
    s
}

proptest! {
    #[test]
    fn packing_loses_nothing(points in prop::collection::vec((0i64..1 << 45, any::<f32>()), 1..400)) {
        let chunk = Chunk::pack(&points).unwrap();
        let back = chunk.unpack();
        prop_assert_eq!(back.len(), points.len());
        for (a, b) in points.iter().zip(&back) {
            prop_assert!(a.0 == b.0 && a.1.to_bits() == b.1.to_bits());
        }
    }

    #[test]
    fn damaged_pieces_do_no_harm(data in prop::collection::vec(any::<u8>(), 0..200), points in any::<u32>()) {
        let _ = Chunk::from_data(&data, points);
    }

    #[test]
    fn drawing_keeps_every_peak(values in prop::collection::vec(-1e6f64..1e6, 1..900), count in 1usize..200) {
        let s = fill(1000, values.len() as i64, |i| values[i as usize]);
        let to = values.len() as i64 * 1000;
        let b = s.buckets(0, to, count);
        prop_assert!(b.len() <= count + 1);
        let high = b.iter().map(|b| b.high).fold(f32::MIN, f32::max);
        let low = b.iter().map(|b| b.low).fold(f32::MAX, f32::min);
        prop_assert_eq!(high, values.iter().map(|v| *v as f32).fold(f32::MIN, f32::max));
        prop_assert_eq!(low, values.iter().map(|v| *v as f32).fold(f32::MAX, f32::min));
        prop_assert!(b.windows(2).all(|w| w[0].at < w[1].at));
        prop_assert!(b.iter().all(|b| b.low <= b.mean && b.mean <= b.high || (b.high - b.low).abs() < 1.0));
    }
}

#[test]
fn regular_measurements_take_little_room() {
    let s = fill(10 * SECOND, 8640, |i| (40.0 + 10.0 * (i as f64 / 900.0).sin() + jitter(i)).round());
    let per_point = s.bytes() as f64 / s.len() as f64;
    assert!(per_point < 4.0, "{per_point} bytes");
    assert_eq!(s.range(100 * SECOND, 199 * SECOND).len(), 10);
    let mut s = s;
    s.forget_before(43_200 * SECOND);
    assert!(s.first().unwrap() > 40_000 * SECOND && s.last().unwrap().0 == 86_390 * SECOND);
    assert!(s.push(5, 1.0).is_none() && s.last().unwrap().0 == 86_390 * SECOND);
}

#[test]
fn normal_depends_on_the_hour() {
    let mut b = Baseline::default();
    let load = |t: i64| if (8..18).contains(&(t / HOUR % 24)) { 60.0 } else { 10.0 };
    let hour = |h: i64, f: &dyn Fn(i64) -> f64| -> Vec<(i64, f32)> {
        (0..12).map(|i| h * HOUR + i * 5 * MINUTE).map(|t| (t, f(t) as f32)).collect()
    };
    for h in 0..6 * 24 {
        b.learn(&hour(h, &|t| load(t) + 2.0 * jitter(t / MINUTE)));
    }
    // Nothing is known about an hour that was never watched.
    assert!(b.expected(6 * DAY + 12 * HOUR).is_none() && b.expected(7 * DAY + 12 * HOUR).is_some());
    for h in 6 * 24..21 * 24 {
        b.learn(&hour(h, &|t| load(t) + 2.0 * jitter(t / MINUTE)));
    }
    let day = 21 * DAY;
    let away = |b: &Baseline, hour: i64, value: f64| b.deviation(day + hour * HOUR, value, 0.0).unwrap();
    assert!(away(&b, 12, 61.0).abs() < 2.0);
    assert!(away(&b, 3, 61.0) > 10.0);
    assert!(away(&b, 12, 10.0) < -10.0);
    // In the hours around eight o'clock both levels and all between are normal.
    assert!([10.0, 35.0, 60.0].iter().all(|v| away(&b, 7, *v).abs() < 2.0 && away(&b, 8, *v).abs() < 2.0));
    assert!(away(&b, 6, 60.0) > 10.0 && away(&b, 9, 10.0) < -10.0);
    // An incident of an hour does not become normal, and nothing is learned twice.
    let incident = hour(21 * 24 + 3, &|_| 95.0);
    b.learn(&incident);
    let after = b.clone();
    b.learn(&incident);
    assert_eq!(b, after);
    assert!(away(&b, 7 * 24 + 3, 95.0) > 6.0 && away(&b, 7 * 24 + 3, 10.0).abs() < 2.0);
    // Ten minutes are too little to know an hour.
    let mut short = Baseline::default();
    short.learn(&hour(0, &|_| 1.0)[..3]);
    assert_eq!(short, Baseline::default());
}

#[test]
fn finds_where_the_level_changed() {
    let steps: Vec<f64> = (0..300).map(|i| [20.0, 35.0, 24.0][i as usize / 100] + jitter(i)).collect();
    let found = changes(&steps);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!(found[0].abs_diff(100) <= 2 && found[1].abs_diff(200) <= 2, "{found:?}");
    let calm: Vec<f64> = (0..2000).map(jitter).collect();
    assert!(changes(&calm).is_empty());
    assert!(changes(&[5.0; 40]).is_empty() && changes(&[]).is_empty());
}

#[test]
fn foresees_the_limit() {
    // Two percent an hour with noise and a few wild values.
    let leak =
        fill(MINUTE, 360, |i| if i % 53 == 0 { 99.0 } else { 40.0 + i as f64 / 30.0 + 0.8 * jitter(i) });
    let o = outlook(&leak, 0, 360 * MINUTE, 100.0).unwrap();
    assert!((o.per_hour - 2.0).abs() < 0.2, "{o:?}");
    let hours = (o.at - 360 * MINUTE) as f64 / HOUR as f64;
    assert!((21.0..27.0).contains(&hours), "{hours}");
    assert!(o.earliest <= o.at && o.latest.is_none_or(|l| l >= o.at));
    let flat = fill(MINUTE, 360, |i| 40.0 + 3.0 * jitter(i));
    assert_eq!(outlook(&flat, 0, 360 * MINUTE, 100.0), None);
    let falling = fill(MINUTE, 360, |i| 90.0 - i as f64 / 10.0);
    assert_eq!(outlook(&falling, 0, 360 * MINUTE, 100.0), None);
}

#[test]
fn a_trend_ends_where_the_values_leave_it() {
    let slow = |i: i64| 20.0 + i as f64 / 30.0 + 0.8 * jitter(i);
    let ahead = |leaves: i64| {
        let s = fill(MINUTE, 360, |i| if i >= leaves { 65.0 + jitter(i) } else { slow(i) });
        outlook(&s, 0, 360 * MINUTE, 100.0)
    };
    // One or two wild values at the end are not a new level.
    let o = ahead(358).unwrap();
    assert!((30.0..34.0).contains(&o.now), "{o:?}");
    for leaves in [357, 350, 300, 200, 100] {
        assert_eq!(ahead(leaves), None, "{leaves}");
    }
    // What climbs faster and faster is still on its way.
    let faster = fill(MINUTE, 360, |i| 10.0 + 60.0 * (i as f64 / 360.0).powi(2) + 0.8 * jitter(i));
    assert!(outlook(&faster, 0, 360 * MINUTE, 100.0).is_some());
}

#[test]
fn what_is_much_depends_on_how_busy_a_device_is() {
    let known: Vec<Signature> = serde_json::from_str(
        r#"[{"id": "late", "title": "Late packets", "severity": "warning", "meaning": "Another path.",
             "when": [{"is": "above", "metric": "drops", "value": 100},
                      {"is": "share", "metric": "drops", "of": "sessions.new", "percent": 5}]}]"#,
    )
    .unwrap();
    let raised = |drops: f64, new: Option<f64>| {
        let mut w = Watch::default();
        let mut r = Reading::default();
        r.metric("drops", drops);
        new.into_iter().for_each(|n| r.metric("sessions.new", n));
        w.read(0, &r);
        match w.evaluate(0, &known).pop() {
            Some(News::Raised(a)) => Some(a.evidence.into_iter().map(|e| e.text).collect::<Vec<_>>()),
            _ => None,
        }
    };
    assert_eq!(raised(150.0, Some(20_000.0)), None);
    assert_eq!(raised(80.0, Some(10.0)), None);
    let why = raised(1500.0, Some(20_000.0)).unwrap();
    let seen = ["1,500/s, above 100/s", "1,500/s, compared with 20,000 new connections a second"];
    assert_eq!(why, seen);
    // Only ever seeing half of each connection is the clearest case.
    assert!(raised(150.0, Some(0.0)).is_some());
    assert_eq!(raised(150.0, None), None);
}

fn signatures() -> Vec<Signature> {
    serde_json::from_str(
        r#"[
        {"id": "leak", "title": "Buffers leak", "severity": "critical", "meaning": "A defect.", "holdSeconds": 60,
         "when": [{"is": "rising", "metric": "buffers", "perHour": 10, "minutes": 30},
                  {"is": "steady", "metric": "sessions", "percent": 15, "minutes": 30}]},
        {"id": "link", "title": "Damaged link", "severity": "warning", "meaning": "Cable.",
         "when": [{"is": "above", "metric": "errors:*", "value": 5}, {"is": "state", "of": "interface:*", "equals": ["up"]}]},
        {"id": "flap", "title": "Peer unstable", "severity": "critical", "meaning": "Line.",
         "when": [{"is": "unstable", "of": "peer:*", "times": 4, "minutes": 30}]},
        {"id": "sync", "title": "Pair differs", "severity": "warning", "meaning": "Push failed.",
         "when": [{"is": "notState", "of": "sync", "equals": ["synchronized", "synchronization in progress"]}]}
    ]"#,
    )
    .unwrap()
}

#[test]
fn recognises_failures_and_their_end() {
    let known = signatures();
    let mut w = Watch::default();
    let mut raised = Vec::new();
    let mut cleared = Vec::new();
    for i in 0..240i64 {
        let at = i * 30 * SECOND;
        let sick = (60..180).contains(&i);
        let mut r = Reading::default();
        r.metric("buffers", if sick { 5.0 + (i - 60) as f64 * 0.4 } else { 5.0 } + 0.2 * jitter(i));
        r.metric("sessions", 40_000.0 + 900.0 * jitter(i));
        r.metric("errors:ethernet1/1", 0.0);
        r.metric("errors:ethernet1/2", if sick { 38.0 } else { 0.0 });
        for name in ["ethernet1/1", "ethernet1/2"] {
            r.state(format!("interface:{name}"), "up");
        }
        r.state("peer:Provider-1", "Established");
        r.state("peer:Provider-2", if sick && i % 8 < 4 { "Active" } else { "Established" });
        r.state("sync", if sick { "not synchronized" } else { "synchronized" });
        w.read(at, &r);
        for n in w.evaluate(at, &known) {
            match n {
                News::Raised(a) => raised.push((a.signature, a.subject, i)),
                News::Cleared(a) => cleared.push(a.signature),
            }
        }
    }
    let when =
        |id: &str| raised.iter().filter(|r| r.0 == id).map(|r| (r.1.as_deref(), r.2)).collect::<Vec<_>>();
    assert_eq!(when("link"), [(Some("ethernet1/2"), 60)]);
    assert_eq!(when("sync"), [(None, 60)]);
    let flap = when("flap");
    assert!(flap.len() == 1 && flap[0].0 == Some("Provider-2") && flap[0].1 < 90, "{flap:?}");
    let leak = when("leak");
    assert!(leak.len() == 1 && (70..135).contains(&leak[0].1), "{leak:?}");
    assert_eq!(cleared.len(), 4, "{cleared:?}");
    assert!(w.alerts().is_empty());

    // Looking back: what was different during the incident?
    let explained = w.explain(100 * 30 * SECOND, 170 * 30 * SECOND);
    let names: Vec<&str> = explained.iter().map(|e| e.0.as_str()).collect();
    assert!(names.contains(&"errors:ethernet1/2") || names.contains(&"buffers"), "{names:?}");
    assert!(!names.contains(&"errors:ethernet1/1") && !names.contains(&"sessions"), "{names:?}");
}

#[test]
fn a_climb_differs_from_the_time_before_and_wandering_does_not() {
    let mut w = Watch::default();
    for i in 0..400i64 {
        let mut r = Reading::default();
        let t = i as f64;
        r.metric("climbing", 10.0 + t * 0.02 + 0.05 * jitter(i));
        r.metric("falling", if i < 300 { 80.0 } else { 20.0 } + 2.0 * jitter(i + 9));
        r.metric("wandering", 1000.0 + 90.0 * (t / 11.0).sin() + 10.0 * jitter(i + 5));
        r.metric("still", 7.0);
        w.read(i * 15 * SECOND, &r);
    }
    let found = w.explain(300 * 15 * SECOND, 399 * 15 * SECOND);
    let mut names: Vec<&str> = found.iter().map(|f| f.0.as_str()).collect();
    names.sort_unstable();
    assert_eq!(names, ["climbing", "falling"], "{found:?}");
    let climb = found.iter().find(|f| f.0 == "climbing").map(|f| f.1.clone()).unwrap();
    assert!(climb.strength > 3.0 && climb.during > climb.before + 2.0, "{climb:?}");
}

#[test]
fn a_morning_is_not_a_leak() {
    // Ten percent at night, and from six o'clock up to sixty at noon.
    let load = |minute: i64| {
        let hour = (minute as f64 / 60.0) % 24.0;
        10.0 + 50.0 * (1.0 - (hour - 12.0).abs() / 6.0).max(0.0) + 0.5 * jitter(minute)
    };
    let ahead = |metric: &str, days: i64, hour: i64, more: f64| {
        let mut w = Watch::default();
        let today = days * 24 * 60;
        for m in (0..=today + hour * 60).step_by(2) {
            let mut r = Reading::default();
            r.metric(metric, load(m) + if m >= today { more } else { 0.0 });
            w.read(m * MINUTE, &r);
        }
        let at = (today + hour * 60) * MINUTE;
        w.limits(at).pop().map(|l| (l.outlook.at - at) as f64 / HOUR as f64)
    };
    // Two or three hours of it are no reason to look nine or eight hours ahead.
    assert_eq!(ahead("cpu.data", 0, 8, 0.0), None);
    assert_eq!(ahead("cpu.data", 0, 9, 0.0), None);
    assert!((7.0..11.0).contains(&ahead("memory", 0, 8, 0.0).unwrap()));
    // In the first week nobody can know when it stops, only that it is close.
    for days in [0, 1] {
        assert_eq!(ahead("cpu.data", days, 11, 0.0), None);
        assert!((1.0..2.0).contains(&ahead("cpu.data", days, 11, 35.0).unwrap()));
    }
    // From the second one on it is known what is normal and that it ends at
    // noon, so that a somewhat busier day is no reason to worry.
    assert_eq!(ahead("cpu.data", 14, 11, 0.0), None);
    assert_eq!(ahead("cpu.data", 14, 11, 15.0), None);
    assert!((1.0..2.0).contains(&ahead("cpu.data", 14, 10, 45.0).unwrap()));
}

#[test]
fn warns_before_something_is_full() {
    let mut w = Watch::default();
    for i in 0..400i64 {
        let mut r = Reading::default();
        r.metric("memory", 55.0 + i as f64 * 0.05 + 0.3 * jitter(i));
        r.metric("cpu.data", 30.0 + 5.0 * jitter(i));
        w.read(i * MINUTE, &r);
    }
    let limits = w.limits(400 * MINUTE);
    assert_eq!(limits.len(), 1, "{limits:?}");
    assert_eq!(limits[0].metric, "memory");
    let hours = (limits[0].outlook.at - 400 * MINUTE) as f64 / HOUR as f64;
    assert!((7.0..10.0).contains(&hours), "{hours}");
    let stored = w.unfinished();
    let mut again = Watch::default();
    for (metric, chunk) in stored {
        again.restore(&metric, vec![chunk], w.baseline(&metric).cloned());
    }
    assert_eq!(again.series("memory").unwrap().last(), w.series("memory").unwrap().last());
}

/// Watches with these readings, one every half a minute, and says what is news.
fn go_on(w: &mut Watch, from: i64, times: i64, reading: impl Fn(&mut Reading)) -> Vec<(i64, bool, String)> {
    let known = signatures();
    let mut out = Vec::new();
    for i in from..from + times {
        let mut r = Reading::default();
        reading(&mut r);
        w.read(i * 30 * SECOND, &r);
        out.extend(w.evaluate(i * 30 * SECOND, &known).into_iter().map(|n| match n {
            News::Raised(a) => (i, true, a.signature),
            News::Cleared(a) => (i, false, a.signature),
        }));
    }
    out
}

fn sick(r: &mut Reading) {
    r.metric("errors:ethernet1/2", 38.0);
    r.state("interface:ethernet1/2", "up");
    r.state("sync", "not synchronized");
}

fn healthy(r: &mut Reading) {
    r.metric("errors:ethernet1/2", 0.0);
    r.state("interface:ethernet1/2", "up");
    r.state("sync", "synchronized");
}

#[test]
fn a_device_that_does_not_answer_has_not_recovered() {
    let mut w = Watch::default();
    let news = go_on(&mut w, 0, 4, sick);
    assert_eq!(news, [(0, true, "link".into()), (0, true, "sync".into())]);
    // Hours of silence.
    assert_eq!(go_on(&mut w, 4, 500, |r| r.state("reachable", "no")), []);
    assert_eq!(w.alerts().len(), 2);
    // Rates are only known from the second answer on. Until then nobody can
    // tell whether the errors have stopped.
    let quiet = go_on(&mut w, 504, 20, |r| {
        r.state("interface:ethernet1/2", "up");
        r.state("sync", "synchronized");
    });
    assert_eq!(quiet, [(507, false, "sync".into())]);
    assert_eq!(go_on(&mut w, 524, 20, healthy), [(528, false, "link".into())]);
}

#[test]
fn what_was_taken_away_is_over() {
    let mut w = Watch::default();
    go_on(&mut w, 0, 4, sick);
    // The interface is not used any more, although everything there is was told.
    let news = go_on(&mut w, 4, 20, |r| {
        r.state("interface:ethernet1/1", "up");
        r.state("sync", "not synchronized");
        r.complete = vec!["interface:"];
    });
    assert_eq!(news, [(7, false, "link".into())]);
    let mut left: Vec<&str> = w.states().map(|s| s.0).collect();
    left.sort_unstable();
    assert_eq!(left, ["interface:ethernet1/1", "sync"]);
}

#[test]
fn alerts_outlast_a_restart() {
    let mut before = Watch::default();
    go_on(&mut before, 0, 4, sick);
    let kept: Vec<Alert> = before.alerts().into_iter().cloned().collect();
    let again = || {
        let mut w = Watch::default();
        w.resume(kept.clone());
        w
    };
    // Nothing is known yet, for example because the vault is locked.
    let mut w = again();
    assert_eq!(go_on(&mut w, 1000, 50, |_| {}), []);
    assert_eq!(w.alerts().len(), 2);
    // It goes on, and is no news.
    let mut w = again();
    assert_eq!(go_on(&mut w, 1000, 50, sick), []);
    assert!(w.alerts().iter().all(|a| a.since == 0 && a.last_seen == 1049 * 30 * SECOND));
    // It has ended in the meantime.
    let mut w = again();
    let ended = [(1004, false, "link".into()), (1004, false, "sync".into())];
    assert_eq!(go_on(&mut w, 1000, 50, healthy), ended);
    // The interface was given up in the meantime.
    let news = go_on(&mut again(), 1000, 50, |r| {
        r.state("sync", "not synchronized");
        r.complete = vec!["interface:"];
    });
    assert_eq!(news, [(1004, false, "link".into())]);
}
