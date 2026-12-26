//! Turns rules into sets of sessions.

use crate::listed::{Values, Whole};
use crate::reach::unroutable;
use crate::sets::{Atom, AtomSet, ZoneSet};
use crate::space::{AddrSet, Condition, Cube, Facts, Key, Ports, Space, UserSet};
use crate::view::{PolicyRule, PolicyView};
use rustc_hash::FxHashMap;
use std::borrow::Cow;
use std::sync::Arc;
use vertex_estate::catalog::is_predefined_ip_list;
use vertex_estate::{
    Action, Inspection, Name, ObjectKind, OpenFilter, ProfileKind, Resolver, ScopeId, SecurityRule, Symbol,
    SymbolKind, ZoneScope,
};
use vertex_net::IpSet;

/// What happens to a session a rule matches.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Effect {
    pub action: Action,
    /// Profiles that inspect allowed traffic, groups expanded, sorted.
    pub inspection: Arc<[(ProfileKind, Name)]>,
    pub log_start: bool,
    pub log_end: bool,
    pub log_forwarding: Option<Name>,
    /// Whatever else is set and matters for this action, with its value, sorted.
    pub options: Arc<[(Name, Name)]>,
}

/// Whether a setting changes what is inspected.
fn is_about_inspection(option: &str) -> bool {
    option.starts_with("profile ") || option.contains("inspect")
}

/// How two outcomes for the same session differ, most serious first.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize, ts_rs::TS,
)]
#[serde(rename_all = "camelCase")]
pub enum EffectChange {
    /// Blocked before, allowed after.
    Opened,
    /// Allowed before, blocked after.
    Closed,
    /// Allowed either way, inspected differently.
    Inspection,
    /// Blocked either way, but the endpoint is told differently.
    BlockStyle,
    /// Allowed either way, but marked or handled differently.
    Handling,
    Logging,
}

impl Effect {
    pub fn compare(&self, after: &Effect) -> Option<EffectChange> {
        match (self.action.is_allow(), after.action.is_allow()) {
            (false, true) => return Some(EffectChange::Opened),
            (true, false) => return Some(EffectChange::Closed),
            (true, true) => {
                let extra = |e: &Effect| -> Vec<(Name, Name)> {
                    e.options.iter().filter(|(o, _)| is_about_inspection(o)).cloned().collect()
                };
                if self.inspection != after.inspection || extra(self) != extra(after) {
                    return Some(EffectChange::Inspection);
                }
                if self.options != after.options {
                    return Some(EffectChange::Handling);
                }
            }
            (false, false) if self.action != after.action || self.options != after.options => {
                return Some(EffectChange::BlockStyle);
            }
            (false, false) => {}
        }
        let logs = |e: &Effect| (e.log_start, e.log_end, e.log_forwarding.clone());
        (logs(self) != logs(after)).then_some(EffectChange::Logging)
    }
}

/// Why a rule can never match, whatever the rest of the policy says.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Inactive {
    Disabled,
    /// The last window of its schedule has passed.
    Expired(Name),
    /// None of its zones exist on this firewall.
    NoZone(Vec<Name>),
    /// An address, service or application field matches nothing.
    Empty(&'static str),
}

#[derive(Debug, Clone)]
pub struct CompiledRule {
    /// The sessions it matches; empty when inactive.
    pub cubes: Vec<Cube>,
    pub effect: Effect,
    pub inactive: Option<Inactive>,
    /// Zones it names that this firewall does not have.
    pub missing_zones: Vec<Name>,
}

/// A compiled policy. Rule indices match the view it came from.
#[derive(Debug, Clone)]
pub struct Policy {
    pub rules: Vec<CompiledRule>,
}

/// Facts about the moment of analysis.
#[derive(Debug, Clone, Default)]
pub struct Context {
    /// Current time as `YYYY/MM/DD@hh:mm`, to recognise expired schedules.
    pub now: Option<String>,
    /// What run-time address lists contain right now, as reported by a device.
    pub resolved: FxHashMap<Symbol, IpSet>,
}

/// Compiles a policy together with rules that are not part of it, so that they
/// can be asked about or tried out in it.
pub fn compile_with(
    view: &PolicyView<'_>,
    context: &Context,
    more: Vec<SecurityRule>,
) -> (Space, Policy, Vec<CompiledRule>) {
    let mut all = view.clone();
    all.rules.extend(more.into_iter().map(|r| PolicyRule { at: None, rule: Cow::Owned(r) }));
    let (space, mut policies) = compile(&[&all], context);
    let mut policy = policies.swap_remove(0);
    let more = policy.rules.split_off(view.rules.len());
    (space, policy, more)
}

/// Compiles policies into one shared space, so they can be compared.
pub fn compile(views: &[&PolicyView<'_>], context: &Context) -> (Space, Vec<Policy>) {
    let mut zones: Vec<Name> = Vec::new();
    let mut open = false;
    for v in views {
        match v.network.filter(|n| !n.zones.is_empty()) {
            Some(n) => zones.extend(
                n.zones.iter().filter(|z| z.vsys.is_none() || z.vsys == v.vsys).map(|z| z.name.clone()),
            ),
            None => {
                open = true;
                let named = v.rules.iter().flat_map(|r| r.rule.on.from.iter().chain(&r.rule.on.to));
                zones.extend(named.filter(|z| !matches!(&***z, "any" | "multicast")).cloned());
                // Zones that no rule names are there all the same.
                zones.extend(v.known_zones_below(v.scope).0.into_iter().cloned());
            }
        }
    }
    zones.sort();
    zones.dedup();
    let mut space = Space::new(zones, open);
    // One for each place. Variants of a policy have most of their rules in
    // common, and those are read only once.
    let mut compilers: Vec<Compiler<'_, '_>> = Vec::new();
    let mut by: Vec<usize> = Vec::new();
    for (n, v) in views.iter().enumerate() {
        let known = views[..n].iter().position(|o| o.is(v)).map(|o| by[o]);
        by.push(known.unwrap_or(compilers.len()));
        if known.is_none() {
            compilers.push(Compiler::new(v, context));
        }
    }
    // A filter may select applications that are not known here. To say which
    // those are not, every name has to be known first.
    let mut known: Vec<Atom> = Vec::new();
    for (c, v) in by.iter().zip(views) {
        let c = &mut compilers[*c];
        for r in v.rules.iter().filter(|r| !r.rule.meta.disabled) {
            c.apps(&r.rule.on.applications, &mut space);
        }
        if c.encrypted.is_empty() && v.decrypts() && v.rules.iter().any(|r| by_default(&r.rule)) {
            c.name_encrypted(&mut space);
        }
        known.append(&mut c.known);
    }
    let unknown = AtomSet::except(known);
    let mut policies: Vec<Policy> = Vec::with_capacity(views.len());
    for (n, (c, v)) in by.iter().zip(views).enumerate() {
        let twin = by[..n].iter().position(|o| o == c);
        let policy = compilers[*c].run(v, twin.map(|t| (views[t], &policies[t])), &unknown, &mut space);
        policies.push(policy);
    }
    (space, policies)
}

struct Compiler<'e, 's> {
    resolver: Resolver<'e>,
    view_scope: ScopeId,
    context: &'s Context,
    addresses: FxHashMap<(Vec<Name>, bool), Arc<AddrSet>>,
    services: FxHashMap<Vec<Name>, Vec<(Arc<Ports>, Option<Name>)>>,
    /// By name, and what filters may select besides.
    applications: FxHashMap<Vec<Name>, (AtomSet, Vec<Filtered>)>,
    /// Applications whose place in every filter is known.
    known: Vec<Atom>,
    /// Applications with ports of their own once they are encrypted, where the
    /// firewall decrypts anything.
    encrypted: Vec<(Atom, Arc<Ports>)>,
    any_address: Arc<AddrSet>,
    any_port: Arc<Ports>,
}

/// Applications that belong to a rule if a filter selects them.
#[derive(Clone)]
struct Filtered {
    maybe: AtomSet,
    /// And all that are not known here.
    others: bool,
    when: Facts,
}

/// Whether a rule leaves the ports to the applications.
fn by_default(r: &SecurityRule) -> bool {
    r.on.services.iter().any(|s| &**s == "application-default")
}

/// One of these is the case.
fn one_of(space: &mut Space, conditions: impl IntoIterator<Item = Condition>) -> Facts {
    let atoms: Vec<Atom> = conditions.into_iter().map(|c| space.intern(Key::Condition(c))).collect();
    Facts::one_of(Whole::none(), atoms, &Whole::any())
}

/// None of these is the case.
fn none_of(space: &mut Space, conditions: impl IntoIterator<Item = Condition>) -> Facts {
    let atoms: Vec<Atom> = conditions.into_iter().map(|c| space.intern(Key::Condition(c))).collect();
    Facts::none_of(&Whole::none(), atoms, &Whole::any())
}

impl<'e, 's> Compiler<'e, 's> {
    fn new(view: &PolicyView<'e>, context: &'s Context) -> Self {
        Self {
            resolver: Resolver::new(view.estate, view.scope),
            view_scope: view.scope,
            context,
            addresses: FxHashMap::default(),
            services: FxHashMap::default(),
            applications: FxHashMap::default(),
            known: Vec::new(),
            encrypted: Vec::new(),
            any_address: Arc::new(AddrSet::any()),
            any_port: Arc::new(Ports::any()),
        }
    }

    /// Works out every rule, except those that a policy of the same place has
    /// as well.
    fn run(
        &mut self,
        view: &PolicyView<'e>,
        twin: Option<(&PolicyView<'e>, &Policy)>,
        unknown: &AtomSet,
        space: &mut Space,
    ) -> Policy {
        let done: FxHashMap<*const SecurityRule, &CompiledRule> = twin
            .into_iter()
            .flat_map(|(v, p)| v.rules.iter().zip(&p.rules))
            .filter_map(|(r, c)| Some((r.origin()?, c)))
            .collect();
        let one = |r: &PolicyRule<'e>| {
            let known = r.origin().and_then(|r| done.get(&r));
            known.map_or_else(|| self.rule(view, &r.rule, unknown, space), |c| (*c).clone())
        };
        Policy { rules: view.rules.iter().map(one).collect() }
    }

    fn rule(
        &mut self,
        view: &PolicyView<'e>,
        r: &SecurityRule,
        unknown: &AtomSet,
        space: &mut Space,
    ) -> CompiledRule {
        let mut out = CompiledRule {
            cubes: Vec::new(),
            effect: self.effect(view, r),
            inactive: None,
            missing_zones: Vec::new(),
        };
        if r.meta.disabled {
            out.inactive = Some(Inactive::Disabled);
            return out;
        }
        let mut when = Facts::any();
        if let Some(name) = &r.meta.schedule {
            let found = view.estate.find(self.view_scope, |o| &o.schedules, name);
            let end = found.and_then(|s| s.ends().cloned());
            if let (Some(end), Some(now)) = (end, &self.context.now)
                && *end < **now
            {
                out.inactive = Some(Inactive::Expired(end));
                return out;
            }
            when = when.intersect(&one_of(space, [Condition::Schedule(name.clone())]));
        }
        if view.applies_here(&r.meta).is_none() {
            // On one firewall only the tags are left to tell.
            let places = r.meta.target.iter().filter(|_| view.device.is_none()).flat_map(|t| t.places());
            let tags = r.meta.target_tags.iter().cloned().map(Condition::TargetTag);
            let named = places.map(Condition::Target).chain(tags);
            let here = if r.meta.target_negate { none_of(space, named) } else { one_of(space, named) };
            when = when.intersect(&here);
        }
        for (what, values) in &r.on.others {
            let asked = values.iter().map(|v| Condition::Other(what.clone(), v.clone()));
            when = when.intersect(&one_of(space, asked));
        }
        for (list, make) in [
            (&r.on.source_hip, Condition::SourceHip as fn(Name) -> Condition),
            (&r.on.destination_hip, Condition::DestinationHip),
        ] {
            if !list.is_empty() && !list.iter().any(|h| &**h == "any") {
                when = when.intersect(&one_of(space, list.iter().cloned().map(make)));
            }
        }

        let from = zones(&r.on.from, space, &mut out.missing_zones);
        let to = if r.zones == ZoneScope::Intrazone {
            from.clone()
        } else {
            zones(&r.on.to, space, &mut out.missing_zones)
        };
        if from.is_empty() || to.is_empty() {
            out.inactive = Some(Inactive::NoZone(out.missing_zones.clone()));
            return out;
        }
        let src = self.address(&r.on.source, r.on.negate_source, space);
        let dst = self.address(&r.on.destination, r.on.negate_destination, space);
        let (apps, filtered) = self.apps(&r.on.applications, space);
        let services = self.ports(&r.on.services);
        for (empty, field) in [
            (src.is_empty(), "source"),
            (dst.is_empty(), "destination"),
            (apps.is_empty() && filtered.is_empty(), "application"),
            (services.iter().all(|(p, _)| p.is_empty()), "service"),
        ] {
            if empty {
                out.inactive = Some(Inactive::Empty(field));
                return out;
            }
        }
        let users = users(&r.on.users, space);
        let urls = categories(&r.on.categories, space);
        // Applications by name, then those a filter may select.
        let named = (!apps.is_empty()).then(|| (apps, Facts::any()));
        let selected =
            filtered.into_iter().map(|f| (if f.others { f.maybe.union(unknown) } else { f.maybe }, f.when));
        let applications: Vec<_> = named.into_iter().chain(selected).collect();
        if by_default(r) {
            for (app, ports) in &self.encrypted {
                let decrypted = when.intersect(&one_of(space, [Condition::Decrypted]));
                for (_, filter) in applications.iter().filter(|(apps, _)| apps.contains(*app)) {
                    for (from, to) in zone_pairs(&from, &to, r.zones) {
                        out.cubes.push(Cube {
                            from,
                            to,
                            src: src.clone(),
                            dst: dst.clone(),
                            apps: AtomSet::of([*app]),
                            ports: ports.clone(),
                            users: users.clone(),
                            urls: urls.clone(),
                            when: decrypted.intersect(filter),
                        });
                    }
                }
            }
        }
        for (ports, constrained) in services {
            let when = match constrained {
                Some(name) => when.intersect(&one_of(space, [Condition::SourcePort(name)])),
                None => when.clone(),
            };
            for (from, to) in zone_pairs(&from, &to, r.zones) {
                for (apps, filter) in &applications {
                    out.cubes.push(Cube {
                        from: from.clone(),
                        to: to.clone(),
                        src: src.clone(),
                        dst: dst.clone(),
                        apps: apps.clone(),
                        ports: ports.clone(),
                        users: users.clone(),
                        urls: urls.clone(),
                        when: when.intersect(filter),
                    });
                }
            }
        }
        if out.cubes.is_empty() {
            // An interzone rule whose only zone is the same on both sides.
            out.inactive = Some(Inactive::Empty("zone"));
        }
        out
    }

    fn effect(&self, view: &PolicyView<'e>, r: &SecurityRule) -> Effect {
        let mut options = r.options.clone();
        let mut inspection: Vec<(ProfileKind, Name)> = match &r.inspection {
            Inspection::None => Vec::new(),
            Inspection::Profiles(p) => p.clone(),
            Inspection::Group(name) => {
                let key = view.estate.locate(view.scope, &[ObjectKind::ProfileGroup], name);
                let group = key.and_then(|k| view.estate.scope(k.scope).objects.profile_groups.get(name));
                options.extend(group.into_iter().flat_map(|g| g.others.iter().cloned()));
                // An undefined group inspects nothing, which is what must show up.
                group.map(|g| g.members.clone()).unwrap_or_default()
            }
        };
        inspection.sort();
        // Only blocked traffic gets an ICMP message, and only allowed traffic the rest.
        options.retain(|(o, _)| r.action.is_allow() != (&**o == "icmp-unreachable"));
        options.sort();
        Effect {
            action: r.action,
            inspection: inspection.into(),
            log_start: r.log_start,
            log_end: r.log_end,
            log_forwarding: r.log_forwarding.clone(),
            options: options.into(),
        }
    }

    fn address(&mut self, names: &[Name], negate: bool, space: &mut Space) -> Arc<AddrSet> {
        if !negate && names.iter().any(|n| &**n == "any") {
            return self.any_address.clone();
        }
        let key = (names.to_vec(), negate);
        if let Some(set) = self.addresses.get(&key) {
            return set.clone();
        }
        let found = self.resolver.addresses(names);
        let mut ips = found.ips;
        let mut lists = Vec::new();
        // The most that these lists can hold.
        let mut reach = IpSet::empty();
        for s in &found.symbols {
            if let Some(now) = self.context.resolved.get(s) {
                ips = ips.union(now);
                continue;
            }
            lists.push(space.intern(Key::Address(s.clone())));
            reach = if is_public(s) { reach.union(&unroutable().complement()) } else { IpSet::any() };
        }
        let set = match (found.any, negate) {
            (true, false) => AddrSet::any(),
            (true, true) => AddrSet::none(),
            (false, false) => AddrSet::one_of(ips, lists, &reach),
            (false, true) => AddrSet::none_of(&ips, lists, &reach),
        };
        let set = Arc::new(set);
        self.addresses.insert(key, set.clone());
        set
    }

    fn atoms(&mut self, apps: &[Name], space: &mut Space) -> AtomSet {
        let mut atoms = Vec::with_capacity(apps.len());
        for app in apps {
            let atom = space.intern(Key::App(app.clone()));
            if let Some(ports) = self.resolver.default_ports(app) {
                space.set_defaults(atom, ports);
            }
            if self.resolver.is_described(app) {
                self.known.push(atom);
            }
            atoms.push(atom);
        }
        AtomSet::of(atoms)
    }

    fn name_encrypted(&mut self, space: &mut Space) {
        let catalog = &self.resolver.estate().catalog;
        let mut found: Vec<Name> =
            catalog.iter().filter(|a| a.secure_ports.is_some()).map(|a| a.name.clone()).collect();
        found.sort();
        for app in found {
            if let Some(ports) = self.resolver.secure_ports(&app) {
                let atom = space.intern(Key::App(app.clone()));
                self.atoms(&[app], space);
                self.encrypted.push((atom, Arc::new(Ports::of(ports))));
            }
        }
    }

    fn apps(&mut self, names: &[Name], space: &mut Space) -> (AtomSet, Vec<Filtered>) {
        if let Some(hit) = self.applications.get(names) {
            return hit.clone();
        }
        let m = self.resolver.applications(names);
        let out = if m.any {
            (AtomSet::any(), Vec::new())
        } else {
            let apps = self.atoms(&m.apps, space);
            let mut filtered = Vec::new();
            // Filters without doubts about known applications go together.
            let (plain, doubtful): (Vec<_>, Vec<_>) = m.open_filters.iter().partition(|f| f.maybe.is_empty());
            let name = |f: &&OpenFilter| Condition::Filter(f.key.name.clone());
            if !plain.is_empty() {
                let when = one_of(space, plain.iter().map(name));
                filtered.push(Filtered { maybe: AtomSet::none(), others: true, when });
            }
            for f in doubtful {
                let maybe = self.atoms(&f.maybe, space);
                let when = one_of(space, [name(&f)]);
                filtered.push(Filtered { maybe, others: f.others, when });
            }
            (apps, filtered)
        };
        self.applications.insert(names.to_vec(), out.clone());
        out
    }

    /// Port functions, each with the service that also limits source ports.
    fn ports(&mut self, names: &[Name]) -> Vec<(Arc<Ports>, Option<Name>)> {
        if names.iter().any(|n| &**n == "any") {
            return vec![(self.any_port.clone(), None)];
        }
        if let Some(hit) = self.services.get(names) {
            return hit.clone();
        }
        let mut plain = Ports::of(vertex_net::ServiceSet::empty());
        let mut out = Vec::new();
        for n in names {
            let m = self.resolver.services(std::slice::from_ref(n));
            let mut ports = Ports::of(m.ports);
            if m.application_default {
                ports = ports.union(&Ports::application_default());
            }
            if m.source_ports {
                out.push((Arc::new(ports), Some(n.clone())));
            } else {
                plain = plain.union(&ports);
            }
        }
        if !plain.is_empty() || out.is_empty() {
            out.insert(0, (Arc::new(plain), None));
        }
        self.services.insert(names.to_vec(), out.clone());
        out
    }
}

/// Lists that hold only addresses of the internet.
fn is_public(s: &Symbol) -> bool {
    s.kind == SymbolKind::Region || s.kind == SymbolKind::ExternalList && is_predefined_ip_list(&s.name)
}

fn zones(names: &[Name], space: &Space, missing: &mut Vec<Name>) -> ZoneSet {
    let mut out = ZoneSet::none();
    for n in names {
        if &**n == "any" {
            return space.all_zones();
        }
        match space.zone(n) {
            Some(z) => out.insert(z),
            None if &**n == "multicast" => {}
            None if !missing.contains(n) => missing.push(n.clone()),
            None => {}
        }
    }
    out
}

/// Names can be people or groups, and a person can be in any group. All of
/// them are known users.
fn users(names: &[Name], space: &mut Space) -> UserSet {
    if names.is_empty() || names.iter().any(|n| &**n == "any") {
        return UserSet::any();
    }
    let nameless = ["unknown", "pre-logon"].map(|u| space.intern(Key::User(u.into())));
    let known = AtomSet::except(nameless);
    let mut values = AtomSet::none();
    let mut lists = Vec::new();
    for n in names {
        match &**n {
            "known-user" => values = values.union(&known),
            "unknown" => values = values.union(&AtomSet::one(nameless[0])),
            "pre-logon" => values = values.union(&AtomSet::one(nameless[1])),
            _ => lists.push(space.intern(Key::User(n.clone()))),
        }
    }
    UserSet::one_of(values, lists, &known)
}

/// A site can be in several categories.
fn categories(names: &[Name], space: &mut Space) -> Facts {
    if names.is_empty() || names.iter().any(|n| &**n == "any") {
        return Facts::any();
    }
    let atoms: Vec<Atom> = names.iter().map(|n| space.intern(Key::Url(n.clone()))).collect();
    Facts::one_of(Whole::none(), atoms, &Whole::any())
}

/// Zone combinations a rule covers, as products.
fn zone_pairs(from: &ZoneSet, to: &ZoneSet, scope: ZoneScope) -> Vec<(ZoneSet, ZoneSet)> {
    match scope {
        ZoneScope::Universal => vec![(from.clone(), to.clone())],
        ZoneScope::Intrazone => from.iter().map(|z| (ZoneSet::one(z), ZoneSet::one(z))).collect(),
        ZoneScope::Interzone => {
            let only_from = from.subtract(to);
            let mut out = Vec::new();
            if !only_from.is_empty() {
                out.push((only_from, to.clone()));
            }
            for z in from.intersect(to).iter() {
                let others = to.subtract(&ZoneSet::one(z));
                if !others.is_empty() {
                    out.push((ZoneSet::one(z), others));
                }
            }
            out
        }
    }
}
