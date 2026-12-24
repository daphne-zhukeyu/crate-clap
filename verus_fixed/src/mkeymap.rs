use std::iter::Iterator;
use std::ops::Index;

use crate::Arg;
use crate::INTERNAL_ERROR_MSG;
use crate::builder::OsStr;
use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::iter::IteratorSpec;

#[verus_verify]
#[derive(PartialEq, Eq, Debug, Clone)]
pub(crate) struct Key {
    key: KeyType,
    index: usize,
}

#[verus_verify]
#[derive(Default, PartialEq, Eq, Debug, Clone)]
pub(crate) struct MKeyMap {
    /// All of the arguments.
    args: Vec<Arg>,

    // Cache part:
    /// Will be set after `_build()`.
    keys: Vec<Key>,
}

#[verus_verify]
#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub(crate) enum KeyType {
    Short(char),
    Long(OsStr),
    Position(usize),
}

verus! {

// Specification of `Key`: the key (`spec_key`) and the position of its argument in the map
// (`spec_index`).
#[cfg(verus_keep_ghost)] // `verus!` would keep an empty impl
impl Key {
    pub(crate) closed spec fn spec_key(self) -> KeyType {
        self.key
    }

    pub(crate) closed spec fn spec_index(self) -> usize {
        self.index
    }
}

// Specification of `MKeyMap`: the arguments (`spec_args`) and the key cache built by `_build`
// (`spec_keys`).
impl MKeyMap {
    #[allow(unreachable_pub)] // `pub` so that `trusted.rs` can state the derived `Default`
    pub closed spec fn spec_args(&self) -> Seq<Arg> {
        self.args@
    }

    #[allow(unreachable_pub)] // `pub` so that `trusted.rs` can state the derived `Default`
    pub closed spec fn spec_keys(&self) -> Seq<Key> {
        self.keys@
    }

    /// Spec: every key points at an argument.
    pub(crate) open spec fn spec_wf(&self) -> bool {
        forall|i: int| 0 <= i < self.spec_keys().len() ==> (#[trigger] self.spec_keys()[i]).spec_index() < self.spec_args().len()
    }

    /// Spec: `arg` is an argument of the map.
    pub(crate) open spec fn spec_has_arg(&self, arg: Arg) -> bool {
        exists|i: int| 0 <= i < self.spec_args().len() && #[trigger] self.spec_args()[i] == arg
    }
}

impl Key {
    /// Spec: comparing the key with `other` can give `b`.
    #[verifier::prophetic]
    pub(crate) open spec fn spec_key_eq<K: ?Sized>(self, other: &K, b: bool) -> bool where KeyType: PartialEq<K> {
        call_ensures(<KeyType as PartialEq<K>>::eq, (&self.spec_key(), other), b)
    }
}

} // verus!

#[verus_verify]
impl KeyType {
    #[verus_spec(ret => ensures ret == (*self is Position))]
    pub(crate) fn is_position(&self) -> bool {
        matches!(self, Self::Position(_))
    }
}

#[verus_verify]
impl PartialEq<usize> for KeyType {
    fn eq(&self, rhs: &usize) -> bool {
        match self {
            Self::Position(x) => x == rhs,
            _ => false,
        }
    }
}

#[verus_verify]
impl PartialEq<&str> for KeyType {
    fn eq(&self, rhs: &&str) -> bool {
        match self {
            Self::Long(l) => l == rhs,
            _ => false,
        }
    }
}

#[verus_verify]
impl PartialEq<str> for KeyType {
    fn eq(&self, rhs: &str) -> bool {
        match self {
            Self::Long(l) => l == rhs,
            _ => false,
        }
    }
}

#[verus_verify]
impl PartialEq<OsStr> for KeyType {
    fn eq(&self, rhs: &OsStr) -> bool {
        match self {
            Self::Long(l) => l == rhs,
            _ => false,
        }
    }
}

#[verus_verify]
impl PartialEq<char> for KeyType {
    fn eq(&self, rhs: &char) -> bool {
        match self {
            Self::Short(c) => c == rhs,
            _ => false,
        }
    }
}

#[verus_verify]
impl MKeyMap {
    /// If any arg has corresponding key in this map, we can search the key with
    /// `u64` (for positional argument), `char` (for short flag), `&str` and `OsString`
    /// (for long flag)
    #[verus_spec(ret =>
        ensures
            ret ==> exists|i: int|
                0 <= i < self.spec_keys().len() && call_ensures(
                    <KeyType as PartialEq<K>>::eq,
                    (&(#[trigger] self.spec_keys()[i]).spec_key(), &key),
                    true,
                ),
            !ret ==> forall|i: int|
                0 <= i < self.spec_keys().len() ==> call_ensures(
                    <KeyType as PartialEq<K>>::eq,
                    (&(#[trigger] self.spec_keys()[i]).spec_key(), &key),
                    false,
                ),
    )]
    pub(crate) fn contains<K>(&self, key: K) -> bool
    where
        KeyType: PartialEq<K>,
    {
        self.keys.iter().any(verus_exec_expr! { |x: &Key| -> (r: bool) ensures call_ensures(<KeyType as PartialEq<K>>::eq, (&x.key, &key), r) { x.key == key } })
    }

    /// Push an argument in the map.
    #[verus_spec(
        ensures
            final(self).spec_args() == old(self).spec_args().push(new_arg),
            final(self).spec_keys() == old(self).spec_keys(),
    )]
    pub(crate) fn push(&mut self, new_arg: Arg) {
        self.args.push(new_arg);
    }
}

#[verus_verify]
impl MKeyMap {
    /// Find the arg have corresponding key in this map, we can search the key
    /// with `u64` (for positional argument), `char` (for short flag), `&str` and
    /// `OsString` (for long flag)
    #[verus_spec(ret =>
        requires
            // (indexing `args` panics for a key that points past the arguments)
            self.spec_wf(),
        ensures
            match ret {
                // the argument of the first key that equals `key`
                Some(a) => exists|i: int| {
                    &&& 0 <= i < self.spec_keys().len()
                    &&& *a == self.spec_args()[(#[trigger] self.spec_keys()[i]).spec_index() as int]
                    &&& self.spec_keys()[i].spec_key_eq(key, true)
                    &&& forall|j: int| 0 <= j < i ==> (#[trigger] self.spec_keys()[j]).spec_key_eq(key, false)
                },
                None => forall|i: int| 0 <= i < self.spec_keys().len() ==> (#[trigger] self.spec_keys()[i]).spec_key_eq(key, false),
            },
    )]
    pub(crate) fn get<K: ?Sized>(&self, key: &K) -> Option<&Arg>
    where
        KeyType: PartialEq<K>,
    {
        let mut keys = self.keys.iter();
        proof_decl! {
            let ghost all = keys;
        }
        let found = keys.find(verus_exec_expr! { |k: &&Key| -> (r: bool) ensures k.spec_key_eq(key, r) { k.key == *key } });
        proof! {
            if found is Some {
                let i = IteratorSpec::remaining(&all).len() - IteratorSpec::remaining(&keys).len() - 1;
                assert(*IteratorSpec::remaining(&all)[i] == self.spec_keys()[i]);
                assert forall|j: int| 0 <= j < i implies (#[trigger] self.spec_keys()[j]).spec_key_eq(key, false) by {
                    assert(*IteratorSpec::remaining(&all)[j] == self.spec_keys()[j]);
                }
            } else {
                assert forall|j: int| 0 <= j < self.spec_keys().len() implies (#[trigger] self.spec_keys()[j]).spec_key_eq(key, false) by {
                    assert(*IteratorSpec::remaining(&all)[j] == self.spec_keys()[j]);
                }
            }
        }
        found.map(verus_exec_expr! { |k: &Key| -> (r: &Arg) requires k.spec_index() < self.spec_args().len() ensures *r == self.spec_args()[k.spec_index() as int] { &self.args[k.index] } })
    }
}

// Not verified (see VERIFICATION.md): an iterator over a closure's results.
impl MKeyMap {

    /// Return iterators of all keys.
    pub(crate) fn keys(&self) -> impl Iterator<Item = &KeyType> {
        self.keys.iter().map(|x| &x.key)
    }
}

#[verus_verify]
impl MKeyMap {
    /// Return iterators of all args.
    #[verus_spec(ret =>
        ensures
            IteratorSpec::obeys_prophetic_iter_laws(&ret),
            IteratorSpec::produces(&ret).len() == IteratorSpec::remaining(&ret).len(),
            IteratorSpec::remaining(&ret) == self.spec_args().as_ref(),
            IteratorSpec::decrease(&ret) is Some,
    )]
    pub(crate) fn args(&self) -> impl Iterator<Item = &Arg> {
        self.args.iter()
    }
}

// Not verified (see VERIFICATION.md): `iter_mut`.
impl MKeyMap {
    /// Return mutable iterators of all args.
    pub(crate) fn args_mut(&mut self) -> impl Iterator<Item = &mut Arg> {
        self.args.iter_mut()
    }
}

#[verus_verify]
impl MKeyMap {
    /// Mutate every argument.
    #[verus_spec(
        requires
            forall|i: int| 0 <= i < old(self).spec_args().len() ==> f.requires((#[trigger] old(self).spec_args()[i],)),
        ensures
            final(self).spec_args().len() == old(self).spec_args().len(),
            forall|i: int| #![trigger final(self).spec_args()[i]] 0 <= i < old(self).spec_args().len() ==>
                f.ensures((old(self).spec_args()[i],), final(self).spec_args()[i]),
            final(self).spec_keys() == old(self).spec_keys(),
    )]
    pub(crate) fn mut_args<F>(&mut self, f: F)
    where
        F: FnMut(Arg) -> Arg,
    {
        let mut args = Vec::new();
        std::mem::swap(&mut args, &mut self.args);
        let it = args.into_iter();
        let mapped = it.map(f);
        proof_decl! {
            let ghost empty = self.args@;
        }
        self.args.extend(mapped);
        proof! {
            crate::iter_lemmas::lemma_map_extend(it, f, mapped, empty, self.args@);
        }
    }
}

#[verus_verify]
impl MKeyMap {
    /// We need a lazy build here since some we may change args after creating
    /// the map, you can checkout who uses `args_mut`.
    #[verus_spec(
        ensures
            final(self).spec_args() == old(self).spec_args(),
            // keys are added for the arguments, after those already there
            old(self).spec_keys().is_prefix_of(final(self).spec_keys()),
            old(self).spec_wf() ==> final(self).spec_wf(),
    )]
    pub(crate) fn _build(&mut self) {
        // There will be at least as many keys as args, so that is a good starting point
        self.keys.reserve(self.args.len());
        proof! {
            assert(self.spec_keys() == old(self).spec_keys());
        }
        #[cfg_attr(verus_keep_ghost, verus_spec(it =>
            invariant
                self.args == old(self).args,
                IteratorSpec::remaining(&it.snapshot@).len() == self.args@.len(),
                forall|j: int| 0 <= j < self.args@.len() ==>
                    (#[trigger] IteratorSpec::remaining(&it.snapshot@)[j]) == (j as usize, &self.args@[j]),
                old(self).keys@.is_prefix_of(self.keys@),
                old(self).spec_wf() ==> self.spec_wf(),
        ))]
        for (i, arg) in self.args.iter().enumerate() {
            proof_decl! {
                let ghost before = self.keys@;
                let ghost earlier = *self;
            }
            append_keys(&mut self.keys, arg, i);
            proof! {
                assert(old(self).keys@ =~= self.keys@.take(old(self).keys@.len() as int));
                if old(self).spec_wf() {
                    assert forall|k: int| 0 <= k < self.keys@.len() implies (#[trigger] self.keys@[k]).spec_index() < self.args@.len() by {
                        if k < before.len() {
                            assert(before[k] == self.keys@[k]);
                            assert(earlier.spec_keys()[k].spec_index() < earlier.spec_args().len());
                        }
                    }
                }
            }
        }
    }

    /// Remove an arg in the graph by Id, usually used by `mut_arg`. Return
    /// `Some(arg)` if removed.
    #[verus_spec(ret =>
        ensures
            final(self).spec_keys() == old(self).spec_keys(),
            match ret {
                // the first argument of that name is removed
                Some(a) => exists|i: int| {
                    &&& 0 <= i < old(self).spec_args().len()
                    &&& #[trigger] old(self).spec_args()[i] == a
                    &&& a@.id.spec_as_str()@ == name@
                    &&& forall|j: int| 0 <= j < i ==> (#[trigger] old(self).spec_args()[j])@.id.spec_as_str()@ != name@
                    &&& final(self).spec_args() == old(self).spec_args().remove(i)
                },
                None => {
                    &&& forall|j: int| 0 <= j < old(self).spec_args().len() ==> (#[trigger] old(self).spec_args()[j])@.id.spec_as_str()@ != name@
                    &&& final(self).spec_args() == old(self).spec_args()
                },
            },
    )]
    pub(crate) fn remove_by_name(&mut self, name: &str) -> Option<Arg> {
        let mut args = self.args.iter();
        proof_decl! {
            let ghost all = args;
        }
        let found = args.position(verus_exec_expr! { |arg: &Arg| -> (r: bool) ensures r == (arg@.id.spec_as_str()@ == name@) { *arg.get_id() == name } });
        proof! {
            let n = if found is Some { found->0 as int } else { self.args@.len() as int };
            assert forall|j: int| 0 <= j < n implies (#[trigger] self.args@[j])@.id.spec_as_str()@ != name@ by {
                assert(*IteratorSpec::remaining(&all)[j] == self.args@[j]);
            }
            if found is Some {
                assert(*IteratorSpec::remaining(&all)[n] == self.args@[n]);
            }
        }
        // since it's a cold function, using this wouldn't hurt much
        // (a `match` instead of `map`: Verus does not support closures that capture `&mut`)
        match found {
            Some(i) => Some(self.args.remove(i)),
            None => None,
        }
    }
}

verus! {

#[cfg(verus_keep_ghost)]
impl<'a> vstd::std_specs::core::IndexSpecImpl<&'a KeyType> for MKeyMap {
    /// Indexing panics if no key equals `key`.
    closed spec fn index_req(&self, key: &&'a KeyType) -> bool {
        &&& self.spec_wf()
        &&& exists|i: int| 0 <= i < self.spec_keys().len() && vstd::std_specs::cmp::PartialEqSpec::eq_spec(&(#[trigger] self.spec_keys()[i]).spec_key(), *key)
    }
}

} // verus!

#[verus_verify]
impl Index<&'_ KeyType> for MKeyMap {
    type Output = Arg;

    #[verus_spec(ret => ensures exists|i: int| 0 <= i < self.spec_args().len() && #[trigger] self.spec_args()[i] == *ret)]
    fn index(&self, key: &KeyType) -> &Self::Output {
        self.get(key).expect(INTERNAL_ERROR_MSG)
    }
}

verus! {

// Specifications of the `PartialEq` impls above (Verus only). They are in this module, not in a
// `spec_impls` submodule, because their bodies are `closed` (they match on this crate-internal
// type, which a public trait impl's `open` body cannot) and closed bodies are visible only here.
#[cfg(verus_keep_ghost)]
impl vstd::std_specs::cmp::PartialEqSpecImpl<usize> for KeyType {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    // A key equals a position only if it is that position.
    closed spec fn eq_spec(&self, other: &usize) -> bool {
        match self {
            KeyType::Position(x) => *x == *other,
            _ => false,
        }
    }
}

#[cfg(verus_keep_ghost)]
impl vstd::std_specs::cmp::PartialEqSpecImpl<char> for KeyType {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    // A key equals a character only if it is that short flag.
    closed spec fn eq_spec(&self, other: &char) -> bool {
        match self {
            KeyType::Short(c) => *c == *other,
            _ => false,
        }
    }
}

#[cfg(verus_keep_ghost)]
impl<'a> vstd::std_specs::cmp::PartialEqSpecImpl<&'a str> for KeyType {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    // A key equals a string only if it is that long flag.
    closed spec fn eq_spec(&self, other: &&'a str) -> bool {
        match self {
            KeyType::Long(l) => l.spec_as_os_str() == crate::trusted::spec_os_str_new(*other),
            _ => false,
        }
    }
}

#[cfg(verus_keep_ghost)]
impl vstd::std_specs::cmp::PartialEqSpecImpl<str> for KeyType {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    // A key equals a string only if it is that long flag.
    closed spec fn eq_spec(&self, other: &str) -> bool {
        match self {
            KeyType::Long(l) => l.spec_as_os_str() == crate::trusted::spec_os_str_new(other),
            _ => false,
        }
    }
}

#[cfg(verus_keep_ghost)]
impl vstd::std_specs::cmp::PartialEqSpecImpl<OsStr> for KeyType {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    // A key equals a platform string only if it is that long flag.
    closed spec fn eq_spec(&self, other: &OsStr) -> bool {
        match self {
            KeyType::Long(l) => l.spec_as_os_str() == other.spec_as_os_str(),
            _ => false,
        }
    }
}

// The derived `PartialEq`: the same variant with equal contents.
#[cfg(verus_keep_ghost)]
impl vstd::std_specs::cmp::PartialEqSpecImpl for KeyType {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    closed spec fn eq_spec(&self, other: &KeyType) -> bool {
        match (self, other) {
            (KeyType::Short(a), KeyType::Short(b)) => *a == *b,
            (KeyType::Long(a), KeyType::Long(b)) => a.spec_as_os_str() == b.spec_as_os_str(),
            (KeyType::Position(a), KeyType::Position(b)) => *a == *b,
            _ => false,
        }
    }
}

impl KeyType {
    /// What comparing a key with a character tells (for the rest of the crate).
    pub(crate) proof fn lemma_eq_char(c: char)
        ensures
            forall|k: KeyType, b: bool| #[trigger] call_ensures(<KeyType as PartialEq<char>>::eq, (&k, &c), b)
                ==> b == (k == KeyType::Short(c)),
    {
    }
}

} // verus!

/// Generate key types for an specific Arg.
#[verus_verify]
#[verus_spec(
    ensures
        // keys are only added, all pointing at `index`
        old(keys)@.is_prefix_of(final(keys)@),
        forall|i: int| old(keys)@.len() <= i < final(keys)@.len() ==> (#[trigger] final(keys)@[i]).spec_index() == index,
        match arg@.index {
            // a positional argument gets one key, its position
            Some(p) => final(keys)@ == old(keys)@.push(Key { key: KeyType::Position(p), index }),
            // any other gets its flags, no position
            None => {
                &&& forall|i: int| old(keys)@.len() <= i < final(keys)@.len() ==> !((#[trigger] final(keys)@[i]).spec_key() is Position)
                &&& final(keys)@.len() == old(keys)@.len() + (if arg@.short is Some { 1int } else { 0 })
                    + (if arg@.long is Some { 1int } else { 0 }) + arg@.short_aliases.len() + arg@.aliases.len()
                &&& arg@.short matches Some(c) ==> final(keys)@[old(keys)@.len() as int].spec_key() == KeyType::Short(c)
            },
        },
)]
fn append_keys(keys: &mut Vec<Key>, arg: &Arg, index: usize) {
    proof! {
        arg.lemma_view_keys();
    }
    if let Some(pos_index) = arg.index {
        let key = KeyType::Position(pos_index);
        keys.push(Key { key, index });
    } else {
        if let Some(short) = arg.short {
            let key = KeyType::Short(short);
            keys.push(Key { key, index });
        }
        if let Some(long) = arg.long.clone() {
            let key = KeyType::Long(long.into());
            keys.push(Key { key, index });
        }

        proof_decl! {
            let ghost before = keys@;
        }
        #[cfg_attr(verus_keep_ghost, verus_spec(it =>
            invariant
                IteratorSpec::remaining(&it.snapshot@).len() == arg@.short_aliases.len(),
                keys@.len() == before.len() + it.index@,
                forall|i: int| 0 <= i < before.len() ==> #[trigger] keys@[i] == before[i],
                forall|i: int| before.len() <= i < keys@.len() ==> (#[trigger] keys@[i]).index == index && !(keys@[i].key is Position),
        ))]
        for (short, _) in arg.short_aliases.iter() {
            let key = KeyType::Short(*short);
            keys.push(Key { key, index });
        }
        proof_decl! {
            let ghost before = keys@;
        }
        #[cfg_attr(verus_keep_ghost, verus_spec(it =>
            invariant
                IteratorSpec::remaining(&it.snapshot@).len() == arg@.aliases.len(),
                keys@.len() == before.len() + it.index@,
                forall|i: int| 0 <= i < before.len() ==> #[trigger] keys@[i] == before[i],
                forall|i: int| before.len() <= i < keys@.len() ==> (#[trigger] keys@[i]).index == index && !(keys@[i].key is Position),
        ))]
        for (long, _) in arg.aliases.iter() {
            let key = KeyType::Long(long.into());
            keys.push(Key { key, index });
        }
        proof! {
            assert(old(keys)@ =~= keys@.take(old(keys)@.len() as int));
            assert(forall|i: int| old(keys)@.len() <= i < keys@.len() ==> (#[trigger] keys@[i]).index == index && !(keys@[i].key is Position));
        }
    }
}
