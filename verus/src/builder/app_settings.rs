#[allow(unused)]
use crate::Arg;
#[allow(unused)]
use crate::Command;
use vstd::prelude::*;

#[verus_verify]
#[derive(Default, Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) struct AppFlags(u32);

verus! {

// Specification of `AppFlags`: `spec_is_set(s)` is whether the bit of setting `s` is set (the
// bit-vector lemmas are shared with `ArgFlags`, see `arg_settings.rs`).
impl AppFlags {
    #[allow(unreachable_pub)] // `pub` so that `trusted.rs` can state the derived `Default`
    pub closed spec fn spec_is_set(&self, setting: AppSettings) -> bool {
        self.0 & setting.spec_bit() != 0
    }

    pub(crate) closed spec fn spec_is_empty(&self) -> bool {
        self.0 == 0
    }

    pub(crate) proof fn lemma_empty(self)
        requires
            self.spec_is_empty(),
        ensures
            forall|t: AppSettings| !(#[trigger] self.spec_is_set(t)),
    {
        assert forall|t: AppSettings| !(#[trigger] self.spec_is_set(t)) by {
            let b = t.spec_bit();
            assert(0u32 & b == 0) by (bit_vector);
        }
    }
}

impl AppSettings {
    pub(crate) closed spec fn spec_bit(self) -> u32 {
        1u32 << (self as u8)
    }
}

} // verus!

#[verus_verify]
impl AppFlags {
    #[verus_spec(
        ensures
            forall|t: AppSettings|
                #[trigger] final(self).spec_is_set(t) == (t == setting || old(self).spec_is_set(t)),
    )]
    pub(crate) fn set(&mut self, setting: AppSettings) {
        self.0 |= setting.bit();
        proof! {
            assert forall|t: AppSettings|
                #[trigger] self.spec_is_set(t) == (t == setting || old(self).spec_is_set(t)) by {
                super::arg_settings::lemma_or_bit(old(self).0, setting as u8, t as u8);
            }
        }
    }

    #[verus_spec(
        ensures
            forall|t: AppSettings|
                #[trigger] final(self).spec_is_set(t) == (t != setting && old(self).spec_is_set(t)),
    )]
    pub(crate) fn unset(&mut self, setting: AppSettings) {
        self.0 &= !setting.bit();
        proof! {
            assert forall|t: AppSettings|
                #[trigger] self.spec_is_set(t) == (t != setting && old(self).spec_is_set(t)) by {
                super::arg_settings::lemma_and_not_bit(old(self).0, setting as u8, t as u8);
            }
        }
    }

    #[verus_spec(ret => ensures ret == self.spec_is_set(setting))]
    pub(crate) fn is_set(&self, setting: AppSettings) -> bool {
        self.0 & setting.bit() != 0
    }

    #[verus_spec(
        ensures
            forall|t: AppSettings|
                #[trigger] final(self).spec_is_set(t)
                    == (old(self).spec_is_set(t) || other.spec_is_set(t)),
    )]
    pub(crate) fn insert(&mut self, other: Self) {
        self.0 |= other.0;
        proof! {
            assert forall|t: AppSettings|
                #[trigger] self.spec_is_set(t)
                    == (old(self).spec_is_set(t) || other.spec_is_set(t)) by {
                super::arg_settings::lemma_or(old(self).0, other.0, t as u8);
            }
        }
    }
}

// Verified for absence of errors only: a trait impl is public, so its postcondition could not
// name the crate-internal `spec_is_set`.
#[verus_verify]
impl std::ops::BitOr for AppFlags {
    type Output = Self;

    fn bitor(mut self, rhs: Self) -> Self::Output {
        self.insert(rhs);
        self
    }
}

/// Application level settings, which affect how [`Command`] operates
///
/// <div class="warning">
///
/// **NOTE:** When these settings are used, they apply only to current command, and are *not*
/// propagated down or up through child or parent subcommands
///
/// </div>
///
/// [`Command`]: crate::Command
#[verus_verify]
#[derive(Debug, PartialEq, Copy, Clone)]
#[repr(u8)]
pub(crate) enum AppSettings {
    IgnoreErrors,
    AllowHyphenValues,
    AllowNegativeNumbers,
    AllArgsOverrideSelf,
    AllowMissingPositional,
    TrailingVarArg,
    DontDelimitTrailingValues,
    InferLongArgs,
    InferSubcommands,
    SubcommandRequired,
    AllowExternalSubcommands,
    Multicall,
    SubcommandsNegateReqs,
    ArgsNegateSubcommands,
    SubcommandPrecedenceOverArg,
    FlattenHelp,
    ArgRequiredElseHelp,
    NextLineHelp,
    DisableColoredHelp,
    DisableHelpFlag,
    DisableHelpSubcommand,
    DisableVersionFlag,
    PropagateVersion,
    Hidden,
    HidePossibleValues,
    HelpExpected,
    NoBinaryName,
    #[allow(dead_code)]
    ColorAuto,
    ColorAlways,
    ColorNever,
    Built,
    BinNameBuilt,
}

#[verus_verify]
impl AppSettings {
    #[verus_spec(ret => ensures ret == self.spec_bit())]
    fn bit(self) -> u32 {
        1 << (self as u8)
    }
}

// Specifications of std traits implemented above: these impls exist only for Verus, so the module
// is excluded from normal builds.
#[cfg(verus_keep_ghost)]
mod spec_impls {
    use super::*;
    use vstd::std_specs::ops::BitOrSpecImpl;

    verus! {

    // `|` has no precondition; its result is described only by `insert` (the public trait cannot
    // name the crate-internal `spec_is_set`).
    impl BitOrSpecImpl for AppFlags {
        open spec fn obeys_bitor_spec() -> bool {
            false
        }

        open spec fn bitor_req(self, rhs: AppFlags) -> bool {
            true
        }

        open spec fn bitor_spec(self, rhs: AppFlags) -> AppFlags {
            arbitrary()
        }
    }

    } // verus!
}
