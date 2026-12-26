//! One uniform way to name, list and look up any object.

use crate::catalog::{is_predefined_ip_list, is_predefined_profile, is_region_code, predefined_service};
use crate::model::*;
use std::fmt;
use vertex_net::IpSet;
use vertex_xml::NodeId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ObjectKind {
    Address,
    AddressGroup,
    Service,
    ServiceGroup,
    Application,
    ApplicationGroup,
    ApplicationFilter,
    ExternalList,
    Region,
    Schedule,
    Tag,
    UrlCategory,
    Profile(ProfileKind),
    ProfileGroup,
    LogForwarding,
}

impl ObjectKind {
    /// What a source or destination field may name.
    pub const ADDRESSES: &'static [ObjectKind] =
        &[Self::Address, Self::AddressGroup, Self::ExternalList, Self::Region];
    pub const SERVICES: &'static [ObjectKind] = &[Self::Service, Self::ServiceGroup];
    pub const APPLICATIONS: &'static [ObjectKind] =
        &[Self::Application, Self::ApplicationGroup, Self::ApplicationFilter];
    pub const CATEGORIES: &'static [ObjectKind] = &[Self::UrlCategory, Self::ExternalList];

    /// What the members of a group of this kind may be.
    pub fn members(self) -> &'static [ObjectKind] {
        match self {
            Self::AddressGroup => Self::ADDRESSES,
            Self::ServiceGroup => Self::SERVICES,
            Self::ApplicationGroup => Self::APPLICATIONS,
            _ => &[],
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Address => "Address",
            Self::AddressGroup => "Address group",
            Self::Service => "Service",
            Self::ServiceGroup => "Service group",
            Self::Application => "Custom application",
            Self::ApplicationGroup => "Application group",
            Self::ApplicationFilter => "Application filter",
            Self::ExternalList => "External list",
            Self::Region => "Region",
            Self::Schedule => "Schedule",
            Self::Tag => "Tag",
            Self::UrlCategory => "URL category",
            Self::Profile(k) => k.label(),
            Self::ProfileGroup => "Profile group",
            Self::LogForwarding => "Log forwarding",
        }
    }

    /// Stable identifier used in links and stored cases.
    pub fn slug(self) -> &'static str {
        match self {
            Self::Address => "address",
            Self::AddressGroup => "address-group",
            Self::Service => "service",
            Self::ServiceGroup => "service-group",
            Self::Application => "application",
            Self::ApplicationGroup => "application-group",
            Self::ApplicationFilter => "application-filter",
            Self::ExternalList => "external-list",
            Self::Region => "region",
            Self::Schedule => "schedule",
            Self::Tag => "tag",
            Self::UrlCategory => "custom-url-category",
            Self::Profile(k) => k.tag(),
            Self::ProfileGroup => "profile-group",
            Self::LogForwarding => "log-forwarding",
        }
    }

    pub fn parse(slug: &str) -> Option<Self> {
        const PLAIN: [ObjectKind; 14] = [
            ObjectKind::Address,
            ObjectKind::AddressGroup,
            ObjectKind::Service,
            ObjectKind::ServiceGroup,
            ObjectKind::Application,
            ObjectKind::ApplicationGroup,
            ObjectKind::ApplicationFilter,
            ObjectKind::ExternalList,
            ObjectKind::Region,
            ObjectKind::Schedule,
            ObjectKind::Tag,
            ObjectKind::UrlCategory,
            ObjectKind::ProfileGroup,
            ObjectKind::LogForwarding,
        ];
        PLAIN.into_iter().find(|k| k.slug() == slug).or_else(|| ProfileKind::parse(slug).map(Self::Profile))
    }
}

/// Identifies one object definition in an estate.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectKey {
    pub kind: ObjectKind,
    pub scope: ScopeId,
    pub name: Name,
}

impl fmt::Display for ObjectKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ‘{}’", self.kind.label(), self.name)
    }
}

/// The parts every object has, whatever its kind.
#[derive(Debug, Clone)]
pub struct ObjectInfo<'e> {
    pub key: ObjectKey,
    pub node: NodeId,
    pub tags: &'e [Name],
    pub description: Option<&'e Name>,
    /// A one-line reading of the definition.
    pub value: String,
}

fn preview(names: &[Name], shown: usize) -> String {
    let first = names.iter().take(shown).map(|n| &**n).collect::<Vec<_>>().join(", ");
    match names.len() {
        0 => "empty".to_owned(),
        n if n > shown => format!("{first} +{} more", n - shown),
        _ => first,
    }
}

impl Estate {
    /// Every object defined directly in `scope`, with the beginning of what a
    /// group or list names.
    pub fn objects(&self, scope: ScopeId) -> Vec<ObjectInfo<'_>> {
        self.objects_with(scope, 4)
    }

    /// The same, with up to so many members in the value of each.
    pub fn objects_with(&self, scope: ScopeId, shown: usize) -> Vec<ObjectInfo<'_>> {
        let o = &self.scope(scope).objects;
        let preview = |names: &[Name]| preview(names, shown);
        let mut out = Vec::new();
        let mut add = |kind, name: &Name, node, tags, description, value: String| {
            let key = ObjectKey { kind, scope, name: name.clone() };
            out.push(ObjectInfo { key, node, tags, description, value });
        };
        for x in o.addresses.iter() {
            add(ObjectKind::Address, &x.name, x.node, &x.tags, x.description.as_ref(), x.text.to_string());
        }
        for x in o.address_groups.iter() {
            let value = match &x.members {
                GroupMembers::Static(m) => preview(m),
                GroupMembers::Dynamic(f) => format!("tags match {f}"),
            };
            add(ObjectKind::AddressGroup, &x.name, x.node, &x.tags, x.description.as_ref(), value);
        }
        for x in o.services.iter() {
            add(ObjectKind::Service, &x.name, x.node, &x.tags, x.description.as_ref(), x.text.to_string());
        }
        for x in o.service_groups.iter() {
            add(ObjectKind::ServiceGroup, &x.name, x.node, &x.tags, None, preview(&x.members));
        }
        for x in o.applications.iter() {
            let ports = x.default_ports.as_ref().map(|p| p.describe(shown).join(", "));
            add(ObjectKind::Application, &x.name, x.node, &[], None, ports.unwrap_or_default());
        }
        for x in o.application_groups.iter() {
            add(ObjectKind::ApplicationGroup, &x.name, x.node, &[], None, preview(&x.members));
        }
        for x in o.application_filters.iter() {
            let mut parts: Vec<String> = [&x.categories, &x.subcategories, &x.technologies]
                .into_iter()
                .filter(|l| !l.is_empty())
                .map(|l| preview(l))
                .collect();
            if !x.risks.is_empty() {
                let risks: Vec<String> = x.risks.iter().map(u8::to_string).collect();
                parts.push(format!("risk {}", risks.join(", ")));
            }
            parts.extend(x.flags.names().map(|f| f.replace('-', " ")));
            if x.undecided {
                parts.push("other conditions".to_owned());
            }
            if !x.exclude.is_empty() {
                parts.push(format!("without {}", preview(&x.exclude)));
            }
            add(ObjectKind::ApplicationFilter, &x.name, x.node, &[], None, parts.join("; "));
        }
        for x in o.external_lists.iter() {
            let url = x.url.as_ref().map(|u| u.to_string()).unwrap_or_default();
            add(ObjectKind::ExternalList, &x.name, x.node, &[], None, url);
        }
        for x in o.regions.iter() {
            add(ObjectKind::Region, &x.name, x.node, &[], None, x.addresses.describe(shown).join(", "));
        }
        for x in o.schedules.iter() {
            let value = x.ends().map_or("recurring".to_owned(), |e| format!("ends {e}"));
            add(ObjectKind::Schedule, &x.name, x.node, &[], None, value);
        }
        for x in o.tags.iter() {
            add(ObjectKind::Tag, &x.name, x.node, &[], x.comments.as_ref(), String::new());
        }
        for x in o.url_categories.iter() {
            add(ObjectKind::UrlCategory, &x.name, x.node, &[], None, preview(&x.entries));
        }
        for x in &o.profiles {
            add(ObjectKind::Profile(x.kind), &x.name, x.node, &[], None, String::new());
        }
        for x in o.profile_groups.iter() {
            // Profiles of different kinds often share one name.
            let mut names: Vec<Name> = Vec::new();
            for (_, n) in &x.members {
                if !names.contains(n) {
                    names.push(n.clone());
                }
            }
            add(ObjectKind::ProfileGroup, &x.name, x.node, &[], None, preview(&names));
        }
        for x in o.log_forwarding.iter() {
            add(ObjectKind::LogForwarding, &x.name, x.node, &[], None, preview(&x.log_types));
        }
        out
    }

    /// Whether a name can be right although nothing defines it: an address
    /// written out, or something a firewall brings along. The built-in list of
    /// applications is incomplete, so only the content of a device can prove one
    /// of them wrong, and no configuration says which URL categories there are.
    pub fn needs_no_definition(&self, kinds: &[ObjectKind], name: &str) -> bool {
        kinds.iter().any(|kind| match kind {
            ObjectKind::Address => {
                name.starts_with('$')
                    || is_region_code(name)
                    || is_predefined_ip_list(name)
                    || IpSet::parse(name).is_ok()
            }
            ObjectKind::Service => predefined_service(name).is_some(),
            ObjectKind::Application => self.catalog.version.is_none() || self.catalog.is_known(name),
            ObjectKind::Profile(_) => is_predefined_profile(name),
            // PAN-OS brings tags of its own along, too.
            ObjectKind::UrlCategory | ObjectKind::Tag => true,
            _ => false,
        })
    }

    /// What a group or a list names itself. Nothing for one that goes by tags.
    pub fn members(&self, key: &ObjectKey) -> Option<&[Name]> {
        let o = &self.scopes.get(key.scope.0 as usize)?.objects;
        let n = &*key.name;
        Some(match key.kind {
            ObjectKind::AddressGroup => match &o.address_groups.get(n)?.members {
                GroupMembers::Static(m) => m,
                GroupMembers::Dynamic(_) => return None,
            },
            ObjectKind::ServiceGroup => &o.service_groups.get(n)?.members,
            ObjectKind::ApplicationGroup => &o.application_groups.get(n)?.members,
            ObjectKind::UrlCategory => &o.url_categories.get(n)?.entries,
            _ => return None,
        })
    }

    /// The configuration node that defines an object.
    pub fn object_node(&self, key: &ObjectKey) -> Option<NodeId> {
        let o = &self.scopes.get(key.scope.0 as usize)?.objects;
        let n = &*key.name;
        match key.kind {
            ObjectKind::Address => o.addresses.get(n).map(|x| x.node),
            ObjectKind::AddressGroup => o.address_groups.get(n).map(|x| x.node),
            ObjectKind::Service => o.services.get(n).map(|x| x.node),
            ObjectKind::ServiceGroup => o.service_groups.get(n).map(|x| x.node),
            ObjectKind::Application => o.applications.get(n).map(|x| x.node),
            ObjectKind::ApplicationGroup => o.application_groups.get(n).map(|x| x.node),
            ObjectKind::ApplicationFilter => o.application_filters.get(n).map(|x| x.node),
            ObjectKind::ExternalList => o.external_lists.get(n).map(|x| x.node),
            ObjectKind::Region => o.regions.get(n).map(|x| x.node),
            ObjectKind::Schedule => o.schedules.get(n).map(|x| x.node),
            ObjectKind::Tag => o.tags.get(n).map(|x| x.node),
            ObjectKind::UrlCategory => o.url_categories.get(n).map(|x| x.node),
            ObjectKind::Profile(k) => {
                o.profiles.iter().find(|p| p.kind == k && *p.name == *n).map(|x| x.node)
            }
            ObjectKind::ProfileGroup => o.profile_groups.get(n).map(|x| x.node),
            ObjectKind::LogForwarding => o.log_forwarding.get(n).map(|x| x.node),
        }
    }

    /// Finds the definition `name` refers to when used in `scope`.
    pub fn locate(&self, scope: ScopeId, kinds: &[ObjectKind], name: &str) -> Option<ObjectKey> {
        self.lookup_order(scope).into_iter().find_map(|scope| {
            kinds.iter().find_map(|kind| {
                let key = ObjectKey { kind: *kind, scope, name: name.into() };
                self.object_node(&key).map(|_| key)
            })
        })
    }
}
