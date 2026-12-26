//! Splits traffic by the rule that decides it.

use crate::analysis::{Outline, remove};
use crate::compile::Policy;
use crate::space::{Cube, Space, subtract_all};
use rayon::prelude::*;
use rustc_hash::{FxHashMap, FxHasher};
use std::collections::hash_map::Entry;
use std::hash::{Hash, Hasher};
use std::num::NonZeroUsize;
use std::slice::from_ref;
use std::sync::Arc;
use std::sync::atomic::{AtomicIsize, Ordering};

/// Sessions that all end in the same rule.
#[derive(Debug, Clone)]
pub struct Decision {
    pub region: Cube,
    /// `None` when no rule matches, which only happens without default rules.
    pub rule: Option<usize>,
}

/// The parts of a question that were answered.
#[derive(Debug, Clone)]
pub struct Decisions {
    pub list: Vec<Decision>,
    /// False when the work limit cut the answer short.
    pub complete: bool,
}

/// Finds what each of the `wanted` rules decides in `regions`, and what none
/// does.
///
/// Every rule is worked out on its own, up to `limit` pieces. One that breaks
/// into more has only some of them in the list, and no other rule suffers.
pub fn decide(
    policy: &Policy,
    space: &Space,
    regions: &[Cube],
    wanted: impl Fn(Option<usize>) -> bool + Sync,
    limit: usize,
) -> Decisions {
    Sieve::new(policy, space).decide(regions, wanted, limit)
}

/// A policy with the bounds of its rules, which quickly tell what does not
/// matter for a part of the traffic.
pub(crate) struct Sieve<'a> {
    pub policy: &'a Policy,
    pub space: &'a Space,
    pub outlines: Vec<Outline>,
}

/// Pieces, and whether they are all there are.
type Pieces = (Vec<Cube>, bool);

/// Rules passed by without a match, from which on it pays to look for those
/// that can match at all.
const LONG: usize = 24;

/// As long as no more pieces than these are left, the rules are followed one
/// after another.
const FEW: usize = 48;

/// After so many steps other threads help with what is still open, and again
/// with what each of them has open after as many. Only so often, because each
/// time needs room on the stack.
const TURN: usize = 128;
const DEEP: usize = 24;

/// Of more pieces than there may be, only so many are told: they are examples,
/// and nobody reads on. Finding them may take so many steps for each.
const SOME: usize = 1000;
const PATIENCE: usize = 256;

/// How many pieces may be listed for one rule, and for all of them together.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Limits {
    pub rule: usize,
    pub all: usize,
}

/// A piece of the traffic on its way past the rules.
#[derive(Clone)]
struct Open<'r> {
    piece: Cube,
    rules: &'r [usize],
    /// Those of them that still matter for it, once they were looked up.
    chosen: Option<Arc<[usize]>>,
    /// How far it got.
    at: usize,
}

impl<'r> Open<'r> {
    fn new(piece: Cube, rules: &'r [usize]) -> Self {
        Self { piece, rules, chosen: None, at: 0 }
    }
}

/// What several threads together may still do.
struct Left {
    pieces: AtomicIsize,
    steps: AtomicIsize,
}

impl Left {
    fn new(pieces: usize, steps: usize) -> Self {
        let most = |n: usize| AtomicIsize::new(isize::try_from(n).unwrap_or(isize::MAX));
        Self { pieces: most(pieces), steps: most(steps) }
    }

    /// Nothing when it was used up.
    fn take(from: &AtomicIsize) -> Option<()> {
        (from.fetch_sub(1, Ordering::Relaxed) > 0).then_some(())
    }
}

impl<'a> Sieve<'a> {
    pub fn new(policy: &'a Policy, space: &'a Space) -> Self {
        Self { policy, space, outlines: Outline::all(policy) }
    }

    fn matches(&self, rule: usize, piece: &Cube) -> bool {
        self.policy.rules[rule].cubes.iter().any(|c| c.overlaps(piece, self.space))
    }

    /// All rules, in their order.
    pub fn all(&self) -> Vec<usize> {
        (0..self.policy.rules.len()).collect()
    }

    /// Those of `rules` that match something in `regions`.
    pub fn near(&self, rules: &[usize], regions: &[Cube]) -> Vec<usize> {
        let area = Outline::of(regions);
        let near = |i: &usize| self.outlines[*i].may_touch(&area);
        let near = rules.iter().copied().filter(near);
        near.filter(|i| regions.iter().any(|r| self.matches(*i, r))).collect()
    }

    /// Every rule may have `limit` pieces.
    pub fn decide(
        &self,
        regions: &[Cube],
        wanted: impl Fn(Option<usize>) -> bool + Sync,
        limit: usize,
    ) -> Decisions {
        let regions = disjoint(regions.iter().cloned(), self.space);
        self.decide_among(&self.all(), &regions, wanted, Limits { rule: limit, all: usize::MAX })
    }

    /// The same for pieces that have nothing in common, if only some rules can
    /// match any of them. Once there are too many in all, the later rules are
    /// left out.
    pub fn decide_among(
        &self,
        rules: &[usize],
        pieces: &[Cube],
        wanted: impl Fn(Option<usize>) -> bool + Sync,
        limits: Limits,
    ) -> Decisions {
        // Most pieces meet few rules, and are followed past one after the other.
        let first = |piece: &Cube| {
            let near = self.near(rules, from_ref(piece));
            let (mut near, mut left, mut list) = (&near[..], vec![piece.clone()], Vec::new());
            while let [first, rest @ ..] = near
                && (1..=FEW).contains(&left.len())
            {
                let rule = &self.policy.rules[*first];
                let mut next = Vec::with_capacity(left.len());
                for piece in left {
                    if !self.matches(*first, &piece) {
                        next.push(piece);
                        continue;
                    }
                    if wanted(Some(*first)) {
                        let parts = common(from_ref(&piece), &rule.cubes, self.space).into_iter();
                        list.extend(parts.map(|region| Decision { region, rule: Some(*first) }));
                    }
                    next.extend(remove(&piece, rule, self.space));
                }
                (left, near) = (next, rest);
            }
            (list, (left, near.to_vec()))
        };
        // What is left of the others, with the rules that are ahead of it.
        let mut list = Vec::new();
        let mut open: Vec<(Vec<Cube>, Vec<usize>)> = in_rounds(pieces, limits.all, &mut list, first);
        open.retain(|(left, _)| !left.is_empty());

        // To follow all rules at once would lose sight of the later ones. So each
        // is asked what the rules before it leave of what it matches.
        let meet = |(piece, (_, rules)): (usize, &(Vec<Cube>, Vec<usize>))| {
            let asked = rules.iter().enumerate().filter(|(_, rule)| wanted(Some(**rule)));
            asked.map(|(at, rule)| Meeting { rule: *rule, piece, at }).collect::<Vec<_>>()
        };
        let mut asked = open.par_iter().enumerate().map(meet).collect::<Vec<_>>().concat();
        asked.par_sort_by_key(|m| m.rule);
        let one = |all: &&[Meeting]| {
            let rule = all[0].rule;
            let own = |m: &Meeting| {
                let (left, rules) = &open[m.piece];
                let before = &rules[..m.at];
                let cubes = &self.policy.rules[rule].cubes;
                let parts = left.iter().flat_map(|c| common(from_ref(c), cubes, self.space));
                parts.map(move |c| Open::new(c, before)).collect::<Vec<_>>()
            };
            let (pieces, whole) = self.past(all.iter().flat_map(own).collect(), limits.rule);
            (pieces.into_iter().map(|region| Decision { region, rule: Some(rule) }).collect(), whole)
        };
        let by_rule: Vec<&[Meeting]> = asked.chunk_by(|a, b| a.rule == b.rule).collect();
        let whole: Vec<bool> = in_rounds(&by_rule, limits.all, &mut list, one);
        let mut complete = whole.into_iter().all(|whole| whole);
        if wanted(None) && list.len() <= limits.all {
            // The last two rules of every policy take whatever is left, so they
            // are asked first.
            let turned = open.iter().map(|(_, rules)| {
                let (most, last) = rules.split_at(rules.len().saturating_sub(2));
                [last, most].concat()
            });
            let turned: Vec<Vec<usize>> = turned.collect();
            let start = open.iter().zip(&turned);
            let start = start.flat_map(|((left, _), r)| left.iter().map(|c| Open::new(c.clone(), r)));
            let (pieces, whole) = self.past(start.collect(), limits.rule);
            complete &= whole;
            list.extend(pieces.into_iter().map(|region| Decision { region, rule: None }));
        }
        complete &= list.len() <= limits.all;
        Decisions { list, complete }
    }

    /// What one rule decides of all traffic, without what is in `except`.
    pub fn decided_by(&self, rule: usize, except: &[Cube], limit: usize) -> Pieces {
        let mut own = disjoint(self.policy.rules[rule].cubes.iter().cloned(), self.space);
        for c in except {
            own = subtract_all(&own, c, self.space);
        }
        own.retain(|c| !c.is_empty(self.space));
        let area = Outline::of(&own);
        let earlier: Vec<usize> = (0..rule).filter(|i| self.outlines[*i].may_touch(&area)).collect();
        self.past(own.into_iter().map(|c| Open::new(c, &earlier)).collect(), limit)
    }

    /// What none of its rules matches of each piece, or some of it if that would
    /// be more than `limit` pieces.
    fn past(&self, start: Vec<Open<'_>>, limit: usize) -> Pieces {
        let (mut stack, mut found) = (start, Vec::new());
        stack.reverse();
        let mut work = limit.saturating_mul(16);
        let end = |mut found: Vec<Cube>| {
            let whole = found.len() <= limit;
            found.truncate(limit);
            (found, whole)
        };
        for _ in 0..TURN {
            let Some(next) = stack.pop() else { return end(found) };
            self.step(next, &mut stack, &mut found);
            work = work.saturating_sub(1);
        }
        if found.len() + stack.len() <= limit {
            let left = Left::new(limit - found.len(), work);
            if let Some(rest) = self.past_together(stack.clone(), &left, 0) {
                found.extend(rest);
                return (found, true);
            }
        }
        // There are too many. Which of them are told must not depend on the thread
        // that was faster, so it goes on by itself.
        for _ in 0..SOME * PATIENCE {
            let next = if found.len() < SOME.min(limit) { stack.pop() } else { break };
            let Some(next) = next else { return end(found) };
            self.step(next, &mut stack, &mut found);
        }
        found.truncate(limit);
        (found, false)
    }

    /// Follows a piece to the next rule that matches some of it, and keeps the
    /// rest open.
    fn step<'r>(&self, next: Open<'r>, stack: &mut Vec<Open<'r>>, found: &mut Vec<Cube>) {
        let Open { piece, rules, chosen, at } = next;
        let ahead = &chosen.as_deref().unwrap_or(rules)[at..];
        let bounds = Outline::of(from_ref(&piece));
        let near = |i: &usize| self.outlines[*i].may_touch(&bounds);
        let Some(hit) = ahead.iter().position(|i| near(i) && self.matches(*i, &piece)) else {
            found.push(piece);
            return;
        };
        let left = remove(&piece, &self.policy.rules[ahead[hit]], self.space);
        let (chosen, at) = if hit > LONG && !left.is_empty() {
            (Some(ahead[hit + 1..].iter().copied().filter(near).collect()), 0)
        } else {
            (chosen, at + hit + 1)
        };
        stack.extend(left.into_iter().map(|piece| Open { piece, rules, chosen: chosen.clone(), at }));
    }

    /// What one thread would find from here, in the same order. Nothing when
    /// that is more than there may be.
    fn past_together(&self, open: Vec<Open<'_>>, left: &Left, depth: usize) -> Option<Vec<Cube>> {
        let one = |start: Open<'_>| {
            let (mut found, mut stack, mut steps) = (Vec::new(), vec![start], 0);
            while let Some(next) = stack.pop() {
                Left::take(&left.steps)?;
                let before = found.len();
                self.step(next, &mut stack, &mut found);
                if found.len() > before {
                    Left::take(&left.pieces)?;
                }
                steps += 1;
                if steps >= TURN && stack.len() > 1 && depth < DEEP {
                    found.extend(self.past_together(std::mem::take(&mut stack), left, depth + 1)?);
                }
            }
            Some(found)
        };
        let all: Vec<Vec<Cube>> = open.into_par_iter().rev().map(one).collect::<Option<_>>()?;
        Some(all.into_iter().flatten().collect())
    }
}

/// A rule that matches some of a piece, and its place among those ahead of it.
#[derive(Clone, Copy)]
struct Meeting {
    rule: usize,
    piece: usize,
    at: usize,
}

/// Does something with each of them, until the list has more than `most`
/// entries. If it may end early it goes round by round, so that it does not
/// depend on the threads where that is.
fn in_rounds<T: Sync, R: Send>(
    all: &[T],
    most: usize,
    list: &mut Vec<Decision>,
    one: impl Fn(&T) -> (Vec<Decision>, R) + Sync,
) -> Vec<R> {
    let mut out = Vec::with_capacity(all.len());
    let (mut open, mut round) = (all, if most == usize::MAX { usize::MAX } else { TURN });
    while !open.is_empty() && list.len() <= most {
        let (now, later) = open.split_at(round.min(open.len()));
        for (found, other) in now.par_iter().map(&one).collect::<Vec<_>>() {
            list.extend(found);
            out.push(other);
        }
        (open, round) = (later, round.saturating_mul(2));
    }
    out
}

/// The same traffic without naming any of it twice.
fn disjoint(parts: impl Iterator<Item = Cube>, space: &Space) -> Vec<Cube> {
    let mut out: Vec<Cube> = Vec::new();
    for part in parts {
        let mut fresh = vec![part];
        for seen in &out {
            fresh = subtract_all(&fresh, seen, space);
        }
        out.extend(fresh.into_iter().filter(|c| !c.is_empty(space)));
    }
    out
}

/// What two lists of cubes have in common, without naming any of it twice.
pub(crate) fn common(a: &[Cube], b: &[Cube], space: &Space) -> Vec<Cube> {
    disjoint(a.iter().flat_map(|x| b.iter().filter_map(|y| x.intersect(y, space))), space)
}

/// With more cubes than these, trying every pair would take too long.
const PAIRS: usize = 400;

/// Joins cubes that differ in a single dimension, for readable answers.
pub fn coalesce(mut cubes: Vec<Cube>) -> Vec<Cube> {
    if cubes.len() > PAIRS {
        return coalesce_many(cubes);
    }
    let mut changed = true;
    while changed {
        changed = false;
        let mut i = 0;
        while i < cubes.len() {
            let mut j = i + 1;
            while j < cubes.len() {
                match join(&cubes[i], &cubes[j]) {
                    Some(joined) => {
                        cubes[i] = joined;
                        cubes.swap_remove(j);
                        changed = true;
                    }
                    None => j += 1,
                }
            }
            i += 1;
        }
    }
    cubes
}

/// The same for long lists. Cubes that are alike in all dimensions but one are
/// looked up, one dimension after another, until none has anything to join.
fn coalesce_many(mut cubes: Vec<Cube>) -> Vec<Cube> {
    /// Few unions fail, so there is rarely more than one to try.
    const TRIES: usize = 16;
    let mut marks = Marks::all(&cubes);
    // The places of those that are left. They are too large to move them about.
    let mut left: Vec<usize> = (0..cubes.len()).collect();
    // The first of those that are alike, and for each the one after it.
    let mut first: FxHashMap<u64, usize> = FxHashMap::default();
    first.reserve(cubes.len());
    let mut after: Vec<Option<NonZeroUsize>> = vec![None; cubes.len()];
    let mut idle = 0;
    for dim in (0..Marks::DIMENSIONS).cycle() {
        let before = left.len();
        first.clear();
        left.retain(|&n| {
            after[n] = None;
            let mut i = match first.entry(marks[n].without(dim)) {
                Entry::Vacant(e) => {
                    e.insert(n);
                    return true;
                }
                Entry::Occupied(e) => *e.get(),
            };
            for _ in 0..TRIES {
                if let Some(joined) = join(&cubes[i], &cubes[n]) {
                    marks[i].set(dim, &joined);
                    cubes[i] = joined;
                    return false;
                }
                // The first of all comes after no other, so none of them is zero.
                let Some(next) = after[i] else {
                    after[i] = NonZeroUsize::new(n);
                    break;
                };
                i = next.get();
            }
            true
        });
        idle = if left.len() == before { idle + 1 } else { 0 };
        if idle == Marks::DIMENSIONS {
            break;
        }
    }
    let mut cubes: Vec<Option<Cube>> = cubes.into_iter().map(Some).collect();
    left.into_iter().filter_map(|i| cubes[i].take()).collect()
}

/// A number for each dimension of a cube, the same for equal parts. They only
/// tell where to look: whether two cubes can be joined is decided by [`join`].
struct Marks {
    each: [u64; Marks::DIMENSIONS],
    /// All of them added up, so that it is quick to leave one out.
    sum: u64,
}

impl Marks {
    const DIMENSIONS: usize = 9;

    fn all(cubes: &[Cube]) -> Vec<Self> {
        cubes.par_chunks(4096).flat_map_iter(Self::some).collect()
    }

    /// Cubes share many of their parts, and long ones take a while.
    fn some(cubes: &[Cube]) -> Vec<Self> {
        let mut known: FxHashMap<usize, u64> = FxHashMap::default();
        let mut shared = |at: usize, of: &dyn Fn() -> u64| *known.entry(at).or_insert_with(of);
        let one = |c: &Cube| {
            let each = std::array::from_fn(|dim| match dim {
                2 => shared(Arc::as_ptr(&c.src).addr(), &|| Self::of(c, dim)),
                3 => shared(Arc::as_ptr(&c.dst).addr(), &|| Self::of(c, dim)),
                5 => shared(Arc::as_ptr(&c.ports).addr(), &|| Self::of(c, dim)),
                _ => Self::of(c, dim),
            });
            Self { each, sum: each.iter().fold(0, |sum, m| sum.wrapping_add(*m)) }
        };
        cubes.iter().map(one).collect()
    }

    /// The dimensions in the order of [`join`].
    fn of(c: &Cube, dim: usize) -> u64 {
        // Parts that change places must make a difference, so each dimension
        // has numbers of its own.
        let mark = |part: &dyn Fn(&mut FxHasher)| {
            let mut h = FxHasher::default();
            h.write_usize(dim);
            part(&mut h);
            h.finish()
        };
        match dim {
            0 => mark(&|h| c.from.hash(h)),
            1 => mark(&|h| c.to.hash(h)),
            2 => mark(&|h| c.src.hash(h)),
            3 => mark(&|h| c.dst.hash(h)),
            4 => mark(&|h| c.apps.hash(h)),
            5 => mark(&|h| c.ports.hash(h)),
            6 => mark(&|h| c.users.hash(h)),
            7 => mark(&|h| c.urls.hash(h)),
            _ => mark(&|h| c.when.hash(h)),
        }
    }

    fn set(&mut self, dim: usize, c: &Cube) {
        self.sum = self.without(dim);
        self.each[dim] = Self::of(c, dim);
        self.sum = self.sum.wrapping_add(self.each[dim]);
    }

    /// One number for all dimensions but this one.
    fn without(&self, dim: usize) -> u64 {
        self.sum.wrapping_sub(self.each[dim])
    }
}

/// The union of two cubes, when it is itself a cube.
fn join(a: &Cube, b: &Cube) -> Option<Cube> {
    let same = [
        a.from == b.from,
        a.to == b.to,
        a.src == b.src,
        a.dst == b.dst,
        a.apps == b.apps,
        a.ports == b.ports,
        a.users == b.users,
        a.urls == b.urls,
        a.when == b.when,
    ];
    let mut different = same.iter().enumerate().filter(|(_, s)| !**s).map(|(i, _)| i);
    let (dim, more) = (different.next(), different.next());
    if more.is_some() {
        return None;
    }
    let mut out = a.clone();
    match dim {
        None => {}
        Some(0) => out.from = a.from.union(&b.from),
        Some(1) => out.to = a.to.union(&b.to),
        Some(2) => out.src = a.src.union(&b.src)?.into(),
        Some(3) => out.dst = a.dst.union(&b.dst)?.into(),
        Some(4) => out.apps = a.apps.union(&b.apps),
        Some(5) => out.ports = a.ports.union(&b.ports).into(),
        Some(6) => out.users = a.users.union(&b.users)?,
        Some(7) => out.urls = a.urls.union(&b.urls)?,
        Some(_) => out.when = a.when.union(&b.when)?,
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compile::{CompiledRule, Effect};
    use crate::sets::{AtomSet, ZoneSet};
    use crate::space::{AddrSet, Ports};
    use std::net::IpAddr;
    use vertex_estate::Action;
    use vertex_net::{IpSet, ServiceSet};

    const ZONES: usize = 12;
    const APPS: u32 = 10;
    const HOSTS: u8 = 11;

    fn host(n: u8) -> IpAddr {
        IpAddr::from([10, 0, 0, n])
    }

    fn cell(space: &Space, zone: usize, app: u32, to: u8) -> Cube {
        let mut from = ZoneSet::none();
        from.insert(zone);
        let dst: Arc<AddrSet> = Arc::new(IpSet::host(host(to)).into());
        Cube { from, apps: AtomSet::of([app]), dst, ..space.everything() }
    }

    /// All that comes from one zone with one application.
    fn slab(space: &Space, zone: usize, app: u32) -> Cube {
        let mut from = ZoneSet::none();
        from.insert(zone);
        Cube { from, apps: AtomSet::of([app]), ..space.everything() }
    }

    /// Which cells, and which hosts that are in none, are in some of it.
    fn held(space: &Space, some: &[Cube]) -> Vec<bool> {
        let mut out = Vec::new();
        for (zone, app) in (0..ZONES).flat_map(|z| (0..APPS).map(move |a| (z, a))) {
            for to in 0..=HOSTS {
                let cell = cell(space, zone, app, to);
                out.push(some.iter().any(|c| c.overlaps(&cell, space)));
            }
        }
        out
    }

    /// Cells in no particular order, of which some are missing.
    fn cells(space: &Space, missing: impl Fn(usize, u32, u8) -> bool) -> Vec<Cube> {
        let mut out = Vec::new();
        let all = ZONES * APPS as usize * usize::from(HOSTS);
        for n in 0..all {
            // 7 and the number of cells have no factor in common, so each comes once.
            let n = n * 7 % all;
            let (zone, app) = (n % ZONES, (n / ZONES) as u32 % APPS);
            let to = (n / ZONES / APPS as usize) as u8;
            if !missing(zone, app, to) {
                out.push(cell(space, zone, app, to));
            }
        }
        assert!(out.len() > PAIRS);
        out
    }

    fn space() -> Space {
        Space::new((0..ZONES).map(|z| format!("z{z}").as_str().into()), false)
    }

    /// A rule for each of some cells, so that the rest is in many pieces.
    fn scattered(space: &Space) -> Policy {
        let effect = Effect {
            action: Action::Deny,
            inspection: Vec::new().into(),
            log_start: false,
            log_end: false,
            log_forwarding: None,
            options: Vec::new().into(),
        };
        let some =
            cells(space, |zone, app, to| !(zone * 5 + app as usize * 3 + usize::from(to)).is_multiple_of(3));
        let rule = |c| CompiledRule {
            cubes: vec![c],
            effect: effect.clone(),
            inactive: None,
            missing_zones: Vec::new(),
        };
        Policy { rules: some.into_iter().take(250).map(rule).collect() }
    }

    #[test]
    fn several_threads_find_what_one_finds_in_the_same_order() {
        let s = space();
        let policy = scattered(&s);
        let sieve = Sieve::new(&policy, &s);
        let rules: Vec<usize> = (0..policy.rules.len()).collect();
        let start = || vec![Open::new(s.everything(), &rules)];
        let (mut one, mut open) = (Vec::new(), start());
        let mut steps = 0;
        while let Some(next) = open.pop() {
            sieve.step(next, &mut open, &mut one);
            steps += 1;
        }
        assert!(steps > 2 * TURN && one.len() > 100, "{steps} {}", one.len());
        let past = |limit: usize| sieve.past(start(), limit);
        assert_eq!(past(usize::MAX), (one.clone(), true));
        assert_eq!(past(one.len()), (one.clone(), true));

        // With fewer than there are, it is always the same ones.
        for limit in [one.len() - 10, one.len() / 2, 3] {
            let (some, whole) = past(limit);
            assert!(
                !whole && some.len() <= limit && some[..] == one[..some.len()],
                "{limit}: {}",
                some.len()
            );
            assert!((0..5).all(|_| past(limit).0.len() == some.len()));
        }
    }

    #[test]
    fn many_pieces_are_decided_like_each_alone() {
        let s = space();
        let policy = scattered(&s);
        let sieve = Sieve::new(&policy, &s);
        let all = sieve.all();
        // Few and many of them, and whether each rule is asked for or only some.
        for (count, every) in [(3, 1), (FEW, 2), (FEW + 1, 1), (ZONES * APPS as usize, 3)] {
            let place = |n: usize| (n % ZONES, (n / ZONES) as u32);
            let pieces: Vec<Cube> = (0..count).map(place).map(|(z, a)| slab(&s, z, a)).collect();
            let wanted = |rule: Option<usize>| rule.is_none_or(|r| r % every == 0);
            let limits = Limits { rule: usize::MAX, all: usize::MAX };
            let found = sieve.decide_among(&all, &pieces, wanted, limits);
            let alone = |p: &Cube| sieve.decide(from_ref(p), |_| true, usize::MAX).list;
            let mut each: Vec<Decision> = pieces.iter().flat_map(alone).collect();
            each.retain(|d| wanted(d.rule));
            assert!(found.complete && each.len() > count);
            let told = |list: &[Decision]| {
                let mut told: Vec<(Option<usize>, Vec<bool>)> = Vec::new();
                for rule in all.iter().copied().map(Some).chain([None]) {
                    let own = list.iter().filter(|d| d.rule == rule);
                    let own = own.map(|d| d.region.clone()).collect::<Vec<_>>();
                    told.push((rule, held(&s, &own)));
                }
                told
            };
            assert!(told(&found.list) == told(&each), "{count} pieces");

            // With less room the later rules are left out, always the same ones.
            let limits = Limits { rule: usize::MAX, all: 3 };
            let less = || sieve.decide_among(&all, &pieces, wanted, limits);
            let (some, again) = (less(), less());
            assert!(!some.complete && some.list.len() <= found.list.len());
            assert!(count <= FEW || some.list.len() < found.list.len());
            let same = |a: &Decision, b: &Decision| (a.rule, &a.region) == (b.rule, &b.region);
            assert!(some.list.iter().zip(&again.list).all(|(a, b)| same(a, b)));
            assert_eq!(some.list.len(), again.list.len());
        }
    }

    /// Who lets in what a rule in thousands of pieces had kept out is what
    /// matters most, so it does not depend on finding it among them.
    #[test]
    fn what_is_let_in_is_told_even_if_too_much_changes() {
        use crate::compile::EffectChange::Opened;
        use crate::diff::compare_within;
        let s = space();
        let some = scattered(&s);
        let effect =
            |action: Action, log_end: bool| Effect { action, log_end, ..some.rules[0].effect.clone() };
        let rule = |c: Cube, effect| CompiledRule { cubes: vec![c], effect, ..some.rules[0].clone() };
        let (mut before, mut after) = (some.clone(), some.clone());
        let free = |c: &Cube| !some.rules.iter().any(|r| r.cubes[0].overlaps(c, &s));
        let free: Vec<Cube> = cells(&s, |_, _, _| false).into_iter().filter(free).step_by(90).collect();
        after.rules.extend(free.iter().map(|c| rule(c.clone(), effect(Action::Allow, true))));
        // The last rule goes, and one that also logs takes its place.
        before.rules.push(rule(s.everything(), effect(Action::Deny, false)));
        after.rules.push(rule(s.everything(), effect(Action::Deny, true)));

        let found = compare_within(&before, &after, &s, 40);
        let last = some.rules.len();
        let opened = found.changes.iter().filter(|c| c.kind == Opened);
        let opened: Vec<_> = opened.map(|c| (c.before, c.after, c.regions.clone())).collect();
        let expected = free.into_iter().enumerate();
        let expected: Vec<_> = expected.map(|(n, c)| (Some(last), Some(last + n), vec![c])).collect();
        assert!(!found.complete && opened.len() > 5);
        assert_eq!(opened, expected);
    }

    #[test]
    fn long_lists_are_joined_like_short_ones() {
        let s = space();
        let one = coalesce(cells(&s, |_, _, _| false));
        assert_eq!(one.len(), 1);
        assert_eq!(one[0].from, s.all_zones());

        // One zone gets less than the others.
        let two = coalesce(cells(&s, |zone, app, _| zone == 3 && app > 4));
        assert_eq!(two.len(), 2);
    }

    #[test]
    fn joining_neither_adds_nor_loses_nor_repeats_anything() {
        let s = space();
        let missing = |zone: usize, app: u32, to: u8| {
            (zone * 31 + app as usize * 17 + usize::from(to) * 13).is_multiple_of(5)
                || (zone == 2 && app == 1)
        };
        let before = cells(&s, missing);
        let after = coalesce(before.clone());
        assert!(after.len() < before.len() / 2, "{} of {}", after.len(), before.len());
        for zone in 0..ZONES {
            for app in 0..APPS {
                for to in 0..HOSTS {
                    let holds = |c: &&Cube| {
                        c.from.contains(zone) && c.apps.contains(app) && c.dst.values.contains(host(to))
                    };
                    let expect = usize::from(!missing(zone, app, to));
                    assert_eq!(after.iter().filter(holds).count(), expect, "{zone} {app} {to}");
                }
            }
        }
        for (i, a) in after.iter().enumerate() {
            assert!(after[i + 1..].iter().all(|b| join(a, b).is_none()), "more could be joined");
        }
    }

    #[test]
    fn marks_know_every_dimension() {
        let s = space();
        let all = s.everything();
        let some = Cube {
            to: ZoneSet::none(),
            ports: Arc::new(Ports::of(ServiceSet::ports(6, 443, 443))),
            ..cell(&s, 1, 2, 3)
        };
        let [a, b, c] = &Marks::all(&[all.clone(), some, all])[..] else { panic!("three cubes") };
        assert_eq!((a.each, a.sum), (c.each, c.sum));
        let different: Vec<usize> = (0..Marks::DIMENSIONS).filter(|d| a.each[*d] != b.each[*d]).collect();
        assert_eq!(different, [0, 1, 3, 4, 5]);
        assert!((0..Marks::DIMENSIONS).all(|d| a.without(d) != b.without(d)));

        // One that was changed is like one that was made that way.
        let [mut changed, made] = <[Marks; 2]>::try_from(Marks::all(&[
            cell(&s, 1, 2, 3),
            Cube { from: ZoneSet::one(5), ..cell(&s, 1, 2, 3) },
        ]))
        .unwrap_or_else(|_| panic!("two cubes"));
        assert_eq!(changed.without(0), made.without(0));
        changed.set(0, &cell(&s, 5, 2, 3));
        assert_eq!((changed.each, changed.sum), (made.each, made.sum));
    }
}
