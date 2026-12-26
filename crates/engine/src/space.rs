//! The traffic space, and boxes within it.
//!
//! A session is a point: two zones, two addresses, an application, a port, a
//! user and a URL category. A rule is a short list of [`Cube`]s. Everything the
//! engines claim comes from exact operations on cubes.

use crate::listed::{Listed, Whole};
use crate::sets::{Atom, AtomSet, ZoneSet};
use rustc_hash::FxHashMap;
use std::sync::Arc;
use vertex_estate::{Name, Symbol};
use vertex_net::{IpSet, ServiceSet};

/// Addresses by value, with FQDNs, dynamic groups and other lists that only a
/// firewall can expand.
pub type AddrSet = Listed<IpSet>;

/// Users: unknown ones, those before the logon and all others by value, with
/// the names of people and groups as lists.
pub type UserSet = Listed<AtomSet>;

/// Side conditions such as "schedule X is active", and categories of sites.
/// They have no value of their own: each is met or not.
pub type Facts = Listed<Whole>;

/// Which ports match, as a function of the application.
///
/// `application-default` cannot be a plain port set, because the ports depend
/// on the application. Keeping one answer for ports that are the application's
/// defaults and one for ports that are not makes the algebra exact.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Ports {
    pub default: ServiceSet,
    pub other: ServiceSet,
}

impl Ports {
    pub fn any() -> Self {
        Self::of(ServiceSet::full())
    }

    pub fn of(ports: ServiceSet) -> Self {
        Self { default: ports.clone(), other: ports }
    }

    pub fn application_default() -> Self {
        Self { default: ServiceSet::full(), other: ServiceSet::empty() }
    }

    pub fn is_any(&self) -> bool {
        self.default.is_full() && self.other.is_full()
    }

    pub fn is_empty(&self) -> bool {
        self.default.is_empty() && self.other.is_empty()
    }

    /// Whether the answer depends on the application.
    pub fn is_relative(&self) -> bool {
        self.default != self.other
    }

    pub fn is_subset(&self, o: &Self) -> bool {
        self.default.is_subset(&o.default) && self.other.is_subset(&o.other)
    }

    pub fn overlaps(&self, o: &Self) -> bool {
        self.default.overlaps(&o.default) || self.other.overlaps(&o.other)
    }

    pub fn intersect(&self, o: &Self) -> Self {
        Self { default: self.default.intersect(&o.default), other: self.other.intersect(&o.other) }
    }

    pub fn subtract(&self, o: &Self) -> Self {
        Self { default: self.default.subtract(&o.default), other: self.other.subtract(&o.other) }
    }

    pub fn union(&self, o: &Self) -> Self {
        Self { default: self.default.union(&o.default), other: self.other.union(&o.other) }
    }

    /// The part that can occur for applications whose default ports are `d`.
    fn within(&self, d: &ServiceSet) -> Self {
        Self { default: self.default.intersect(d), other: self.other.subtract(d) }
    }

    /// Real ports, valid once restricted to applications with known defaults.
    pub fn concrete(&self) -> ServiceSet {
        self.default.union(&self.other)
    }
}

/// A box in traffic space: the product of one set per dimension.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Cube {
    pub from: ZoneSet,
    pub to: ZoneSet,
    pub src: Arc<AddrSet>,
    pub dst: Arc<AddrSet>,
    pub apps: AtomSet,
    pub ports: Arc<Ports>,
    pub users: UserSet,
    pub urls: Facts,
    pub when: Facts,
}

/// Interned names, and what the engines need to know about them.
pub struct Space {
    ids: FxHashMap<Key, Atom>,
    keys: Vec<Key>,
    /// Default ports of each application atom.
    defaults: FxHashMap<Atom, Arc<ServiceSet>>,
    zones: Vec<Name>,
    zone_ids: FxHashMap<Name, usize>,
    /// Whether zones outside `zones` may exist.
    open_zones: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Key {
    App(Name),
    User(Name),
    Url(Name),
    Address(Symbol),
    Condition(Condition),
}

/// Something that decides whether a rule applies, besides the traffic itself.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Condition {
    /// A schedule is active.
    Schedule(Name),
    /// The rule only applies on certain firewalls.
    Target(Name),
    /// The same for firewalls with a tag.
    TargetTag(Name),
    /// A host information profile matched.
    SourceHip(Name),
    DestinationHip(Name),
    /// The service also requires particular source ports.
    SourcePort(Name),
    /// A filter selects the application, which is not known here.
    Filter(Name),
    /// The firewall reads what is inside an encrypted session.
    Decrypted,
    /// Something else the rule asks for, by its name in the configuration, and
    /// the value it must have.
    Other(Name, Name),
}

/// Says what a rule asks for besides the usual.
pub(crate) fn asks_for(what: &str, value: &str) -> String {
    let subject = match what {
        "source-device" => "the source device",
        "destination-device" => "the destination device",
        "source-imsi" => "the subscriber",
        "source-imei" => "the mobile equipment",
        "source-nw-slice" => "the network slice",
        _ => what,
    };
    format!("{subject} is {value}")
}

impl std::fmt::Display for Condition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Schedule(n) => write!(f, "schedule {n} is active"),
            Self::Target(n) => write!(f, "the firewall is {n}"),
            Self::SourceHip(n) => write!(f, "the source device matches {n}"),
            Self::DestinationHip(n) => write!(f, "the destination device matches {n}"),
            Self::SourcePort(n) => write!(f, "the source port fits service {n}"),
            Self::TargetTag(n) => write!(f, "the firewall has the tag {n}"),
            Self::Filter(n) => write!(f, "filter {n} selects the application"),
            Self::Decrypted => f.write_str("the firewall decrypts the session"),
            Self::Other(what, value) => f.write_str(&asks_for(what, value)),
        }
    }
}

/// Placeholders for zones a configuration does not list. There are two, because
/// traffic from one such zone to another is not traffic within a zone.
const OTHER_ZONES: [&str; 2] = ["(other zone)", "(another zone)"];

/// Whether a zone stands for all that a configuration does not list.
pub fn is_placeholder(zone: &str) -> bool {
    OTHER_ZONES.contains(&zone)
}

impl Space {
    /// `zones` is the complete list when `open` is false.
    pub fn new(zones: impl IntoIterator<Item = Name>, open: bool) -> Self {
        let mut out = Self {
            ids: FxHashMap::default(),
            keys: Vec::new(),
            defaults: FxHashMap::default(),
            zones: Vec::new(),
            zone_ids: FxHashMap::default(),
            open_zones: open,
        };
        if open {
            OTHER_ZONES.iter().for_each(|z| out.add_zone(&(*z).into()));
        }
        for z in zones {
            out.add_zone(&z);
        }
        out
    }

    fn add_zone(&mut self, name: &Name) {
        if !self.zone_ids.contains_key(name) {
            self.zone_ids.insert(name.clone(), self.zones.len());
            self.zones.push(name.clone());
        }
    }

    pub fn zones(&self) -> &[Name] {
        &self.zones
    }

    pub fn has_open_zones(&self) -> bool {
        self.open_zones
    }

    pub fn zone(&self, name: &str) -> Option<usize> {
        self.zone_ids.get(name).copied()
    }

    /// The zones of a session, or placeholders for those the configuration
    /// does not list.
    pub fn zones_of(&self, from: &str, to: &str) -> Option<(usize, usize)> {
        let known = |name: &str| self.zone(name).filter(|_| !is_placeholder(name));
        let other = |i: usize| self.open_zones.then_some(i);
        Some((known(from).or_else(|| other(0))?, known(to).or_else(|| other(usize::from(from != to)))?))
    }

    pub fn all_zones(&self) -> ZoneSet {
        ZoneSet::all(self.zones.len())
    }

    pub fn intern(&mut self, key: Key) -> Atom {
        if let Some(id) = self.ids.get(&key) {
            return *id;
        }
        let id = self.keys.len() as Atom;
        self.ids.insert(key.clone(), id);
        self.keys.push(key);
        id
    }

    pub fn lookup(&self, key: &Key) -> Option<Atom> {
        self.ids.get(key).copied()
    }

    pub fn key(&self, atom: Atom) -> Option<&Key> {
        self.keys.get(atom as usize)
    }

    pub fn set_defaults(&mut self, app: Atom, ports: ServiceSet) {
        self.defaults.entry(app).or_insert_with(|| Arc::new(ports));
    }

    pub fn defaults(&self, app: Atom) -> Option<&Arc<ServiceSet>> {
        self.defaults.get(&app)
    }

    /// The whole space.
    pub fn everything(&self) -> Cube {
        Cube {
            from: self.all_zones(),
            to: self.all_zones(),
            src: Arc::new(AddrSet::any()),
            dst: Arc::new(AddrSet::any()),
            apps: AtomSet::any(),
            ports: Arc::new(Ports::any()),
            users: UserSet::any(),
            urls: Facts::any(),
            when: Facts::any(),
        }
    }

    /// Whether one of these applications can use one of these ports.
    fn can_use(&self, apps: &AtomSet, ports: &Ports) -> bool {
        let possible = |app: &Atom| match self.defaults(*app) {
            Some(d) => ports.default.overlaps(d) || !ports.other.is_subset(d),
            None => !ports.is_empty(),
        };
        apps.listed().map_or_else(|| !ports.is_empty(), |list| list.iter().any(possible))
    }

    /// Splits listed applications into groups that share default ports, with
    /// the port function reduced to what can actually occur for each group.
    fn by_defaults(&self, apps: &AtomSet, ports: &Ports) -> Option<Vec<(AtomSet, Ports)>> {
        let listed = apps.listed()?;
        let mut groups: Vec<(Option<&Arc<ServiceSet>>, Vec<Atom>)> = Vec::new();
        for app in listed {
            let d = self.defaults(*app);
            match groups.iter_mut().find(|(g, _)| *g == d) {
                Some((_, list)) => list.push(*app),
                None => groups.push((d, vec![*app])),
            }
        }
        let reduce = |d: Option<&Arc<ServiceSet>>| d.map_or_else(|| ports.clone(), |d| ports.within(d));
        Some(groups.into_iter().map(|(d, list)| (AtomSet::of(list), reduce(d))).collect())
    }

    /// Real ports and applications of a cube, one row per distinct answer.
    pub fn services(&self, cube: &Cube) -> Vec<(AtomSet, Ports)> {
        if !cube.ports.is_relative() {
            return vec![(cube.apps.clone(), (*cube.ports).clone())];
        }
        let groups = self.by_defaults(&cube.apps, &cube.ports);
        let groups = groups.unwrap_or_else(|| vec![(cube.apps.clone(), (*cube.ports).clone())]);
        groups.into_iter().filter(|(_, p)| !p.is_empty()).collect()
    }
}

impl Cube {
    /// Whether no session can be in this cube.
    pub fn is_empty(&self, space: &Space) -> bool {
        self.from.is_empty()
            || self.to.is_empty()
            || self.src.is_empty()
            || self.dst.is_empty()
            || self.apps.is_empty()
            || self.users.is_empty()
            || self.urls.is_empty()
            || self.when.is_empty()
            || self.ports.is_empty()
            || (self.ports.is_relative() && !space.can_use(&self.apps, &self.ports))
    }

    /// Everything but the service, which needs [`Space`].
    fn others_overlap(&self, o: &Cube) -> bool {
        self.from.overlaps(&o.from)
            && self.to.overlaps(&o.to)
            && self.apps.overlaps(&o.apps)
            && self.users.overlaps(&o.users)
            && self.urls.overlaps(&o.urls)
            && self.when.overlaps(&o.when)
            && (Arc::ptr_eq(&self.dst, &o.dst) || self.dst.overlaps(&o.dst))
            && (Arc::ptr_eq(&self.src, &o.src) || self.src.overlaps(&o.src))
    }

    pub fn overlaps(&self, o: &Cube, space: &Space) -> bool {
        if !self.others_overlap(o) || !self.ports.overlaps(&o.ports) {
            return false;
        }
        if !self.ports.is_relative() && !o.ports.is_relative() {
            return true;
        }
        space.can_use(&self.apps.intersect(&o.apps), &self.ports.intersect(&o.ports))
    }

    /// Whether every session in this cube is also in `o`.
    pub fn is_subset(&self, o: &Cube, space: &Space) -> bool {
        self.from.is_subset(&o.from)
            && self.to.is_subset(&o.to)
            && self.apps.is_subset(&o.apps)
            && self.users.is_subset(&o.users)
            && self.urls.is_subset(&o.urls)
            && self.when.is_subset(&o.when)
            && (Arc::ptr_eq(&self.dst, &o.dst) || self.dst.is_subset(&o.dst))
            && (Arc::ptr_eq(&self.src, &o.src) || self.src.is_subset(&o.src))
            && self.ports_within(o, space)
    }

    fn ports_within(&self, o: &Cube, space: &Space) -> bool {
        Arc::ptr_eq(&self.ports, &o.ports)
            || self.ports.is_subset(&o.ports)
            // What looks too wide may be impossible for these applications.
            || space
                .by_defaults(&self.apps, &self.ports)
                .is_some_and(|groups| groups.iter().all(|(_, p)| p.is_subset(&o.ports)))
    }

    pub fn intersect(&self, o: &Cube, space: &Space) -> Option<Cube> {
        if !self.overlaps(o, space) {
            return None;
        }
        Some(Cube {
            from: self.from.intersect(&o.from),
            to: self.to.intersect(&o.to),
            src: meet(&self.src, &o.src, AddrSet::is_subset, AddrSet::intersect),
            dst: meet(&self.dst, &o.dst, AddrSet::is_subset, AddrSet::intersect),
            apps: self.apps.intersect(&o.apps),
            ports: meet(&self.ports, &o.ports, Ports::is_subset, Ports::intersect),
            users: self.users.intersect(&o.users),
            urls: self.urls.intersect(&o.urls),
            when: self.when.intersect(&o.when),
        })
    }

    /// Appends the parts of this cube that are not in `o`. The parts are disjoint.
    pub fn subtract(&self, o: &Cube, space: &Space, out: &mut Vec<Cube>) {
        if !self.overlaps(o, space) {
            out.push(self.clone());
            return;
        }
        // Peel off one dimension at a time; `rest` stays inside `o` in every
        // dimension already handled.
        let mut rest = self.clone();
        macro_rules! peel {
            ($dim:ident) => {
                if !rest.$dim.is_subset(&o.$dim) {
                    out.push(Cube { $dim: rest.$dim.subtract(&o.$dim), ..rest.clone() });
                    rest.$dim = rest.$dim.intersect(&o.$dim);
                }
            };
        }
        macro_rules! peel_listed {
            ($dim:ident) => {
                if !rest.$dim.is_subset(&o.$dim) {
                    rest.$dim.subtract(&o.$dim, |part| out.push(Cube { $dim: part.into(), ..rest.clone() }));
                    rest.$dim = rest.$dim.intersect(&o.$dim).into();
                }
            };
        }
        peel_listed!(when);
        peel!(from);
        peel!(to);
        peel_listed!(users);
        peel_listed!(urls);
        peel!(apps);
        peel_listed!(dst);
        peel_listed!(src);
        if Arc::ptr_eq(&rest.ports, &o.ports) || rest.ports.is_subset(&o.ports) {
            return;
        }
        if !rest.ports.is_relative() && !o.ports.is_relative() {
            out.push(Cube { ports: Arc::new(rest.ports.subtract(&o.ports)), ..rest });
            return;
        }
        let groups = space.by_defaults(&rest.apps, &rest.ports);
        for (apps, ports) in groups.unwrap_or_else(|| vec![(rest.apps.clone(), (*rest.ports).clone())]) {
            let left = ports.subtract(&o.ports);
            if !left.is_empty() {
                out.push(Cube { apps, ports: Arc::new(left), ..rest.clone() });
            }
        }
    }
}

fn meet<T>(
    a: &Arc<T>,
    b: &Arc<T>,
    is_subset: impl Fn(&T, &T) -> bool,
    intersect: impl Fn(&T, &T) -> T,
) -> Arc<T> {
    if Arc::ptr_eq(a, b) || is_subset(a, b) {
        a.clone()
    } else if is_subset(b, a) {
        b.clone()
    } else {
        Arc::new(intersect(a, b))
    }
}

/// The parts of `from` that are not in `by`.
pub fn subtract_all(from: &[Cube], by: &Cube, space: &Space) -> Vec<Cube> {
    let mut out = Vec::with_capacity(from.len());
    from.iter().for_each(|cube| cube.subtract(by, space, &mut out));
    out
}
