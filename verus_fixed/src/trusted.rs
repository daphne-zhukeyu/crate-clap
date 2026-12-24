//! The trusted base of the Verus verification of `clap_builder`, in one place.
//!
//! Everything in this module is assumed, not proved: Verus takes each `assume_specification`
//! (the contract of a function whose body it does not check) and each opaque type declaration
//! (`external_type_specification` + `external_body`: a type whose fields Verus does not see) on
//! trust. The only trusted items elsewhere are `external_body` functions next to the code they
//! belong to (`util/any_value.rs`, `builder/ext.rs`, `util/escape.rs`). `VERIFICATION.md` ("Trusted
//! base") justifies every entry; `repro/no_cheating/` has what `verus --no-cheating` rejects.
//!
//! In a normal build the module is empty: `verus!` erases the specifications, and the proxy types
//! of the opaque type declarations are `#[cfg(verus_keep_ghost)]`.

use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::iter::IteratorSpec;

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

/// Spec: `new` is `old` with the items of `iter.into_iter()` appended, in order. The items are
/// described only for iterators that follow vstd's iterator laws (std's iterators do); for others
/// `remaining()` has no meaning.
#[verifier::prophetic]
pub open spec fn spec_appended<T, I: IntoIterator<Item = T>>(
    old: Seq<T>,
    iter: I,
    new: Seq<T>,
) -> bool {
    exists|it: I::IntoIter| #[trigger]
        call_ensures(I::into_iter, (iter,), it) && (it.obeys_prophetic_iter_laws() ==> {
            &&& it.produces().len() == it.remaining().len()
            &&& it.produces().all(|p: bool| p)
            &&& new == old + it.remaining()
        })
}

// vstd does not specify `Vec::extend` (`impl Extend<T> for Vec<T>`). std: it appends the items of
// `iter.into_iter()`, in order, until the iterator ends.
pub assume_specification<T, A: core::alloc::Allocator, I: IntoIterator<Item = T>>[ <Vec<
    T,
    A,
> as Extend<T>>::extend::<I> ](vec: &mut Vec<T, A>, iter: I)
    ensures
        old(vec)@.len() <= final(vec)@.len(),
        final(vec)@.subrange(0, old(vec)@.len() as int) == old(vec)@,
        spec_appended(old(vec)@, iter, final(vec)@),
;

/// Spec: `new` holds the elements of `old` for which a call of `f` returned `true`, in order.
#[verifier::prophetic]
pub open spec fn spec_retained<T, F: FnMut(&T) -> bool>(old: Seq<T>, f: F, new: Seq<T>) -> bool {
    exists|keep: Seq<bool>| #![trigger keep.len()] {
        &&& keep.len() == old.len()
        &&& forall|i: int| 0 <= i < old.len() ==> #[trigger] call_ensures(f, (&old[i],), keep[i])
        &&& new == old.filter_index(|i: int| keep[i])
    }
}

// vstd does not specify `Vec::retain`. std: "removes all elements `e` for which `f(&e)` returns
// `false`. This method operates in place, visiting each element exactly once in the original order,
// and preserves the order of the retained elements". (It panics only if `f` does.)
pub assume_specification<T, A: core::alloc::Allocator, F: FnMut(&T) -> bool>[ Vec::<T, A>::retain ](
    vec: &mut Vec<T, A>,
    f: F,
)
    requires
        forall|x: &T| #[trigger] call_requires(f, (x,)),
    ensures
        spec_retained(old(vec)@, f, final(vec)@),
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

// std's platform strings, opaque: a specification can say which `OsStr` a value is or holds, not
// what it contains. `OsString` must be declared together with `OsStr`: Verus's trait-conflict
// check otherwise fails on std's `Cow<'_, OsStr>` impls (`OsStr: ToOwned<Owned = OsString>`).
#[cfg(verus_keep_ghost)] // proxy types: `verus!` would keep them in normal builds
#[verifier::external_type_specification]
#[verifier::external_body]
#[allow(unreachable_pub, dead_code)]
pub struct ExStdOsStr(std::ffi::OsStr);

#[cfg(verus_keep_ghost)]
#[verifier::external_type_specification]
#[verifier::external_body]
#[allow(unreachable_pub, dead_code)]
pub struct ExStdOsString(std::ffi::OsString);

// `std::io::Error`, opaque: verified code only turns one into a `crate::Error`.
#[cfg(verus_keep_ghost)]
#[verifier::external_type_specification]
#[verifier::external_body]
#[allow(unreachable_pub, dead_code)]
pub struct ExIoError(std::io::Error);

/// Spec: the platform string `OsStr::new(s)` returns. Uninterpreted: equal arguments give equal
/// results (for a `str`: equal characters, by the axiom below), nothing else is known.
pub uninterp spec fn spec_os_str_new<S: ?Sized>(s: &S) -> &std::ffi::OsStr;

/// For a `str` that is the platform string with its characters, so equal texts give equal results.
pub axiom fn axiom_os_str_new_text(a: &str, b: &str)
    requires
        a@ == b@,
    ensures
        spec_os_str_new(a) == spec_os_str_new(b),
;

// `OsStr::new` is a conversion without side effects that cannot panic (std: `s.as_ref()`).
pub assume_specification<S: AsRef<std::ffi::OsStr> + ?Sized>[ std::ffi::OsStr::new::<S> ](
    s: &S,
) -> (ret: &std::ffi::OsStr)
    ensures
        ret == spec_os_str_new(s),
;

/// std: `pub enum Infallible {}`, an enum without variants, has no values. An axiom, because Verus
/// has no fact about empty enums and rejects a `match` without arms.
pub axiom fn axiom_infallible_uninhabited(x: &std::convert::Infallible)
    ensures
        false,
;

// std: "Creates owned data from borrowed data": `OsStr::to_owned` copies the platform string.
pub assume_specification[ <std::ffi::OsStr as ToOwned>::to_owned ](s: &std::ffi::OsStr) -> (ret:
    std::ffi::OsString)
    ensures
        spec_os_string_contents(&ret) == s,
;

// std: "Converts to an `OsStr` slice".
pub assume_specification[ std::ffi::OsString::as_os_str ](s: &std::ffi::OsString) -> (ret:
    &std::ffi::OsStr)
    ensures
        ret == spec_os_string_contents(s),
;

// std: `impl Deref for OsString` gives the platform string (`&self[..]`).
pub assume_specification[ <std::ffi::OsString as std::ops::Deref>::deref ](s: &std::ffi::OsString) -> (ret:
    &std::ffi::OsStr)
    ensures
        ret == spec_os_string_contents(s),
;

// std: `impl From<String> for OsString`: "This conversion does not allocate or copy memory"; the
// platform string is that of the characters (what `OsStr::new` gives).
pub assume_specification[ <std::ffi::OsString as From<String>>::from ](s: String) -> (ret:
    std::ffi::OsString)
    ensures
        forall|t: &str| #[trigger] t@ == s@ ==> spec_os_string_contents(&ret) == spec_os_str_new(t),
;

// std: `impl From<String> for Vec<u8>` is `String::into_bytes`: the UTF-8 encoding.
pub assume_specification[ <Vec<u8> as From<String>>::from ](s: String) -> (ret: Vec<u8>)
    ensures
        ret@ == vstd::utf8::encode_utf8(s@),
;

// `std::path::PathBuf`, opaque: verified code only names the type. (`Path` must be declared with it,
// for the same reason as `OsString` with `OsStr`.)
#[cfg(verus_keep_ghost)]
#[verifier::external_type_specification]
#[verifier::external_body]
#[allow(unreachable_pub, dead_code)]
pub struct ExPath(std::path::Path);

#[cfg(verus_keep_ghost)]
#[verifier::external_type_specification]
#[verifier::external_body]
#[allow(unreachable_pub, dead_code)]
pub struct ExPathBuf(std::path::PathBuf);

/// std: `impl PartialEq for OsStr` compares the platform strings (`self.bytes().eq(other.bytes())`).
/// An axiom, because vstd's specification trait cannot be implemented for a foreign type here.
pub axiom fn axiom_os_str_eq(a: &std::ffi::OsStr, b: &std::ffi::OsStr)
    ensures
        <std::ffi::OsStr as vstd::std_specs::cmp::PartialEqSpec>::obeys_eq_spec(),
        vstd::std_specs::cmp::PartialEqSpec::eq_spec(a, b) <==> a == b,
;

/// std: `impl PartialEq<str> for OsStr` is `*self == *OsStr::new(other)`, and `impl PartialEq<OsStr>
/// for str` is `*other == *OsStr::new(self)`.
pub axiom fn axiom_os_str_eq_str(a: &std::ffi::OsStr, s: &str)
    ensures
        <std::ffi::OsStr as vstd::std_specs::cmp::PartialEqSpec<str>>::obeys_eq_spec(),
        <std::ffi::OsStr as vstd::std_specs::cmp::PartialEqSpec<str>>::eq_spec(a, s) <==> a == spec_os_str_new(s),
        <str as vstd::std_specs::cmp::PartialEqSpec<std::ffi::OsStr>>::obeys_eq_spec(),
        <str as vstd::std_specs::cmp::PartialEqSpec<std::ffi::OsStr>>::eq_spec(s, a) <==> a == spec_os_str_new(s),
;

/// Spec: whether a platform string is empty. Uninterpreted.
pub uninterp spec fn spec_os_str_is_empty(s: &std::ffi::OsStr) -> bool;

// std: "Checks whether the `OsStr` is empty".
pub assume_specification[ std::ffi::OsStr::is_empty ](s: &std::ffi::OsStr) -> (ret: bool)
    ensures
        ret == spec_os_str_is_empty(s),
;

// std: `impl From<OsString> for PathBuf`: "Converts an `OsString` into a `PathBuf`. This conversion
// does not allocate or copy memory". Without promises (`PathBuf` is opaque).
pub assume_specification[ <std::path::PathBuf as From<std::ffi::OsString>>::from ](s: std::ffi::OsString) -> std::path::PathBuf;

/// Spec: the platform string an `OsString` owns. Uninterpreted.
pub uninterp spec fn spec_os_string_contents(o: &std::ffi::OsString) -> &std::ffi::OsStr;

// ---------------------------------------------------------------------------------------------
// clap_builder types Verus cannot model, made opaque
// ---------------------------------------------------------------------------------------------

// `Extensions` maps `TypeId`s to `Arc<dyn Any>` values (trait objects are not supported by
// Verus). Verified code only stores and moves these values.
#[cfg(verus_keep_ghost)] // a proxy type: `verus!` would keep it in normal builds
#[verifier::external_type_specification]
#[verifier::external_body]
pub(crate) struct ExExtensions(crate::builder::Extensions);

/// Spec: the value of type `T` in the map, if any (a map holds at most one value of each type).
/// Uninterpreted: what is known about it comes from the specifications below.
pub(crate) uninterp spec fn spec_ext_get<T>(e: crate::builder::Extensions) -> Option<T>;

/// Spec: the map without values that `Extensions::default()` gives.
#[allow(private_interfaces)]
pub uninterp spec fn spec_ext_empty() -> crate::builder::Extensions;

/// The empty map holds no value of any type.
pub(crate) broadcast axiom fn axiom_ext_empty<T>()
    ensures
        #[trigger] spec_ext_get::<T>(spec_ext_empty()) is None,
;

// `AnyValue` wraps an `Arc<dyn Any + Send + Sync>` and `AnyValueId` a `TypeId`, neither of which
// Verus supports; both are opaque.
#[cfg(verus_keep_ghost)]
#[verifier::external_type_specification]
#[verifier::external_body]
pub(crate) struct ExAnyValue(crate::util::AnyValue);

#[cfg(verus_keep_ghost)]
#[verifier::external_type_specification]
#[verifier::external_body]
pub struct ExAnyValueId(crate::util::AnyValueId);

/// Spec: the id of the type `A`, which `AnyValueId::of::<A>()` returns. Uninterpreted.
pub uninterp spec fn spec_type_of<A: ?Sized>() -> crate::util::AnyValueId;

/// Spec: the `AnyValueId` that an `AnyValue` records. Uninterpreted.
#[allow(private_interfaces)]
pub uninterp spec fn spec_any_id(v: crate::util::AnyValue) -> crate::util::AnyValueId;

/// Spec: the value that an `AnyValue` holds, if it is a `T`. Uninterpreted.
#[allow(private_interfaces)]
pub uninterp spec fn spec_any_get<T>(v: crate::util::AnyValue) -> Option<T>;

/// An `AnyValue` holds a `T` exactly when it records the id of `T`: `AnyValue::new`, the only place
/// that makes one, records the id of the type it stores, and `TypeId`s of different types differ.
pub(crate) broadcast axiom fn axiom_any_get<T: 'static>(v: crate::util::AnyValue)
    ensures
        #[trigger] spec_any_get::<T>(v) is Some <==> spec_any_id(v) == spec_type_of::<T>(),
;

// `#[derive(Default)]` on `Extensions` gives the empty map (`FlatMap::default()`).
pub assume_specification[ <crate::builder::Extensions as Default>::default ]() -> (ret:
    crate::builder::Extensions)
    ensures
        ret == spec_ext_empty(),
;

/// Spec: `s.to_lowercase()` (Unicode). Uninterpreted.
pub uninterp spec fn spec_to_lowercase(s: Seq<char>) -> Seq<char>;

// `str::to_lowercase`: a function of the text (vstd has no Unicode tables).
pub assume_specification[ str::to_lowercase ](s: &str) -> (ret: String)
    ensures
        ret@ == spec_to_lowercase(s@),
;

/// Spec: `s` with the ASCII letters in lower case.
pub open spec fn spec_to_ascii_lowercase(s: Seq<char>) -> Seq<char> {
    s.map_values(|c: char| vstd::std_specs::char::to_ascii_lowercase(c))
}

// `str::to_ascii_lowercase`: vstd describes only the one of `char`; std documents this one as the
// same mapping, letter by letter.
pub assume_specification[ str::to_ascii_lowercase ](s: &str) -> (ret: String)
    ensures
        ret@ == spec_to_ascii_lowercase(s@),
;

// `str::eq_ignore_ascii_case`: "Same as `to_ascii_lowercase(a) == to_ascii_lowercase(b)`" (std).
pub assume_specification[ str::eq_ignore_ascii_case ](a: &str, b: &str) -> (ret: bool)
    ensures
        ret == (spec_to_ascii_lowercase(a@) == spec_to_ascii_lowercase(b@)),
;

/// Spec: `s` without its trailing (Unicode) whitespace.
pub open spec fn spec_trim_end(s: Seq<char>) -> Seq<char>
    decreases s.len(),
{
    if s.len() > 0 && vstd::std_specs::char::is_white_space(s.last()) {
        spec_trim_end(s.drop_last())
    } else {
        s
    }
}

// `str::trim_end`: "Returns a string slice with trailing whitespace removed" (std).
pub assume_specification[ str::trim_end ](s: &str) -> (ret: &str)
    ensures
        ret@ == spec_trim_end(s@),
;

/// std: `impl Display for char` writes the character. vstd says so only for `str`.
pub broadcast axiom fn axiom_char_to_string(c: &char, s: String)
    ensures
        #[trigger] vstd::string::to_string_from_display_ensures::<char>(c, s) <==> s@ == seq![*c],
;

/// Trimming both ends leaves nothing exactly if all characters are whitespace.
pub proof fn lemma_trim_empty(s: Seq<char>)
    ensures
        spec_trim_end(spec_trim_start(s)).len() == 0 <==> forall|i: int| 0 <= i < s.len()
            ==> vstd::std_specs::char::is_white_space(#[trigger] s[i]),
    decreases s.len(),
{
    if s.len() > 0 {
        if vstd::std_specs::char::is_white_space(s[0]) {
            lemma_trim_empty(s.drop_first());
            let t = s.drop_first();
            if forall|i: int| 0 <= i < t.len() ==> vstd::std_specs::char::is_white_space(#[trigger] t[i]) {
                assert forall|i: int| 0 <= i < s.len() implies vstd::std_specs::char::is_white_space(#[trigger] s[i]) by {
                    if i > 0 {
                        assert(t[i - 1] == s[i]);
                    }
                }
            } else {
                let i = choose|i: int| 0 <= i < t.len() && !vstd::std_specs::char::is_white_space(#[trigger] t[i]);
                assert(s[i + 1] == t[i]);
            }
        } else {
            lemma_trim_end_keeps(s, 0);
        }
    }
}

/// `spec_trim_end` keeps everything up to a character that is not whitespace.
pub proof fn lemma_trim_end_keeps(s: Seq<char>, i: int)
    requires
        0 <= i < s.len(),
        !vstd::std_specs::char::is_white_space(s[i]),
    ensures
        spec_trim_end(s).len() > i,
    decreases s.len(),
{
    if vstd::std_specs::char::is_white_space(s.last()) {
        lemma_trim_end_keeps(s.drop_last(), i);
    }
}

/// Spec: `s` without its leading (Unicode) whitespace.
pub open spec fn spec_trim_start(s: Seq<char>) -> Seq<char>
    decreases s.len(),
{
    if s.len() > 0 && vstd::std_specs::char::is_white_space(s[0]) {
        spec_trim_start(s.drop_first())
    } else {
        s
    }
}

// `str::trim`: "Returns a string slice with leading and trailing whitespace removed" (std).
pub assume_specification[ str::trim ](s: &str) -> (ret: &str)
    ensures
        ret@ == spec_trim_end(spec_trim_start(s@)),
;

// std's (unstable) trait of what `str`'s functions search for; only its name is used here.
#[cfg(verus_keep_ghost)]
#[verifier::external_trait_specification]
#[allow(unreachable_pub, dead_code)]
pub trait ExPattern: Sized {
    type ExternalTraitSpecificationFor: core::str::pattern::Pattern;
}

/// Spec: the text that a pattern matches, for patterns that match one text (a `char`, a `&str`).
/// Uninterpreted, but for the two axioms below.
pub uninterp spec fn spec_pattern_text<P>(p: P) -> Option<Seq<char>>;

/// A `char` matches itself.
pub broadcast axiom fn axiom_pattern_char(c: char)
    ensures
        #[trigger] spec_pattern_text::<char>(c) == Some(seq![c]),
;

/// A `&str` matches its text.
pub broadcast axiom fn axiom_pattern_str(s: &str)
    ensures
        #[trigger] spec_pattern_text::<&str>(s) == Some(s@),
;

/// Spec: `s` with every occurrence of the (nonempty) `from` replaced by `to`, found from left to
/// right without overlaps.
pub open spec fn spec_replace(s: Seq<char>, from: Seq<char>, to: Seq<char>) -> Seq<char>
    decreases s.len(),
{
    if from.len() == 0 || s.len() < from.len() {
        s
    } else if s.subrange(0, from.len() as int) == from {
        to + spec_replace(s.subrange(from.len() as int, s.len() as int), from, to)
    } else {
        seq![s[0]] + spec_replace(s.subrange(1, s.len() as int), from, to)
    }
}

// `str::replace`: "Replaces all matches of a pattern with another string" (std). Described only for
// patterns that match one nonempty text (an empty one matches between all characters).
pub assume_specification<P: core::str::pattern::Pattern>[ str::replace::<P> ](s: &str, from: P, to: &str) -> (ret:
    String)
    ensures
        spec_pattern_text(from) matches Some(t) ==> (t.len() > 0 ==> ret@ == spec_replace(s@, t, to@)),
;

// `str::find`: "Returns the byte index of the first character of this string slice that matches the
// pattern. Returns `None` if the pattern doesn't match" (std). Described only for patterns that
// match one character. (No string is longer than `isize::MAX` bytes.)
pub assume_specification<P: core::str::pattern::Pattern>[ str::find::<P> ](s: &str, pat: P) -> (ret: Option<
    usize,
>)
    ensures
        vstd::utf8::encode_utf8(s@).len() <= isize::MAX,
        spec_pattern_text(pat) matches Some(t) ==> (t.len() == 1 ==> match ret {
            Some(pos) => exists|i: int| {
                &&& 0 <= i < s@.len()
                &&& #[trigger] s@[i] == t[0]
                &&& forall|j: int| 0 <= j < i ==> #[trigger] s@[j] != t[0]
                &&& pos == vstd::utf8::encode_utf8(s@.take(i)).len()
            },
            None => forall|j: int| 0 <= j < s@.len() ==> #[trigger] s@[j] != t[0],
        }),
;

// `String::insert_str`: "Inserts a string slice into this `String` at the specified byte position";
// it panics if that is not a character boundary. Described only for the start.
pub assume_specification[ String::insert_str ](s: &mut String, idx: usize, string: &str)
    requires
        idx == 0,
    ensures
        final(s)@ == string@ + old(s)@,
;

// `str::repeat`: "Creates a new `String` by repeating a string `n` times"; "This function will
// panic if the capacity would overflow".
pub assume_specification[ str::repeat ](s: &str, n: usize) -> (ret: String)
    ensures
        ret@ == Seq::new(n as nat, |i: int| s@).flatten(),
;

// `OsStr::to_string_lossy` replaces what is not UTF-8. Without promises (only that it returns).
pub assume_specification[ std::ffi::OsStr::to_string_lossy ](s: &std::ffi::OsStr) -> std::borrow::Cow<'_, str>;

/// `i64::saturating_add` (vstd describes only the unsigned ones).
pub assume_specification[ <i64>::saturating_add ](x: i64, y: i64) -> (ret: i64)
    ensures
        ret == (if x + y > i64::MAX { i64::MAX as int } else if x + y < i64::MIN { i64::MIN as int } else { x + y }),
;

/// `i64::saturating_sub` (vstd describes only the unsigned ones).
pub assume_specification[ <i64>::saturating_sub ](x: i64, y: i64) -> (ret: i64)
    ensures
        ret == (if x - y > i64::MAX { i64::MAX as int } else if x - y < i64::MIN { i64::MIN as int } else { x - y }),
;

// `std::env::var_os` reads the environment, which is not modelled: only that it returns (it
// answers `None` for a name that no variable can have).
#[cfg(feature = "env")]
pub assume_specification<K: AsRef<std::ffi::OsStr>>[ std::env::var_os::<K> ](key: K) -> Option<
    std::ffi::OsString,
>;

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

// `anstyle`'s color types are plain data with public fields and variants: declared with their
// contents, so specifications can name colors.
#[cfg(verus_keep_ghost)]
#[verifier::external_type_specification]
#[allow(unreachable_pub, dead_code)]
pub struct ExColor(anstyle::Color);

#[cfg(verus_keep_ghost)]
#[verifier::external_type_specification]
#[allow(unreachable_pub, dead_code)]
pub struct ExAnsiColor(anstyle::AnsiColor);

#[cfg(verus_keep_ghost)]
#[verifier::external_type_specification]
#[allow(unreachable_pub, dead_code)]
pub struct ExAnsi256Color(anstyle::Ansi256Color);

#[cfg(verus_keep_ghost)]
#[verifier::external_type_specification]
#[allow(unreachable_pub, dead_code)]
pub struct ExRgbColor(anstyle::RgbColor);

impl crate::builder::Styles {
    /// Spec: `style.bold()`, `style.underline()`, `style.fg_color(color)`. Uninterpreted: a
    /// specification can say with which builder calls a style was made, not what it looks like.
    pub uninterp spec fn spec_style_bold(style: anstyle::Style) -> anstyle::Style;

    pub uninterp spec fn spec_style_underline(style: anstyle::Style) -> anstyle::Style;

    pub uninterp spec fn spec_style_fg_color(
        style: anstyle::Style,
        color: Option<anstyle::Color>,
    ) -> anstyle::Style;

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

// `Style::bold`, `underline` and `fg_color` are `const fn` builders: each returns a style that
// depends only on its arguments, and none can panic.
pub assume_specification[ anstyle::Style::bold ](style: anstyle::Style) -> (ret: anstyle::Style)
    ensures
        ret == crate::builder::Styles::spec_style_bold(style),
;

pub assume_specification[ anstyle::Style::underline ](style: anstyle::Style) -> (ret:
    anstyle::Style)
    ensures
        ret == crate::builder::Styles::spec_style_underline(style),
;

pub assume_specification[ anstyle::Style::fg_color ](
    style: anstyle::Style,
    color: Option<anstyle::Color>,
) -> (ret: anstyle::Style)
    ensures
        ret == crate::builder::Styles::spec_style_fg_color(style, color),
;

// ---------------------------------------------------------------------------------------------
// clap_builder functions that cannot be verified but that verified code calls
// ---------------------------------------------------------------------------------------------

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

// The similarity search behind "did you mean": that it returns, nothing about the result. Proving
// this much would take assumptions about `strsim::jaro` (another crate) and `binary_search_by`
// (not specified by vstd). `Error::invalid_value` calls it.
#[cfg(feature = "suggestions")]
pub(crate) assume_specification<T, I>[ crate::parser::features::suggestions::did_you_mean::<T, I> ](
    v: &str,
    possible_values: I,
) -> Vec<String> where T: AsRef<str>, I: IntoIterator<Item = T>
;

// ---------------------------------------------------------------------------------------------
// Derived `Default` impls (Verus does not process `#[derive(Default)]`)
// ---------------------------------------------------------------------------------------------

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

#[cfg(verus_keep_ghost)]
#[allow(unreachable_pub)]
pub(crate) use traits::{AsRefSpec, AsRefSpecImpl, FmtWriteSpec, FmtWriteSpecImpl};

// Specifications of traits, and of std's impls of them. `verus!` cannot erase these, so the module
// is excluded from normal builds.
#[cfg(verus_keep_ghost)]
mod traits {
    use super::*;
    use vstd::std_specs::cmp::{OrdSpecImpl, PartialOrdSpecImpl};

    verus! {

    // `AsRef` with an optional specification, like vstd's `Borrow`: an impl opts in through
    // `AsRefSpecImpl`; when `obeys_as_ref_spec()`, `as_ref` returns `as_ref_spec()`.
    #[verifier::external_trait_specification]
    #[verifier::external_trait_extension(AsRefSpec via AsRefSpecImpl)]
    #[allow(unreachable_pub)]
    pub trait ExAsRef<T: core::marker::PointeeSized>: core::marker::PointeeSized {
        type ExternalTraitSpecificationFor: AsRef<T>;

        spec fn obeys_as_ref_spec() -> bool;

        spec fn as_ref_spec(&self) -> &T;

        fn as_ref(&self) -> (ret: &T)
            ensures
                Self::obeys_as_ref_spec() ==> ret == self.as_ref_spec(),
        ;
    }

    // `#[derive(PartialOrd, Ord)]` on `ValueSource` (Verus does not process these derives): the
    // variants are ordered as they are declared.
    #[verifier::assume_external_impl]
    impl PartialOrdSpecImpl for crate::parser::ValueSource {
        open spec fn obeys_partial_cmp_spec() -> bool {
            true
        }

        open spec fn partial_cmp_spec(&self, other: &crate::parser::ValueSource) -> Option<core::cmp::Ordering> {
            Some(self.spec_cmp(*other))
        }
    }

    #[verifier::assume_external_impl]
    impl OrdSpecImpl for crate::parser::ValueSource {
        open spec fn obeys_cmp_spec() -> bool {
            true
        }

        open spec fn cmp_spec(&self, other: &crate::parser::ValueSource) -> core::cmp::Ordering {
            self.spec_cmp(*other)
        }
    }

    // `AnyValueId`'s `==` compares the two `TypeId`s. Its other field, the type's name in debug
    // builds, follows from the `TypeId`: `AnyValueId::of` is the only place that makes one.
    #[verifier::assume_external_impl]
    impl vstd::std_specs::cmp::PartialEqSpecImpl for crate::util::AnyValueId {
        open spec fn obeys_eq_spec() -> bool {
            true
        }

        open spec fn eq_spec(&self, other: &crate::util::AnyValueId) -> bool {
            *self == *other
        }
    }

    // `core::fmt::Write`, with an optional specification for writers that only append: an impl opts
    // in through `FmtWriteSpecImpl`, and then has to prove it of its `write_str` and `write_char`.
    // Trusted is the provided method `write_fmt` (what `write!` calls): std passes `self` to
    // `core::fmt::write`, which writes the pieces by calls of these two methods only. Which text it
    // writes is not modelled.
    #[verifier::external_trait_specification]
    #[verifier::external_trait_extension(FmtWriteSpec via FmtWriteSpecImpl)]
    pub trait ExFmtWrite {
        type ExternalTraitSpecificationFor: core::fmt::Write;

        spec fn obeys_append_spec() -> bool;

        spec fn spec_written(&self) -> Seq<char>;

        fn write_str(&mut self, s: &str) -> Result<(), core::fmt::Error>
            ensures
                Self::obeys_append_spec() ==> old(self).spec_written().is_prefix_of(final(self).spec_written()),
        ;

        fn write_char(&mut self, c: char) -> Result<(), core::fmt::Error>
            ensures
                Self::obeys_append_spec() ==> old(self).spec_written().is_prefix_of(final(self).spec_written()),
        ;

        fn write_fmt(&mut self, args: core::fmt::Arguments<'_>) -> Result<(), core::fmt::Error>
            ensures
                Self::obeys_append_spec() ==> old(self).spec_written().is_prefix_of(final(self).spec_written()),
        ;
    }

    // std's `Error` trait, the crate's `ErrorFormatter` and `ValueEnum`, declared without promises.
    #[verifier::external_trait_specification]
    pub trait ExStdError: core::fmt::Debug + core::fmt::Display {
        type ExternalTraitSpecificationFor: std::error::Error;
    }

    // (`format_error` takes an `Error<Self>`, whose declaration needs this trait: left out)
    #[verifier::external_trait_specification]
    #[allow(unreachable_pub)]
    pub trait ExErrorFormatter: Sized {
        type ExternalTraitSpecificationFor: crate::error::ErrorFormatter;
    }

    #[verifier::external_trait_specification]
    pub trait ExValueEnum: Sized + Clone {
        type ExternalTraitSpecificationFor: crate::derive::ValueEnum;

        fn value_variants<'a>() -> &'a [Self];

        fn to_possible_value(&self) -> Option<crate::builder::PossibleValue>;
    }

    // The traits that `clap_derive` implements, declared without promises (what an impl does is up to
    // its author), so that this crate's own impls for `()` and `Infallible` can be verified.
    #[verifier::external_trait_specification]
    #[allow(unreachable_pub)]
    pub trait ExFromArgMatches: Sized {
        type ExternalTraitSpecificationFor: crate::derive::FromArgMatches;

        fn from_arg_matches(matches: &crate::ArgMatches) -> Result<Self, crate::Error>;

        fn update_from_arg_matches(&mut self, matches: &crate::ArgMatches) -> Result<(), crate::Error>;
    }

    #[verifier::external_trait_specification]
    #[allow(unreachable_pub)]
    pub trait ExArgs: crate::derive::FromArgMatches + Sized {
        type ExternalTraitSpecificationFor: crate::derive::Args;

        fn augment_args(cmd: crate::Command) -> crate::Command;

        fn augment_args_for_update(cmd: crate::Command) -> crate::Command;
    }

    #[verifier::external_trait_specification]
    #[allow(unreachable_pub)]
    pub trait ExSubcommand: crate::derive::FromArgMatches + Sized {
        type ExternalTraitSpecificationFor: crate::derive::Subcommand;

        fn augment_subcommands(cmd: crate::Command) -> crate::Command;

        fn augment_subcommands_for_update(cmd: crate::Command) -> crate::Command;

        fn has_subcommand(name: &str) -> bool;
    }

    // The trait bound of `Extensions`' methods (no methods of its own), and its supertrait `Any`.
    #[verifier::external_trait_specification]
    #[allow(unreachable_pub)]
    pub trait ExAny: 'static {
        type ExternalTraitSpecificationFor: core::any::Any;
    }

    #[verifier::external_trait_specification]
    #[allow(unreachable_pub)]
    pub trait ExExtension: core::fmt::Debug + Clone + core::any::Any + Send + Sync + 'static {
        type ExternalTraitSpecificationFor: crate::builder::Extension;
    }

    // std: `impl AsRef<str> for str` returns `self`; `impl AsRef<OsStr> for str` is
    // `OsStr::from_inner(Slice::from_str(self))`, which is what `OsStr::new` returns.
    #[verifier::assume_external_impl]
    impl AsRefSpecImpl<str> for str {
        open spec fn obeys_as_ref_spec() -> bool {
            true
        }

        open spec fn as_ref_spec(&self) -> &str {
            self
        }
    }

    // std: `impl AsRef<OsStr> for OsStr` returns `self`.
    #[verifier::assume_external_impl]
    impl AsRefSpecImpl<std::ffi::OsStr> for std::ffi::OsStr {
        open spec fn obeys_as_ref_spec() -> bool {
            true
        }

        open spec fn as_ref_spec(&self) -> &std::ffi::OsStr {
            self
        }
    }

    // std: `impl<T: ?Sized, A> AsRef<T> for Box<T, A>` returns `&**self`.
    #[verifier::assume_external_impl]
    impl<T: ?Sized, A: std::alloc::Allocator> AsRefSpecImpl<T> for Box<T, A> {
        open spec fn obeys_as_ref_spec() -> bool {
            true
        }

        open spec fn as_ref_spec(&self) -> &T {
            &**self
        }
    }

    #[verifier::assume_external_impl]
    impl AsRefSpecImpl<std::ffi::OsStr> for str {
        open spec fn obeys_as_ref_spec() -> bool {
            true
        }

        open spec fn as_ref_spec(&self) -> &std::ffi::OsStr {
            spec_os_str_new(self)
        }
    }

    // std: `impl<T: AsRef<U>> AsRef<U> for &T` forwards to the referent.
    #[verifier::assume_external_impl]
    impl<'a, T: ?Sized + AsRef<U>, U: ?Sized> AsRefSpecImpl<U> for &'a T {
        open spec fn obeys_as_ref_spec() -> bool {
            <T as AsRefSpec<U>>::obeys_as_ref_spec()
        }

        open spec fn as_ref_spec(&self) -> &U {
            (**self).as_ref_spec()
        }
    }

    } // verus!
}
