//! Synthetic policies for tests and measurements.
#![allow(clippy::unwrap_used, dead_code)]

use std::fmt::Write;

/// A small deterministic generator, so runs are comparable.
pub struct Rng(pub u64);

impl Rng {
    pub fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }

    pub fn chance(&mut self, percent: usize) -> bool {
        self.below(100) < percent
    }
}

fn members(x: &mut String, tag: &str, items: &[String]) {
    write!(x, "<{tag}>").unwrap();
    for i in items {
        write!(x, "<member>{i}</member>").unwrap();
    }
    write!(x, "</{tag}>").unwrap();
}

/// A firewall with `rules` rules over realistic objects, as XML.
pub fn policy(rules: usize) -> String {
    let mut r = Rng(0x9E37_79B9_7F4A_7C15);
    let zones = [
        "untrust", "trust", "dmz", "guest", "voice", "servers", "db", "mgmt", "vpn", "partner", "iot", "lab",
    ];
    let apps = [
        "ssl",
        "web-browsing",
        "dns",
        "ssh",
        "ms-rdp",
        "ldap",
        "kerberos",
        "ms-ds-smb",
        "mssql-db",
        "mysql",
        "ntp",
        "smtp",
        "snmp",
        "icmp",
        "ping",
    ];
    let mut x = String::from(
        r#"<config version="11.1.0"><devices><entry name="localhost.localdomain"><network><interface/></network><vsys><entry name="vsys1"><zone>"#,
    );
    for z in zones {
        write!(x, r#"<entry name="{z}"><network><layer3/></network></entry>"#).unwrap();
    }
    x += "</zone><address>";
    for i in 0..4000 {
        let mask = if r.chance(75) { 32 } else { 20 + r.below(9) };
        write!(
            x,
            r#"<entry name="a{i}"><ip-netmask>10.{}.{}.{}/{mask}</ip-netmask></entry>"#,
            r.below(64),
            r.below(256),
            r.below(256)
        )
        .unwrap();
    }
    x += "</address><address-group>";
    for i in 0..400 {
        let list: Vec<String> = (0..3 + r.below(20)).map(|_| format!("a{}", r.below(4000))).collect();
        write!(x, r#"<entry name="g{i}">"#).unwrap();
        members(&mut x, "static", &list);
        x += "</entry>";
    }
    x += "</address-group><service>";
    for i in 0..200 {
        write!(
            x,
            r#"<entry name="s{i}"><protocol><tcp><port>{}</port></tcp></protocol></entry>"#,
            1 + r.below(20000)
        )
        .unwrap();
    }
    x += "</service><rulebase><security><rules>";
    for i in 0..rules {
        write!(x, r#"<entry name="rule-{i}">"#).unwrap();
        let zone = |r: &mut Rng| {
            if r.chance(6) { vec!["any".to_string()] } else { vec![zones[r.below(12)].to_string()] }
        };
        let (from, to) = (zone(&mut r), zone(&mut r));
        members(&mut x, "from", &from);
        members(&mut x, "to", &to);
        for tag in ["source", "destination"] {
            let list: Vec<String> = match r.below(100) {
                0..12 => vec!["any".into()],
                12..45 => vec![format!("g{}", r.below(400))],
                _ => (0..1 + r.below(4)).map(|_| format!("a{}", r.below(4000))).collect(),
            };
            members(&mut x, tag, &list);
        }
        let any_app = r.chance(25);
        let list: Vec<String> = if any_app {
            vec!["any".into()]
        } else {
            (0..1 + r.below(4)).map(|_| apps[r.below(15)].into()).collect()
        };
        members(&mut x, "application", &list);
        let service = match r.below(100) {
            0..60 => "application-default".to_string(),
            60..70 => "any".to_string(),
            _ => format!("s{}", r.below(200)),
        };
        members(&mut x, "service", &[service]);
        write!(x, "<action>{}</action></entry>", if r.chance(80) { "allow" } else { "deny" }).unwrap();
    }
    x += "</rules></security></rulebase></entry></vsys></entry></devices></config>";
    x
}
