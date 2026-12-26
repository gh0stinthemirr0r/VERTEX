//! First-match lookup for single sessions, fast enough for whole log exports.
//!
//! Rules are grouped into blocks. For each dimension a block keeps one bit row
//! per distinct answer, so a lookup is a handful of searches and an AND.

use crate::compile::Policy;
use crate::listed::Values;
use crate::sets::{Atom, AtomSet};
use crate::space::{AddrSet, Condition, Cube, Facts, Key, Space, UserSet};
use rayon::prelude::*;
use rustc_hash::FxHashMap;
use smallvec::SmallVec;
use std::net::IpAddr;
use vertex_estate::catalog::Catalog;
use vertex_net::{IpSet, ProtoPort, RangeSet};

const WORDS: usize = 32;
const BLOCK: usize = WORDS * 64;
type Row = [u64; WORDS];
const EMPTY: Row = [0; WORDS];

/// A name that no rule mentions.
pub const UNLISTED: Atom = Atom::MAX;

/// One session to look up. Build it with [`Classifier::session`].
#[derive(Debug, Clone)]
pub struct Session {
    pub from: usize,
    pub to: usize,
    pub src: IpAddr,
    pub dst: IpAddr,
    /// The application, then the container it belongs to. Empty when unknown.
    pub apps: SmallVec<[Atom; 2]>,
    pub port: ProtoPort,
    /// Whether the port is one of the application's defaults, if that is known.
    pub is_default: Option<bool>,
    pub user: Option<Atom>,
    pub url: Option<Atom>,
    /// The application is described well enough to tell which filters select it.
    pub app_known: bool,
}

/// The rule that decides a session, and rules that might decide it instead.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Match {
    pub rule: Option<usize>,
    /// Earlier rules that depend on something not known here, such as what an
    /// external list contains or which groups a user belongs to.
    pub maybe: SmallVec<[usize; 2]>,
}

impl Match {
    /// Takes in what is known from elsewhere about the rules that might match:
    /// whether they do, or nothing.
    pub fn settle(self, known: impl Fn(usize) -> Option<bool>) -> Self {
        let mut maybe = SmallVec::new();
        for i in self.maybe {
            match known(i) {
                Some(true) => return Self { rule: Some(i), maybe },
                Some(false) => {}
                None => maybe.push(i),
            }
        }
        Self { rule: self.rule, maybe }
    }
}

pub struct Classifier {
    blocks: Vec<Block>,
}

struct Block {
    rules: Vec<u32>,
    from: Vec<Row>,
    to: Vec<Row>,
    src: Addresses,
    dst: Addresses,
    port_default: Table<ProtoPort>,
    port_other: Table<ProtoPort>,
    apps: Names,
    /// Cubes whose filter selects applications that are not known here.
    app_open: Row,
    /// By what is known of a user, and by the names rules give them.
    users: Names,
    users_sure: Names,
    user_any: Row,
    urls_sure: Names,
    /// Cubes with side conditions.
    conditional: Row,
}

/// Cubes an address may match, and those it matches whatever is in the lists
/// they name. Only blocks with such lists need the second answer.
struct Addresses {
    may: (Table<u32>, Table<u128>),
    sure: Option<(Table<u32>, Table<u128>)>,
}

impl Addresses {
    fn build<'a>(sets: impl Iterator<Item = &'a AddrSet> + Clone) -> Self {
        let table = |sets: &[&IpSet]| {
            (Table::build(sets.iter().map(|s| &s.v4)), Table::build(sets.iter().map(|s| &s.v6)))
        };
        let may: Vec<&IpSet> = sets.clone().map(|s| &s.values).collect();
        let sure = sets.clone().any(AddrSet::has_lists).then(|| {
            let certain: Vec<IpSet> = sets.map(AddrSet::certain).collect();
            table(&certain.iter().collect::<Vec<_>>())
        });
        Self { may: table(&may), sure }
    }

    #[inline]
    fn get(&self, ip: IpAddr) -> (&Row, &Row) {
        let may = look(&self.may, ip);
        (may, self.sure.as_ref().map_or(may, |t| look(t, ip)))
    }
}

#[inline]
fn look((v4, v6): &(Table<u32>, Table<u128>), ip: IpAddr) -> &Row {
    match ip {
        IpAddr::V4(a) => v4.get(a.into()),
        IpAddr::V6(a) => v6.get(a.into()),
    }
}

/// Bit rows for consecutive intervals of an ordered dimension.
struct Table<T> {
    starts: Vec<T>,
    rows: Vec<Row>,
}

impl<T: vertex_net::Point> Table<T> {
    fn build<'a>(sets: impl Iterator<Item = &'a RangeSet<T>>) -> Self {
        let mut events: Vec<(T, u16, bool)> = Vec::new();
        for (i, set) in sets.enumerate() {
            for (lo, hi) in set.iter() {
                events.push((lo, i as u16, true));
                if let Some(end) = hi.succ() {
                    events.push((end, i as u16, false));
                }
            }
        }
        events.sort_unstable_by_key(|(at, _, _)| *at);
        let mut out = Self { starts: vec![T::MIN], rows: vec![EMPTY] };
        let mut row = EMPTY;
        let mut k = 0;
        while k < events.len() {
            let at = events[k].0;
            while let Some((_, i, on)) = events.get(k).filter(|e| e.0 == at) {
                let (word, bit) = (*i as usize / 64, 1u64 << (i % 64));
                if *on {
                    row[word] |= bit
                } else {
                    row[word] &= !bit
                }
                k += 1;
            }
            if at == T::MIN {
                out.rows[0] = row;
            } else if out.rows.last() != Some(&row) {
                out.starts.push(at);
                out.rows.push(row);
            }
        }
        out
    }

    #[inline]
    fn get(&self, at: T) -> &Row {
        &self.rows[self.starts.partition_point(|s| *s <= at) - 1]
    }
}

/// Bit rows for names, with one row for every name not listed.
struct Names {
    ids: FxHashMap<Atom, u32>,
    rows: Vec<Row>,
}

impl Names {
    fn build<'a>(sets: impl Iterator<Item = &'a AtomSet> + Clone) -> Self {
        let mut ids: FxHashMap<Atom, u32> = FxHashMap::default();
        for set in sets.clone() {
            for a in set.listed().or(set.exceptions()).into_iter().flatten() {
                let next = ids.len() as u32 + 1;
                ids.entry(*a).or_insert(next);
            }
        }
        let mut rows = vec![EMPTY; ids.len() + 1];
        for (i, set) in sets.enumerate() {
            let (word, bit) = (i / 64, 1u64 << (i % 64));
            if let Some(listed) = set.listed() {
                for a in listed {
                    rows[ids[a] as usize][word] |= bit;
                }
            } else {
                for row in &mut rows {
                    row[word] |= bit;
                }
                for a in set.exceptions().into_iter().flatten() {
                    rows[ids[a] as usize][word] &= !bit;
                }
            }
        }
        Self { ids, rows }
    }

    #[inline]
    fn get(&self, a: Atom) -> &Row {
        &self.rows[self.ids.get(&a).copied().unwrap_or(0) as usize]
    }
}

impl Classifier {
    pub fn new(policy: &Policy, space: &Space) -> Self {
        let cubes: Vec<(u32, &Cube)> = policy
            .rules
            .iter()
            .enumerate()
            .flat_map(|(i, r)| r.cubes.iter().map(move |c| (i as u32, c)))
            .collect();
        let zones = space.zones().len();
        let is_filter = |a: &Atom| matches!(space.key(*a), Some(Key::Condition(Condition::Filter(_))));
        let build = |chunk: &[(u32, &Cube)]| {
            let row = |test: &dyn Fn(&Cube) -> bool| {
                let mut out = EMPTY;
                for i in (0..chunk.len()).filter(|i| test(chunk[*i].1)) {
                    out[i / 64] |= 1 << (i % 64);
                }
                out
            };
            let of = || chunk.iter().map(|(_, c)| *c);
            let users: Vec<AtomSet> = of().map(|c| sure_user(&c.users)).collect();
            let urls: Vec<AtomSet> = of().map(|c| sure_site(&c.urls)).collect();
            Block {
                rules: chunk.iter().map(|(r, _)| *r).collect(),
                from: (0..zones).map(|z| row(&|c| c.from.contains(z))).collect(),
                to: (0..zones).map(|z| row(&|c| c.to.contains(z))).collect(),
                src: Addresses::build(of().map(|c| &*c.src)),
                dst: Addresses::build(of().map(|c| &*c.dst)),
                port_default: Table::build(of().map(|c| &c.ports.default)),
                port_other: Table::build(of().map(|c| &c.ports.other)),
                apps: Names::build(of().map(|c| &c.apps)),
                app_open: row(&|c| c.when.needed().iter().any(|e| e.lists.iter().any(is_filter))),
                users: Names::build(of().map(|c| &c.users.values)),
                users_sure: Names::build(users.iter()),
                user_any: row(&|c| c.users.is_any()),
                urls_sure: Names::build(urls.iter()),
                conditional: row(&|c| !c.when.is_any()),
            }
        };
        Self { blocks: cubes.par_chunks(BLOCK).map(build).collect() }
    }

    /// Finds the first rule that certainly matches, and any that might come first.
    pub fn find(&self, s: &Session) -> Match {
        let mut out = Match::default();
        for b in &self.blocks {
            if b.find(s, &mut out) {
                break;
            }
        }
        out
    }

    pub fn find_all(&self, sessions: &[Session]) -> Vec<Match> {
        sessions.par_iter().with_min_len(256).map(|s| self.find(s)).collect()
    }

    /// Prepares a session. `None` when it names a zone that does not exist.
    pub fn session(space: &Space, flow: &Flow<'_>, catalog: &Catalog) -> Option<Session> {
        let app = |n: &str| space.lookup(&Key::App(n.into())).unwrap_or(UNLISTED);
        let container = flow.application.and_then(|a| catalog.container_of(a));
        let apps: SmallVec<[Atom; 2]> = flow.application.into_iter().chain(container).map(app).collect();
        let port = ProtoPort::new(flow.protocol, flow.port);
        let info = flow.application.and_then(|a| catalog.get(a));
        let custom = apps.first().and_then(|a| space.defaults(*a)).map(|d| &**d);
        let defaults = custom.or_else(|| info.and_then(|i| i.ports.as_ref()));
        let (from, to) = space.zones_of(flow.from, flow.to)?;
        Some(Session {
            from,
            to,
            src: flow.source,
            dst: flow.destination,
            is_default: defaults.map(|d| d.contains(port)),
            app_known: info.is_some() || custom.is_some(),
            apps,
            port,
            user: flow.user.map(|u| space.lookup(&Key::User(u.into())).unwrap_or(UNLISTED)),
            url: flow.category.map(|c| space.lookup(&Key::Url(c.into())).unwrap_or(UNLISTED)),
        })
    }
}

/// A session by name, before its names are looked up.
#[derive(Debug, Clone, Copy)]
pub struct Flow<'a> {
    pub from: &'a str,
    pub to: &'a str,
    pub source: IpAddr,
    pub destination: IpAddr,
    pub protocol: u8,
    pub port: u16,
    pub application: Option<&'a str>,
    pub user: Option<&'a str>,
    pub category: Option<&'a str>,
}

impl Block {
    /// Adds this block's findings; true once a certain match is found.
    fn find(&self, s: &Session, out: &mut Match) -> bool {
        let (from, to) = (&self.from[s.from], &self.to[s.to]);
        let (src, src_sure) = self.src.get(s.src);
        let (dst, dst_sure) = self.dst.get(s.dst);
        let (on, off) = (self.port_default.get(s.port), self.port_other.get(s.port));
        // An unlisted name matches exactly the rules that accept anything.
        let app = self.apps.get(s.apps.first().copied().unwrap_or(UNLISTED));
        let container = s.apps.get(1).map_or(app, |c| self.apps.get(*c));
        let user = s.user.map(|u| self.users.get(u));
        let user_sure = s.user.map_or(&self.user_any, |u| self.users_sure.get(u));
        let url_sure = self.urls_sure.get(s.url.unwrap_or(UNLISTED));
        let app_unknown = if s.apps.is_empty() { u64::MAX } else { 0 };
        // Which filters may select a known application is known too: those that
        // name it, if any rule does.
        let named = s.apps.first().is_some_and(|a| *a != UNLISTED);
        let (by_name, by_family) = match (s.app_known, named) {
            (false, _) => (u64::MAX, u64::MAX),
            (true, true) => (u64::MAX, 0),
            (true, false) => (0, 0),
        };

        for w in 0..self.rules.len().div_ceil(64) {
            // Rows live in different cache lines, so stop as soon as nothing is
            // left: zones alone usually rule out most of a block.
            let mut maybe = from[w] & to[w];
            macro_rules! narrow {
                ($mask:expr) => {
                    maybe &= $mask;
                    if maybe == 0 {
                        continue;
                    }
                };
            }
            narrow!(dst[w]);
            narrow!(src[w]);
            let open = self.app_open[w];
            let apps = (app[w] & (!open | by_name)) | (container[w] & (!open | by_family));
            narrow!(apps | app_unknown);
            let (port_sure, port_maybe) = match s.is_default {
                Some(true) => (on[w], on[w]),
                Some(false) => (off[w], off[w]),
                None => (on[w] & off[w], on[w] | off[w]),
            };
            narrow!(port_maybe);
            narrow!(user.map_or(u64::MAX, |u| u[w]));
            let sure = maybe
                & src_sure[w]
                & dst_sure[w]
                & apps
                & port_sure
                & user_sure[w]
                & url_sure[w]
                & !self.conditional[w];
            // Only uncertain rules ahead of the certain one matter.
            let mut open =
                if sure == 0 { maybe } else { maybe & !sure & sure.isolate_lowest_one().wrapping_sub(1) };
            while open != 0 {
                let rule = self.rules[w * 64 + open.trailing_zeros() as usize] as usize;
                if out.maybe.last() != Some(&rule) {
                    out.maybe.push(rule);
                }
                open &= open - 1;
            }
            if sure != 0 {
                let rule = self.rules[w * 64 + sure.trailing_zeros() as usize] as usize;
                out.maybe.retain(|r| *r != rule);
                out.rule = Some(rule);
                return true;
            }
        }
        false
    }
}

/// Users that match whatever groups they belong to.
fn sure_user(set: &UserSet) -> AtomSet {
    if !set.refused().is_empty() {
        return AtomSet::none();
    }
    let named = |lists: &[Atom]| AtomSet::of(lists.iter().copied());
    set.needed().iter().fold(set.values.clone(), |v, e| v.intersect(&e.values.union(&named(&e.lists))))
}

/// Categories that match whatever else a site belongs to.
fn sure_site(set: &Facts) -> AtomSet {
    if set.values.is_empty() || !set.refused().is_empty() {
        return AtomSet::none();
    }
    let named = |lists: &[Atom]| AtomSet::of(lists.iter().copied());
    set.needed().iter().fold(AtomSet::any(), |v, e| v.intersect(&named(&e.lists)))
}

#[cfg(test)]
mod tests {
    use super::Match;
    use smallvec::smallvec;

    #[test]
    fn what_is_known_from_elsewhere_settles_a_match() {
        let settled = |known: fn(usize) -> Option<bool>| {
            let m = Match { rule: Some(9), maybe: smallvec![2, 4, 6] }.settle(known);
            (m.rule, m.maybe.to_vec())
        };
        assert_eq!(settled(|_| None), (Some(9), vec![2, 4, 6]));
        assert_eq!(settled(|_| Some(false)), (Some(9), vec![]));
        // A log names rule 4: what comes before it did not match.
        assert_eq!(settled(|i| (i <= 4).then_some(i == 4)), (Some(4), vec![]));
        // Nothing is said about rule 2, which would come first.
        assert_eq!(settled(|i| (i == 4).then_some(true)), (Some(4), vec![2]));
    }
}
