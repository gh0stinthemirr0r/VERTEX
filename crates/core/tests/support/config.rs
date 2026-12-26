//! Small configurations, written the way a device writes them.

use std::fmt::{self, Display, Formatter};

/// Several members in one element. A comma separates them.
pub fn members(tag: &str, items: &str) -> String {
    let items: String = items.split(',').map(|i| format!("<member>{i}</member>")).collect();
    format!("<{tag}>{items}</{tag}>")
}

pub fn entry(name: &str, inside: impl Display) -> String {
    format!("<entry name=\"{name}\">{inside}</entry>")
}

/// Wraps text in elements, the outermost first: `within("a/b", x)`.
pub fn within(path: &str, inside: impl Display) -> String {
    path.split('/').rev().fold(inside.to_string(), |x, tag| format!("<{tag}>{x}</{tag}>"))
}

/// A security rule. It allows everything until something else is said.
#[derive(Clone)]
pub struct Rule {
    name: String,
    from: String,
    to: String,
    source: String,
    destination: String,
    applications: String,
    services: String,
    action: &'static str,
    more: String,
}

pub fn rule(name: &str, from: &str, to: &str) -> Rule {
    let any = || "any".to_owned();
    Rule {
        name: name.into(),
        from: from.into(),
        to: to.into(),
        source: any(),
        destination: any(),
        applications: any(),
        services: any(),
        action: "allow",
        more: String::new(),
    }
}

impl Rule {
    pub fn src(mut self, s: &str) -> Self {
        self.source = s.into();
        self
    }
    pub fn dst(mut self, s: &str) -> Self {
        self.destination = s.into();
        self
    }
    /// Applications, on the ports they belong on.
    pub fn app(mut self, s: &str) -> Self {
        self.applications = s.into();
        self.services = "application-default".into();
        self
    }
    pub fn svc(mut self, s: &str) -> Self {
        self.services = s.into();
        self
    }
    pub fn deny(mut self) -> Self {
        self.action = "deny";
        self
    }
    /// Anything else, as XML.
    pub fn with(mut self, more: impl Display) -> Self {
        self.more += &more.to_string();
        self
    }
    pub fn users(self, s: &str) -> Self {
        self.with(members("source-user", s))
    }
    pub fn sites(self, s: &str) -> Self {
        self.with(members("category", s))
    }
}

impl Display for Rule {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let parts = [
            members("from", &self.from),
            members("to", &self.to),
            members("source", &self.source),
            members("destination", &self.destination),
            members("application", &self.applications),
            members("service", &self.services),
        ];
        let inside = format!("{}<action>{}</action>{}", parts.concat(), self.action, self.more);
        f.write_str(&entry(&self.name, inside))
    }
}

pub fn rules(all: &[Rule]) -> String {
    all.iter().map(ToString::to_string).collect()
}

pub fn eth(name: &str, address: &str) -> String {
    entry(name, within("layer3/ip", format!("<entry name=\"{address}\"/>")))
}

pub fn zone(name: &str, interfaces: &str) -> String {
    entry(name, within("network", members("layer3", interfaces)))
}

/// A static route to an address, through an interface.
pub fn route(name: &str, to: &str, hop: &str, interface: &str) -> String {
    let hop = within("nexthop/ip-address", hop);
    entry(name, format!("{hop}<interface>{interface}</interface><destination>{to}</destination>"))
}

pub fn router(name: &str, interfaces: &str, routes: &str) -> String {
    let routes = within("routing-table/ip/static-route", routes);
    entry(name, members("interface", interfaces) + &routes)
}

/// A firewall between the internet, a network with people and one with
/// servers. Each part can be replaced.
#[derive(Clone)]
pub struct Firewall {
    pub interfaces: String,
    /// Tunnels, loopbacks and other things under `network`.
    pub network: String,
    pub more_interfaces: String,
    pub routers: String,
    pub zones: String,
    pub objects: String,
    pub rules: String,
    pub nat: String,
    /// Other rulebases.
    pub rulebase: String,
    pub shared: String,
    /// Virtual systems after the first.
    pub others: String,
}

pub fn firewall(rules: &[Rule]) -> Firewall {
    Firewall {
        interfaces: eth("ethernet1/1", "203.0.113.2/24")
            + &eth("ethernet1/2", "10.1.1.1/24")
            + &eth("ethernet1/3", "10.1.2.1/24"),
        network: String::new(),
        more_interfaces: String::new(),
        routers: router(
            "default",
            "ethernet1/1,ethernet1/2,ethernet1/3",
            &route("default", "0.0.0.0/0", "203.0.113.1", "ethernet1/1"),
        ),
        zones: zone("untrust", "ethernet1/1") + &zone("trust", "ethernet1/2") + &zone("dmz", "ethernet1/3"),
        objects: String::new(),
        rules: self::rules(rules),
        nat: String::new(),
        rulebase: String::new(),
        shared: String::new(),
        others: String::new(),
    }
}

impl Firewall {
    pub fn objects(mut self, x: impl Display) -> Self {
        self.objects += &x.to_string();
        self
    }
}

pub fn vsys(name: &str, objects: &str, zones: &str, rules: &str, rulebase: &str) -> String {
    let rules = within("security/rules", rules);
    entry(name, format!("{objects}<zone>{zones}</zone><rulebase>{rules}{rulebase}</rulebase>"))
}

impl Display for Firewall {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let nat =
            if self.nat.is_empty() { String::new() } else { within("nat/rules", &self.nat) } + &self.rulebase;
        let interfaces = within("ethernet", &self.interfaces) + &self.more_interfaces;
        let network = format!(
            "<interface>{interfaces}</interface><virtual-router>{}</virtual-router>{}",
            self.routers, self.network
        );
        let vsys = vsys("vsys1", &self.objects, &self.zones, &self.rules, &nat) + &self.others;
        let device = format!("<network>{network}</network><vsys>{vsys}</vsys>");
        let device = within("devices", entry("localhost.localdomain", device));
        write!(f, "<config version=\"11.1.0\"><shared>{}</shared>{device}</config>", self.shared)
    }
}

/// A device group with rules before those of its firewalls.
pub fn group(name: &str, rules: &str, more: &str) -> String {
    entry(name, within("pre-rulebase/security/rules", rules) + more)
}

/// A Panorama with device groups, and templates if the groups have firewalls.
#[derive(Default, Clone)]
pub struct Panorama {
    pub shared: String,
    pub groups: String,
    pub templates: String,
    pub stacks: String,
    pub managed: String,
}

impl Display for Panorama {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let device = format!(
            "<template>{}</template><template-stack>{}</template-stack><device-group>{}</device-group>",
            self.templates, self.stacks, self.groups
        );
        write!(
            f,
            "<config version=\"11.1.0\"><mgt-config><devices>{}</devices></mgt-config><shared>{}</shared>{}</config>",
            self.managed,
            self.shared,
            within("devices", entry("localhost.localdomain", device))
        )
    }
}

pub fn address(name: &str, ip: &str) -> String {
    entry(name, within("ip-netmask", ip))
}

pub fn fqdn(name: &str, host: &str) -> String {
    entry(name, within("fqdn", host))
}

pub fn dynamic_group(name: &str, filter: &str) -> String {
    entry(name, within("dynamic/filter", filter))
}

/// An external list of addresses.
pub fn external_list(name: &str) -> String {
    entry(name, within("type/ip/url", "https://lists.example/addresses.txt"))
}

pub fn service(name: &str, protocol: &str, port: &str) -> String {
    entry(name, within("protocol", within(protocol, within("port", port))))
}
