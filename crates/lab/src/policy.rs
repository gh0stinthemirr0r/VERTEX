//! Objects and rules, one set per device group.
//!
//! Most of it is what a careful team would write. The rest is what years of
//! hurry leave behind, and [`PLANTED`] lists where to find it.

use crate::tree::Node;
use crate::world::{SERVICES, Service};

/// Mistakes put into the policy on purpose, for the analysis to find.
pub const PLANTED: &[(&str, &str)] = &[
    ("TMP-Migration", "allows everything between the office and the data centres"),
    ("Vendor-Remote-Desktop", "remote desktop open to the internet"),
    ("Warehouse-Scanners-Old", "never matches, an earlier rule takes its traffic"),
    ("Deny-Printers-Internet", "never matches and wants the opposite of the rule before it"),
    ("Reports-Users-Copy", "changes nothing, a later rule does the same"),
    ("Contractors-Summer", "schedule ended"),
    ("Mainframe-Terminal", "credentials in clear"),
    ("Partner-Files", "file transfer in clear without inspection"),
    ("Lab-Test-Net", "names a zone that does not exist"),
    ("Old-Proxy", "refers to an address object that was removed"),
    ("Fileserver-Legacy", "no traffic for months"),
];

/// Splits a list written as words.
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split_whitespace()
}

struct Rule(Node);

impl Rule {
    fn new(name: &str, action: &str) -> Self {
        let mut n = Node::new("entry");
        n.attrs.push(("name".into(), name.to_owned()));
        n.put("action", action).put("log-end", "yes").put("log-setting", "Forward-All");
        Self(n)
    }

    fn put(mut self, path: &str, text: &str) -> Self {
        self.0.put(path, text);
        self
    }

    fn list(mut self, path: &str, items: &str) -> Self {
        self.0.remove(&crate::tree::steps(path));
        self.0.list(path, words(items));
        self
    }

    fn zones(self, from: &str, to: &str) -> Self {
        self.list("from", from).list("to", to)
    }

    fn between(self, source: &str, destination: &str) -> Self {
        self.list("source", source).list("destination", destination)
    }

    fn users(self, users: &str) -> Self {
        self.list("source-user", if users.is_empty() { "any" } else { users })
    }

    fn apps(self, apps: &str) -> Self {
        self.list("application", apps)
    }

    fn service(self, services: &str) -> Self {
        self.list("service", services)
    }

    fn note(self, text: &str) -> Self {
        self.put("description", text)
    }

    fn tag(self, tags: &str) -> Self {
        self.list("tag", tags)
    }

    fn unlogged(self) -> Self {
        let mut s = self.put("log-end", "no");
        s.0.remove(&crate::tree::steps("log-setting"));
        s
    }

    fn uninspected(mut self) -> Self {
        self.0.remove(&crate::tree::steps("profile-setting"));
        self
    }

    /// Fills in what was not said.
    fn done(mut self) -> Node {
        for (path, value) in [
            ("from", "any"),
            ("to", "any"),
            ("source", "any"),
            ("destination", "any"),
            ("source-user", "any"),
            ("application", "any"),
            ("service", "application-default"),
            ("category", "any"),
        ] {
            if self.0.at(path).is_none() {
                self.0.list(path, [value]);
            }
        }
        self.0
    }
}

fn allow(name: &str) -> Rule {
    Rule::new(name, "allow").list("profile-setting/group", "Standard")
}

fn deny(name: &str) -> Rule {
    Rule::new(name, "deny")
}

fn address(n: &mut Node, name: &str, value: &str, tags: &str) {
    let kind = if value.contains('-') {
        "ip-range"
    } else if value.chars().any(|c| c.is_ascii_alphabetic()) {
        "fqdn"
    } else {
        "ip-netmask"
    };
    let a = n.make(&format!("address/[{name}]"));
    a.put(kind, value);
    if !tags.is_empty() {
        a.list("tag", words(tags));
    }
}

fn group(n: &mut Node, name: &str, members: &str) {
    n.list(&format!("address-group/[{name}]/static"), words(members));
}

fn port(n: &mut Node, name: &str, protocol: &str, ports: &str) {
    n.put(&format!("service/[{name}]/protocol/{protocol}/port"), ports);
}

fn rules(n: &mut Node, section: &str, kind: &str, list: Vec<Node>) {
    n.make(&format!("{section}/{kind}/rules")).children.extend(list);
}

/// Objects and profiles everybody may use.
fn shared() -> Node {
    let mut n = Node::new("shared");
    for (name, value) in [
        ("NET-Private-10", "10.0.0.0/8"),
        ("NET-Private-172", "172.16.0.0/12"),
        ("NET-Private-192", "192.168.0.0/16"),
        ("NET-HQ-Users", "10.10.16.0/20"),
        ("NET-HQ-Wireless", "10.10.80.0/20"),
        ("NET-HQ-Voice", "10.10.64.0/20"),
        ("NET-HQ-Guests", "10.10.96.0/20"),
        ("NET-HQ-Devices", "10.10.240.0/24"),
        ("NET-HQ-Management", "10.10.250.0/24"),
        ("NET-BR1-Users", "10.101.10.0/24"),
        ("NET-BR1-Voice", "10.101.20.0/24"),
        ("NET-BR1-Guests", "10.101.30.0/24"),
        ("NET-BR2-Users", "10.102.10.0/24"),
        ("NET-BR2-Voice", "10.102.20.0/24"),
        ("NET-BR2-Guests", "10.102.30.0/24"),
        ("NET-Remote-Users", "10.250.0.0/20"),
        ("NET-DC1-Web", "10.20.10.0/24"),
        ("NET-DC1-App", "10.20.20.0/24"),
        ("NET-DC1-DB", "10.20.30.0/24"),
        ("NET-DC1-Infra", "10.20.40.0/24"),
        ("NET-DC2-Web", "10.30.10.0/24"),
        ("NET-DC2-App", "10.30.20.0/24"),
        ("NET-DC2-DB", "10.30.30.0/24"),
        ("NET-DC2-Infra", "10.30.40.0/24"),
        ("NET-Cloud-Workloads", "10.60.10.0/24"),
        ("NET-Cloud-Containers", "10.60.20.0/24"),
        ("NET-Partner", "10.90.0.0/16"),
        ("HOST-DNS-01", "10.20.40.10"),
        ("HOST-DNS-02", "10.30.40.10"),
        ("HOST-Directory-01", "10.20.40.11"),
        ("HOST-Directory-02", "10.30.40.11"),
        ("HOST-Monitoring", "10.20.40.20"),
        ("HOST-Logs", "10.20.40.21"),
        ("HOST-Backup", "10.20.40.30"),
        ("HOST-Scanner", "10.20.40.40"),
        ("HOST-Mail-Relay", "172.16.10.25"),
        ("HOST-Jump-01", "10.10.250.40"),
        ("HOST-Jump-02", "10.10.250.41"),
        ("HOST-Files", "10.20.40.50"),
        ("HOST-Print", "10.20.40.51"),
        ("HOST-Voice-Manager", "10.20.40.60"),
        ("HOST-Mainframe", "10.20.40.90"),
        ("RNG-Printers", "10.10.240.20-10.10.240.99"),
        ("RNG-Cameras", "10.10.240.100-10.10.240.180"),
        ("FQDN-Updates", "updates.example.com"),
        // Copies and leftovers.
        ("dns1", "10.20.40.10"),
        ("syslog-old", "10.20.40.21"),
        ("srv-fax", "10.20.40.77"),
        ("srv-fax-new", "10.20.40.78"),
        ("test-host-3", "10.10.31.7"),
    ] {
        address(&mut n, name, value, "");
    }
    group(&mut n, "GRP-Private", "NET-Private-10 NET-Private-172 NET-Private-192");
    group(&mut n, "GRP-Users-HQ", "NET-HQ-Users NET-HQ-Wireless");
    group(&mut n, "GRP-Users-Branches", "NET-BR1-Users NET-BR2-Users");
    group(&mut n, "GRP-Users-All", "GRP-Users-HQ GRP-Users-Branches NET-Remote-Users");
    group(&mut n, "GRP-Voice", "NET-HQ-Voice NET-BR1-Voice NET-BR2-Voice");
    group(&mut n, "GRP-Guests", "NET-HQ-Guests NET-BR1-Guests NET-BR2-Guests");
    group(&mut n, "GRP-DNS", "HOST-DNS-01 HOST-DNS-02");
    group(&mut n, "GRP-Directory", "HOST-Directory-01 HOST-Directory-02");
    group(&mut n, "GRP-Admin-Stations", "HOST-Jump-01 HOST-Jump-02");
    group(&mut n, "GRP-Web-Tiers", "NET-DC1-Web NET-DC2-Web");
    group(&mut n, "GRP-App-Tiers", "NET-DC1-App NET-DC2-App");
    group(&mut n, "GRP-DB-Tiers", "NET-DC1-DB NET-DC2-DB");
    group(&mut n, "GRP-Fax", "srv-fax srv-fax-new");
    n.put("address-group/[DYN-Quarantine]/dynamic/filter", "'quarantine'");
    n.list("address-group/[DYN-Quarantine]/tag", ["security"]);
    for (name, protocol, ports) in [
        ("tcp-7443", "tcp", "7443"),
        ("tcp-8080", "tcp", "8080"),
        ("tcp-8081", "tcp", "8081"),
        ("tcp-8088", "tcp", "8088"),
        ("tcp-8090", "tcp", "8090"),
        ("tcp-8443", "tcp", "8443"),
        ("tcp-9443", "tcp", "9443"),
        ("tcp-3389", "tcp", "3389"),
        ("tcp-1024-65535", "tcp", "1024-65535"),
        ("tcp-2222", "tcp", "2222"),
        ("tcp-8443-new", "tcp", "8443"),
        ("udp-514", "udp", "514"),
        ("tcp-10000", "tcp", "10000"),
    ] {
        port(&mut n, name, protocol, ports);
    }
    n.list("service-group/[SVC-Backup]/members", ["tcp-10000", "tcp-2222"]);
    n.list(
        "application-group/[APP-Office]/members",
        [
            "ms-office365-base",
            "ms-teams",
            "ms-teams-audio-video",
            "sharepoint-online",
            "ms-onedrive-base",
            "outlook-web-online",
        ],
    );
    n.list(
        "application-group/[APP-Business]/members",
        ["salesforce-base", "servicenow-base", "workday-base", "zoom", "slack-base", "docusign-base"],
    );
    n.list(
        "application-group/[APP-Unwanted]/members",
        ["bittorrent", "tor", "ultrasurf", "psiphon", "hotspot-shield", "nord-vpn", "expressvpn", "cgiproxy"],
    );
    n.put("application-filter/[FLT-Remote-Tools]/subcategory/member", "remote-access");
    for (name, colour, comment) in [
        ("internet", "color6", "Crosses the edge"),
        ("published", "color1", "Reachable from outside"),
        ("infrastructure", "color14", "Everything depends on it"),
        ("application", "color2", "Business application"),
        ("temporary", "color5", "Should have an end date"),
        ("security", "color16", "Protection, do not reorder"),
        ("review", "color9", "Waiting for its owner"),
    ] {
        n.put(&format!("tag/[{name}]/color"), colour).put(&format!("tag/[{name}]/comments"), comment);
    }
    n.put("external-list/[Blocklist]/type/ip/url", "https://10.20.40.21/lists/blocklist.txt");
    n.put("external-list/[Blocklist]/type/ip/recurring/hourly", "");
    n.put("external-list/[Phishing-Sites]/type/url/url", "https://10.20.40.21/lists/phishing.txt");
    n.list(
        "profiles/custom-url-category/[Update-Sites]/list",
        ["updates.example.com/", "*.packages.example.org/"],
    );
    n.put("profiles/custom-url-category/[Update-Sites]/type", "URL List");
    let summer = "schedule-type/non-recurring";
    n.list(&format!("schedule/[Summer-2025]/{summer}"), ["2025/06/01@00:00-2025/09/30@23:59"]);
    for day in ["monday", "tuesday", "wednesday", "thursday", "friday"] {
        n.list(&format!("schedule/[Office-Hours]/schedule-type/recurring/weekly/{day}"), ["07:00-19:00"]);
    }
    profiles(&mut n);
    let log = "log-settings/profiles/[Forward-All]/match-list";
    for kind in ["traffic", "threat", "url", "wildfire", "auth"] {
        let m = n.make(&format!("{log}/[{kind}]"));
        m.put("log-type", kind).put("filter", "All Logs").put("send-to-panorama", "yes");
        m.list("send-syslog", ["Central-Logs"]);
    }
    n
}

fn profiles(n: &mut Node) {
    let p = "profiles";
    for (name, severe) in [("Protect", "reset-both"), ("Watch", "alert")] {
        for kind in ["virus", "spyware", "vulnerability"] {
            let base = format!("{p}/{kind}/[{name}]");
            if kind == "virus" {
                for decoder in ["http", "http2", "smtp", "smb", "ftp", "imap", "pop3"] {
                    n.put(&format!("{base}/decoder/[{decoder}]/action"), severe);
                    n.put(&format!("{base}/decoder/[{decoder}]/wildfire-action"), severe);
                }
                continue;
            }
            for (rule, severities, action) in [
                ("Severe", ["critical", "high"].as_slice(), severe),
                ("Medium", &["medium"], severe),
                ("Rest", &["low", "informational"], "default"),
            ] {
                let r = n.make(&format!("{base}/rules/[{rule}]"));
                r.list("severity", severities);
                r.make(&format!("action/{action}"));
                r.put("threat-name", "any").put("category", "any").put("host", "any");
            }
        }
    }
    n.put(&format!("{p}/spyware/[Protect]/botnet-domains/lists/[default-paloalto-dns]/action/sinkhole"), "");
    let url = n.make("profiles/url-filtering/[Filter-Web]");
    url.list(
        "block",
        ["malware", "phishing", "command-and-control", "ransomware", "grayware", "Phishing-Sites"],
    );
    url.list("alert", ["unknown", "newly-registered-domain", "high-risk"]);
    url.list("credential-enforcement/block", ["malware", "phishing"]);
    let file = n.make("profiles/file-blocking/[Block-Risky]/rules/[Programs]");
    file.list("file-type", ["exe", "scr", "hta", "ps1", "vbs"]).list("application", ["any"]);
    file.put("direction", "both").put("action", "block");
    let wf = n.make("profiles/wildfire-analysis/[Analyse]/rules/[All]");
    wf.list("application", ["any"])
        .list("file-type", ["any"])
        .put("direction", "both")
        .put("analysis", "public-cloud");
    for (name, protect, web) in
        [("Standard", "Protect", false), ("Internet", "Protect", true), ("Observe", "Watch", false)]
    {
        let g = n.make(&format!("profile-group/[{name}]"));
        for kind in ["virus", "spyware", "vulnerability"] {
            g.list(kind, [protect]);
        }
        if name != "Observe" {
            g.list("wildfire-analysis", ["Analyse"]);
        }
        if web {
            g.list("url-filtering", ["Filter-Web"]).list("file-blocking", ["Block-Risky"]);
        }
    }
}

fn all_sites() -> Node {
    let mut n = Node::new("entry");
    rules(
        &mut n,
        "pre-rulebase",
        "security",
        vec![
            deny("Block-Hostile-In")
                .zones("outside", "any")
                .between("panw-known-ip-list panw-highrisk-ip-list panw-bulletproof-ip-list Blocklist", "any")
                .note("Published lists of hostile addresses")
                .tag("security")
                .service("any")
                .done(),
            deny("Block-Hostile-Out")
                .zones("any", "outside")
                .between("any", "panw-known-ip-list panw-highrisk-ip-list panw-bulletproof-ip-list Blocklist")
                .note("Published lists of hostile addresses")
                .tag("security")
                .service("any")
                .done(),
            deny("Block-Quarantined")
                .between("DYN-Quarantine", "any")
                .note("Machines the response team has isolated")
                .tag("security")
                .service("any")
                .done(),
            allow("Names")
                .between("GRP-Private", "GRP-DNS")
                .apps("dns-base")
                .note("Name resolution for everything")
                .tag("infrastructure")
                .done(),
            allow("Time")
                .between("GRP-Private", "GRP-DNS")
                .apps("ntp-base")
                .note("Clock synchronisation")
                .tag("infrastructure")
                .done(),
            allow("Directory")
                .between("GRP-Private", "GRP-Directory")
                .apps("active-directory-base kerberos ldap ms-ds-smb-base ms-netlogon msrpc-base")
                .note("Sign-in for staff and servers")
                .tag("infrastructure")
                .done(),
            allow("Monitoring")
                .between("HOST-Monitoring", "GRP-Private")
                .apps("ping snmp-base ssl")
                .note("Availability checks")
                .tag("infrastructure")
                .done(),
            allow("Log-Collection")
                .between("GRP-Private", "HOST-Logs")
                .apps("syslog")
                .note("Central log store")
                .tag("infrastructure")
                .done(),
            allow("Administration")
                .between("GRP-Admin-Stations", "GRP-Private")
                .users("lab\\grp-network-admins lab\\grp-server-admins")
                .apps("ssh ms-rdp ssl web-browsing ping")
                .note("From the two jump hosts only")
                .tag("infrastructure")
                .done(),
            allow("Vulnerability-Scanner")
                .between("HOST-Scanner", "GRP-Private")
                .service("any")
                .uninspected()
                .note("Weekly scan. Inspection would block it.")
                .tag("infrastructure")
                .done(),
        ],
    );
    rules(
        &mut n,
        "post-rulebase",
        "security",
        vec![
            deny("Deny-Cleartext")
                .apps("telnet ftp tftp rlogin rsh")
                .service("any")
                .note("Not allowed anywhere")
                .tag("security")
                .done(),
        ],
    );
    for (name, action) in [("intrazone-default", "allow"), ("interzone-default", "deny")] {
        let mut r = Rule::new(name, action);
        if name == "intrazone-default" {
            r = r.unlogged();
        }
        n.make("post-rulebase/default-security-rules/rules").children.push(r.0);
    }
    n
}

fn campus() -> Node {
    let mut n = Node::new("entry");
    rules(
        &mut n,
        "pre-rulebase",
        "security",
        vec![
            deny("Block-Unwanted-Apps")
                .zones("inside wireless remote", "outside")
                .apps("APP-Unwanted FLT-Remote-Tools")
                .service("any")
                .note("Evasion, file sharing and unapproved remote control")
                .tag("security")
                .done(),
            deny("Block-Quic")
                .zones("inside wireless remote", "outside")
                .apps("quic")
                .service("any")
                .note("Falls back to TLS, which can be inspected")
                .tag("security")
                .done(),
            allow("Office-Suite")
                .zones("inside wireless remote", "outside")
                .between("GRP-Users-All", "any")
                .apps("APP-Office")
                .list("profile-setting/group", "Internet")
                .note("Office suite in the cloud")
                .tag("internet")
                .done(),
            allow("Business-Services")
                .zones("inside wireless remote", "outside")
                .between("GRP-Users-All", "any")
                .apps("APP-Business")
                .list("profile-setting/group", "Internet")
                .note("Approved services on the internet")
                .tag("internet")
                .done(),
            allow("Web")
                .zones("inside wireless remote", "outside")
                .between("GRP-Users-All", "any")
                .users("known-user")
                .apps("ssl web-browsing")
                .list("profile-setting/group", "Internet")
                .note("General web access for staff")
                .tag("internet")
                .done(),
            allow("Updates")
                .zones("inside wireless remote devices", "outside")
                .between("GRP-Users-All NET-HQ-Devices", "FQDN-Updates")
                .apps("ms-update ssl web-browsing")
                .list("profile-setting/group", "Internet")
                .note("Software updates")
                .tag("internet")
                .done(),
            allow("Guests")
                .zones("guest", "outside")
                .between("GRP-Guests", "any")
                .apps("dns-base ssl web-browsing")
                .list("profile-setting/group", "Internet")
                .note("Visitors get the internet and nothing else")
                .tag("internet")
                .done(),
            allow("Telephones")
                .zones("voice", "wan headquarters branches")
                .between("GRP-Voice", "HOST-Voice-Manager")
                .apps("sip rtp-base")
                .note("Call control")
                .tag("infrastructure")
                .done(),
            allow("Printing")
                .zones("inside wireless branches headquarters", "wan devices headquarters")
                .between("GRP-Users-All", "HOST-Print RNG-Printers")
                .apps("ipp lpd hp-jetdirect")
                .note("Print server and printers")
                .tag("infrastructure")
                .done(),
            allow("File-Shares")
                .zones("inside wireless remote branches headquarters", "wan headquarters")
                .between("GRP-Users-All", "HOST-Files")
                .users("known-user")
                .apps("ms-ds-smb-base")
                .note("Department shares")
                .tag("infrastructure")
                .done(),
        ],
    );
    n
}

fn headquarters() -> Node {
    let mut n = Node::new("entry");
    for (name, value) in
        [("NAT-HQ-First", "192.0.2.3"), ("NAT-HQ-Second", "192.0.2.11"), ("NAT-HQ-Guests", "192.0.2.12")]
    {
        address(&mut n, name, value, "");
    }
    rules(
        &mut n,
        "pre-rulebase",
        "security",
        vec![
            allow("TMP-Migration")
                .zones("inside wireless", "wan")
                .service("any")
                .uninspected()
                .unlogged()
                .put("tag/member", "temporary")
                .done(),
            allow("Users-to-Applications")
                .zones("inside wireless remote branches", "wan")
                .between("GRP-Users-All", "GRP-Web-Tiers")
                .apps("ssl web-browsing")
                .note("The data centre decides who may use what")
                .tag("application")
                .done(),
            allow("Engineers-to-Cloud")
                .zones("inside wireless remote", "wan")
                .between("GRP-Users-HQ NET-Remote-Users", "NET-Cloud-Workloads NET-Cloud-Containers")
                .users("lab\\grp-engineering")
                .apps("ssh ssl web-browsing kubernetes")
                .note("Development environments")
                .tag("application")
                .done(),
            allow("Cameras-Recorder")
                .zones("devices", "wan")
                .between("RNG-Cameras", "HOST-Files")
                .apps("rtsp rtp-base")
                .note("Recordings are kept for thirty days")
                .tag("infrastructure")
                .done(),
            allow("Devices-Internet")
                .zones("devices", "outside")
                .between("NET-HQ-Devices", "any")
                .apps("ssl web-browsing")
                .note("Supply ordering and firmware")
                .tag("internet review")
                .done(),
            deny("Deny-Printers-Internet")
                .zones("devices", "outside")
                .between("RNG-Printers", "any")
                .apps("ssl web-browsing")
                .note("Printers must not reach the internet")
                .tag("security")
                .done(),
            allow("Contractors-Summer")
                .zones("wireless", "wan")
                .between("NET-HQ-Wireless", "NET-DC1-Web")
                .users("lab\\grp-contractors")
                .apps("ssl web-browsing")
                .put("schedule", "Summer-2025")
                .note("Temporary staff, summer 2025")
                .tag("temporary")
                .done(),
            allow("Remote-Access-Portal")
                .zones("outside", "outside")
                .between("any", "192.0.2.2")
                .apps("panos-global-protect ssl ipsec-esp-udp")
                .note("Where remote staff sign in")
                .tag("published")
                .done(),
            allow("Branch-Tunnels")
                .zones("outside", "outside")
                .between("192.0.2.130 192.0.2.134 192.0.2.2", "192.0.2.2 192.0.2.130 192.0.2.134")
                .apps("ike ipsec-esp ipsec-esp-udp")
                .uninspected()
                .note("Encrypted links to the branches")
                .tag("infrastructure")
                .done(),
            allow("Lab-Test-Net")
                .zones("test-lab", "outside")
                .between("NET-Private-192", "any")
                .apps("ssl web-browsing")
                .put("log-setting", "Forward-All")
                .done(),
            allow("Old-Proxy")
                .zones("inside", "outside")
                .between("HOST-Proxy-01", "any")
                .apps("web-browsing ssl")
                .service("tcp-8080")
                .put("disabled", "yes")
                .note("Replaced by direct access")
                .done(),
            allow("Outbound-Any-Port")
                .zones("inside", "outside")
                .between("test-host-3", "any")
                .apps("ssl web-browsing ssh")
                .service("any")
                .note("Ticket 4417")
                .done(),
        ],
    );
    rules(
        &mut n,
        "pre-rulebase",
        "nat",
        vec![
            nat(
                "No-Translation-Inside",
                "inside wireless guest remote",
                "outside",
                "GRP-Private",
                "GRP-Private",
                None,
            ),
            nat("Guests-Out", "guest", "outside", "NET-HQ-Guests", "any", Some("NAT-HQ-Guests")),
            nat(
                "Staff-Out",
                "inside wireless remote devices",
                "outside",
                "GRP-Private",
                "any",
                Some("NAT-HQ-First"),
            ),
        ],
    );
    let mut pbf = Node::new("entry");
    pbf.attrs.push(("name".into(), "Guests-Second-Provider".into()));
    pbf.list("from/zone", ["guest"]).list("source", ["NET-HQ-Guests"]).list("destination", ["GRP-Private"]);
    pbf.put("negate-destination", "yes").list("application", ["any"]).list("service", ["any"]);
    pbf.put("action/forward/egress-interface", "ethernet1/2")
        .put("action/forward/nexthop/ip-address", "192.0.2.9");
    pbf.put("action/forward/monitor/ip-address", "192.0.2.9");
    pbf.put("description", "Keep visitors off the line staff depend on");
    rules(&mut n, "pre-rulebase", "pbf", vec![pbf]);
    rules(
        &mut n,
        "pre-rulebase",
        "decryption",
        vec![
            decryption("Leave-Private", "no-decrypt", "financial-services health-and-medicine government"),
            decryption("Inspect-Web", "decrypt", "any"),
        ],
    );
    n
}

fn branches() -> Node {
    let mut n = Node::new("entry");
    rules(
        &mut n,
        "pre-rulebase",
        "security",
        vec![
            allow("Branch-to-Applications")
                .zones("inside", "headquarters")
                .between("GRP-Users-Branches", "GRP-Web-Tiers")
                .apps("ssl web-browsing")
                .note("Through headquarters")
                .tag("application")
                .done(),
            allow("Headquarters-Tunnel")
                .zones("outside", "outside")
                .between("192.0.2.2 192.0.2.130 192.0.2.134", "192.0.2.2 192.0.2.130 192.0.2.134")
                .apps("ike ipsec-esp ipsec-esp-udp")
                .uninspected()
                .note("Encrypted link to headquarters")
                .tag("infrastructure")
                .done(),
        ],
    );
    let mut out = nat("Branch-Out", "inside guest", "outside", "GRP-Private", "any", None);
    out.put("source-translation/dynamic-ip-and-port/interface-address/interface", "ethernet1/1");
    rules(&mut n, "pre-rulebase", "nat", vec![out]);
    n
}

fn nat(name: &str, from: &str, to: &str, source: &str, destination: &str, translated: Option<&str>) -> Node {
    let mut n = Node::new("entry");
    n.attrs.push(("name".into(), name.to_owned()));
    n.list("from", words(from)).list("to", words(to)).list("source", words(source));
    n.list("destination", words(destination)).put("service", "any");
    if let Some(t) = translated {
        n.list("source-translation/dynamic-ip-and-port/translated-address", [t]);
    }
    n
}

fn publish(name: &str, public: &str, service: &str, inside: &str, note: &str) -> Node {
    let mut n = nat(name, "outside", "outside", "any", public, None);
    n.put("service", service)
        .put("destination-translation/translated-address", inside)
        .put("description", note);
    n
}

fn decryption(name: &str, action: &str, categories: &str) -> Node {
    let mut n = Node::new("entry");
    n.attrs.push(("name".into(), name.to_owned()));
    n.list("from", ["inside", "wireless", "remote"]).list("to", ["outside"]).list("source", ["any"]);
    n.list("destination", ["any"]).list("service", ["any"]).list("source-user", ["any"]);
    n.list("category", words(categories)).put("action", action).make("type/ssl-forward-proxy");
    n
}

fn tier_app(s: &Service) -> &'static str {
    if s.tier_port % 1000 == 443 { "ssl" } else { "web-browsing" }
}

/// The rules one business application needs.
fn service_rules(s: &Service) -> Vec<Node> {
    let k = s.key;
    let up = k.to_uppercase();
    vec![
        allow(&format!("{k}-Users"))
            .zones("wan", "web")
            .between("GRP-Users-All", &format!("GRP-{up}-WEB"))
            .users(s.groups)
            .apps("ssl web-browsing")
            .note(s.purpose)
            .tag("application")
            .done(),
        allow(&format!("{k}-Web-to-App"))
            .zones("web", "app")
            .between(&format!("GRP-{up}-WEB"), &format!("GRP-{up}-APP"))
            .apps(tier_app(s))
            .service(&format!("tcp-{}", s.tier_port))
            .note(s.purpose)
            .tag("application")
            .done(),
        allow(&format!("{k}-App-to-DB"))
            .zones("app", "db")
            .between(&format!("GRP-{up}-APP"), &format!("GRP-{up}-DB"))
            .apps(s.database)
            .note(s.purpose)
            .tag("application")
            .done(),
    ]
}

fn datacenters() -> Node {
    let mut n = Node::new("entry");
    for s in SERVICES {
        for (tier, label) in [(10, "WEB"), (20, "APP"), (30, "DB")] {
            let hosts = s.hosts(tier);
            for (name, ip) in &hosts {
                address(&mut n, name, ip, "");
            }
            let members: Vec<&str> = hosts.iter().map(|(name, _)| name.as_str()).collect();
            group(&mut n, &format!("GRP-{}-{label}", s.key.to_uppercase()), &members.join(" "));
        }
    }
    let mut list = Vec::new();
    for s in SERVICES {
        if s.key == "Reports" {
            list.push(
                allow("Reports-Users-Copy")
                    .zones("wan", "web")
                    .between("NET-HQ-Users", "GRP-REPORTS-WEB")
                    .users("lab\\grp-finance")
                    .apps("ssl web-browsing")
                    .done(),
            );
        }
        list.extend(service_rules(s));
        if s.key == "Warehouse" {
            list.push(
                allow("Warehouse-Scanners-Old")
                    .zones("wan", "web")
                    .between("NET-BR1-Users", "HOST-DC1-WAREHOUSE-WEB-01")
                    .users("lab\\grp-operations")
                    .apps("web-browsing")
                    .note("Hand scanners, first generation")
                    .tag("application")
                    .done(),
            );
        }
    }
    list.extend([
        allow("Replication")
            .zones("db wan", "db wan")
            .between("GRP-DB-Tiers", "GRP-DB-Tiers")
            .apps("oracle mssql-db postgres mysql mongodb-base")
            .note("Between the data centres")
            .tag("infrastructure")
            .done(),
        allow("Backup")
            .zones("infra wan", "web app db infra wan")
            .between("HOST-Backup", "GRP-Web-Tiers GRP-App-Tiers GRP-DB-Tiers")
            .apps("any")
            .service("SVC-Backup")
            .note("Nightly, 22:00 to 04:00")
            .tag("infrastructure")
            .done(),
        allow("Servers-Updates")
            .zones("web app db infra", "outside")
            .between("GRP-Web-Tiers GRP-App-Tiers GRP-DB-Tiers", "FQDN-Updates")
            .apps("ssl web-browsing apt-get yum ms-update")
            .list("profile-setting/group", "Internet")
            .note("Operating system updates")
            .tag("internet")
            .done(),
        allow("Mainframe-Terminal")
            .zones("wan", "infra")
            .between("NET-HQ-Users", "HOST-Mainframe")
            .apps("telnet")
            .note("Until the last reports have moved")
            .tag("review")
            .done(),
        allow("Mail-Relay")
            .zones("web app db infra wan", "dmz")
            .between("GRP-Private", "HOST-Mail-Relay")
            .apps("smtp-base")
            .note("Outgoing mail from applications")
            .tag("infrastructure")
            .done(),
        allow("User-Services")
            .zones("wan", "infra")
            .between("GRP-Users-All", "HOST-Files HOST-Print")
            .apps("ms-ds-smb-base ipp lpd")
            .note("Shares and printing")
            .tag("infrastructure")
            .done(),
        allow("Voice-Control")
            .zones("wan", "infra")
            .between("GRP-Voice", "HOST-Voice-Manager")
            .apps("sip rtp-base")
            .note("Call control")
            .tag("infrastructure")
            .done(),
        allow("Recordings")
            .zones("wan", "infra")
            .between("RNG-Cameras", "HOST-Files")
            .apps("rtsp rtp-base")
            .note("Camera recordings")
            .tag("infrastructure")
            .done(),
    ]);
    rules(&mut n, "pre-rulebase", "security", list);
    n
}

fn first_datacenter() -> Node {
    let mut n = Node::new("entry");
    for (name, value) in [
        ("PUB-Website", "192.0.2.80"),
        ("PUB-Partner-Portal", "192.0.2.81"),
        ("PUB-Interface", "192.0.2.82"),
        ("PUB-Mail", "192.0.2.83"),
        ("PUB-Vendor", "192.0.2.84"),
        ("NAT-DC1", "192.0.2.90"),
        ("HOST-Website-01", "172.16.10.10"),
        ("HOST-Partner-Portal", "172.16.10.20"),
        ("HOST-Interface", "172.16.10.30"),
        ("HOST-Vendor-Desk", "10.20.40.70"),
        ("HOST-Fileserver-Old", "10.20.40.55"),
        ("NET-Partner-Office", "203.0.113.64/27"),
    ] {
        address(&mut n, name, value, "");
    }
    rules(
        &mut n,
        "pre-rulebase",
        "security",
        vec![
            allow("Website")
                .zones("outside", "dmz")
                .between("any", "PUB-Website")
                .apps("ssl web-browsing")
                .note("Public website")
                .tag("published")
                .done(),
            allow("Partner-Portal")
                .zones("outside", "dmz")
                .between("NET-Partner-Office", "PUB-Partner-Portal")
                .apps("ssl")
                .note("Orders from partners")
                .tag("published")
                .done(),
            allow("Interface")
                .zones("outside", "dmz")
                .between("any", "PUB-Interface")
                .apps("ssl web-browsing json-rpc")
                .service("tcp-8443 service-https")
                .list("profile-setting/group", "Observe")
                .note("Interface for mobile apps")
                .tag("published")
                .done(),
            allow("Mail-In")
                .zones("outside", "dmz")
                .between("any", "PUB-Mail")
                .apps("smtp-base")
                .note("Incoming mail")
                .tag("published")
                .done(),
            allow("Vendor-Remote-Desktop")
                .zones("outside", "infra")
                .between("any", "PUB-Vendor")
                .apps("ms-rdp")
                .uninspected()
                .put("tag/member", "temporary")
                .done(),
            allow("Portal-to-Logistics")
                .zones("dmz", "app")
                .between("HOST-Partner-Portal HOST-Interface", "GRP-LOGISTICS-APP")
                .apps("ssl")
                .service("tcp-7443")
                .note("Order status")
                .tag("application")
                .done(),
            allow("Mail-Out")
                .zones("dmz", "outside")
                .between("HOST-Mail-Relay", "any")
                .apps("smtp-base")
                .note("Outgoing mail")
                .tag("internet")
                .done(),
            allow("Partner-Files")
                .zones("partners", "infra")
                .between("NET-Partner", "HOST-Files")
                .apps("ftp")
                .uninspected()
                .note("Nightly stock file")
                .tag("review")
                .done(),
            allow("Fileserver-Legacy")
                .zones("wan", "infra")
                .between("GRP-Users-HQ", "HOST-Fileserver-Old")
                .apps("ms-ds-smb-base")
                .note("Old department shares")
                .done(),
        ],
    );
    rules(
        &mut n,
        "pre-rulebase",
        "nat",
        vec![
            publish("In-Website", "PUB-Website", "any", "HOST-Website-01", "Public website"),
            publish(
                "In-Partner-Portal",
                "PUB-Partner-Portal",
                "service-https",
                "HOST-Partner-Portal",
                "Orders",
            ),
            publish("In-Interface", "PUB-Interface", "any", "HOST-Interface", "Mobile apps"),
            publish("In-Mail", "PUB-Mail", "any", "HOST-Mail-Relay", "Incoming mail"),
            publish("In-Vendor", "PUB-Vendor", "tcp-3389", "HOST-Vendor-Desk", "Vendor support"),
            nat("Servers-Out", "web app db infra dmz", "outside", "GRP-Private", "any", Some("NAT-DC1")),
        ],
    );
    n
}

fn second_datacenter() -> Node {
    let mut n = Node::new("entry");
    address(&mut n, "NAT-DC2", "192.0.2.106", "");
    address(&mut n, "HOST-Website-02", "172.16.20.10", "");
    address(&mut n, "PUB-Website-2", "192.0.2.107", "");
    rules(
        &mut n,
        "pre-rulebase",
        "security",
        vec![
            allow("Website-Standby")
                .zones("outside", "dmz")
                .between("any", "PUB-Website-2")
                .apps("ssl web-browsing")
                .note("Second site of the public website")
                .tag("published")
                .done(),
        ],
    );
    rules(
        &mut n,
        "pre-rulebase",
        "nat",
        vec![
            publish("In-Website-2", "PUB-Website-2", "any", "HOST-Website-02", "Public website"),
            nat("Servers-Out", "web app db infra dmz", "outside", "GRP-Private", "any", Some("NAT-DC2")),
        ],
    );
    n
}

fn cloud() -> Node {
    let mut n = Node::new("entry");
    address(&mut n, "NAT-Cloud", "192.0.2.163", "");
    address(&mut n, "HOST-Registry", "10.60.20.20", "container");
    address(&mut n, "HOST-Runner-01", "10.60.10.31", "container");
    n.put("address-group/[DYN-Containers]/dynamic/filter", "'container'");
    n.put("tag/[container]/color", "color3");
    rules(
        &mut n,
        "pre-rulebase",
        "security",
        vec![
            allow("Engineers")
                .zones("wan", "workloads containers")
                .between("GRP-Users-All", "NET-Cloud-Workloads NET-Cloud-Containers")
                .users("lab\\grp-engineering")
                .apps("ssh ssl web-browsing kubernetes")
                .note("Development environments")
                .tag("application")
                .done(),
            allow("Workloads-to-Sites")
                .zones("workloads containers", "wan")
                .between("NET-Cloud-Workloads NET-Cloud-Containers", "GRP-Web-Tiers")
                .apps("ssl web-browsing")
                .note("Calls to applications in the data centres")
                .tag("application")
                .done(),
            allow("Workloads-Internet")
                .zones("workloads containers", "outside")
                .between("NET-Cloud-Workloads NET-Cloud-Containers", "any")
                .apps("any")
                .service("tcp-1024-65535 service-http service-https")
                .note("Needed for builds")
                .tag("internet review")
                .done(),
            allow("Container-Traffic")
                .zones("workloads containers", "workloads containers")
                .between("DYN-Containers", "DYN-Containers")
                .apps("ssl web-browsing docker")
                .service("any")
                .note("Images and runners")
                .tag("application")
                .done(),
        ],
    );
    rules(
        &mut n,
        "pre-rulebase",
        "nat",
        vec![nat(
            "Workloads-Out",
            "workloads containers",
            "outside",
            "GRP-Private",
            "any",
            Some("NAT-Cloud"),
        )],
    );
    n
}

/// Policy of the firewall nobody manages centrally: `vsys1` and its rules.
pub fn standalone() -> Node {
    let mut n = Node::new("entry");
    for (name, value) in [
        ("Controllers", "172.20.10.0/24"),
        ("Operators", "172.20.20.0/24"),
        ("Historian", "172.20.30.10"),
        ("Engineering-PC", "10.10.18.44"),
        ("Office", "10.10.0.0/16"),
    ] {
        address(&mut n, name, value, "");
    }
    port(&mut n, "tcp-502", "tcp", "502");
    port(&mut n, "tcp-4840", "tcp", "4840");
    let plain = |r: Rule| r.uninspected().unlogged();
    rules(
        &mut n,
        "rulebase",
        "security",
        vec![
            plain(allow("operators"))
                .zones("control-room", "plant")
                .between("Operators", "Controllers")
                .service("tcp-502 tcp-4840")
                .done(),
            plain(allow("historian")).zones("historian plant", "plant historian").service("any").done(),
            plain(allow("office-reports"))
                .zones("office", "historian")
                .between("Office", "Historian")
                .apps("ssl web-browsing")
                .done(),
            plain(allow("engineering"))
                .zones("office", "plant control-room")
                .between("Engineering-PC", "any")
                .service("any")
                .done(),
            plain(allow("vendor-vpn"))
                .zones("office", "plant")
                .between("any", "Controllers")
                .apps("telnet vnc-base")
                .service("any")
                .done(),
        ],
    );
    n
}

/// Objects and rules of a scope, `shared` included.
pub fn scope(name: &str) -> Node {
    match name {
        "shared" => shared(),
        "All-Sites" => all_sites(),
        "Campus" => campus(),
        "Headquarters" => headquarters(),
        "Branches" => branches(),
        "Datacenters" => datacenters(),
        "Datacenter-1" => first_datacenter(),
        "Datacenter-2" => second_datacenter(),
        "Cloud" => cloud(),
        _ => Node::new("entry"),
    }
}
