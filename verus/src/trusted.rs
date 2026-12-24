//! The trusted base of the Verus verification of `clap_builder`, in one place.
//!
//! Everything in this module is assumed, not proved: Verus takes each `assume_specification`
//! (the contract of a function whose body it does not check) and each opaque type declaration
//! (`external_type_specification` + `external_body`: a type whose fields Verus does not see) on
//! trust. `VERIFICATION.md` ("Trusted base") justifies every entry. `verus --no-cheating` rejects
//! only items of this module (its first check rejects the five opaque types and stops there; see
//! `repro/no_cheating/`).
//!
//! In a normal build the module is empty: `verus!` erases the specifications, and the proxy types
//! of the opaque type declarations are `#[cfg(verus_keep_ghost)]`.

use vstd::prelude::*;

verus! {

// ---------------------------------------------------------------------------------------------
// std items that vstd (0.0.0-2026-12-06-0432) does not specify
// ---------------------------------------------------------------------------------------------

// vstd models `RangeInclusive` by its view `r@` (start, end, exhausted) and specifies
// `RangeInclusive::new` with it, but not the `start()`/`end()` accessors. Both return the stored
// bound regardless of `exhausted` (std: "Returns the lower/upper bound of the range").
pub assume_specification<Idx>[ core::ops::RangeInclusive::<Idx>::start ](
    r: &core::ops::RangeInclusive<Idx>,
) -> (ret: &Idx)
    ensures
        *ret == r@.start,
;

pub assume_specification<Idx>[ core::ops::RangeInclusive::<Idx>::end ](
    r: &core::ops::RangeInclusive<Idx>,
) -> (ret: &Idx)
    ensures
        *ret == r@.end,
;

// vstd specifies `bool::then` but not `bool::then_some` (std: `if self { Some(t) } else { None }`).
pub assume_specification<T>[ bool::then_some ](b: bool, t: T) -> (ret: Option<T>)
    ensures
        ret == (if b { Some(t) } else { None }),
;

// vstd does not specify `Vec::extend` (`impl Extend<T> for Vec<T>`). std: it appends the
// iterator's items. Assumed here only that the existing elements stay, in order, at the front (the
// appended items are not described).
pub assume_specification<T, A: core::alloc::Allocator, I: IntoIterator<Item = T>>[ <Vec<
    T,
    A,
> as Extend<T>>::extend::<I> ](vec: &mut Vec<T, A>, iter: I)
    ensures
        old(vec)@.len() <= final(vec)@.len(),
        final(vec)@.subrange(0, old(vec)@.len() as int) == old(vec)@,
;

// vstd does not specify `Option::as_deref`. std: `Some(x)` gives `Some(x.deref())`, `None` gives
// `None`.
pub assume_specification<T: core::ops::Deref>[ Option::<T>::as_deref ](option: &Option<T>) -> (ret:
    Option<&T::Target>)
    ensures
        ret is Some <==> option is Some,
        option is Some ==> call_ensures(T::deref, (&option->0,), ret->0),
;

// vstd specifies `Option::get_or_insert` but not `get_or_insert_with`. std: if `None`, stores
// `f()`; returns a reference to the contained value.
pub assume_specification<T, F: FnOnce() -> T>[ Option::<T>::get_or_insert_with ](
    option: &mut Option<T>,
    f: F,
) -> (ret: &mut T)
    requires
        *old(option) is None ==> f.requires(()),
    ensures
        match *old(option) {
            Some(x) => *ret == x,
            None => f.ensures((), *ret),
        },
        *final(option) == Some(*final(ret)),
;

// ---------------------------------------------------------------------------------------------
// clap_builder types Verus cannot model, made opaque
// ---------------------------------------------------------------------------------------------

// `builder::OsStr` wraps a `&'static std::ffi::OsStr`, a platform string vstd does not model
// (declaring std's unsized `OsStr` itself opaque is rejected by Verus). Verified code only stores,
// moves and compares these values; the functions it calls on them are specified below.
#[cfg(verus_keep_ghost)] // a proxy type: `verus!` would keep it in normal builds
#[verifier::external_type_specification]
#[verifier::external_body]
#[allow(unreachable_pub)] // must be as visible as the type it specifies
pub struct ExClapOsStr(crate::builder::OsStr);

// `ValueParser` holds a `Box<dyn AnyValueParser>` (trait objects are not supported by Verus).
// Verified code only stores and moves these values.
#[cfg(verus_keep_ghost)] // a proxy type: `verus!` would keep it in normal builds
#[verifier::external_type_specification]
#[verifier::external_body]
#[allow(unreachable_pub)] // must be as visible as the type it specifies
pub struct ExValueParser(crate::builder::ValueParser);

// `Extensions` maps `TypeId`s to `Arc<dyn Any>` values (trait objects are not supported by
// Verus). Verified code only stores and moves these values.
#[cfg(verus_keep_ghost)] // a proxy type: `verus!` would keep it in normal builds
#[verifier::external_type_specification]
#[verifier::external_body]
pub(crate) struct ExExtensions(crate::builder::Extensions);

// `Deferred` holds the `fn(Command) -> Command` given to `Command::defer` (function-pointer types
// are not supported by Verus). Verified code only stores and moves these values.
#[cfg(verus_keep_ghost)] // a proxy type: `verus!` would keep it in normal builds
#[verifier::external_type_specification]
#[verifier::external_body]
pub(crate) struct ExDeferred(crate::builder::Deferred);

// `anstyle::Style` (an external crate's terminal style: colors and effects). Verified code only
// stores, copies and returns these values.
#[cfg(verus_keep_ghost)] // a proxy type: `verus!` would keep it in normal builds
#[verifier::external_type_specification]
#[verifier::external_body]
#[allow(unreachable_pub)] // must be as visible as the type it specifies
pub struct ExStyle(anstyle::Style);

impl crate::builder::Styles {
    /// Spec: the style without colors or effects that `anstyle::Style::new()` returns (an
    /// associated function of `Styles` because `Style` is a foreign type).
    pub uninterp spec fn spec_style_new() -> anstyle::Style;
}

// `anstyle::Style::new()` is a `const fn` returning the style without colors or effects; it is
// the same value every time (`spec_style_new`).
pub assume_specification[ anstyle::Style::new ]() -> (ret: anstyle::Style)
    ensures
        ret == crate::builder::Styles::spec_style_new(),
;

impl crate::builder::OsStr {
    /// Spec: the `OsStr` holding the UTF-8 encoding of the characters `s`.
    pub uninterp spec fn spec_from_str(s: Seq<char>) -> crate::builder::OsStr;
}

// ---------------------------------------------------------------------------------------------
// clap_builder functions that cannot be verified but that verified code calls
// ---------------------------------------------------------------------------------------------

// `OsStr::from(&'static str)` is `Self::from_static_ref(std::ffi::OsStr::new(name))`: it holds the
// string's bytes as a platform string. `spec_from_str` names that value; nothing else about it is
// assumed.
pub assume_specification[ <crate::builder::OsStr as From<&'static str>>::from ](
    name: &'static str,
) -> (ret: crate::builder::OsStr)
    ensures
        ret == crate::builder::OsStr::spec_from_str(name@),
;

// `ValueRange::from(start..end)` and `ValueRange::from(start..=end)` call `ValueRange::raw`,
// whose `debug_assert!(start_inclusive <= end_inclusive)` fails for empty and reversed ranges.
// That would be a precondition, but a trait impl cannot add `requires`. Assumed: when they
// return, they return the documented range (in debug builds they panic on such input instead).
pub assume_specification[ <crate::builder::ValueRange as From<
    core::ops::Range<usize>,
>>::from ](range: core::ops::Range<usize>) -> (ret: crate::builder::ValueRange)
    ensures
        ret == crate::builder::ValueRange::spec_raw(
            range.start,
            crate::builder::ValueRange::spec_exclusive_end(range.end),
        ),
;

pub assume_specification[ <crate::builder::ValueRange as From<
    core::ops::RangeInclusive<usize>,
>>::from ](range: core::ops::RangeInclusive<usize>) -> (ret: crate::builder::ValueRange)
    ensures
        ret == crate::builder::ValueRange::spec_raw(range@.start, range@.end),
;

// ---------------------------------------------------------------------------------------------
// Derived `Default` impls (Verus does not process `#[derive(Default)]`)
// ---------------------------------------------------------------------------------------------

// `#[derive(Default)]` sets every field to its type's default: `Str::default()` (the derived
// `Default` of `Str`, whose `Inner::default()` is `Inner::from_static_ref("")`), `None`,
// `Vec::new()`, `false`.
pub assume_specification[ <crate::builder::PossibleValue as Default>::default ]() -> (ret:
    crate::builder::PossibleValue)
    ensures
        ret.spec_name() == crate::builder::Str::spec_from_static(""),
        ret.spec_help() is None,
        ret.spec_aliases() == Seq::<crate::builder::Str>::empty(),
        !ret.spec_hide(),
;

// `#[derive(Default)]` on `Arg`: every field takes its type's default (the derived `Default` of
// `Id` is the id `""`; `ArgFlags::default()` has no setting set).
pub assume_specification[ <crate::builder::Arg as Default>::default ]() -> (ret:
    crate::builder::Arg)
    ensures
        ret@ == crate::builder::Arg::spec_default_view(),
;

// `#[derive(Default)]` on `ArgGroup`: id `""`, no args, requirements or conflicts, flags false.
pub assume_specification[ <crate::builder::ArgGroup as Default>::default ]() -> (ret:
    crate::builder::ArgGroup)
    ensures
        ret@ == crate::builder::ArgGroup::spec_default_view(),
;

// `#[derive(Default)]` on `Str`: `Inner::default()`, the empty static string.
pub assume_specification[ <crate::builder::Str as Default>::default ]() -> (ret: crate::builder::Str)
    ensures
        ret == crate::builder::Str::spec_from_static(""),
;

// `#[derive(Default)]` on `AppFlags(u32)`: `AppFlags(0)`, no setting set.
pub assume_specification[ <crate::builder::AppFlags as Default>::default ]() -> (ret:
    crate::builder::AppFlags)
    ensures
        forall|t: crate::builder::AppSettings| !(#[trigger] ret.spec_is_set(t)),
;

// `#[derive(Default)]` on `MKeyMap`: no arguments, no keys.
pub assume_specification[ <crate::mkeymap::MKeyMap as Default>::default ]() -> (ret:
    crate::mkeymap::MKeyMap)
    ensures
        ret.spec_args() == Seq::<crate::builder::Arg>::empty(),
        ret.spec_keys() == Seq::<crate::mkeymap::Key>::empty(),
;

} // verus!
