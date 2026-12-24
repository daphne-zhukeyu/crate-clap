# Verifying `clap_builder` 4.6.10 with Verus

`clap_builder` (the implementation behind `clap`) annotated with Verus specifications and proofs.
The specifications state what the documentation promises (results, effects on `self`, what stays
unchanged); every verified function is also proved free of arithmetic overflow, out-of-bounds
indexing and failing `panic!`/`assert!`/`debug_assert!`/`unwrap`/`expect`, given its
precondition. Executable code is unchanged except for the restructurings listed in "Changes to the
code"; the trusted base is listed in "Trusted base".

This is the second version. The first ("STEP2") is in `verus/`; in `verus_fixed/` its specifications were extended to
give everything that a human-written reference specification (`verus_human_written_spec/`) asks for.
`verus_fixed/AMENDMENTS.md` lists every specification that changed, and
`claude_human_spec_comparison/spec_comparison.md` is the machine-checked comparison.

All paths in this file are relative to the top folder of this repository.

## Versions and results

| what | value |
|---|---|
| crate | `clap_builder` 4.6.10 (tag `v4.6.10`, commit 54fac10c7b2287eed9eff478105f86dc69aaf0a4) |
| Verus | 0.2026.12.06.d8ac11a (release zip; commit d8ac11accc6e2977d3f2b528d81cca437b47f18f) |
| vstd | `=0.0.0-2026-12-06-0432` from crates.io (with `default-features = false, features = ["std"]`) |
| Rust for Verus | 1.100.1 (selected by the `verus` binary itself) |
| Rust for normal builds and tests | 1.98.1 (the default toolchain) |
| untouched original | GitHub tag `v4.6.10`; its `clap_builder/src` is `src/` here |

| check | `--no-default-features --features std` | default features |
|---|---|---|
| `cargo verus focus` | **989 verified, 0 errors** (STEP2: 521) | **1032 verified, 0 errors** (STEP2: 533) |
| public functions (`verus_fixed/repro/api_status/`) | 776: **568 verified** (495 with a specification, 73 for absence of errors only), **2 trusted**, **206 not verified** (STEP2: 388 / 7 / 381) | 795: **582 verified** (502 with a specification, 80 for absence of errors only), **2 trusted**, **211 not verified** (STEP2: 398 / 7 / 390) |
| human specification, Claude ⇒ gold | 644 proved, 33 need a precondition, 10 not proved (every one that is not plainly proved is noted), 42 not compared | 666 proved, 39 need a precondition, 11 not proved (every one that is not plainly proved is noted), 43 not compared |
| human specification, gold ⇒ Claude | 493 proved, 188 not proved, 48 not compared | 475 proved, 235 not proved, 49 not compared |
| `cargo verus focus -- --no-cheating` | rejects 18 items, all in `trusted.rs`; see "Trusted base" | the same 18 items |
| `cargo test -p clap_builder` | 73 unit tests and 342 doctests pass, 3 doctests ignored (the original: the same) | 83 unit tests and 346 doctests pass, 3 ignored (the original: the same) |
| differential test (`verus_fixed/repro/difftest/`) | 10,000 generated command definitions, 160,000 argument vectors, 191,588 observations: **all identical** | same counts: **all identical** |
| specification client (`verus_fixed/repro/spec_client/`) | 21 verified, 0 errors; with `--cfg spec_client_negative` exactly the 19 checks marked MUST FAIL fail | |
| `detect_changes.py` (check mode, both configurations) | 127 changed, 30 added, 19 removed, 204 trust marker; 0 unreviewed, all approved by Daphne Keyu Zhu (exit status 0) | |
| direct comparison of restructured functions with the original (`verus_fixed/repro/review_checks/`) | 21,369 observations, debug and release: **all identical** | |
| issue reproducers (`verus_fixed/repro/issues/`) and assumed std contracts (`verus_fixed/repro/std_assumptions/`) | all pass | |

`cargo test` of the whole workspace (`clap`, `clap_derive`, ...) passes too: 1,787 tests (376 of them doctests), 0 failures.

The Verus counts include specification functions, lemmas and crate-internal functions; the
public-function counts come from rustdoc's list of the public API (`verus_fixed/repro/api_status/run.sh`),
classified from the annotated source and cross-checked against the function list in Verus's
`--output-json`. Verified "for absence of errors only" means Verus proved the body cannot overflow,
index out of bounds or panic, but the function has no postcondition: mostly derived
`Clone`/`Debug`/`PartialEq` (verified as derived).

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
- `verus_fixed/repro/spec_client/` is a separate crate that uses only the public specifications and checks
  that they let a caller conclude what the documentation promises; its `spec_client_negative`
  checks must fail.
- A public contract must not mention a type private to the crate: Verus fails to load such a contract in
  another crate. `verus_fixed/repro/spec_client/` found two of these. Where the model of a public type has a private
  part, that part is behind an opaque type (`CommandHidden`, `ArgHidden`) or an `open(crate)` function
  (`ArgMatches::spec_num_values`, ...). A generated client that calls 315 of the public verified
  functions loads without a problem.

## What is verified

Per file, public functions (default features; `verus_fixed/repro/api_status/status-default.tsv` lists each
one with its status, and `status-std.tsv` the other configuration):

| file | verified (with spec) | verified (absence of errors) | trusted | not verified |
|---|---|---|---|---|
| `builder/action.rs` | 1 | 2 | 0 | 0 |
| `builder/arg.rs` | 110 | 1 | 0 | 3 |
| `builder/arg_group.rs` | 15 | 4 | 0 | 0 |
| `builder/arg_predicate.rs` | 1 | 3 | 0 | 0 |
| `builder/command.rs` | 132 | 3 | 0 | 22 |
| `builder/os_str.rs` | 23 | 2 | 0 | 7 |
| `builder/possible_value.rs` | 11 | 3 | 0 | 1 |
| `builder/range.rs` | 12 | 2 | 2 | 3 |
| `builder/resettable.rs` | 22 | 4 | 0 | 3 |
| `builder/str.rs` | 22 | 2 | 0 | 8 |
| `builder/styled_str.rs` | 10 | 4 | 0 | 4 |
| `builder/styling.rs` | 22 | 2 | 0 | 0 |
| `builder/value_hint.rs` | 2 | 3 | 0 | 1 |
| `builder/value_parser.rs` | 56 | 23 | 0 | 51 |
| `derive.rs` | 12 | 0 | 0 | 36 |
| `error/context.rs` | 1 | 6 | 0 | 3 |
| `error/format.rs` | 0 | 0 | 0 | 3 |
| `error/kind.rs` | 1 | 3 | 0 | 2 |
| `error/mod.rs` | 12 | 0 | 0 | 8 |
| `parser/error.rs` | 0 | 2 | 0 | 1 |
| `parser/matches/arg_matches.rs` | 16 | 3 | 0 | 44 |
| `parser/matches/value_source.rs` | 0 | 3 | 0 | 2 |
| `util/color.rs` | 2 | 3 | 0 | 4 |
| `util/id.rs` | 19 | 2 | 0 | 5 |
| **total** | **502** | **80** | **2** | **211** |

In plain words (the parts marked *new* were outside in STEP2):

- **The builder API.** `Command`, `Arg`, `ArgGroup`, `PossibleValue` and `Styles` are specified through
  Verus-only views (`cmd@`, `arg@`, `group@`, ...: one entry per field). A builder method states the new
  value of the view exactly: the field it sets gets the documented value, every other field is
  unchanged. *New*: the setters that take several values (exactly the converted items are stored, in
  order, for an iterator that follows vstd's laws), `mut_arg`/`mut_group`/`mut_subcommand`, `args`, `subcommands`,
  `mut_args` and `mut_subcommands`, value parsers, value hints, the extension settings (styles, widths), `From<&Arg>`, `From<&ArgGroup>`.
- **Reflection.** The getters return the stored value. *New*: the alias getters, `get_positionals`, `get_opts`,
  `find_subcommand(_mut)`, `Index<&Id>`, the default value parser and value hint.
- **Reading matches** (*new*). `ArgMatches`: `get_one`, `get_flag`, `get_count`, `remove_one`, their
  `try_` forms, `contains_id`, `value_source`, `index_of`, the subcommand functions, ... on a model of
  what was recorded for each id. Below it the crate-internal `FlatMap`, `FlatSet`, `ChildGraph`,
  `MatchedArg` and `ArgMatcher`.
- **Errors** (*new*). `Error`: constructors, kind, exit code, and the context as a list of entries
  (`insert`, `remove`, `get`); the functions that write the context of a message (no panic).
- **Value types.** `ValueRange`, `Resettable`, `Str`, `Id`, `StyledStr`, `ArgAction`, `ValueSource`,
  `ArgPredicate`, `ErrorKind`, `ContextKind`. *New*: `OsStr`, the comparisons of `Str` and `OsStr` with std's strings, the `Default`s,
  `ValueParser` (which kind of parser it is) and its conversions, `PossibleValuesParser` (which values), the ranged value parsers' bounds, `ValueHint: FromStr`.
- **Documented panics and `debug_assert!`s are preconditions**: no `-` as a short flag or alias; `start
  <= end` for `ValueRange::raw`; the display-order counter must not overflow (ISSUES.md 3); an id asked
  of `ArgMatches` must be known and its values of the requested type; `mut_arg` needs the argument.
  `args` and `subcommands` need room in the counter for all new entries, so for a command that numbers its
  entries (the default) they need an iterator that follows vstd's laws; `mut_args` and `mut_subcommands` need
  a closure that can be called on every element.
- **Not verified**: parsing the command line, `Command::build`, help/usage/error rendering, printing,
  the iterators over matches, the derive-support traits. See "Not verified".

Gaps between documentation and specification that the language does not let us close:

- A trait method cannot add a precondition. `ValueRange::from(start..end)` and `from(start..=end)`
  panic (debug builds) on empty or reversed ranges; their specifications are trusted and hold only when
  they return.
- `ArgMatches`' functions need `spec_wf()` and `spec_consistent(id)`: facts that hold of every
  `ArgMatches` the parser builds, but the parser is not verified, so a caller has to assume them.
- Termination is not proved for 16 functions (`exec_allows_no_decreases_clause`): the 15 that loop over a
  caller's iterator (which may be infinite) and `Command::unroll_args_in_group` (crate-internal), which
  does not terminate on a cycle of groups in a release build (ISSUES.md, "Observation").
- What an arbitrary `IntoIterator` yields is only described for iterators that follow vstd's laws.
- `remove_one` gives the stored value or a clone of it: the code clones a value that is shared (after
  `ArgMatches::clone`). See `verus_fixed/AMENDMENTS.md`, category c.

## Changes to the code

In a normal build the annotated crate is the original program with the differences below. All are listed by
`detect_changes.py` (report in `code_change_detection/`: 127 changed, 30 added, 19 removed, 204 trust marker; its "changed", "added" and
"removed" entries are exactly these), and the differential test, `cargo test` and the workspace's tests see no difference.
Each is the smallest change found that Verus accepts.

| change | where | why Verus needs it | why the behaviour is the same |
|---|---|---|---|
| Function-pointer field in a newtype: `Option<fn(Command) -> Command>` → `Option<Deferred>` | `struct Command`, `defer`, `_build_self`; new `Deferred` (4 trait impls) | function-pointer types are rejected | same pointer, stored and called at the same places; details below |
| Closures get parameter and result types (`\|x\| ..` → `\|x: &T\| -> U { .. }`) | most entries: `get_help_heading`, `find`, `mut_arg`, `subcommand`, ... | a closure's contract (`ensures`) needs a declared result, and is erased in a normal build | the types are the inferred ones; the bodies are the same |
| A value is named before use (`let it = ..; let ret = ..; ret`) | `aliases`, `find_group`, `ArgMatcher::get`, `Error::insert`, `Command::get_opts`, `mut_subcommands`, `PossibleValuesParser: From`, ... | a proof block after the call has to refer to the iterator or the result | same calls in the same order; no destructor runs at a different point that has an effect (iterators over borrowed data, plain values) |
| `filter_map(..)` → `filter(..)` + `map(..)`; `map(\|(c, _)\| c).copied()` → `map(\|e\| e.0)` | `Arg::get_aliases`, `get_visible_aliases`, `get_visible_short_aliases`, `get_all_short_aliases` | `filter_map` and `copied` have no contract in vstd | the condition and the mapping are the two halves of the old closure, without side effects |
| `for x in it` → `let mut items = it.into_iter(); while let Some(x) = items.next()` | `default_value(s)_ifs`, `ArgGroup::args`, `conflicts_with_all`, `requires_all`, `Command::args`, `subcommands`, `groups`, `long_flag_aliases`, `visible_long_flag_aliases`, `FlatMap::extend_unchecked` | Verus's `for` needs an iterator that follows vstd's laws; a caller's need not | this is what `for` expands to |
| Loops for `Flatten`, `Chain`, `sum`, `any` over them | `MatchedArg::first`, `infer_type_id`, `num_vals`, `check_explicit`, `ArgMatcher::new`, `PossibleValue::matches` | `Flatten`, `Chain`, `sum` have no contract in vstd | same elements in the same order, stops at the same one; `num_vals` cannot overflow (values take more than a byte) |
| New `MatchedArg::into_first` for `into_vals_flatten().next()` | `ArgMatches::try_remove_one` | as above | first value of the first group that has one; the others are dropped, as before |
| `match`/`if let` for `or_else`, `unwrap_or_else`, `map(Some)`, `map(\|i\| self.args.remove(i))` | `get_user_help_flag`, `ChildGraph::insert`, `MKeyMap::remove_by_name`, `try_get_one`, `infer_type_id` | a closure that captures `&mut self`, or combinators without a usable contract | the definitions of these combinators, written out |
| `Bound::cloned` and `RangeBounds::contains` written out: new `bound_cloned`, `bounds_contain_i64`, `bounds_contain_u64` | `RangedI64ValueParser`, `RangedU64ValueParser` (`range`, `From`) | no contracts in vstd | std's definitions for these types |
| `#[derive(Default)]` → the same `impl Default` written by hand | `Arg`, `ArgGroup`, `ArgFlags`, `Id`, `PossibleValue`, `Str`, `StyledStr`, `ValueHint` | Verus ignores the derive, so its result had to be assumed (or was unknown) | what the derive generates: each field's `Default::default()`; for `ValueHint` the variant that was marked `#[default]` |
| `mem::take(&mut self.args)` → `Vec::new()` and `mem::swap`; `args.drain(..)` → `args.into_iter()` | `MKeyMap::mut_args` (crate-internal, behind `Command::mut_args`) | `take` and `drain` have no contract in vstd | `take` is this swap with the default, an empty `Vec`; both iterators give all elements in order, and the old `Vec` is dropped afterwards either way |
| `impl<I, T> .. where I: IntoIterator<Item = T>, T: Into<PossibleValue>` → `impl<I> .. where I: IntoIterator, I::Item: Into<PossibleValue>` | `PossibleValuesParser: From<I>` | Verus finds no trigger for a parameter that occurs only in a bound | the same bounds: `T` was a name for `I::Item`; the impl covers the same types |
| `match` on a string with literal patterns → comparisons | `ValueHint::from_str` | string patterns are not supported | the same texts, tried in the same order |
| `contains(char::is_whitespace)` → `chars().any(\|c\| c.is_whitespace())` | `Escape::needs_escaping` | a function as a `Pattern` has no contract | std's meaning of such a pattern |
| `value_parser!(u8).into()` → `ValueParser::from(<u8 as ValueParserFactory>::value_parser())` | `ArgAction::default_value_parser` | the macro's auto-ref dispatch is not supported | what the macro resolves to for `u8` |
| `any_value_parser().type_id()` → a `match` with each parser's type | `ValueParser::type_id` | a trait object's method has no contract | each arm is what that parser's `type_id` returns (`AnyValueId::of::<its Value>()`) |
| `ToString::to_string` as a function value → closure | `PathBufValueParser::parse` | a trait method as a value has no contract | the closure calls it |
| `k.key == key` instead of `&k.key == key`; `sc.name.as_str() == name`; `*g.get_id() == id` | `MKeyMap::get`, `ArgMatches::get_subcommand`, `Command::mut_group` | comparison through references without a contract | the same comparison one reference further in |
| `self.find_group(g)` for the same `find` written inline | `Command::unroll_args_in_group` | reuses the verified function | identical body |
| `impl Trait` argument → named type parameter | `FlatMap::extend_unchecked` (crate-internal) | the contract has to name the type | same generic function |
| Handwritten `Clone` for the crate-private `Inner` of `Str` and `OsStr` (derived before) | `builder/str.rs`, `builder/os_str.rs` | the derived one gets no exact contract | copies the `&'static` reference, as the derived one does (not used with the `string` feature) |
| Impl blocks split | all files with verified methods | `#[verus_verify]` applies to a whole impl block, so methods outside get their own; also to keep large blocks apart | inserts `} impl Type {` between methods; none moves; method resolution does not depend on it |
| `use vstd::prelude::*;` | the crate root and the verified modules | the attribute macros | the names it adds collide with none that the crate uses (checked in STEP2, see the log; the crate still builds without a warning) |
| `Cargo.toml`: `vstd` dependency, `[package.metadata.verus]` | | the macros; read only by `cargo verus` | |
| `lib.rs`: `forbid(unsafe_code)` → `deny` and unstable features, **under Verus only** (`cfg_attr(verus_keep_ghost, ..)`); new modules `trusted` (empty in a normal build) and `iter_lemmas` (Verus only) | | `assume_specification` expands to an `unsafe fn`; contracts that name unstable std traits; attributes on loops | not present in a normal build |

No public item is added to normal builds.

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

## Trusted base

Everything that Verus takes on trust: the items of `verus_fixed/src/trusted.rs`, two trait declarations without promises in
`builder/value_parser.rs`, and nine
`external_body` functions next to the code they belong to (`util/any_value.rs`, `builder/ext.rs`,
`util/escape.rs`). Each carries a comment with its reason and what std documents.
`verus --no-cheating` (logs in `verus_fixed/repro/no_cheating/`) rejects, in both configurations, 18 items, all in
`trusted.rs`: the 10 opaque types and 8 `assume_external_impl`s. It stops there; the probe crate
`verus_fixed/repro/no_cheating/probe/` shows that it also rejects `assume_specification`.
The assumptions about std's text functions are tested against std in `verus_fixed/repro/std_assumptions/`.

**Compared with STEP2.** Removed: the opaque `builder::OsStr` and `builder::ValueParser` (both now verified
types), the assumed `From<&'static str> for OsStr`, and the assumed `Default`s of `Arg`, `ArgGroup`,
`PossibleValue` and `Str` (written by hand now, and verified with the same contracts). Everything else of STEP2 is still there. Added:

| added | what is assumed | why it cannot be proved | why believable |
|---|---|---|---|
| std's `OsStr`, `OsString`, `io::Error`, `Path`, `PathBuf` | opaque types (nothing is assumed) | platform types without a model in vstd | – |
| `OsStr::new`, `to_owned`, `is_empty`; `OsString::as_os_str`, `deref`, `From<String>`; `PathBuf: From<OsString>` (no promise); `OsStr::to_string_lossy` (no promise); `Vec<u8>: From<String>` | which platform string results (uninterpreted `spec_os_str_new`, `spec_os_string_contents`); the UTF-8 bytes | std functions without a contract in vstd | std's documentation; mostly just names for results |
| `axiom_os_str_new_text`, `axiom_os_str_eq`, `axiom_os_str_eq_str` | equal texts give equal platform strings; `==` compares platform strings | as above | std: `OsStr`'s `PartialEq` compares the bytes |
| `axiom_infallible_uninhabited` | `Infallible` has no values | Verus has no fact about empty enums | it has no variants |
| `Vec::retain` | keeps, in order, the elements that `f` accepts | no contract in vstd | std's documentation |
| `str`: `to_lowercase` (a function of the text), `to_ascii_lowercase`, `eq_ignore_ascii_case`, `trim`, `trim_end`, `replace`, `find`, `repeat`; `String::insert_str` (at 0); `char`'s `to_string`; the trait `Pattern` with the text a `char`/`&str` pattern stands for | the documented result, on the characters | no contracts in vstd | std's documentation; tested in `verus_fixed/repro/std_assumptions/` |
| `i64::saturating_add`, `saturating_sub` | the documented result | vstd has only the unsigned ones | tested |
| `env::var_os` | no promise | reads the environment | – |
| `AsRef` for `str`, `OsStr`, `Box<T>`, `&T` (5 `assume_external_impl`) | what `as_ref` returns | std's impls, without contracts | std's one-line bodies |
| `anstyle::Style::bold`, `underline`, `fg_color`; `anstyle`'s color types (their real fields) | the result depends only on the arguments (uninterpreted names) | external crate | `const fn`s without state |
| `AnyValue`, `AnyValueId` (opaque); `AnyValue::new`, `downcast_ref`, `downcast_into`, `type_id`, `AnyValueId::of` (`external_body`); `axiom_any_get` | a value can be read back exactly as the type it was stored as; `downcast_into` gives it or a clone | `Arc<dyn Any>` and `TypeId` are not supported | std's `Any`; the bodies are the original ones, a few lines each |
| `Extensions::get`, `set`, `remove` (`external_body`), `default`; `axiom_ext_empty` | a map with at most one value per type | keyed by `TypeId`, values `Arc<dyn Any>` | as above |
| `Escape::to_cow` (`external_body`) | no promise | `format!("{:?}", ..)` | – |
| `suggestions::did_you_mean` | no promise | floating-point similarity, sorting | – |
| `==` of `AnyValueId`, order of `ValueSource` (3 `assume_external_impl`) | equality of the ids; the order of the variants | a handwritten `eq` over `TypeId`; derived `Ord` is ignored | `eq` compares the ids; the derive orders the variants as declared |
| declared traits: `core::fmt::Write` (an appending writer only appends), `Any`, `std::error::Error`; clap's `AnyValueParser`, `TypedValueParser` (both declared in `builder/value_parser.rs`), `Extension`, `ErrorFormatter`, `ValueEnum`, `FromArgMatches`, `Args`, `Subcommand` | that the traits exist, with their methods' types; no promise, except what `write_fmt` does for a writer that states its own behaviour | verified code is generic over them | – |

**Unchanged from STEP2** (justified there): `RangeInclusive::start`/`end`, `bool::then_some`, `Vec: Extend`
(now also: exactly the items, for a lawful iterator), `Option::as_deref`, `get_or_insert_with`,
`anstyle::Style::new`, the opaque `Extensions`, `Deferred`, `anstyle::Style`; `ValueRange: From<Range>` and
`From<RangeInclusive>`; the derived `Default` of `AppFlags` and
`MKeyMap` (both crate-internal).

**Exclusions** (not assumptions; the code is simply not verified): `external_derive` on types whose
derived impls Verus rejects or cannot check (`Command`, `MatchedArg`, `ArgMatches`, `ArgMatcher`, `Error`,
`MatchesError`, the ranged value parsers, ...). Verified code that calls such a `clone` learns nothing
about the result.

Beyond this, the verification relies on Verus, the Rust compiler, and vstd's own specifications of std.

**Optional features.** Only the two configurations above were verified. With `env`, `unstable-ext` or `string` Verus rejects the
crate, as it did for STEP2: with `env` one lemma fails (`Arg::lemma_clone`), with `unstable-ext` the trait `ArgExt` is not declared,
and with `string` `Inner` is an enum that the specifications do not cover. Contracts behind these features (such as `Arg::env`)
are therefore not checked. Normal builds with each of the three compile.

## Not verified

Every public function that is not verified, with the reason (default features). Machine-readable:
`verus_fixed/repro/api_status/status-default.tsv` and `status-std.tsv`; the reasons come from
`verus_fixed/repro/api_status/reasons.tsv`.

**Functions that the human spec covers and that are outside Verus here** were tried again. 36 (std)
remain, and the human reference has them as `external_body` too, so nobody has proved them:
`Arg::get_possible_values`; `Command`: `From<&Command>`,
`_build_recursive`, `_build_self`, `build`, `debug_assert`, `error`, `get_arg_conflicts_with`,
`long_help_exists_`, `_panic_on_missing_help`, `_render_version`, `render_version`, `render_long_version`,
`write_version_err`; `Extensions::update`; `StringValueParser::parse`; `ValueParser::clone`; `Error::format`;
`write_help`; `ArgMatcher`: `fill_in_global_values`, `propagate_globals`,
`start_custom_arg`, `start_occurrence_of_external`; `ArgMatches`: `get_many`, `get_occurrences`, `get_raw`,
`get_raw_occurrences`, `indices_of`, `remove_many`, `remove_occurrences`; `Parser`: `help_err`,
`verify_num_args`, `version_err`; the validator's `gather_arg_direct_conflicts`,
`gather_group_direct_conflicts`, `get_possible_values_cli`. The reasons for the crate-internal ones are the
same as below (rendering, trait objects, `Flatten`, recursion through unverified
iterators); each has a comment at the function.

**Left as they are on purpose.** For three groups `code_change_detection/UNVERIFIED_PUBLIC.md` has a workaround
that was not applied, because each would enlarge the trusted base:

- **`ValueParser::clone`.** `AnyValueParser::clone_any` returns a `Box<dyn AnyValueParser>`, and Verus rejects a
  trait whose methods mention its own trait object. The way around it is a new `external_body` helper that calls
  `clone_any`. The promise "the clone is a parser of the same kind" would then rest on that helper: the trust would
  move, not disappear.
- **`ArgMatches`' functions that return several values** (13): `get_many`, `get_occurrences`, `get_raw`,
  `get_raw_occurrences`, `indices_of`, `remove_many`, `remove_occurrences`, and the `try_` forms of all but
  `indices_of`. They return this crate's iterator types. Those are built from `Map` with a function pointer, which
  Verus does not support, or from `Flatten` and `Cloned`, which have no contract in vstd. The types would have to be declared opaque, with
  assumed constructors. Even then only "some exactly if the id was recorded" could be proved, not which values the iterator gives.
- **`parse_ref` (and `parse`) of the built-in parsers**: `bool`, `String`, the falsey, boolish and non-empty ones, the ranged
  numbers and `PossibleValuesParser`. They would need three or four new assumed contracts for std (`OsStr::to_str`,
  `OsString::into_string`, `str::parse`) and for the usage text that goes into the error.

None of them is assumed to do anything: Verus does not check them, and no verified function relies on a promise about them.

**builder/arg.rs**

- `Arg::get_possible_values`: collects the `Box<dyn Iterator>` that `ValueParser::possible_values` returns: a trait object without a contract.
- `Display for Arg`: `fmt`, `Debug for Arg`: `fmt`: std formatting: `core::fmt::Formatter` is not modelled by vstd.

**builder/command.rs**

- `Clone for Command`: `clone`: derived Clone of a recursive type (`subcommands: Vec<Command>`): Verus rejects it as possibly non-terminating, so it is excluded with `external_derive(Clone)`.
- `Debug for Command`: `fmt`: derived Debug of a recursive type (`subcommands: Vec<Command>`): excluded with `external_derive(Debug)` like Clone; it is also std formatting.
- `Command::defer`: takes a function pointer `fn(Command) -> Command`: Verus does not support function-pointer types (stored as the opaque `Deferred`).
- `Command::debug_assert`, `Command::build`: run the whole build process (`_build_self`): it calls the deferred function pointer, recurses over the subcommands and runs `debug_asserts`.
- `Command::error`: renders the usage and formats the error (`Error::format`).
- `Command::get_matches`, `Command::get_matches_mut`, `Command::try_get_matches`, `Command::get_matches_from`, `Command::try_get_matches_from`, `Command::try_get_matches_from_mut`: the parser: `std::env::args_os`, `clap_lex`, `dyn` value parsers; the first ones print and exit the process on an error.
- `Command::print_help`, `Command::print_long_help`, `Command::render_help`, `Command::render_long_help`, `Command::render_version`, `Command::render_long_version`, `Command::render_usage`: help, usage and version rendering: templates, text wrapping, formatting, output.
- `Command::get_arg_conflicts_with`: recursion over the subcommands and `Chain`/`flat_map` (in `get_global_arg_conflicts_with`), without contracts in vstd; it panics for a conflict with an unknown id.
- `From for Command`: `from`: `From<&Command>` clones, and `Command`'s Clone is excluded (recursive type, see `clone`).
- `Display for Command`: `fmt`: std formatting: `core::fmt::Formatter` is not modelled by vstd.

**builder/os_str.rs**

- `PartialOrd for OsStr`: `partial_cmp`, `Hash for OsStr`: `hash`, `Ord for OsStr`: `cmp`: derived Hash/Ord/PartialOrd: Verus ignores these derives, and vstd specifies neither string ordering nor hashing (`ValueSource`'s order is assumed in trusted.rs, because verified code compares sources).
- `Default for OsStr`: `default`: derived Default: Verus ignores this derive, and no verified code calls it.
- `From for std::path::PathBuf`: `from`: `PathBuf` is opaque (only its conversion from `OsString` is declared, without promises): there is nothing to state about the result.
- `Debug for OsStr`: `fmt`: std formatting: `core::fmt::Formatter` is not modelled by vstd.
- `AsRef for OsStr`: `as_ref`: `AsRef<Path>` (`Path::new`: `Path` is opaque) and, for `Str`, `AsRef<std::ffi::OsStr>`: not attempted (`(**self).as_ref()` could be verified like `OsStr: AsRef<std::ffi::OsStr>`).

**builder/possible_value.rs**

- `PossibleValue::get_name_and_aliases`: returns `iter::once(..).chain(..)`: `Chain` has no contract in vstd (`matches`, its only caller here, is verified with a loop instead).

**builder/range.rs**

- `Hash for ValueRange`: `hash`: derived Hash/Ord/PartialOrd: Verus ignores these derives, and vstd specifies neither string ordering nor hashing (`ValueSource`'s order is assumed in trusted.rs, because verified code compares sources).
- `Display for ValueRange`: `fmt`, `Debug for ValueRange`: `fmt`: std formatting: `core::fmt::Formatter` is not modelled by vstd.

**builder/resettable.rs**

- `PartialOrd for Resettable`: `partial_cmp`, `Hash for Resettable`: `hash`, `Ord for Resettable`: `cmp`: derived Hash/Ord/PartialOrd: Verus ignores these derives, and vstd specifies neither string ordering nor hashing (`ValueSource`'s order is assumed in trusted.rs, because verified code compares sources).

**builder/str.rs**

- `Ord for Str`: `cmp`, `PartialOrd for Str`: `partial_cmp`, `Hash for Str`: `hash`: derived Hash/Ord/PartialOrd: Verus ignores these derives, and vstd specifies neither string ordering nor hashing (`ValueSource`'s order is assumed in trusted.rs, because verified code compares sources).
- `From for std::path::PathBuf`: `from`: `PathBuf` is opaque (only its conversion from `OsString` is declared, without promises): there is nothing to state about the result.
- `Display for Str`: `fmt`, `Debug for Str`: `fmt`: std formatting: `core::fmt::Formatter` is not modelled by vstd.
- `AsRef for Str`: `as_ref`: `AsRef<Path>` (`Path::new`: `Path` is opaque) and, for `Str`, `AsRef<std::ffi::OsStr>`: not attempted (`(**self).as_ref()` could be verified like `OsStr: AsRef<std::ffi::OsStr>`).

**builder/styled_str.rs**

- `Ord for StyledStr`: `cmp`, `PartialOrd for StyledStr`: `partial_cmp`: derived Hash/Ord/PartialOrd: Verus ignores these derives, and vstd specifies neither string ordering nor hashing (`ValueSource`'s order is assumed in trusted.rs, because verified code compares sources).
- `From for StyledStr`: `from`: `From<Cow<'static, str>>`: vstd does not model `Cow`.
- `Display for StyledStr`: `fmt`: std formatting: `core::fmt::Formatter` is not modelled by vstd.

**builder/value_hint.rs**

- `Hash for ValueHint`: `hash`: derived Hash/Ord/PartialOrd: Verus ignores these derives, and vstd specifies neither string ordering nor hashing (`ValueSource`'s order is assumed in trusted.rs, because verified code compares sources).

**builder/value_parser.rs**

- `ValueParser::possible_values`, `TypedValueParser for EnumValueParser`: `possible_values`, `TypedValueParser for PossibleValuesParser`: `possible_values`, `TypedValueParser for BoolValueParser`: `possible_values`, `TypedValueParser for FalseyValueParser`: `possible_values`, `TypedValueParser for BoolishValueParser`: `possible_values`, `TypedValueParser for MapValueParser`: `possible_values`, `TypedValueParser for TryMapValueParser`: `possible_values`: returns a `Box<dyn Iterator>`: a trait object without a contract.
- `Debug for ValueParser`: `fmt`, `Debug for EnumValueParser`: `fmt`, `Debug for RangedI64ValueParser`: `fmt`, `Debug for RangedU64ValueParser`: `fmt`, `Debug for TryMapValueParser`: `fmt`: std formatting: `core::fmt::Formatter` is not modelled by vstd.
- `Clone for ValueParser`: `clone`: `AnyValueParser::clone_any` returns a `Box<dyn AnyValueParser>`: Verus rejects a trait whose methods mention its own trait object (cyclic).
- `TypedValueParser::parse_ref`, `TypedValueParser::parse_ref_`, `TypedValueParser::parse`, `TypedValueParser::parse_`, `TypedValueParser::possible_values`, `TypedValueParser::map`, `TypedValueParser::try_map`: a trait that users implement: no specification is imposed on them.
- `TypedValueParser for F`: `parse_ref`, `TypedValueParser for StringValueParser`: `parse_ref`, `TypedValueParser for StringValueParser`: `parse`, `TypedValueParser for EnumValueParser`: `parse_ref`, `TypedValueParser for PossibleValuesParser`: `parse_ref`, `TypedValueParser for PossibleValuesParser`: `parse`, `TypedValueParser for RangedI64ValueParser`: `parse_ref`, `TypedValueParser for RangedU64ValueParser`: `parse_ref`, `TypedValueParser for BoolValueParser`: `parse_ref`, `TypedValueParser for FalseyValueParser`: `parse_ref`, `TypedValueParser for BoolishValueParser`: `parse_ref`, `TypedValueParser for NonEmptyStringValueParser`: `parse_ref`, `TypedValueParser for MapValueParser`: `parse_ref`, `TypedValueParser for MapValueParser`: `parse`, `TypedValueParser for TryMapValueParser`: `parse_ref`, `TypedValueParser for UnknownArgumentValueParser`: `parse_ref`, `TypedValueParser for UnknownArgumentValueParser`: `parse_ref_`: parsing: `OsStr::to_str`, `str::parse`, errors with rendered usage (`Usage`, `ToString`), or a user's closure or parser.
- `Clone for EnumValueParser`: `clone`, `Default for EnumValueParser`: `default`, `Clone for RangedI64ValueParser`: `clone`, `Clone for RangedU64ValueParser`: `clone`, `Clone for TryMapValueParser`: `clone`: derived for a type that is generic over a user's type or closure, or holds `Bound`s (vstd specifies neither): excluded from verification.
- `EnumValueParser::new`: the type is a `PhantomData` over a user's `ValueEnum`; not attempted: its other methods are all outside.
- `ValueParserFactory for Box`: `value_parser`, `ValueParserFactory for std::num::Saturating`: `value_parser`, `ValueParserFactory for std::num::Wrapping`: `value_parser`, `ValueParserFactory for std::sync::Arc`: `value_parser`: `Box`/`Arc`/`Wrapping`/`Saturating` map the inner type's parser through a function pointer (`MapValueParser<_, fn(T) -> Self>`): Verus does not support function-pointer types.

**derive.rs**

- `Parser::parse`, `Parser::try_parse`, `Parser::parse_from`, `Parser::try_parse_from`, `Parser::update_from`, `Parser::try_update_from`, `CommandFactory::command`, `CommandFactory::command_for_update`, `FromArgMatches::from_arg_matches`, `FromArgMatches::from_arg_matches_mut`, `FromArgMatches::update_from_arg_matches`, `FromArgMatches::update_from_arg_matches_mut`, `Args::group_id`, `Args::augment_args`, `Args::augment_args_for_update`, `Subcommand::augment_subcommands`, `Subcommand::augment_subcommands_for_update`, `Subcommand::has_subcommand`, `ValueEnum::value_variants`, `ValueEnum::from_str`, `ValueEnum::to_possible_value`: a trait that the derive macros implement for user types: required methods have no body, provided methods parse the command line or exit the process.
- `Parser for Box`: `parse`, `Parser for Box`: `try_parse`, `Parser for Box`: `parse_from`, `Parser for Box`: `try_parse_from`, `CommandFactory for Box`: `command`, `CommandFactory for Box`: `command_for_update`, `FromArgMatches for Box`: `from_arg_matches`, `FromArgMatches for Box`: `from_arg_matches_mut`, `FromArgMatches for Box`: `update_from_arg_matches`, `FromArgMatches for Box`: `update_from_arg_matches_mut`, `Args for Box`: `augment_args`, `Args for Box`: `augment_args_for_update`, `Subcommand for Box`: `augment_subcommands`, `Subcommand for Box`: `augment_subcommands_for_update`, `Subcommand for Box`: `has_subcommand`: forwards to the wrapped type's trait method (implemented by users, no contract).

**error/context.rs**

- `Hash for ContextKind`: `hash` (default features only): derived Hash/Ord/PartialOrd: Verus ignores these derives, and vstd specifies neither string ordering nor hashing (`ValueSource`'s order is assumed in trusted.rs, because verified code compares sources).
- `Display for ContextKind`: `fmt` (default features only), `Display for ContextValue`: `fmt` (default features only): std formatting: `core::fmt::Formatter` is not modelled by vstd.

**error/format.rs**

- `ErrorFormatter::format_error`, `ErrorFormatter for KindFormatter`: `format_error`, `ErrorFormatter for RichFormatter`: `format_error` (default features only): formats the message: styles, `write!`, suggestions; the trait method takes an `Error<Self>`, which Verus rejects as a cycle (the functions it calls to write the context are verified).

**error/kind.rs**

- `Hash for ErrorKind`: `hash`: derived Hash/Ord/PartialOrd: Verus ignores these derives, and vstd specifies neither string ordering nor hashing (`ValueSource`'s order is assumed in trusted.rs, because verified code compares sources).
- `Display for ErrorKind`: `fmt`: std formatting: `core::fmt::Formatter` is not modelled by vstd.

**error/mod.rs**

- `Error::format`: builds the command and renders its usage (`Command::_build_self`, `render_usage_`).
- `Error::context` (default features only): an iterator over `FlatMap::iter`, whose type implements `Iterator` in this crate without a contract.
- `Error::exit`, `Error::print`, `Error::render`: printing and rendering (`exit` ends the process); `render` calls the formatter, whose trait method takes an `Error<Self>` (Verus rejects the cycle).
- `Debug for Error`: `fmt`, `Display for Error`: `fmt`: std formatting: `core::fmt::Formatter` is not modelled by vstd.
- `Error for Error`: `source`: returns the source as `&dyn std::error::Error`: a trait object.

**parser/error.rs**

- `Display for MatchesError`: `fmt`: std formatting: `core::fmt::Formatter` is not modelled by vstd.

**parser/matches/arg_matches.rs**

- `Default for ArgMatches`: `default`: derived Default: Verus ignores this derive, and no verified code calls it.
- `ArgMatches::get_many`, `ArgMatches::get_occurrences`, `ArgMatches::get_raw`, `ArgMatches::get_raw_occurrences`, `ArgMatches::remove_many`, `ArgMatches::remove_occurrences`, `ArgMatches::ids`, `ArgMatches::indices_of`, `ArgMatches::try_get_many`, `ArgMatches::try_get_occurrences`, `ArgMatches::try_get_raw`, `ArgMatches::try_get_raw_occurrences`, `ArgMatches::try_remove_many`, `ArgMatches::try_remove_occurrences`: returns one of this crate's iterator types over `Flatten`, `Cloned` or `Map` with a function pointer, without contracts in vstd.
- `Clone for IdsRef`: `clone`, `Iterator for IdsRef`: `next`, `Iterator for IdsRef`: `size_hint`, `DoubleEndedIterator for IdsRef`: `next_back`, `Clone for Indices`: `clone`, `Iterator for Indices`: `next`, `Iterator for Indices`: `size_hint`, `DoubleEndedIterator for Indices`: `next_back`, `Default for Indices`: `default`: not attempted: iterators that only `ids` and `indices_of` create, which are outside too; `Cloned`, `size_hint` and `next_back` have no contract in vstd.
- `Debug for IdsRef`: `fmt`, `Debug for Values`: `fmt`, `Debug for ValuesRef`: `fmt`, `Debug for RawValues`: `fmt`, `Debug for Indices`: `fmt`: std formatting: `core::fmt::Formatter` is not modelled by vstd.
- `Clone for Values`: `clone`, `Iterator for Values`: `next`, `Iterator for Values`: `size_hint`, `DoubleEndedIterator for Values`: `next_back`, `Default for Values`: `default`, `Clone for ValuesRef`: `clone`, `Iterator for ValuesRef`: `next`, `Iterator for ValuesRef`: `size_hint`, `DoubleEndedIterator for ValuesRef`: `next_back`, `Default for ValuesRef`: `default`, `Clone for RawValues`: `clone`, `Iterator for RawValues`: `next`, `Iterator for RawValues`: `size_hint`, `DoubleEndedIterator for RawValues`: `next_back`, `Default for RawValues`: `default`: an iterator type over `Map<Flatten<..>, fn(..) -> ..>`: Verus does not support function-pointer types.

**parser/matches/value_source.rs**

- `PartialOrd for ValueSource`: `partial_cmp`, `Ord for ValueSource`: `cmp`: derived Hash/Ord/PartialOrd: Verus ignores these derives, and vstd specifies neither string ordering nor hashing (`ValueSource`'s order is assumed in trusted.rs, because verified code compares sources).

**util/color.rs**

- `Default for ColorChoice`: `default`: derived Default: Verus ignores this derive, and no verified code calls it.
- `ColorChoice::possible_values`: not attempted: `filter_map` over `ValueEnum::value_variants`, a trait users implement (no contract).
- `Display for ColorChoice`: `fmt`: std formatting: `core::fmt::Formatter` is not modelled by vstd.
- `FromStr for ColorChoice`: `from_str`: a loop over `value_variants` (no contract, see `possible_values`) and `format!` for the error.

**util/id.rs**

- `Hash for Id`: `hash`, `PartialOrd for Id`: `partial_cmp`, `Ord for Id`: `cmp`: derived Hash/Ord/PartialOrd: Verus ignores these derives, and vstd specifies neither string ordering nor hashing (`ValueSource`'s order is assumed in trusted.rs, because verified code compares sources).
- `Display for Id`: `fmt`, `Debug for Id`: `fmt`: std formatting: `core::fmt::Formatter` is not modelled by vstd.

## Reproducing

Set up the workspaces as in `README.md` ("How to reproduce"), with the folder of the Verus release on the `PATH`.
All commands start in the top folder of this repository.

```sh
# verification, both configurations
(cd target/clap-fixed && cargo verus focus -p clap_builder --no-default-features --features std)
(cd target/clap-fixed && cargo verus focus -p clap_builder)
(cd target/clap-fixed && cargo verus focus -p clap_builder -- --no-cheating)   # fails: see "Trusted base"

# comparison with the human specification, both configurations
python3 claude_human_spec_comparison/compare_specs.py target/clap-fixed/clap_builder verus_human_written_spec \
    --features std --report target/spec_comparison_std.md
python3 claude_human_spec_comparison/compare_specs.py target/clap-fixed/clap_builder verus_human_written_spec \
    --report target/spec_comparison_default.md

# tests, both configurations
(cd target/clap-fixed && cargo test -p clap_builder --no-default-features --features std)
(cd target/clap-fixed && cargo test -p clap_builder)

# code-change detection (check mode; exits 0, all entries approved by Daphne Keyu Zhu)
python3 code_change_detection/detect_changes.py target/clap-v4.6.10-orig/clap_builder target/clap-fixed/clap_builder \
    --config "--no-default-features --features std" --config= --report target/changes_report.md

# the programs of verus_fixed/repro/, which the setup copies to target/clap-fixed/repro/
cd target/clap-fixed/repro
(cd difftest && cargo run --release && cargo run --release -- --default-config)   # differential test
review_checks/run.sh                # restructured functions against the original
api_status/run.sh                   # per-function status of the public API
(cd spec_client && cargo verus focus)
(cd spec_client && RUSTFLAGS="--cfg spec_client_negative" cargo verus focus)   # its checks must fail
(cd issues && cargo test && cargo test --release)                 # issue reproducers, counterexamples
(cd std_assumptions && cargo test)                                # assumed std contracts
```

### Result of a run from this repository

On 2026-12-24 the setup and the commands above were run on a copy of this repository, with a fresh clone of clap's tag `v4.6.10`, for
both configurations. Every result is the one given in "Versions and results":

| check | std | default features |
|---|---|---|
| `cargo verus focus`, `verus_fixed/` | 989 verified, 0 errors | 1032 verified, 0 errors |
| `cargo verus focus`, `verus/` (step 2) | 521 verified, 0 errors | 533 verified, 0 errors |
| `--no-cheating` | not run this time | rejects the 18 documented items |
| `compare_specs.py` | exit status 0; same report as in `claude_human_spec_comparison/` | the same |
| `cargo test -p clap_builder` | 415 pass, 0 fail, 3 ignored | 429 pass, 0 fail, 3 ignored |
| differential test | 191,588 observations, identical | 191,588 observations, identical |

`detect_changes.py` (both configurations at once): 0 unreviewed, 0 stale, exit status 0. The other programs in `verus_fixed/repro/` pass as
well. For `verus/`, only the verification was run, not its tests or `verus/repro/`.

## Running log

### Second version (`verus_fixed/`)

- Setup: copy of `verus/`; the original cloned from the GitHub tag. `compare_specs.py` had to be
  adapted before it could compare anything (its header says how).
- `OsStr`, then `ValueParser`, `Error`, `ArgMatches` turned from opaque types or code outside Verus into verified types.
  What made it possible: vstd's iterator model (`iter_lemmas.rs`: what `map`, `filter`, `extend`, `collect`
  give), contracts on closures, `Box<dyn Trait>` fields (Verus accepts them; only calls through them have
  no contract), local `static`s.
- `AnyValue` is the one new trusted core: everything typed in `ArgMatches` rests on five small functions.
- The comparison drove the rest; what it found is in `verus_fixed/AMENDMENTS.md`.
- `verus_fixed/repro/spec_client/` caught that contracts naming crate-private types cannot be used from another crate.
- Workarounds from `code_change_detection/UNVERIFIED_PUBLIC.md`: the assumed `Default`s became handwritten, verified
  impls; `get_opts`, `args`, `subcommands`, `mut_args`, `mut_subcommands`, `PossibleValuesParser: From` and the
  comparisons with std's strings are verified. The first contract of `args` verified but was too weak for a caller
  (it left the counter and the contents of the new entries open); `verus_fixed/repro/spec_client/` showed it. What was left
  alone, and why: "Not verified".
- Nested argument groups: `unroll_args_in_group` (crate-internal) does not terminate on a cycle of
  groups in a release build; debug builds reject nested groups, so this is recorded as a test
  (`verus_fixed/repro/issues/tests/group_cycle.rs`), and as an observation in `ISSUES.md`.

### First version (STEP2), unchanged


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
