use crate::builder::OsStr;
use vstd::prelude::*;

/// Operations to perform on argument values
///
/// These do not apply to [`ValueSource::DefaultValue`][crate::parser::ValueSource::DefaultValue]
#[verus_verify]
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "unstable-v5", non_exhaustive)]
pub enum ArgPredicate {
    /// Is the argument present?
    IsPresent,
    /// Does the argument match the specified value?
    Equals(OsStr),
}

#[verus_verify]
impl<S: Into<OsStr>> From<S> for ArgPredicate {
    #[verus_spec(ret =>
        ensures
            match ret {
                ArgPredicate::Equals(v) => call_ensures(Into::<OsStr>::into, (other,), v),
                ArgPredicate::IsPresent => false,
            },
    )]
    fn from(other: S) -> Self {
        Self::Equals(other.into())
    }
}

// Specifications of std traits implemented above: these impls exist only for Verus, so the module
// is excluded from normal builds.
#[cfg(verus_keep_ghost)]
mod spec_impls {
    use super::*;
    use vstd::std_specs::convert::FromSpecImpl;

    verus! {

    // The `From` impl states its result in its own `ensures`, through `call_ensures` of the
    // conversion into `OsStr`.
    impl<S: Into<OsStr>> FromSpecImpl<S> for ArgPredicate {
        open spec fn obeys_from_spec() -> bool {
            false
        }

        open spec fn from_spec(v: S) -> ArgPredicate {
            arbitrary()
        }
    }

    } // verus!
}
