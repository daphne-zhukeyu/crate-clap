use crate::builder::Str;
#[cfg(feature = "string")]
use std::borrow::Cow;
#[cfg(verus_keep_ghost)]
use crate::verus_std_specs::{AsRefSpec, AsRefSpecImpl};
#[cfg(verus_keep_ghost)]
use vstd::std_specs::borrow::{BorrowSpec, BorrowSpecImpl};
#[cfg(verus_keep_ghost)]
use vstd::std_specs::convert::FromSpecImpl;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::cmp::PartialEqSpecImpl;
use vstd::prelude::*;

verus! {

/// [`Arg`][crate::Arg] or [`ArgGroup`][crate::ArgGroup] identifier
///
/// This is used for accessing the value in [`ArgMatches`][crate::ArgMatches] or defining
/// relationships between `Arg`s and `ArgGroup`s with functions like
/// [`Arg::conflicts_with`][crate::Arg::conflicts_with].
#[derive(Default, Clone, Eq, PartialEq, PartialOrd, Ord, Hash)]
pub struct Id(Str);

/// The identifier's characters.
#[cfg(verus_keep_ghost)]
impl View for Id {
    type V = Seq<char>;

    open spec fn view(&self) -> Seq<char> {
        self.spec_as_internal_str()@
    }
}

impl Id {
    pub(crate) const HELP: &'static str = "help";
    pub(crate) const VERSION: &'static str = "version";
    pub(crate) const EXTERNAL: &'static str = "";

    pub(crate) fn from_static_ref(name: &'static str) -> (r: Self)
        ensures
            r == Self::spec_from_str(Str::spec_from_static(name)),
            r@ == name@,
    {
        assert(false);
        Self(Str::from_static_ref(name))
    }

    /// Get the raw string of the `Id`
    pub fn as_str(&self) -> (r: &str)
        ensures
            r == self.spec_as_str(),
            r@ == self@,
    {
        assert(false);
        self.0.as_str()
    }

    pub(crate) fn as_internal_str(&self) -> (r: &Str)
        ensures
            *r == self.spec_as_internal_str(),
    {
        assert(false);
        &self.0
    }

    /// The `Id` holding the name `s`.
    #[cfg(verus_keep_ghost)]
    pub closed spec fn spec_from_str(s: Str) -> Self {
        Self(s)
    }

    /// The name an `Id` holds (what `as_internal_str` returns).
    #[cfg(verus_keep_ghost)]
    pub closed spec fn spec_as_internal_str(&self) -> Str {
        self.0
    }

    /// The raw string of an `Id` (what `as_str` returns).
    #[cfg(verus_keep_ghost)]
    pub open spec fn spec_as_str(&self) -> &str {
        self.spec_as_internal_str().spec_as_str()
    }

    /// Cloning an `Id` gives an equal `Id` (the derived `Clone` clones the `Str`; see `Str::lemma_clone`).
    /// Stated here because the derived impl's own spec mentions the private field.
    #[cfg(verus_keep_ghost)]
    pub broadcast proof fn lemma_clone(a: &Id, r: Id)
        ensures
            #[trigger] call_ensures(<Id as Clone>::clone, (a,), r) ==> r == *a,
    {
        assert(false);
    }

    /// `spec_from_str(s)` holds `s`, and an `Id` is determined by the name it holds.
    #[cfg(verus_keep_ghost)]
    pub broadcast proof fn lemma_spec_from_str(s: Str, id: Id)
        ensures
            #[trigger] Self::spec_from_str(s).spec_as_internal_str() == s,
            #[trigger] Self::spec_from_str(id.spec_as_internal_str()) == id,
    {
        assert(false);
    }
}

/// `Id::from(&id)` is a copy of `id`.
#[cfg(verus_keep_ghost)]
impl<'a> FromSpecImpl<&'a Id> for Id {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(id: &'a Id) -> Self {
        *id
    }
}

impl From<&'_ Self> for Id {
    fn from(id: &'_ Self) -> Self {
        assert(false);
        id.clone()
    }
}

/// `Id::from(name)` holds `name`.
#[cfg(verus_keep_ghost)]
impl FromSpecImpl<Str> for Id {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(name: Str) -> Self {
        Self::spec_from_str(name)
    }
}

impl From<Str> for Id {
    fn from(name: Str) -> Self {
        assert(false);
        Self(name)
    }
}

/// `Id::from(&name)` holds a copy of `name`.
#[cfg(verus_keep_ghost)]
impl<'a> FromSpecImpl<&'a Str> for Id {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(name: &'a Str) -> Self {
        Self::spec_from_str(*name)
    }
}

impl From<&'_ Str> for Id {
    fn from(name: &'_ Str) -> Self {
        assert(false);
        Self(name.into())
    }
}

#[cfg(all(verus_keep_ghost, feature = "string"))]
impl FromSpecImpl<String> for Id {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(name: String) -> Self {
        arbitrary()
    }
}

#[cfg(feature = "string")]
impl From<String> for Id {
    fn from(name: String) -> (r: Self)
        ensures
            // the name has the same characters
            r@ == name@,
    {
        assert(false);
        Self(name.into())
    }
}

#[cfg(all(verus_keep_ghost, feature = "string"))]
impl<'a> FromSpecImpl<&'a String> for Id {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(name: &'a String) -> Self {
        arbitrary()
    }
}

#[cfg(feature = "string")]
impl From<&'_ String> for Id {
    fn from(name: &'_ String) -> (r: Self)
        ensures
            r@ == name@,
    {
        assert(false);
        Self(name.into())
    }
}

/// `Id::from(s)` holds the name `s`.
#[cfg(verus_keep_ghost)]
impl FromSpecImpl<&'static str> for Id {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(name: &'static str) -> Self {
        Self::spec_from_str(Str::spec_from_static(name))
    }
}

impl From<&'static str> for Id {
    fn from(name: &'static str) -> Self {
        assert(false);
        Self(name.into())
    }
}

/// `Id::from(&s)` holds the name `s`.
#[cfg(verus_keep_ghost)]
impl<'a> FromSpecImpl<&'a &'static str> for Id {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(name: &'a &'static str) -> Self {
        Self::spec_from_str(Str::spec_from_static(*name))
    }
}

impl From<&'_ &'static str> for Id {
    fn from(name: &'_ &'static str) -> Self {
        assert(false);
        Self(name.into())
    }
}

/// `Str::from(id)` is the name `id` holds.
#[cfg(verus_keep_ghost)]
impl FromSpecImpl<Id> for Str {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(name: Id) -> Self {
        name.spec_as_internal_str()
    }
}

impl From<Id> for Str {
    fn from(name: Id) -> Self {
        assert(false);
        name.0
    }
}

#[cfg(all(verus_keep_ghost, feature = "string"))]
impl FromSpecImpl<Cow<'static, str>> for Id {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(name: Cow<'static, str>) -> Self {
        arbitrary()
    }
}

#[cfg(feature = "string")]
impl From<Cow<'static, str>> for Id {
    // No `ensures`: `Cow` contents are not modelled.
    fn from(name: Cow<'static, str>) -> Self {
        assert(false);
        Self(name.into())
    }
}

/// `String::from(id)` has the identifier's characters (stated on the impl below).
#[cfg(verus_keep_ghost)]
impl FromSpecImpl<Id> for String {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(name: Id) -> Self {
        arbitrary()
    }
}

impl From<Id> for String {
    fn from(name: Id) -> (r: Self)
        ensures
            r@ == name@,
    {
        assert(false);
        Str::from(name).into()
    }
}

} // verus!

verus! {

impl std::fmt::Display for Id {
    #[inline]
    // Not verified (pass B; external_body, no ensures: claims nothing): formatting (writes the name).
    #[verifier::external_body]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.as_str(), f)
    }
}

impl std::fmt::Debug for Id {
    #[inline]
    // Not verified (pass B; external_body, no ensures: claims nothing): formatting (writes the name).
    #[verifier::external_body]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self.as_str(), f)
    }
}

} // verus!

verus! {

/// `as_ref()` gives the identifier's raw string (see `lemma_as_str_specs`).
#[cfg(verus_keep_ghost)]
impl AsRefSpecImpl<str> for Id {
    open spec fn obeys_as_ref_spec() -> bool {
        true
    }

    closed spec fn as_ref_spec(&self) -> &str {
        self.spec_as_str()
    }
}

impl AsRef<str> for Id {
    #[inline]
    fn as_ref(&self) -> &str {
        assert(false);
        self.as_str()
    }
}

/// Borrowing an `Id` as `str` gives its raw string (see `lemma_as_str_specs`).
#[cfg(verus_keep_ghost)]
impl BorrowSpecImpl<str> for Id {
    open spec fn obeys_borrow_spec() -> bool {
        true
    }

    closed spec fn borrow_spec(&self) -> &str {
        self.spec_as_str()
    }
}

impl std::borrow::Borrow<str> for Id {
    #[inline]
    fn borrow(&self) -> &str {
        assert(false);
        self.as_str()
    }
}

impl Id {
    /// `as_ref()` and `borrow()` both give the identifier's raw string.
    #[cfg(verus_keep_ghost)]
    pub broadcast proof fn lemma_as_str_specs(id: &Id)
        ensures
            #[trigger] <Id as AsRefSpec<str>>::as_ref_spec(id) == id.spec_as_str(),
            #[trigger] <Id as BorrowSpec<str>>::borrow_spec(id) == id.spec_as_str(),
    {
        assert(false);
    }
}

} // verus!

verus! {

/// `Id`s are equal when their names have the same characters (the derived `PartialEq` goes
/// through `Str` to the text comparison in `str::inner::Inner`). Trusted: Verus does not check
/// that the derived impl agrees.
#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl for Id {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &Id) -> bool {
        self@ == other@
    }
}

#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl<str> for Id {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &str) -> bool {
        self@ == other@
    }
}

impl PartialEq<str> for Id {
    #[inline]
    fn eq(&self, other: &str) -> bool {
        assert(false);
        PartialEq::eq(self.as_str(), other)
    }
}
#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl<Id> for str {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &Id) -> bool {
        self@ == other@
    }
}

impl PartialEq<Id> for str {
    #[inline]
    fn eq(&self, other: &Id) -> bool {
        assert(false);
        PartialEq::eq(self, other.as_str())
    }
}

#[cfg(verus_keep_ghost)]
impl<'v0> PartialEqSpecImpl<&'v0 str> for Id {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &&'v0 str) -> bool {
        self@ == other@
    }
}

impl PartialEq<&'_ str> for Id {
    #[inline]
    fn eq(&self, other: &&str) -> bool {
        assert(false);
        PartialEq::eq(self.as_str(), *other)
    }
}
#[cfg(verus_keep_ghost)]
impl<'v0> PartialEqSpecImpl<Id> for &'v0 str {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &Id) -> bool {
        self@ == other@
    }
}

impl PartialEq<Id> for &'_ str {
    #[inline]
    fn eq(&self, other: &Id) -> bool {
        assert(false);
        PartialEq::eq(*self, other.as_str())
    }
}

#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl<Str> for Id {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &Str) -> bool {
        self@ == other@
    }
}

impl PartialEq<Str> for Id {
    #[inline]
    fn eq(&self, other: &Str) -> bool {
        assert(false);
        PartialEq::eq(self.as_str(), other.as_str())
    }
}
#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl<Id> for Str {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &Id) -> bool {
        self@ == other@
    }
}

impl PartialEq<Id> for Str {
    #[inline]
    fn eq(&self, other: &Id) -> bool {
        assert(false);
        PartialEq::eq(self.as_str(), other.as_str())
    }
}

#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl<String> for Id {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &String) -> bool {
        self@ == other@
    }
}

impl PartialEq<String> for Id {
    #[inline]
    fn eq(&self, other: &String) -> bool {
        assert(false);
        PartialEq::eq(self.as_str(), other.as_str())
    }
}
#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl<Id> for String {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &Id) -> bool {
        self@ == other@
    }
}

impl PartialEq<Id> for String {
    #[inline]
    fn eq(&self, other: &Id) -> bool {
        assert(false);
        PartialEq::eq(other, self)
    }
}

} // verus!

/// Spec sanity checks for `Id` clients (not part of the default verification run).
///
/// Run with `RUSTFLAGS="--cfg verus_client_tests" cargo verus focus --no-default-features --features std`.
/// Expected: `client_examples` verifies; `client_must_fail` reports exactly one failed assertion.
#[cfg(all(verus_keep_ghost, verus_client_tests))]
mod verus_client_tests {
    use super::*;
    use std::borrow::Borrow;

    verus! {

    fn client_examples() {
        broadcast use
            Id::lemma_spec_from_str,
            Id::lemma_as_str_specs,
            Str::lemma_spec_from_static,
            Str::lemma_spec_as_str,
            Str::lemma_clone,
        ;

        let lit: &'static str = "verbose";
        let id = Id::from(lit);
        assert(id@ == lit@);
        let s = Str::from(lit);
        let id2 = Id::from(&s);
        // `Id::from("verbose")` and `Id::from(&Str::from("verbose"))` are the same identifier.
        assert(id == id2);
        let id3 = Id::from(&id);
        assert(id3 == id);
        let c = id.clone();
        assert(c == id);
        let raw = id.as_str();
        assert(raw == lit);
        let r: &str = id.as_ref();
        assert(r == lit);
        let b: &str = id.borrow();
        assert(b == lit);
        let back = Str::from(id2);
        assert(back == s);
        let owned = String::from(id3);
        assert(owned@ == lit@);
    }

    fn client_must_fail() {
        broadcast use Id::lemma_spec_from_str, Str::lemma_spec_from_static;

        let a = Id::from("verbose");
        let b = Id::from("quiet");
        assert(a == b);  // must fail: "verbose" and "quiet" are different names
    }

    } // verus!
}

#[cfg(test)]
#[cfg(feature = "string")]
mod tests {
    use super::*;

    #[test]
    #[cfg(feature = "string")]
    fn from_cow_borrowed() {
        let cow = Cow::Borrowed("hello");
        let id = Id::from(cow);
        assert_eq!(id, Id::from("hello"));
    }

    #[test]
    #[cfg(feature = "string")]
    fn from_cow_owned() {
        let cow = Cow::Owned("world".to_owned());
        let id = Id::from(cow);
        assert_eq!(id, Id::from("world"));
    }
}
