//! What becomes of changes when something gets in their way.

#![allow(clippy::unwrap_used, clippy::panic)]

mod support;

use serde_json::{Value, json};
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;
use support::Bench;
use vertex_core::FaultKind;
use vertex_lab::{Fate, Lab};

const ADDRESS: &str =
    "/config/devices/entry[@name='localhost.localdomain']/vsys/entry[@name='vsys1']/address/entry[@name='";

/// Whether a request changes the candidate configuration.
fn writes(f: &HashMap<String, String>) -> bool {
    let is = |k: &str, v: &str| f.get(k).is_some_and(|x| x == v);
    is("type", "config") && !is("action", "get") && !is("action", "show")
}

/// Lets a firewall appear as one of an older release, which takes one step
/// after the other.
fn older(text: String) -> String {
    let from = text.find("<sw-version>").map(|i| i + 12);
    let to = text.find("</sw-version>");
    match from.zip(to) {
        Some((a, b)) => format!("{}10.1.14{}", &text[..a], &text[b..]),
        None => text,
    }
}

/// A branch firewall that is connected like a real one.
struct Site {
    bench: Bench,
    lab: Lab,
    source: String,
}

impl Site {
    async fn new() -> Self {
        let site = Self {
            bench: Bench::new(false).await,
            lab: Lab::start(None).await.unwrap(),
            source: String::new(),
        };
        site.lab.meddle(|_, f| {
            f.get("cmd").is_some_and(|c| c.contains("<system><info>")).then_some(Fate::Altered(older))
        });
        let source = site.bench.connect(&site.lab, "br1-fw").await;
        site.lab.leave_alone();
        Self { source, ..site }
    }

    async fn change(&self, title: &str, steps: usize) -> Value {
        let now = self.bench.ok("config.fetch", json!(self.source)).await["snapshot"]["id"].clone();
        let operations: Vec<Value> = (0..steps)
            .map(|n| {
                json!({
                    "action": "set", "xpath": format!("{ADDRESS}{title}-{n}']"),
                    "element": "<ip-netmask>192.0.2.7</ip-netmask>", "place": null, "other": null,
                    "command": format!("set address {title}-{n} ip-netmask 192.0.2.7"),
                })
            })
            .collect();
        json!({ "source": self.source, "snapshot": now, "title": title, "operations": operations })
    }

    async fn waiting(&self) -> Value {
        let all = self.bench.ok("sources.list", json!({})).await;
        all.as_array().unwrap().iter().find(|s| s["id"] == self.source.as_str()).unwrap()["waiting"].clone()
    }

    /// The names of addresses in the candidate configuration that were added here.
    async fn there(&self, title: &str) -> usize {
        let form = json!([
            ["type", "config"],
            ["action", "get"],
            ["xpath", "/config/devices/entry/vsys/entry/address"]
        ]);
        let xml =
            self.bench.ok("api.raw", json!({ "source": self.source, "form": form, "agreed": false })).await;
        xml["xml"].as_str().unwrap().matches(&format!("name=\"{title}-")).count()
    }

    async fn log(&self) -> Vec<(String, String)> {
        let all = self.bench.ok("activity.list", json!({ "text": "", "before": null, "limit": 20 })).await;
        let text = |v: &Value| v.as_str().unwrap().to_owned();
        all.as_array().unwrap().iter().map(|a| (text(&a["action"]), text(&a["outcome"]))).collect()
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_change_that_is_only_half_there_is_not_committed() {
    let s = Site::new().await;
    let change = s.change("half", 3).await;
    // The connection breaks at the second step and does not come back.
    let (count, gone) = (AtomicUsize::new(0), Arc::new(AtomicBool::new(false)));
    let down = gone.clone();
    s.lab.meddle(move |_, f| {
        if writes(f) && count.fetch_add(1, Ordering::Relaxed) == 1 {
            down.store(true, Ordering::Relaxed);
        }
        down.load(Ordering::Relaxed).then_some(Fate::Lost)
    });
    let done = s.bench.ok("change.apply", change).await;
    assert_eq!((&done["done"], &done["undone"]), (&json!(1), &json!(false)), "{done}");
    assert!(done["problem"].as_str().unwrap().ends_with("so a part of it may be on the device."), "{done}");
    gone.store(false, Ordering::Relaxed);
    assert_eq!((s.waiting().await["partial"].clone(), s.there("half").await), (json!(true), 1));
    let commit = json!({ "source": s.source, "description": "half", "push": [] });
    assert!(s.bench.no("change.commit", commit).await.message.ends_with("Take it back first."));

    s.bench.ok("change.discard", json!(s.source)).await;
    assert_eq!((s.waiting().await, s.there("half").await), (Value::Null, 0));
    let log = s.log().await;
    assert_eq!(log[0], ("change.discard".into(), "ok".into()));
    assert!(log[1].0 == "change.apply" && log[1].1.starts_with("failed: set address half-1"), "{log:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_change_that_failed_leaves_nothing() {
    let s = Site::new().await;
    // It is carried out, but the answer is lost.
    let change = s.change("lost", 2).await;
    let count = AtomicUsize::new(0);
    s.lab.meddle(move |_, f| {
        (writes(f) && count.fetch_add(1, Ordering::Relaxed) == 0).then_some(Fate::Unanswered)
    });
    let done = s.bench.ok("change.apply", change).await;
    assert_eq!((&done["done"], &done["undone"]), (&json!(0), &json!(true)), "{done}");
    assert!(done["problem"].as_str().unwrap().ends_with("Everything was put back."), "{done}");
    s.lab.leave_alone();
    assert_eq!((s.waiting().await, s.there("lost").await), (Value::Null, 0));

    // The device refuses the first step, and somebody else's work stays.
    let mut change = s.change("bad", 1).await;
    change["operations"][0]["action"] = json!("delete");
    let done = s.bench.ok("change.apply", change).await;
    assert_eq!(done["undone"], true, "{done}");
    assert!(done["problem"].as_str().unwrap().ends_with("Nothing was changed."), "{done}");

    // Taking back can fail as well, and the log says so.
    s.lab.meddle(|_, _| Some(Fate::Lost));
    s.bench.no("change.discard", json!(s.source)).await;
    s.lab.leave_alone();
    let log = s.log().await;
    assert!(log[0].0 == "change.discard" && log[0].1.contains("cannot be reached"), "{log:?}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_device_is_changed_by_one_at_a_time() {
    let s = Site::new().await;
    let (first, second) = (s.change("first", 3).await, s.change("second", 1).await);
    s.lab.meddle(|_, f| writes(f).then_some(Fate::Slow(Duration::from_millis(250))));
    let commit = json!({ "source": s.source, "description": "both", "push": [] });
    let (done, ()) = tokio::join!(s.bench.ok("change.apply", first), async {
        while s.there("first").await == 0 {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        for (method, params) in [
            ("change.apply", second.clone()),
            ("change.commit", commit.clone()),
            ("change.discard", json!(s.source)),
            ("connections.remove", json!(s.source)),
        ] {
            let e = s.bench.no(method, params).await;
            assert_eq!(e.kind, FaultKind::Refused, "{method}: {}", e.message);
            assert!(e.message.starts_with("Something else is changing br1-fw right now"), "{}", e.message);
        }
        // Whoever locks the vault or takes the right away does not cut it in two.
        s.bench.ok("connections.update", json!({ "id": s.source, "access": "readOnly" })).await;
        s.bench.ok("vault.change", json!({ "type": "lock" })).await;
    });
    assert_eq!((&done["done"], &done["problem"]), (&json!(3), &Value::Null), "{done}");
    s.bench.ok("vault.change", json!({ "type": "unlockWithSystem" })).await;
    assert_eq!(s.there("first").await, 3);
    s.bench.ok("connections.update", json!({ "id": s.source, "access": "full" })).await;
    s.bench.ok("change.discard", json!(s.source)).await;
    s.bench.ok("connections.remove", json!(s.source)).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_commit_says_how_it_ended() {
    let s = Site::new().await;
    let change = s.change("bad", 1).await;
    s.bench.ok("change.apply", change).await;
    // The device finds fault with it.
    s.lab.meddle(|_, f| {
        let of_a_job = f.get("cmd").is_some_and(|c| c.contains("<jobs><id>"));
        of_a_job.then_some(Fate::Altered(|text| {
            let text = text.replace("<result>OK</result>", "<result>FAIL</result>");
            text.replace("Configuration committed successfully", "bad-0 is not valid")
        }))
    });
    let commit = json!({ "source": s.source, "description": "Try", "push": [] });
    let done = s.bench.ok("change.commit", commit).await;
    assert_eq!(done["commit"]["result"], "FAIL", "{done}");
    assert!(done["commit"]["details"].to_string().contains("bad-0 is not valid"), "{done}");
    assert_eq!(s.waiting().await["title"], "bad");
    let log = s.log().await;
    assert!(log[0].0 == "change.commit" && log[0].1.starts_with("failed: "), "{log:?}");
    assert_eq!(log[1], ("change.start".into(), "ok".into()));
}

#[tokio::test(flavor = "multi_thread")]
async fn what_is_learned_does_not_undo_what_was_decided() {
    let s = Site::new().await;
    let slow = |_: &str, f: &HashMap<String, String>| {
        let asks = f.get("cmd").is_some_and(|c| c.contains("<system><info>"));
        asks.then_some(Fate::Slow(Duration::from_millis(400)))
    };
    s.lab.meddle(slow);
    let soon = || tokio::time::sleep(Duration::from_millis(120));
    let (known, ()) = tokio::join!(s.bench.ok("connections.refresh", json!(s.source)), async {
        soon().await;
        s.bench
            .ok("connections.update", json!({ "id": s.source, "access": "readOnly", "name": "Branch" }))
            .await;
    });
    assert_eq!((&known["access"], &known["name"]), (&json!("readOnly"), &json!("Branch")));
    // It is what the next start will read, too.
    let kept: Value = s.bench.app.store.get("connection", &s.source).unwrap().unwrap();
    assert_eq!(kept["access"], "readOnly");

    let (gone, ()) = tokio::join!(s.bench.no("connections.refresh", json!(s.source)), async {
        soon().await;
        s.bench.ok("connections.remove", json!(s.source)).await;
    });
    assert_eq!(gone.kind, FaultKind::Missing);
    assert_eq!(s.bench.ok("sources.list", json!({})).await, json!([]));
    assert!(s.bench.app.store.get::<Value>("connection", &s.source).unwrap().is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_source_never_meets_what_another_one_left() {
    let b = Bench::new(false).await;
    let file = |rule: &str| {
        let rule = support::config::rule(rule, "trust", "untrust");
        support::config::firewall(&[rule]).to_string()
    };
    let import = async |name: &str, xml: String| {
        use base64::Engine;
        let data = base64::engine::general_purpose::STANDARD.encode(xml);
        b.ok("files.import", json!({ "type": "data", "name": name, "data": data })).await
    };
    let rules = async |source: &Value| {
        let q = json!({ "on": { "source": source["id"] }, "filter": "", "offset": 0, "limit": 9 });
        b.ok("policy.rules", q).await["rows"][0]["rule"]["name"].clone()
    };
    let one = import("one.xml", file("the-first")).await;
    assert_eq!(rules(&one).await, "the-first");
    let number = one["snapshot"]["id"].to_string();
    b.app.store.put("lists", &number, &json!([])).unwrap();
    b.ok("connections.remove", one["id"].clone()).await;
    assert!(b.app.store.get::<Value>("lists", &number).unwrap().is_none());

    let two = import("two.xml", file("the-second")).await;
    assert_ne!(two["snapshot"]["id"], one["snapshot"]["id"]);
    assert_eq!(rules(&two).await, "the-second");
}
