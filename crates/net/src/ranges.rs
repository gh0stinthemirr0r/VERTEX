use smallvec::SmallVec;
use std::cmp::{max, min};
use std::fmt::Debug;
use std::hash::Hash;

/// A discrete, bounded, totally ordered domain.
pub trait Point: Copy + Ord + Hash + Debug + Send + Sync + 'static {
    const MIN: Self;
    const MAX: Self;
    /// The next value, or `None` at the top of the domain.
    fn succ(self) -> Option<Self>;
    /// The previous value, or `None` at the bottom of the domain.
    fn pred(self) -> Option<Self>;
    /// How many values lie in `lo..=hi`. Approximate above 2^53.
    fn span(lo: Self, hi: Self) -> f64;
}

macro_rules! point {
    ($($t:ty),*) => {$(
        impl Point for $t {
            const MIN: Self = <$t>::MIN;
            const MAX: Self = <$t>::MAX;
            #[inline]
            fn succ(self) -> Option<Self> { self.checked_add(1) }
            #[inline]
            fn pred(self) -> Option<Self> { self.checked_sub(1) }
            #[inline]
            fn span(lo: Self, hi: Self) -> f64 { (hi - lo) as f64 + 1.0 }
        }
    )*};
}
point!(u8, u16, u32, u128);

/// A set of integers held as sorted, disjoint, non-adjacent inclusive ranges.
///
/// The normal form is unique, so structural equality is set equality and a
/// subset test never has to consider coverage by several neighbouring ranges.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct RangeSet<T: Point> {
    ranges: SmallVec<[(T, T); 1]>,
}

impl<T: Point> Default for RangeSet<T> {
    fn default() -> Self {
        Self::empty()
    }
}

impl<T: Point> Debug for RangeSet<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.ranges.iter()).finish()
    }
}

/// Above this size ratio, probing the larger set beats merging the two.
const PROBE_RATIO: usize = 8;

impl<T: Point> RangeSet<T> {
    pub fn empty() -> Self {
        Self { ranges: SmallVec::new() }
    }

    pub fn full() -> Self {
        Self::range(T::MIN, T::MAX)
    }

    pub fn single(v: T) -> Self {
        Self::range(v, v)
    }

    /// The inclusive range `lo..=hi`; empty when `lo > hi`.
    pub fn range(lo: T, hi: T) -> Self {
        let mut ranges = SmallVec::new();
        if lo <= hi {
            ranges.push((lo, hi));
        }
        Self { ranges }
    }

    /// Builds a set from ranges in any order, overlapping or not.
    pub fn from_ranges(iter: impl IntoIterator<Item = (T, T)>) -> Self {
        let mut raw: SmallVec<[(T, T); 1]> = iter.into_iter().filter(|(lo, hi)| lo <= hi).collect();
        if raw.len() > 1 {
            raw.sort_unstable();
            let mut out = Self::empty();
            for (lo, hi) in raw {
                out.push(lo, hi);
            }
            return out;
        }
        Self { ranges: raw }
    }

    /// Appends a range whose start is not before any existing start.
    fn push(&mut self, lo: T, hi: T) {
        if let Some(last) = self.ranges.last_mut() {
            let touches = lo <= last.1 || last.1.succ() == Some(lo);
            if touches {
                last.1 = max(last.1, hi);
                return;
            }
        }
        self.ranges.push((lo, hi));
    }

    #[inline]
    pub fn is_empty(&self) -> bool {
        self.ranges.is_empty()
    }

    #[inline]
    pub fn is_full(&self) -> bool {
        self.ranges.len() == 1 && self.ranges[0] == (T::MIN, T::MAX)
    }

    /// Number of ranges in normal form.
    #[inline]
    pub fn fragments(&self) -> usize {
        self.ranges.len()
    }

    #[inline]
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (T, T)> + '_ {
        self.ranges.iter().copied()
    }

    #[inline]
    pub fn first(&self) -> Option<T> {
        self.ranges.first().map(|r| r.0)
    }

    #[inline]
    pub fn last(&self) -> Option<T> {
        self.ranges.last().map(|r| r.1)
    }

    /// Number of members. Approximate above 2^53.
    pub fn count(&self) -> f64 {
        self.ranges.iter().map(|&(lo, hi)| T::span(lo, hi)).sum()
    }

    /// Index of the range that could contain `v`: the first ending at or after it.
    #[inline]
    fn seek(&self, v: T) -> usize {
        self.ranges.partition_point(|r| r.1 < v)
    }

    #[inline]
    pub fn contains(&self, v: T) -> bool {
        self.ranges.get(self.seek(v)).is_some_and(|r| r.0 <= v)
    }

    pub fn is_subset(&self, other: &Self) -> bool {
        if self.is_empty() || other.is_full() {
            return true;
        }
        let (Some(a_lo), Some(a_hi), Some(b_lo), Some(b_hi)) =
            (self.first(), self.last(), other.first(), other.last())
        else {
            return false;
        };
        if a_lo < b_lo || a_hi > b_hi {
            return false;
        }
        if self.ranges.len() * PROBE_RATIO < other.ranges.len() {
            return self
                .ranges
                .iter()
                .all(|&(lo, hi)| other.ranges.get(other.seek(lo)).is_some_and(|r| r.0 <= lo && hi <= r.1));
        }
        let mut j = 0;
        self.ranges.iter().all(|&(lo, hi)| {
            while other.ranges.get(j).is_some_and(|r| r.1 < lo) {
                j += 1;
            }
            other.ranges.get(j).is_some_and(|r| r.0 <= lo && hi <= r.1)
        })
    }

    pub fn overlaps(&self, other: &Self) -> bool {
        let (small, large) =
            if self.ranges.len() <= other.ranges.len() { (self, other) } else { (other, self) };
        let (Some(s_lo), Some(s_hi), Some(l_lo), Some(l_hi)) =
            (small.first(), small.last(), large.first(), large.last())
        else {
            return false;
        };
        if s_hi < l_lo || l_hi < s_lo {
            return false;
        }
        if small.ranges.len() * PROBE_RATIO < large.ranges.len() {
            return small
                .ranges
                .iter()
                .any(|&(lo, hi)| large.ranges.get(large.seek(lo)).is_some_and(|r| r.0 <= hi));
        }
        let (mut i, mut j) = (0, 0);
        while let (Some(a), Some(b)) = (small.ranges.get(i), large.ranges.get(j)) {
            if a.1 < b.0 {
                i += 1;
            } else if b.1 < a.0 {
                j += 1;
            } else {
                return true;
            }
        }
        false
    }

    pub fn union(&self, other: &Self) -> Self {
        if self.is_empty() || other.is_full() {
            return other.clone();
        }
        if other.is_empty() || self.is_full() {
            return self.clone();
        }
        let mut out = Self::empty();
        let (mut i, mut j) = (0, 0);
        loop {
            let next = match (self.ranges.get(i), other.ranges.get(j)) {
                (Some(a), Some(b)) if a.0 <= b.0 => {
                    i += 1;
                    *a
                }
                (_, Some(b)) => {
                    j += 1;
                    *b
                }
                (Some(a), None) => {
                    i += 1;
                    *a
                }
                (None, None) => return out,
            };
            out.push(next.0, next.1);
        }
    }

    pub fn intersect(&self, other: &Self) -> Self {
        if self.is_full() {
            return other.clone();
        }
        if other.is_full() {
            return self.clone();
        }
        let mut out = Self::empty();
        let (mut i, mut j) = (0, 0);
        while let (Some(a), Some(b)) = (self.ranges.get(i), other.ranges.get(j)) {
            let lo = max(a.0, b.0);
            let hi = min(a.1, b.1);
            if lo <= hi {
                out.ranges.push((lo, hi));
            }
            if a.1 < b.1 {
                i += 1;
            } else {
                j += 1;
            }
        }
        out
    }

    /// Members of `self` that are not in `other`.
    pub fn subtract(&self, other: &Self) -> Self {
        if self.is_empty() || other.is_empty() {
            return self.clone();
        }
        let mut out = Self::empty();
        let mut j = 0;
        for &(start, hi) in &self.ranges {
            let mut lo = start;
            while other.ranges.get(j).is_some_and(|r| r.1 < lo) {
                j += 1;
            }
            let mut k = j;
            let mut open = true;
            while let Some(&(cut_lo, cut_hi)) = other.ranges.get(k) {
                if cut_lo > hi {
                    break;
                }
                if cut_lo > lo
                    && let Some(end) = cut_lo.pred()
                {
                    out.ranges.push((lo, end));
                }
                match cut_hi.succ() {
                    Some(next) if next <= hi => lo = next,
                    _ => {
                        open = false;
                        break;
                    }
                }
                k += 1;
            }
            if open {
                out.ranges.push((lo, hi));
            }
        }
        out
    }

    pub fn complement(&self) -> Self {
        Self::full().subtract(self)
    }
}

impl<T: Point> FromIterator<(T, T)> for RangeSet<T> {
    fn from_iter<I: IntoIterator<Item = (T, T)>>(iter: I) -> Self {
        Self::from_ranges(iter)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    type Set = RangeSet<u8>;

    fn arb() -> impl Strategy<Value = Set> {
        prop::collection::vec((any::<u8>(), 0u8..40), 0..12)
            .prop_map(|v| Set::from_ranges(v.into_iter().map(|(lo, w)| (lo, lo.saturating_add(w)))))
    }

    fn members(s: &Set) -> Vec<u8> {
        (0..=255).filter(|v| s.contains(*v)).collect()
    }

    fn is_normal(s: &Set) -> bool {
        s.ranges.iter().all(|r| r.0 <= r.1)
            && s.ranges.windows(2).all(|w| w[0].1.succ().is_some_and(|n| n < w[1].0))
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(2000))]

        #[test]
        fn algebra_matches_brute_force(a in arb(), b in arb()) {
            let (ma, mb) = (members(&a), members(&b));
            for (name, got, want) in [
                ("union", a.union(&b), (0..=255).filter(|v| ma.contains(v) || mb.contains(v)).collect::<Vec<_>>()),
                ("intersect", a.intersect(&b), (0..=255).filter(|v| ma.contains(v) && mb.contains(v)).collect()),
                ("subtract", a.subtract(&b), (0..=255).filter(|v| ma.contains(v) && !mb.contains(v)).collect()),
                ("complement", a.complement(), (0..=255).filter(|v| !ma.contains(v)).collect()),
            ] {
                prop_assert!(is_normal(&got), "{name} left normal form: {got:?}");
                prop_assert_eq!(members(&got), want, "{}", name);
            }
            prop_assert_eq!(a.is_subset(&b), ma.iter().all(|v| mb.contains(v)));
            prop_assert_eq!(a.overlaps(&b), ma.iter().any(|v| mb.contains(v)));
            prop_assert_eq!(a.count() as usize, ma.len());
        }

        #[test]
        fn equality_is_set_equality(a in arb(), b in arb()) {
            prop_assert_eq!(a == b, members(&a) == members(&b));
        }
    }

    #[test]
    fn domain_edges_do_not_overflow() {
        let full = Set::full();
        assert!(full.complement().is_empty());
        assert_eq!(full.subtract(&Set::single(255)), Set::range(0, 254));
        assert_eq!(full.subtract(&Set::single(0)), Set::range(1, 255));
        assert!(Set::range(200, 255).union(&Set::range(0, 199)).is_full());
        assert_eq!(
            RangeSet::<u128>::full().subtract(&RangeSet::single(u128::MAX)).last(),
            Some(u128::MAX - 1)
        );
    }

    #[test]
    fn probing_and_merging_agree_on_lopsided_sets() {
        let big = RangeSet::<u32>::from_ranges((0..10_000).map(|i| (i * 10, i * 10 + 3)));
        let hit = RangeSet::range(50_001, 50_002);
        let miss = RangeSet::range(50_004, 50_006);
        let straddle = RangeSet::range(50_002, 50_005);
        assert!(hit.is_subset(&big) && hit.overlaps(&big));
        assert!(!miss.is_subset(&big) && !miss.overlaps(&big));
        assert!(!straddle.is_subset(&big) && straddle.overlaps(&big) && big.overlaps(&straddle));
    }
}
