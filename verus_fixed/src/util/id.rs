use crate::builder::Str;
#[cfg(feature = "string")]
use std::borrow::Cow;
use vstd::prelude::*;

/// [`Arg`][crate::Arg] or [`ArgGroup`][crate::ArgGroup] identifier
///
/// This is used for accessing the value in [`ArgMatches`][crate::ArgMatches] or defining
/// relationships between `Arg`s and `ArgGroup`s with functions like
/// [`Arg::conflicts_with`][crate::Arg::conflicts_with].
#[verus_verify]
#[derive(Clone, Eq, PartialEq, PartialOrd, Ord, Hash)]
pub struct Id(Str);

// Written out instead of `#[derive(Default)]` (the same code), which Verus ignores.
#[verus_verify]
impl Default for Id {
    #[verus_spec(ret => ensures ret == Id::spec_new(Str::spec_from_static("")))]
    fn default() -> Self {
        Self(Default::default())
    }
}

verus! {

// Specification of `Id`: the `Str` it holds is `spec_str()`, its string `spec_as_str()`. The
// field is private, so the accessor is `closed`; `spec_new` and `lemma_spec_new` let other
// modules name an `Id` and evaluate it.
impl Id {
    /// Spec: the `Str` this `Id` holds.
    pub closed spec fn spec_str(&self) -> Str {
        self.0
    }

    /// Spec: the `Id` holding `s`.
    pub closed spec fn spec_new(s: Str) -> Id {
        Id(s)
    }

    /// The `Str` of `spec_new(s)` is `s`.
    pub broadcast proof fn lemma_spec_new(s: Str)
        ensures
            #[trigger] Self::spec_new(s).spec_str() == s,
    {
    }

    /// Cloning gives an equal `Id`.
    pub broadcast proof fn lemma_clone(a: &Id, r: Id)
        requires
            #[trigger] call_ensures(<Id as Clone>::clone, (a,), r),
        ensures
            r == *a,
    {
        broadcast use Str::lemma_clone;

    }

    /// Spec: the string of this `Id`.
    pub open spec fn spec_as_str(&self) -> &'static str {
        self.spec_str().spec_as_str()
    }
}

} // verus!

#[verus_verify]
impl Id {
    #[verus_spec(ensures Self::HELP@ == "help"@)]
    pub(crate) const HELP: &'static str = "help";
    #[verus_spec(ensures Self::VERSION@ == "version"@)]
    pub(crate) const VERSION: &'static str = "version";
    #[verus_spec(ensures Self::EXTERNAL@ == ""@)]
    pub(crate) const EXTERNAL: &'static str = "";

    #[verus_spec(ret => ensures ret == Self::spec_new(Str::spec_from_static(name)))]
    pub(crate) fn from_static_ref(name: &'static str) -> Self {
        Self(Str::from_static_ref(name))
    }

    /// Get the raw string of the `Id`
    #[verus_spec(ret => ensures ret == self.spec_as_str())]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }

    #[verus_spec(ret => ensures *ret == self.spec_str())]
    pub(crate) fn as_internal_str(&self) -> &Str {
        &self.0
    }
}

#[verus_verify]
impl From<&'_ Self> for Id {
    fn from(id: &'_ Self) -> Self {
        proof! {
            broadcast use Id::lemma_clone;
        }
        id.clone()
    }
}

#[verus_verify]
impl From<Str> for Id {
    fn from(name: Str) -> Self {
        Self(name)
    }
}

#[verus_verify]
impl From<&'_ Str> for Id {
    fn from(name: &'_ Str) -> Self {
        Self(name.into())
    }
}

#[cfg(feature = "string")]
impl From<String> for Id {
    fn from(name: String) -> Self {
        Self(name.into())
    }
}

#[cfg(feature = "string")]
impl From<&'_ String> for Id {
    fn from(name: &'_ String) -> Self {
        Self(name.into())
    }
}

#[verus_verify]
impl From<&'static str> for Id {
    fn from(name: &'static str) -> Self {
        Self(name.into())
    }
}

#[verus_verify]
impl From<&'_ &'static str> for Id {
    fn from(name: &'_ &'static str) -> Self {
        Self(name.into())
    }
}

#[verus_verify]
impl From<Id> for Str {
    fn from(name: Id) -> Self {
        name.0
    }
}

#[cfg(feature = "string")]
impl From<Cow<'static, str>> for Id {
    fn from(name: Cow<'static, str>) -> Self {
        Self(name.into())
    }
}

#[verus_verify]
impl From<Id> for String {
    #[verus_spec(ret => ensures ret@ == name.spec_as_str()@)]
    fn from(name: Id) -> Self {
        Str::from(name).into()
    }
}

impl std::fmt::Display for Id {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.as_str(), f)
    }
}

impl std::fmt::Debug for Id {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self.as_str(), f)
    }
}

#[verus_verify]
impl AsRef<str> for Id {
    #[inline]
    #[verus_spec(ret => ensures ret == self.spec_as_str())]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

#[verus_verify]
impl std::borrow::Borrow<str> for Id {
    #[inline]
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

#[verus_verify]
impl PartialEq<str> for Id {
    #[inline]
    fn eq(&self, other: &str) -> bool {
        PartialEq::eq(self.as_str(), other)
    }
}
#[verus_verify]
impl PartialEq<Id> for str {
    #[inline]
    fn eq(&self, other: &Id) -> bool {
        PartialEq::eq(self, other.as_str())
    }
}

#[verus_verify]
impl PartialEq<&'_ str> for Id {
    #[inline]
    fn eq(&self, other: &&str) -> bool {
        PartialEq::eq(self.as_str(), *other)
    }
}
#[verus_verify]
impl PartialEq<Id> for &'_ str {
    #[inline]
    fn eq(&self, other: &Id) -> bool {
        PartialEq::eq(*self, other.as_str())
    }
}

#[verus_verify]
impl PartialEq<Str> for Id {
    #[inline]
    fn eq(&self, other: &Str) -> bool {
        PartialEq::eq(self.as_str(), other.as_str())
    }
}
#[verus_verify]
impl PartialEq<Id> for Str {
    #[inline]
    fn eq(&self, other: &Id) -> bool {
        PartialEq::eq(self.as_str(), other.as_str())
    }
}

#[verus_verify]
impl PartialEq<String> for Id {
    #[inline]
    fn eq(&self, other: &String) -> bool {
        PartialEq::eq(self.as_str(), other.as_str())
    }
}
#[verus_verify]
impl PartialEq<Id> for String {
    #[inline]
    fn eq(&self, other: &Id) -> bool {
        PartialEq::eq(other, self)
    }
}

// Specifications of std traits implemented above: these impls exist only for Verus, so the module
// is excluded from normal builds.
#[cfg(verus_keep_ghost)]
mod spec_impls {
    use super::*;
    use vstd::std_specs::borrow::BorrowSpecImpl;
    use vstd::std_specs::cmp::PartialEqSpecImpl;
    use vstd::std_specs::convert::FromSpecImpl;

    verus! {

    impl FromSpecImpl<&Id> for Id {
        open spec fn obeys_from_spec() -> bool {
            true
        }

        open spec fn from_spec(v: &Id) -> Id {
            *v
        }
    }

    impl FromSpecImpl<&Str> for Id {
        open spec fn obeys_from_spec() -> bool {
            true
        }

        open spec fn from_spec(v: &Str) -> Id {
            Id::spec_new(*v)
        }
    }

    impl crate::trusted::AsRefSpecImpl<str> for Id {
        open spec fn obeys_as_ref_spec() -> bool {
            true
        }

        open spec fn as_ref_spec(&self) -> &str {
            self.spec_as_str()
        }
    }

    impl FromSpecImpl<Str> for Id {
        open spec fn obeys_from_spec() -> bool {
            true
        }

        open spec fn from_spec(v: Str) -> Id {
            Id::spec_new(v)
        }
    }

    impl FromSpecImpl<&'static str> for Id {
        open spec fn obeys_from_spec() -> bool {
            true
        }

        open spec fn from_spec(v: &'static str) -> Id {
            Id::spec_new(Str::spec_from_static(v))
        }
    }

    impl FromSpecImpl<&&'static str> for Id {
        open spec fn obeys_from_spec() -> bool {
            true
        }

        open spec fn from_spec(v: &&'static str) -> Id {
            Id::spec_new(Str::spec_from_static(*v))
        }
    }

    impl FromSpecImpl<Id> for Str {
        open spec fn obeys_from_spec() -> bool {
            true
        }

        open spec fn from_spec(v: Id) -> Str {
            v.spec_str()
        }
    }

    // A `String` with given characters cannot be named in a spec, so this `From` impl states its
    // result in its own `ensures` instead (`ret@ == name.spec_as_str()@`).
    impl FromSpecImpl<Id> for String {
        open spec fn obeys_from_spec() -> bool {
            false
        }

        open spec fn from_spec(v: Id) -> String {
            arbitrary()
        }
    }

    impl BorrowSpecImpl<str> for Id {
        open spec fn obeys_borrow_spec() -> bool {
            true
        }

        open spec fn borrow_spec(&self) -> &str {
            self.spec_as_str()
        }
    }

    // Equality of an `Id` with a string, a `Str` or an `Id` compares the characters.
    impl PartialEqSpecImpl for Id {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &Id) -> bool {
            self.spec_as_str()@ == other.spec_as_str()@
        }
    }

    impl PartialEqSpecImpl<str> for Id {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &str) -> bool {
            self.spec_as_str()@ == other@
        }
    }

    impl PartialEqSpecImpl<Id> for str {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &Id) -> bool {
            self@ == other.spec_as_str()@
        }
    }

    impl PartialEqSpecImpl<&str> for Id {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &&str) -> bool {
            self.spec_as_str()@ == (*other)@
        }
    }

    impl PartialEqSpecImpl<Id> for &str {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &Id) -> bool {
            (*self)@ == other.spec_as_str()@
        }
    }

    impl PartialEqSpecImpl<Str> for Id {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &Str) -> bool {
            self.spec_as_str()@ == other.spec_as_str()@
        }
    }

    impl PartialEqSpecImpl<Id> for Str {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &Id) -> bool {
            self.spec_as_str()@ == other.spec_as_str()@
        }
    }

    impl PartialEqSpecImpl<String> for Id {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &String) -> bool {
            self.spec_as_str()@ == other@
        }
    }

    impl PartialEqSpecImpl<Id> for String {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &Id) -> bool {
            self@ == other.spec_as_str()@
        }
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
