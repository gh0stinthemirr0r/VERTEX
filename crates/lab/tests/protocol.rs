//! The real client against the simulated devices, over TLS.

#![allow(clippy::unwrap_used, clippy::panic)]

use secrecy::{ExposeSecret, SecretString};
use std::time::Duration;
use vertex_engine::{Context, Fib, Outcome, Packet, PolicyView, Target, trace};
use vertex_estate::{Catalog, Estate};
use vertex_lab::{ACCOUNTS, Fate, Lab, Trouble};
use vertex_panos::logs::{LogEntry, LogKind, LogQuery};
use vertex_panos::read::{BgpTable, PolicyTest};
use vertex_panos::{Access, Client, Endpoint, Error, Options, Step, Trust, inspect_certificate};

fn endpoint(lab: &Lab, name: &str) -> Endpoint {
    lab.endpoint(name).unwrap().address.to_string().parse().unwrap()
}

async fn connect(lab: &Lab, name: &str, access: Access) -> Client {
    connect_as(lab, name, access, 0).await
}

async fn connect_as(lab: &Lab, name: &str, access: Access, account: usize) -> Client {
    connect_with(lab, name, account, Options { access, ..Options::default() }).await
}

async fn connect_with(lab: &Lab, name: &str, account: usize, options: Options) -> Client {
    let at = endpoint(lab, name);
    let seen = inspect_certificate(&at, Duration::from_secs(5)).await.unwrap();
    let trust = Trust::Pinned(seen.fingerprint.parse().unwrap());
    let password = SecretString::from(ACCOUNTS[account].1);
    let key =
        Client::keygen(at.clone(), trust.clone(), ACCOUNTS[account].0, &password, Duration::from_secs(5));
    Client::open(at, trust, key.await.unwrap(), options).unwrap()
}

#[tokio::test]
async fn a_device_that_is_gone_is_given_up() {
    let lab = Lab::start(None).await.unwrap();
    let patience = Duration::from_millis(900);
    let c = connect_with(&lab, "br1-fw", 0, Options { access: Access::Full, patience, ..Options::default() });
    let c = c.await;
    let tag = "/config/shared/tag/entry[@name='cut-off']";
    c.change("set", tag, &[("element", "<color>color1</color>")]).await.unwrap();
    let job = c.commit("Cuts off the management").await.unwrap().unwrap();
    lab.meddle(|_, _| Some(Fate::Lost));
    let e = c.follow(job, |_| {}).await.unwrap_err();
    assert!(matches!(&e, Error::Lost { id, .. } if *id == job), "{e:?}");
    assert!(e.to_string().ends_with("How it ended is not known"), "{e}");
    // It has gone on in the meantime.
    lab.leave_alone();
    assert_eq!(c.follow(job, |_| {}).await.unwrap().result, "OK");
}

/// Panorama calls a push finished and fine even if a firewall never got it.
#[tokio::test]
async fn a_push_is_judged_by_every_firewall() {
    let lab = Lab::start(None).await.unwrap();
    let patience = Duration::from_millis(900);
    let p = connect_with(
        &lab,
        "panorama-01",
        0,
        Options { access: Access::Full, patience, ..Options::default() },
    );
    let p = p.await;
    let br2 = connect(&lab, "br2-fw", Access::ReadOnly).await;
    let through = p.via("000000000402");
    assert_eq!(through.system_info().await.unwrap().hostname, "br2-fw");

    lab.begin(Trouble::CutOff, 60.0);
    // Nobody reaches it, neither directly nor through Panorama.
    let e = br2.system_info().await.unwrap_err();
    assert!(
        matches!(&e, Error::Unreachable { .. }) && e.to_string().ends_with("it closed the connection"),
        "{e}"
    );
    // What Panorama says of it counts, not what the refusal sounds like.
    let e = through.system_info().await.unwrap_err();
    assert!(matches!(&e, Error::Away { name } if name == "br2-fw"), "{e:?}");
    assert_eq!(e.to_string(), "br2-fw is not connected to Panorama");
    let step = Step { action: "delete", xpath: "/config/devices", ..Step::default() };
    let e = through.change_all(&[step]).await.unwrap_err();
    assert!(e.step.is_none() && matches!(e.error, Error::Away { .. }), "{e:?}");
    // What it had sent before it was cut off is still there.
    let q = LogQuery { kind: LogKind::Traffic, filter: String::new(), limit: 5, skip: 0 };
    let logs = through.logs(&q).await.unwrap();
    assert!(!logs.is_empty() && logs.iter().all(|l| l.get("serial") == Some("000000000402")), "{logs:?}");
    // One that is there is not blamed for a request it does not know.
    let there = p.via("000000000401").op("<show><nothing/></show>").await;
    assert!(matches!(there, Err(Error::Device { .. })));
    let away = p.managed_devices().await.unwrap();
    let away: Vec<&str> = away.iter().filter(|d| !d.connected).map(|d| d.hostname.as_str()).collect();
    assert_eq!(away, ["br2-fw"]);

    let push = "<commit-all><shared-policy><device-group><entry name=\"Branches\"/></device-group></shared-policy></commit-all>";
    let form = [("type", "commit"), ("action", "all"), ("cmd", push)];
    let send = async || p.raw(&form).await.unwrap().result().parse_at::<u64>("job").unwrap();
    let job = p.follow(send().await, |_| {}).await.unwrap();
    assert_eq!((job.done, job.ok, job.failed(), job.result.as_str()), (true, false, true, "OK"), "{job:?}");
    assert_eq!(
        job.devices.iter().map(|d| (&*d.name, &*d.result)).collect::<Vec<_>>(),
        [("br1-fw", "OK"), ("br2-fw", "FAIL")]
    );
    assert_eq!(job.told(), "Configuration committed successfully br2-fw: Device is not connected");
    assert!(matches!(p.wait(job.id, |_| {}).await, Err(Error::Job { .. })));

    lab.end(Trouble::CutOff);
    assert!(br2.system_info().await.is_ok() && through.system_info().await.is_ok());
    let job = p.wait(send().await, |_| {}).await.unwrap();
    assert!(job.ok && job.devices.len() == 2, "{job:?}");

    // One that never says how it went does not hold up what the others said.
    lab.meddle(|_, _| {
        Some(Fate::Altered(|text| {
            text.replacen("<result>OK</result><status>commit succeeded</status>", "<result>PEND</result>", 1)
        }))
    });
    let job = p.follow(job.id, |_| {}).await.unwrap();
    assert_eq!((job.done, job.ok, job.failed()), (false, false, false), "{job:?}");
    assert!(job.told().ends_with("br1-fw: no result yet"), "{}", job.told());
}

/// That VERTEX cannot ask must not look as if there was nobody.
#[tokio::test]
async fn neighbours_of_the_newer_routing_engine_are_not_known() {
    let lab = Lab::start(None).await.unwrap();
    let c = connect(&lab, "br1-fw", Access::ReadOnly).await;
    let nothing = |text: String| match text.contains("<system>") {
        true => text,
        false => "<response status=\"success\"><result/></response>".to_owned(),
    };
    lab.meddle(move |_, _| Some(Fate::Altered(nothing)));
    assert!(c.bgp_peers().await.unwrap().is_empty() && c.ospf_neighbours().await.unwrap().is_empty());
    let newer = |text: String| match text.contains("<system>") {
        true => text.replace("<advanced-routing>off<", "<advanced-routing>on<"),
        false => "<response status=\"success\"><result/></response>".to_owned(),
    };
    lab.meddle(move |_, _| Some(Fate::Altered(newer)));
    let e = c.bgp_peers().await.unwrap_err();
    assert!(matches!(&e, Error::Unsupported(_)) && e.to_string().ends_with("but not its BGP peers"), "{e}");
    let e = c.ospf_neighbours().await.unwrap_err();
    assert!(e.to_string().ends_with("but not its OSPF neighbours"), "{e}");
}

#[tokio::test]
async fn an_answer_can_be_too_large() {
    let lab = Lab::start(None).await.unwrap();
    let options = Options { most: 4 << 20, ..Options::default() };
    let c = connect_with(&lab, "br1-fw", 0, options).await;
    c.system_info().await.unwrap();
    lab.meddle(|_, _| Some(Fate::Altered(|text| text + &" ".repeat(5 << 20))));
    let e = c.system_info().await.unwrap_err();
    assert_eq!(e.to_string(), "The device sent something unexpected: the answer is larger than 4 MB");
}

#[tokio::test]
async fn certificates_are_shown_then_pinned() {
    let lab = Lab::start(None).await.unwrap();
    let at = endpoint(&lab, "hq-fw-a");
    let seen = inspect_certificate(&at, Duration::from_secs(5)).await.unwrap();
    assert!(seen.self_signed && !seen.trusted && seen.subject.contains("hq-fw-a"), "{seen:?}");

    let password = SecretString::from("vertex-lab");
    let short = Duration::from_secs(5);
    let refused = Client::keygen(at.clone(), Trust::System, "admin", &password, short).await.unwrap_err();
    let Error::Untrusted { fingerprint, .. } = refused else { panic!("{refused:?}") };
    assert_eq!(fingerprint.unwrap().to_string(), seen.fingerprint);

    let other = inspect_certificate(&endpoint(&lab, "dc2-fw"), short).await.unwrap();
    let pin = Trust::Pinned(other.fingerprint.parse().unwrap());
    let changed = Client::keygen(at.clone(), pin, "admin", &password, short).await.unwrap_err();
    assert!(matches!(changed, Error::CertificateChanged { .. }), "{changed:?}");

    let pin = Trust::Pinned(seen.fingerprint.parse().unwrap());
    let wrong = Client::keygen(at, pin, "admin", &SecretString::from("guess"), short).await.unwrap_err();
    assert!(matches!(wrong, Error::Credentials { .. }), "{wrong:?}");
}

#[tokio::test]
async fn failures_say_what_happened() {
    // Nothing listens on the discard port of this machine.
    let at: Endpoint = "127.0.0.1:9".parse().unwrap();
    let e = inspect_certificate(&at, Duration::from_secs(4)).await.unwrap_err();
    assert!(e.is_transient(), "{e:?}");
    let lab = Lab::start(None).await.unwrap();
    let c = connect(&lab, "br1-fw", Access::ReadOnly).await;
    assert!(matches!(c.op("<clear><session><all/></session></clear>").await, Err(Error::ReadOnly)));
    assert!(matches!(c.change("delete", "/config/shared", &[]).await, Err(Error::ReadOnly)));
    let e = c.op("<show><nonsense/></show>").await.err().unwrap();
    assert!(matches!(&e, Error::Device { message, .. } if message.contains("unexpected")), "{e:?}");
    let audit = connect_as(&lab, "br1-fw", Access::Full, 1).await;
    let e = audit.change("delete", "/config/shared", &[]).await.err().unwrap();
    assert!(matches!(e, Error::Forbidden(_)), "{e:?}");
    // Keys must not leak through debug output.
    assert!(!format!("{:?}", SecretString::from("secret")).contains("secret"));
    assert!(!ACCOUNTS[0].1.is_empty() && SecretString::from("x").expose_secret() == "x");
}

#[tokio::test]
async fn every_reader_finds_something() {
    let lab = Lab::start(None).await.unwrap();
    let c = connect(&lab, "hq-fw-a", Access::ReadOnly).await;
    let info = c.system_info().await.unwrap();
    assert_eq!((info.hostname.as_str(), info.is_panorama), ("hq-fw-a", false));
    assert!(info.uptime_seconds > 86_400 && !info.simulated);
    lab.declare();
    assert!(c.system_info().await.unwrap().simulated);
    let ha = c.ha_state().await.unwrap();
    assert!(ha.enabled && ha.state == "active" && ha.peer_state.as_deref() == Some("passive"));
    assert_eq!((ha.sync.as_deref(), ha.links.len(), ha.monitored.len()), (Some("synchronized"), 3, 2));
    let s = c.session_stats().await.unwrap();
    assert!(s.active > 1000 && s.maximum > s.active && s.per_second > 0);
    let dp = c.data_plane(30).await.unwrap();
    assert_eq!((dp.cores.len(), dp.load().len(), dp.buffers.len()), (8, 30, 30));
    let mp = c.management_plane().await.unwrap();
    assert!(mp.memory > 20.0 && mp.memory < 90.0 && mp.cpu > 1.0 && mp.memory_total_mb > 1000, "{mp:?}");
    assert!(c.partitions().await.unwrap().iter().any(|p| p.mount == "/opt/panlogs"));
    assert!(c.sensors().await.unwrap().len() > 5);
    let licences = c.licenses().await.unwrap();
    assert!(licences.iter().all(|l| l.days_left.is_some()), "{licences:?}");
    assert!(!c.jobs().await.unwrap().is_empty());
    assert!(!c.drop_counters().await.unwrap().is_empty());
    let interfaces = c.interfaces().await.unwrap();
    let outside = interfaces.iter().find(|i| i.name == "ethernet1/1").unwrap();
    assert_eq!(
        (outside.zone.as_deref(), outside.up, outside.router.as_deref()),
        (Some("outside"), Some(true), Some("default"))
    );
    let before = c.interface_counters().await.unwrap();
    tokio::time::sleep(Duration::from_millis(300)).await;
    let after = c.interface_counters().await.unwrap();
    assert!(after[0].received > before[0].received);
    assert!(c.arp().await.unwrap().len() > 20);
    let routes = c.routes().await.unwrap();
    for source in ["connected", "static", "bgp", "ospf"] {
        assert!(routes.iter().any(|r| r.source == source), "{source}");
    }
    let peers = c.bgp_peers().await.unwrap();
    assert!(
        peers.len() == 4 && peers.iter().all(|p| p.state == "Established" && p.accepted > 0),
        "{peers:?}"
    );
    for table in [BgpTable::Local, BgpTable::Received, BgpTable::Advertised] {
        assert!(!c.bgp_routes(table).await.unwrap().is_empty());
    }
    assert_eq!(c.ospf_neighbours().await.unwrap()[0].state, "full");
    assert!(!c.ospf_database().await.unwrap().is_empty());
    let tunnels = c.tunnels().await.unwrap();
    assert!(tunnels.len() == 2 && tunnels.iter().all(|t| t.state == "active" && t.lifetime.is_some()));
    assert!(!c.remote_users().await.unwrap().is_empty());
    assert!(c.user_mappings().await.unwrap().len() > 50);
    assert_eq!(c.user_agents().await.unwrap().len(), 2);
    assert_eq!(c.external_list("Blocklist").await.unwrap().len(), 24);
    assert_eq!(c.dynamic_groups().await.unwrap()[0].0, "DYN-Quarantine");
    let hits = c.rule_hits("vsys1", "security").await.unwrap();
    let count = |rule: &str| hits.iter().find(|h| h.name == rule).unwrap().hits;
    assert!(count("Office-Suite") > 1000 && count("Lab-Test-Net") == 0);
    let all = c.sessions(&[]).await.unwrap();
    // How many there are depends on the time of day, as in a real office.
    assert!(all.len() > 60, "{}", all.len());
    let one = &all[0];
    let same = c.sessions(&[("source", &one.source), ("destination", &one.destination)]).await.unwrap();
    assert!(same.iter().any(|s| s.id == one.id));
}

#[tokio::test]
async fn logs_agree_with_the_policy() {
    let lab = Lab::start(None).await.unwrap();
    let c = connect(&lab, "dc1-fw-a", Access::ReadOnly).await;
    for kind in LogKind::ALL {
        let q = LogQuery { kind, filter: String::new(), limit: 40, skip: 0 };
        let found = c.logs(&q).await.unwrap();
        let remote_only = kind == LogKind::GlobalProtect || kind == LogKind::Decryption;
        assert!(remote_only || !found.is_empty(), "{kind:?}");
    }
    let q = |filter: &str, skip| LogQuery { kind: LogKind::Traffic, filter: filter.into(), limit: 60, skip };
    let denied = c.logs(&q("( action eq deny )", 0)).await.unwrap();
    assert!(denied.len() == 60 && denied.iter().all(|r| r.get("action") == Some("deny")));
    let page = c.logs(&q("( action eq deny )", 30)).await.unwrap();
    assert_eq!(page[0], denied[30]);
    assert!(matches!(c.logs(&q("( action is deny )", 0)).await, Err(Error::Device { .. })));

    // Each record names the rule our own analysis arrives at.
    let xml = vertex_panos::config::running(&c).await.unwrap();
    let estate = Estate::from_xml(xml.as_bytes()).unwrap();
    let view = PolicyView::new(&estate, &Target::Scope(vertex_estate::ScopeId(1))).unwrap();
    let mut checked = 0;
    for r in c.logs(&q("( subtype eq end )", 0)).await.unwrap() {
        let text = |f: &str| r.get(f).unwrap_or_default().to_owned();
        let packet = Packet {
            source: text("src").parse().unwrap(),
            destination: text("dst").parse().unwrap(),
            protocol: match r.get("proto") {
                Some("udp") => 17,
                Some("icmp") => 1,
                _ => 6,
            },
            port: text("dport").parse().unwrap(),
            application: Some(text("app")),
            user: None,
            category: None,
            from: None,
            to: None,
        };
        let t = trace(&view, &Context::default(), None, &packet);
        let rule = t.rule.unwrap().name.to_string();
        // A rule for certain people needs to know who it was.
        if r.get("srcuser").is_none() {
            assert_eq!((t.outcome, rule), (Outcome::Allowed, text("rule")), "{packet}");
            checked += 1;
        }
    }
    assert!(checked > 10, "{checked}");
}

#[tokio::test]
async fn panorama_leads_to_its_firewalls() {
    let lab = Lab::start(None).await.unwrap();
    let p = connect(&lab, "panorama-01", Access::ReadOnly).await;
    assert!(p.system_info().await.unwrap().is_panorama);
    let devices = p.managed_devices().await.unwrap();
    assert!(devices.len() == 8 && devices.iter().all(|d| d.connected));
    let one = p.via(&devices[4].serial);
    assert_eq!(one.system_info().await.unwrap().hostname, devices[4].hostname);
    let xml = vertex_panos::config::running(&p).await.unwrap();
    let estate = Estate::from_xml(xml.as_bytes()).unwrap();
    assert_eq!(estate.devices.len(), 8);
    // It has the logs of all of them, newest first.
    let q = |skip| LogQuery { kind: LogKind::Traffic, filter: String::new(), limit: 120, skip };
    let logs = p.logs(&q(0)).await.unwrap();
    let names: std::collections::HashSet<_> = logs.iter().map(|r| r.get("device_name").unwrap()).collect();
    assert!(names.len() > 2, "{names:?}");
    assert!(logs.is_sorted_by(|a, b| a.get("receive_time") >= b.get("receive_time")));
    // The log of one firewall has only its own entries, also if Panorama does
    // not pass the question on, or refuses to.
    let serial = "000000000101";
    // What came before this hour stays the same while more arrives.
    let hour = &logs[0].get("receive_time").unwrap()[..13];
    let earlier = |skip| LogQuery { filter: format!("( receive_time leq '{hour}:00:00' )"), ..q(skip) };
    let about_a_log = |f: &std::collections::HashMap<String, String>| {
        f.get("type").is_some_and(|t| t == "log") && f.contains_key("target")
    };
    for refuses in [None, Some(false), Some(true)] {
        lab.meddle(move |_, f| match refuses {
            Some(false) if about_a_log(f) => Some(Fate::NotPassedOn),
            Some(true) if about_a_log(f) => Some(Fate::Altered(|_| {
                "<response status=\"error\" code=\"17\"><msg><line>target is unexpected</line></msg></response>".into()
            })),
            _ => None,
        });
        let one = connect(&lab, "panorama-01", Access::ReadOnly).await.via(serial);
        let some = one.logs(&earlier(0)).await.unwrap();
        assert!(some.len() == 120 && some.iter().all(|r| r.get("serial") == Some(serial)), "{refuses:?}");
        assert_eq!(one.logs(&earlier(30)).await.unwrap()[0], some[30]);
        let latest = one.logs(&q(0)).await.unwrap();
        assert!(latest.len() == 120 && latest.iter().all(|r| r.get("serial") == Some(serial)));
        let ssl = LogQuery { filter: "( app eq ssl ) or ( app eq dns )".into(), ..q(0) };
        let ssl = one.logs(&ssl).await.unwrap();
        let fits =
            |r: &LogEntry| matches!(r.get("app"), Some("ssl" | "dns")) && r.get("serial") == Some(serial);
        assert!(ssl.len() == 120 && ssl.iter().all(fits), "{refuses:?}");
    }
    lab.leave_alone();
    let known = vertex_panos::config::applications(&p).await.unwrap();
    let catalog = Catalog::from_predefined(known.root(), None);
    let builtin = Catalog::builtin();
    assert_eq!(catalog.len(), builtin.len());
    // A device describes an application by its ports or by one IP protocol.
    for app in ["ssl", "dns", "ospfigp", "ms-ds-smb-base", "ike"] {
        assert_eq!(catalog.get(app).unwrap().ports, builtin.get(app).unwrap().ports, "{app}");
    }
    assert_eq!(catalog.get("ping").unwrap().ports, Some(vertex_net::ServiceSet::protocol(1)));
    let live = Fib::from_config(&estate.networks[0]);
    assert!(!live.tables.is_empty());
}

#[tokio::test]
async fn a_change_travels_from_panorama_to_a_firewall() {
    let lab = Lab::start(None).await.unwrap();
    let p = connect(&lab, "panorama-01", Access::Full).await;
    let fw = connect(&lab, "dc1-fw-a", Access::ReadOnly).await;
    let ask = [
        ("from", "outside".to_owned()),
        ("to", "infra".to_owned()),
        ("source", "203.0.113.9".to_owned()),
        ("destination", "192.0.2.84".to_owned()),
        ("protocol", "6".to_owned()),
        ("destination-port", "3389".to_owned()),
        ("application", "ms-rdp".to_owned()),
    ];
    assert_eq!(
        fw.policy_match(PolicyTest::Security, &ask).await.unwrap().as_deref(),
        Some("Vendor-Remote-Desktop")
    );
    assert_eq!(p.commit("nothing yet").await.unwrap(), None);

    let rule = "/config/devices/entry[@name='localhost.localdomain']/device-group/entry[@name='Datacenter-1']/pre-rulebase/security/rules/entry[@name='Vendor-Remote-Desktop']";
    p.change("set", rule, &[("element", "<disabled>yes</disabled>")]).await.unwrap();
    let any = ["from", "to", "source", "destination", "application", "service"]
        .map(|t| format!("<{t}><member>any</member></{t}>"))
        .concat();
    let new = rule.replace("Vendor-Remote-Desktop", "Vendor-Portal");
    let element = format!("{any}<action>allow</action><disabled>yes</disabled>");
    p.change("set", &new, &[("element", &element)]).await.unwrap();
    assert!(p.get(rule).await.unwrap().result().at("entry/disabled").is_some());
    assert!(p.show(rule).await.unwrap().result().at("entry/disabled").is_none());
    let job = p.commit("Close remote desktop").await.unwrap().unwrap();
    let mut steps = 0;
    let done = p.wait(job, |_| steps += 1).await.unwrap();
    assert!(done.done && steps > 1);
    assert!(p.show(rule).await.unwrap().result().at("entry/disabled").is_some());

    // Several steps take place together or not at all.
    let step = |action, element| Step { action, xpath: rule, element, ..Step::default() };
    let good = step("set", Some("<description>closed for A &amp; B</description>"));
    let gone = "/config/shared/address/entry[@name='Nobody']";
    let bad = Step { action: "delete", xpath: gone, ..Step::default() };
    let refusal = p.change_all(&[good, bad]).await.unwrap_err();
    assert_eq!(refusal.step, Some(1), "{refusal:?}");
    assert!(refusal.error.to_string().ends_with(&format!("there is nothing at {gone}")), "{refusal:?}");
    let described = async || {
        let found = p.get(rule).await.unwrap();
        found.result().text_at("entry/description").map(str::to_owned)
    };
    assert_ne!(described().await.as_deref(), Some("closed for A & B"));
    let top = Step { action: "move", xpath: rule, place: Some("top"), ..Step::default() };
    p.change_all(&[good, top]).await.unwrap();
    assert_eq!(described().await.as_deref(), Some("closed for A & B"));
    assert!(fw.change_all(&[good]).await.is_err_and(|r| matches!(r.error, Error::ReadOnly)));

    let push = "<commit-all><shared-policy><device-group><entry name=\"Datacenter-1\"/></device-group></shared-policy></commit-all>";
    let reply = p.raw(&[("type", "commit"), ("action", "all"), ("cmd", push)]).await.unwrap();
    p.wait(reply.result().parse_at("job").unwrap(), |_| {}).await.unwrap();
    assert_eq!(
        fw.policy_match(PolicyTest::Security, &ask).await.unwrap().as_deref(),
        Some("interzone-default")
    );
    // Each rule is counted since it came.
    let hits = fw.rule_hits("vsys1", "security").await.unwrap();
    let days = |name: &str| {
        let since = hits.iter().find(|h| h.name == name).unwrap().since().unwrap();
        (jiff::Timestamp::now().as_second() - since) / 86_400
    };
    assert_eq!((days("Vendor-Portal"), days("Vendor-Remote-Desktop") > 500), (0, true));
}

#[tokio::test]
async fn trouble_can_be_seen() {
    let lab = Lab::start(None).await.unwrap();
    let c = connect(&lab, "hq-fw-a", Access::ReadOnly).await;
    lab.begin(Trouble::UnstablePeer, 60.0);
    lab.begin(Trouble::TunnelDown, 60.0);
    lab.begin(Trouble::OutOfSync, 60.0);
    lab.begin(Trouble::AgentDown, 60.0);
    assert!(c.bgp_peers().await.unwrap().iter().any(|p| p.state != "Established" && p.last_error.is_some()));
    assert!(c.tunnels().await.unwrap().iter().any(|t| t.state != "active"));
    assert_ne!(c.ha_state().await.unwrap().sync.as_deref(), Some("synchronized"));
    assert!(c.user_agents().await.unwrap().iter().any(|a| a.state.starts_with("not-conn")));
    let q = LogQuery { kind: LogKind::System, filter: "( severity geq high )".into(), limit: 5, skip: 0 };
    assert!(c.logs(&q).await.is_ok());
    for t in Trouble::ALL {
        lab.end(t);
    }
    assert!(lab.troubles().is_empty());
    assert!(c.tunnels().await.unwrap().iter().all(|t| t.state == "active"));
}

#[tokio::test]
async fn captures_can_be_fetched() {
    let lab = Lab::start(None).await.unwrap();
    let c = connect(&lab, "hq-fw-a", Access::ReadOnly).await;
    let names = c.captures().await.unwrap();
    assert_eq!(names, ["rx.pcap", "fw.pcap", "tx.pcap", "drop.pcap"]);
    for name in &names {
        let file = c.capture(name).await.unwrap();
        assert!(file.starts_with(&[0xd4, 0xc3, 0xb2, 0xa1]) && file.len() > 200, "{name}: {}", file.len());
    }
    // A refusal arrives as an answer, not as a file.
    let refused = c.capture("nothing.pcap").await;
    assert!(
        matches!(&refused, Err(Error::Device { message, .. }) if message.contains("No such file")),
        "{refused:?}"
    );
}
