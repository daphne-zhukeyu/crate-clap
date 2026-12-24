use crate::builder::Str;
#[cfg(feature = "string")]
use std::borrow::Cow;
use vstd::prelude::*;

/// A UTF-8-encoded fixed string
///
/// <div class="warning">
///
/// **NOTE:** To support dynamic values (i.e. `OsString`), enable the `string`
/// feature
///
/// </div>
#[verus_verify]
#[derive(Default, Clone, Eq, PartialEq, PartialOrd, Ord, Hash)]
pub struct OsStr {
    name: Inner,
}

verus! {

// Specification of `OsStr` (without the `string` feature: a `&'static std::ffi::OsStr`):
// `spec_as_os_str()` is the platform string held, an opaque value.
impl OsStr {
    /// Spec: the platform string this `OsStr` holds.
    pub closed spec fn spec_as_os_str(&self) -> &'static std::ffi::OsStr {
        self.name.spec_os_str()
    }

    /// Spec: the `OsStr` holding `s`.
    pub closed spec fn spec_from_static(s: &'static std::ffi::OsStr) -> Self {
        OsStr { name: Inner::spec_new(s) }
    }

    /// Spec: the `OsStr` that a string converts to: it holds `std::ffi::OsStr::new(s)`.
    pub open spec fn spec_from_str(s: &'static str) -> Self {
        Self::spec_from_static(crate::trusted::spec_os_str_new(s))
    }

    /// Equal texts give equal `OsStr`s.
    pub broadcast proof fn lemma_spec_from_str_text(a: &'static str, b: &'static str)
        requires
            a@ == b@,
        ensures
            #[trigger] Self::spec_from_str(a) == #[trigger] Self::spec_from_str(b),
    {
        crate::trusted::axiom_os_str_new_text(a, b);
    }

    /// The platform string of `spec_from_static(s)` is `s`.
    pub broadcast proof fn lemma_spec_from_static(s: &'static std::ffi::OsStr)
        ensures
            #[trigger] Self::spec_from_static(s).spec_as_os_str() == s,
    {
        Inner::lemma_spec_new(s);
    }

    /// Cloning gives an equal `OsStr`.
    pub broadcast proof fn lemma_clone(a: &OsStr, r: OsStr)
        requires
            #[trigger] call_ensures(<OsStr as Clone>::clone, (a,), r),
        ensures
            r == *a,
    {
    }
}

} // verus!

#[verus_verify]
impl OsStr {
    #[cfg(feature = "string")]
    pub(crate) fn from_string(name: std::ffi::OsString) -> Self {
        Self {
            name: Inner::from_string(name),
        }
    }

    #[cfg(feature = "string")]
    pub(crate) fn from_ref(name: &std::ffi::OsStr) -> Self {
        Self {
            name: Inner::from_ref(name),
        }
    }

    #[verus_spec(ret => ensures ret == Self::spec_from_static(name))]
    pub(crate) fn from_static_ref(name: &'static std::ffi::OsStr) -> Self {
        Self {
            name: Inner::from_static_ref(name),
        }
    }

    /// Get the raw string as an `std::ffi::OsStr`
    #[verus_spec(ret => ensures ret == self.spec_as_os_str())]
    pub fn as_os_str(&self) -> &std::ffi::OsStr {
        self.name.as_os_str()
    }
}

#[verus_verify]
impl OsStr {
    /// Get the raw string as an `OsString`
    #[verus_spec(ret => ensures crate::trusted::spec_os_string_contents(&ret) == self.spec_as_os_str())]
    pub fn to_os_string(&self) -> std::ffi::OsString {
        self.as_os_str().to_owned()
    }
}

#[verus_verify]
impl From<&'_ Self> for OsStr {
    fn from(id: &'_ Self) -> Self {
        id.clone()
    }
}

#[cfg(feature = "string")]
impl From<Str> for OsStr {
    fn from(id: Str) -> Self {
        match id.into_inner() {
            crate::builder::StrInner::Static(s) => Self::from_static_ref(std::ffi::OsStr::new(s)),
            crate::builder::StrInner::Owned(s) => Self::from_ref(std::ffi::OsStr::new(s.as_ref())),
        }
    }
}

#[cfg(not(feature = "string"))]
#[verus_verify]
impl From<Str> for OsStr {
    fn from(id: Str) -> Self {
        Self::from_static_ref(std::ffi::OsStr::new(id.into_inner().0))
    }
}

#[verus_verify]
impl From<&'_ Str> for OsStr {
    fn from(id: &'_ Str) -> Self {
        proof! {
            broadcast use Str::lemma_clone;
        }
        id.clone().into()
    }
}

#[cfg(feature = "string")]
impl From<std::ffi::OsString> for OsStr {
    fn from(name: std::ffi::OsString) -> Self {
        Self::from_string(name)
    }
}

#[cfg(feature = "string")]
impl From<&'_ std::ffi::OsString> for OsStr {
    fn from(name: &'_ std::ffi::OsString) -> Self {
        Self::from_ref(name.as_os_str())
    }
}

#[cfg(feature = "string")]
impl From<String> for OsStr {
    fn from(name: String) -> Self {
        Self::from_string(name.into())
    }
}

#[cfg(feature = "string")]
impl From<&'_ String> for OsStr {
    fn from(name: &'_ String) -> Self {
        Self::from_ref(name.as_str().as_ref())
    }
}

#[verus_verify]
impl From<&'static std::ffi::OsStr> for OsStr {
    fn from(name: &'static std::ffi::OsStr) -> Self {
        Self::from_static_ref(name)
    }
}

#[verus_verify]
impl From<&'_ &'static std::ffi::OsStr> for OsStr {
    fn from(name: &'_ &'static std::ffi::OsStr) -> Self {
        Self::from_static_ref(name)
    }
}

#[verus_verify]
impl From<&'static str> for OsStr {
    fn from(name: &'static str) -> Self {
        Self::from_static_ref(name.as_ref())
    }
}

#[verus_verify]
impl From<&'_ &'static str> for OsStr {
    fn from(name: &'_ &'static str) -> Self {
        Self::from_static_ref((*name).as_ref())
    }
}

#[cfg(feature = "string")]
impl From<Cow<'static, str>> for OsStr {
    fn from(cow: Cow<'static, str>) -> Self {
        match cow {
            Cow::Borrowed(s) => Self::from(s),
            Cow::Owned(s) => Self::from(s),
        }
    }
}

#[verus_verify]
impl From<OsStr> for std::ffi::OsString {
    #[verus_spec(ret => ensures crate::trusted::spec_os_string_contents(&ret) == name.spec_as_os_str())]
    fn from(name: OsStr) -> Self {
        name.name.into_os_string()
    }
}

impl From<OsStr> for std::path::PathBuf {
    fn from(name: OsStr) -> Self {
        std::ffi::OsString::from(name).into()
    }
}

impl std::fmt::Debug for OsStr {
    #[inline]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(self.as_os_str(), f)
    }
}

#[verus_verify]
impl std::ops::Deref for OsStr {
    type Target = std::ffi::OsStr;

    #[inline]
    #[verus_spec(ret => ensures ret == self.spec_as_os_str())]
    fn deref(&self) -> &std::ffi::OsStr {
        self.as_os_str()
    }
}

#[verus_verify]
impl AsRef<std::ffi::OsStr> for OsStr {
    #[inline]
    fn as_ref(&self) -> &std::ffi::OsStr {
        self.as_os_str()
    }
}

impl AsRef<std::path::Path> for OsStr {
    #[inline]
    fn as_ref(&self) -> &std::path::Path {
        std::path::Path::new(self)
    }
}

#[verus_verify]
impl std::borrow::Borrow<std::ffi::OsStr> for OsStr {
    #[inline]
    fn borrow(&self) -> &std::ffi::OsStr {
        self.as_os_str()
    }
}

#[verus_verify]
impl PartialEq<str> for OsStr {
    #[inline]
    fn eq(&self, other: &str) -> bool {
        proof! {
            crate::trusted::axiom_os_str_eq_str(self.spec_as_os_str(), other);
        }
        PartialEq::eq(self.as_os_str(), other)
    }
}
#[verus_verify]
impl PartialEq<OsStr> for str {
    #[inline]
    fn eq(&self, other: &OsStr) -> bool {
        proof! {
            crate::trusted::axiom_os_str_eq_str(other.spec_as_os_str(), self);
        }
        PartialEq::eq(self, other.as_os_str())
    }
}

#[verus_verify]
impl PartialEq<&'_ str> for OsStr {
    #[inline]
    fn eq(&self, other: &&str) -> bool {
        proof! {
            crate::trusted::axiom_os_str_eq_str(self.spec_as_os_str(), *other);
        }
        PartialEq::eq(self.as_os_str(), *other)
    }
}
#[verus_verify]
impl PartialEq<OsStr> for &'_ str {
    #[inline]
    fn eq(&self, other: &OsStr) -> bool {
        proof! {
            crate::trusted::axiom_os_str_eq_str(other.spec_as_os_str(), *self);
        }
        PartialEq::eq(*self, other.as_os_str())
    }
}

#[verus_verify]
impl PartialEq<&'_ std::ffi::OsStr> for OsStr {
    #[inline]
    fn eq(&self, other: &&std::ffi::OsStr) -> bool {
        proof! {
            crate::trusted::axiom_os_str_eq(self.spec_as_os_str(), *other);
        }
        PartialEq::eq(self.as_os_str(), *other)
    }
}
#[verus_verify]
impl PartialEq<OsStr> for &'_ std::ffi::OsStr {
    #[inline]
    fn eq(&self, other: &OsStr) -> bool {
        proof! {
            crate::trusted::axiom_os_str_eq(*self, other.spec_as_os_str());
        }
        PartialEq::eq(*self, other.as_os_str())
    }
}

verus! {

/// std's comparisons of the platform string `a` with a `str` that has the text of `s`.
proof fn lemma_eq_string(a: &std::ffi::OsStr, s: &String)
    ensures
        <std::ffi::OsStr as vstd::std_specs::cmp::PartialEqSpec<str>>::obeys_eq_spec(),
        <str as vstd::std_specs::cmp::PartialEqSpec<std::ffi::OsStr>>::obeys_eq_spec(),
        forall|t: &str| #[trigger] t@ == s@ ==> {
            let same = exists|u: &str| #[trigger] u@ == s@ && a == crate::trusted::spec_os_str_new(u);
            &&& <std::ffi::OsStr as vstd::std_specs::cmp::PartialEqSpec<str>>::eq_spec(a, t) == same
            &&& <str as vstd::std_specs::cmp::PartialEqSpec<std::ffi::OsStr>>::eq_spec(t, a) == same
        },
{
    crate::trusted::axiom_os_str_eq_str(a, "");
    assert forall|t: &str| #[trigger] t@ == s@ implies {
        let same = exists|u: &str| #[trigger] u@ == s@ && a == crate::trusted::spec_os_str_new(u);
        &&& <std::ffi::OsStr as vstd::std_specs::cmp::PartialEqSpec<str>>::eq_spec(a, t) == same
        &&& <str as vstd::std_specs::cmp::PartialEqSpec<std::ffi::OsStr>>::eq_spec(t, a) == same
    } by {
        crate::trusted::axiom_os_str_eq_str(a, t);
        if exists|u: &str| #[trigger] u@ == s@ && a == crate::trusted::spec_os_str_new(u) {
            let u = choose|u: &str| #[trigger] u@ == s@ && a == crate::trusted::spec_os_str_new(u);
            crate::trusted::axiom_os_str_new_text(u, t);
        }
    }
}

} // verus!

#[verus_verify]
impl PartialEq<String> for OsStr {
    #[inline]
    fn eq(&self, other: &String) -> bool {
        proof! {
            lemma_eq_string(self.spec_as_os_str(), other);
        }
        PartialEq::eq(self.as_os_str(), other.as_str())
    }
}
#[verus_verify]
impl PartialEq<OsStr> for String {
    #[inline]
    fn eq(&self, other: &OsStr) -> bool {
        proof! {
            lemma_eq_string(other.spec_as_os_str(), self);
        }
        PartialEq::eq(self.as_str(), other.as_os_str())
    }
}

#[verus_verify]
impl PartialEq<std::ffi::OsString> for OsStr {
    #[inline]
    fn eq(&self, other: &std::ffi::OsString) -> bool {
        proof! {
            crate::trusted::axiom_os_str_eq(self.spec_as_os_str(), crate::trusted::spec_os_string_contents(other));
        }
        PartialEq::eq(self.as_os_str(), other.as_os_str())
    }
}
#[verus_verify]
impl PartialEq<OsStr> for std::ffi::OsString {
    #[inline]
    fn eq(&self, other: &OsStr) -> bool {
        proof! {
            crate::trusted::axiom_os_str_eq(crate::trusted::spec_os_string_contents(self), other.spec_as_os_str());
        }
        PartialEq::eq(self.as_os_str(), other.as_os_str())
    }
}

#[cfg(feature = "string")]
pub(crate) mod inner {
    #[derive(Clone)]
    pub(crate) enum Inner {
        Static(&'static std::ffi::OsStr),
        Owned(Box<std::ffi::OsStr>),
    }

    impl Inner {
        pub(crate) fn from_string(name: std::ffi::OsString) -> Self {
            Self::Owned(name.into_boxed_os_str())
        }

        pub(crate) fn from_ref(name: &std::ffi::OsStr) -> Self {
            Self::Owned(Box::from(name))
        }

        pub(crate) fn from_static_ref(name: &'static std::ffi::OsStr) -> Self {
            Self::Static(name)
        }

        pub(crate) fn as_os_str(&self) -> &std::ffi::OsStr {
            match self {
                Self::Static(s) => s,
                Self::Owned(s) => s.as_ref(),
            }
        }

        pub(crate) fn into_os_string(self) -> std::ffi::OsString {
            self.as_os_str().to_owned()
        }
    }
}

#[cfg(not(feature = "string"))]
pub(crate) mod inner {
    use vstd::prelude::*;

    #[verus_verify]
    pub(crate) struct Inner(&'static std::ffi::OsStr);

    // Written out instead of `#[derive(Clone)]` (the same code): Verus gives the derived impl no
    // specification, because its field's clone is `<&OsStr as Clone>::clone`.
    #[verus_verify]
    impl Clone for Inner {
        #[verus_spec(ret => ensures ret == *self)]
        fn clone(&self) -> Self {
            Self(self.0)
        }
    }

    verus! {

    impl Inner {
        /// Spec: the platform string held.
        #[allow(unreachable_pub)]
        pub closed spec fn spec_os_str(&self) -> &'static std::ffi::OsStr {
            self.0
        }

        /// Spec: the `Inner` holding `s`.
        #[allow(unreachable_pub)]
        pub closed spec fn spec_new(s: &'static std::ffi::OsStr) -> Self {
            Inner(s)
        }

        pub(crate) broadcast proof fn lemma_spec_new(s: &'static std::ffi::OsStr)
            ensures
                #[trigger] Self::spec_new(s).spec_os_str() == s,
        {
        }
    }

    } // verus!

    #[verus_verify]
    impl Inner {
        #[verus_spec(ret => ensures ret == Self::spec_new(name))]
        pub(crate) fn from_static_ref(name: &'static std::ffi::OsStr) -> Self {
            Self(name)
        }

        #[verus_spec(ret => ensures ret == self.spec_os_str())]
        pub(crate) fn as_os_str(&self) -> &std::ffi::OsStr {
            self.0
        }
    }

    #[verus_verify]
    impl Inner {
        #[verus_spec(ret => ensures crate::trusted::spec_os_string_contents(&ret) == self.spec_os_str())]
        pub(crate) fn into_os_string(self) -> std::ffi::OsString {
            self.as_os_str().to_owned()
        }
    }
}

pub(crate) use inner::Inner;

#[verus_verify]
impl Default for Inner {
    #[verus_spec(ret => ensures ret.spec_os_str() == crate::trusted::spec_os_str_new(""))]
    fn default() -> Self {
        proof! {
            broadcast use Inner::lemma_spec_new;
        }
        Self::from_static_ref(std::ffi::OsStr::new(""))
    }
}

#[verus_verify]
impl PartialEq for Inner {
    fn eq(&self, other: &Self) -> bool {
        proof! {
            crate::trusted::axiom_os_str_eq(self.spec_os_str(), other.spec_os_str());
        }
        self.as_os_str() == other.as_os_str()
    }
}

impl PartialOrd for Inner {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Inner {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.as_os_str().cmp(other.as_os_str())
    }
}

impl Eq for Inner {}

impl std::hash::Hash for Inner {
    #[inline]
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.as_os_str().hash(state);
    }
}

// Specifications of std traits implemented above: these impls exist only for Verus, so the module
// is excluded from normal builds.
#[cfg(verus_keep_ghost)]
mod spec_impls {
    use super::*;
    use crate::trusted::AsRefSpecImpl;
    use vstd::std_specs::borrow::BorrowSpecImpl;
    use vstd::std_specs::cmp::PartialEqSpecImpl;
    use vstd::std_specs::convert::FromSpecImpl;

    verus! {

    // (the impl states its result in its own `ensures`)
    impl FromSpecImpl<OsStr> for std::ffi::OsString {
        open spec fn obeys_from_spec() -> bool {
            false
        }

        open spec fn from_spec(v: OsStr) -> std::ffi::OsString {
            arbitrary()
        }
    }

    impl FromSpecImpl<&OsStr> for OsStr {
        open spec fn obeys_from_spec() -> bool {
            true
        }

        open spec fn from_spec(v: &OsStr) -> OsStr {
            *v
        }
    }

    impl FromSpecImpl<Str> for OsStr {
        open spec fn obeys_from_spec() -> bool {
            true
        }

        open spec fn from_spec(v: Str) -> OsStr {
            OsStr::spec_from_str(v.spec_as_str())
        }
    }

    impl FromSpecImpl<&Str> for OsStr {
        open spec fn obeys_from_spec() -> bool {
            true
        }

        open spec fn from_spec(v: &Str) -> OsStr {
            OsStr::spec_from_str(v.spec_as_str())
        }
    }

    impl FromSpecImpl<&'static std::ffi::OsStr> for OsStr {
        open spec fn obeys_from_spec() -> bool {
            true
        }

        open spec fn from_spec(v: &'static std::ffi::OsStr) -> OsStr {
            OsStr::spec_from_static(v)
        }
    }

    impl FromSpecImpl<&&'static std::ffi::OsStr> for OsStr {
        open spec fn obeys_from_spec() -> bool {
            true
        }

        open spec fn from_spec(v: &&'static std::ffi::OsStr) -> OsStr {
            OsStr::spec_from_static(*v)
        }
    }

    impl FromSpecImpl<&'static str> for OsStr {
        open spec fn obeys_from_spec() -> bool {
            true
        }

        open spec fn from_spec(v: &'static str) -> OsStr {
            OsStr::spec_from_str(v)
        }
    }

    impl FromSpecImpl<&&'static str> for OsStr {
        open spec fn obeys_from_spec() -> bool {
            true
        }

        open spec fn from_spec(v: &&'static str) -> OsStr {
            OsStr::spec_from_str(*v)
        }
    }

    impl AsRefSpecImpl<std::ffi::OsStr> for OsStr {
        open spec fn obeys_as_ref_spec() -> bool {
            true
        }

        open spec fn as_ref_spec(&self) -> &std::ffi::OsStr {
            self.spec_as_os_str()
        }
    }

    impl BorrowSpecImpl<std::ffi::OsStr> for OsStr {
        open spec fn obeys_borrow_spec() -> bool {
            true
        }

        open spec fn borrow_spec(&self) -> &std::ffi::OsStr {
            self.spec_as_os_str()
        }
    }

    // `Inner` and `OsStr` compare the platform strings held.
    impl PartialEqSpecImpl for Inner {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &Inner) -> bool {
            self.spec_os_str() == other.spec_os_str()
        }
    }

    impl PartialEqSpecImpl for OsStr {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &OsStr) -> bool {
            self.spec_as_os_str() == other.spec_as_os_str()
        }
    }

    // A `String` is compared by the platform string of its characters.
    impl PartialEqSpecImpl<String> for OsStr {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &String) -> bool {
            exists|s: &str| #[trigger] s@ == other@ && self.spec_as_os_str() == crate::trusted::spec_os_str_new(s)
        }
    }

    impl PartialEqSpecImpl<OsStr> for String {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &OsStr) -> bool {
            exists|s: &str| #[trigger] s@ == self@ && other.spec_as_os_str() == crate::trusted::spec_os_str_new(s)
        }
    }

    // A comparison with a string is one with its platform string.
    impl PartialEqSpecImpl<str> for OsStr {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &str) -> bool {
            self.spec_as_os_str() == crate::trusted::spec_os_str_new(other)
        }
    }

    impl PartialEqSpecImpl<OsStr> for str {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &OsStr) -> bool {
            other.spec_as_os_str() == crate::trusted::spec_os_str_new(self)
        }
    }

    impl PartialEqSpecImpl<&str> for OsStr {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &&str) -> bool {
            self.spec_as_os_str() == crate::trusted::spec_os_str_new(*other)
        }
    }

    impl PartialEqSpecImpl<OsStr> for &str {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &OsStr) -> bool {
            other.spec_as_os_str() == crate::trusted::spec_os_str_new(*self)
        }
    }

    impl PartialEqSpecImpl<&std::ffi::OsStr> for OsStr {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &&std::ffi::OsStr) -> bool {
            self.spec_as_os_str() == *other
        }
    }

    impl PartialEqSpecImpl<OsStr> for &std::ffi::OsStr {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &OsStr) -> bool {
            other.spec_as_os_str() == *self
        }
    }

    impl PartialEqSpecImpl<std::ffi::OsString> for OsStr {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &std::ffi::OsString) -> bool {
            self.spec_as_os_str() == crate::trusted::spec_os_string_contents(other)
        }
    }

    impl PartialEqSpecImpl<OsStr> for std::ffi::OsString {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &OsStr) -> bool {
            other.spec_as_os_str() == crate::trusted::spec_os_string_contents(self)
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
