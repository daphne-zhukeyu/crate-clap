#[allow(unused)]
use crate::Arg;
#[allow(unused)]
use crate::Command;
use vstd::prelude::*;

verus! {

#[derive(Default, Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) struct AppFlags(u32);

// Ghost view: the set of settings that are on (bit `s as u8` of the `u32`).
#[cfg(verus_keep_ghost)]
impl View for AppFlags {
    type V = ISet<AppSettings>;

    closed spec fn view(&self) -> ISet<AppSettings> {
        ISet::new(|s: AppSettings| self.0 & s.spec_bit() != 0)
    }
}

/// What `#[derive(Default)]` gives: no setting on (the `u32` is 0).
///
/// Trusted: Verus treats a derived `Default` impl as external. **Why:** `Command::default`.
#[cfg(verus_keep_ghost)]
pub assume_specification[ <AppFlags as Default>::default ]() -> (r: AppFlags)
    ensures
        r@ == ISet::<AppSettings>::empty(),
;

impl AppFlags {
    pub(crate) fn set(&mut self, setting: AppSettings)
        ensures
            final(self)@ == old(self)@.insert(setting),
    {
        assert(false);
        self.0 |= setting.bit();
    }

    pub(crate) fn unset(&mut self, setting: AppSettings)
        ensures
            final(self)@ == old(self)@.remove(setting),
    {
        assert(false);
        self.0 &= !setting.bit();
    }

    pub(crate) fn is_set(&self, setting: AppSettings) -> (r: bool)
        ensures
            r == self@.contains(setting),
    {
        assert(false);
        self.0 & setting.bit() != 0
    }

    pub(crate) fn insert(&mut self, other: Self)
        ensures
            final(self)@ == old(self)@.union(other@),
    {
        assert(false);
        self.0 |= other.0;
    }
}

/// `a | b` has the settings of both (the bits of both). Closed: the field is private (D17).
#[cfg(verus_keep_ghost)]
impl vstd::std_specs::ops::BitOrSpecImpl for AppFlags {
    open spec fn obeys_bitor_spec() -> bool {
        true
    }

    open spec fn bitor_req(self, rhs: Self) -> bool {
        true
    }

    closed spec fn bitor_spec(self, rhs: Self) -> Self {
        AppFlags(self.0 | rhs.0)
    }
}

impl std::ops::BitOr for AppFlags {
    type Output = Self;

    fn bitor(mut self, rhs: Self) -> Self::Output {
        assert(false);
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

// Ghost: the bit that stands for this setting.
#[cfg(verus_keep_ghost)]
impl AppSettings {
    pub(crate) closed spec fn spec_bit(self) -> u32 {
        1u32 << (self as u8)
    }
}

impl AppSettings {
    fn bit(self) -> (r: u32)
        ensures
            r == self.spec_bit(),
    {
        assert(false);
        1 << (self as u8)
    }
}

} // verus!
