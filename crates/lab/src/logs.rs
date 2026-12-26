//! Log records, made up on demand from the traffic model, and the device's
//! filter language to select among them.

use crate::noise::{hash, key, pick, unit};
use crate::traffic::{Crossing, Flow, sample};
use crate::vitals::{Trouble, Troubles, since};
use crate::world::Device;
use std::net::IpAddr;

pub type Record = Vec<(&'static str, String)>;

/// What log records are made from.
pub struct Source<'a> {
    pub device: &'a Device,
    pub flows: &'a [Flow],
    pub crossings: &'a [Crossing],
    pub troubles: &'a Troubles,
}

fn get<'r>(r: &'r Record, field: &str) -> Option<&'r str> {
    r.iter().find(|(k, _)| *k == field).map(|(_, v)| v.as_str())
}

/// `2026/12/22 10:00:00`.
pub fn stamp(t: f64) -> String {
    jiff::Timestamp::from_second(t as i64)
        .map(|t| t.strftime("%Y/%m/%d %H:%M:%S").to_string())
        .unwrap_or_default()
}

/// How far back the simulated disk reaches.
const KEPT: f64 = 3.0 * 86_400.0;
/// Records are made in slices of this many seconds.
const SLICE: f64 = 20.0;

impl Source<'_> {
    /// Records that pass `filter`, the newest or the oldest first.
    pub fn query(
        &self,
        kind: &str,
        filter: &Filter,
        limit: usize,
        skip: usize,
        oldest_first: bool,
        now: f64,
    ) -> Vec<Record> {
        let mut out = Vec::new();
        let mut passed = 0usize;
        let newest = (now / SLICE).floor();
        let all = (KEPT / SLICE).floor();
        let mut slices = 0.0;
        while slices < all && out.len() < limit {
            let slice = if oldest_first { newest - all + 1.0 + slices } else { newest - slices };
            slices += 1.0;
            if !filter.may_reach(slice * SLICE, (slice + 1.0) * SLICE) {
                continue;
            }
            let mut batch = self.slice(kind, slice);
            batch.retain(|(t, _)| *t <= now);
            batch.sort_by(|a, b| if oldest_first { a.0.total_cmp(&b.0) } else { b.0.total_cmp(&a.0) });
            for (_, r) in batch {
                if !filter.accepts(&r) {
                    continue;
                }
                passed += 1;
                if passed > skip {
                    out.push(r);
                    if out.len() == limit {
                        break;
                    }
                }
            }
        }
        out
    }

    fn slice(&self, kind: &str, slice: f64) -> Vec<(f64, Record)> {
        match kind {
            "traffic" => self.sessions(slice, 1.0, Self::traffic),
            "threat" => self.sessions(slice, 0.0035, Self::threat),
            "url" => self.sessions(slice, 0.3, Self::url),
            "wildfire" => self.sessions(slice, 0.0006, Self::wildfire),
            "decryption" => self.sessions(slice, 0.02, Self::decryption),
            "globalprotect" => self.remote(slice),
            "userid" => self.mappings(slice),
            "system" => self.system(slice),
            "config" => self.config(slice),
            _ => Vec::new(),
        }
    }

    fn base(&self, kind: &'static str, t: f64, n: u64) -> Record {
        vec![
            ("receive_time", stamp(t)),
            ("time_generated", stamp(t)),
            ("serial", self.device.serial.to_owned()),
            ("device_name", self.device.name.to_owned()),
            ("seqno", (hash(&[key(self.device.name), t as u64, n]) >> 12).to_string()),
            ("type", kind.to_owned()),
        ]
    }

    /// Records about sessions. `share` is how many of them leave one.
    fn sessions(
        &self,
        slice: f64,
        share: f64,
        make: fn(&Self, &Crossing, &Flow, f64, u64) -> Option<Record>,
    ) -> Vec<(f64, Record)> {
        let mut out = Vec::new();
        let start = slice * SLICE;
        for c in self.crossings {
            let flow = &self.flows[c.flow];
            // A log is a sample: a real firewall would write far more.
            let expected = flow.rate(start) * SLICE * share * 0.05;
            let id = [c.flow as u64, slice as u64];
            let count = expected.floor() + f64::from(unit(&[id[0], id[1], 9]) < expected.fract());
            for k in 0..count as u64 {
                let n = hash(&[id[0], id[1], k]) >> 20;
                let t = start + unit(&[id[0], id[1], k, 1]) * SLICE;
                if let Some(r) = make(self, c, flow, t, n) {
                    out.push((t, r));
                }
            }
        }
        out
    }

    fn session(&self, kind: &'static str, c: &Crossing, f: &Flow, t: f64, n: u64) -> Record {
        let s = sample(f, c.flow, n);
        let mut r = self.base(kind, t, n);
        let protocol = match f.protocol {
            1 => "icmp",
            17 => "udp",
            _ => "tcp",
        };
        let natted = |a: &Option<IpAddr>, plain: IpAddr| a.unwrap_or(plain).to_string();
        r.extend([
            ("src", s.source.to_string()),
            ("dst", s.destination.to_string()),
            ("natsrc", natted(&c.source_nat, s.source.into())),
            ("natdst", natted(&c.destination_nat, s.destination.into())),
            ("rule", c.rule.clone()),
            ("srcuser", s.user),
            // What is dropped at once never says what it was.
            ("app", if c.early { "not-applicable" } else { f.application }.to_owned()),
            ("vsys", "vsys1".to_owned()),
            ("from", c.from.clone()),
            ("to", c.to.clone()),
            ("inbound_if", c.ingress.clone()),
            ("outbound_if", c.egress.clone()),
            ("sessionid", (n % 900_000 + 1000).to_string()),
            ("sport", s.source_port.to_string()),
            ("dport", f.port.to_string()),
            ("proto", protocol.to_owned()),
        ]);
        r
    }

    fn traffic(&self, c: &Crossing, f: &Flow, t: f64, n: u64) -> Option<Record> {
        let s = sample(f, c.flow, n);
        let mut r = self.session("TRAFFIC", c, f, t, n);
        let (sent, received) = if c.allowed { (s.sent, s.received) } else { (60, 0) };
        let reset = unit(&[n, 77]) < 0.04;
        let end = match (c.allowed, f.protocol) {
            (false, _) => "policy-deny",
            (true, 17 | 1) => "aged-out",
            _ if reset => "tcp-rst-from-server",
            _ => "tcp-fin",
        };
        r.extend([
            (
                "subtype",
                if c.allowed {
                    "end"
                } else if c.early {
                    "drop"
                } else {
                    "deny"
                }
                .to_owned(),
            ),
            ("action", if c.allowed { "allow" } else { "deny" }.to_owned()),
            ("bytes", (sent + received).to_string()),
            ("bytes_sent", sent.to_string()),
            ("bytes_received", received.to_string()),
            ("packets", (2 + (sent + received) / 900).to_string()),
            ("start", stamp(t - s.seconds as f64)),
            ("elapsed", if c.allowed { s.seconds } else { 0 }.to_string()),
            ("category", if f.category.is_empty() { "any" } else { f.category }.to_owned()),
            ("session_end_reason", end.to_owned()),
        ]);
        Some(r)
    }

    fn threat(&self, c: &Crossing, f: &Flow, t: f64, n: u64) -> Option<Record> {
        if !c.allowed || c.from != "outside" && c.to != "outside" {
            return None;
        }
        // Identifiers and names are the lab's own, not the vendor's.
        let known: &[(&str, &str, &str, &str)] = &[
            ("vulnerability", "high", "Lab: Web server path traversal attempt(9000101)", "reset-both"),
            ("vulnerability", "critical", "Lab: Remote code execution attempt(9000102)", "reset-both"),
            ("vulnerability", "medium", "Lab: SQL injection attempt(9000103)", "alert"),
            ("spyware", "high", "Lab: Beacon to a control server(9000201)", "sinkhole"),
            ("spyware", "medium", "Lab: Suspicious user agent(9000202)", "alert"),
            ("scan", "low", "Lab: TCP port scan(9000301)", "drop"),
            ("virus", "medium", "Lab: Test file(9000401)", "reset-both"),
        ];
        let (subtype, severity, threat, action) = pick(known, &[n, 5]);
        let mut r = self.session("THREAT", c, f, t, n);
        r.extend([
            ("subtype", (*subtype).to_owned()),
            ("severity", (*severity).to_owned()),
            ("threatid", (*threat).to_owned()),
            ("action", (*action).to_owned()),
            (
                "direction",
                if c.from == "outside" { "client-to-server" } else { "server-to-client" }.to_owned(),
            ),
            ("category", if f.category.is_empty() { "any" } else { f.category }.to_owned()),
        ]);
        Some(r)
    }

    fn url(&self, c: &Crossing, f: &Flow, t: f64, n: u64) -> Option<Record> {
        if f.category.is_empty() || !c.allowed {
            return None;
        }
        let blocked = unit(&[n, 13]) < 0.012;
        let category = if blocked {
            *pick(&["malware", "phishing", "command-and-control"], &[n, 14])
        } else {
            f.category
        };
        let mut r = self.session("THREAT", c, f, t, n);
        r.extend([
            ("subtype", "url".to_owned()),
            ("action", if blocked { "block-url" } else { "alert" }.to_owned()),
            ("category", category.to_owned()),
            ("misc", format!("site-{:02}.example.com/", hash(&[n, 15]) % 60)),
            ("severity", if blocked { "medium" } else { "informational" }.to_owned()),
        ]);
        Some(r)
    }

    fn wildfire(&self, c: &Crossing, f: &Flow, t: f64, n: u64) -> Option<Record> {
        if !c.allowed || !matches!(f.application, "ssl" | "web-browsing" | "ms-ds-smb-base" | "smtp-base") {
            return None;
        }
        let verdict = *pick(&["benign", "benign", "benign", "grayware", "malicious"], &[n, 21]);
        let mut r = self.session("THREAT", c, f, t, n);
        r.extend([
            ("subtype", "wildfire".to_owned()),
            ("category", verdict.to_owned()),
            ("misc", format!("document-{:04}.pdf", n % 9000)),
            ("filetype", "pdf".to_owned()),
            ("severity", if verdict == "malicious" { "high" } else { "informational" }.to_owned()),
            ("action", "allow".to_owned()),
        ]);
        Some(r)
    }

    fn decryption(&self, c: &Crossing, f: &Flow, t: f64, n: u64) -> Option<Record> {
        if f.application != "ssl" || c.to != "outside" || !c.allowed {
            return None;
        }
        let failed = unit(&[n, 31]) < 0.4;
        let error = if failed {
            *pick(
                &["Client refused the certificate", "Unsupported parameter", "Expired server certificate"],
                &[n, 32],
            )
        } else {
            ""
        };
        let mut r = self.session("DECRYPTION", c, f, t, n);
        r.extend([
            ("sni", format!("site-{:02}.example.com", hash(&[n, 15]) % 60)),
            ("tls_version", if unit(&[n, 33]) < 0.8 { "TLS1.3" } else { "TLS1.2" }.to_owned()),
            ("policy_name", "Inspect-Web".to_owned()),
            ("error", error.to_owned()),
        ]);
        Some(r)
    }

    /// Records that come at a steady pace, whatever the traffic does.
    fn steady(
        &self,
        salt: u64,
        slice: f64,
        per_hour: f64,
        make: impl Fn(f64, u64) -> Record,
    ) -> Vec<(f64, Record)> {
        let id = [key(self.device.name) ^ salt, slice as u64];
        let expected = per_hour * SLICE / 3600.0;
        let count = expected.floor() + f64::from(unit(&[id[0], id[1]]) < expected.fract());
        let one = |k: u64| {
            let t = slice * SLICE + unit(&[id[0], id[1], k]) * SLICE;
            (t, make(t, hash(&[id[0], id[1], k, 2]) >> 20))
        };
        (0..count as u64).map(one).collect()
    }

    fn remote(&self, slice: f64) -> Vec<(f64, Record)> {
        if self.device.name != "hq-fw-a" {
            return Vec::new();
        }
        self.steady(41, slice, 90.0, |t, n| {
            let failed = unit(&[n, 1]) < 0.12;
            let (event, status) = *pick(
                &[("gateway-auth", 0), ("gateway-connected", 0), ("gateway-logout", 0), ("portal-auth", 0)],
                &[n, 2],
            );
            let failed = failed && event.ends_with("auth") || status != 0;
            let mut r = self.base("GLOBALPROTECT", t, n);
            r.extend([
                ("eventid", event.to_owned()),
                ("status", if failed { "failure" } else { "success" }.to_owned()),
                ("srcuser", format!("lab\\staff-{:03}", n % 300 + 1)),
                ("public_ip", format!("203.0.113.{}", 20 + n % 40)),
                ("srcregion", pick(&["DE", "US", "GB", "FR", "JP"], &[n, 3]).to_string()),
                (
                    "error",
                    if failed { "Authentication failed: invalid username or password" } else { "" }
                        .to_owned(),
                ),
            ]);
            r
        })
    }

    fn mappings(&self, slice: f64) -> Vec<(f64, Record)> {
        self.steady(43, slice, 700.0, |t, n| {
            let mut r = self.base("USERID", t, n);
            let login = unit(&[n, 1]) < 0.6;
            r.extend([
                ("subtype", if login { "login" } else { "logout" }.to_owned()),
                ("ip", format!("10.10.{}.{}", 16 + n % 6, 20 + hash(&[n, 4]) % 200)),
                ("user", format!("lab\\staff-{:03}", n % 300 + 1)),
                ("datasource", "ad-agent-01".to_owned()),
                ("datasourcetype", "directory-server".to_owned()),
            ]);
            r
        })
    }

    fn system(&self, slice: f64) -> Vec<(f64, Record)> {
        let line = |t: f64, n: u64, severity: &str, subtype: &str, event: &str, text: String| {
            let mut r = self.base("SYSTEM", t, n);
            r.extend([
                ("subtype", subtype.to_owned()),
                ("eventid", event.to_owned()),
                ("severity", severity.to_owned()),
                ("opaque", text),
            ]);
            r
        };
        let mut out = self.steady(47, slice, 24.0, |t, n| {
            let host = format!("10.10.250.{}", 40 + n % 2);
            // Devices with tunnels renew their keys now and then.
            if ["hq-fw-a", "br1-fw", "br2-fw"].contains(&self.device.name) && unit(&[n, 5]) < 0.2 {
                let branch = 130 + 4 * (n % 2);
                let (a, b) = (hash(&[n, 6]) as u32, hash(&[n, 7]) as u32);
                let text = format!(
                    "IPSec key installed. Installed SA: 192.0.2.2[500]-192.0.2.{branch}[500] SPI:0x{a:08X}/0x{b:08X} lifetime 3600 Sec lifesize Unlimited."
                );
                return line(t, n, "informational", "vpn", "ipsec-key-install", text);
            }
            let usual: &[(&str, &str, &str, String)] = &[
                (
                    "informational",
                    "auth",
                    "auth-success",
                    format!("User 'admin' authenticated. From: {host}."),
                ),
                (
                    "informational",
                    "general",
                    "general",
                    "Connection to update server: completed successfully".to_owned(),
                ),
                (
                    "informational",
                    "general",
                    "general",
                    "WildFire package upgraded to the current version".to_owned(),
                ),
                ("informational", "userid", "connect-agent", "User agent ad-agent-01 connected".to_owned()),
                (
                    "low",
                    "general",
                    "general",
                    "Management server certificate will expire in 60 days".to_owned(),
                ),
                (
                    "medium",
                    "auth",
                    "auth-fail",
                    format!("Failed authentication for user 'backup'. From: {host}."),
                ),
            ];
            let (severity, subtype, event, text) = pick(usual, &[n, 1]);
            line(t, n, severity, subtype, event, text.clone())
        });
        let start = slice * SLICE;
        let begun = |trouble: Trouble| since(self.troubles, self.device.name, trouble, start + SLICE);
        let every = |s: f64, minutes: f64| s % (minutes * 60.0) < SLICE;
        let mut add = |severity: &str, subtype: &str, event: &str, text: &str| {
            out.push((
                start + 3.0,
                line(start + 3.0, slice as u64, severity, subtype, event, text.to_owned()),
            ));
        };
        if begun(Trouble::UnstablePeer).is_some_and(|s| every(s, 4.0)) {
            add(
                "high",
                "routing",
                "routed-BGP-peer-left-established",
                "BGP peer session left established state, peer name: Provider-2, peer IP: 192.0.2.9",
            );
        }
        if begun(Trouble::TunnelDown).is_some_and(|s| every(s, 2.0)) {
            add("critical", "vpn", "tunnel-status-down", "Tunnel Branch-2 is down");
        }
        if begun(Trouble::OutOfSync).is_some_and(|s| every(s, 5.0)) {
            add(
                "high",
                "ha",
                "ha2-link-change",
                "HA Group 10: Running configuration not synchronized with the peer",
            );
        }
        if begun(Trouble::AgentDown).is_some_and(|s| every(s, 1.0)) {
            add(
                "high",
                "userid",
                "connect-agent-failure",
                "User agent ad-agent-01: connection failed, connection refused",
            );
        }
        if begun(Trouble::BufferLeak).is_some_and(|s| s > 600.0 && every(s, 3.0)) {
            add("high", "general", "general", "Packet buffer utilization is above the alert threshold");
        }
        if begun(Trouble::Flood).is_some_and(|s| every(s, 1.0)) {
            add("critical", "dos", "session-limit", "Zone outside: SYN flood, activate rate reached");
        }
        if begun(Trouble::MemoryLeak).is_some_and(|s| s > 600.0 && every(s, 10.0)) {
            add(
                "critical",
                "general",
                "general",
                "Management plane memory is low, process mgmtsrvr uses 71 percent",
            );
        }
        if begun(Trouble::BadLink).is_some_and(|s| every(s, 6.0)) {
            add("medium", "port", "link-change", "Port ethernet1/2: Down 1Gb/s-full duplex, then Up");
        }
        out
    }

    fn config(&self, slice: f64) -> Vec<(f64, Record)> {
        self.steady(53, slice, 0.6, |t, n| {
            let mut r = self.base("CONFIG", t, n);
            let (cmd, path) = *pick(
                &[
                    ("set", "vsys vsys1 rulebase security rules"),
                    ("edit", "deviceconfig system"),
                    ("commit", ""),
                    ("set", "vsys vsys1 address"),
                ],
                &[n, 1],
            );
            r.extend([
                ("admin", pick(&["admin", "operator-2", "Panorama-admin"], &[n, 2]).to_string()),
                ("client", "Web".to_owned()),
                ("cmd", cmd.to_owned()),
                ("result", "Succeeded".to_owned()),
                ("path", path.to_owned()),
                ("host", "10.10.250.40".to_owned()),
            ]);
            r
        })
    }
}

// ------------------------------------------------------------------ filter ---

/// The device's filter language, as in `( addr.src in 10.0.0.0/8 ) and not ( app eq ssl )`.
#[derive(Debug, Clone, PartialEq)]
pub enum Filter {
    All,
    Test { field: String, op: Op, value: String },
    Not(Box<Filter>),
    And(Box<Filter>, Box<Filter>),
    Or(Box<Filter>, Box<Filter>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Equal,
    Different,
    AtLeast,
    AtMost,
    In,
    NotIn,
    Contains,
}

impl Filter {
    pub fn parse(text: &str) -> Result<Self, String> {
        let spaced = text.replace('(', " ( ").replace(')', " ) ");
        let mut words = Vec::new();
        let mut rest = spaced.trim();
        while !rest.is_empty() {
            let (word, after) = match rest.chars().next().filter(|c| matches!(c, '\'' | '"')) {
                Some(q) => rest[1..].split_once(q).ok_or("a quote is not closed")?,
                None => rest.split_once(char::is_whitespace).unwrap_or((rest, "")),
            };
            words.push(word.to_owned());
            rest = after.trim_start();
        }
        if words.is_empty() {
            return Ok(Self::All);
        }
        let mut at = 0;
        let out = Self::any_of(&words, &mut at)?;
        if at < words.len() {
            return Err(format!("unexpected '{}'", words[at]));
        }
        Ok(out)
    }

    fn any_of(words: &[String], at: &mut usize) -> Result<Self, String> {
        let mut left = Self::all_of(words, at)?;
        while words.get(*at).is_some_and(|w| w == "or") {
            *at += 1;
            left = Self::Or(Box::new(left), Box::new(Self::all_of(words, at)?));
        }
        Ok(left)
    }

    fn all_of(words: &[String], at: &mut usize) -> Result<Self, String> {
        let mut left = Self::one(words, at)?;
        while words.get(*at).is_some_and(|w| w == "and") {
            *at += 1;
            left = Self::And(Box::new(left), Box::new(Self::one(words, at)?));
        }
        Ok(left)
    }

    fn one(words: &[String], at: &mut usize) -> Result<Self, String> {
        let mut next = || {
            let w = words.get(*at).ok_or("the filter ends too early")?;
            *at += 1;
            Ok::<&String, String>(w)
        };
        let first = next()?;
        match first.as_str() {
            "(" => {
                let inner = Self::any_of(words, at)?;
                if words.get(*at).is_none_or(|w| w != ")") {
                    return Err("a bracket is not closed".into());
                }
                *at += 1;
                Ok(inner)
            }
            "not" | "!" => Ok(Self::Not(Box::new(Self::one(words, at)?))),
            field => {
                let op = match next()?.as_str() {
                    "eq" => Op::Equal,
                    "neq" => Op::Different,
                    "geq" => Op::AtLeast,
                    "leq" => Op::AtMost,
                    "in" => Op::In,
                    "notin" => Op::NotIn,
                    "contains" => Op::Contains,
                    other => return Err(format!("'{other}' is not an operator")),
                };
                Ok(Self::Test { field: field.to_owned(), op, value: next()?.clone() })
            }
        }
    }

    /// Whether anything between two times could pass, to skip whole slices.
    fn may_reach(&self, from: f64, to: f64) -> bool {
        match self {
            Self::And(a, b) => a.may_reach(from, to) && b.may_reach(from, to),
            Self::Test { field, op, value } if field == "receive_time" || field == "time_generated" => {
                match op {
                    Op::AtLeast => stamp(to) >= *value,
                    Op::AtMost => stamp(from) <= *value,
                    _ => true,
                }
            }
            _ => true,
        }
    }

    /// Whether an entry of this firewall could pass, to skip all of its log.
    pub fn may_come_from(&self, serial: &str, name: &str) -> bool {
        match self {
            Self::And(a, b) => a.may_come_from(serial, name) && b.may_come_from(serial, name),
            Self::Or(a, b) => a.may_come_from(serial, name) || b.may_come_from(serial, name),
            Self::Test { field, op, value } if field == "serial" => compare(serial, *op, value),
            Self::Test { field, op, value } if field == "device_name" => compare(name, *op, value),
            _ => true,
        }
    }

    pub fn accepts(&self, r: &Record) -> bool {
        match self {
            Self::All => true,
            Self::Not(f) => !f.accepts(r),
            Self::And(a, b) => a.accepts(r) && b.accepts(r),
            Self::Or(a, b) => a.accepts(r) || b.accepts(r),
            Self::Test { field, op, value } => {
                let fields: &[&str] = match field.as_str() {
                    "addr" => &["src", "dst"],
                    "addr.src" => &["src"],
                    "addr.dst" => &["dst"],
                    "user" => &["srcuser", "user"],
                    "user.src" => &["srcuser"],
                    "zone" => &["from", "to"],
                    "zone.src" => &["from"],
                    "zone.dst" => &["to"],
                    "port.dst" => &["dport"],
                    "port.src" => &["sport"],
                    "name-of-threatid" => &["threatid"],
                    other => return get(r, other).is_some_and(|v| compare(v, *op, value)),
                };
                let mut hits = fields.iter().filter_map(|f| get(r, f)).map(|v| compare(v, *op, value));
                if matches!(op, Op::NotIn | Op::Different) { hits.all(|h| h) } else { hits.any(|h| h) }
            }
        }
    }
}

fn compare(have: &str, op: Op, want: &str) -> bool {
    let number = |s: &str| s.parse::<f64>().ok();
    let inside = || match (have.parse::<IpAddr>(), want.parse::<vertex_net::Cidr>()) {
        (Ok(ip), Ok(net)) => net.contains(ip),
        _ => have.eq_ignore_ascii_case(want),
    };
    match op {
        Op::Equal => have.eq_ignore_ascii_case(want),
        Op::Different => !have.eq_ignore_ascii_case(want),
        Op::In => inside(),
        Op::NotIn => !inside(),
        Op::Contains => have.to_lowercase().contains(&want.to_lowercase()),
        Op::AtLeast | Op::AtMost => {
            let order = match (number(have), number(want)) {
                (Some(a), Some(b)) => a.total_cmp(&b),
                _ => have.cmp(want),
            };
            if op == Op::AtLeast { order.is_ge() } else { order.is_le() }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_like_a_firewall() {
        let r: Record = vec![
            ("src", "10.1.2.3".into()),
            ("dst", "198.51.100.9".into()),
            ("app", "ssl".into()),
            ("bytes", "1500".into()),
            ("receive_time", "2026/12/22 10:00:00".into()),
        ];
        for (text, expected) in [
            ("", true),
            ("( addr.src in 10.1.0.0/16 ) and ( app eq ssl )", true),
            ("( addr in 198.51.100.9 )", true),
            ("( addr notin 10.0.0.0/8 )", false),
            ("not ( app eq ssl ) or ( bytes geq 1000 )", true),
            ("( bytes geq 1501 )", false),
            ("(receive_time geq '2026/12/22 09:00:00') and (receive_time leq '2026/12/22 09:59:59')", false),
            ("( rule eq x )", false),
        ] {
            assert_eq!(Filter::parse(text).unwrap().accepts(&r), expected, "{text}");
        }
        for (text, expected) in [
            ("( app eq ssl )", true),
            ("( serial eq 000000000101 ) and ( ( app eq ssl ) )", true),
            ("( serial eq 000000000102 ) and ( app eq ssl )", false),
            ("( serial eq 000000000102 ) or ( device_name eq hq-fw-a )", true),
            ("not ( serial eq 000000000102 )", true),
        ] {
            let f = Filter::parse(text).unwrap();
            assert_eq!(f.may_come_from("000000000101", "hq-fw-a"), expected, "{text}");
        }
        for text in ["( app eq", "app is ssl", "( app eq ssl ) ssl", "( app eq 'ssl )"] {
            assert!(Filter::parse(text).is_err(), "{text}");
        }
    }
}
