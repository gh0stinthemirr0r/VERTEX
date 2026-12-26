//! Finite and co-finite sets of interned names.

use smallvec::SmallVec;

/// Index of an interned name.
pub type Atom = u32;

/// Either the listed atoms, or everything except them.
///
/// Applications, users and URL categories have no complete list, so "any" and
/// "any except" must be representable without one.
#[derive(Clone, PartialEq, Eq, Hash, Debug)]
pub struct AtomSet {
    /// True when `items` are the exceptions.
    neg: bool,
    /// Sorted and unique.
    items: SmallVec<[Atom; 4]>,
}

impl Default for AtomSet {
    fn default() -> Self {
        Self::none()
    }
}

impl AtomSet {
    pub fn none() -> Self {
        Self { neg: false, items: SmallVec::new() }
    }

    pub fn any() -> Self {
        Self { neg: true, items: SmallVec::new() }
    }

    pub fn one(a: Atom) -> Self {
        Self { neg: false, items: SmallVec::from_slice(&[a]) }
    }

    pub fn of(items: impl IntoIterator<Item = Atom>) -> Self {
        let mut items: SmallVec<[Atom; 4]> = items.into_iter().collect();
        items.sort_unstable();
        items.dedup();
        Self { neg: false, items }
    }

    pub fn except(items: impl IntoIterator<Item = Atom>) -> Self {
        Self { neg: true, ..Self::of(items) }
    }

    pub fn is_empty(&self) -> bool {
        !self.neg && self.items.is_empty()
    }

    pub fn is_any(&self) -> bool {
        self.neg && self.items.is_empty()
    }

    /// The members, when they can be listed.
    pub fn listed(&self) -> Option<&[Atom]> {
        (!self.neg).then_some(&self.items)
    }

    /// The exceptions, when this set is "everything but".
    pub fn exceptions(&self) -> Option<&[Atom]> {
        self.neg.then_some(&self.items)
    }

    pub fn contains(&self, a: Atom) -> bool {
        self.items.binary_search(&a).is_ok() != self.neg
    }

    pub fn complement(&self) -> Self {
        Self { neg: !self.neg, items: self.items.clone() }
    }

    pub fn is_subset(&self, o: &Self) -> bool {
        match (self.neg, o.neg) {
            (false, false) => includes(&o.items, &self.items),
            (false, true) => disjoint(&self.items, &o.items),
            // An open-ended set never fits inside a list.
            (true, false) => false,
            (true, true) => includes(&self.items, &o.items),
        }
    }

    pub fn overlaps(&self, o: &Self) -> bool {
        match (self.neg, o.neg) {
            (false, false) => !disjoint(&self.items, &o.items),
            (false, true) => !includes(&o.items, &self.items),
            (true, false) => !includes(&self.items, &o.items),
            (true, true) => true,
        }
    }

    pub fn intersect(&self, o: &Self) -> Self {
        let (neg, items) = match (self.neg, o.neg) {
            (false, false) => (false, merge(&self.items, &o.items, false, true, false)),
            (false, true) => (false, merge(&self.items, &o.items, true, false, false)),
            (true, false) => (false, merge(&self.items, &o.items, false, false, true)),
            (true, true) => (true, merge(&self.items, &o.items, true, true, true)),
        };
        Self { neg, items }
    }

    pub fn union(&self, o: &Self) -> Self {
        self.complement().intersect(&o.complement()).complement()
    }

    pub fn subtract(&self, o: &Self) -> Self {
        self.intersect(&o.complement())
    }
}

/// Walks two sorted lists, keeping items found only left, in both, or only right.
fn merge(a: &[Atom], b: &[Atom], left: bool, both: bool, right: bool) -> SmallVec<[Atom; 4]> {
    let mut out = SmallVec::new();
    let (mut i, mut j) = (0, 0);
    while i < a.len() || j < b.len() {
        let order = match (a.get(i), b.get(j)) {
            (Some(x), Some(y)) => x.cmp(y),
            (Some(_), None) => std::cmp::Ordering::Less,
            _ => std::cmp::Ordering::Greater,
        };
        let (value, keep) = match order {
            std::cmp::Ordering::Less => (a[i], left),
            std::cmp::Ordering::Equal => (a[i], both),
            std::cmp::Ordering::Greater => (b[j], right),
        };
        i += usize::from(order.is_le());
        j += usize::from(order.is_ge());
        if keep {
            out.push(value);
        }
    }
    out
}

fn includes(big: &[Atom], small: &[Atom]) -> bool {
    small.len() <= big.len() && {
        let mut rest = big;
        small.iter().all(|x| match rest.binary_search(x) {
            Ok(at) => {
                rest = &rest[at + 1..];
                true
            }
            Err(_) => false,
        })
    }
}

fn disjoint(a: &[Atom], b: &[Atom]) -> bool {
    let (small, big) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    small.iter().all(|x| big.binary_search(x).is_err())
}

/// A set of zones. Zones are few and all known, so one bit each is enough.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default)]
pub struct ZoneSet(SmallVec<[u64; 2]>);

impl ZoneSet {
    pub fn none() -> Self {
        Self::default()
    }

    /// Every zone from 0 to `count`.
    pub fn all(count: usize) -> Self {
        let mut words: SmallVec<[u64; 2]> = SmallVec::from_elem(u64::MAX, count / 64);
        if !count.is_multiple_of(64) {
            words.push((1 << (count % 64)) - 1);
        }
        Self(words)
    }

    pub fn one(zone: usize) -> Self {
        let mut s = Self::none();
        s.insert(zone);
        s
    }

    pub fn insert(&mut self, zone: usize) {
        if self.0.len() <= zone / 64 {
            self.0.resize(zone / 64 + 1, 0);
        }
        self.0[zone / 64] |= 1 << (zone % 64);
    }

    pub fn contains(&self, zone: usize) -> bool {
        self.0.get(zone / 64).is_some_and(|w| w & (1 << (zone % 64)) != 0)
    }

    pub fn is_empty(&self) -> bool {
        self.0.iter().all(|w| *w == 0)
    }

    pub fn len(&self) -> usize {
        self.0.iter().map(|w| w.count_ones() as usize).sum()
    }

    pub fn iter(&self) -> impl Iterator<Item = usize> + '_ {
        self.0
            .iter()
            .enumerate()
            .flat_map(|(i, w)| (0..64).filter(move |b| w & (1 << b) != 0).map(move |b| i * 64 + b))
    }

    pub fn is_subset(&self, o: &Self) -> bool {
        self.0.iter().enumerate().all(|(i, w)| w & !o.0.get(i).copied().unwrap_or(0) == 0)
    }

    pub fn overlaps(&self, o: &Self) -> bool {
        self.0.iter().zip(&o.0).any(|(a, b)| a & b != 0)
    }

    pub fn intersect(&self, o: &Self) -> Self {
        Self(self.0.iter().zip(&o.0).map(|(a, b)| a & b).collect())
    }

    pub fn union(&self, o: &Self) -> Self {
        let (long, short) = if self.0.len() >= o.0.len() { (self, o) } else { (o, self) };
        let mut out = long.clone();
        for (a, b) in out.0.iter_mut().zip(&short.0) {
            *a |= b;
        }
        out
    }

    pub fn subtract(&self, o: &Self) -> Self {
        Self(self.0.iter().enumerate().map(|(i, w)| w & !o.0.get(i).copied().unwrap_or(0)).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    fn atoms() -> impl Strategy<Value = AtomSet> {
        (any::<bool>(), prop::collection::vec(0u32..8, 0..8))
            .prop_map(|(neg, v)| if neg { AtomSet::except(v) } else { AtomSet::of(v) })
    }

    fn zones() -> impl Strategy<Value = ZoneSet> {
        prop::collection::vec(0usize..140, 0..6).prop_map(|v| {
            let mut s = ZoneSet::none();
            v.into_iter().for_each(|z| s.insert(z));
            s
        })
    }

    proptest! {
        #[test]
        fn atom_algebra_matches_membership(a in atoms(), b in atoms()) {
            // Atom 9 stands for every name neither set lists.
            for x in 0..10 {
                let (p, q) = (a.contains(x), b.contains(x));
                prop_assert_eq!(a.intersect(&b).contains(x), p && q);
                prop_assert_eq!(a.union(&b).contains(x), p || q);
                prop_assert_eq!(a.subtract(&b).contains(x), p && !q);
            }
            prop_assert_eq!(a.overlaps(&b), (0..10).any(|x| a.contains(x) && b.contains(x)));
            prop_assert_eq!(a.is_subset(&b), (0..10).all(|x| !a.contains(x) || b.contains(x)));
            prop_assert_eq!(a.is_empty(), (0..10).all(|x| !a.contains(x)));
        }

        #[test]
        fn zone_algebra_matches_membership(a in zones(), b in zones()) {
            for x in 0..140 {
                let (p, q) = (a.contains(x), b.contains(x));
                prop_assert_eq!(a.intersect(&b).contains(x), p && q);
                prop_assert_eq!(a.union(&b).contains(x), p || q);
                prop_assert_eq!(a.subtract(&b).contains(x), p && !q);
            }
            prop_assert_eq!(a.is_subset(&b), a.iter().all(|x| b.contains(x)));
            prop_assert_eq!(a.overlaps(&b), a.iter().any(|x| b.contains(x)));
            prop_assert_eq!(a.iter().count(), a.len());
        }
    }

    #[test]
    fn all_zones_is_exactly_the_count() {
        for n in [0, 1, 63, 64, 65, 128, 200] {
            let s = ZoneSet::all(n);
            assert_eq!(s.len(), n);
            assert!(!s.contains(n) && (n == 0 || s.contains(n - 1)));
        }
    }
}
