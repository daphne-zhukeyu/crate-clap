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

verus! {

impl ValueSource {
    /// Spec: the position in the declaration, which is the precedence.
    pub open spec fn spec_rank(&self) -> u8 {
        match self {
            Self::DefaultValue => 0u8,
            Self::EnvVariable => 1u8,
            Self::CommandLine => 2u8,
        }
    }

    /// Spec: the comparison by precedence.
    pub open spec fn spec_cmp(self, other: ValueSource) -> core::cmp::Ordering {
        if self.spec_rank() < other.spec_rank() {
            core::cmp::Ordering::Less
        } else if self.spec_rank() > other.spec_rank() {
            core::cmp::Ordering::Greater
        } else {
            core::cmp::Ordering::Equal
        }
    }
}

} // verus!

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
