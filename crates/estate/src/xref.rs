//! Where every object is used, and which names lead nowhere.

use crate::model::*;
use crate::objects::{ObjectKey, ObjectKind};
use crate::resolve::TagFilter;
use rustc_hash::{FxHashMap, FxHashSet};
use vertex_xml::{NodeId, NodeRef};

/// What refers to an object.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Referrer {
    Rule {
        policy: PolicyKind,
        rule: RuleRef,
    },
    Object(ObjectKey),
    /// Somewhere else in the configuration, such as an interface or a portal.
    Config(NodeId),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Usage {
    pub by: Referrer,
    pub field: &'static str,
}

/// A name that no reachable scope defines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unresolved {
    pub by: Referrer,
    pub field: &'static str,
    pub name: Name,
}

/// Every reference in an estate, indexed by the object it points to.
#[derive(Default)]
pub struct XrefIndex {
    usages: FxHashMap<ObjectKey, Vec<Usage>>,
    unresolved: Vec<Unresolved>,
    live: FxHashSet<ObjectKey>,
}

/// Parts of rules whose names are looked up by what they mean.
const FOLLOWED: [&str; 14] = [
    "from",
    "to",
    "source",
    "destination",
    "source-user",
    "application",
    "service",
    "category",
    "hip-profiles",
    "source-hip",
    "destination-hip",
    "tag",
    "group-tag",
    "schedule",
];

/// Whether a part of the configuration has no names in it that nothing else
/// has found.
fn is_done(by: Option<&Referrer>, part: &str) -> bool {
    if matches!(part, "description" | "comments" | "comment") {
        return true;
    }
    match by {
        Some(Referrer::Rule { policy, .. }) => {
            FOLLOWED.contains(&part) || *policy == PolicyKind::Security && part == "log-setting"
        }
        Some(Referrer::Object(key)) => matches!(
            key.kind,
            ObjectKind::Address
                | ObjectKind::AddressGroup
                | ObjectKind::Service
                | ObjectKind::ServiceGroup
                | ObjectKind::ApplicationGroup
                | ObjectKind::ExternalList
                | ObjectKind::Region
                | ObjectKind::Schedule
                | ObjectKind::Tag
        ),
        _ => false,
    }
}

/// What a name can only be, where the element around it says so. Objects of
/// different kinds often share one.
fn named_kind(node: NodeRef<'_>) -> Option<ObjectKind> {
    let around = if node.tag() == "member" { node.parent()? } else { node };
    match around.tag() {
        "group" if around.parent().is_some_and(|p| p.tag() == "profile-setting") => {
            Some(ObjectKind::ProfileGroup)
        }
        "log-setting" => Some(ObjectKind::LogForwarding),
        tag => ProfileKind::parse(tag).map(ObjectKind::Profile),
    }
}

impl XrefIndex {
    pub fn build(estate: &Estate) -> Self {
        let mut index = Self::default();
        let mut by_name: FxHashMap<Name, Vec<ObjectKey>> = FxHashMap::default();
        for scope in &estate.scopes {
            for o in estate.objects(scope.id) {
                by_name.entry(o.key.name.clone()).or_default().push(o.key);
            }
        }
        for scope in &estate.scopes {
            let below = estate
                .scopes
                .iter()
                .map(|s| s.id)
                .filter(|s| *s != scope.id && estate.lineage(*s).contains(&scope.id));
            let mut c = Collector {
                estate,
                chain: estate.lookup_order(scope.id),
                below: below.collect(),
                by_name: &by_name,
                index: &mut index,
            };
            c.objects(scope);
            for (section, rb) in
                [(Section::Pre, &scope.pre), (Section::Local, &scope.local), (Section::Post, &scope.post)]
            {
                c.rulebase(scope.id, section, rb);
            }
            for (i, r) in scope.defaults.iter().enumerate() {
                c.security(scope.id, Section::Default, i, r);
            }
        }
        index.mentions(estate, &by_name);
        index.mark_live();
        index
    }

    pub fn usages(&self, key: &ObjectKey) -> &[Usage] {
        self.usages.get(key).map_or(&[], Vec::as_slice)
    }

    pub fn unresolved(&self) -> &[Unresolved] {
        &self.unresolved
    }

    /// Whether anything that is not itself unused depends on this object.
    pub fn is_live(&self, key: &ObjectKey) -> bool {
        self.live.contains(key)
    }

    /// Finds object names wherever else they are written, so that "unused" is
    /// never claimed for something in use.
    fn mentions(&mut self, estate: &Estate, by_name: &FxHashMap<Name, Vec<ObjectKey>>) {
        let mut homes: FxHashMap<NodeId, Referrer> = FxHashMap::default();
        for key in by_name.values().flatten() {
            if let Some(node) = estate.object_node(key) {
                homes.insert(node, Referrer::Object(key.clone()));
            }
        }
        for scope in &estate.scopes {
            for (section, rb) in
                [(Section::Pre, &scope.pre), (Section::Local, &scope.local), (Section::Post, &scope.post)]
            {
                let mut put = |policy, i: usize, meta: &RuleMeta| {
                    let rule = RuleRef { scope: scope.id, section, index: i as u32 };
                    homes.insert(meta.node, Referrer::Rule { policy, rule });
                };
                rb.security.iter().enumerate().for_each(|(i, r)| put(PolicyKind::Security, i, &r.meta));
                rb.nat.iter().enumerate().for_each(|(i, r)| put(PolicyKind::Nat, i, &r.meta));
                rb.pbf.iter().enumerate().for_each(|(i, r)| put(PolicyKind::Pbf, i, &r.meta));
                rb.decryption.iter().enumerate().for_each(|(i, r)| put(PolicyKind::Decryption, i, &r.meta));
                rb.other.iter().enumerate().for_each(|(i, r)| put(r.kind, i, &r.meta));
            }
        }
        let mut stack: Vec<(NodeRef<'_>, Option<&Referrer>)> = vec![(estate.doc.root(), None)];
        while let Some((node, around)) = stack.pop() {
            let own = homes.get(&node.id());
            let by = own.or(around);
            stack.extend(node.children().filter(|c| !is_done(own, c.tag())).map(|c| (c, by)));
            // Interfaces name an address object as `<ip><entry name="..."/>`.
            // Where an object is defined, its name says nothing of the kind.
            let as_entry = node.name().filter(|_| own.is_none()).filter(|_| {
                node.parent().is_some_and(|p| matches!(p.tag(), "ip" | "address" | "permitted-ip"))
            });
            let by_text = by_name.get(node.text()).into_iter().flatten();
            let only = by_text.clone().next().and_then(|_| named_kind(node));
            let by_text = by_text.filter(|k| only.is_none_or(|o| k.kind == o));
            let by_entry = as_entry.and_then(|n| by_name.get(n)).into_iter().flatten();
            for key in by_text.chain(by_entry.filter(|k| k.kind == ObjectKind::Address)) {
                let by = by.cloned().unwrap_or(Referrer::Config(node.id()));
                if matches!(&by, Referrer::Object(o) if o == key) {
                    continue;
                }
                let field = if matches!(by, Referrer::Config(_)) { "configuration" } else { "setting" };
                let list = self.usages.entry(key.clone()).or_default();
                if !list.iter().any(|u| u.by == by) {
                    list.push(Usage { by, field });
                }
            }
        }
    }

    fn mark_live(&mut self) {
        // Objects point down to their members, so liveness flows the same way.
        let mut below: FxHashMap<&ObjectKey, Vec<&ObjectKey>> = FxHashMap::default();
        let mut queue: Vec<&ObjectKey> = Vec::new();
        for (key, usages) in &self.usages {
            let mut rooted = false;
            for u in usages {
                match &u.by {
                    Referrer::Object(parent) => below.entry(parent).or_default().push(key),
                    Referrer::Rule { .. } | Referrer::Config(_) => rooted = true,
                }
            }
            if rooted {
                queue.push(key);
            }
        }
        let mut live: FxHashSet<ObjectKey> = FxHashSet::default();
        while let Some(key) = queue.pop() {
            if live.insert(key.clone()) {
                queue.extend(below.get(key).into_iter().flatten());
            }
        }
        self.live = live;
    }
}

struct Collector<'a> {
    estate: &'a Estate,
    chain: Vec<ScopeId>,
    /// Scopes that inherit from this one and may override its objects.
    below: Vec<ScopeId>,
    by_name: &'a FxHashMap<Name, Vec<ObjectKey>>,
    index: &'a mut XrefIndex,
}

impl Collector<'_> {
    fn locate(&self, kinds: &[ObjectKind], name: &Name) -> Option<ObjectKey> {
        self.chain.iter().find_map(|scope| {
            kinds.iter().find_map(|kind| {
                let key = ObjectKey { kind: *kind, scope: *scope, name: name.clone() };
                self.estate.object_node(&key).map(|_| key)
            })
        })
    }

    /// Records references.
    fn refer<'n>(
        &mut self,
        by: &Referrer,
        field: &'static str,
        kinds: &[ObjectKind],
        names: impl IntoIterator<Item = &'n Name>,
    ) {
        for name in names {
            if matches!(&**name, "any" | "application-default" | "") {
                continue;
            }
            // A child scope's override replaces the object for its own devices,
            // so a rule here uses every override below as well.
            let overrides = self.by_name.get(name).into_iter().flatten();
            let overrides = overrides.filter(|k| kinds.contains(&k.kind) && self.below.contains(&k.scope));
            let found: Vec<ObjectKey> =
                self.locate(kinds, name).into_iter().chain(overrides.cloned()).collect();
            for key in &found {
                let usage = Usage { by: by.clone(), field };
                let list = self.index.usages.entry(key.clone()).or_default();
                if !list.contains(&usage) {
                    list.push(usage);
                }
            }
            if found.is_empty() && !self.estate.needs_no_definition(kinds, name) {
                self.index.unresolved.push(Unresolved { by: by.clone(), field, name: name.clone() });
            }
        }
    }

    fn addresses<'n>(
        &mut self,
        by: &Referrer,
        field: &'static str,
        names: impl IntoIterator<Item = &'n Name>,
    ) {
        self.refer(by, field, ObjectKind::ADDRESSES, names);
    }

    fn services<'n>(&mut self, by: &Referrer, names: impl IntoIterator<Item = &'n Name>) {
        self.refer(by, "service", ObjectKind::SERVICES, names);
    }

    fn applications<'n>(&mut self, by: &Referrer, names: impl IntoIterator<Item = &'n Name>) {
        self.refer(by, "application", ObjectKind::APPLICATIONS, names);
    }

    fn tags<'n>(&mut self, by: &Referrer, names: impl IntoIterator<Item = &'n Name>) {
        self.refer(by, "tag", &[ObjectKind::Tag], names);
    }

    /// Everything that has the right tags belongs to a dynamic group, wherever
    /// the group can be used. Without a filter that is understood, all that
    /// have any may belong to it.
    fn tagged(&mut self, by: &Referrer, filter: Option<&TagFilter>) {
        for scope in self.chain.iter().chain(&self.below) {
            let o = &self.estate.scope(*scope).objects;
            let addresses = o.addresses.iter().map(|a| (ObjectKind::Address, &a.name, &a.tags));
            let groups = o.address_groups.iter().map(|g| (ObjectKind::AddressGroup, &g.name, &g.tags));
            for (kind, name, tags) in addresses.chain(groups) {
                if tags.is_empty() || !filter.is_none_or(|f| f.matches(tags)) {
                    continue;
                }
                let key = ObjectKey { kind, scope: *scope, name: name.clone() };
                if !matches!(by, Referrer::Object(own) if *own == key) {
                    let list = self.index.usages.entry(key).or_default();
                    list.push(Usage { by: by.clone(), field: "tag" });
                }
            }
        }
    }

    fn profiles(&mut self, by: &Referrer, members: &[(ProfileKind, Name)]) {
        for (kind, name) in members {
            self.refer(by, "profile", &[ObjectKind::Profile(*kind)], [name]);
        }
    }

    fn objects(&mut self, scope: &Scope) {
        let key =
            |kind, name: &Name| Referrer::Object(ObjectKey { kind, scope: scope.id, name: name.clone() });
        let o = &scope.objects;
        for a in o.addresses.iter() {
            self.tags(&key(ObjectKind::Address, &a.name), &a.tags);
        }
        for g in o.address_groups.iter() {
            let by = key(ObjectKind::AddressGroup, &g.name);
            self.tags(&by, &g.tags);
            match &g.members {
                GroupMembers::Static(m) => self.addresses(&by, "member", m),
                GroupMembers::Dynamic(f) => {
                    let filter = TagFilter::parse(f);
                    let named: Vec<Name> = filter.iter().flat_map(|f| f.tags()).cloned().collect();
                    self.tags(&by, &named);
                    self.tagged(&by, filter.as_ref());
                }
            }
        }
        for s in o.services.iter() {
            self.tags(&key(ObjectKind::Service, &s.name), &s.tags);
        }
        for g in o.service_groups.iter() {
            let by = key(ObjectKind::ServiceGroup, &g.name);
            self.tags(&by, &g.tags);
            self.services(&by, &g.members);
        }
        for g in o.application_groups.iter() {
            self.applications(&key(ObjectKind::ApplicationGroup, &g.name), &g.members);
        }
        for g in o.profile_groups.iter() {
            self.profiles(&key(ObjectKind::ProfileGroup, &g.name), &g.members);
        }
        // Profiles name URL categories and lists deep inside their settings.
        for p in &o.profiles {
            let by = key(ObjectKind::Profile(p.kind), &p.name);
            let Some(node) = self.estate.node(p.node) else { continue };
            let mut named: Vec<Name> = Vec::new();
            for n in node.descend() {
                named.extend(Some(n.text()).filter(|t| !t.is_empty()).map(Name::from));
                named.extend(n.name().filter(|_| n.id() != node.id()).map(Name::from));
            }
            self.refer(&by, "category", ObjectKind::CATEGORIES, &named);
        }
    }

    fn rulebase(&mut self, scope: ScopeId, section: Section, rb: &Rulebase) {
        let at =
            |policy, i: usize| Referrer::Rule { policy, rule: RuleRef { scope, section, index: i as u32 } };
        for (i, r) in rb.security.iter().enumerate() {
            self.security(scope, section, i, r);
        }
        for (i, r) in rb.nat.iter().enumerate() {
            let by = at(PolicyKind::Nat, i);
            self.meta(&by, &r.meta);
            self.addresses(&by, "source", &r.source);
            self.addresses(&by, "destination", &r.destination);
            self.services(&by, [&r.service]);
            match &r.source_nat {
                SourceNat::None => {}
                SourceNat::DynamicIpPort { pool, .. } | SourceNat::DynamicIp { pool } => {
                    self.addresses(&by, "translated source", pool);
                }
                SourceNat::StaticIp { to, .. } => self.addresses(&by, "translated source", [to]),
            }
            match &r.destination_nat {
                DestinationNat::None => {}
                DestinationNat::Static { to, .. } | DestinationNat::Dynamic { to, .. } => {
                    self.addresses(&by, "translated destination", [to]);
                }
            }
        }
        for (i, r) in rb.pbf.iter().enumerate() {
            let by = at(PolicyKind::Pbf, i);
            self.meta(&by, &r.meta);
            self.on(&by, &r.on);
            if let PbfAction::Forward { next_hop: Some(hop), .. } = &r.action {
                self.addresses(&by, "next hop", [hop]);
            }
        }
        for (i, r) in rb.decryption.iter().enumerate() {
            let by = at(PolicyKind::Decryption, i);
            self.meta(&by, &r.meta);
            self.on(&by, &r.on);
            let profile = [ObjectKind::Profile(ProfileKind::Decryption)];
            self.refer(&by, "profile", &profile, r.profile.as_ref());
        }
        for (i, r) in rb.other.iter().enumerate() {
            let by = at(r.kind, i);
            self.meta(&by, &r.meta);
            self.on(&by, &r.on);
        }
    }

    fn security(&mut self, scope: ScopeId, section: Section, i: usize, r: &SecurityRule) {
        let rule = RuleRef { scope, section, index: i as u32 };
        let by = Referrer::Rule { policy: PolicyKind::Security, rule };
        self.meta(&by, &r.meta);
        self.on(&by, &r.on);
        match &r.inspection {
            Inspection::None => {}
            Inspection::Group(g) => {
                self.refer(&by, "profile group", &[ObjectKind::ProfileGroup], [g]);
            }
            Inspection::Profiles(p) => self.profiles(&by, p),
        }
        self.refer(&by, "log forwarding", &[ObjectKind::LogForwarding], r.log_forwarding.as_ref());
    }

    fn meta(&mut self, by: &Referrer, m: &RuleMeta) {
        self.tags(by, m.tags.iter().chain(&m.group_tag));
        self.refer(by, "schedule", &[ObjectKind::Schedule], m.schedule.as_ref());
    }

    fn on(&mut self, by: &Referrer, on: &RuleMatch) {
        self.addresses(by, "source", &on.source);
        self.addresses(by, "destination", &on.destination);
        self.services(by, &on.services);
        self.applications(by, &on.applications);
        self.refer(by, "category", ObjectKind::CATEGORIES, &on.categories);
    }
}
