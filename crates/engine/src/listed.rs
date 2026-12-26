//! Sets that are partly known by value and partly only to the firewall.
//!
//! What an FQDN resolves to, who belongs to a group and which sites a category
//! holds is not written in a configuration. Such a list can hold anything, so
//! it adds one more unknown answer to every address, user or site: in the list
//! or not. The algebra keeps every combination of answers possible, which is
//! what makes "never" mean never.

use crate::sets::{Atom, AtomSet};
use smallvec::SmallVec;
use std::fmt::Debug;
use std::hash::Hash;
use std::sync::Arc;
use vertex_net::IpSet;

/// A set whose members are all known by value.
pub trait Values: Clone + Eq + Hash + Debug {
    fn none() -> Self;
    fn any() -> Self;
    fn is_empty(&self) -> bool;
    fn is_any(&self) -> bool;
    fn is_subset(&self, o: &Self) -> bool;
    fn overlaps(&self, o: &Self) -> bool;
    fn intersect(&self, o: &Self) -> Self;
    fn union(&self, o: &Self) -> Self;
    fn subtract(&self, o: &Self) -> Self;
    fn complement(&self) -> Self;
}

macro_rules! values {
    ($t:ty, $none:ident) => {
        impl Values for $t {
            fn none() -> Self {
                <$t>::$none()
            }
            fn any() -> Self {
                <$t>::any()
            }
            fn is_empty(&self) -> bool {
                self.is_empty()
            }
            fn is_any(&self) -> bool {
                self.is_any()
            }
            fn is_subset(&self, o: &Self) -> bool {
                o.is_any() || self.is_subset(o)
            }
            fn overlaps(&self, o: &Self) -> bool {
                self.overlaps(o)
            }
            fn intersect(&self, o: &Self) -> Self {
                self.intersect(o)
            }
            fn union(&self, o: &Self) -> Self {
                self.union(o)
            }
            fn subtract(&self, o: &Self) -> Self {
                self.subtract(o)
            }
            fn complement(&self) -> Self {
                self.complement()
            }
        }
    };
}
values!(IpSet, empty);
values!(AtomSet, none);

/// The value of something that has none: only its lists matter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Whole(bool);

impl Values for Whole {
    fn none() -> Self {
        Self(false)
    }
    fn any() -> Self {
        Self(true)
    }
    fn is_empty(&self) -> bool {
        !self.0
    }
    fn is_any(&self) -> bool {
        self.0
    }
    fn is_subset(&self, o: &Self) -> bool {
        !self.0 || o.0
    }
    fn overlaps(&self, o: &Self) -> bool {
        self.0 && o.0
    }
    fn intersect(&self, o: &Self) -> Self {
        Self(self.0 && o.0)
    }
    fn union(&self, o: &Self) -> Self {
        Self(self.0 || o.0)
    }
    fn subtract(&self, o: &Self) -> Self {
        Self(self.0 && !o.0)
    }
    fn complement(&self) -> Self {
        Self(!self.0)
    }
}

type Atoms = SmallVec<[Atom; 4]>;

/// Either by value in `values`, or in one of `lists`.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Either<S> {
    pub values: S,
    /// Sorted and unique.
    pub lists: Arc<[Atom]>,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug)]
struct Lists<S> {
    /// In none of these. Sorted and unique.
    no: Atoms,
    /// Nothing outside of this is in the lists of `no`.
    reach: S,
    /// Each of these holds.
    some: SmallVec<[Either<S>; 1]>,
}

/// Things known by value, narrowed by lists that only the firewall knows.
///
/// Kept in a form where every value in `values` belongs to the set for some
/// content of the lists, so the set is empty only if `values` is.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct Listed<S> {
    /// Nothing outside of this belongs to the set.
    pub values: S,
    lists: Option<Arc<Lists<S>>>,
}

impl<S: Values> From<S> for Listed<S> {
    fn from(values: S) -> Self {
        Self { values, lists: None }
    }
}

impl<S: Values> Listed<S> {
    pub fn any() -> Self {
        S::any().into()
    }

    pub fn none() -> Self {
        S::none().into()
    }

    /// Whatever is one of `values` or in one of `lists`, which hold nothing
    /// outside of `reach`.
    pub fn one_of(values: S, lists: impl IntoIterator<Item = Atom>, reach: &S) -> Self {
        let lists = sorted(lists);
        if lists.is_empty() {
            return values.into();
        }
        let some = Either { values: values.clone(), lists: lists.as_slice().into() };
        Self::normal(values.union(reach), Atoms::new(), S::any(), [some].into_iter().collect())
    }

    /// Whatever is neither one of `values` nor in one of `lists`.
    pub fn none_of(values: &S, lists: impl IntoIterator<Item = Atom>, reach: &S) -> Self {
        Self::normal(values.complement(), sorted(lists), reach.clone(), SmallVec::new())
    }

    /// Brings a set into its normal form.
    fn normal(mut values: S, no: Atoms, reach: S, some: SmallVec<[Either<S>; 1]>) -> Self {
        let refused = |a: &Atom| no.binary_search(a).is_ok();
        let mut left: SmallVec<[Either<S>; 1]> = SmallVec::new();
        for e in some {
            if !e.lists.iter().any(refused) {
                left.push(e);
                continue;
            }
            let lists: Atoms = e.lists.iter().copied().filter(|a| !refused(a)).collect();
            if lists.is_empty() {
                values = values.intersect(&e.values);
            } else {
                left.push(Either { values: e.values, lists: lists.as_slice().into() });
            }
        }
        if values.is_empty() {
            return S::none().into();
        }
        // What holds for every value that is left says nothing.
        left.retain(|e| !values.is_subset(&e.values));
        for e in &mut left {
            if !e.values.is_subset(&values) {
                e.values = e.values.intersect(&values);
            }
        }
        if left.len() > 1 {
            left.sort_by(|a, b| a.lists.cmp(&b.lists));
            let implied = |e: &Either<S>, by: &Either<S>| {
                by.lists.iter().all(|a| e.lists.binary_search(a).is_ok()) && by.values.is_subset(&e.values)
            };
            let mut i = 0;
            while i < left.len() {
                let twice = (0..left.len())
                    .any(|j| j != i && implied(&left[i], &left[j]) && (j < i || left[i] != left[j]));
                if twice {
                    left.remove(i);
                } else {
                    i += 1;
                }
            }
        }
        if no.is_empty() && left.is_empty() {
            return values.into();
        }
        let reach = if no.is_empty() { S::any() } else { reach };
        Self { values, lists: Some(Arc::new(Lists { no, reach, some: left })) }
    }

    /// Lists that nothing in this set is in.
    pub fn refused(&self) -> &[Atom] {
        self.lists.as_ref().map_or(&[], |l| &l.no)
    }

    /// What has to hold besides the value, all at once.
    pub fn needed(&self) -> &[Either<S>] {
        self.lists.as_ref().map_or(&[], |l| &l.some)
    }

    pub fn has_lists(&self) -> bool {
        self.lists.is_some()
    }

    pub fn is_any(&self) -> bool {
        self.lists.is_none() && self.values.is_any()
    }

    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// What belongs to the set whatever the lists hold.
    pub fn certain(&self) -> S {
        if !self.refused().is_empty() {
            return S::none();
        }
        self.needed().iter().fold(self.values.clone(), |v, e| v.intersect(&e.values))
    }

    /// The same set within `values`.
    pub fn within(&self, values: &S) -> Self {
        match &self.lists {
            _ if self.values.is_subset(values) => self.clone(),
            None => self.values.intersect(values).into(),
            Some(l) => {
                Self::normal(self.values.intersect(values), l.no.clone(), l.reach.clone(), l.some.clone())
            }
        }
    }

    /// The same set without `values`.
    pub fn without(&self, values: &S) -> Self {
        if self.values.overlaps(values) { self.within(&values.complement()) } else { self.clone() }
    }

    /// The same lists for more values, which is only for showing them.
    pub fn widened(&self, values: &S) -> Self {
        Self { values: self.values.union(values), lists: self.lists.clone() }
    }

    pub fn overlaps(&self, o: &Self) -> bool {
        let (Some(a), Some(b)) = (&self.lists, &o.lists) else { return self.values.overlaps(&o.values) };
        // Only a list that one side needs and the other refuses adds anything.
        if a.settles(b) || b.settles(a) {
            return !self.intersect(o).is_empty();
        }
        self.values.overlaps(&o.values)
    }

    /// Whether everything in here is in `o`, whatever the lists hold.
    pub fn is_subset(&self, o: &Self) -> bool {
        if !self.values.is_subset(&o.values) {
            return false;
        }
        let Some(b) = &o.lists else { return true };
        if self.is_empty() || self.lists.as_ref().is_some_and(|a| Arc::ptr_eq(a, b)) {
            return true;
        }
        let refused = self.refused();
        b.no.iter().all(|a| refused.binary_search(a).is_ok()) && b.some.iter().all(|e| self.implies(e))
    }

    /// Whether `e` holds for everything in here.
    fn implies(&self, e: &Either<S>) -> bool {
        let values = self.values.subtract(&e.values);
        values.is_empty() || {
            // Look for something that is neither among the values nor in a list.
            let no = joined(self.refused(), &e.lists);
            let mut left = values;
            for own in self.needed() {
                if own.lists.iter().all(|a| no.binary_search(a).is_ok()) {
                    left = left.intersect(&own.values);
                }
            }
            left.is_empty()
        }
    }

    pub fn intersect(&self, o: &Self) -> Self {
        let values = self.values.intersect(&o.values);
        match (&self.lists, &o.lists) {
            (None, None) => values.into(),
            (Some(l), None) | (None, Some(l)) => {
                Self::normal(values, l.no.clone(), l.reach.clone(), l.some.clone())
            }
            (Some(a), Some(b)) => {
                let reach = match (a.no.is_empty(), b.no.is_empty()) {
                    (true, _) => b.reach.clone(),
                    (_, true) => a.reach.clone(),
                    _ => a.reach.union(&b.reach),
                };
                let some = a.some.iter().chain(&b.some).cloned().collect();
                Self::normal(values, joined(&a.no, &b.no), reach, some)
            }
        }
    }

    /// Hands out the parts of this set that are not in `o`. They are disjoint.
    pub fn subtract(&self, o: &Self, mut part: impl FnMut(Self)) {
        let mut give = |s: Self| {
            if !s.is_empty() {
                part(s);
            }
        };
        let Some(b) = &o.lists else {
            give(self.without(&o.values));
            return;
        };
        // Either the value is a wrong one, or it is in a list `o` refuses.
        let outside = o.values.complement();
        give(if b.no.is_empty() {
            self.within(&outside)
        } else {
            self.intersect(&Self::one_of(outside, b.no.iter().copied(), &b.reach))
        });
        // What is left has none of these faults, and one of the following.
        let fine = Lists { no: b.no.clone(), reach: b.reach.clone(), some: SmallVec::new() };
        let mut rest = self.intersect(&Self { values: o.values.clone(), lists: Some(Arc::new(fine)) });
        for (i, e) in b.some.iter().enumerate() {
            if rest.is_empty() {
                return;
            }
            give(rest.intersect(&Self::none_of(&e.values, e.lists.iter().copied(), &S::any())));
            if i + 1 < b.some.len() {
                rest = rest.intersect(&Self::normal(
                    S::any(),
                    Atoms::new(),
                    S::any(),
                    [e.clone()].into_iter().collect(),
                ));
            }
        }
    }

    /// Both sets together, where that can be said in one.
    pub fn union(&self, o: &Self) -> Option<Self> {
        if self.is_subset(o) {
            return Some(o.clone());
        }
        if o.is_subset(self) {
            return Some(self.clone());
        }
        let (a, b) = (self.needed(), o.needed());
        if self.refused() == o.refused()
            && a.len() == b.len()
            && a.iter().zip(b).all(|(x, y)| x.lists == y.lists)
        {
            // With several needs, a value of both sets may lack a different one in each.
            if a.len() > 1 && self.values.overlaps(&o.values) {
                return None;
            }
            let both = |(x, y): (&Either<S>, &Either<S>)| Either {
                values: x.values.union(&y.values),
                lists: x.lists.clone(),
            };
            let some = a.iter().zip(b).map(both).collect();
            return Some(Self::normal(
                self.values.union(&o.values),
                self.refused().into(),
                self.reach(),
                some,
            ));
        }
        self.reunite(o).or_else(|| o.reunite(self))
    }

    fn reach(&self) -> S {
        self.lists.as_ref().map_or_else(S::any, |l| l.reach.clone())
    }

    /// Puts back together what a list has split: this part is in it, the
    /// other is not.
    fn reunite(&self, o: &Self) -> Option<Self> {
        if !o.values.is_subset(&self.values) {
            return None;
        }
        let (mine, theirs) = (self.needed(), o.needed());
        let at = mine.iter().position(|e| {
            let extra: Atoms =
                o.refused().iter().copied().filter(|a| self.refused().binary_search(a).is_err()).collect();
            *extra == *e.lists && extra.len() + self.refused().len() == o.refused().len()
        })?;
        let others = mine.iter().enumerate().filter(|(i, _)| *i != at).map(|(_, e)| e);
        let same = |e: &Either<S>| {
            let same = theirs.iter().find(|t| t.lists == e.lists);
            // A need the other part does not have must be met by all its values.
            same.map_or_else(|| o.values.is_subset(&e.values), |t| t.values == e.values.intersect(&o.values))
        };
        if !others.clone().all(same) || theirs.iter().any(|t| !others.clone().any(|e| e.lists == t.lists)) {
            return None;
        }
        let mut some: SmallVec<[Either<S>; 1]> = mine.iter().cloned().collect();
        some[at].values = some[at].values.union(&o.values);
        Some(Self::normal(self.values.clone(), self.refused().into(), self.reach(), some))
    }
}

impl<S: Values> Lists<S> {
    /// Whether a need of `o` comes to its values alone, because of what is refused here.
    fn settles(&self, o: &Self) -> bool {
        !self.no.is_empty()
            && o.some.iter().any(|e| {
                e.lists.iter().all(|a| self.no.binary_search(a).is_ok() || o.no.binary_search(a).is_ok())
            })
    }
}

fn sorted(atoms: impl IntoIterator<Item = Atom>) -> Atoms {
    let mut out: Atoms = atoms.into_iter().collect();
    out.sort_unstable();
    out.dedup();
    out
}

fn joined(a: &[Atom], b: &[Atom]) -> Atoms {
    match (a, b) {
        ([], one) | (one, []) => one.into(),
        _ => sorted(a.iter().chain(b).copied()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// Values 0 to 3 and value 9 for all others, with four lists of which the
    /// last holds nothing but the values 0 and 1.
    type World = (Atom, [bool; 4]);

    const REACH: [Atom; 2] = [0, 1];

    fn worlds() -> Vec<World> {
        let mut out = Vec::new();
        for value in [0, 1, 2, 3, 9] {
            for m in 0..16u8 {
                let holds = [m & 1 != 0, m & 2 != 0, m & 4 != 0, m & 8 != 0];
                if !holds[3] || REACH.contains(&value) {
                    out.push((value, holds));
                }
            }
        }
        out
    }

    fn holds(s: &Listed<AtomSet>, w: &World) -> bool {
        let is_in = |a: &Atom| w.1[*a as usize];
        s.values.contains(w.0)
            && !s.refused().iter().any(is_in)
            && s.needed().iter().all(|e| e.values.contains(w.0) || e.lists.iter().any(is_in))
    }

    fn values() -> impl Strategy<Value = AtomSet> {
        (any::<bool>(), prop::collection::vec(0u32..4, 0..4))
            .prop_map(|(neg, v)| if neg { AtomSet::except(v) } else { AtomSet::of(v) })
    }

    /// Fields as rules have them, some with the list that is limited.
    fn field(limited: bool) -> impl Strategy<Value = Listed<AtomSet>> {
        let lists = prop_oneof![
            2 => Just(vec![]),
            3 => prop::collection::vec(0u32..3, 1..3),
            u32::from(limited) => Just(vec![3u32]),
        ];
        (values(), lists, any::<bool>()).prop_map(|(v, lists, negated)| {
            let reach = if lists == [3] { AtomSet::of(REACH) } else { AtomSet::any() };
            if negated { Listed::none_of(&v, lists, &reach) } else { Listed::one_of(v, lists, &reach) }
        })
    }

    /// What is left after a few rules.
    fn piece(limited: bool) -> impl Strategy<Value = Listed<AtomSet>> {
        let step = (field(limited), any::<bool>(), any::<prop::sample::Index>());
        (field(limited), prop::collection::vec(step, 0..3)).prop_map(|(first, steps)| {
            steps.into_iter().fold(first, |a, (b, inside, at)| {
                if inside {
                    return a.intersect(&b);
                }
                let mut parts = Vec::new();
                a.subtract(&b, |p| parts.push(p));
                if parts.is_empty() { a } else { parts.swap_remove(at.index(parts.len())) }
            })
        })
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(4000))]

        #[test]
        fn algebra_is_exact_in_every_world(a in piece(true), b in field(true)) {
            let both = a.intersect(&b);
            let mut left = Vec::new();
            a.subtract(&b, |p| left.push(p));
            for w in worlds() {
                let (p, q) = (holds(&a, &w), holds(&b, &w));
                prop_assert_eq!(holds(&both, &w), p && q, "intersect {:?}", w);
                let hits = left.iter().filter(|l| holds(l, &w)).count();
                prop_assert_eq!(hits, usize::from(p && !q), "subtract {:?}", w);
                prop_assert!(!a.certain().contains(w.0) || p, "certain {:?}", w);
            }
        }

        #[test]
        fn questions_agree_with_every_world(a in piece(true), b in piece(true)) {
            let all = worlds();
            let some = |f: &dyn Fn(&World) -> bool| all.iter().any(f);
            prop_assert!(!some(&|w| holds(&a, w) && holds(&b, w)) || a.overlaps(&b));
            prop_assert_eq!(a.overlaps(&b), !a.intersect(&b).is_empty());
            prop_assert!(!a.is_subset(&b) || !some(&|w| holds(&a, w) && !holds(&b, w)));
            prop_assert!(a.is_empty() == !some(&|w| holds(&a, w)) || a.needed().iter().any(|e| e.lists.contains(&3)));
            prop_assert!(!a.is_any() || all.iter().all(|w| holds(&a, w)));
            if let Some(joined) = a.union(&b) {
                for w in &all {
                    prop_assert_eq!(holds(&joined, w), holds(&a, w) || holds(&b, w), "{:?}", w);
                }
            }
        }

        /// Without a list that is limited to some values, nothing is lost.
        #[test]
        fn answers_are_complete(a in piece(false), b in piece(false)) {
            let all = worlds();
            prop_assert_eq!(a.is_empty(), !all.iter().any(|w| holds(&a, w)));
            prop_assert_eq!(a.overlaps(&b), all.iter().any(|w| holds(&a, w) && holds(&b, w)));
            prop_assert_eq!(a.is_subset(&b), all.iter().all(|w| !holds(&a, w) || holds(&b, w)));
        }
    }

    #[test]
    fn what_a_list_has_split_is_put_together_again() {
        let whole = Listed::from(AtomSet::any());
        let field = Listed::one_of(AtomSet::one(1), [0, 1], &AtomSet::any());
        let mut parts = vec![whole.intersect(&field)];
        whole.subtract(&field, |p| parts.push(p));
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0].union(&parts[1]), Some(whole.clone()));
        assert_eq!(parts[1].union(&parts[0]), Some(whole));
    }
}
