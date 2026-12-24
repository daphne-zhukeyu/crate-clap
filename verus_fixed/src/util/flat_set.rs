#![allow(dead_code)]

use std::borrow::Borrow;

#[cfg(verus_keep_ghost)]
use super::flat_map::{spec_borrows_eq_to, spec_eq_to, spec_none_is};
#[allow(unused_imports)]
use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::borrow::BorrowSpec;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::cmp::PartialEqSpec;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::iter::IteratorSpec;

/// Flat (Vec) backed set
///
/// This preserves insertion order
#[verus_verify]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FlatSet<T> {
    inner: Vec<T>,
}

verus! {

impl<T> FlatSet<T> {
    /// Spec: the elements, in insertion order.
    pub closed spec fn spec_elems(&self) -> Seq<T> {
        self.inner@
    }
}

} // verus!

#[verus_verify]
impl<T: PartialEq + Eq> FlatSet<T> {
    #[verus_spec(ret => ensures ret.spec_elems() == Seq::<T>::empty())]
    pub(crate) fn new() -> Self {
        Default::default()
    }

    #[verus_spec(ret =>
        ensures
            T::obeys_eq_spec() ==> {
                &&& ret == spec_none_is(old(self).spec_elems(), spec_eq_to(value))
                &&& final(self).spec_elems() == if ret {
                    old(self).spec_elems().push(value)
                } else {
                    old(self).spec_elems()
                }
            },
    )]
    pub(crate) fn insert(&mut self, value: T) -> bool {
        #[cfg_attr(verus_keep_ghost, verus_spec(it =>
            invariant
                *self == *old(self),
                IteratorSpec::remaining(&it.snapshot@).len() == self.inner@.len(),
                forall|j: int| 0 <= j < self.inner@.len() ==>
                    *(#[trigger] IteratorSpec::remaining(&it.snapshot@)[j]) == self.inner@[j],
                T::obeys_eq_spec() ==> forall|j: int| 0 <= j < it.index@ ==>
                    !spec_eq_to(value)(#[trigger] self.inner@[j]),
        ))]
        for existing in &self.inner {
            if *existing == value {
                return false;
            }
        }
        self.inner.push(value);
        true
    }

    #[verus_spec(ret =>
        ensures
            T::obeys_borrow_spec() && Q::obeys_eq_spec() ==>
                ret == !spec_none_is(self.spec_elems(), spec_borrows_eq_to::<T, Q>(value)),
    )]
    pub(crate) fn contains<Q: ?Sized>(&self, value: &Q) -> bool
    where
        T: Borrow<Q>,
        Q: Eq,
    {
        #[cfg_attr(verus_keep_ghost, verus_spec(it =>
            invariant
                IteratorSpec::remaining(&it.snapshot@).len() == self.inner@.len(),
                forall|j: int| 0 <= j < self.inner@.len() ==>
                    *(#[trigger] IteratorSpec::remaining(&it.snapshot@)[j]) == self.inner@[j],
                T::obeys_borrow_spec() && Q::obeys_eq_spec() ==> forall|j: int| 0 <= j < it.index@ ==>
                    !spec_borrows_eq_to::<T, Q>(value)(#[trigger] self.inner@[j]),
        ))]
        for existing in &self.inner {
            if existing.borrow() == value {
                return true;
            }
        }
        false
    }

    #[verus_spec(
        requires
            forall|x: &T| #[trigger] call_requires(f, (x,)),
        ensures
            crate::trusted::spec_retained(old(self).spec_elems(), f, final(self).spec_elems()),
    )]
    pub(crate) fn retain<F>(&mut self, f: F)
    where
        F: FnMut(&T) -> bool,
    {
        self.inner.retain(f);
    }

    #[verus_spec(ret => ensures ret == (self.spec_elems().len() == 0))]
    pub(crate) fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    pub(crate) fn iter(&self) -> std::slice::Iter<'_, T> {
        self.inner.iter()
    }
}

#[verus_verify]
impl<T: PartialEq + Eq> FlatSet<T> {
    #[verus_spec(
        requires
            forall|i: int| 0 <= i < old(self).spec_elems().len() ==> call_requires(f, (#[trigger] &old(self).spec_elems()[i],)),
            // std may panic if the keys' `Ord` is not a total order, or if `f` is not deterministic
            vstd::laws_cmp::obeys_cmp::<K>(),
            vstd::std_specs::slice::key_fn_deterministic_on(f, old(self).spec_elems()),
        ensures
            // a reordering, by key
            final(self).spec_elems().len() == old(self).spec_elems().len(),
            final(self).spec_elems().to_multiset() == old(self).spec_elems().to_multiset(),
            <K as vstd::std_specs::cmp::OrdSpec>::obeys_cmp_spec() ==>
                vstd::std_specs::slice::sorted_by_le(final(self).spec_elems(), |a: T, b: T| vstd::std_specs::slice::key_le(f, a, b)),
    )]
    pub(crate) fn sort_by_key<K, F>(&mut self, f: F)
    where
        F: FnMut(&T) -> K,
        K: Ord,
    {
        self.inner.sort_by_key(f);
    }
}

#[verus_verify]
impl<T: PartialEq + Eq> FlatSet<T> {
    #[verus_spec(ret => ensures ret@ == self.spec_elems())]
    pub(crate) fn into_vec(self) -> Vec<T> {
        self.inner
    }
}

#[verus_verify]
impl<T: PartialEq + Eq> Default for FlatSet<T> {
    #[verus_spec(ret => ensures ret.spec_elems() == Seq::<T>::empty())]
    fn default() -> Self {
        Self {
            inner: Default::default(),
        }
    }
}

impl<T: PartialEq + Eq> IntoIterator for FlatSet<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    fn into_iter(self) -> Self::IntoIter {
        self.inner.into_iter()
    }
}

impl<'s, T: PartialEq + Eq> IntoIterator for &'s FlatSet<T> {
    type Item = &'s T;
    type IntoIter = std::slice::Iter<'s, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.inner.iter()
    }
}

impl<T: PartialEq + Eq> Extend<T> for FlatSet<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for value in iter {
            self.insert(value);
        }
    }
}

impl<T: PartialEq + Eq> FromIterator<T> for FlatSet<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut set = Self::new();
        for value in iter {
            set.insert(value);
        }
        set
    }
}
