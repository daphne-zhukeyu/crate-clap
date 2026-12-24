# Gaps between the two specifications

Evidence for judging the comparison of the verified crate (`clap_builder`, "Claude") with the human-written
specification (`verus_human_written_spec/`, "gold"). "What the evidence points to" does not decide who is right;
the "Decision" of each case in section 2 says what was settled for `verus_fixed/`.

Sources: `spec_comparison_std.md` and `spec_comparison_default.md` (one report per configuration, full clauses),
`spec_proofs.rs` (bridging proofs, notes, modelling choices). The script was adapted to this crate; the original
is `compare_specs.upstream.py`, and the changes are listed at the top of `compare_specs.py`.

## 1. Totals

Functions, by configuration and direction. Every function that is not plainly proved in the direction
Claude ⇒ gold has a note, so "failing without a note" is 0.

| configuration | direction | proved | noted: needs a precondition | noted: not proved | failing without a note | not comparable |
|---|---|---|---|---|---|---|
| std only | Claude ⇒ gold | 644 | 33 | 10 | 0 | 42 |
| std only | gold ⇒ Claude | 493 | – | – | 188 | 48 |
| default features | Claude ⇒ gold | 666 | 39 | 11 | 0 | 43 |
| default features | gold ⇒ Claude | 475 | – | – | 235 | 49 |

Results on contracts that are trusted here (marked "contract trusted" in the reports, for example
`AnyValue::downcast_ref`) compare an assumption of mine with the human clause. They say nothing about the code.

### Not comparable

**Outside Verus in the verified crate.** All functions without a result in either direction have this reason
(42 std, 43 default). No pair failed because the signatures differ or an obligation did not compile. The human
contracts of these functions are therefore not checked against anything:

`gather_arg_direct_conflicts`, `gather_group_direct_conflicts`, `get_possible_values_cli`, `wrap`, `write_help`, `AnyValueId::From<ref_A>::from`, `AnyValueId::PartialEq::eq`, `Arg::get_possible_values`, `ArgMatcher::fill_in_global_values`, `ArgMatcher::propagate_globals`, `ArgMatcher::start_custom_arg`, `ArgMatcher::start_occurrence_of_external`, `ArgMatches::get_many`, `ArgMatches::get_occurrences`, `ArgMatches::get_raw`, `ArgMatches::get_raw_occurrences`, `ArgMatches::indices_of`, `ArgMatches::remove_many`, `ArgMatches::remove_occurrences`, `Command::_build_recursive`, `Command::_build_self`, `Command::_panic_on_missing_help`, `Command::_render_version`, `Command::build`, `Command::debug_assert`, `Command::error`, `Command::get_arg_conflicts_with`, `Command::long_help_exists_`, `Command::render_long_version`, `Command::render_version`, `Command::write_version_err`, `Command::From<ref>::from`, `Error::format`, `Extensions::update`, `MatchedArg::PartialEq::eq`, `Parser::help_err`, `Parser::verify_num_args`, `Parser::version_err`, `Str::AsRef<ffi_OsStr>::as_ref`, `StringValueParser::TypedValueParser::parse`, `ValueParser::Clone::clone`, `ValueRange::From<RangeInclusive_usize>::from`, `ValueRange::From<Range_usize>::from`.

Only with default features: `wrap`. Only with std: none. Reasons per function: `code_change_detection/UNVERIFIED_PUBLIC.md` and `VERIFICATION.md` ("Not verified").

**Compared in one direction only.** `Id::From<ref_ref_str>::from`, `OsStr::AsRef<ffi_OsStr>::as_ref`, `OsStr::From<ref_ref_ffi_OsStr>::from`, `OsStr::From<ref_ref_str>::from`, `Str::AsRef<str>::as_ref`, `Str::From<ref_ref_str>::from`: Claude ⇒ gold is proved. The script
does not find my contract for the other direction. It is given through a `..SpecImpl` whose trait or lifetime form the script does not match.
By hand: each contract on both sides has the form `ret == <expression>` with no precondition, so the proved
direction already shows that the two expressions are equal, and the other direction follows. No tool has checked that step.

The reports also list `..SpecImpl`s without a verified function behind them (std's own impls, derived or
unverified comparisons). They are not in the totals.

## 2. Claude ⇒ gold: every obligation that is only noted

50 functions with default features; the same ones with std, except where a function is missing there or is proved (section 2.3).
The quotes are the `@note`s in `spec_proofs.rs`. Reproducers run against the untouched 4.6.10 (`cd verus_fixed/repro/issues && cargo test`).

### 2.1 Value parser and pair lists of a cloned argument

Functions: `Arg::From<ref>::from`

- **What the evidence points to:** evidence that the human clause is false for one field; true but unprovable for others.
- **The human spec asks:** Every field of the copy equals the original's (`r@ == a@`).
- **Claude's contract gives:** Every field equal except `value_parser`, `ext` and six lists of pairs; for those, only that the parser is present or absent alike, and that the lists have the same lengths.
- **Reproducer:** `verus_fixed/repro/issues/tests/arg_clone.rs`: `from_ref_can_change_the_value_parser` passes.
- **To weigh:** The counterexample needs a user type whose `Clone` does not return an equal value. If the human spec means "for well-behaved `Clone`s", its clause would need that condition. For the six lists and `ext`, my contract is weaker than what the code does.
- **Decision:** Claude's contract is kept. It leaves out `value_parser`, where the human clause is false, and states only the lengths of the six lists, because Verus has no contract for the `Clone` of a tuple.

> (`claude_implies_gold__Arg__From_ref__from`) Gold promises "every field the same" (`r@ == a@`); its body is `external_body`. That is false for `value_parser`: `ValueParser::clone` calls `clone_any` on a custom parser (builder/value_parser.rs), which runs the user's `Clone`. Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/arg_clone.rs (`Arg::from(&arg)` parses "value" to a different result than `arg`). For the lists of pairs (`aliases`, `requires`, `r_ifs`, `r_ifs_all`, `short_aliases`, `default_vals_ifs`) the claim is true but cannot be proved: Verus has no contract for the `Clone` of a tuple and rejects an assumed one ("does not support this builtin impl"). The verified contract states that every other field is the same, and the lengths of these lists.

### 2.2 Values taken out of a shared `Arc`

Functions: `AnyValue::downcast_into`, `unwrap_downcast_into`, `ArgMatches::remove_one`, `Extensions::remove`

- **What the evidence points to:** evidence that the human clause is false.
- **The human spec asks:** The result is exactly the stored value.
- **Claude's contract gives:** The result is the stored value, or a `cloned` one. For `remove_one`, also the preconditions `spec_wf()` and `spec_consistent(id)`.
- **Reproducer:** `verus_fixed/repro/issues/tests/shared_values.rs`: `remove_one_on_shared_matches_gives_a_clone` passes. It runs `remove_one`, and through it `downcast_into` and `unwrap_downcast_into`. `Extensions::remove` is crate-private and has no reproducer of its own: the argument is from the code.
- **To weigh:** Same reservation about user `Clone`s. My contracts of `AnyValue::downcast_into` and `Extensions::remove` are themselves trusted (`external_body`), so here two assumptions are compared; the reproducer supports mine.
- **Decision:** Claude's contracts are kept: the result is the stored value or a clone of it.

> (`claude_implies_gold__AnyValue__downcast_into`) Gold is wrong when the value is shared (gold's body is `external_body`). It promises the value that the `AnyValue` holds. The code is `Arc::try_unwrap(value).unwrap_or_else(|arc| (*arc).clone())` (util/any_value.rs, `downcast_into`): if another `Arc` to the value exists, the result is what the user's `Clone` returns. Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/shared_values.rs. The verified contract: the value, or a clone of it.

> (`claude_implies_gold__unwrap_downcast_into`) Gold is wrong when the value is shared, for the reason given for `AnyValue::downcast_into`, which this function calls.

> (`claude_implies_gold__ArgMatches__remove_one`) Two differences. (1) Gold is wrong when the matches were cloned: `ArgMatches::clone` shares the parsed values, so `remove_one` gives a clone of the first value, not the value. Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/shared_values.rs. The verified contract: the first value, or a clone of it. (2) Gold lacks the preconditions `spec_wf()` and `spec_consistent(id)`, for the reasons given for `ArgMatches::get_one`.

> (`claude_implies_gold__Extensions__remove`) Gold is wrong when the value is shared, for the reason given for `AnyValue::downcast_into`: cloning an `Extensions` (as cloning an `Arg` or `Command` does) shares its values.

### 2.3 `Styles::default` with the `color` feature

Functions: `Styles::Default::default`

- **What the evidence points to:** evidence that the human clause is false in one configuration.
- **The human spec asks:** `r@ == StylesView::plain()`.
- **Claude's contract gives:** `ret@ == Styles::spec_styled()`, which is `plain()` without `color`.
- **Reproducer:** `verus_fixed/repro/issues/tests/styles_default.rs` (added with this report): `default_is_styled_not_plain` passes with default features.
- **To weigh:** Proved in the std-only configuration, which is the one the human comment names.
- **Decision:** Claude's contract is kept, because it holds in both configurations.

> (`claude_implies_gold__Styles__Default__default`) Gold is wrong with the `color` feature. Its comment says "Spec for the verified configuration (no `color` feature)": it claims `plain()`, but `Styles::default()` is `Self::styled()`, whose `color` branch (builder/styling.rs, `styled`) makes headers bold and underlined, errors bold red, and so on; gold's own contract of `styled` says the same (`StylesView::spec_styled()`). The verified contract is `ret@ == Styles::spec_styled()` in both configurations, and without `color` (where that is `plain()`) this obligation is proved.

### 2.4 Flag of aliases and requirements added from an iterator

Functions: `Arg::aliases`, `Arg::visible_aliases`, `Command::aliases`, `Command::visible_aliases`, `Arg::requires_all`

- **What the evidence points to:** the human clause looks true; mine does not give it for every iterator.
- **The human spec asks:** Every added entry carries the constant the closure sets (`false`, `true` or `ArgPredicate::IsPresent`), for any `IntoIterator`.
- **Claude's contract gives:** The same, and also exactly which items are added and in what order, but only if the iterator follows vstd's iterator laws (`obeys_prophetic_iter_laws`). For other iterators: the old entries are kept and nothing else changes.
- **Reproducer:** None: no input is known on which the human clause fails, and by reading the code there is none (`Map` applies the closure to every item).
- **To weigh:** This is a real gap in my contract, not a defect of the human one. An untested idea for closing it: rewrite the body as a loop that pushes `(x.into(), false)`, so that the constant does not go through `Map`. That changes executable code, so it was not done.
- **Decision:** the human clause is accepted as right, and the gap in Claude's contracts stays open. Closing it would change executable code.

> (`claude_implies_gold__Arg__aliases`) Not provable. Gold (trusted there: `external_body`) says for every `IntoIterator` that the added entries carry the flag the closure sets. The body is `self.aliases.extend(iter.map(closure))`, and vstd ties the items of `Map` to the closure only if the inner iterator follows vstd's iterator laws (`map_postcondition`; `obeys_prophetic_iter_laws`), which nothing says of a caller's iterator. The verified contract has gold's other two clauses unconditionally, and for lawful iterators (all of std's that vstd describes) it is stronger than gold: exactly the converted items, in order.

> (`claude_implies_gold__Arg__visible_aliases`) Not provable, for the reason given for `Arg::aliases`.

> (`claude_implies_gold__Command__aliases`) Not provable, for the reason given for `Arg::aliases`.

> (`claude_implies_gold__Command__visible_aliases`) Not provable, for the reason given for `Arg::aliases`.

> (`claude_implies_gold__Arg__requires_all`) Not provable, for the reason given for `Arg::aliases` (here the closure pairs each id with `ArgPredicate::IsPresent`, and `requires_ifs` consumes the `Map`).

### 2.5 Dash as a short alias

Functions: `Arg::short_aliases`, `Arg::visible_short_aliases`, `Command::short_flag_aliases`, `Command::visible_short_flag_aliases`

- **What the evidence points to:** evidence that the human contract lacks a precondition.
- **The human spec asks:** The result for every iterator, without a precondition.
- **Claude's contract gives:** The same result and the exact list, if the iterator does not yield `-`.
- **Reproducer:** `verus_fixed/repro/issues/tests/preconditions.rs`: `dash_as_short_alias_panics` passes (debug builds).
- **To weigh:** A release build does not panic, and the human `ensures` then holds by reading the code. The question is whether a `debug_assert!` is a precondition.
- **Decision:** Claude's contracts are kept. The `debug_assert!` is treated as a precondition.

> (`claude_implies_gold__Arg__*short_aliases`) Gold lacks the precondition that the iterator does not yield `-`; with it everything is proved. The code has `debug_assert!(s != '-', "short alias name cannot be `-`")`, which panics in a debug build. Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/preconditions.rs.

> (`claude_implies_gold__Command__*short_flag_aliases`) Gold lacks the precondition that the iterator does not yield `-`, for the reason given for `Arg::short_aliases` (same `debug_assert!`, same reproducer).

### 2.6 Closure applied to the first match

Functions: `Command::mut_arg`, `Command::mut_group`, `Command::mut_subcommand`

- **What the evidence points to:** evidence that the human precondition is too weak.
- **The human spec asks:** `f` accepts *some* element with the given name.
- **Claude's contract gives:** `f` accepts the *first* element with that name.
- **Reproducer:** `verus_fixed/repro/issues/tests/preconditions.rs`: `mut_functions_use_the_first_match` passes.
- **To weigh:** It matters only with two elements of one name, which a debug build rejects later, when the command is built.
- **Decision:** Claude's precondition is kept: `f` must accept the first match.

> (`claude_implies_gold__Command__mut_*`) Gold's precondition is too weak; with the right one everything is proved. Gold asks that `f` accepts some element with the given name; the code passes the first one to `f`. With two elements of one name (possible until the command is built), `f` may accept the second and panic on the first. Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/preconditions.rs. (Gold's own `ensures` says "the first argument with that id".)

### 2.7 Typed getters

Functions: `ArgMatches::get_one`, `ArgMatches::get_flag`, `ArgMatches::get_count`

- **What the evidence points to:** the human contract lacks two invariants; no public way to break them is known.
- **The human spec asks:** The result, if the id is known and `spec_type_ok`.
- **Claude's contract gives:** The same result, if also `spec_wf()` and `spec_consistent(id)` hold.
- **Reproducer:** None for the two extra preconditions. `wrong_type_panics` in `verus_fixed/repro/issues/tests/preconditions.rs` shows the panic on a wrong type, which both specs exclude with `spec_type_ok`.
- **To weigh:** A caller of my contract must know both facts about an `ArgMatches` it gets. The parser is outside Verus, so no verified contract establishes them for parsed matches. This is a usability cost of my version. A type invariant on the human or on my side would hide it.
- **Decision:** Claude's contracts are kept, with `spec_wf()` and `spec_consistent(id)` as preconditions.

> (`claude_implies_gold__ArgMatches__get_one`) Gold lacks two preconditions; with them (`@given`) everything is proved. (1) `spec_wf()`: the ids and the matches are two lists of one length (`FlatMap`). The lists are private fields and every verified function keeps them in step, so no caller can break this; but it is an invariant, not a fact about the type, and on a map with more ids than values `FlatMap::get` indexes out of bounds (util/flat_map.rs, `get`: `&self.values[index]`). (2) `spec_consistent(id)`: a recorded type is the type of each of the values. Gold's `spec_type_ok` compares only the recorded type, but the code then downcasts the value with `expect` (`unwrap_downcast_ref`), which panics if they differ.

> (`claude_implies_gold__ArgMatches__get_flag`) Gold lacks the preconditions `spec_wf()` and `spec_consistent(id)`; with them everything is proved. Why they are needed: the note on `ArgMatches::get_one`.

> (`claude_implies_gold__ArgMatches__get_count`) Gold lacks the preconditions `spec_wf()` and `spec_consistent(id)`; with them everything is proved. Why they are needed: the note on `ArgMatches::get_one`.

### 2.8 Well-formedness of matches

Functions: `ArgMatches::get_arg`, `ArgMatches::index_of`, `ArgMatches::try_get_arg`, `ArgMatches::try_get_arg_t`, `ArgMatches::try_remove_arg_t`, `ArgMatches::value_source`, `ArgMatcher::add_index_to`, `ArgMatcher::add_val_to`, `ArgMatcher::check_explicit`, `ArgMatcher::get`, `ArgMatcher::get_mut`, `ArgMatcher::remove`

- **What the evidence points to:** the human contract lacks an invariant; callers cannot break it.
- **The human spec asks:** The result without a precondition on the two lists of `FlatMap`.
- **Claude's contract gives:** The same, if `spec_wf()`: as many ids as matches.
- **Reproducer:** None: the lists are private and kept in step, so the original cannot be driven into the bad state.
- **To weigh:** The human contract is true of every value the crate can build. The difference is where the invariant is stated.
- **Decision:** Claude's contracts are kept, with `spec_wf()` as a precondition. The human contract is not counted as wrong.

> (`claude_implies_gold__ArgMatches__*`) Gold lacks the precondition `spec_wf()` (the ids and the matches are lists of one length); with it everything is proved. No caller can break it (private fields, kept by every verified function), but on an ill-formed map `FlatMap::get` / `get_mut` / `remove` would index out of bounds (util/flat_map.rs), so a proof needs it.

> (`claude_implies_gold__ArgMatcher__*`) Gold lacks the precondition `spec_wf()` of the `ArgMatches` inside, for the reason given for `ArgMatches`; with it everything is proved.

### 2.9 Custom group that was recorded as an argument

Functions: `ArgMatcher::start_custom_group`

- **What the evidence points to:** the human contract lacks a precondition (read from the code).
- **The human spec asks:** The result without a precondition.
- **Claude's contract gives:** The same and more, if `spec_wf()` holds and the id has no recorded value type.
- **Reproducer:** None: the function is crate-private.
- **To weigh:** The panic is in a `debug_assert_eq!`. Whether a caller in the crate can trigger it was not examined.
- **Decision:** Claude's contract is kept, with both preconditions. The `debug_assert_eq!` is treated as a precondition.

> (`claude_implies_gold__ArgMatcher__start_custom_group`) Gold lacks two preconditions; with them everything is proved. (1) `spec_wf()`, see `ArgMatches`. (2) `id` was not recorded as an argument (with a value type) before. The code has `debug_assert_eq!(None, ma.type_id())` (parser/arg_matcher.rs, `start_custom_group`), which panics otherwise in a debug build. Gold's body is `external_body`, so nothing asked for either.

### 2.10 Context of an error

Functions: `Error::get`, `Error::insert`, `Error::insert_context_unchecked`, `Error::extend_context_unchecked`, `write_dynamic_context`

- **What the evidence points to:** the human contract lacks an invariant; callers cannot break it.
- **The human spec asks:** The result without a precondition.
- **Claude's contract gives:** The same, if `spec_wf()`: as many kinds as values.
- **Reproducer:** None, for the reason given for matches.
- **To weigh:** As for matches. Default features only (`error-context`).
- **Decision:** Claude's contracts are kept, with `spec_wf()` as a precondition, as for matches.

> (`claude_implies_gold__Error__*`) Gold lacks the precondition `spec_wf()`: the kinds and the values are lists of one length (see `ArgMatches`). With it everything is proved.

> (`claude_implies_gold__write_dynamic_context`) Gold lacks the precondition `error.spec_wf()`, for the reason given for `Error` (it calls `Error::get`); with it everything is proved.

### 2.11 Removing a kind that occurs twice

Functions: `Error::remove`

- **What the evidence points to:** the human clause fails on a list with a repeated kind; no public way to build one is known.
- **The human spec asks:** After the call the kind is gone.
- **Claude's contract gives:** Exactly the first entry of that kind is removed.
- **Reproducer:** None: only crate-private functions can add a kind twice, and no caller does.
- **To weigh:** With no repeated kind (checked with `@given`) mine gives everything the human asks for.
- **Decision:** Claude's contract is kept: only the first entry of that kind is removed.

> (`claude_implies_gold__Error__remove`) Gold lacks two preconditions; with them everything is proved. (1) `spec_wf()`: the kinds and the values are lists of one length (see `ArgMatches`). (2) No kind occurs twice. Gold says that the kind is gone afterwards. `insert_context_unchecked` and `extend_context_unchecked` push without a check (their doc: "Does not verify if `ContextKind` is already present"), and `FlatMap::remove` removes the first entry only (util/flat_map.rs), so a second one would then be found. Both functions are crate-private and no caller in clap_builder adds a kind twice; outside the crate `Error::remove` always meets (2).

### 2.12 Calls to a caller's closure on a set

Functions: `FlatSet::retain`, `FlatSet::sort_by_key`

- **What the evidence points to:** the human contract lacks a precondition (its body is `external_body`).
- **The human spec asks:** The result, for any closure.
- **Claude's contract gives:** The same, if the closure can be called on the elements; for sorting also a lawful order and a key function that gives equal keys for equal elements.
- **Reproducer:** None: `FlatSet` is crate-private.
- **To weigh:** The lawful-order and determinism conditions come from vstd's contract of `sort_by_key`. std itself promises that the elements are kept for any order, so the human clause may be true without them whenever the call returns.
- **Decision:** Claude's contracts are kept, with the preconditions on the closure and, for sorting, those of vstd's `sort_by_key`.

> (`claude_implies_gold__FlatSet__retain`) Gold lacks the precondition that `f` can be called on every element (gold's body is `external_body`, so nothing asked for it); with it everything is proved. Without it `f` may panic.

> (`claude_implies_gold__FlatSet__sort_by_key`) Gold lacks the preconditions of `slice::sort_by_key` (gold's body is `external_body`); with them everything is proved. `f` must be callable on every element, and vstd's contract, on which the verified one rests, asks for a lawful `Ord` and a key function that gives equal keys for equal elements. std: "May panic if the implementation of `Ord` for `K` does not implement a total order".

### 2.13 Number of values

Functions: `MatchedArg::num_vals`

- **What the evidence points to:** the human clause looks true; mine needs a bound that Verus cannot derive.
- **The human spec asks:** `r` is the number of values, always.
- **Claude's contract gives:** The same, if that number fits in `usize`.
- **Reproducer:** None: more than `usize::MAX` values do not fit in memory.
- **To weigh:** The precondition falls on the caller although it always holds.
- **Decision:** Claude's contract is kept, with the bound as a precondition. The human clause is not counted as wrong.

> (`claude_implies_gold__MatchedArg__num_vals`) Not provable without a precondition: the number of values must fit in `usize` (the sum overflows otherwise, which panics in a debug build). With it everything is proved. It always holds in practice, since a value takes more than one byte of memory, but Verus has no such fact about `Vec<Vec<T>>`.

### 2.14 Adding several entries at once

Functions: `Command::args`, `Command::subcommands`

- **What the evidence points to:** the human contract lacks a precondition, and its comment says so.
- **The human spec asks:** The result, for every iterator; the comment above it says that panics on display-order overflow are not stated.
- **Claude's contract gives:** The same result, which entries are added and how the counter moves, if the numbers given to the new entries fit in `usize`. For that, if the command numbers its entries, the iterator must follow vstd's laws.
- **Reproducer:** `verus_fixed/repro/issues/tests/display_order.rs`: `several_entries_overflow_too` passes (debug builds).
- **To weigh:** A release build wraps around instead. My precondition is stronger than the code needs in two ways: it counts positional arguments, which take no number, and it excludes iterators that vstd's model does not describe, even harmless ones. It falls on every verified caller of `args`.
- **Decision:** Claude's contracts are kept, with the precondition that the display-order numbers fit in `usize`, although it is stronger than the code needs.

> (`claude_implies_gold__Command__args`) Gold lacks the precondition that the numbers given to the new entries fit in `usize`; with it everything is proved. Gold's comment says so ("Panics on display-order overflow are not stated: they would have to quantify over the iterator"). Without it a debug build panics and a release build wraps around. Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/display_order.rs. How many items there are is known only for an iterator that follows vstd's laws, so the condition asks for those too, and a stronger one than needed: positional arguments take no number.

> (`claude_implies_gold__Command__subcommands`) Gold lacks the precondition that the numbers given to the new entries fit in `usize`; with it everything is proved. Gold's comment says so ("Panics on display-order overflow are not stated: they would have to quantify over the iterator"). Without it a debug build panics and a release build wraps around. Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/display_order.rs. How many items there are is known only for an iterator that follows vstd's laws, so the condition asks for those too.

### 2.15 Closure applied to every element

Functions: `Command::mut_args`, `Command::mut_subcommands`, `MKeyMap::mut_args`

- **What the evidence points to:** the human contract lacks a precondition (its body is `external_body`).
- **The human spec asks:** The number of elements stays, for any closure.
- **Claude's contract gives:** The same, and that each element is what `f` returned for the old one, if `f` can be called on every element.
- **Reproducer:** `verus_fixed/repro/issues/tests/preconditions.rs`: `mut_all_functions_call_the_closure_on_every_element` passes.
- **To weigh:** If a panic of the caller's own closure is not meant to be excluded by a contract, no precondition is needed. The precondition is about each element on its own; a closure whose behaviour depends on earlier calls cannot be described more exactly.
- **Decision:** Claude's contracts are kept: `f` must be callable on every element.

> (`claude_implies_gold__Command__mut_args`) Gold lacks the precondition that `f` can be called on every argument (gold's body is `external_body`, so nothing asked for it); with it everything is proved. Without it `f` may panic. Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/preconditions.rs.

> (`claude_implies_gold__Command__mut_subcommands`) Gold lacks the precondition that `f` can be called on every subcommand (gold's body is `external_body`, so nothing asked for it); with it everything is proved. Without it `f` may panic. Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/preconditions.rs.

> (`claude_implies_gold__MKeyMap__mut_args`) Gold lacks the precondition that `f` can be called on every argument (gold's body is `external_body`, so nothing asked for it); with it everything is proved. Without it `f` may panic. Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/preconditions.rs.

### 2.16 Comparing a `String` with an `OsStr`

Functions: `OsStr::PartialEq<String>::eq`, `String::PartialEq<OsStr>::eq`

- **What the evidence points to:** the same promise in other terms.
- **The human spec asks:** The platform string is `spec_os_str_new(string)`.
- **Claude's contract gives:** It is `spec_os_str_new(s)` for a `str` `s` with the text of the string.
- **Reproducer:** None: no difference in behaviour is claimed.
- **To weigh:** They agree if `OsStr::new` treats a `String` and a `str` of one text alike. std does. I did not add that as an axiom, so the step is stated as a condition; one more axiom would make both plainly proved.
- **Decision:** both contracts are accepted as the same promise. No axiom was added.

> (`claude_implies_gold__OsStr__PartialEq_String__eq`) The same promise in other words, not a missing one. Gold: the platform string is `spec_os_str_new` of the `String`. The verified contract: it is that of a `str` with the `String`'s text, which is what the code compares. The two agree if `OsStr::new` gives a `String` and a `str` of one text the same result, which std does (both are `s.as_ref()`), but neither spec assumes it for `String`. With that fact, and that some `str` has the `String`'s text (`as_str` gives one), everything is proved.

> (`claude_implies_gold__String__PartialEq_OsStr__eq`) The same promise in other words, not a missing one. Gold: the platform string is `spec_os_str_new` of the `String`. The verified contract: it is that of a `str` with the `String`'s text, which is what the code compares. The two agree if `OsStr::new` gives a `String` and a `str` of one text the same result, which std does (both are `s.as_ref()`), but neither spec assumes it for `String`. With that fact, and that some `str` has the `String`'s text (`as_str` gives one), everything is proved.

### Obligation by obligation

| function | std | default | clause that is not proved (default) | proved once this is added to the human precondition |
|---|---|---|---|---|
| `AnyValue::downcast_into` | UNPROVED | UNPROVED | `ensures: r matches Ok(v) ==> crate::verus_std_specs::spec_any_value_get::<T>(&self) == Some(v)` | – |
| `Arg::From<ref>::from` | UNPROVED | UNPROVED | `ensures: r@ == a@` | – |
| `Arg::aliases` | UNPROVED | UNPROVED | `ensures: forall\|i: int\| #![trigger r@.aliases[i]] self@.aliases.len() <= i < r@.aliases.len() ==> r@.aliases[i].1 == false` | – |
| `Arg::requires_all` | UNPROVED | UNPROVED | `ensures: forall\|i: int\| #![trigger r@.requires[i]] self@.requires.len() <= i < r@.requires.len() ==> r@.requires[i].0 == ArgPredicate::IsPresent` | – |
| `Arg::short_aliases` | needs a precondition | needs a precondition | `requires of the callee: crate::iter_lemmas::spec_yields_no_dash(names)` | `crate::iter_lemmas::spec_yields_no_dash(names)` |
| `Arg::visible_aliases` | UNPROVED | UNPROVED | `ensures: forall\|i: int\| #![trigger r@.aliases[i]] self@.aliases.len() <= i < r@.aliases.len() ==> r@.aliases[i].1 == true` | – |
| `Arg::visible_short_aliases` | needs a precondition | needs a precondition | `requires of the callee: crate::iter_lemmas::spec_yields_no_dash(names)` | `crate::iter_lemmas::spec_yields_no_dash(names)` |
| `ArgMatcher::add_index_to` | needs a precondition | needs a precondition | `requires of the callee: old(self).spec_matches().spec_wf()` | `old(slf).spec_matches().spec_wf()` |
| `ArgMatcher::add_val_to` | needs a precondition | needs a precondition | `requires of the callee: old(self).spec_matches().spec_wf()` | `old(slf).spec_matches().spec_wf()` |
| `ArgMatcher::check_explicit` | needs a precondition | needs a precondition | `requires of the callee: self.spec_matches().spec_wf()` | `slf.spec_matches().spec_wf()` |
| `ArgMatcher::get` | needs a precondition | needs a precondition | `requires of the callee: self.spec_matches().spec_wf()` | `slf.spec_matches().spec_wf()` |
| `ArgMatcher::get_mut` | needs a precondition | needs a precondition | `requires of the callee: old(self).spec_matches().spec_wf()` | `old(slf).spec_matches().spec_wf()` |
| `ArgMatcher::remove` | needs a precondition | needs a precondition | `requires of the callee: old(self).spec_matches().spec_wf()` | `old(slf).spec_matches().spec_wf()` |
| `ArgMatcher::start_custom_group` | needs a precondition | needs a precondition | `requires of the callee: old(self).spec_matches().spec_wf()` | `old(slf).spec_matches().spec_wf()'; 'old(slf).spec_matches().spec_match(id.spec_as_str()@) matches Some(m) ==> m.type_id is None` |
| `ArgMatches::get_arg` | needs a precondition | needs a precondition | `requires of the callee: self.spec_wf()` | `slf.spec_wf()` |
| `ArgMatches::get_count` | needs a precondition | needs a precondition | `requires of the callee: self.spec_wf()` | `slf.spec_wf()'; 'slf.spec_consistent(id@)` |
| `ArgMatches::get_flag` | needs a precondition | needs a precondition | `requires of the callee: self.spec_wf()` | `slf.spec_wf()'; 'slf.spec_consistent(id@)` |
| `ArgMatches::get_one` | needs a precondition | needs a precondition | `requires of the callee: self.spec_wf()` | `slf.spec_wf()'; 'slf.spec_consistent(id@)` |
| `ArgMatches::index_of` | needs a precondition | needs a precondition | `requires of the callee: self.spec_wf()` | `slf.spec_wf()` |
| `ArgMatches::remove_one` | UNPROVED | UNPROVED | `ensures: r matches Some(v) ==> spec_any_value_get::<T>(&old(self).spec_values(id@).flatten()[0]) == Some(v)`<br>`requires of the callee: old(self).spec_wf()` | – |
| `ArgMatches::try_get_arg` | needs a precondition | needs a precondition | `requires of the callee: self.spec_wf()` | `slf.spec_wf()` |
| `ArgMatches::try_get_arg_t` | needs a precondition | needs a precondition | `requires of the callee: self.spec_wf()` | `slf.spec_wf()` |
| `ArgMatches::try_remove_arg_t` | needs a precondition | needs a precondition | `requires of the callee: old(self).spec_wf()` | `old(slf).spec_wf()` |
| `ArgMatches::value_source` | needs a precondition | needs a precondition | `requires of the callee: self.spec_wf()` | `slf.spec_wf()` |
| `Command::aliases` | UNPROVED | UNPROVED | `ensures: forall\|i: int\| #![trigger r@.aliases[i]] self@.aliases.len() <= i < r@.aliases.len() ==> r@.aliases[i].1 == false` | – |
| `Command::args` | needs a precondition | needs a precondition | `requires of the callee: self@.current_disp_ord is Some ==> forall\|it: _\| #[trigger] call_ensures(IntoIterator::into_iter, (args,), it) ==> it.obeys_prophetic_iter_laws() && self@.current_disp_ord->0 + it.remaining().len() <= usize::MAX` | `slf@.current_disp_ord is Some ==> forall\|it: _\| #[trigger] call_ensures(IntoIterator::into_iter, (args,), it) ==> it.obeys_prophetic_iter_laws() && slf@.current_disp_ord->0 + it.remaining().len() <= usize::MAX` |
| `Command::mut_arg` | needs a precondition | needs a precondition | `function body check: resource limit (rlimit) exceeded; consider rerunning with '--profile' for more details` | `forall\|s: &str\| #[trigger] call_ensures(AsRef::<str>::as_ref, (&arg_id,), s) ==> exists\|i: int\| 0 <= i < slf@.args.len() && (#[trigger] slf@.args[i])@.id.spec_as_str()@ == s@ && (forall\|j: int\| 0 <= j < i ==> (#[trigger] slf@.args[j])@.id.spec_as_str()@ != s@) && f.requires((slf@.args[i],))` |
| `Command::mut_args` | needs a precondition | needs a precondition | `requires of the callee: forall\|i: int\| 0 <= i < self@.args.len() ==> f.requires((#[trigger] self@.args[i],))` | `forall\|i: int\| 0 <= i < slf@.args.len() ==> f.requires((#[trigger] slf@.args[i],))` |
| `Command::mut_group` | needs a precondition | needs a precondition | `requires of the callee: forall\|s: &str\| #[trigger] call_ensures(AsRef::<str>::as_ref, (&arg_id,), s) ==> exists\|i: int\| { &&& 0 <= i < self@.groups.len() &&& (#[trigger] self@.groups[i])@.id.spec_as_str()@ == s@ &&& forall\|j: int\| 0 <= j < i ==> (#[trigger] self@.groups[j])@.id.spec_as_str()@ != s@…` | `forall\|s: &str\| #[trigger] call_ensures(AsRef::<str>::as_ref, (&arg_id,), s) ==> exists\|i: int\| 0 <= i < slf@.groups.len() && (#[trigger] slf@.groups[i])@.id.spec_as_str()@ == s@ && (forall\|j: int\| 0 <= j < i ==> (#[trigger] slf@.groups[j])@.id.spec_as_str()@ != s@) && f.requires((slf@.groups[i],))` |
| `Command::mut_subcommand` | needs a precondition | needs a precondition | `requires of the callee: forall\|s: &str\| #[trigger] call_ensures(AsRef::<str>::as_ref, (&name,), s) ==> exists\|i: int\| { &&& 0 <= i < self@.subcommands.len() &&& (#[trigger] self@.subcommands[i])@.name.spec_as_str()@ == s@ &&& forall\|j: int\| 0 <= j < i ==> (#[trigger] self@.subcommands[j])@.name.spe…` | `forall\|s: &str\| #[trigger] call_ensures(AsRef::<str>::as_ref, (&name,), s) ==> exists\|i: int\| 0 <= i < slf@.subcommands.len() && (#[trigger] slf@.subcommands[i])@.name.spec_as_str()@ == s@ && (forall\|j: int\| 0 <= j < i ==> (#[trigger] slf@.subcommands[j])@.name.spec_as_str()@ != s@) && f.requires((slf@.subcommands[i],))` |
| `Command::mut_subcommands` | needs a precondition | needs a precondition | `requires of the callee: forall\|i: int\| 0 <= i < self@.subcommands.len() ==> f.requires((#[trigger] self@.subcommands[i],))` | `forall\|i: int\| 0 <= i < slf@.subcommands.len() ==> f.requires((#[trigger] slf@.subcommands[i],))` |
| `Command::short_flag_aliases` | needs a precondition | needs a precondition | `requires of the callee: crate::iter_lemmas::spec_yields_no_dash(names)` | `crate::iter_lemmas::spec_yields_no_dash(names)` |
| `Command::subcommands` | needs a precondition | needs a precondition | `requires of the callee: self@.current_disp_ord is Some ==> forall\|it: _\| #[trigger] call_ensures(IntoIterator::into_iter, (subcmds,), it) ==> it.obeys_prophetic_iter_laws() && self@.current_disp_ord->0 + it.remaining().len() <= usize::MAX` | `slf@.current_disp_ord is Some ==> forall\|it: _\| #[trigger] call_ensures(IntoIterator::into_iter, (subcmds,), it) ==> it.obeys_prophetic_iter_laws() && slf@.current_disp_ord->0 + it.remaining().len() <= usize::MAX` |
| `Command::visible_aliases` | UNPROVED | UNPROVED | `ensures: forall\|i: int\| #![trigger r@.aliases[i]] self@.aliases.len() <= i < r@.aliases.len() ==> r@.aliases[i].1 == true` | – |
| `Command::visible_short_flag_aliases` | needs a precondition | needs a precondition | `requires of the callee: crate::iter_lemmas::spec_yields_no_dash(names)` | `crate::iter_lemmas::spec_yields_no_dash(names)` |
| `Error::extend_context_unchecked` | absent | needs a precondition | `requires of the callee: self.spec_wf()` | `slf.spec_wf()` |
| `Error::get` | absent | needs a precondition | `requires of the callee: self.spec_wf()` | `slf.spec_wf()` |
| `Error::insert` | absent | needs a precondition | `requires of the callee: old(self).spec_wf()` | `old(slf).spec_wf()` |
| `Error::insert_context_unchecked` | absent | needs a precondition | `requires of the callee: self.spec_wf()` | `slf.spec_wf()` |
| `Error::remove` | absent | needs a precondition | `ensures: spec_error_context(final(self)) == spec_error_context(old(self)).remove(kind)`<br>`requires of the callee: old(self).spec_wf()` | `old(slf).spec_wf()'; 'forall\|i: int, j: int\| 0 <= i < j < old(slf).spec_context().len() ==> (#[trigger] old(slf).spec_context()[i]).0 != (#[trigger] old(slf).spec_context()[j]).0` |
| `Extensions::remove` | UNPROVED | UNPROVED | `ensures: r == spec_ext_get::<T>(*old(self))` | – |
| `FlatSet::retain` | needs a precondition | needs a precondition | `requires of the callee: forall\|x: &T\| #[trigger] call_requires(f, (x,))` | `forall\|x: &T\| #[trigger] call_requires(f, (x,))` |
| `FlatSet::sort_by_key` | needs a precondition | needs a precondition | `requires of the callee: forall\|i: int\| 0 <= i < old(self).spec_elems().len() ==> call_requires(f, (#[trigger] &old(self).spec_elems()[i],))` | `forall\|i: int\| 0 <= i < old(slf).spec_elems().len() ==> call_requires(f, (#[trigger] &old(slf).spec_elems()[i],))'; 'vstd::laws_cmp::obeys_cmp::<K>()'; 'vstd::std_specs::slice::key_fn_deterministic_on(f, old(slf).spec_elems())` |
| `MKeyMap::mut_args` | needs a precondition | needs a precondition | `requires of the callee: forall\|i: int\| 0 <= i < old(self).spec_args().len() ==> f.requires((#[trigger] old(self).spec_args()[i],))` | `forall\|i: int\| 0 <= i < old(slf).spec_args().len() ==> f.requires((#[trigger] old(slf).spec_args()[i],))` |
| `MatchedArg::num_vals` | needs a precondition | needs a precondition | `requires of the callee: self.spec_view().vals.flatten().len() <= usize::MAX` | `slf.spec_view().vals.flatten().len() <= usize::MAX` |
| `OsStr::PartialEq<String>::eq` | needs a precondition | needs a precondition | `ensures: PartialEqSpecImpl::eq_spec: { self@ == spec_os_str_new(other) }` | `(exists\|s: &str\| #[trigger] s@ == other@) && (forall\|s: &str\| #[trigger] s@ == other@ ==> gold_defs::spec_os_str_new(other) == gold_defs::spec_os_str_new(s))` |
| `String::PartialEq<OsStr>::eq` | needs a precondition | needs a precondition | `ensures: PartialEqSpecImpl::eq_spec: { spec_os_str_new(self) == other@ }` | `(exists\|s: &str\| #[trigger] s@ == slf@) && (forall\|s: &str\| #[trigger] s@ == slf@ ==> gold_defs::spec_os_str_new(slf) == gold_defs::spec_os_str_new(s))` |
| `Styles::Default::default` | proved | UNPROVED | `ensures: r@ == StylesView::plain()` | – |
| `unwrap_downcast_into` | UNPROVED | UNPROVED | `ensures: spec_any_value_get::<T>(&value) == Some(r)` | – |
| `write_dynamic_context` | absent | needs a precondition | `requires of the callee: error.spec_wf()` | `error.spec_wf()` |

## 3. gold ⇒ Claude: every failure, grouped

235 functions with default features. The 188 that fail with std are a subset; "default only" marks the others.

| group | functions |
|---|---|
| 3.2 Claude promises more | 73 |
| 3.3 the same promise in another model, not bridged | 132 |
| 3.4 only an invariant that the human spec does not have | 25 |
| 3.5 the solver gave up, or a precondition in other terms | 5 |

**The grouping comes from reading both contracts; no tool checked it.** Bridging proofs were written for the direction
Claude ⇒ gold only. A failure in this direction can therefore mean "the human contract says less" or "nobody has
proved that the two forms agree". Clauses are shortened; the reports have the full text.

### 3.1 Extra promises to look at first

My clauses are proved from the code, so an extra promise can be wrong only through a trusted assumption, the model, or a clause that does
not say what I think it says. These rest on an assumption about std, an external crate, or a trusted function. None is known to be wrong.

| function | what the extra promise rests on |
|---|---|
| `MatchedArg::check_explicit` | `axiom_os_str_eq` (platform strings are compared by content) |
| `ArgMatcher::check_explicit` | `axiom_os_str_eq`, through `MatchedArg::check_explicit` |
| `Command::find_subcommand` | `axiom_os_str_eq` and `axiom_os_str_eq_str`, through `aliases_to` |
| `Command::find_subcommand_mut` | as `find_subcommand` |
| `FlatSet::retain` | `Vec::retain`, assumed: keeps, in order, what `f` accepts |
| `FlatSet::sort_by_key` | vstd's contract of `slice::sort_by_key` |
| `MatchedArg::infer_type_id` | the opaque `AnyValueId` and its assumed equality |
| `Command::get_styles` | assumed `Extensions::get` and the uninterpreted `anstyle::Style` functions |
| `Arg::get_value_hint` | assumed `Extensions::get` |
| `Styles::Default::default` | uninterpreted `anstyle::Style` functions; contradicts the human clause with `color` (2.3) |
| `ArgMatches::try_get_arg_t` | the trusted `AnyValue` contracts (which type a value has) |
| `ArgMatches::try_remove_arg_t` | the trusted `AnyValue` contracts |

The text functions (`StyledStr::indent`, `replace_newline_var`, `trim_end`, `trim_start_lines`, `PossibleValue::matches`,
`ValueHint::from_str`) also rest on assumed std contracts, but there the human spec makes the same claim (3.3).
Those assumptions are tested against std in `verus_fixed/repro/std_assumptions/`; tests are not proofs.
The iterator clauses begin with "if the iterator follows vstd's laws" and say nothing about other iterators.

### 3.2 Claude promises more (73)

| function | what is extra | clauses the human contract does not give |
|---|---|---|
| `append_keys` | what is added for an argument that is not positional | `match arg@.index { // a positional argument gets one key, its position Some(p) => final(keys)@ == old(keys)@.push(Key { key: KeyType::Position(p), index }), // any other gets its flags, no position None => { &&& forall\|i: int\| old(keys)@.len() <= i < final(ke…` |
| `get_help_flag` | which flag is returned | `!(cmd@.settings.disable_help_flag \|\| cmd@.g_settings.disable_help_flag) ==> (ret matches Some(Cow::Borrowed(s)) && s@ == "--help"@)`<br>`ret matches Some(Cow::Borrowed(s)) ==> s@ == "--help"@ \|\| (s@ == "help"@ && cmd@.subcommands.len() > 0)` |
| `option_sort_key` (default only) | the second component of the key (the text) | `ret.1@ == (match (arg@.short, arg@.long) { (Some(c), _) => seq![ vstd::std_specs::char::to_ascii_lowercase(c), if vstd::std_specs::char::is_ascii_lowercase(c) { '0' } else { '1' }, ], (None, Some(l)) => l.spec_as_str()@, (None, None) => seq!['{'] + arg@.id.sp…` |
| `Arg::_build` | the other fields; default values that were set stay | `old(self)@.default_vals.len() > 0 ==> final(self)@.default_vals == old(self)@.default_vals`<br>`old(self)@.default_missing_vals.len() > 0 ==> final(self)@.default_missing_vals == old(self)@.default_missing_vals`<br>`final(self)@ == (ArgView { action: final(self)@.action, value_parser: final(self)@.value_parser, num_vals: final(self)@.num_vals, default_vals: final(self)@.default_vals, default_missing_vals: final(self)@.default_missing_vals, ..old(self)@ })` |
| `Arg::aliases` | which items are added or stored, for a lawful iterator | `exists\|it: _\| #[trigger] call_ensures(IntoIterator::into_iter, (names,), it) && (it.obeys_prophetic_iter_laws() ==> { &&& ret@.aliases.len() == self@.aliases.len() + it.remaining().len() &&& forall\|i: int\| #![trigger ret@.aliases[i]] self@.aliases.len() <= i …` |
| `Arg::default_missing_values` | which items are added or stored, for a lawful iterator | `exists\|it: _\| #[trigger] call_ensures(IntoIterator::into_iter, (vals,), it) && (it.obeys_prophetic_iter_laws() ==> { &&& ret@.default_missing_vals.len() == it.remaining().len() &&& forall\|i: int\| #![trigger ret@.default_missing_vals[i]] 0 <= i < ret@.default_…` |
| `Arg::default_missing_values_os` | which items are added or stored, for a lawful iterator | `exists\|it: _\| #[trigger] call_ensures(IntoIterator::into_iter, (vals,), it) && (it.obeys_prophetic_iter_laws() ==> { &&& ret@.default_missing_vals.len() == it.remaining().len() &&& forall\|i: int\| #![trigger ret@.default_missing_vals[i]] 0 <= i < ret@.default_…` |
| `Arg::default_values` | which items are added or stored, for a lawful iterator | `exists\|it: _\| #[trigger] call_ensures(IntoIterator::into_iter, (vals,), it) && (it.obeys_prophetic_iter_laws() ==> { &&& ret@.default_vals.len() == it.remaining().len() &&& forall\|i: int\| #![trigger ret@.default_vals[i]] 0 <= i < ret@.default_vals.len() ==> c…` |
| `Arg::default_values_if` | which id and predicate are stored | `call_ensures(Into::<Id>::into, (arg_id,), ret@.default_vals_ifs.last().0)`<br>`call_ensures(Into::<ArgPredicate>::into, (predicate,), ret@.default_vals_ifs.last().1)` |
| `Arg::default_values_os` | which items are added or stored, for a lawful iterator | `exists\|it: _\| #[trigger] call_ensures(IntoIterator::into_iter, (vals,), it) && (it.obeys_prophetic_iter_laws() ==> { &&& ret@.default_vals.len() == it.remaining().len() &&& forall\|i: int\| #![trigger ret@.default_vals[i]] 0 <= i < ret@.default_vals.len() ==> c…` |
| `Arg::get_value_hint` | the hint when none is set and the argument takes values | `match self@.spec_value_hint() { // an explicitly set hint wins Some(h) => ret == h, // otherwise there is one only for an argument that takes values, if they are paths None => ret is Unknown \|\| ret is AnyPath && (self@.num_vals matches Some(r) ==> r.spec_max(…` |
| `Arg::requires_all` | which items are added or stored, for a lawful iterator | `exists\|it: _\| #[trigger] call_ensures(IntoIterator::into_iter, (ids,), it) && (it.obeys_prophetic_iter_laws() ==> { &&& ret@.requires.len() == self@.requires.len() + it.remaining().len() &&& forall\|i: int\| #![trigger ret@.requires[i]] self@.requires.len() <= …` |
| `Arg::requires_ifs` | which items are added or stored, for a lawful iterator | `Arg::spec_requires_added(self@.requires, ifs, ret@.requires)` |
| `Arg::short_aliases` | which items are added or stored, for a lawful iterator | `exists\|it\| #[trigger] call_ensures(<_ as IntoIterator>::into_iter, (names,), it) && ret@.short_aliases == self@.short_aliases + IteratorSpec::remaining(&it).map_values(\|c: char\| (c, false))` |
| `Arg::value_names` | which items are added or stored, for a lawful iterator | `exists\|it: _\| #[trigger] call_ensures(IntoIterator::into_iter, (names,), it) && (it.obeys_prophetic_iter_laws() ==> { &&& ret@.val_names.len() == it.remaining().len() &&& forall\|i: int\| #![trigger ret@.val_names[i]] 0 <= i < ret@.val_names.len() ==> call_ensu…` |
| `Arg::visible_aliases` | which items are added or stored, for a lawful iterator | `exists\|it: _\| #[trigger] call_ensures(IntoIterator::into_iter, (names,), it) && (it.obeys_prophetic_iter_laws() ==> { &&& ret@.aliases.len() == self@.aliases.len() + it.remaining().len() &&& forall\|i: int\| #![trigger ret@.aliases[i]] self@.aliases.len() <= i …` |
| `Arg::visible_short_aliases` | which items are added or stored, for a lawful iterator | `exists\|it\| #[trigger] call_ensures(<_ as IntoIterator>::into_iter, (names,), it) && ret@.short_aliases == self@.short_aliases + IteratorSpec::remaining(&it).map_values(\|c: char\| (c, true))` |
| `ArgMatcher::add_index_to` | the rest of the record, and that other arguments are unchanged | `({ let m = old(self).spec_matches().spec_match(arg.spec_as_str()@).unwrap(); ArgMatcher::spec_recorded( old(self).spec_matches(), final(self).spec_matches(), arg.spec_as_str()@, MatchedArgView { indices: m.indices.push(idx), ..m }, ) })` |
| `ArgMatcher::add_val_to` | the whole record; the human contract says only that it is present | `({ let m = old(self).spec_matches().spec_match(arg.spec_as_str()@).unwrap(); ArgMatcher::spec_recorded( old(self).spec_matches(), final(self).spec_matches(), arg.spec_as_str()@, MatchedArgView { vals: m.vals.update(m.vals.len() - 1, m.vals.last().push(val)), …` |
| `ArgMatcher::check_explicit` | the result for `ArgPredicate::Equals` | `match self.spec_matches().spec_match(arg.spec_as_str()@) { None => !ret, Some(m) => { &&& ret ==> MatchedArg::spec_explicit(m) &&& MatchedArg::spec_explicit(m) ==> match predicate { ArgPredicate::IsPresent => ret, ArgPredicate::Equals(val) => m.ignore_case \|\|…` |
| `ArgMatcher::get` | which record is returned | `match ret { Some(m) => self.spec_matches().spec_match(arg.spec_as_str()@) == Some(m.spec_view()), None => self.spec_matches().spec_match(arg.spec_as_str()@) is None, }` |
| `ArgMatcher::get_mut` | which record is returned, and that others are unchanged | `final(self).spec_pending() == old(self).spec_pending()`<br>`match ret { Some(m) => { &&& old(self).spec_matches().spec_match(arg.spec_as_str()@) == Some((*m).spec_view()) &&& ArgMatcher::spec_recorded( old(self).spec_matches(), final(self).spec_matches(), arg.spec_as_str()@, (*final(m)).spec_view(), ) }, None => { &&&…` |
| `ArgMatcher::new` | which ids are known (and the invariant) | `ret.spec_matches().spec_wf()`<br>`forall\|id: Seq<char>\| #[trigger] ret.spec_matches().spec_match(id) is None`<br>`forall\|i: int\| 0 <= i < _cmd@.args.len() ==> ret.spec_matches().spec_known((#[trigger] _cmd@.args[i])@.id.spec_as_str()@)`<br>`forall\|i: int\| 0 <= i < _cmd@.groups.len() ==> ret.spec_matches().spec_known((#[trigger] _cmd@.groups[i])@.id.spec_as_str()@)`<br>`forall\|i: int\| 0 <= i < _cmd@.subcommands.len() ==> ret.spec_matches().spec_known_subcommand((#[trigger] _cmd@.subcommands[i])@.name.spec_as_str()@)` |
| `ArgMatcher::remove` | the subcommand is unchanged (and the invariant) | `final(self).spec_matches().spec_wf()`<br>`final(self).spec_matches().spec_subcommand() == old(self).spec_matches().spec_subcommand()` |
| `ArgMatcher::start_custom_group` | the whole record, and that others are unchanged | `ArgMatcher::spec_recorded( old(self).spec_matches(), final(self).spec_matches(), id.spec_as_str()@, ArgMatcher::spec_new_occurrence( match old(self).spec_matches().spec_match(id.spec_as_str()@) { Some(m) => m, None => MatchedArg::spec_empty(None, false), }, s…` |
| `ArgMatcher::start_trailing` | the index that is recorded | `final(self).spec_pending() == match old(self).spec_pending() { Some(p) if p.trailing_idx is None => Some(PendingArg { trailing_idx: Some(p.raw_vals@.len() as usize), ..p }), p => p, }` |
| `ArgMatcher::subcommand` | the arguments are unchanged (and the invariant) | `final(self).spec_matches().spec_wf() == old(self).spec_matches().spec_wf()`<br>`forall\|id: Seq<char>\| #[trigger] final(self).spec_matches().spec_match(id) == old(self).spec_matches().spec_match(id)` |
| `ArgMatcher::subcommand_name` | which name | `match ret { Some(name) => self.spec_matches().spec_subcommand() matches Some((n, _)) && name@ == n, None => self.spec_matches().spec_subcommand() is None, }` |
| `ArgMatches::get_arg` | which record is returned | `match ret { Some(m) => self.spec_match(arg@) == Some(m.spec_view()), None => self.spec_match(arg@) is None, }` |
| `ArgMatches::get_subcommand` | which matches are returned | `match ret { Some(sc) => self.spec_subcommand() == Some((name@, sc.matches)), None => self.spec_subcommand() is None \|\| self.spec_subcommand().unwrap().0 != name@, }` |
| `ArgMatches::remove_subcommand` | the rest of the matches is unchanged | `final(self).spec_same_matches(*old(self))` |
| `ArgMatches::try_get_arg` | which record is returned | `match ret { Ok(Some(m)) => self.spec_known(arg@) && self.spec_match(arg@) == Some(m.spec_view()), Ok(None) => self.spec_known(arg@) && self.spec_match(arg@) is None, Err(_) => !self.spec_known(arg@), }` |
| `ArgMatches::try_get_arg_t` | which record is returned | `match ret { Ok(Some(m)) => self.spec_known(arg@) && self.spec_match(arg@) == Some(m.spec_view()) && MatchedArg::spec_type_ok::<T>(m.spec_view()), Ok(None) => self.spec_known(arg@) && self.spec_match(arg@) is None, Err(_) => !self.spec_known(arg@) \|\| !self.spe…` |
| `ArgMatches::try_remove_arg_t` | which record is returned (and the invariant) | `final(self).spec_wf()`<br>`match ret { Ok(Some(m)) => old(self).spec_known(arg@) && old(self).spec_match(arg@) == Some(m.spec_view()) && MatchedArg::spec_type_ok::<T>(m.spec_view()), Ok(None) => old(self).spec_known(arg@) && old(self).spec_match(arg@) is None, Err(_) => !old(self).spec…` |
| `Command::aliases` | which items are added or stored, for a lawful iterator | `ret@ == (CommandView { aliases: ret@.aliases, ..self@ })`<br>`exists\|it: _\| #[trigger] call_ensures(IntoIterator::into_iter, (names,), it) && (it.obeys_prophetic_iter_laws() ==> { &&& ret@.aliases.len() == self@.aliases.len() + it.remaining().len() &&& forall\|i: int\| #![trigger ret@.aliases[i]] self@.aliases.len() <= i …` |
| `Command::args` | which items are added or stored, for a lawful iterator | `ret@ == (CommandView { args: ret@.args, current_disp_ord: ret@.current_disp_ord, ..self@ })`<br>`exists\|it: _\| #[trigger] call_ensures(IntoIterator::into_iter, (args,), it) && (it.obeys_prophetic_iter_laws() ==> { &&& ret@.args.len() == self@.args.len() + it.remaining().len() &&& forall\|i: int\| #![trigger ret@.args[i]] self@.args.len() <= i < ret@.args.l…`<br>`self@.current_disp_ord is None ==> ret@.current_disp_ord is None`<br>`self@.current_disp_ord matches Some(c) ==> ret@.current_disp_ord is Some && c <= ret@.current_disp_ord->0 <= c + (ret@.args.len() - self@.args.len())` |
| `Command::find` | the *first* match, and `None` exactly if there is none | `match ret { Some(r) => exists\|i: int\| { &&& 0 <= i < self@.args.len() &&& #[trigger] self@.args[i] == *r &&& r@.id.spec_as_str()@ == arg_id.spec_as_str()@ &&& forall\|j: int\| 0 <= j < i ==> !((#[trigger] self@.args[j])@.id.spec_as_str()@ == arg_id.spec_as_str(…` |
| `Command::find_group` | the *first* match, and `None` exactly if there is none | `match ret { Some(r) => exists\|i: int\| { &&& 0 <= i < self@.groups.len() &&& #[trigger] self@.groups[i] == *r &&& r@.id.spec_as_str()@ == group_id.spec_as_str()@ &&& forall\|j: int\| 0 <= j < i ==> !((#[trigger] self@.groups[j])@.id.spec_as_str()@ == group_id.sp…` |
| `Command::find_long_subcmd` | the *first* match | `match ret { Some(r) => exists\|i: int\| { &&& 0 <= i < self@.subcommands.len() &&& Command::spec_long_flag_aliases_to((#[trigger] self@.subcommands[i])@, long@) &&& r == self@.subcommands[i]@.name.spec_as_str() &&& forall\|j: int\| 0 <= j < i ==> !(Command::spec_…` |
| `Command::find_short_subcmd` | the *first* match | `match ret { Some(r) => exists\|i: int\| { &&& 0 <= i < self@.subcommands.len() &&& Command::spec_short_flag_aliases_to((#[trigger] self@.subcommands[i])@, c) &&& r == self@.subcommands[i]@.name.spec_as_str() &&& forall\|j: int\| 0 <= j < i ==> !(Command::spec_sho…` |
| `Command::find_subcommand` | that name or alias matches, the first one, and `None` exactly if there is none | `exists\|n: &std::ffi::OsStr\| #[trigger] call_ensures(AsRef::<std::ffi::OsStr>::as_ref, (&name,), n) && match ret { // the first subcommand with that name or alias Some(r) => exists\|i: int\| { &&& 0 <= i < self@.subcommands.len() &&& #[trigger] self@.subcommands…` |
| `Command::find_subcommand_mut` | the same, and what the borrow can change | `exists\|n: &std::ffi::OsStr\| #[trigger] call_ensures(AsRef::<std::ffi::OsStr>::as_ref, (&name,), n) && match ret { // the first subcommand with that name or alias Some(sc) => exists\|i: int\| 0 <= i < old(self)@.subcommands.len() && *sc == #[trigger] old(self)@.…` |
| `Command::get_external_subcommand_value_parser` | the parser when none is set: the `OsString` one | `ret matches Some(r) ==> match self@.external_value_parser { Some(value_parser) => *r == value_parser, None => r.spec_kind() is OsString, }`<br>`ret is Some == (self@.settings.allow_external_subcommands \|\| self@.g_settings.allow_external_subcommands)` |
| `Command::get_keymap` | the cached keys, not only the arguments | `ret.spec_keys() == self@.hidden.spec_keys()` |
| `Command::get_styles` | the styles when none are set | `self@.hidden.spec_styles() is None ==> ret@ == Styles::spec_styled()` |
| `Command::get_usage_name_fallback` (default only) | the result when no usage name is set | `ret@ == match (self@.usage_name, self@.bin_name) { (Some(u), _) => u@, (None, Some(b)) => b@, (None, None) => self@.name.spec_as_str()@, }` |
| `Command::mut_args` | what each argument becomes; the human contract gives only their number | `ret@ == (CommandView { args: ret@.args, ..self@ })`<br>`forall\|i: int\| #![trigger ret@.args[i]] 0 <= i < self@.args.len() ==> f.ensures((self@.args[i],), ret@.args[i])` |
| `Command::mut_group` | precondition: see 2.6. The human one is weaker | `requires of the callee: forall\|s: &str\| #[trigger] call_ensures(AsRef::<str>::as_ref, (&arg_id,), s) ==> exists\|i: int\| 0 <= i < self@.groups.len() && #[trigger] self@.groups[i]@.id@ == s@ && f.requires( (self@.groups[i],), )`<br>`exists\|s: &str, i: int\| { &&& #[trigger] call_ensures(AsRef::<str>::as_ref, (&arg_id,), s) &&& 0 <= i < self@.groups.len() &&& (#[trigger] self@.groups[i])@.id.spec_as_str()@ == s@ &&& forall\|j: int\| 0 <= j < i ==> (#[trigger] self@.groups[j])@.id.spec_as_str…` |
| `Command::mut_subcommands` | what each subcommand becomes; the human contract gives only their number | `ret@ == (CommandView { subcommands: ret@.subcommands, ..self@ })`<br>`forall\|i: int\| #![trigger ret@.subcommands[i]] 0 <= i < self@.subcommands.len() ==> f.ensures((self@.subcommands[i],), ret@.subcommands[i])` |
| `Command::short_flag_aliases` | which items are added or stored, for a lawful iterator | `ret@ == (CommandView { short_flag_aliases: ret@.short_flag_aliases, ..self@ })`<br>`exists\|it\| #[trigger] call_ensures(<_ as IntoIterator>::into_iter, (names,), it) && ret@.short_flag_aliases == self@.short_flag_aliases + IteratorSpec::remaining(&it).map_values(\|c: char\| (c, false))` |
| `Command::subcommands` | which items are added or stored, for a lawful iterator | `ret@ == (CommandView { subcommands: ret@.subcommands, current_disp_ord: ret@.current_disp_ord, ..self@ })`<br>`exists\|it: _\| #[trigger] call_ensures(IntoIterator::into_iter, (subcmds,), it) && (it.obeys_prophetic_iter_laws() ==> { &&& ret@.subcommands.len() == self@.subcommands.len() + it.remaining().len() &&& forall\|i: int\| #![trigger ret@.subcommands[i]] self@.subco…`<br>`self@.current_disp_ord is None ==> ret@.current_disp_ord is None`<br>`self@.current_disp_ord matches Some(c) ==> ret@.current_disp_ord is Some && ret@.current_disp_ord->0 == c + (ret@.subcommands.len() - self@.subcommands.len())` |
| `Command::visible_aliases` | which items are added or stored, for a lawful iterator | `ret@ == (CommandView { aliases: ret@.aliases, ..self@ })`<br>`exists\|it: _\| #[trigger] call_ensures(IntoIterator::into_iter, (names,), it) && (it.obeys_prophetic_iter_laws() ==> { &&& ret@.aliases.len() == self@.aliases.len() + it.remaining().len() &&& forall\|i: int\| #![trigger ret@.aliases[i]] self@.aliases.len() <= i …` |
| `Command::visible_short_flag_aliases` | which items are added or stored, for a lawful iterator | `ret@ == (CommandView { short_flag_aliases: ret@.short_flag_aliases, ..self@ })`<br>`exists\|it\| #[trigger] call_ensures(<_ as IntoIterator>::into_iter, (names,), it) && ret@.short_flag_aliases == self@.short_flag_aliases + IteratorSpec::remaining(&it).map_values(\|c: char\| (c, true))` |
| `Error::apply` (default only) | kind, context and message unchanged; the human contract says only that the kind is (and the invariant) | `self.spec_wf() ==> ret.spec_wf()`<br>`ret.spec_same_content(&self)` |
| `Error::extend_context_unchecked` (default only) | which entries are added | `ret.spec_wf()`<br>`ret.spec_context() == self.spec_context() + context@` |
| `Error::set_color` (default only) | kind, context and message unchanged; the human contract says only that the kind is (and the invariant) | `self.spec_wf() ==> ret.spec_wf()`<br>`ret.spec_same_content(&self)` |
| `Error::set_colored_help` (default only) | kind, context and message unchanged; the human contract says only that the kind is (and the invariant) | `self.spec_wf() ==> ret.spec_wf()`<br>`ret.spec_same_content(&self)` |
| `Error::set_help_flag` (default only) | kind, context and message unchanged; the human contract says only that the kind is (and the invariant) | `self.spec_wf() ==> ret.spec_wf()`<br>`ret.spec_same_content(&self)` |
| `Error::set_message` (default only) | kind, context and message unchanged; the human contract says only that the kind is (and the invariant) | `self.spec_wf() ==> ret.spec_wf()`<br>`ret.spec_same_content(&self)` |
| `Error::set_styles` (default only) | kind, context and message unchanged; the human contract says only that the kind is (and the invariant) | `self.spec_wf() ==> ret.spec_wf()`<br>`ret.spec_same_content(&self)` |
| `Error::with_cmd` (default only) | kind, context and message unchanged; the human contract says only that the kind is (and the invariant) | `self.spec_wf() ==> ret.spec_wf()`<br>`ret.spec_same_content(&self)` |
| `FlatSet::retain` | exactly which elements stay, in order | `crate::trusted::spec_retained(old(self).spec_elems(), f, final(self).spec_elems())` |
| `FlatSet::sort_by_key` | the result is sorted | `final(self).spec_elems().len() == old(self).spec_elems().len()`<br>`<K as vstd::std_specs::cmp::OrdSpec>::obeys_cmp_spec() ==> vstd::std_specs::slice::sorted_by_le(final(self).spec_elems(), \|a: T, b: T\| vstd::std_specs::slice::key_le(f, a, b))` |
| `MKeyMap::contains` | the result in both cases | `ret ==> exists\|i: int\| 0 <= i < self.spec_keys().len() && call_ensures( <KeyType as PartialEq<K>>::eq, (&(#[trigger] self.spec_keys()[i]).spec_key(), &key), true, )`<br>`!ret ==> forall\|i: int\| 0 <= i < self.spec_keys().len() ==> call_ensures( <KeyType as PartialEq<K>>::eq, (&(#[trigger] self.spec_keys()[i]).spec_key(), &key), false, )` |
| `MKeyMap::get` | which argument, and `None` exactly if there is none | `match ret { // the argument of the first key that equals 'key' Some(a) => exists\|i: int\| { &&& 0 <= i < self.spec_keys().len() &&& *a == self.spec_args()[(#[trigger] self.spec_keys()[i]).spec_index() as int] &&& self.spec_keys()[i].spec_key_eq(key, true) &&& …` |
| `MKeyMap::mut_args` | what each argument becomes; the human contract gives only their number | `forall\|i: int\| #![trigger final(self).spec_args()[i]] 0 <= i < old(self).spec_args().len() ==> f.ensures((old(self).spec_args()[i],), final(self).spec_args()[i])` |
| `MKeyMap::remove_by_name` | which argument is removed | `match ret { // the first argument of that name is removed Some(a) => exists\|i: int\| { &&& 0 <= i < old(self).spec_args().len() &&& #[trigger] old(self).spec_args()[i] == a &&& a@.id.spec_as_str()@ == name@ &&& forall\|j: int\| 0 <= j < i ==> (#[trigger] old(sel…` |
| `MatchedArg::check_explicit` | the result for `ArgPredicate::Equals` | `MatchedArg::spec_explicit(self.spec_view()) ==> match predicate { ArgPredicate::IsPresent => ret, // (how text is compared when the case is ignored is not stated: 'to_string_lossy') ArgPredicate::Equals(val) => self.spec_view().ignore_case \|\| ret == MatchedAr…` |
| `MatchedArg::infer_type_id` | the type when none is recorded and there are values | `match self.spec_view().type_id { Some(t) => ret == t, // the type of the first value that is not of the expected one, if any None => MatchedArg::spec_vals_are(self.spec_view(), expected) && ret == expected \|\| ret != expected && exists\|k: int\| 0 <= k < self.sp…` |
| `MatchedArg::set_source` | the *higher* of the two sources is kept | `final(self).spec_view() == (MatchedArgView { source: Some(match old(self).spec_view().source { Some(s) if s.spec_rank() > source.spec_rank() => s, _ => source, }), ..old(self).spec_view() })` |
| `PossibleValue::aliases` | which items are added or stored, for a lawful iterator | `exists\|it: _\| #[trigger] call_ensures(IntoIterator::into_iter, (names,), it) && (it.obeys_prophetic_iter_laws() ==> { &&& ret.spec_aliases().len() == self.spec_aliases().len() + it.remaining().len() &&& forall\|i: int\| #![trigger ret.spec_aliases()[i]] self.sp…` |
| `StyledStr::wrap` (default only) | the value itself is unchanged, not only its text | `*final(self) == *old(self)` |
| `Styles::Default::default` (default only) | a different claim, see 2.3 | `ret@ == Styles::spec_styled()` |

### 3.3 The same promise in another model, not bridged (132)

By reading, the human contract says the same. Where both contracts fix the whole result by an equality, the proved direction Claude ⇒ gold supports that.

**Settings** (32). Mine has one `bool` per setting; the human view has a set of settings. `spec_proofs.rs` relates the two for the other direction.

| function | clauses the human contract does not give |
|---|---|
| `Command::allow_external_subcommands` | `ret@ == (CommandView { settings: CommandSettings { allow_external_subcommands: yes, ..self@.settings }, ..self@ })` |
| `Command::allow_hyphen_values` | `ret@ == (CommandView { settings: CommandSettings { allow_hyphen_values: yes, ..self@.settings }, ..self@ })` |
| `Command::allow_missing_positional` | `ret@ == (CommandView { settings: CommandSettings { allow_missing_positional: yes, ..self@.settings }, ..self@ })` |
| `Command::allow_negative_numbers` | `ret@ == (CommandView { settings: CommandSettings { allow_negative_numbers: yes, ..self@.settings }, ..self@ })` |
| `Command::arg_required_else_help` | `ret@ == (CommandView { settings: CommandSettings { arg_required_else_help: yes, ..self@.settings }, ..self@ })` |
| `Command::args_conflicts_with_subcommands` | `ret@ == (CommandView { settings: CommandSettings { args_negate_subcommands: yes, ..self@.settings }, ..self@ })` |
| `Command::args_override_self` | `ret@ == (CommandView { settings: CommandSettings { all_args_override_self: yes, ..self@.settings }, g_settings: CommandSettings { all_args_override_self: yes, ..self@.g_settings }, ..self@ })` |
| `Command::color` (default only) | `ret@ == (CommandView { settings: CommandSettings { color_auto: color == ColorChoice::Auto, color_always: color == ColorChoice::Always, color_never: color == ColorChoice::Never, ..self@.settings }, g_settings: CommandSettings { color_auto: color == ColorChoice…` |
| `Command::color_help` (default only) | `ret == if !cfg!(feature = "color") \|\| self@.settings.disable_colored_help \|\| self@.g_settings.disable_colored_help \|\| self@.settings.color_never \|\| self@.g_settings.color_never { ColorChoice::Never } else if self@.settings.color_always \|\| self@.g_settings.col…` |
| `Command::disable_colored_help` | `ret@ == (CommandView { settings: CommandSettings { disable_colored_help: yes, ..self@.settings }, g_settings: CommandSettings { disable_colored_help: yes, ..self@.g_settings }, ..self@ })` |
| `Command::disable_help_flag` | `ret@ == (CommandView { settings: CommandSettings { disable_help_flag: yes, ..self@.settings }, g_settings: CommandSettings { disable_help_flag: yes, ..self@.g_settings }, ..self@ })` |
| `Command::disable_help_subcommand` | `ret@ == (CommandView { settings: CommandSettings { disable_help_subcommand: yes, ..self@.settings }, g_settings: CommandSettings { disable_help_subcommand: yes, ..self@.g_settings }, ..self@ })` |
| `Command::disable_version_flag` | `ret@ == (CommandView { settings: CommandSettings { disable_version_flag: yes, ..self@.settings }, g_settings: CommandSettings { disable_version_flag: yes, ..self@.g_settings }, ..self@ })` |
| `Command::dont_delimit_trailing_values` | `ret@ == (CommandView { settings: CommandSettings { dont_delimit_trailing_values: yes, ..self@.settings }, g_settings: CommandSettings { dont_delimit_trailing_values: yes, ..self@.g_settings }, ..self@ })` |
| `Command::flatten_help` | `ret@ == (CommandView { settings: CommandSettings { flatten_help: yes, ..self@.settings }, ..self@ })` |
| `Command::global_setting` | `ret@ == (CommandView { settings: ret@.settings, g_settings: ret@.g_settings, ..self@ })`<br>`forall\|t: AppSettings\| #[trigger] ret.spec_settings().spec_is_set(t) == (t == setting \|\| self.spec_settings().spec_is_set(t))`<br>`forall\|t: AppSettings\| #[trigger] ret.spec_g_settings().spec_is_set(t) == (t == setting \|\| self.spec_g_settings().spec_is_set(t))` |
| `Command::help_expected` | `ret@ == (CommandView { settings: CommandSettings { help_expected: yes, ..self@.settings }, g_settings: CommandSettings { help_expected: yes, ..self@.g_settings }, ..self@ })` |
| `Command::hide` | `ret@ == (CommandView { settings: CommandSettings { hidden: yes, ..self@.settings }, ..self@ })` |
| `Command::hide_possible_values` | `ret@ == (CommandView { settings: CommandSettings { hide_possible_values: yes, ..self@.settings }, g_settings: CommandSettings { hide_possible_values: yes, ..self@.g_settings }, ..self@ })` |
| `Command::ignore_errors` | `ret@ == (CommandView { settings: CommandSettings { ignore_errors: yes, ..self@.settings }, g_settings: CommandSettings { ignore_errors: yes, ..self@.g_settings }, ..self@ })` |
| `Command::infer_long_args` | `ret@ == (CommandView { settings: CommandSettings { infer_long_args: yes, ..self@.settings }, g_settings: CommandSettings { infer_long_args: yes, ..self@.g_settings }, ..self@ })` |
| `Command::infer_subcommands` | `ret@ == (CommandView { settings: CommandSettings { infer_subcommands: yes, ..self@.settings }, g_settings: CommandSettings { infer_subcommands: yes, ..self@.g_settings }, ..self@ })` |
| `Command::is_set` | `ret == (self.spec_settings().spec_is_set(s) \|\| self.spec_g_settings().spec_is_set(s))` |
| `Command::multicall` | `ret@ == (CommandView { settings: CommandSettings { multicall: yes, ..self@.settings }, ..self@ })` |
| `Command::next_line_help` | `ret@ == (CommandView { settings: CommandSettings { next_line_help: yes, ..self@.settings }, g_settings: CommandSettings { next_line_help: yes, ..self@.g_settings }, ..self@ })` |
| `Command::no_binary_name` | `ret@ == (CommandView { settings: CommandSettings { no_binary_name: yes, ..self@.settings }, g_settings: CommandSettings { no_binary_name: yes, ..self@.g_settings }, ..self@ })` |
| `Command::propagate_version` | `ret@ == (CommandView { settings: CommandSettings { propagate_version: yes, ..self@.settings }, g_settings: CommandSettings { propagate_version: yes, ..self@.g_settings }, ..self@ })` |
| `Command::subcommand_negates_reqs` | `ret@ == (CommandView { settings: CommandSettings { subcommands_negate_reqs: yes, ..self@.settings }, ..self@ })` |
| `Command::subcommand_precedence_over_arg` | `ret@ == (CommandView { settings: CommandSettings { subcommand_precedence_over_arg: yes, ..self@.settings }, ..self@ })` |
| `Command::subcommand_required` | `ret@ == (CommandView { settings: CommandSettings { subcommand_required: yes, ..self@.settings }, ..self@ })` |
| `Command::trailing_var_arg` | `ret@ == (CommandView { settings: CommandSettings { trailing_var_arg: yes, ..self@.settings }, ..self@ })` |
| `Command::unset_global_setting` | `ret@ == (CommandView { settings: ret@.settings, g_settings: ret@.g_settings, ..self@ })`<br>`forall\|t: AppSettings\| #[trigger] ret.spec_settings().spec_is_set(t) == (t != setting && self.spec_settings().spec_is_set(t))`<br>`forall\|t: AppSettings\| #[trigger] ret.spec_g_settings().spec_is_set(t) == (t != setting && self.spec_g_settings().spec_is_set(t))` |

**"Nothing else changes" on a command or group** (38). Both contracts say it, each about its own view. The views differ in the settings (above) and in what I keep in the opaque field `hidden`: extensions, cached keys and the deferred function. The human view has the first two as fields (`app_ext`, `arg_keys`), and for the deferred function only whether there is one. So mine also says that the deferred *function* is unchanged, a small extra promise.

| function | clauses the human contract does not give |
|---|---|
| `ArgGroup::new` | `ret@ == (ArgGroupView { id: ret@.id, ..ArgGroup::spec_default_view() })` |
| `Command::about` | `ret@ == (CommandView { about: ret@.about, ..self@ })` |
| `Command::after_help` | `ret@ == (CommandView { after_help: ret@.after_help, ..self@ })` |
| `Command::after_long_help` | `ret@ == (CommandView { after_long_help: ret@.after_long_help, ..self@ })` |
| `Command::arg_internal` | `final(self)@ == (CommandView { args: final(self)@.args, current_disp_ord: if (old(self)@.current_disp_ord is Some && !(arg@.long is None && arg@.short is None)) { Some((old(self)@.current_disp_ord->0 + 1) as usize) } else { old(self)@.current_disp_ord }, ..ol…` |
| `Command::author` | `ret@ == (CommandView { author: ret@.author, ..self@ })` |
| `Command::before_help` | `ret@ == (CommandView { before_help: ret@.before_help, ..self@ })` |
| `Command::before_long_help` | `ret@ == (CommandView { before_long_help: ret@.before_long_help, ..self@ })` |
| `Command::bin_name` | `ret@ == (CommandView { bin_name: ret@.bin_name, ..self@ })` |
| `Command::display_name` | `ret@ == (CommandView { display_name: ret@.display_name, ..self@ })` |
| `Command::display_order` | `ret@ == (CommandView { disp_ord: ret@.disp_ord, ..self@ })` |
| `Command::external_subcommand_value_parser` | `ret@ == (CommandView { external_value_parser: ret@.external_value_parser, ..self@ })` |
| `Command::group` | `ret@ == (CommandView { groups: ret@.groups, ..self@ })` |
| `Command::groups` | `ret@ == (CommandView { groups: ret@.groups, ..self@ })` |
| `Command::help_template` (default only) | `ret@ == (CommandView { template: ret@.template, ..self@ })` |
| `Command::long_about` | `ret@ == (CommandView { long_about: ret@.long_about, ..self@ })` |
| `Command::long_flag` | `ret@ == (CommandView { long_flag: ret@.long_flag, ..self@ })` |
| `Command::long_flag_aliases` | `ret@ == (CommandView { long_flag_aliases: ret@.long_flag_aliases, ..self@ })` |
| `Command::long_version` | `ret@ == (CommandView { long_version: ret@.long_version, ..self@ })` |
| `Command::max_term_width` | `ret@ == (CommandView { hidden: ret@.hidden, ..self@ })`<br>`ret@.hidden.spec_same_but_app_ext(self@.hidden)` |
| `Command::name` | `ret@ == (CommandView { name: ret@.name, ..self@ })` |
| `Command::new` | `ret@ == (CommandView { name: ret@.name, ..Command::spec_default_view() })` |
| `Command::next_display_order` | `ret@ == (CommandView { current_disp_ord: ret@.current_disp_ord, ..self@ })` |
| `Command::next_help_heading` | `ret@ == (CommandView { current_help_heading: ret@.current_help_heading, ..self@ })` |
| `Command::override_help` | `ret@ == (CommandView { help_str: ret@.help_str, ..self@ })` |
| `Command::override_usage` | `ret@ == (CommandView { usage_str: ret@.usage_str, ..self@ })` |
| `Command::set` | `forall\|t: AppSettings\| #[trigger] final(self).spec_settings().spec_is_set(t) == (t == s \|\| old(self).spec_settings().spec_is_set(t))`<br>`final(self)@ == (CommandView { settings: final(self)@.settings, ..old(self)@ })` |
| `Command::set_bin_name` | `final(self)@ == (CommandView { bin_name: final(self)@.bin_name, ..old(self)@ })` |
| `Command::setting` | `forall\|t: AppSettings\| #[trigger] ret.spec_settings().spec_is_set(t) == (t == setting \|\| self.spec_settings().spec_is_set(t))`<br>`ret@ == (CommandView { settings: ret@.settings, ..self@ })` |
| `Command::short_flag` | `ret@ == (CommandView { short_flag: ret@.short_flag, ..self@ })` |
| `Command::styles` (default only) | `ret@ == (CommandView { hidden: ret@.hidden, ..self@ })`<br>`ret@.hidden.spec_same_but_app_ext(self@.hidden)` |
| `Command::subcommand_help_heading` | `ret@ == (CommandView { subcommand_heading: ret@.subcommand_heading, ..self@ })` |
| `Command::subcommand_internal` | `ret@ == (CommandView { subcommands: ret@.subcommands, current_disp_ord: match self@.current_disp_ord { Some(c) => Some((c + 1) as usize), None => None, }, ..self@ })`<br>`ret@.subcommands.last()@ == (CommandView { disp_ord: ret@.subcommands.last()@.disp_ord, ..subcmd@ })` |
| `Command::subcommand_value_name` | `ret@ == (CommandView { subcommand_value_name: ret@.subcommand_value_name, ..self@ })` |
| `Command::term_width` | `ret@ == (CommandView { hidden: ret@.hidden, ..self@ })`<br>`ret@.hidden.spec_same_but_app_ext(self@.hidden)` |
| `Command::unset_setting` | `forall\|t: AppSettings\| #[trigger] ret.spec_settings().spec_is_set(t) == (t != setting && self.spec_settings().spec_is_set(t))`<br>`ret@ == (CommandView { settings: ret@.settings, ..self@ })` |
| `Command::version` | `ret@ == (CommandView { version: ret@.version, ..self@ })` |
| `Command::visible_long_flag_aliases` | `ret@ == (CommandView { long_flag_aliases: ret@.long_flag_aliases, ..self@ })` |

**A converted value** (20). Mine: some result `r` of `into_resettable` exists, and the list is extended by it or emptied. The human contract: if the new list is empty, a reset is a possible result; otherwise its last entry is a possible value. For `Command`, the difference in views also applies.

| function | clauses the human contract does not give |
|---|---|
| `Arg::alias` | `exists\|r: crate::builder::Resettable<Str>\| #[trigger] call_ensures(IntoResettable::<Str>::into_resettable, (name,), r) && ret@ == (ArgView { aliases: match r { crate::builder::Resettable::Value(v) => self@.aliases.push((v, false)), crate::builder::Resettable:…` |
| `Arg::conflicts_with` | `exists\|r: crate::builder::Resettable<Id>\| #[trigger] call_ensures(IntoResettable::<Id>::into_resettable, (arg_id,), r) && ret@ == (ArgView { conflicts: match r { crate::builder::Resettable::Value(v) => self@.conflicts.push(v), crate::builder::Resettable::Rese…` |
| `Arg::group` | `exists\|r: crate::builder::Resettable<Id>\| #[trigger] call_ensures(IntoResettable::<Id>::into_resettable, (group_id,), r) && ret@ == (ArgView { groups: match r { crate::builder::Resettable::Value(v) => self@.groups.push(v), crate::builder::Resettable::Reset =>…` |
| `Arg::overrides_with` | `exists\|r: crate::builder::Resettable<Id>\| #[trigger] call_ensures(IntoResettable::<Id>::into_resettable, (arg_id,), r) && ret@ == (ArgView { overrides: match r { crate::builder::Resettable::Value(v) => self@.overrides.push(v), crate::builder::Resettable::Rese…` |
| `Arg::required_unless_present` | `exists\|r: crate::builder::Resettable<Id>\| #[trigger] call_ensures(IntoResettable::<Id>::into_resettable, (arg_id,), r) && ret@ == (ArgView { r_unless: match r { crate::builder::Resettable::Value(v) => self@.r_unless.push(v), crate::builder::Resettable::Reset …` |
| `Arg::requires` | `exists\|r: crate::builder::Resettable<Id>\| #[trigger] call_ensures(IntoResettable::<Id>::into_resettable, (arg_id,), r) && ret@ == (ArgView { requires: match r { crate::builder::Resettable::Value(v) => self@.requires.push((ArgPredicate::IsPresent, v)), crate::…` |
| `Arg::short_alias` | `exists\|r: crate::builder::Resettable<char>\| #[trigger] call_ensures(IntoResettable::<char>::into_resettable, (name,), r) && ret@ == (ArgView { short_aliases: match r { crate::builder::Resettable::Value(v) => self@.short_aliases.push((v, false)), crate::builde…` |
| `Arg::visible_alias` | `exists\|r: crate::builder::Resettable<Str>\| #[trigger] call_ensures(IntoResettable::<Str>::into_resettable, (name,), r) && ret@ == (ArgView { aliases: match r { crate::builder::Resettable::Value(v) => self@.aliases.push((v, true)), crate::builder::Resettable::…` |
| `Arg::visible_short_alias` | `exists\|r: crate::builder::Resettable<char>\| #[trigger] call_ensures(IntoResettable::<char>::into_resettable, (name,), r) && ret@ == (ArgView { short_aliases: match r { crate::builder::Resettable::Value(v) => self@.short_aliases.push((v, true)), crate::builder…` |
| `ArgGroup::arg` | `exists\|r: crate::builder::Resettable<Id>\| #[trigger] call_ensures(IntoResettable::<Id>::into_resettable, (arg_id,), r) && ret@ == (ArgGroupView { args: match r { crate::builder::Resettable::Value(v) => self@.args.push(v), crate::builder::Resettable::Reset => …` |
| `ArgGroup::conflicts_with` | `exists\|r: crate::builder::Resettable<Id>\| #[trigger] call_ensures(IntoResettable::<Id>::into_resettable, (id,), r) && ret@ == (ArgGroupView { conflicts: match r { crate::builder::Resettable::Value(v) => self@.conflicts.push(v), crate::builder::Resettable::Res…` |
| `ArgGroup::requires` | `exists\|r: crate::builder::Resettable<Id>\| #[trigger] call_ensures(IntoResettable::<Id>::into_resettable, (id,), r) && ret@ == (ArgGroupView { requires: match r { crate::builder::Resettable::Value(v) => self@.requires.push(v), crate::builder::Resettable::Reset…` |
| `Command::alias` | `exists\|r: crate::builder::Resettable<Str>\| #[trigger] call_ensures(IntoResettable::<Str>::into_resettable, (name,), r) && ret@ == (CommandView { aliases: match r { crate::builder::Resettable::Value(v) => self@.aliases.push((v, false)), crate::builder::Resetta…` |
| `Command::arg` | `exists\|x: Arg\| #[trigger] call_ensures(Into::<Arg>::into, (a,), x) && Command::spec_arg_pushed(self@, x@, ret@)` |
| `Command::long_flag_alias` | `exists\|r: crate::builder::Resettable<Str>\| #[trigger] call_ensures(IntoResettable::<Str>::into_resettable, (name,), r) && ret@ == (CommandView { long_flag_aliases: match r { crate::builder::Resettable::Value(v) => self@.long_flag_aliases.push((v, false)), cra…` |
| `Command::short_flag_alias` | `exists\|r: crate::builder::Resettable<char>\| #[trigger] call_ensures(IntoResettable::<char>::into_resettable, (name,), r) && ret@ == (CommandView { short_flag_aliases: match r { crate::builder::Resettable::Value(v) => self@.short_flag_aliases.push((v, false)),…` |
| `Command::subcommand` | `exists\|s: Command\| #[trigger] call_ensures(Into::<Command>::into, (subcmd,), s) && Command::spec_subcommand_pushed(self@, s@, ret@)` |
| `Command::visible_alias` | `exists\|r: crate::builder::Resettable<Str>\| #[trigger] call_ensures(IntoResettable::<Str>::into_resettable, (name,), r) && ret@ == (CommandView { aliases: match r { crate::builder::Resettable::Value(v) => self@.aliases.push((v, true)), crate::builder::Resettab…` |
| `Command::visible_long_flag_alias` | `exists\|r: crate::builder::Resettable<Str>\| #[trigger] call_ensures(IntoResettable::<Str>::into_resettable, (name,), r) && ret@ == (CommandView { long_flag_aliases: match r { crate::builder::Resettable::Value(v) => self@.long_flag_aliases.push((v, true)), crat…` |
| `Command::visible_short_flag_alias` | `exists\|r: crate::builder::Resettable<char>\| #[trigger] call_ensures(IntoResettable::<char>::into_resettable, (name,), r) && ret@ == (CommandView { short_flag_aliases: match r { crate::builder::Resettable::Value(v) => self@.short_flag_aliases.push((v, true)), …` |

**Other models** (37). Text as `&str` or as characters; `FlatMap` and `ChildGraph` with "first match" or an optional index; error context as a list or a map; the same definition under another name (`spec_replace` and `seq_replace`).

| function | clauses the human contract does not give |
|---|---|
| `AppFlags::insert` | `*final(self) == old(self).spec_or(other)`<br>`forall\|t: AppSettings\| #[trigger] final(self).spec_is_set(t) == (old(self).spec_is_set(t) \|\| other.spec_is_set(t))` |
| `AppFlags::set` | `forall\|t: AppSettings\| #[trigger] final(self).spec_is_set(t) == (t == setting \|\| old(self).spec_is_set(t))` |
| `AppFlags::unset` | `forall\|t: AppSettings\| #[trigger] final(self).spec_is_set(t) == (t != setting && old(self).spec_is_set(t))` |
| `Arg::get_aliases` | `ret matches Some(v) ==> v@ == self@.aliases.filter(\|e: (Str, bool)\| !e.1).map_values(\|e: (Str, bool)\| e.0.spec_as_str())` |
| `Arg::get_all_aliases` | `ret matches Some(v) ==> v@ == self@.aliases.map_values(\|e: (Str, bool)\| e.0.spec_as_str())` |
| `Arg::get_long_and_visible_aliases` | `ret matches Some(v) ==> v@ == seq![self@.long.unwrap().spec_as_str()] + self@.aliases.filter(\|e: (Str, bool)\| e.1).map_values(\|e: (Str, bool)\| e.0.spec_as_str())` |
| `Arg::get_visible_aliases` | `ret matches Some(v) ==> v@ == self@.aliases.filter(\|e: (Str, bool)\| e.1).map_values(\|e: (Str, bool)\| e.0.spec_as_str())` |
| `ArgFlags::insert` | `*final(self) == old(self).spec_or(other)`<br>`forall\|t: ArgSettings\| #[trigger] final(self).spec_is_set(t) == (old(self).spec_is_set(t) \|\| other.spec_is_set(t))` |
| `ArgFlags::set` | `forall\|t: ArgSettings\| #[trigger] final(self).spec_is_set(t) == (t == setting \|\| old(self).spec_is_set(t))` |
| `ArgFlags::unset` | `forall\|t: ArgSettings\| #[trigger] final(self).spec_is_set(t) == (t != setting && old(self).spec_is_set(t))` |
| `ChildGraph::contains` | `T::obeys_eq_spec() ==> ret == !spec_none_is(self.spec_ids(), spec_eq_to(*req))` |
| `ChildGraph::insert` | `T::obeys_eq_spec() ==> if spec_none_is(old(self).spec_ids(), spec_eq_to(req)) { &&& ret == old(self).spec_ids().len() &&& final(self).spec_ids() == old(self).spec_ids().push(req) &&& final(self).spec_children() == old(self).spec_children().push(Seq::empty()) …` |
| `ChildGraph::insert_child` | `final(self).spec_ids() == old(self).spec_ids().push(child)`<br>`final(self).spec_children() == old(self).spec_children().push(Seq::empty()).update( parent as int, old(self).spec_children()[parent as int].push(ret), )` |
| `Command::dont_collapse_args_in_usage` | `ret@ == self@` |
| `Command::get_name_and_visible_aliases` | `ret@ == seq![self@.name.spec_as_str()] + Command::spec_visible(self@.aliases)` |
| `Command::has_positionals` | `ret == exists\|i: int\| 0 <= i < self@.args.len() && (#[trigger] self@.args[i])@.long is None && self@.args[i]@.short is None` |
| `Command::has_visible_subcommands` (default only) | `ret == exists\|i: int\| 0 <= i < self@.subcommands.len() && Command::spec_is_visible(#[trigger] self@.subcommands[i])` |
| `Command::long_flag_aliases_to` | `ret == Command::spec_long_flag_aliases_to(self@, flag@)` |
| `Command::short_flag_aliases_to` | `ret == Command::spec_short_flag_aliases_to(self@, flag)` |
| `Command::Default::default` | `ret@ == Command::spec_default_view()` |
| `Error::get` (default only) | `match ret { Some(v) => exists\|i: int\| #[trigger] self.spec_is_entry(kind, i) && *v == self.spec_context()[i].1, None => self.spec_lacks(kind), }` |
| `FlatMap::get` | `K::obeys_borrow_spec() && Q::obeys_eq_spec() ==> match ret { Some(v) => exists\|i: int\| { &&& #[trigger] spec_is_first(self.spec_keys(), spec_borrows_eq_to::<K, Q>(k), i) &&& *v == self.spec_values()[i] }, None => spec_none_is(self.spec_keys(), spec_borrows_eq…` |
| `FlatMap::insert` | `K::obeys_eq_spec() ==> match ret { Some(v) => exists\|i: int\| { &&& #[trigger] spec_is_first(old(self).spec_keys(), spec_eq_to(key), i) &&& v == old(self).spec_values()[i] &&& final(self).spec_keys() == old(self).spec_keys() &&& final(self).spec_values() == ol…` |
| `FlatMap::remove` | `K::obeys_borrow_spec() && Q::obeys_eq_spec() ==> match ret { Some(v) => exists\|i: int\| { &&& #[trigger] spec_is_first(old(self).spec_keys(), spec_borrows_eq_to::<K, Q>(key), i) &&& v == old(self).spec_values()[i] &&& final(self).spec_keys() == old(self).spec_…` |
| `FlatMap::remove_entry` | `K::obeys_borrow_spec() && Q::obeys_eq_spec() ==> match ret { Some((k, v)) => exists\|i: int\| { &&& #[trigger] spec_is_first(old(self).spec_keys(), spec_borrows_eq_to::<K, Q>(key), i) &&& k == old(self).spec_keys()[i] &&& v == old(self).spec_values()[i] &&& fin…` |
| `Inner_builder_str__Default__default` | `ret.spec_str() == ""` |
| `MatchedArg::new_arg` | `ret.spec_view() == MatchedArg::spec_empty(ret.spec_view().type_id, arg@.ignore_case)` |
| `MatchedArg::new_external` | `ret.spec_view() == MatchedArg::spec_empty(ret.spec_view().type_id, false)` |
| `MatchedArg::new_group` | `ret.spec_view() == MatchedArg::spec_empty(None, false)` |
| `OsStr::PartialEq<String>::eq` | `PartialEqSpecImpl::eq_spec: { exists\|s: &str\| #[trigger] s@ == other@ && self.spec_as_os_str() == crate::trusted::spec_os_str_new(s) }` |
| `PossibleValue::matches` | `ret == self.spec_matches(value@, ignore_case)` |
| `String::PartialEq<OsStr>::eq` | `PartialEqSpecImpl::eq_spec: { exists\|s: &str\| #[trigger] s@ == self@ && other.spec_as_os_str() == crate::trusted::spec_os_str_new(s) }` |
| `StyledStr::indent` (default only) | `final(self)@ == crate::trusted::spec_replace(initial@ + old(self)@, "\n"@, "\n"@ + trailing@)` |
| `StyledStr::replace_newline_var` (default only) | `final(self)@ == crate::trusted::spec_replace(old(self)@, "{n}"@, "\n"@)` |
| `StyledStr::trim_end` | `final(self)@ == crate::trusted::spec_trim_end(old(self)@)` |
| `StyledStr::trim_start_lines` | `final(self)@ == Self::spec_trim_start_lines(old(self)@)` |
| `ValueHint::FromStr::from_str` | `ret is Err ==> forall\|h: ValueHint\| #[trigger] h.spec_name() != spec_to_ascii_lowercase(s@)` |

**Context of an error, with the invariant** (3). Mine describes a list of entries in order, the human spec a map from kind to value. Mine also promises `spec_wf()`.

| function | clauses the human contract does not give |
|---|---|
| `Error::insert` (default only) | `final(self).spec_wf()`<br>`match ret { Some(v) => exists\|i: int\| { &&& #[trigger] old(self).spec_is_entry(kind, i) &&& v == old(self).spec_context()[i].1 &&& final(self).spec_context() == old(self).spec_context().update(i, (kind, value)) }, None => { &&& old(self).spec_lacks(kind) &&& …` |
| `Error::insert_context_unchecked` (default only) | `ret.spec_wf()`<br>`ret.spec_context() == self.spec_context().push((kind, value))` |
| `Error::remove` (default only) | `final(self).spec_wf()`<br>`match ret { Some(v) => exists\|i: int\| { &&& #[trigger] old(self).spec_is_entry(kind, i) &&& v == old(self).spec_context()[i].1 &&& final(self).spec_context() == old(self).spec_context().remove(i) }, None => { &&& old(self).spec_lacks(kind) &&& final(self).spe…` |

**Preconditions** (2). The same condition in other terms: "is built" for `contains_short`, "the group exists" for `unroll_args_in_group`.

| function | clauses the human contract does not give |
|---|---|
| `Command::contains_short` | `requires of the callee: self@.is_set(CommandSetting::Built)` |
| `Command::unroll_args_in_group` | `requires of the callee: exists\|k: int\| 0 <= k < self@.groups.len() && #[trigger] self@.groups[k]@.id@ == group@` |

### 3.4 Only an invariant that the human spec does not have (25)

The result is well formed (`spec_wf()`: two lists of one length). It is needed because my contracts ask for it as a precondition (2.8, 2.10).

| function | clauses the human contract does not give |
|---|---|
| `ArgMatches::remove_one` | `final(self).spec_wf()` |
| `Error::argument_conflict` (default only) | `ret.spec_wf()` |
| `Error::display_help` (default only) | `ret.spec_wf()` |
| `Error::display_help_error` (default only) | `ret.spec_wf()` |
| `Error::display_version` (default only) | `ret.spec_wf()` |
| `Error::empty_value` (default only) | `ret.spec_wf()` |
| `Error::for_app` (default only) | `ret.spec_wf()` |
| `Error::invalid_subcommand` (default only) | `ret.spec_wf()` |
| `Error::invalid_utf8` (default only) | `ret.spec_wf()` |
| `Error::invalid_value` (default only) | `ret.spec_wf()` |
| `Error::missing_required_argument` (default only) | `ret.spec_wf()` |
| `Error::missing_subcommand` (default only) | `ret.spec_wf()` |
| `Error::new` (default only) | `ret.spec_wf()` |
| `Error::no_equals` (default only) | `ret.spec_wf()` |
| `Error::raw` (default only) | `ret.spec_wf()` |
| `Error::subcommand_conflict` (default only) | `ret.spec_wf()` |
| `Error::too_few_values` (default only) | `ret.spec_wf()` |
| `Error::too_many_values` (default only) | `ret.spec_wf()` |
| `Error::unknown_argument` (default only) | `ret.spec_wf()` |
| `Error::unnecessary_double_dash` (default only) | `ret.spec_wf()` |
| `Error::unrecognized_subcommand` (default only) | `ret.spec_wf()` |
| `Error::wrong_number_of_values` (default only) | `ret.spec_wf()` |
| `Error::From<fmt_Error_F>::from` (default only) | `ret.spec_wf()` |
| `Error::From<io_Error_F>::from` (default only) | `ret.spec_wf()` |
| `Infallible::FromArgMatches::from_arg_matches` (default only) | `ret matches Err(e) && e.spec_kind() == crate::error::ErrorKind::MissingSubcommand && e.spec_wf()` |

### 3.5 The solver gave up, or a precondition in other terms (5)

Not evidence of a difference, except `mut_arg` and `mut_subcommand`, whose human precondition is weaker (2.6). `Arg::setting`, `unset_setting`: the frame clause ran out of resources. `Index`: the same lookup condition in other terms.

| function | clauses the human contract does not give |
|---|---|
| `Arg::setting` | `ret == (Arg { settings: ret.settings, ..self })`<br>`function body check: resource limit (rlimit) exceeded; consider rerunning with '--profile' for more details` |
| `Arg::unset_setting` | `ret == (Arg { settings: ret.settings, ..self })`<br>`function body check: resource limit (rlimit) exceeded; consider rerunning with '--profile' for more details` |
| `Command::mut_arg` | `requires of the callee: forall\|s: &str\| #[trigger] call_ensures(AsRef::<str>::as_ref, (&arg_id,), s) ==> exists\|i: int\| 0 <= i < self@.args.len() && #[trigger] self@.args[i]@.id@ == s@ && f.requires( (self@.args[i],), )`<br>`function body check: resource limit (rlimit) exceeded; consider rerunning with '--profile' for more details` |
| `Command::mut_subcommand` | `requires of the callee: forall\|s: &str\| #[trigger] call_ensures(AsRef::<str>::as_ref, (&name,), s) ==> exists\|i: int\| 0 <= i < self@.subcommands.len() && #[trigger] self@.subcommands[i]@.name@ == s@ && f.requires((self@.subcommands[i],))`<br>`function body check: resource limit (rlimit) exceeded; consider rerunning with '--profile' for more details` |
| `Command::Index<ref_Id>::index` | `requires of the callee: IndexSpecImpl::index_req: { exists\|i: int\| 0 <= i < self@.args.len() && #[trigger] self@.args[i]@.id@ == key@ }`<br>`function body check: resource limit (rlimit) exceeded; consider rerunning with '--profile' for more details` |

## 4. Modelling choices

`@interpret` (18): how a function that the human spec leaves uninterpreted is read in terms of the verified crate. The
readings are not checked by Verus. A wrong one could make an obligation pass for the wrong reason.
`@view`, `@type` and `@call`: **none used**.

| human function | why the reading is faithful |
|---|---|
| `spec_os_str_new` | Both sides assume only that `std::ffi::OsStr::new(s)` returns the named value. Mine also has the axiom that equal texts give equal strings; a proof that uses it relies on it. |
| `spec_os_string_contents` | The platform string that an `OsString` owns; uninterpreted on both sides. |
| `spec_style_new` | Both sides assume only that `Style::new()` returns the named value. |
| `spec_style_bold` | As above, for `bold()`. |
| `spec_style_underline` | As above, for `underline()`. |
| `spec_style_fg_color` | As above, for `fg_color(c)`. |
| `spec_error_context` | The human spec has a map from kind to value, "what `Error::get` looks up". The code has a list. The map is read as the first entry of each kind, because `FlatMap::get` returns the first. This is the choice with the most content: if the human meant that kinds never repeat, `Error::remove` (2.11) would not be a gap. Only with `error-context`. |
| `spec_ext_get` | The value stored for a type; uninterpreted on both sides, and used by trusted functions on both. |
| `spec_empty_extensions` | The result of `Extensions::default()`; uninterpreted on both sides. |
| `spec_value_parser_kind` | The same five cases, mapped by name. Uninterpreted in the human spec, read from the value here. |
| `spec_error_kind` | The human function names the result of `Error::kind`; here it is the field that `kind` returns. |
| `spec_type_id_of` | The id of a type (`AnyValueId::of`); uninterpreted on both sides. |
| `spec_any_value_id` | The type id that an `AnyValue` records; uninterpreted on both sides. |
| `spec_any_value_get` | The value of type `T` in an `AnyValue`; uninterpreted on both sides. Mine has the axiom that it exists exactly if the ids agree. |
| `spec_os_str_is_empty` | The result of `OsStr::is_empty`; uninterpreted on both sides. |
| `spec_to_lowercase` | The result of `str::to_lowercase`; uninterpreted on both sides. |
| `spec_to_ascii_lowercase` | Uninterpreted in the human spec; here letter by letter, as std documents it (assumed, tested). |
| `spec_eq_ignore_case` | Uninterpreted in the human spec; here equality of the ASCII-lowercase texts, as std documents `eq_ignore_ascii_case`. This holds without the `unicode` feature, which neither configuration enables. |

The definitions:

```rust
spec fn spec_os_str_new<S: ?Sized>(s: &S) -> &std::ffi::OsStr {
    crate::trusted::spec_os_str_new(s)
}
spec fn spec_os_string_contents(o: &std::ffi::OsString) -> &std::ffi::OsStr {
    crate::trusted::spec_os_string_contents(o)
}
spec fn spec_style_new() -> anstyle::Style {
    crate::builder::Styles::spec_style_new()
}
spec fn spec_style_bold(s: anstyle::Style) -> anstyle::Style {
    crate::builder::Styles::spec_style_bold(s)
}
spec fn spec_style_underline(s: anstyle::Style) -> anstyle::Style {
    crate::builder::Styles::spec_style_underline(s)
}
spec fn spec_style_fg_color(s: anstyle::Style, c: Option<anstyle::Color>) -> anstyle::Style {
    crate::builder::Styles::spec_style_fg_color(s, c)
}
#[cfg(feature = "error-context")]
spec fn spec_error_context<F: crate::error::ErrorFormatter>(e: &crate::error::Error<F>) -> vstd::map::Map<crate::error::ContextKind, crate::error::ContextValue> {
    crate::gold_check::first_entries(e.spec_context())
}
spec fn spec_ext_get<T>(e: crate::builder::Extensions) -> Option<T> {
    crate::trusted::spec_ext_get::<T>(e)
}
spec fn spec_empty_extensions() -> crate::builder::Extensions {
    crate::trusted::spec_ext_empty()
}
spec fn spec_value_parser_kind(vp: &crate::builder::ValueParser) -> ValueParserKind {
    match vp.spec_kind() {
        crate::builder::value_parser::ValueParserKind::Bool => ValueParserKind::Bool,
        crate::builder::value_parser::ValueParserKind::String => ValueParserKind::String,
        crate::builder::value_parser::ValueParserKind::OsString => ValueParserKind::OsString,
        crate::builder::value_parser::ValueParserKind::PathBuf => ValueParserKind::PathBuf,
        crate::builder::value_parser::ValueParserKind::Other => ValueParserKind::Other,
    }
}
spec fn spec_error_kind<F: crate::error::ErrorFormatter>(e: &crate::error::Error<F>) -> crate::error::ErrorKind {
    e.spec_kind()
}
spec fn spec_type_id_of<A: ?Sized>() -> crate::util::AnyValueId {
    crate::trusted::spec_type_of::<A>()
}
spec fn spec_any_value_id(v: &crate::util::AnyValue) -> crate::util::AnyValueId {
    crate::trusted::spec_any_id(*v)
}
spec fn spec_any_value_get<T>(v: &crate::util::AnyValue) -> Option<T> {
    crate::trusted::spec_any_get::<T>(*v)
}
spec fn spec_os_str_is_empty(o: &std::ffi::OsStr) -> bool {
    crate::trusted::spec_os_str_is_empty(o)
}
spec fn spec_to_lowercase(s: Seq<char>) -> Seq<char> {
    crate::trusted::spec_to_lowercase(s)
}
spec fn spec_to_ascii_lowercase(s: Seq<char>) -> Seq<char> {
    crate::trusted::spec_to_ascii_lowercase(s)
}
spec fn spec_eq_ignore_case(l: Seq<char>, r: Seq<char>) -> bool {
    crate::trusted::spec_to_ascii_lowercase(l) == crate::trusted::spec_to_ascii_lowercase(r)
}
```

### Other settings that affect a result

- `@given` (43 lines): the preconditions of section 2. A function where one was needed is counted as "needs a precondition", not as proved.
- `@rlimit` (5 lines): more solver resources for the direction Claude ⇒ gold (`claude_implies_gold__ArgMatcher__start_custom_group* 60`, `claude_implies_gold__Command__arg_internal 60`, `claude_implies_gold__Command__subcommand_internal 60`, `claude_implies_gold__Command__mut_* 60`, `claude_implies_gold__* 40`). The other direction runs at the default, which contributes to 3.5.
- `@hint` and `@hide`: proof steps and definitions kept from the solver. They cannot make a false obligation pass: hints are checked, and hiding only removes facts.
- The script reads vstd's and the crate's trait contracts, and it treats spec functions that both crates define identically as one (listed at the top of each report).
