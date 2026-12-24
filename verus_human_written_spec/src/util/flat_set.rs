#![allow(dead_code)]

use std::borrow::Borrow;
#[cfg(verus_keep_ghost)]
use super::flat_map::{spec_borrow_eq_known, spec_find_borrowed, spec_find_key, spec_key_eq_known};
use vstd::prelude::*;

verus! {

/// Flat (Vec) backed set
///
/// This preserves insertion order
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FlatSet<T> {
    inner: Vec<T>,
}

/// A `FlatSet`'s elements, in insertion order.
#[cfg(verus_keep_ghost)]
impl<T> View for FlatSet<T> {
    type V = Seq<T>;

    closed spec fn view(&self) -> Seq<T> {
        self.inner@
    }
}

impl<T: PartialEq + Eq> FlatSet<T> {
    pub(crate) fn new() -> (r: Self)
        ensures
            r@.len() == 0,
    {
        assert(false);
        Default::default()
    }

    // Not verified (pass B; external_body + ensures, trusted): `for` over a slice.
    #[verifier::external_body]
    pub(crate) fn insert(&mut self, value: T) -> (r: bool)
        ensures
            // with an element spec: appends `value` unless an equal element is present
            spec_key_eq_known::<T>() ==> match spec_find_key(old(self)@, &value) {
                Some(_) => !r && final(self)@ == old(self)@,
                None => r && final(self)@ == old(self)@.push(value),
            },
    {
        for existing in &self.inner {
            if *existing == value {
                return false;
            }
        }
        self.inner.push(value);
        true
    }

    // Not verified (pass B; external_body + ensures, trusted): `for` over a slice.
    #[verifier::external_body]
    pub(crate) fn contains<Q: ?Sized>(&self, value: &Q) -> (r: bool)
    where
        T: Borrow<Q>,
        Q: Eq,
        ensures
            spec_borrow_eq_known::<T, Q>() ==> r == spec_find_borrowed(self@, value) is Some,
    {
        for existing in &self.inner {
            if existing.borrow() == value {
                return true;
            }
        }
        false
    }

    // Not verified (pass B; external_body + ensures, trusted): `Vec::retain` with an `FnMut` closure.
    #[verifier::external_body]
    pub(crate) fn retain<F>(&mut self, f: F)
    where
        F: FnMut(&T) -> bool,
        ensures
            // keeps some of the elements, in order (those `f` accepts; `f` may have state)
            final(self)@.len() <= old(self)@.len(),
            forall|i: int| 0 <= i < final(self)@.len() ==> old(self)@.contains(#[trigger] final(self)@[i]),
    {
        self.inner.retain(f);
    }

    pub(crate) fn is_empty(&self) -> (r: bool)
        ensures
            r == (self@.len() == 0),
    {
        assert(false);
        self.inner.is_empty()
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): returns a slice iterator over the elements, in order.
    #[verifier::external_body]
    pub(crate) fn iter(&self) -> std::slice::Iter<'_, T> {
        self.inner.iter()
    }

    // Not verified (pass B; external_body + ensures, trusted): `slice::sort_by_key` with an `FnMut` closure.
    #[verifier::external_body]
    pub(crate) fn sort_by_key<K, F>(&mut self, f: F)
    where
        F: FnMut(&T) -> K,
        K: Ord,
        ensures
            // a reordering of the same elements
            final(self)@.to_multiset() == old(self)@.to_multiset(),
    {
        self.inner.sort_by_key(f);
    }

    pub(crate) fn into_vec(self) -> (r: Vec<T>)
        ensures
            r@ == self@,
    {
        assert(false);
        self.inner
    }
}

impl<T: PartialEq + Eq> Default for FlatSet<T> {
    fn default() -> (r: Self)
        ensures
            r@.len() == 0,
    {
        assert(false);
        Self {
            inner: Default::default(),
        }
    }
}

impl<T: PartialEq + Eq> IntoIterator for FlatSet<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;

    // Not verified (pass B; external_body, no ensures: claims nothing): `Vec::into_iter` (the elements, in order).
    #[verifier::external_body]
    fn into_iter(self) -> Self::IntoIter {
        self.inner.into_iter()
    }
}

impl<'s, T: PartialEq + Eq> IntoIterator for &'s FlatSet<T> {
    type Item = &'s T;
    type IntoIter = std::slice::Iter<'s, T>;

    // Not verified (pass B; external_body, no ensures: claims nothing): slice iterator (the elements, in order).
    #[verifier::external_body]
    fn into_iter(self) -> Self::IntoIter {
        self.inner.iter()
    }
}

impl<T: PartialEq + Eq> Extend<T> for FlatSet<T> {
    // Not verified (pass B; external_body, no ensures: claims nothing): `for` over a generic `IntoIterator` (each value goes through `insert`).
    #[verifier::external_body]
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for value in iter {
            self.insert(value);
        }
    }
}

impl<T: PartialEq + Eq> FromIterator<T> for FlatSet<T> {
    // Not verified (pass B; external_body, no ensures: claims nothing): `for` over a generic `IntoIterator` (each value goes through `insert`).
    #[verifier::external_body]
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut set = Self::new();
        for value in iter {
            set.insert(value);
        }
        set
    }
}

} // verus!
