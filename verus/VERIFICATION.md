# Verifying `clap_builder` 4.6.10 with Verus

`clap_builder` (the implementation behind `clap`) annotated with Verus specifications and proofs.
The specifications state what the documentation promises (results, effects on `self`, what stays
unchanged); every verified function is also proved free of arithmetic overflow, out-of-bounds
indexing and failing `panic!`/`assert!`/`debug_assert!`/`unwrap`/`expect`, given its
precondition. Executable code is unchanged except for the restructurings listed in "Changes to the
code"; the trusted base is in one file, `verus/src/trusted.rs`.

This is the first version (step 2 of the workflow), kept as it was. All paths are relative to the top folder of this
repository. The code-change report mentioned below is not included: `code_change_detection/` is about `verus_fixed/`.

## Versions and results

| what | value |
|---|---|
| crate | `clap_builder` 4.6.10 (this repository at tag `v4.6.10`, branch `verus-verify`) |
| Verus | 0.2026.12.06.d8ac11a (release zip; commit d8ac11accc6e2977d3f2b528d81cca437b47f18f) |
| vstd | `=0.0.0-2026-12-06-0432` from crates.io (with `default-features = false, features = ["std"]`); it pulls in `verus_builtin` 0.0.0-2026-11-22-0344 and `verus_builtin_macros` 0.0.0-2026-12-06-0432 |
| Rust for Verus | 1.100.1 (selected by the `verus` binary itself; no `rust-toolchain.toml` was added) |
| Rust for normal builds and tests | 1.98.1 (the default toolchain) |
| untouched original | git worktree at `v4.6.10` (never edited) |

Results (final state of the branch):

| check | `--no-default-features --features std` | default features |
|---|---|---|
| `cargo verus focus` | **521 verified, 0 errors** | **533 verified, 0 errors** |
| public functions (`verus/repro/api_status/`) | 776: **388 verified** (321 with a specification, 67 for absence of errors only), **7 trusted**, **381 not verified** | 795: **398 verified** (324 + 74), **7 trusted**, **390 not verified** |
| `cargo verus focus -- --no-cheating` | rejects 5 items, all in `trusted.rs` (the opaque types), then stops; see "Trusted base" | same 5 items |
| `cargo test -p clap_builder` | 73 unit tests and 342 doctests pass, 3 doctests ignored (the original: the same) | 83 unit tests and 346 doctests pass, 3 ignored (the original: the same) |
| differential test (`verus/repro/difftest/`) | 10,000 generated command definitions, 160,000 argument vectors, 191,588 observations: **all identical** | same counts: **all identical** |
| specification client (`verus/repro/spec_client/`) | 14 verified, 0 errors; with `--cfg spec_client_negative` exactly the 13 checks marked MUST FAIL fail | |
| `detect_changes.py` (check mode, both configurations) | 8 changed, 7 added, 56 trust markers, all unreviewed (exit status 1: no reviewer was filled in, as instructed); every finding is one of the changes documented below. Report: `code_change_detection/changes_report.md` | |
| issue reproducers (`verus/repro/issues/`) | debug: all pass; `--release`: the tests of `debug_assert!` behaviour are ignored, the rest pass | |

The Verus counts include specification functions, lemmas and crate-internal functions; the
public-function counts come from rustdoc's list of the public API (`verus/repro/api_status/run.sh`),
classified from the annotated source and cross-checked against the function list in Verus's
`--output-json` (every inherent method agrees). Verified "for absence of errors only" means Verus
proved the body cannot overflow, index out of bounds or panic, but the function has no
postcondition: mostly derived `Clone`/`Debug`/`PartialEq` (verified as derived), functions
returning an opaque `impl Iterator`, and conversions whose specification would need the
specification-less derived `Clone` of `Str` (see the running log, `builder/str.rs`).

## Method

- Existing executable code is annotated in place with Verus's attribute syntax: `#[verus_verify]`
  on a type or impl block, `#[verus_spec(requires ... ensures ...)]` on a function, `proof!{}`
  inside a body. In a normal build these attributes erase all ghost code and leave the item exactly
  as upstream wrote it (checked by `code_change_detection/detect_changes.py`).
- New ghost items (spec functions, lemmas) are in `verus! { }` blocks; `verus!` erases them in a
  normal build. Spec-only trait impls, which `verus!` cannot erase, are in one
  `#[cfg(verus_keep_ghost)] mod spec_impls` per file.
- `#[verus_verify]` on an impl block verifies every method in it. A method that cannot be
  verified must therefore not be in such a block; see "Changes to the code" for where methods had
  to be moved between impl blocks of the same type.
- Specifications are written against the documentation. A struct's private fields are exposed
  to specifications only through `closed` spec functions (Verus rejects field access in public
  specifications of types with private fields), plus broadcast lemmas that let other modules
  evaluate them.
- `verus/repro/spec_client/` is a separate crate that uses only the public specifications and checks
  that they let a caller conclude what the documentation promises; its `spec_client_negative`
  checks must fail.

## What is verified

Per file, public functions (default features; `verus/repro/api_status/status-default.tsv` lists each
one with its status, and `status-std.tsv` the other configuration):

| file | verified (with spec) | verified (absence of errors) | trusted | not verified |
|---|---|---|---|---|
| `builder/action.rs` | 1 | 2 | 0 | 0 |
| `builder/arg.rs` | 95 | 1 | 1 | 17 |
| `builder/arg_group.rs` | 11 | 4 | 1 | 3 |
| `builder/arg_predicate.rs` | 1 | 3 | 0 | 0 |
| `builder/command.rs` | 102 | 11 | 0 | 44 |
| `builder/os_str.rs` | 0 | 0 | 1 | 31 |
| `builder/possible_value.rs` | 8 | 3 | 1 | 3 |
| `builder/range.rs` | 12 | 2 | 2 | 3 |
| `builder/resettable.rs` | 22 | 4 | 0 | 3 |
| `builder/str.rs` | 13 | 4 | 1 | 14 |
| `builder/styled_str.rs` | 6 | 4 | 0 | 8 |
| `builder/styling.rs` | 19 | 2 | 0 | 3 |
| `builder/value_hint.rs` | 0 | 3 | 0 | 3 |
| `builder/value_parser.rs` | 14 | 14 | 0 | 102 |
| `derive.rs` | 0 | 0 | 0 | 48 |
| `error/context.rs` | 1 | 6 | 0 | 3 |
| `error/format.rs` | 0 | 0 | 0 | 3 |
| `error/kind.rs` | 1 | 3 | 0 | 2 |
| `error/mod.rs` | 0 | 0 | 0 | 20 |
| `parser/error.rs` | 0 | 0 | 0 | 3 |
| `parser/matches/arg_matches.rs` | 0 | 0 | 0 | 63 |
| `parser/matches/value_source.rs` | 0 | 3 | 0 | 2 |
| `util/color.rs` | 0 | 3 | 0 | 6 |
| `util/id.rs` | 18 | 2 | 0 | 6 |
| **total** | **324** | **74** | **7** | **390** |

In plain words (details, function by function, in the running log below):

- **The builder API is verified.** `Command`, `Arg`, `ArgGroup`, `PossibleValue` and `Styles`
  are specified through Verus-only views (`cmd@`, `arg@`, `group@`, ...: one entry per field).
  Every verified builder method states the new value of the view exactly: the field it sets gets
  the documented value, every other field is unchanged (`ret@ == View { field: v, ..self@ }`).
  This covers `Command::new`, `arg`, `group`, `subcommand`, every application-wide and
  command-specific setting, names, aliases, flags, help texts, display order and headings;
  `Arg::new` and the `Arg` setters except five listed in "Not verified" (names, aliases, actions, value counts and names,
  defaults, requirements, conflicts, overrides, help, visibility); `ArgGroup`'s builder;
  `PossibleValue`'s builder; `Styles`' setters. The getters (`get_*`, `is_*_set`) return the
  stored value; boolean settings of `Command` read either the command's own or the propagated
  setting, as the code does.
- **Documented panics and `debug_assert!`s are preconditions.** `Arg::short`, `short_alias`,
  `visible_short_alias`, `Command::short_flag_alias`, `visible_short_flag_alias` require the
  character not to be `'-'`; `ValueRange::raw` requires `start <= end`; `Command::arg` and
  `subcommand` require the display-order counter not to overflow (ISSUES.md 3); the
  crate-internal `Arg::get_min_vals` requires `num_args` to be set.
- **Value types.** `ValueRange` (all constructors, accessors and predicates, with the range
  arithmetic), `Resettable`/`IntoResettable` (every conversion with its result), `Str`, `Id`,
  `StyledStr` (strings held, conversions, equality between all the string types), `ArgAction`,
  `ValueHint`, `ValueSource`, `ArgPredicate`, `ColorChoice`, `ErrorKind`/`ContextKind`
  (`as_str`: `None` exactly for the documented kinds), the unit value parsers
  (`StringValueParser` ... `NonEmptyStringValueParser`: constructors and derives).
- **Crate-internal bit sets.** `ArgFlags`/`AppFlags`: `set`, `unset`, `insert` change exactly
  one setting's bit, proved with bit-vector lemmas.
- **What is not verified** is listed function by function in "Not verified": parsing
  (`ArgMatches`, `Command::get_matches*`), help/usage/error rendering, `ValueParser` and the
  parsing traits, the derive-support traits, `std::ffi::OsStr`-based code, and formatting.

Gaps between documentation and specification that the language does not let us close:

- A trait method cannot add a precondition. `ValueRange::from(start..end)` and
  `from(start..=end)` panic (debug builds) on empty or reversed ranges; their specifications are
  trusted and hold only when they return. `Index<&Id> for Command` panics on an unknown id and is
  not verified.
- `ArgMatches` lookups panic in debug builds for an id that is not an argument of the command
  (`verify_arg`); stating that as a precondition needs a model of the parser's output.
- `Command::build`/`debug_assert` run the `debug_assert!`s that check a command's consistency
  (unique names, valid references, ...); the parser and the build process are not verified, so
  these documented panics are not turned into preconditions.
- Where code transforms values with closures (`map(Into::into)`, `get_or_insert_with`), Verus
  knows nothing about the closure's result, so some specifications are weaker ("the old entries
  stay at the front"); the running log lists them per module.

## Changes to the code

In a normal build the annotated crate is the original program, with these differences, all
listed by `detect_changes.py` (report in `code_change_detection/`) and checked by the
differential test:

1. **One type change** (rule 2): the private field `Command::deferred` holds a newtype
   `Deferred` around the same function pointer, because Verus rejects every function-pointer
   type. Details below. (`detect_changes`: `struct Command`, `defer`, `_build_self`, and the
   added `Deferred` with its `Clone`, `Copy`, `Debug`; each counted once per configuration.)
2. **Impl blocks split in two** (rule 2): `#[verus_verify]` on an impl block verifies every method
   in it, so methods that cannot be verified are separated into their own block. A split inserts
   `}` and a new `impl Type {` header between two methods; no method moves, and Rust resolves
   methods the same way from any inherent impl block of a type, so the program is the same
   (`detect_changes` matches items by name and reports no change for them). The table below lists
   every split.
3. **`use vstd::prelude::*;`** in the crate root, `trusted.rs` and 22 modules (`detect_changes`:
   `imports`, once per configuration). It brings Verus's attribute macros into scope; they erase
   all ghost code. A glob import could change name or method resolution, so this was checked:
   none of the names it brings in (`verus_builtin`'s items, `Seq`, `Map`, `Set`, ...) is a std
   prelude name; its extension traits add methods `set`, `set_and_swap` (on `Vec`/arrays),
   `append`, `concat`, `is_ascii`, `from_str` (on `String`), `unicode_len`, `get_char`,
   `substring_*`, `get_ascii`, `as_bytes_vec` (on `str`), `view`, `deep_view`; every call of one
   of these names in the crate (`set` on `AppFlags`/`ArgFlags`/`Extensions`/`Command`/`Cell`,
   `append` on a `Vec`) resolves to an inherent method of its receiver, which takes precedence.
4. **`Cargo.toml`**: the `vstd` dependency (for the macros above) and
   `[package.metadata.verus] verify = true` (read only by `cargo verus`).
5. **`lib.rs`**: `#![forbid(unsafe_code)]` is kept in normal builds and becomes `deny` under
   Verus only (`cfg_attr(verus_keep_ghost, ...)`), with `allow` on `mod trusted`, because Verus
   expands `assume_specification` into an `unsafe fn`; the new private `mod trusted` is empty in
   a normal build; `#[verus_verify]` on the constant `INTERNAL_ERROR_MSG` expands to nothing.

No public item is added to normal builds: every ghost type, spec function and lemma is inside
`verus!` (erased) or `#[cfg(verus_keep_ghost)]`.

| file | impl block | split | reason |
|---|---|---|---|
| `builder/action.rs` | `impl ArgAction` | after `default_num_args` | `default_value`, `default_missing_value`, `default_value_parser`, `value_type_id` build `std::ffi::OsStr`, `ValueParser` and `TypeId` values, which Verus does not model |
| `builder/styled_str.rs` | `impl StyledStr` | after `push_str` | the remaining methods (`trim_start_lines` ... `write_to`) use std string functions vstd does not specify (`find`, `split_at`, `trim`, `replace`, `insert_str`), `anstream`, or `std::io::Write` |
| `builder/possible_value.rs` | first `impl PossibleValue` | before `aliases` | `aliases` extends a `Vec` from a generic iterator through a closure |
| `builder/possible_value.rs` | second `impl PossibleValue` (reflection) | after `should_show_help` | `get_visible_quoted_name` (`Cow`), `get_name_and_aliases` and `matches` (iterator adapters with closures) |
| `builder/arg.rs` | the six `impl Arg` blocks (17 splits, 23 blocks) | Basic API: around `short_aliases` and `visible_short_aliases`; Value Handling: around `value_hint`; Advanced Argument Relations: around `default_value_ifs`, `default_values_ifs`, `default_value_ifs_os`; Reflection: around `get_visible_short_aliases`..`get_short_and_visible_aliases`, `get_visible_aliases`..`get_possible_values`, `get_value_hint`/`get_env`, `get_value_parser`; Internally used only: before `is_multiple` | `for` loops over a generic `IntoIterator`; the extensions map (`dyn Any`); `Iterator::filter_map`/`copied` (not specified by vstd); a local `static`; string formatting |
| `builder/arg_group.rs` | first `impl ArgGroup` (Builder; 5 splits, 6 blocks) | around `args`, `requires_all`, `conflicts_with_all` | `for` loops over a generic `IntoIterator` (Verus's automatic loop invariant for them needs the iterator to obey vstd's iterator laws, which a generic `IntoIterator` does not promise) |
| `builder/command.rs` | the seven `impl Command` blocks (19 splits, 26 blocks) | Basic API: around `args`..`mut_subcommands`, `groups`, `subcommands`..`add`; Application-wide Settings: around `styles`, `term_width`, `max_term_width`; Subcommand-specific Settings: around `short_flag_aliases`/`long_flag_aliases` and `visible_short_flag_aliases`/`visible_long_flag_aliases`; Reflection: around `get_styles`, `find_subcommand`/`find_subcommand_mut`, `get_positionals`..`get_subcommands_containing` (with `get_groups`, `get_arguments` verified in between), `get_external_subcommand_value_parser` | `for` loops over a generic `IntoIterator`; closures that capture `&mut` state or index; `Vec::drain`; a function-pointer parameter (`defer`); the extensions map (`dyn Any`); std `OsStr`; a local `static`; parsing, help rendering and I/O |
| `mkeymap.rs` | `impl MKeyMap` (3 splits, 4 blocks) | before `get`, around `args` (verified) | closures that index `args` or capture `&mut self.args`, `Vec::drain`, `for` loops, `OsStr` comparisons |
| `builder/styling.rs` | first `impl Styles` (2 splits, 3 blocks) | around `styled` | `styled` builds styles with `anstyle`'s builder methods and color enums, which are not modelled |
| `builder/value_parser.rs` | `impl BoolValueParser`, `impl FalseyValueParser`, `impl BoolishValueParser` (1 split each) | before the private `possible_values` | it builds an iterator with `copied` and `map` (iterator adapters vstd does not specify) |

### The one change of a type: `Command::deferred`

`Command` stores the function given to `Command::defer` in a field of type
`Option<fn(Command) -> Command>`. Verus rejects every function-pointer type
(`unsupported_err!(span, "function pointer types")` in `rust_to_vir_base.rs`), so with that field
`Command` cannot be a Verus datatype and none of its ~200 methods could be verified. The field
now holds a newtype around the same pointer, which `trusted.rs` declares opaque:

```rust
// builder/command.rs (new, crate-private)
#[derive(Clone, Copy)]
pub(crate) struct Deferred(fn(Command) -> Command);

impl fmt::Debug for Deferred {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}
```

| item | before | after |
|---|---|---|
| field `Command::deferred` | `Option<fn(Self) -> Self>` | `Option<Deferred>` |
| `Command::defer` body | `self.deferred = Some(deferred);` | `self.deferred = Some(Deferred(deferred));` |
| `Command::_build_self` body | `*self = (deferred)(std::mem::take(self));` | `*self = (deferred.0)(std::mem::take(self));` |

Why the program is the same: the public API is unchanged (`defer` still takes
`fn(Self) -> Self`; the field and `Deferred` are private); the same function is stored and called
at the same point; `Deferred` is `Copy`/`Clone` like a function pointer, so `Command`'s derived
`Clone` copies it as before; its `Debug` forwards to the pointer's with the same formatter, so
`Command`'s derived `Debug` prints exactly what it printed (checked for `{:?}`, `{:#?}` and a
width, with `None` and `Some`); `Option<Deferred>` keeps the non-null niche, so `Command` has the
same size; the auto traits are the same (the crate's `check_auto_traits` test still passes). The
differential test compares `Debug` output of commands with and without `defer`.

### Other additions that exist only for Verus

All erased or `#[cfg(verus_keep_ghost)]`, so normal builds are unchanged:

- `#[verus_verify]` on the constant `INTERNAL_ERROR_MSG` in `lib.rs` (verified code passes it to
  `Option::expect`; the attribute expands to nothing in a normal build).
- In `builder/mod.rs`, `#[cfg(verus_keep_ghost)] pub(crate) use` of `ext::Extensions`,
  `app_settings::{AppFlags, AppSettings}` and `command::Deferred`, so that `trusted.rs` can name
  these crate-private types.
- `#[verus_verify(external_derive(Clone), external_derive(Debug))]` on `Command`: Verus rejects
  `Command`'s derived `Clone` and `Debug` as possibly non-terminating (they recurse through
  `subcommands: Vec<Command>`), so these two derived impls are excluded from verification (see
  "Not verified"); the attribute expands to nothing in a normal build.
- `proof_decl!`/`proof!` blocks inside `Command::arg_internal` (ghost statements, erased).

## Trusted base

Everything Verus takes on trust is in `verus/src/trusted.rs`, plus two
`external_derive` exclusions (which are not assumptions: they exclude code from verification).
`verus --no-cheating` (logs in `verus/repro/no_cheating/`) rejects, in both configurations, exactly
the five opaque type declarations in `trusted.rs` (its first check) and then stops. Verus's
reference-closure rule for `#[verus::trusted]` code prevents marking them trusted without also
trusting `Command`, `FlatMap` and most of the crate, so the later checks cannot be reached; the
probe crate `verus/repro/no_cheating/probe/` shows that `--no-cheating` also rejects the other two
kinds of item used in `trusted.rs` (`assume_specification`, `uninterp spec fn`) and accepts
`external_derive`. Every item below is in `trusted.rs`:

**Specifications of std and external functions that vstd does not specify** (each states what
the std/anstyle documentation says, or less):

| item | assumed | why needed | why believable |
|---|---|---|---|
| `RangeInclusive::start`, `RangeInclusive::end` | return the stored bound (`r@.start`, `r@.end`) | `ValueRange` conversions read the bounds | std: "Returns the lower/upper bound of the range"; vstd's own view of `RangeInclusive` stores exactly these |
| `bool::then_some` | `if b { Some(t) } else { None }` | used by verified getters | std's definition, literally |
| `<Vec<T> as Extend<T>>::extend` | the old elements stay, in order, at the front | `aliases`, `groups`, `*_all` setters | std: appends; this assumes strictly less than std promises |
| `Option::as_deref` | `Some` iff `Some`, with `Deref::deref`'s result | getters returning `Option<&str>` | std's definition |
| `Option::get_or_insert_with` | stores `f()` if `None`, returns the contained value | `Arg` setters that create a list | std's definition; the precondition requires `f` to be callable when it is called |
| `anstyle::Style::new` | always returns the same value (`spec_style_new`, uninterpreted) | `Styles::plain` | a `const fn` with no arguments returns one value |

**Opaque types** (`external_type_specification` + `external_body`: Verus sees the type but not
its fields; verified code only stores, moves, copies or compares such values):

| type | why opaque |
|---|---|
| `builder::OsStr` | wraps a `&'static std::ffi::OsStr` (platform strings are not modelled by vstd) |
| `builder::ValueParser` | holds a `Box<dyn AnyValueParser>` (trait objects are not supported) |
| `builder::Extensions` (crate-internal) | maps `TypeId`s to `Arc<dyn Any>` |
| `builder::Deferred` (crate-internal, new) | holds `fn(Command) -> Command` (function pointers are not supported) |
| `anstyle::Style` | external crate's type, stored and returned only |

Why believable: making a type opaque assumes nothing about its behaviour; the only risk is that
code depending on the fields is not checked, and verified code never depends on them.

**Uninterpreted names** (`uninterp spec fn`): `Styles::spec_style_new()` (the value of
`Style::new()`) and `OsStr::spec_from_str(chars)` (the `OsStr` made from a string). They only give
a name to a value; nothing is assumed about it.

**Specifications of clap_builder functions that are not verified but are called by verified
code:**

| item | assumed | why not verified | why believable |
|---|---|---|---|
| `OsStr: From<&'static str>` | returns `OsStr::spec_from_str(s@)` | builds a std `OsStr` | it names the result and assumes nothing else |
| `ValueRange: From<Range<usize>>`, `From<RangeInclusive<usize>>` | return `spec_raw(start, end)` (the documented range) | they call `ValueRange::raw`, whose `debug_assert!(start <= end)` would be a precondition, which a trait method cannot have | the bodies only compute the inclusive bounds (`end.saturating_sub(1)`, or `*start()`/`*end()`) and call the verified `raw`; the assumption holds whenever they return (in debug builds they panic on empty/reversed ranges instead) |
| derived `Default` of `Arg`, `ArgGroup`, `PossibleValue`, `Str`, `AppFlags`, `MKeyMap` | every field has its type's default (as the verified `spec_default_view`s state) | Verus does not process `#[derive(Default)]` | `#[derive(Default)]` is defined to do exactly this; the field types' defaults are `""`, `None`, empty `Vec`s, `false`, `0` |

**Exclusions** (not assumptions; the code is simply not verified): `external_derive(Clone)` and
`external_derive(Debug)` on `Command` (Verus rejects these derives of a recursive type as
possibly non-terminating). Verified code never calls them.

Beyond `trusted.rs`, the verification relies on Verus, the Rust compiler, and vstd's own
specifications of std (`Vec`, `Option`, `String`, slices, integers).

## Not verified

Every public function that is not verified, with the reason (default features; the
`--no-default-features --features std` configuration has a subset of these, marked "default
features only" where they differ). The machine-readable version, with source locations, is
`verus/repro/api_status/status-default.tsv` and `status-std.tsv` (column `evidence`); the reasons come
from `verus/repro/api_status/reasons.tsv`, and `classify.py` fails no function without one.
**builder/arg.rs**

- `Arg::short_aliases`, `Arg::visible_short_aliases`, `Arg::default_value_ifs`, `Arg::default_values_ifs`: `for` loop over a generic `IntoIterator` (no vstd iterator laws for it).
- `Arg::value_hint`, `Arg::get_value_hint`: the value hint lives in the extensions map (`Arc<dyn Any>` keyed by `TypeId`; trait objects are not supported, `Extensions` is opaque).
- `Arg::get_visible_short_aliases`, `Arg::get_all_short_aliases`, `Arg::get_short_and_visible_aliases`, `Arg::get_visible_aliases`, `Arg::get_all_aliases`, `Arg::get_long_and_visible_aliases`, `Arg::get_aliases`: iterator adapters with closures (`filter_map`, `map`, `copied`, `collect`), which vstd does not specify.
- `Arg::get_possible_values`: calls `ValueParser::possible_values` (a `Box<dyn AnyValueParser>` method; `ValueParser` is opaque).
- `Arg::get_value_parser`: returns a reference to a local `static` default `ValueParser` (statics of this kind and `ValueParser` are not supported/opaque).
- `Display for Arg`: `fmt`, `Debug for Arg`: `fmt`: std formatting: `core::fmt::Formatter` and `write!` are not modelled by vstd.

**builder/arg_group.rs**

- `ArgGroup::args`, `ArgGroup::requires_all`, `ArgGroup::conflicts_with_all`: `for` loop over a generic `IntoIterator`: Verus's loop needs the iterator to obey vstd's iterator laws, which a generic `IntoIterator` does not promise.

**builder/command.rs**

- `Clone for Command`: `clone`: derived Clone of a recursive type (`subcommands: Vec<Command>`): Verus rejects it as possibly non-terminating, so it is excluded with `external_derive(Clone)`.
- `Debug for Command`: `fmt`: derived Debug of a recursive type (`subcommands: Vec<Command>`): excluded with `external_derive(Debug)` like Clone; it is also std formatting.
- `Command::args`, `Command::groups`, `Command::subcommands`, `Command::short_flag_aliases`, `Command::long_flag_aliases`, `Command::visible_short_flag_aliases`, `Command::visible_long_flag_aliases`: `for` loop over a generic `IntoIterator` (no vstd iterator laws for it).
- `Command::mut_arg`, `Command::mut_group`, `Command::mut_subcommand`: takes a caller closure `FnOnce(T) -> T` and finds the item with closures over `&mut` (Verus knows nothing about a caller's closure; `Vec::iter_mut().find` with a closure is not specified).
- `Command::mut_args`, `Command::mut_subcommands`: `Vec::drain` and a caller closure `FnMut(T) -> T` applied in a loop (not specified by vstd).
- `Command::defer`: takes a function pointer `fn(Command) -> Command` (Verus does not support function-pointer types; stored as the opaque `Deferred`).
- `Command::debug_assert`, `Command::build`: runs the whole build process (`_build_self`: calls the deferred function pointer, propagates settings recursively, builds the key cache, runs `debug_asserts`), far beyond the verified builder subset.
- `Command::error`: formats an error with usage rendering (`Usage`, `StyledStr` formatting, `Error::raw`).
- `Command::get_matches`, `Command::get_matches_mut`, `Command::try_get_matches`, `Command::get_matches_from`, `Command::try_get_matches_from`, `Command::try_get_matches_from_mut`: the parser: reads `std::env::args_os`, `OsString`s, `clap_lex`, and builds `ArgMatches` with `Arc<dyn Any>` values; on error prints and calls `std::process::exit`.
- `Command::print_help`, `Command::print_long_help`, `Command::render_help`, `Command::render_long_help`, `Command::render_version`, `Command::render_long_version`, `Command::render_usage`: help/usage/version rendering: template parsing, text wrapping, `anstream`/`std::io` output, string formatting.
- `Command::styles` (default features only), `Command::term_width`, `Command::max_term_width`, `Command::get_styles`: reads/writes the extensions map (`Arc<dyn Any>` keyed by `TypeId`; `Extensions` is opaque).
- `Command::find_subcommand`, `Command::find_subcommand_mut`: iterator adapters with closures (`find`, `iter_mut`) over subcommands and `OsStr` comparison.
- `Command::get_positionals`, `Command::get_opts`: iterator adapter with a closure (`filter`) over the argument iterator; vstd does not specify `filter`.
- `Command::get_arg_conflicts_with`: a `for` loop with lookups (`find`, `find_group`, closures), recursion through `get_global_arg_conflicts_with` over subcommands, and `Vec::extend` from a closure-mapped iterator.
- `Command::get_external_subcommand_value_parser`: returns a reference to a local `static` default `ValueParser` when unset (not supported) or the opaque `ValueParser`.
- `Index for Command`: `index`: `Index<&Id>` looks the argument up with a closure (`find`) and panics on a missing id: the panic can't be a precondition of a trait method.
- `From for Command`: `from`: `From<&Command>` clones, and `Command`'s Clone is excluded (recursive type, see `clone`).
- `Display for Command`: `fmt`: std formatting: `core::fmt::Formatter` and `write!` are not modelled by vstd.

**builder/os_str.rs**

- `PartialEq for OsStr`: `eq` (6 impls), `Default for OsStr`: `default`, `Clone for OsStr`: `clone`, `OsStr::as_os_str`, `OsStr::to_os_string`, `From for OsStr`: `from` (6 impls), `From for std::ffi::OsString`: `from`, `From for std::path::PathBuf`: `from`, `Deref for OsStr`: `deref`, `AsRef for OsStr`: `as_ref` (2 impls), `Borrow for OsStr`: `borrow`, `PartialEq for str`: `eq`, `PartialEq for &str`: `eq`, `PartialEq for &std::ffi::OsStr`: `eq`, `PartialEq for String`: `eq`, `PartialEq for std::ffi::OsString`: `eq`: `OsStr` holds a std `&'static std::ffi::OsStr`, a platform string vstd does not model; the type is opaque in trusted.rs (only `From<&'static str>` is given a trusted specification).
- `Hash for OsStr`: `hash`, `Ord for OsStr`: `cmp`, `PartialOrd for OsStr`: `partial_cmp`: derived Hash/Ord/PartialOrd: Verus ignores these derives (automatic_derive.rs, `Ignore`); string ordering and hashing are not specified by vstd.
- `Debug for OsStr`: `fmt`: std formatting: `core::fmt::Formatter` and `write!` are not modelled by vstd.

**builder/possible_value.rs**

- `PossibleValue::aliases`: extends a `Vec` from a generic `IntoIterator` through a closure (`map(Into::into)`).
- `PossibleValue::get_name_and_aliases`: returns an iterator chain built with `iter::once`, `chain`, `map` (adapters vstd does not specify).
- `PossibleValue::matches`: `eq_ignore_ascii_case` and iterator adapters with closures (`any`), not specified by vstd.

**builder/range.rs**

- `Hash for ValueRange`: `hash`: derived Hash/Ord/PartialOrd: Verus ignores these derives (automatic_derive.rs, `Ignore`); string ordering and hashing are not specified by vstd.
- `Display for ValueRange`: `fmt`, `Debug for ValueRange`: `fmt`: std formatting: `core::fmt::Formatter` and `write!` are not modelled by vstd.

**builder/resettable.rs**

- `Hash for Resettable`: `hash`, `PartialOrd for Resettable`: `partial_cmp`, `Ord for Resettable`: `cmp`: derived Hash/Ord/PartialOrd: Verus ignores these derives (automatic_derive.rs, `Ignore`); string ordering and hashing are not specified by vstd.

**builder/str.rs**

- `Ord for Str`: `cmp`, `Hash for Str`: `hash`, `PartialOrd for Str`: `partial_cmp`: derived Hash/Ord/PartialOrd: Verus ignores these derives (automatic_derive.rs, `Ignore`); string ordering and hashing are not specified by vstd.
- `From for Vec`: `from`, `From for std::ffi::OsString`: `from`, `From for std::path::PathBuf`: `from`: conversion into `OsString`/`PathBuf`/`Vec<u8>`: std `OsString`, `Path` and `str::as_bytes().to_vec()` are not modelled by vstd.
- `Display for Str`: `fmt`, `Debug for Str`: `fmt`: std formatting: `core::fmt::Formatter` and `write!` are not modelled by vstd.
- `AsRef for Str`: `as_ref` (2 impls): `AsRef<OsStr>`/`AsRef<Path>`: std `OsStr` and `Path` are not modelled by vstd.
- `PartialEq for Str`: `eq` (2 impls), `PartialEq for std::ffi::OsStr`: `eq`, `PartialEq for &std::ffi::OsStr`: `eq`: comparison with std `OsStr`, which vstd does not model.

**builder/styled_str.rs**

- `Default for StyledStr`: `default`: derived Default: Verus ignores this derive.
- `Ord for StyledStr`: `cmp`, `PartialOrd for StyledStr`: `partial_cmp`: derived Hash/Ord/PartialOrd: Verus ignores these derives (automatic_derive.rs, `Ignore`); string ordering and hashing are not specified by vstd.
- `Default for &StyledStr`: `default`: returns a reference to a `static` (Verus does not support statics of this kind).
- `From for StyledStr`: `from`: `From<Cow<'static, str>>`: vstd does not model `Cow`.
- `Write for StyledStr`: `write_str`, `Write for StyledStr`: `write_char`: vstd has no specification of the `core::fmt::Write` trait.
- `Display for StyledStr`: `fmt`: std formatting: `core::fmt::Formatter` and `write!` are not modelled by vstd.

**builder/styling.rs**

- `Styles::styled`: builds styles with `anstyle`'s builder methods and color enums (`AnsiColor`, `Effects`), which are not modelled.
- `Default for Styles`: `default`, `Default for &Styles`: `default`: calls `Styles::styled` (see there); `&Styles` also returns a reference to a `static`.

**builder/value_hint.rs**

- `Default for ValueHint`: `default`: derived Default: Verus ignores this derive.
- `Hash for ValueHint`: `hash`: derived Hash/Ord/PartialOrd: Verus ignores these derives (automatic_derive.rs, `Ignore`); string ordering and hashing are not specified by vstd.
- `FromStr for ValueHint`: `from_str`: matches on `str::to_ascii_lowercase()` contents, which vstd does not specify.

**builder/value_parser.rs**

- `ValueParser::new`, `ValueParser::bool`, `ValueParser::string`, `ValueParser::os_string`, `ValueParser::path_buf`, `ValueParser::type_id`, `ValueParser::possible_values`: `ValueParser` holds a `Box<dyn AnyValueParser>` (trait objects are not supported; the type is opaque in trusted.rs, so its values cannot be built or inspected in verified code).
- `From for ValueParser`: `from` (9 impls): builds a `ValueParser` (a `Box<dyn AnyValueParser>`; trait objects are not supported, opaque in trusted.rs).
- `Debug for ValueParser`: `fmt`, `Debug for EnumValueParser`: `fmt`, `Debug for PossibleValuesParser`: `fmt`, `Debug for RangedI64ValueParser`: `fmt`, `Debug for RangedU64ValueParser`: `fmt`, `Debug for MapValueParser`: `fmt`, `Debug for TryMapValueParser`: `fmt`, `Debug for UnknownArgumentValueParser`: `fmt`: std formatting: `core::fmt::Formatter` and `write!` are not modelled by vstd.
- `Clone for ValueParser`: `clone`: `ValueParser` holds a `Box<dyn AnyValueParser>` (trait objects are not supported; the type is opaque in trusted.rs); cloning goes through `clone_any`.
- `TypedValueParser::parse_ref`, `TypedValueParser::parse_ref_`, `TypedValueParser::parse`, `TypedValueParser::parse_`, `TypedValueParser::possible_values`, `TypedValueParser::map`, `TypedValueParser::try_map`, `ValueParserFactory::value_parser`: trait methods without a body or with a default body that parses `std::ffi::OsStr` input, builds `Error`s and maps with caller closures; the traits are implemented by users, so no specification is imposed on them.
- `TypedValueParser for F`: `parse_ref`, `TypedValueParser for StringValueParser`: `parse_ref`, `TypedValueParser for StringValueParser`: `parse`, `TypedValueParser for OsStringValueParser`: `parse_ref`, `TypedValueParser for OsStringValueParser`: `parse`, `TypedValueParser for PathBufValueParser`: `parse_ref`, `TypedValueParser for PathBufValueParser`: `parse`, `TypedValueParser for EnumValueParser`: `parse_ref`, `TypedValueParser for EnumValueParser`: `possible_values`, `TypedValueParser for PossibleValuesParser`: `parse_ref`, `TypedValueParser for PossibleValuesParser`: `parse`, `TypedValueParser for PossibleValuesParser`: `possible_values`, `TypedValueParser for RangedI64ValueParser`: `parse_ref`, `TypedValueParser for RangedU64ValueParser`: `parse_ref`, `TypedValueParser for BoolValueParser`: `parse_ref`, `TypedValueParser for BoolValueParser`: `possible_values`, `TypedValueParser for FalseyValueParser`: `parse_ref`, `TypedValueParser for FalseyValueParser`: `possible_values`, `TypedValueParser for BoolishValueParser`: `parse_ref`, `TypedValueParser for BoolishValueParser`: `possible_values`, `TypedValueParser for NonEmptyStringValueParser`: `parse_ref`, `TypedValueParser for MapValueParser`: `parse_ref`, `TypedValueParser for MapValueParser`: `parse`, `TypedValueParser for MapValueParser`: `possible_values`, `TypedValueParser for TryMapValueParser`: `parse_ref`, `TypedValueParser for TryMapValueParser`: `possible_values`, `TypedValueParser for UnknownArgumentValueParser`: `parse_ref`, `TypedValueParser for UnknownArgumentValueParser`: `parse_ref_`: parsing: converts `std::ffi::OsStr` input (not modelled by vstd), builds `Error`s with rendered context, uses `str::parse`/`eq_ignore_ascii_case`/iterator adapters.
- `Clone for EnumValueParser`: `clone`, `Default for EnumValueParser`: `default`, `Clone for PossibleValuesParser`: `clone`, `Clone for RangedI64ValueParser`: `clone`, `Default for RangedI64ValueParser`: `default`, `Clone for RangedU64ValueParser`: `clone`, `Default for RangedU64ValueParser`: `default`, `Clone for MapValueParser`: `clone`, `Clone for TryMapValueParser`: `clone`, `Clone for UnknownArgumentValueParser`: `clone`: the type is not a Verus datatype: generic over a user `ValueEnum`, closures (`MapValueParser`/`TryMapValueParser`), `std::ops::Bound` pairs and `TryFrom` bounds (ranged parsers), or holds `StyledStr` suggestions built with closures; its derives and `Default` are not verified.
- `EnumValueParser::new`, `PossibleValuesParser::new`, `RangedI64ValueParser::new`, `RangedI64ValueParser::range`, `RangedU64ValueParser::new`, `RangedU64ValueParser::range`: generic constructors: `RangeBounds` (`start_bound().cloned()` on a generic range), a user `ValueEnum`, or `Into<PossibleValuesParser>` from a generic iterator.
- `From for PossibleValuesParser`: `from`, `From for RangedI64ValueParser`: `from`, `From for RangedU64ValueParser`: `from`: built from a generic iterator (`into_iter().map(Into::into).collect()`) or a generic `RangeBounds` (`start_bound().cloned()`).
- `UnknownArgumentValueParser::suggest_arg`, `UnknownArgumentValueParser::suggest`, `UnknownArgumentValueParser::and_suggest`: builds `StyledStr` suggestions and an `Option<Str>` argument; the type is not a Verus datatype (see its derives); `and_suggest` pushes onto a `Vec<StyledStr>` through `Into`.
- `ValueParserFactory for String`: `value_parser`, `ValueParserFactory for Box`: `value_parser` (4 impls), `ValueParserFactory for std::ffi::OsString`: `value_parser`, `ValueParserFactory for std::path::PathBuf`: `value_parser`, `ValueParserFactory for bool`: `value_parser`, `ValueParserFactory for u8`: `value_parser`, `ValueParserFactory for i8`: `value_parser`, `ValueParserFactory for u16`: `value_parser`, `ValueParserFactory for i16`: `value_parser`, `ValueParserFactory for u32`: `value_parser`, `ValueParserFactory for i32`: `value_parser`, `ValueParserFactory for u64`: `value_parser`, `ValueParserFactory for i64`: `value_parser`, `ValueParserFactory for std::num::Saturating`: `value_parser`, `ValueParserFactory for std::num::Wrapping`: `value_parser`, `ValueParserFactory for std::sync::Arc`: `value_parser`: returns a `ValueParser` or a parser for a std type (`OsString`, `PathBuf`, `Box`, `Arc`, `Wrapping`, `Saturating`, integer `TryFrom`) that the value-parser machinery boxes as `dyn AnyValueParser`.

**derive.rs**

- `Parser::parse`, `Parser::try_parse`, `Parser::parse_from`, `Parser::try_parse_from`, `Parser::update_from`, `Parser::try_update_from`, `CommandFactory::command`, `CommandFactory::command_for_update`, `FromArgMatches::from_arg_matches`, `FromArgMatches::from_arg_matches_mut`, `FromArgMatches::update_from_arg_matches`, `FromArgMatches::update_from_arg_matches_mut`, `Args::group_id`, `Args::augment_args`, `Args::augment_args_for_update`, `Subcommand::augment_subcommands`, `Subcommand::augment_subcommands_for_update`, `Subcommand::has_subcommand`, `ValueEnum::value_variants`, `ValueEnum::from_str`, `ValueEnum::to_possible_value`: a trait the `#[derive(Parser/Args/Subcommand/ValueEnum)]` macros implement for user types: required methods have no body, provided methods parse `std::env::args_os` and call `Command::get_matches*`/`ArgMatches` (not verified, see command.rs and arg_matches.rs) or exit the process.
- `Parser for Box`: `parse`, `Parser for Box`: `try_parse`, `Parser for Box`: `parse_from`, `Parser for Box`: `try_parse_from`, `CommandFactory for Box`: `command`, `CommandFactory for Box`: `command_for_update`, `FromArgMatches for Box`: `from_arg_matches`, `FromArgMatches for Box`: `from_arg_matches_mut`, `FromArgMatches for Box`: `update_from_arg_matches`, `FromArgMatches for Box`: `update_from_arg_matches_mut`, `Args for Box`: `augment_args`, `Args for Box`: `augment_args_for_update`, `Subcommand for Box`: `augment_subcommands`, `Subcommand for Box`: `augment_subcommands_for_update`, `Subcommand for Box`: `has_subcommand`, `FromArgMatches for ()`: `from_arg_matches`, `FromArgMatches for ()`: `update_from_arg_matches`, `Args for ()`: `augment_args`, `Args for ()`: `augment_args_for_update`, `Subcommand for ()`: `augment_subcommands`, `Subcommand for ()`: `augment_subcommands_for_update`, `Subcommand for ()`: `has_subcommand`, `FromArgMatches for std::convert::Infallible`: `from_arg_matches`, `FromArgMatches for std::convert::Infallible`: `update_from_arg_matches`, `Subcommand for std::convert::Infallible`: `augment_subcommands`, `Subcommand for std::convert::Infallible`: `augment_subcommands_for_update`, `Subcommand for std::convert::Infallible`: `has_subcommand`: forwarding impls of the derive traits for `Box<T>`, `()` and `Infallible`: they call the wrapped type's trait methods (traits implemented by users, with no specification) or the parser (`Command::get_matches*`, `ArgMatches`), which is not verified; the impls for `()` and `Infallible` are trivial but belong to these unspecified traits.

**error/context.rs**

- `Hash for ContextKind`: `hash` (default features only): derived Hash/Ord/PartialOrd: Verus ignores these derives (automatic_derive.rs, `Ignore`); string ordering and hashing are not specified by vstd.
- `Display for ContextKind`: `fmt` (default features only), `Display for ContextValue`: `fmt` (default features only): std formatting: `core::fmt::Formatter` and `write!` are not modelled by vstd.

**error/format.rs**

- `ErrorFormatter::format_error`, `ErrorFormatter for KindFormatter`: `format_error`, `ErrorFormatter for RichFormatter`: `format_error` (default features only): formats an error message: `StyledStr` writing, `std::fmt`, suggestions and context rendering.

**error/kind.rs**

- `Hash for ErrorKind`: `hash`: derived Hash/Ord/PartialOrd: Verus ignores these derives (automatic_derive.rs, `Ignore`); string ordering and hashing are not specified by vstd.
- `Display for ErrorKind`: `fmt`: std formatting: `core::fmt::Formatter` and `write!` are not modelled by vstd.

**error/mod.rs**

- `Error::raw`, `Error::format`, `Error::new`, `Error::with_cmd`, `Error::apply`, `Error::kind`, `Error::context` (default features only), `Error::get` (default features only), `Error::insert` (default features only), `Error::remove` (default features only), `Error::use_stderr`, `Error::exit_code`, `Error::exit`, `Error::print`, `Error::render`: `Error` holds a boxed `ErrorInner` with an optional `Box<dyn std::error::Error>` source, a `FlatMap` of context, a `Message` and styles; its methods format and render messages (`anstream`, `std::io`, `std::process::exit` for `exit`); trait objects are not supported by Verus.
- `From for Error`: `from` (2 impls): `From<std::io::Error>`/`From<std::fmt::Error>`: boxes the source as `Box<dyn std::error::Error>` (trait objects are not supported).
- `Debug for Error`: `fmt`, `Display for Error`: `fmt`: std formatting: `core::fmt::Formatter` and `write!` are not modelled by vstd.
- `Error for Error`: `source`: returns the `Box<dyn std::error::Error>` source (trait objects are not supported).

**parser/error.rs**

- `Debug for MatchesError`: `fmt`, `Display for MatchesError`: `fmt`: std formatting: `core::fmt::Formatter` and `write!` are not modelled by vstd.
- `Clone for MatchesError`: `clone`: `MatchesError::Downcast` holds `AnyValueId`s (`TypeId`), which Verus does not model; derived impls of a type without `#[verus_verify]`.

**parser/matches/arg_matches.rs**

- `Clone for ArgMatches`: `clone`, `PartialEq for ArgMatches`: `eq`, `Default for ArgMatches`: `default`: `ArgMatches` holds `AnyValue`s (`Arc<dyn Any>`) and `OsString`s (see the methods).
- `Debug for ArgMatches`: `fmt`, `Debug for IdsRef`: `fmt`, `Debug for Values`: `fmt`, `Debug for ValuesRef`: `fmt`, `Debug for RawValues`: `fmt`, `Debug for Indices`: `fmt`: std formatting: `core::fmt::Formatter` and `write!` are not modelled by vstd.
- `ArgMatches::get_one`, `ArgMatches::get_count`, `ArgMatches::get_flag`, `ArgMatches::get_many`, `ArgMatches::get_occurrences`, `ArgMatches::get_raw`, `ArgMatches::get_raw_occurrences`, `ArgMatches::remove_one`, `ArgMatches::remove_many`, `ArgMatches::remove_occurrences`, `ArgMatches::contains_id`, `ArgMatches::ids`, `ArgMatches::args_present`, `ArgMatches::value_source`, `ArgMatches::index_of`, `ArgMatches::indices_of`, `ArgMatches::subcommand`, `ArgMatches::remove_subcommand`, `ArgMatches::subcommand_matches`, `ArgMatches::subcommand_name`, `ArgMatches::try_get_one`, `ArgMatches::try_get_many`, `ArgMatches::try_get_occurrences`, `ArgMatches::try_get_raw`, `ArgMatches::try_get_raw_occurrences`, `ArgMatches::try_remove_one`, `ArgMatches::try_remove_many`, `ArgMatches::try_remove_occurrences`, `ArgMatches::try_contains_id`, `ArgMatches::try_clear_id`: `ArgMatches` stores parsed values as `AnyValue` (`Arc<dyn Any + Send + Sync>`, downcast by `TypeId`) and raw `OsString`s in a `FlatMap<Id, MatchedArg>`; in debug builds every lookup also checks the id against `valid_args` and panics for an unknown id (`verify_arg`), which a precondition could only state with a model of the parser's output.
- `Clone for IdsRef`: `clone`, `Iterator for IdsRef`: `next`, `Iterator for IdsRef`: `size_hint`, `DoubleEndedIterator for IdsRef`: `next_back`, `Clone for Indices`: `clone`, `Iterator for Indices`: `next`, `Iterator for Indices`: `size_hint`, `DoubleEndedIterator for Indices`: `next_back`, `Default for Indices`: `default`: not attempted: these iterators (over a `slice::Iter<Id>` and a `Cloned<slice::Iter<usize>>`) are only created by `ArgMatches::ids`/`indices_of`, which are not verified; `Cloned` and `size_hint` are not specified by vstd.
- `Clone for Values`: `clone`, `Iterator for Values`: `next`, `Iterator for Values`: `size_hint`, `DoubleEndedIterator for Values`: `next_back`, `Default for Values`: `default`, `Clone for ValuesRef`: `clone`, `Iterator for ValuesRef`: `next`, `Iterator for ValuesRef`: `size_hint`, `DoubleEndedIterator for ValuesRef`: `next_back`, `Default for ValuesRef`: `default`, `Clone for RawValues`: `clone`, `Iterator for RawValues`: `next`, `Iterator for RawValues`: `size_hint`, `DoubleEndedIterator for RawValues`: `next_back`, `Default for RawValues`: `default`: iterator types wrapping `Map<Flatten<..>, fn(..) -> ..>`: a function-pointer type (not supported by Verus) over `AnyValue` (`Arc<dyn Any>`) or `OsString` values.

**parser/matches/value_source.rs**

- `PartialOrd for ValueSource`: `partial_cmp`, `Ord for ValueSource`: `cmp`: derived Hash/Ord/PartialOrd: Verus ignores these derives (automatic_derive.rs, `Ignore`); string ordering and hashing are not specified by vstd.

**util/color.rs**

- `Default for ColorChoice`: `default`: derived Default: Verus ignores this derive.
- `ColorChoice::possible_values`: iterator adapter with a closure (`filter_map`) over `value_variants`.
- `Display for ColorChoice`: `fmt`: std formatting: `core::fmt::Formatter` and `write!` are not modelled by vstd.
- `FromStr for ColorChoice`: `from_str`: a `for` loop over `value_variants`, `PossibleValue::matches` (closures) and `format!`.
- `ValueEnum for ColorChoice`: `value_variants`, `ValueEnum for ColorChoice`: `to_possible_value`: implements the crate trait `ValueEnum` (its methods build `PossibleValue`s for the derive API; the trait's default methods use iterators and closures).

**util/id.rs**

- `PartialOrd for Id`: `partial_cmp`, `Ord for Id`: `cmp`, `Hash for Id`: `hash`: derived Hash/Ord/PartialOrd: Verus ignores these derives (automatic_derive.rs, `Ignore`); string ordering and hashing are not specified by vstd.
- `Default for Id`: `default`: derived Default: Verus ignores this derive.
- `Display for Id`: `fmt`, `Debug for Id`: `fmt`: std formatting: `core::fmt::Formatter` and `write!` are not modelled by vstd.

## Reproducing

Set up the workspaces as in `README.md` ("How to reproduce"), with `verus/` in place of `verus_fixed/` and the folder of the Verus release on the `PATH`.
All commands start in the top folder of this repository.

```sh
# verification, both configurations
(cd target/clap-step2 && cargo verus focus -p clap_builder --no-default-features --features std)
(cd target/clap-step2 && cargo verus focus -p clap_builder)
(cd target/clap-step2 && cargo verus focus -p clap_builder -- --no-cheating)   # fails: see "Trusted base"

# tests, both configurations
(cd target/clap-step2 && cargo test -p clap_builder --no-default-features --features std)
(cd target/clap-step2 && cargo test -p clap_builder)

# the programs of verus/repro/, which the setup copies to target/clap-step2/repro/
cd target/clap-step2/repro
(cd difftest && cargo run && cargo run -- --default-config)
api_status/run.sh
(cd spec_client && cargo verus focus)
(cd spec_client && RUSTFLAGS="--cfg spec_client_negative" cargo verus focus)   # its checks must fail
(cd issues && cargo test && cargo test --release)
```

## Running log

- **Setup.** Branch `verus-verify` at `v4.6.10`; untouched worktree of the original;
  `code_change_detection/detect_changes.py` from Shawn-Zhai/rngs (master). vstd pinned with its
  `std` feature (its `Vec`/`String`/`Option` specifications need it). `#![forbid(unsafe_code)]`
  stays in normal builds; under Verus it becomes `deny` with an `allow` on `mod trusted` only,
  because Verus expands `assume_specification` into an `unsafe fn`.
- **builder/range.rs** (`ValueRange`). Verified: the four constants, `new`, `raw`, `min_values`,
  `max_values`, `takes_values`, `is_unbounded`, `is_fixed`, `is_multiple`, `num_values`,
  `accepts_more`, `RangeBounds::{start_bound, end_bound}`, `Default::default`, and `From` for
  `usize`, `RangeFull`, `RangeFrom`, `RangeTo`, `RangeToInclusive`. `raw`'s
  `debug_assert!(start <= end)` is its precondition. Trusted (in `trusted.rs`): `From<Range>` and
  `From<RangeInclusive>`, which call `raw` with possibly reversed bounds; a trait impl cannot take
  a precondition. Not verified: `Display::fmt`, `Debug::fmt` (std formatting). Issue found: the
  documented panic for empty ranges does not happen for `0..0` and `..0` (ISSUES.md).
- **builder/action.rs** (`ArgAction`). Verified: `takes_values` (true exactly for `Set` and
  `Append`), and the crate-internal `max_num_args` (debug builds) and `default_num_args`, whose
  results are specified per action (`spec_max_num_args`, `spec_default_num_args`). The derived
  `Clone` and `Debug` are verified as they are. Not verified: `default_value`,
  `default_missing_value`, `default_value_parser`, `value_type_id` (crate-internal; std
  `OsStr`/`TypeId` and `ValueParser`); these were moved out of the verified impl block by
  splitting it (see "Changes to the code").
- **builder/value_hint.rs** (`ValueHint`). The enum and its derived `PartialEq`, `Eq`, `Clone`,
  `Copy` and `Debug` are verified. Not verified: `FromStr::from_str` (calls
  `str::to_ascii_lowercase` and matches on string contents, which vstd does not specify).
- **builder/str.rs** (`Str`, without the `string` feature, i.e. in both configurations
  verified: a `&'static str`). The string held is `spec_as_str()`. Verified: `as_str`, `Deref`,
  `Borrow<str>`, `AsRef<str>` and `AsRef<[u8]>` (absence of errors only, see below),
  `From<&'static str>`, `From<&&'static str>` (the `Str` holds that string),
  `From<Str> for String` (same characters), all six `PartialEq` impls between `Str` and `str`,
  `&str`, `String` (characters equal), the derived `PartialEq`/`Eq` of `Str` (characters equal),
  `From<&Str>` (absence of errors only), and the crate-internal `from_static_ref`, `into_inner`
  and `Inner::{from_static_ref, as_str, into_string}`. Gaps: Verus cannot type a postcondition on
  `as_ref` when the type implements `AsRef` for several targets (the `ret` type is ambiguous in
  the generated `ensures`), so the two `AsRef` impls are verified without one; the derived
  `Clone` of the private `Inner` gets no specification from Verus (warning
  `autoderive_clone_without_spec`: its field's clone resolves statically to `<&str as
  Clone>::clone`), so `Str::clone` and `From<&Str>` (which clones) have no result
  specification. Not verified: `Display`, `Debug` (std formatting), `From<Str>` for `Vec<u8>`,
  `OsString`, `PathBuf`, `AsRef<OsStr>`, `AsRef<Path>`, the `PartialEq` impls with `OsStr` and
  `&OsStr` (std `OsStr`/`Path` are not modelled), and `Inner`'s `Default`, `PartialOrd`, `Ord`,
  `Hash` (ordering and hashing of strings are not specified by vstd). The `string`-feature
  variants (`from_string`, `from_ref`, `From<String>`, `From<&String>`, `From<Cow<str>>`) are
  not compiled in either configuration verified.
- **util/id.rs** (`Id`, a `Str`). The `Str` held is `spec_str()`, its string `spec_as_str()`.
  Verified: `as_str`, `AsRef<str>`, `Borrow<str>` (return that string), `From<Str>`,
  `From<&'static str>`, `From<&&'static str>` (the `Id` holds that string), `From<Id>` for `Str`
  and for `String`, all eight `PartialEq` impls with `str`, `&str`, `Str`, `String` and the derived
  `PartialEq`/`Eq` of `Id` (characters equal), `From<&Id>` and `From<&Str>` (absence of errors
  only: they clone, and the derived `Clone` has no specification, see `builder/str.rs`), and the
  crate-internal constants `HELP`, `VERSION`, `EXTERNAL`, `from_static_ref`, `as_internal_str`.
  Not verified: `Display`, `Debug` (std formatting), and the derived `Default`, `PartialOrd`,
  `Ord`, `Hash` (Verus ignores these derives).
- **builder/styled_str.rs** (`StyledStr`, a `String`). Its view `@` is the characters of the
  buffer (ANSI escape codes included). Verified: `new` (empty), `push_str` and the crate-internal
  `push_string` (append), `ansi` (absence of errors; the result is an opaque `impl Display`),
  `From<String>`, `From<&String>`, `From<&'static str>`, `From<&&'static str>` (same characters),
  the derived `PartialEq`/`Eq` (characters equal), `Clone` and `Debug`. Not verified: `Display`
  (iterates `anstream::adapter::strip_str`), `fmt::Write::{write_str, write_char}` (vstd has no
  specification of the `core::fmt::Write` trait), `From<Cow<'static, str>>` (vstd does not model
  `Cow`), `Default for &StyledStr` (returns a reference to a `static`), the derived `Default`,
  `PartialOrd`, `Ord` (ignored by Verus), and the crate-internal `trim_start_lines`, `trim_end`,
  `replace_newline_var`, `indent`, `wrap`, `display_width`, `is_empty`, `as_styled_str`,
  `iter_text`, `push_styled`, `write_to` (moved out of the verified impl block by a split).
- **builder/resettable.rs** (`Resettable`, `IntoResettable`). Verified: every `IntoResettable`
  impl, each with the value it produces: `Option<char>`/`<usize>`/`<ArgAction>`/`<ValueHint>`/
  `<ValueParser>` (`Some(v)` to `Value(v)`, `None` to `Reset`), `char`, `usize`, `ArgAction`,
  `ValueHint` (`Value(self)`), `Resettable<T>` (itself), `Option<&'static str>` into `Str`,
  `StyledStr` and `OsStr` (the converted string, or `Reset`), and the seven blanket impls for
  `I: Into<X>` (`Value` of whatever `I::into` returns, stated with `call_ensures` so that a
  caller with a concrete `I` gets that conversion's own specification); `From<T>` and
  `From<Option<T>>` for `Resettable<T>`; the crate-internal `into_option`; the derived `Clone`,
  `Copy`, `Debug`, `PartialEq`, `Eq`. The trait `IntoResettable` itself carries no
  specification (users may implement it); builder methods that take `impl IntoResettable<X>`
  state their effect with `call_ensures(IntoResettable::into_resettable, ...)`. Trusted (new in
  `trusted.rs`): `OsStr` and `ValueParser` are opaque types, and `OsStr::from(&'static str)` is
  assumed to return `OsStr::spec_from_str(chars)` (an uninterpreted name for that value).
  Not verified: the derived `PartialOrd`, `Ord`, `Hash` (ignored by Verus).
- **builder/possible_value.rs** (`PossibleValue`; one `closed` accessor per field:
  `spec_name`, `spec_help`, `spec_aliases`, `spec_hide`). Verified, each with its effect and
  what stays unchanged: `new` (the name is what `Into<Str>` gives; no help, no aliases, not
  hidden), `help` (set or reset through `IntoResettable`), `hide`, `alias` (append, or clear on
  `Reset`), `get_name`, `get_help`, `is_hide_set`, `From<S: Into<Str>>` (as `new`), the
  crate-internal `should_show_help`, and the derived `PartialEq`, `Eq`, `Clone`, `Debug`.
  Trusted (new in `trusted.rs`): the derived `Default` of `PossibleValue` (fields set to their
  types' defaults), which `new` uses through `..Default::default()`. Not verified: `aliases`
  (generic iterator and closure), `get_name_and_aliases` and `matches` (iterator adapters with
  closures), `get_visible_quoted_name` (crate-internal; `Cow`).
- **parser/matches/value_source.rs** (`ValueSource`). Verified: the derived `PartialEq`, `Eq`,
  `Clone`, `Copy`, `Debug`, and the crate-internal `is_explicit` (not `DefaultValue`). Not
  verified: the derived `PartialOrd`, `Ord` (ignored by Verus).
- **builder/arg_predicate.rs** (`ArgPredicate`). Verified: `From<S: Into<OsStr>>` (`Equals` of
  what `Into<OsStr>` gives), and the derived `PartialEq`, `Eq`, `Clone`, `Debug`.
- **builder/arg_settings.rs** (`ArgFlags`, `ArgSettings`; crate-internal). `spec_is_set(s)` is
  whether a setting's bit is set. Verified with bit-vector lemmas: `set`, `unset`, `insert` change
  exactly the expected settings, `is_set` reads one; `ArgSettings::bit`; `BitOr` (absence of
  errors: a public trait impl cannot name the crate-internal spec).
- **builder/arg.rs** (`Arg`). Specified through a Verus-only view `ArgView` (`arg@`): one entry
  per field (`Vec`s as sequences, settings as one `bool` each); `ext` (the extensions, which hold
  the value hint) is not in the view. Every verified builder method states the new view exactly
  (`ret@ == ArgView { field: new value, ..self@ }`: all other entries unchanged), with the new
  value given by the argument's conversion (`call_ensures` of `Into::into` or
  `IntoResettable::into_resettable`, which a caller with concrete arguments resolves to the
  conversion's own specification). Verified (88 public, 6 crate-internal functions):
  `new` (id, everything else default), `id`, `short` (precondition: not `'-'`, its
  `debug_assert!`), `long`, `alias`, `short_alias` (not `'-'`), `aliases`, `visible_alias`,
  `visible_short_alias` (not `'-'`), `visible_aliases`, `index`, `trailing_var_arg`, `last`,
  `required`, `requires`, `exclusive`, `global`, `action`, `value_parser`, `num_args`,
  `number_of_values`, `value_name`, `value_names`, `ignore_case`, `allow_hyphen_values`,
  `allow_negative_numbers`, `require_equals`, `use_value_delimiter`, `value_delimiter`,
  `value_terminator`, `raw`, `default_value`, `default_value_os`, `default_values`,
  `default_values_os`, `default_missing_value`, `default_missing_value_os`,
  `default_missing_values`, `default_missing_values_os`, `help`, `long_help`, `display_order`,
  `help_heading`, `next_line_help`, `hide`, `hide_possible_values`, `hide_default_value`,
  `hide_short_help`, `hide_long_help`, `group`, `groups`, `default_value_if`,
  `default_values_if`, `default_value_if_os`, `required_unless_present`,
  `required_unless_present_all`, `required_unless_present_any`, `required_if_eq`,
  `required_if_eq_any`, `required_if_eq_all`, `requires_if`, `requires_ifs`, `requires_all`,
  `conflicts_with`, `conflicts_with_all`, `overrides_with`, `overrides_with_all`, `get_id`,
  `get_help`, `get_long_help`, `get_display_order` (999 when unset), `get_help_heading`,
  `get_short`, `get_long`, `get_value_names`, `get_num_args`, `get_value_delimiter`,
  `get_value_terminator`, `get_index`, `get_default_values`, `is_positional`, `get_action`
  (`Set` when unset), the 14 `is_*_set` getters, `From<&Arg>`, `PartialEq` (ids equal), `Eq`,
  `PartialOrd`, `Ord`; crate-internal `is_set`, `setting`, `unset_setting`, `get_min_vals`
  (precondition: `num_args` set; it `expect`s it), `is_multiple_values_set`,
  `is_takes_value_set`, `is_multiple`. Weaker specifications (gaps): where the code transforms
  items with a closure (`.map(|x| ...)`, `get_or_insert_with(|| ...)`), Verus knows nothing about
  the closure's result, so `aliases`, `visible_aliases`, `groups`, the `*_all`/`*_any`/`*_ifs`
  setters and `requires_all` are specified as "the old entries stay at the front, nothing else
  changes"; `value_name(s)`, `default_value(s)(_os)`, `default_missing_value(s)(_os)` as "only
  that entry changes"; `raw` and `default_value(s)_if(_os)` partly; `get_help_heading` only for
  the unset case; `is_takes_value_set` only when `num_args` is set. Trusted (new in
  `trusted.rs`): `Vec::extend` (old elements stay in front), `Option::as_deref`,
  `Option::get_or_insert_with`, `Extensions` opaque, the derived `Default` of `Arg`. Not
  verified: `short_aliases`, `visible_short_aliases`, `default_value_ifs`, `default_values_ifs`,
  `default_value_ifs_os` (`for` loops over generic iterators), `value_hint`, `get_value_hint`
  (the extensions map, `TypeId`), `get_visible_short_aliases`, `get_all_short_aliases`,
  `get_short_and_visible_aliases`, `get_visible_aliases`, `get_all_aliases`,
  `get_long_and_visible_aliases`, `get_aliases` (`filter_map`/`copied` or closures),
  `get_possible_values`, `get_value_parser` (the value parser; a local `static`), `Display`,
  `Debug` (formatting), and the crate-internal `_build`, `name_no_brackets`, `stylized`,
  `stylize_arg_suffix`. Issue found: `Debug` omits two fields (ISSUES.md, 2).
- **builder/arg_group.rs** (`ArgGroup`). Specified through a Verus-only view `ArgGroupView`
  (`group@`: `id`, `args`, `required`, `requires`, `conflicts`, `multiple`). Verified, each with
  the new view exactly: `new` (id from `Into<Id>`, everything else default), `id`, `arg`,
  `requires`, `conflicts_with` (append the converted id, or clear on `Reset`), `multiple`,
  `required`; `is_multiple` (returns the flag, changes nothing), `get_id`, `is_required_set`;
  `get_args` (absence of errors; it returns an opaque `impl Iterator`); `From<&ArgGroup>`
  (absence of errors: it clones); the derived `Clone`, `Debug`, `PartialEq`, `Eq`. Trusted (new
  in `trusted.rs`): the derived `Default` of `ArgGroup`. Not verified: `args`, `requires_all`,
  `conflicts_with_all` (`for` loops over a generic `IntoIterator`; moved out of the verified impl
  block by splits).
- **builder/app_settings.rs** (`AppFlags`, `AppSettings`; crate-internal). As `arg_settings.rs`
  (same bit-vector lemmas): `set`, `unset`, `insert` change exactly the expected settings,
  `is_set` reads one; `AppSettings::bit`; `BitOr` (absence of errors). Trusted (new): the derived
  `Default` of `AppFlags` (no setting set).
- **mkeymap.rs** (`MKeyMap`, `Key`, `KeyType`; crate-internal). Verified: `push` (appends the
  argument, keys unchanged), `contains` (absence of errors), `KeyType::is_position`,
  `PartialEq<usize>` and `PartialEq<char>` for `KeyType` (equal exactly to that position or
  short flag), the derived `PartialEq`, `Eq`, `Clone`, `Debug` of the three types. Trusted (new):
  the derived `Default` of `MKeyMap` (no arguments, no keys). Not verified: `get` (indexes
  `args` with a cached index inside a closure: in bounds only if the key cache is current, an
  invariant of the whole build process), `keys`, `args`, `args_mut`, `mut_args` (`Vec::drain`),
  `_build` and `append_keys` (`for` loops), `remove_by_name` (a closure capturing
  `&mut self.args`), `Index<&KeyType>`, `PartialEq<&str>`/`<str>`/`<OsStr>` for `KeyType`
  (compare `OsStr`s).
- **util/color.rs** (`ColorChoice`). The enum and its derived `Debug`, `Clone`, `Copy`,
  `PartialEq`, `Eq` are verified (used by `Command::color`/`get_color`). Not verified:
  `possible_values` (`filter_map`), `Display` (formatting), `FromStr` (`for` loop, `format!`),
  `ValueEnum` (a crate trait whose default methods use iterators; not modelled).
- **builder/command.rs** (`Command`). Specified through a Verus-only view `CommandView`
  (`cmd@`): one entry per field (`Vec`s as sequences, the arguments as the sequence of `Arg`s);
  `settings` and `g_settings` (a `CommandSettings`, one `bool` per setting: the command's own
  settings, and those also propagated to subcommands); `hidden`, which bundles the key cache,
  the deferred function and the extensions (styles, terminal widths), which no public method
  reports. Every verified builder method states the new view exactly (`ret@ == CommandView {
  field: new value, ..self@ }`). Verified: `new` (name,
  everything else default, display order of the next item 0), `arg` (precondition: the display
  order counter is not `usize::MAX` if the argument is numbered, see ISSUES.md 3; the argument
  is appended, numbered if it is not positional and has no display order, given a help heading
  if it has none; the counter advances), `group`, `subcommand` (same counter precondition and
  numbering), the 16 application-wide settings (`no_binary_name` ... `infer_subcommands`, each
  setting own and propagated flag; `color` sets exactly one of the three color flags; 
  `dont_collapse_args_in_usage` changes nothing), the 22 command-specific setters (`name`,
  `bin_name`, `display_name`, `author`, `about`, `long_about`, `after_help`, `after_long_help`,
  `before_help`, `before_long_help`, `version`, `long_version`, `override_usage`,
  `override_help`, `help_template`, `flatten_help`, `next_help_heading`, `next_display_order`,
  `arg_required_else_help`, `allow_hyphen_values`, `allow_negative_numbers`,
  `trailing_var_arg`, `allow_missing_positional`), the subcommand-specific setters
  (`short_flag`, `long_flag`, `alias`, `short_flag_alias` (precondition: not `'-'`, its
  `debug_assert!`), `long_flag_alias`, `aliases`, `visible_alias`, `visible_short_flag_alias`
  (not `'-'`), `visible_long_flag_alias`, `visible_aliases`, `display_order`, `hide`,
  `subcommand_required`, `allow_external_subcommands`, `external_subcommand_value_parser`,
  `args_conflicts_with_subcommands`, `subcommand_precedence_over_arg`,
  `subcommand_negates_reqs`, `multicall`, `subcommand_value_name`, `subcommand_help_heading`),
  the getters (`get_display_name`, `get_bin_name`, `set_bin_name`, `get_name`,
  `get_name_and_visible_aliases` (the name first), `get_version`, `get_long_version`,
  `get_display_order` (999 when unset), `get_author`, `get_short_flag`, `get_long_flag`,
  `get_about`, `get_long_about`, `get_overridden_usage`, `get_next_help_heading`,
  `get_subcommand_help_heading`, `get_subcommand_value_name`, `get_before_help`,
  `get_before_long_help`, `get_after_help`, `get_after_long_help`, `has_subcommands`,
  `get_color` (per the color flags; `Never` without the `color` feature), all `is_*_set`
  getters (on if set in either flag set; `is_disable_version_flag_set` also when no version is
  set; `is_dont_collapse_args_in_usage_set` always true)), the iterator getters
  `get_visible_aliases`, `get_visible_short_flag_aliases`, `get_visible_long_flag_aliases`,
  `get_all_aliases`, `get_all_short_flag_aliases`, `get_all_long_flag_aliases`, `get_aliases`,
  `get_subcommands`, `get_subcommands_mut` (absence of errors: they return opaque `impl
  Iterator`s), and `Default::default`; crate-internal `arg_internal`, `subcommand_internal`,
  `setting`, `unset_setting`, `global_setting`, `unset_global_setting`, `is_set`,
  `get_usage_name`, `get_usage_name_fallback`, `get_bin_name_fallback`, `get_name_str`, and the
  crate-internal `is_*_set` getters. Weaker specifications (gaps): the help heading given to a
  new argument is the clone of the current one, and the derived `Clone` of `Str` has no
  specification, so only "some heading" is stated; `aliases`/`visible_aliases` say "old entries
  stay in front" (`Vec::extend` with a closure); the `*_fallback` getters only for the case
  that does not call a closure. Exec change: the `Deferred` newtype (see "Changes to the code").
  Trusted (new): `Deferred` opaque; the derived `Default` of `Str`. Not verified: see the table
  in "Not verified" (`args`, `mut_arg`, `mut_args`, `mut_group`, `mut_subcommand`,
  `mut_subcommands`, `groups`, `subcommands`, `defer`, `debug_assert`, `error`, all parsing,
  help, usage and version rendering, `add`, `styles`, `term_width`, `max_term_width`,
  `short_flag_aliases`, `long_flag_aliases`, `visible_short_flag_aliases`,
  `visible_long_flag_aliases`, `get_styles`, `find_subcommand(_mut)`, `get_groups`,
  `get_arguments`, `get_positionals`, `get_opts`, `get_arg_conflicts_with`,
  `get_external_subcommand_value_parser`, `build`, `Index`, `From<&Command>` (clones), `Display`,
  and the derived `Clone` and `Debug`). Issue found: ISSUES.md 3 (display order overflow).
- **builder/styling.rs** (`Styles`). Specified through a Verus-only view `StylesView` (one
  `Style` per field; `anstyle::Style` is opaque). Verified: `plain` (every style is
  `Style::new()`, no separate context-value style), the nine setters `header` ... `context`,
  `context_value` (each sets its style, nothing else changes), the nine getters `get_header` ...
  `get_context`, `get_context_value` (the context-value style if set, otherwise the context
  style), the derived `Clone` and `Debug`. Trusted (new): `anstyle::Style` opaque;
  `Style::new()` returns one fixed value (`Styles::spec_style_new()`). Not verified: `styled`
  (and `Default for Styles`, `Default for &Styles`, which call it): `anstyle` builder methods and
  color types.
- **error/kind.rs**, **error/context.rs** (`ErrorKind`, `ContextKind`, `ContextValue`).
  Verified: `ErrorKind::as_str` (`None` exactly for `DisplayHelp`,
  `DisplayHelpOnMissingArgumentOrSubcommand`, `DisplayVersion`, `Io`, `Format`),
  `ContextKind::as_str` (`None` exactly for `Usage` and `Custom`; `error-context` feature only),
  the derived `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq` of the three enums. Not verified:
  their `Display` impls (formatting), the derived `Hash` (ignored by Verus).
- **builder/value_parser.rs** (the seven unit value parsers `StringValueParser`,
  `OsStringValueParser`, `PathBufValueParser`, `BoolValueParser`, `FalseyValueParser`,
  `BoolishValueParser`, `NonEmptyStringValueParser`). Verified: `new` and `Default::default`
  (return the parser), the derived `Clone`, `Copy`, `Debug`. Not verified: everything built on
  `ValueParser` (a `Box<dyn AnyValueParser>`, opaque in `trusted.rs`) and the `TypedValueParser`
  machinery: parsing (`parse_ref`, `parse`: `OsStr`, `AnyValue`, `Error` construction), the other
  parser types (generic over `RangeBounds`, `ValueEnum`, closures), `ValueParserFactory`.
- **builder/command.rs, mkeymap.rs (additions).** Verified (absence of errors; they return opaque
  `impl Iterator`s): `Command::get_groups`, `Command::get_arguments`, and the crate-internal
  `MKeyMap::args` it calls. Two more splits in each file.
