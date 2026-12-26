//! Turns PAN-OS XML into an [`Estate`].
//!
//! The reader is forgiving: anything it cannot interpret becomes a [`Note`]
//! attached to the offending line, and the rest of the configuration loads.

mod layers;
mod network;

use crate::catalog::{Catalog, Flags, device_ports};
use crate::model::*;
use rustc_hash::{FxHashMap, FxHashSet};
use std::sync::Arc;
use vertex_net::{IpSet, ServiceSet, proto_number};
use vertex_xml::{Doc, NodeRef, XmlError};

#[derive(Debug, thiserror::Error)]
pub enum BuildError {
    #[error("not valid XML: {0}")]
    Xml(#[from] XmlError),
    #[error("this is a <{0}> document, not a PAN-OS configuration")]
    NotAConfig(String),
    #[error("the configuration has neither a virtual system nor a device group")]
    NoPolicy,
}

impl Estate {
    /// Reads a running, candidate or exported configuration.
    pub fn from_xml(bytes: &[u8]) -> Result<Self, BuildError> {
        Self::from_doc(&Arc::new(Doc::parse(bytes)?))
    }

    pub fn from_doc(doc: &Arc<Doc>) -> Result<Self, BuildError> {
        let root = doc.root();
        let config = match root.tag() {
            "config" => root,
            _ => root
                .at("result/config")
                .or_else(|| root.child("config"))
                .ok_or_else(|| BuildError::NotAConfig(root.tag().to_owned()))?,
        };
        let device = config.at("devices/entry");
        let panorama =
            device.is_some_and(|d| d.child("device-group").is_some() || d.child("template").is_some());
        if !panorama && device.is_none_or(|d| d.child("vsys").is_none()) {
            return Err(BuildError::NoPolicy);
        }
        let mut b = Builder { names: FxHashSet::default(), notes: Vec::new() };
        let mut estate = if panorama { b.panorama(config, doc) } else { b.firewall(config, doc) };
        estate.notes = b.notes;
        let mut apps: Vec<Name> =
            estate.security_rules().flat_map(|(_, r)| r.on.applications.iter().cloned()).collect();
        apps.sort();
        apps.dedup();
        estate.apps_used = apps;
        Ok(estate)
    }
}

struct Builder {
    names: FxHashSet<Name>,
    notes: Vec<Note>,
}

/// Values of `$variables`, already layered from template to device.
type Variables<'a> = FxHashMap<&'a str, &'a str>;

impl Builder {
    fn name(&mut self, s: &str) -> Name {
        if let Some(n) = self.names.get(s) {
            return n.clone();
        }
        let n: Name = s.into();
        self.names.insert(n.clone());
        n
    }

    fn opt(&mut self, node: NodeRef<'_>, path: &str) -> Option<Name> {
        node.text_at(path).map(|t| self.name(t))
    }

    fn list(&mut self, node: NodeRef<'_>, path: &str) -> Vec<Name> {
        node.members_at(path).map(|m| self.name(m)).collect()
    }

    /// A match list, where absent means "any".
    fn any_list(&mut self, node: NodeRef<'_>, path: &str) -> Vec<Name> {
        let list = self.list(node, path);
        if list.is_empty() { vec![self.name("any")] } else { list }
    }

    /// Where a rule begins or ends. Some kinds name zones or interfaces.
    fn ends(&mut self, node: NodeRef<'_>, side: &str) -> Vec<Name> {
        let within = ["zone", "interface"].map(|kind| self.list(node, &format!("{side}/{kind}")));
        within.into_iter().find(|l| !l.is_empty()).unwrap_or_else(|| self.any_list(node, side))
    }

    fn note(&mut self, node: NodeRef<'_>, message: String) {
        self.notes.push(Note { message, node: Some(node.id()) });
    }

    fn shell(&mut self, kind: EstateKind, config: NodeRef<'_>, doc: &Arc<Doc>) -> Estate {
        let system = config.at("devices/entry/deviceconfig/system");
        Estate {
            kind,
            hostname: system.and_then(|s| self.opt(s, "hostname")),
            config_version: config
                .attr("detail-version")
                .or_else(|| config.attr("version"))
                .map(|v| self.name(v)),
            scopes: Vec::new(),
            devices: Vec::new(),
            networks: Vec::new(),
            notes: Vec::new(),
            catalog: Catalog::builtin(),
            apps_used: Vec::new(),
            outside: Vec::new(),
            ancestors_first: false,
            doc: doc.clone(),
        }
    }

    // ------------------------------------------------------------ firewall ---

    fn firewall(&mut self, config: NodeRef<'_>, doc: &Arc<Doc>) -> Estate {
        let mut e = self.shell(EstateKind::Firewall, config, doc);
        let mut shared = self.scope("shared", ScopeKind::Shared, None, config.child("shared"));
        shared.defaults = self.implicit_defaults(config);
        e.scopes.push(shared);
        let mut bindings = Vec::new();
        for vsys in config.at("devices/entry/vsys").into_iter().flat_map(|v| v.entries()) {
            let mut scope =
                self.scope(vsys.name().unwrap_or("vsys1"), ScopeKind::Vsys, Some(ScopeId(0)), Some(vsys));
            scope.id = ScopeId(e.scopes.len() as u16);
            scope.label = self.opt(vsys, "display-name");
            if let Some(rb) = vsys.child("rulebase") {
                scope.local = self.rulebase(rb);
                scope.defaults = self.default_rules(rb);
            }
            // Policy pushed by Panorama is kept apart from what the device defines.
            let pushed = config
                .at("panorama/vsys")
                .and_then(|v| v.entry(&scope.name))
                .or_else(|| config.child("panorama").filter(|p| p.child("vsys").is_none()));
            if let Some(p) = pushed {
                self.objects(p, &mut scope.objects);
                if let Some(rb) = p.child("pre-rulebase") {
                    scope.pre = self.rulebase(rb);
                }
                if let Some(rb) = p.child("post-rulebase") {
                    scope.post = self.rulebase(rb);
                    scope.defaults.extend(self.default_rules(rb));
                }
            }
            bindings.push((scope.name.clone(), scope.id));
            e.scopes.push(scope);
        }
        let objects: Vec<&Objects> = e.scopes.iter().map(|s| &s.objects).collect();
        let name = e.hostname.clone().unwrap_or_else(|| "firewall".into());
        let network = self.network(name, &[config], &Variables::default(), &objects);
        let mut device = Device {
            id: DeviceId(0),
            serial: self.name("local"),
            hostname: e.hostname.clone(),
            bindings,
            template_stack: None,
            network: None,
            parts: Vec::new(),
            layers: vec![config.id()],
        };
        device.takes(network, &mut e.networks);
        e.devices.push(device);
        e
    }

    // ------------------------------------------------------------ panorama ---

    fn panorama(&mut self, config: NodeRef<'_>, doc: &Arc<Doc>) -> Estate {
        let mut e = self.shell(EstateKind::Panorama, config, doc);
        let mut shared = self.scope("shared", ScopeKind::Shared, None, config.child("shared"));
        shared.defaults = self.implicit_defaults(config);
        if let Some(s) = config.child("shared") {
            self.pushed_rulebases(s, &mut shared);
        }
        e.scopes.push(shared);
        let Some(device) = config.at("devices/entry") else { return e };
        e.ancestors_first = device.at("deviceconfig/setting").is_some_and(prefers_ancestors);

        let groups: Vec<NodeRef<'_>> =
            device.child("device-group").into_iter().flat_map(|g| g.entries()).collect();
        let parents: FxHashMap<&str, &str> = config
            .at("readonly/devices/entry/device-group")
            .into_iter()
            .flat_map(|g| g.entries())
            .filter_map(|g| Some((g.name()?, g.text_at("parent-dg")?)))
            .collect();
        if parents.is_empty() && groups.len() > 1 {
            self.note(
                device,
                "The export has no device-group hierarchy, so every group is treated as a child of shared."
                    .into(),
            );
        }
        let mut ids: FxHashMap<&str, ScopeId> = FxHashMap::default();
        // Parents first. A group whose parent never resolves is attached to shared.
        let mut waiting = groups.clone();
        while !waiting.is_empty() {
            let (ready, blocked): (Vec<_>, Vec<_>) = waiting.iter().copied().partition(|g| {
                let parent = g.name().and_then(|n| parents.get(n));
                parent.is_none_or(|p| ids.contains_key(p))
            });
            let batch = if ready.is_empty() { blocked.clone() } else { ready };
            waiting = if batch.len() == waiting.len() { Vec::new() } else { blocked };
            for g in batch {
                let name = g.name().unwrap_or("unnamed");
                let parent = parents.get(name).and_then(|p| ids.get(p)).copied().unwrap_or(ScopeId(0));
                let mut scope = self.scope(name, ScopeKind::DeviceGroup, Some(parent), Some(g));
                scope.id = ScopeId(e.scopes.len() as u16);
                scope.description = self.opt(g, "description");
                self.pushed_rulebases(g, &mut scope);
                ids.insert(name, scope.id);
                e.scopes.push(scope);
            }
        }
        self.panorama_devices(config, device, &groups, &ids, &mut e);
        e
    }

    fn pushed_rulebases(&mut self, node: NodeRef<'_>, scope: &mut Scope) {
        if let Some(rb) = node.child("pre-rulebase") {
            scope.pre = self.rulebase(rb);
        }
        if let Some(rb) = node.child("post-rulebase") {
            scope.post = self.rulebase(rb);
            for rule in self.default_rules(rb) {
                scope.defaults.retain(|d| d.meta.name != rule.meta.name);
                scope.defaults.push(rule);
            }
        }
    }

    fn panorama_devices(
        &mut self,
        config: NodeRef<'_>,
        device: NodeRef<'_>,
        groups: &[NodeRef<'_>],
        ids: &FxHashMap<&str, ScopeId>,
        e: &mut Estate,
    ) {
        let mut devices: Vec<Device> = Vec::new();
        let mut at: FxHashMap<String, usize> = FxHashMap::default();
        let mut slot = |b: &mut Self, devices: &mut Vec<Device>, serial: &str| -> usize {
            *at.entry(serial.to_owned()).or_insert_with(|| {
                devices.push(Device {
                    id: DeviceId(devices.len() as u16),
                    serial: b.name(serial),
                    hostname: None,
                    bindings: Vec::new(),
                    template_stack: None,
                    network: None,
                    parts: Vec::new(),
                    layers: Vec::new(),
                });
                devices.len() - 1
            })
        };
        for d in config.at("mgt-config/devices").into_iter().flat_map(|d| d.entries()) {
            let i = slot(self, &mut devices, d.name().unwrap_or_default());
            devices[i].hostname = self.opt(d, "hostname");
        }
        for g in groups {
            let Some(scope) = g.name().and_then(|n| ids.get(n)).copied() else { continue };
            for d in g.child("devices").into_iter().flat_map(|d| d.entries()) {
                let i = slot(self, &mut devices, d.name().unwrap_or_default());
                let mut vsys: Vec<Name> = d
                    .child("vsys")
                    .into_iter()
                    .flat_map(|v| v.entries())
                    .filter_map(|v| v.name())
                    .map(|v| self.name(v))
                    .collect();
                if vsys.is_empty() {
                    vsys.push(self.name("vsys1"));
                }
                devices[i].bindings.extend(vsys.into_iter().map(|v| (v, scope)));
            }
        }

        let templates: FxHashMap<&str, NodeRef<'_>> = device
            .child("template")
            .into_iter()
            .flat_map(|t| t.entries())
            .filter_map(|t| Some((t.name()?, t)))
            .collect();
        let shared: Vec<&Objects> = e.scopes.iter().take(1).map(|s| &s.objects).collect();
        let mut networks = Vec::new();
        for stack in device.child("template-stack").into_iter().flat_map(|s| s.entries()) {
            // Members are listed highest priority first; layers are applied lowest first.
            let mut layers: Vec<NodeRef<'_>> = Vec::new();
            for t in stack.members_at("templates") {
                match templates.get(t) {
                    Some(node) => layers.push(*node),
                    None => self.note(stack, format!("Template stack refers to missing template ‘{t}’.")),
                }
            }
            layers.reverse();
            let mut base = Variables::default();
            for layer in layers.iter().chain(std::iter::once(&stack)) {
                collect_variables(*layer, &mut base);
            }
            let mut configs: Vec<NodeRef<'_>> = layers.iter().filter_map(|t| t.child("config")).collect();
            configs.extend(stack.child("config"));
            for d in stack.child("devices").into_iter().flat_map(|d| d.entries()) {
                let i = slot(self, &mut devices, d.name().unwrap_or_default());
                let mut vars = base.clone();
                collect_variables(d, &mut vars);
                let label = devices[i].label().clone();
                let whole = self.network(label, &configs, &vars, &shared);
                devices[i].takes(whole, &mut networks);
                devices[i].template_stack = stack.name().map(|n| self.name(n));
                devices[i].layers = configs.iter().rev().map(|c| c.id()).collect();
            }
        }
        e.networks = networks;
        e.devices = devices;
    }

    // --------------------------------------------------------------- scope ---

    fn scope(
        &mut self,
        name: &str,
        kind: ScopeKind,
        parent: Option<ScopeId>,
        node: Option<NodeRef<'_>>,
    ) -> Scope {
        let mut objects = Objects::default();
        if let Some(n) = node {
            self.objects(n, &mut objects);
        }
        Scope {
            id: ScopeId(0),
            name: self.name(name),
            label: None,
            kind,
            parent,
            description: None,
            objects,
            pre: Rulebase::default(),
            local: Rulebase::default(),
            post: Rulebase::default(),
            defaults: Vec::new(),
            node: node.map(|n| n.id()),
        }
    }

    fn objects(&mut self, node: NodeRef<'_>, out: &mut Objects) {
        let entries = |tag: &str| node.child(tag).into_iter().flat_map(|n| n.entries());
        for n in entries("address") {
            let a = self.address(n);
            out.addresses.push(a.name.clone(), a);
        }
        for n in entries("address-group") {
            let name = self.name(n.name().unwrap_or_default());
            let members = match n.text_at("dynamic/filter") {
                Some(filter) => GroupMembers::Dynamic(self.name(filter)),
                None => GroupMembers::Static(self.list(n, "static")),
            };
            let group = AddressGroup {
                name: name.clone(),
                members,
                tags: self.list(n, "tag"),
                description: self.opt(n, "description"),
                node: n.id(),
            };
            out.address_groups.push(name, group);
        }
        for n in entries("service") {
            let s = self.service(n);
            out.services.push(s.name.clone(), s);
        }
        for n in entries("service-group") {
            let name = self.name(n.name().unwrap_or_default());
            let group = ServiceGroup {
                name: name.clone(),
                members: self.list(n, "members"),
                tags: self.list(n, "tag"),
                node: n.id(),
            };
            out.service_groups.push(name, group);
        }
        for n in entries("application") {
            let a = self.application(n);
            out.applications.push(a.name.clone(), a);
        }
        for n in entries("application-group") {
            let name = self.name(n.name().unwrap_or_default());
            let mut members = self.list(n, "members");
            members.extend(n.members().map(|m| self.name(m)));
            out.application_groups.push(name.clone(), ApplicationGroup { name, members, node: n.id() });
        }
        for n in entries("application-filter") {
            let name = self.name(n.name().unwrap_or_default());
            let filter = ApplicationFilter {
                name: Name0(name.clone()),
                categories: self.list(n, "category"),
                subcategories: self.list(n, "subcategory"),
                technologies: self.list(n, "technology"),
                risks: n.members_at("risk").filter_map(|r| r.parse().ok()).collect(),
                flags: Flags::of_filter(n),
                exclude: self.list(n, "exclude"),
                undecided: n.children().any(|c| !is_read_from_filters(c.tag()) && c.text() != "no"),
                node: n.id(),
            };
            out.application_filters.push(name, filter);
        }
        for n in entries("external-list") {
            let name = self.name(n.name().unwrap_or_default());
            let kind = n.child("type").and_then(|t| t.children().next());
            let list = ExternalList {
                name: name.clone(),
                kind: match kind.map(|k| k.tag()) {
                    Some("ip") => ExternalListKind::Ip,
                    Some("domain") => ExternalListKind::Domain,
                    Some("url") => ExternalListKind::Url,
                    Some(t) if t.starts_with("predefined") => ExternalListKind::Predefined,
                    _ => ExternalListKind::Other,
                },
                url: kind.and_then(|k| self.opt(k, "url")),
                node: n.id(),
            };
            out.external_lists.push(name, list);
        }
        for n in entries("region") {
            let name = self.name(n.name().unwrap_or_default());
            let sets: Vec<IpSet> = n.members_at("address").filter_map(|m| IpSet::parse(m).ok()).collect();
            let region = Region { name: name.clone(), addresses: IpSet::union_all(&sets), node: n.id() };
            out.regions.push(name, region);
        }
        for n in entries("schedule") {
            let name = self.name(n.name().unwrap_or_default());
            let kind = match n.at("schedule-type/non-recurring") {
                Some(list) => ScheduleKind::Windows(
                    list.members()
                        .filter_map(|m| m.split_once('-'))
                        .map(|(a, b)| (self.name(a.trim()), self.name(b.trim())))
                        .collect(),
                ),
                None => ScheduleKind::Recurring,
            };
            out.schedules.push(name.clone(), Schedule { name, kind, node: n.id() });
        }
        for n in entries("tag") {
            let name = self.name(n.name().unwrap_or_default());
            let tag = Tag {
                name: name.clone(),
                color: self.opt(n, "color"),
                comments: self.opt(n, "comments"),
                node: n.id(),
            };
            out.tags.push(name, tag);
        }
        if let Some(profiles) = node.child("profiles") {
            for group in profiles.children() {
                if group.tag() == "custom-url-category" {
                    for n in group.entries() {
                        let name = self.name(n.name().unwrap_or_default());
                        let entries = self.list(n, "list");
                        out.url_categories.push(name.clone(), UrlCategory { name, entries, node: n.id() });
                    }
                } else if let Some(kind) = ProfileKind::parse(group.tag()) {
                    for n in group.entries() {
                        let name = self.name(n.name().unwrap_or_default());
                        out.profiles.push(Profile { kind, name, node: n.id() });
                    }
                }
            }
        }
        for n in entries("profile-group") {
            let name = self.name(n.name().unwrap_or_default());
            let (members, others) = self.profile_members(n);
            out.profile_groups.push(name.clone(), ProfileGroup { name, members, others, node: n.id() });
        }
        for n in node.at("log-settings/profiles").into_iter().flat_map(|p| p.entries()) {
            let name = self.name(n.name().unwrap_or_default());
            let mut log_types: Vec<Name> = Vec::new();
            for m in n.child("match-list").into_iter().flat_map(|m| m.entries()) {
                let sends = m.flag("send-to-panorama")
                    || ["send-syslog", "send-snmptrap", "send-email", "send-http"]
                        .iter()
                        .any(|t| m.members_at(t).next().is_some());
                if let Some(t) = m.text_at("log-type").filter(|_| sends) {
                    let t = self.name(t);
                    if !log_types.contains(&t) {
                        log_types.push(t);
                    }
                }
            }
            out.log_forwarding.push(name.clone(), LogForwarding { name, log_types, node: n.id() });
        }
    }

    /// Profiles that look at the content, and all others.
    fn profile_members(&mut self, node: NodeRef<'_>) -> (Vec<(ProfileKind, Name)>, Vec<(Name, Name)>) {
        let (mut out, mut others) = (Vec::new(), Vec::new());
        for list in node.children() {
            match ProfileKind::INSPECTION.into_iter().find(|k| k.tag() == list.tag()) {
                Some(kind) => out.extend(list.members().map(|m| (kind, self.name(m)))),
                None => {
                    let kind = self.name(&format!("profile {}", list.tag()));
                    others.extend(list.members().map(|m| (kind.clone(), self.name(m))));
                }
            }
        }
        (out, others)
    }

    fn address(&mut self, n: NodeRef<'_>) -> Address {
        let text = ["ip-netmask", "ip-range", "ip-wildcard", "fqdn"]
            .iter()
            .find_map(|t| n.text_at(t))
            .unwrap_or_default();
        let value = if n.child("fqdn").is_some() {
            AddressValue::Fqdn(self.name(text))
        } else {
            match IpSet::parse(text) {
                Ok(set) => AddressValue::Ip(set),
                Err(e) => {
                    let name = n.name().unwrap_or_default();
                    // Variables get their value per device, so they are not mistakes.
                    if !text.starts_with('$') {
                        self.note(n, format!("Address ‘{name}’ is unusable: {e}."));
                    }
                    AddressValue::Invalid
                }
            }
        };
        Address {
            name: self.name(n.name().unwrap_or_default()),
            value,
            text: self.name(text),
            tags: self.list(n, "tag"),
            description: self.opt(n, "description"),
            node: n.id(),
        }
    }

    fn service(&mut self, n: NodeRef<'_>) -> Service {
        let mut ports = ServiceSet::empty();
        let mut source_ports = None;
        let mut text = Vec::new();
        for p in n.child("protocol").into_iter().flat_map(|p| p.children()) {
            let list = p.text_at("port").unwrap_or("0-65535");
            text.push(format!("{}/{list}", p.tag()));
            let set = proto_number(p.tag()).map(|proto| ServiceSet::parse_ports(proto, list));
            match set {
                Some(Ok(set)) => ports = ports.union(&set),
                Some(Err(e)) => {
                    self.note(n, format!("Service ‘{}’ is unusable: {e}.", n.name().unwrap_or_default()));
                }
                None => {}
            }
            source_ports = source_ports.or_else(|| self.opt(p, "source-port"));
        }
        Service {
            name: self.name(n.name().unwrap_or_default()),
            ports,
            source_ports,
            text: self.name(&text.join(", ")),
            tags: self.list(n, "tag"),
            description: self.opt(n, "description"),
            node: n.id(),
        }
    }

    fn application(&mut self, n: NodeRef<'_>) -> Application {
        let mut ports: Option<ServiceSet> = None;
        for p in n.members_at("default/port") {
            if let Some(set) = device_ports(p) {
                ports = Some(ports.map_or(set.clone(), |acc| acc.union(&set)));
            }
        }
        if let Some(proto) = n.parse_at::<u8>("default/ident-by-ip-protocol") {
            ports = Some(ServiceSet::protocol(proto));
        }
        Application {
            name: self.name(n.name().unwrap_or_default()),
            category: self.opt(n, "category"),
            subcategory: self.opt(n, "subcategory"),
            technology: self.opt(n, "technology"),
            risk: n.parse_at("risk").unwrap_or(1),
            flags: Flags::of_application(n),
            default_ports: ports,
            node: n.id(),
        }
    }

    // --------------------------------------------------------------- rules ---

    fn meta(&mut self, n: NodeRef<'_>) -> RuleMeta {
        RuleMeta {
            name: Name0(self.name(n.name().unwrap_or_default())),
            uuid: n.attr("uuid").map(|u| self.name(u)),
            description: self.opt(n, "description"),
            tags: self.list(n, "tag"),
            group_tag: self.opt(n, "group-tag"),
            schedule: self.opt(n, "schedule"),
            disabled: n.flag("disabled"),
            target: n
                .at("target/devices")
                .into_iter()
                .flat_map(|d| d.entries())
                .filter_map(|d| {
                    let systems = d.child("vsys").into_iter().flat_map(|v| v.entries());
                    let vsys = systems.filter_map(|v| v.name()).map(|v| self.name(v)).collect();
                    Some(RuleTarget { serial: self.name(d.name()?), vsys })
                })
                .collect(),
            target_tags: self.list(n, "target/tags"),
            target_negate: n.flag("target/negate"),
            node: n.id(),
            line: n.line(),
        }
    }

    fn on(&mut self, n: NodeRef<'_>) -> RuleMatch {
        let mut services = self.any_list(n, "service");
        // Some rule types hold a single service as text instead of a list.
        if let Some(s) = n.text_at("service") {
            services = vec![self.name(s)];
        }
        let mut applications = self.any_list(n, "application");
        if let Some(a) = n.text_at("application") {
            applications = vec![self.name(a)];
        }
        let mut source_hip = self.list(n, "source-hip");
        source_hip.extend(self.list(n, "hip-profiles"));
        if source_hip.is_empty() {
            source_hip.push(self.name("any"));
        }
        RuleMatch {
            from: self.ends(n, "from"),
            to: self.ends(n, "to"),
            source: self.any_list(n, "source"),
            destination: self.any_list(n, "destination"),
            negate_source: n.flag("negate-source"),
            negate_destination: n.flag("negate-destination"),
            users: self.any_list(n, "source-user"),
            applications,
            services,
            categories: self.any_list(n, "category"),
            source_hip,
            destination_hip: self.any_list(n, "destination-hip"),
            others: Vec::new(),
        }
    }

    /// What limits a security rule besides the usual, and what else is set in
    /// it. Whatever has no known meaning may limit it.
    fn rest_of_rule(&mut self, n: NodeRef<'_>) -> (Vec<(Name, Vec<Name>)>, Vec<(Name, Name)>) {
        let (mut limits, mut options) = (Vec::new(), Vec::new());
        let known = |tag| CONDITIONS.contains(&tag) || OF_SECURITY.contains(&tag);
        for part in n.children().filter(|c| !known(c.tag())) {
            if SAYS_HOW.contains(&part.tag()) {
                let mut found = Vec::new();
                leaves(part, "", &mut found);
                options.extend(found.iter().map(|(path, value)| (self.name(path), self.name(value))));
                continue;
            }
            let mut values: Vec<Name> = part.members().map(|m| self.name(m)).collect();
            if values.is_empty() {
                values.extend(Some(part.text()).filter(|t| !t.is_empty()).map(|t| self.name(t)));
            }
            if !values.is_empty() && !values.iter().any(|v| &**v == "any") {
                limits.push((self.name(part.tag()), values));
            }
        }
        (limits, options)
    }

    /// `otherwise` is what it does when that is not written.
    fn security_rule(&mut self, n: NodeRef<'_>, otherwise: Option<Action>) -> SecurityRule {
        let action = n.text_at("action").and_then(Action::parse).or(otherwise).unwrap_or_else(|| {
            self.note(
                n,
                format!("Rule ‘{}’ has no usable action; reading it as deny.", n.name().unwrap_or_default()),
            );
            Action::Deny
        });
        let (others, mut options) = self.rest_of_rule(n);
        let inspection = match n.child("profile-setting") {
            None => Inspection::None,
            Some(p) => match p.members_at("group").next() {
                Some(g) => Inspection::Group(self.name(g)),
                None => {
                    let (profiles, more) =
                        p.child("profiles").map(|p| self.profile_members(p)).unwrap_or_default();
                    options.extend(more);
                    if profiles.is_empty() { Inspection::None } else { Inspection::Profiles(profiles) }
                }
            },
        };
        SecurityRule {
            meta: self.meta(n),
            on: RuleMatch { others, ..self.on(n) },
            action,
            zones: match n.text_at("rule-type") {
                Some("intrazone") => ZoneScope::Intrazone,
                Some("interzone") => ZoneScope::Interzone,
                _ => ZoneScope::Universal,
            },
            inspection,
            log_start: n.flag("log-start"),
            log_end: n.text_at("log-end").is_none_or(|t| t == "yes"),
            log_forwarding: self.opt(n, "log-setting"),
            options,
        }
    }

    fn nat_rule(&mut self, n: NodeRef<'_>) -> NatRule {
        let port = |path: &str| n.parse_at::<u16>(path);
        let source_nat = if let Some(p) = n.at("source-translation/dynamic-ip-and-port") {
            SourceNat::DynamicIpPort {
                pool: self.list(p, "translated-address"),
                interface: self.opt(p, "interface-address/interface"),
            }
        } else if let Some(p) = n.at("source-translation/dynamic-ip") {
            SourceNat::DynamicIp { pool: self.list(p, "translated-address") }
        } else if let Some(p) = n.at("source-translation/static-ip") {
            SourceNat::StaticIp {
                to: self.opt(p, "translated-address").unwrap_or_else(|| self.name("")),
                bidirectional: p.flag("bi-directional"),
            }
        } else {
            SourceNat::None
        };
        let destination_nat = if let Some(to) = self.opt(n, "destination-translation/translated-address") {
            DestinationNat::Static { to, port: port("destination-translation/translated-port") }
        } else if let Some(to) = self.opt(n, "dynamic-destination-translation/translated-address") {
            DestinationNat::Dynamic { to, port: port("dynamic-destination-translation/translated-port") }
        } else {
            DestinationNat::None
        };
        NatRule {
            meta: self.meta(n),
            from: self.any_list(n, "from"),
            to: self.any_list(n, "to"),
            to_interface: self.opt(n, "to-interface").filter(|i| &**i != "any"),
            source: self.any_list(n, "source"),
            destination: self.any_list(n, "destination"),
            service: self.opt(n, "service").unwrap_or_else(|| self.name("any")),
            source_nat,
            destination_nat,
        }
    }

    fn pbf_rule(&mut self, n: NodeRef<'_>) -> PbfRule {
        let from_interfaces = n.at("from/interface").is_some();
        let from = self.any_list(n, if from_interfaces { "from/interface" } else { "from/zone" });
        let action = if let Some(f) = n.at("action/forward") {
            PbfAction::Forward {
                interface: self.opt(f, "egress-interface"),
                next_hop: self.opt(f, "nexthop/ip-address").or_else(|| self.opt(f, "nexthop/fqdn")),
                watched: f.child("monitor").map(|m| Watched {
                    address: self.opt(m, "ip-address"),
                    skipped: m.flag("disable-if-unreachable"),
                }),
            }
        } else if n.at("action/discard").is_some() {
            PbfAction::Discard
        } else if let Some(vsys) = self.opt(n, "action/forward-to-vsys") {
            PbfAction::ToVsys(vsys)
        } else {
            PbfAction::None
        };
        PbfRule {
            meta: self.meta(n),
            from,
            from_interfaces,
            on: self.on(n),
            action,
            symmetric: n.flag("enforce-symmetric-return/enabled"),
        }
    }

    fn rulebase(&mut self, node: NodeRef<'_>) -> Rulebase {
        let mut out = Rulebase::default();
        for kind in PolicyKind::ALL {
            let rules = node.child(kind.tag()).and_then(|k| k.child("rules"));
            for n in rules.into_iter().flat_map(|r| r.entries()) {
                match kind {
                    PolicyKind::Security => {
                        let rule = self.security_rule(n, None);
                        out.security.push(rule);
                    }
                    PolicyKind::Nat => {
                        let rule = self.nat_rule(n);
                        out.nat.push(rule);
                    }
                    PolicyKind::Pbf => {
                        let rule = self.pbf_rule(n);
                        out.pbf.push(rule);
                    }
                    PolicyKind::Decryption => {
                        let kind = n.child("type").and_then(|t| t.children().next()).map_or("", |t| t.tag());
                        let rule = DecryptionRule {
                            meta: self.meta(n),
                            on: self.on(n),
                            decrypt: n.text_at("action") == Some("decrypt"),
                            kind: self.name(kind),
                            profile: self.opt(n, "profile"),
                        };
                        out.decryption.push(rule);
                    }
                    kind => {
                        let ports =
                            n.text_at("protocol").and_then(proto_number).map(|p| (p, n.text_at("port")));
                        let ports =
                            ports.map(|(p, list)| ServiceSet::parse_ports(p, list.unwrap_or("0-65535")));
                        let rule = OtherRule {
                            kind,
                            meta: self.meta(n),
                            on: self.on(n),
                            ports: ports.and_then(Result::ok),
                        };
                        out.other.push(rule);
                    }
                }
            }
        }
        out
    }

    fn default_rules(&mut self, rulebase: NodeRef<'_>) -> Vec<SecurityRule> {
        let rules = rulebase.at("default-security-rules/rules");
        rules
            .into_iter()
            .flat_map(|r| r.entries())
            .map(|n| {
                let zones = default_zone_scope(n.name().unwrap_or_default());
                let usual = if zones == ZoneScope::Intrazone { Action::Allow } else { Action::Deny };
                let mut rule = self.security_rule(n, Some(usual));
                rule.zones = zones;
                // Default rules log nothing unless told to.
                rule.log_end = n.flag("log-end");
                rule
            })
            .collect()
    }

    /// PAN-OS always ends with these two rules, whether or not they are written.
    fn implicit_defaults(&mut self, config: NodeRef<'_>) -> Vec<SecurityRule> {
        let any = self.name("any");
        [("intrazone-default", Action::Allow), ("interzone-default", Action::Deny)]
            .into_iter()
            .map(|(name, action)| SecurityRule {
                meta: RuleMeta {
                    name: Name0(self.name(name)),
                    node: config.id(),
                    line: config.line(),
                    ..RuleMeta::default()
                },
                on: RuleMatch {
                    from: vec![any.clone()],
                    to: vec![any.clone()],
                    source: vec![any.clone()],
                    destination: vec![any.clone()],
                    users: vec![any.clone()],
                    applications: vec![any.clone()],
                    services: vec![any.clone()],
                    categories: vec![any.clone()],
                    source_hip: vec![any.clone()],
                    destination_hip: vec![any.clone()],
                    ..RuleMatch::default()
                },
                action,
                zones: default_zone_scope(name),
                inspection: Inspection::None,
                log_start: false,
                log_end: false,
                log_forwarding: None,
                options: Vec::new(),
            })
            .collect()
    }
}

/// Parts of a rule that are read one by one, whatever its kind.
const CONDITIONS: [&str; 19] = [
    "from",
    "to",
    "source",
    "destination",
    "source-user",
    "category",
    "application",
    "service",
    "hip-profiles",
    "source-hip",
    "destination-hip",
    "negate-source",
    "negate-destination",
    "tag",
    "group-tag",
    "description",
    "disabled",
    "schedule",
    "target",
];

/// More of them in a security rule.
const OF_SECURITY: [&str; 6] =
    ["action", "log-start", "log-end", "log-setting", "profile-setting", "rule-type"];

/// Settings below a node that are switched on, by their path.
fn leaves(node: NodeRef<'_>, above: &str, out: &mut Vec<(String, String)>) {
    let own = node.name().unwrap_or(node.tag());
    let path = if above.is_empty() { own.to_owned() } else { format!("{above}/{own}") };
    let members = node.members().collect::<Vec<_>>().join(", ");
    match node.text() {
        _ if members == "any" || own == "any" => {}
        _ if !members.is_empty() => out.push((path, members)),
        _ if node.children().next().is_some() => {
            for c in node.children() {
                leaves(c, &path, out);
            }
        }
        "no" | "any" => {}
        "" if above.is_empty() => {}
        "" => out.push((path, "yes".to_owned())),
        text => out.push((path, text.to_owned())),
    }
}

/// What a rule sets besides its conditions, by path. Whatever is at or below one of
/// the paths in `known` is left out.
pub fn rule_settings(rule: NodeRef<'_>, known: &[&str]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for part in rule.children().filter(|c| !CONDITIONS.contains(&c.tag())) {
        leaves(part, "", &mut out);
    }
    let is_known = |path: &str| {
        known
            .iter()
            .any(|k| path.strip_prefix(k).is_some_and(|rest| rest.is_empty() || rest.starts_with('/')))
    };
    out.retain(|(path, _)| !is_known(path));
    out
}

/// Parts that say what happens to a session, not which session it is.
const SAYS_HOW: [&str; 4] = ["option", "qos", "icmp-unreachable", "disable-inspect"];

/// Parts of an application filter that are understood, or say nothing.
fn is_read_from_filters(tag: &str) -> bool {
    Flags::is_known(tag)
        || matches!(
            tag,
            "category"
                | "subcategory"
                | "technology"
                | "risk"
                | "exclude"
                | "disable-override"
                | "description"
        )
}

/// Whether Panorama is set to let the objects of ancestors win over what the
/// groups below them define. The settings page calls it "Objects defined in
/// ancestors will take higher precedence"; how its element is called was never
/// seen on a real one, so it is recognised by the words in it.
fn prefers_ancestors(setting: NodeRef<'_>) -> bool {
    setting.descend().any(|n| {
        let tag = n.tag();
        let about_objects = ["ancestor", "shared", "object"].iter().any(|w| tag.contains(w));
        tag.contains("precedence") && about_objects && n.text() == "yes"
    })
}

fn default_zone_scope(name: &str) -> ZoneScope {
    if name.starts_with("intra") { ZoneScope::Intrazone } else { ZoneScope::Interzone }
}

fn collect_variables<'a>(node: NodeRef<'a>, out: &mut Variables<'a>) {
    for v in node.child("variable").into_iter().flat_map(|v| v.entries()) {
        let value = v.child("type").and_then(|t| t.children().next()).map(|t| t.text());
        if let (Some(name), Some(value)) = (v.name(), value) {
            out.insert(name, value);
        }
    }
}
