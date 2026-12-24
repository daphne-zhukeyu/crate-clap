#[allow(unused)]
use crate::Arg;
use vstd::prelude::*;

#[verus_verify]
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) struct ArgFlags(u32);

// Written out instead of `#[derive(Default)]` (the same code), which Verus ignores.
#[verus_verify]
impl Default for ArgFlags {
    #[verus_spec(ret => ensures ret.spec_is_empty())]
    fn default() -> Self {
        Self(Default::default())
    }
}

verus! {

// Specification of `ArgFlags`: `spec_is_set(s)` is whether the bit of setting `s` is set. The
// lemmas say that setting, clearing or or-ing bits changes exactly the expected settings.
impl ArgFlags {
    /// Spec: whether `setting` is set.
    pub(crate) closed spec fn spec_is_set(&self, setting: ArgSettings) -> bool {
        self.0 & setting.spec_bit() != 0
    }

    /// Spec: no setting is set.
    #[allow(unreachable_pub)] // `pub` so that the contract of `Default` can name it
    pub closed spec fn spec_is_empty(&self) -> bool {
        self.0 == 0
    }

    /// Spec: the flags whose bits are set in `self` or in `other`.
    pub(crate) closed spec fn spec_or(self, other: ArgFlags) -> ArgFlags {
        ArgFlags(self.0 | other.0)
    }

    pub(crate) proof fn lemma_empty(self)
        requires
            self.spec_is_empty(),
        ensures
            forall|t: ArgSettings| !(#[trigger] self.spec_is_set(t)),
    {
        assert forall|t: ArgSettings| !(#[trigger] self.spec_is_set(t)) by {
            let b = t.spec_bit();
            assert(0u32 & b == 0) by (bit_vector);
        }
    }
}

impl ArgSettings {
    /// Spec: the bit of this setting.
    pub(crate) closed spec fn spec_bit(self) -> u32 {
        1u32 << (self as u8)
    }
}

pub(crate) proof fn lemma_or_bit(bits: u32, k: u8, j: u8)
    requires
        k < 32,
        j < 32,
    ensures
        (bits | (1u32 << k)) & (1u32 << j) != 0 <==> (k == j || bits & (1u32 << j) != 0),
{
    assert((bits | (1u32 << k)) & (1u32 << j) != 0 <==> (k == j || bits & (1u32 << j) != 0))
        by (bit_vector)
        requires
            k < 32,
            j < 32,
    ;
}

pub(crate) proof fn lemma_and_not_bit(bits: u32, k: u8, j: u8)
    requires
        k < 32,
        j < 32,
    ensures
        (bits & !(1u32 << k)) & (1u32 << j) != 0 <==> (k != j && bits & (1u32 << j) != 0),
{
    assert((bits & !(1u32 << k)) & (1u32 << j) != 0 <==> (k != j && bits & (1u32 << j) != 0))
        by (bit_vector)
        requires
            k < 32,
            j < 32,
    ;
}

pub(crate) proof fn lemma_or(a: u32, b: u32, j: u8)
    requires
        j < 32,
    ensures
        (a | b) & (1u32 << j) != 0 <==> (a & (1u32 << j) != 0 || b & (1u32 << j) != 0),
{
    assert((a | b) & (1u32 << j) != 0 <==> (a & (1u32 << j) != 0 || b & (1u32 << j) != 0))
        by (bit_vector)
        requires
            j < 32,
    ;
}

} // verus!

#[verus_verify]
impl ArgFlags {
    #[verus_spec(
        ensures
            forall|t: ArgSettings|
                #[trigger] final(self).spec_is_set(t) == (t == setting || old(self).spec_is_set(t)),
    )]
    pub(crate) fn set(&mut self, setting: ArgSettings) {
        self.0 |= setting.bit();
        proof! {
            assert forall|t: ArgSettings|
                #[trigger] self.spec_is_set(t) == (t == setting || old(self).spec_is_set(t)) by {
                lemma_or_bit(old(self).0, setting as u8, t as u8);
            }
        }
    }

    #[verus_spec(
        ensures
            forall|t: ArgSettings|
                #[trigger] final(self).spec_is_set(t) == (t != setting && old(self).spec_is_set(t)),
    )]
    pub(crate) fn unset(&mut self, setting: ArgSettings) {
        self.0 &= !setting.bit();
        proof! {
            assert forall|t: ArgSettings|
                #[trigger] self.spec_is_set(t) == (t != setting && old(self).spec_is_set(t)) by {
                lemma_and_not_bit(old(self).0, setting as u8, t as u8);
            }
        }
    }

    #[verus_spec(ret => ensures ret == self.spec_is_set(setting))]
    pub(crate) fn is_set(&self, setting: ArgSettings) -> bool {
        self.0 & setting.bit() != 0
    }

    #[verus_spec(
        ensures
            *final(self) == old(self).spec_or(other),
            forall|t: ArgSettings|
                #[trigger] final(self).spec_is_set(t)
                    == (old(self).spec_is_set(t) || other.spec_is_set(t)),
    )]
    pub(crate) fn insert(&mut self, other: Self) {
        self.0 |= other.0;
        proof! {
            assert forall|t: ArgSettings|
                #[trigger] self.spec_is_set(t)
                    == (old(self).spec_is_set(t) || other.spec_is_set(t)) by {
                lemma_or(old(self).0, other.0, t as u8);
            }
        }
    }
}

#[verus_verify]
impl std::ops::BitOr for ArgFlags {
    type Output = Self;

    fn bitor(mut self, rhs: Self) -> Self::Output {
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
#[verus_verify]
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

#[verus_verify]
impl ArgSettings {
    #[verus_spec(ret => ensures ret == self.spec_bit())]
    fn bit(self) -> u32 {
        1 << (self as u8)
    }
}

verus! {

// `a | b` has the settings of both (`spec_or`; which settings those are: `ArgFlags::insert`). Here,
// not in a `spec_impls` submodule, because a public trait impl cannot name the crate-internal
// `spec_or` in an `open` body, and `closed` bodies are visible only in this module.
#[cfg(verus_keep_ghost)]
impl vstd::std_specs::ops::BitOrSpecImpl for ArgFlags {
    open spec fn obeys_bitor_spec() -> bool {
        true
    }

    open spec fn bitor_req(self, rhs: ArgFlags) -> bool {
        true
    }

    closed spec fn bitor_spec(self, rhs: ArgFlags) -> ArgFlags {
        self.spec_or(rhs)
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
