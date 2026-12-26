//! What VERTEX knows about applications before asking a device.
//!
//! The built-in table is small and independently written. [`Catalog::from_predefined`]
//! replaces it with the content a firewall actually runs.

use crate::model::Name;
use rustc_hash::FxHashMap;
use std::sync::{Arc, OnceLock};
use vertex_net::{ProtoPort, ServiceSet, proto_number};
use vertex_xml::NodeRef;

/// Properties of an application that policy checks care about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Traits {
    /// Carries other applications inside it.
    pub tunnels: bool,
    pub transfers_files: bool,
    /// Designed to get around controls.
    pub evasive: bool,
    pub remote_access: bool,
    /// Sends credentials or data in clear, or is obsolete.
    pub cleartext: bool,
}

/// Characteristics of applications: what a filter calls them, and what an
/// application calls them.
const FLAGS: [(&str, &str); 9] = [
    ("evasive", "evasive-behavior"),
    ("excessive-bandwidth-use", "consume-big-bandwidth"),
    ("used-by-malware", "used-by-malware"),
    ("transfers-files", "able-to-transfer-file"),
    ("has-known-vulnerabilities", "has-known-vulnerability"),
    ("tunnels-other-apps", "tunnel-other-application"),
    ("prone-to-misuse", "prone-to-misuse"),
    ("pervasive", "pervasive-use"),
    ("is-saas", "is-saas"),
];

/// A set of those characteristics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Flags(u16);

impl Flags {
    fn read(is_set: impl Fn(usize) -> bool) -> Self {
        Self((0..FLAGS.len()).filter(|i| is_set(*i)).fold(0, |all, i| all | 1 << i))
    }

    /// What an application is.
    pub fn of_application(n: NodeRef<'_>) -> Self {
        Self::read(|i| n.flag(FLAGS[i].1))
    }

    /// What a filter asks for.
    pub fn of_filter(n: NodeRef<'_>) -> Self {
        Self::read(|i| n.flag(FLAGS[i].0))
    }

    pub fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// What a filter calls them.
    pub fn names(self) -> impl Iterator<Item = &'static str> {
        FLAGS.iter().enumerate().filter(move |(i, _)| self.0 & (1 << i) != 0).map(|(_, (name, _))| *name)
    }

    pub fn within(self, other: Self) -> bool {
        self.0 & !other.0 == 0
    }

    pub fn overlaps(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }

    /// Whether a filter has this name for one of them.
    pub fn is_known(tag: &str) -> bool {
        FLAGS.iter().any(|(f, _)| *f == tag)
    }
}

#[derive(Debug, Clone)]
pub struct AppInfo {
    pub name: Name,
    pub category: Name,
    pub subcategory: Name,
    pub technology: Name,
    pub risk: u8,
    /// Default ports, or `None` when the application has no fixed ones.
    pub ports: Option<ServiceSet>,
    /// Where it runs once it is encrypted, if that is somewhere else.
    pub secure_ports: Option<ServiceSet>,
    /// The container this application belongs to, e.g. `facebook`.
    pub container: Option<Name>,
    /// Applications that must also be allowed for this one to work.
    pub depends_on: Vec<Name>,
    pub traits: Traits,
    /// Only known from the content of a device.
    pub flags: Flags,
}

pub struct Catalog {
    apps: FxHashMap<Name, AppInfo>,
    children: FxHashMap<Name, Vec<Name>>,
    /// Content release the data came from; `None` for the built-in table.
    pub version: Option<String>,
}

impl Catalog {
    pub fn builtin() -> Arc<Self> {
        static BUILTIN: OnceLock<Arc<Catalog>> = OnceLock::new();
        BUILTIN
            .get_or_init(|| Arc::new(Self::collect(parse_table(include_str!("../data/apps.txt")), None)))
            .clone()
    }

    /// Reads the `/config/predefined/application` tree of a device.
    pub fn from_predefined(applications: NodeRef<'_>, version: Option<String>) -> Self {
        let builtin = Self::builtin();
        let text = |n: NodeRef<'_>, path: &str| -> Name { n.text_at(path).unwrap_or("unknown").into() };
        let apps = applications.entries().filter_map(|n| {
            let name: Name = n.name()?.into();
            let mut ports: Option<ServiceSet> = None;
            for p in n.members_at("default/port") {
                if let Some(set) = device_ports(p) {
                    ports = Some(ports.map_or(set.clone(), |acc| acc.union(&set)));
                }
            }
            if let Some(proto) = n.parse_at::<u8>("default/ident-by-ip-protocol") {
                ports = Some(ServiceSet::protocol(proto));
            }
            // Ping and its relatives are told apart by ICMP type, which a
            // session's protocol does not show.
            for (tag, proto) in [("ident-by-icmp-type", 1), ("ident-by-icmp6-type", 58)] {
                if n.at("default").is_some_and(|d| d.child(tag).is_some()) {
                    ports = Some(ServiceSet::protocol(proto));
                }
            }
            let known = builtin.get(&name).map(|a| a.traits).unwrap_or_default();
            let secure = n.child("default").into_iter().flat_map(|d| d.children());
            let secure = secure.filter(|c| c.tag().contains("secure")).flat_map(|c| c.members());
            let secure = secure.filter_map(device_ports).reduce(|a, b| a.union(&b));
            Some(AppInfo {
                secure_ports: secure.or_else(|| secure_ports(&name)),
                category: text(n, "category"),
                subcategory: text(n, "subcategory"),
                technology: text(n, "technology"),
                risk: n.parse_at("risk").unwrap_or(1),
                ports,
                container: n.text_at("application-container").map(Into::into),
                depends_on: n.members_at("use-applications").map(Into::into).collect(),
                traits: Traits {
                    tunnels: n.flag("tunnel-other-application"),
                    transfers_files: n.flag("able-to-transfer-file"),
                    evasive: n.flag("evasive-behavior"),
                    remote_access: known.remote_access || n.text_at("subcategory") == Some("remote-access"),
                    cleartext: known.cleartext,
                },
                flags: Flags::of_application(n),
                name,
            })
        });
        Self::collect(apps, version)
    }

    fn collect(apps: impl IntoIterator<Item = AppInfo>, version: Option<String>) -> Self {
        let apps: FxHashMap<Name, AppInfo> = apps.into_iter().map(|a| (a.name.clone(), a)).collect();
        let mut children: FxHashMap<Name, Vec<Name>> = FxHashMap::default();
        for a in apps.values() {
            if let Some(c) = &a.container {
                children.entry(c.clone()).or_default().push(a.name.clone());
            }
        }
        for list in children.values_mut() {
            list.sort();
        }
        Self { apps, children, version }
    }

    pub fn get(&self, name: &str) -> Option<&AppInfo> {
        self.apps.get(name)
    }

    /// Applications inside a container, empty when `name` is not one.
    pub fn children(&self, name: &str) -> &[Name] {
        self.children.get(name).map_or(&[], Vec::as_slice)
    }

    /// The container an application belongs to. For names the built-in table
    /// lacks, `facebook-video` is recognised as part of `facebook`.
    pub fn container_of(&self, name: &str) -> Option<&str> {
        if let Some(app) = self.apps.get(name) {
            return app.container.as_deref();
        }
        let mut prefix = name;
        while let Some(cut) = prefix.rfind('-') {
            prefix = &prefix[..cut];
            if let Some((container, _)) = self.children.get_key_value(prefix) {
                return Some(container);
            }
        }
        None
    }

    pub fn is_known(&self, name: &str) -> bool {
        self.apps.contains_key(name) || self.children.contains_key(name)
    }

    pub fn iter(&self) -> impl Iterator<Item = &AppInfo> {
        self.apps.values()
    }

    pub fn len(&self) -> usize {
        self.apps.len()
    }

    pub fn is_empty(&self) -> bool {
        self.apps.is_empty()
    }
}

/// `tcp/80,443`, `udp/dynamic`, or `tcp/80` as written in device content.
pub(crate) fn device_ports(text: &str) -> Option<ServiceSet> {
    let (proto, ports) = text.split_once('/')?;
    // "dynamic" ports are negotiated, so any high port is a legitimate default.
    let ports: Vec<&str> =
        ports.split(',').map(|p| if p.trim() == "dynamic" { "1024-65535" } else { p.trim() }).collect();
    ServiceSet::parse_ports(proto_number(proto)?, &ports.join(",")).ok()
}

fn parse_table(text: &'static str) -> impl Iterator<Item = AppInfo> {
    text.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).filter_map(|line| {
        let mut cells = line.split('|').map(str::trim);
        let mut next = || cells.next().unwrap_or("");
        let (name, category, subcategory, technology) = (next(), next(), next(), next());
        let (risk, ports, container, traits) = (next(), next(), next(), next());
        let sets: Vec<ServiceSet> =
            ports.split_whitespace().filter_map(|p| ServiceSet::parse(p).ok()).collect();
        Some(AppInfo {
            name: name.into(),
            category: category.into(),
            subcategory: subcategory.into(),
            technology: technology.into(),
            risk: risk.parse().ok()?,
            ports: sets.into_iter().reduce(|a, b| a.union(&b)),
            secure_ports: secure_ports(name),
            container: (!container.is_empty()).then(|| container.into()),
            depends_on: Vec::new(),
            traits: Traits {
                tunnels: traits.contains('t'),
                transfers_files: traits.contains('f'),
                evasive: traits.contains('e'),
                remote_access: traits.contains('r'),
                cleartext: traits.contains('c'),
            },
            flags: Flags::default(),
        })
    })
}

/// Where some applications run once they are encrypted. A rule with
/// `application-default` takes them there when the firewall decrypts them.
fn secure_ports(app: &str) -> Option<ServiceSet> {
    let port = match app {
        "web-browsing" => 443,
        "smtp" => 465,
        "ftp" => 990,
        "ldap" => 636,
        "imap" => 993,
        "pop3" => 995,
        _ => return None,
    };
    Some(ServiceSet::single(ProtoPort::new(6, port)))
}

/// Services PAN-OS defines out of the box.
pub fn predefined_service(name: &str) -> Option<ServiceSet> {
    let ports = match name {
        "service-http" => "80,8080",
        "service-https" => "443",
        _ => return None,
    };
    ServiceSet::parse_ports(6, ports).ok()
}

/// Address lists Palo Alto Networks publishes to licensed firewalls.
pub fn is_predefined_ip_list(name: &str) -> bool {
    matches!(
        name,
        "panw-known-ip-list" | "panw-highrisk-ip-list" | "panw-bulletproof-ip-list" | "panw-torexit-ip-list"
    )
}

/// Security profiles that exist on every device without being configured.
pub fn is_predefined_profile(name: &str) -> bool {
    matches!(name, "default" | "strict" | "basic file blocking" | "strict file blocking" | "None")
}

/// Two-letter codes PAN-OS accepts as built-in regions, `US` and so on.
pub fn is_region_code(name: &str) -> bool {
    (name.len() == 2 && name.bytes().all(|b| b.is_ascii_uppercase()))
        || (name.len() == 3 && name.starts_with('A') && name.bytes().skip(1).all(|b| b.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_of_the_table_is_readable() {
        let rows = include_str!("../data/apps.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.trim().is_empty())
            .count();
        let catalog = Catalog::builtin();
        assert_eq!(catalog.len(), rows, "a row was dropped or duplicated");
        for line in
            include_str!("../data/apps.txt").lines().filter(|l| l.contains('|') && !l.starts_with('#'))
        {
            let cells: Vec<&str> = line.split('|').map(str::trim).collect();
            assert_eq!(cells.len(), 8, "wrong number of columns: {line}");
            for port in cells[5].split_whitespace() {
                assert!(ServiceSet::parse(port).is_ok(), "unreadable port '{port}' in {line}");
            }
            if !cells[6].is_empty() {
                assert!(catalog.get(cells[6]).is_some(), "unknown container in {line}");
            }
        }
    }

    #[test]
    fn device_content_replaces_the_table() {
        let xml = br#"<application>
            <entry name="ssl"><category>networking</category><subcategory>encrypted-tunnel</subcategory>
              <technology>browser-based</technology><risk>4</risk>
              <default><port><member>tcp/443</member></port></default>
              <tunnel-other-application>yes</tunnel-other-application></entry>
            <entry name="facebook-base"><category>collaboration</category><risk>4</risk>
              <application-container>facebook</application-container>
              <use-applications><member>ssl</member><member>web-browsing</member></use-applications>
              <default><port><member>tcp/80,443</member></port></default></entry>
            <entry name="ftp-data"><default><port><member>tcp/dynamic</member></port></default></entry>
          </application>"#;
        let doc = vertex_xml::Doc::parse(xml).unwrap();
        let c = Catalog::from_predefined(doc.root(), Some("8900-1".into()));
        assert_eq!(c.len(), 3);
        assert!(c.get("ssl").unwrap().traits.tunnels);
        assert_eq!(c.children("facebook").len(), 1);
        assert_eq!(c.get("facebook-base").unwrap().depends_on.len(), 2);
        assert_eq!(c.get("ftp-data").unwrap().ports.as_ref().unwrap().describe(4), ["tcp/1024-65535"]);
    }
}
