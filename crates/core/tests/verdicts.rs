//! Verdicts on small configurations that are easy to get wrong. Each of them
//! was wrong once, or would be harmful if it were.
#![allow(clippy::unwrap_used, clippy::panic, clippy::expect_used)]

mod support;

use base64::Engine;
use serde_json::{Value, json};
use std::fmt::Display;
use support::config::*;
use support::{Bench, len};
use vertex_lab::{Fate, Lab};

/// A configuration that was read, to ask about.
struct Read<'a> {
    bench: &'a Bench,
    on: Value,
}

async fn read(bench: &Bench, xml: impl Display) -> Read<'_> {
    let data = base64::engine::general_purpose::STANDARD.encode(xml.to_string());
    let file = json!({ "type": "data", "name": "test.xml", "data": data });
    let source = bench.ok("files.import", file).await;
    Read { bench, on: json!({ "source": source["id"] }) }
}

impl Read<'_> {
    fn at(&self, place: &str) -> Read<'_> {
        let target = match place.split_once('/') {
            Some((serial, vsys)) => json!({ "type": "device", "serial": serial, "vsys": vsys }),
            None => json!({ "type": "scope", "name": place }),
        };
        Read { bench: self.bench, on: json!({ "source": self.on["source"], "target": target }) }
    }

    /// The verdict on a statement with what is said about it.
    async fn judged(&self, statement: &str) -> (String, String) {
        let guards = self.bench.ok("guards.read", json!(statement)).await;
        let ask = json!({ "on": self.on, "everywhere": false, "guards": guards });
        let found = self.bench.ok("guards.check", ask).await;
        let text = |v: &Value| v.as_str().unwrap().to_owned();
        (text(&found[0]["state"]), text(&found[0]["note"]))
    }

    async fn is(&self, statement: &str, state: &str) {
        let (found, note) = self.judged(statement).await;
        assert_eq!(found, state, "{statement} ({note})");
    }

    /// Names of the rules and objects that can go.
    async fn superfluous(&self) -> Vec<String> {
        let options = json!({
            "shadowed": true, "redundant": true, "expired": true, "disabled": true, "objects": true,
            "disableOnly": false
        });
        let ask = json!({ "on": self.on, "everywhere": true, "options": options, "keep": [] });
        let plan = self.bench.ok("change.cleanup", ask).await["plan"].clone();
        assert_eq!(plan["proven"], true, "{plan}");
        let names = |list: &Value, of: fn(&Value) -> &Value| {
            list.as_array().unwrap().iter().map(|x| of(x).as_str().unwrap().to_owned()).collect::<Vec<_>>()
        };
        let mut out = names(&plan["rules"], |r| &r["rule"]["name"]);
        out.extend(names(&plan["objects"], |o| &o["name"]));
        out
    }

    /// Whether every session is treated as in another configuration.
    async fn same_as(&self, after: &Read<'_>) -> bool {
        let ask = json!({ "before": self.on, "after": after.on, "everywhere": true });
        let found = self.bench.ok("change.compare", ask).await;
        let policies = found["policies"].as_array().unwrap();
        policies.iter().all(|p| p["equivalent"] == true)
    }

    /// What else has changed towards another configuration: `NAT rules: out`.
    async fn also(&self, after: &Read<'_>) -> String {
        let ask = json!({ "before": self.on, "after": after.on, "everywhere": true });
        let found = self.bench.ok("change.compare", ask).await;
        let one = |a: &Value| {
            let names: Vec<&str> = a["names"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
            format!("{}: {}", a["what"].as_str().unwrap(), names.join(", "))
        };
        found["also"].as_array().unwrap().iter().map(one).collect::<Vec<_>>().join("; ")
    }

    /// What VERTEX makes of a request for access.
    async fn wished(&self, wish: Value) -> Value {
        let mut question = json!({
            "from": [], "to": [], "source": [], "destination": [], "applications": [], "services": [],
            "users": []
        });
        for (key, value) in wish.as_object().unwrap() {
            question[key] = value.clone();
        }
        let ask =
            json!({ "on": self.on, "question": question, "action": "allow", "name": "Wish", "tags": [] });
        self.bench.ok("change.propose", ask).await
    }

    /// Follows one session, written as people write it.
    async fn traced(&self, session: &str) -> Value {
        let (text, zone) = session.split_once(" from ").map_or((session, None), |(s, z)| (s, Some(z)));
        let found = self.bench.ok("app.search", json!({ "text": text })).await;
        let flow = found.as_array().unwrap().iter().find(|f| f["type"] == "flow");
        let mut packet = flow.unwrap_or_else(|| panic!("{text} is no session"))["packet"].clone();
        if let Some(z) = zone {
            packet["from"] = json!(z);
        }
        let ask = json!({ "on": self.on, "packet": packet, "liveRoutes": false });
        self.bench.ok("trace.packet", ask).await["trace"].clone()
    }

    /// Where a session goes and what decides about it: `trust > untrust: allowed by out`.
    async fn way(&self, session: &str) -> String {
        let t = self.traced(session).await;
        let text = |v: &Value| v.as_str().unwrap_or("?").to_owned();
        let (from, to) = (text(&t["packet"]["from"]), text(&t["packet"]["to"]));
        format!("{from} > {to}: {} by {}", text(&t["outcome"]), text(&t["rule"]["name"]))
    }

    /// The zones that lead outside, and the rules that let somebody in from there.
    async fn exposed(&self) -> (Vec<String>, Vec<String>) {
        let found = self.bench.ok("policy.exposure", self.on.clone()).await;
        let names = |list: &Value, of: fn(&Value) -> &Value| {
            list.as_array().unwrap().iter().map(|x| of(x).as_str().unwrap_or("?").to_owned()).collect()
        };
        (names(&found["external"], |z| z), names(&found["exposed"], |e| &e["rule"]["name"]))
    }
}

const WEB: &str = "ssl,web-browsing";

#[tokio::test(flavor = "multi_thread")]
async fn what_only_the_firewall_knows_is_never_assumed() {
    let b = Bench::new(false).await;
    let lists = within("address", fqdn("app-server", "app.example.com"))
        + &within("address-group", dynamic_group("app-group", "'app'"))
        + &within("external-list", external_list("app-list") + &external_list("bad-list"));

    // A server that is let in by a name may have any address of the networks
    // that are blocked after it, so its rule is needed.
    for list in ["app-server", "app-group", "app-list"] {
        let let_in = rule("let-in", "trust", "dmz").dst(list).app(WEB);
        let blocked = rule("blocked", "trust", "dmz").dst("10.0.0.0/8").app(WEB).deny();
        let rest = rule("rest", "trust", "any").app(WEB);
        let with = read(&b, firewall(&[let_in.clone(), blocked.clone(), rest.clone()]).objects(&lists)).await;
        assert!(!with.superfluous().await.contains(&"let-in".to_owned()), "{list}");
        let without = read(&b, firewall(&[blocked, rest]).objects(&lists)).await;
        assert!(!with.same_as(&without).await, "{list}");

        // It cannot be said that nobody gets to these networks.
        let only = read(&b, firewall(std::slice::from_ref(&let_in)).objects(&lists)).await;
        let (state, note) = only.judged("block zone trust -> 10.0.0.0/8:443 ssl").await;
        assert_eq!(state, "unclear", "{list}");
        assert!(
            note.starts_with("‘let-in’ would allow it for whatever is in ") && note.contains("app"),
            "{note}"
        );
        // None of these is behind that zone, whatever the list has.
        only.is("block zone trust -> 198.51.100.0/24:443 ssl", "holds").await;
        // The list has something in it, so somebody gets through.
        only.is("block zone trust -> zone dmz any:443 ssl", "broken").await;
        only.is("allow zone trust -> zone dmz 10.1.2.20:443 ssl", "unclear").await;
        only.is("allow zone trust -> zone dmz any:443 ssl", "broken").await;

        // To block hostile addresses first does not make a permission untrue.
        let hostile = rule("hostile", "any", "any").dst("bad-list").deny();
        let first =
            read(&b, firewall(&[hostile, rule("rest", "trust", "dmz").app(WEB)]).objects(&lists)).await;
        let (state, note) = first.judged("allow zone trust -> zone dmz 10.1.2.20:443 ssl").await;
        assert_eq!(state, "holds");
        assert_eq!(note, "‘hostile’ still blocks whatever is in bad-list (external list).");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn users_and_sites_can_belong_to_several_groups() {
    let b = Bench::new(false).await;
    let web = |name: &str| rule(name, "trust", "untrust").app(WEB);
    let sites =
        within("profiles/custom-url-category", entry("partners", members("list", "www.example.com/")));

    // The same user can be in both groups, the same site in both categories.
    let staff = [web("chosen").users("corp\\vip"), web("no-staff").users("corp\\staff").deny(), web("rest")];
    assert_eq!(len(&json!(read(&b, firewall(&staff)).await.superfluous().await)), 0);
    let social =
        [web("chosen").sites("partners"), web("no-social").sites("social-networking").deny(), web("rest")];
    let found = read(&b, firewall(&social).objects(&sites)).await.superfluous().await;
    assert!(found.is_empty(), "{found:?}");

    let only = read(&b, firewall(&[web("staff-web").users("corp\\staff")])).await;
    only.is("block user corp\\bob -> zone untrust any:443 ssl", "unclear").await;
    only.is("block user corp\\contractors -> zone untrust any:443 ssl", "unclear").await;
    only.is("block user corp\\staff -> zone untrust any:443 ssl", "broken").await;
    only.is("block any -> zone untrust any:443 ssl", "broken").await;
    only.is("allow user corp\\staff zone trust -> zone untrust any:443 ssl", "holds").await;
    only.is("allow user corp\\bob zone trust -> zone untrust any:443 ssl", "unclear").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn zones_nobody_listed_are_still_different_zones() {
    let b = Bench::new(false).await;
    let same = rule("same-zone", "any", "any").with(within("rule-type", "intrazone"));
    let first = [same, rule("from-trust", "trust", "any"), rule("to-trust", "any", "trust")];
    let last = rule("everything-else", "any", "any").app("ssl");
    let without = Panorama { groups: group("branches", &rules(&first), ""), ..Panorama::default() };
    let with = Panorama {
        groups: group("branches", &(rules(&first) + &last.to_string()), ""),
        ..Panorama::default()
    };
    let (with, without) = (read(&b, with).await, read(&b, without).await);
    assert!(with.superfluous().await.is_empty());
    assert!(!with.same_as(&without).await);
    with.at("branches").is("block zone guest -> zone lab any:443 ssl", "broken").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn every_virtual_system_has_its_own_zones() {
    let b = Bench::new(false).await;
    let mut f =
        firewall(&[rule("remote-help", "untrust", "trust").app("ms-rdp"), rule("out", "trust", "untrust")]);
    f.interfaces += &(eth("ethernet1/4", "198.51.100.2/24") + &eth("ethernet1/5", "10.8.1.1/24"));
    f.routers += &router(
        "second",
        "ethernet1/4,ethernet1/5",
        &route("default", "0.0.0.0/0", "198.51.100.1", "ethernet1/4"),
    );
    let zones = zone("untrust", "ethernet1/4") + &zone("trust", "ethernet1/5");
    f.others = vsys("vsys2", "", &zones, &rules(&[rule("out", "trust", "untrust")]), "");
    let both = read(&b, f).await;
    let (first, second) = (both.at("vsys1"), both.at("vsys2"));

    first.is("block zone untrust -> zone trust", "broken").await;
    first.is("block any -> 10.1.1.0/24:3389 ms-rdp", "broken").await;
    second.is("block zone untrust -> zone trust", "holds").await;
    second.is("block any -> 10.8.1.0/24:3389 ms-rdp", "holds").await;
    assert_eq!(first.exposed().await, (vec!["untrust".into()], vec!["remote-help".into()]));
    assert_eq!(second.exposed().await, (vec!["untrust".into()], vec![]));
    assert_eq!(first.way("10.1.1.5 -> 8.8.8.8:443 ssl").await, "trust > untrust: allowed by out");
    assert_eq!(second.way("10.8.1.5 -> 8.8.8.8:443 ssl").await, "trust > untrust: allowed by out");
}

#[tokio::test(flavor = "multi_thread")]
async fn templates_are_laid_over_each_other_setting_by_setting() {
    let b = Bench::new(false).await;
    let whole = firewall(&[]);
    let network = |ethernet: &str, routers: &str| {
        let interfaces = within("interface/ethernet", ethernet);
        within("network", interfaces + &within("virtual-router", routers))
    };
    let template = |name: &str, inside: &str| {
        entry(name, within("config/devices", entry("localhost.localdomain", inside)))
    };
    let zones = within("vsys", entry("vsys1", within("zone", &whole.zones)));
    let base = template("base", &(network(&whole.interfaces, &whole.routers) + &zones));
    let let_in = rule("let-in", "untrust", "dmz").app(WEB);
    let device = entry("000000000701", "<hostname>fw-a</hostname>");
    // What a site adds to the template that all sites have.
    let route =
        network("", &router("default", "", &route("branch", "10.50.0.0/16", "10.1.1.254", "ethernet1/2")));
    let protection = within("network", "<zone-protection-profile>strict</zone-protection-profile>");
    let protection = within("vsys", entry("vsys1", within("zone", entry("untrust", protection))));
    let comment = "<comment>uplink</comment><layer3><mtu>1400</mtu></layer3>";
    for site in ["", &route, &protection, &network(&entry("ethernet1/1", comment), "")] {
        let devices = within("devices", "<entry name=\"000000000701\"/>");
        let panorama = Panorama {
            groups: group(
                "branches",
                &rules(&[let_in.clone(), rule("out", "trust", "untrust").app(WEB)]),
                &devices,
            ),
            templates: template("site", site) + &base,
            stacks: entry(
                "stack",
                within("templates", "<member>site</member><member>base</member>") + &devices,
            ),
            managed: device.clone(),
            ..Panorama::default()
        };
        let whole = read(&b, panorama).await;
        let fw = whole.at("000000000701/vsys1");
        assert_eq!(fw.way("10.1.1.5 -> 8.8.8.8:443 ssl").await, "trust > untrust: allowed by out", "{site}");
        assert_eq!(fw.exposed().await, (vec!["untrust".into()], vec!["let-in".into()]), "{site}");
        fw.is("block zone untrust -> zone dmz", "broken").await;
        if site == route {
            assert_eq!(fw.traced("10.1.1.5 -> 10.50.1.1:443 ssl").await["gateway"], "10.1.1.254");
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn where_the_internet_is_does_not_depend_on_names() {
    let b = Bench::new(false).await;
    let let_in = [rule("let-in", "fiber", "dmz").app(WEB)];
    let fiber = |interfaces: String, routes: &str, more: &str| {
        let mut f = firewall(&let_in);
        f.zones = f.zones.replace("untrust", "fiber");
        f.interfaces = f.interfaces.replace(&eth("ethernet1/1", "203.0.113.2/24"), &interfaces);
        f.routers = router("default", "ethernet1/1,ethernet1/2,ethernet1/3", routes)
            .replace("</entry>", &format!("{more}</entry>"));
        f
    };
    let fixed = eth("ethernet1/1", "203.0.113.2/24");
    let halves = route("low", "0.0.0.0/1", "203.0.113.1", "ethernet1/1")
        + &route("high", "128.0.0.0/1", "203.0.113.1", "ethernet1/1");
    let dhcp = entry("ethernet1/1", within("layer3/dhcp-client", "<enable>yes</enable>"));
    let pppoe = entry("ethernet1/1", within("layer3/pppoe", "<enable>yes</enable>"));
    let peer = |address: &str| {
        let peer = within("peer-address", format!("<ip>{address}</ip>")) + "<enable>yes</enable>";
        let peers = within("peer-group", entry("uplink", within("peer", entry("one", peer))));
        let bgp = format!("<enable>yes</enable><router-id>10.1.1.1</router-id>{peers}");
        within("protocol/bgp", bgp)
    };
    let known = (vec!["fiber".to_owned()], vec!["let-in".to_owned()]);
    for (what, f) in [
        ("two halves", fiber(fixed.clone(), &halves, "")),
        ("dhcp", fiber(dhcp, "", "")),
        ("pppoe", fiber(pppoe, "", "")),
        ("a provider", fiber(fixed.clone(), "", &peer("203.0.113.1"))),
    ] {
        assert_eq!(read(&b, f).await.exposed().await, known, "{what}");
    }

    // Where nothing tells, nothing is claimed, and somebody can say it.
    let silent = read(&b, fiber(fixed, "", &peer("10.1.1.254"))).await;
    let found = b.ok("policy.exposure", silent.on.clone()).await;
    assert_eq!((&found["external"], &found["complete"]), (&json!([]), &json!(false)));
    assert_eq!(found["zones"], json!(["dmz", "fiber", "trust"]));
    let said = |outside: Value| json!({ "source": silent.on["source"], "zones": [{ "zone": "fiber", "outside": outside }] });
    b.ok("policy.outside", said(json!(true))).await;
    assert_eq!(silent.exposed().await, known);
    b.ok("policy.outside", said(Value::Null)).await;
    assert_eq!(silent.exposed().await.0, Vec::<String>::new());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_partner_outside_does_not_change_the_internet() {
    let b = Bench::new(false).await;
    let mut f = firewall(&[
        rule("out", "trust", "untrust"),
        rule("private", "any", "dmz").src("10.0.0.0/8").app("ssh"),
        rule("shop", "any", "dmz").app("ssl"),
    ]);
    f.interfaces += &eth("ethernet1/4", "10.9.9.1/24");
    f.zones += &zone("partners", "ethernet1/4");
    f.routers = router(
        "default",
        "ethernet1/1,ethernet1/2,ethernet1/3,ethernet1/4",
        &(route("default", "0.0.0.0/0", "203.0.113.1", "ethernet1/1")
            + &route("partner", "10.50.0.0/16", "10.9.9.2", "ethernet1/4")),
    );
    let f = read(&b, f).await;
    let from = async || {
        let found = b.ok("policy.exposure", f.on.clone()).await["exposed"].clone();
        let one = |e: &Value| {
            let regions = e["regions"].as_array().unwrap().iter();
            let from: Vec<_> = regions.map(|r| format!("{} {}", r["from"], r["source"])).collect();
            format!("{} {}: {}", e["rule"]["name"], e["anyone"], from.join(", ")).replace('"', "")
        };
        found.as_array().unwrap().iter().map(one).collect::<Vec<_>>()
    };
    // Nobody knows where this network is, and the internet is not the place.
    let nowhere = "block zone trust -> 10.77.0.0/16";
    let verdict = f.judged(nowhere).await;
    assert_eq!(verdict.0, "elsewhere", "{}", verdict.1);
    assert_eq!(from().await, ["shop true: [untrust] [any]"]);

    // Somebody else's network is outside as well. There, private addresses are
    // to be expected, but on the internet they still are not.
    let zones = json!([{ "zone": "partners", "outside": true }]);
    b.ok("policy.outside", json!({ "source": f.on["source"], "zones": zones })).await;
    assert_eq!(f.judged(nowhere).await, verdict);
    let found = from().await;
    assert_eq!(found, ["private false: [partners] [10.0.0.0/8]", "shop true: [partners,untrust] [any]"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_zone_that_nobody_has_leads_nowhere() {
    let b = Bench::new(false).await;
    // Shared rules name the zones of every site, but this one has no WAN.
    let let_in = [
        rule("private", "wan,untrust", "dmz").src("10.0.0.0/8").app("ssh"),
        rule("shop", "wan,untrust", "dmz").app("ssl"),
    ];
    let site = firewall(&[]);
    let network = within("network", within("interface/ethernet", &site.interfaces))
        .replace("</network>", &format!("{}</network>", within("virtual-router", &site.routers)));
    let inside = network + &within("vsys", entry("vsys1", within("zone", &site.zones)));
    let devices = within("devices", "<entry name=\"000000000701\"/>");
    let panorama = Panorama {
        groups: group("branches", &rules(&let_in), &devices),
        templates: entry("site", within("config/devices", entry("localhost.localdomain", inside))),
        stacks: entry("stack", within("templates", "<member>site</member>") + &devices),
        managed: entry("000000000701", "<hostname>fw-a</hostname>"),
        ..Panorama::default()
    };
    let read = read(&b, panorama).await;
    let expected = (vec!["untrust".to_owned()], vec!["shop".to_owned()]);
    assert_eq!(read.at("branches").exposed().await, expected);

    // Said for the whole configuration, it still concerns only those who have it.
    let zones = json!([{ "zone": "wan", "outside": true }]);
    b.ok("policy.outside", json!({ "source": read.on["source"], "zones": zones })).await;
    assert_eq!(read.at("branches").exposed().await, expected);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_published_server_has_two_addresses() {
    let b = Bench::new(false).await;
    let publish = [rule("publish", "untrust", "dmz").dst("203.0.113.10").app(WEB)];
    let nat = |from: &str, to: &str, source: &str, destination: &str, does: &str| {
        let lists = [("from", from), ("to", to), ("source", source), ("destination", destination)];
        let lists: String = lists.iter().map(|(tag, items)| members(tag, items)).collect();
        entry("web", lists + "<service>any</service>" + does)
    };
    let both_ways = within(
        "source-translation/static-ip",
        "<translated-address>203.0.113.10</translated-address><bi-directional>yes</bi-directional>",
    );
    let by_name =
        within("dynamic-destination-translation", "<translated-address>server</translated-address>");
    let objects = within("address", fqdn("server", "server.example.com"));
    for (server, rule) in [
        ("10.1.2.10", nat("dmz", "untrust", "10.1.2.10", "any", &both_ways)),
        ("server", nat("untrust", "untrust", "any", "203.0.113.10", &by_name)),
    ] {
        let mut f = firewall(&publish).objects(&objects);
        f.nat = rule;
        let f = read(&b, f).await;
        for statement in ["block zone untrust -> 203.0.113.10", "block zone untrust -> zone dmz"] {
            f.is(statement, "broken").await;
        }
        let found = b.ok("policy.exposure", f.on.clone()).await["exposed"][0].clone();
        assert_eq!(found["regions"][0]["destination"], json!(["203.0.113.10"]), "{found}");
        assert!(found["server"][0].as_str().unwrap().starts_with(server), "{found}");
        assert_eq!(found["nat"]["name"], "web");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn routes_are_chosen_the_way_a_firewall_chooses() {
    let b = Bench::new(false).await;
    let ways = [rule("to-mpls", "trust", "mpls"), rule("out", "trust", "untrust")];
    let with = |first: &str, second: &str| {
        let mut f = firewall(&ways);
        f.interfaces += &eth("ethernet1/4", "192.0.2.2/30");
        f.zones += &zone("mpls", "ethernet1/4");
        let through = |name: &str, hop: &str, interface: &str, more: &str| {
            route(name, "10.9.0.0/16", hop, interface).replace("</entry>", &format!("{more}</entry>"))
        };
        let routes = through("a", "203.0.113.1", "ethernet1/1", first)
            + &through("b", "192.0.2.1", "ethernet1/4", second);
        f.routers = router("default", "ethernet1/1,ethernet1/2,ethernet1/3,ethernet1/4", &routes);
        f
    };
    let session = "10.1.1.5 -> 10.9.1.1:443 ssl";
    for first in [
        "<admin-dist>200</admin-dist><metric>1</metric>",
        "<route-table><no-install/></route-table>",
        "<route-table><multicast/></route-table>",
        "<metric>50</metric>",
    ] {
        let f = read(&b, with(first, "<metric>20</metric>")).await;
        assert_eq!(f.way(session).await, "trust > mpls: allowed by to-mpls", "{first}");
    }

    // Two routers know the way to the same address. The zone tells which one it is.
    for other in ["a-guest", "z-guest"] {
        let mut f = firewall(&[rule("publish", "corp-isp", "corp").app(WEB)]);
        f.interfaces = eth("ethernet1/1", "203.0.113.2/24")
            + &eth("ethernet1/2", "10.2.2.1/24")
            + &eth("ethernet1/3", "198.51.100.2/24")
            + &eth("ethernet1/4", "10.2.2.1/24");
        f.zones = zone("corp-isp", "ethernet1/1")
            + &zone("corp", "ethernet1/2")
            + &zone("guest-isp", "ethernet1/3")
            + &zone("guest", "ethernet1/4");
        f.routers = router(
            "corp",
            "ethernet1/1,ethernet1/2",
            &route("default", "0.0.0.0/0", "203.0.113.1", "ethernet1/1"),
        ) + &router(
            other,
            "ethernet1/3,ethernet1/4",
            &route("default", "0.0.0.0/0", "198.51.100.1", "ethernet1/3"),
        );
        let f = read(&b, f).await;
        let way = f.way("8.8.8.8 -> 10.2.2.5:443 ssl from corp-isp").await;
        assert_eq!(way, "corp-isp > corp: allowed by publish", "{other}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn an_interface_without_a_zone_passes_nothing() {
    let b = Bench::new(false).await;
    let mut f = firewall(&[rule("all", "any", "any")]);
    f.zones = zone("untrust", "ethernet1/1") + &zone("trust", "ethernet1/2");
    let t = read(&b, f).await.traced("10.1.1.5 -> 10.1.2.5:443 ssl").await;
    assert_eq!(t["outcome"], "dropped", "{t}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_rule_with_limits_nobody_reads_is_not_unlimited() {
    let b = Bench::new(false).await;
    let web = |name: &str| rule(name, "trust", "untrust").app(WEB);
    // What only the firewall can tell limits the first rule, so the second
    // one is needed, and what the first one does is not certain.
    for limit in [
        members("source-device", "cameras"),
        members("destination-device", "printers"),
        members("source-imsi", "310150123456789"),
        within("source-hip", "<member>infected</member>"),
        members("some-new-criterion", "x"),
    ] {
        let blocked = web("blocked").with(&limit).deny();
        let f = read(&b, firewall(&[blocked, web("rest")])).await;
        assert!(f.superfluous().await.is_empty(), "{limit}");
        f.is("block zone trust -> zone untrust any:443 ssl", "broken").await;
        f.is("allow zone trust -> zone untrust any:443 ssl", "broken").await;
        let t = f.traced("10.1.1.5 -> 8.8.8.8:443 ssl").await;
        assert_eq!(t["rule"]["name"], "rest", "{limit}");
        assert_eq!(len(&t["caveats"]), 1, "{t}");
        // With nothing in it, it is no limit.
        let open = limit.replace(|c: char| c.is_ascii_digit(), "");
        let open = open.replace("infected", "any").replace("cameras", "any").replace("printers", "any");
        let open = open.replace("<member></member>", "<member>any</member>").replace(">x<", ">any<");
        let f = read(&b, firewall(&[web("blocked").with(open).deny(), web("rest")])).await;
        assert_eq!(f.superfluous().await, ["rest"], "{limit}");
    }

    // What a filter selects by its characteristics is known for the content of
    // a device only.
    let subcategory = members("subcategory", "encrypted-tunnel");
    for (what, blocks) in [
        ("<tagging><tag><member>Sanctioned</member></tag></tagging>".to_owned(), "unclear"),
        ("<is-saas>yes</is-saas>".to_owned(), "unclear"),
        ("<used-by-malware>yes</used-by-malware>".to_owned(), "unclear"),
        (subcategory.clone() + &members("exclude", "ssl"), "broken"),
        (subcategory, "holds"),
    ] {
        let objects = within("application-filter", entry("some", &what));
        let filtered = rule("filtered", "trust", "untrust").with("").deny();
        let filtered = Rule::app(filtered, "some").svc("any");
        let f = read(&b, firewall(&[filtered, web("rest")]).objects(objects)).await;
        assert!(f.superfluous().await.is_empty(), "{what}");
        let (state, note) = f.judged("block zone trust -> zone untrust any:443 ssl").await;
        // To allow is what the second rule does, unless the filter is sure.
        assert_eq!(state, if blocks == "holds" { "holds" } else { "broken" }, "{what}: {note}");
        let state = f.judged("allow zone trust -> zone untrust any:443 ssl").await.0;
        let allows = [("unclear", "unclear"), ("broken", "holds"), ("holds", "broken")];
        assert_eq!(state, allows.iter().find(|a| a.0 == blocks).unwrap().1, "{what}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn ports_are_told_for_the_application_they_belong_to() {
    let b = Bench::new(false).await;
    let rules = [rule("basics", "trust", "untrust").app("ssh,ssl,ms-rdp").svc("application-default")];
    let fw = read(&b, firewall(&rules)).await;
    let told = async |question: Value| {
        let found = b.ok("policy.ask", json!({ "on": fw.on, "question": question })).await;
        let line = |r: &Value| {
            let text = |v: &Value| {
                v.as_array().unwrap().iter().map(|x| x.as_str().unwrap()).collect::<Vec<_>>().join(", ")
            };
            format!("{} on {}", text(&r["applications"]), text(&r["services"]))
        };
        let of = |d: &Value| d["regions"].as_array().unwrap().iter().map(line).collect::<Vec<_>>();
        found["decided"].as_array().unwrap().iter().map(of).collect::<Vec<_>>()
    };
    // Remote desktop has no port among these.
    let some = json!({ "from": ["trust"], "to": ["untrust"], "services": ["tcp/443", "tcp/22"] });
    let found = told(some).await;
    assert_eq!(found[0], ["ssh, ssl on application-default (tcp/22, tcp/443)"]);
    // Neither can use the port of the other, which is left to the next rule.
    assert!(found[1].contains(&"ssh on tcp/443".to_owned()), "{found:?}");
    assert!(found[1].contains(&"ssl on tcp/22".to_owned()), "{found:?}");
    let one = json!({ "from": ["trust"], "to": ["untrust"], "applications": ["ssl"] });
    assert_eq!(told(one).await, [["ssl on tcp/443"], ["ssl on any except tcp/443"]]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_rule_for_one_virtual_system_concerns_no_other() {
    let b = Bench::new(false).await;
    let target = |inside: &str| within("target", within("devices", entry("000000000701", inside)));
    let second = target(&within("vsys", "<entry name=\"vsys2\"/>"));
    let rules_of = |target: &str| {
        let lockdown = rule("lockdown", "any", "any").with(target).deny();
        rules(&[lockdown, rule("web", "trust", "untrust").app(WEB)])
    };
    let zones = |name: &str| entry(name, within("zone", zone("trust", "") + &zone("untrust", "")));
    let inside = within("vsys", zones("vsys1") + &zones("vsys2"));
    let template = entry("base", within("config/devices", entry("localhost.localdomain", inside)));
    let systems = within("vsys", "<entry name=\"vsys1\"/><entry name=\"vsys2\"/>");
    let member = within("devices", entry("000000000701", &systems));
    for (target, first, last) in [
        (second.clone(), "allowed by web", "blocked by lockdown"),
        (target(""), "blocked by lockdown", "blocked by lockdown"),
        (
            second.replace("</target>", "<negate>yes</negate></target>"),
            "blocked by lockdown",
            "allowed by web",
        ),
    ] {
        let whole = read(
            &b,
            Panorama {
                groups: group("branches", &rules_of(&target), &member),
                templates: template.clone(),
                stacks: entry(
                    "stack",
                    within("templates", "<member>base</member>")
                        + &within("devices", "<entry name=\"000000000701\"/>"),
                ),
                managed: entry("000000000701", "<hostname>fw-a</hostname>"),
                ..Panorama::default()
            },
        )
        .await;
        let session = "10.1.1.5 -> 8.8.8.8:443 ssl from=trust to=untrust";
        for (vsys, decided) in [("vsys1", first), ("vsys2", last)] {
            let way = whole.at(&format!("000000000701/{vsys}")).way(session).await;
            assert!(way.ends_with(decided), "{vsys}: {way}, {target}");
        }
        // Seen from the group, both can be.
        assert!(!whole.superfluous().await.contains(&"web".to_owned()), "{target}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn what_a_rule_does_besides_allowing_counts() {
    let b = Bench::new(false).await;
    let profile = |kind: &str| within("profile-setting/profiles", within(kind, "<member>strict</member>"));
    let special = |with: &str| rule("special", "trust", "untrust").src("10.1.1.0/28").app(WEB).with(with);
    let general = |with: &str| rule("general", "trust", "untrust").app(WEB).with(with);
    let virus = profile("virus");
    let unscanned =
        "<option><disable-server-response-inspection>yes</disable-server-response-inspection></option>";
    for (first, second) in [
        (special("<qos><marking><ip-dscp>ef</ip-dscp></marking></qos>"), general("")),
        (special(&virus), general(&(virus.clone() + unscanned))),
        (special(&profile("gtp")), general("")),
        (special(&profile("sctp")), general("")),
        (special(&profile("ai-security")), general("")),
        (special("<icmp-unreachable>yes</icmp-unreachable>").deny(), general("").deny()),
    ] {
        let with = read(&b, firewall(&[first.clone(), second.clone()])).await;
        assert!(with.superfluous().await.is_empty(), "{first}");
        assert!(!with.same_as(&read(&b, firewall(std::slice::from_ref(&second))).await).await, "{first}");
    }
    // What says the same in other words does not.
    for with in
        ["", "<option><disable-server-response-inspection>no</disable-server-response-inspection></option>"]
    {
        let f = read(&b, firewall(&[special(with), general("")])).await;
        assert_eq!(f.superfluous().await, ["special"], "{with}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn objects_that_are_used_anywhere_stay() {
    let b = Bench::new(false).await;
    let tag = |t: &str| members("tag", t);
    let server = entry("web1", within("ip-netmask", "10.1.2.10") + &tag("web"));
    let objects =
        within("address", server + &address("pool", "203.0.113.20") + &address("hop", "10.1.1.254"))
            + &within("address-group", dynamic_group("servers", "'web'"))
            + &within("tag", entry("web", ""))
            + &within("service", service("odd", "tcp", "9000"))
            + &within(
                "schedule",
                entry("nightly", within("schedule-type/recurring/daily", "<member>01:00-02:00</member>")),
            )
            + &within("application", entry("erp", within("default/port", "<member>tcp/7000</member>")))
            + &within("profiles/dos-protection", entry("flood", "<type>classified</type>"))
            + &within("log-settings/profiles", entry("to-siem", ""));
    let mut f = firewall(&[rule("to-servers", "untrust", "dmz").dst("servers").app(WEB)]).objects(&objects);
    let any = |tags: &[&str]| tags.iter().map(|t| members(t, "any")).collect::<String>();
    f.nat = entry(
        "out",
        members("from", "trust")
            + &members("to", "untrust")
            + &any(&["source", "destination"])
            + "<service>any</service>"
            + &within(
                "source-translation/dynamic-ip",
                members("translated-address", "203.0.113.30")
                    + &within("fallback", members("translated-address", "pool")),
            ),
    );
    f.rulebase = within(
        "application-override/rules",
        entry(
            "custom",
            any(&["from", "to", "source", "destination"])
                + "<protocol>tcp</protocol><port>7000</port><application>erp</application>",
        ),
    ) + &within(
        "dos/rules",
        entry(
            "dos",
            within("from/zone", "<member>untrust</member>")
                + &within("to/zone", "<member>dmz</member>")
                + &any(&["source", "destination", "service"])
                + "<action><protect/></action><schedule>nightly</schedule>"
                + &within("protection/classified/profile", "flood")
                + "<log-setting>to-siem</log-setting>",
        ),
    ) + &within(
        "network-packet-broker/rules",
        entry(
            "broker",
            any(&["from", "to", "destination"]) + &members("source", "hop") + &members("service", "odd"),
        ),
    );
    let whole = read(&b, &f).await;
    assert_eq!(whole.superfluous().await, Vec::<String>::new());
    // Without their users, they can go.
    f.rulebase.clear();
    f.nat.clear();
    f.rules.clear();
    let mut left = read(&b, &f).await.superfluous().await;
    left.sort();
    assert_eq!(left, ["erp", "flood", "hop", "nightly", "odd", "pool", "servers", "to-siem", "web1"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_nearest_definition_of_a_name_counts() {
    let b = Bench::new(false).await;
    let ask = async |shared: &str, own: &str, first: Rule, statement: &str, state: &str| {
        let whole = Panorama {
            shared: shared.to_owned(),
            groups: group("branches", &rules(&[first]), own),
            ..Panorama::default()
        };
        read(&b, whole).await.at("branches").is(statement, state).await;
    };
    // A group further down replaces a single object above, whatever its kind.
    let shared = within("service", service("web", "tcp", "80") + &service("other", "tcp", "8443"));
    let own = within("service-group", entry("web", members("members", "other")));
    let web = rule("web", "trust", "untrust").svc("web");
    ask(&shared, &own, web.clone(), "block zone trust -> zone untrust any:8443", "broken").await;
    ask(&shared, &own, web, "block zone trust -> zone untrust any:80", "holds").await;
    let shared = within("address", address("server", "10.0.0.1") + &address("new", "10.77.0.10"));
    let own = within("address-group", entry("server", members("static", "new")));
    let to = rule("to", "trust", "dmz").dst("server").app("ssl");
    ask(&shared, &own, to.clone(), "block zone trust -> 10.77.0.10:443 ssl", "broken").await;
    ask(&shared, &own, to.clone(), "block zone trust -> 10.0.0.1:443 ssl", "holds").await;
    let shared = within("application", entry("erp", within("default/port", "<member>tcp/7000</member>")));
    let own = within("application-group", entry("erp", members("members", WEB)));
    let erp = rule("erp", "trust", "dmz").app("erp");
    ask(&shared, &own, erp, "block zone trust -> zone dmz any:443 ssl", "broken").await;

    // Unless Panorama prefers the objects of the ancestors.
    let shared = within("address", address("server", "10.0.0.1"));
    let own = within("address", address("server", "10.77.0.10"));
    let whole = Panorama { shared, groups: group("branches", &rules(&[to]), &own), ..Panorama::default() };
    let prefers = "<ancestor-objects-take-precedence>yes</ancestor-objects-take-precedence>";
    let prefers = within("deviceconfig/setting/management", prefers);
    let text = whole.to_string();
    let changed = text.replace("<template>", &format!("{prefers}<template>"));
    for (text, held) in [(text, "10.0.0.1"), (changed, "10.77.0.10")] {
        let whole = read(&b, text).await;
        whole.at("branches").is(&format!("block zone trust -> {held}:443 ssl"), "holds").await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn groups_can_contain_each_other_in_any_way() {
    let b = Bench::new(false).await;
    let holds = |name: String, items: String| entry(&name, members("static", &items));
    let twice = |i: usize| if i == 0 { "one".to_owned() } else { format!("g{},h{}", i - 1, i - 1) };
    let doubling: String =
        (0..60).map(|i| holds(format!("g{i}"), twice(i)) + &holds(format!("h{i}"), twice(i))).collect();
    let chain: String = (0..20_000).map(|i| holds(format!("n{i}"), format!("n{}", i + 1))).collect();
    let circle = holds("c1".into(), "c2".into())
        + &holds("c2".into(), "c3,one".into())
        + &holds("c3".into(), "c1,c2,c3".into());
    for (first, groups) in [
        ("g59", doubling),
        ("n0", chain + &holds("n20000".into(), "one".into())),
        ("c1", circle.clone()),
        ("c3", circle),
    ] {
        let objects = within("address", address("one", "10.1.2.10")) + &within("address-group", groups);
        let to = rule("to", "trust", "dmz").dst(first).app("ssl");
        let f = read(&b, firewall(&[to]).objects(objects)).await;
        f.is("block zone trust -> 10.1.2.10:443 ssl", "broken").await;
        f.is("block zone trust -> any except 10.1.2.10", "holds").await;
        let page = json!({ "on": f.on, "filter": "", "offset": 0, "limit": 10 });
        assert_eq!(b.ok("policy.rules", page).await["rows"][0]["name"], "to");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_comparison_says_what_it_did_not_compare() {
    let b = Bench::new(false).await;
    let any = |tags: &[&str]| tags.iter().map(|t| members(t, "any")).collect::<String>();
    let web =
        rule("web", "trust", "untrust").app("ssl,erp").sites("partners").with("<schedule>nightly</schedule>");
    let web = web.with(within("profile-setting/profiles/vulnerability", "<member>strict</member>"));
    let port = |n: u16| {
        within("application", entry("erp", within("default/port", format!("<member>tcp/{n}</member>"))))
    };
    let sites = |s: &str| within("profiles/custom-url-category", entry("partners", members("list", s)));
    let nightly = |s: &str| {
        within("schedule", entry("nightly", within("schedule-type/recurring", members("daily", s))))
    };
    let strict = |action: &str| {
        let rules = within("rules", entry("all", within("action", format!("<{action}/>"))));
        within("profiles/vulnerability", entry("strict", rules))
    };
    let spare = |host: &str| {
        within("external-list", entry("spare", within("type/ip/url", format!("https://{host}.example/"))))
    };
    let objects = [port(7000), sites("www.example.com/"), nightly("01:00-02:00"), strict("reset-both")];
    let with = |objects: &[String]| {
        let all = objects.concat().replace("</profiles><profiles>", "");
        firewall(std::slice::from_ref(&web))
            .objects(all + &within("address", address("pool", "203.0.113.20")) + &spare("one"))
    };
    let nat = entry(
        "out",
        members("from", "trust")
            + &members("to", "untrust")
            + &any(&["source", "destination"])
            + "<service>any</service>"
            + &within("source-translation/dynamic-ip", members("translated-address", "pool")),
    );
    let decrypt = |what: &str| {
        let on = any(&["from", "to", "source", "destination", "service", "category"]);
        within("decryption/rules", entry("inspect", on + &format!("<action>{what}</action>")))
    };
    let plain = {
        let mut f = with(&objects);
        f.nat = nat.clone();
        f.rulebase = decrypt("decrypt");
        f
    };
    let changed = |i: usize, with_this: String| {
        let mut other = objects.clone();
        other[i] = with_this;
        let mut f = with(&other);
        (f.nat, f.rulebase) = (plain.nat.clone(), plain.rulebase.clone());
        f
    };
    let but = |change: &dyn Fn(&mut Firewall)| {
        let mut f = plain.clone();
        change(&mut f);
        f
    };
    let before = read(&b, &plain).await;
    for (after, what) in [
        (plain.clone(), ""),
        // Words for people and what nobody uses change nothing.
        (
            but(&|f| {
                f.nat = f
                    .nat
                    .replace("</entry>", "<description>x</description><tag><member>a</member></tag></entry>")
            }),
            "",
        ),
        (but(&|f| f.objects += &within("service", service("spare", "tcp", "1"))), ""),
        (but(&|f| f.objects = f.objects.replace(&spare("one"), &spare("two"))), ""),
        (but(&|f| f.nat = f.nat.replace("trust</member></from>", "dmz</member></from>")), "NAT rules: out"),
        (but(&|f| f.nat.clear()), "NAT rules: out"),
        (but(&|f| f.nat = f.nat.replace("</entry>", "<disabled>yes</disabled></entry>")), "NAT rules: out"),
        (but(&|f| f.objects = f.objects.replace("203.0.113.20", "203.0.113.21")), "Addresses: pool"),
        (but(&|f| f.rulebase = decrypt("no-decrypt")), "Decryption rules: inspect"),
        (
            but(&|f| f.routers = f.routers.replace("203.0.113.1<", "203.0.113.9<")),
            "Interfaces, zones and routes: route 0.0.0.0/0",
        ),
        (
            but(&|f| f.zones = f.zones.replace("ethernet1/3", "ethernet1/4")),
            "Interfaces, zones and routes: zone dmz",
        ),
        (changed(0, port(9000)), "Custom applications: erp"),
        (changed(1, sites("*.com/")), "URL categories: partners"),
        (changed(2, nightly("00:00-23:59")), "Schedules: nightly"),
        (changed(3, strict("alert")), "Security profiles: strict"),
    ] {
        let after = read(&b, after).await;
        assert!(before.same_as(&after).await || what.is_empty(), "{what}");
        assert_eq!(before.also(&after).await, what);
    }
    // The order of rules counts, as the first that fits is used.
    let two = |a: &str, b: &str| {
        let second = nat.replace("\"out\"", "\"second\"");
        but(&|f| f.nat = [a, b].map(|n| if n == "out" { nat.clone() } else { second.clone() }).concat())
    };
    let (a, z) = (read(&b, two("out", "second")).await, read(&b, two("second", "out")).await);
    assert_eq!(a.also(&z).await, "NAT rules: out, second");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_firewall_that_moves_takes_other_rules() {
    let b = Bench::new(false).await;
    let device = within("devices", "<entry name=\"000000000701\"/>");
    let all = |first: &str, second: &str, managed: &str| Panorama {
        groups: group("branches", &rules(&[rule("web", "trust", "untrust").app(WEB)]), first)
            + &group("labs", &rules(&[rule("all", "any", "any")]), second),
        managed: managed.to_owned(),
        ..Panorama::default()
    };
    let known = entry("000000000701", "<hostname>fw-a</hostname>");
    let before = read(&b, all(&device, "", &known)).await;
    let after = read(&b, all("", &device, &known)).await;
    let ask = json!({ "before": before.on, "after": after.on, "everywhere": true });
    let found = b.ok("change.compare", ask).await;
    let moved = found["policies"].as_array().unwrap().iter().find(|p| p["equivalent"] == false).unwrap();
    assert_eq!(moved["name"], "fw-a, which was in branches and is in labs");
    assert_eq!(moved["rows"][0]["afterName"], "all");
    let without = read(&b, all(&device, "", &known)).await;
    let gone = read(&b, all("", "", "")).await;
    let ask = json!({ "before": without.on, "after": gone.on, "everywhere": true });
    assert_eq!(b.ok("change.compare", ask).await["gone"], json!(["fw-a in branches"]));
}

#[tokio::test(flavor = "multi_thread")]
async fn applications_have_other_ports_once_they_are_decrypted() {
    let b = Bench::new(false).await;
    let any = |tags: &[&str]| tags.iter().map(|t| members(t, "any")).collect::<String>();
    let on = |category: &str| {
        any(&["from", "to", "source", "destination", "service"]) + &members("category", category)
    };
    let decrypt = |what: &str, category: &str| {
        within("decryption/rules", entry("inspect", on(category) + &format!("<action>{what}</action>")))
    };
    let with = |rules: &[Rule], rulebase: String| {
        let mut f = firewall(rules);
        f.rulebase = rulebase;
        f
    };
    let web = rule("web", "trust", "untrust").app("web-browsing").svc("application-default");
    let one = std::slice::from_ref(&web);
    let session = "10.1.1.5 -> 198.51.100.7:443 web-browsing";

    // Without decryption, what is on port 443 is no web-browsing by default.
    let plain = read(&b, with(one, String::new())).await;
    assert_eq!(plain.way(session).await, "trust > untrust: blocked by interzone-default");
    plain.is("block zone trust -> zone untrust any:443 web-browsing", "holds").await;
    let left = read(&b, with(one, decrypt("no-decrypt", "any"))).await;
    assert_eq!(left.way(session).await, "trust > untrust: blocked by interzone-default");

    let open = read(&b, with(one, decrypt("decrypt", "any"))).await;
    assert_eq!(open.way(session).await, "trust > untrust: allowed by web");
    open.is("block zone trust -> zone untrust any:443 web-browsing", "broken").await;
    open.is("block zone trust -> zone untrust any:8443 web-browsing", "holds").await;
    // That changes what happens to traffic, and not only how much is seen of it.
    assert!(!plain.same_as(&open).await);

    // Only the firewall knows the category, so only it knows about the port.
    let some = read(&b, with(one, decrypt("decrypt", "social-networking"))).await;
    let t = some.traced(session).await;
    assert!(
        t["caveats"].to_string().contains("would allow this if the firewall decrypts the session"),
        "{t}"
    );

    // What the port of its own lets through is not superfluous, nor the other
    // way around.
    let https = rule("https", "trust", "untrust").app("web-browsing").svc("service-https");
    let rules = [web.clone(), https.clone()];
    assert!(read(&b, with(&rules, decrypt("decrypt", "any"))).await.superfluous().await.is_empty());
    let all = rule("all", "trust", "untrust").app("web-browsing").svc("any");
    let covered = read(&b, with(&[all, web.clone()], decrypt("decrypt", "any"))).await;
    assert_eq!(covered.superfluous().await, ["web"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn hosts_of_one_zone_reach_each_other() {
    let b = Bench::new(false).await;
    let web = rule("web", "trust", "untrust").app(WEB);
    let plain = read(&b, firewall(std::slice::from_ref(&web))).await;
    for (statement, state) in [
        ("block zone trust -> zone trust", "broken"),
        ("block zone trust -> zone trust,dmz", "broken"),
        ("block zone trust -> 10.1.1.200:445", "broken"),
        ("block 10.1.1.0/25 -> 10.1.1.128/25", "broken"),
        ("block zone trust -> 10.0.0.0/8 +same-zone", "broken"),
        ("block zone trust -> 10.1.2.0/24", "holds"),
        ("allow zone trust -> zone trust", "holds"),
    ] {
        plain.is(statement, state).await;
    }
    // Here it is only a part of what the statement is about.
    let (state, note) = plain.judged("block zone trust -> 10.0.0.0/8").await;
    assert_eq!(state, "holds");
    assert!(note.ends_with("Hosts within trust reach each other; +same-zone would count that."), "{note}");

    let apart = [rule("apart", "trust", "trust").deny(), web];
    let apart = read(&b, firewall(&apart)).await;
    apart.is("block zone trust -> zone trust", "holds").await;
    let (state, note) = apart.judged("block zone trust -> 10.0.0.0/8").await;
    assert!(state == "holds" && !note.contains("each other"), "{note}");
}

#[tokio::test(flavor = "multi_thread")]
async fn what_passes_by_a_firewall_is_not_for_it_to_decide() {
    let b = Bench::new(false).await;
    let all = ["ethernet1/1", "ethernet1/2", "ethernet1/3", "ethernet1/4", "tunnel.1", "tunnel.2"].join(",");
    let out = route("default", "0.0.0.0/0", "203.0.113.1", "ethernet1/1");
    let with = |rules: &[Rule], routes: String| {
        let mut f = firewall(rules);
        f.interfaces += &eth("ethernet1/4", "10.1.4.1/24");
        f.zones = zone("untrust", "ethernet1/1")
            + &zone("trust", "ethernet1/2,ethernet1/4")
            + &zone("dmz", "ethernet1/3");
        if routes.contains("tunnel.") {
            f.more_interfaces = within("tunnel/units", entry("tunnel.1", "") + &entry("tunnel.2", ""));
            f.zones += &zone("sites", "tunnel.1,tunnel.2");
        }
        f.routers = router("default", &all, &(out.clone() + &routes));
        f
    };
    let into = |name: &str, to: &str, tunnel: &str| {
        entry(name, format!("<interface>{tunnel}</interface><destination>{to}</destination>"))
    };
    const APART: &str = "block 10.20.0.0/16 -> 10.30.0.0/16";

    // Another router knows both networks and passes this on by itself.
    let core = route("a", "10.20.0.0/16", "10.1.1.2", "ethernet1/2")
        + &route("b", "10.30.0.0/16", "10.1.1.2", "ethernet1/2");
    let one = read(&b, with(&[], core.clone())).await;
    let (state, note) = one.judged(APART).await;
    assert_eq!(state, "elsewhere", "{note}");
    assert_eq!(note, "Both sides are behind trust here, so this traffic does not come through.");
    one.is(&format!("{APART} +same-zone"), "broken").await;
    one.is("block zone trust 10.20.0.0/16 -> zone trust 10.30.0.0/16", "broken").await;
    // Hosts next to the firewall may well use it as their gateway.
    one.is("block 10.20.0.0/16 -> 10.1.1.0/24", "broken").await;
    one.is("block 10.20.0.0/16 -> 10.1.4.0/24", "broken").await;
    // Only a part of it passes by.
    let (state, note) = one.judged("block 10.20.0.0/16 -> 10.30.0.0/16,10.1.2.0/24").await;
    assert!(state == "holds" && note.is_empty(), "{state} {note}");

    // Rules for it change nothing, in either direction.
    let (state, note) =
        read(&b, with(&[rule("hub", "trust", "trust")], core.clone())).await.judged(APART).await;
    assert!(state == "elsewhere" && note.ends_with("‘hub’ would allow it."), "{state} {note}");
    let (state, note) = read(&b, with(&[rule("none", "any", "any").deny()], core))
        .await
        .judged("allow 10.20.0.0/16 -> 10.30.0.0/16:443 ssl")
        .await;
    assert!(state == "elsewhere" && note.ends_with("‘none’ would block it."), "{state} {note}");

    // Two routers next to each other, or two tunnels, may only meet here.
    let two = route("a", "10.20.0.0/16", "10.1.1.2", "ethernet1/2")
        + &route("b", "10.30.0.0/16", "10.1.1.3", "ethernet1/2");
    read(&b, with(&[], two)).await.is(APART, "broken").await;
    let sites = into("a", "10.20.0.0/16", "tunnel.1") + &into("b", "10.30.0.0/16", "tunnel.2");
    read(&b, with(&[], sites)).await.is(APART, "broken").await;
    let site = into("a", "10.20.0.0/16", "tunnel.1") + &into("b", "10.30.0.0/16", "tunnel.1");
    read(&b, with(&[], site)).await.is(APART, "elsewhere").await;

    // Learned routes lead to an interface with a neighbour. With two of them
    // nobody knows which one it is.
    let learned = |peers: &[&str]| {
        let peer = |ip: &&str| {
            let inside = within("peer-address", format!("<ip>{ip}</ip>")) + "<enable>yes</enable>";
            entry(ip, inside)
        };
        let peers =
            within("peer-group", entry("core", within("peer", peers.iter().map(peer).collect::<String>())));
        let bgp =
            within("protocol/bgp", format!("<enable>yes</enable><router-id>10.1.1.1</router-id>{peers}"));
        let mut f = with(&[], String::new());
        let end = f.routers.rfind("</entry>").unwrap();
        f.routers.insert_str(end, &bgp);
        f
    };
    read(&b, learned(&["10.1.1.2"])).await.is(APART, "elsewhere").await;
    read(&b, learned(&["10.1.1.2", "10.1.4.2"])).await.is(APART, "broken").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn hosts_of_another_place_break_nothing_here() {
    let b = Bench::new(false).await;
    let web = rule("web", "trust", "untrust");
    let with = |more: &str| {
        let all = ["ethernet1/1", "ethernet1/2", "ethernet1/3"].join(",");
        let mut f = firewall(std::slice::from_ref(&web));
        let out = route("default", "0.0.0.0/0", "203.0.113.1", "ethernet1/1");
        f.routers = router("default", &all, &(out + more));
        f
    };
    // Nobody on the internet has such an address, and no other route leads to it.
    let plain = read(&b, with("")).await;
    let (state, note) = plain.judged("block 10.1.1.0/24 -> 10.99.0.0/16").await;
    assert_eq!(state, "elsewhere", "{note}");
    assert_eq!(note, "10.99.0.0/16 is behind none of the zones here. ‘web’ would allow it.");
    let (state, note) = plain.judged("block 10.98.0.0/16,10.97.0.0/16 -> 10.99.0.0/16 +same-zone").await;
    assert_eq!(state, "elsewhere", "{note}");
    let all = "10.98.0.0/16, 10.97.0.0/16 and 10.99.0.0/16 are behind none of the zones here.";
    assert!(note.starts_with(all), "{note}");
    // To say more is not to say something else.
    let (state, note) = plain.judged("block 10.1.1.0/24 -> 10.0.0.0/8").await;
    assert_eq!(state, "holds", "{note}");
    assert!(note.starts_with("‘web’ would allow it to untrust, but none of these"), "{note}");
    plain.is("allow 10.1.1.0/24 -> 10.99.0.0/16:443 ssl", "elsewhere").await;
    // Where a zone is named, it counts as it is written.
    plain.is("block 10.1.1.0/24 -> zone untrust 10.99.0.0/16", "broken").await;
    plain.is("block 10.1.1.0/24 -> 198.51.100.7", "broken").await;
    // What no rule allows cannot happen, wherever they are.
    let shut = read(&b, firewall(&[rule("none", "any", "any").deny()])).await;
    shut.is("block 10.99.0.0/16 -> zone dmz", "holds").await;

    // A question about them is answered for every zone, and says so.
    let ask = |source: &str| {
        let question = json!({ "source": [source], "resident": true });
        json!({ "on": plain.on, "question": question })
    };
    assert_eq!(b.ok("policy.ask", ask("10.99.0.0/16")).await["nowhere"], json!(["10.99.0.0/16"]));
    assert_eq!(b.ok("policy.ask", ask("10.1.1.0/24")).await["nowhere"], json!([]));

    let there = route("sites", "10.99.0.0/16", "203.0.113.9", "ethernet1/1");
    read(&b, with(&there)).await.is("block 10.1.1.0/24 -> 10.99.0.0/16", "broken").await;
}

#[tokio::test(flavor = "multi_thread")]
async fn nearly_everybody_is_everybody() {
    let b = Bench::new(false).await;
    let named = address("everything", "0.0.0.0/0")
        + &address("bad-net", "198.51.100.0/24")
        + &address("half", "0.0.0.0/1");
    let lists = within("address", named) + &within("external-list", external_list("bad-list"));
    let negated = "<negate-source>yes</negate-source>";
    let server = "10.1.2.10";
    // Whom a rule lets in, what that is called, and whether an audit takes it as open.
    let everyone = [
        (rule("in", "untrust", "dmz"), "any", "Anyone outside"),
        // All of IPv4 is all there is for most networks.
        (rule("in", "untrust", "dmz").src("0.0.0.0/0"), "any IPv4", "Anyone outside"),
        (rule("in", "untrust", "dmz").src("everything"), "any IPv4", "Anyone outside"),
        (rule("in", "untrust", "dmz").src("bad-net").with(negated), "any", "Almost anyone outside"),
        (rule("in", "untrust", "dmz").src("bad-list").with(negated), "any", "Almost anyone outside"),
    ];
    let look = async |rules: &[Rule]| {
        let f = read(&b, firewall(rules).objects(&lists)).await;
        let found = b.ok("policy.exposure", f.on.clone()).await["exposed"].clone();
        let last = found.as_array().unwrap().last().unwrap().clone();
        let audit = b.ok("audit.run", f.on.clone()).await["report"]["checks"].clone();
        let check = |id: &str| {
            let check = audit.as_array().unwrap().iter().find(|c| c["check"]["id"] == id).unwrap();
            let findings = check["findings"].as_array().unwrap().iter();
            findings
                .map(|f| format!("{} {}", f["severity"], f["detail"]).replace('"', ""))
                .collect::<Vec<_>>()
        };
        let source = last["regions"][0]["source"][0].as_str().unwrap().to_owned();
        (last["anyone"] == true, source, check("policy.inbound-admin"), check("policy.open"))
    };
    for (let_in, source, who) in everyone {
        let ssh = [let_in.clone().dst(server).app("ssh")];
        let (anyone, found, admin, _) = look(&ssh).await;
        assert!(anyone, "{let_in}");
        assert!(found.starts_with(source), "{found} instead of {source}");
        assert_eq!(admin, [format!("critical {who} can reach SSH.")]);

        // That a rule above it decides about a single host changes nothing.
        let one = rule("one", "untrust", "dmz").src("203.0.113.77").dst(server);
        assert!(look(&[one.deny(), ssh[0].clone()]).await.0, "{let_in}");

        // Without any limit it is the worst rule there can be.
        let (.., open) = look(&[let_in.clone().dst("0.0.0.0/0")]).await;
        let how = if who.starts_with("Almost") { "almost any" } else { "any" };
        assert_eq!(open.len(), 1, "{let_in}");
        assert!(open[0].starts_with("critical Allows any application on any port"), "{open:?}");
        assert!(open[0].ends_with(&format!("between {how} addresses.")), "{open:?}");
    }
    for listed in ["bad-net", "bad-list", "203.0.113.0/24"] {
        let (anyone, _, admin, _) =
            look(&[rule("in", "untrust", "dmz").src(listed).dst(server).app("ssh")]).await;
        assert!(!anyone, "{listed}");
        assert_eq!(admin, ["medium Listed outside addresses can reach SSH."]);
        let (.., open) = look(&[rule("in", "untrust", "dmz").src(listed)]).await;
        assert!(open.is_empty(), "{open:?}");
    }
    // Half of the world is far more than a list of partners.
    assert!(look(&[rule("in", "untrust", "dmz").src("half").dst(server).app("ssh")]).await.0);

    // A list of permitted addresses that has everybody in it limits nothing.
    for (permitted, open) in [("0.0.0.0/0", true), ("10.0.0.0/8", false), ("", true)] {
        let list =
            if permitted.is_empty() { String::new() } else { within("permitted-ip", entry(permitted, "")) };
        let profile = entry("admin", "<https>yes</https><ssh>yes</ssh>".to_owned() + &list);
        let mut f = firewall(&[rule("in", "untrust", "untrust").app("ssl")]);
        f.interfaces = f.interfaces.replacen(
            "<layer3>",
            "<layer3><interface-management-profile>admin</interface-management-profile>",
            1,
        );
        f.network += &within("profiles/interface-management-profile", profile);
        let f = read(&b, f).await;
        let audit = b.ok("audit.run", f.on.clone()).await["report"]["checks"].clone();
        let found = audit.to_string().contains("HTTPS, SSH on ethernet1/1 in untrust accepts any address.");
        assert_eq!(found, open, "{permitted}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_trace_is_only_certain_of_what_is_certain() {
    let b = Bench::new(false).await;
    let rules = [rule("publish", "untrust", "dmz").app("ssl"), rule("out", "trust", "untrust").app("ssl")];
    let any = |tags: &[&str]| tags.iter().map(|t| members(t, "any")).collect::<String>();
    let with = |change: &dyn Fn(&mut Firewall)| {
        let mut f = firewall(&rules);
        change(&mut f);
        f
    };

    // The real server is chosen when the session starts.
    let published = entry(
        "in",
        members("from", "untrust")
            + &members("to", "untrust")
            + &any(&["source"])
            + &members("destination", "203.0.113.10")
            + "<service>any</service>"
            + &within("destination-translation", "<translated-address>server</translated-address>"),
    );
    let by_name = with(&|f| {
        f.nat.clone_from(&published);
        f.objects = within("address", fqdn("server", "server.example.com"));
    });
    let t = read(&b, by_name).await.traced("198.51.100.9 -> 203.0.113.10:443 ssl").await;
    assert_eq!((&t["outcome"], &t["packet"]["to"]), (&json!("unclear"), &Value::Null), "{t}");
    let by_address = with(&|f| {
        f.nat.clone_from(&published);
        f.objects = within("address", address("server", "10.1.2.10"));
    });
    let way = read(&b, by_address).await.way("198.51.100.9 -> 203.0.113.10:443 ssl").await;
    assert_eq!(way, "untrust > dmz: allowed by publish");

    // What a rule says an application is, it is.
    let says = |port: u16| {
        let on = members("from", "trust") + &members("to", "untrust") + &any(&["source", "destination"]);
        let what = format!("<protocol>tcp</protocol><port>{port}</port><application>erp</application>");
        within("application-override/rules", entry("erp-by-port", on + &what))
    };
    let erp = with(&|f| f.rulebase = says(443));
    let t = read(&b, erp).await.traced("10.1.1.5 -> 198.51.100.7:443").await;
    assert_eq!((&t["packet"]["application"], &t["outcome"]), (&json!("erp"), &json!("blocked")), "{t}");
    let erp = with(&|f| f.rulebase = says(444));
    let way = read(&b, erp).await.way("10.1.1.5 -> 198.51.100.7:443").await;
    assert_eq!(way, "trust > untrust: allowed by out");

    // Forwarding rules can hand a session to another virtual system, and they
    // have schedules.
    let forward = |what: &str| {
        let on = within("from/zone", "<member>trust</member>")
            + &any(&["source", "destination", "source-user", "application", "service"]);
        within("pbf/rules", entry("detour", on + what))
    };
    let vsys = with(&|f| f.rulebase = forward("<action><forward-to-vsys>vsys2</forward-to-vsys></action>"));
    let t = read(&b, vsys).await.traced("10.1.1.5 -> 198.51.100.7:443 ssl").await;
    assert_eq!(t["outcome"], "unclear", "{t}");
    let over = "<member>2020/01/01@00:00-2020/01/02@00:00</member>";
    let past = with(&|f| {
        f.rulebase = forward("<schedule>old</schedule><action><discard/></action>");
        f.objects = within("schedule", entry("old", within("schedule-type/non-recurring", over)));
    });
    let way = read(&b, past).await.way("10.1.1.5 -> 198.51.100.7:443 ssl").await;
    assert_eq!(way, "trust > untrust: allowed by out");

    // A list that must not have the source.
    let unlisted = rule("unlisted", "trust", "dmz").src("bad").with("<negate-source>yes</negate-source>");
    let mut f = firewall(&[unlisted]);
    f.objects = within("external-list", external_list("bad"));
    let t = read(&b, f).await.traced("10.1.1.5 -> 10.1.2.5:443 ssl").await;
    assert!(t["caveats"].to_string().contains("if 10.1.1.5 is not in bad"), "{t}");
}

/// Commands, rules that could be extended and advice, each as text.
fn told(p: &Value) -> (String, Vec<String>, String) {
    let lines = |list: &Value, key: &str| {
        let all = list.as_array().unwrap().iter().map(|x| x[key].as_str().unwrap().to_owned());
        all.collect::<Vec<_>>().join("\n")
    };
    let extend = p["extend"].as_array().unwrap().iter();
    let extend = extend.map(|x| {
        let values: Vec<&str> = x["values"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
        format!(
            "{}: {} {}",
            x["rule"]["name"].as_str().unwrap(),
            x["field"].as_str().unwrap(),
            values.join(", ")
        )
    });
    (lines(&p["operations"], "command"), extend.collect(), lines(&p["advice"], "text"))
}

#[tokio::test(flavor = "multi_thread")]
async fn a_request_becomes_what_a_firewall_accepts() {
    let b = Bench::new(false).await;
    let admins = rule("Admins", "trust", "dmz").src("10.1.1.0/25").app("ssh");
    let alt = |port: &str| within("service", service("alt", "tcp", port));
    let mut f = firewall(std::slice::from_ref(&admins));
    // The name says one thing, the port another.
    f.objects = within("service", service("tcp-2222", "tcp", "22") + &service("remote", "tcp", "22"));
    let here = read(&b, &f).await;
    let to = |source: &str, app: &str, services: &[&str]| {
        json!({
            "from": ["trust"], "to": ["dmz"], "source": [source], "destination": ["10.1.2.5"],
            "applications": [app], "services": services
        })
    };

    // Asked for on its usual port, an application needs no service of its own.
    let (commands, extend, advice) = told(&here.wished(to("10.1.1.200", "ssh", &["tcp/22"])).await);
    assert!(
        commands.contains(" service application-default") && !commands.contains("protocol"),
        "{commands}"
    );
    assert!(advice.contains("The rule says ‘application-default’. For ssh that is tcp/22."), "{advice}");
    assert_eq!(extend, ["Admins: source 10.1.1.200"]);
    // Whoever names a service gets it, and so does somebody with another port.
    let (commands, ..) = told(&here.wished(to("10.1.1.200", "ssh", &["remote"])).await);
    assert!(commands.contains(" service remote"), "{commands}");
    // A browser goes to another port once it is encrypted, so this is not the same.
    let (commands, ..) = told(&here.wished(to("10.1.1.5", "web-browsing", &["tcp/80"])).await);
    assert!(commands.contains("service tcp-80 protocol tcp port 80"), "{commands}");

    // `application-default` stands alone, so this rule cannot take a port as well,
    // and a name that already means another port is left alone.
    let p = here.wished(to("10.1.1.5", "ssh", &["tcp/2222"])).await;
    let (commands, extend, _) = told(&p);
    assert!(commands.contains("service tcp-2222-2 protocol tcp port 2222"), "{commands}");
    assert_eq!(extend, [""; 0], "{p}");
    // Neither can `any` be put beside a name.
    let mut anywhere = to("10.1.1.5", "ssh", &[]);
    anywhere["from"] = json!([]);
    assert_eq!(told(&here.wished(anywhere).await).1, [""; 0]);

    // Or the other way round.
    let mut beside = to("any", "ssh", &["any", "tcp/90"]);
    beside["source"] = json!(["any", "10.1.1.5"]);
    let (commands, ..) = told(&here.wished(beside).await);
    let alone = |field: &str| commands.lines().any(|l| l.ends_with(&format!(" {field} any")));
    assert!(alone("source") && alone("service"), "{commands}");

    // Several ports become one service, written as a firewall reads them.
    let (commands, ..) = told(&here.wished(to("10.1.1.5", "ssh", &["TCP/8000-8010, 90"])).await);
    assert!(commands.contains("service tcp-90-8000-8010 protocol tcp port 90,8000-8010"), "{commands}");
    for (services, says) in [
        (["icmp/8"].as_slice(), "Name the application instead"),
        (&["application-default", "tcp/90"], "stands alone in a rule"),
    ] {
        let mut wish = json!({ "on": here.on, "action": "allow", "name": "Wish", "tags": [] });
        wish["question"] = to("10.1.1.5", "ping", services);
        wish["question"]["users"] = json!([]);
        assert!(b.no("change.propose", wish).await.message.contains(says));
    }

    // A tag is made before the rule that has it, a profile that is not there is no good.
    let more = json!({ "on": here.on, "question": to("10.1.1.5", "ping", &[]), "action": "allow", "tags": ["CHG 7"] });
    let named = |name: &str| {
        let mut wish = more.clone();
        wish["question"]["users"] = json!([]);
        wish["name"] = json!(name);
        wish
    };
    let mut wish = named("Ping 10.1.2.5");
    (wish["profileGroup"], wish["logForwarding"]) = (json!("Strict"), json!("To-Panorama"));
    let p = b.ok("change.propose", wish).await;
    let (commands, _, advice) = told(&p);
    assert!(
        commands.starts_with("set tag \"CHG 7\"\nset rulebase security rules \"Ping 10.1.2.5\" from trust")
    );
    assert_eq!(p["undo"].as_array().unwrap().last().unwrap()["command"], "delete tag \"CHG 7\"", "{p}");
    for says in [
        "The tag ‘CHG 7’ does not exist yet, so it is made first.",
        "There is no security profile group ‘Strict’ here, so the rule would be refused.",
        "There is no log forwarding profile ‘To-Panorama’ here, so the rule would be refused.",
    ] {
        assert!(advice.contains(says), "{says}: {advice}");
    }
    assert!(b.no("change.propose", named("CHG 7: ping")).await.message.contains("cannot contain ‘:’"));
    assert!(
        b.no("change.propose", named("Admins")).await.message.contains("already a rule called ‘Admins’ in")
    );

    // An object that is hidden by a nearer one of the same name is not the one that is meant.
    let panorama = Panorama {
        shared: alt("8080"),
        groups: group("branches", &rules(&[admins]), &alt("8081")),
        ..Panorama::default()
    };
    let there = read(&b, panorama).await;
    let there = there.at("branches");
    let (commands, ..) = told(&there.wished(to("10.1.1.5", "ssh", &["tcp/8080"])).await);
    assert!(commands.contains("service tcp-8080 protocol tcp port 8080"), "{commands}");
    let (commands, ..) = told(&there.wished(to("10.1.1.5", "ssh", &["tcp/8081"])).await);
    assert!(commands.contains(" service alt") && !commands.contains("protocol"), "{commands}");
    // A rule for everybody cannot have the name of one below either.
    let mut wish = named("Admins");
    wish["on"] = there.at("shared").on;
    let says = "already a rule called ‘Admins’ in branches";
    assert!(b.no("change.propose", wish).await.message.contains(says));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_rule_is_only_extended_where_that_helps() {
    let b = Bench::new(false).await;
    let admins = rule("Admins", "trust", "dmz").src("10.1.1.5").app("ssh");
    let vault = rule("Vault", "trust", "dmz").dst("10.1.2.9").app("ssh").deny();
    let here = read(&b, firewall(&[vault.clone(), admins])).await;
    let ssh = |source: &str, destination: &str| {
        json!({
            "from": ["trust"], "to": ["dmz"], "source": [source], "destination": [destination],
            "applications": ["ssh"]
        })
    };
    // With the way back.
    let p = here.wished(ssh("10.1.1.6", "10.1.2.5")).await;
    assert_eq!(told(&p).1, ["Admins: source 10.1.1.6"], "{p}");
    let back = &p["extend"][0]["undo"];
    assert_eq!((len(back), back[0]["action"].as_str()), (1, Some("delete")), "{p}");
    assert!(back[0]["command"].as_str().unwrap().ends_with("rules Admins source 10.1.1.6"), "{back}");
    assert!(back[0]["xpath"].as_str().unwrap().ends_with("/source/member[text()='10.1.1.6']"), "{back}");
    // The rule before it would still block this, so it is no help to extend it.
    let p = here.wished(ssh("10.1.1.6", "10.1.2.9")).await;
    assert_eq!((told(&p).1.len(), p["before"]["name"].as_str()), (0, Some("Vault")), "{p}");
    // Everybody but one is not that one.
    let mut others = ssh("10.1.1.6", "10.1.2.5");
    others["source"] = json!([]);
    others["sourceExcept"] = json!(["10.1.1.6"]);
    assert_eq!(told(&here.wished(others).await).1, [""; 0]);

    // Guardrails are held against both ways to do it.
    let guards = "Apart: block 10.1.1.6 -> 10.1.2.0/24 ssh\nStrangers: block 10.99.0.0/16 -> 10.1.2.0/24\nServers: block 10.1.2.0/24 -> 198.51.100.7\nUs: block 10.1.0.0/16 -> 198.51.100.7";
    for g in b.ok("guards.read", json!(guards)).await.as_array().unwrap() {
        b.ok("guards.save", g.clone()).await;
    }
    let p = here.wished(ssh("10.1.1.6", "10.1.2.5")).await;
    let broken = json!({ "serious": true, "text": "It would break the guardrail ‘Apart’." });
    assert_eq!((&p["advice"][0], &p["extend"][0]["advice"]), (&broken, &json!([broken])), "{p}");
    // A rule that does not exist yet has no name anybody knows.
    let p = here.wished(ssh("10.99.1.1", "10.1.2.5")).await;
    let says = |who: &str| {
        format!(
            "The guardrail ‘Strangers’ holds only by the routes there are. 10.99.0.0/16 is behind none of the zones here. {who} would allow it."
        )
    };
    assert_eq!(p["advice"][0]["text"], says("The new rule"), "{p}");
    assert_eq!(p["extend"][0]["advice"][0]["text"], says("‘Admins’"), "{p}");
    let mut servers = ssh("10.1.2.5", "198.51.100.7");
    servers["to"] = json!(["untrust"]);
    let alone = read(&b, firewall(&[vault])).await;
    let (.., advice) = told(&alone.wished(servers).await);
    for (guard, says) in [("Servers", "from trust"), ("Us", "between other zones")] {
        let says = format!(
            "‘{guard}’ holds only by the routes there are. The new rule would allow it {says}, but none of these addresses is there."
        );
        assert!(advice.contains(&says), "{says}: {advice}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_guardrail_that_is_broken_still_says_what_would_be_added() {
    let b = Bench::new(false).await;
    let ssh = |name: &str| rule(name, "trust", "dmz").app("ssh");
    let mut f =
        firewall(&[ssh("Old").src("10.1.1.5").dst("10.1.2.5"), ssh("Portal").src("10.1.1.7").dst("portal")]);
    f.objects = within("address", fqdn("portal", "portal.example.com"));
    let here = read(&b, f).await;
    let apart = "block 10.1.1.0/24 -> 10.1.2.0/24 ssh";
    here.is(apart, "broken").await;
    for g in b.ok("guards.read", json!(format!("Apart: {apart}"))).await.as_array().unwrap() {
        b.ok("guards.save", g.clone()).await;
    }
    let wish = |source: &[&str], destination: &str| {
        json!({
            "from": ["trust"], "to": ["dmz"], "source": source, "destination": [destination],
            "applications": ["ssh"]
        })
    };
    let about = |p: &Value| -> Vec<Value> {
        let all = p["advice"].as_array().unwrap().iter();
        all.filter(|a| a["text"].as_str().unwrap().contains("guardrail")).cloned().collect()
    };
    let broken = json!({
        "serious": true, "text": "It goes against the guardrail ‘Apart’, which does not hold today either."
    });

    // Both for a new rule and for one that is there already.
    let p = here.wished(wish(&["10.1.1.6"], "10.1.2.5")).await;
    assert_eq!(about(&p), std::slice::from_ref(&broken), "{p}");
    assert_eq!(
        (told(&p).1, about(&p["extend"][0])),
        (vec!["Old: source 10.1.1.6".into()], vec![broken.clone()])
    );
    // Also if a part of it is allowed today, but not if all of it is.
    let p = here.wished(wish(&["10.1.1.5", "10.1.1.6"], "10.1.2.5")).await;
    assert_eq!((p["state"].as_str(), about(&p)), (Some("partly"), vec![broken]), "{p}");
    let p = here.wished(wish(&["10.1.1.5"], "10.1.2.5")).await;
    assert_eq!((p["state"].as_str(), about(&p)), (Some("already"), vec![]), "{p}");
    // What is far from it is of no concern.
    let p = here.wished(wish(&["10.1.1.6"], "10.1.3.5")).await;
    assert_eq!(about(&p), [json!(null); 0], "{p}");

    // Only the firewall knows where a name leads.
    let p = here.wished(wish(&["10.1.1.6"], "portal")).await;
    let may = |who: &str| {
        json!([{
            "serious": false,
            "text": format!(
                "It may go against the guardrail ‘Apart’. {who} would allow it for whatever is in portal.example.com (FQDN). Only the firewall knows whether any of this is."
            )
        }])
    };
    assert_eq!(json!(about(&p)), may("The new rule"), "{p}");
    assert_eq!(
        (told(&p).1, json!(about(&p["extend"][0]))),
        (vec!["Portal: source 10.1.1.6".into()], may("‘Portal’"))
    );
}

/// Lets every second logged session seem to be of another virtual system.
fn shared_out(text: &str) -> String {
    let mut parts = text.split("<vsys>vsys1</vsys>");
    let mut out = parts.next().unwrap_or_default().to_owned();
    for (i, part) in parts.enumerate() {
        out.push_str(if i % 2 == 0 { "<vsys>vsys1</vsys>" } else { "<vsys>vsys2</vsys>" });
        out.push_str(part);
    }
    out
}

#[tokio::test(flavor = "multi_thread")]
async fn logged_sessions_are_judged_in_their_virtual_system() {
    let b = Bench::new(false).await;
    let lab = Lab::start(None).await.unwrap();
    let firewall = b.connect(&lab, "hq-fw-a").await;
    lab.meddle(|_, f| {
        f.get("type").is_some_and(|t| t == "log").then_some(Fate::Altered(|text| shared_out(&text)))
    });

    // One firewall gets the rules of two groups, one for each virtual system.
    let out = || rule("out", "inside", "outside");
    let site = |second: Rule| {
        let on = |vsys: &str| within("devices", entry("000000000101", within("vsys", entry(vsys, ""))));
        Panorama {
            groups: group("one", &rules(&[out()]), &on("vsys1"))
                + &group("two", &rules(&[second]), &on("vsys2")),
            managed: entry("000000000101", "<hostname>hq-fw-a</hostname>"),
            ..Panorama::default()
        }
    };
    let (before, after) = (read(&b, site(out().deny())).await, read(&b, site(out())).await);
    let replay = async |place: Option<&str>| {
        let on = |r: &Read<'_>| place.map_or_else(|| r.on.clone(), |p| r.at(p).on);
        let trial = json!({ "type": "between", "before": on(&before), "after": on(&after) });
        let filter = "( zone.src eq inside ) and ( zone.dst eq outside )";
        let q = json!({ "trial": trial, "device": firewall, "filter": filter, "sessions": 1000 });
        b.ok("change.replay", q).await
    };
    let number = |v: &Value| v.as_f64().unwrap();
    for place in [None, Some("shared")] {
        let r = replay(place).await;
        assert_eq!((number(&r["sessions"]), number(&r["same"])), (1000.0, 500.0), "{r}");
        let d = &r["different"][0];
        assert_eq!((len(&r["different"]), number(&d["sessions"])), (1, 500.0), "{r}");
        assert_eq!((&d["beforeAction"], &d["afterAction"]), (&json!("deny"), &json!("allow")));
    }
    let r = replay(Some("one")).await;
    assert_eq!((number(&r["sessions"]), number(&r["same"]), len(&r["different"])), (500.0, 500.0, 0), "{r}");
    let r = replay(Some("two")).await;
    assert_eq!((number(&r["sessions"]), number(&r["same"]), len(&r["different"])), (500.0, 0.0, 1), "{r}");
    // Zones that a firewall does not have are not judged.
    let alone = read(&b, support::config::firewall(&[rule("out", "trust", "untrust")])).await;
    let trial = json!({ "type": "between", "before": alone.on, "after": alone.on });
    let q = json!({ "trial": trial, "device": firewall, "filter": "", "sessions": 500 });
    let r = b.ok("change.replay", q).await;
    assert!(number(&r["sessions"]) > 0.0 && r["strange"] == r["sessions"] && r["same"] == 0.0, "{r}");

    // A configuration without this firewall cannot say how it decides.
    let other = Panorama { groups: group("one", &rules(&[out()]), ""), ..Panorama::default() };
    let other = read(&b, other).await;
    let trial = json!({ "type": "between", "before": other.on, "after": after.on });
    let q = json!({ "trial": trial, "device": firewall, "filter": "", "sessions": 500 });
    assert_eq!(b.no("change.replay", q).await.message, "hq-fw-a is not in this configuration");
}

/// A file is all that somebody has who gets it, so it says everything, or that
/// something is missing.
#[tokio::test(flavor = "multi_thread")]
async fn files_leave_nothing_out() {
    let b = Bench::new(false).await;
    let base64 = base64::engine::general_purpose::STANDARD;
    let file = async |what: Value, format: &str| {
        let f = b.ok("reports.write", json!({ "what": what, "format": format })).await;
        String::from_utf8(base64.decode(f["data"].as_str().unwrap()).unwrap()).unwrap()
    };
    let hosts: Vec<String> = (0..20).map(|i| format!("198.51.100.{}", 2 * i + 1)).collect();
    let names: Vec<String> = (1..21).map(|i| format!("partner-{i}")).collect();
    let addresses: String = names.iter().zip(&hosts).map(|(n, h)| address(n, h)).collect();
    let group = entry("partners", members("static", &names.join(",")));
    let sites = entry("news", members("list", "news.example/"));
    let objects = within("address", addresses)
        + &within("address-group", group)
        + &within("profiles/custom-url-category", sites);
    let web = rule("web", "untrust", "dmz").src(&hosts.join(",")).dst("10.1.2.20").app("ssl");
    let web = web.users("staff").sites("news").with(members("source-hip", "Managed"));
    let web = web.with("<schedule>Office-Hours</schedule><log-setting>To-Panorama</log-setting>");
    let web = web.with("<description>Agreed with purchasing</description>").with(members("tag", "buying"));
    let mut f = firewall(&[web, rule("rest", "trust", "dmz").deny()]).objects(objects);
    f.nat = entry(
        "hide",
        members("source", &hosts.join(","))
            + "<from><member>trust</member></from><to><member>untrust</member></to><destination><member>any</member></destination><service>any</service>",
    );
    let read = read(&b, f).await;
    let on = &read.on;

    // What limits a rule is part of it, and all of its addresses are.
    let limits = ["staff", "news", "schedule Office-Hours is active", "device matches Managed"];
    let all_of = |text: &str, wanted: &[&str]| wanted.iter().all(|w| text.contains(w));
    let rules = json!({ "type": "rules", "on": on, "everywhere": false, "filter": null });
    let table = file(rules.clone(), "csv").await;
    assert!(all_of(&table, &limits) && hosts.iter().all(|h| table.contains(h)), "{table}");
    assert!(all_of(&table, &["To-Panorama", "at the end", "buying", "Agreed with purchasing"]), "{table}");
    let text = file(rules, "markdown").await;
    assert!(all_of(&text, &limits) && text.contains("and 8 more") && !text.contains("buying"), "{text}");

    // The same for what a question finds, and for what is open to the outside.
    let question = json!({ "to": ["dmz"] });
    let ask = json!({ "type": "ask", "request": { "on": on, "question": question } });
    let table = file(ask.clone(), "csv").await;
    assert!(all_of(&table, &limits) && hosts.iter().all(|h| table.contains(h)), "{table}");
    let text = file(ask, "markdown").await;
    assert!(all_of(&text, &["Part of it is allowed", "Forged ones count too", "+12 more"]), "{text}");
    let host = json!({ "type": "reachable", "request": { "on": on, "host": hosts[0], "zone": "untrust" } });
    let text = file(host, "markdown").await;
    assert!(text.contains("What 198.51.100.1 may reach") && text.contains("10.1.2.20"), "{text}");
    assert!(all_of(&text, &limits) && !text.contains("it is allowed"), "{text}");
    let open = json!({ "type": "exposure", "on": on, "everywhere": false });
    let table = file(open.clone(), "csv").await;
    assert!(all_of(&table, &limits) && hosts.iter().all(|h| table.contains(h)), "{table}");
    let text = file(open, "markdown").await;
    assert!(all_of(&text, &limits) && text.contains("+12 more"), "{text}");

    // A statement that is not true comes with everything that goes against it.
    let guards = b.ok("guards.read", json!("Closed: block zone untrust -> zone dmz")).await;
    let request = json!({ "on": on, "everywhere": false, "guards": guards });
    let guards = json!({ "type": "guards", "request": request });
    let table = file(guards.clone(), "csv").await;
    assert!(all_of(&table, &limits) && hosts.iter().all(|h| table.contains(h)), "{table}");
    let text = file(guards, "markdown").await;
    assert!(all_of(&text, &limits) && text.contains("+12 more"), "{text}");

    // A comparison names all traffic that is different.
    let empty = self::read(&b, firewall(&[rule("rest", "trust", "dmz").deny()])).await;
    let request = json!({ "before": empty.on, "after": on, "everywhere": false });
    let table = file(json!({ "type": "comparison", "request": request }), "csv").await;
    assert!(!table.contains(" more") && all_of(&table, &limits), "{table}");

    // A group is found by any of its members, and shown with all of them on request.
    let list = |text: &str, whole: bool| json!({ "on": on, "kinds": ["address-group"], "text": text, "unused": false, "everywhere": false, "whole": whole, "offset": 0, "limit": 10 });
    let short = b.ok("objects.list", list("partner-20", false)).await["rows"].clone();
    assert_eq!(short[0]["value"], "partner-1, partner-2, partner-3, partner-4 +16 more");
    let long = b.ok("objects.list", list("partner-20", true)).await["rows"].clone();
    assert_eq!(long[0]["value"], names.join(", "));
    assert_eq!(b.ok("objects.list", list("partner-21", false)).await["matched"], 0);
    let nat = |whole: bool| json!({ "on": on, "kind": "nat", "whole": whole, "offset": 0, "limit": 10 });
    assert_eq!(len(&b.ok("policy.other", nat(false)).await["rows"][0]["source"]["first"]), 12);
    assert_eq!(len(&b.ok("policy.other", nat(true)).await["rows"][0]["source"]["first"]), 20);

    // Nothing is said about limits that no rule has.
    let plain = self::read(&b, firewall(&[rule("rest", "trust", "dmz")])).await;
    let rules = json!({ "type": "rules", "on": plain.on, "everywhere": false, "filter": null });
    let text = file(rules, "markdown").await;
    assert!(!text.contains("URL categories") && !text.contains("Only if"), "{text}");
}

/// A rule can decide more parts of some traffic than anybody wants to read. The
/// verdict depends on every one of them.
#[tokio::test(flavor = "multi_thread")]
async fn a_verdict_counts_what_is_not_listed() {
    let b = Bench::new(false).await;
    let one = |i: usize| {
        let (from, to) = (format!("10.5.{i}.0/24"), format!("198.51.100.{i}"));
        rule(&format!("single-{i}"), "trust", "untrust").src(&from).dst(&to)
    };
    let mut rules: Vec<Rule> = (0..20).map(one).collect();
    rules.push(rule("general", "trust", "untrust").src("10.5.0.0/16").dst("198.51.100.0/24,partners"));
    let mut f = firewall(&rules).objects(within("external-list", external_list("partners")));
    f.interfaces = f.interfaces.replace("10.1.1.1/24", "10.5.0.1/16");
    let f = read(&b, f).await;
    f.is("allow zone trust 10.5.0.0/16 -> zone untrust 198.51.100.0/24", "holds").await;
    let both = "allow zone trust 10.5.0.0/16 -> zone untrust 198.51.100.0/24,203.0.113.0/24";
    let (state, note) = f.judged(both).await;
    assert_eq!(state, "unclear", "{note}");
    assert!(note.starts_with("It is allowed for whatever is in partners"), "{note}");

    // What is told is as much as somebody reads, unless all of it is wanted.
    let guards = b.ok("guards.read", json!("block zone trust -> zone untrust")).await;
    for (whole, most) in [(false, 12), (true, usize::MAX)] {
        let ask = json!({ "on": f.on, "everywhere": false, "guards": guards, "whole": whole });
        let found = b.ok("guards.check", ask).await[0].clone();
        let general = found["against"].as_array().unwrap().last().unwrap().clone();
        assert_eq!(general["rule"]["name"], "general");
        let (listed, more) = (len(&general["regions"]), general["more"].as_u64().unwrap());
        assert!(found["state"] == "broken" && listed <= most && listed as u64 + more > 20, "{general}");
        assert_eq!(more == 0, whole, "{listed} and {more} more");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn received_messages_are_in_a_file_with_what_is_missing() {
    use tokio::io::AsyncWriteExt;
    let b = Bench::new(false).await;
    let base64 = base64::engine::general_purpose::STANDARD;
    let file = async |kind: &str, search: &str, format: &str| {
        let what = json!({ "type": "syslog", "search": search, "kind": kind });
        let f = b.ok("reports.write", json!({ "what": what, "format": format })).await;
        String::from_utf8(base64.decode(f["data"].as_str().unwrap()).unwrap()).unwrap()
    };
    let what = json!({ "type": "syslog", "search": "", "kind": "" });
    let nothing = b.no("reports.write", json!({ "what": what, "format": "csv" })).await;
    assert_eq!(nothing.message, "Nothing is received here at the moment");

    let s = b.ok("syslog.start", json!({ "address": "127.0.0.1:0", "keep": 2500 })).await;
    let mut to = tokio::net::TcpStream::connect(s["address"].as_str().unwrap()).await.unwrap();
    let sent: String = (1..=2600).map(|n| format!("<14>Dec 22 10:00:00 edge number {n}.\n")).collect();
    to.write_all(sent.as_bytes()).await.unwrap();
    let mut waited = 0;
    while b.ok("syslog.status", json!({})).await["received"] != 2600 {
        waited += 1;
        assert!(waited < 200, "not all have arrived");
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }
    let table = file("", "", "csv").await;
    assert!(table.starts_with("\u{feff}Time,Severity,From,"), "{}", &table[..200]);
    assert!(
        table.contains("number 2600.") && table.contains("number 101.") && !table.contains("number 100.")
    );
    assert!(table.contains("2,600 messages have arrived, and only the newest 2,500 are kept."));
    let text = file("", "", "markdown").await;
    assert!(text.contains("These are the newest 2,000 of 2,500 messages.") && !text.contains("number 600."));
    let one = file("", "2599", "csv").await;
    assert!(one.contains("number 2599.") && !one.contains("number 2598."), "{one}");
}
