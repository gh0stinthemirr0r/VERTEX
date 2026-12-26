//! Turns names in a rule into the traffic they stand for.
//!
//! Lookups follow PAN-OS: the nearest scope wins, then its ancestors, then
//! shared, then predefined objects, unless Panorama is set to prefer the
//! ancestors. Anything only the firewall can know, such as what an FQDN
//! currently resolves to, stays symbolic instead of being guessed.

use crate::catalog::{Flags, is_predefined_ip_list, is_region_code, predefined_service};
use crate::model::*;
use crate::objects::{ObjectKey, ObjectKind};
use rustc_hash::{FxHashMap, FxHashSet};
use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;
use vertex_net::{IpSet, ServiceSet, plural};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SymbolKind {
    Fqdn,
    ExternalList,
    DynamicGroup,
    Region,
    /// A template variable whose value differs per device.
    Variable,
    /// The name is not defined anywhere in reach.
    Missing,
}

/// Addresses that are only known at run time.
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Symbol {
    pub kind: SymbolKind,
    pub name: Name,
    /// What it is made from: the address of a list, the filter of a group.
    /// Two configurations that define the same thing agree on it.
    pub definition: Name,
}

impl fmt::Display for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let kind = match self.kind {
            SymbolKind::Fqdn => "FQDN",
            SymbolKind::ExternalList => "external list",
            SymbolKind::DynamicGroup => "dynamic group",
            SymbolKind::Region => "region",
            SymbolKind::Variable => "variable",
            SymbolKind::Missing => "undefined",
        };
        write!(f, "{} ({kind})", self.name)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AddressMatch {
    pub any: bool,
    pub ips: IpSet,
    /// Sorted and unique.
    pub symbols: Vec<Symbol>,
}

impl AddressMatch {
    fn symbol(kind: SymbolKind, name: Name, definition: Option<&Name>) -> Self {
        let definition = definition.cloned().unwrap_or_else(|| "".into());
        Self { symbols: vec![Symbol { kind, name, definition }], ..Self::default() }
    }

    fn merge<'a>(parts: impl IntoIterator<Item = &'a AddressMatch>) -> Self {
        let parts: Vec<&AddressMatch> = parts.into_iter().collect();
        if parts.iter().any(|p| p.any) {
            return Self { any: true, ips: IpSet::any(), symbols: Vec::new() };
        }
        let mut symbols: Vec<Symbol> = parts.iter().flat_map(|p| p.symbols.iter().cloned()).collect();
        symbols.sort();
        symbols.dedup();
        Self { any: false, ips: IpSet::union_all(parts.iter().map(|p| &p.ips)), symbols }
    }

    /// The addresses, then by name what only a firewall can resolve.
    pub fn describe(&self, limit: usize) -> Vec<String> {
        self.ips.describe(limit).into_iter().chain(self.symbols.iter().map(ToString::to_string)).collect()
    }

    pub fn missing(&self) -> impl Iterator<Item = &Name> {
        self.symbols.iter().filter(|s| s.kind == SymbolKind::Missing).map(|s| &s.name)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ServiceMatch {
    pub any: bool,
    /// Ports depend on the application.
    pub application_default: bool,
    pub ports: ServiceSet,
    /// A member also constrains source ports, which the model does not track.
    pub source_ports: bool,
    pub missing: Vec<Name>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ApplicationMatch {
    pub any: bool,
    /// Sorted and unique.
    pub apps: Vec<Name>,
    /// Filters whose full membership only the firewall knows.
    pub open_filters: Vec<OpenFilter>,
    /// Names no scope defines and the catalogue does not know.
    pub unknown: Vec<Name>,
}

/// An application filter that may select more than is certain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenFilter {
    pub key: ObjectKey,
    /// Applications it may or may not select, of those known here.
    pub maybe: Vec<Name>,
    /// It may also select applications that are not known here.
    pub others: bool,
}

/// How a name unfolds into the things it contains.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expansion {
    pub name: Name,
    /// The definition, or `None` for literals and predefined names.
    pub object: Option<ObjectKey>,
    pub value: Option<String>,
    pub problem: Option<&'static str>,
    pub children: Vec<Expansion>,
}

/// Groups are shown this deep, and with this many names in all.
const SHOWN_DEEP: usize = 16;
const SHOWN: usize = 10_000;

/// What one name leads to.
enum Leads<'e, T> {
    /// Something of its own, which is all there is to it.
    To(T),
    /// A group of other names.
    On(&'e [Name]),
}

/// Resolves names as seen from one scope. Results are cached.
pub struct Resolver<'e> {
    estate: &'e Estate,
    chain: Vec<&'e Scope>,
    addresses: RefCell<FxHashMap<Name, Rc<AddressMatch>>>,
    services: RefCell<FxHashMap<Name, Rc<ServiceMatch>>>,
    applications: RefCell<FxHashMap<Name, Rc<ApplicationMatch>>>,
}

impl<'e> Resolver<'e> {
    pub fn new(estate: &'e Estate, scope: ScopeId) -> Self {
        Self {
            estate,
            chain: estate.lookup_order(scope).into_iter().map(|s| estate.scope(s)).collect(),
            addresses: RefCell::default(),
            services: RefCell::default(),
            applications: RefCell::default(),
        }
    }

    fn find<T>(&self, table: impl Fn(&'e Objects) -> &'e Table<T>, name: &str) -> Option<(ScopeId, &'e T)> {
        self.chain.iter().find_map(|s| Some((s.id, table(&s.objects).get(name)?)))
    }

    /// Follows a name through groups to everything it stands for. Every name
    /// counts once, however often and in whatever circle groups contain it.
    fn unfold<T: Default>(
        name: &Name,
        known: &RefCell<FxHashMap<Name, Rc<T>>>,
        leads: impl Fn(&Name) -> Leads<'e, T>,
        merge: impl Fn(&[Rc<T>]) -> T,
    ) -> Rc<T> {
        let mut parts: Vec<Rc<T>> = Vec::new();
        let mut seen: FxHashSet<&Name> = FxHashSet::default();
        let mut open = vec![name];
        while let Some(n) = open.pop() {
            let hit = known.borrow().get(n).cloned();
            if let Some(hit) = hit {
                parts.push(hit);
                continue;
            }
            match leads(n) {
                Leads::To(value) => {
                    let value = Rc::new(value);
                    known.borrow_mut().insert(n.clone(), value.clone());
                    parts.push(value);
                }
                Leads::On(members) => open.extend(members.iter().filter(|m| seen.insert(m))),
            }
        }
        let all = if let [one] = &parts[..] { one.clone() } else { Rc::new(merge(&parts)) };
        known.borrow_mut().insert(name.clone(), all.clone());
        all
    }

    // ----------------------------------------------------------- addresses ---

    /// The union of everything `names` stand for.
    pub fn addresses(&self, names: &[Name]) -> AddressMatch {
        let parts: Vec<Rc<AddressMatch>> = names.iter().map(|n| self.address(n)).collect();
        AddressMatch::merge(parts.iter().map(|p| &**p))
    }

    fn address(&self, name: &Name) -> Rc<AddressMatch> {
        let merge = |parts: &[Rc<AddressMatch>]| AddressMatch::merge(parts.iter().map(|p| &**p));
        Self::unfold(name, &self.addresses, |n| self.address_leads(n), merge)
    }

    fn address_leads(&self, name: &Name) -> Leads<'e, AddressMatch> {
        if &**name == "any" {
            return Leads::To(AddressMatch { any: true, ips: IpSet::any(), symbols: Vec::new() });
        }
        for scope in &self.chain {
            let o = &scope.objects;
            if let Some(a) = o.addresses.get(name) {
                return Leads::To(address_value(a));
            }
            if let Some(g) = o.address_groups.get(name) {
                return match &g.members {
                    GroupMembers::Static(members) => Leads::On(members),
                    GroupMembers::Dynamic(filter) => {
                        let mut parts: Vec<AddressMatch> = self.tagged(filter).map(address_value).collect();
                        // Addresses registered at run time come on top.
                        parts.push(AddressMatch::symbol(
                            SymbolKind::DynamicGroup,
                            name.clone(),
                            Some(filter),
                        ));
                        Leads::To(AddressMatch::merge(&parts))
                    }
                };
            }
            if let Some(list) = o.external_lists.get(name) {
                let kind = SymbolKind::ExternalList;
                return Leads::To(AddressMatch::symbol(kind, name.clone(), list.url.as_ref()));
            }
            if let Some(r) = o.regions.get(name).filter(|r| !r.addresses.is_empty()) {
                let ips = r.addresses.clone();
                return Leads::To(AddressMatch { any: false, ips, symbols: Vec::new() });
            }
        }
        if let Ok(ips) = IpSet::parse(name) {
            return Leads::To(AddressMatch { any: false, ips, symbols: Vec::new() });
        }
        let kind = if is_predefined_ip_list(name) {
            SymbolKind::ExternalList
        } else if is_region_code(name) {
            SymbolKind::Region
        } else if name.starts_with('$') {
            SymbolKind::Variable
        } else {
            SymbolKind::Missing
        };
        Leads::To(AddressMatch::symbol(kind, name.clone(), None))
    }

    /// Address objects in reach whose tags satisfy a dynamic group's filter.
    fn tagged(&self, filter: &str) -> impl Iterator<Item = &'e Address> {
        let filter = TagFilter::parse(filter);
        self.chain.iter().enumerate().flat_map(move |(depth, scope)| {
            let filter = filter.clone();
            scope.objects.addresses.iter().filter(move |a| {
                let hidden = self.chain[..depth].iter().any(|s| s.objects.addresses.contains(&a.name));
                !hidden && !a.tags.is_empty() && filter.as_ref().is_some_and(|f| f.matches(&a.tags))
            })
        })
    }

    // ------------------------------------------------------------ services ---

    pub fn services(&self, names: &[Name]) -> ServiceMatch {
        let parts: Vec<Rc<ServiceMatch>> = names.iter().map(|n| self.service(n)).collect();
        merge_services(&parts)
    }

    fn service(&self, name: &Name) -> Rc<ServiceMatch> {
        Self::unfold(name, &self.services, |n| self.service_leads(n), merge_services)
    }

    fn service_leads(&self, name: &Name) -> Leads<'e, ServiceMatch> {
        let none = ServiceMatch::default;
        match &**name {
            "any" => return Leads::To(ServiceMatch { any: true, ports: ServiceSet::full(), ..none() }),
            "application-default" => {
                return Leads::To(ServiceMatch { application_default: true, ..none() });
            }
            _ => {}
        }
        for scope in &self.chain {
            let o = &scope.objects;
            if let Some(s) = o.services.get(name) {
                let source_ports = s.source_ports.is_some();
                return Leads::To(ServiceMatch { ports: s.ports.clone(), source_ports, ..none() });
            }
            if let Some(g) = o.service_groups.get(name) {
                return Leads::On(&g.members);
            }
        }
        // Ports as people write them. No object can have a slash in its name.
        let written = || ServiceSet::parse(name).ok().filter(|_| name.contains('/'));
        Leads::To(match predefined_service(name).or_else(written) {
            Some(ports) => ServiceMatch { ports, ..none() },
            None => ServiceMatch { missing: vec![name.clone()], ..none() },
        })
    }

    // -------------------------------------------------------- applications ---

    pub fn applications(&self, names: &[Name]) -> ApplicationMatch {
        let parts: Vec<_> = names.iter().map(|n| self.application(n)).collect();
        merge_applications(&parts)
    }

    fn application(&self, name: &Name) -> Rc<ApplicationMatch> {
        Self::unfold(name, &self.applications, |n| self.application_leads(n), merge_applications)
    }

    fn application_leads(&self, name: &Name) -> Leads<'e, ApplicationMatch> {
        if &**name == "any" {
            return Leads::To(ApplicationMatch { any: true, ..ApplicationMatch::default() });
        }
        for scope in &self.chain {
            let o = &scope.objects;
            if o.applications.contains(name) {
                return Leads::To(ApplicationMatch { apps: vec![name.clone()], ..Default::default() });
            }
            if let Some(g) = o.application_groups.get(name) {
                return Leads::On(&g.members);
            }
            if let Some(f) = o.application_filters.get(name) {
                return Leads::To(self.filtered(scope.id, f));
            }
        }
        let catalog = &self.estate.catalog;
        let mut apps = vec![name.clone()];
        apps.extend_from_slice(catalog.children(name));
        // Children the small built-in table lacks, recognised by their prefix.
        apps.extend(
            self.estate.apps_used.iter().filter(|a| catalog.container_of(a) == Some(&**name)).cloned(),
        );
        apps.sort();
        apps.dedup();
        let unknown = if catalog.is_known(name) { Vec::new() } else { vec![name.clone()] };
        Leads::To(ApplicationMatch { apps, unknown, ..ApplicationMatch::default() })
    }

    fn filtered(&self, scope: ScopeId, f: &ApplicationFilter) -> ApplicationMatch {
        // Device content lists every application, so a filter over it is exact.
        // The built-in table knows neither risks nor characteristics for certain.
        let whole = self.estate.catalog.version.is_some();
        let mut apps = Vec::new();
        let mut maybe = Vec::new();
        let mut put = |name: &Name, words: [&str; 3], risk: u8, flags: Flags, exact: bool| {
            let lists = [&f.categories, &f.subcategories, &f.technologies];
            let fits =
                |(list, value): (&Vec<Name>, &str)| list.is_empty() || list.iter().any(|v| **v == *value);
            if f.exclude.contains(name) || !lists.into_iter().zip(words).all(fits) {
                return;
            }
            let risky = f.risks.is_empty() || f.risks.contains(&risk);
            let certain = if exact {
                // Of several characteristics, one may be enough.
                if !risky || !f.flags.is_empty() && !f.flags.overlaps(flags) {
                    return;
                }
                f.flags.within(flags)
            } else {
                f.risks.is_empty() && f.flags.is_empty()
            };
            if certain && !f.undecided { apps.push(name.clone()) } else { maybe.push(name.clone()) }
        };
        for a in self.estate.catalog.iter() {
            put(&a.name, [&a.category, &a.subcategory, &a.technology], a.risk, a.flags, whole);
        }
        for a in self.chain.iter().flat_map(|s| s.objects.applications.iter()) {
            let words = [&a.category, &a.subcategory, &a.technology].map(|v| v.as_deref().unwrap_or(""));
            put(&a.name, words, a.risk, a.flags, true);
        }
        apps.sort();
        apps.dedup();
        maybe.sort();
        maybe.dedup();
        let key = ObjectKey { kind: ObjectKind::ApplicationFilter, scope, name: f.name.0.clone() };
        let open = !whole || !maybe.is_empty();
        let open_filters = open.then_some(OpenFilter { key, maybe, others: !whole }).into_iter().collect();
        ApplicationMatch { apps, open_filters, ..ApplicationMatch::default() }
    }

    /// Whether an application is defined here or in the catalogue, so that
    /// every filter tells whether it selects it.
    pub fn is_described(&self, app: &str) -> bool {
        self.find(|o| &o.applications, app).is_some() || self.estate.catalog.get(app).is_some()
    }

    pub fn estate(&self) -> &'e Estate {
        self.estate
    }

    /// Default ports of an application, custom definitions first.
    pub fn default_ports(&self, app: &str) -> Option<ServiceSet> {
        match self.find(|o| &o.applications, app) {
            Some((_, custom)) => custom.default_ports.clone(),
            None => self.estate.catalog.get(app)?.ports.clone(),
        }
    }

    /// Where an application runs besides once it is encrypted. A firewall that
    /// does not decrypt it only sees `ssl` there.
    pub fn secure_ports(&self, app: &str) -> Option<ServiceSet> {
        if self.find(|o| &o.applications, app).is_some() {
            return None;
        }
        let known = self.estate.catalog.get(app)?;
        let ports = known.secure_ports.as_ref()?;
        let more = known.ports.as_ref().map_or_else(|| ports.clone(), |usual| ports.subtract(usual));
        (!more.is_empty()).then_some(more)
    }

    // ----------------------------------------------------------- expansion ---

    /// Shows how a name unfolds, for any of `kinds`.
    pub fn expand(&self, kinds: &[ObjectKind], name: &str) -> Expansion {
        self.expand_in(kinds, name, &mut Vec::new(), &mut SHOWN.clone())
    }

    /// The same for several names, which share the room there is.
    pub fn expand_all(&self, kinds: &[ObjectKind], names: &[Name]) -> Vec<Expansion> {
        let mut left = SHOWN;
        names.iter().map(|n| self.expand_in(kinds, n, &mut Vec::new(), &mut left)).collect()
    }

    /// The same for one object, which may share its name with one of another kind.
    pub fn expand_object(&self, key: &ObjectKey) -> Expansion {
        self.expand_key(key.clone(), key.kind.members(), &mut Vec::new(), &mut SHOWN.clone())
    }

    fn expand_in(
        &self,
        kinds: &[ObjectKind],
        name: &str,
        open: &mut Vec<Name>,
        left: &mut usize,
    ) -> Expansion {
        let mut out =
            Expansion { name: name.into(), object: None, value: None, problem: None, children: Vec::new() };
        if open.iter().any(|n| &**n == name) {
            out.problem = Some("refers to itself");
            return out;
        }
        let found = self.chain.iter().find_map(|s| {
            kinds.iter().find_map(|k| {
                let key = ObjectKey { kind: *k, scope: s.id, name: name.into() };
                self.estate.object_node(&key).map(|_| key)
            })
        });
        let Some(key) = found else {
            let known =
                matches!(name, "any" | "application-default") || self.estate.needs_no_definition(kinds, name);
            if kinds.contains(&ObjectKind::Service) {
                out.value = predefined_service(name).map(|s| s.describe(6).join(", "));
            } else if kinds.contains(&ObjectKind::Application) {
                out.value = self.default_ports(name).map(|s| s.describe(6).join(", "));
            }
            out.problem = (!known).then_some("not defined");
            return out;
        };
        self.expand_key(key, kinds, open, left)
    }

    /// What an object stands for, whose members are among `kinds`.
    fn expand_key(
        &self,
        key: ObjectKey,
        kinds: &[ObjectKind],
        open: &mut Vec<Name>,
        left: &mut usize,
    ) -> Expansion {
        let name = &*key.name;
        let mut out =
            Expansion { name: name.into(), object: None, value: None, problem: None, children: Vec::new() };
        let objects = &self.estate.scope(key.scope).objects;
        open.push(name.into());
        let mut cut = false;
        let mut nested = |names: &[Name]| -> Vec<Expansion> {
            cut = open.len() > SHOWN_DEEP && !names.is_empty() || names.len() > *left;
            if cut {
                return Vec::new();
            }
            *left -= names.len();
            names.iter().map(|m| self.expand_in(kinds, m, open, left)).collect()
        };
        match key.kind {
            ObjectKind::Address => out.value = objects.addresses.get(name).map(|a| a.text.to_string()),
            ObjectKind::Service => out.value = objects.services.get(name).map(|s| s.text.to_string()),
            ObjectKind::AddressGroup => match objects.address_groups.get(name).map(|g| &g.members) {
                Some(GroupMembers::Static(m)) => out.children = nested(m),
                Some(GroupMembers::Dynamic(filter)) => {
                    out.value = Some(format!("tags match {filter}"));
                    let members: Vec<Name> = self.tagged(filter).map(|a| a.name.clone()).collect();
                    out.children = nested(&members);
                }
                None => {}
            },
            ObjectKind::ServiceGroup => {
                out.children =
                    objects.service_groups.get(name).map(|g| nested(&g.members)).unwrap_or_default();
            }
            ObjectKind::ApplicationGroup => {
                out.children =
                    objects.application_groups.get(name).map(|g| nested(&g.members)).unwrap_or_default();
            }
            ObjectKind::ProfileGroup => {
                if let Some(g) = objects.profile_groups.get(name) {
                    for (kind, n) in &g.members {
                        // It often has the name of the group.
                        let one = self.expand_in(&[ObjectKind::Profile(*kind)], n, &mut Vec::new(), left);
                        out.children.push(Expansion { value: Some(kind.label().to_owned()), ..one });
                    }
                    out.children.extend(g.others.iter().map(|(kind, n)| {
                        let tag = kind.strip_prefix("profile ").unwrap_or(kind);
                        let kind = ProfileKind::parse(tag).map(|k| k.label().to_owned());
                        Expansion {
                            name: n.clone(),
                            object: None,
                            value: Some(kind.unwrap_or_else(|| tag.to_owned())),
                            problem: None,
                            children: Vec::new(),
                        }
                    }));
                }
            }
            ObjectKind::ExternalList => {
                out.value =
                    objects.external_lists.get(name).and_then(|l| l.url.as_ref()).map(|u| u.to_string());
            }
            ObjectKind::Region => {
                out.value = objects.regions.get(name).map(|r| r.addresses.describe(6).join(", "));
            }
            ObjectKind::ApplicationFilter => {
                let found = objects.application_filters.get(name).map(|f| self.filtered(key.scope, f));
                out.value = found.map(|m| {
                    let maybe: usize = m.open_filters.iter().map(|f| f.maybe.len()).sum();
                    let most = plural(m.apps.len() + maybe, "known application", "known applications");
                    if maybe == 0 { most } else { format!("{} to {most}", m.apps.len()) }
                });
            }
            _ => {}
        }
        if cut {
            out.problem = Some("too much to show");
        }
        open.pop();
        out.object = Some(key);
        out
    }
}

fn address_value(a: &Address) -> AddressMatch {
    match &a.value {
        AddressValue::Ip(ips) => AddressMatch { any: false, ips: ips.clone(), symbols: Vec::new() },
        // The same domain resolves the same way wherever it is defined.
        AddressValue::Fqdn(f) => AddressMatch::symbol(SymbolKind::Fqdn, f.clone(), None),
        AddressValue::Invalid if a.text.starts_with('$') => {
            AddressMatch::symbol(SymbolKind::Variable, a.text.clone(), None)
        }
        AddressValue::Invalid => AddressMatch::symbol(SymbolKind::Missing, a.name.clone(), None),
    }
}

fn merge_services(parts: &[Rc<ServiceMatch>]) -> ServiceMatch {
    let mut out = ServiceMatch::default();
    for p in parts {
        out.any |= p.any;
        out.application_default |= p.application_default;
        out.source_ports |= p.source_ports;
        out.ports = out.ports.union(&p.ports);
        out.missing.extend(p.missing.iter().cloned());
    }
    if out.any {
        out.ports = ServiceSet::full();
        out.application_default = false;
    }
    out
}

fn merge_applications(parts: &[Rc<ApplicationMatch>]) -> ApplicationMatch {
    let mut out = ApplicationMatch::default();
    for p in parts {
        out.any |= p.any;
        out.apps.extend(p.apps.iter().cloned());
        out.open_filters.extend(p.open_filters.iter().cloned());
        out.unknown.extend(p.unknown.iter().cloned());
    }
    if out.any {
        return ApplicationMatch { any: true, ..ApplicationMatch::default() };
    }
    out.apps.sort();
    out.apps.dedup();
    out.open_filters.sort_by(|a, b| a.key.cmp(&b.key));
    out.open_filters.dedup();
    out
}

/// A dynamic group's tag expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TagFilter {
    Tag(Name),
    All(Vec<TagFilter>),
    Any(Vec<TagFilter>),
    Not(Box<TagFilter>),
}

impl TagFilter {
    /// Parses expressions such as `'web' and ('prod' or 'dr')`.
    pub fn parse(text: &str) -> Option<Self> {
        let tokens = tokenize(text)?;
        let mut at = 0;
        let filter = parse_or(&tokens, &mut at, 0)?;
        (at == tokens.len()).then_some(filter)
    }

    pub fn matches(&self, tags: &[Name]) -> bool {
        match self {
            Self::Tag(t) => tags.contains(t),
            Self::All(parts) => parts.iter().all(|p| p.matches(tags)),
            Self::Any(parts) => parts.iter().any(|p| p.matches(tags)),
            Self::Not(inner) => !inner.matches(tags),
        }
    }

    /// Every tag the expression names.
    pub fn tags(&self) -> Vec<&Name> {
        match self {
            Self::Tag(t) => vec![t],
            Self::All(p) | Self::Any(p) => p.iter().flat_map(|p| p.tags()).collect(),
            Self::Not(inner) => inner.tags(),
        }
    }
}

#[derive(Debug, PartialEq)]
enum Token {
    Tag(String),
    And,
    Or,
    Not,
    Open,
    Close,
}

fn tokenize(text: &str) -> Option<Vec<Token>> {
    let mut out = Vec::new();
    let mut rest = text.trim_start();
    while let Some(c) = rest.chars().next() {
        rest = match c {
            '(' => {
                out.push(Token::Open);
                &rest[1..]
            }
            ')' => {
                out.push(Token::Close);
                &rest[1..]
            }
            '\'' | '"' => {
                let end = rest[1..].find(c)? + 1;
                out.push(Token::Tag(rest[1..end].to_owned()));
                &rest[end + 1..]
            }
            _ => {
                let end =
                    rest.find(|c: char| c.is_whitespace() || c == '(' || c == ')').unwrap_or(rest.len());
                let word = &rest[..end];
                out.push(match word.to_ascii_lowercase().as_str() {
                    "and" => Token::And,
                    "or" => Token::Or,
                    "not" => Token::Not,
                    _ => Token::Tag(word.to_owned()),
                });
                &rest[end..]
            }
        }
        .trim_start();
    }
    Some(out)
}

fn parse_or(t: &[Token], at: &mut usize, depth: u8) -> Option<TagFilter> {
    let mut parts = vec![parse_and(t, at, depth)?];
    while t.get(*at) == Some(&Token::Or) {
        *at += 1;
        parts.push(parse_and(t, at, depth)?);
    }
    Some(if parts.len() == 1 { parts.remove(0) } else { TagFilter::Any(parts) })
}

fn parse_and(t: &[Token], at: &mut usize, depth: u8) -> Option<TagFilter> {
    let mut parts = vec![parse_term(t, at, depth)?];
    while t.get(*at) == Some(&Token::And) {
        *at += 1;
        parts.push(parse_term(t, at, depth)?);
    }
    Some(if parts.len() == 1 { parts.remove(0) } else { TagFilter::All(parts) })
}

fn parse_term(t: &[Token], at: &mut usize, depth: u8) -> Option<TagFilter> {
    // Expressions come from untrusted files; refuse absurd nesting.
    if depth > 32 {
        return None;
    }
    let token = t.get(*at)?;
    *at += 1;
    match token {
        Token::Tag(name) => Some(TagFilter::Tag(name.as_str().into())),
        Token::Not => Some(TagFilter::Not(Box::new(parse_term(t, at, depth + 1)?))),
        Token::Open => {
            let inner = parse_or(t, at, depth + 1)?;
            (t.get(*at) == Some(&Token::Close)).then(|| *at += 1)?;
            Some(inner)
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tags(list: &[&str]) -> Vec<Name> {
        list.iter().map(|t| Name::from(*t)).collect()
    }

    #[test]
    fn tag_filters_follow_precedence() {
        let f = TagFilter::parse("'web' and ('prod' or 'dr site') or legacy").unwrap();
        assert!(f.matches(&tags(&["web", "dr site"])));
        assert!(f.matches(&tags(&["legacy"])));
        assert!(!f.matches(&tags(&["web"])));
        assert_eq!(f.tags().len(), 4);
        let not = TagFilter::parse("'web' and not 'quarantine'").unwrap();
        assert!(not.matches(&tags(&["web"])) && !not.matches(&tags(&["web", "quarantine"])));
    }

    #[test]
    fn broken_filters_are_rejected() {
        for bad in ["", "'web", "and", "'a' and", "('a'", "'a' 'b'", &"(".repeat(100)] {
            assert_eq!(TagFilter::parse(bad), None, "{bad} should not parse");
        }
    }
}
