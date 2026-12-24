use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::convert::FromSpecImpl;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::range::RangeBoundsSpecImpl;

verus! {

/// Ghost view of [`ValueRange`]: the inclusive bounds on the number of values.
#[cfg(verus_keep_ghost)]
pub struct ValueRangeView {
    pub start: usize,
    pub end: usize,
}

#[cfg(verus_keep_ghost)]
impl ValueRangeView {
    /// The range accepts at least one count (`start <= end`).
    ///
    /// Only enforced by `debug_assert!` in [`ValueRange::raw`]; release builds can
    /// construct ranges where this is false (e.g. `ValueRange::from(5..5)` = `{5, 4}`).
    pub open spec fn wf(self) -> bool {
        self.start <= self.end
    }
}

/// Values per occurrence for an argument
#[derive(Copy, Clone, PartialEq, Eq, Hash)]
pub struct ValueRange {
    start_inclusive: usize,
    end_inclusive: usize,
}

#[cfg(verus_keep_ghost)]
impl View for ValueRange {
    type V = ValueRangeView;

    closed spec fn view(&self) -> ValueRangeView {
        ValueRangeView { start: self.start_inclusive, end: self.end_inclusive }
    }
}

impl ValueRange {
    /// Nor argument values, or a flag
    pub closed const EMPTY: Self = Self {
        start_inclusive: 0,
        end_inclusive: 0,
    };

    /// A single argument value, the most common case for options
    pub closed const SINGLE: Self = Self {
        start_inclusive: 1,
        end_inclusive: 1,
    };

    #[cfg(debug_assertions)]
    pub(crate) closed const OPTIONAL: Self = Self {
        start_inclusive: 0,
        end_inclusive: 1,
    };

    pub(crate) closed const FULL: Self = Self {
        start_inclusive: 0,
        end_inclusive: usize::MAX,
    };

    /// `EMPTY` takes no values (`{0, 0}`); `SINGLE` takes exactly one (`{1, 1}`).
    /// The consts are `closed`: outside this module, `broadcast use` this lemma to see them.
    #[cfg(verus_keep_ghost)]
    pub broadcast proof fn lemma_consts()
        ensures
            #[trigger] Self::EMPTY@ == (ValueRangeView { start: 0, end: 0 }),
            #[trigger] Self::SINGLE@ == (ValueRangeView { start: 1, end: 1 }),
    {
        assert(false);
    }

    /// `FULL` takes any number of values (`{0, usize::MAX}`).
    #[cfg(verus_keep_ghost)]
    pub(crate) broadcast proof fn lemma_full()
        ensures
            #[trigger] Self::FULL@ == (ValueRangeView { start: 0, end: usize::MAX }),
    {
        assert(false);
    }

    /// `OPTIONAL` takes zero or one value (`{0, 1}`).
    #[cfg(all(verus_keep_ghost, debug_assertions))]
    pub(crate) broadcast proof fn lemma_optional()
        ensures
            #[trigger] Self::OPTIONAL@ == (ValueRangeView { start: 0, end: 1 }),
    {
        assert(false);
    }

    /// Spec-level constructor from a view; lets the open `from_spec` functions below
    /// name a `ValueRange` without touching the private fields.
    #[cfg(verus_keep_ghost)]
    pub closed spec fn from_view(v: ValueRangeView) -> Self {
        Self { start_inclusive: v.start, end_inclusive: v.end }
    }

    /// `from_view(v)@ == v`; bring into scope with `broadcast use ValueRange::lemma_from_view`.
    #[cfg(verus_keep_ghost)]
    pub broadcast proof fn lemma_from_view(v: ValueRangeView)
        ensures
            #[trigger] Self::from_view(v)@ == v,
    {
        assert(false);
    }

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
    pub fn new(range: impl Into<Self>) -> (r: Self)
        ensures
            // exactly the conversion the argument's `Into<ValueRange>` performs
            call_ensures(Into::<Self>::into, (range,), r),
    {
        assert(false);
        range.into()
    }

    pub(crate) fn raw(start_inclusive: usize, end_inclusive: usize) -> (r: Self)
        requires
            start_inclusive <= end_inclusive,
        ensures
            r@ == (ValueRangeView { start: start_inclusive, end: end_inclusive }),
    {
        assert(false);
        debug_assert!(start_inclusive <= end_inclusive);
        Self {
            start_inclusive,
            end_inclusive,
        }
    }

    /// Fewest number of values the argument accepts
    pub fn min_values(&self) -> (r: usize)
        ensures
            r == self@.start,
    {
        assert(false);
        self.start_inclusive
    }

    /// Most number of values the argument accepts
    pub fn max_values(&self) -> (r: usize)
        ensures
            r == self@.end,
    {
        assert(false);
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
    pub fn takes_values(&self) -> (r: bool)
        ensures
            // at least one value can be taken
            r <==> self@.end >= 1,
    {
        assert(false);
        self.end_inclusive != 0
    }

    pub(crate) fn is_unbounded(&self) -> (r: bool)
        ensures
            // no upper limit on the number of values
            r <==> self@.end == usize::MAX,
    {
        assert(false);
        self.end_inclusive == usize::MAX
    }

    pub(crate) fn is_fixed(&self) -> (r: bool)
        ensures
            // exactly one count is accepted
            r <==> self@.start == self@.end,
    {
        assert(false);
        self.start_inclusive == self.end_inclusive
    }

    pub(crate) fn is_multiple(&self) -> (r: bool)
        ensures
            // not multiple iff the range is exactly {0} or exactly {1}
            !r <==> (self@.start == self@.end && self@.start <= 1),
    {
        assert(false);
        self.start_inclusive != self.end_inclusive || 1 < self.start_inclusive
    }

    pub(crate) fn num_values(&self) -> (r: Option<usize>)
        ensures
            // the count, when it is fixed
            r is Some <==> self@.start == self@.end,
            r is Some ==> r->Some_0 == self@.start,
    {
        assert(false);
        self.is_fixed().then_some(self.start_inclusive)
    }

    pub(crate) fn accepts_more(&self, current: usize) -> (r: bool)
        ensures
            // having seen `current` values, one more is still within the maximum
            r <==> current + 1 <= self@.end,
    {
        assert(false);
        current < self.end_inclusive
    }
}

/// Both bounds are inclusive: `start_bound` is `Included(min)`, `end_bound` is `Included(max)`.
/// (vstd's `RangeBounds` spec makes `start_bound`/`end_bound` return these.)
#[cfg(verus_keep_ghost)]
impl RangeBoundsSpecImpl<usize> for ValueRange {
    open spec fn spec_start_bound(&self) -> std::ops::Bound<&usize> {
        std::ops::Bound::Included(&self@.start)
    }

    open spec fn spec_end_bound(&self) -> std::ops::Bound<&usize> {
        std::ops::Bound::Included(&self@.end)
    }
}

impl std::ops::RangeBounds<usize> for ValueRange {
    fn start_bound(&self) -> std::ops::Bound<&usize> {
        assert(false);
        std::ops::Bound::Included(&self.start_inclusive)
    }

    fn end_bound(&self) -> std::ops::Bound<&usize> {
        assert(false);
        std::ops::Bound::Included(&self.end_inclusive)
    }
}

impl Default for ValueRange {
    fn default() -> (r: Self)
        ensures
            // a single value
            r@ == (ValueRangeView { start: 1, end: 1 }),
    {
        assert(false);
        Self::SINGLE
    }
}

// Each `From` impl gets its spec from vstd's `From` contract
// (`obeys_from_spec() ==> ret == from_spec(v)`), filled in by a `FromSpecImpl`.
// `Into::into` / `ValueRange::new` inherit it through `call_ensures`.

/// `n` → exactly `n` values.
#[cfg(verus_keep_ghost)]
impl FromSpecImpl<usize> for ValueRange {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(fixed: usize) -> Self {
        Self::from_view(ValueRangeView { start: fixed, end: fixed })
    }
}

impl From<usize> for ValueRange {
    fn from(fixed: usize) -> Self {
        assert(false);
        (fixed..=fixed).into()
    }
}

/// `start..end` → `start` up to `end - 1` values (exclusive end); `..0` keeps `end` at 0.
#[cfg(verus_keep_ghost)]
impl FromSpecImpl<std::ops::Range<usize>> for ValueRange {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(range: std::ops::Range<usize>) -> Self {
        Self::from_view(
            ValueRangeView {
                start: range.start,
                end: if range.end == 0 { 0 } else { (range.end - 1) as usize },
            },
        )
    }
}

impl From<std::ops::Range<usize>> for ValueRange {
    // Not verified (pass B; external_body, ensures via `FromSpecImpl` above, trusted): trait impl that can panic
    // (`raw`'s debug_assert, e.g. `5..5`) and can't take `requires`; when it returns, the result is `from_spec`.
    #[verifier::external_body]
    fn from(range: std::ops::Range<usize>) -> Self {
        let start_inclusive = range.start;
        let end_inclusive = range.end.saturating_sub(1);
        Self::raw(start_inclusive, end_inclusive)
    }
}

/// `..` → any number of values.
#[cfg(verus_keep_ghost)]
impl FromSpecImpl<std::ops::RangeFull> for ValueRange {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(range: std::ops::RangeFull) -> Self {
        Self::from_view(ValueRangeView { start: 0, end: usize::MAX })
    }
}

impl From<std::ops::RangeFull> for ValueRange {
    fn from(_: std::ops::RangeFull) -> Self {
        assert(false);
        Self::FULL
    }
}

/// `start..` → at least `start` values, no upper limit.
#[cfg(verus_keep_ghost)]
impl FromSpecImpl<std::ops::RangeFrom<usize>> for ValueRange {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(range: std::ops::RangeFrom<usize>) -> Self {
        Self::from_view(ValueRangeView { start: range.start, end: usize::MAX })
    }
}

impl From<std::ops::RangeFrom<usize>> for ValueRange {
    fn from(range: std::ops::RangeFrom<usize>) -> Self {
        assert(false);
        let start_inclusive = range.start;
        let end_inclusive = usize::MAX;
        Self::raw(start_inclusive, end_inclusive)
    }
}

/// `..end` → up to `end - 1` values (exclusive end); `..0` keeps `end` at 0.
#[cfg(verus_keep_ghost)]
impl FromSpecImpl<std::ops::RangeTo<usize>> for ValueRange {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(range: std::ops::RangeTo<usize>) -> Self {
        Self::from_view(
            ValueRangeView {
                start: 0,
                end: if range.end == 0 { 0 } else { (range.end - 1) as usize },
            },
        )
    }
}

impl From<std::ops::RangeTo<usize>> for ValueRange {
    fn from(range: std::ops::RangeTo<usize>) -> Self {
        assert(false);
        let start_inclusive = 0;
        let end_inclusive = range.end.saturating_sub(1);
        Self::raw(start_inclusive, end_inclusive)
    }
}

/// `start..=end` → `start` up to `end` values.
#[cfg(verus_keep_ghost)]
impl FromSpecImpl<std::ops::RangeInclusive<usize>> for ValueRange {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(range: std::ops::RangeInclusive<usize>) -> Self {
        Self::from_view(ValueRangeView { start: range@.start, end: range@.end })
    }
}

impl From<std::ops::RangeInclusive<usize>> for ValueRange {
    // Not verified (pass B; external_body, ensures via `FromSpecImpl` above, trusted): trait impl that can panic
    // (`raw`'s debug_assert, e.g. `5..=4`) and can't take `requires`; when it returns, the result is `from_spec`.
    #[verifier::external_body]
    fn from(range: std::ops::RangeInclusive<usize>) -> Self {
        let start_inclusive = *range.start();
        let end_inclusive = *range.end();
        Self::raw(start_inclusive, end_inclusive)
    }
}

/// `..=end` → up to `end` values.
#[cfg(verus_keep_ghost)]
impl FromSpecImpl<std::ops::RangeToInclusive<usize>> for ValueRange {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(range: std::ops::RangeToInclusive<usize>) -> Self {
        Self::from_view(ValueRangeView { start: 0, end: range.end })
    }
}

impl From<std::ops::RangeToInclusive<usize>> for ValueRange {
    fn from(range: std::ops::RangeToInclusive<usize>) -> Self {
        assert(false);
        let start_inclusive = 0;
        let end_inclusive = range.end;
        Self::raw(start_inclusive, end_inclusive)
    }
}

} // verus!

verus! {

impl std::fmt::Display for ValueRange {
    // Not verified (pass B; external_body, no ensures: claims nothing): trait impl: formats through `fmt::Formatter` (formatter output is not modelled).
    #[verifier::external_body]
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
    // Not verified (pass B; external_body, no ensures: claims nothing): trait impl: formats through `fmt::Formatter` (formatter output is not modelled).
    #[verifier::external_body]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self}")
    }
}

} // verus!

/// Spec sanity checks for `ValueRange` clients (not part of the default verification run).
///
/// Run with `RUSTFLAGS="--cfg verus_client_tests" cargo verus focus --no-default-features --features std`.
/// Expected: `client_examples` verifies; `client_must_fail` reports exactly one failed assertion.
#[cfg(all(verus_keep_ghost, verus_client_tests))]
mod verus_client_tests {
    use super::*;

    verus! {

    fn client_examples() {
        broadcast use ValueRange::lemma_from_view;

        let a = ValueRange::new(5usize..10usize);
        assert(a@ == ValueRangeView { start: 5, end: 9 });
        let b = ValueRange::new(7usize);
        assert(b@ == ValueRangeView { start: 7, end: 7 });
        let c = ValueRange::new(..=3usize);
        assert(c@ == ValueRangeView { start: 0, end: 3 });
        let e = ValueRange::new(0usize..0usize);  // no panic: the empty range {0, 0}
        assert(e@ == ValueRangeView { start: 0, end: 0 });
        let f = ValueRange::new(..);
        assert(f@ == ValueRangeView { start: 0, end: usize::MAX });
        let d = ValueRange::default();
        assert(d@ == ValueRangeView { start: 1, end: 1 });
    }

    fn client_consts() {
        broadcast use ValueRange::lemma_consts, ValueRange::lemma_full;

        let e = ValueRange::EMPTY;
        assert(e@ == ValueRangeView { start: 0, end: 0 });
        let s = ValueRange::SINGLE;
        assert(s@ == ValueRangeView { start: 1, end: 1 });
        let f = ValueRange::FULL;
        assert(f@ == ValueRangeView { start: 0, end: usize::MAX });
    }

    fn client_must_fail() {
        broadcast use ValueRange::lemma_from_view;

        let a = ValueRange::new(5usize..10usize);
        assert(a@.end == 10);  // must fail: `5..10` has an exclusive end, so `end == 9`
    }

    } // verus!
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
