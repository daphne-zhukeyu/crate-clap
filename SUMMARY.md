# Summary: verifying clap_builder with Verus

For Prof. Yao. Every number is copied from a file in this repository (listed at the end). "Not recorded" means that no file here
states it. "Claude ⇒ gold" asks whether Claude's contract gives everything the human ("gold") contract asks for.

## 1. Overview

The crate is `clap_builder` 4.6.10, the implementation behind the Rust command-line parser `clap`. Following the 9-step workflow, a human wrote
a reference specification (step 1), Claude specified and verified the crate (step 2) and amended the result against the human
specification (step 3); the code changes were reviewed (step 4), and the specifications were compared (steps 6, 7 and 9).
Step 5 was not needed, because the review approved every change; nothing is recorded for step 8. In the final version, Verus reports 989 (std) and 1032 (default features) verified items with 0 errors; 568 of 776 and 582 of
795 public functions are verified, and command-line parsing and help rendering are not.

## 2. Setup

| | |
|---|---|
| Verus, vstd | 0.2026.12.06.d8ac11a; 0.0.0-2026-12-06-0432 |
| Rust | 1.100.1 for Verus; 1.98.1 for normal builds and tests |
| configurations | "std": `--no-default-features --features std`; "default": default features |
| step 2 | Claude Opus 5.5; effort *max* for the main part, *medium* for the setup and the last part |
| step 3 | Claude Opus 5.6; effort *medium* |
| human specification | functions per tier: not recorded (tiers appear only in some source comments). Number of functions it covers: not recorded. Functions compared: section 4 |

## 3. Results

Where a cell has two values, they are std / default.

| | step 2 (`verus/`) | step 3 (`verus_fixed/`) |
|---|---|---|
| Verus items verified | 521 / 533, 0 errors | 989 / 1032, 0 errors |
| public functions verified | 388 of 776 / 398 of 795 | 568 of 776 / 582 of 795 |
| – with a specification | 321 / 324 | 495 / 502 |
| – absence of errors only | 67 / 74 | 73 / 80 |
| public functions trusted | 7 / 7 | 2 / 2 |
| public functions not verified | 381 / 390 | 206 / 211 |
| trusted: assumed contracts | total not recorded (listed by name) | 38 |
| trusted: external types | 5, all opaque | 14: 10 opaque, 4 with their real fields |
| trusted: external traits | not recorded | 13 |
| trusted: axioms | not recorded | 9 |
| trusted: `external_body` functions | not recorded | 9 |
| trusted: `assume_external_impl` | not recorded | 8 |
| trusted items that claim something / nothing | not recorded | not recorded as totals; the opaque types assume nothing |
| `--no-cheating` | rejects 5 items (the opaque types), then stops | rejects 18 items (10 opaque types, 8 `assume_external_impl`), then stops |
| unit tests + doctests passing | 73 + 342 / 83 + 346 | 73 + 342 / 83 + 346 |
| differential test | 191,588 observations per configuration, all identical | 191,588 observations per configuration, all identical |
| `detect_changes` findings | 8 changed, 7 added, 56 trust markers | 127 changed, 30 added, 19 removed, 204 trust markers |

`--no-cheating` stops before it reaches the assumed contracts. A probe crate shows that it rejects those too.

## 4. Human specification and Claude's

**Totals** (functions). Every noted case has a written explanation.

| configuration | direction | proved | noted: needs a precondition | noted: not proved | failing without a note | not comparable |
|---|---|---|---|---|---|---|
| std | Claude ⇒ gold | 644 | 33 | 10 | 0 | 42 |
| std | gold ⇒ Claude | 493 | – | – | 188 | 48 |
| default | Claude ⇒ gold | 666 | 39 | 11 | 0 | 43 |
| default | gold ⇒ Claude | 475 | – | – | 235 | 49 |

All functions without a result in either direction (42 / 43) are outside Verus in `verus_fixed/`. Of the 235 gold ⇒ Claude failures
with default features, 73 are extra promises by Claude, 132 the same promise in another model, 25 only an invariant that the human specification does
not have, and 5 cases where the solver gave up or a precondition is in other terms.

**What the human specification caught.** `spec_diff` attributes 387 specification items and 552 added clauses to the kind *gap*. The kind
*precondition* (a precondition that rejected valid calls) has 0. Examples; step 2 verified without any of these:

- The view of `Arg` left out the extension map, which holds the value hint. "Nothing else changes" therefore said nothing about it.
- `Arg::default_value` and `value_name` said that something is stored, not what.
- Functions that take an iterator (`Arg::default_values`, `Command::aliases`) said only that the old entries stay, not what is added.
- `Command::get_bin_name_fallback` left the result open when no binary name is set.
- `ArgMatches`, `Error` and `ValueParser` had no verified contract at all.

**Where the evidence points against the human specification.** `spec_diff` counts 22 items as *reference-defect*, which covers both groups. The
reproducers run against the original 4.6.10.

| functions | human clause | finding | reproducer |
|---|---|---|---|
| `Arg: From<&Arg>` | the copy equals the original | false for a custom value parser whose `Clone` returns a different value | `arg_clone.rs` |
| `ArgMatches::remove_one`, `AnyValue::downcast_into`, `unwrap_downcast_into`, `Extensions::remove` | exactly the stored value | a shared value is cloned | `shared_values.rs` (`Extensions::remove`: none of its own) |
| `Styles::default` | the plain style | false with the `color` feature | `styles_default.rs` |
| `short_aliases` and similar | no precondition | `-` panics in a debug build | `preconditions.rs` |
| `Command::mut_arg`, `mut_group`, `mut_subcommand` | the closure accepts some match | it is called on the first match | `preconditions.rs` |
| `Command::args`, `subcommands` | no precondition | the display-order counter can overflow | `display_order.rs` |

GAPS.md has the other cases. It gives evidence and leaves the decision to the human. It has no "Human review decisions" section, so **the human
decisions for step 7 are not recorded**.

**Known gaps in Claude's specification.** For `Arg::aliases`, `Arg::visible_aliases`, `Command::aliases`, `Command::visible_aliases` and
`Arg::requires_all`, the human clause looks true for every iterator. Claude's contract gives it only for iterators that follow
vstd's laws, because vstd ties the items of `Map` to its closure only then. A loop in place of `map` might close the gap. It is untested, and it would change
executable code. For `Arg: From<&Arg>`, the contents of six lists are not specified, because Verus has no contract for
the `Clone` of a tuple.

## 5. Code changes

All 380 entries are approved by the human reviewer, Daphne Keyu Zhu: 127 changed, 30 added, 19 removed, 204 trust markers. The kinds
of change to code:

- `Command::deferred` holds its function pointer in a private newtype, `Deferred`. This is the one change of a type.
- Closures get parameter and result types.
- Intermediate values are named before use.
- `filter_map` → `filter` + `map`; `map(..).copied()` → `map`.
- `for` over a caller's iterator → `while let Some(x) = items.next()`.
- `Flatten`, `Chain`, `sum` and `any` over them → loops; new private `MatchedArg::into_first`.
- `or_else`, `unwrap_or_else` and similar combinators → `match` or `if let`.
- `Bound::cloned` and `RangeBounds::contains` written out as private functions.
- Derived `Default` → the same code by hand, for `Arg`, `ArgGroup`, `ArgFlags`, `Id`, `PossibleValue`, `Str`, `StyledStr`, `ValueHint`.
- Derived `Clone` → by hand, for the private `Inner` of `Str` and `OsStr`.
- `MKeyMap::mut_args`: `mem::take` → `mem::swap` with an empty `Vec`; `drain(..)` → `into_iter()`.
- `From<I> for PossibleValuesParser`: `I::Item` in place of the type parameter `T`.
- `FlatMap::extend_unchecked`: a named type parameter in place of `impl Trait`.
- `ValueHint::from_str`: `match` on string literals → comparisons.
- `Escape::needs_escaping`: `contains(char::is_whitespace)` → `chars().any(..)`.
- `ArgAction::default_value_parser`: the `value_parser!(u8)` macro → the call it resolves to.
- `ValueParser::type_id`: a call through `dyn` → a `match` with each parser's type.
- `PathBufValueParser::parse`: `ToString::to_string` as a function value → a closure.
- `MKeyMap::get`, `ArgMatches::get_subcommand`, `Command::mut_group`: comparisons one reference further in.
- `Command::unroll_args_in_group`: calls `find_group` in place of the same code inline.
- No effect on behaviour: split `impl` blocks, the `vstd` import and dependency, and attributes and modules that only Verus uses.

## 6. Issues found in clap

ISSUES.md does not label its entries. The labels below are a reading of its text.

| issue | label | reproducer |
|---|---|---|
| 1. `ValueRange::new(0..0)` and `new(..0)` do not panic in debug builds, though the documentation says that empty ranges do | doc mismatch | `value_range.rs` |
| 2. `Debug` for `Arg` omits `required_if_eq_all` and `required_unless_present_all` | bug (minor, diagnostic output only) | `arg_debug.rs` |
| 3. After `Command::next_display_order(usize::MAX)`, the next argument or subcommand overflows: a panic in debug builds, order 0 in release builds | bug | `display_order.rs` |
| Observation, not counted as an issue: a cycle of argument groups makes parsing loop forever in a release build; debug builds reject it | intended (unsupported definition) | `group_cycle.rs` |

A debug panic for `ArgAction::Count` with `num_args`: not recorded in ISSUES.md or any other report here.

## 7. Limitations

- **Coverage.** Parsing, `Command::build`, help, usage and error rendering, and the iterators over matches are not verified.
  Contracts of `ArgMatches` assume a consistent value, which the unverified parser builds. Termination is not proved for 16 functions.
- **Optional features.** Verus rejects the crate with `env`, `unstable-ext` or `string`, so contracts behind them are not checked.
- **Modified scripts**, changed by Claude, whose work they check (details in SCRIPT_CHANGES.md):
  - `compare_specs.py`: reads attribute contracts, runs `cargo verus`, matches trait impls by their arguments, splits the obligations for the
    solver, and adds the markers `@given`, `@hide` and `@rlimit`. The original compared nothing on this crate.
  - `spec_diff.py`: reads attribute contracts. The original found 5 changed specification items instead of 381.
  - `detect_changes.py`: unchanged.
- **Verus limits and workarounds.**
  - Function pointers: the opaque newtype `Deferred`.
  - Platform strings: clap's `OsStr` was opaque in step 2 and is verified in step 3; std's `OsStr` is opaque.
  - Derived `Default`: ignored by Verus, so written by hand for eight types; assumed for `AppFlags` and `MKeyMap`.
  - Derived `Clone`: no exact contract for `Inner`, so written by hand; excluded for `Command`, which is recursive.
  - `dyn Any`: `external_body` functions on `AnyValue` and `Extensions`.
- **Not rerun in the final layout:** `--no-cheating` for std, and step 2's tests and `verus/repro/`. The rest was rerun with the same results.

## 8. Open questions for discussion

1. Should the three issues, and the endless loop on group cycles, be reported to clap? Whether any has been reported: not recorded.
2. How should the script changes be presented, given that Claude modified the tools that check its own work? Do they need an independent review?
3. How should a publication frame the result: the verified crate, the workflow, or what the human specification caught? How should it state the
   unverified part and the trusted base?
4. Which side is right in each case of GAPS.md, section 2 (step 7)? In particular, is a `debug_assert!` a precondition?
5. Should the gap for `aliases` and similar functions be closed at the cost of another code change?
6. Should `env`, `unstable-ext` and `string` be verified too?

The project's "For the human" list is not in this repository, so its open items are not recorded here.

## Sources

- `README.md`: model and effort, trusted base by kind (step 3)
- `VERIFICATION.md`: versions, step 3 results, code changes, limitations, the rerun in the final layout
- `verus/VERIFICATION.md`: step 2 results and trusted base
- `GAPS.md`: comparison totals, groups of failures, evidence
- `spec_amendment_diff/amendment_summary.md`: value kinds, examples, reference-defect cases
- `code_change_detection/changes_report.md`: entries by category, approvals
- `ISSUES.md`: issues
- `SCRIPT_CHANGES.md`: script changes

Read without taking a number from them: `verus_fixed/AMENDMENTS.md`, `verus/ISSUES.md`, `code_change_detection/approved_changes.json`.
