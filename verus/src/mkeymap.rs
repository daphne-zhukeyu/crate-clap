use std::iter::Iterator;
use std::ops::Index;

use crate::Arg;
use crate::INTERNAL_ERROR_MSG;
use crate::builder::OsStr;
use vstd::prelude::*;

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

impl PartialEq<&str> for KeyType {
    fn eq(&self, rhs: &&str) -> bool {
        match self {
            Self::Long(l) => l == rhs,
            _ => false,
        }
    }
}

impl PartialEq<str> for KeyType {
    fn eq(&self, rhs: &str) -> bool {
        match self {
            Self::Long(l) => l == rhs,
            _ => false,
        }
    }
}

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
    pub(crate) fn contains<K>(&self, key: K) -> bool
    where
        KeyType: PartialEq<K>,
    {
        self.keys.iter().any(|x| x.key == key)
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

// Not verified (see VERIFICATION.md): closures that index `args` or capture `&mut self.args`,
// `Vec::drain`, `for` loops, `OsStr` comparisons.
impl MKeyMap {
    /// Find the arg have corresponding key in this map, we can search the key
    /// with `u64` (for positional argument), `char` (for short flag), `&str` and
    /// `OsString` (for long flag)
    pub(crate) fn get<K: ?Sized>(&self, key: &K) -> Option<&Arg>
    where
        KeyType: PartialEq<K>,
    {
        self.keys
            .iter()
            .find(|k| &k.key == key)
            .map(|k| &self.args[k.index])
    }

    /// Return iterators of all keys.
    pub(crate) fn keys(&self) -> impl Iterator<Item = &KeyType> {
        self.keys.iter().map(|x| &x.key)
    }
}

#[verus_verify]
impl MKeyMap {
    /// Return iterators of all args.
    pub(crate) fn args(&self) -> impl Iterator<Item = &Arg> {
        self.args.iter()
    }
}

// Not verified (see VERIFICATION.md): `iter_mut`, `Vec::drain`, closures, `for` loops.
impl MKeyMap {
    /// Return mutable iterators of all args.
    pub(crate) fn args_mut(&mut self) -> impl Iterator<Item = &mut Arg> {
        self.args.iter_mut()
    }

    /// Mutate every argument.
    pub(crate) fn mut_args<F>(&mut self, f: F)
    where
        F: FnMut(Arg) -> Arg,
    {
        let mut args = std::mem::take(&mut self.args);
        self.args.extend(args.drain(..).map(f));
    }

    /// We need a lazy build here since some we may change args after creating
    /// the map, you can checkout who uses `args_mut`.
    pub(crate) fn _build(&mut self) {
        // There will be at least as many keys as args, so that is a good starting point
        self.keys.reserve(self.args.len());
        for (i, arg) in self.args.iter().enumerate() {
            append_keys(&mut self.keys, arg, i);
        }
    }

    /// Remove an arg in the graph by Id, usually used by `mut_arg`. Return
    /// `Some(arg)` if removed.
    pub(crate) fn remove_by_name(&mut self, name: &str) -> Option<Arg> {
        self.args
            .iter()
            .position(|arg| arg.id == name)
            // since it's a cold function, using this wouldn't hurt much
            .map(|i| self.args.remove(i))
    }
}

impl Index<&'_ KeyType> for MKeyMap {
    type Output = Arg;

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

} // verus!

/// Generate key types for an specific Arg.
fn append_keys(keys: &mut Vec<Key>, arg: &Arg, index: usize) {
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
