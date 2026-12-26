//! The whole application against the simulated network, through the same
//! requests a window makes.
#![allow(clippy::unwrap_used, clippy::panic, clippy::expect_used)]

mod support;

use base64::Engine;
use serde_json::{Value, json};
use std::time::Duration;
use support::{Bench, Pocket, dg, len};
use vertex_core::{App, AppEvent, FaultKind, Keys};
use vertex_lab::{Fate, Lab};

#[tokio::test(flavor = "multi_thread")]
async fn policies_can_be_explored() {
    let b = Bench::new(true).await;
    let sources = b.ok("sources.list", json!({})).await;
    assert_eq!(len(&sources), 10, "{sources}");
    assert!(sources.as_array().unwrap().iter().all(|s| s["lab"] == true));
    let panorama = b.source("panorama-01").await;
    let on = dg(&panorama, "Headquarters");

    let o = b.ok("policy.outline", json!({ "source": panorama })).await;
    assert_eq!(len(&o["devices"]), 8);
    assert!(len(&o["scopes"]) > 5);

    let page = b.ok("policy.rules", json!({ "on": on, "offset": 0, "limit": 500 })).await;
    let rows = page["rows"].as_array().unwrap();
    assert!(rows.len() > 20 && page["assessed"] == false && page["counted"].is_null());
    let a = b.ok("policy.assess", on.clone()).await;
    assert_eq!(a["rules"], page["total"]);
    let hits = b.ok("policy.readHits", on.clone()).await;
    assert_eq!(len(&hits["missing"]), 0, "{hits}");
    let page = b.ok("policy.rules", json!({ "on": on, "offset": 0, "limit": 500 })).await;
    assert!(page["assessed"] == true && page["counted"].is_i64() && page["uncounted"] == json!([]));
    let few = b
        .ok("policy.rules", json!({ "on": on, "filter": "action:allow hits:0", "offset": 0, "limit": 5 }))
        .await;
    assert!(few["matched"].as_u64() < few["total"].as_u64());
    assert_eq!(
        b.no("policy.rules", json!({ "on": on, "filter": "nosuchfield:1 (", "offset": 0, "limit": 5 }))
            .await
            .kind,
        FaultKind::Input
    );

    // Every single rule can be opened and explains itself.
    for r in page["rows"].as_array().unwrap().iter().filter(|r| r["rule"].is_object()) {
        let d = b.ok("policy.rule", json!({ "on": on, "at": r["rule"]["at"] })).await;
        assert!(!d["explanation"].as_str().unwrap().is_empty());
        assert_eq!(d["row"]["name"], r["name"]);
    }

    // So can the rules of other kinds, with everything they name.
    for (place, kind) in [("Datacenter-1", "nat"), ("Headquarters", "decryption"), ("Headquarters", "pbf")] {
        let on = dg(&panorama, place);
        let page = b.ok("policy.other", json!({ "on": on, "kind": kind, "offset": 0, "limit": 100 })).await;
        assert!(len(&page["rows"]) > 0, "{kind}");
        for r in page["rows"].as_array().unwrap() {
            let d = b.ok("policy.otherRule", json!({ "on": on, "kind": kind, "at": r["rule"]["at"] })).await;
            assert_eq!(d["row"]["rule"], r["rule"]);
            for list in ["source", "destination", "becomes"] {
                for item in d[list].as_array().unwrap() {
                    assert_eq!(item["problem"], Value::Null, "{item} in {}", r["rule"]["name"]);
                }
            }
        }
    }
    let m = b.ok("policy.matrix", on.clone()).await;
    assert_eq!(len(&m["pairs"]), len(&m["zones"]) * len(&m["zones"]));
    // Headquarters publishes no server, but its firewalls answer remote users and tunnels.
    let e = b.ok("policy.exposure", on.clone()).await;
    let services = |e: &Value| -> Vec<String> {
        let all = e["exposed"].as_array().unwrap().iter();
        all.map(|x| x["service"].as_str().unwrap_or("a server").to_owned()).collect()
    };
    assert!(services(&e).contains(&"GlobalProtect portal".to_owned()), "{e}");
    assert!(!services(&e).contains(&"a server".to_owned()), "{e}");
    // The first data centre has servers, and administration somebody forgot.
    let e = b.ok("policy.exposure", dg(&panorama, "Datacenter-1")).await;
    assert!(services(&e).contains(&"a server".to_owned()), "{e}");
    assert!(services(&e).contains(&"SSH administration".to_owned()), "{e}");

    let kinds = b.ok("objects.kinds", json!({})).await;
    let all: Vec<&Value> = kinds.as_array().unwrap().iter().map(|k| &k[0]).collect();
    let q =
        json!({ "on": on, "kinds": all, "unused": false, "everywhere": true, "offset": 0, "limit": 2000 });
    let objects = b.ok("objects.list", q).await;
    assert!(len(&objects["rows"]) > 50);
    for o in objects["rows"].as_array().unwrap().iter().step_by(7) {
        let d = b.ok("objects.get", json!({ "on": on, "object": o["object"] })).await;
        assert_eq!(d["object"], o["object"]);
    }
    // A group names its members, and knows what they are.
    let groups = objects["rows"].as_array().unwrap().iter().filter(|o| {
        ["address-group", "service-group", "application-group"]
            .contains(&o["object"]["kind"].as_str().unwrap())
    });
    let mut members = 0;
    for o in groups {
        let d = b.ok("objects.get", json!({ "on": on, "object": o["object"] })).await;
        for m in d["unfolded"]["children"].as_array().unwrap() {
            assert_eq!(m["problem"], Value::Null, "{} in {}", m["name"], o["object"]["name"]);
            members += 1;
        }
    }
    assert!(members > 40, "{members}");
    b.ok("objects.review", on.clone()).await;
    let whereabouts = async |a: &str| b.ok("objects.whereIs", json!({ "on": on, "address": a })).await;
    let w = whereabouts("10.10.20.15").await;
    assert_eq!((&w["places"][0]["zone"], &w["places"][0]["how"]), (&json!("inside"), &json!("connected")));
    assert_eq!((&w["several"], len(&w["parts"]), len(&w["inPart"])), (&json!(false), 0, 0), "{w}");
    // Each part of a network is where its own route says, not where its first address is.
    let w = whereabouts("10.20.0.0/16").await;
    let places = w["places"].as_array().unwrap();
    let own = places.iter().filter(|p| p["device"] == "dc1-fw-a" && p["how"] == "connected");
    let own: Vec<&str> = own.map(|p| p["network"].as_str().unwrap()).collect();
    assert!(own.len() > 3 && own.contains(&"10.20.10.0/24"), "{own:?}");
    assert!(places.iter().any(|p| p["device"] == "hq-fw-a" && p["network"] == "10.20.0.0/16"), "{w}");
    assert!(places.iter().all(|p| p["byDefault"] == false), "{w}");
    assert!(len(&w["parts"]) > 50 && len(&w["inPart"]) > 3, "{w}");
    // The way out is not where an address is, and is still better than nothing.
    let w = whereabouts("8.8.8.8").await;
    let places = w["places"].as_array().unwrap();
    assert!(!places.is_empty() && places.iter().all(|p| p["byDefault"] == true), "{w}");

    let found = b.ok("app.search", json!({ "text": "10.10.20.15 -> 8.8.8.8:443 ssl", "on": on })).await;
    assert_eq!(found[0]["type"], "flow", "{found}");
    assert!(len(&b.ok("app.search", json!({ "text": "bgp" })).await) > 0);

    // A log entry names a rule. Its firewall leads to where that is written.
    let firewall = b.source("hq-fw-a").await;
    let named = |name: &str, vsys: &str| json!({ "source": firewall, "vsys": vsys, "name": name });
    let found = b.ok("policy.named", named("Names", "vsys1")).await;
    assert_eq!((&found["rule"]["name"], &found["on"]["source"]), (&json!("Names"), &json!(panorama)));
    let d = b.ok("policy.rule", json!({ "on": found["on"], "at": found["rule"]["at"] })).await;
    assert_eq!(d["row"]["name"], "Names");
    let refused = b.no("policy.named", named("Gone", "")).await;
    assert_eq!(refused.kind, FaultKind::Missing);
    assert!(refused.message.contains("hq-fw-a") && refused.message.contains("‘Gone’"), "{}", refused.message);

    // A second look at the same thing is served from memory.
    let begun = std::time::Instant::now();
    b.ok("policy.rules", json!({ "on": on, "offset": 0, "limit": 500 })).await;
    assert!(begun.elapsed() < Duration::from_millis(500), "{:?}", begun.elapsed());
}

#[tokio::test(flavor = "multi_thread")]
async fn fields_complete_themselves() {
    let b = Bench::new(true).await;
    let pano = b.source("panorama-01").await;
    b.ok("config.fetch", json!(pano)).await;
    let ask = async |field: &str, text: &str| {
        let q = json!({ "on": dg(&pano, "Headquarters"), "field": field, "text": text });
        let found = b.ok("objects.complete", q).await;
        found.as_array().unwrap().iter().map(|c| c["value"].as_str().unwrap().to_owned()).collect::<Vec<_>>()
    };
    assert!(ask("zone", "").await.contains(&"guest".to_owned()));
    assert_eq!(ask("zone", "gue").await, ["guest"]);
    assert_eq!(ask("application", "ssl").await[0], "ssl");
    assert!(ask("address", "grp-gu").await.contains(&"GRP-Guests".to_owned()));
    assert_eq!(ask("service", "application-d").await, ["application-default"]);
    assert!(!ask("user", "").await.is_empty() && !ask("profileGroup", "").await.is_empty());
    assert!(ask("application", "").await.len() == 40, "long lists are cut");
}

#[tokio::test(flavor = "multi_thread")]
async fn sessions_are_followed_and_confirmed() {
    let b = Bench::new(true).await;
    let panorama = b.source("panorama-01").await;
    let serial = "000000000101";
    let on = json!({ "source": panorama, "target": { "type": "device", "serial": serial, "vsys": "vsys1" } });
    let packet = json!({ "source": "10.10.20.15", "destination": "8.8.8.8", "protocol": 6, "port": 443, "application": "ssl", "user": "example\\anna" });
    let t = b.ok("trace.packet", json!({ "on": on, "packet": packet, "liveRoutes": false })).await;
    assert_eq!(t["trace"]["outcome"], "allowed", "{}", t["trace"]["summary"]);
    let device = t["device"].as_str().unwrap().to_owned();
    assert!(device.ends_with(serial));
    let live = b.ok("trace.packet", json!({ "on": on, "packet": packet, "liveRoutes": true })).await;
    assert!(live["liveRoutes"] == true && live["trace"]["outcome"] == "allowed");
    let c = b.ok("trace.confirm", json!({ "device": device, "trace": t["trace"] })).await;
    let asked = |c: &Value| {
        let checks = c["checks"].as_array().unwrap();
        assert!(checks.iter().all(|c| c["agrees"] == true), "{c}");
        checks.iter().map(|c| c["what"].as_str().unwrap().to_owned()).collect::<Vec<_>>()
    };
    assert_eq!(asked(&c), ["Route", "NAT", "Security policy"]);
    // Visitors leave through another provider by a rule, so the routing table is not asked.
    let visitor = json!({ "source": "10.10.96.7", "destination": "8.8.8.8", "protocol": 6, "port": 443, "application": "ssl" });
    let t = b.ok("trace.packet", json!({ "on": on, "packet": visitor, "liveRoutes": true })).await;
    assert_eq!(t["trace"]["egress"], "ethernet1/2");
    let c = b.ok("trace.confirm", json!({ "device": device, "trace": t["trace"] })).await;
    assert_eq!(asked(&c), ["Policy-based forwarding", "NAT", "Security policy"]);
    let e = b.ok("trace.evidence", json!({ "device": device, "packet": packet })).await;
    assert!(len(&e["problems"]) == 0, "{e}");

    let inside = json!({ "source": "10.10.20.15", "destination": "10.40.10.20", "protocol": 6, "port": 443 });
    let follow = |packet: &Value, live: bool| json!({ "on": { "source": panorama }, "packet": packet, "liveRoutes": live });
    let p = b.ok("trace.path", follow(&inside, false)).await;
    assert!(len(&p["hops"]) >= 1, "{p}");
    // The firewalls themselves know routes that no configuration has.
    let learned = json!({ "source": "10.10.20.15", "destination": "10.10.32.7", "protocol": 6, "port": 443 });
    let p = b.ok("trace.path", follow(&learned, false)).await;
    let first = &p["hops"][0];
    assert!(first["liveRoutes"] == false && first["trace"]["routesMissing"] == true, "{p}");
    assert_eq!(first["trace"]["packet"]["to"], "outside", "{p}");
    let p = b.ok("trace.path", follow(&learned, true)).await;
    let hops = p["hops"].as_array().unwrap();
    assert!(hops.iter().all(|h| h["liveRoutes"] == true && h["trace"]["routesMissing"] == false), "{p}");
    assert_eq!((&hops[0]["device"], &hops[0]["trace"]["egress"]), (&json!("hq-fw-a"), &json!("ae1.250")));

    // Nobody here knows a visitor from the internet, but the server is published somewhere.
    let visitor =
        json!({ "source": "198.51.100.200", "destination": "192.0.2.80", "protocol": 6, "port": 443 });
    let p = b.ok("trace.path", follow(&visitor, false)).await;
    assert_eq!(
        (p["hops"][0]["device"].as_str(), p["outcome"].as_str()),
        (Some("dc1-fw-a"), Some("allowed")),
        "{p}"
    );
    assert!(p["hops"][0]["gap"].as_str().unwrap().contains("198.51.100.200"), "{p}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_change_goes_all_the_way_and_back() {
    let b = Bench::new(true).await;
    let panorama = b.source("panorama-01").await;
    let on = dg(&panorama, "Branches");
    let first = b.ok("config.fetch", json!(panorama)).await;
    let first = first["snapshot"]["id"].as_i64().unwrap();

    let question = json!({
        "from": ["inside"], "to": ["outside"], "source": ["10.99.7.0/24"], "destination": ["203.0.113.77"],
        "applications": ["ssh"], "services": ["tcp/2223"], "users": []
    });
    let wish = json!({ "on": on, "question": question, "action": "allow", "name": "Vendor access", "description": "Ticket 1", "tags": ["CHG-1", "review", "CHG-1 "] });
    let p = b.ok("change.propose", wish.clone()).await;
    assert_eq!(p["state"], "missing", "{}", p["today"]);
    assert_eq!(p["effect"]["equivalent"], false);
    let rows = p["effect"]["rows"].as_array().unwrap();
    assert!(rows.iter().all(|r| r["kind"] == "opened" && r["afterName"] == "Vendor access"), "{rows:?}");
    // A tag and a service object had to be made, and the rule placed.
    let ops = p["operations"].as_array().unwrap();
    let paths: Vec<&str> = ops.iter().map(|o| o["xpath"].as_str().unwrap()).collect();
    assert!(paths[0].ends_with("/tag") && paths[1].contains("/service/entry"), "{ops:?}");
    assert!(paths[2].contains("/rules/entry") && ops[0]["element"] == "<entry name=\"CHG-1\"/>", "{ops:?}");

    // Nothing may be changed by a connection that only reads.
    let id = b.ok("connections.list", json!({})).await[0]["id"].clone();
    b.ok("connections.update", json!({ "id": id, "name": null, "access": "readOnly", "trust": null })).await;
    let apply = json!({ "source": panorama, "snapshot": first, "title": "Vendor access", "operations": p["operations"] });
    assert_eq!(b.no("change.apply", apply.clone()).await.kind, FaultKind::ReadOnly);
    b.ok("connections.update", json!({ "id": id, "name": null, "access": "full", "trust": null })).await;

    let done = b.ok("change.apply", apply.clone()).await;
    assert_eq!(done["problem"], Value::Null, "{done}");
    // Uncommitted changes are never mixed with others.
    assert_eq!(b.no("change.apply", apply.clone()).await.kind, FaultKind::Refused);
    // It stays known that it waits, and who did what.
    assert_eq!(b.waiting(&panorama).await, json!("Vendor access"));
    let what = b.ok("change.pending", json!(panorama)).await;
    assert_eq!((what["any"].clone(), len(&what["changes"])), (json!(true), ops.len()), "{what}");
    let rule = &what["changes"][2];
    assert_eq!(
        (rule["owner"].as_str().unwrap(), rule["place"].as_str().unwrap()),
        ("admin", "device-group Branches pre-rulebase security rules Vendor access"),
        "{what}"
    );
    let c = b
        .ok(
            "change.commit",
            json!({ "source": panorama, "description": "Vendor access", "push": ["Branches"] }),
        )
        .await;
    assert_eq!((&c["commit"]["ok"], &c["push"]["ok"]), (&json!(true), &json!(true)), "{c}");
    assert_eq!(len(&c["push"]["devices"]), 2, "{c}");
    assert_eq!(b.waiting(&panorama).await, Value::Null);
    assert_eq!(b.ok("change.pending", json!(panorama)).await, json!({ "any": false, "changes": [] }));

    let after = b.ok("snapshots.list", json!(panorama)).await;
    assert_eq!(len(&after), 2);
    let cmp = json!({ "before": { "source": panorama, "snapshot": first }, "after": { "source": panorama }, "everywhere": true });
    let d = b.ok("change.compare", cmp).await;
    assert!(len(&d["changes"]) >= 2, "{d}");
    let touched: Vec<&Value> =
        d["policies"].as_array().unwrap().iter().filter(|p| p["equivalent"] == false).collect();
    assert!(!touched.is_empty() && touched.iter().all(|p| p["name"] != "Cloud"), "{touched:?}");
    let again = b
        .ok("change.propose", json!({ "on": on, "question": question, "action": "allow", "name": "Other" }))
        .await;
    assert_eq!(again["state"], "already", "{}", again["today"]);
    // The same wish is settled, although a rule has its name now. Anything else needs another one.
    let same = b.ok("change.propose", wish.clone()).await;
    assert_eq!((same["state"].clone(), len(&same["operations"])), (json!("already"), 0));
    let mut other = wish;
    other["question"]["destination"] = json!(["203.0.113.78"]);
    assert!(b.no("change.propose", other).await.message.contains("already a rule called"));
    // The old proposal is out of date now.
    assert_eq!(b.no("change.apply", apply).await.kind, FaultKind::Refused);

    // What is still in use cannot be taken away, nor can a rule name what is not there.
    let now = after[0]["id"].clone();
    let undo = p["undo"].as_array().unwrap();
    let odd = json!({ "action": "set", "xpath": format!("{}/source", paths[2]), "element": "<member>Nowhere</member>", "place": null, "other": null, "command": "set it" });
    for (step, says) in [
        (undo.last().unwrap(), "CHG-1 cannot be deleted because of references from: Vendor access -> tag"),
        (&odd, "Vendor access -> source 'Nowhere' is not a valid reference"),
    ] {
        let one = json!({ "source": panorama, "snapshot": now, "title": "Bad", "operations": [step] });
        let r = b.ok("change.apply", one).await;
        assert!(r["problem"].as_str().unwrap().contains(says), "{r}");
        assert_eq!(b.ok("change.pending", json!(panorama)).await["any"], false);
    }

    // One bad step takes everything back.
    let bad = json!([p["undo"][0], { "action": "move", "xpath": paths[2], "element": null, "place": "before", "other": "Nobody", "command": "move it" }]);
    let r = b
        .ok("change.apply", json!({ "source": panorama, "snapshot": now, "title": "Bad", "operations": bad }))
        .await;
    let why = r["problem"].as_str().unwrap();
    assert!(why.starts_with("move it — ") && why.ends_with("Nothing was changed."), "{r}");
    assert_eq!(r["done"], 1, "{r}");
    assert_eq!(b.ok("change.pending", json!(panorama)).await["any"], false);
    let r = b
        .ok(
            "change.apply",
            json!({ "source": panorama, "snapshot": now, "title": "Undo", "operations": p["undo"] }),
        )
        .await;
    assert_eq!(r["problem"], Value::Null, "{r}");
    // Somebody discards it on the device itself, which is noticed at the next look.
    assert_eq!(b.waiting(&panorama).await, json!("Undo"));
    let load = "<load><config><from>running-config.xml</from></config></load>";
    let raw = json!({ "source": panorama, "form": [["type", "op"], ["cmd", load]], "agreed": true });
    b.ok("api.raw", raw).await;
    assert_eq!(b.waiting(&panorama).await, json!("Undo"));
    b.ok("config.fetch", json!(panorama)).await;
    assert_eq!(b.waiting(&panorama).await, Value::Null);
    b.ok("change.discard", json!(panorama)).await;
    let r = b
        .ok(
            "change.apply",
            json!({ "source": panorama, "snapshot": now, "title": "Undo", "operations": p["undo"] }),
        )
        .await;
    assert_eq!(r["problem"], Value::Null, "{r}");
    b.ok("change.commit", json!({ "source": panorama, "description": "Undo", "push": [] })).await;
    let cmp = json!({ "before": { "source": panorama, "snapshot": first }, "after": { "source": panorama }, "everywhere": true });
    let d = b.ok("change.compare", cmp).await;
    assert_eq!(len(&d["changes"]), 0, "{}", d["changes"]);

    let log = b.ok("activity.list", json!({ "text": "", "before": null, "limit": 100 })).await;
    assert!(len(&log) >= 6, "{log}");
    assert_eq!(b.ok("activity.check", json!({})).await["brokenAt"], Value::Null);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_change_comes_to_its_end_or_is_not_forgotten() {
    let b = Bench::new(true).await;
    let panorama = b.source("panorama-01").await;
    let snapshot = b.ok("config.fetch", json!(panorama)).await["snapshot"]["id"].clone();
    let rules = "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='Branches']/pre-rulebase/security/rules";
    let step = |n: u32| {
        let element = "<action>deny</action>";
        json!({ "action": "set", "xpath": format!("{rules}/entry[@name='New {n}']"), "element": element, "place": null, "other": null, "command": format!("set {n}") })
    };
    let steps = json!([step(1), step(2), step(3)]);
    let apply =
        json!({ "source": panorama, "snapshot": snapshot, "title": "Three rules", "operations": steps });
    assert_eq!(b.ok("change.apply", apply).await["done"], 3);

    // Whoever asked goes away while the device is still at it.
    let commit = json!({ "source": panorama, "description": "Three rules", "push": [] });
    let (gone, during) = tokio::join!(b.send("change.commit", commit.clone()), async {
        tokio::time::sleep(Duration::from_millis(900)).await;
        let during = b.ok("app.unfinished", json!({})).await;
        assert!(b.app.cancel("change.commit"));
        during
    });
    assert_eq!(gone.unwrap_err().kind, FaultKind::Cancelled);
    assert_eq!(during, json!(["The commit on panorama-01 (LAB) is not finished"]));
    for _ in 0..100 {
        if len(&b.ok("app.unfinished", json!({})).await) == 0 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    let log = b.ok("activity.list", json!({ "text": "", "before": null, "limit": 1 })).await;
    assert_eq!((&log[0]["action"], &log[0]["outcome"]), (&json!("change.commit"), &json!("ok")), "{log}");
    assert_eq!(b.waiting(&panorama).await, Value::Null);

    let place = json!({ "type": "device", "source": b.source("br1-fw").await });
    let t = b.ok("terminal.open", json!({ "place": place, "columns": 80, "rows": 24 })).await;
    assert_eq!(b.ok("app.unfinished", json!({})).await, json!(["A console is open"]));
    b.ok("terminal.close", t["id"].clone()).await;
    assert_eq!(b.ok("app.unfinished", json!({})).await, json!([]));

    // The application ends in the middle of a change.
    let deed = json!({ "id": "d1", "action": "change.apply", "target": "panorama-01", "detail": "set 4", "change": [panorama, "A fourth"] });
    b.app.store.put("deed", "d1", &deed).unwrap();
    let Bench { app, folder } = b;
    app.close();
    drop(app);
    let keys = Keys::Other(Box::<Pocket>::default());
    let app = App::open_within(folder.path(), keys, Duration::from_secs(10)).unwrap();
    let b = Bench { app, folder };
    let log = b.ok("activity.list", json!({ "text": "", "before": null, "limit": 1 })).await;
    assert!(log[0]["outcome"].as_str().unwrap().starts_with("not known"), "{log}");
    assert_eq!(b.app.store.all::<Value>("deed").unwrap(), Vec::<Value>::new());
    b.ok("lab.start", json!({})).await;
    let again = b.source("panorama-01").await;
    let cut: Value = b.app.store.get("waiting", &panorama).unwrap().unwrap();
    assert_eq!((&cut["title"], &cut["partial"]), (&json!("A fourth"), &json!(true)));
    b.app.store.put("waiting", &again, &cut).unwrap();
    let mut commit = commit;
    commit["source"] = json!(again);
    assert!(b.no("change.commit", commit).await.message.ends_with("Take it back first."));
    b.ok("change.discard", json!(again)).await;
    assert_eq!(b.waiting(&again).await, Value::Null);
}

/// Everything that can be stored about a firewall.
async fn use_everything(b: &Bench, source: &str) {
    b.ok("config.fetch", json!(source)).await;
    let on = json!({ "source": source });
    b.ok("policy.rules", json!({ "on": on, "offset": 0, "limit": 10 })).await;
    b.ok("policy.readHits", on.clone()).await;
    let a = b.ok("audit.run", on).await;
    let i = a["report"]["checks"].as_array().unwrap().iter().position(|c| len(&c["findings"]) > 0).unwrap();
    let check = &a["report"]["checks"][i]["check"]["id"];
    let subjects = [&a["subjects"][i][0]];
    let e = json!({ "source": source, "check": check, "subjects": subjects, "reason": "Known" });
    b.ok("audit.accept", e).await;
    b.ok("device.keep", json!({ "source": source, "label": "Before" })).await;
    let login = json!({ "source": source, "user": "admin", "port": 22, "password": "vertex-lab", "known": null, "oldAlgorithms": false });
    b.ok("terminal.setLogin", login).await;
    b.ok("bundles.fetch", json!(source)).await;
    b.ok("policy.outside", json!({ "source": source, "zones": [{ "zone": "outside", "outside": true }] }))
        .await;
    b.ok("observe.switch", json!({ "sources": [source], "on": true })).await;
    let read = async || len(&b.ok("observe.state", json!(source)).await["metrics"]) > 0;
    for _ in 0..200 {
        if read().await {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert!(read().await, "nothing was measured");
    b.ok("observe.switch", json!({ "sources": [source], "on": false })).await;
    let waiting = json!({ "title": "Two rules", "at": 1, "partial": false });
    b.app.store.put("waiting", source, &waiting).unwrap();
    let alert = json!({
        "signature": "syn-flood", "title": "Flood", "severity": "critical", "subject": null, "since": 1,
        "lastSeen": 2, "evidence": [], "meaning": "", "advice": [], "commands": [], "runbook": null,
    });
    let alert = json!({ "source": source, "name": "fw", "alert": alert, "cleared": 2 });
    b.app.store.put("alert", &format!("{source}|syn-flood||1"), &alert).unwrap();
}

/// What is stored about a connection or the devices behind it.
fn stored(b: &Bench, connection: &str) -> Vec<&'static str> {
    let of = |id: &str| id.split(['/', '|']).next() == Some(connection);
    let s = &b.app.store;
    let all = |kind: &str| s.all::<Value>(kind).unwrap();
    let said = |kind: &str| all(kind).iter().any(|v| of(v["source"].as_str().unwrap()));
    let named = |kind: &str| s.remove_of(kind, connection).unwrap() > 0;
    let below = format!("{connection}/0017");
    let kinds = [
        ("configurations", s.snapshots(None).unwrap().iter().any(|x| of(&x.source))),
        ("measurements", [connection, &below].iter().any(|x| !s.metrics(x).unwrap().is_empty())),
        ("alert", said("alert")),
        ("exception", said("exception")),
        ("facts", said("facts")),
        ("connection", named("connection")),
        ("lab", named("lab")),
        ("baseline", named("baseline")),
        ("console", named("console")),
        ("outside", named("outside")),
        ("score", named("score")),
        ("waiting", named("waiting")),
        ("watch", named("watch")),
        ("secret", b.app.vault.contains(&format!("console:{connection}"))),
        ("secret below", b.app.vault.contains(&format!("console:{below}"))),
        ("key", b.app.vault.contains(&format!("key:{connection}"))),
    ];
    kinds.into_iter().filter(|k| k.1).map(|k| k.0).collect()
}

fn files_in(b: &Bench, folder: &str) -> Vec<String> {
    let Ok(all) = std::fs::read_dir(b.folder.path().join(folder)) else { return Vec::new() };
    let mut names: Vec<String> =
        all.flatten().map(|f| f.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    names
}

/// The same data in an application of its own, as if the computer had lost its
/// power: only the files are left.
fn cut_off(b: &Bench) -> Bench {
    let folder = tempfile::tempdir().unwrap();
    copy_all(b.folder.path(), folder.path());
    let app = App::open(folder.path(), Keys::Other(Box::<Pocket>::default())).unwrap();
    Bench { app, folder }
}

/// Nothing simulated is taken for something real, and nothing of it stays,
/// whether the application ends as it should or not. What is real stays, until
/// its connection is removed.
#[tokio::test(flavor = "multi_thread")]
async fn nothing_stays_of_the_lab() {
    let b = Bench::new(true).await;
    let panorama = b.source("panorama-01").await;
    let hq = b.source("hq-fw-a").await;
    // One that does not say that it is simulated counts as a real one.
    let own = Lab::start(None).await.unwrap();
    let real = b.connect(&own, "br1-fw").await;
    use_everything(&b, &hq).await;
    use_everything(&b, &real).await;
    // A firewall that was behind this connection once.
    let below = format!("{real}/0017");
    b.app.store.add_snapshot(&below, b"<config/>", "then").unwrap();
    b.app
        .store
        .put("console", &below, &json!({ "user": "a", "port": 22, "known": null, "oldAlgorithms": false }))
        .unwrap();
    b.app.vault.put(&format!("console:{below}"), &"secret".to_owned().into()).unwrap();

    let all = b.ok("sources.list", json!({})).await;
    let from = |lab: bool| all.as_array().unwrap().iter().filter(|s| s["lab"] == lab).count();
    assert_eq!((from(true), from(false)), (11, 2), "{all}");
    // Both have the same content release, but only one of them is Palo Alto's.
    assert_eq!(files_in(&b, "applications"), ["9051-9874.xml", "lab-9051-9874.xml"]);
    assert_eq!(files_in(&b, "files").len(), 2);
    let said = b.ok("activity.list", json!({ "text": "", "before": null, "limit": 100 })).await;
    let said = said.as_array().unwrap().iter();
    let said: Vec<String> =
        said.map(|e| format!("{} {} {}", e["action"], e["target"], e["detail"])).collect();
    for (name, marked) in [("hq-fw-a", true), ("br1-fw", false)] {
        let about: Vec<_> = said.iter().filter(|s| s.contains(name)).collect();
        assert!(about.len() > 1 && about.iter().all(|s| s.contains("(LAB)") == marked), "{about:?}");
    }

    let everything = [
        "configurations",
        "measurements",
        "alert",
        "exception",
        "facts",
        "connection",
        "baseline",
        "console",
        "outside",
        "score",
        "waiting",
        "secret",
        "secret below",
        "key",
    ];
    // Asked in a copy, because asking takes them away.
    let probe = cut_off(&b);
    assert_eq!(stored(&probe, &real), everything);
    // It was cleared when the copy was opened.
    assert_eq!(stored(&probe, &panorama), Vec::<&str>::new());
    let lists_and_scores =
        |b: &Bench| ["lists", "score"].map(|kind| b.app.store.all::<Value>(kind).unwrap().len());
    assert_eq!((lists_and_scores(&b), lists_and_scores(&probe)), ([2, 2], [1, 0]));

    // The other way: it ends as it should, while both are watched.
    b.ok("observe.switch", json!({ "sources": [hq, real], "on": true })).await;
    let Bench { app, folder } = b;
    app.close();
    drop(app);
    let place = folder.path().join("vertex.db");
    let ended = vertex_store::Store::open(&place, [7; 32]).unwrap();
    assert_eq!(ended.remove_of("lab", &panorama).unwrap(), 0);
    assert!(ended.snapshots(None).unwrap().iter().all(|s| !s.source.starts_with(&panorama)));
    assert_eq!(ended.get::<String>("watch", &real).unwrap().as_ref(), Some(&real));
    assert_eq!(ended.get::<String>("watch", &hq).unwrap(), None);
    drop(ended);

    let keys = Keys::Other(Box::<Pocket>::default());
    let app = App::open_within(folder.path(), keys, Duration::from_secs(10)).unwrap();
    let ended = Bench { app, folder };
    for b in [&probe, &ended] {
        let left = b.ok("sources.list", json!({})).await;
        assert!(left.as_array().unwrap().iter().all(|s| s["lab"] == false) && len(&left) > 0, "{left}");
        assert_eq!(files_in(b, "applications"), ["9051-9874.xml"]);
        assert_eq!(files_in(b, "files").len(), 1);
        assert_eq!(b.ok("activity.check", json!({})).await["brokenAt"], Value::Null);
    }
    // A connection that is removed takes everything with it as well.
    ended.ok("connections.remove", json!(real)).await;
    assert_eq!(stored(&ended, &real), Vec::<&str>::new());
    assert_eq!(lists_and_scores(&ended), [0, 0]);
    // A file that came from it is a source of its own.
    let left = ended.ok("sources.list", json!({})).await;
    assert_eq!((len(&left), &left[0]["kind"]), (1, &json!("file")), "{left}");
}

fn copy_all(from: &std::path::Path, to: &std::path::Path) {
    std::fs::create_dir_all(to).unwrap();
    for f in std::fs::read_dir(from).unwrap().flatten() {
        let (name, to) = (f.file_name(), to.join(f.file_name()));
        // The first is locked, the second one the database makes again.
        if name == "in-use" || name == "vertex.db-shm" {
            continue;
        }
        if f.file_type().unwrap().is_dir() {
            copy_all(&f.path(), &to);
        } else {
            std::fs::copy(f.path(), to).unwrap();
        }
    }
}

/// `vertex lab` in another window, or on another computer.
#[tokio::test(flavor = "multi_thread")]
async fn a_lab_somewhere_else_is_noticed() {
    let own = Lab::start(None).await.unwrap();
    own.declare();
    let b = Bench::new(false).await;
    let id = b.connect(&own, "br2-fw").await;
    b.ok("config.fetch", json!(id)).await;
    let s = b.ok("sources.list", json!({})).await;
    assert_eq!((len(&s), &s[0]["lab"], &s[0]["name"]), (1, &json!(true), &json!("br2-fw")), "{s}");
    let what = json!({ "type": "rules", "on": { "source": id }, "everywhere": false, "filter": null });
    let d = b.ok("reports.preview", what.clone()).await;
    assert_eq!(d["simulated"], true, "{d}");
    let f = b.ok("reports.write", json!({ "what": what, "format": "csv" })).await;
    assert!(f["name"].as_str().unwrap().contains("-lab"), "{}", f["name"]);
    assert_eq!(b.app.store.get::<Value>("connection", &id).unwrap(), None);
    b.ok("connections.remove", json!(id)).await;
    assert_eq!(b.app.store.snapshots(None).unwrap().len(), 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn cleaning_up_changes_no_traffic() {
    let b = Bench::new(true).await;
    let panorama = b.source("panorama-01").await;
    let on = dg(&panorama, "Headquarters");
    let options = json!({ "shadowed": true, "redundant": true, "expired": true, "disabled": true, "objects": true, "disableOnly": false });
    let c = b.ok("change.cleanup", json!({ "on": on, "options": options, "keep": [] })).await;
    assert!(len(&c["plan"]["rules"]) > 0 && c["plan"]["proven"] == true, "{}", c["plan"]);
    assert_eq!(len(&c["operations"]), len(&c["plan"]["rules"]) + len(&c["plan"]["objects"]));
    let before = c["snapshot"].clone();
    let r = b.ok("change.apply", json!({ "source": panorama, "snapshot": before, "title": "Cleanup", "operations": c["operations"] })).await;
    assert_eq!(r["problem"], Value::Null, "{r}");
    b.ok("change.commit", json!({ "source": panorama, "description": "Cleanup", "push": [] })).await;
    let cmp = json!({ "before": { "source": panorama, "snapshot": before }, "after": { "source": panorama }, "everywhere": true });
    let d = b.ok("change.compare", cmp).await;
    assert!(len(&d["changes"]) > 0 && len(&d["policies"]) > 0);
    for p in d["policies"].as_array().unwrap() {
        assert_eq!(p["equivalent"], true, "{p}");
    }
    // Real sessions agree, and the logs agree with what is worked out here.
    let hq = b.source("hq-fw-a").await;
    let old = json!({ "source": panorama, "snapshot": before, "target": { "type": "scope", "name": "Headquarters" } });
    let replay = json!({
        "trial": { "type": "between", "before": old, "after": on }, "device": hq, "filter": "", "sessions": 5000
    });
    let r = b.ok("change.replay", replay).await;
    let (all, same, agrees) =
        (r["sessions"].as_f64().unwrap(), r["same"].as_f64().unwrap(), r["agrees"].as_f64().unwrap());
    assert!(all > 500.0 && same == all && agrees / all > 0.95, "{r}");
    // Lists that only the firewall can read come first, but the log says how it went.
    assert!(r["unsure"].as_f64().unwrap() <= all - agrees, "{r}");
}

#[tokio::test(flavor = "multi_thread")]
async fn logged_sessions_show_whom_a_request_concerns() {
    let b = Bench::new(true).await;
    let panorama = b.source("panorama-01").await;
    let wish = |place: &str, action: &str, asked: Value| {
        let mut q = json!({ "from": [], "to": [], "source": [], "destination": [], "sourceExcept": [],
            "destinationExcept": [], "applications": [], "services": [], "users": [], "resident": false });
        q.as_object_mut().unwrap().extend(asked.as_object().unwrap().clone());
        json!({ "on": dg(&panorama, place), "question": q, "action": action, "name": "Wish" })
    };
    let replay = async |wish: &Value, extend: &Value, device: &str, filter: &Value| {
        let device = b.source(device).await;
        let trial = json!({ "type": "wish", "wish": wish, "extend": extend });
        json!({ "trial": trial, "device": device, "filter": filter, "sessions": 1000 })
    };
    let number = |v: &Value| v.as_f64().unwrap();
    let none = Value::Null;

    // A camera is blocked before anybody knows what it speaks. A rule for a port
    // lets it through, a rule for an application perhaps.
    let cameras = json!({ "from": ["devices"], "to": ["wan"], "source": ["10.10.240.0/24"], "destination": ["10.20.40.50"] });
    let mut by_port = wish("Headquarters", "allow", cameras.clone());
    by_port["question"]["services"] = json!(["tcp/554"]);
    let mut by_name = wish("Headquarters", "allow", cameras);
    by_name["question"]["applications"] = json!(["rtsp"]);
    for (wish, certain) in [(&by_port, true), (&by_name, false)] {
        let p = b.ok("change.propose", wish.clone()).await;
        let expected =
            "( addr.src in 10.10.240.0/24 ) and ( addr.dst in 10.20.40.50 ) and ( port.dst eq 554 )";
        assert_eq!(p["log"], expected);
        let r = b.ok("change.replay", replay(wish, &none, "hq-fw-a", &p["log"]).await).await;
        let (found, other) = if certain { ("different", "perhaps") } else { ("perhaps", "different") };
        assert!(number(&r["sessions"]) > 50.0 && r["agrees"] == r["sessions"] && r["same"] == 0.0, "{r}");
        assert_eq!((len(&r[found]), len(&r[other])), (1, 0), "{r}");
        let one = &r[found][0];
        assert_eq!((&one["beforeName"], &one["beforeAction"]), (&json!("interzone-default"), &json!("deny")));
        assert_eq!((&one["afterName"], &one["afterAction"]), (&json!("Wish"), &json!("allow")));
        assert_eq!(one["sessions"], r["sessions"]);
    }

    // Whoever still uses what is to be blocked is known by name.
    let ssh = json!({ "from": ["inside"], "to": ["wan"], "destination": ["10.60.10.0/24"], "applications": ["ssh"] });
    let ssh = wish("Headquarters", "deny", ssh);
    let p = b.ok("change.propose", ssh.clone()).await;
    assert_eq!(p["log"], "( zone.src eq inside ) and ( addr.dst in 10.60.10.0/24 ) and ( app eq ssh )");
    // What is not wanted is not wanted on any port.
    let set = p["operations"].as_array().unwrap().iter().find(|o| o["action"] == "set").unwrap();
    assert!(set["element"].as_str().unwrap().contains("<service><member>any</member></service>"), "{set}");
    let r = b.ok("change.replay", replay(&ssh, &none, "hq-fw-a", &p["log"]).await).await;
    assert_eq!((len(&r["different"]), &r["different"][0]["afterAction"]), (1, &json!("deny")), "{r}");
    assert!(r["different"][0]["examples"][0][0].as_str().unwrap().contains(" by lab\\"), "{r}");
    // The log is searched to its end where there is less than was asked for.
    let telnet =
        wish("Headquarters", "deny", json!({ "destination": ["192.0.2.200"], "applications": ["telnet"] }));
    let r = b
        .ok("change.replay", replay(&telnet, &none, "hq-fw-a", &json!("( addr.dst in 192.0.2.200 )")).await)
        .await;
    assert_eq!((&r["sessions"], &r["searched"]), (&json!(0.0), &json!("all")), "{r}");
    assert!(r["since"].as_str().unwrap().starts_with("20"), "{r}");

    // A rule in a group above is judged by the whole policy of the firewall.
    let web = json!({ "from": ["wan"], "to": ["web"], "source": ["10.60.20.0/24"], "destination": ["10.20.10.56/31"], "services": ["tcp/443"] });
    let web = wish("Datacenters", "allow", web);
    let p = b.ok("change.propose", web.clone()).await;
    let r = b.ok("change.replay", replay(&web, &none, "dc1-fw-a", &p["log"]).await).await;
    assert!(number(&r["sessions"]) > 50.0 && r["agrees"] == r["sessions"], "{r}");
    assert_eq!((len(&r["different"]), &r["different"][0]["sessions"]), (1, &r["sessions"]), "{r}");
    let e = b.no("change.replay", replay(&web, &none, "hq-fw-a", &p["log"]).await).await;
    assert_eq!(e.message, "hq-fw-a does not get its rules from Datacenters. Choose a firewall that does");

    // A branch could get the rules of the headquarters, or the other way round.
    let (hq, branches) = (dg(&panorama, "Headquarters"), dg(&panorama, "Branches"));
    for (before, after, device) in
        [(&branches, &hq, "br1-fw"), (&hq, &branches, "br1-fw"), (&hq, &branches, "hq-fw-a")]
    {
        let trial = json!({ "type": "between", "before": before, "after": after });
        let q = json!({ "trial": trial, "device": b.source(device).await, "filter": "", "sessions": 1000 });
        let r = b.ok("change.replay", q).await;
        // The log agrees with the rules that are really there.
        let own = before["target"]["name"] == if device == "br1-fw" { "Branches" } else { "Headquarters" };
        let agrees = number(&r["agrees"]) / number(&r["sessions"]);
        assert!(if own { agrees > 0.95 } else { agrees < 0.95 }, "{device}: {r}");
        assert!(len(&r["different"]) > 0, "{device}: {r}");
    }
    let trial = json!({ "type": "between", "before": hq, "after": branches });
    let q = json!({ "trial": trial, "device": b.source("dc2-fw").await, "filter": "", "sessions": 1000 });
    assert!(
        b.no("change.replay", q).await.message.starts_with("dc2-fw does not get its rules from Branches")
    );

    // An extended rule still takes what it took before.
    let more = json!({ "from": ["wan"], "to": ["web"], "source": ["10.10.16.0/20"], "destination": ["10.20.10.24"],
        "applications": ["ssl", "web-browsing", "ssh"], "users": ["lab\\grp-sales"] });
    let more = wish("Datacenters", "allow", more);
    let p = b.ok("change.propose", more.clone()).await;
    let x = &p["extend"][0];
    assert_eq!((&x["rule"]["name"], &x["values"]), (&json!("CRM-Users"), &json!(["ssh"])), "{x}");
    let r = b
        .ok(
            "change.replay",
            replay(&more, &x["rule"]["at"], "dc1-fw-a", &json!("( rule eq 'CRM-Users' )")).await,
        )
        .await;
    assert!(number(&r["sessions"]) > 50.0 && r["same"] == r["sessions"], "{r}");
    let kept = &r["kept"][0];
    assert_eq!((&kept["beforeName"], &kept["afterName"]), (&json!("CRM-Users"), &json!("CRM-Users")), "{r}");

    // A rule in the place of the headquarters comes after those of the campus.
    let web = json!({ "from": ["inside"], "to": ["outside"], "applications": ["ssl"] });
    let web = wish("Headquarters", "deny", web);
    let r = b.ok("change.replay", replay(&web, &none, "hq-fw-a", &json!("( app eq ssl )")).await).await;
    assert!(r["kept"].as_array().unwrap().iter().any(|k| k["afterName"] == "Web"), "{r}");
    // A protocol without ports is asked for by name.
    let p =
        wish("Headquarters", "allow", json!({ "destination": ["10.20.10.24"], "applications": ["ping"] }));
    assert_eq!(b.ok("change.propose", p).await["log"], "( addr.dst in 10.20.10.24 ) and ( proto eq icmp )");
}

#[tokio::test(flavor = "multi_thread")]
async fn devices_answer_and_are_judged() {
    let b = Bench::new(true).await;
    let all = b.ok("sources.list", json!({})).await;
    let ids: Vec<&Value> = all.as_array().unwrap().iter().map(|s| &s["id"]).collect();
    let mut events = b.app.events();
    let f = b.ok("fleet.check", json!(ids)).await;
    assert_eq!(len(&f), 10);
    let mut items = 0;
    while let Ok(e) = events.try_recv() {
        items += usize::from(matches!(e, AppEvent::Item { .. }));
    }
    assert_eq!(items, 10);
    for d in f.as_array().unwrap() {
        assert!(d["problem"].is_null() && len(&d["health"]) > 3, "{d}");
        let missing = d["facts"]["missing"].as_object().unwrap();
        assert!(missing.is_empty(), "{}: {missing:?}", d["name"]);
    }

    let hq = b.source("hq-fw-a").await;
    let kept = b.ok("device.keep", json!({ "source": hq, "label": "before" })).await;
    b.ok("lab.trouble", json!({ "trouble": "tunnelDown", "on": true, "minutesAgo": 5.0 })).await;
    let d = b.ok("device.compareKept", json!({ "before": kept["id"] })).await;
    assert!(len(&d["differences"]) > 0, "{d}");
    b.ok("lab.trouble", json!({ "trouble": "tunnelDown", "on": false, "minutesAgo": 0.0 })).await;

    for kind in b.ok("logs.kinds", json!({})).await.as_array().unwrap() {
        let q = json!({ "source": hq, "query": { "kind": kind, "filter": "", "limit": 20, "skip": 0 } });
        let p = b.ok("logs.query", q).await;
        assert!(len(&p["columns"]) > 2, "{kind}");
    }
    let s = b.ok("sessions.list", json!({ "source": hq, "filter": [["application", "ssl"]] })).await;
    assert!(len(&s) > 0);
    let r = b
        .ok("commands.run", json!({ "sources": [hq], "commands": ["show system info", "show session info"] }))
        .await;
    assert!(r[0]["outputs"][0]["text"].as_str().unwrap().contains("hq-fw-a"), "{r}");
    let r = b
        .ok(
            "api.raw",
            json!({ "source": hq, "form": [["type", "op"], ["cmd", "<show><clock></clock></show>"]] }),
        )
        .await;
    assert!(r["xml"].as_str().unwrap().contains("success"), "{r}");
    let restart = json!([["type", "op"], ["cmd", "<request><restart><system/></restart></request>"]]);
    let refused = b.no("api.raw", json!({ "source": hq, "form": restart })).await;
    assert_eq!(refused.kind, FaultKind::Unconfirmed);

    // Every procedure runs from start to end.
    for book in b.ok("runbooks.list", json!({})).await.as_array().unwrap() {
        let mut inputs = serde_json::Map::new();
        for i in book["inputs"].as_array().unwrap() {
            inputs.insert(
                i["id"].as_str().unwrap().to_owned(),
                i["example"].as_str().map_or(json!("10.10.20.15"), |e| json!(e)),
            );
        }
        let mut results = Vec::new();
        for n in 0..len(&book["steps"]) {
            let q = json!({ "run": "r1", "source": hq, "runbook": book["id"], "step": n, "inputs": inputs });
            results.push(b.ok("runbooks.step", q).await);
        }
        b.ok("runbooks.conclude", json!({ "runbook": book["id"], "results": results })).await;
    }

    for table in ["local", "received", "advertised"] {
        b.ok("network.bgpRoutes", json!({ "source": hq, "table": table })).await;
    }
    b.ok("network.ospfDatabase", json!(hq)).await;
    assert!(len(&b.ok("network.userMappings", json!(hq)).await) > 0);
    let panorama = b.source("panorama-01").await;
    let u = b.ok("network.userRules", dg(&panorama, "Headquarters")).await;
    assert!(len(&u["rules"]) > 0 && u["mapped"].as_u64().unwrap() > 0, "{u}");
    let t = b.ok("network.topology", json!([panorama])).await;
    let firewalls = t["nodes"].as_array().unwrap().iter().filter(|n| n["kind"] == "firewall").count();
    // Two pairs count as one each, and one firewall stands alone.
    assert_eq!(firewalls, 6, "{t}");
    assert!(t["links"].as_array().unwrap().iter().any(|l| l["kind"] == "tunnel"));
    let csv = "network,name\n10.10.0.0/16,Headquarters\n";
    let data = base64::engine::general_purpose::STANDARD.encode(csv);
    b.ok("network.importPlan", json!({ "type": "data", "name": "plan.csv", "data": data })).await;
    let p = b.ok("network.plan", json!([panorama])).await;
    assert!(p["planned"] == 1 && p["unplanned"].as_u64().unwrap() > 0, "{}", p["unplanned"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn files_are_fetched_from_firewalls() {
    let b = Bench::new(true).await;
    let source = b.source("hq-fw-a").await;
    let file = b.ok("bundles.fetch", json!(source)).await;
    assert!(file["support"] == true && file["lab"] == true && !file["snapshot"].is_null(), "{file}");
    let info = b.ok("bundles.open", json!(file["id"])).await;
    assert_eq!(info["hostname"], "hq-fw-a");
    let q = json!({ "source": file["id"], "command": "show system info", "offset": 0, "limit": 100 });
    assert!(b.ok("bundles.text", q).await["lines"].to_string().contains("sw-version"));
    let q = json!({ "source": file["id"], "pattern": "key installed", "within": "var/log/pan/ikemgr" });
    let found = b.ok("bundles.search", q).await;
    assert!(len(&found["lines"]) > 0 && found["more"] == 0, "{found}");
    assert!(len(&b.ok("bundles.health", json!(file["id"])).await) > 5);

    let mut files = Vec::new();
    for (name, stage) in
        [("rx.pcap", "receive"), ("fw.pcap", "firewall"), ("tx.pcap", "transmit"), ("drop.pcap", "drop")]
    {
        let c = b.ok("captures.fetch", json!({ "source": source, "name": name })).await;
        assert!(c["summary"]["packets"].as_u64().unwrap() > 2, "{c}");
        files.push(json!({ "stage": stage, "id": c["id"] }));
    }
    let report = b.ok("captures.stages", json!(files)).await;
    let verdicts: Vec<&str> =
        report["flows"].as_array().unwrap().iter().map(|f| f["verdict"].as_str().unwrap()).collect();
    for wanted in
        ["The firewall drops it", "Leaves, but nothing comes back", "The server refuses or ends it", "Passes"]
    {
        assert!(verdicts.contains(&wanted), "{wanted}: {verdicts:?}");
    }
    let translated = report["flows"].as_array().unwrap().iter().any(|f| !f["translated"].is_null());
    assert!(translated, "{report}");
}

#[tokio::test(flavor = "multi_thread")]
async fn trouble_is_noticed_while_watching() {
    let b = Bench::new(true).await;
    let hq = b.source("dc1-fw-a").await;
    let mut events = b.app.events();
    b.ok("observe.switch", json!({ "sources": [hq], "on": true })).await;
    let wait = async |events: &mut tokio::sync::broadcast::Receiver<AppEvent>,
                      what: fn(&AppEvent) -> bool| {
        tokio::time::timeout(Duration::from_secs(30), async {
            loop {
                if let Ok(e) = events.recv().await
                    && what(&e)
                {
                    return e;
                }
            }
        })
        .await
        .expect("nothing happened")
    };
    wait(&mut events, |e| matches!(e, AppEvent::Reading { .. })).await;
    let s = b.ok("observe.state", json!(hq)).await;
    assert!(len(&s["metrics"]) > 10 && len(&s["states"]) > 3, "{s}");
    b.ok("lab.trouble", json!({ "trouble": "flood", "on": true, "minutesAgo": 10.0 })).await;
    let mut raised = Value::Null;
    // A flood has to last twenty seconds before anybody is called.
    for _ in 0..25 {
        tokio::time::sleep(Duration::from_millis(1500)).await;
        b.ok("observe.hurry", json!(hq)).await;
        wait(&mut events, |e| matches!(e, AppEvent::Reading { .. })).await;
        raised = b.ok("observe.state", json!(hq)).await["alerts"].clone();
        if len(&raised) > 0 {
            break;
        }
    }
    assert!(len(&raised) > 0, "{raised}");
    assert_eq!(raised[0]["signature"], "syn-flood", "{raised}");
    let s = b.ok("observe.state", json!(hq)).await;
    let now = s["metrics"][0]["at"].as_i64().unwrap() + 1000;
    let names: Vec<&Value> = s["metrics"].as_array().unwrap().iter().take(3).map(|m| &m["name"]).collect();
    let q = json!({ "source": hq, "metrics": names, "from": now - 600_000, "to": now, "points": 100 });
    let series = b.ok("observe.series", q).await;
    assert!(len(&series) == 3 && len(&series[0]["points"]) > 0, "{series}");
    b.ok("observe.explain", json!({ "source": hq, "from": now - 60_000, "to": now })).await;
    assert_eq!(len(&b.ok("observe.all", json!({})).await), 1);
    b.ok("observe.history", Value::Null).await;
    b.ok("observe.switch", json!({ "sources": [hq], "on": false })).await;
    assert_eq!(len(&b.ok("observe.all", json!({})).await), 0);
}

/// Asks again until something is as wanted.
async fn until(b: &Bench, method: &str, params: Value, wanted: impl Fn(&Value) -> bool) -> Value {
    let mut last = Value::Null;
    for _ in 0..400 {
        last = b.ok(method, params.clone()).await;
        if wanted(&last) {
            return last;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("{method} never became what it should: {last}")
}

/// Panorama calls a push fine although a firewall never got it.
#[tokio::test(flavor = "multi_thread")]
async fn a_firewall_that_missed_the_policy_is_named() {
    let b = Bench::new(true).await;
    let panorama = b.source("panorama-01").await;
    b.ok("lab.trouble", json!({ "trouble": "cutOff", "on": true, "minutesAgo": 1 })).await;
    let q = json!({ "source": panorama, "description": "Printer", "push": ["Branches"] });
    let done = b.ok("change.commit", q).await;
    let push = &done["push"];
    assert_eq!(
        (&push["result"], &push["done"], &push["ok"]),
        (&json!("OK"), &json!(true), &json!(false)),
        "{push}"
    );
    let left: Vec<&str> = push["devices"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|d| d["result"] != "OK")
        .map(|d| d["name"].as_str().unwrap())
        .collect();
    assert_eq!(left, ["br2-fw"]);
    let log = b.ok("activity.list", json!({ "text": "", "before": null, "limit": 5 })).await;
    let line = log.as_array().unwrap().iter().find(|e| e["action"] == "change.push").unwrap();
    let outcome = line["outcome"].as_str().unwrap();
    assert!(
        outcome.starts_with("failed: ") && outcome.ends_with("br2-fw: Device is not connected"),
        "{line}"
    );

    // Nobody watches it. Panorama answers in its place, and it is not there
    // because of that.
    let br2 = b.source("br2-fw").await;
    let e = b.no("network.userMappings", json!(br2)).await;
    assert_eq!((e.kind, e.message.as_str()), (FaultKind::Unreachable, "br2-fw is not connected to Panorama"));
    let state = async |id: &str| {
        let all = b.ok("sources.list", json!({})).await;
        all.as_array().unwrap().iter().find(|s| s["id"] == id).unwrap()["state"].clone()
    };
    assert_eq!(state(&br2).await["reachable"], false);
    b.ok("lab.trouble", json!({ "trouble": "cutOff", "on": false, "minutesAgo": 0 })).await;
    b.ok("network.userMappings", json!(br2)).await;
    assert_eq!(state(&br2).await["reachable"], true);
}

/// Whoever says nothing must not look as if everything was fine.
#[tokio::test(flavor = "multi_thread")]
async fn silence_is_not_good_news() {
    let b = Bench::new(false).await;
    let lab = Lab::start(None).await.unwrap();
    b.ok("vault.change", json!({ "type": "setPassword", "password": "correct horse battery" })).await;
    let hq = b.connect(&lab, "hq-fw-a").await;
    b.ok("observe.switch", json!({ "sources": [hq], "on": true })).await;
    let all = until(&b, "observe.all", json!({}), |v| !v[0]["heard"].is_null()).await;
    assert_eq!((&all[0]["held"], &all[0]["missing"], len(&all[0]["alerts"])), (&Value::Null, &json!(0), 0));

    // Something is wrong when the application ends.
    let alert = json!({
        "signature": "tunnel-down", "title": "Tunnel is down", "severity": "critical", "subject": "Branch-1",
        "since": 1000, "lastSeen": 2000, "evidence": [], "meaning": "", "advice": [], "commands": [],
        "runbook": null,
    });
    let planted = json!({ "source": hq, "name": "hq-fw-a", "alert": alert, "cleared": null });
    b.app.store.put("alert", &format!("{hq}|tunnel-down|Branch-1|1000"), &planted).unwrap();
    // One of a neighbour with a similar name is none of its business.
    let other = json!({ "source": format!("{hq}/0017"), "name": "x", "alert": alert, "cleared": null });
    b.app.store.put("alert", &format!("{hq}/0017|tunnel-down|Branch-1|1000"), &other).unwrap();

    // It starts again, and nobody has opened the vault yet.
    let b = cut_off(&b);
    let mut events = b.app.events();
    b.app.start();
    let all = until(&b, "observe.all", json!({}), |v| len(v) == 1 && !v[0]["held"].is_null()).await;
    assert_eq!((&all[0]["held"]["kind"], &all[0]["heard"]), (&json!("locked"), &Value::Null), "{all}");
    assert_eq!((len(&all[0]["alerts"]), &all[0]["alerts"][0]["since"]), (1, &json!(1000)), "{all}");
    assert!(matches!(events.recv().await, Ok(AppEvent::Sources)));
    assert!(matches!(events.recv().await, Ok(AppEvent::Alerts { news, .. }) if news.is_empty()));

    // From now on it answers, but not everything.
    lab.meddle(|_, f| {
        let refused = |_| {
            r#"<response status="error" code="17"><msg><line>No such thing</line></msg></response>"#.into()
        };
        f.get("cmd").is_some_and(|c| c.contains("<bgp>")).then_some(Fate::Altered(refused))
    });
    b.ok("vault.change", json!({ "type": "unlock", "password": "correct horse battery" })).await;
    // At once, and not at the next beat.
    let all = until(&b, "observe.all", json!({}), |v| !v[0]["heard"].is_null()).await;
    assert_eq!((&all[0]["held"], &all[0]["missing"]), (&Value::Null, &json!(1)), "{all}");
    // Whether that tunnel has recovered shows within the next minutes.
    assert_eq!(len(&all[0]["alerts"]), 1, "{all}");
    let state = b.ok("observe.state", json!(hq)).await;
    assert_eq!(state["missing"]["bgp"], "The device answered: No such thing", "{}", state["missing"]);

    // It does not answer any more, which is no reason to forget what it said.
    lab.meddle(|_, _| Some(Fate::Lost));
    let away =
        |v: &Value| v.as_array().unwrap().iter().any(|s| s["name"] == "reachable" && s["value"] == "no");
    b.ok("observe.hurry", json!(hq)).await;
    until(&b, "observe.state", json!(hq), |v| away(&v["states"])).await;
    let now = b.ok("observe.all", json!({})).await;
    assert_eq!(
        (&now[0]["heard"], &now[0]["missing"], len(&now[0]["alerts"])),
        (&all[0]["heard"], &json!(1), 1)
    );

    // Nobody watches it any more, so nobody knows how it goes on.
    b.ok("observe.switch", json!({ "sources": [hq], "on": false })).await;
    let past = b.ok("observe.history", json!(hq)).await;
    let alerts = &past["alerts"];
    assert!(len(alerts) == 1 && alerts[0]["cleared"].as_i64() > Some(2000) && past["more"] == 0, "{past}");
}

#[tokio::test(flavor = "multi_thread")]
async fn reports_come_out_in_every_format() {
    let b = Bench::new(true).await;
    let panorama = b.source("panorama-01").await;
    let hq = b.source("hq-fw-a").await;
    let on = dg(&panorama, "Headquarters");
    let a = b.ok("audit.run", on.clone()).await;
    assert!(a["report"]["score"].is_number() && len(&a["history"]) == 1, "{}", a["report"]["score"]);
    let i = a["report"]["checks"].as_array().unwrap().iter().position(|c| len(&c["findings"]) > 0).unwrap();
    let check = &a["report"]["checks"][i];
    let e = json!({ "source": panorama, "check": check["check"]["id"], "subjects": [a["subjects"][i][0]], "reason": "Known and wanted" });
    let e = b.ok("audit.accept", e).await;
    let again = b.ok("audit.run", on.clone()).await;
    assert!(len(&again["accepted"]) >= 1);
    b.ok("audit.withdraw", e[0]["id"].clone()).await;

    let item = json!({ "at": 0, "kind": "trace", "title": "Trace", "text": "Blocked", "note": "Look again", "link": "" });
    let case = json!({ "id": "", "title": "Cannot reach the portal", "reference": "INC-1", "state": "open", "summary": "", "createdAt": 0, "changedAt": 0, "items": [item] });
    let case = b.ok("cases.save", case).await;
    assert_eq!(b.ok("app.search", json!({ "text": "portal" })).await[0]["type"], "document");

    let packet = json!({ "source": "10.10.20.15", "destination": "8.8.8.8", "protocol": 6, "port": 443 });
    let options = json!({ "shadowed": true, "redundant": false, "expired": false, "disabled": false, "objects": false, "disableOnly": true });
    let subjects = [
        json!({ "type": "audit", "on": on, "everywhere": false }),
        json!({ "type": "audit", "on": on, "everywhere": true }),
        json!({ "type": "rules", "on": on, "everywhere": false, "filter": null }),
        json!({ "type": "rules", "on": on, "everywhere": true, "filter": "is:shadowed" }),
        json!({ "type": "exposure", "on": on, "everywhere": false }),
        json!({ "type": "exposure", "on": on, "everywhere": true }),
        json!({ "type": "cleanup", "request": { "on": on, "options": options, "keep": [] } }),
        json!({ "type": "comparison", "request": { "before": on, "after": on, "everywhere": false } }),
        json!({ "type": "trace", "request": { "on": on, "packet": packet, "liveRoutes": false } }),
        json!({ "type": "path", "request": { "on": { "source": panorama }, "packet": packet, "liveRoutes": true } }),
        json!({ "type": "fleet", "sources": [hq] }),
        json!({ "type": "case", "id": case["id"] }),
    ];
    for s in subjects {
        for format in ["html", "pdf", "xlsx", "docx", "markdown", "csv", "json"] {
            let f = b.ok("reports.write", json!({ "what": s, "format": format })).await;
            assert!(f["size"].as_u64().unwrap() > 30, "{} as {format}: {f}", s["type"]);
        }
        assert!(len(&b.ok("reports.preview", s).await["blocks"]) > 0);
    }
    let place = b.folder.path().join("audit.sarif");
    let f = b.ok("reports.sarif", json!({ "on": on, "everywhere": false, "path": place })).await;
    assert_eq!(f["data"], Value::Null);
    let sarif: Value = serde_json::from_slice(&std::fs::read(place).unwrap()).unwrap();
    let here = len(&sarif["runs"][0]["results"]);
    assert!(here > 0);

    // Everywhere, what a shared rule does wrong is said once, with all places that have the rule.
    let whole = b.ok("reports.sarif", json!({ "on": on, "everywhere": true })).await;
    let whole = base64::engine::general_purpose::STANDARD.decode(whole["data"].as_str().unwrap()).unwrap();
    let whole: Value = serde_json::from_slice(&whole).unwrap();
    let results = whole["runs"][0]["results"].as_array().unwrap();
    assert!(results.len() > here);
    let mut said: Vec<String> = results
        .iter()
        .map(|r| format!("{} {} {}", r["partialFingerprints"], r["message"], r["level"]))
        .collect();
    said.sort();
    let all = said.len();
    said.dedup();
    assert_eq!(said.len(), all, "a finding is listed twice");
    assert!(results.iter().any(|r| len(&r["properties"]["places"]) > 1));
    let outline = b.ok("policy.outline", json!({ "source": panorama })).await;
    let places: Vec<&str> =
        outline["places"].as_array().unwrap().iter().map(|p| p[0].as_str().unwrap()).collect();
    assert_eq!(places, ["Cloud", "Headquarters", "Branches", "Datacenter-1", "Datacenter-2"]);
    let d = b.ok("reports.preview", json!({ "type": "audit", "on": on, "everywhere": true })).await;
    let d = d.to_string();
    assert!(places.iter().all(|p| d.contains(p)) && d.contains("Part of the policy of"));
}

/// A device group is judged with the firewalls in it. Their names come from the
/// connection, and what is accepted for one counts for the others all the same.
#[tokio::test(flavor = "multi_thread")]
async fn a_group_is_audited_with_its_firewalls() {
    let b = Bench::new(true).await;
    let panorama = b.source("panorama-01").await;
    let on = dg(&panorama, "All-Sites");
    let of = |a: &Value, id: &str| {
        let checks = a["report"]["checks"].as_array().unwrap();
        let i = checks.iter().position(|c| c["check"]["id"] == id).unwrap();
        (checks[i].clone(), a["subjects"][i].as_array().unwrap().clone())
    };
    let firewalls = |c: &Value| -> Vec<String> {
        let all = c["findings"].as_array().unwrap().iter();
        all.map(|f| f["subject"]["firewall"].as_str().unwrap().to_owned()).collect()
    };

    let a = b.ok("audit.run", on.clone()).await;
    let (open, subjects) = of(&a, "management.interfaces");
    assert_eq!(firewalls(&open), ["dc1-fw-a", "dc1-fw-b"]);
    let what = "setting network/profiles/interface-management-profile/Installer on";
    assert_eq!(subjects, [json!(format!("{what} dc1-fw-a")), json!(format!("{what} dc1-fw-b"))]);
    let (sources, _) = of(&a, "management.sources");
    assert_eq!((&sources["state"]["type"], len(&sources["unknown"])), (&json!("skipped"), 8), "{sources}");

    let wanted = json!({ "source": panorama, "check": "management.interfaces", "subjects": [subjects[0]], "reason": "Until March" });
    b.ok("audit.accept", wanted).await;
    let again = b.ok("audit.run", on.clone()).await;
    assert_eq!(firewalls(&of(&again, "management.interfaces").0), ["dc1-fw-b"]);
    assert_eq!(len(&again["accepted"]), 1);

    // People read once what is the same on several firewalls. Whoever filters
    // rows gets one for each of them.
    let text = async |format: &str| {
        let what = json!({ "type": "audit", "on": dg(&panorama, "Datacenter-1"), "everywhere": false });
        let f = b.ok("reports.write", json!({ "what": what, "format": format })).await;
        String::from_utf8(
            base64::engine::general_purpose::STANDARD.decode(f["data"].as_str().unwrap()).unwrap(),
        )
        .unwrap()
    };
    let read = text("markdown").await;
    let zones: Vec<&str> = read.lines().filter(|l| l.contains("dc1-fw-a, dc1-fw-b")).collect();
    assert!(!zones.is_empty(), "{read}");
    assert!(read.contains("No template sets this") && read.contains("| Firewalls |"), "{read}");
    let rows = text("csv").await;
    assert!(rows.lines().nth(1).unwrap().contains(",Where,Firewall,Detail,"), "{rows}");
    assert!(!rows.contains("dc1-fw-a, dc1-fw-b") && !rows.contains(" on dc1-fw-b"), "{rows}");

    // The firewall itself knows who may reach its management interface.
    let own = json!({ "source": b.source("dc1-fw-a").await });
    b.ok("config.fetch", own["source"].clone()).await;
    let (sources, _) = of(&b.ok("audit.run", own).await, "management.sources");
    assert_eq!((&sources["state"]["type"], len(&sources["unknown"])), (&json!("passed"), 0), "{sources}");
}

/// That nobody uses a rule is only known once every firewall that has it was
/// counted, and in a pair the one that does the work.
#[tokio::test(flavor = "multi_thread")]
async fn a_rule_is_only_called_unused_where_that_is_known() {
    let b = Bench::new(true).await;
    let panorama = b.source("panorama-01").await;
    let page = async |on: &Value| {
        let p = b.ok("policy.rules", json!({ "on": on, "offset": 0, "limit": 500 })).await;
        let hits: Vec<Option<f64>> =
            p["rows"].as_array().unwrap().iter().map(|r| r["hits"].as_f64()).collect();
        let of = |f: fn(f64) -> bool| hits.iter().flatten().filter(|n| f(**n)).count();
        (p, of(|n| n > 0.0), of(|n| n == 0.0))
    };
    let check = async |on: &Value| {
        let a = b.ok("audit.run", on.clone()).await;
        let checks = a["report"]["checks"].as_array().unwrap();
        let c = checks.iter().find(|c| c["check"]["id"] == "hygiene.unused").unwrap();
        let names = c["findings"].as_array().unwrap().iter().map(|f| &f["subject"]["rule"]["name"]);
        let names: Vec<String> = names.map(|n| n.as_str().unwrap().to_owned()).collect();
        (c["state"]["type"].as_str().unwrap().to_owned(), names, c["note"].clone(), a["counted"].clone())
    };
    let widely = |on: &Value| json!({ "source": on["source"], "target": on["target"], "everywhere": true });

    let on = dg(&panorama, "Branches");
    assert_eq!(b.ok("policy.readHits", on.clone()).await["missing"], json!([]));
    let (p, used, unused) = page(&on).await;
    assert!(
        p["counted"].is_i64() && p["uncounted"] == json!([]) && used > 0 && unused > 0,
        "{used} {unused}"
    );
    // Rules from further up are on firewalls that nobody has asked yet.
    let (state, own, note, counted) = check(&on).await;
    assert_eq!((state.as_str(), counted), ("failed", json!(false)));
    assert_eq!(own, ["Headquarters-Tunnel"]);
    assert!(note.as_str().unwrap().contains(" rules cannot be judged. Not counted: "), "{note}");
    assert_eq!(b.ok("policy.readHits", widely(&on)).await["missing"], json!([]));
    let (_, all, note, counted) = check(&on).await;
    assert_eq!((note, counted), (Value::Null, json!(true)));
    assert_eq!(all, ["Updates", "Headquarters-Tunnel"]);

    // The second data centre stands by. What the first one uses is not idle there.
    let spare = dg(&panorama, "Datacenter-2");
    let (p, _, unused) = page(&spare).await;
    let (_, idle, ..) = check(&spare).await;
    assert!(unused > 50 && (1..5).contains(&idle.len()), "{unused} {idle:?}");
    let row = p["rows"].as_array().unwrap().iter().find(|r| r["name"] == "ERP-Users").unwrap();
    let rule = b.ok("policy.rule", json!({ "on": spare, "at": row["rule"]["at"] })).await;
    let each = rule["hitsByDevice"].as_array().unwrap();
    let used = each.iter().find(|h| h["device"] == "dc1-fw-a").unwrap()["hits"].as_f64();
    assert!((row["hits"].as_f64(), each.len()) == (Some(0.0), 3) && used > Some(0.0), "{each:?}");

    // One of the two does not answer. What matched on the other is still in use.
    b.ok("lab.trouble", json!({ "trouble": "cutOff", "on": true, "minutesAgo": 1 })).await;
    let read = b.ok("policy.readHits", on.clone()).await;
    assert!(read["missing"][0].as_str().unwrap().starts_with("br2-fw: "), "{read}");
    let (p, used, unused) = page(&on).await;
    assert!(p["uncounted"] == json!(["br2-fw"]) && used > 0 && unused == 0, "{used} {unused}");
    assert_eq!(b.ok("policy.assess", on.clone()).await["unused"], Value::Null);
    let (state, names, note, counted) = check(&on).await;
    assert_eq!((state.as_str(), names.len(), counted), ("passed", 0, json!(false)));
    assert!(note.as_str().unwrap().ends_with(" rules cannot be judged. Not counted: br2-fw."), "{note}");
    let rules = json!({ "type": "rules", "on": on, "everywhere": false, "filter": null });
    let file = b.ok("reports.write", json!({ "what": rules, "format": "markdown" })).await;
    let text = base64::engine::general_purpose::STANDARD.decode(file["data"].as_str().unwrap()).unwrap();
    assert!(String::from_utf8(text).unwrap().contains("Not counted: br2-fw."));
    b.ok("lab.trouble", json!({ "trouble": "cutOff", "on": false, "minutesAgo": 0 })).await;

    // Panorama knows who the partner of a firewall that stands by is.
    let idle = b.source("hq-fw-b").await;
    b.ok("config.fetch", json!(idle)).await;
    let own = json!({ "source": idle });
    assert_eq!(b.ok("policy.readHits", own.clone()).await["missing"], json!([]));
    let (p, used, _) = page(&own).await;
    assert!(p["uncounted"] == json!([]) && used > 5, "{used}");
    let row = p["rows"].as_array().unwrap().iter().find(|r| r["hits"].as_f64() > Some(0.0)).unwrap();
    let rule = b.ok("policy.rule", json!({ "on": own, "at": row["rule"]["at"] })).await;
    let each: Vec<(&str, bool)> = rule["hitsByDevice"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| (h["device"].as_str().unwrap(), h["hits"].as_f64() > Some(0.0)))
        .collect();
    assert_eq!(each, [("hq-fw-b", false), ("hq-fw-a", true)]);

    // On its own, a firewall that stands by says nothing about its rules, and one
    // that works does so with a word about its partner.
    let b = Bench::new(false).await;
    let lab = Lab::start(None).await.unwrap();
    for (name, missing) in
        [("hq-fw-b", json!(["the active partner of hq-fw-b"])), ("hq-fw-a", json!([])), ("br1-fw", json!([]))]
    {
        let on = json!({ "source": b.connect(&lab, name).await });
        b.ok("config.fetch", on["source"].clone()).await;
        let read = b.ok("policy.readHits", on.clone()).await;
        assert_eq!(len(&read["missing"]), len(&missing), "{read}");
        let p = b.ok("policy.rules", json!({ "on": on, "offset": 0, "limit": 500 })).await;
        assert_eq!(p["uncounted"], missing);
        let some = p["rows"].as_array().unwrap().iter().any(|r| r["hits"].is_number());
        assert_eq!(some, len(&missing) == 0, "{name}");
    }
}

/// Rows of a spreadsheet are filtered and copied. So all of them are there, in
/// one list, whole, and each says where it belongs.
#[tokio::test(flavor = "multi_thread")]
async fn files_for_spreadsheets_are_complete() {
    let b = Bench::new(true).await;
    let base64 = base64::engine::general_purpose::STANDARD;
    let file = async |what: Value, format: &str| {
        let f = b.ok("reports.write", json!({ "what": what, "format": format })).await;
        String::from_utf8(base64.decode(f["data"].as_str().unwrap()).unwrap()).unwrap()
    };
    let panorama = b.source("panorama-01").await;
    let on = dg(&panorama, "Headquarters");
    let places = ["Headquarters", "Branches", "Datacenter-1", "Datacenter-2"];

    let rules = json!({ "type": "rules", "on": on, "everywhere": true, "filter": null });
    let rules = file(rules, "csv").await;
    assert!(rules.starts_with("\u{feff}Place,No.,Name,"), "{}", &rules[..200]);
    assert_eq!(rules.matches("Written in").count(), 1);
    assert!(places.iter().all(|p| rules.contains(&format!("\r\n{p},1,"))) && rules.contains("\r\nCloud,1,"));

    let ways = file(json!({ "type": "exposure", "on": on, "everywhere": true }), "csv").await;
    assert!(ways.starts_with("\u{feff}Place,Rule,Who,"), "{ways}");
    assert_eq!(ways.matches("Reached address").count(), 1);
    assert!(places.iter().all(|p| ways.contains(&format!("\r\n{p},"))), "{ways}");

    let packet = json!({ "source": "10.10.20.15", "destination": "8.8.8.8", "protocol": 6, "port": 443 });
    let one = json!({ "type": "trace", "request": { "on": on, "packet": packet, "liveRoutes": false } });
    let one = file(one, "csv").await;
    assert!(one.contains("Step,Result,What happened,Detail,Lab\r\nSession,"), "{one}");
    assert!(one.contains("8.8.8.8") && one.contains("\r\nOutcome,"), "{one}");
    let on = json!({ "source": panorama });
    let path = json!({ "type": "path", "request": { "on": on, "packet": packet, "liveRoutes": false } });
    let path = file(path, "csv").await;
    assert!(path.contains("Device,Step,Result,") && path.contains(",The whole way,"), "{path}");

    let item = |lab: bool, title: &str| json!({ "at": 0, "kind": "trace", "title": title, "text": "It ends here", "note": "Look again", "link": "trace", "lab": lab });
    let items = [item(true, "Practice"), item(false, "The real one")];
    let case = json!({ "id": "", "title": "Mixed", "reference": "", "state": "open", "summary": "", "createdAt": 0, "changedAt": 0, "items": items });
    let case = b.ok("cases.save", case).await;
    let case = file(json!({ "type": "case", "id": case["id"] }), "csv").await;
    assert!(case.starts_with("\u{feff}When,Kind,Step,"), "{case}");
    assert!(case.contains(",Practice (LAB),It ends here,Look again,") && case.contains(",The real one,"));

    // What was written before and after is shortened for readers only.
    let long = |c: &str| c.repeat(1000);
    let import = async |name: &str, text: String| {
        let rule = support::config::rule("web", "trust", "untrust");
        let rule = rule.with(format!("<description>{text}</description>"));
        let data = base64.encode(support::config::firewall(&[rule]).to_string());
        b.ok("files.import", json!({ "type": "data", "name": name, "data": data })).await["id"].clone()
    };
    let (before, after) = (import("before.xml", long("b")).await, import("after.xml", long("a")).await);
    let what = json!({ "type": "comparison", "request": { "before": { "source": before }, "after": { "source": after }, "everywhere": false } });
    let rows = file(what.clone(), "csv").await;
    assert!(rows.contains(&long("b")) && rows.contains(&long("a")), "{rows}");
    let text = file(what, "markdown").await;
    assert!(!text.contains(&long("a")) && text.contains("aaa…"), "{text}");
}

#[tokio::test(flavor = "multi_thread")]
async fn cases_keep_files_and_notice_changes() {
    let b = Bench::new(false).await;
    let new = |title: &str| json!({ "id": "", "title": title, "reference": "", "state": "open", "summary": "", "createdAt": 0, "changedAt": 0, "items": [] });
    let first = b.ok("cases.save", new("First")).await;
    let second = b.ok("cases.save", new("Second")).await;

    let mine = b.folder.path().join("capture.pcap");
    std::fs::write(&mine, "abc").unwrap();
    let by_path = json!({ "case": first["id"], "file": { "type": "path", "path": mine } });
    let first = b.ok("cases.attach", by_path).await;
    let kept = first["items"][0]["file"].clone();
    assert_eq!(kept["bytes"], 3);
    assert_eq!(kept["sha256"], "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");

    // The same contents from a browser, under a name that tries to leave the folder.
    let data = json!({ "type": "data", "name": "../../capture.pcap", "data": "YWJj" });
    let second = b.ok("cases.attach", json!({ "case": second["id"], "file": data })).await;
    assert_eq!(second["items"][0]["file"], kept);

    let place = b.ok("cases.openFile", kept.clone()).await["path"].as_str().unwrap().to_owned();
    assert_eq!(std::fs::read(&place).unwrap(), b"abc");
    assert_eq!(b.ok("cases.saveFile", json!({ "file": kept })).await["data"], "YWJj");
    let copy = b.folder.path().join("copy.pcap");
    b.ok("cases.saveFile", json!({ "file": kept, "path": copy })).await;
    assert_eq!(std::fs::read(copy).unwrap(), b"abc");
    let foreign = json!({ "name": "../vault.json", "bytes": 1, "sha256": kept["sha256"] });
    assert_eq!(b.no("cases.openFile", foreign).await.kind, FaultKind::Input);

    // It stays as long as one case still has it.
    b.ok("cases.remove", first["id"].clone()).await;
    assert!(std::path::Path::new(&place).exists());
    std::fs::write(&place, "abd").unwrap();
    assert_eq!(b.no("cases.openFile", kept).await.kind, FaultKind::Changed);
    let mut without = second.clone();
    without["items"] = json!([]);
    b.ok("cases.save", without).await;
    assert!(!std::path::Path::new(&place).exists());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_case_takes_steps_from_two_sides() {
    let b = Bench::new(false).await;
    let step = |link: &str| json!({ "at": 1, "kind": "trace", "title": "Trace", "text": "", "note": "", "link": link });
    let new = json!({ "id": "", "title": "Slow", "reference": "", "state": "open", "summary": "", "createdAt": 0, "changedAt": 0, "items": [] });
    let before = b.ok("cases.save", new).await;
    let mut events = b.app.events();
    let steps = json!([step("#/a"), step("#/b"), step("#/a"), step(""), step("")]);
    let after = b.ok("cases.add", json!({ "case": before["id"], "items": steps })).await;
    assert_eq!(len(&after["items"]), 4, "{after}");
    let told = tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            if let Ok(AppEvent::Cases { id, changed_at }) = events.recv().await {
                return json!([id, changed_at]);
            }
        }
    });
    assert_eq!(told.await.unwrap(), json!([before["id"], after["changedAt"]]));
    // A copy from before cannot undo what was added, and a deleted case stays deleted.
    assert_eq!(b.no("cases.save", before).await.kind, FaultKind::Outdated);
    let after = b.ok("cases.save", after).await;
    b.ok("cases.remove", after["id"].clone()).await;
    assert_eq!(b.no("cases.save", after).await.kind, FaultKind::Missing);
}

#[tokio::test(flavor = "multi_thread")]
async fn consoles_and_files() {
    let b = Bench::new(true).await;
    let hq = b.source("hq-fw-a").await;
    let mut events = b.app.events();
    let place = json!({ "type": "device", "source": hq });
    let t = b.ok("terminal.open", json!({ "place": place, "columns": 120, "rows": 40 })).await;
    b.ok("terminal.write", json!({ "id": t["id"], "text": "show system info\r" })).await;
    let mut seen = String::new();
    let shown = tokio::time::timeout(Duration::from_secs(20), async {
        while !seen.contains("sw-version") {
            if let Ok(AppEvent::Terminal { data, .. }) = events.recv().await {
                seen.push_str(&String::from_utf8_lossy(
                    &base64::engine::general_purpose::STANDARD.decode(data).unwrap(),
                ));
            }
        }
    });
    assert!(shown.await.is_ok(), "{seen}");
    b.ok("terminal.resize", json!({ "id": t["id"], "columns": 80, "rows": 24 })).await;
    b.ok("terminal.close", t["id"].clone()).await;
    assert_eq!(b.no("terminal.write", json!({ "id": t["id"], "text": "x" })).await.kind, FaultKind::Missing);

    let box_folder = b.folder.path().join("inbox");
    std::fs::create_dir(&box_folder).unwrap();
    let d = b.ok("dropbox.start", json!({ "folder": box_folder, "address": "127.0.0.1", "port": 0 })).await;
    let (host, port) = d["address"].as_str().unwrap().rsplit_once(':').unwrap();
    let place = json!({
        "type": "host", "host": host, "port": port.parse::<u16>().unwrap(), "user": d["user"],
        "proof": { "type": "password", "password": d["password"] }, "known": d["fingerprint"], "oldAlgorithms": false
    });
    let f = b.ok("remote.open", place).await;
    let local = b.folder.path().join("a.txt");
    std::fs::write(&local, "hello").unwrap();
    let list = b
        .ok(
            "remote.step",
            json!({ "id": f["id"], "step": { "type": "send", "file": { "type": "path", "path": local }, "path": "/a.txt" } }),
        )
        .await;
    assert_eq!(list["files"][0]["name"], "a.txt", "{list}");
    let step = json!({ "type": "fetch", "path": "/a.txt", "to": b.folder.path() });
    let got = b.ok("remote.step", json!({ "id": f["id"], "step": step })).await;
    assert!(got["saved"].as_str().unwrap().ends_with("a (2).txt"), "{got}");
    let step =
        json!({ "type": "send", "file": { "type": "data", "name": "b", "data": "aGk=" }, "path": "/b" });
    assert_eq!(len(&b.ok("remote.step", json!({ "id": f["id"], "step": step })).await["files"]), 2);
    assert_eq!(std::fs::read_to_string(box_folder.join("a.txt")).unwrap(), "hello");
    b.ok("remote.close", f["id"].clone()).await;
    b.ok("dropbox.stop", json!({})).await;
    // What went through it is still known afterwards.
    let all = b.ok("dropbox.deliveries", json!({})).await;
    let told: Vec<_> =
        all.as_array().unwrap().iter().map(|d| (&d["file"], &d["fetched"], &d["size"])).collect();
    assert_eq!(json!(told), json!([["b", false, 2], ["a.txt", true, 5], ["a.txt", false, 5]]), "{all}");
    assert!(all.as_array().unwrap().iter().all(|d| d["state"] == "complete"), "{all}");
}

#[tokio::test(flavor = "multi_thread")]
async fn nonsense_never_breaks_anything() {
    let b = Bench::new(true).await;
    let hq = b.source("hq-fw-a").await;
    let odd = [
        Value::Null,
        json!({}),
        json!(""),
        json!([]),
        json!(-1),
        json!("nothing like this"),
        json!({ "source": "nowhere" }),
        json!({ "on": { "source": hq, "snapshot": 999_999 }, "at": { "scope": 999, "section": "local", "index": 99 } }),
        json!({ "source": hq, "target": { "type": "scope", "name": "nowhere" } }),
    ];
    for (method, _) in vertex_core::contract::methods() {
        // These would really do something, or take their time.
        if ["lab.start", "lab.stop", "app.backUp"].contains(&method) {
            continue;
        }
        for v in &odd {
            if let Err(e) = b.send(method, v.clone()).await {
                assert!(e.kind != FaultKind::Internal, "{method} {v}: {}", e.message);
            }
        }
    }
    assert_eq!(b.no("no.such", json!({})).await.kind, FaultKind::Input);
}

#[tokio::test(flavor = "multi_thread")]
async fn every_kind_of_rule_tells_all_it_sets() {
    use support::config::*;
    let b = Bench::new(false).await;
    let everything = |from: &str, to: &str| {
        let ends = members("from", from) + &members("to", to);
        ends + &members("source", "any") + &members("destination", "any") + &members("service", "any")
    };
    let mut fw = firewall(&[]).objects(within(
        "address",
        address("Public", "203.0.113.80") + &address("Server", "10.1.2.10") + &address("Hop", "10.1.2.1"),
    ));
    let inside = "<translated-address>Server</translated-address><translated-port>8443</translated-port>";
    let own = "<interface>ethernet1/1</interface><ip>203.0.113.2/24</ip>";
    let from_any = members("from", "untrust") + &members("to", "untrust") + &members("source", "any");
    fw.nat = entry(
        "Publish",
        from_any
            + &members("destination", "Public")
            + "<service>any</service><nat-type>ipv4</nat-type><to-interface>ethernet1/1</to-interface>"
            + &within("destination-translation", inside),
    ) + &entry(
        "Out",
        everything("trust", "untrust")
            + "<nat-type>nat64</nat-type>"
            + &within("source-translation/dynamic-ip-and-port/interface-address", own),
    );
    let watched = "<profile>default</profile><ip-address>198.51.100.1</ip-address>\
                   <disable-if-unreachable>yes</disable-if-unreachable>";
    let forward = "<egress-interface>ethernet1/3</egress-interface>".to_owned()
        + &within("nexthop/ip-address", "Hop")
        + &within("monitor", watched);
    let back = "<enabled>yes</enabled>".to_owned() + &within("nexthop-address-list", entry("10.1.2.7", ""));
    let second = members("source", "any") + &members("destination", "any") + &members("application", "any");
    let second = second
        + &members("service", "any")
        + &members("source-user", "lab\\sales")
        + &within("from", members("zone", "trust"))
        + &within("action/forward", forward)
        + &within("enforce-symmetric-return", back)
        + "<schedule>Evenings</schedule>";
    let private = everything("trust", "untrust")
        + &members("category", "financial-services,government")
        + "<action>no-decrypt</action><type><ssl-forward-proxy/></type><log-success>yes</log-success>\
           <log-fail>no</log-fail><log-setting>Central</log-setting>";
    let voice = everything("trust", "untrust")
        + &members("application", "sip")
        + "<action><class>1</class></action><dscp-tos><any/></dscp-tos>";
    let flood = members("source", "any") + &members("destination", "any") + &members("service", "any");
    let flood = flood
        + &within("from", members("zone", "untrust"))
        + &within("to", members("zone", "trust"))
        + "<action><protect/></action>"
        + &within("protection/aggregate/profile", "Floods");
    let counted = members("from", "trust")
        + &members("to", "dmz")
        + &members("source", "any")
        + &members("destination", "any")
        + "<protocol>tcp</protocol><port>8080</port><application>in-house</application>";
    fw.rulebase = [
        ("pbf", entry("Second-Line", second)),
        ("decryption", entry("Private", private)),
        ("qos", entry("Voice", voice)),
        ("dos", entry("Floods", flood)),
        ("application-override", entry("In-House", counted)),
    ]
    .map(|(kind, rule)| within(&format!("{kind}/rules"), rule))
    .concat();
    let data = base64::engine::general_purpose::STANDARD.encode(fw.to_string());
    let s = b.ok("files.import", json!({ "type": "data", "name": "fw.xml", "data": data })).await;
    let on = json!({ "source": s["id"] });

    let rows = async |kind: &str, text: &str| {
        let q = json!({ "on": on, "kind": kind, "text": text, "offset": 0, "limit": 10 });
        b.ok("policy.other", q).await["rows"].clone()
    };
    let nat = rows("nat", "").await;
    assert_eq!(nat[0]["does"], json!(["Destination becomes Server, port 8443"]));
    assert_eq!(nat[0]["onlyIf"], json!(["it leaves through ethernet1/1"]));
    let own = "Source translation dynamic ip and port interface address ip 203.0.113.2/24";
    let does = &nat[1]["does"];
    assert_eq!(does[0], "Source becomes the address of ethernet1/1");
    assert!(does.as_array().unwrap().contains(&json!("Nat type nat64")), "{does}");
    assert!(does.as_array().unwrap().contains(&json!(own)), "{does}");

    let pbf = &rows("pbf", "").await[0];
    let does = [
        "Leaves through ethernet1/3",
        "Next hop Hop",
        "Only while 198.51.100.1 answers, otherwise the rules after it are tried",
        "Answers go back the way they came",
        "Forward monitor profile default",
        "Enforce symmetric return nexthop address list 10.1.2.7",
    ];
    assert_eq!(pbf["does"], json!(does));
    assert_eq!((&pbf["from"]["first"], &pbf["users"]["first"]), (&json!(["trust"]), &json!(["lab\\sales"])));
    assert_eq!(pbf["onlyIf"], json!(["schedule Evenings is active"]));

    let decryption = &rows("decryption", "government").await[0];
    assert_eq!(decryption["categories"]["count"], 2);
    let does = ["Does not decrypt (ssl-forward-proxy)", "Log success", "Log setting Central"];
    assert_eq!(decryption["does"], json!(does));
    assert_eq!(len(&rows("decryption", "gambling").await), 0);
    // Such a rule cannot name applications, so none are told.
    assert_eq!(decryption["applications"]["count"], 0);

    assert_eq!(rows("qos", "").await[0]["does"], json!(["Class 1"]));
    let dos = &rows("dos", "").await[0];
    assert_eq!(dos["does"], json!(["Protect", "Protection aggregate profile Floods"]));
    assert_eq!((&dos["from"]["first"], &dos["to"]["first"]), (&json!(["untrust"]), &json!(["trust"])));
    let counted = &rows("appOverride", "").await[0];
    assert_eq!(counted["does"], json!(["Counts as in-house"]));
    assert_eq!(counted["services"]["first"], json!(["tcp/8080"]));

    // In detail, what it puts in the place of something is unfolded, too.
    let open = async |kind: &str, row: &Value| {
        b.ok("policy.otherRule", json!({ "on": on, "kind": kind, "at": row["rule"]["at"] })).await
    };
    let d = open("nat", &nat[0]).await;
    assert_eq!(
        (&d["becomes"][0]["name"], &d["becomes"][0]["value"]),
        (&json!("Server"), &json!("10.1.2.10"))
    );
    let server = b.ok("objects.get", json!({ "on": on, "object": d["becomes"][0]["object"] })).await;
    assert_eq!((&server["object"]["name"], &server["value"]), (&json!("Server"), &json!("10.1.2.10")));
    assert_eq!(d["destination"][0]["value"], "203.0.113.80");
    let d = open("pbf", pbf).await;
    let hops: Vec<&Value> = d["becomes"].as_array().unwrap().iter().map(|u| &u["name"]).collect();
    assert_eq!(hops, ["Hop", "198.51.100.1"]);
    let commands = d["written"]["commands"].as_array().unwrap();
    assert!(commands.iter().any(|c| c.as_str().unwrap().contains("Second-Line")), "{d}");
    // A log entry names such a rule as well.
    let found = json!({ "source": s["id"], "kind": "pbf", "name": pbf["rule"]["name"] });
    assert_eq!(b.ok("policy.named", found).await["rule"], pbf["rule"]);
    // What decides last is there as well, though nobody wrote it.
    let last = json!({ "source": s["id"], "name": "interzone-default" });
    let last = b.ok("policy.named", last).await;
    let last = b.ok("policy.rule", json!({ "on": last["on"], "at": last["rule"]["at"] })).await;
    assert_eq!((&last["row"]["action"], &last["line"]), (&json!("deny"), &Value::Null));
    assert_eq!((&last["written"]["xml"], len(&last["written"]["commands"])), (&json!(""), 0));
    let gone = json!({ "on": on, "kind": "qos", "at": { "scope": 0, "section": "local", "index": 9 } });
    assert_eq!(b.no("policy.otherRule", gone).await.kind, FaultKind::Missing);
}

/// A suggestion has to work for everybody it concerns, and where it is made.
#[tokio::test(flavor = "multi_thread")]
async fn a_rule_is_narrowed_where_it_is_written() {
    let b = Bench::new(true).await;
    let panorama = b.source("panorama-01").await;
    let firewall = b.source("hq-fw-a").await;
    let find = async |on: &Value, name: &str| {
        let q = json!({ "on": on, "filter": "", "offset": 0, "limit": 200 });
        let page = b.ok("policy.rules", q).await;
        let row = page["rows"].as_array().unwrap().iter().find(|r| r["name"] == name).cloned();
        row.unwrap_or_else(|| panic!("no rule {name}"))["rule"]["at"].clone()
    };
    let narrow = |on: &Value, at: Value| json!({ "on": on, "at": at, "sessions": 500 });

    // Sites share this one, so what goes through it at the others counts as well.
    let on = dg(&panorama, "Headquarters");
    let at = find(&on, "Vulnerability-Scanner").await;
    let r = b.ok("policy.tighten", narrow(&on, at.clone())).await;
    assert_eq!((len(&r["firewalls"]), len(&r["missing"])), (8, 0), "{r}");
    // Others are judged by those who have them: offices of every kind, or this one.
    let r = b.ok("policy.tighten", narrow(&on, find(&on, "Printing").await)).await;
    assert_eq!(r["firewalls"], json!(["br1-fw", "br2-fw", "hq-fw-a", "hq-fw-b"]));
    let r = b.ok("policy.tighten", narrow(&on, find(&on, "Cameras-Recorder").await)).await;
    assert_eq!(r["firewalls"], json!(["hq-fw-a", "hq-fw-b"]));
    // What decides last cannot be limited at all.
    let last = find(&on, "intrazone-default").await;
    let refused = b.no("policy.tighten", narrow(&on, last)).await;
    assert!(refused.message.contains("does not let ‘intrazone-default’"), "{}", refused.message);

    // The firewall has them from Panorama, and nobody can change them there.
    b.ok("config.fetch", json!(firewall)).await;
    let there = json!({ "source": firewall });
    let at = find(&there, "Printing").await;
    let d = b.ok("policy.rule", json!({ "on": there, "at": at })).await;
    assert_eq!((&d["written"]["pushed"], len(&d["written"]["commands"])), (&json!(true), 0), "{d}");
    assert!(d["written"]["xml"].as_str().unwrap().contains("Printing"));
    let refused = b.no("policy.tighten", narrow(&there, at)).await;
    assert!(refused.message.contains("comes from Panorama"), "{}", refused.message);
    // From there it is one step to where it is written.
    let found = json!({ "source": firewall, "vsys": "vsys1", "kind": "security", "name": "Printing" });
    assert_eq!(b.ok("policy.named", found).await["on"]["source"], json!(panorama));
}

#[tokio::test(flavor = "multi_thread")]
async fn details_tell_what_only_the_firewall_knows() {
    use support::config::*;
    let b = Bench::new(false).await;
    let profile = |kind, name| within(kind, entry(name, ""));
    let partners = entry("Partners", members("static", "Server,Portal,Partner-List"));
    let tools = members("subcategory", "remote-access");
    let filters = [
        entry("Risky", tools.clone() + &members("risk", "5")),
        entry("Not-Every-Tool", tools + "<exclude><member>ssh</member></exclude>"),
    ];
    let objects = [
        within("address", address("Server", "10.1.2.10") + &fqdn("Portal", "portal.example.com")),
        within("address-group", partners + &dynamic_group("Quarantine", "'quarantine'")),
        within("external-list", external_list("Partner-List")),
        within("profiles", profile("virus", "Office")),
        within("profile-group", entry("Office", members("virus", "Office") + &members("spyware", "strict"))),
        within("application-filter", filters.concat()),
    ];
    let rules = [
        rule("web", "trust", "untrust").src("Partners").app("brand-new-app").sites("malware,Own-Sites"),
        rule("rest", "trust", "untrust").src("10.0.0.0/8,Portal").with(within("negate-source", "yes")),
    ];
    let xml = firewall(&rules).objects(objects.concat()).to_string();
    let data = base64::engine::general_purpose::STANDARD.encode(xml);
    let s = b.ok("files.import", json!({ "type": "data", "name": "fw.xml", "data": data })).await;
    let on = json!({ "source": s["id"] });

    let page = b.ok("policy.rules", json!({ "on": on, "offset": 0, "limit": 10 })).await;
    let detail =
        async |i: usize| b.ok("policy.rule", json!({ "on": on, "at": page["rows"][i]["rule"]["at"] })).await;
    let web = detail(0).await;
    // Neither the list of applications nor that of categories is complete here.
    assert_eq!(web["applications"][0]["problem"], Value::Null, "{web}");
    assert_eq!(web["categories"][0]["problem"], Value::Null, "{web}");
    let only = ["10.1.2.10", "portal.example.com (FQDN)", "Partner-List (external list)"];
    assert_eq!(web["sourceAddresses"], json!(only));
    let rest = detail(1).await["sourceAddresses"].clone();
    assert!(rest[0].as_str().unwrap().starts_with("0.0.0.0-9."), "{rest}");
    assert_eq!(rest[len(&rest) - 1], "except portal.example.com (FQDN)", "{rest}");

    let object = async |kind: &str, name: &str| {
        let list = b.ok("objects.list", json!({ "on": on, "kinds": [kind], "text": name, "unused": false, "everywhere": true, "offset": 0, "limit": 10 })).await;
        b.ok("objects.get", json!({ "on": on, "object": list["rows"][0]["object"] })).await
    };
    let d = object("address-group", "Quarantine").await;
    assert_eq!((&d["covers"], &d["coverMore"]), (&json!([]), &json!(true)), "{d}");
    let d = object("address-group", "Partners").await;
    assert_eq!((&d["covers"], &d["coverSize"], &d["coverMore"]), (&json!(only), &json!(1.0), &json!(true)));
    // The group and its profile share a name, which is no circle.
    let d = object("profile-group", "Office").await;
    let of = |i: usize| {
        (d["unfolded"]["children"][i]["value"].clone(), d["unfolded"]["children"][i]["problem"].clone())
    };
    assert_eq!(of(0), (json!("Antivirus"), Value::Null), "{d}");
    assert_eq!(of(1), (json!("Anti-Spyware"), Value::Null), "{d}");
    // Without the content of a device nobody knows the risk of an application.
    let d = object("application-filter", "Risky").await;
    assert_eq!(
        (&d["value"], &d["coverSize"], &d["coverMore"]),
        (&json!("remote-access; risk 5"), &json!(0.0), &json!(true))
    );
    assert!(d["covers"].as_array().unwrap().contains(&json!("teamviewer (perhaps)")), "{d}");
    let d = object("application-filter", "Not-Every-Tool").await;
    assert_eq!(d["value"], "remote-access; without ssh");
}

#[tokio::test(flavor = "multi_thread")]
async fn files_secrets_and_settings() {
    let b = Bench::new(false).await;
    let xml = include_str!("../../estate/tests/fixtures/firewall.xml");
    let data = base64::engine::general_purpose::STANDARD.encode(xml);
    let s = b.ok("files.import", json!({ "type": "data", "name": "fw.xml", "data": data })).await;
    assert_eq!(s["kind"], "file");
    let on = json!({ "source": s["id"] });
    b.ok("policy.rules", json!({ "on": on, "offset": 0, "limit": 10 })).await;
    b.ok("audit.run", on).await;
    let snaps = b.ok("snapshots.list", s["id"].clone()).await;
    b.ok("snapshots.describe", json!({ "id": snaps[0]["id"], "note": "the first", "pinned": true })).await;
    let out = b.folder.path().join("out.xml");
    b.ok("snapshots.export", json!({ "id": snaps[0]["id"], "path": out })).await;
    assert_eq!(std::fs::read_to_string(&out).unwrap(), xml);
    b.ok("connections.remove", s["id"].clone()).await;
    assert_eq!(len(&b.ok("sources.list", json!({})).await), 0);

    let v = b.ok("vault.change", json!({ "type": "setPassword", "password": "correct horse battery" })).await;
    assert_eq!(v["hasPassword"], true, "{v}");
    b.ok("vault.change", json!({ "type": "lock" })).await;
    assert_eq!(
        b.no("vault.change", json!({ "type": "unlock", "password": "wrong" })).await.kind,
        FaultKind::Credentials
    );

    let mut settings = b.ok("app.settings", json!({})).await;
    settings["everySeconds"] = json!(30);
    b.ok("app.setSettings", settings.clone()).await;
    assert_eq!(b.ok("app.settings", json!({})).await, settings);
    b.ok("app.setPreference", json!({ "name": "layout", "value": "wide" })).await;
    assert_eq!(b.ok("app.preference", json!("layout")).await["value"], "wide");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_support_file_that_cannot_be_used_leaves_nothing() {
    let b = Bench::new(false).await;
    let kept = || std::fs::read_dir(b.folder.path().join("files")).map_or(0, Iterator::count);
    let e = b.no("files.import", support_file("<config><broken")).await;
    assert!(e.message.contains("neither a PAN-OS configuration"), "{}", e.message);
    assert_eq!((kept(), len(&b.ok("sources.list", json!({})).await)), (0, 0));
    let good =
        b.ok("files.import", support_file(include_str!("../../estate/tests/fixtures/firewall.xml"))).await;
    assert_eq!(kept(), 1);
    b.ok("bundles.open", good["id"].clone()).await;
    b.ok("connections.remove", good["id"].clone()).await;
    assert_eq!(kept(), 0);
    b.no("bundles.open", good["id"].clone()).await;
}

/// A tech-support file with one command and this configuration.
fn support_file(xml: &str) -> Value {
    let packed = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    let mut tar = tar::Builder::new(packed);
    let text = "\n> show system info\n\nhostname: edge\nsw-version: 11.1.6\n";
    for (path, data) in
        [("cli/techsupport.txt", text), ("opt/pancfg/mgmt/saved-configs/running-config.xml", xml)]
    {
        let mut h = tar::Header::new_gnu();
        h.set_size(data.len() as u64);
        h.set_mode(0o644);
        tar.append_data(&mut h, path, data.as_bytes()).unwrap();
    }
    let packed = tar.into_inner().unwrap().finish().unwrap();
    let data = base64::engine::general_purpose::STANDARD.encode(packed);
    json!({ "type": "data", "name": "support.tgz", "data": data })
}

#[tokio::test(flavor = "multi_thread")]
async fn a_backup_brings_everything_back() {
    let old = Bench::new(false).await;
    let place = old.folder.path().join("all.tar.gz");
    let case = json!({ "id": "", "title": "Kept", "reference": "", "state": "open", "summary": "", "createdAt": 0, "changedAt": 0, "items": [] });
    let case = old.ok("cases.save", case).await;
    let file = json!({ "type": "data", "name": "a.pcap", "data": "YWJj" });
    let case = old.ok("cases.attach", json!({ "case": case["id"], "file": file })).await;
    old.ok("vault.change", json!({ "type": "setPassword", "password": "correct horse battery" })).await;
    old.app.vault.put("a", &"secret".to_owned().into()).unwrap();
    let support =
        old.ok("files.import", support_file(include_str!("../../estate/tests/fixtures/firewall.xml"))).await;
    old.ok("app.backUp", json!(place)).await;
    // Never over an existing file.
    assert_eq!(old.no("app.backUp", json!(place)).await.kind, FaultKind::Refused);
    let left: Vec<_> =
        std::fs::read_dir(old.folder.path()).unwrap().flatten().map(|e| e.file_name()).collect();
    assert!(!left.iter().any(|n| n.to_string_lossy().ends_with(".part")), "{left:?}");
    std::fs::remove_dir_all(old.folder.path().join("files")).unwrap();

    // On another computer, where there is something already.
    let Bench { app, folder } = Bench::new(false).await;
    let new = Bench { app, folder };
    new.ok("app.setPreference", json!({ "name": "layout", "value": "wide" })).await;
    let by_path = |p: &std::path::Path| json!({ "type": "path", "path": p });
    let broken = new.folder.path().join("broken.tar.gz");
    let mut bytes = std::fs::read(&place).unwrap();
    std::fs::write(&broken, &bytes[..bytes.len() - 40]).unwrap();
    new.no("app.restore", by_path(&broken)).await;
    let end = bytes.len() - 6;
    bytes[end] ^= 1;
    std::fs::write(&broken, &bytes).unwrap();
    new.no("app.restore", by_path(&broken)).await;
    std::fs::write(&broken, "something else").unwrap();
    let e = new.no("app.restore", by_path(&broken)).await;
    assert!(e.message.ends_with("This is not a backup of VERTEX"), "{}", e.message);
    assert_eq!(new.ok("app.info", json!({})).await["restoring"], Value::Null);

    let about = new.ok("app.restore", by_path(&place)).await;
    assert_eq!(new.ok("app.info", json!({})).await["restoring"], about);
    new.ok("app.keepData", json!({})).await;
    assert_eq!(new.ok("app.info", json!({})).await["restoring"], Value::Null);
    new.ok("app.restore", by_path(&place)).await;
    // Nothing changes while the application runs.
    assert_eq!(new.ok("app.preference", json!("layout")).await["value"], "wide");
    assert_eq!(len(&new.ok("cases.list", json!({})).await), 0);

    let Bench { app, folder } = new;
    drop(app);
    let app = App::open(folder.path(), Keys::Other(Box::<Pocket>::default())).unwrap();
    let new = Bench { app, folder };
    let all = new.ok("cases.list", json!({})).await;
    assert_eq!(len(&all), 1, "{all}");
    assert_eq!(new.ok("cases.saveFile", json!({ "file": case["items"][0]["file"] })).await["data"], "YWJj");
    assert_eq!(new.ok("app.preference", json!("layout")).await["value"], "");
    // It is looked for here, not where it was on the other computer.
    let opened = new.ok("bundles.open", support["id"].clone()).await;
    assert!(opened.to_string().contains("show system info"), "{opened}");
    new.ok("vault.change", json!({ "type": "unlock", "password": "correct horse battery" })).await;
    assert!(new.app.vault.get("a").is_ok());
    let log = new.ok("activity.list", json!({ "text": "", "before": null, "limit": 10 })).await;
    assert!(log.as_array().unwrap().iter().any(|a| a["action"] == "app.restore"), "{log}");
    assert_eq!(new.ok("activity.check", json!({})).await["brokenAt"], Value::Null);
    // What was here before is still there.
    let info = new.ok("app.info", json!({})).await;
    assert_eq!((len(&info["replaced"]), &info["restoring"]), (1, &Value::Null), "{info}");
    let before = std::path::Path::new(info["replaced"][0].as_str().unwrap()).join("vertex.db");
    let before = vertex_store::Store::open(&before, [7; 32]).unwrap();
    assert_eq!(before.get::<String>("preference", "layout").unwrap().as_deref(), Some("wide"));
}

#[tokio::test(flavor = "multi_thread")]
async fn requests_can_be_stopped() {
    let b = Bench::new(false).await;
    let app = b.app.clone();
    let scan = tokio::spawn(async move {
        let q = json!({ "hosts": "192.0.2.0/24", "ports": "1-200", "timeoutMs": 5000 });
        app.call("tools.scan", q, Some("s1".into())).await
    });
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(b.ok("app.cancel", json!("s1")).await, true);
    assert_eq!(scan.await.unwrap().unwrap_err().kind, FaultKind::Cancelled);
}

#[test]
fn the_contract_is_written_down() {
    let text = vertex_core::contract::typescript().unwrap();
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/../../ui/src/lib/contract.ts");
    let kept = std::fs::read_to_string(file).unwrap_or_default().replace("\r\n", "\n");
    assert!(kept == text, "run: cargo run -p vertex-core --example contract");
}

#[tokio::test(flavor = "multi_thread")]
async fn guardrails_are_proven_and_kept_in_sight() {
    let b = Bench::new(true).await;
    let panorama = b.source("panorama-01").await;
    let text = "Visitors administer nothing: block zone guest GRP-Guests -> zone inside,servers any:22,3389\n\
                Visitors see no directory: block zone guest GRP-Guests -> GRP-Directory\n\
                Visitors may browse: allow zone guest -> zone outside any:443 ssl # the reason for the network\n\
                Visitors stay out: block zone guest -> 10.0.0.0/8\n\
                Nobody is there: block zone guest -> 10.99.0.0/16\n\
                [Branches]\nNo vendor: block 10.101.10.0/24 -> 203.0.113.77:22 ssh\n\
                No stranger: block 10.99.7.0/24 -> 203.0.113.77\n";
    let read = b.ok("guards.read", json!(text)).await;
    assert_eq!(len(&read), 7, "{read}");
    assert!(b.no("guards.read", json!("nonsense")).await.message.starts_with("Line 1"));
    let everywhere = json!({ "on": { "source": panorama }, "everywhere": true, "guards": read });
    let all = b.ok("guards.check", everywhere).await;
    let brief = |g: &Value| {
        let rules: Vec<&Value> =
            g["against"].as_array().unwrap().iter().map(|a| &a["rule"]["name"]).collect();
        format!("{} in {}: {} {rules:?}", g["guard"]["name"], g["place"], g["state"])
    };
    let brief: Vec<String> = all.as_array().unwrap().iter().map(brief).collect();
    let state = |name: &str, place: &str| {
        let found =
            all.as_array().unwrap().iter().find(|g| g["guard"]["name"] == name && g["place"] == place);
        found.unwrap_or_else(|| panic!("no {name} in {place}: {all}"))["state"].clone()
    };
    assert_eq!(state("Visitors administer nothing", "Headquarters"), "holds", "{brief:#?}");
    // A shared rule allows it for every private address, and visitors have one.
    assert_eq!(state("Visitors see no directory", "Headquarters"), "broken", "{brief:#?}");
    assert_eq!(state("Visitors see no directory", "Cloud"), "elsewhere", "{brief:#?}");
    assert_eq!(state("No vendor", "Branches"), "holds");
    let line = |name: &str| brief.iter().find(|b| b.contains(name) && b.contains("Headquarters")).unwrap();
    // The rule for the internet does not lead to private addresses, unless a route does.
    assert!(!line("Visitors stay out").contains("Guests") && line("Visitors stay out").contains("Directory"));
    let note = |name: &str| {
        let mut found = all.as_array().unwrap().iter();
        let found = found.find(|g| g["guard"]["name"] == name && g["place"] == "Headquarters").unwrap();
        (found["state"].clone(), found["note"].as_str().unwrap().to_owned())
    };
    let (is, why) = note("Nobody is there");
    assert_eq!(is, "holds");
    assert_eq!(why, "‘Guests’ would allow it to outside, but none of these addresses is there.");
    // Lists of hostile addresses are no reason to say that visitors may not browse.
    let (is, why) = note("Visitors may browse");
    assert_eq!(is, "holds", "{brief:#?}");
    assert!(why.starts_with("‘Block-Hostile-Out’") && why.contains("still block whatever is in"), "{why}");
    assert!(
        all.as_array().unwrap().iter().all(|g| g["guard"]["name"] != "No vendor" || g["place"] == "Branches")
    );
    let broken = all.as_array().unwrap().iter().filter(|g| g["state"] == "broken");
    assert!(broken.clone().all(|g| len(&g["against"]) > 0), "{all}");

    // A saved one speaks up when somebody proposes the opposite.
    for g in read.as_array().unwrap() {
        b.ok("guards.save", g.clone()).await;
    }
    // As text they are the same, and a text can take their place.
    let kept = b.ok("guards.list", json!({})).await;
    let text = b.ok("guards.write", json!({})).await;
    assert_eq!(b.ok("guards.replace", text.clone()).await, kept);
    let more = format!("[]\nNo telnet: block any -> any:23\n{}", text.as_str().unwrap());
    assert_eq!(len(&b.ok("guards.replace", json!(more)).await), 8);
    assert_eq!(b.ok("guards.replace", text).await, kept);

    let wish = |source: &str| {
        let question = json!({
            "from": ["inside"], "to": ["outside"], "source": [source], "destination": ["203.0.113.77"],
            "applications": ["ssh"], "services": [], "users": []
        });
        json!({ "on": dg(&panorama, "Branches"), "question": question, "action": "allow", "name": "Vendor", "tags": [] })
    };
    let warns = |p: &Value, serious: bool, name: &str| {
        let all = p["advice"].as_array().unwrap().iter();
        let mut all = all.filter(|a| a["text"].as_str().unwrap().contains(name));
        assert!(all.any(|a| a["serious"] == serious), "{}", p["advice"]);
    };
    // Nobody with this address is behind that zone, but a cable is soon changed.
    warns(&b.ok("change.propose", wish("10.99.7.8")).await, false, "No stranger");
    let p = b.ok("change.propose", wish("10.101.10.8")).await;
    warns(&p, true, "No vendor");

    // Once done, the comparison and the report name it.
    let first = p_snapshot(&b, &panorama).await;
    let apply =
        json!({ "source": panorama, "snapshot": first, "title": "Vendor", "operations": p["operations"] });
    assert_eq!(b.ok("change.apply", apply).await["problem"], Value::Null);
    b.ok("change.commit", json!({ "source": panorama, "description": "Vendor", "push": [] })).await;
    b.ok("config.fetch", json!(panorama)).await;
    let request = json!({ "before": { "source": panorama, "snapshot": first }, "after": { "source": panorama }, "everywhere": true });
    let c = b.ok("change.compare", request).await;
    let worse: Vec<&Value> = c["guards"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|g| g["before"] == "holds" && g["state"] == "broken")
        .collect();
    assert_eq!(worse.len(), 1, "{}", c["guards"]);
    let what = json!({ "type": "guards", "request": { "on": { "source": panorama }, "everywhere": true } });
    let d = b.ok("reports.preview", what).await.to_string();
    assert!(d.contains("No vendor") && d.contains("Vendor: "), "{d}");
}

/// The newest stored configuration of a source.
async fn p_snapshot(b: &Bench, source: &str) -> i64 {
    b.ok("config.fetch", json!(source)).await["snapshot"]["id"].as_i64().unwrap()
}
