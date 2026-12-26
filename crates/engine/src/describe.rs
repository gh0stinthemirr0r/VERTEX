//! Regions of traffic in words.

use crate::listed::{Listed, Values};
use crate::reach::unroutable;
use crate::sets::{Atom, AtomSet, ZoneSet};
use crate::space::{AddrSet, Condition, Cube, Key, Ports, Space, UserSet, is_placeholder};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use vertex_net::{IpSet, ServiceSet};

/// How much of an answer is spelled out.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Extent {
    /// Regions for each rule.
    pub regions: usize,
    /// Members of each list in a region.
    pub names: usize,
}

impl Extent {
    /// As much as somebody reads on a screen.
    pub const SCREEN: Self = Self { regions: 12, names: 8 };
    /// All of it, for a file that others work with.
    pub const WHOLE: Self = Self { regions: u32::MAX as usize, names: u32::MAX as usize };

    /// Regions for each of so many rules. Nobody reads a dozen parts for each
    /// of a thousand.
    pub fn each(self, rules: usize) -> usize {
        if rules > 300 && self == Self::SCREEN { 3 } else { self.regions }
    }
}

/// A readable cube. `any` stands for a whole dimension.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct Region {
    pub from: Vec<String>,
    pub to: Vec<String>,
    pub source: Vec<String>,
    pub destination: Vec<String>,
    pub applications: Vec<String>,
    pub services: Vec<String>,
    pub users: Vec<String>,
    pub categories: Vec<String>,
    /// Side conditions, such as "schedule X is active".
    pub conditions: Vec<String>,
    /// Lists and groups that take in all of this traffic, unless the question
    /// names them itself.
    pub only_in: Vec<String>,
    /// Lists and groups that leave some of what the question names out of it.
    pub not_in: Vec<String>,
    /// Filters that must select an application the question names, and those
    /// that must not. Which ones they select, only the firewall knows.
    pub if_selected: Vec<String>,
    pub unless_selected: Vec<String>,
    /// Whether anything the question names is in those it has to be in, and so
    /// whether there is such traffic at all, only the firewall knows.
    pub unsure: bool,
    /// Both ends are behind the same router or tunnel, so this traffic does not
    /// come through here.
    pub passes_by: bool,
}

impl Region {
    /// Describes a cube, listing at most `limit` members per field.
    pub fn of(cube: &Cube, space: &Space, limit: usize) -> Self {
        let said = |lists: &[Atom]| lists.iter().map(|a| atom(*a, space)).collect::<Vec<_>>();
        let filter = |a: &Atom| match space.key(*a) {
            Some(Key::Condition(Condition::Filter(n))) => Some(format!("others in filter {n}")),
            _ => None,
        };
        let (apps, services) = usage(cube, space, limit);
        let mut applications = names(&apps, space, limit);
        let mut conditions = Vec::new();
        for need in cube.when.needed() {
            let filters: Option<Vec<String>> = need.lists.iter().map(filter).collect();
            match filters {
                // Applications nobody can name here are those the filter selects.
                Some(filters) if cube.apps.listed().is_none() => applications = cut(filters, limit),
                _ => conditions.push(said(&need.lists).join(" or ")),
            }
        }
        conditions.extend(said(cube.when.refused()).into_iter().map(|c| format!("not: {c}")));
        Self {
            from: zones(&cube.from, space),
            to: zones(&cube.to, space),
            source: addresses(&cube.src, space, limit),
            destination: addresses(&cube.dst, space, limit),
            applications,
            services,
            users: users(&cube.users, space, limit),
            categories: listed(&cube.urls, |_| vec!["any".into()], |_| true, space, limit),
            conditions,
            only_in: Vec::new(),
            not_in: Vec::new(),
            if_selected: Vec::new(),
            unless_selected: Vec::new(),
            unsure: false,
            passes_by: false,
        }
    }

    /// One line, leaving out every field that is unrestricted.
    pub fn sentence(&self) -> String {
        let is_any = |l: &[String]| l.len() == 1 && l[0] == "any";
        let side = |zone: &[String], address: &[String]| match (is_any(zone), is_any(address)) {
            (true, true) => "anywhere".to_owned(),
            (true, false) => address.join(", "),
            (false, true) => format!("zone {}", zone.join(", ")),
            (false, false) => format!("{} in {}", address.join(", "), zone.join(", ")),
        };
        let mut out = format!("{} to {}", side(&self.from, &self.source), side(&self.to, &self.destination));
        for (label, list) in [
            ("", &self.applications),
            ("on ", &self.services),
            ("for ", &self.users),
            ("to category ", &self.categories),
        ] {
            if !is_any(list) {
                out.push_str(&format!(", {label}{}", list.join(", ")));
            }
        }
        for c in &self.conditions {
            out.push_str(&format!(", when {c}"));
        }
        out
    }
}

fn cut(mut list: Vec<String>, limit: usize) -> Vec<String> {
    if list.len() > limit {
        let more = list.len() - limit;
        list.truncate(limit);
        list.push(format!("+{more} more"));
    }
    list
}

pub(crate) fn zones(set: &ZoneSet, space: &Space) -> Vec<String> {
    let all = space.zones();
    if set.len() == all.len() {
        return vec!["any".into()];
    }
    let except = set.len() * 2 > all.len() && all.len() - set.len() <= 3 && all.len() > 4;
    let listed = |want: bool| -> Vec<String> {
        let mut out: Vec<String> =
            (0..all.len()).filter(|z| set.contains(*z) == want).map(|z| all[z].to_string()).collect();
        // Two of them exist only to tell traffic between zones from traffic within one.
        if out.iter().filter(|z| is_placeholder(z)).count() > 1 {
            out.retain(|z| !is_placeholder(z));
            out.insert(0, "zones not listed here".into());
        }
        out
    };
    if except { vec![format!("any except {}", listed(false).join(", "))] } else { listed(true) }
}

pub(crate) fn addresses(set: &AddrSet, space: &Space, limit: usize) -> Vec<String> {
    // Countries hold only addresses of the internet, which goes without saying.
    let unlimited = |v: &IpSet| v.complement().is_subset(unroutable());
    listed(set, |v| ips(v, limit), unlimited, space, limit)
}

fn users(set: &UserSet, space: &Space, limit: usize) -> Vec<String> {
    let nameless = |v: &AtomSet| match v.exceptions() {
        Some(e) if e.len() == 2 => vec!["known-user".into()],
        _ => names(v, space, limit),
    };
    listed(set, nameless, |v| v.exceptions().is_some(), space, limit)
}

/// A set in words: what belongs to it by value, the lists it takes and those
/// it leaves out. Each of these is shortened by itself, `by_value` included,
/// so that the number left out is right.
fn listed<S: Values>(
    set: &Listed<S>,
    by_value: impl Fn(&S) -> Vec<String>,
    unlimited: impl Fn(&S) -> bool,
    space: &Space,
    limit: usize,
) -> Vec<String> {
    let said = |atoms: &[Atom]| {
        let mut out: Vec<String> = atoms.iter().map(|a| atom(*a, space)).collect();
        out.sort();
        out
    };
    let mut out = Vec::new();
    match set.needed() {
        [] => out = by_value(&set.values),
        needed => {
            let sure = needed.iter().fold(set.values.clone(), |v, e| v.intersect(&e.values));
            if !sure.is_empty() {
                out = by_value(&sure);
            }
            match needed {
                [one] if unlimited(&set.values) => out.extend(cut(said(&one.lists), limit)),
                _ => {
                    let limited = Some(&set.values).filter(|v| !unlimited(v));
                    let part = limited.map(|v| by_value(&v.subtract(&sure)).join(", "));
                    let lists = needed.iter().map(|e| said(&e.lists).join(" or "));
                    out.push(part.into_iter().chain(lists).collect::<Vec<_>>().join(" that is also in "));
                }
            }
        }
    }
    if !set.refused().is_empty() {
        let gone = cut(said(set.refused()), limit).join(", ");
        match out.as_mut_slice() {
            [one] if one == "any" => *one = format!("any except {gone}"),
            [one] if one.starts_with("any except ") => *one = format!("{one}, {gone}"),
            [one] if !one.contains(", ") => *one = format!("{one} except {gone}"),
            // Behind a comma, it is about all of them and not just the last.
            _ => out.push(format!("except {gone}")),
        }
    }
    out
}

/// Address ranges, or their exceptions when that is shorter to read.
fn ips(set: &IpSet, limit: usize) -> Vec<String> {
    if set.is_empty() {
        return Vec::new();
    }
    let rest = set.complement();
    if !rest.is_empty() && rest.fragments() < set.fragments() && rest.fragments() <= limit {
        return vec![format!("any except {}", rest.describe(limit).join(", "))];
    }
    if set.v4.is_full() && set.v6.is_empty() {
        return vec!["any IPv4".into()];
    }
    if set.v6.is_full() && set.v4.is_empty() {
        return vec!["any IPv6".into()];
    }
    set.describe(limit)
}

pub(crate) fn atom(a: Atom, space: &Space) -> String {
    match space.key(a) {
        Some(Key::App(n) | Key::User(n) | Key::Url(n)) => n.to_string(),
        Some(Key::Address(s)) => s.to_string(),
        Some(Key::Condition(c)) => c.to_string(),
        None => "other".into(),
    }
}

fn names(set: &AtomSet, space: &Space, limit: usize) -> Vec<String> {
    let list = |items: &[Atom]| {
        let mut out: Vec<String> = items.iter().map(|a| atom(*a, space)).collect();
        out.sort();
        cut(out, limit)
    };
    match (set.listed(), set.exceptions()) {
        (Some(items), _) => list(items),
        (_, Some([])) => vec!["any".into()],
        (_, Some(items)) => vec![format!("any except {}", list(items).join(", "))],
        _ => Vec::new(),
    }
}

/// The applications of a cube that have a port in it, and those ports.
fn usage(cube: &Cube, space: &Space, limit: usize) -> (AtomSet, Vec<String>) {
    let Ports { default, other } = &*cube.ports;
    if !cube.ports.is_relative() {
        return (cube.apps.clone(), ports(default, limit));
    }
    let mut apps = cube.apps.clone();
    // With listed applications the real ports are known.
    if cube.apps.listed().is_some_and(|l| l.iter().all(|a| space.defaults(*a).is_some())) {
        let used = space.services(cube);
        let left = used.iter().flat_map(|(a, _)| a.listed().unwrap_or_default());
        apps = AtomSet::of(left.copied().collect::<Vec<_>>());
        let mut sets = used.iter().map(|(_, p)| p.concrete());
        let first = sets.next().unwrap_or_else(ServiceSet::empty);
        let mut same = true;
        let all = sets.fold(first.clone(), |all, set| {
            same &= set == first;
            all.union(&set)
        });
        // Otherwise it would look as if each could use the ports of the others.
        if same || !default.is_empty() && !other.is_empty() {
            return (apps, ports(&all, limit));
        }
        let all = ports(&all, limit).join(", ");
        let how = if other.is_empty() {
            format!("application-default ({all})")
        } else {
            format!("{all} except application-default")
        };
        return (apps, vec![how]);
    }
    let within = |set: &ServiceSet| ports(set, limit).join(", ");
    let mut out = Vec::new();
    if default.is_full() {
        out.push("application-default".into());
    } else if !default.is_empty() {
        out.push(format!("application-default within {}", within(default)));
    }
    if other.is_full() {
        out.push("any except application-default".into());
    } else if !other.is_empty() {
        out.push(format!("{} except application-default", within(other)));
    }
    (apps, out)
}

fn ports(set: &ServiceSet, limit: usize) -> Vec<String> {
    let rest = set.complement();
    if !rest.is_empty() && !set.is_empty() && rest.describe(limit + 1).len() < set.describe(limit + 1).len() {
        return vec![format!("any except {}", rest.describe(limit).join(", "))];
    }
    set.describe(limit)
}
