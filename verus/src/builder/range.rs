use vstd::prelude::*;

/// Values per occurrence for an argument
#[verus_verify]
#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub struct ValueRange {
    start_inclusive: usize,
    end_inclusive: usize,
}

verus! {

// Specification of `ValueRange`: the inclusive bounds `[spec_min(), spec_max()]`. The fields are
// private, so the accessors are `closed`; `lemma_spec_raw` lets other modules evaluate them on
// `spec_raw`. No invariant `spec_min() <= spec_max()` is claimed: in release builds `new(10..5)`
// yields min 10, max 4.
impl ValueRange {
    /// Spec: the fewest number of values (inclusive lower bound).
    pub closed spec fn spec_min(&self) -> usize {
        self.start_inclusive
    }

    /// Spec: the most number of values (inclusive upper bound).
    pub closed spec fn spec_max(&self) -> usize {
        self.end_inclusive
    }

    /// Spec: the range with the given inclusive bounds.
    pub closed spec fn spec_raw(start_inclusive: usize, end_inclusive: usize) -> Self {
        ValueRange { start_inclusive, end_inclusive }
    }

    /// The bounds of `spec_raw(s, e)` are `s` and `e`.
    pub broadcast proof fn lemma_spec_raw(s: usize, e: usize)
        ensures
            #![trigger Self::spec_raw(s, e)]
            Self::spec_raw(s, e).spec_min() == s,
            Self::spec_raw(s, e).spec_max() == e,
    {
    }

    /// Spec of `From<Range<usize>>` and `From<RangeTo<usize>>`: an exclusive end `e` becomes the
    /// inclusive end `e - 1`, saturating at 0.
    pub open spec fn spec_exclusive_end(end: usize) -> usize {
        if end == 0 { 0 } else { (end - 1) as usize }
    }
}

} // verus!

#[verus_verify]
impl ValueRange {
    /// Nor argument values, or a flag
    #[verus_spec(ensures Self::EMPTY == Self::spec_raw(0, 0))]
    pub const EMPTY: Self = Self {
        start_inclusive: 0,
        end_inclusive: 0,
    };

    /// A single argument value, the most common case for options
    #[verus_spec(ensures Self::SINGLE == Self::spec_raw(1, 1))]
    pub const SINGLE: Self = Self {
        start_inclusive: 1,
        end_inclusive: 1,
    };

    #[cfg(debug_assertions)]
    #[verus_spec(ensures Self::OPTIONAL == Self::spec_raw(0, 1))]
    pub(crate) const OPTIONAL: Self = Self {
        start_inclusive: 0,
        end_inclusive: 1,
    };

    #[verus_spec(ensures Self::FULL == Self::spec_raw(0, usize::MAX))]
    pub(crate) const FULL: Self = Self {
        start_inclusive: 0,
        end_inclusive: usize::MAX,
    };

    /// Create a range
    ///
    /// # Panics
    ///
    /// In debug builds, if the range accepts no values. For an exclusive range
    /// (`start..end`) that means `end` must be greater than `start`, so both
    /// reversed ranges like `10..5` and empty ranges like `5..5` panic.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::builder::ValueRange;
    /// let range = ValueRange::new(5);
    /// let range = ValueRange::new(5..10);
    /// let range = ValueRange::new(5..=10);
    /// let range = ValueRange::new(5..);
    /// let range = ValueRange::new(..10);
    /// let range = ValueRange::new(..=10);
    /// ```
    ///
    /// While these will panic:
    /// ```should_panic
    /// # use clap_builder as clap;
    /// # use clap::builder::ValueRange;
    /// let range = ValueRange::new(10..5);  // Panics! (reversed)
    /// ```
    /// ```should_panic
    /// # use clap_builder as clap;
    /// # use clap::builder::ValueRange;
    /// let range = ValueRange::new(5..5);  // Panics! (empty)
    /// ```
    #[verus_spec(ret =>
        ensures
            call_ensures(Into::<Self>::into, (range,), ret),
    )]
    pub fn new(range: impl Into<Self>) -> Self {
        range.into()
    }

    #[verus_spec(ret =>
        requires
            start_inclusive <= end_inclusive,
        ensures
            ret == Self::spec_raw(start_inclusive, end_inclusive),
    )]
    pub(crate) fn raw(start_inclusive: usize, end_inclusive: usize) -> Self {
        debug_assert!(start_inclusive <= end_inclusive);
        Self {
            start_inclusive,
            end_inclusive,
        }
    }

    /// Fewest number of values the argument accepts
    #[verus_spec(ret => ensures ret == self.spec_min())]
    pub fn min_values(&self) -> usize {
        self.start_inclusive
    }

    /// Most number of values the argument accepts
    #[verus_spec(ret => ensures ret == self.spec_max())]
    pub fn max_values(&self) -> usize {
        self.end_inclusive
    }

    /// Report whether the argument takes any values (ie is a flag)
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::builder::ValueRange;
    /// let range = ValueRange::new(5);
    /// assert!(range.takes_values());
    ///
    /// let range = ValueRange::new(0);
    /// assert!(!range.takes_values());
    /// ```
    #[verus_spec(ret => ensures ret == (self.spec_max() != 0))]
    pub fn takes_values(&self) -> bool {
        self.end_inclusive != 0
    }

    #[verus_spec(ret => ensures ret == (self.spec_max() == usize::MAX))]
    pub(crate) fn is_unbounded(&self) -> bool {
        self.end_inclusive == usize::MAX
    }

    #[verus_spec(ret => ensures ret == (self.spec_min() == self.spec_max()))]
    pub(crate) fn is_fixed(&self) -> bool {
        self.start_inclusive == self.end_inclusive
    }

    #[verus_spec(ret =>
        ensures
            ret == (self.spec_min() != self.spec_max() || 1 < self.spec_min()),
    )]
    pub(crate) fn is_multiple(&self) -> bool {
        self.start_inclusive != self.end_inclusive || 1 < self.start_inclusive
    }

    #[verus_spec(ret =>
        ensures
            ret == (if self.spec_min() == self.spec_max() {
                Some(self.spec_min())
            } else {
                None
            }),
    )]
    pub(crate) fn num_values(&self) -> Option<usize> {
        self.is_fixed().then_some(self.start_inclusive)
    }

    #[verus_spec(ret => ensures ret == (current < self.spec_max()))]
    pub(crate) fn accepts_more(&self, current: usize) -> bool {
        current < self.end_inclusive
    }
}

// Specifications of std traits implemented below: these impls exist only for Verus, so the module
// is excluded from normal builds.
#[cfg(verus_keep_ghost)]
mod spec_impls {
    use super::*;

    verus! {

    // `RangeBounds` specification (vstd's `ExRangeBounds` contract: `start_bound()` returns
    // `spec_start_bound()`, `end_bound()` returns `spec_end_bound()`).
    impl vstd::std_specs::range::RangeBoundsSpecImpl<usize> for ValueRange {
        open spec fn spec_start_bound(&self) -> std::ops::Bound<&usize> {
            std::ops::Bound::Included(&self.spec_min())
        }

        open spec fn spec_end_bound(&self) -> std::ops::Bound<&usize> {
            std::ops::Bound::Included(&self.spec_max())
        }
    }

    // `From` specification (vstd's `ExFrom` contract: `from(v)` returns `from_spec(v)`), one impl
    // per verified `From` impl. (`From<Range<usize>>` and `From<RangeInclusive<usize>>` are not
    // verified; their contracts are in `trusted.rs`.)
    impl vstd::std_specs::convert::FromSpecImpl<usize> for ValueRange {
        open spec fn obeys_from_spec() -> bool {
            true
        }

        open spec fn from_spec(v: usize) -> Self {
            Self::spec_raw(v, v)
        }
    }

    impl vstd::std_specs::convert::FromSpecImpl<std::ops::RangeFull> for ValueRange {
        open spec fn obeys_from_spec() -> bool {
            true
        }

        open spec fn from_spec(v: std::ops::RangeFull) -> Self {
            Self::spec_raw(0, usize::MAX)
        }
    }

    impl vstd::std_specs::convert::FromSpecImpl<std::ops::RangeFrom<usize>> for ValueRange {
        open spec fn obeys_from_spec() -> bool {
            true
        }

        open spec fn from_spec(v: std::ops::RangeFrom<usize>) -> Self {
            Self::spec_raw(v.start, usize::MAX)
        }
    }

    impl vstd::std_specs::convert::FromSpecImpl<std::ops::RangeTo<usize>> for ValueRange {
        open spec fn obeys_from_spec() -> bool {
            true
        }

        open spec fn from_spec(v: std::ops::RangeTo<usize>) -> Self {
            Self::spec_raw(0, Self::spec_exclusive_end(v.end))
        }
    }

    impl vstd::std_specs::convert::FromSpecImpl<std::ops::RangeToInclusive<usize>> for ValueRange {
        open spec fn obeys_from_spec() -> bool {
            true
        }

        open spec fn from_spec(v: std::ops::RangeToInclusive<usize>) -> Self {
            Self::spec_raw(0, v.end)
        }
    }

    } // verus!
}

#[verus_verify]
impl std::ops::RangeBounds<usize> for ValueRange {
    fn start_bound(&self) -> std::ops::Bound<&usize> {
        std::ops::Bound::Included(&self.start_inclusive)
    }

    fn end_bound(&self) -> std::ops::Bound<&usize> {
        std::ops::Bound::Included(&self.end_inclusive)
    }
}

#[verus_verify]
impl Default for ValueRange {
    // vstd's `Default::default` contract has no postcondition; this impl adds one.
    #[verus_spec(ret => ensures ret == Self::spec_raw(1, 1))]
    fn default() -> Self {
        Self::SINGLE
    }
}

#[verus_verify]
impl From<usize> for ValueRange {
    fn from(fixed: usize) -> Self {
        (fixed..=fixed).into()
    }
}

impl From<std::ops::Range<usize>> for ValueRange {
    fn from(range: std::ops::Range<usize>) -> Self {
        let start_inclusive = range.start;
        let end_inclusive = range.end.saturating_sub(1);
        Self::raw(start_inclusive, end_inclusive)
    }
}

#[verus_verify]
impl From<std::ops::RangeFull> for ValueRange {
    fn from(_: std::ops::RangeFull) -> Self {
        Self::FULL
    }
}

#[verus_verify]
impl From<std::ops::RangeFrom<usize>> for ValueRange {
    fn from(range: std::ops::RangeFrom<usize>) -> Self {
        let start_inclusive = range.start;
        let end_inclusive = usize::MAX;
        Self::raw(start_inclusive, end_inclusive)
    }
}

#[verus_verify]
impl From<std::ops::RangeTo<usize>> for ValueRange {
    fn from(range: std::ops::RangeTo<usize>) -> Self {
        let start_inclusive = 0;
        let end_inclusive = range.end.saturating_sub(1);
        Self::raw(start_inclusive, end_inclusive)
    }
}

impl From<std::ops::RangeInclusive<usize>> for ValueRange {
    fn from(range: std::ops::RangeInclusive<usize>) -> Self {
        let start_inclusive = *range.start();
        let end_inclusive = *range.end();
        Self::raw(start_inclusive, end_inclusive)
    }
}

#[verus_verify]
impl From<std::ops::RangeToInclusive<usize>> for ValueRange {
    fn from(range: std::ops::RangeToInclusive<usize>) -> Self {
        let start_inclusive = 0;
        let end_inclusive = range.end;
        Self::raw(start_inclusive, end_inclusive)
    }
}

impl std::fmt::Display for ValueRange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        ok!(self.start_inclusive.fmt(f));
        if self.is_fixed() {
        } else if self.end_inclusive == usize::MAX {
            ok!("..".fmt(f));
        } else {
            ok!("..=".fmt(f));
            ok!(self.end_inclusive.fmt(f));
        }
        Ok(())
    }
}

impl std::fmt::Debug for ValueRange {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self}")
    }
}

#[cfg(test)]
mod test {
    use super::*;

    use std::ops::RangeBounds;

    #[test]
    fn from_fixed() {
        let range: ValueRange = 5.into();
        assert_eq!(range.start_bound(), std::ops::Bound::Included(&5));
        assert_eq!(range.end_bound(), std::ops::Bound::Included(&5));
        assert!(range.is_fixed());
        assert!(range.is_multiple());
        assert_eq!(range.num_values(), Some(5));
        assert!(range.takes_values());
    }

    #[test]
    fn from_fixed_empty() {
        let range: ValueRange = 0.into();
        assert_eq!(range.start_bound(), std::ops::Bound::Included(&0));
        assert_eq!(range.end_bound(), std::ops::Bound::Included(&0));
        assert!(range.is_fixed());
        assert!(!range.is_multiple());
        assert_eq!(range.num_values(), Some(0));
        assert!(!range.takes_values());
    }

    #[test]
    fn from_range() {
        let range: ValueRange = (5..10).into();
        assert_eq!(range.start_bound(), std::ops::Bound::Included(&5));
        assert_eq!(range.end_bound(), std::ops::Bound::Included(&9));
        assert!(!range.is_fixed());
        assert!(range.is_multiple());
        assert_eq!(range.num_values(), None);
        assert!(range.takes_values());
    }

    #[test]
    fn from_range_inclusive() {
        let range: ValueRange = (5..=10).into();
        assert_eq!(range.start_bound(), std::ops::Bound::Included(&5));
        assert_eq!(range.end_bound(), std::ops::Bound::Included(&10));
        assert!(!range.is_fixed());
        assert!(range.is_multiple());
        assert_eq!(range.num_values(), None);
        assert!(range.takes_values());
    }

    #[test]
    fn from_range_full() {
        let range: ValueRange = (..).into();
        assert_eq!(range.start_bound(), std::ops::Bound::Included(&0));
        assert_eq!(range.end_bound(), std::ops::Bound::Included(&usize::MAX));
        assert!(!range.is_fixed());
        assert!(range.is_multiple());
        assert_eq!(range.num_values(), None);
        assert!(range.takes_values());
    }

    #[test]
    fn from_range_from() {
        let range: ValueRange = (5..).into();
        assert_eq!(range.start_bound(), std::ops::Bound::Included(&5));
        assert_eq!(range.end_bound(), std::ops::Bound::Included(&usize::MAX));
        assert!(!range.is_fixed());
        assert!(range.is_multiple());
        assert_eq!(range.num_values(), None);
        assert!(range.takes_values());
    }

    #[test]
    fn from_range_to() {
        let range: ValueRange = (..10).into();
        assert_eq!(range.start_bound(), std::ops::Bound::Included(&0));
        assert_eq!(range.end_bound(), std::ops::Bound::Included(&9));
        assert!(!range.is_fixed());
        assert!(range.is_multiple());
        assert_eq!(range.num_values(), None);
        assert!(range.takes_values());
    }

    #[test]
    fn from_range_to_inclusive() {
        let range: ValueRange = (..=10).into();
        assert_eq!(range.start_bound(), std::ops::Bound::Included(&0));
        assert_eq!(range.end_bound(), std::ops::Bound::Included(&10));
        assert!(!range.is_fixed());
        assert!(range.is_multiple());
        assert_eq!(range.num_values(), None);
        assert!(range.takes_values());
    }
}
