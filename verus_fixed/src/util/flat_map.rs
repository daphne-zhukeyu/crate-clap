#![allow(dead_code)]

use std::borrow::Borrow;

#[allow(unused_imports)]
use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::borrow::BorrowSpec;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::cmp::PartialEqSpec;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::iter::IteratorSpec;

/// Flat (Vec) backed map
///
/// This preserves insertion order
#[verus_verify]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FlatMap<K, V> {
    keys: Vec<K>,
    values: Vec<V>,
}

verus! {

// Specification of `FlatMap`: its keys and values in insertion order, and the invariant `spec_wf`
// that they pair up. Lookups are described by the *first* key that matches, for key types whose
// comparison (and, for a borrowed key, `Borrow`) vstd or this crate specifies.

/// Spec: `i` is the first index of `s` whose element satisfies `p`.
pub open spec fn spec_is_first<T>(s: Seq<T>, p: spec_fn(T) -> bool, i: int) -> bool {
    &&& 0 <= i < s.len()
    &&& p(s[i])
    &&& forall|j: int| 0 <= j < i ==> !p(#[trigger] s[j])
}

/// Spec: no element of `s` satisfies `p`.
pub open spec fn spec_none_is<T>(s: Seq<T>, p: spec_fn(T) -> bool) -> bool {
    forall|j: int| 0 <= j < s.len() ==> !p(#[trigger] s[j])
}

/// Spec: whether an element is `==` to `key`.
pub open spec fn spec_eq_to<K: PartialEq>(key: K) -> spec_fn(K) -> bool {
    |k: K| k.eq_spec(&key)
}

/// Spec: whether an element's borrowed form is `==` to `key`.
pub open spec fn spec_borrows_eq_to<K: Borrow<Q>, Q: ?Sized + PartialEq>(key: &Q) -> spec_fn(K) -> bool {
    |k: K| k.borrow_spec().eq_spec(key)
}

/// If some element satisfies `p`, there is a first one.
pub proof fn lemma_first_exists<T>(s: Seq<T>, p: spec_fn(T) -> bool)
    requires
        !spec_none_is(s, p),
    ensures
        exists|i: int| #[trigger] spec_is_first(s, p, i),
    decreases s.len(),
{
    let j = choose|j: int| 0 <= j < s.len() && p(#[trigger] s[j]);
    let r = s.take(j);
    if spec_none_is(r, p) {
        assert forall|k: int| 0 <= k < j implies !p(#[trigger] s[k]) by { assert(!p(r[k])); }
        assert(spec_is_first(s, p, j));
    } else {
        lemma_first_exists(r, p);
        let i = choose|i: int| #[trigger] spec_is_first(r, p, i);
        assert(s[i] == r[i]);
        assert forall|k: int| 0 <= k < i implies !p(#[trigger] s[k]) by { assert(!p(r[k])); }
        assert(spec_is_first(s, p, i));
    }
}

/// Spec: `keys`/`values` are `old_keys`/`old_values` with the entries of `iter.into_iter()` appended,
/// in order. The entries are described only for iterators that follow vstd's iterator laws.
#[verifier::prophetic]
pub open spec fn spec_extended<K, V, I: IntoIterator<Item = (K, V)>>(
    old_keys: Seq<K>,
    old_values: Seq<V>,
    iter: I,
    keys: Seq<K>,
    values: Seq<V>,
) -> bool {
    &&& old_keys.is_prefix_of(keys)
    &&& old_values.is_prefix_of(values)
    &&& exists|it: I::IntoIter| #[trigger]
        call_ensures(I::into_iter, (iter,), it) && (it.obeys_prophetic_iter_laws() ==> {
            &&& keys.len() == old_keys.len() + it.remaining().len()
            &&& forall|j: int| 0 <= j < it.remaining().len() ==>
                (#[trigger] it.remaining()[j]) == (keys[old_keys.len() + j], values[old_keys.len() + j])
        })
}

impl<K, V> FlatMap<K, V> {
    /// Spec: the keys, in insertion order.
    pub closed spec fn spec_keys(&self) -> Seq<K> {
        self.keys@
    }

    /// Spec: the values; `spec_values()[i]` belongs to `spec_keys()[i]`.
    pub closed spec fn spec_values(&self) -> Seq<V> {
        self.values@
    }

    /// Spec: every key has a value.
    pub open spec fn spec_wf(&self) -> bool {
        self.spec_keys().len() == self.spec_values().len()
    }
}

} // verus!

#[verus_verify]
impl<K: PartialEq + Eq, V> FlatMap<K, V> {
    #[verus_spec(ret => ensures ret.spec_wf(), ret.spec_keys() == Seq::<K>::empty())]
    pub(crate) fn new() -> Self {
        Default::default()
    }

    // (the loop needs to know that `value` still is the argument)
    #[cfg_attr(verus_keep_ghost, verifier::loop_isolation(false))]
    #[verus_spec(ret =>
        requires
            old(self).spec_wf(),
        ensures
            final(self).spec_wf(),
            K::obeys_eq_spec() ==> match ret {
                Some(v) => exists|i: int| {
                    &&& #[trigger] spec_is_first(old(self).spec_keys(), spec_eq_to(key), i)
                    &&& v == old(self).spec_values()[i]
                    &&& final(self).spec_keys() == old(self).spec_keys()
                    &&& final(self).spec_values() == old(self).spec_values().update(i, value)
                },
                None => {
                    &&& spec_none_is(old(self).spec_keys(), spec_eq_to(key))
                    &&& final(self).spec_keys() == old(self).spec_keys().push(key)
                    &&& final(self).spec_values() == old(self).spec_values().push(value)
                },
            },
    )]
    pub(crate) fn insert(&mut self, key: K, mut value: V) -> Option<V> {
        proof_decl! {
            let ghost new_value = value;
        }
        #[cfg_attr(verus_keep_ghost, verus_spec(it =>
            invariant
                *self == *old(self),
                self.spec_wf(),
                value == new_value,
                IteratorSpec::remaining(&it.snapshot@).len() == self.keys@.len(),
                forall|j: int| 0 <= j < self.keys@.len() ==>
                    (#[trigger] IteratorSpec::remaining(&it.snapshot@)[j]) == (j as usize, &self.keys@[j]),
                K::obeys_eq_spec() ==> forall|j: int| 0 <= j < it.index@ ==>
                    !spec_eq_to(key)(#[trigger] self.keys@[j]),
        ))]
        for (index, existing) in self.keys.iter().enumerate() {
            if *existing == key {
                std::mem::swap(&mut self.values[index], &mut value);
                proof! {
                    if K::obeys_eq_spec() {
                        assert(spec_is_first(old(self).spec_keys(), spec_eq_to(key), index as int));
                        assert(value == old(self).spec_values()[index as int]);
                        assert(self.spec_values() =~= old(self).spec_values().update(index as int, new_value));
                    }
                }
                return Some(value);
            }
        }

        self.insert_unchecked(key, value);
        None
    }

    #[verus_spec(
        ensures
            final(self).spec_keys() == old(self).spec_keys().push(key),
            final(self).spec_values() == old(self).spec_values().push(value),
    )]
    pub(crate) fn insert_unchecked(&mut self, key: K, value: V) {
        self.keys.push(key);
        self.values.push(value);
    }

}

#[verus_verify]
impl<K: PartialEq + Eq, V> FlatMap<K, V> {
    // (whether the iterator ends is up to the caller; the bounds are named so that the
    // specification can name the iterator)
    #[cfg_attr(verus_keep_ghost, verifier::exec_allows_no_decreases_clause)]
    #[verus_spec(
        requires
            old(self).spec_wf(),
        ensures
            final(self).spec_wf(),
            spec_extended(old(self).spec_keys(), old(self).spec_values(), iter, final(self).spec_keys(), final(self).spec_values()),
    )]
    pub(crate) fn extend_unchecked<I: IntoIterator<Item = (K, V)>>(&mut self, iter: I) {
        // (the `for` loop, written out: Verus's `for` needs an iterator that follows vstd's laws)
        let mut items = iter.into_iter();
        proof_decl! {
            let ghost all = items;
            let ghost mut n: int = 0;
        }
        #[cfg_attr(verus_keep_ghost, verus_spec(
            invariant
                self.spec_wf(),
                0 <= n,
                self.spec_keys().len() == old(self).spec_keys().len() + n,
                old(self).spec_keys().is_prefix_of(self.spec_keys()),
                old(self).spec_values().is_prefix_of(self.spec_values()),
                IteratorSpec::obeys_prophetic_iter_laws(&all) ==> {
                    &&& IteratorSpec::obeys_prophetic_iter_laws(&items)
                    &&& n <= IteratorSpec::remaining(&all).len()
                    &&& IteratorSpec::remaining(&items) == IteratorSpec::remaining(&all).skip(n)
                    &&& forall|j: int| 0 <= j < n ==>
                        (#[trigger] IteratorSpec::remaining(&all)[j]) == (
                            self.spec_keys()[old(self).spec_keys().len() + j],
                            self.spec_values()[old(self).spec_keys().len() + j],
                        )
                },
            ensures
                IteratorSpec::obeys_prophetic_iter_laws(&all) ==> n == IteratorSpec::remaining(&all).len(),
        ))]
        while let Some((key, value)) = items.next() {
            self.insert_unchecked(key, value);
            proof! {
                n = n + 1;
            }
        }
        proof! {
            assert(call_ensures(I::into_iter, (iter,), all));
        }
    }
}

#[verus_verify]
impl<K: PartialEq + Eq, V> FlatMap<K, V> {
    #[verus_spec(ret =>
        ensures
            K::obeys_borrow_spec() && Q::obeys_eq_spec() ==>
                ret == !spec_none_is(self.spec_keys(), spec_borrows_eq_to::<K, Q>(key)),
    )]
    pub(crate) fn contains_key<Q: ?Sized>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Eq,
    {
        #[cfg_attr(verus_keep_ghost, verus_spec(it =>
            invariant
                IteratorSpec::remaining(&it.snapshot@).len() == self.keys@.len(),
                forall|j: int| 0 <= j < self.keys@.len() ==>
                    *(#[trigger] IteratorSpec::remaining(&it.snapshot@)[j]) == self.keys@[j],
                K::obeys_borrow_spec() && Q::obeys_eq_spec() ==> forall|j: int| 0 <= j < it.index@ ==>
                    !spec_borrows_eq_to::<K, Q>(key)(#[trigger] self.keys@[j]),
        ))]
        for existing in &self.keys {
            if existing.borrow() == key {
                return true;
            }
        }
        false
    }

    #[verus_spec(ret =>
        requires
            old(self).spec_wf(),
        ensures
            final(self).spec_wf(),
            K::obeys_borrow_spec() && Q::obeys_eq_spec() ==> match ret {
                Some(v) => exists|i: int| {
                    &&& #[trigger] spec_is_first(old(self).spec_keys(), spec_borrows_eq_to::<K, Q>(key), i)
                    &&& v == old(self).spec_values()[i]
                    &&& final(self).spec_keys() == old(self).spec_keys().remove(i)
                    &&& final(self).spec_values() == old(self).spec_values().remove(i)
                },
                None => {
                    &&& spec_none_is(old(self).spec_keys(), spec_borrows_eq_to::<K, Q>(key))
                    &&& final(self).spec_keys() == old(self).spec_keys()
                    &&& final(self).spec_values() == old(self).spec_values()
                },
            },
    )]
    pub(crate) fn remove<Q: ?Sized>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
        Q: std::hash::Hash + Eq,
    {
        self.remove_entry(key).map(verus_exec_expr! {
            |e: (K, V)| -> (r: V)
                ensures r == e.1
            { let (_, v) = e; v }
        })
    }

    #[verus_spec(ret =>
        requires
            old(self).spec_wf(),
        ensures
            final(self).spec_wf(),
            K::obeys_borrow_spec() && Q::obeys_eq_spec() ==> match ret {
                Some((k, v)) => exists|i: int| {
                    &&& #[trigger] spec_is_first(old(self).spec_keys(), spec_borrows_eq_to::<K, Q>(key), i)
                    &&& k == old(self).spec_keys()[i]
                    &&& v == old(self).spec_values()[i]
                    &&& final(self).spec_keys() == old(self).spec_keys().remove(i)
                    &&& final(self).spec_values() == old(self).spec_values().remove(i)
                },
                None => {
                    &&& spec_none_is(old(self).spec_keys(), spec_borrows_eq_to::<K, Q>(key))
                    &&& final(self).spec_keys() == old(self).spec_keys()
                    &&& final(self).spec_values() == old(self).spec_values()
                },
            },
    )]
    pub(crate) fn remove_entry<Q: ?Sized>(&mut self, key: &Q) -> Option<(K, V)>
    where
        K: Borrow<Q>,
        Q: std::hash::Hash + Eq,
    {
        let mut it = self.keys.iter().enumerate();
        proof_decl! {
            let ghost all = it;
        }
        let found = it.find_map(verus_exec_expr! {
            |e: (usize, &K)| -> (r: Option<usize>)
                ensures
                    r matches Some(i) ==> i == e.0,
                    K::obeys_borrow_spec() && Q::obeys_eq_spec() ==>
                        r is Some == spec_borrows_eq_to::<K, Q>(key)(*e.1),
            { let (i, k) = e; (k.borrow() == key).then_some(i) }
        });
        let index = some!(found);
        proof! {
            if K::obeys_borrow_spec() && Q::obeys_eq_spec() {
                assert forall|j: int| 0 <= j < index implies
                    !spec_borrows_eq_to::<K, Q>(key)(#[trigger] old(self).spec_keys()[j]) by {
                    assert(IteratorSpec::remaining(&all)[j] == (j as usize, &old(self).keys@[j]));
                }
                assert(spec_is_first(old(self).spec_keys(), spec_borrows_eq_to::<K, Q>(key), index as int));
            }
        }
        let key = self.keys.remove(index);
        let value = self.values.remove(index);
        Some((key, value))
    }

    #[verus_spec(ret => ensures ret == (self.spec_keys().len() == 0))]
    pub(crate) fn is_empty(&self) -> bool {
        self.keys.is_empty()
    }

    #[verus_spec(ret =>
        requires
            old(self).spec_wf(),
        ensures
            ret.spec_map() == *old(self),
            *final(self) == ret.spec_final(),
            ret.spec_for(key),
    )]
    pub(crate) fn entry(&mut self, key: K) -> Entry<'_, K, V> {
        #[cfg_attr(verus_keep_ghost, verus_spec(it =>
            invariant
                *self == *old(self),
                IteratorSpec::remaining(&it.snapshot@).len() == self.keys@.len(),
                forall|j: int| 0 <= j < self.keys@.len() ==>
                    (#[trigger] IteratorSpec::remaining(&it.snapshot@)[j]) == (j as usize, &self.keys@[j]),
                K::obeys_eq_spec() ==> forall|j: int| 0 <= j < it.index@ ==>
                    !spec_eq_to(key)(#[trigger] self.keys@[j]),
        ))]
        for (index, existing) in self.keys.iter().enumerate() {
            if *existing == key {
                return Entry::Occupied(OccupiedEntry { v: self, index });
            }
        }
        Entry::Vacant(VacantEntry { v: self, key })
    }

    #[verus_spec(ret =>
        requires
            self.spec_wf(),
        ensures
            K::obeys_borrow_spec() && Q::obeys_eq_spec() ==> match ret {
                Some(v) => exists|i: int| {
                    &&& #[trigger] spec_is_first(self.spec_keys(), spec_borrows_eq_to::<K, Q>(k), i)
                    &&& *v == self.spec_values()[i]
                },
                None => spec_none_is(self.spec_keys(), spec_borrows_eq_to::<K, Q>(k)),
            },
    )]
    pub(crate) fn get<Q: ?Sized>(&self, k: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Eq,
    {
        #[cfg_attr(verus_keep_ghost, verus_spec(it =>
            invariant
                IteratorSpec::remaining(&it.snapshot@).len() == self.keys@.len(),
                forall|j: int| 0 <= j < self.keys@.len() ==>
                    (#[trigger] IteratorSpec::remaining(&it.snapshot@)[j]) == (j as usize, &self.keys@[j]),
                self.spec_wf(),
                K::obeys_borrow_spec() && Q::obeys_eq_spec() ==> forall|j: int| 0 <= j < it.index@ ==>
                    !spec_borrows_eq_to::<K, Q>(k)(#[trigger] self.keys@[j]),
        ))]
        for (index, existing) in self.keys.iter().enumerate() {
            if existing.borrow() == k {
                proof! {
                    if K::obeys_borrow_spec() && Q::obeys_eq_spec() {
                        assert(spec_is_first(self.spec_keys(), spec_borrows_eq_to::<K, Q>(k), index as int));
                    }
                }
                return Some(&self.values[index]);
            }
        }
        None
    }

    #[verus_spec(ret =>
        requires
            old(self).spec_wf(),
        ensures
            final(self).spec_wf(),
            K::obeys_borrow_spec() && Q::obeys_eq_spec() ==> match ret {
                Some(v) => exists|i: int| {
                    &&& #[trigger] spec_is_first(old(self).spec_keys(), spec_borrows_eq_to::<K, Q>(k), i)
                    &&& *v == old(self).spec_values()[i]
                    &&& final(self).spec_keys() == old(self).spec_keys()
                    &&& final(self).spec_values() == old(self).spec_values().update(i, *final(v))
                },
                None => {
                    &&& spec_none_is(old(self).spec_keys(), spec_borrows_eq_to::<K, Q>(k))
                    &&& *final(self) == *old(self)
                },
            },
    )]
    pub(crate) fn get_mut<Q: ?Sized>(&mut self, k: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
        Q: Eq,
    {
        #[cfg_attr(verus_keep_ghost, verus_spec(it =>
            invariant
                *self == *old(self),
                self.spec_wf(),
                IteratorSpec::remaining(&it.snapshot@).len() == self.keys@.len(),
                forall|j: int| 0 <= j < self.keys@.len() ==>
                    (#[trigger] IteratorSpec::remaining(&it.snapshot@)[j]) == (j as usize, &self.keys@[j]),
                K::obeys_borrow_spec() && Q::obeys_eq_spec() ==> forall|j: int| 0 <= j < it.index@ ==>
                    !spec_borrows_eq_to::<K, Q>(k)(#[trigger] self.keys@[j]),
        ))]
        for (index, existing) in self.keys.iter().enumerate() {
            if existing.borrow() == k {
                proof! {
                    if K::obeys_borrow_spec() && Q::obeys_eq_spec() {
                        assert(spec_is_first(old(self).spec_keys(), spec_borrows_eq_to::<K, Q>(k), index as int));
                    }
                }
                return Some(&mut self.values[index]);
            }
        }
        None
    }

    #[verus_spec(ret =>
        ensures
            IteratorSpec::remaining(&ret) == self.spec_keys().as_ref(),
            IteratorSpec::remaining(&ret).len() == self.spec_keys().len(),
            IteratorSpec::decrease(&ret) is Some,
    )]
    pub(crate) fn keys(&self) -> std::slice::Iter<'_, K> {
        self.keys.iter()
    }

    #[verus_spec(ret =>
        ensures
            IteratorSpec::remaining(&ret) == self.spec_values().as_ref(),
            IteratorSpec::remaining(&ret).len() == self.spec_values().len(),
            IteratorSpec::decrease(&ret) is Some,
    )]
    pub(crate) fn values(&self) -> std::slice::Iter<'_, V> {
        self.values.iter()
    }

    pub(crate) fn iter(&self) -> Iter<'_, K, V> {
        Iter {
            keys: self.keys.iter(),
            values: self.values.iter(),
        }
    }

    pub(crate) fn iter_mut(&mut self) -> IterMut<'_, K, V> {
        IterMut {
            keys: self.keys.iter_mut(),
            values: self.values.iter_mut(),
        }
    }
}

#[verus_verify]
impl<K: PartialEq + Eq, V> Default for FlatMap<K, V> {
    #[verus_spec(ret => ensures ret.spec_wf(), ret.spec_keys() == Seq::<K>::empty())]
    fn default() -> Self {
        Self {
            keys: Default::default(),
            values: Default::default(),
        }
    }
}

#[verus_verify]
pub(crate) enum Entry<'a, K, V> {
    Vacant(VacantEntry<'a, K, V>),
    Occupied(OccupiedEntry<'a, K, V>),
}

verus! {

impl<'a, K: PartialEq, V> Entry<'a, K, V> {
    /// Spec: the map as it is now.
    pub(crate) open spec fn spec_map(self) -> FlatMap<K, V> {
        match self {
            Entry::Occupied(e) => e.spec_map(),
            Entry::Vacant(e) => e.spec_map(),
        }
    }

    /// Spec: the map when the borrow ends.
    #[verifier::prophetic]
    pub(crate) open spec fn spec_final(self) -> FlatMap<K, V> {
        match self {
            Entry::Occupied(e) => e.spec_final(),
            Entry::Vacant(e) => e.spec_final(),
        }
    }

    /// Spec: this is the entry of `key`: the position of the first key equal to it, or none is.
    pub(crate) open spec fn spec_for(self, key: K) -> bool {
        match self {
            Entry::Occupied(e) => {
                &&& 0 <= e.spec_index() < e.spec_map().spec_keys().len()
                &&& K::obeys_eq_spec() ==> spec_is_first(e.spec_map().spec_keys(), spec_eq_to(key), e.spec_index())
            },
            Entry::Vacant(e) => {
                &&& e.spec_key() == key
                &&& K::obeys_eq_spec() ==> spec_none_is(e.spec_map().spec_keys(), spec_eq_to(key))
            },
        }
    }
}

impl<'a, K, V> VacantEntry<'a, K, V> {
    /// Spec: the map as it is now.
    pub closed spec fn spec_map(self) -> FlatMap<K, V> {
        *self.v
    }

    /// Spec: the map when the borrow ends.
    #[verifier::prophetic]
    pub closed spec fn spec_final(self) -> FlatMap<K, V> {
        *final(self.v)
    }

    /// Spec: the key that is missing.
    pub closed spec fn spec_key(self) -> K {
        self.key
    }
}

impl<'a, K, V> OccupiedEntry<'a, K, V> {
    /// Spec: the map as it is now.
    pub closed spec fn spec_map(self) -> FlatMap<K, V> {
        *self.v
    }

    /// Spec: the map when the borrow ends.
    #[verifier::prophetic]
    pub closed spec fn spec_final(self) -> FlatMap<K, V> {
        *final(self.v)
    }

    /// Spec: the position of the key.
    pub closed spec fn spec_index(self) -> int {
        self.index as int
    }
}

} // verus!

#[verus_verify]
impl<'a, K: 'a, V: 'a> Entry<'a, K, V> {
    #[verus_spec(ret =>
        requires
            match self {
                Entry::Occupied(e) => e.spec_map().spec_wf() && e.spec_index() < e.spec_map().spec_keys().len(),
                Entry::Vacant(e) => e.spec_map().spec_wf(),
            },
        ensures
            match self {
                Entry::Occupied(e) => {
                    &&& *ret == e.spec_map().spec_values()[e.spec_index()]
                    &&& e.spec_final().spec_keys() == e.spec_map().spec_keys()
                    &&& e.spec_final().spec_values() == e.spec_map().spec_values().update(e.spec_index(), *final(ret))
                },
                Entry::Vacant(e) => {
                    &&& *ret == default
                    &&& e.spec_final().spec_keys() == e.spec_map().spec_keys().push(e.spec_key())
                    &&& e.spec_final().spec_values() == e.spec_map().spec_values().push(*final(ret))
                },
            },
    )]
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

    #[verus_spec(ret =>
        requires
            self is Vacant ==> default.requires(()),
            match self {
                Entry::Occupied(e) => e.spec_map().spec_wf() && e.spec_index() < e.spec_map().spec_keys().len(),
                Entry::Vacant(e) => e.spec_map().spec_wf(),
            },
        ensures
            match self {
                Entry::Occupied(e) => {
                    &&& *ret == e.spec_map().spec_values()[e.spec_index()]
                    &&& e.spec_final().spec_keys() == e.spec_map().spec_keys()
                    &&& e.spec_final().spec_values() == e.spec_map().spec_values().update(e.spec_index(), *final(ret))
                },
                Entry::Vacant(e) => {
                    &&& default.ensures((), *ret)
                    &&& e.spec_final().spec_keys() == e.spec_map().spec_keys().push(e.spec_key())
                    &&& e.spec_final().spec_values() == e.spec_map().spec_values().push(*final(ret))
                },
            },
    )]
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

#[verus_verify]
pub(crate) struct VacantEntry<'a, K, V> {
    v: &'a mut FlatMap<K, V>,
    key: K,
}

#[verus_verify]
pub(crate) struct OccupiedEntry<'a, K, V> {
    v: &'a mut FlatMap<K, V>,
    index: usize,
}

#[verus_verify]
pub(crate) struct Iter<'a, K, V> {
    keys: std::slice::Iter<'a, K>,
    values: std::slice::Iter<'a, V>,
}

impl<'a, K, V> Iterator for Iter<'a, K, V> {
    type Item = (&'a K, &'a V);

    fn next(&mut self) -> Option<(&'a K, &'a V)> {
        match self.keys.next() {
            Some(k) => {
                let v = self.values.next().unwrap();
                Some((k, v))
            }
            None => None,
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.keys.size_hint()
    }
}

impl<'a, K, V> DoubleEndedIterator for Iter<'a, K, V> {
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

#[verus_verify]
pub(crate) struct IterMut<'a, K, V> {
    keys: std::slice::IterMut<'a, K>,
    values: std::slice::IterMut<'a, V>,
}

impl<'a, K, V> Iterator for IterMut<'a, K, V> {
    type Item = (&'a K, &'a mut V);

    fn next(&mut self) -> Option<(&'a K, &'a mut V)> {
        match self.keys.next() {
            Some(k) => {
                let v = self.values.next().unwrap();
                Some((k, v))
            }
            None => None,
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.keys.size_hint()
    }
}

impl<'a, K, V> DoubleEndedIterator for IterMut<'a, K, V> {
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
