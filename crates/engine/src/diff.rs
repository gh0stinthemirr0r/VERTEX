//! What a change does to traffic, rather than to text.
//!
//! Renaming, reordering and regrouping produce an empty result. A session that
//! is treated differently always shows up, with the rules responsible.

use crate::compile::{EffectChange, Policy};
use crate::regions::{Limits, Sieve, coalesce, common};
use crate::space::{Cube, Space};
use rayon::prelude::*;
use rustc_hash::{FxHashMap, FxHashSet, FxHasher};
use std::hash::{Hash, Hasher};

/// Sessions whose treatment changes, all by the same pair of rules.
#[derive(Debug, Clone)]
pub struct TrafficChange {
    pub kind: EffectChange,
    pub before: Option<usize>,
    pub after: Option<usize>,
    pub regions: Vec<Cube>,
}

#[derive(Debug, Clone)]
pub struct Comparison {
    /// Most serious first.
    pub changes: Vec<TrafficChange>,
    /// False when the work limit was reached: the list is correct but partial.
    pub complete: bool,
    /// Rules that differ between the two policies, as `(before, after)` counts.
    pub touched: (usize, usize),
}

impl Comparison {
    pub fn is_equivalent(&self) -> bool {
        self.complete && self.changes.is_empty()
    }
}

/// For one rule that changed, so many pieces are listed at most: for each rule
/// that decides some of it on the other side, and for all of them together.
const LIMITS: Limits = Limits { rule: 200_000, all: 1_000_000 };

/// Compares two policies compiled into the same space.
///
/// Rules that are in both stand in the same order, so a session that such rules
/// decide before and after is decided by the same one. Only what a rule that
/// changed decides, before or after, can be treated differently.
pub fn compare(before: &Policy, after: &Policy, space: &Space) -> Comparison {
    compared(before, after, space, LIMITS)
}

/// The same, but giving up on a rule once it makes a difference to more than
/// `limit` parts of the traffic.
pub fn compare_within(before: &Policy, after: &Policy, space: &Space, limit: usize) -> Comparison {
    compared(before, after, space, Limits { rule: limit, all: limit })
}

fn compared(before: &Policy, after: &Policy, space: &Space, limits: Limits) -> Comparison {
    let Touched { gone, new, resized, twins } = touched(before, after);
    let (old, now) = (Sieve::new(before, space), Sieve::new(after, space));
    let went: FxHashSet<usize> = gone.iter().copied().collect();
    let came: FxHashSet<usize> = new.iter().copied().collect();
    let was: FxHashMap<usize, usize> = resized.iter().map(|(i, j)| (*j, *i)).collect();

    // What a rule decides is matched by none that stands before it, and so by
    // none of the same rules on the other side.
    let others = |twins: &[Option<usize>], n: usize| -> Vec<usize> {
        (0..twins.len()).filter(|other| twins[*other].is_none_or(|twin| twin > n)).collect()
    };

    // What a rule that went leaves to a new one is told by the first of them.
    // If that is too much for it, the new one tells.
    type Pair = (EffectChange, Option<usize>, Option<usize>);
    let gone_one = |i: &usize| -> (Vec<(Pair, Cube)>, bool) {
        let pair = |j: Option<usize>| Some((effect_change(before, Some(*i), after, j)?, Some(*i), j));
        let kept = resized.get(i).map_or(&[][..], |j| &after.rules[*j].cubes);
        let (pieces, whole) = old.decided_by(*i, kept, limits.rule);
        let told = now.decide_among(&others(&twins[1], *i), &pieces, |j| pair(j).is_some(), limits);
        let found = told.list.into_iter().filter_map(|d| Some((pair(d.rule)?, d.region)));
        let mut found: Vec<(Pair, Cube)> = found.collect();
        let whole = whole && told.complete;
        if !whole {
            let mine = |(pair, region): (Pair, Cube)| {
                let rest = match pair.2.filter(|j| came.contains(j)).map(|j| was.get(&j)) {
                    None => vec![region],
                    // That one tells only of what its other self did not match.
                    Some(Some(i)) => common(&[region], &before.rules[*i].cubes, space),
                    Some(None) => Vec::new(),
                };
                rest.into_iter().map(move |c| (pair, c))
            };
            found = found.into_iter().flat_map(mine).collect();
        }
        (found, whole)
    };
    let mut parts: Vec<(Vec<(Pair, Cube)>, bool)> = gone.par_iter().map(gone_one).collect();
    let cut = gone.iter().zip(&parts).filter(|(_, (_, whole))| !whole);
    let cut: FxHashSet<usize> = cut.map(|(i, _)| *i).collect();
    let new_one = |j: &usize| -> (Vec<(Pair, Cube)>, bool) {
        let pair = |i: Option<usize>| {
            let told = i.is_some_and(|i| went.contains(&i) && !resized.contains_key(&i) && !cut.contains(&i));
            if told { None } else { Some((effect_change(before, i, after, Some(*j))?, i, Some(*j))) }
        };
        let kept = was.get(j).map_or(&[][..], |i| &before.rules[*i].cubes);
        let (pieces, whole) = now.decided_by(*j, kept, limits.rule);
        let told = old.decide_among(&others(&twins[0], *j), &pieces, |i| pair(i).is_some(), limits);
        let mut found = Vec::new();
        for d in told.list {
            let Some(pair) = pair(d.rule) else { continue };
            match d.rule.filter(|i| !cut.contains(i)).and_then(|i| resized.get(&i)) {
                // It told only of what its other self does not match.
                Some(j) => {
                    let rest = common(&[d.region], &after.rules[*j].cubes, space);
                    found.extend(rest.into_iter().map(|c| (pair, c)));
                }
                None => found.push((pair, d.region)),
            }
        }
        (found, whole && told.complete)
    };
    parts.par_extend(new.par_iter().map(new_one));

    let mut complete = true;
    let mut grouped: FxHashMap<Pair, Vec<Cube>> = FxHashMap::default();
    for (found, whole) in parts {
        complete &= whole;
        for (pair, cube) in found {
            grouped.entry(pair).or_default().push(cube);
        }
    }
    let mut changes: Vec<TrafficChange> = grouped
        .into_par_iter()
        .map(|((kind, before, after), regions)| TrafficChange {
            kind,
            before,
            after,
            regions: coalesce(regions),
        })
        .collect();
    changes.sort_by_key(|c| (c.kind, c.before, c.after));
    Comparison { changes, complete, touched: (gone.len(), new.len()) }
}

fn effect_change(a: &Policy, i: Option<usize>, b: &Policy, j: Option<usize>) -> Option<EffectChange> {
    match (i, j) {
        (Some(i), Some(j)) => a.rules[i].effect.compare(&b.rules[j].effect),
        // No rule at all means the session is dropped.
        (None, Some(j)) => b.rules[j].effect.action.is_allow().then_some(EffectChange::Opened),
        (Some(i), None) => a.rules[i].effect.action.is_allow().then_some(EffectChange::Closed),
        (None, None) => None,
    }
}

/// Rules outside a common, equally ordered core of the two policies.
struct Touched {
    gone: Vec<usize>,
    new: Vec<usize>,
    /// Those that do the same as before in the same place, only for more or
    /// less traffic. Both are in the lists above.
    resized: FxHashMap<usize, usize>,
    /// The common core: for each rule before and after, which one it is on the
    /// other side.
    twins: [Vec<Option<usize>>; 2],
}

fn touched(before: &Policy, after: &Policy) -> Touched {
    let print = |p: &Policy| -> Vec<u64> {
        let hash = |r: &crate::compile::CompiledRule| {
            let mut h = FxHasher::default();
            (&r.cubes, &r.effect).hash(&mut h);
            h.finish()
        };
        p.rules.par_iter().map(hash).collect()
    };
    let (a, b) = (print(before), print(after));
    let same = |i: usize, j: usize| {
        a[i] == b[j]
            && before.rules[i].effect == after.rules[j].effect
            && before.rules[i].cubes == after.rules[j].cubes
    };
    let mut head = 0;
    while head < a.len().min(b.len()) && same(head, head) {
        head += 1;
    }
    let mut tail = 0;
    while tail < (a.len() - head).min(b.len() - head) && same(a.len() - 1 - tail, b.len() - 1 - tail) {
        tail += 1;
    }
    let (end_a, end_b) = (a.len() - tail, b.len() - tail);
    // Pair each remaining rule with an unused equal one, then keep the longest
    // run of pairs that is in order on both sides.
    let mut places: FxHashMap<u64, Vec<usize>> = FxHashMap::default();
    for (j, h) in b.iter().enumerate().take(end_b).skip(head).rev() {
        places.entry(*h).or_default().push(j);
    }
    let pairs: Vec<(usize, usize)> = (head..end_a)
        .filter_map(|i| {
            let j = places.get_mut(&a[i])?.pop()?;
            same(i, j).then_some((i, j))
        })
        .collect();
    let kept = longest_increasing(&pairs);
    let mut twins = [vec![None; a.len()], vec![None; b.len()]];
    let ends = (0..tail).map(|n| (end_a + n, end_b + n));
    for (i, j) in (0..head).map(|n| (n, n)).chain(kept).chain(ends) {
        (twins[0][i], twins[1][j]) = (Some(j), Some(i));
    }
    // Rules that changed, by how many of the common ones stand before them. One
    // that matches nothing cannot change anything.
    let list = |p: &Policy, end: usize, twins: &[Option<usize>]| -> Vec<Vec<usize>> {
        let mut out = vec![Vec::new()];
        for (i, twin) in twins.iter().enumerate().take(end).skip(head) {
            if twin.is_some() {
                out.push(Vec::new());
            } else if let Some(last) = out.last_mut().filter(|_| !p.rules[i].cubes.is_empty()) {
                last.push(i);
            }
        }
        out
    };
    let (gone, new) = (list(before, end_a, &twins[0]), list(after, end_b, &twins[1]));
    let alone = |(a, b): (&Vec<usize>, &Vec<usize>)| match (a.as_slice(), b.as_slice()) {
        ([i], [j]) if before.rules[*i].effect == after.rules[*j].effect => Some((*i, *j)),
        _ => None,
    };
    let resized = gone.iter().zip(&new).filter_map(alone).collect();
    Touched { gone: gone.concat(), new: new.concat(), resized, twins }
}

fn longest_increasing(pairs: &[(usize, usize)]) -> Vec<(usize, usize)> {
    // tails[k] ends the best run of length k + 1 found so far.
    let mut tails: Vec<usize> = Vec::new();
    let mut previous: Vec<Option<usize>> = Vec::with_capacity(pairs.len());
    for (n, (_, j)) in pairs.iter().enumerate() {
        let at = tails.partition_point(|t| pairs[*t].1 < *j);
        previous.push(at.checked_sub(1).map(|p| tails[p]));
        if at == tails.len() {
            tails.push(n);
        } else {
            tails[at] = n;
        }
    }
    let mut out = Vec::new();
    let mut at = tails.last().copied();
    while let Some(n) = at {
        out.push(pairs[n]);
        at = previous[n];
    }
    out.reverse();
    out
}
