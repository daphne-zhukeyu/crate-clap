# What the human-written specification contributed

The summary of [`amendment_notes.json`](amendment_notes.json); the clause-by-clause diff is in
[`spec_diff_report.md`](spec_diff_report.md).

Original: STEP2 (`verus/`), Claude's first verified version. Amended: `verus_fixed/`. Reference: the human-written
specification (`verus_human_written_spec/`), which was not assumed to be right.

### Counts

Specification items: 381 changed, 259 added, 6 removed. Clauses: 763 added, 27 removed.

| kind | items (in the specification + outside it) | added clauses |
|---|---|---|
| gap | 387 + 40 | 552 |
| precondition | 0 + 0 | 0 |
| restatement | 2 + 0 | 2 |
| bridge | 144 + 0 | 0 |
| proof | 72 + 616 | 142 |
| trust | 65 + 76 | 45 |
| reference-defect | 22 + 0 | 22 |
| doc | 0 + 35 | 0 |

An item can have several kinds. How the kinds were given:

- **gap**: the function has a human contract, and STEP2 did not give this clause. Preconditions that came with a new contract count here if the human asks for them too. 292 of these functions were outside Verus in STEP2, 3 were verified without a contract, and 36 had a weaker one.
- **proof**: contracts, lemmas and attributes that the proofs need. It includes contracts of functions without a human one, and preconditions that only state an invariant (`spec_wf()`, `spec_consistent(id)`, "the count fits in `usize`").
- **bridge**: the spec functions that the contracts are written with.
- **trust**: assumed contracts of std, `anstyle` and `dyn Any` code. `VERIFICATION.md` ("Trusted base") justifies each.
- **precondition**: none. No precondition of STEP2 was weakened, and none was added to a function that already had a contract.

The script does not count two forms of contract as clauses. 62 trait-method contracts are given through vstd's `..SpecImpl` traits (46 of them promise something, such as `==` on `OsStr` or `|` on the flag sets; the others only state that nothing is promised there). Two constants have a contract (`TRUE_LITERALS`, `FALSE_LITERALS`).

### The most important gaps that the human specification exposed

Each of these passed verification in STEP2: a contract that is too weak still verifies.

1. **`ArgView` left out the extension map of `Arg`** (`ext`, which holds the value hint; also the fields of the feature `env`). So "nothing else changes" in the builder functions said nothing about it. `CommandView` left its opaque part open: `Command::new` did not say that a new command has no extensions and is not built.
2. **Stored values were not described.** `Arg::default_value`, `default_missing_value`, `value_name` and `default_value_if` said that something is stored, not what.
3. **Functions that add entries from an iterator** (`Arg::aliases`, `requires_all`, `Command::aliases`, ...) only said that the old entries stay. The human contract also gives the flag or predicate of every added entry. They now give it for a lawful iterator, and also say which entries are added, which the human contract does not.
4. **Results were left open in the default case**: `Command::get_bin_name_fallback` without a binary name, `Arg::is_takes_value_set` without `num_args`, `Arg::get_help_heading`, `Arg::raw`.
5. **Whole areas had no verified contract**: `ArgMatches` and `ArgMatcher`, `Error` and its context, `FlatMap`, `FlatSet`, `ChildGraph`, `ValueParser`, the text functions of `StyledStr`, `Styles`, and the conversions and comparisons of `OsStr`.

### Every reference-defect case

Clauses where this specification deviates from the human one on purpose. `claude_human_spec_comparison/GAPS.md` has the evidence, what speaks for the human side, and the decision on each case.

| functions | the human clause | here | reproducer against 4.6.10 |
|---|---|---|---|
| `Arg: From<&Arg>` | the copy equals the original | all fields but the parser, `ext` and six lists | `arg_clone.rs` |
| `AnyValue::downcast_into`, `unwrap_downcast_into`, `ArgMatches::remove_one`, `Extensions::remove` | exactly the stored value | the value or a clone of it | `shared_values.rs` |
| `Styles::default` | `plain()` | `spec_styled()`; differs with `color` | `styles_default.rs` |
| `Arg::(visible_)short_aliases`, `Command::(visible_)short_flag_aliases` | no precondition | the iterator does not yield `-` | `preconditions.rs` |
| `Command::mut_arg`, `mut_group`, `mut_subcommand` | the closure accepts some match | it accepts the first match | `preconditions.rs` |
| `Command::args`, `subcommands` | no precondition (its comment says so) | the numbers given to the new entries fit in `usize` | `display_order.rs` |
| `Command::mut_args`, `mut_subcommands`, `MKeyMap::mut_args` | no precondition | the closure can be called on every element | `preconditions.rs` |
| `FlatSet::retain`, `sort_by_key` | no precondition | the closure can be called on the elements | none (crate-private) |
| `ArgMatcher::start_custom_group` | no precondition | the id has no recorded value type (`debug_assert_eq!`) | none (crate-private) |
| `Error::remove` | the kind is gone afterwards | the first entry of the kind is removed | none (no public way to repeat a kind) |

The reproducers are in `verus_fixed/repro/issues/tests/`.

### What was removed from the STEP2 specification

Nothing was lost. Every removed clause was replaced by one that implies it:

| function | removed | replaced by |
|---|---|---|
| `Arg::raw` | 4 clauses on `num_vals` | the exact `num_vals`, which implies all four |
| `Arg::default_value_if`, `default_value_if_os` | "a default is stored exactly if one is given" | the same, and which value |
| `Arg::get_help_heading` | `None` if no heading is set | the exact result |
| `Arg::is_takes_value_set` | the result if `num_vals` is set | the exact result, also if it is not |
| `ArgGroup::is_multiple` | the view is unchanged | the value is unchanged |
| `Command::new`, `Command::default` | the default view, except `hidden` | the default view, with `hidden` |
| `Command::arg_internal` | 2 clauses on the help heading | the exact help heading |
| `Command::get_usage_name_fallback` (both variants), `get_bin_name_fallback` | the result if the name is set | the exact result |
| `Command::get_name_and_visible_aliases` | not empty; the first is the name | the exact list |
| `Option<&'static str>: IntoResettable<OsStr>` | `spec_from_str(s@)` | `spec_from_str(s)`: the argument is the `&str`, not its characters. That equal texts give equal values now rests on `axiom_os_str_new_text`; STEP2 assumed it too |
| assumed `OsStr: From<&'static str>`, and `spec_from_str` in `trusted.rs` | trusted contract and uninterpreted function | the function is verified; `spec_from_str` is defined on the real type |
| assumed `Default` of `Arg`, `ArgGroup`, `PossibleValue`, `Str` | trusted contracts of the derived impls | the impls are written by hand and verified with the same contracts |

### Limits

- Contracts behind the features `env` and `unstable-ext` (`Arg::env`, `env_os`, `hide_env`, `hide_env_values`, `get_env`, `is_hide_env_set`, `is_hide_env_values_set`, `Arg::add`) are listed as gaps but are **not checked**. Neither configuration enables them, and Verus rejects the crate with `env`, `unstable-ext` or `string` (STEP2 too). With `env` one lemma fails (`Arg::lemma_clone`). Normal builds with these features compile.
- `spec_diff.py` was adapted to read `#[verus_spec(..)]` attributes. The original is `spec_diff.upstream.py`; it finds 5 changed items instead of 381.
- Impl blocks of one name are paired by position, so blocks that were split or moved can appear as added, removed or changed.
