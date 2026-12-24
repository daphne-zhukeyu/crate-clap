use vstd::prelude::*;

/// Origin of the argument's value
#[verus_verify]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum ValueSource {
    /// Value came [`Arg::default_value`][crate::Arg::default_value]
    DefaultValue,
    /// Value came [`Arg::env`][crate::Arg::env]
    EnvVariable,
    /// Value was passed in on the command-line
    CommandLine,
}

#[verus_verify]
impl ValueSource {
    #[verus_spec(ret => ensures ret == !(self is DefaultValue))]
    pub(crate) fn is_explicit(self) -> bool {
        self != Self::DefaultValue
    }
}

// Specifications of std traits implemented above: these impls exist only for Verus, so the module
// is excluded from normal builds.
#[cfg(verus_keep_ghost)]
mod spec_impls {
    use super::*;
    use vstd::std_specs::cmp::PartialEqSpecImpl;

    verus! {

    // The derived `PartialEq` compares the variants.
    impl PartialEqSpecImpl for ValueSource {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &ValueSource) -> bool {
            *self == *other
        }
    }

    } // verus!
}
