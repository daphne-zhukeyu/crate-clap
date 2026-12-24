#![allow(dead_code)]

use std::borrow::Borrow;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::borrow::BorrowSpec;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::cmp::PartialEqSpec;
use vstd::prelude::*;

verus! {

/// Flat (Vec) backed map
///
/// This preserves insertion order
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FlatMap<K, V> {
    keys: Vec<K>,
    values: Vec<V>,
}

/// A `FlatMap`'s contents: its keys and values, in insertion order (`keys[i]` maps to `values[i]`).
#[cfg(verus_keep_ghost)]
#[allow(unreachable_pub)]
pub struct FlatMapView<K, V> {
    pub keys: Seq<K>,
    pub values: Seq<V>,
}

#[cfg(verus_keep_ghost)]
impl<K, V> View for FlatMap<K, V> {
    type V = FlatMapView<K, V>;

    closed spec fn view(&self) -> FlatMapView<K, V> {
        FlatMapView { keys: self.keys@, values: self.values@ }
    }
}

#[cfg(verus_keep_ghost)]
impl<K, V> FlatMapView<K, V> {
    /// Every key has a value (the two `Vec`s have the same length). Every method keeps this.
    pub open spec fn wf(self) -> bool {
        self.keys.len() == self.values.len()
    }
}

/// The first index `i` of `s` where `p(s[i])` holds, if any.
#[cfg(verus_keep_ghost)]
pub(crate) open spec fn spec_first_index<T>(s: Seq<T>, p: spec_fn(T) -> bool) -> Option<int> {
    if exists|i: int| 0 <= i < s.len() && #[trigger] p(s[i]) {
        Some(choose|i: int| 0 <= i < s.len() && #[trigger] p(s[i]) && forall|j: int| 0 <= j < i ==> !#[trigger] p(s[j]))
    } else {
        None
    }
}

/// The index of the first key equal to `key` (`==` on `K`), if any.
#[cfg(verus_keep_ghost)]
pub(crate) open spec fn spec_find_key<K: PartialEq>(keys: Seq<K>, key: &K) -> Option<int> {
    spec_first_index(keys, |k: K| k.eq_spec(key))
}

/// The index of the first key whose borrowed form equals `q`, if any.
#[cfg(verus_keep_ghost)]
pub(crate) open spec fn spec_find_borrowed<K: Borrow<Q>, Q: ?Sized + PartialEq>(keys: Seq<K>, q: &Q) -> Option<int> {
    spec_first_index(keys, |k: K| k.borrow_spec().eq_spec(q))
}

/// `==` on `K` has a spec (true for `Id`, `Str`, `OsStr`, `str`, ...).
#[cfg(verus_keep_ghost)]
pub(crate) open spec fn spec_key_eq_known<K: PartialEq>() -> bool {
    K::obeys_eq_spec()
}

/// `K::borrow()` and `==` on `Q` have specs.
#[cfg(verus_keep_ghost)]
pub(crate) open spec fn spec_borrow_eq_known<K: Borrow<Q>, Q: ?Sized + PartialEq>() -> bool {
    K::obeys_borrow_spec() && Q::obeys_eq_spec()
}

impl<K: PartialEq + Eq, V> FlatMap<K, V> {
    pub(crate) fn new() -> (r: Self)
        ensures
            r@.keys.len() == 0,
            r@.values.len() == 0,
    {
        assert(false);
        Default::default()
    }

    // Not verified (pass B; external_body + ensures, trusted): `for` over `iter().enumerate()`, `mem::swap` on a `Vec` slot.
    #[verifier::external_body]
    pub(crate) fn insert(&mut self, key: K, mut value: V) -> (r: Option<V>)
        requires
            old(self)@.wf(),
        ensures
            final(self)@.wf(),
            // with a key spec: replaces the value of the first equal key (returning the old value),
            // or appends the pair
            spec_key_eq_known::<K>() ==> match spec_find_key(old(self)@.keys, &key) {
                Some(i) => {
                    &&& r == Some(old(self)@.values[i])
                    &&& final(self)@.keys == old(self)@.keys
                    &&& final(self)@.values == old(self)@.values.update(i, value)
                },
                None => {
                    &&& r is None
                    &&& final(self)@.keys == old(self)@.keys.push(key)
                    &&& final(self)@.values == old(self)@.values.push(value)
                },
            },
    {
        for (index, existing) in self.keys.iter().enumerate() {
            if *existing == key {
                std::mem::swap(&mut self.values[index], &mut value);
                return Some(value);
            }
        }

        self.insert_unchecked(key, value);
        None
    }

    pub(crate) fn insert_unchecked(&mut self, key: K, value: V)
        ensures
            final(self)@.keys == old(self)@.keys.push(key),
            final(self)@.values == old(self)@.values.push(value),
    {
        assert(false);
        self.keys.push(key);
        self.values.push(value);
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): `for` over a generic `IntoIterator` (each pair is appended, like `insert_unchecked`).
    #[verifier::external_body]
    pub(crate) fn extend_unchecked(&mut self, iter: impl IntoIterator<Item = (K, V)>) {
        for (key, value) in iter {
            self.insert_unchecked(key, value);
        }
    }

    // Not verified (pass B; external_body + ensures, trusted): `for` over a slice.
    #[verifier::external_body]
    pub(crate) fn contains_key<Q: ?Sized>(&self, key: &Q) -> (r: bool)
    where
        K: Borrow<Q>,
        Q: Eq,
        ensures
            spec_borrow_eq_known::<K, Q>() ==> r == spec_find_borrowed(self@.keys, key) is Some,
    {
        for existing in &self.keys {
            if existing.borrow() == key {
                return true;
            }
        }
        false
    }

    // Not verified (pass B; external_body + ensures, trusted): `Option::map` with a closure.
    #[verifier::external_body]
    pub(crate) fn remove<Q: ?Sized>(&mut self, key: &Q) -> (r: Option<V>)
    where
        K: Borrow<Q>,
        Q: std::hash::Hash + Eq,
        requires
            old(self)@.wf(),
        ensures
            final(self)@.wf(),
            // with key specs: the first matching entry is removed and its value returned
            spec_borrow_eq_known::<K, Q>() ==> match spec_find_borrowed(old(self)@.keys, key) {
                Some(i) => {
                    &&& r == Some(old(self)@.values[i])
                    &&& final(self)@.keys == old(self)@.keys.remove(i)
                    &&& final(self)@.values == old(self)@.values.remove(i)
                },
                None => r is None && final(self)@ == old(self)@,
            },
    {
        self.remove_entry(key).map(|(_, v)| v)
    }

    // Not verified (pass B; external_body + ensures, trusted): `find_map` with a closure, `some!`.
    #[verifier::external_body]
    pub(crate) fn remove_entry<Q: ?Sized>(&mut self, key: &Q) -> (r: Option<(K, V)>)
    where
        K: Borrow<Q>,
        Q: std::hash::Hash + Eq,
        requires
            old(self)@.wf(),
        ensures
            final(self)@.wf(),
            // with key specs: the first matching entry is removed and returned
            spec_borrow_eq_known::<K, Q>() ==> match spec_find_borrowed(old(self)@.keys, key) {
                Some(i) => {
                    &&& r == Some((old(self)@.keys[i], old(self)@.values[i]))
                    &&& final(self)@.keys == old(self)@.keys.remove(i)
                    &&& final(self)@.values == old(self)@.values.remove(i)
                },
                None => r is None && final(self)@ == old(self)@,
            },
    {
        let index = some!(
            self.keys
                .iter()
                .enumerate()
                .find_map(|(i, k)| (k.borrow() == key).then_some(i))
        );
        let key = self.keys.remove(index);
        let value = self.values.remove(index);
        Some((key, value))
    }

    pub(crate) fn is_empty(&self) -> (r: bool)
        ensures
            r == (self@.keys.len() == 0),
    {
        assert(false);
        self.keys.is_empty()
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): returns an `Entry` holding `&mut self` (an occupied entry for the first equal key, else a vacant one).
    #[verifier::external_body]
    pub(crate) fn entry(&mut self, key: K) -> Entry<'_, K, V> {
        for (index, existing) in self.keys.iter().enumerate() {
            if *existing == key {
                return Entry::Occupied(OccupiedEntry { v: self, index });
            }
        }
        Entry::Vacant(VacantEntry { v: self, key })
    }

    // Not verified (pass B; external_body + ensures, trusted): `for` over `iter().enumerate()`.
    #[verifier::external_body]
    pub(crate) fn get<Q: ?Sized>(&self, k: &Q) -> (r: Option<&V>)
    where
        K: Borrow<Q>,
        Q: Eq,
        requires
            self@.wf(),
        ensures
            // with key specs: the value of the first matching key
            spec_borrow_eq_known::<K, Q>() ==> match spec_find_borrowed(self@.keys, k) {
                Some(i) => r == Some(&self@.values[i]),
                None => r is None,
            },
    {
        for (index, existing) in self.keys.iter().enumerate() {
            if existing.borrow() == k {
                return Some(&self.values[index]);
            }
        }
        None
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): returns `&mut` into the values `Vec` (the value of the first matching key).
    #[verifier::external_body]
    pub(crate) fn get_mut<Q: ?Sized>(&mut self, k: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
        Q: Eq,
    {
        for (index, existing) in self.keys.iter().enumerate() {
            if existing.borrow() == k {
                return Some(&mut self.values[index]);
            }
        }
        None
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): returns a slice iterator over the keys, in insertion order.
    #[verifier::external_body]
    pub(crate) fn keys(&self) -> std::slice::Iter<'_, K> {
        self.keys.iter()
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): returns a slice iterator over the values, in insertion order.
    #[verifier::external_body]
    pub(crate) fn values(&self) -> std::slice::Iter<'_, V> {
        self.values.iter()
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): returns a pair of slice iterators (keys and values in insertion order).
    #[verifier::external_body]
    pub(crate) fn iter(&self) -> Iter<'_, K, V> {
        Iter {
            keys: self.keys.iter(),
            values: self.values.iter(),
        }
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): returns a pair of mutable slice iterators.
    #[verifier::external_body]
    pub(crate) fn iter_mut(&mut self) -> IterMut<'_, K, V> {
        IterMut {
            keys: self.keys.iter_mut(),
            values: self.values.iter_mut(),
        }
    }
}

impl<K: PartialEq + Eq, V> Default for FlatMap<K, V> {
    fn default() -> (r: Self)
        ensures
            r@.keys.len() == 0,
            r@.values.len() == 0,
    {
        assert(false);
        Self {
            keys: Default::default(),
            values: Default::default(),
        }
    }
}

pub(crate) enum Entry<'a, K, V> {
    Vacant(VacantEntry<'a, K, V>),
    Occupied(OccupiedEntry<'a, K, V>),
}

impl<'a, K: 'a, V: 'a> Entry<'a, K, V> {
    // Not verified (pass B; external_body, no ensures: claims nothing): writes through the `&mut FlatMap` the entry holds: the existing value, or `default` appended with the entry's key.
    #[verifier::external_body]
    pub(crate) fn or_insert(self, default: V) -> &'a mut V {
        match self {
            Entry::Occupied(entry) => &mut entry.v.values[entry.index],
            Entry::Vacant(entry) => {
                entry.v.keys.push(entry.key);
                entry.v.values.push(default);
                entry.v.values.last_mut().unwrap()
            }
        }
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): as `or_insert`, with `default()` called only for a vacant entry.
    #[verifier::external_body]
    pub(crate) fn or_insert_with<F: FnOnce() -> V>(self, default: F) -> &'a mut V {
        match self {
            Entry::Occupied(entry) => &mut entry.v.values[entry.index],
            Entry::Vacant(entry) => {
                entry.v.keys.push(entry.key);
                entry.v.values.push(default());
                entry.v.values.last_mut().unwrap()
            }
        }
    }
}

pub(crate) struct VacantEntry<'a, K, V> {
    v: &'a mut FlatMap<K, V>,
    key: K,
}

pub(crate) struct OccupiedEntry<'a, K, V> {
    v: &'a mut FlatMap<K, V>,
    index: usize,
}

pub(crate) struct Iter<'a, K, V> {
    keys: std::slice::Iter<'a, K>,
    values: std::slice::Iter<'a, V>,
}

impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);

    // Not verified (pass B; external_body, no ensures: claims nothing): steps the two slice iterators together (D13).
    #[verifier::external_body]
    fn next(&mut self) -> Option<(&'a K, &'a V)> {
        match self.keys.next() {
            Some(k) => {
                let v = self.values.next().unwrap();
                Some((k, v))
            }
            None => None,
        }
    }
    // Not verified (pass B; external_body, no ensures: claims nothing): steps the two slice iterators together (D13).
    #[verifier::external_body]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.keys.size_hint()
    }
}

impl<'a, K, V> DoubleEndedIterator for Iter<'a, K, V> {
    // Not verified (pass B; external_body, no ensures: claims nothing): steps the two slice iterators together (D13).
    #[verifier::external_body]
    fn next_back(&mut self) -> Option<(&'a K, &'a V)> {
        match self.keys.next_back() {
            Some(k) => {
                let v = self.values.next_back().unwrap();
                Some((k, v))
            }
            None => None,
        }
    }
}

impl<K, V> ExactSizeIterator for Iter<'_, K, V> {}

pub(crate) struct IterMut<'a, K, V> {
    keys: std::slice::IterMut<'a, K>,
    values: std::slice::IterMut<'a, V>,
}

impl<'a, K, V> Iterator for IterMut<'a, K, V> {
    type Item = (&'a K, &'a mut V);

    // Not verified (pass B; external_body, no ensures: claims nothing): steps the two slice iterators together (D13).
    #[verifier::external_body]
    fn next(&mut self) -> Option<(&'a K, &'a mut V)> {
        match self.keys.next() {
            Some(k) => {
                let v = self.values.next().unwrap();
                Some((k, v))
            }
            None => None,
        }
    }
    // Not verified (pass B; external_body, no ensures: claims nothing): steps the two slice iterators together (D13).
    #[verifier::external_body]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.keys.size_hint()
    }
}

impl<'a, K, V> DoubleEndedIterator for IterMut<'a, K, V> {
    // Not verified (pass B; external_body, no ensures: claims nothing): steps the two slice iterators together (D13).
    #[verifier::external_body]
    fn next_back(&mut self) -> Option<(&'a K, &'a mut V)> {
        match self.keys.next_back() {
            Some(k) => {
                let v = self.values.next_back().unwrap();
                Some((k, v))
            }
            None => None,
        }
    }
}

impl<K, V> ExactSizeIterator for IterMut<'_, K, V> {}

} // verus!

/// Spec sanity checks for `FlatMap` clients (not part of the default verification run).
///
/// Run with `RUSTFLAGS="--cfg verus_client_tests" cargo verus focus --no-default-features --features std`.
/// Expected: `client_examples` verifies; `client_must_fail` reports exactly one failed assertion.
#[cfg(all(verus_keep_ghost, verus_client_tests))]
mod verus_client_tests {
    use super::*;

    verus! {

    fn client_examples() {
        let mut m: FlatMap<u8, char> = FlatMap::new();
        m.insert_unchecked(1u8, 'a');
        m.insert_unchecked(2u8, 'b');
        assert(m@.keys == seq![1u8, 2u8]);
        assert(m@.values == seq!['a', 'b']);
        assert(m@.wf());
        let e = m.is_empty();
        assert(!e);
    }

    fn client_must_fail() {
        let m: FlatMap<u8, char> = FlatMap::new();
        let e = m.is_empty();
        assert(!e);  // must fail: a new map is empty
    }

    } // verus!
}
