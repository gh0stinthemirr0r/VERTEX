//! Who talks to whom, and what each firewall makes of it.
//!
//! A flow describes many similar sessions. The policy engine decides which rule
//! a firewall applies to it, so logs, sessions and hit counters always agree
//! with the configuration, also after somebody has changed it.

use crate::noise::{hash, key, unit, working_day};
use crate::world::{SERVICES, Service};
use std::net::{IpAddr, Ipv4Addr};
use vertex_engine::{Context, Outcome, Packet, PolicyView, Target, trace};
use vertex_estate::{Estate, ScopeKind};

/// Where a flow's sessions come from or go to.
#[derive(Debug, Clone)]
pub enum Ends {
    /// The first hosts of a network.
    Net {
        base: [u8; 4],
        count: u32,
    },
    Hosts(Vec<Ipv4Addr>),
}

impl Ends {
    fn at(&self, n: u64) -> Ipv4Addr {
        match self {
            Self::Net { base, count } => Ipv4Addr::from(
                u32::from(Ipv4Addr::from(*base)) + 20 + (n % u64::from((*count).max(1))) as u32,
            ),
            Self::Hosts(list) => {
                list.get((n % list.len().max(1) as u64) as usize).copied().unwrap_or(Ipv4Addr::UNSPECIFIED)
            }
        }
    }
}

/// When a flow is busy.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Rhythm {
    Office,
    Night,
    Constant,
    /// Stopped this many days ago.
    Stopped(f64),
}

#[derive(Debug, Clone)]
pub struct Flow {
    pub source: Ends,
    pub destination: Ends,
    pub application: &'static str,
    pub protocol: u8,
    pub port: u16,
    /// Directory group of the people behind it.
    pub group: &'static str,
    pub category: &'static str,
    /// Sessions per hour when busy.
    pub weight: f64,
    /// Typical bytes sent and received by a session.
    pub bytes: (f64, f64),
    pub rhythm: Rhythm,
    /// Firewalls on the way.
    pub via: &'static [&'static str],
}

impl Flow {
    fn new(
        source: Ends,
        destination: Ends,
        app: (&'static str, u8, u16),
        weight: f64,
        via: &'static [&'static str],
    ) -> Self {
        Self {
            source,
            destination,
            application: app.0,
            protocol: app.1,
            port: app.2,
            group: "",
            category: "",
            weight,
            bytes: (2_600.0, 21_000.0),
            rhythm: Rhythm::Office,
            via,
        }
    }

    fn by(mut self, group: &'static str) -> Self {
        self.group = group;
        self
    }

    fn category(mut self, category: &'static str) -> Self {
        self.category = category;
        self
    }

    fn bytes(mut self, sent: f64, received: f64) -> Self {
        self.bytes = (sent, received);
        self
    }

    fn rhythm(mut self, rhythm: Rhythm) -> Self {
        self.rhythm = rhythm;
        self
    }

    /// Sessions per second at `t`.
    pub fn rate(&self, t: f64) -> f64 {
        let share = match self.rhythm {
            Rhythm::Office => working_day(t),
            Rhythm::Night => {
                let hour = (t / 3600.0).rem_euclid(24.0);
                if !(4.0..22.0).contains(&hour) { 1.0 } else { 0.02 }
            }
            Rhythm::Constant => 1.0,
            Rhythm::Stopped(_) => 0.0,
        };
        self.weight * share / 3600.0
    }
}

const fn net(a: u8, b: u8, c: u8, count: u32) -> Ends {
    Ends::Net { base: [a, b, c, 0], count }
}

fn host(a: u8, b: u8, c: u8, d: u8) -> Ends {
    Ends::Hosts(vec![Ipv4Addr::new(a, b, c, d)])
}

const HQ: &[&str] = &["hq-fw-a"];
const HQ_DC1: &[&str] = &["hq-fw-a", "dc1-fw-a"];
const DC1: &[&str] = &["dc1-fw-a"];
const DC2: &[&str] = &["dc2-fw"];
const BR1: &[&str] = &["br1-fw"];
const BR2: &[&str] = &["br2-fw"];
const BR1_DC1: &[&str] = &["br1-fw", "hq-fw-a", "dc1-fw-a"];
const BR2_DC1: &[&str] = &["br2-fw", "hq-fw-a", "dc1-fw-a"];
const HQ_CLOUD: &[&str] = &["hq-fw-a", "cloud-fw"];
const CLOUD: &[&str] = &["cloud-fw"];
const OT: &[&str] = &["ot-fw"];

fn tier(s: &Service, tier: u8, site: &str) -> Ends {
    let hosts = s.hosts(tier).into_iter().filter(|(name, _)| name.contains(site));
    Ends::Hosts(hosts.filter_map(|(_, ip)| ip.parse().ok()).collect())
}

fn service_flows(s: &'static Service, out: &mut Vec<Flow>) {
    let group = s.groups.split_whitespace().next().unwrap_or("lab\\grp-staff");
    let web = ("ssl", 6, 443);
    let staff = [
        (net(10, 10, 16, 1400), 0.52, HQ_DC1),
        (net(10, 10, 80, 600), 0.18, HQ_DC1),
        (net(10, 250, 0, 300), 0.12, HQ_DC1),
        (net(10, 101, 10, 60), 0.1, BR1_DC1),
        (net(10, 102, 10, 40), 0.08, BR2_DC1),
    ];
    for (source, share, via) in staff {
        out.push(Flow::new(source, tier(s, 10, "DC1"), web, s.weight * share, via).by(group));
    }
    let middle = if s.tier_port % 1000 == 443 { "ssl" } else { "web-browsing" };
    for (site, via, share) in [("DC1", DC1, 1.0), ("DC2", DC2, 0.4)] {
        if site == "DC2" && !s.twin {
            continue;
        }
        let w = s.weight * share;
        out.push(Flow::new(tier(s, 10, site), tier(s, 20, site), (middle, 6, s.tier_port), w * 1.6, via));
        let db = (s.database, 6, s.database_port);
        out.push(Flow::new(tier(s, 20, site), tier(s, 30, site), db, w * 2.2, via).bytes(4_000.0, 38_000.0));
    }
}

/// Everything that happens in the organisation on a normal day.
pub fn flows() -> Vec<Flow> {
    let mut out = Vec::new();
    for s in SERVICES {
        service_flows(s, &mut out);
    }
    let staff: [(fn() -> Ends, f64, &'static [&'static str]); 5] = [
        (|| net(10, 10, 16, 1400), 0.6, HQ),
        (|| net(10, 10, 80, 600), 0.22, HQ),
        (|| net(10, 250, 0, 300), 0.08, HQ),
        (|| net(10, 101, 10, 60), 0.06, BR1),
        (|| net(10, 102, 10, 40), 0.04, BR2),
    ];
    // Services on the internet: application, protocol, port, host, weight, group, category, bytes.
    type Outside = (&'static str, u8, u16, u8, f64, &'static str, &'static str, (f64, f64));
    let outside: &[Outside] = &[
        (
            "ms-office365-base",
            6,
            443,
            10,
            21_000.0,
            "lab\\grp-staff",
            "computer-and-internet-info",
            (9_000.0, 61_000.0),
        ),
        (
            "ms-teams",
            6,
            443,
            12,
            9_500.0,
            "lab\\grp-staff",
            "internet-communications-and-telephony",
            (14_000.0, 33_000.0),
        ),
        ("ms-teams-audio-video", 17, 3479, 13, 1_300.0, "lab\\grp-staff", "", (2.1e6, 2.9e6)),
        (
            "sharepoint-online",
            6,
            443,
            14,
            6_200.0,
            "lab\\grp-staff",
            "computer-and-internet-info",
            (22_000.0, 310_000.0),
        ),
        ("outlook-web-online", 6, 443, 15, 7_700.0, "lab\\grp-staff", "web-based-email", (7_000.0, 48_000.0)),
        (
            "salesforce-base",
            6,
            443,
            20,
            2_900.0,
            "lab\\grp-sales",
            "business-and-economy",
            (8_000.0, 72_000.0),
        ),
        (
            "servicenow-base",
            6,
            443,
            21,
            1_500.0,
            "lab\\grp-operations",
            "business-and-economy",
            (6_000.0, 54_000.0),
        ),
        ("workday-base", 6, 443, 22, 700.0, "lab\\grp-hr", "business-and-economy", (5_000.0, 41_000.0)),
        (
            "zoom",
            6,
            443,
            23,
            640.0,
            "lab\\grp-staff",
            "internet-communications-and-telephony",
            (1.4e6, 1.9e6),
        ),
        (
            "slack-base",
            6,
            443,
            24,
            3_100.0,
            "lab\\grp-engineering",
            "internet-communications-and-telephony",
            (6_000.0, 25_000.0),
        ),
        ("ssl", 6, 443, 60, 38_000.0, "lab\\grp-staff", "business-and-economy", (3_000.0, 44_000.0)),
        ("web-browsing", 6, 80, 80, 3_800.0, "lab\\grp-staff", "news", (1_900.0, 36_000.0)),
        ("quic", 17, 443, 90, 5_400.0, "lab\\grp-staff", "streaming-media", (1_300.0, 0.0)),
        ("bittorrent", 6, 6881, 110, 46.0, "lab\\grp-staff", "peer-to-peer", (400.0, 0.0)),
        ("tor", 6, 9001, 112, 8.0, "lab\\grp-engineering", "proxy-avoidance-and-anonymizers", (300.0, 0.0)),
        ("teamviewer", 6, 5938, 114, 21.0, "lab\\grp-sales", "remote-access", (300.0, 0.0)),
    ];
    for (app, protocol, port, first, weight, group, category, bytes) in outside {
        for (source, share, via) in &staff {
            let target = Ends::Net { base: [198, 51, 100, first.saturating_sub(20)], count: 6 };
            let flow = Flow::new(source(), target, (app, *protocol, *port), weight * share, via);
            out.push(flow.by(group).category(category).bytes(bytes.0, bytes.1));
        }
    }
    let dns = Ends::Hosts(vec![Ipv4Addr::new(10, 20, 40, 10)]);
    let directory = host(10, 20, 40, 11);
    for (source, share, via) in [
        (net(10, 10, 16, 1400), 1.0, HQ_DC1),
        (net(10, 10, 80, 600), 0.4, HQ_DC1),
        (net(10, 101, 10, 60), 0.1, BR1_DC1),
        (net(10, 102, 10, 40), 0.07, BR2_DC1),
        (net(10, 20, 10, 120), 0.8, DC1),
        (net(10, 20, 20, 120), 0.9, DC1),
        (net(10, 20, 30, 120), 0.3, DC1),
    ] {
        let again = source.clone();
        out.push(
            Flow::new(source.clone(), dns.clone(), ("dns-base", 17, 53), 52_000.0 * share, via)
                .bytes(82.0, 190.0),
        );
        out.push(
            Flow::new(source, dns.clone(), ("ntp-base", 17, 123), 900.0 * share, via)
                .bytes(90.0, 90.0)
                .rhythm(Rhythm::Constant),
        );
        for (app, port, weight) in
            [("kerberos", 88, 5_200.0), ("ldap", 389, 3_900.0), ("ms-ds-smb-base", 445, 900.0)]
        {
            out.push(
                Flow::new(again.clone(), directory.clone(), (app, 6, port), weight * share, via)
                    .bytes(3_100.0, 5_200.0),
            );
        }
    }
    let files = host(10, 20, 40, 50);
    out.extend([
        // Shared services.
        Flow::new(net(10, 10, 16, 1400), files.clone(), ("ms-ds-smb-base", 6, 445), 4_800.0, HQ_DC1)
            .by("lab\\grp-staff")
            .bytes(240_000.0, 1.1e6),
        Flow::new(net(10, 10, 16, 1400), host(10, 20, 40, 51), ("ipp", 6, 631), 700.0, HQ_DC1)
            .by("lab\\grp-staff")
            .bytes(310_000.0, 2_000.0),
        Flow::new(net(10, 101, 10, 60), host(10, 20, 40, 51), ("ipp", 6, 631), 60.0, BR1_DC1)
            .by("lab\\grp-staff")
            .bytes(310_000.0, 2_000.0),
        Flow::new(net(10, 10, 64, 900), host(10, 20, 40, 60), ("sip", 17, 5060), 3_900.0, HQ_DC1)
            .bytes(4_200.0, 4_000.0),
        Flow::new(net(10, 101, 20, 40), host(10, 20, 40, 60), ("sip", 17, 5060), 170.0, BR1_DC1)
            .bytes(4_200.0, 4_000.0),
        Flow::new(net(10, 102, 20, 30), host(10, 20, 40, 60), ("sip", 17, 5060), 120.0, BR2_DC1)
            .bytes(4_200.0, 4_000.0),
        Flow::new(net(10, 10, 240, 60), files.clone(), ("rtsp", 6, 554), 260.0, HQ_DC1)
            .bytes(9.0e6, 40_000.0)
            .rhythm(Rhythm::Constant),
        Flow::new(net(10, 10, 16, 40), host(10, 20, 40, 90), ("telnet", 6, 23), 64.0, HQ_DC1)
            .by("lab\\grp-finance")
            .bytes(9_000.0, 61_000.0),
        Flow::new(net(10, 10, 16, 200), host(10, 20, 40, 55), ("ms-ds-smb-base", 6, 445), 90.0, HQ_DC1)
            .by("lab\\grp-staff")
            .rhythm(Rhythm::Stopped(211.0)),
        Flow::new(net(10, 90, 4, 3), files, ("ftp", 6, 21), 6.0, DC1)
            .bytes(2.4e6, 4_000.0)
            .rhythm(Rhythm::Night),
        Flow::new(net(10, 10, 80, 40), tier(&SERVICES[4], 10, "DC1"), ("ssl", 6, 443), 60.0, HQ_DC1)
            .by("lab\\grp-contractors")
            .rhythm(Rhythm::Stopped(448.0)),
        // Operations.
        Flow::new(host(10, 10, 250, 40), net(10, 20, 10, 100), ("ssh", 6, 22), 240.0, HQ_DC1)
            .by("lab\\grp-server-admins")
            .bytes(31_000.0, 88_000.0),
        Flow::new(host(10, 10, 250, 41), net(10, 20, 20, 100), ("ms-rdp", 6, 3389), 48.0, HQ_DC1)
            .by("lab\\grp-server-admins")
            .bytes(900_000.0, 7.2e6),
        Flow::new(host(10, 20, 40, 20), net(10, 20, 10, 100), ("ping", 1, 0), 6_000.0, DC1)
            .bytes(196.0, 196.0)
            .rhythm(Rhythm::Constant),
        Flow::new(host(10, 20, 40, 20), net(10, 20, 20, 100), ("snmp-base", 17, 161), 4_100.0, DC1)
            .bytes(2_000.0, 11_000.0)
            .rhythm(Rhythm::Constant),
        Flow::new(
            host(10, 20, 40, 20),
            net(10, 10, 250, 60),
            ("ssl", 6, 443),
            700.0,
            &["dc1-fw-a", "hq-fw-a"],
        )
        .rhythm(Rhythm::Constant),
        Flow::new(net(10, 20, 10, 100), host(10, 20, 40, 21), ("syslog", 17, 514), 1_900.0, DC1)
            .bytes(61_000.0, 0.0)
            .rhythm(Rhythm::Constant),
        Flow::new(host(10, 20, 40, 30), net(10, 20, 30, 80), ("ssl", 6, 10_000), 700.0, DC1)
            .bytes(41_000.0, 9.4e6)
            .rhythm(Rhythm::Night),
        Flow::new(host(10, 20, 40, 30), net(10, 20, 20, 80), ("ssl", 6, 10_000), 500.0, DC1)
            .bytes(41_000.0, 6.1e6)
            .rhythm(Rhythm::Night),
        Flow::new(host(10, 20, 40, 40), net(10, 20, 10, 200), ("unknown-tcp", 6, 8_834), 380.0, DC1)
            .bytes(600.0, 400.0)
            .rhythm(Rhythm::Night),
        Flow::new(
            net(10, 20, 30, 80),
            net(10, 30, 30, 80),
            ("oracle", 6, 1521),
            760.0,
            &["dc1-fw-a", "dc2-fw"],
        )
        .bytes(5.2e6, 900_000.0)
        .rhythm(Rhythm::Constant),
        Flow::new(net(10, 20, 10, 100), host(172, 16, 10, 25), ("smtp-base", 6, 25), 800.0, DC1)
            .bytes(74_000.0, 900.0),
        // Published services, seen from outside.
        Flow::new(net(203, 0, 113, 48), host(192, 0, 2, 80), ("ssl", 6, 443), 9_800.0, DC1)
            .category("business-and-economy")
            .bytes(3_300.0, 64_000.0),
        Flow::new(net(203, 0, 113, 48), host(192, 0, 2, 82), ("ssl", 6, 443), 6_100.0, DC1)
            .bytes(2_100.0, 9_000.0),
        Flow::new(
            Ends::Net { base: [203, 0, 113, 44], count: 6 },
            host(192, 0, 2, 81),
            ("ssl", 6, 443),
            240.0,
            DC1,
        )
        .bytes(9_100.0, 38_000.0),
        Flow::new(net(203, 0, 113, 48), host(192, 0, 2, 83), ("smtp-base", 6, 25), 1_300.0, DC1)
            .bytes(61_000.0, 1_100.0),
        Flow::new(
            Ends::Net { base: [203, 0, 113, 180], count: 40 },
            host(192, 0, 2, 84),
            ("ms-rdp", 6, 3389),
            310.0,
            DC1,
        )
        .bytes(2_800.0, 1_900.0)
        .rhythm(Rhythm::Constant),
        Flow::new(net(203, 0, 113, 48), host(192, 0, 2, 107), ("ssl", 6, 443), 700.0, DC2)
            .bytes(3_300.0, 64_000.0),
        Flow::new(host(172, 16, 10, 30), tier(&SERVICES[10], 20, "DC1"), ("ssl", 6, 7443), 5_900.0, DC1),
        Flow::new(host(172, 16, 10, 25), net(198, 51, 100, 40), ("smtp-base", 6, 25), 1_100.0, DC1)
            .bytes(70_000.0, 800.0),
        // People looking for a way in.
        Flow::new(
            Ends::Net { base: [203, 0, 113, 180], count: 40 },
            host(192, 0, 2, 80),
            ("unknown-tcp", 6, 22),
            900.0,
            DC1,
        )
        .bytes(60.0, 0.0)
        .rhythm(Rhythm::Constant),
        Flow::new(
            Ends::Net { base: [203, 0, 113, 180], count: 40 },
            host(192, 0, 2, 3),
            ("unknown-tcp", 6, 445),
            620.0,
            HQ,
        )
        .bytes(60.0, 0.0)
        .rhythm(Rhythm::Constant),
        Flow::new(net(10, 250, 0, 300), host(192, 0, 2, 2), ("panos-global-protect", 6, 443), 0.0, HQ),
        Flow::new(net(203, 0, 113, 48), host(192, 0, 2, 2), ("panos-global-protect", 6, 443), 420.0, HQ)
            .bytes(9_000.0, 12_000.0),
        // Visitors and devices.
        Flow::new(net(10, 10, 96, 300), net(198, 51, 100, 120), ("ssl", 6, 443), 4_400.0, HQ)
            .category("social-networking")
            .bytes(4_000.0, 190_000.0),
        Flow::new(net(10, 101, 30, 20), net(198, 51, 100, 120), ("ssl", 6, 443), 320.0, BR1)
            .category("social-networking")
            .bytes(4_000.0, 190_000.0),
        Flow::new(net(10, 10, 240, 90), net(198, 51, 100, 60), ("ssl", 6, 443), 70.0, HQ)
            .category("computer-and-internet-info"),
        // The migration rule carries traffic nobody has looked at.
        Flow::new(net(10, 10, 16, 80), net(10, 20, 20, 100), ("ssl", 6, 8443), 150.0, HQ_DC1)
            .by("lab\\grp-engineering"),
        Flow::new(net(10, 10, 16, 40), net(10, 20, 30, 80), ("postgres", 6, 5432), 44.0, HQ_DC1)
            .by("lab\\grp-engineering"),
        // Cloud.
        Flow::new(net(10, 10, 16, 300), net(10, 60, 10, 60), ("ssh", 6, 22), 420.0, HQ_CLOUD)
            .by("lab\\grp-engineering")
            .bytes(61_000.0, 230_000.0),
        Flow::new(net(10, 10, 16, 300), net(10, 60, 20, 60), ("kubernetes", 6, 6443), 900.0, HQ_CLOUD)
            .by("lab\\grp-engineering"),
        Flow::new(net(10, 60, 10, 120), net(198, 51, 100, 90), ("ssl", 6, 443), 7_900.0, CLOUD)
            .category("computer-and-internet-info")
            .bytes(5_000.0, 1.2e6),
        Flow::new(net(10, 60, 20, 120), net(198, 51, 100, 90), ("ssl", 6, 443), 5_100.0, CLOUD)
            .category("computer-and-internet-info")
            .bytes(5_000.0, 700_000.0),
        Flow::new(
            net(10, 60, 20, 90),
            tier(&SERVICES[9], 10, "DC1"),
            ("ssl", 6, 443),
            2_600.0,
            &["cloud-fw", "dc1-fw-a"],
        )
        .bytes(3_000.0, 860_000.0),
        // Production.
        Flow::new(net(172, 20, 20, 8), net(172, 20, 10, 60), ("modbus-base", 6, 502), 5_200.0, OT)
            .bytes(900.0, 1_400.0)
            .rhythm(Rhythm::Constant),
        Flow::new(net(172, 20, 10, 60), host(172, 20, 30, 10), ("opc-ua", 6, 4840), 2_900.0, OT)
            .bytes(8_000.0, 900.0)
            .rhythm(Rhythm::Constant),
        Flow::new(net(10, 10, 18, 10), host(172, 20, 30, 10), ("ssl", 6, 443), 90.0, OT),
    ]);
    out.retain(|f| f.weight > 0.0);
    out
}

/// What one firewall does with one flow.
#[derive(Debug, Clone)]
pub struct Crossing {
    pub flow: usize,
    pub from: String,
    pub to: String,
    pub rule: String,
    pub allowed: bool,
    /// It was refused with its first packet, whatever its application is.
    pub early: bool,
    pub ingress: String,
    pub egress: String,
    /// Addresses after translation, when it takes place.
    pub source_nat: Option<IpAddr>,
    pub destination_nat: Option<IpAddr>,
}

/// Lets the policy engine decide each flow that passes a firewall.
pub fn crossings(estate: &Estate, name: &str, flows: &[Flow], context: &Context) -> Vec<Crossing> {
    let Some(scope) = estate.scopes.iter().find(|s| s.kind == ScopeKind::Vsys) else { return Vec::new() };
    let Some(view) = PolicyView::new(estate, &Target::Scope(scope.id)) else { return Vec::new() };
    let relevant = flows.iter().enumerate().filter(|(_, f)| f.via.contains(&name));
    let decide = |(i, f): (usize, &Flow)| {
        let (source, destination) = (IpAddr::V4(f.source.at(0)), IpAddr::V4(f.destination.at(0)));
        let some = |s: &str| (!s.is_empty()).then(|| s.to_owned());
        let packet = Packet {
            source,
            destination,
            protocol: f.protocol,
            port: f.port,
            application: some(f.application),
            user: some(f.group),
            category: some(f.category),
            from: None,
            to: None,
        };
        let t = trace(&view, context, None, &packet);
        let rule = t.rule.as_ref().and_then(|r| view.position(r.at)).map(|i| &view.rules[i].rule);
        let whatever = rule.is_none_or(|r| r.on.applications.iter().any(|a| &**a == "any"));
        Crossing {
            flow: i,
            from: t.packet.from.unwrap_or_default(),
            to: t.packet.to.unwrap_or_default(),
            rule: t.rule.map(|r| r.name).unwrap_or_default(),
            allowed: t.outcome == Outcome::Allowed,
            early: t.outcome != Outcome::Allowed && whatever,
            ingress: t.ingress.unwrap_or_default(),
            egress: t.egress.unwrap_or_default(),
            source_nat: Some(t.sent_source).filter(|s| *s != source),
            destination_nat: Some(t.sent_destination).filter(|d| *d != destination),
        }
    };
    relevant.map(decide).collect()
}

/// One session of a flow, always the same for the same number.
#[derive(Debug, Clone)]
pub struct Sample {
    pub source: Ipv4Addr,
    pub destination: Ipv4Addr,
    pub source_port: u16,
    pub user: String,
    pub sent: u64,
    pub received: u64,
    pub seconds: u64,
}

pub fn sample(flow: &Flow, index: usize, n: u64) -> Sample {
    let seed = [index as u64, n];
    let part = |k: u64| hash(&[seed[0], seed[1], k]);
    // Few hosts cause most of the traffic.
    let skewed = |k: u64, count: f64| (unit(&[seed[0], seed[1], k]).powi(3) * count) as u64;
    let count = match &flow.source {
        Ends::Net { count, .. } => f64::from(*count),
        Ends::Hosts(h) => h.len() as f64,
    };
    let who = skewed(1, count);
    let source = flow.source.at(who);
    let user = match flow.group.strip_prefix("lab\\grp-") {
        Some(g) => format!(
            "lab\\{}-{:03}",
            &g[..g.len().min(5)],
            hash(&[key(g), u64::from(u32::from(source))]) % 400 + 1
        ),
        None => String::new(),
    };
    let size = |k: u64, typical: f64| {
        let spread = (unit(&[seed[0], seed[1], k]) * 2.0 - 1.0) * 1.6;
        (typical * spread.exp()) as u64
    };
    Sample {
        source,
        destination: flow.destination.at(part(2)),
        source_port: 49_152 + (part(3) % 16_000) as u16,
        user,
        sent: size(4, flow.bytes.0),
        received: size(5, flow.bytes.1),
        seconds: 1 + (unit(&[seed[0], seed[1], 6]).powi(4) * 900.0) as u64,
    }
}
