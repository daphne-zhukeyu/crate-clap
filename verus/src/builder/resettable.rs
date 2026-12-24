// Unlike `impl Into<Option<T>>` or `Option<impl Into<T>>`, this isn't ambiguous for the `None`
// case.

use crate::builder::ArgAction;
use crate::builder::OsStr;
use crate::builder::Str;
use crate::builder::StyledStr;
use crate::builder::ValueHint;
use crate::builder::ValueParser;
use crate::builder::ValueRange;
use vstd::prelude::*;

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
#[verus_verify]
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Resettable<T> {
    /// Overwrite builder value
    Value(T),
    /// Reset builder value
    Reset,
}

verus! {

impl<T> Resettable<T> {
    /// Spec: `Some(value)` for `Value(value)`, `None` for `Reset` (`into_option`).
    pub open spec fn spec_into_option(self) -> Option<T> {
        match self {
            Resettable::Value(t) => Some(t),
            Resettable::Reset => None,
        }
    }
}

} // verus!

#[verus_verify]
impl<T> Resettable<T> {
    #[verus_spec(ret => ensures ret == self.spec_into_option())]
    pub(crate) fn into_option(self) -> Option<T> {
        match self {
            Self::Value(t) => Some(t),
            Self::Reset => None,
        }
    }
}

#[verus_verify]
impl<T> From<T> for Resettable<T> {
    fn from(other: T) -> Self {
        Self::Value(other)
    }
}

#[verus_verify]
impl<T> From<Option<T>> for Resettable<T> {
    fn from(other: Option<T>) -> Self {
        match other {
            Some(inner) => Self::Value(inner),
            None => Self::Reset,
        }
    }
}

/// Convert to the intended resettable type
#[verus_verify]
pub trait IntoResettable<T> {
    /// Convert to the intended resettable type
    fn into_resettable(self) -> Resettable<T>;
}

#[verus_verify]
impl IntoResettable<char> for Option<char> {
    #[verus_spec(ret => ensures ret == Resettable::<char>::spec_from_option(self))]
    fn into_resettable(self) -> Resettable<char> {
        match self {
            Some(s) => Resettable::Value(s),
            None => Resettable::Reset,
        }
    }
}

#[verus_verify]
impl IntoResettable<usize> for Option<usize> {
    #[verus_spec(ret => ensures ret == Resettable::<usize>::spec_from_option(self))]
    fn into_resettable(self) -> Resettable<usize> {
        match self {
            Some(s) => Resettable::Value(s),
            None => Resettable::Reset,
        }
    }
}

#[verus_verify]
impl IntoResettable<ArgAction> for Option<ArgAction> {
    #[verus_spec(ret => ensures ret == Resettable::<ArgAction>::spec_from_option(self))]
    fn into_resettable(self) -> Resettable<ArgAction> {
        match self {
            Some(s) => Resettable::Value(s),
            None => Resettable::Reset,
        }
    }
}

#[verus_verify]
impl IntoResettable<ValueHint> for Option<ValueHint> {
    #[verus_spec(ret => ensures ret == Resettable::<ValueHint>::spec_from_option(self))]
    fn into_resettable(self) -> Resettable<ValueHint> {
        match self {
            Some(s) => Resettable::Value(s),
            None => Resettable::Reset,
        }
    }
}

#[verus_verify]
impl IntoResettable<ValueParser> for Option<ValueParser> {
    #[verus_spec(ret => ensures ret == Resettable::<ValueParser>::spec_from_option(self))]
    fn into_resettable(self) -> Resettable<ValueParser> {
        match self {
            Some(s) => Resettable::Value(s),
            None => Resettable::Reset,
        }
    }
}

#[verus_verify]
impl IntoResettable<StyledStr> for Option<&'static str> {
    #[verus_spec(ret =>
        ensures
            match (self, ret) {
                (Some(s), Resettable::<StyledStr>::Value(v)) => v@ == s@,
                (None, Resettable::<StyledStr>::Reset) => true,
                _ => false,
            },
    )]
    fn into_resettable(self) -> Resettable<StyledStr> {
        match self {
            Some(s) => Resettable::Value(s.into()),
            None => Resettable::Reset,
        }
    }
}

#[verus_verify]
impl IntoResettable<OsStr> for Option<&'static str> {
    #[verus_spec(ret =>
        ensures
            ret == match self {
                Some(s) => Resettable::Value(OsStr::spec_from_str(s@)),
                None => Resettable::Reset,
            },
    )]
    fn into_resettable(self) -> Resettable<OsStr> {
        match self {
            Some(s) => Resettable::Value(s.into()),
            None => Resettable::Reset,
        }
    }
}

#[verus_verify]
impl IntoResettable<Str> for Option<&'static str> {
    #[verus_spec(ret =>
        ensures
            ret == match self {
                Some(s) => Resettable::Value(Str::spec_from_static(s)),
                None => Resettable::Reset,
            },
    )]
    fn into_resettable(self) -> Resettable<Str> {
        match self {
            Some(s) => Resettable::Value(s.into()),
            None => Resettable::Reset,
        }
    }
}

#[verus_verify]
impl<T> IntoResettable<T> for Resettable<T> {
    #[verus_spec(ret => ensures ret == self)]
    fn into_resettable(self) -> Self {
        self
    }
}

#[verus_verify]
impl IntoResettable<Self> for char {
    #[verus_spec(ret => ensures ret == Resettable::Value(self))]
    fn into_resettable(self) -> Resettable<Self> {
        Resettable::Value(self)
    }
}

#[verus_verify]
impl IntoResettable<Self> for usize {
    #[verus_spec(ret => ensures ret == Resettable::Value(self))]
    fn into_resettable(self) -> Resettable<Self> {
        Resettable::Value(self)
    }
}

#[verus_verify]
impl IntoResettable<Self> for ArgAction {
    #[verus_spec(ret => ensures ret == Resettable::Value(self))]
    fn into_resettable(self) -> Resettable<Self> {
        Resettable::Value(self)
    }
}

#[verus_verify]
impl IntoResettable<Self> for ValueHint {
    #[verus_spec(ret => ensures ret == Resettable::Value(self))]
    fn into_resettable(self) -> Resettable<Self> {
        Resettable::Value(self)
    }
}

#[verus_verify]
impl<I: Into<ValueRange>> IntoResettable<ValueRange> for I {
    #[verus_spec(ret =>
        ensures
            match ret {
                Resettable::Value(v) => call_ensures(I::into, (self,), v),
                Resettable::Reset => false,
            },
    )]
    fn into_resettable(self) -> Resettable<ValueRange> {
        Resettable::Value(self.into())
    }
}

#[verus_verify]
impl<I: Into<ValueParser>> IntoResettable<ValueParser> for I {
    #[verus_spec(ret =>
        ensures
            match ret {
                Resettable::Value(v) => call_ensures(I::into, (self,), v),
                Resettable::Reset => false,
            },
    )]
    fn into_resettable(self) -> Resettable<ValueParser> {
        Resettable::Value(self.into())
    }
}

#[verus_verify]
impl<I: Into<String>> IntoResettable<String> for I {
    #[verus_spec(ret =>
        ensures
            match ret {
                Resettable::Value(v) => call_ensures(I::into, (self,), v),
                Resettable::Reset => false,
            },
    )]
    fn into_resettable(self) -> Resettable<String> {
        Resettable::Value(self.into())
    }
}

#[verus_verify]
impl<I: Into<StyledStr>> IntoResettable<StyledStr> for I {
    #[verus_spec(ret =>
        ensures
            match ret {
                Resettable::Value(v) => call_ensures(I::into, (self,), v),
                Resettable::Reset => false,
            },
    )]
    fn into_resettable(self) -> Resettable<StyledStr> {
        Resettable::Value(self.into())
    }
}

#[verus_verify]
impl<I: Into<OsStr>> IntoResettable<OsStr> for I {
    #[verus_spec(ret =>
        ensures
            match ret {
                Resettable::Value(v) => call_ensures(I::into, (self,), v),
                Resettable::Reset => false,
            },
    )]
    fn into_resettable(self) -> Resettable<OsStr> {
        Resettable::Value(self.into())
    }
}

#[verus_verify]
impl<I: Into<Str>> IntoResettable<Str> for I {
    #[verus_spec(ret =>
        ensures
            match ret {
                Resettable::Value(v) => call_ensures(I::into, (self,), v),
                Resettable::Reset => false,
            },
    )]
    fn into_resettable(self) -> Resettable<Str> {
        Resettable::Value(self.into())
    }
}

#[verus_verify]
impl<I: Into<crate::Id>> IntoResettable<crate::Id> for I {
    #[verus_spec(ret =>
        ensures
            match ret {
                Resettable::Value(v) => call_ensures(I::into, (self,), v),
                Resettable::Reset => false,
            },
    )]
    fn into_resettable(self) -> Resettable<crate::Id> {
        Resettable::Value(self.into())
    }
}

verus! {

impl<T> Resettable<T> {
    /// Spec: `Value(value)` for `Some(value)`, `Reset` for `None` (`From<Option<T>>`).
    pub open spec fn spec_from_option(o: Option<T>) -> Resettable<T> {
        match o {
            Some(t) => Resettable::Value(t),
            None => Resettable::Reset,
        }
    }
}

} // verus!

// Specifications of std traits implemented above: these impls exist only for Verus, so the module
// is excluded from normal builds.
#[cfg(verus_keep_ghost)]
mod spec_impls {
    use super::*;
    use vstd::std_specs::convert::FromSpecImpl;

    verus! {

    impl<T> FromSpecImpl<T> for Resettable<T> {
        open spec fn obeys_from_spec() -> bool {
            true
        }

        open spec fn from_spec(v: T) -> Resettable<T> {
            Resettable::Value(v)
        }
    }

    impl<T> FromSpecImpl<Option<T>> for Resettable<T> {
        open spec fn obeys_from_spec() -> bool {
            true
        }

        open spec fn from_spec(v: Option<T>) -> Resettable<T> {
            Resettable::spec_from_option(v)
        }
    }

    } // verus!
}
