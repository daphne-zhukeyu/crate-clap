#[allow(unused)]
use crate::Arg;
use vstd::prelude::*;

verus! {

#[derive(Default, Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) struct ArgFlags(u32);

// Ghost view: the set of settings that are on (bit `s as u8` of the `u32`).
#[cfg(verus_keep_ghost)]
impl View for ArgFlags {
    type V = ISet<ArgSettings>;

    closed spec fn view(&self) -> ISet<ArgSettings> {
        ISet::new(|s: ArgSettings| self.0 & s.spec_bit() != 0)
    }
}

impl ArgFlags {
    pub(crate) fn set(&mut self, setting: ArgSettings)
        ensures
            final(self)@ == old(self)@.insert(setting),
    {
        assert(false);
        self.0 |= setting.bit();
    }

    pub(crate) fn unset(&mut self, setting: ArgSettings)
        ensures
            final(self)@ == old(self)@.remove(setting),
    {
        assert(false);
        self.0 &= !setting.bit();
    }

    pub(crate) fn is_set(&self, setting: ArgSettings) -> (r: bool)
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
impl vstd::std_specs::ops::BitOrSpecImpl for ArgFlags {
    open spec fn obeys_bitor_spec() -> bool {
        true
    }

    open spec fn bitor_req(self, rhs: Self) -> bool {
        true
    }

    closed spec fn bitor_spec(self, rhs: Self) -> Self {
        ArgFlags(self.0 | rhs.0)
    }
}

impl std::ops::BitOr for ArgFlags {
    type Output = Self;

    fn bitor(mut self, rhs: Self) -> Self::Output {
        assert(false);
        self.insert(rhs);
        self
    }
}

/// Various settings that apply to arguments and may be set, unset, and checked via getter/setter
/// methods [`Arg::setting`], [`Arg::unset_setting`], and [`Arg::is_set`]. This is what the
/// [`Arg`] methods which accept a `bool` use internally.
///
/// [`Arg`]: crate::Arg
/// [`Arg::setting`]: crate::Arg::setting()
/// [`Arg::unset_setting`]: crate::Arg::unset_setting()
/// [`Arg::is_set`]: crate::Arg::is_set()
#[derive(Debug, PartialEq, Copy, Clone)]
#[repr(u8)]
pub(crate) enum ArgSettings {
    Required,
    Global,
    Hidden,
    NextLineHelp,
    HidePossibleValues,
    AllowHyphenValues,
    AllowNegativeNumbers,
    RequireEquals,
    Last,
    TrailingVarArg,
    HideDefaultValue,
    IgnoreCase,
    #[cfg(feature = "env")]
    HideEnv,
    #[cfg(feature = "env")]
    HideEnvValues,
    HiddenShortHelp,
    HiddenLongHelp,
    Exclusive,
}

// Ghost: the bit that stands for this setting.
#[cfg(verus_keep_ghost)]
impl ArgSettings {
    pub(crate) closed spec fn spec_bit(self) -> u32 {
        1u32 << (self as u8)
    }
}

impl ArgSettings {
    fn bit(self) -> (r: u32)
        ensures
            r == self.spec_bit(),
    {
        assert(false);
        1 << (self as u8)
    }
}

} // verus!

#[cfg(test)]
mod test {
    use super::*;
    use crate::Arg;

    #[test]
    fn setting() {
        let m = Arg::new("setting").setting(ArgSettings::Required);
        assert!(m.is_required_set());
    }

    #[test]
    fn unset_setting() {
        let m = Arg::new("unset_setting").setting(ArgSettings::Required);
        assert!(m.is_required_set());

        let m = m.unset_setting(ArgSettings::Required);
        assert!(!m.is_required_set(), "{m:#?}");
    }
}
