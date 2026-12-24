use std::iter::Iterator;
use std::ops::Index;

use crate::Arg;
use crate::INTERNAL_ERROR_MSG;
use crate::builder::OsStr;
use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::cmp::PartialEqSpecImpl;
#[cfg(verus_keep_ghost)]
use crate::verus_std_specs::spec_os_str_new;

verus! {

#[derive(PartialEq, Eq, Debug, Clone)]
pub(crate) struct Key {
    key: KeyType,
    index: usize,
}

#[derive(Default, PartialEq, Eq, Debug, Clone)]
pub(crate) struct MKeyMap {
    /// All of the arguments.
    args: Vec<Arg>,

    // Cache part:
    /// Will be set after `_build()`.
    keys: Vec<Key>,
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
pub(crate) enum KeyType {
    Short(char),
    Long(OsStr),
    Position(usize),
}

// Ghost view of `MKeyMap`: the arguments in insertion order, and the key cache (filled by `_build`).
#[cfg(verus_keep_ghost)]
#[allow(private_interfaces)]
pub ghost struct MKeyMapView {
    pub args: Seq<Arg>,
    pub keys: Seq<Key>,
}

#[cfg(verus_keep_ghost)]
impl View for MKeyMap {
    type V = MKeyMapView;

    closed spec fn view(&self) -> MKeyMapView {
        MKeyMapView { args: self.args@, keys: self.keys@ }
    }
}

/// What `#[derive(Default)]` gives: no arguments, no keys.
///
/// Trusted: Verus treats a derived `Default` impl as external. **Why:** `Command::default`.
#[cfg(verus_keep_ghost)]
pub assume_specification[ <MKeyMap as Default>::default ]() -> (r: MKeyMap)
    ensures
        r@.args.len() == 0,
        r@.keys.len() == 0,
;

#[cfg(verus_keep_ghost)]
impl Key {
    pub(crate) closed spec fn spec_key(self) -> KeyType {
        self.key
    }

    /// Position of the key's argument in `MKeyMap::args`.
    pub(crate) closed spec fn spec_index(self) -> usize {
        self.index
    }
}

#[cfg(verus_keep_ghost)]
impl MKeyMap {
    /// Every cached key points at an existing argument (true after `_build`, and kept by
    /// `push`, which only adds arguments).
    pub(crate) open spec fn keys_in_bounds(&self) -> bool {
        forall|i: int| 0 <= i < self@.keys.len() ==> #[trigger] self@.keys[i].spec_index() < self@.args.len()
    }

    /// Some cached key equals `key`.
    pub(crate) open spec fn has_key(&self, key: KeyType) -> bool {
        exists|i: int| 0 <= i < self@.keys.len() && #[trigger] self@.keys[i].spec_key() == key
    }
}

impl KeyType {
    pub(crate) fn is_position(&self) -> (r: bool)
        ensures
            r <==> self is Position,
    {
        assert(false);
        matches!(self, Self::Position(_))
    }
}

} // verus!

verus! {

#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl<usize> for KeyType {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    closed spec fn eq_spec(&self, other: &usize) -> bool {
        match self { KeyType::Position(x) => *x == *other, _ => false }
    }
}

impl PartialEq<usize> for KeyType {
    fn eq(&self, rhs: &usize) -> bool {
        assert(false);
        match self {
            Self::Position(x) => x == rhs,
            _ => false,
        }
    }
}

} // verus!

verus! {

#[cfg(verus_keep_ghost)]
impl<'v0> PartialEqSpecImpl<&'v0 str> for KeyType {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    closed spec fn eq_spec(&self, other: &&'v0 str) -> bool {
        match self { KeyType::Long(l) => l@ == spec_os_str_new(*other), _ => false }
    }
}

impl PartialEq<&str> for KeyType {
    fn eq(&self, rhs: &&str) -> bool {
        assert(false);
        match self {
            Self::Long(l) => l == rhs,
            _ => false,
        }
    }
}

} // verus!

verus! {

#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl<str> for KeyType {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    closed spec fn eq_spec(&self, other: &str) -> bool {
        match self { KeyType::Long(l) => l@ == spec_os_str_new(other), _ => false }
    }
}

impl PartialEq<str> for KeyType {
    fn eq(&self, rhs: &str) -> bool {
        assert(false);
        match self {
            Self::Long(l) => l == rhs,
            _ => false,
        }
    }
}

} // verus!

verus! {

#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl<OsStr> for KeyType {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    closed spec fn eq_spec(&self, other: &OsStr) -> bool {
        match self { KeyType::Long(l) => l@ == other@, _ => false }
    }
}

impl PartialEq<OsStr> for KeyType {
    fn eq(&self, rhs: &OsStr) -> bool {
        assert(false);
        match self {
            Self::Long(l) => l == rhs,
            _ => false,
        }
    }
}

} // verus!

verus! {

#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl<char> for KeyType {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    closed spec fn eq_spec(&self, other: &char) -> bool {
        match self { KeyType::Short(c) => *c == *other, _ => false }
    }
}

impl PartialEq<char> for KeyType {
    fn eq(&self, rhs: &char) -> bool {
        assert(false);
        match self {
            Self::Short(c) => c == rhs,
            _ => false,
        }
    }
}

} // verus!

verus! {

impl MKeyMap {
    /// If any arg has corresponding key in this map, we can search the key with
    /// `u64` (for positional argument), `char` (for short flag), `&str` and `OsString`
    /// (for long flag)
    // Not verified (pass B; external_body + ensures, trusted): iterator `any` with a closure over a generic `PartialEq<K>`.
    #[verifier::external_body]
    pub(crate) fn contains<K>(&self, key: K) -> (r: bool)
    where
        KeyType: PartialEq<K>,
        ensures
            // true only if some key is cached at all (`KeyType: PartialEq<K>` is generic, so which key matched is not stated)
            r ==> self@.keys.len() > 0,
    {
        self.keys.iter().any(|x| x.key == key)
    }

    /// Push an argument in the map.
    pub(crate) fn push(&mut self, new_arg: Arg)
        ensures
            final(self)@ == (MKeyMapView { args: old(self)@.args.push(new_arg), ..old(self)@ }),
            old(self).keys_in_bounds() ==> final(self).keys_in_bounds(),
    {
        assert(false);
        self.args.push(new_arg);
    }

    /// Find the arg have corresponding key in this map, we can search the key
    /// with `u64` (for positional argument), `char` (for short flag), `&str` and
    /// `OsString` (for long flag)
    // Not verified (pass B; external_body + ensures, trusted): iterator `find`/`map` with closures over a generic `PartialEq<K>`.
    #[verifier::external_body]
    pub(crate) fn get<K: ?Sized>(&self, key: &K) -> (r: Option<&Arg>)
    where
        KeyType: PartialEq<K>,
        requires
            // indexing `self.args[k.index]` panics on a key that points past the arguments
            self.keys_in_bounds(),
        ensures
            // the argument found is one of the map's arguments
            r matches Some(a) ==> exists|i: int| 0 <= i < self@.args.len() && #[trigger] self@.args[i] == *a,
            // nothing is found while no keys are cached (before `_build`)
            self@.keys.len() == 0 ==> r is None,
    {
        self.keys
            .iter()
            .find(|k| &k.key == key)
            .map(|k| &self.args[k.index])
    }

    /// Return iterators of all keys.
    // Not verified (pass B; external_body, no ensures: claims nothing): returns an iterator (D13).
    #[verifier::external_body]
    pub(crate) fn keys(&self) -> impl Iterator<Item = &KeyType> {
        self.keys.iter().map(|x| &x.key)
    }

    /// Return iterators of all args.
    // Not verified (pass B; external_body, no ensures: claims nothing): returns an iterator (D13).
    #[verifier::external_body]
    pub(crate) fn args(&self) -> impl Iterator<Item = &Arg> {
        self.args.iter()
    }

    /// Return mutable iterators of all args.
    // Not verified (pass B; external_body, no ensures: claims nothing): returns an iterator (D13).
    #[verifier::external_body]
    pub(crate) fn args_mut(&mut self) -> impl Iterator<Item = &mut Arg> {
        self.args.iter_mut()
    }

    /// Mutate every argument.
    // Not verified (pass B; external_body + ensures, trusted): `mem::take`, `drain` and a generic `FnMut` closure; what `f` does to each argument is not stated.
    #[verifier::external_body]
    pub(crate) fn mut_args<F>(&mut self, f: F)
    where
        F: FnMut(Arg) -> Arg,
        ensures
            // the same number of arguments, and the key cache is untouched
            final(self)@.args.len() == old(self)@.args.len(),
            final(self)@.keys == old(self)@.keys,
    {
        let mut args = std::mem::take(&mut self.args);
        self.args.extend(args.drain(..).map(f));
    }

    /// We need a lazy build here since some we may change args after creating
    /// the map, you can checkout who uses `args_mut`.
    // Not verified (pass B; external_body + ensures, trusted): loop over `iter().enumerate()` calling `append_keys`.
    #[verifier::external_body]
    pub(crate) fn _build(&mut self)
        ensures
            final(self)@.args == old(self)@.args,
            // keys are added for the arguments, after any already cached
            old(self)@.keys.is_prefix_of(final(self)@.keys),
            old(self).keys_in_bounds() ==> final(self).keys_in_bounds(),
    {
        // There will be at least as many keys as args, so that is a good starting point
        self.keys.reserve(self.args.len());
        for (i, arg) in self.args.iter().enumerate() {
            append_keys(&mut self.keys, arg, i);
        }
    }

    /// Remove an arg in the graph by Id, usually used by `mut_arg`. Return
    /// `Some(arg)` if removed.
    // Not verified (pass B; external_body + ensures, trusted): iterator `position` with a closure, then `Vec::remove`.
    #[verifier::external_body]
    pub(crate) fn remove_by_name(&mut self, name: &str) -> (r: Option<Arg>)
        ensures
            final(self)@.keys == old(self)@.keys,
            r is None ==> final(self)@.args == old(self)@.args,
            // the removed argument was in the map, and exactly one argument is gone
            r matches Some(a) ==> old(self)@.args.contains(a) && final(self)@.args.len() + 1 == old(self)@.args.len(),
    {
        self.args
            .iter()
            .position(|arg| arg.id == name)
            // since it's a cold function, using this wouldn't hurt much
            .map(|i| self.args.remove(i))
    }
}

} // verus!

verus! {

/// `map[key]` needs the key to be cached (otherwise `expect` panics with `INTERNAL_ERROR_MSG`)
/// and every key to point at an argument.
#[cfg(verus_keep_ghost)]
impl<'a> vstd::std_specs::core::IndexSpecImpl<&'a KeyType> for MKeyMap {
    closed spec fn index_req(&self, key: &&'a KeyType) -> bool {
        self.keys_in_bounds() && self.has_key(**key)
    }
}

impl Index<&'_ KeyType> for MKeyMap {
    type Output = Arg;

    fn index(&self, key: &KeyType) -> (r: &Self::Output)
        ensures
            // one of the map's arguments
            exists|i: int| 0 <= i < self@.args.len() && #[trigger] self@.args[i] == *r,
    {
        assert(false);
        self.get(key).expect(INTERNAL_ERROR_MSG)
    }
}

/// Generate key types for an specific Arg.
// Not verified (pass B; external_body + ensures, trusted): loops over the alias lists.
#[verifier::external_body]
fn append_keys(keys: &mut Vec<Key>, arg: &Arg, index: usize)
    ensures
        // keys are only added, all pointing at `index`
        old(keys)@.is_prefix_of(final(keys)@),
        forall|i: int| old(keys)@.len() <= i < final(keys)@.len() ==> #[trigger] final(keys)@[i].index == index,
        // a positional argument gets exactly one key: its position
        arg@.index matches Some(p) ==> final(keys)@ == old(keys)@.push(Key { key: KeyType::Position(p), index }),
{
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

        for (short, _) in arg.short_aliases.iter() {
            let key = KeyType::Short(*short);
            keys.push(Key { key, index });
        }
        for (long, _) in arg.aliases.iter() {
            let key = KeyType::Long(long.into());
            keys.push(Key { key, index });
        }
    }
}

} // verus!

/// Spec sanity checks for `MKeyMap` clients (not part of the default verification run).
///
/// Run with `RUSTFLAGS="--cfg verus_client_tests" cargo verus focus --no-default-features --features std`.
/// Expected: `client_examples` verifies; `client_must_fail` reports exactly one failed assertion.
#[cfg(all(verus_keep_ghost, verus_client_tests))]
mod verus_client_tests {
    use super::*;

    verus! {

    fn client_examples(m: &mut MKeyMap, a: Arg) {
        let k = KeyType::Position(1);
        let p = k.is_position();
        assert(p);
        let ghost keys = m@.keys;
        m.push(a);
        assert(m@.args.last() == a);
        assert(m@.keys == keys);
        // before `_build`, nothing can be found
        let empty = MKeyMap::default();
        let g = empty.get(&k);
        assert(g is None);
    }

    fn client_must_fail(m: &mut MKeyMap, a: Arg) {
        m.push(a);
        assert(m@.keys.len() > 0);  // must fail: `push` does not touch the key cache
    }

    } // verus!
}
