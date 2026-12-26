//! Interfaces, zones, routing, VPN and device settings, as Panorama templates.

use crate::tree::Node;

/// Everything below `<config>` that belongs to one device.
struct Draft(Node);

const DEVICE: &str = "devices/[localhost.localdomain]";

impl Draft {
    fn new() -> Self {
        Self(Node::new("config"))
    }

    fn device(&mut self, path: &str) -> &mut Node {
        self.0.make(&format!("{DEVICE}/{path}"))
    }

    fn network(&mut self, path: &str) -> &mut Node {
        self.device(&format!("network/{path}"))
    }

    fn system(&mut self, path: &str, text: &str) {
        self.device("deviceconfig/system").put(path, text);
    }

    /// A routed interface in a zone. `name` may be a subinterface.
    fn port(&mut self, name: &str, address: &str, zone: &str, comment: &str) {
        let path = match name.split_once('.') {
            Some((base @ ("tunnel" | "loopback"), _)) => format!("interface/{base}/units/[{name}]"),
            Some((parent, tag)) => {
                let kind = if parent.starts_with("ae") { "aggregate-ethernet" } else { "ethernet" };
                let path = format!("interface/{kind}/[{parent}]/layer3/units/[{name}]");
                self.network(&path).put("tag", tag);
                path
            }
            None => format!("interface/ethernet/[{name}]/layer3"),
        };
        let body = self.network(&path);
        if !address.is_empty() {
            body.make(&format!("ip/[{address}]"));
        }
        let owner = path.trim_end_matches("/layer3");
        self.network(owner).put("comment", comment);
        self.device("vsys/[vsys1]").list(&format!("zone/[{zone}]/network/layer3"), [name]);
        self.device("vsys/[vsys1]").list("import/network/interface", [name]);
        self.network("virtual-router/[default]").list("interface", [name]);
    }

    fn zone(&mut self, zone: &str, path: &str, value: &str) {
        self.device(&format!("vsys/[vsys1]/zone/[{zone}]")).put(path, value);
    }

    fn route(&mut self, name: &str, destination: &str, hop: &str, interface: &str, metric: u32) {
        let r = self.network(&format!("virtual-router/[default]/routing-table/ip/static-route/[{name}]"));
        r.put("destination", destination).put("metric", metric.to_string());
        if !interface.is_empty() {
            r.put("interface", interface);
        }
        match hop {
            "" => {}
            "discard" => {
                r.make("nexthop/discard");
            }
            ip => {
                r.put("nexthop/ip-address", ip);
            }
        }
    }

    fn bgp(&mut self, router_id: &str, local_as: &str) {
        let b = self.network("virtual-router/[default]/protocol/bgp");
        b.put("enable", "yes").put("router-id", router_id).put("local-as", local_as);
        b.put("install-route", "yes");
    }

    fn bgp_peer(&mut self, group: &str, name: &str, interface: &str, address: &str, remote_as: &str) {
        let g = self.network(&format!("virtual-router/[default]/protocol/bgp/peer-group/[{group}]"));
        g.put("enable", "yes").make("type/ebgp");
        let p = g.make(&format!("peer/[{name}]"));
        p.put("enable", "yes").put("peer-as", remote_as).put("peer-address/ip", address);
        p.put("local-address/interface", interface);
    }

    fn ospf(&mut self, router_id: &str, interfaces: &[&str]) {
        let o = self.network("virtual-router/[default]/protocol/ospf");
        o.put("enable", "yes").put("router-id", router_id);
        for i in interfaces {
            o.put(&format!("area/[0.0.0.0]/interface/[{i}]/enable"), "yes");
        }
    }

    fn tunnel(&mut self, name: &str, interface: &str, outside: &str, peer: &str, strong: bool) {
        let (ike, esp) = if strong { ("Strong-IKE", "Strong-IPsec") } else { ("Legacy-IKE", "Legacy-IPsec") };
        let g = self.network(&format!("ike/gateway/[{name}]"));
        g.put("peer-address/ip", peer).put("local-address/interface", outside);
        g.put("protocol/version", if strong { "ikev2" } else { "ikev1" });
        let version = if strong { "ikev2" } else { "ikev1" };
        g.put(&format!("protocol/{version}/ike-crypto-profile"), ike);
        g.put("authentication/pre-shared-key/key", "-AQ==lab");
        let t = self.network(&format!("tunnel/ipsec/[{name}]"));
        t.put("tunnel-interface", interface).put("auto-key/ipsec-crypto-profile", esp);
        t.make(&format!("auto-key/ike-gateway/[{name}]"));
    }

    fn pair(&mut self, links: &[&str]) {
        let h = self.device("deviceconfig/high-availability");
        h.put("enabled", "yes").put("group/group-id", "10").make("group/mode/active-passive");
        h.put("group/state-synchronization/enabled", "yes");
        h.put("group/election-option/heartbeat-backup", "yes");
        for l in links {
            let path = "group/monitoring/link-monitoring/link-group/[Uplinks]/interface";
            h.list(path, [l]);
        }
        h.put("group/monitoring/link-monitoring/enabled", "yes");
    }
}

/// Settings every managed firewall shares.
fn global() -> Node {
    let mut d = Draft::new();
    d.system("dns-setting/servers/primary", "10.20.40.10");
    d.system("dns-setting/servers/secondary", "10.30.40.10");
    d.system("ntp-servers/primary-ntp-server/ntp-server-address", "10.20.40.10");
    d.system("ntp-servers/secondary-ntp-server/ntp-server-address", "10.30.40.10");
    d.system("service/disable-telnet", "yes");
    d.system("service/disable-http", "yes");
    d.system("server-verification", "yes");
    d.system("login-banner", "Authorised use only. Activity is recorded.");
    d.system("timezone", "UTC");
    let snmp = d.device("deviceconfig/system/snmp-setting/access-setting/version/v2c");
    snmp.put("snmp-community-string", "lab-monitor");
    let system = d.device("deviceconfig/system/update-schedule");
    system.put("threats/recurring/daily/at", "02:15");
    system.put("threats/recurring/daily/action", "download-and-install");
    system.put("anti-virus/recurring/daily/at", "03:15");
    system.put("anti-virus/recurring/daily/action", "download-only");
    system.make("wildfire/recurring/real-time");
    let m = d.device("deviceconfig/setting/management");
    m.put("idle-timeout", "10")
        .put("admin-lockout/failed-attempts", "5")
        .put("admin-lockout/lockout-time", "30");
    d.0.put("mgt-config/password-complexity/enabled", "yes")
        .put("mgt-config/password-complexity/minimum-length", "12");
    let tls = d.0.make("shared/ssl-tls-service-profile/[Portal-TLS]");
    tls.put("certificate", "portal").put("protocol-settings/min-version", "tls1-0");
    let p = d.network("profiles/zone-protection-profile/[Outside-Protection]");
    p.put("flood/tcp-syn/enable", "yes").put("flood/tcp-syn/syn-cookies/activate-rate", "10000");
    p.put("flood/udp/enable", "yes").put("scan/[8001]/action/block-ip/duration", "3600");
    let ping = d.network("profiles/interface-management-profile/[Ping-Only]");
    ping.put("ping", "yes");
    let c = d.network("ike/crypto-profiles");
    let ike = c.make("ike-crypto-profiles/[Strong-IKE]");
    // A device refuses AES-GCM with any other hash, and asks for this group.
    ike.list("encryption", ["aes-256-gcm"]).list("hash", ["non-auth"]).list("dh-group", ["group20"]);
    let old = c.make("ike-crypto-profiles/[Legacy-IKE]");
    old.list("encryption", ["3des", "aes-128-cbc"]).list("hash", ["sha1"]).list("dh-group", ["group2"]);
    let esp = c.make("ipsec-crypto-profiles/[Strong-IPsec]");
    esp.list("esp/encryption", ["aes-256-gcm"])
        .list("esp/authentication", ["none"])
        .put("dh-group", "group20");
    let old = c.make("ipsec-crypto-profiles/[Legacy-IPsec]");
    old.list("esp/encryption", ["3des"]).list("esp/authentication", ["sha1"]).put("dh-group", "group2");
    d.0
}

fn headquarters() -> Node {
    let mut d = Draft::new();
    d.port("ethernet1/1", "192.0.2.2/29", "outside", "Internet, first provider");
    d.port("ethernet1/2", "192.0.2.10/29", "outside", "Internet, second provider");
    for member in ["ethernet1/3", "ethernet1/4"] {
        d.network(&format!("interface/ethernet/[{member}]")).put("aggregate-group", "ae1");
    }
    d.port("ae1.116", "10.10.16.1/20", "inside", "Office network");
    d.port("ae1.164", "10.10.64.1/20", "voice", "Telephones");
    d.port("ae1.180", "10.10.80.1/20", "wireless", "Staff wireless");
    d.port("ae1.196", "10.10.96.1/20", "guest", "Visitors");
    d.port("ae1.248", "10.10.240.1/24", "devices", "Printers and cameras");
    d.port("ae1.250", "10.10.250.1/24", "management", "Network equipment");
    d.port("ethernet1/5", "10.255.1.1/28", "wan", "Between sites");
    d.port("tunnel.10", "10.255.10.1/30", "branches", "Branch 1");
    d.port("tunnel.20", "10.255.10.5/30", "branches", "Branch 2");
    d.port("tunnel.100", "10.250.0.1/20", "remote", "Remote access");
    for z in ["inside", "wireless", "remote"] {
        d.zone(z, "enable-user-identification", "yes");
    }
    d.zone("outside", "network/zone-protection-profile", "Outside-Protection");
    d.zone("outside", "network/enable-packet-buffer-protection", "yes");
    d.route("Default-1", "0.0.0.0/0", "192.0.2.1", "ethernet1/1", 10);
    d.route("Default-2", "0.0.0.0/0", "192.0.2.9", "ethernet1/2", 100);
    d.route("To-DC1", "10.20.0.0/16", "10.255.1.2", "ethernet1/5", 10);
    d.route("To-DC1-DMZ", "172.16.10.0/24", "10.255.1.2", "ethernet1/5", 10);
    d.route("To-DC2", "10.30.0.0/16", "10.255.1.3", "ethernet1/5", 10);
    d.route("To-Cloud", "10.60.0.0/16", "10.255.1.4", "ethernet1/5", 10);
    d.route("To-Branch-1", "10.101.0.0/16", "", "tunnel.10", 10);
    d.route("To-Branch-2", "10.102.0.0/16", "", "tunnel.20", 10);
    d.bgp("10.255.1.1", "64512");
    d.bgp_peer("Providers", "Provider-1", "ethernet1/1", "192.0.2.1", "64496");
    d.bgp_peer("Providers", "Provider-2", "ethernet1/2", "192.0.2.9", "64497");
    d.bgp_peer("Sites", "DC1", "ethernet1/5", "10.255.1.2", "64520");
    d.bgp_peer("Sites", "DC2", "ethernet1/5", "10.255.1.3", "64530");
    d.ospf("10.10.250.1", &["ae1.250", "ae1.116"]);
    d.tunnel("Branch-1", "tunnel.10", "ethernet1/1", "192.0.2.130", true);
    d.tunnel("Branch-2", "tunnel.20", "ethernet1/1", "192.0.2.134", false);
    let gp = d.device("vsys/[vsys1]/global-protect");
    gp.put("global-protect-gateway/[Remote-Access]/local-address/interface", "ethernet1/1");
    gp.put("global-protect-gateway/[Remote-Access]/ssl-tls-service-profile", "Portal-TLS");
    gp.put("global-protect-portal/[Remote-Access]/portal-config/local-address/interface", "ethernet1/1");
    d.pair(&["ethernet1/1", "ethernet1/5"]);
    d.0
}

/// What both data centres have in common.
fn datacenter() -> Node {
    let mut d = Draft::new();
    for z in ["web", "app", "db", "infra", "dmz"] {
        d.zone(z, "enable-user-identification", "no");
    }
    d.zone("outside", "network/zone-protection-profile", "Outside-Protection");
    let m = d.network("profiles/interface-management-profile/[Site-Admin]");
    m.put("ping", "yes").put("https", "yes").put("ssh", "yes");
    m.make("permitted-ip/[10.10.250.0/24]");
    d.0
}

fn site(net: u8, outside: &str, gateway: &str, wan: &str, dmz: &str, local_as: &str) -> Draft {
    let mut d = Draft::new();
    d.port("ethernet1/1", outside, "outside", "Internet");
    d.port("ethernet1/2", wan, "wan", "Between sites");
    d.port("ethernet1/3", &format!("10.{net}.10.1/24"), "web", "Web tier");
    d.port("ethernet1/4", &format!("10.{net}.20.1/24"), "app", "Application tier");
    d.port("ethernet1/5", &format!("10.{net}.30.1/24"), "db", "Database tier");
    d.port("ethernet1/6", dmz, "dmz", "Published services");
    d.port("ethernet1/7", &format!("10.{net}.40.1/24"), "infra", "Directory, names, backup");
    d.port("ethernet1/8", &format!("10.{net}.250.1/24"), "management", "Network equipment");
    d.route("Default", "0.0.0.0/0", gateway, "ethernet1/1", 10);
    d.route("To-HQ", "10.10.0.0/16", "10.255.1.1", "ethernet1/2", 10);
    d.route("To-Branches", "10.101.0.0/16", "10.255.1.1", "ethernet1/2", 10);
    d.route("To-Branches-2", "10.102.0.0/16", "10.255.1.1", "ethernet1/2", 10);
    d.route("To-Remote", "10.250.0.0/20", "10.255.1.1", "ethernet1/2", 10);
    d.route("To-Cloud", "10.60.0.0/16", "10.255.1.4", "ethernet1/2", 10);
    let host = wan.split('/').next().unwrap_or_default().to_owned();
    d.bgp(&host, local_as);
    d.bgp_peer("Sites", "HQ", "ethernet1/2", "10.255.1.1", "64512");
    d.ospf(&format!("10.{net}.250.1"), &["ethernet1/8"]);
    d
}

fn first_datacenter() -> Node {
    let mut d = site(20, "192.0.2.66/28", "192.0.2.65", "10.255.1.2/28", "172.16.10.1/24", "64520");
    d.route("To-DC2", "10.30.0.0/16", "10.255.1.3", "ethernet1/2", 10);
    d.route("To-Partner", "10.90.0.0/16", "", "tunnel.90", 10);
    d.port("tunnel.90", "10.255.90.1/30", "partners", "Logistics partner");
    d.tunnel("Partner", "tunnel.90", "ethernet1/1", "203.0.113.70", false);
    d.bgp_peer("Providers", "Provider-1", "ethernet1/1", "192.0.2.65", "64496");
    d.bgp_peer("Sites", "DC2", "ethernet1/2", "10.255.1.3", "64530");
    d.pair(&["ethernet1/1", "ethernet1/2"]);
    // Left over from the installation: administration from the internet side.
    let port = d.network("interface/ethernet/[ethernet1/1]/layer3");
    port.put("interface-management-profile", "Installer");
    let m = d.network("profiles/interface-management-profile/[Installer]");
    m.put("https", "yes").put("ssh", "yes").put("ping", "yes");
    d.0
}

fn second_datacenter() -> Node {
    let mut d = site(30, "192.0.2.98/28", "192.0.2.97", "10.255.1.3/28", "172.16.20.1/24", "64530");
    d.route("To-DC1", "10.20.0.0/16", "10.255.1.2", "ethernet1/2", 10);
    d.bgp_peer("Providers", "Provider-2", "ethernet1/1", "192.0.2.97", "64497");
    d.bgp_peer("Sites", "DC1", "ethernet1/2", "10.255.1.2", "64520");
    d.0
}

fn branch() -> Node {
    let mut d = Draft::new();
    d.port("ethernet1/1", "$outside", "outside", "Internet");
    d.port("ethernet1/2.10", "$users", "inside", "Office network");
    d.port("ethernet1/2.20", "$voice", "voice", "Telephones");
    d.port("ethernet1/2.30", "$guest", "guest", "Visitors");
    d.port("tunnel.1", "$tunnel", "headquarters", "Headquarters");
    d.zone("inside", "enable-user-identification", "yes");
    d.route("Default", "0.0.0.0/0", "$gateway", "ethernet1/1", 10);
    d.route("To-Sites", "10.0.0.0/8", "$hub", "tunnel.1", 10);
    d.route("To-DMZ", "172.16.0.0/16", "$hub", "tunnel.1", 10);
    d.tunnel("Headquarters", "tunnel.1", "ethernet1/1", "192.0.2.2", true);
    d.0
}

fn cloud() -> Node {
    let mut d = Draft::new();
    d.port("ethernet1/1", "192.0.2.162/28", "outside", "Internet");
    d.port("ethernet1/2", "10.60.10.1/24", "workloads", "Virtual machines");
    d.port("ethernet1/3", "10.60.20.1/24", "containers", "Container platform");
    d.port("ethernet1/4", "10.255.1.4/28", "wan", "Between sites");
    d.route("Default", "0.0.0.0/0", "192.0.2.161", "ethernet1/1", 10);
    d.route("To-HQ", "10.10.0.0/16", "10.255.1.1", "ethernet1/4", 10);
    d.route("To-Remote", "10.250.0.0/20", "10.255.1.1", "ethernet1/4", 10);
    d.route("To-DC1", "10.20.0.0/16", "10.255.1.2", "ethernet1/4", 10);
    d.route("To-DC2", "10.30.0.0/16", "10.255.1.3", "ethernet1/4", 10);
    d.0
}

/// The one firewall Panorama does not manage. Nobody has looked after it.
pub fn standalone() -> Node {
    let mut d = Draft::new();
    d.port("ethernet1/1", "172.20.1.2/29", "office", "Towards the office network");
    d.port("ethernet1/2", "172.20.10.1/24", "plant", "Machine controllers");
    d.port("ethernet1/3", "172.20.20.1/24", "control-room", "Operator stations");
    d.port("ethernet1/4", "172.20.30.1/24", "historian", "Production data");
    d.route("Default", "0.0.0.0/0", "172.20.1.1", "ethernet1/1", 10);
    d.system("dns-setting/servers/primary", "172.20.1.1");
    d.system("service/disable-telnet", "no");
    d.system("service/disable-http", "no");
    let snmp = d.device("deviceconfig/system/snmp-setting/access-setting/version/v2c");
    snmp.put("snmp-community-string", "public");
    d.device("deviceconfig/setting/management").put("idle-timeout", "0");
    d.0
}

pub fn templates() -> Vec<(&'static str, Node)> {
    vec![
        ("Global", global()),
        ("HQ-Network", headquarters()),
        ("Datacenter-Base", datacenter()),
        ("DC1-Network", first_datacenter()),
        ("DC2-Network", second_datacenter()),
        ("Branch-Network", branch()),
        ("Cloud-Network", cloud()),
    ]
}

pub fn template(name: &str) -> Option<Node> {
    templates().into_iter().find(|(n, _)| *n == name).map(|(_, t)| t)
}
