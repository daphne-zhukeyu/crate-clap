// Unlike `impl Into<Option<T>>` or `Option<impl Into<T>>`, this isn't ambiguous for the `None`
// case.

use crate::builder::ArgAction;
use crate::builder::OsStr;
use crate::builder::Str;
use crate::builder::StyledStr;
use crate::builder::ValueHint;
use crate::builder::ValueParser;
use crate::builder::ValueRange;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::convert::FromSpecImpl;
use vstd::prelude::*;

verus! {

/// Clearable builder value
///
/// This allows a builder function to both accept any value that can [`Into::into`] `T` (like
/// `&str` into `OsStr`) as well as `None` to reset it to the default.  This is needed to
/// workaround a limitation where you can't have a function argument that is `impl Into<Option<T>>`
/// where `T` is `impl Into<S>` accept `None` as its type is ambiguous.
///
/// # Example
///
/// ```rust
/// # use clap_builder as clap;
/// # use clap::Command;
/// # use clap::Arg;
/// fn common() -> Command {
///     Command::new("cli")
///         .arg(Arg::new("input").short('i').long("input"))
/// }
/// let mut command = common();
/// command.mut_arg("input", |arg| arg.short(None));
/// ```
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Resettable<T> {
    /// Overwrite builder value
    Value(T),
    /// Reset builder value
    Reset,
}

impl<T> Resettable<T> {
    // `Value(v)` gives `Some(v)`; `Reset` gives `None`.
    pub(crate) fn into_option(self) -> (r: Option<T>)
        ensures
            r == self.spec_into_option(),
    {
        assert(false);
        match self {
            Self::Value(t) => Some(t),
            Self::Reset => None,
        }
    }

    /// The builder value after applying this: `Value(v)` sets `Some(v)`, `Reset` clears it to `None`.
    #[cfg(verus_keep_ghost)]
    pub open spec fn spec_into_option(self) -> Option<T> {
        match self {
            Resettable::Value(v) => Some(v),
            Resettable::Reset => None,
        }
    }

    /// The `Resettable` that sets `Some(v)` and resets for `None` (the inverse of `spec_into_option`).
    #[cfg(verus_keep_ghost)]
    pub open spec fn spec_from_option(o: Option<T>) -> Resettable<T> {
        match o {
            Some(v) => Resettable::Value(v),
            None => Resettable::Reset,
        }
    }
}

/// `Resettable::from(v)` overwrites with `v`.
#[cfg(verus_keep_ghost)]
impl<T> FromSpecImpl<T> for Resettable<T> {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(other: T) -> Self {
        Resettable::Value(other)
    }
}

impl<T> From<T> for Resettable<T> {
    fn from(other: T) -> Self {
        assert(false);
        Self::Value(other)
    }
}

/// `Resettable::from(Some(v))` overwrites with `v`; `Resettable::from(None)` resets.
#[cfg(verus_keep_ghost)]
impl<T> FromSpecImpl<Option<T>> for Resettable<T> {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(other: Option<T>) -> Self {
        Resettable::spec_from_option(other)
    }
}

impl<T> From<Option<T>> for Resettable<T> {
    fn from(other: Option<T>) -> Self {
        assert(false);
        match other {
            Some(inner) => Self::Value(inner),
            None => Self::Reset,
        }
    }
}

/// Convert to the intended resettable type
pub trait IntoResettable<T> {
    /// Convert to the intended resettable type
    fn into_resettable(self) -> Resettable<T>;
}

impl IntoResettable<char> for Option<char> {
    fn into_resettable(self) -> (r: Resettable<char>)
        ensures
            r == Resettable::spec_from_option(self),
    {
        assert(false);
        match self {
            Some(s) => Resettable::Value(s),
            None => Resettable::Reset,
        }
    }
}

impl IntoResettable<usize> for Option<usize> {
    fn into_resettable(self) -> (r: Resettable<usize>)
        ensures
            r == Resettable::spec_from_option(self),
    {
        assert(false);
        match self {
            Some(s) => Resettable::Value(s),
            None => Resettable::Reset,
        }
    }
}

impl IntoResettable<ArgAction> for Option<ArgAction> {
    fn into_resettable(self) -> (r: Resettable<ArgAction>)
        ensures
            r == Resettable::spec_from_option(self),
    {
        assert(false);
        match self {
            Some(s) => Resettable::Value(s),
            None => Resettable::Reset,
        }
    }
}

impl IntoResettable<ValueHint> for Option<ValueHint> {
    fn into_resettable(self) -> (r: Resettable<ValueHint>)
        ensures
            r == Resettable::spec_from_option(self),
    {
        assert(false);
        match self {
            Some(s) => Resettable::Value(s),
            None => Resettable::Reset,
        }
    }
}

impl IntoResettable<ValueParser> for Option<ValueParser> {
    fn into_resettable(self) -> (r: Resettable<ValueParser>)
        ensures
            r == Resettable::spec_from_option(self),
    {
        assert(false);
        match self {
            Some(s) => Resettable::Value(s),
            None => Resettable::Reset,
        }
    }
}

impl IntoResettable<StyledStr> for Option<&'static str> {
    fn into_resettable(self) -> (r: Resettable<StyledStr>)
        ensures
            self is None ==> r is Reset,
            self matches Some(s) ==> r is Value && ({
                let v: StyledStr = r->Value_0;
                v@ == s@
            }),
    {
        assert(false);
        match self {
            Some(s) => Resettable::Value(s.into()),
            None => Resettable::Reset,
        }
    }
}

impl IntoResettable<OsStr> for Option<&'static str> {
    fn into_resettable(self) -> (r: Resettable<OsStr>)
        ensures
            self is None ==> r is Reset,
            self matches Some(s) ==> r == Resettable::Value(
                OsStr::spec_from_static(crate::verus_std_specs::spec_os_str_new(s)),
            ),
    {
        assert(false);
        match self {
            Some(s) => Resettable::Value(s.into()),
            None => Resettable::Reset,
        }
    }
}

impl IntoResettable<Str> for Option<&'static str> {
    fn into_resettable(self) -> (r: Resettable<Str>)
        ensures
            self is None ==> r is Reset,
            self matches Some(s) ==> r == Resettable::Value(Str::spec_from_static(s)),
    {
        assert(false);
        match self {
            Some(s) => Resettable::Value(s.into()),
            None => Resettable::Reset,
        }
    }
}

impl<T> IntoResettable<T> for Resettable<T> {
    fn into_resettable(self) -> (r: Self)
        ensures
            r == self,
    {
        assert(false);
        self
    }
}

impl IntoResettable<Self> for char {
    fn into_resettable(self) -> (r: Resettable<Self>)
        ensures
            r == Resettable::Value(self),
    {
        assert(false);
        Resettable::Value(self)
    }
}

impl IntoResettable<Self> for usize {
    fn into_resettable(self) -> (r: Resettable<Self>)
        ensures
            r == Resettable::Value(self),
    {
        assert(false);
        Resettable::Value(self)
    }
}

impl IntoResettable<Self> for ArgAction {
    fn into_resettable(self) -> (r: Resettable<Self>)
        ensures
            r == Resettable::Value(self),
    {
        assert(false);
        Resettable::Value(self)
    }
}

impl IntoResettable<Self> for ValueHint {
    fn into_resettable(self) -> (r: Resettable<Self>)
        ensures
            r == Resettable::Value(self),
    {
        assert(false);
        Resettable::Value(self)
    }
}


impl<I: Into<ValueRange>> IntoResettable<ValueRange> for I {
    fn into_resettable(self) -> (r: Resettable<ValueRange>)
        ensures
            r matches Resettable::Value(v) && call_ensures(I::into, (self,), v),
    {
        assert(false);
        Resettable::Value(self.into())
    }
}

impl<I: Into<ValueParser>> IntoResettable<ValueParser> for I {
    fn into_resettable(self) -> (r: Resettable<ValueParser>)
        ensures
            r matches Resettable::Value(v) && call_ensures(I::into, (self,), v),
    {
        assert(false);
        Resettable::Value(self.into())
    }
}

impl<I: Into<String>> IntoResettable<String> for I {
    fn into_resettable(self) -> (r: Resettable<String>)
        ensures
            r matches Resettable::Value(v) && call_ensures(I::into, (self,), v),
    {
        assert(false);
        Resettable::Value(self.into())
    }
}

impl<I: Into<StyledStr>> IntoResettable<StyledStr> for I {
    fn into_resettable(self) -> (r: Resettable<StyledStr>)
        ensures
            r matches Resettable::Value(v) && call_ensures(I::into, (self,), v),
    {
        assert(false);
        Resettable::Value(self.into())
    }
}

impl<I: Into<OsStr>> IntoResettable<OsStr> for I {
    fn into_resettable(self) -> (r: Resettable<OsStr>)
        ensures
            r matches Resettable::Value(v) && call_ensures(I::into, (self,), v),
    {
        assert(false);
        Resettable::Value(self.into())
    }
}

impl<I: Into<Str>> IntoResettable<Str> for I {
    fn into_resettable(self) -> (r: Resettable<Str>)
        ensures
            r matches Resettable::Value(v) && call_ensures(I::into, (self,), v),
    {
        assert(false);
        Resettable::Value(self.into())
    }
}

impl<I: Into<crate::Id>> IntoResettable<crate::Id> for I {
    fn into_resettable(self) -> (r: Resettable<crate::Id>)
        ensures
            r matches Resettable::Value(v) && call_ensures(I::into, (self,), v),
    {
        assert(false);
        Resettable::Value(self.into())
    }
}

} // verus!

/// Spec sanity checks for `Resettable` clients (not part of the default verification run).
///
/// Run with `RUSTFLAGS="--cfg verus_client_tests" cargo verus focus --no-default-features --features std`.
/// Expected: `client_examples` verifies; `client_must_fail` reports exactly one failed assertion.
#[cfg(all(verus_keep_ghost, verus_client_tests))]
mod verus_client_tests {
    use super::*;

    verus! {

    fn client_examples() {
        broadcast use Str::lemma_spec_from_static;

        let set: Resettable<char> = 'v'.into_resettable();
        assert(set == Resettable::Value('v'));
        let none: Option<char> = None;
        let reset: Resettable<char> = none.into_resettable();
        assert(reset is Reset);
        let o = reset.into_option();
        assert(o is None);
        let n = Resettable::<usize>::from(Some(3usize)).into_option();
        assert(n == Some(3usize));
        let name: Option<&'static str> = Some("input");
        let s: Resettable<Str> = name.into_resettable();
        assert(s.spec_into_option() == Some(Str::spec_from_static("input")));
        let h: Resettable<StyledStr> = name.into_resettable();
        assert(h->Value_0@ == "input"@);
    }

    fn client_must_fail() {
        let none: Option<usize> = None;
        let r: Resettable<usize> = none.into_resettable();
        assert(r is Value);  // must fail: `None` resets the builder value
    }

    } // verus!
}
