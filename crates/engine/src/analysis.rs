//! Which rules matter.
//!
//! For each rule the engine looks for a session that reaches it and would be
//! treated differently without it. Finding one proves the rule is needed;
//! exhausting the space proves it is not.

use crate::compile::{CompiledRule, EffectChange, Policy};
use crate::sets::ZoneSet;
use crate::space::{AddrSet, Cube, Space, subtract_all};
use rayon::prelude::*;

/// How a rule stands within its policy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Standing {
    /// Some session reaches this rule, and removing the rule would change it.
    Needed {
        /// Sessions that prove it.
        witness: Box<Cube>,
        /// The rule that would take them instead, if any.
        falls_to: Option<usize>,
    },
    /// Earlier rules take every session this rule could match.
    Shadowed {
        /// A minimal set of earlier rules that suffices.
        by: Vec<usize>,
        /// The most serious way they treat its sessions differently.
        differs: Option<EffectChange>,
    },
    /// Later rules would treat every session the same way.
    Redundant { by: Vec<usize> },
    /// Disabled, expired or unable to match anything.
    Inactive,
    /// Too fragmented to settle within the work limit. Never reported as dead.
    Undecided,
}

/// Work limit per rule, in cube operations. Generous for real policies.
const BUDGET: u32 = 60_000;

struct Budget(u32);

/// The work limit was reached.
struct Exhausted;

impl Budget {
    fn spend(&mut self) -> Result<(), Exhausted> {
        self.0 = self.0.checked_sub(1).ok_or(Exhausted)?;
        Ok(())
    }
}

/// Assesses every rule, in parallel.
pub fn assess(policy: &Policy, space: &Space) -> Vec<Standing> {
    let outlines = Outline::all(policy);
    let one = |i| assess_within(policy, space, &outlines, i);
    (0..policy.rules.len()).into_par_iter().with_min_len(8).map(one).collect()
}

/// Assesses one rule.
pub fn assess_one(policy: &Policy, space: &Space, i: usize) -> Standing {
    assess_within(policy, space, &Outline::all(policy), i)
}

/// The same with the bounds of all rules, for whoever asks about many.
pub(crate) fn assess_within(policy: &Policy, space: &Space, outlines: &[Outline], i: usize) -> Standing {
    let rule = &policy.rules[i];
    if rule.cubes.is_empty() {
        return Standing::Inactive;
    }
    settle(policy, space, outlines, i, rule).unwrap_or(Standing::Undecided)
}

/// Bounds of a rule, small enough to compare millions of pairs from cache.
#[derive(Clone, Copy)]
pub(crate) struct Outline {
    /// Zones folded into 64 bits: different zones may share a bit.
    from: u64,
    to: u64,
    /// IPv4 hulls. A rule that also matches IPv6 spans all.
    src: (u32, u32),
    dst: (u32, u32),
}

impl Outline {
    pub(crate) fn all(policy: &Policy) -> Vec<Self> {
        policy.rules.iter().map(|r| Self::of(&r.cubes)).collect()
    }

    pub(crate) fn of(cubes: &[Cube]) -> Self {
        let zones = |z: &ZoneSet| z.iter().fold(0u64, |bits, i| bits | 1 << (i % 64));
        let hull = |a: &AddrSet| {
            // Lists that can hold anything already span everything by value.
            if !a.values.v6.is_empty() {
                return (0, u32::MAX);
            }
            (a.values.v4.first().unwrap_or(0), a.values.v4.last().unwrap_or(u32::MAX))
        };
        let join = |a: (u32, u32), b: (u32, u32)| (a.0.min(b.0), a.1.max(b.1));
        let empty = Self { from: 0, to: 0, src: (u32::MAX, 0), dst: (u32::MAX, 0) };
        cubes.iter().fold(empty, |o, c| Self {
            from: o.from | zones(&c.from),
            to: o.to | zones(&c.to),
            src: join(o.src, hull(&c.src)),
            dst: join(o.dst, hull(&c.dst)),
        })
    }

    /// False only when the two certainly share nothing.
    #[inline]
    pub(crate) fn may_touch(&self, o: &Self) -> bool {
        (self.from & o.from != 0)
            & (self.to & o.to != 0)
            & (self.dst.0 <= o.dst.1)
            & (o.dst.0 <= self.dst.1)
            & (self.src.0 <= o.src.1)
            & (o.src.0 <= self.src.1)
    }
}

fn settle(
    policy: &Policy,
    space: &Space,
    outlines: &[Outline],
    i: usize,
    rule: &CompiledRule,
) -> Result<Standing, Exhausted> {
    let mine = outlines[i];
    let mut before = Vec::new();
    for (j, outline) in outlines[..i].iter().enumerate() {
        if !outline.may_touch(&mine) || !touches(&policy.rules[j], rule, space) {
            continue;
        }
        let other = &policy.rules[j];
        if within(rule, other, space) {
            let differs = other.effect.compare(&rule.effect);
            return Ok(Standing::Shadowed { by: vec![j], differs });
        }
        before.push(j);
    }
    let mut budget = Budget(BUDGET);
    let mut live = None;
    for cube in &rule.cubes {
        live = reaching(policy, space, outlines, cube, &before, &mut budget)?;
        if live.is_some() {
            break;
        }
    }
    let Some(witness) = live else {
        let by = minimal_cover(policy, space, outlines, rule, before, &mut budget)?;
        let differs = by.iter().filter_map(|j| policy.rules[*j].effect.compare(&rule.effect)).min();
        return Ok(Standing::Shadowed { by, differs });
    };

    let after: Vec<usize> = (i + 1..policy.rules.len())
        .filter(|j| outlines[*j].may_touch(&mine) && touches(&policy.rules[*j], rule, space))
        .collect();
    // The sessions just found often settle the question on their own.
    let next =
        after.iter().copied().find(|j| policy.rules[*j].cubes.iter().any(|c| c.overlaps(&witness, space)));
    if let Some(j) = next.filter(|j| policy.rules[*j].effect.compare(&rule.effect).is_some()) {
        let part = policy.rules[j].cubes.iter().find_map(|c| witness.intersect(c, space));
        return Ok(Standing::Needed { witness: Box::new(part.unwrap_or(witness)), falls_to: Some(j) });
    }
    if next.is_none() {
        return Ok(Standing::Needed { witness: Box::new(witness), falls_to: None });
    }
    replaced(policy, space, outlines, rule, &before, &after, &mut budget)
}

/// Whether some session in `start` gets past `rules`. `None` when that takes too
/// much work to settle.
pub(crate) fn is_reached(
    policy: &Policy,
    space: &Space,
    outlines: &[Outline],
    start: &Cube,
    rules: &[usize],
) -> Option<bool> {
    let found = reaching(policy, space, outlines, start, rules, &mut Budget(BUDGET));
    found.ok().map(|witness| witness.is_some())
}

fn touches(a: &CompiledRule, b: &CompiledRule, space: &Space) -> bool {
    a.cubes.iter().any(|x| b.cubes.iter().any(|y| x.overlaps(y, space)))
}

/// Whether each cube of `inner` fits in one cube of `outer`.
fn within(inner: &CompiledRule, outer: &CompiledRule, space: &Space) -> bool {
    inner.cubes.iter().all(|c| outer.cubes.iter().any(|o| c.is_subset(o, space)))
}

/// Finds sessions in `start` that none of `rules` match.
///
/// Every step removes one rule's sessions and continues with a single leftover
/// piece, so a rule that is reachable is usually proven so in one pass.
fn reaching(
    policy: &Policy,
    space: &Space,
    outlines: &[Outline],
    start: &Cube,
    rules: &[usize],
    budget: &mut Budget,
) -> Result<Option<Cube>, Exhausted> {
    let mut stack = vec![(start.clone(), 0)];
    while let Some((piece, mut at)) = stack.pop() {
        let bounds = Outline::of(std::slice::from_ref(&piece));
        let hit = loop {
            let Some(j) = rules.get(at) else { return Ok(Some(piece)) };
            at += 1;
            if !outlines[*j].may_touch(&bounds) {
                continue;
            }
            let rule = &policy.rules[*j];
            if rule.cubes.iter().any(|c| c.overlaps(&piece, space)) {
                break rule;
            }
        };
        budget.spend()?;
        stack.extend(remove(&piece, hit, space).into_iter().map(|p| (p, at)));
    }
    Ok(None)
}

/// The non-empty parts of `piece` that `rule` does not match.
pub(crate) fn remove(piece: &Cube, rule: &CompiledRule, space: &Space) -> Vec<Cube> {
    let mut left = vec![piece.clone()];
    for c in &rule.cubes {
        left = subtract_all(&left, c, space);
    }
    left.retain(|p| !p.is_empty(space));
    left
}

/// Drops rules from a sufficient cover until every one left is necessary.
fn minimal_cover(
    policy: &Policy,
    space: &Space,
    outlines: &[Outline],
    rule: &CompiledRule,
    mut cover: Vec<usize>,
    budget: &mut Budget,
) -> Result<Vec<usize>, Exhausted> {
    let mut at = cover.len();
    while at > 0 {
        at -= 1;
        let dropped = cover.remove(at);
        let mut covered = true;
        for cube in &rule.cubes {
            match reaching(policy, space, outlines, cube, &cover, budget) {
                Ok(None) => {}
                Ok(Some(_)) => covered = false,
                // The cover found so far is still correct, only not minimal.
                Err(Exhausted) => {
                    cover.insert(at, dropped);
                    return Ok(cover);
                }
            }
            if !covered {
                break;
            }
        }
        if !covered {
            cover.insert(at, dropped);
        }
    }
    Ok(cover)
}

/// Decides whether later rules treat every session that reaches `rule` alike.
fn replaced(
    policy: &Policy,
    space: &Space,
    outlines: &[Outline],
    rule: &CompiledRule,
    before: &[usize],
    after: &[usize],
    budget: &mut Budget,
) -> Result<Standing, Exhausted> {
    let mut by = Vec::new();
    let mut stack: Vec<(Cube, usize)> = rule.cubes.iter().map(|c| (c.clone(), 0)).collect();
    while let Some((piece, mut at)) = stack.pop() {
        let hit = loop {
            let Some(j) = after.get(at) else { break None };
            at += 1;
            if policy.rules[*j].cubes.iter().any(|c| c.overlaps(&piece, space)) {
                break Some(*j);
            }
        };
        budget.spend()?;
        let Some(j) = hit else {
            if let Some(witness) = reaching(policy, space, outlines, &piece, before, budget)? {
                return Ok(Standing::Needed { witness: Box::new(witness), falls_to: None });
            }
            continue;
        };
        let next = &policy.rules[j];
        if next.effect.compare(&rule.effect).is_none() {
            if !by.contains(&j) {
                by.push(j);
            }
        } else {
            for inside in next.cubes.iter().filter_map(|c| piece.intersect(c, space)) {
                if let Some(witness) = reaching(policy, space, outlines, &inside, before, budget)? {
                    return Ok(Standing::Needed { witness: Box::new(witness), falls_to: Some(j) });
                }
            }
        }
        stack.extend(remove(&piece, next, space).into_iter().map(|p| (p, at)));
    }
    by.sort_unstable();
    Ok(Standing::Redundant { by })
}

/// How two rules' sessions relate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub enum Overlap {
    Equal,
    /// The other rule contains this one.
    Inside,
    /// This rule contains the other one.
    Contains,
    Partial,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Neighbour {
    pub rule: usize,
    pub overlap: Overlap,
    /// What rule `i` does differently from it: `Opened` if only `i` allows. `None`
    /// when both do the same thing.
    pub differs: Option<EffectChange>,
}

/// Every rule that shares sessions with rule `i`.
pub fn neighbours(policy: &Policy, space: &Space, i: usize) -> Vec<Neighbour> {
    let rule = &policy.rules[i];
    let found = policy.rules.iter().enumerate().filter(|(j, r)| *j != i && touches(r, rule, space));
    found
        .map(|(j, other)| Neighbour {
            rule: j,
            overlap: match (within(rule, other, space), within(other, rule, space)) {
                (true, true) => Overlap::Equal,
                (true, false) => Overlap::Inside,
                (false, true) => Overlap::Contains,
                (false, false) => Overlap::Partial,
            },
            differs: other.effect.compare(&rule.effect),
        })
        .collect()
}
