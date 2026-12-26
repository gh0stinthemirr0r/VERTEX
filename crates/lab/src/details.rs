//! Answers that are asked for while looking for a cause. They follow from the
//! configuration and the troubles of a device, like the main ones.

use crate::answers::{Asked, entry, fields, network};
use crate::machine::{Answer, Fault};
use crate::noise::{hash, key};
use crate::vitals::Trouble;
use std::fmt::Write;
use vertex_engine::{Context, Packet, PolicyView, Stage, Target, trace};
use vertex_estate::{InterfaceKind, ScopeKind, SourceNat};
use vertex_xml::{NodeRef, escape};

/// Groups of the directory that the firewalls read.
const GROUPS: &[&str] = &[
    "lab\\grp-network-admins",
    "lab\\grp-server-admins",
    "lab\\grp-engineering",
    "lab\\grp-contractors",
    "lab\\grp-finance",
    "lab\\grp-operations",
];

fn list(items: &[impl AsRef<str>]) -> String {
    if items.is_empty() {
        "any".into()
    } else {
        items.iter().map(AsRef::as_ref).collect::<Vec<_>>().join(", ")
    }
}

pub(crate) fn when(seconds: f64) -> String {
    let t = jiff::Timestamp::from_second(seconds as i64);
    t.map(|t| t.strftime("%Y/%m/%d %H:%M:%S").to_string()).unwrap_or_default()
}

/// Everything `answers` has no answer for.
pub fn answer(a: &Asked<'_>, words: &[&str], text: &str, command: NodeRef<'_>) -> Answer {
    match words {
        ["request", "content", "upgrade", "info"] => Ok(a.content_releases()),
        ["request", "system", "software", "info"] => Ok(a.software_releases()),
        ["show", "admins", ..] => Ok(format!(
            "<admins>{}</admins>",
            entry(&[("admin", "audit"), ("from", "127.0.0.1"), ("type", "API"), ("session-start", &when(a.now - 4000.0)), ("idle-for", "00:00:02s")])
        )),
        ["show", "commit-locks" | "config-locks", ..] => Ok(format!("<{0}></{0}>", words[1])),
        ["show", "config", "audit", "info"] => Ok((0..4)
            .map(|i| {
                let from = a.now - 86_400.0 * f64::from(i * 9 + 2);
                format!("<entry name=\"{}\">{}</entry>", 214 - i, fields(&[("committed", &when(from)), ("user", ["admin", "netops"][i as usize % 2])]))
            })
            .collect()),
        ["show", "config", "list", "changes", ..] => {
            let one = |[owner, action, place]: [String; 3]| entry(&[("xpath", &place), ("owner", &owner), ("action", &action)]);
            Ok(format!("<journal>{}</journal>", a.machine.journal().into_iter().map(one).collect::<String>()))
        }
        ["show", "dns-proxy", "fqdn", ..] => Ok(entry(&[("name", "updates.example.com"), ("ip", "198.51.100.70"), ("remaining-ttl", "1312")])),
        ["show", "dos-block-table", ..] => Ok(match a.trouble(Trouble::Flood) {
            Some(_) => entry(&[("source", "203.0.113.77"), ("zone", "outside"), ("type", "hw"), ("remaining", "241")]),
            None => String::new(),
        }),
        ["show", "global-protect-gateway", "statistics", ..] => Ok(a.remote_access(false)?),
        ["show", "global-protect-gateway", "gateway", ..] => Ok(a.remote_access(true)?),
        ["show", "high-availability", rest @ ..] => a.pair_details(rest),
        ["show", "lacp", ..] => a.aggregates(),
        ["show", "lldp", ..] => a.neighbours(),
        ["show", "logging-status", ..] => Ok(["traffic", "threat", "system", "config"]
            .iter()
            .enumerate()
            .map(|(i, k)| {
                let n = (a.now / 7.0) as u64 + key(k) % 100_000;
                entry(&[("type", k), ("last-log-created", &when(a.now - 2.0)), ("last-log-fwded", &when(a.now - 3.0 - i as f64)), ("last-seq-num-fwded", &n.to_string()), ("last-seq-num-acked", &(n - 3).to_string()), ("total-fwded", &(n / 3).to_string())])
            })
            .collect()),
        ["show", "routing", "fib", ..] => a.forwarding(),
        ["show", "routing", "path-monitor", ..] => {
            let d = a.machine.derived(a.world)?;
            let monitored = network(&d)?.routers.iter().flat_map(|r| r.static_routes.iter().filter(|s| s.monitored));
            Ok(monitored
                .map(|s| entry(&[("destination", &s.destination.to_string()), ("interface", s.interface.as_deref().unwrap_or_default()), ("path-monitoring-status", "Up"), ("path-monitoring-condition", "any")]))
                .collect())
        }
        ["show", "routing", "summary", ..] => a.routing_summary(),
        ["show", "routing", "protocol", "bgp", "summary", ..] => a.bgp_summary(),
        ["show", "routing", "protocol", "ospf", what @ ("area" | "interface" | "summary"), ..] => a.ospf(what),
        ["show", "running", "nat-policy", ..] => a.translation_rules(),
        ["show", "running", "decryption-policy" | "ssl-decryption-policy", ..] => a.decryption_rules(),
        ["show", "running", "ippool", ..] => a.pools(),
        ["show", "session", "packet-buffer-protection", ..] => {
            let v = a.vitals();
            let state = if v.buffers > 50.0 { "active" } else { "inactive" };
            Ok(fields(&[("enabled", "yes"), ("state", state), ("congestion", &format!("{:.0}", v.buffers)), ("alert-threshold", "50"), ("activate-threshold", "80")]))
        }
        ["show", "running", "resource-monitor", "ingress-backlogs"] => Ok(a.backlogs()),
        ["show", "system", "files", ..] => Ok("/opt/dpfs/var/cores/:\ntotal 4.0K\ndrwxrwxrwx 2 root root 4.0K crashinfo\n\n/var/cores/:\ntotal 4.0K\ndrwxrwxrwx 2 root root 4.0K crashinfo\n".into()),
        ["show", "system", "logdb-quota", ..] => Ok("Quotas:\n              system:  4.00%, 2.914 GB Expiration-period: 0 days\n              config:  4.00%, 2.914 GB Expiration-period: 0 days\n             traffic: 27.00%, 19.67 GB Expiration-period: 0 days\n              threat: 15.00%, 10.93 GB Expiration-period: 0 days\n".into()),
        ["show", "system", "software", "status", ..] => Ok("Slot 1, Role mp\n----------------\nGroup all  running\n    Process mgmtsrvr   running\n    Process devsrvr    running\n    Process logrcvr    running\n    Process useridd    running\n".into()),
        ["show", "system", "setting", "ssl-decrypt", what, ..] => a.decryption_state(what),
        ["show", "user", "group", "list", ..] => Ok(GROUPS.iter().map(|g| format!("{g}\n")).collect::<String>() + &format!("\nTotal: {}\n", GROUPS.len())),
        ["show", "user", "group-mapping", "state", ..] => Ok(format!(
            "Group Mapping(vsys1, type: active-directory): Directory\n    Server : 1\n        10.20.40.10(636)\n            Last Action Time: 2411 secs ago(took 0 secs)\n            Next Action Time: In 1189 secs\n    Number of Groups: {}\n",
            GROUPS.len()
        )),
        ["show", "user", "server-monitor", "state", ..] => Ok(["dc-ad-1", "dc-ad-2"]
            .iter()
            .enumerate()
            .map(|(i, n)| format!("<entry name=\"{n}\">{}</entry>", fields(&[("host", &format!("10.20.40.1{i}")), ("type", "Active Directory"), ("connected", "Connected"), ("num-log-read", &((a.now / 90.0) as u64 % 1_000_000).to_string())])))
            .collect()),
        ["show", "vpn", what @ ("gateway" | "tunnel" | "ike-sa"), ..] => a.vpn(what),
        ["show", "vpn", ..] => Err(Fault::new(17, format!("{text} is unexpected"))),
        ["test", "nat-policy-match", ..] => a.rule_match(command, Stage::Nat),
        ["test", "pbf-policy-match", ..] => a.rule_match(command, Stage::PolicyForwarding),
        _ => Err(Fault::new(17, format!("{} is unexpected", words.last().copied().unwrap_or_default()))),
    }
}

impl Asked<'_> {
    fn content_releases(&self) -> String {
        let current = if self.device.name == "br2-fw" { "8921-9370" } else { "9051-9874" };
        let list = [("9051-9874", 4.0), ("9047-9859", 11.0), ("8921-9370", 111.0)];
        let body = list.iter().map(|(version, age)| {
            let word = |b: bool| if b { "yes" } else { "no" };
            entry(&[
                ("version", version),
                ("app-version", version),
                ("size", "84"),
                ("released-on", &when(self.now - age * 86_400.0)),
                ("downloaded", word(*version <= current)),
                ("current", word(*version == current)),
                ("features", "contents"),
                ("update-type", "Full"),
            ])
        });
        format!(
            "<content-updates last-updated-at=\"{}\">{}</content-updates>",
            when(self.now - 11_000.0),
            body.collect::<String>()
        )
    }

    fn software_releases(&self) -> String {
        let own = self.device.version;
        let line = own.rsplit_once('.').map_or(own, |(l, _)| l);
        let mut all = vec![own.to_owned(), format!("{line}.0")];
        all.dedup();
        let body = all.iter().map(|v| {
            let word = |b: bool| if b { "yes" } else { "no" };
            entry(&[
                ("version", v),
                ("filename", &format!("PanOS_{}-{v}", self.device.family)),
                ("size", "812"),
                ("downloaded", "yes"),
                ("current", word(v == own)),
                ("uploaded", "no"),
            ])
        });
        format!(
            "<sw-updates last-updated-at=\"{}\"><msg/><versions>{}</versions></sw-updates>",
            when(self.now - 90_000.0),
            body.collect::<String>()
        )
    }

    fn remote_access(&self, settings: bool) -> Answer {
        let d = self.machine.derived(self.world)?;
        let gateways = network(&d)?.remote_access.iter().filter(|r| !r.portal);
        let people = self.remote_users().matches("<username>").count().to_string();
        let one = |name: &str| {
            if settings {
                entry(&[
                    ("gateway-name", name),
                    ("tunnel-type", "remote user tunnel"),
                    ("tunnel-name", &format!("{name}-N")),
                    ("max-user", "1000"),
                    ("current-user", &people),
                    ("ip-pool", "10.10.200.1-10.10.203.254"),
                ])
            } else {
                format!(
                    "<Gateway><name>{}</name><CurrentUsers>{people}</CurrentUsers><PreviousUsers>188</PreviousUsers></Gateway>",
                    escape(name)
                )
            }
        };
        Ok(gateways.map(|g| one(&g.name)).collect())
    }

    fn pair_details(&self, words: &[&str]) -> Answer {
        if self.device.peer.is_none() {
            return Ok("<enabled>no</enabled>".into());
        }
        let beats = format!("{:.0}", self.now - self.machine.booted);
        Ok(match words {
            ["link-monitoring", ..] => {
                let watched: String = ["ethernet1/1", "ethernet1/2"]
                    .iter()
                    .map(|n| entry(&[("name", n), ("status", "up")]))
                    .collect();
                format!(
                    "<enabled>yes</enabled><failure-condition>any</failure-condition><groups><entry><name>Uplinks</name><interface>{watched}</interface></entry></groups>"
                )
            }
            ["path-monitoring", ..] => "<enabled>no</enabled>".into(),
            ["transitions", ..] => {
                let role = if self.device.active { "active" } else { "passive" };
                format!(
                    "<transitions>{}</transitions>",
                    fields(&[("non-functional", "1"), ("initial", "1"), (role, "1")])
                )
            }
            ["flap-statistics", ..] => {
                fields(&[("preemptive-hold", "1"), ("max-flaps", "3"), ("flap-count", "0")])
            }
            ["control-link", ..] => {
                let backup = if self.device.name.starts_with("dc1") {
                    ""
                } else {
                    "<conn-ha1-backup><conn-status>up</conn-status></conn-ha1-backup>"
                };
                format!(
                    "<conn-ha1><conn-status>up</conn-status></conn-ha1>{backup}{}",
                    fields(&[
                        ("heartbeats-sent", &beats),
                        ("heartbeats-received", &beats),
                        ("heartbeats-lost", "0")
                    ])
                )
            }
            ["state-synchronization", ..] => fields(&[
                ("enabled", "yes"),
                ("state-synchronization", "Complete"),
                ("transport", "ethernet"),
                ("messages-sent", &beats),
                ("messages-errors", "0"),
            ]),
            other => {
                return Err(Fault::new(
                    17,
                    format!("{} is unexpected", other.last().copied().unwrap_or("high-availability")),
                ));
            }
        })
    }

    fn aggregates(&self) -> Answer {
        let d = self.machine.derived(self.world)?;
        let net = network(&d)?;
        let mut out = String::new();
        for g in net.interfaces.iter().filter(|i| i.kind == InterfaceKind::Aggregate) {
            let members = net.interfaces.iter().filter(|i| i.aggregate.as_ref() == Some(&g.name));
            let body: String = members
                .map(|m| {
                    entry(&[
                        ("interface", &m.name),
                        ("lacp-state", "Selected"),
                        ("bndl", "yes"),
                        ("rx-state", "Current"),
                        ("mux-state", "Tx_Rx"),
                        ("partner-system", "02:aa:10:00:00:01"),
                    ])
                })
                .collect();
            let _ = write!(
                out,
                "<group><name>{}</name><status>up</status><mode>active</mode><members>{body}</members></group>",
                escape(&g.name)
            );
        }
        Ok(out)
    }

    fn neighbours(&self) -> Answer {
        let d = self.machine.derived(self.world)?;
        let ports = network(&d)?.interfaces.iter().filter(|i| i.kind == InterfaceKind::Ethernet);
        Ok(ports
            .take(4)
            .enumerate()
            .map(|(n, i)| {
                let port = format!("Ethernet1/{}", 11 + n);
                format!(
                    "<entry name=\"{}\">{}</entry>",
                    escape(&i.name),
                    fields(&[
                        (
                            "system-name",
                            &format!(
                                "{}-sw-{}",
                                self.device.name.split('-').next().unwrap_or("lab"),
                                n % 2 + 1
                            )
                        ),
                        ("port-id", &port),
                        ("port-description", self.device.name)
                    ])
                )
            })
            .collect())
    }

    fn forwarding(&self) -> Answer {
        let routes = self.routes()?;
        let doc = vertex_xml::Doc::parse(format!("<r>{routes}</r>").as_bytes())
            .map_err(|e| Fault::new(13, e.to_string()))?;
        let mut out = String::new();
        for (n, r) in doc.root().entries().enumerate() {
            let at = |t: &str| r.text_at(t).unwrap_or_default();
            out.push_str(&entry(&[
                ("id", &(n + 1).to_string()),
                ("dst", at("destination")),
                ("interface", at("interface")),
                ("nh_type", "0"),
                ("flags", "ug"),
                ("nexthop", at("nexthop")),
                ("mtu", "1500"),
            ]));
        }
        Ok(format!(
            "<dp>s1dp0</dp><total>1</total><fibs><entry><id>1</id><vr>default</vr><max>32768</max><type>IP Unicast</type><entries>{out}</entries></entry></fibs>"
        ))
    }

    fn routing_summary(&self) -> Answer {
        let routes = self.routes()?;
        let count = |flag: &str| routes.matches(&format!("<flags>A {flag}")).count().to_string();
        let total = routes.matches("<entry>").count().to_string();
        Ok(format!(
            "<entry name=\"default\">{}<All-Routes>{}</All-Routes></entry>",
            fields(&[("state", "Active")]),
            fields(&[
                ("total", &total),
                ("active", &routes.matches("<flags>A ").count().to_string()),
                ("connect", &count("C")),
                ("static", &count("S")),
                ("bgp", &count("B")),
                ("ospf", &count("O"))
            ])
        ))
    }

    fn bgp_summary(&self) -> Answer {
        let d = self.machine.derived(self.world)?;
        let mut out = String::new();
        for r in network(&d)?.routers.iter().filter(|r| !r.bgp.peers.is_empty()) {
            let down = r.bgp.peers.iter().filter(|p| self.unstable(&p.name)).count();
            let up = r.bgp.peers.len() - down;
            let _ = write!(
                out,
                "<entry vr=\"{}\">{}</entry>",
                escape(&r.name.0),
                fields(&[
                    ("router-id", r.bgp.router_id.as_deref().unwrap_or_default()),
                    ("local-as", r.bgp.local_as.as_deref().unwrap_or_default()),
                    ("peers", &r.bgp.peers.len().to_string()),
                    ("peers-established", &up.to_string()),
                    ("peers-down", &down.to_string())
                ])
            );
        }
        Ok(out)
    }

    fn ospf(&self, what: &str) -> Answer {
        let d = self.machine.derived(self.world)?;
        let mut out = String::new();
        for r in &network(&d)?.routers {
            for (area, interfaces) in &r.ospf.areas {
                match what {
                    "interface" => {
                        for i in interfaces {
                            out.push_str(&entry(&[
                                ("virtual-router", &r.name.0),
                                ("interface-name", i),
                                ("area", area),
                                ("status", "enabled"),
                                ("type", "broadcast"),
                                ("hello", "10"),
                                ("dead", "40"),
                                ("mtu", "1500"),
                            ]));
                        }
                    }
                    "area" => out.push_str(&entry(&[
                        ("virtual-router", &r.name.0),
                        ("area-id", area),
                        ("area-type", "normal"),
                        ("spf-runs", "41"),
                        ("interfaces", &interfaces.len().to_string()),
                    ])),
                    _ => out.push_str(&entry(&[
                        ("virtual-router", &r.name.0),
                        ("router-id", r.ospf.router_id.as_deref().unwrap_or_default()),
                        ("area-count", &r.ospf.areas.len().to_string()),
                    ])),
                }
            }
        }
        Ok(out)
    }

    fn translation_rules(&self) -> Answer {
        let d = self.machine.derived(self.world)?;
        let mut out = String::new();
        for s in &d.estate.scopes {
            for r in [&s.pre, &s.local, &s.post].into_iter().flat_map(|b| &b.nat).filter(|r| !r.meta.disabled)
            {
                let _ = write!(
                    out,
                    "\"{}\" {{\n        nat-type ipv4;\n        from [ {} ];\n        source [ {} ];\n        to {};\n        destination [ {} ];\n        service {};\n}}\n",
                    r.meta.name.0,
                    list(&r.from),
                    list(&r.source),
                    list(&r.to),
                    list(&r.destination),
                    r.service
                );
            }
        }
        Ok(out)
    }

    fn decryption_rules(&self) -> Answer {
        let d = self.machine.derived(self.world)?;
        let mut out = String::new();
        for s in &d.estate.scopes {
            for r in [&s.pre, &s.local, &s.post]
                .into_iter()
                .flat_map(|b| &b.decryption)
                .filter(|r| !r.meta.disabled)
            {
                let _ = write!(
                    out,
                    "\"{}\" {{\n        from [ {} ];\n        source [ {} ];\n        to [ {} ];\n        destination [ {} ];\n        category [ {} ];\n        action {};\n}}\n",
                    r.meta.name.0,
                    list(&r.on.from),
                    list(&r.on.source),
                    list(&r.on.to),
                    list(&r.on.destination),
                    list(&r.on.categories),
                    if r.decrypt { "decrypt" } else { "no-decrypt" }
                );
            }
        }
        Ok(out)
    }

    fn pools(&self) -> Answer {
        let d = self.machine.derived(self.world)?;
        let mut out = String::from(
            "VSYS 1 has pools as follows:\nRule                        Type           Used         Available  Mem Size   Ratio\n",
        );
        let busy = self.vitals().sessions;
        for s in &d.estate.scopes {
            for r in [&s.pre, &s.local, &s.post]
                .into_iter()
                .flat_map(|b| &b.nat)
                .filter(|r| !matches!(r.source_nat, SourceNat::None))
            {
                let used = (busy * 0.4) as u64 % 60_000;
                let _ = writeln!(
                    out,
                    "{:<27} {:<14} {used:<12} {:<10} 105736     2.0",
                    r.meta.name.0,
                    "Dynamic IP/Port",
                    129_024 - used
                );
            }
        }
        Ok(out)
    }

    fn backlogs(&self) -> String {
        let v = self.vitals();
        let mut out = format!(
            "-- SLOT:s1, DP:dp0 --\nUSAGE - ATOMIC: {:.0}% TOTAL: {:.0}%\n\nTOP SESSIONS:\nSESS-ID      PCT  GRP-ID    COUNT\n",
            v.descriptors,
            v.descriptors * 0.4
        );
        if v.buffers > 20.0 {
            for i in 0..3u64 {
                let _ = writeln!(
                    out,
                    "{:<10} {:>4}%  {:<8} {:>6}",
                    100_000 + hash(&[key(self.device.name), i]) % 800_000,
                    9 - i * 2,
                    7,
                    410 / (i + 1)
                );
            }
        }
        out
    }

    fn decryption_state(&self, what: &str) -> Answer {
        Ok(match what {
            "exclude-cache" => "VSYS   SERVER                             APP              TIMEOUT    REASON\n1      198.51.100.41:443                  ssl              39214      SSL_CLIENT_CERT\n".into(),
            "certificate" => "<certificates><global_trusted/><global_untrusted/><ssl-decryption-certificate><forward-trust>Decrypt-CA</forward-trust><forward-untrust>Decrypt-Untrusted</forward-untrust></ssl-decryption-certificate></certificates>".into(),
            _ => fields(&[("proxy-enabled", "yes"), ("use-mp-sess-cache", "yes"), ("notify-user", "no"), ("block-timeout", "no"), ("tls-sessions", &format!("{:.0}", self.vitals().sessions * 0.11))]),
        })
    }

    fn vpn(&self, what: &str) -> Answer {
        let d = self.machine.derived(self.world)?;
        let net = network(&d)?;
        let mut out = String::new();
        if what == "tunnel" {
            for (n, t) in net.ipsec_tunnels.iter().enumerate() {
                out.push_str(&entry(&[
                    ("id", &(n + 1).to_string()),
                    ("name", &t.name),
                    ("gw", t.gateway.as_deref().unwrap_or_default()),
                    ("TSi_ip", "0.0.0.0"),
                    ("TSr_ip", "0.0.0.0"),
                    ("proto", "ESP"),
                    ("lifetime", "3600"),
                ]));
            }
            return Ok(out);
        }
        for (n, g) in net.ike_gateways.iter().enumerate() {
            let peer = g.peer.as_deref().unwrap_or_default();
            let down = net
                .ipsec_tunnels
                .iter()
                .any(|t| t.gateway.as_ref() == Some(&g.name) && t.name.as_ref() == "Branch-2")
                && self.branch_is_away();
            if what == "gateway" {
                out.push_str(&entry(&[
                    ("id", &(n + 1).to_string()),
                    ("name", &g.name),
                    ("peer-address", peer),
                    ("version", g.version.as_deref().unwrap_or("ikev1")),
                    ("interface", g.interface.as_deref().unwrap_or_default()),
                ]));
            } else if !down {
                out.push_str(&entry(&[
                    ("gwid", &(n + 1).to_string()),
                    ("name", &g.name),
                    ("peer", peer),
                    ("role", "Init"),
                    ("algo", "PSK/DH20/A256/SHA384"),
                    ("created", &when(self.now - 9000.0)),
                    ("expires", &when(self.now + 19_800.0)),
                ]));
            } else {
                let _ = write!(
                    out,
                    "<entry><name>{}</name><note>IKE gateway {} not found: no IKE SA</note></entry>",
                    escape(&g.name),
                    escape(&g.name)
                );
            }
        }
        Ok(out)
    }

    /// The NAT or forwarding rule for a session.
    fn rule_match(&self, command: NodeRef<'_>, stage: Stage) -> Answer {
        let d = self.machine.derived(self.world)?;
        let test = command.children().next().unwrap_or(command);
        let text = |tag: &str| test.text_at(tag).filter(|t| !t.is_empty()).map(str::to_owned);
        let ip = |tag: &str| {
            text(tag).and_then(|t| t.parse().ok()).ok_or_else(|| Fault::new(17, format!("{tag} is missing")))
        };
        let packet = Packet {
            source: ip("source")?,
            destination: ip("destination")?,
            protocol: text("protocol").and_then(|p| p.parse().ok()).unwrap_or(6),
            port: text("destination-port").and_then(|p| p.parse().ok()).unwrap_or(0),
            application: text("application"),
            user: text("source-user"),
            category: None,
            from: text("from"),
            to: text("to"),
        };
        let vsys = d.estate.scopes.iter().find(|s| s.kind == ScopeKind::Vsys);
        let view = vsys.and_then(|s| PolicyView::new(&d.estate, &Target::Scope(s.id)));
        let view = view.ok_or_else(|| Fault::new(17, "no policy"))?;
        let found = trace(&view, &Context::default(), None, &packet);
        let rule = found.steps.iter().find(|s| s.stage == stage).and_then(|s| s.rule.as_ref());
        Ok(match rule {
            // The API answers this one the way the console prints it.
            Some(r) if stage == Stage::PolicyForwarding => {
                escape(&format!("\n\"{}; index: 1\" {{\n        action Forward;\n}}\n", r.name)).into_owned()
            }
            Some(r) => format!("<rules><entry>{}</entry></rules>", escape(&r.name)),
            None => "<msg><line>Server returned no matching rule</line></msg>".into(),
        })
    }
}
