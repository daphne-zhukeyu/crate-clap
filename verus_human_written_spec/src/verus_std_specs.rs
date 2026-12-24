//! Trusted Verus specifications for std items that vstd (0.2026.12.06) does not model.
//!
//! Every item here is an assumption, not a proof. Only compiled while verifying
//! (`#[cfg(verus_keep_ghost)]` on the `mod` declaration in `lib.rs`). An external type or
//! function may be specified only once per crate, so all such specs live in this module.

use vstd::prelude::*;

verus! {

// --- std::ops::RangeInclusive accessors (used by builder/range.rs) ------------
// vstd (0.2026.12.06) specifies the range types themselves, `RangeInclusive::new` and the
// `RangeBounds` methods, but not these two accessors.

/// `RangeInclusive::start` returns the stored start (also after iteration).
pub assume_specification<Idx>[ std::ops::RangeInclusive::<Idx>::start ](
    r: &std::ops::RangeInclusive<Idx>,
) -> (ret: &Idx)
    ensures
        *ret == r@.start,
;

/// `RangeInclusive::end` returns the stored end (also after iteration).
pub assume_specification<Idx>[ std::ops::RangeInclusive::<Idx>::end ](
    r: &std::ops::RangeInclusive<Idx>,
) -> (ret: &Idx)
    ensures
        *ret == r@.end,
;

// --- core::primitive::bool -------------------------------------------------

/// `b.then_some(t)` is `Some(t)` exactly when `b`.
pub assume_specification<T>[ bool::then_some ](b: bool, t: T) -> (ret: Option<T>)
    ensures
        b ==> ret == Some(t),
        !b ==> ret is None,
;

// --- std::ffi::OsStr / OsString (used by builder/action.rs) -----------------------
// Both are opaque. `OsString` must be declared too: otherwise Verus's trait-conflict checker
// fails on std's `Cow<'_, OsStr>` impls (`OsStr: Clone` not satisfied; see OSSTR_BLOCKER.md).

#[verifier::external_type_specification]
#[verifier::external_body]
#[allow(dead_code, unreachable_pub)]
pub struct ExOsStr(std::ffi::OsStr);

#[verifier::external_type_specification]
#[verifier::external_body]
#[allow(dead_code, unreachable_pub)]
pub struct ExOsString(std::ffi::OsString);

/// Declares `AsRef` to Verus (the bound on `OsStr::new`, and `AsRef` impls in clap). Like vstd's
/// `Borrow`, an impl may opt in to a spec through `AsRefSpecImpl`: when `obeys_as_ref_spec()`,
/// `as_ref` returns `as_ref_spec()`. Impls that don't opt in get no spec.
#[verifier::external_trait_specification]
#[verifier::external_trait_extension(AsRefSpec via AsRefSpecImpl)]
pub trait ExAsRef<T: core::marker::PointeeSized>: core::marker::PointeeSized {
    type ExternalTraitSpecificationFor: AsRef<T>;

    spec fn obeys_as_ref_spec() -> bool;

    spec fn as_ref_spec(&self) -> &T;

    fn as_ref(&self) -> (r: &T)
        ensures
            Self::obeys_as_ref_spec() ==> r == self.as_ref_spec(),
    ;
}

/// `<str as AsRef<str>>::as_ref` returns the string itself. **Why:** clap takes names as
/// `impl AsRef<str>` (e.g. `Command::mut_arg`); callers pass `&str`. Trusted (std's impl is
/// outside Verus).
#[verifier::assume_external_impl]
impl AsRefSpecImpl<str> for str {
    open spec fn obeys_as_ref_spec() -> bool {
        true
    }

    open spec fn as_ref_spec(&self) -> &str {
        self
    }
}

/// `AsRef` through a reference is `AsRef` of the referent (std's blanket `impl AsRef<U> for &T`).
/// Trusted (std's impl is outside Verus).
#[verifier::assume_external_impl]
impl<'a, T: ?Sized + AsRef<U>, U: ?Sized> AsRefSpecImpl<U> for &'a T {
    open spec fn obeys_as_ref_spec() -> bool {
        <T as AsRefSpec<U>>::obeys_as_ref_spec()
    }

    open spec fn as_ref_spec(&self) -> &U {
        (**self).as_ref_spec()
    }
}

/// The `OsStr` that `OsStr::new(s)` returns. Uninterpreted: only equal arguments are known to
/// give equal results.
pub uninterp spec fn spec_os_str_new<S: ?Sized>(s: &S) -> &std::ffi::OsStr;

/// `OsStr::new` is a pure conversion that cannot panic.
pub assume_specification<S: AsRef<std::ffi::OsStr> + ?Sized>[ std::ffi::OsStr::new::<S> ](
    s: &S,
) -> (ret: &std::ffi::OsStr)
    ensures
        ret == spec_os_str_new(s),
;

/// `std::path::PathBuf` exists as an opaque type. **Why:** `ValueParserFactory for PathBuf`.
#[verifier::external_type_specification]
#[verifier::external_body]
#[allow(dead_code, unreachable_pub)]
pub struct ExPathBuf(std::path::PathBuf);

/// Whether `util::eq_ignore_case(l, r)` holds: `str::eq_ignore_ascii_case` without the `unicode`
/// feature, `unicase::eq` (Unicode case folding) with it. Uninterpreted. **Why:**
/// `PossibleValue::matches` and argument value matching with `ignore_case`.
pub uninterp spec fn spec_eq_ignore_case(l: Seq<char>, r: Seq<char>) -> bool;

/// `OsString::as_os_str` returns the text the `OsString` owns, and cannot panic.
pub assume_specification[ std::ffi::OsString::as_os_str ](o: &std::ffi::OsString) -> (ret: &std::ffi::OsStr)
    ensures
        ret == spec_os_string_contents(o),
;

/// The characters of `str::to_ascii_lowercase(s)` (only `A`-`Z` change). Uninterpreted.
/// **Why:** `ValueHint::from_str`.
pub uninterp spec fn spec_to_ascii_lowercase(s: Seq<char>) -> Seq<char>;

/// `s` without its trailing whitespace (what `str::trim_end` returns).
pub open spec fn seq_trim_end(s: Seq<char>) -> Seq<char>
    decreases s.len(),
{
    if s.len() > 0 && vstd::std_specs::char::is_white_space(s.last()) {
        seq_trim_end(s.drop_last())
    } else {
        s
    }
}

/// `std::path::Path` exists as an opaque type. **Why:** `AsRef<Path>` impls of `Str`/`OsStr`.
#[verifier::external_type_specification]
#[verifier::external_body]
#[allow(dead_code, unreachable_pub)]
pub struct ExPath(std::path::Path);

/// The characters of `str::to_lowercase(s)` (Unicode lowercase mapping). Uninterpreted.
/// **Why:** `util::str_to_bool` compares the lowercased value with its literal tables.
pub uninterp spec fn spec_to_lowercase(s: Seq<char>) -> Seq<char>;

/// The characters an `OsString` owns, as an `OsStr` (what `OsString::as_os_str` returns).
/// Uninterpreted. **Why:** `OsString` is opaque; specs of fns that build one (e.g.
/// `OsStr::to_os_string`, `From<Str> for OsString`) say which text it holds through this.
pub uninterp spec fn spec_os_string_contents(o: &std::ffi::OsString) -> &std::ffi::OsStr;

/// Declares `std::fmt::Write` with no spec on its methods (each impl states its own ensures).
/// **Why:** `StyledStr` implements it.
#[verifier::external_trait_specification]
pub trait ExFmtWrite {
    type ExternalTraitSpecificationFor: core::fmt::Write;

    fn write_str(&mut self, s: &str) -> core::fmt::Result;

    fn write_char(&mut self, c: char) -> core::fmt::Result;
}

/// `anstyle::Style` (a terminal style; `Copy`) exists as an opaque type: specs can say which
/// `Style` a field holds, not what it looks like. **Why:** `builder::styling::Styles` stores
/// nine of them.
#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExStyle(anstyle::Style);

/// The `Style` that `Style::new()` returns ("no effects enabled"). Uninterpreted.
pub uninterp spec fn spec_style_new() -> anstyle::Style;

/// `Style::new` is a `const fn` that cannot panic.
pub assume_specification[ anstyle::Style::new ]() -> (ret: anstyle::Style)
    ensures
        ret == spec_style_new(),
;

/// `s` with every occurrence of `from` replaced by `to`, scanning left to right without overlaps
/// (what `str::replace(from, to)` returns, for a non-empty `from`).
pub open spec fn seq_replace(s: Seq<char>, from: Seq<char>, to: Seq<char>) -> Seq<char>
    decreases s.len(),
{
    if from.len() == 0 || s.len() < from.len() {
        s
    } else if s.subrange(0, from.len() as int) == from {
        to + seq_replace(s.subrange(from.len() as int, s.len() as int), from, to)
    } else {
        seq![s[0]] + seq_replace(s.subrange(1, s.len() as int), from, to)
    }
}

/// `anstyle`'s color types, declared with their variants (all public): specs can name colors.
#[verifier::external_type_specification]
pub struct ExColor(anstyle::Color);

#[verifier::external_type_specification]
pub struct ExAnsiColor(anstyle::AnsiColor);

#[verifier::external_type_specification]
pub struct ExAnsi256Color(anstyle::Ansi256Color);

#[verifier::external_type_specification]
pub struct ExRgbColor(anstyle::RgbColor);

/// The `Style` that `s.bold()` / `s.underline()` / `s.fg_color(c)` return. Uninterpreted: specs can
/// say which builder calls made a style, not what it looks like.
pub uninterp spec fn spec_style_bold(s: anstyle::Style) -> anstyle::Style;

pub uninterp spec fn spec_style_underline(s: anstyle::Style) -> anstyle::Style;

pub uninterp spec fn spec_style_fg_color(s: anstyle::Style, c: Option<anstyle::Color>) -> anstyle::Style;

/// `Style::bold`, `Style::underline`, `Style::fg_color` are `const fn` builders that cannot panic.
pub assume_specification[ anstyle::Style::bold ](s: anstyle::Style) -> (ret: anstyle::Style)
    ensures
        ret == spec_style_bold(s),
;

pub assume_specification[ anstyle::Style::underline ](s: anstyle::Style) -> (ret: anstyle::Style)
    ensures
        ret == spec_style_underline(s),
;

pub assume_specification[ anstyle::Style::fg_color ](s: anstyle::Style, c: Option<anstyle::Color>) -> (ret: anstyle::Style)
    ensures
        ret == spec_style_fg_color(s, c),
;

// --- Option methods with no vstd spec ---------------------------------------------------------

/// `Option::as_deref`: `None` stays `None`; `Some(x)` becomes `Some` of what `x.deref()` returns.
/// **Why:** clap getters return `self.field.as_deref()` (`Option<Str>` → `Option<&str>`).
pub assume_specification<T: core::ops::Deref>[ Option::<T>::as_deref ](option: &Option<T>) -> (r:
    Option<&<T as core::ops::Deref>::Target>)
    ensures
        option is None ==> r is None,
        option matches Some(x) ==> r matches Some(y) && call_ensures(
            <T as core::ops::Deref>::deref,
            (&x,),
            y,
        ),
;

/// `Option::get_or_insert_with`: a `None` option is first filled with what `f()` returns; the
/// result points at the (possibly new) contents. **Why:** `Arg::raw`.
pub assume_specification<T, F: FnOnce() -> T>[ Option::<T>::get_or_insert_with ](
    option: &mut Option<T>,
    f: F,
) -> (res: &mut T)
    ensures
        *old(option) matches Some(x) ==> *res == x,
        *old(option) is None ==> call_ensures(f, (), *res),
        *final(option) == Some(*final(res)),
;

// --- Opaque clap types (Trusted) ---------------------------------------------------------------
// Declared to Verus without their contents: specs can say which value a field holds, never what
// it contains. One attribute each; the exec definitions are unchanged.

/// Trusted: `ValueParser` wraps `Box<dyn AnyValueParser>` (trait objects with `TypeId`/`Any`).
#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExValueParser(crate::builder::ValueParser);

/// Which parser a `ValueParser` holds: one of the four built-in ones (`ValueParser::bool()`,
/// `string()`, `os_string()`, `path_buf()`), or any other `TypedValueParser` (`Other`).
pub enum ValueParserKind {
    Bool,
    String,
    OsString,
    PathBuf,
    Other,
}

/// Trusted: the kind of parser `vp` holds (uninterpreted; the constructors' ensures fix it).
pub uninterp spec fn spec_value_parser_kind(vp: &crate::builder::ValueParser) -> ValueParserKind;

/// Declares `TypedValueParser` (no methods specified) so generic `P: TypedValueParser` bounds
/// (e.g. `ValueParser::new`) can be.
#[verifier::external_trait_specification]
pub trait ExTypedValueParser: Clone + Send + Sync + 'static {
    type ExternalTraitSpecificationFor: crate::builder::TypedValueParser;

    type Value: Send + Sync + Clone;

    fn parse_ref(
        &self,
        cmd: &crate::Command,
        arg: Option<&crate::Arg>,
        value: &std::ffi::OsStr,
    ) -> Result<Self::Value, crate::Error>;

    fn parse_ref_(
        &self,
        cmd: &crate::Command,
        arg: Option<&crate::Arg>,
        value: &std::ffi::OsStr,
        _source: crate::parser::ValueSource,
    ) -> Result<Self::Value, crate::Error>;

    fn parse(
        &self,
        cmd: &crate::Command,
        arg: Option<&crate::Arg>,
        value: std::ffi::OsString,
    ) -> Result<Self::Value, crate::Error>;

    fn parse_(
        &self,
        cmd: &crate::Command,
        arg: Option<&crate::Arg>,
        value: std::ffi::OsString,
        _source: crate::parser::ValueSource,
    ) -> Result<Self::Value, crate::Error>;
}

/// The kind of an error (what `Error::kind` returns). Uninterpreted; fns that build errors state it.
pub uninterp spec fn spec_error_kind<F: crate::error::ErrorFormatter>(e: &crate::error::Error<F>) -> crate::error::ErrorKind;

/// The context of an error, by kind (what `Error::get` looks up). Uninterpreted; the context
/// fns of `Error` state how it changes.
#[cfg(feature = "error-context")]
pub uninterp spec fn spec_error_context<F: crate::error::ErrorFormatter>(e: &crate::error::Error<F>)
    -> Map<crate::error::ContextKind, crate::error::ContextValue>;

/// Trusted: `std::io::Error` exists as an opaque type. **Why:** `Error: From<io::Error>` and `Error::print`.
#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExIoError(std::io::Error);

/// The text of `o` if it is valid Unicode (what `OsStr::to_str` returns). Uninterpreted.
pub uninterp spec fn spec_os_str_to_str(o: &std::ffi::OsStr) -> Option<Seq<char>>;

/// Whether `o` is empty (`OsStr::is_empty`). Uninterpreted.
pub uninterp spec fn spec_os_str_is_empty(o: &std::ffi::OsStr) -> bool;

/// The integer `s` denotes in decimal (`str::parse::<i64>` / `parse::<u64>`; an optional sign, then
/// digits), if any. Uninterpreted.
pub uninterp spec fn spec_parse_i64(s: Seq<char>) -> Option<i64>;

pub uninterp spec fn spec_parse_u64(s: Seq<char>) -> Option<u64>;

/// `std::any::TypeId` exists as an opaque type. **Why:** `impl PartialEq<TypeId> for AnyValueId`.
#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExTypeId(core::any::TypeId);

/// Trusted: `AnyValueId` wraps a `std::any::TypeId` (and, in debug builds, the type's name).
#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExAnyValueId(crate::util::AnyValueId);

/// Trusted: `AnyValue` is an `Arc<dyn Any>` plus its `AnyValueId`.
#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExAnyValue(crate::util::AnyValue);

/// The `AnyValueId` of type `A` (`AnyValueId::of::<A>()`). Uninterpreted.
pub uninterp spec fn spec_type_id_of<A: ?Sized>() -> crate::util::AnyValueId;

/// The `AnyValueId` an `AnyValue` records (`AnyValue::type_id`). Uninterpreted.
pub uninterp spec fn spec_any_value_id(v: &crate::util::AnyValue) -> crate::util::AnyValueId;

/// The value of type `T` an `AnyValue` holds, if its type is `T`. Uninterpreted.
pub uninterp spec fn spec_any_value_get<T>(v: &crate::util::AnyValue) -> Option<T>;

/// Trusted: an `AnyValue` holds a `T` exactly when its recorded id is `T`'s (`AnyValue::new` records
/// the id of the type it stores; ids of distinct types differ, as `TypeId`s do).
#[verifier::external_body]
pub broadcast axiom fn axiom_any_value_get<T: 'static>(v: &crate::util::AnyValue)
    ensures
        #[trigger] spec_any_value_get::<T>(v) is Some <==> spec_any_value_id(v) == spec_type_id_of::<T>(),
;

/// Declares `std::error::Error` (no methods specified). **Why:** bounds on `Ranged*ValueParser`'s
/// `TypedValueParser` impls.
#[verifier::external_trait_specification]
pub trait ExStdError: core::fmt::Debug + core::fmt::Display {
    type ExternalTraitSpecificationFor: core::error::Error;
}

/// Declares `ToString` (no methods specified). **Why:** as `ExStdError`.
#[verifier::external_trait_specification]
pub trait ExToString {
    type ExternalTraitSpecificationFor: ToString;
}

/// Declares `core::any::Any` (no methods specified): a supertrait of clap's `Extension`, which
/// Verus must know to accept `T: Extension` bounds.
#[verifier::external_trait_specification]
pub trait ExAny: 'static {
    type ExternalTraitSpecificationFor: core::any::Any;
}

/// Trusted: the default error formatters (unit structs) exist; nothing is said about formatting.
/// **Why:** `ClapResult<T>` = `Result<T, Error<DefaultFormatter>>` in `Command`/`derive.rs` signatures.
#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExKindFormatter(crate::error::KindFormatter);

#[cfg(feature = "error-context")]
#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExRichFormatter(crate::error::RichFormatter);

/// Trusted: `Error` boxes a context map, a `dyn Error` source and a backtrace.
#[verifier::external_type_specification]
#[verifier::external_body]
#[verifier::reject_recursive_types(F)]
pub struct ExError<F: crate::error::ErrorFormatter>(crate::error::Error<F>);

/// Trusted: `std::iter::Cloned` and `Flatten` exist as opaque types. **Why:** `MatchedArg::indices`,
/// `vals_flatten` & co. return them.
#[verifier::external_type_specification]
#[verifier::external_body]
#[verifier::reject_recursive_types(I)]
pub struct ExCloned<I>(std::iter::Cloned<I>);

#[verifier::external_type_specification]
#[verifier::external_body]
#[verifier::reject_recursive_types(I)]
pub struct ExFlatten<I: Iterator>(std::iter::Flatten<I>) where I::Item: IntoIterator;

/// Trusted: the `clap_lex` command-line cursor types exist as opaque types. **Why:** parser signatures.
#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExRawArgs(clap_lex::RawArgs);

#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExArgCursor(clap_lex::ArgCursor);

#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExParsedArg<'s>(clap_lex::ParsedArg<'s>);

#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExShortFlags<'s>(clap_lex::ShortFlags<'s>);

} // verus!
