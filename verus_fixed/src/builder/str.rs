#[cfg(feature = "string")]
use std::borrow::Cow;

use vstd::prelude::*;

/// A UTF-8-encoded fixed string
///
/// <div class="warning">
///
/// **NOTE:** To support dynamic values (i.e. `String`), enable the `string`
/// feature
///
/// </div>
#[verus_verify]
#[derive(Clone, Eq, PartialEq, PartialOrd, Ord, Hash)]
pub struct Str {
    name: Inner,
}

// Written out instead of `#[derive(Default)]` (the same code), which Verus ignores.
#[verus_verify]
impl Default for Str {
    #[verus_spec(ret => ensures ret == Str::spec_from_static(""))]
    fn default() -> Self {
        let ret = Self {
            name: Default::default(),
        };
        proof! {
            ret.name.lemma_field();
        }
        ret
    }
}

verus! {

// Specification of `Str` (in the configurations verified, i.e. without the `string` feature, a
// `Str` is a `&'static str`): `spec_as_str()` is that string. The field is private, so the
// accessor is `closed`; `lemma_spec_from_static` lets other modules evaluate it.
impl Str {
    /// Spec: the string this `Str` holds.
    pub closed spec fn spec_as_str(&self) -> &'static str {
        self.name.spec_str()
    }

    /// Spec: the `Str` holding `s`.
    pub closed spec fn spec_from_static(s: &'static str) -> Self {
        Str { name: Inner(s) }
    }

    /// The string of `spec_from_static(s)` is `s`.
    pub broadcast proof fn lemma_spec_from_static(s: &'static str)
        ensures
            #[trigger] Self::spec_from_static(s).spec_as_str() == s,
    {
        Inner::lemma_spec_str(s);
    }

    /// Cloning gives an equal `Str`.
    pub broadcast proof fn lemma_clone(a: &Str, r: Str)
        requires
            #[trigger] call_ensures(<Str as Clone>::clone, (a,), r),
        ensures
            r == *a,
    {
    }
}

} // verus!

#[verus_verify]
impl Str {
    #[cfg(feature = "string")]
    pub(crate) fn from_string(name: String) -> Self {
        Self {
            name: Inner::from_string(name),
        }
    }

    #[cfg(feature = "string")]
    pub(crate) fn from_ref(name: &str) -> Self {
        Self {
            name: Inner::from_ref(name),
        }
    }

    #[verus_spec(ret => ensures ret == Self::spec_from_static(name))]
    pub(crate) fn from_static_ref(name: &'static str) -> Self {
        Self {
            name: Inner::from_static_ref(name),
        }
    }

    #[verus_spec(ret => ensures ret.spec_str() == self.spec_as_str(), ret.0 == self.spec_as_str())]
    pub(crate) fn into_inner(self) -> Inner {
        proof! {
            self.name.lemma_field();
        }
        self.name
    }

    /// Get the raw string of the `Str`
    #[verus_spec(ret => ensures ret == self.spec_as_str())]
    pub fn as_str(&self) -> &str {
        self.name.as_str()
    }
}

#[verus_verify]
impl From<&'_ Self> for Str {
    fn from(id: &'_ Self) -> Self {
        id.clone()
    }
}

#[cfg(feature = "string")]
impl From<String> for Str {
    fn from(name: String) -> Self {
        Self::from_string(name)
    }
}

#[cfg(feature = "string")]
impl From<&'_ String> for Str {
    fn from(name: &'_ String) -> Self {
        Self::from_ref(name.as_str())
    }
}

#[verus_verify]
impl From<&'static str> for Str {
    fn from(name: &'static str) -> Self {
        Self::from_static_ref(name)
    }
}

#[verus_verify]
impl From<&'_ &'static str> for Str {
    fn from(name: &'_ &'static str) -> Self {
        Self::from_static_ref(name)
    }
}

#[cfg(feature = "string")]
impl From<Cow<'static, str>> for Str {
    fn from(cow: Cow<'static, str>) -> Self {
        match cow {
            Cow::Borrowed(s) => Self::from(s),
            Cow::Owned(s) => Self::from(s),
        }
    }
}

#[verus_verify]
impl From<Str> for String {
    #[verus_spec(ret => ensures ret@ == name.spec_as_str()@)]
    fn from(name: Str) -> Self {
        name.name.into_string()
    }
}

#[verus_verify]
impl From<Str> for Vec<u8> {
    #[verus_spec(ret => ensures ret@ == vstd::utf8::encode_utf8(name.spec_as_str()@))]
    fn from(name: Str) -> Self {
        String::from(name).into()
    }
}

#[verus_verify]
impl From<Str> for std::ffi::OsString {
    #[verus_spec(ret => ensures crate::trusted::spec_os_string_contents(&ret) == crate::trusted::spec_os_str_new(name.spec_as_str()))]
    fn from(name: Str) -> Self {
        String::from(name).into()
    }
}

impl From<Str> for std::path::PathBuf {
    fn from(name: Str) -> Self {
        String::from(name).into()
    }
}

impl std::fmt::Display for Str {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(self.as_str(), f)
    }
}

impl std::fmt::Debug for Str {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self.as_str(), f)
    }
}

#[verus_verify]
impl std::ops::Deref for Str {
    type Target = str;

    #[inline]
    #[verus_spec(ret => ensures ret == self.spec_as_str())]
    fn deref(&self) -> &str {
        self.as_str()
    }
}

// Verified for absence of errors only: Verus cannot type a postcondition on `as_ref` when `Str`
// implements `AsRef` for several targets (the return type is ambiguous in its `ensures`).
#[verus_verify]
impl AsRef<str> for Str {
    #[inline]
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

#[verus_verify]
impl AsRef<[u8]> for Str {
    #[inline]
    fn as_ref(&self) -> &[u8] {
        self.as_bytes()
    }
}

impl AsRef<std::ffi::OsStr> for Str {
    #[inline]
    fn as_ref(&self) -> &std::ffi::OsStr {
        (**self).as_ref()
    }
}

impl AsRef<std::path::Path> for Str {
    #[inline]
    fn as_ref(&self) -> &std::path::Path {
        std::path::Path::new(self)
    }
}

#[verus_verify]
impl std::borrow::Borrow<str> for Str {
    #[inline]
    fn borrow(&self) -> &str {
        self.as_str()
    }
}

#[verus_verify]
impl PartialEq<str> for Str {
    #[inline]
    fn eq(&self, other: &str) -> bool {
        PartialEq::eq(self.as_str(), other)
    }
}
#[verus_verify]
impl PartialEq<Str> for str {
    #[inline]
    fn eq(&self, other: &Str) -> bool {
        PartialEq::eq(self, other.as_str())
    }
}

#[verus_verify]
impl PartialEq<&'_ str> for Str {
    #[inline]
    fn eq(&self, other: &&str) -> bool {
        PartialEq::eq(self.as_str(), *other)
    }
}
#[verus_verify]
impl PartialEq<Str> for &'_ str {
    #[inline]
    fn eq(&self, other: &Str) -> bool {
        PartialEq::eq(*self, other.as_str())
    }
}

#[verus_verify]
impl PartialEq<std::ffi::OsStr> for Str {
    #[inline]
    fn eq(&self, other: &std::ffi::OsStr) -> bool {
        proof! {
            crate::trusted::axiom_os_str_eq_str(other, self.spec_as_str());
        }
        PartialEq::eq(self.as_str(), other)
    }
}
#[verus_verify]
impl PartialEq<Str> for std::ffi::OsStr {
    #[inline]
    fn eq(&self, other: &Str) -> bool {
        proof! {
            crate::trusted::axiom_os_str_eq_str(self, other.spec_as_str());
        }
        PartialEq::eq(self, other.as_str())
    }
}

#[verus_verify]
impl PartialEq<&'_ std::ffi::OsStr> for Str {
    #[inline]
    fn eq(&self, other: &&std::ffi::OsStr) -> bool {
        proof! {
            crate::trusted::axiom_os_str_eq_str(*other, self.spec_as_str());
        }
        PartialEq::eq(self.as_str(), *other)
    }
}
#[verus_verify]
impl PartialEq<Str> for &'_ std::ffi::OsStr {
    #[inline]
    fn eq(&self, other: &Str) -> bool {
        proof! {
            crate::trusted::axiom_os_str_eq_str(*self, other.spec_as_str());
        }
        PartialEq::eq(*self, other.as_str())
    }
}

#[verus_verify]
impl PartialEq<String> for Str {
    #[inline]
    fn eq(&self, other: &String) -> bool {
        PartialEq::eq(self.as_str(), other.as_str())
    }
}
#[verus_verify]
impl PartialEq<Str> for String {
    #[inline]
    fn eq(&self, other: &Str) -> bool {
        PartialEq::eq(self.as_str(), other.as_str())
    }
}

#[cfg(feature = "string")]
pub(crate) mod inner {
    #[derive(Clone)]
    pub(crate) enum Inner {
        Static(&'static str),
        Owned(Box<str>),
    }

    impl Inner {
        pub(crate) fn from_string(name: String) -> Self {
            Self::Owned(name.into_boxed_str())
        }

        pub(crate) fn from_ref(name: &str) -> Self {
            Self::Owned(Box::from(name))
        }

        pub(crate) fn from_static_ref(name: &'static str) -> Self {
            Self::Static(name)
        }

        pub(crate) fn as_str(&self) -> &str {
            match self {
                Self::Static(s) => s,
                Self::Owned(s) => s.as_ref(),
            }
        }

        pub(crate) fn into_string(self) -> String {
            match self {
                Self::Static(s) => s.to_owned(),
                Self::Owned(s) => s.into(),
            }
        }
    }
}

#[cfg(not(feature = "string"))]
pub(crate) mod inner {
    use vstd::prelude::*;

    #[verus_verify]
    pub(crate) struct Inner(pub(crate) &'static str);

    // Written out instead of `#[derive(Clone)]` (the same code): Verus gives the derived impl no
    // specification, because its field's clone is `<&str as Clone>::clone`.
    #[verus_verify]
    impl Clone for Inner {
        #[verus_spec(ret => ensures ret == *self)]
        fn clone(&self) -> Self {
            Self(self.0)
        }
    }

    verus! {

    // `spec_str` is the string held. It is a `pub` accessor (rather than the `pub(crate)` field)
    // so that the public `PartialEq` specification of `Inner` can name it.
    impl Inner {
        /// Spec: the string held.
        #[allow(unreachable_pub)]
        pub closed spec fn spec_str(&self) -> &'static str {
            self.0
        }

        /// The string held is the field.
        pub(crate) proof fn lemma_field(self)
            ensures
                self.spec_str() == self.0,
        {
        }

        /// The string held by `Inner(s)` is `s`.
        pub(crate) proof fn lemma_spec_str(s: &'static str)
            ensures
                Inner(s).spec_str() == s,
        {
        }
    }

    } // verus!

    #[verus_verify]
    impl Inner {
        #[verus_spec(ret => ensures ret.0 == name)]
        pub(crate) fn from_static_ref(name: &'static str) -> Self {
            Self(name)
        }

        #[verus_spec(ret => ensures ret == self.spec_str())]
        pub(crate) fn as_str(&self) -> &str {
            self.0
        }

        #[verus_spec(ret => ensures ret@ == self.spec_str()@)]
        pub(crate) fn into_string(self) -> String {
            self.as_str().to_owned()
        }
    }
}

pub(crate) use inner::Inner;

#[verus_verify]
impl Default for Inner {
    #[verus_spec(ret => ensures ret.spec_str() == "")]
    fn default() -> Self {
        proof! {
            Inner::lemma_spec_str("");
        }
        Self::from_static_ref("")
    }
}

#[verus_verify]
impl PartialEq for Inner {
    fn eq(&self, other: &Self) -> bool {
        self.as_str() == other.as_str()
    }
}

impl PartialOrd for Inner {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Inner {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.as_str().cmp(other.as_str())
    }
}

impl Eq for Inner {}

impl std::hash::Hash for Inner {
    #[inline]
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_str().hash(state);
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

    impl FromSpecImpl<&Str> for Str {
        open spec fn obeys_from_spec() -> bool {
            true
        }

        open spec fn from_spec(v: &Str) -> Str {
            *v
        }
    }

    impl crate::trusted::AsRefSpecImpl<str> for Str {
        open spec fn obeys_as_ref_spec() -> bool {
            true
        }

        open spec fn as_ref_spec(&self) -> &str {
            self.spec_as_str()
        }
    }

    // The bytes are not specified (`str::as_bytes` relates to the UTF-8 encoding).
    impl crate::trusted::AsRefSpecImpl<[u8]> for Str {
        open spec fn obeys_as_ref_spec() -> bool {
            false
        }

        open spec fn as_ref_spec(&self) -> &[u8] {
            arbitrary()
        }
    }

    impl FromSpecImpl<&'static str> for Str {
        open spec fn obeys_from_spec() -> bool {
            true
        }

        open spec fn from_spec(v: &'static str) -> Str {
            Str::spec_from_static(v)
        }
    }

    impl FromSpecImpl<&&'static str> for Str {
        open spec fn obeys_from_spec() -> bool {
            true
        }

        open spec fn from_spec(v: &&'static str) -> Str {
            Str::spec_from_static(*v)
        }
    }

    // A `String` with given characters cannot be named in a spec, so this `From` impl states its
    // result in its own `ensures` instead (`ret@ == name.spec_as_str()@`).
    impl FromSpecImpl<Str> for String {
        open spec fn obeys_from_spec() -> bool {
            false
        }

        open spec fn from_spec(v: Str) -> String {
            arbitrary()
        }
    }

    impl FromSpecImpl<Str> for Vec<u8> {
        open spec fn obeys_from_spec() -> bool {
            false
        }

        open spec fn from_spec(v: Str) -> Vec<u8> {
            arbitrary()
        }
    }

    impl FromSpecImpl<Str> for std::ffi::OsString {
        open spec fn obeys_from_spec() -> bool {
            false
        }

        open spec fn from_spec(v: Str) -> std::ffi::OsString {
            arbitrary()
        }
    }

    impl BorrowSpecImpl<str> for Str {
        open spec fn obeys_borrow_spec() -> bool {
            true
        }

        open spec fn borrow_spec(&self) -> &str {
            self.spec_as_str()
        }
    }

    // Equality of a `Str` with a string compares the characters.
    impl PartialEqSpecImpl<str> for Str {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &str) -> bool {
            self.spec_as_str()@ == other@
        }
    }

    impl PartialEqSpecImpl<Str> for str {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &Str) -> bool {
            self@ == other.spec_as_str()@
        }
    }

    impl PartialEqSpecImpl<&str> for Str {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &&str) -> bool {
            self.spec_as_str()@ == (*other)@
        }
    }

    impl PartialEqSpecImpl<Str> for &str {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &Str) -> bool {
            (*self)@ == other.spec_as_str()@
        }
    }

    impl PartialEqSpecImpl<String> for Str {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &String) -> bool {
            self.spec_as_str()@ == other@
        }
    }

    impl PartialEqSpecImpl<Str> for String {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &Str) -> bool {
            self@ == other.spec_as_str()@
        }
    }

    // A comparison with a platform string is one with the platform string of the characters.
    impl PartialEqSpecImpl<std::ffi::OsStr> for Str {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &std::ffi::OsStr) -> bool {
            other == crate::trusted::spec_os_str_new(self.spec_as_str())
        }
    }

    impl PartialEqSpecImpl<Str> for std::ffi::OsStr {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &Str) -> bool {
            self == crate::trusted::spec_os_str_new(other.spec_as_str())
        }
    }

    impl PartialEqSpecImpl<&std::ffi::OsStr> for Str {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &&std::ffi::OsStr) -> bool {
            *other == crate::trusted::spec_os_str_new(self.spec_as_str())
        }
    }

    impl PartialEqSpecImpl<Str> for &std::ffi::OsStr {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &Str) -> bool {
            *self == crate::trusted::spec_os_str_new(other.spec_as_str())
        }
    }

    // `Str` and `Inner` compare their characters.
    impl PartialEqSpecImpl for Str {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &Str) -> bool {
            self.spec_as_str()@ == other.spec_as_str()@
        }
    }

    impl PartialEqSpecImpl for Inner {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &Inner) -> bool {
            self.spec_str()@ == other.spec_str()@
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
