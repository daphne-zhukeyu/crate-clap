use crate::builder::Str;
#[cfg(feature = "string")]
use std::borrow::Cow;
#[cfg(verus_keep_ghost)]
use crate::verus_std_specs::{spec_os_str_new, spec_os_string_contents, AsRefSpec, AsRefSpecImpl};
#[cfg(verus_keep_ghost)]
use vstd::std_specs::borrow::{BorrowSpec, BorrowSpecImpl};
#[cfg(verus_keep_ghost)]
use vstd::std_specs::convert::FromSpecImpl;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::cmp::PartialEqSpecImpl;
use vstd::prelude::*;

verus! {

/// A UTF-8-encoded fixed string
///
/// <div class="warning">
///
/// **NOTE:** To support dynamic values (i.e. `OsString`), enable the `string`
/// feature
///
/// </div>
#[derive(Default, Clone, Eq, PartialEq, PartialOrd, Ord, Hash)]
pub struct OsStr {
    name: Inner,
}

/// The `std::ffi::OsStr` this `OsStr` wraps. Its contents are not modelled (see
/// `verus_std_specs::ExOsStr`); specs can only say *which* `std::ffi::OsStr` it is.
#[cfg(verus_keep_ghost)]
impl View for OsStr {
    type V = &'static std::ffi::OsStr;

    closed spec fn view(&self) -> &'static std::ffi::OsStr {
        self.name@
    }
}

impl OsStr {
    #[cfg(feature = "string")]
    // No `ensures`: `OsString` contents are not modelled, so nothing relates the result to `name`.
    pub(crate) fn from_string(name: std::ffi::OsString) -> Self {
        assert(false);
        Self {
            name: Inner::from_string(name),
        }
    }

    #[cfg(feature = "string")]
    pub(crate) fn from_ref(name: &std::ffi::OsStr) -> (r: Self)
        ensures
            r@ == name,
    {
        assert(false);
        Self {
            name: Inner::from_ref(name),
        }
    }

    pub(crate) fn from_static_ref(name: &'static std::ffi::OsStr) -> (r: Self)
        ensures
            r == Self::spec_from_static(name),
            r@ == name,
    {
        assert(false);
        Self {
            name: Inner::from_static_ref(name),
        }
    }

    /// Get the raw string as an `std::ffi::OsStr`
    pub fn as_os_str(&self) -> (r: &std::ffi::OsStr)
        ensures
            r == self@,
    {
        assert(false);
        self.name.as_os_str()
    }

    /// Get the raw string as an `OsString`
    // Not verified (pass B; external_body + ensures, trusted): `<std::ffi::OsStr as ToOwned>::to_owned` has no spec.
    #[verifier::external_body]
    pub fn to_os_string(&self) -> (r: std::ffi::OsString)
        ensures
            spec_os_string_contents(&r) == self@,
    {
        self.as_os_str().to_owned()
    }

    /// The `OsStr` that wraps the static `std::ffi::OsStr` `s` (what `From<&'static std::ffi::OsStr>` builds).
    #[cfg(verus_keep_ghost)]
    pub closed spec fn spec_from_static(s: &'static std::ffi::OsStr) -> Self {
        Self { name: Inner::spec_new(s) }
    }

    /// `spec_from_static(s)` wraps `s`.
    #[cfg(verus_keep_ghost)]
    pub broadcast proof fn lemma_spec_from_static(s: &'static std::ffi::OsStr)
        ensures
            #[trigger] Self::spec_from_static(s)@ == s,
    {
        assert(false);
    }

    /// Cloning an `OsStr` gives an equal `OsStr` (follows from `inner::axiom_inner_clone`).
    #[cfg(verus_keep_ghost)]
    pub broadcast proof fn lemma_clone(a: &OsStr, r: OsStr)
        ensures
            #[trigger] call_ensures(<OsStr as Clone>::clone, (a,), r) ==> r == *a,
    {
        assert(false);
    }

    /// The `OsStr` that `From<Str>` builds: it wraps `std::ffi::OsStr::new` applied to the `Str`'s string.
    #[cfg(verus_keep_ghost)]
    pub open spec fn spec_from_str(id: Str) -> Self {
        Self::spec_from_static(spec_os_str_new(id.spec_as_str()))
    }
}

/// `OsStr::from(&s)` is a copy of `s`.
#[cfg(verus_keep_ghost)]
impl<'a> FromSpecImpl<&'a Self> for OsStr {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(id: &'a Self) -> Self {
        *id
    }
}

impl From<&'_ Self> for OsStr {
    fn from(id: &'_ Self) -> Self {
        assert(false);
        id.clone()
    }
}

/// With `string`, the result may own its copy, so the generic `From` contract is not used; the
/// impl states its result directly.
#[cfg(all(verus_keep_ghost, feature = "string"))]
impl FromSpecImpl<Str> for OsStr {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(id: Str) -> Self {
        arbitrary()
    }
}

#[cfg(feature = "string")]
impl From<Str> for OsStr {
    fn from(id: Str) -> (r: Self)
        ensures
            // wraps `std::ffi::OsStr::new` applied to the `Str`'s string
            r@ == spec_os_str_new(id.spec_as_str()),
    {
        assert(false);
        match id.into_inner() {
            crate::builder::StrInner::Static(s) => Self::from_static_ref(std::ffi::OsStr::new(s)),
            crate::builder::StrInner::Owned(s) => Self::from_ref(std::ffi::OsStr::new(s.as_ref())),
        }
    }
}

/// `OsStr::from(s)` wraps `std::ffi::OsStr::new(s.as_str())`.
#[cfg(all(verus_keep_ghost, not(feature = "string")))]
impl FromSpecImpl<Str> for OsStr {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(id: Str) -> Self {
        Self::spec_from_str(id)
    }
}

#[cfg(not(feature = "string"))]
impl From<Str> for OsStr {
    fn from(id: Str) -> Self {
        assert(false);
        Self::from_static_ref(std::ffi::OsStr::new(id.into_inner().0))
    }
}

/// `OsStr::from(&s)` is the same as `OsStr::from(s)`.
#[cfg(all(verus_keep_ghost, not(feature = "string")))]
impl<'a> FromSpecImpl<&'a Str> for OsStr {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(id: &'a Str) -> Self {
        Self::spec_from_str(*id)
    }
}

/// With `string`, see `FromSpecImpl<Str>`: the impl states its result directly.
#[cfg(all(verus_keep_ghost, feature = "string"))]
impl<'a> FromSpecImpl<&'a Str> for OsStr {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(id: &'a Str) -> Self {
        arbitrary()
    }
}

impl From<&'_ Str> for OsStr {
    fn from(id: &'_ Str) -> (r: Self)
        ensures
            r@ == spec_os_str_new(id.spec_as_str()),
    {
        assert(false);
        id.clone().into()
    }
}

#[cfg(all(verus_keep_ghost, feature = "string"))]
impl FromSpecImpl<std::ffi::OsString> for OsStr {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(name: std::ffi::OsString) -> Self {
        arbitrary()
    }
}

#[cfg(feature = "string")]
impl From<std::ffi::OsString> for OsStr {
    // No `ensures`: `OsString` contents are not modelled.
    fn from(name: std::ffi::OsString) -> Self {
        assert(false);
        Self::from_string(name)
    }
}

#[cfg(all(verus_keep_ghost, feature = "string"))]
impl<'a> FromSpecImpl<&'a std::ffi::OsString> for OsStr {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(name: &'a std::ffi::OsString) -> Self {
        arbitrary()
    }
}

#[cfg(feature = "string")]
impl From<&'_ std::ffi::OsString> for OsStr {
    // Not verified (pass B; external_body, no ensures: claims nothing): `OsString::as_os_str` has no spec.
    #[verifier::external_body]
    fn from(name: &'_ std::ffi::OsString) -> Self {
        Self::from_ref(name.as_os_str())
    }
}

#[cfg(all(verus_keep_ghost, feature = "string"))]
impl FromSpecImpl<String> for OsStr {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(name: String) -> Self {
        arbitrary()
    }
}

#[cfg(feature = "string")]
impl From<String> for OsStr {
    // Not verified (pass B; external_body, no ensures: claims nothing): `String` into `OsString` has no spec.
    #[verifier::external_body]
    fn from(name: String) -> Self {
        Self::from_string(name.into())
    }
}

#[cfg(all(verus_keep_ghost, feature = "string"))]
impl<'a> FromSpecImpl<&'a String> for OsStr {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(name: &'a String) -> Self {
        arbitrary()
    }
}

#[cfg(feature = "string")]
impl From<&'_ String> for OsStr {
    // Not verified (pass B; external_body, no ensures: claims nothing): `str` as `AsRef<std::ffi::OsStr>` has no spec.
    #[verifier::external_body]
    fn from(name: &'_ String) -> Self {
        Self::from_ref(name.as_str().as_ref())
    }
}

/// `OsStr::from(s)` wraps `s`.
#[cfg(verus_keep_ghost)]
impl FromSpecImpl<&'static std::ffi::OsStr> for OsStr {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(name: &'static std::ffi::OsStr) -> Self {
        Self::spec_from_static(name)
    }
}

impl From<&'static std::ffi::OsStr> for OsStr {
    fn from(name: &'static std::ffi::OsStr) -> Self {
        assert(false);
        Self::from_static_ref(name)
    }
}

/// `OsStr::from(&s)` wraps `s`.
#[cfg(verus_keep_ghost)]
impl<'a> FromSpecImpl<&'a &'static std::ffi::OsStr> for OsStr {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(name: &'a &'static std::ffi::OsStr) -> Self {
        Self::spec_from_static(*name)
    }
}

impl From<&'_ &'static std::ffi::OsStr> for OsStr {
    fn from(name: &'_ &'static std::ffi::OsStr) -> Self {
        assert(false);
        Self::from_static_ref(name)
    }
}

/// `OsStr::from(s)` for a static `&str` wraps `std::ffi::OsStr::new(s)`: the same text.
#[cfg(verus_keep_ghost)]
impl FromSpecImpl<&'static str> for OsStr {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(name: &'static str) -> Self {
        Self::spec_from_static(spec_os_str_new(name))
    }
}

impl From<&'static str> for OsStr {
    // Not verified (pass B; external_body + ensures via FromSpecImpl, trusted): `<str as AsRef<std::ffi::OsStr>>::as_ref` has no spec.
    #[verifier::external_body]
    fn from(name: &'static str) -> Self {
        Self::from_static_ref(name.as_ref())
    }
}

#[cfg(verus_keep_ghost)]
impl<'a> FromSpecImpl<&'a &'static str> for OsStr {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(name: &'a &'static str) -> Self {
        Self::spec_from_static(spec_os_str_new(*name))
    }
}

impl From<&'_ &'static str> for OsStr {
    // Not verified (pass B; external_body + ensures via FromSpecImpl, trusted): `<str as AsRef<std::ffi::OsStr>>::as_ref` has no spec.
    #[verifier::external_body]
    fn from(name: &'_ &'static str) -> Self {
        Self::from_static_ref((*name).as_ref())
    }
}

} // verus!

verus! {

#[cfg(feature = "string")]
impl From<Cow<'static, str>> for OsStr {
    // Not verified (pass B; external_body, no ensures: claims nothing): `Cow` variants can't be matched in specs (D3); builds from the borrowed or owned string.
    #[verifier::external_body]
    fn from(cow: Cow<'static, str>) -> Self {
        match cow {
            Cow::Borrowed(s) => Self::from(s),
            Cow::Owned(s) => Self::from(s),
        }
    }
}

} // verus!

verus! {

#[cfg(verus_keep_ghost)]
impl FromSpecImpl<OsStr> for std::ffi::OsString {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(name: OsStr) -> Self {
        arbitrary()
    }
}

impl From<OsStr> for std::ffi::OsString {
    fn from(name: OsStr) -> (r: Self)
        ensures
            spec_os_string_contents(&r) == name@,
    {
        assert(false);
        name.name.into_os_string()
    }
}

} // verus!

verus! {

impl From<OsStr> for std::path::PathBuf {
    // Not verified (pass B; external_body, no ensures: claims nothing): `PathBuf` is opaque; formatting.
    #[verifier::external_body]
    fn from(name: OsStr) -> Self {
        std::ffi::OsString::from(name).into()
    }
}

impl std::fmt::Debug for OsStr {
    #[inline]
    // Not verified (pass B; external_body, no ensures: claims nothing): `PathBuf` is opaque; formatting.
    #[verifier::external_body]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self.as_os_str(), f)
    }
}

} // verus!

verus! {

/// `OsStr`s are equal when they hold the same `std::ffi::OsStr` (the derived `PartialEq`
/// compares the `Inner`s).
#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl for OsStr {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &OsStr) -> bool {
        self@ == other@
    }
}

impl std::ops::Deref for OsStr {
    type Target = std::ffi::OsStr;

    #[inline]
    fn deref(&self) -> (r: &std::ffi::OsStr)
        ensures
            r == self@,
    {
        assert(false);
        self.as_os_str()
    }
}

/// `as_ref()` gives the wrapped `std::ffi::OsStr` (see `lemma_as_os_str_specs`).
#[cfg(verus_keep_ghost)]
impl AsRefSpecImpl<std::ffi::OsStr> for OsStr {
    open spec fn obeys_as_ref_spec() -> bool {
        true
    }

    closed spec fn as_ref_spec(&self) -> &std::ffi::OsStr {
        self.name@
    }
}

impl AsRef<std::ffi::OsStr> for OsStr {
    #[inline]
    fn as_ref(&self) -> &std::ffi::OsStr {
        assert(false);
        self.as_os_str()
    }
}

} // verus!

verus! {

impl AsRef<std::path::Path> for OsStr {
    #[inline]
    // Not verified (pass B; external_body, no ensures: claims nothing): `Path` is opaque (`Path::new` of the `OsStr`).
    #[verifier::external_body]
    fn as_ref(&self) -> &std::path::Path {
        std::path::Path::new(self)
    }
}

} // verus!

verus! {

/// Borrowing gives the wrapped `std::ffi::OsStr` (see `lemma_as_os_str_specs`).
#[cfg(verus_keep_ghost)]
impl BorrowSpecImpl<std::ffi::OsStr> for OsStr {
    open spec fn obeys_borrow_spec() -> bool {
        true
    }

    closed spec fn borrow_spec(&self) -> &std::ffi::OsStr {
        self.name@
    }
}

impl std::borrow::Borrow<std::ffi::OsStr> for OsStr {
    #[inline]
    fn borrow(&self) -> &std::ffi::OsStr {
        assert(false);
        self.as_os_str()
    }
}

impl OsStr {
    /// `as_ref()` and `borrow()` both give the wrapped `std::ffi::OsStr`.
    #[cfg(verus_keep_ghost)]
    pub broadcast proof fn lemma_as_os_str_specs(s: &OsStr)
        ensures
            #[trigger] <OsStr as AsRefSpec<std::ffi::OsStr>>::as_ref_spec(s) == s@,
            #[trigger] <OsStr as BorrowSpec<std::ffi::OsStr>>::borrow_spec(s) == s@,
    {
        assert(false);
    }
}

} // verus!

verus! {

#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl<str> for OsStr {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &str) -> bool {
        self@ == spec_os_str_new(other)
    }
}

impl PartialEq<str> for OsStr {
    #[inline]
    fn eq(&self, other: &str) -> bool {
        assert(false);
        PartialEq::eq(self.as_os_str(), other)
    }
}

} // verus!
verus! {

#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl<OsStr> for str {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &OsStr) -> bool {
        spec_os_str_new(self) == other@
    }
}

impl PartialEq<OsStr> for str {
    #[inline]
    fn eq(&self, other: &OsStr) -> bool {
        assert(false);
        PartialEq::eq(self, other.as_os_str())
    }
}

} // verus!

verus! {

#[cfg(verus_keep_ghost)]
impl<'v0> PartialEqSpecImpl<&'v0 str> for OsStr {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &&'v0 str) -> bool {
        self@ == spec_os_str_new(*other)
    }
}

impl PartialEq<&'_ str> for OsStr {
    #[inline]
    fn eq(&self, other: &&str) -> bool {
        assert(false);
        PartialEq::eq(self.as_os_str(), *other)
    }
}

} // verus!
verus! {

#[cfg(verus_keep_ghost)]
impl<'v0> PartialEqSpecImpl<OsStr> for &'v0 str {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &OsStr) -> bool {
        spec_os_str_new(*self) == other@
    }
}

impl PartialEq<OsStr> for &'_ str {
    #[inline]
    fn eq(&self, other: &OsStr) -> bool {
        assert(false);
        PartialEq::eq(*self, other.as_os_str())
    }
}

} // verus!

verus! {

#[cfg(verus_keep_ghost)]
impl<'v0> PartialEqSpecImpl<&'v0 std::ffi::OsStr> for OsStr {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &&'v0 std::ffi::OsStr) -> bool {
        self@ == *other
    }
}

impl PartialEq<&'_ std::ffi::OsStr> for OsStr {
    #[inline]
    fn eq(&self, other: &&std::ffi::OsStr) -> bool {
        assert(false);
        PartialEq::eq(self.as_os_str(), *other)
    }
}

} // verus!
verus! {

#[cfg(verus_keep_ghost)]
impl<'v0> PartialEqSpecImpl<OsStr> for &'v0 std::ffi::OsStr {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &OsStr) -> bool {
        *self == other@
    }
}

impl PartialEq<OsStr> for &'_ std::ffi::OsStr {
    #[inline]
    fn eq(&self, other: &OsStr) -> bool {
        assert(false);
        PartialEq::eq(*self, other.as_os_str())
    }
}

} // verus!

verus! {

#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl<String> for OsStr {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &String) -> bool {
        self@ == spec_os_str_new(other)
    }
}

impl PartialEq<String> for OsStr {
    #[inline]
    fn eq(&self, other: &String) -> bool {
        assert(false);
        PartialEq::eq(self.as_os_str(), other.as_str())
    }
}

} // verus!
verus! {

#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl<OsStr> for String {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &OsStr) -> bool {
        spec_os_str_new(self) == other@
    }
}

impl PartialEq<OsStr> for String {
    #[inline]
    fn eq(&self, other: &OsStr) -> bool {
        assert(false);
        PartialEq::eq(self.as_str(), other.as_os_str())
    }
}

} // verus!

verus! {

#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl<std::ffi::OsString> for OsStr {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &std::ffi::OsString) -> bool {
        self@ == spec_os_string_contents(other)
    }
}

impl PartialEq<std::ffi::OsString> for OsStr {
    #[inline]
    fn eq(&self, other: &std::ffi::OsString) -> bool {
        assert(false);
        PartialEq::eq(self.as_os_str(), other.as_os_str())
    }
}

} // verus!
verus! {

#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl<OsStr> for std::ffi::OsString {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &OsStr) -> bool {
        spec_os_string_contents(self) == other@
    }
}

impl PartialEq<OsStr> for std::ffi::OsString {
    #[inline]
    fn eq(&self, other: &OsStr) -> bool {
        assert(false);
        PartialEq::eq(self.as_os_str(), other.as_os_str())
    }
}

} // verus!

#[cfg(feature = "string")]
pub(crate) mod inner {
    use vstd::prelude::*;

    verus! {

    #[derive(Clone)]
    pub(crate) enum Inner {
        Static(&'static std::ffi::OsStr),
        Owned(Box<std::ffi::OsStr>),
    }

    /// The wrapped `std::ffi::OsStr` (borrowed from the box for an owned one).
    #[cfg(verus_keep_ghost)]
    impl View for Inner {
        type V = &'static std::ffi::OsStr;

        closed spec fn view(&self) -> &'static std::ffi::OsStr {
            match self {
                Inner::Static(s) => *s,
                Inner::Owned(b) => &**b,
            }
        }
    }

    /// Cloning an `Inner` gives an equal `Inner` (the derived impl copies the reference or the box).
    ///
    /// Trusted: as the `string`-off variant's axiom (Verus gives no spec to this derived `Clone`).
    #[cfg(verus_keep_ghost)]
    #[verifier::external_body]
    pub broadcast axiom fn axiom_inner_clone(a: &Inner, r: Inner)
        ensures
            #[trigger] call_ensures(<Inner as Clone>::clone, (a,), r) ==> r == *a,
    ;

    impl Inner {
        // Not verified (pass B; external_body, no ensures: claims nothing): `OsString::into_boxed_os_str`
        // has no spec, and `OsStr` contents are not modelled.
        #[verifier::external_body]
        pub(crate) fn from_string(name: std::ffi::OsString) -> Self {
            Self::Owned(name.into_boxed_os_str())
        }

        // Trusted body: `Box::<std::ffi::OsStr>::from` has no spec. The copy holds the same `OsStr`
        // value (equal contents; `OsStr` is opaque, so this says the views are equal).
        #[verifier::external_body]
        pub(crate) fn from_ref(name: &std::ffi::OsStr) -> (r: Self)
            ensures
                r@ == name,
        {
            Self::Owned(Box::from(name))
        }

        pub(crate) fn from_static_ref(name: &'static std::ffi::OsStr) -> (r: Self)
            ensures
                r == Self::spec_new(name),
        {
            assert(false);
            Self::Static(name)
        }

        pub(crate) fn as_os_str(&self) -> (r: &std::ffi::OsStr)
            ensures
                r == self@,
        {
            assert(false);
            match self {
                Self::Static(s) => s,
                Self::Owned(s) => s.as_ref(),
            }
        }

        // Not verified (pass B; external_body + ensures, trusted): `<std::ffi::OsStr as ToOwned>::to_owned` has no spec.
        #[verifier::external_body]
        pub(crate) fn into_os_string(self) -> (r: std::ffi::OsString)
            ensures
                crate::verus_std_specs::spec_os_string_contents(&r) == self@,
        {
            self.as_os_str().to_owned()
        }

        /// The `Inner` wrapping `s`.
        #[cfg(verus_keep_ghost)]
        pub(crate) closed spec fn spec_new(s: &'static std::ffi::OsStr) -> Self {
            Inner::Static(s)
        }

        /// `spec_new(s)` wraps `s`.
        #[cfg(verus_keep_ghost)]
        pub(crate) broadcast proof fn lemma_spec_new(s: &'static std::ffi::OsStr)
            ensures
                #[trigger] Self::spec_new(s)@ == s,
        {
            assert(false);
        }
    }

    } // verus!
}

#[cfg(not(feature = "string"))]
pub(crate) mod inner {
    use vstd::prelude::*;

    verus! {

    #[derive(Clone)]
    pub(crate) struct Inner(&'static std::ffi::OsStr);

    /// The wrapped `std::ffi::OsStr`.
    #[cfg(verus_keep_ghost)]
    impl View for Inner {
        type V = &'static std::ffi::OsStr;

        closed spec fn view(&self) -> &'static std::ffi::OsStr {
            self.0
        }
    }

    /// Cloning an `Inner` gives an equal `Inner` (the derived impl copies the reference).
    ///
    /// Trusted: as `str::inner::axiom_inner_clone` (Verus gives no spec to a derived `Clone`
    /// with a reference field). With it, `OsStr`'s derived `Clone` gives `r == *self`.
    #[cfg(verus_keep_ghost)]
    #[verifier::external_body]
    pub broadcast axiom fn axiom_inner_clone(a: &Inner, r: Inner)
        ensures
            #[trigger] call_ensures(<Inner as Clone>::clone, (a,), r) ==> r == *a,
    ;

    impl Inner {
        pub(crate) fn from_static_ref(name: &'static std::ffi::OsStr) -> (r: Self)
            ensures
                r == Self::spec_new(name),
        {
            assert(false);
            Self(name)
        }

        pub(crate) fn as_os_str(&self) -> (r: &std::ffi::OsStr)
            ensures
                r == self@,
        {
            assert(false);
            self.0
        }

        // Not verified (pass B; external_body + ensures, trusted): `<std::ffi::OsStr as ToOwned>::to_owned` has no spec.
        #[verifier::external_body]
        pub(crate) fn into_os_string(self) -> (r: std::ffi::OsString)
            ensures
                crate::verus_std_specs::spec_os_string_contents(&r) == self@,
        {
            self.as_os_str().to_owned()
        }

        /// The `Inner` wrapping `s`.
        #[cfg(verus_keep_ghost)]
        pub(crate) closed spec fn spec_new(s: &'static std::ffi::OsStr) -> Self {
            Self(s)
        }

        /// `spec_new(s)` wraps `s`.
        #[cfg(verus_keep_ghost)]
        pub(crate) broadcast proof fn lemma_spec_new(s: &'static std::ffi::OsStr)
            ensures
                #[trigger] Self::spec_new(s)@ == s,
        {
            assert(false);
        }
    }

    } // verus!
}

pub(crate) use inner::Inner;

verus! {

impl Default for Inner {
    fn default() -> (r: Self)
        ensures
            r@ == spec_os_str_new(""),
    {
        assert(false);
        Self::from_static_ref(std::ffi::OsStr::new(""))
    }
}

/// Two `Inner`s are equal when they hold the same `std::ffi::OsStr` (static or owned alike).
#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl for Inner {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &Inner) -> bool {
        self@ == other@
    }
}

impl PartialEq for Inner {
    fn eq(&self, other: &Self) -> bool {
        assert(false);
        self.as_os_str() == other.as_os_str()
    }
}

} // verus!

verus! {

impl PartialOrd for Inner {
    // Not verified (pass B; external_body, no ensures: claims nothing): orders/hashes by the `OsStr` (no specs for `OsStr::cmp`/`hash`).
    #[verifier::external_body]
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Inner {
    // Not verified (pass B; external_body, no ensures: claims nothing): orders/hashes by the `OsStr` (no specs for `OsStr::cmp`/`hash`).
    #[verifier::external_body]
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.as_os_str().cmp(other.as_os_str())
    }
}

impl Eq for Inner {}

impl std::hash::Hash for Inner {
    #[inline]
    // Not verified (pass B; external_body, no ensures: claims nothing): orders/hashes by the `OsStr` (no specs for `OsStr::cmp`/`hash`).
    #[verifier::external_body]
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_os_str().hash(state);
    }
}

} // verus!

/// Spec sanity checks for `OsStr` clients (not part of the default verification run).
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
            OsStr::lemma_spec_from_static,
            OsStr::lemma_as_os_str_specs,
            inner::axiom_inner_clone,
            crate::builder::str::inner::axiom_inner_clone,
        ;

        let lit: &'static str = "hello";
        let s = Str::from(lit);
        let o = OsStr::from(&s);
        // From<&Str> and From<Str> agree: both wrap `std::ffi::OsStr::new` of the same string
        // (with `string`, possibly as different owned copies, so compare the views).
        let o2 = OsStr::from(s);
        assert(o@ == o2@);
        assert(o@ == spec_os_str_new(Str::spec_from_static(lit).spec_as_str()));
        let raw: &std::ffi::OsStr = o.as_os_str();
        assert(raw == o@);
        let back = OsStr::from(raw_static());
        assert(back@ == raw_static_spec());
        let c = OsStr::from(&back);
        assert(c == back);
        let d: &std::ffi::OsStr = &*c;
        assert(d == back@);
        let r: &std::ffi::OsStr = c.as_ref();
        assert(r == back@);
        let b: &std::ffi::OsStr = c.borrow();
        assert(b == back@);
    }

    #[verifier::external_body]
    fn raw_static() -> (r: &'static std::ffi::OsStr)
        ensures
            r == raw_static_spec(),
    {
        std::ffi::OsStr::new("x")
    }

    uninterp spec fn raw_static_spec() -> &'static std::ffi::OsStr;

    fn client_must_fail() {
        broadcast use OsStr::lemma_spec_from_static;

        let a = OsStr::from(raw_static());
        let s = Str::from("hello");
        let o = OsStr::from(s);
        assert(a == o);  // must fail: nothing says `OsStr::new("hello")` is the `raw_static()` value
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
        let osstr = OsStr::from(cow);
        assert_eq!(osstr, OsStr::from("hello"));
    }

    #[test]
    #[cfg(feature = "string")]
    fn from_cow_owned() {
        let cow = Cow::Owned("world".to_owned());
        let osstr = OsStr::from(cow);
        assert_eq!(osstr, OsStr::from("world"));
    }
}
