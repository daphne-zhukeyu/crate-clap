use crate::builder::OsStr;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::convert::FromSpecImpl;
use vstd::prelude::*;

verus! {

/// Operations to perform on argument values
///
/// These do not apply to [`ValueSource::DefaultValue`][crate::parser::ValueSource::DefaultValue]
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "unstable-v5", non_exhaustive)]
pub enum ArgPredicate {
    /// Is the argument present?
    IsPresent,
    /// Does the argument match the specified value?
    Equals(OsStr),
}

/// `ArgPredicate::from(v)` is `Equals(v.into())`; no closed form for a generic `S`.
#[cfg(verus_keep_ghost)]
impl<S: Into<OsStr>> FromSpecImpl<S> for ArgPredicate {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(other: S) -> Self {
        arbitrary()
    }
}

impl<S: Into<OsStr>> From<S> for ArgPredicate {
    fn from(other: S) -> (r: Self)
        ensures
            r matches ArgPredicate::Equals(v) && call_ensures(S::into, (other,), v),
    {
        assert(false);
        Self::Equals(other.into())
    }
}

} // verus!
