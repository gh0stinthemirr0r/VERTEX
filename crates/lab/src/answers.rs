//! Answers to operational commands, in the shape a device gives them.

use crate::machine::{Answer, Derived, Fault, Machine, World};
use crate::noise::{hash, key, pick, unit};
use crate::traffic::sample;
use crate::vitals::{Trouble, Vitals, interface_rate, since, vitals};
use crate::world::{self, Device};
use std::fmt::Write;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::atomic::Ordering;
use vertex_engine::{Context, Packet, PolicyView, Target, trace};
use vertex_estate::{Interface, InterfaceKind, InterfaceMode, Network, NextHop, ScopeKind};
use vertex_net::Cidr;
use vertex_xml::{NodeRef, escape};

/// `(tag, value)` pairs as elements.
pub(crate) fn fields(pairs: &[(&str, &str)]) -> String {
    let mut out = String::new();
    for (k, v) in pairs {
        let _ = write!(out, "<{k}>{}</{k}>", escape(v));
    }
    out
}

pub(crate) fn entry(pairs: &[(&str, &str)]) -> String {
    format!("<entry>{}</entry>", fields(pairs))
}

/// Tags from the root down to where the command branches or ends.
fn outline(command: NodeRef<'_>) -> (Vec<String>, NodeRef<'_>) {
    let mut path = vec![command.tag().to_owned()];
    let mut n = command;
    loop {
        let mut children = n.children();
        match (children.next(), children.next()) {
            (Some(only), None) if only.tag() != "entry" => {
                path.push(only.tag().to_owned());
                n = only;
            }
            _ => return (path, n),
        }
    }
}

pub(crate) struct Asked<'a> {
    pub machine: &'a Machine,
    pub device: &'static Device,
    pub world: &'a World,
    pub now: f64,
}

/// Runs an operational command and returns what goes inside `<result>`.
pub fn operate(machine: &Machine, world: &World, command: NodeRef<'_>, now: f64) -> Answer {
    let a = Asked { machine, device: machine.device, world, now };
    let (path, last) = outline(command);
    let words: Vec<&str> = path.iter().map(String::as_str).collect();
    let text = last.text().trim();
    match words.as_slice() {
        ["show", "system", "info"] => Ok(a.system_info()),
        ["show", "clock"] => Ok(jiff::Timestamp::from_second(now as i64)
            .map(|t| t.strftime("%a %b %e %H:%M:%S UTC %Y").to_string())
            .unwrap_or_default()),
        ["show", "ntp"] => Ok(a.time_servers()),
        ["show", "panorama-status"] => Ok(a.panorama_status()),
        ["check", "pending-changes"] => Ok(if machine.pending() { "yes" } else { "no" }.into()),
        ["show", "system", "resources", ..] => Ok(a.top()),
        ["show", "system", "disk-space", ..] => Ok(a.disks()),
        ["show", "system", "environmentals", ..] => Ok(a.sensors()),
        ["show", "high-availability", "state" | "all", ..] => a.high_availability(),
        ["show", "session", "info"] => Ok(a.session_info()),
        ["show", "session", "meter"] => {
            Ok(fields(&[("vsys", "1"), ("current", &format!("{:.0}", a.vitals().sessions))]))
        }
        ["show", "session", "id"] => a.sessions(Some(text), last),
        ["show", "session", "all", ..] => a.sessions(None, command),
        ["show", "running", "resource-monitor", rest @ ..] if rest.first() != Some(&"ingress-backlogs") => {
            Ok(a.resource_monitor(command))
        }
        ["show", "interface"] => a.interfaces(text),
        ["show", "counter", "interface"] => a.interface_counters(),
        ["show", "counter", "global", ..] => Ok(a.global_counters(command)),
        ["show", "arp"] => a.arp(),
        ["show", "routing", "route", ..] => a.routes(),
        ["show", "routing", "protocol", "bgp", "peer", ..] => a.bgp_peers(),
        ["show", "routing", "protocol", "bgp", table @ ("loc-rib" | "rib-in" | "rib-out"), ..] => {
            a.bgp_routes(table)
        }
        ["show", "routing", "protocol", "ospf", "neighbor", ..] => a.ospf_neighbours(),
        ["show", "routing", "protocol", "ospf", "dumplsdb", ..] => a.ospf_database(),
        ["show", "vpn", "flow", ..] => a.tunnels(true),
        ["show", "vpn", "ipsec-sa", ..] => a.tunnels(false),
        ["show", "global-protect-gateway", "current-user", ..] => Ok(a.remote_users()),
        ["show", "user", "ip-user-mapping", ..] => a.user_mappings(),
        ["show", "user", "user-id-agent", ..] => Ok(a.user_agents()),
        ["show", "rule-hit-count", ..] => a.rule_hits(command),
        ["show", "object", "dynamic-address-group", ..] => Ok(a.dynamic_groups()),
        ["show", "jobs", "id"] => {
            let job = text.parse().ok().map(|id| machine.jobs(Some(id), now)).filter(|j| !j.is_empty());
            job.ok_or_else(|| Fault::new(17, format!("job {text} not found")))
        }
        ["show", "jobs", ..] => Ok(machine.jobs(None, now)),
        ["show", "config", "running" | "candidate", ..] => Ok(machine.own()),
        ["show", "config", "effective-running-config" | "merged", ..] => Ok(machine.running()),
        ["show", "config", "pushed-shared-policy", ..] => match machine.pushed() {
            Some(p) => Ok(format!("<policy>{p}</policy>")),
            None => Err(Fault::new(17, "No panorama pushed policy")),
        },
        ["show", "devices", ..] if machine.is_panorama() => Ok(a.managed()),
        ["show", "devicegroups", ..] if machine.is_panorama() => Ok(a.device_groups()),
        ["request", "license", "info"] => Ok(a.licences()),
        ["request", "system", "external-list", "show", "type", "ip", "name"] => Ok(external_list(text)),
        ["request", "system", "fqdn", "show", ..] => {
            Ok("<entry name=\"updates.example.com\"><ip>198.51.100.70</ip></entry>".into())
        }
        ["test", "security-policy-match", ..] => a.policy_match(command),
        ["test", "routing", "fib-lookup", ..] => a.route_lookup(command),
        ["request", "high-availability", "state", "suspend" | "functional", ..] => {
            Ok("Successfully changed HA state".into())
        }
        ["clear", "session", ..] => Ok("sessions cleared".into()),
        ["load", "config", "from"] if text == "running-config.xml" => {
            machine.revert();
            Ok("Config loaded from running-config.xml".into())
        }
        _ => crate::details::answer(&a, &words, text, command),
    }
}

/// Members of the lists the policy refers to.
fn external_list(name: &str) -> String {
    let (first, count) = match name {
        "Blocklist" => (200u8, 24u8),
        "panw-known-ip-list" => (224, 20),
        "panw-highrisk-ip-list" => (244, 8),
        _ => (252, 2),
    };
    let members: String = (0..count).map(|i| format!("<member>203.0.113.{}</member>", first + i)).collect();
    format!(
        "<external-list><name>{}</name><type>ip</type><total-valid>{count}</total-valid><total-ignored>0</total-ignored><valid-members>{members}</valid-members></external-list>",
        escape(name)
    )
}

fn uptime(seconds: f64) -> String {
    let s = seconds.max(0.0) as u64;
    format!("{} days, {}:{:02}:{:02}", s / 86_400, s / 3600 % 24, s / 60 % 60, s % 60)
}

fn mac(parts: &[u64]) -> String {
    let h = hash(parts).to_be_bytes();
    // Locally administered, so it belongs to no manufacturer.
    format!("02:{:02x}:{:02x}:{:02x}:{:02x}:{:02x}", h[0], h[1], h[2], h[3], h[4])
}

pub(crate) fn network(d: &Derived) -> Result<&Network, Fault> {
    d.estate.networks.first().ok_or_else(|| Fault::new(17, "no network"))
}

fn host_of(net: Cidr, n: u32) -> Option<Ipv4Addr> {
    match net.first() {
        IpAddr::V4(base) => Some(Ipv4Addr::from(u32::from(base) + n)),
        IpAddr::V6(_) => None,
    }
}

impl Asked<'_> {
    pub fn vitals(&self) -> Vitals {
        vitals(self.device, self.now, &self.world.troubles.read())
    }

    /// Whether the tunnel to the second branch cannot come up.
    pub fn branch_is_away(&self) -> bool {
        self.trouble(Trouble::TunnelDown).is_some() || self.world.cut_off("br2-fw")
    }

    pub fn trouble(&self, t: Trouble) -> Option<f64> {
        since(&self.world.troubles.read(), self.device.name, t, self.now)
    }

    // -------------------------------------------------------------- system ---

    fn system_info(&self) -> String {
        let d = self.device;
        // One firewall has not fetched content for a while.
        let (apps, age) = if d.name == "br2-fw" { ("8921-9370", 111.0) } else { ("9051-9874", 4.0) };
        let date = crate::details::when(self.now - age * 86_400.0);
        let date = date.split(' ').next().unwrap_or_default();
        let up = uptime(self.now - self.machine.booted);

        let mut body = fields(&[
            ("hostname", d.name),
            ("ip-address", d.management),
            ("netmask", "255.255.255.0"),
            ("mac-address", &mac(&[key(d.serial), 0])),
            (
                "time",
                &jiff::Timestamp::from_second(self.now as i64)
                    .map(|t| t.strftime("%a %b %e %H:%M:%S %Y").to_string())
                    .unwrap_or_default(),
            ),
            ("uptime", &up),
            ("devicename", d.name),
            ("family", d.family),
            ("model", d.model),
            ("serial", d.serial),
            ("sw-version", d.version),
            ("app-version", apps),
            ("app-release-date", date),
            ("threat-version", apps),
            ("threat-release-date", date),
            ("av-version", "5384-5910"),
            ("wildfire-version", "1032118-1038410"),
            ("url-filtering-version", "20261222.20114"),
            ("multi-vsys", "off"),
            ("operational-mode", "normal"),
            ("advanced-routing", "off"),
            ("device-certificate-status", "Valid"),
        ]);
        if self.world.declared.load(Ordering::Relaxed) {
            body += "<vertex-lab>yes</vertex-lab>";
        }
        format!("<system>{body}</system>")
    }

    fn time_servers(&self) -> String {
        let one = |n: u8, name: &str, used: bool| {
            let status = if used { "synched" } else { "available" };
            format!(
                "<ntp-server-{n}>{}</ntp-server-{n}>",
                fields(&[
                    ("status", status),
                    ("authentication-type", "none"),
                    ("reachable", "yes"),
                    ("name", name)
                ])
            )
        };
        format!(
            "<synched>10.20.40.13</synched>{}{}",
            one(1, "10.20.40.13", true),
            one(2, "10.30.40.13", false)
        )
    }

    fn panorama_status(&self) -> String {
        if self.device.group.is_none() {
            return String::new();
        }
        format!(
            "\nPanorama Server 1 : {}\n    Connected     : yes\n    HA state      : disconnected\n",
            world::PANORAMA.management
        )
    }

    fn top(&self) -> String {
        let v = self.vitals();
        let total = 7_936.0 + 8_192.0 * f64::from(self.device.cores / 8);
        let used = total * v.memory / 100.0;
        let cache = total * 0.12;
        let user = v.management * 0.72;
        let system = v.management - user;
        let mut out = format!(
            "top - {} up {},  1 user,  load average: {:.2}, {:.2}, {:.2}\nTasks: 214 total,   2 running, 212 sleeping,   0 stopped,   0 zombie\n%Cpu(s): {user:4.1} us, {system:4.1} sy,  0.0 ni, {:4.1} id,  0.0 wa,  0.0 hi,  0.0 si,  0.0 st\nMiB Mem : {total:8.1} total, {:8.1} free, {used:8.1} used, {cache:8.1} buff/cache\nMiB Swap: {:8.1} total, {:8.1} free, {:8.1} used. {:8.1} avail Mem\n\n    PID USER      PR  NI    VIRT    RES    SHR S  %CPU  %MEM     TIME+ COMMAND\n",
            jiff::Timestamp::from_second(self.now as i64)
                .map(|t| t.strftime("%H:%M:%S").to_string())
                .unwrap_or_default(),
            uptime(self.now - self.machine.booted).rsplit_once(':').map_or("", |(a, _)| a),
            v.management / 24.0,
            v.management / 27.0,
            v.management / 29.0,
            100.0 - v.management,
            total - used - cache,
            4_095.9,
            4_095.9 * (1.0 - v.swap / 100.0),
            4_095.9 * v.swap / 100.0,
            total - used,
        );
        let grown = (v.memory - self.device.memory).max(0.0);
        for (i, (name, cpu, memory)) in [
            ("mgmtsrvr", 0.31, 9.0 + grown),
            ("logrcvr", 0.2, 3.1),
            ("devsrvr", 0.14, 4.4),
            ("useridd", 0.1, 2.0),
            ("configd", 0.07, 5.2),
            ("routed", 0.05, 0.9),
        ]
        .iter()
        .enumerate()
        {
            let _ = writeln!(
                out,
                "{:7} {:8} 20   0 {:7} {:6} {:6} S {:5.1} {memory:5.1} {:4}:{:02}.{:02} {name}",
                3200 + i * 37,
                if i == 1 { "root" } else { "" },
                (memory * 90_000.0) as u64,
                (memory * 21_000.0) as u64,
                14_200 + i * 400,
                v.management * cpu,
                400 + i * 61,
                i * 7 % 60,
                i * 13 % 100,
            );
        }
        out
    }

    fn disks(&self) -> String {
        let used = 38.0 + 30.0 * unit(&[key(self.device.name), 71]);
        let logs = 61.0 + 25.0 * unit(&[key(self.device.name), 72]);
        format!(
            "Filesystem      Size  Used Avail Use% Mounted on\n/dev/root       6.9G  {:.1}G  2.9G  {used:.0}% /\nnone             16G   84K   16G   1% /dev\n/dev/sda5        16G  5.1G  9.7G  35% /opt/pancfg\n/dev/sda6       7.9G  4.4G  3.2G  58% /opt/panrepo\n/dev/sda8        92G   {:.0}G   21G  {logs:.0}% /opt/panlogs\n",
            6.9 * used / 100.0,
            92.0 * logs / 100.0
        )
    }

    fn sensors(&self) -> String {
        if matches!(self.device.family, "vm" | "pc") {
            return String::new();
        }
        let warm =
            |n: u64, base: f64| base + 3.0 * unit(&[key(self.device.name), n, (self.now / 60.0) as u64]);
        let thermal: String = [
            ("Temperature near processor", 41.0),
            ("Temperature near switch", 37.0),
            ("Inlet temperature", 24.0),
        ]
        .iter()
        .enumerate()
        .map(|(i, (name, base))| {
            entry(&[
                ("slot", "1"),
                ("description", name),
                ("min", "0.0"),
                ("max", "70.0"),
                ("alarm", "False"),
                ("DegreesC", &format!("{:.1}", warm(i as u64, *base))),
            ])
        })
        .collect();
        let fans: String = (1..=2)
            .map(|i| {
                entry(&[
                    ("slot", "1"),
                    ("description", &format!("Fan #{i} RPM")),
                    ("min", "2500"),
                    ("alarm", "False"),
                    ("RPMs", &format!("{:.0}", 5200.0 + 60.0 * warm(10 + i, 0.0))),
                ])
            })
            .collect();
        let supply: String = (1..=2)
            .map(|i| {
                let there = !(self.device.name == "dc2-fw" && i == 2);
                let state = if there { "True" } else { "False" };
                entry(&[
                    ("slot", "1"),
                    ("description", &format!("Power Supply #{i}")),
                    ("alarm", if there { "False" } else { "True" }),
                    ("Inserted", state),
                ])
            })
            .collect();
        format!(
            "<thermal><Slot1>{thermal}</Slot1></thermal><fan><Slot1>{fans}</Slot1></fan><power-supply><Slot1>{supply}</Slot1></power-supply>"
        )
    }

    fn high_availability(&self) -> Answer {
        let Some(peer) = self.device.peer.and_then(world::device) else {
            return Ok("<enabled>no</enabled>".into());
        };
        let word = |active: bool| if active { "active" } else { "passive" };
        let started = (self.now - self.machine.booted).min(41.0 * 86_400.0);
        let split = self.trouble(Trouble::OutOfSync).is_some()
            || since(&self.world.troubles.read(), peer.name, Trouble::OutOfSync, self.now).is_some();
        let link = |tag: &str, up: bool| {
            format!(
                "<{tag}><conn-status>{}</conn-status><conn-primary>yes</conn-primary></{tag}>",
                if up { "up" } else { "down" }
            )
        };
        let backup = self.device.name.starts_with("dc1");
        let watched: String =
            ["ethernet1/1", "ethernet1/2"].iter().map(|i| entry(&[("status", "up"), ("name", i)])).collect();
        Ok(format!(
            "<enabled>yes</enabled><group><mode>Active-Passive</mode><local-info><state>{}</state><state-duration>{started:.0}</state-duration><state-reason>User requested</state-reason><priority>{}</priority><preemptive>no</preemptive><mgmt-ip>{}/24</mgmt-ip><state-sync>Complete</state-sync></local-info><peer-info>{}{}{}<conn-status>up</conn-status><state>{}</state><priority>{}</priority><mgmt-ip>{}/24</mgmt-ip></peer-info><link-monitoring><enabled>yes</enabled><groups><entry><name>Uplinks</name><enabled>yes</enabled><interface>{watched}</interface></entry></groups></link-monitoring><running-sync>{}</running-sync><running-sync-enabled>yes</running-sync-enabled></group>",
            word(self.device.active),
            if self.device.active { 90 } else { 110 },
            self.device.management,
            link("conn-ha1", true),
            link("conn-ha1-backup", !backup),
            link("conn-ha2", true),
            word(peer.active),
            if peer.active { 90 } else { 110 },
            peer.management,
            if split { "not synchronized" } else { "synchronized" },
        ))
    }

    fn licences(&self) -> String {
        let day = |days: i64| {
            jiff::Timestamp::from_second(self.now as i64 + days * 86_400)
                .map(|t| t.strftime("%B %d, %Y").to_string())
                .unwrap_or_default()
        };
        // The second data centre renews late.
        let threat = if self.device.name == "dc2-fw" { 19 } else { 412 };
        let list: &[(&str, &str, i64)] = &[
            ("Advanced Threat Prevention", "Threat prevention with inline analysis", threat),
            ("Advanced URL Filtering", "Web address categories", threat),
            ("Advanced WildFire License", "File analysis", 412),
            ("DNS Security", "Domain analysis", 412),
            ("GlobalProtect Gateway", "Host information checks", 233),
            ("Premium", "24 x 7 support", 412),
            ("SD WAN", "Path selection", -37),
        ];
        let mut out = String::from("<licenses>");
        for (feature, description, days) in list {
            if *feature == "SD WAN" && self.device.name != "br1-fw"
                || *feature == "GlobalProtect Gateway" && !self.device.name.starts_with("hq")
            {
                continue;
            }
            let expired = if *days < 0 { "yes" } else { "no" };
            out.push_str(&entry(&[
                ("feature", feature),
                ("description", description),
                ("serial", self.device.serial),
                ("issued", &day(-300)),
                ("expires", &day(*days)),
                ("expired", expired),
            ]));
        }
        out + "</licenses>"
    }

    // ---------------------------------------------------------- data plane ---

    fn session_info(&self) -> String {
        let v = self.vitals();
        let share = |s: f64| format!("{:.0}", v.sessions * s);
        // A counter: it grows by what is usual, not by what is on just now.
        let usual = if self.device.active { self.device.sessions / 40.0 } else { 0.0 };
        let flood = self.trouble(Trouble::Flood).unwrap_or(0.0) * 61_000.0;
        let installed = usual * (self.now - self.machine.booted) + flood;
        fields(&[
            ("num-max", &self.device.max_sessions.to_string()),
            ("num-active", &share(1.0)),
            ("num-tcp", &share(0.71)),
            ("num-udp", &share(0.27)),
            ("num-icmp", &share(0.02)),
            ("num-installed", &format!("{installed:.0}")),
            ("cps", &format!("{:.0}", v.per_second)),
            ("pps", &format!("{:.0}", v.packets)),
            ("kbps", &format!("{:.0}", v.megabits * 1000.0)),
        ])
    }

    fn resource_monitor(&self, command: NodeRef<'_>) -> String {
        let (period, step, longest) =
            [("second", 1.0, 60), ("minute", 60.0, 60), ("hour", 3600.0, 24), ("day", 86_400.0, 7)]
                .into_iter()
                .find(|(p, ..)| command.descend().any(|n| n.tag() == *p))
                .unwrap_or(("minute", 60.0, 60));
        let count = command
            .descend()
            .find(|n| n.tag() == "last")
            .and_then(|n| n.text().parse().ok())
            .unwrap_or(longest)
            .clamp(1, longest);
        let history: Vec<Vitals> = {
            let troubles = self.world.troubles.read();
            (0..count).map(|i| vitals(self.device, self.now - f64::from(i) * step, &troubles)).collect()
        };
        let line = |f: &dyn Fn(&Vitals) -> f64| -> String {
            history.iter().map(|v| format!("{:.0}", f(v))).collect::<Vec<_>>().join(",")
        };
        let cores: String = (0..self.device.cores as usize)
            .map(|c| {
                entry(&[
                    ("coreid", &c.to_string()),
                    ("value", &line(&|v| v.cores.get(c).copied().unwrap_or(0.0))),
                ])
            })
            .collect();
        let max = self.device.max_sessions.max(1) as f64;
        let resource = |name: &str, value: String| entry(&[("name", name), ("value", &value)]);
        let resources = [
            resource("session", line(&|v| 100.0 * v.sessions / max)),
            resource("packet buffer", line(&|v| v.buffers)),
            resource("packet descriptor", line(&|v| v.descriptors * 0.4)),
            resource("packet descriptor (on-chip)", line(&|v| v.descriptors)),
        ];
        format!(
            "<resource-monitor><data-processors><s1dp0><{period}><cpu-load-average>{cores}</cpu-load-average><resource-utilization>{}</resource-utilization></{period}></s1dp0></data-processors></resource-monitor>",
            resources.concat()
        )
    }

    fn global_counters(&self, command: NodeRef<'_>) -> String {
        let filter = command.descend().find(|n| n.tag() == "filter");
        let wanted = |tag: &str, value: &str| filter.and_then(|f| f.text_at(tag)).is_none_or(|w| w == value);
        let v = self.vitals();
        let flood = self.trouble(Trouble::Flood).map_or(0.0, |_| 1.0);
        let list: &[(&str, &str, &str, &str, f64, &str)] = &[
            (
                "flow_policy_deny",
                "flow",
                "session",
                "drop",
                v.per_second * 0.03,
                "Session setup: denied by policy",
            ),
            (
                "flow_tcp_non_syn_drop",
                "flow",
                "session",
                "drop",
                v.per_second * 0.006,
                "Packets dropped: non-SYN TCP without session match",
            ),
            ("flow_fwd_l3_noarp", "flow", "forward", "drop", 0.4, "Packets dropped: no ARP"),
            ("flow_fwd_l3_ttl_zero", "flow", "forward", "drop", 0.1, "Packets dropped: IP TTL reaches zero"),
            (
                "tcp_drop_out_of_wnd",
                "tcp",
                "resource",
                "drop",
                v.packets * 1e-5,
                "out-of-window packets dropped",
            ),
            ("ctd_pkt_slowpath", "ctd", "pktproc", "info", v.packets * 0.2, "Packets processed by slowpath"),
            (
                "flow_dos_syncookie_not_tcp_syn_ack",
                "flow",
                "dos",
                "drop",
                flood * 41_000.0,
                "Packets dropped: SYN cookies, no answer to SYN ACK",
            ),
            (
                "flow_rcv_err",
                "flow",
                "parse",
                "drop",
                self.trouble(Trouble::BadLink).map_or(0.0, |_| 38.0),
                "Packets dropped: flow stage receive error",
            ),
            (
                "pkt_alloc_failure",
                "packet",
                "resource",
                "error",
                if v.buffers > 85.0 { 210.0 } else { 0.0 },
                "Packet allocation error",
            ),
        ];
        let mut out = String::from("<dp>s1dp0</dp><global><t>10</t><counters>");
        for (i, (name, category, aspect, severity, rate, text)) in list.iter().enumerate() {
            let asked =
                wanted("category", category) && wanted("aspect", aspect) && wanted("severity", severity);
            if *rate <= 0.0 || !asked {
                continue;
            }
            let total = self.machine.total(&format!("global {name}"), self.now, &[*rate]);
            out.push_str(&entry(&[
                ("category", category),
                ("severity", severity),
                ("value", &format!("{:.0}", total.first().copied().unwrap_or(0.0))),
                ("rate", &format!("{rate:.0}")),
                ("aspect", aspect),
                ("id", &(100 + i).to_string()),
                ("name", name),
                ("desc", text),
            ]));
        }
        out + "</counters></global>"
    }

    fn sessions(&self, id: Option<&str>, command: NodeRef<'_>) -> Answer {
        let d = self.machine.derived(self.world)?;
        let filter = command.descend().find(|n| n.tag() == "filter");
        let wanted = |tag: &str| filter.and_then(|f| f.text_at(tag)).map(str::to_owned);
        let limit = 1024;
        let mut out = String::new();
        let mut shown = 0;
        // Which sessions exist changes slowly, so that repeated looks agree.
        let era = (self.now / 30.0) as u64;
        for c in &d.crossings {
            let f = &self.world.flows[c.flow];
            let living = (f.rate(self.now) * 14.0 * 0.12).ceil() as u64;
            for k in 0..living.min(90) {
                let born = (era - hash(&[c.flow as u64, k]) % 12) / 12 * 12;
                let n = hash(&[c.flow as u64, k, born]) >> 20;
                let s = sample(f, c.flow, n);
                let number = (n % 900_000 + 1000).to_string();
                let (source, destination) = (s.source.to_string(), s.destination.to_string());
                let checks = [
                    ("source", source.as_str()),
                    ("destination", &destination),
                    ("application", f.application),
                    ("rule", &c.rule),
                    ("from", &c.from),
                    ("to", &c.to),
                    ("source-user", &s.user),
                ];
                let ports = wanted("destination-port").is_none_or(|p| p == f.port.to_string())
                    && wanted("protocol").is_none_or(|p| p == f.protocol.to_string());
                if id.is_some_and(|i| i != number)
                    || !ports
                    || !checks.iter().all(|(k, v)| wanted(k).is_none_or(|w| w == *v))
                {
                    continue;
                }
                shown += 1;
                if shown > limit {
                    return Ok(out);
                }
                let natted =
                    |a: &Option<IpAddr>, plain: &str| a.map_or_else(|| plain.to_owned(), |a| a.to_string());
                let age = hash(&[n, 8]) % 340;
                out.push_str(&entry(&[
                    ("idx", &number),
                    ("source", &source),
                    ("dst", &destination),
                    ("sport", &s.source_port.to_string()),
                    ("dport", &f.port.to_string()),
                    ("xsource", &natted(&c.source_nat, &source)),
                    ("xdst", &natted(&c.destination_nat, &destination)),
                    (
                        "nat",
                        if c.source_nat.is_some() || c.destination_nat.is_some() { "True" } else { "False" },
                    ),
                    ("proto", &f.protocol.to_string()),
                    ("application", f.application),
                    ("from", &c.from),
                    ("to", &c.to),
                    ("security-rule", &c.rule),
                    ("state", if c.allowed { "ACTIVE" } else { "DISCARD" }),
                    ("type", "FLOW"),
                    ("total-byte-count", &(s.sent + s.received).to_string()),
                    ("vsys", "vsys1"),
                    ("ingress", &c.ingress),
                    ("egress", &c.egress),
                    (
                        "start-time",
                        &jiff::Timestamp::from_second(self.now as i64 - age as i64)
                            .map(|t| t.strftime("%a %b %e %H:%M:%S %Y").to_string())
                            .unwrap_or_default(),
                    ),
                ]));
            }
        }
        Ok(out)
    }

    // ------------------------------------------------------------- network ---

    fn physical(i: &Interface) -> bool {
        matches!(i.kind, InterfaceKind::Ethernet | InterfaceKind::Aggregate)
    }

    fn interfaces(&self, which: &str) -> Answer {
        let d = self.machine.derived(self.world)?;
        let net = network(&d)?;
        let (mut hw, mut logical) = (String::new(), String::new());
        for (id, i) in
            net.interfaces.iter().enumerate().filter(|(_, i)| which == "all" || i.name.as_ref() == which)
        {
            let id = (16 + id).to_string();
            if Self::physical(i) {
                let speed = if i.kind == InterfaceKind::Aggregate {
                    "20000"
                } else if self.device.family == "5400" {
                    "10000"
                } else {
                    "1000"
                };
                hw.push_str(&entry(&[
                    ("name", &i.name),
                    ("id", &id),
                    ("type", "0"),
                    ("mac", &mac(&[key(self.device.serial), key(&i.name)])),
                    ("speed", speed),
                    ("duplex", "full"),
                    ("state", "up"),
                    ("st", &format!("{speed}/full/up")),
                    ("mode", "(autoneg)"),
                ]));
            }
            if i.mode == InterfaceMode::Layer3 {
                let address = i.addresses.first().map(|(ip, net)| format!("{ip}/{}", net.prefix_len()));
                logical.push_str(&entry(&[
                    ("name", &i.name),
                    ("id", &id),
                    ("zone", i.zone.as_deref().unwrap_or_default()),
                    ("fwd", &i.router.as_ref().map_or("N/A".to_owned(), |r| format!("vr:{r}"))),
                    ("vsys", "1"),
                    ("tag", &i.vlan.unwrap_or(0).to_string()),
                    ("ip", address.as_deref().unwrap_or("N/A")),
                ]));
            }
        }
        Ok(format!("<ifnet>{logical}</ifnet><hw>{hw}</hw>"))
    }

    fn interface_counters(&self) -> Answer {
        let d = self.machine.derived(self.world)?;
        let mut hw = String::new();
        let mut logical = String::new();
        for i in &network(&d)?.interfaces {
            let (received, sent) =
                interface_rate(self.device, &i.name, self.now, &self.world.troubles.read());
            let damaged = i.name.as_ref() == "ethernet1/2" && self.trouble(Trouble::BadLink).is_some();
            let errors = if damaged { 38.0 } else { 0.0 };
            let rates = [received, sent, received / 710.0, sent / 710.0, errors, received / 710.0 * 2e-6];
            let t = self.machine.total(&format!("interface {}", i.name), self.now, &rates);
            let n = |k: usize| format!("{:.0}", t.get(k).copied().unwrap_or(0.0));
            let line = entry(&[
                ("name", &i.name),
                ("ibytes", &n(0)),
                ("obytes", &n(1)),
                ("ipackets", &n(2)),
                ("opackets", &n(3)),
                ("ierrors", &n(4)),
                ("idrops", &n(5)),
            ]);
            if Self::physical(i) { hw.push_str(&line) } else { logical.push_str(&line) }
        }
        Ok(format!("<ifnet><ifnet>{logical}</ifnet></ifnet><hw>{hw}</hw>"))
    }

    fn arp(&self) -> Answer {
        let d = self.machine.derived(self.world)?;
        let mut out = String::new();
        let mut total = 0;
        for i in &network(&d)?.interfaces {
            let Some((own, net)) = i.addresses.first() else { continue };
            if matches!(i.kind, InterfaceKind::Tunnel | InterfaceKind::Loopback) || net.prefix_len() > 30 {
                continue;
            }
            let hosts = if net.prefix_len() >= 28 { 1 } else { 14 };
            for h in 0..hosts {
                let first = if hosts == 1 { 1 } else { 20 + h * 3 };
                let Some(ip) = host_of(*net, first).filter(|ip| IpAddr::V4(*ip) != *own) else { continue };
                let silent = unit(&[key(&i.name), u64::from(h), 5]) < 0.04;
                total += 1;
                let hardware =
                    if silent { "(incomplete)".to_owned() } else { mac(&[u64::from(u32::from(ip))]) };
                out.push_str(&entry(&[
                    ("status", if silent { "  i  " } else { "  c  " }),
                    ("ip", &ip.to_string()),
                    ("mac", &hardware),
                    ("ttl", &(1800 - hash(&[u64::from(h), 3]) % 1700).to_string()),
                    ("interface", &i.name),
                    ("port", &i.name),
                ]));
            }
        }
        Ok(format!(
            "<max>32000</max><total>{total}</total><timeout>1800</timeout><dp>s1dp0</dp><entries>{out}</entries>"
        ))
    }

    pub fn routes(&self) -> Answer {
        let d = self.machine.derived(self.world)?;
        let net = network(&d)?;
        let mut out = String::from(
            "<flags>flags: A:active, ?:loose, C:connect, H:host, S:static, ~:internal, R:rip, O:ospf, B:bgp</flags>",
        );
        for r in &net.routers {
            let mut add =
                |destination: &str, hop: &str, metric: u32, flags: &str, interface: &str, age: &str| {
                    out.push_str(&entry(&[
                        ("virtual-router", &r.name.0),
                        ("destination", destination),
                        ("nexthop", hop),
                        ("metric", &metric.to_string()),
                        ("flags", flags),
                        ("age", age),
                        ("interface", interface),
                        ("route-table", "unicast"),
                    ]));
                };
            for i in net.interfaces.iter().filter(|i| i.router.as_ref() == Some(&r.name.0)) {
                for (ip, cidr) in &i.addresses {
                    add(&cidr.to_string(), &ip.to_string(), 0, "A C", &i.name, "");
                    add(&format!("{ip}/32"), "0.0.0.0", 0, "A H", "", "");
                }
            }
            for s in &r.static_routes {
                let best =
                    !r.static_routes.iter().any(|o| o.destination == s.destination && o.metric < s.metric);
                let hop = match &s.next_hop {
                    NextHop::Address(ip) => ip.to_string(),
                    NextHop::Discard => "discard".into(),
                    _ => "0.0.0.0".into(),
                };
                let flags = if best { "A S" } else { "S" };
                add(
                    &s.destination.to_string(),
                    &hop,
                    s.metric,
                    flags,
                    s.interface.as_deref().unwrap_or_default(),
                    "",
                );
            }
            for (prefix, hop, _, _, best) in self.learned(&d)? {
                if best {
                    add(&prefix, &hop, 20, "A B", "", "86213");
                }
            }
            if !r.ospf.areas.is_empty() && self.device.name.starts_with("hq") {
                for third in [32, 33, 40, 41] {
                    add(&format!("10.10.{third}.0/24"), "10.10.250.2", 20, "A Oi", "ae1.250", "4031");
                }
            }
        }
        Ok(out)
    }

    /// Prefixes learned from routing peers: prefix, next hop, peer, path, best.
    #[allow(clippy::type_complexity)]
    fn learned(&self, d: &Derived) -> Result<Vec<(String, String, String, String, bool)>, Fault> {
        let mut out = Vec::new();
        let outside = ["198.51.100.0/24", "203.0.113.0/25", "203.0.113.128/25"];
        for r in &network(d)?.routers {
            for (n, p) in r.bgp.peers.iter().enumerate() {
                if self.unstable(&p.name) {
                    continue;
                }
                let hop = p.address.as_deref().unwrap_or_default().to_owned();
                let remote = p.remote_as.as_deref().unwrap_or_default();
                if p.group.as_ref() == "Providers" {
                    for (k, prefix) in outside.iter().enumerate() {
                        let path = if (k + n) % 2 == 0 {
                            format!("{remote} 64500")
                        } else {
                            format!("{remote} 64501 64500")
                        };
                        out.push(((*prefix).to_owned(), hop.clone(), p.name.to_string(), path, n == 0));
                    }
                } else {
                    let site = match &*p.name {
                        "HQ" => 10,
                        "DC1" => 20,
                        _ => 30,
                    };
                    for third in [100, 101] {
                        out.push((
                            format!("10.{site}.{third}.0/24"),
                            hop.clone(),
                            p.name.to_string(),
                            remote.to_owned(),
                            true,
                        ));
                    }
                }
            }
        }
        Ok(out)
    }

    pub fn unstable(&self, peer: &str) -> bool {
        // Up for a little more than two minutes, then down for a little less.
        peer == "Provider-2" && self.trouble(Trouble::UnstablePeer).is_some_and(|s| s % 240.0 < 110.0)
    }

    fn bgp_peers(&self) -> Answer {
        let d = self.machine.derived(self.world)?;
        let learned = self.learned(&d)?;
        let mut out = String::new();
        for r in &network(&d)?.routers {
            for p in &r.bgp.peers {
                let down = self.unstable(&p.name);
                let trouble = self.trouble(Trouble::UnstablePeer).filter(|_| p.name.as_ref() == "Provider-2");
                let received = learned.iter().filter(|l| *l.2 == *p.name).count();
                let up = trouble.map_or(self.now - self.machine.booted, |s| s % 240.0);
                let address = p.address.as_deref().unwrap_or_default();
                let peer = address.parse::<IpAddr>().ok();
                let near = network(&d)?.interfaces.iter().flat_map(|i| &i.addresses);
                let local = near.clone().find(|(_, net)| peer.is_some_and(|p| net.contains(p)));
                let local = local.map(|(ip, _)| ip.to_string());
                let body = fields(&[
                    ("peer-group", &p.group),
                    ("peer-router-id", address),
                    ("remote-as", p.remote_as.as_deref().unwrap_or_default()),
                    ("status", if down { "Active" } else { "Established" }),
                    ("status-duration", &format!("{up:.0}")),
                    ("peer-address", &format!("{address}:179")),
                    (
                        "local-address",
                        &format!(
                            "{}:41{:03}",
                            local.as_deref().or(r.bgp.router_id.as_deref()).unwrap_or("0.0.0.0"),
                            key(&p.name) % 1000
                        ),
                    ),
                    ("holdtime", "90"),
                    ("keepalive", "30"),
                    ("last-error", if trouble.is_some() { "Hold timer expired" } else { "" }),
                    ("status-flap-counts", &trouble.map_or(1, |s| 1 + (s / 240.0) as u32).to_string()),
                ]);
                let _ = write!(
                    out,
                    "<entry peer=\"{}\" vr=\"{}\">{body}<prefix-counter><entry afi-safi=\"bgpAfiIpv4-unicast\"><incoming-total>{received}</incoming-total><incoming-accepted>{received}</incoming-accepted><incoming-rejected>0</incoming-rejected><outgoing-total>4</outgoing-total><outgoing-advertised>4</outgoing-advertised></entry></prefix-counter></entry>",
                    escape(&p.name),
                    escape(&r.name.0)
                );
            }
        }
        Ok(out)
    }

    fn bgp_routes(&self, table: &str) -> Answer {
        let d = self.machine.derived(self.world)?;
        let mut members = String::new();
        let site = self.device.management.split('.').nth(1).unwrap_or_default();
        for (prefix, hop, peer, path, best) in self.learned(&d)? {
            if table == "rib-out" {
                continue;
            }
            let _ = write!(
                members,
                "<member>{}</member>",
                fields(&[
                    ("prefix", &prefix),
                    ("flag", if best { "*" } else { "" }),
                    ("peer", &peer),
                    ("nexthop", &hop),
                    ("local-preference", "100"),
                    ("med", "0"),
                    ("origin", "IGP"),
                    ("as-path", &path),
                    ("flap-count", "0")
                ])
            );
        }
        if table != "rib-in" {
            for prefix in [format!("10.{site}.100.0/24"), format!("10.{site}.101.0/24")] {
                let own = fields(&[
                    ("prefix", &prefix),
                    ("flag", "*"),
                    ("peer", "Local"),
                    ("nexthop", "0.0.0.0"),
                    ("local-preference", "100"),
                    ("med", "0"),
                    ("origin", "IGP"),
                    ("as-path", ""),
                    ("flap-count", "0"),
                ]);
                let _ = write!(members, "<member>{own}</member>");
            }
        }
        if network(&d)?.routers.iter().all(|r| r.bgp.peers.is_empty()) {
            return Ok(String::new());
        }
        Ok(format!("<entry vr=\"default\"><{table}>{members}</{table}></entry>"))
    }

    fn ospf_neighbours(&self) -> Answer {
        let d = self.machine.derived(self.world)?;
        let net = network(&d)?;
        let mut out = String::new();
        for r in &net.routers {
            for (area, interfaces) in &r.ospf.areas {
                for name in interfaces.iter().filter(|n| n.contains("250") || n.contains("1/8")) {
                    let Some((_, cidr)) = net.interface(name).and_then(|i| i.addresses.first()) else {
                        continue;
                    };
                    let ip = host_of(*cidr, 2).map(|i| i.to_string()).unwrap_or_default();
                    out.push_str(&entry(&[
                        ("virtual-router", &r.name.0),
                        ("neighbor-address", &ip),
                        ("neighbor-router-id", &ip),
                        ("area-id", area),
                        ("status", "full"),
                        ("neighbor-priority", "1"),
                        ("lifetime-remain", &(40 - self.now as u64 % 10).to_string()),
                    ]));
                }
            }
        }
        Ok(out)
    }

    fn ospf_database(&self) -> Answer {
        let d = self.machine.derived(self.world)?;
        let mut out = String::new();
        for r in &network(&d)?.routers {
            let Some(own) = r.ospf.router_id.as_deref() else { continue };
            let core = own.rsplit_once('.').map_or(String::new(), |(net, _)| format!("{net}.2"));
            for (kind, id, by) in [
                ("type-1 (Router)", own, own),
                ("type-1 (Router)", &core, &core),
                ("type-2 (Network)", &core, &core),
                ("type-5 (External)", "0.0.0.0", own),
            ] {
                out.push_str(&entry(&[
                    ("virtual-router", &r.name.0),
                    ("area-id", "0.0.0.0"),
                    ("lsa-type", kind),
                    ("link-state-id", id),
                    ("originating-router-id", by),
                    ("sequence-number", &format!("0x8000{:04x}", key(id) % 0x4000)),
                    ("age", &(self.now as u64 % 1800).to_string()),
                ]));
            }
        }
        Ok(out)
    }

    fn tunnels(&self, flow: bool) -> Answer {
        let d = self.machine.derived(self.world)?;
        let net = network(&d)?;
        let mut out = String::new();
        for (n, t) in net.ipsec_tunnels.iter().enumerate() {
            let id = (n + 1).to_string();
            let gateway = net.ike_gateways.iter().find(|g| Some(&g.name) == t.gateway.as_ref());
            let peer = gateway.and_then(|g| g.peer.as_deref()).unwrap_or_default();
            let down = t.name.as_ref() == "Branch-2" && self.branch_is_away();
            if flow {
                out.push_str(&entry(&[
                    ("name", &t.name),
                    ("id", &id),
                    ("gwid", &id),
                    ("peerip", peer),
                    ("localip", "192.0.2.2"),
                    ("inner-if", t.interface.as_deref().unwrap_or_default()),
                    ("outer-if", gateway.and_then(|g| g.interface.as_deref()).unwrap_or_default()),
                    ("state", if down { "init" } else { "active" }),
                    ("mon", "off"),
                    ("owner", "1"),
                ]));
            } else if !down {
                let strong = t.crypto_profile.as_deref() == Some("Strong-IPsec");
                let life = 3600 - (self.now as u64 + key(&t.name)) % 3400;
                out.push_str(&entry(&[
                    ("name", &t.name),
                    ("tid", &id),
                    ("gateway", t.gateway.as_deref().unwrap_or_default()),
                    ("remote", peer),
                    ("proto", "ESP"),
                    ("enc", if strong { "G256" } else { "3DES" }),
                    ("hash", if strong { "" } else { "SHA1" }),
                    ("life", &life.to_string()),
                    ("kb", "0"),
                ]));
            }
        }
        Ok(if flow {
            format!("<total>{}</total><IPSec>{out}</IPSec>", net.ipsec_tunnels.len())
        } else {
            format!("<entries>{out}</entries>")
        })
    }

    // -------------------------------------------------------------- people ---

    pub fn remote_users(&self) -> String {
        if self.device.name != "hq-fw-a" {
            return String::new();
        }
        let present = (74.0 * crate::noise::working_day(self.now)) as u64;
        (0..present)
            .map(|n| {
                let login = self.now as u64 - 600 - hash(&[n, 5]) % 26_000;
                entry(&[
                    ("domain", "lab"),
                    ("username", &format!("staff-{:03}", hash(&[n, 1]) % 300 + 1)),
                    ("computer", &format!("LAPTOP-{:04}", hash(&[n, 2]) % 9000)),
                    (
                        "client",
                        pick(&["Microsoft Windows 11", "Apple macOS 15", "Linux Ubuntu 24.04"], &[n, 3]),
                    ),
                    ("app-version", pick(&["6.3.3", "6.3.3", "6.2.8", "6.1.4"], &[n, 4])),
                    ("virtual-ip", &format!("10.250.0.{}", 20 + n)),
                    ("public-ip", &format!("203.0.113.{}", 20 + n % 48)),
                    ("source-region", pick(&["DE", "US", "GB", "FR", "JP"], &[n, 6])),
                    ("tunnel-type", if n % 9 == 0 { "SSL" } else { "IPSec" }),
                    ("login-time-utc", &login.to_string()),
                ])
            })
            .collect()
    }

    fn user_mappings(&self) -> Answer {
        let d = self.machine.derived(self.world)?;
        let mut seen = std::collections::BTreeMap::new();
        for c in &d.crossings {
            let f = &self.world.flows[c.flow];
            for n in 0..24 {
                let s = sample(f, c.flow, n);
                if !s.user.is_empty() {
                    seen.insert(s.source, s.user);
                }
            }
        }
        let list = seen.iter().map(|(ip, user)| {
            let left = 600 + hash(&[u64::from(u32::from(*ip))]) % 2000;
            entry(&[
                ("ip", &ip.to_string()),
                ("vsys", "vsys1"),
                ("type", "AD"),
                ("user", user),
                ("idle_timeout", &left.to_string()),
                ("timeout", &left.to_string()),
            ])
        });
        Ok(list.collect::<String>() + &format!("<count>{}</count>", seen.len()))
    }

    fn user_agents(&self) -> String {
        let down = self.trouble(Trouble::AgentDown).is_some();
        let state = if down { "not-conn:idle(Error: Failed to connect)" } else { "conn:idle" };
        [("ad-agent-01", "10.20.40.11", state), ("ad-agent-02", "10.30.40.11", "conn:idle")]
            .iter()
            .map(|(name, host, state)| {
                format!(
                    "<entry name=\"{name}\">{}</entry>",
                    fields(&[("host", host), ("port", "5007"), ("state", state), ("version", "0x6")])
                )
            })
            .collect()
    }

    fn dynamic_groups(&self) -> String {
        let members = "<entry name=\"10.10.17.201\" type=\"registered-ip\"/>";
        format!(
            "<dyn-addr-grp><entry>{}<member-list>{members}</member-list></entry></dyn-addr-grp>",
            fields(&[("vsys", "vsys1"), ("group-name", "DYN-Quarantine"), ("filter", "'quarantine'")])
        )
    }

    // -------------------------------------------------------------- policy ---

    fn rule_hits(&self, command: NodeRef<'_>) -> Answer {
        let d = self.machine.derived(self.world)?;
        let base = command
            .descend()
            .find(|n| n.tag() == "rule-base")
            .and_then(|b| b.entries().next()?.name())
            .unwrap_or("security");
        let vsys = d
            .estate
            .scopes
            .iter()
            .find(|s| s.kind == ScopeKind::Vsys)
            .ok_or_else(|| Fault::new(17, "no vsys"))?;
        let books = [&vsys.pre, &vsys.local, &vsys.post];
        let mut names: Vec<&str> = match base {
            "security" => books.iter().flat_map(|b| &b.security).map(|r| r.meta.name.as_ref()).collect(),
            "nat" => books.iter().flat_map(|b| &b.nat).map(|r| r.meta.name.as_ref()).collect(),
            "pbf" => books.iter().flat_map(|b| &b.pbf).map(|r| r.meta.name.as_ref()).collect(),
            "decryption" => books.iter().flat_map(|b| &b.decryption).map(|r| r.meta.name.as_ref()).collect(),
            _ => Vec::new(),
        };
        if base == "security" {
            names.extend(["intrazone-default", "interzone-default"]);
        }
        let mut out = String::new();
        for name in names {
            let written = self.machine.written(base, name).unwrap_or(self.now - 540.5 * 86_400.0);
            let age = (self.now - written) / 86_400.0;
            let (mut hits, mut last) = (0.0f64, 0.0f64);
            for c in d.crossings.iter().filter(|c| c.rule == name) {
                let f = &self.world.flows[c.flow];
                match f.rhythm {
                    crate::traffic::Rhythm::Stopped(days) if days < age => {
                        hits += f.weight * 24.0 * (age - days) * 0.3;
                        last = last.max(self.now - days * 86_400.0);
                    }
                    crate::traffic::Rhythm::Stopped(_) => {}
                    _ => {
                        hits += f.weight * 24.0 * age * 0.33;
                        let pause = 3600.0 / f.weight.max(0.01) * unit(&[c.flow as u64, 3]);
                        last = last.max((self.now - pause).max(written));
                    }
                }
            }
            if base != "security" && self.device.active {
                hits = 10_000.0 + 1e6 * unit(&[key(name)]);
                last = self.now - 20.0;
            }
            let stamp = |t: f64| format!("{t:.0}");
            // Nothing matched as long as it is less than one.
            if hits < 1.0 {
                last = 0.0;
            }
            let first = if hits < 1.0 { 0.0 } else { (written + 3600.0).min(last) };
            let _ = write!(
                out,
                "<entry name=\"{}\">{}</entry>",
                escape(name),
                fields(&[
                    ("latest", "yes"),
                    ("hit-count", &stamp(hits.floor())),
                    ("last-hit-timestamp", &stamp(last)),
                    ("last-reset-timestamp", "0"),
                    ("first-hit-timestamp", &stamp(first)),
                    ("rule-creation-timestamp", &stamp(written)),
                    ("rule-modification-timestamp", &stamp(written)),
                ])
            );
        }
        Ok(format!(
            "<rule-hit-count><vsys><entry name=\"vsys1\"><rule-base><entry name=\"{}\"><rules>{out}</rules></entry></rule-base></entry></vsys></rule-hit-count>",
            escape(base)
        ))
    }

    fn policy_match(&self, command: NodeRef<'_>) -> Answer {
        let d = self.machine.derived(self.world)?;
        let test = command.child("security-policy-match").unwrap_or(command);
        let text = |tag: &str| test.text_at(tag).filter(|t| !t.is_empty()).map(str::to_owned);
        let ip = |tag: &str| {
            text(tag).and_then(|t| t.parse().ok()).ok_or_else(|| Fault::new(17, format!("{tag} is missing")))
        };
        let packet = Packet {
            source: ip("source")?,
            destination: ip("destination")?,
            protocol: text("protocol")
                .and_then(|p| p.parse().ok())
                .ok_or_else(|| Fault::new(17, "protocol is missing"))?,
            port: text("destination-port").and_then(|p| p.parse().ok()).unwrap_or(0),
            application: text("application"),
            user: text("source-user"),
            category: text("category"),
            from: text("from"),
            to: text("to"),
        };
        let scope = d
            .estate
            .scopes
            .iter()
            .find(|s| s.kind == ScopeKind::Vsys)
            .ok_or_else(|| Fault::new(17, "no vsys"))?;
        let view = PolicyView::new(&d.estate, &Target::Scope(scope.id))
            .ok_or_else(|| Fault::new(17, "no policy"))?;
        let found = trace(&view, &Context::default(), None, &packet);
        let Some(rule) = found.rule else { return Ok(String::new()) };
        let action = if found.outcome == vertex_engine::Outcome::Allowed { "allow" } else { "deny" };
        Ok(format!(
            "<rules><entry name=\"{}\">{}</entry></rules>",
            escape(&rule.name),
            fields(&[("action", action)])
        ))
    }

    fn route_lookup(&self, command: NodeRef<'_>) -> Answer {
        let d = self.machine.derived(self.world)?;
        let test = command.at("routing/fib-lookup").unwrap_or(command);
        let ip =
            test.text_at("ip").and_then(|t| t.parse().ok()).ok_or_else(|| Fault::new(17, "ip is missing"))?;
        let fib = vertex_engine::Fib::from_config(network(&d)?);
        let router = test.text_at("virtual-router").unwrap_or("default").into();
        match fib.resolve(&router, ip).egress {
            vertex_engine::Egress::Interface { name, gateway } => {
                let hop = gateway.map(|g| g.to_string()).unwrap_or_default();
                Ok(fields(&[
                    ("nh", if hop.is_empty() { "to-host" } else { "ip" }),
                    ("ip", &hop),
                    ("interface", &name),
                    ("dp", "dp0"),
                ]))
            }
            _ => Ok(fields(&[("nh", "no-route")])),
        }
    }

    // ------------------------------------------------------------ Panorama ---

    fn managed(&self) -> String {
        let one = |d: &Device| {
            let machine = self.world.machine(d.name);
            let up = machine.map(|m| uptime(self.now - m.booted)).unwrap_or_default();
            let ha = d.peer.and_then(world::device).map(|p| {
                format!(
                    "<ha><state>{}</state><peer><serial>{}</serial></peer></ha>",
                    if d.active { "active" } else { "passive" },
                    p.serial
                )
            });
            // The branch that has fallen behind also misses the latest push.
            let status = if d.name == "br2-fw" { "Out of Sync" } else { "In Sync" };
            format!(
                "<entry name=\"{0}\">{1}{2}<vsys><entry name=\"vsys1\"><display-name>vsys1</display-name><device-group>{3}</device-group><shared-policy-status>{status}</shared-policy-status></entry></vsys></entry>",
                d.serial,
                fields(&[
                    ("serial", d.serial),
                    ("connected", if self.world.cut_off(d.name) { "no" } else { "yes" }),
                    ("hostname", d.name),
                    ("ip-address", d.management),
                    ("uptime", &up),
                    ("family", d.family),
                    ("model", d.model),
                    ("sw-version", d.version),
                    ("app-version", if d.name == "br2-fw" { "8921-9370" } else { "9051-9874" }),
                    ("threat-version", if d.name == "br2-fw" { "8921-9370" } else { "9051-9874" }),
                    ("template-status", "In Sync"),
                ]),
                ha.unwrap_or_default(),
                escape(d.group.unwrap_or_default()),
            )
        };
        let list: String = world::FIREWALLS.iter().filter(|d| d.group.is_some()).map(one).collect();
        format!("<devices>{list}</devices>")
    }

    fn device_groups(&self) -> String {
        let one = |(group, _): &(&str, Option<&str>)| {
            let members: String = world::FIREWALLS
                .iter()
                .filter(|d| d.group == Some(*group))
                .map(|d| {
                    format!(
                        "<entry name=\"{}\">{}</entry>",
                        d.serial,
                        fields(&[
                            ("serial", d.serial),
                            ("hostname", d.name),
                            ("connected", if self.world.cut_off(d.name) { "no" } else { "yes" })
                        ])
                    )
                })
                .collect();
            format!("<entry name=\"{}\"><devices>{members}</devices></entry>", escape(group))
        };
        format!("<devicegroups>{}</devicegroups>", world::GROUPS.iter().map(one).collect::<String>())
    }
}
