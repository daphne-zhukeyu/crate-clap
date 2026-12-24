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

/// A UTF-8-encoded fixed string
///
/// <div class="warning">
///
/// **NOTE:** To support dynamic values (i.e. `String`), enable the `string`
/// feature
///
/// </div>
#[derive(Default, Clone, Eq, PartialEq, PartialOrd, Ord, Hash)]
pub struct Str {
    name: Inner,
}

/// The string's characters.
#[cfg(verus_keep_ghost)]
impl View for Str {
    type V = Seq<char>;

    closed spec fn view(&self) -> Seq<char> {
        self.name@
    }
}

impl Str {
    #[cfg(feature = "string")]
    pub(crate) fn from_string(name: String) -> (r: Self)
        ensures
            r@ == name@,
    {
        assert(false);
        Self {
            name: Inner::from_string(name),
        }
    }

    #[cfg(feature = "string")]
    pub(crate) fn from_ref(name: &str) -> (r: Self)
        ensures
            r@ == name@,
    {
        assert(false);
        Self {
            name: Inner::from_ref(name),
        }
    }

    pub(crate) fn from_static_ref(name: &'static str) -> (r: Self)
        ensures
            r == Self::spec_from_static(name),
            r@ == name@,
    {
        assert(false);
        Self {
            name: Inner::from_static_ref(name),
        }
    }

    pub(crate) fn into_inner(self) -> (r: Inner)
        ensures
            r@ == self@,
            r.spec_as_str() == self.spec_as_str(),
    {
        assert(false);
        self.name
    }

    /// Get the raw string of the `Str`
    pub fn as_str(&self) -> (r: &str)
        ensures
            r == self.spec_as_str(),
            r@ == self@,
    {
        assert(false);
        self.name.as_str()
    }

    /// The `Str` that wraps the static string `s` (what `From<&'static str>` builds).
    #[cfg(verus_keep_ghost)]
    pub closed spec fn spec_from_static(s: &'static str) -> Self {
        Self { name: Inner::spec_from_static(s) }
    }

    /// `spec_from_static(s)` wraps `s`, so it holds exactly the characters of `s`.
    #[cfg(verus_keep_ghost)]
    pub broadcast proof fn lemma_spec_from_static(s: &'static str)
        ensures
            #[trigger] Self::spec_from_static(s)@ == s@,
            Self::spec_from_static(s).spec_as_str() == s,
    {
        assert(false);
    }

    /// The static string a `Str` wraps (what `as_str` returns).
    #[cfg(verus_keep_ghost)]
    pub closed spec fn spec_as_str(&self) -> &str {
        self.name.spec_as_str()
    }

    /// Cloning a `Str` gives an equal `Str` (follows from `inner::axiom_inner_clone`).
    #[cfg(verus_keep_ghost)]
    pub broadcast proof fn lemma_clone(a: &Str, r: Str)
        ensures
            #[trigger] call_ensures(<Str as Clone>::clone, (a,), r) ==> r == *a,
    {
        assert(false);
    }

    /// A `Str`'s characters are those of the string it wraps.
    #[cfg(verus_keep_ghost)]
    pub broadcast proof fn lemma_spec_as_str(s: &Str)
        ensures
            #[trigger] s.spec_as_str()@ == s@,
    {
        assert(false);
    }
}

/// `Str::from(&s)` is a copy of `s`.
#[cfg(verus_keep_ghost)]
impl<'a> FromSpecImpl<&'a Str> for Str {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(id: &'a Str) -> Self {
        *id
    }
}

impl From<&'_ Self> for Str {
    fn from(id: &'_ Self) -> Self {
        assert(false);
        id.clone()
    }
}

/// An owned copy has no spec-level constructor, so the impl states its result directly.
#[cfg(all(verus_keep_ghost, feature = "string"))]
impl FromSpecImpl<String> for Str {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(name: String) -> Self {
        arbitrary()
    }
}

#[cfg(feature = "string")]
impl From<String> for Str {
    fn from(name: String) -> (r: Self)
        ensures
            // the same characters
            r@ == name@,
    {
        assert(false);
        Self::from_string(name)
    }
}

#[cfg(all(verus_keep_ghost, feature = "string"))]
impl<'a> FromSpecImpl<&'a String> for Str {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(name: &'a String) -> Self {
        arbitrary()
    }
}

#[cfg(feature = "string")]
impl From<&'_ String> for Str {
    fn from(name: &'_ String) -> (r: Self)
        ensures
            r@ == name@,
    {
        assert(false);
        Self::from_ref(name.as_str())
    }
}

/// `Str::from(s)` wraps the static string `s`.
#[cfg(verus_keep_ghost)]
impl FromSpecImpl<&'static str> for Str {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(name: &'static str) -> Self {
        Str::spec_from_static(name)
    }
}

impl From<&'static str> for Str {
    fn from(name: &'static str) -> Self {
        assert(false);
        Self::from_static_ref(name)
    }
}

/// `Str::from(&s)` wraps the static string `s`.
#[cfg(verus_keep_ghost)]
impl<'a> FromSpecImpl<&'a &'static str> for Str {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(name: &'a &'static str) -> Self {
        Str::spec_from_static(*name)
    }
}

impl From<&'_ &'static str> for Str {
    fn from(name: &'_ &'static str) -> Self {
        assert(false);
        Self::from_static_ref(name)
    }
}

#[cfg(all(verus_keep_ghost, feature = "string"))]
impl FromSpecImpl<Cow<'static, str>> for Str {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(cow: Cow<'static, str>) -> Self {
        arbitrary()
    }
}

#[cfg(feature = "string")]
impl From<Cow<'static, str>> for Str {
    // Not verified (pass B; external_body, no ensures: claims nothing): matches on `Cow`'s variants,
    // which Verus does not know (`Cow` is accepted only as an opaque type).
    #[verifier::external_body]
    fn from(cow: Cow<'static, str>) -> Self {
        match cow {
            Cow::Borrowed(s) => Self::from(s),
            Cow::Owned(s) => Self::from(s),
        }
    }
}

/// No spec-level `String` constructor exists, so the generic `From` contract is not used here;
/// the impl states its result directly.
#[cfg(verus_keep_ghost)]
impl FromSpecImpl<Str> for String {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(name: Str) -> Self {
        arbitrary()
    }
}

impl From<Str> for String {
    fn from(name: Str) -> (r: Self)
        ensures
            // the same characters, as an owned `String`
            r@ == name@,
    {
        assert(false);
        name.name.into_string()
    }
}

/// What `#[derive(Default)]` gives: the empty name (`Inner::default()` is `from_static_ref("")`).
///
/// Trusted: Verus treats a derived `Default` impl as external, and `Inner`'s `Default` is outside
/// `verus!`. **Why:** `Command::default` uses `Str::default()`.
#[cfg(verus_keep_ghost)]
pub assume_specification[ <Str as Default>::default ]() -> (r: Str)
    ensures
        r == Str::spec_from_static(""),
;

} // verus!

verus! {

#[cfg(verus_keep_ghost)]
impl FromSpecImpl<Str> for Vec<u8> {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(name: Str) -> Self {
        arbitrary()
    }
}

impl From<Str> for Vec<u8> {
    // Not verified (pass B; external_body + ensures, trusted): `String` into `Vec<u8>` has no spec.
    #[verifier::external_body]
    fn from(name: Str) -> (r: Self)
        ensures
            // the UTF-8 bytes of the name
            r@ == vstd::string::StringSliceAdditionalSpecFns::spec_bytes(name.spec_as_str()),
    {
        String::from(name).into()
    }
}

#[cfg(verus_keep_ghost)]
impl FromSpecImpl<Str> for std::ffi::OsString {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(name: Str) -> Self {
        arbitrary()
    }
}

impl From<Str> for std::ffi::OsString {
    // Not verified (pass B; external_body + ensures, trusted): `<String as Into<std::ffi::OsString>>::into` has no spec.
    #[verifier::external_body]
    fn from(name: Str) -> (r: Self)
        ensures
            crate::verus_std_specs::spec_os_string_contents(&r)
                == crate::verus_std_specs::spec_os_str_new(name.spec_as_str()),
    {
        String::from(name).into()
    }
}

} // verus!

verus! {

impl From<Str> for std::path::PathBuf {
    // Not verified (pass B; external_body, no ensures: claims nothing): `PathBuf` is opaque (the path is the name's text).
    #[verifier::external_body]
    fn from(name: Str) -> Self {
        String::from(name).into()
    }
}

impl std::fmt::Display for Str {
    #[inline]
    // Not verified (pass B; external_body, no ensures: claims nothing): formatting (writes the name).
    #[verifier::external_body]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.as_str(), f)
    }
}

impl std::fmt::Debug for Str {
    #[inline]
    // Not verified (pass B; external_body, no ensures: claims nothing): formatting (writes the name, quoted).
    #[verifier::external_body]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self.as_str(), f)
    }
}

} // verus!

verus! {

impl std::ops::Deref for Str {
    type Target = str;

    #[inline]
    fn deref(&self) -> (r: &str)
        ensures
            r == self.spec_as_str(),
            r@ == self@,
    {
        assert(false);
        self.as_str()
    }
}

/// `as_ref()` gives the `Str`'s own characters (see `lemma_as_str_specs`).
#[cfg(verus_keep_ghost)]
impl AsRefSpecImpl<str> for Str {
    open spec fn obeys_as_ref_spec() -> bool {
        true
    }

    closed spec fn as_ref_spec(&self) -> &str {
        self.name.spec_as_str()
    }
}

impl AsRef<str> for Str {
    #[inline]
    fn as_ref(&self) -> &str {
        assert(false);
        self.as_str()
    }
}

} // verus!

verus! {

impl AsRef<[u8]> for Str {
    #[inline]
    // Not verified (pass B; external_body, no ensures: claims nothing): `str::as_bytes` (the name's UTF-8 bytes); `AsRefSpecImpl` can't build a `&[u8]` spec value.
    #[verifier::external_body]
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}


/// `as_ref()` gives the `Str`'s text as an `OsStr` (what `std::ffi::OsStr::new` gives for it).
#[cfg(verus_keep_ghost)]
impl AsRefSpecImpl<std::ffi::OsStr> for Str {
    open spec fn obeys_as_ref_spec() -> bool {
        true
    }

    open spec fn as_ref_spec(&self) -> &std::ffi::OsStr {
        crate::verus_std_specs::spec_os_str_new(self.spec_as_str())
    }
}

impl AsRef<std::ffi::OsStr> for Str {
    // Not verified (pass B; external_body + ensures via AsRefSpecImpl, trusted): `<str as AsRef<std::ffi::OsStr>>::as_ref` has no spec.
    #[verifier::external_body]
    #[inline]
    fn as_ref(&self) -> &std::ffi::OsStr {
        (**self).as_ref()
    }
}


impl AsRef<std::path::Path> for Str {
    #[inline]
    // Not verified (pass B; external_body, no ensures: claims nothing): `Path` is opaque (`Path::new` of the name).
    #[verifier::external_body]
    fn as_ref(&self) -> &std::path::Path {
        std::path::Path::new(self)
    }
}

} // verus!

verus! {

/// Borrowing a `Str` as `str` gives its characters (see `lemma_as_str_specs`).
#[cfg(verus_keep_ghost)]
impl BorrowSpecImpl<str> for Str {
    open spec fn obeys_borrow_spec() -> bool {
        true
    }

    closed spec fn borrow_spec(&self) -> &str {
        self.name.spec_as_str()
    }
}

impl std::borrow::Borrow<str> for Str {
    #[inline]
    fn borrow(&self) -> &str {
        assert(false);
        self.as_str()
    }
}

impl Str {
    /// `as_ref()` and `borrow()` both give the `Str`'s characters.
    #[cfg(verus_keep_ghost)]
    pub broadcast proof fn lemma_as_str_specs(s: &Str)
        ensures
            #[trigger] <Str as AsRefSpec<str>>::as_ref_spec(s)@ == s@,
            #[trigger] <Str as BorrowSpec<str>>::borrow_spec(s)@ == s@,
    {
        assert(false);
    }
}

} // verus!

verus! {

/// `Str`s are equal when they hold the same characters (the derived `PartialEq` compares the
/// `Inner`s, which compare text).
#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl for Str {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &Str) -> bool {
        self@ == other@
    }
}

#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl<str> for Str {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &str) -> bool {
        self@ == other@
    }
}

impl PartialEq<str> for Str {
    #[inline]
    fn eq(&self, other: &str) -> bool {
        assert(false);
        PartialEq::eq(self.as_str(), other)
    }
}
#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl<Str> for str {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &Str) -> bool {
        self@ == other@
    }
}

impl PartialEq<Str> for str {
    #[inline]
    fn eq(&self, other: &Str) -> bool {
        assert(false);
        PartialEq::eq(self, other.as_str())
    }
}

#[cfg(verus_keep_ghost)]
impl<'v0> PartialEqSpecImpl<&'v0 str> for Str {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &&'v0 str) -> bool {
        self@ == other@
    }
}

impl PartialEq<&'_ str> for Str {
    #[inline]
    fn eq(&self, other: &&str) -> bool {
        assert(false);
        PartialEq::eq(self.as_str(), *other)
    }
}
#[cfg(verus_keep_ghost)]
impl<'v0> PartialEqSpecImpl<Str> for &'v0 str {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &Str) -> bool {
        self@ == other@
    }
}

impl PartialEq<Str> for &'_ str {
    #[inline]
    fn eq(&self, other: &Str) -> bool {
        assert(false);
        PartialEq::eq(*self, other.as_str())
    }
}

} // verus!

verus! {

#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl<std::ffi::OsStr> for Str {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &std::ffi::OsStr) -> bool {
        crate::verus_std_specs::spec_os_str_new(self.spec_as_str()) == other
    }
}

impl PartialEq<std::ffi::OsStr> for Str {
    #[inline]
    fn eq(&self, other: &std::ffi::OsStr) -> bool {
        assert(false);
        PartialEq::eq(self.as_str(), other)
    }
}

} // verus!
verus! {

#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl<Str> for std::ffi::OsStr {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &Str) -> bool {
        self == crate::verus_std_specs::spec_os_str_new(other.spec_as_str())
    }
}

impl PartialEq<Str> for std::ffi::OsStr {
    #[inline]
    fn eq(&self, other: &Str) -> bool {
        assert(false);
        PartialEq::eq(self, other.as_str())
    }
}

} // verus!

verus! {

#[cfg(verus_keep_ghost)]
impl<'v0> PartialEqSpecImpl<&'v0 std::ffi::OsStr> for Str {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &&'v0 std::ffi::OsStr) -> bool {
        crate::verus_std_specs::spec_os_str_new(self.spec_as_str()) == *other
    }
}

impl PartialEq<&'_ std::ffi::OsStr> for Str {
    #[inline]
    fn eq(&self, other: &&std::ffi::OsStr) -> bool {
        assert(false);
        PartialEq::eq(self.as_str(), *other)
    }
}

} // verus!
verus! {

#[cfg(verus_keep_ghost)]
impl<'v0> PartialEqSpecImpl<Str> for &'v0 std::ffi::OsStr {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &Str) -> bool {
        *self == crate::verus_std_specs::spec_os_str_new(other.spec_as_str())
    }
}

impl PartialEq<Str> for &'_ std::ffi::OsStr {
    #[inline]
    fn eq(&self, other: &Str) -> bool {
        assert(false);
        PartialEq::eq(*self, other.as_str())
    }
}

} // verus!

verus! {

#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl<String> for Str {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &String) -> bool {
        self@ == other@
    }
}

impl PartialEq<String> for Str {
    #[inline]
    fn eq(&self, other: &String) -> bool {
        assert(false);
        PartialEq::eq(self.as_str(), other.as_str())
    }
}
#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl<Str> for String {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &Str) -> bool {
        self@ == other@
    }
}

impl PartialEq<Str> for String {
    #[inline]
    fn eq(&self, other: &Str) -> bool {
        assert(false);
        PartialEq::eq(self.as_str(), other.as_str())
    }
}

} // verus!

#[cfg(feature = "string")]
pub(crate) mod inner {
    use vstd::prelude::*;

    verus! {

    #[derive(Clone)]
    pub(crate) enum Inner {
        Static(&'static str),
        Owned(Box<str>),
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

    /// The wrapped string's characters.
    #[cfg(verus_keep_ghost)]
    impl View for Inner {
        type V = Seq<char>;

        closed spec fn view(&self) -> Seq<char> {
            self.spec_as_str()@
        }
    }

    impl Inner {
        /// The string an `Inner` holds (what `as_str` returns).
        #[cfg(verus_keep_ghost)]
        pub(crate) closed spec fn spec_as_str(&self) -> &str {
            match self {
                Inner::Static(s) => *s,
                Inner::Owned(b) => &**b,
            }
        }

        /// The `Inner` that wraps the static string `s`.
        #[cfg(verus_keep_ghost)]
        pub(crate) closed spec fn spec_from_static(s: &'static str) -> Self {
            Inner::Static(s)
        }

        // Trusted body: `String::into_boxed_str` has no spec.
        #[verifier::external_body]
        pub(crate) fn from_string(name: String) -> (r: Self)
            ensures
                r@ == name@,
        {
            Self::Owned(name.into_boxed_str())
        }

        // Trusted body: `Box::<str>::from(&str)` has no spec.
        #[verifier::external_body]
        pub(crate) fn from_ref(name: &str) -> (r: Self)
            ensures
                r@ == name@,
        {
            Self::Owned(Box::from(name))
        }

        pub(crate) fn from_static_ref(name: &'static str) -> (r: Self)
            ensures
                r == Self::spec_from_static(name),
                r@ == name@,
        {
            assert(false);
            Self::Static(name)
        }

        pub(crate) fn as_str(&self) -> (r: &str)
            ensures
                r == self.spec_as_str(),
                r@ == self@,
        {
            assert(false);
            match self {
                Self::Static(s) => s,
                Self::Owned(s) => s.as_ref(),
            }
        }

        // Trusted body: `Box<str>` into `String` has no spec.
        #[verifier::external_body]
        pub(crate) fn into_string(self) -> (r: String)
            ensures
                r@ == self@,
        {
            match self {
                Self::Static(s) => s.to_owned(),
                Self::Owned(s) => s.into(),
            }
        }
    }

    } // verus!
}

#[cfg(not(feature = "string"))]
pub(crate) mod inner {
    use vstd::prelude::*;

    verus! {

    #[derive(Clone)]
    pub(crate) struct Inner(pub(crate) &'static str);

    /// Cloning an `Inner` gives an equal `Inner` (the derived impl copies the `&'static str`).
    ///
    /// Trusted: Verus's autoderive gives no spec to a derived `Clone` with a reference field
    /// ("autoderive `Clone` impl does not take the form Verus expects"), so this states the
    /// derived impl's behaviour. With it, `Str`'s (and `Id`'s) derived `Clone` give `r == *self`.
    #[cfg(verus_keep_ghost)]
    #[verifier::external_body]
    pub broadcast axiom fn axiom_inner_clone(a: &Inner, r: Inner)
        ensures
            #[trigger] call_ensures(<Inner as Clone>::clone, (a,), r) ==> r == *a,
    ;

    /// The wrapped string's characters.
    #[cfg(verus_keep_ghost)]
    impl View for Inner {
        type V = Seq<char>;

        closed spec fn view(&self) -> Seq<char> {
            self.0@
        }
    }

    impl Inner {
        /// The string an `Inner` holds (what `as_str` returns).
        #[cfg(verus_keep_ghost)]
        pub(crate) closed spec fn spec_as_str(&self) -> &str {
            self.0
        }

        /// The `Inner` that wraps the static string `s`.
        #[cfg(verus_keep_ghost)]
        pub(crate) closed spec fn spec_from_static(s: &'static str) -> Self {
            Inner(s)
        }

        pub(crate) fn from_static_ref(name: &'static str) -> (r: Self)
            ensures
                r.0 == name,
                r@ == name@,
        {
            assert(false);
            Self(name)
        }

        pub(crate) fn as_str(&self) -> (r: &str)
            ensures
                r == self.0,
                r@ == self@,
        {
            assert(false);
            self.0
        }

        pub(crate) fn into_string(self) -> (r: String)
            ensures
                r@ == self@,
        {
            assert(false);
            self.as_str().to_owned()
        }
    }

    } // verus!
}

pub(crate) use inner::Inner;

verus! {

impl Default for Inner {
    fn default() -> (r: Self)
        ensures
            r@ == ""@,
    {
        assert(false);
        Self::from_static_ref("")
    }
}

/// Two `Inner`s are equal when they hold the same characters (static or owned alike).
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
        self.as_str() == other.as_str()
    }
}

} // verus!

verus! {

impl PartialOrd for Inner {
    // Not verified (pass B; external_body, no ensures: claims nothing): orders/hashes by the text (`str::cmp`, `str::hash` have no specs).
    #[verifier::external_body]
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Inner {
    // Not verified (pass B; external_body, no ensures: claims nothing): orders/hashes by the text (`str::cmp`, `str::hash` have no specs).
    #[verifier::external_body]
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.as_str().cmp(other.as_str())
    }
}

impl Eq for Inner {}

impl std::hash::Hash for Inner {
    #[inline]
    // Not verified (pass B; external_body, no ensures: claims nothing): orders/hashes by the text (`str::cmp`, `str::hash` have no specs).
    #[verifier::external_body]
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_str().hash(state);
    }
}

} // verus!

/// Spec sanity checks for `Str` clients (not part of the default verification run).
///
/// Run with `RUSTFLAGS="--cfg verus_client_tests" cargo verus focus --no-default-features --features std`.
/// Expected: `client_examples` verifies; `client_must_fail` reports exactly one failed assertion.
#[cfg(all(verus_keep_ghost, verus_client_tests))]
mod verus_client_tests {
    use super::*;
    use std::borrow::Borrow;

    verus! {

    fn client_examples() {
        broadcast use Str::lemma_spec_from_static, Str::lemma_spec_as_str, Str::lemma_as_str_specs, inner::axiom_inner_clone;

        let lit: &'static str = "hello";
        let s = Str::from(lit);
        assert(s@ == lit@);
        let t = Str::from(&s);
        assert(t@ == s@);
        let c = s.clone();
        assert(c == s);
        let a = s.as_str();
        assert(a@ == lit@);
        let d: &str = &*s;
        assert(d@ == lit@);
        let r: &str = s.as_ref();
        assert(r@ == lit@);
        let b: &str = s.borrow();
        assert(b@ == lit@);
        let owned = String::from(s);
        assert(owned@ == lit@);
    }

    fn client_must_fail() {
        broadcast use Str::lemma_spec_from_static;

        let lit: &'static str = "hello";
        let other: &'static str = "world";
        let s = Str::from(lit);
        let a = s.as_str();
        assert(a@ == other@);  // must fail: `s` holds the characters of "hello"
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
        let str = Str::from(cow);
        assert_eq!(str, Str::from("hello"));
    }

    #[test]
    #[cfg(feature = "string")]
    fn from_cow_owned() {
        let cow = Cow::Owned("world".to_owned());
        let str = Str::from(cow);
        assert_eq!(str, Str::from("world"));
    }
}
