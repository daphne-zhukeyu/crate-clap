# Amendments to the specifications

What changed in the specifications of `clap_builder` between STEP2 (`verus/`, the first verified
version) and `verus_fixed/`, and which obligations of the comparison with the human-written specification
(`verus_human_written_spec/`) needed an explanation. Changes to executable code are in `VERIFICATION.md`.

## Summary

Comparison (`claude_human_spec_comparison/spec_comparison.md`), number of functions:

| configuration | direction | proved | needs a precondition (noted) | not proved | not compared |
|---|---|---|---|---|---|
| std only | Claude ⇒ gold | 644 | 33 | 10 (noted) | 42 |
| std only | gold ⇒ Claude | 493 | – | 188 | 48 |
| default features | Claude ⇒ gold | 666 | 39 | 11 (noted) | 43 |
| default features | gold ⇒ Claude | 475 | – | 235 | 49 |

*Claude ⇒ gold*: my contract gives everything the human's asks for. *Needs a precondition*: everything is
proved once a precondition that the human contract lacks is added; each has a note that says why it is
needed. In this direction every function that is not plainly proved has a note.

Categories (a row can have more than one):

- **a**: the human spec asks for something that STEP2 did not give: contract added or strengthened, and proved.
- **b**: the same promise in different terms: a bridging proof in `claude_human_spec_comparison/spec_proofs.rs`
  (no `assume`, `admit`, `external_body` or axiom there).
- **c**: the human spec is wrong, lacks a precondition, or cannot be proved: mine is kept, with a `@note`.
- **support**: the human spec has no contract for it; it was added because verified functions need it.

| category | rows |
|---|---|
| a | 199 |
| a, b | 86 |
| a, b, c | 34 |
| a, c | 14 |
| b | 125 |
| c | 2 |
| support | 44 |

In all 504 rows: a 333, b 245, c 50, support 44 (rows with two categories count in both).

No contract of STEP2 was removed or weakened: every clause that is gone was replaced by one that implies it
(see the rows "changed"), and no `requires` was added to a function that had a contract.
One implication rests on an assumption: that equal texts give equal `OsStr`s follows from
`axiom_os_str_new_text` (`trusted.rs`). STEP2 had it by assumption too (its trusted `From<&'static str>`).

## Category c: every case, with its evidence

### human spec lacks a precondition: `ArgMatcher::add_index_to`, `ArgMatcher::add_val_to`, `ArgMatcher::check_explicit`, `ArgMatcher::get`, `ArgMatcher::get_mut`, `ArgMatcher::remove`

Gold lacks the precondition `spec_wf()` of the `ArgMatches` inside, for the reason given for `ArgMatches`; with it everything is proved.

### human spec lacks a precondition: `ArgMatcher::start_custom_group`

Gold lacks two preconditions; with them everything is proved. (1) `spec_wf()`, see `ArgMatches`. (2) `id` was not recorded as an argument (with a value type) before. The code has `debug_assert_eq!(None, ma.type_id())` (parser/arg_matcher.rs, `start_custom_group`), which panics otherwise in a debug build. Gold's body is `external_body`, so nothing asked for either.

### human spec lacks a precondition: `ArgMatches::get_arg`, `ArgMatches::index_of`, `ArgMatches::try_get_arg`, `ArgMatches::try_get_arg_t`, `ArgMatches::try_remove_arg_t`, `ArgMatches::value_source`

Gold lacks the precondition `spec_wf()` (the ids and the matches are lists of one length); with it everything is proved. No caller can break it (private fields, kept by every verified function), but on an ill-formed map `FlatMap::get` / `get_mut` / `remove` would index out of bounds (util/flat_map.rs), so a proof needs it.

### human spec lacks a precondition: `ArgMatches::get_count`

Gold lacks the preconditions `spec_wf()` and `spec_consistent(id)`; with them everything is proved. Why they are needed: the note on `ArgMatches::get_one`.

### human spec lacks a precondition: `ArgMatches::get_flag`

Gold lacks the preconditions `spec_wf()` and `spec_consistent(id)`; with them everything is proved. Why they are needed: the note on `ArgMatches::get_one`.

### human spec lacks a precondition: `ArgMatches::get_one`

Gold lacks two preconditions; with them (`@given`) everything is proved. (1) `spec_wf()`: the ids and the matches are two lists of one length (`FlatMap`). The lists are private fields and every verified function keeps them in step, so no caller can break this; but it is an invariant, not a fact about the type, and on a map with more ids than values `FlatMap::get` indexes out of bounds (util/flat_map.rs, `get`: `&self.values[index]`). (2) `spec_consistent(id)`: a recorded type is the type of each of the values. Gold's `spec_type_ok` compares only the recorded type, but the code then downcasts the value with `expect` (`unwrap_downcast_ref`), which panics if they differ.

### human spec lacks a precondition: `Arg::short_aliases`, `Arg::visible_short_aliases`

Gold lacks the precondition that the iterator does not yield `-`; with it everything is proved. The code has `debug_assert!(s != '-', "short alias name cannot be `-`")`, which panics in a debug build. Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/preconditions.rs.

### human spec lacks a precondition: `Command::short_flag_aliases`, `Command::visible_short_flag_aliases`

Gold lacks the precondition that the iterator does not yield `-`, for the reason given for `Arg::short_aliases` (same `debug_assert!`, same reproducer).

### human spec lacks a precondition: `Command::args`

Gold lacks the precondition that the numbers given to the new entries fit in `usize`; with it everything is proved. Gold's comment says so ("Panics on display-order overflow are not stated: they would have to quantify over the iterator"). Without it a debug build panics and a release build wraps around. Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/display_order.rs. How many items there are is known only for an iterator that follows vstd's laws, so the condition asks for those too, and a stronger one than needed: positional arguments take no number.

### human spec lacks a precondition: `Command::mut_arg`, `Command::mut_group`, `Command::mut_subcommand`

Gold's precondition is too weak; with the right one everything is proved. Gold asks that `f` accepts some element with the given name; the code passes the first one to `f`. With two elements of one name (possible until the command is built), `f` may accept the second and panic on the first. Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/preconditions.rs. (Gold's own `ensures` says "the first argument with that id".)

### human spec lacks a precondition: `Command::mut_args`

Gold lacks the precondition that `f` can be called on every argument (gold's body is `external_body`, so nothing asked for it); with it everything is proved. Without it `f` may panic. Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/preconditions.rs.

### human spec lacks a precondition: `Command::mut_subcommands`

Gold lacks the precondition that `f` can be called on every subcommand (gold's body is `external_body`, so nothing asked for it); with it everything is proved. Without it `f` may panic. Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/preconditions.rs.

### human spec lacks a precondition: `Command::subcommands`

Gold lacks the precondition that the numbers given to the new entries fit in `usize`; with it everything is proved. Gold's comment says so ("Panics on display-order overflow are not stated: they would have to quantify over the iterator"). Without it a debug build panics and a release build wraps around. Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/display_order.rs. How many items there are is known only for an iterator that follows vstd's laws, so the condition asks for those too.

### human spec lacks a precondition: `Error::extend_context_unchecked`, `Error::get`, `Error::insert`, `Error::insert_context_unchecked`

Gold lacks the precondition `spec_wf()`: the kinds and the values are lists of one length (see `ArgMatches`). With it everything is proved.

### human spec lacks a precondition: `Error::remove`

Gold lacks two preconditions; with them everything is proved. (1) `spec_wf()`: the kinds and the values are lists of one length (see `ArgMatches`). (2) No kind occurs twice. Gold says that the kind is gone afterwards. `insert_context_unchecked` and `extend_context_unchecked` push without a check (their doc: "Does not verify if `ContextKind` is already present"), and `FlatMap::remove` removes the first entry only (util/flat_map.rs), so a second one would then be found. Both functions are crate-private and no caller in clap_builder adds a kind twice; outside the crate `Error::remove` always meets (2).

### human spec lacks a precondition: `FlatSet::retain`

Gold lacks the precondition that `f` can be called on every element (gold's body is `external_body`, so nothing asked for it); with it everything is proved. Without it `f` may panic.

### human spec lacks a precondition: `FlatSet::sort_by_key`

Gold lacks the preconditions of `slice::sort_by_key` (gold's body is `external_body`); with them everything is proved. `f` must be callable on every element, and vstd's contract, on which the verified one rests, asks for a lawful `Ord` and a key function that gives equal keys for equal elements. std: "May panic if the implementation of `Ord` for `K` does not implement a total order".

### human spec lacks a precondition: `MKeyMap::mut_args`

Gold lacks the precondition that `f` can be called on every argument (gold's body is `external_body`, so nothing asked for it); with it everything is proved. Without it `f` may panic. Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/preconditions.rs.

### human spec lacks a precondition: `MatchedArg::num_vals`

Not provable without a precondition: the number of values must fit in `usize` (the sum overflows otherwise, which panics in a debug build). With it everything is proved. It always holds in practice, since a value takes more than one byte of memory, but Verus has no such fact about `Vec<Vec<T>>`.

### human spec lacks a precondition: `write_dynamic_context`

Gold lacks the precondition `error.spec_wf()`, for the reason given for `Error` (it calls `Error::get`); with it everything is proved.

### human spec wrong: `AnyValue::downcast_into`

Gold is wrong when the value is shared (gold's body is `external_body`). It promises the value that the `AnyValue` holds. The code is `Arc::try_unwrap(value).unwrap_or_else(|arc| (*arc).clone())` (util/any_value.rs, `downcast_into`): if another `Arc` to the value exists, the result is what the user's `Clone` returns. Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/shared_values.rs. The verified contract: the value, or a clone of it.

### human spec wrong: `ArgMatches::remove_one`

Two differences. (1) Gold is wrong when the matches were cloned: `ArgMatches::clone` shares the parsed values, so `remove_one` gives a clone of the first value, not the value. Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/shared_values.rs. The verified contract: the first value, or a clone of it. (2) Gold lacks the preconditions `spec_wf()` and `spec_consistent(id)`, for the reasons given for `ArgMatches::get_one`.

### human spec wrong: `Arg::From<ref>::from`

Gold promises "every field the same" (`r@ == a@`); its body is `external_body`. That is false for `value_parser`: `ValueParser::clone` calls `clone_any` on a custom parser (builder/value_parser.rs), which runs the user's `Clone`. Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/arg_clone.rs (`Arg::from(&arg)` parses "value" to a different result than `arg`). For the lists of pairs (`aliases`, `requires`, `r_ifs`, `r_ifs_all`, `short_aliases`, `default_vals_ifs`) the claim is true but cannot be proved: Verus has no contract for the `Clone` of a tuple and rejects an assumed one ("does not support this builtin impl"). The verified contract states that every other field is the same, and the lengths of these lists.

### human spec wrong: `Extensions::remove`

Gold is wrong when the value is shared, for the reason given for `AnyValue::downcast_into`: cloning an `Extensions` (as cloning an `Arg` or `Command` does) shares its values.

### human spec wrong: `Styles::Default::default`

Gold is wrong with the `color` feature. Its comment says "Spec for the verified configuration (no `color` feature)": it claims `plain()`, but `Styles::default()` is `Self::styled()`, whose `color` branch (builder/styling.rs, `styled`) makes headers bold and underlined, errors bold red, and so on; gold's own contract of `styled` says the same (`StylesView::spec_styled()`). The verified contract is `ret@ == Styles::spec_styled()` in both configurations, and without `color` (where that is `plain()`) this obligation is proved.

### human spec wrong: `unwrap_downcast_into`

Gold is wrong when the value is shared, for the reason given for `AnyValue::downcast_into`, which this function calls.

### not provable: `Arg::aliases`

Not provable. Gold (trusted there: `external_body`) says for every `IntoIterator` that the added entries carry the flag the closure sets. The body is `self.aliases.extend(iter.map(closure))`, and vstd ties the items of `Map` to the closure only if the inner iterator follows vstd's iterator laws (`map_postcondition`; `obeys_prophetic_iter_laws`), which nothing says of a caller's iterator. The verified contract has gold's other two clauses unconditionally, and for lawful iterators (all of std's that vstd describes) it is stronger than gold: exactly the converted items, in order.

### not provable: `Arg::requires_all`

Not provable, for the reason given for `Arg::aliases` (here the closure pairs each id with `ArgPredicate::IsPresent`, and `requires_ifs` consumes the `Map`).

### not provable: `Arg::visible_aliases`

Not provable, for the reason given for `Arg::aliases`.

### not provable: `Command::aliases`

Not provable, for the reason given for `Arg::aliases`.

### not provable: `Command::visible_aliases`

Not provable, for the reason given for `Arg::aliases`.

### same promise in other terms: `OsStr::PartialEq<String>::eq`

The same promise in other words, not a missing one. Gold: the platform string is `spec_os_str_new` of the `String`. The verified contract: it is that of a `str` with the `String`'s text, which is what the code compares. The two agree if `OsStr::new` gives a `String` and a `str` of one text the same result, which std does (both are `s.as_ref()`), but neither spec assumes it for `String`. With that fact, and that some `str` has the `String`'s text (`as_str` gives one), everything is proved.

### same promise in other terms: `String::PartialEq<OsStr>::eq`

The same promise in other words, not a missing one. Gold: the platform string is `spec_os_str_new` of the `String`. The verified contract: it is that of a `str` with the `String`'s text, which is what the code compares. The two agree if `OsStr::new` gives a `String` and a `str` of one text the same result, which std does (both are `s.as_ref()`), but neither spec assumes it for `String`. With that fact, and that some `str` has the `String`'s text (`as_str` gives one), everything is proved.

## All rows

### src/builder/action.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `ArgAction::default_missing_value` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `ArgAction::default_value` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `ArgAction::default_value_parser` | new contract (outside Verus in STEP2) | a function that the human specifies uses it, or it belongs to the same block | support | verified by Verus |

### src/builder/app_settings.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `AppFlags::BitOr::bitor` | changed: the result is the union of the two sets (`BitOrSpecImpl`) | STEP2 promised nothing about the result | a, b | Claude ⇒ gold: proved |
| `AppFlags::insert` | changed: the result is the union of the two sets | STEP2 said it per setting only | a, b | Claude ⇒ gold: proved |
| `AppFlags::is_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `AppFlags::set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `AppFlags::unset` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |

### src/builder/arg.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `Arg::Default::default` | new function: handwritten `Default` (derived before), so that its result is proved instead of assumed | Verus (see VERIFICATION.md, "Changes to the code") | support | verified by Verus |
| `Arg::From<ref>::from` | new contract (verified without one in STEP2) | the human specifies it; human spec wrong | a, c | Claude ⇒ gold: UNPROVED; note `claude_implies_gold__Arg__From_ref__from`, `verus_fixed/repro/issues/tests/arg_clone.rs` |
| `Arg::_build` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Arg::aliases` | changed: says exactly which items are added/stored (all the converted ones, in order) for an iterator that follows vstd's laws | STEP2 only said that the old ones stay, or nothing about the new value; not provable | a, c | Claude ⇒ gold: UNPROVED; note `claude_implies_gold__Arg__aliases` |
| `Arg::default_missing_value` | changed: states the stored list for a value and for a reset | STEP2 did not describe the stored value | a | Claude ⇒ gold: proved |
| `Arg::default_missing_value_os` | changed: one value, the converted `val` | STEP2 did not describe the stored value | a | Claude ⇒ gold: proved |
| `Arg::default_missing_values` | changed: says exactly which items are added/stored (all the converted ones, in order) for an iterator that follows vstd's laws | STEP2 only said that the old ones stay, or nothing about the new value | a | Claude ⇒ gold: proved |
| `Arg::default_missing_values_os` | changed: says exactly which items are added/stored (all the converted ones, in order) for an iterator that follows vstd's laws | STEP2 only said that the old ones stay, or nothing about the new value | a | Claude ⇒ gold: proved |
| `Arg::default_value` | changed: states the stored list for a value and for a reset | STEP2 did not describe the stored value | a | Claude ⇒ gold: proved |
| `Arg::default_value_if` | changed: the conditional default holds exactly the converted value | STEP2 only said whether there is one | a | Claude ⇒ gold: proved |
| `Arg::default_value_if_os` | changed: the conditional default holds exactly the converted value | STEP2 only said whether there is one | a | Claude ⇒ gold: proved |
| `Arg::default_value_ifs` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Arg::default_value_ifs_os` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Arg::default_value_os` | changed: one value, the converted `val` | STEP2 did not describe the stored value | a | Claude ⇒ gold: proved |
| `Arg::default_values` | changed: says exactly which items are added/stored (all the converted ones, in order) for an iterator that follows vstd's laws | STEP2 only said that the old ones stay, or nothing about the new value | a | Claude ⇒ gold: proved |
| `Arg::default_values_ifs` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Arg::default_values_os` | changed: says exactly which items are added/stored (all the converted ones, in order) for an iterator that follows vstd's laws | STEP2 only said that the old ones stay, or nothing about the new value | a | Claude ⇒ gold: proved |
| `Arg::get_aliases` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Arg::get_all_aliases` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Arg::get_all_short_aliases` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Arg::get_help_heading` | changed: exact result | STEP2 only covered an unset heading (closure without a contract) | a | Claude ⇒ gold: proved |
| `Arg::get_long_and_visible_aliases` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Arg::get_short_and_visible_aliases` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Arg::get_value_hint` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Arg::get_value_parser` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Arg::get_visible_aliases` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Arg::get_visible_short_aliases` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Arg::is_takes_value_set` | changed: exact result, also when `num_args` is unset (then `true`) | STEP2 only covered `num_args` set (closure without a contract) | a | Claude ⇒ gold: proved |
| `Arg::raw` | changed: exact `num_args`: `1..` if none was set | STEP2 only said that there is one (closure without a contract) | a | Claude ⇒ gold: proved |
| `Arg::requires_all` | changed: says exactly which items are added/stored (all the converted ones, in order) for an iterator that follows vstd's laws | STEP2 only said that the old ones stay, or nothing about the new value; not provable | a, c | Claude ⇒ gold: UNPROVED; note `claude_implies_gold__Arg__requires_all` |
| `Arg::requires_ifs` | changed: says exactly which requirements are added, for a lawful iterator | STEP2 only said that the old ones stay | a | Claude ⇒ gold: proved |
| `Arg::setting` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Arg::short_aliases` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__Arg__*short_aliases`, `verus_fixed/repro/issues/tests/preconditions.rs` |
| `Arg::unset_setting` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Arg::value_hint` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Arg::value_name` | changed: states the stored list for a value and for a reset | STEP2 did not describe the stored value | a | Claude ⇒ gold: proved |
| `Arg::value_names` | changed: says exactly which items are added/stored (all the converted ones, in order) for an iterator that follows vstd's laws | STEP2 only said that the old ones stay, or nothing about the new value | a | Claude ⇒ gold: proved |
| `Arg::visible_aliases` | changed: says exactly which items are added/stored (all the converted ones, in order) for an iterator that follows vstd's laws | STEP2 only said that the old ones stay, or nothing about the new value; not provable | a, c | Claude ⇒ gold: UNPROVED; note `claude_implies_gold__Arg__visible_aliases` |
| `Arg::visible_short_aliases` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__Arg__*short_aliases`, `verus_fixed/repro/issues/tests/preconditions.rs` |

### src/builder/arg_group.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `ArgGroup::Default::default` | new function: handwritten `Default` (derived before), so that its result is proved instead of assumed | Verus (see VERIFICATION.md, "Changes to the code") | support | verified by Verus |
| `ArgGroup::From<ref>::from` | new contract (verified without one in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `ArgGroup::args` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `ArgGroup::conflicts_with_all` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `ArgGroup::is_multiple` | changed: `*final(self) == *old(self)` instead of equality of the views | the human spec promises that nothing changes; stronger than before | a | Claude ⇒ gold: proved |
| `ArgGroup::requires_all` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |

### src/builder/arg_settings.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `ArgFlags::BitOr::bitor` | changed: the result is the union of the two sets (`BitOrSpecImpl`) | STEP2 promised nothing about the result | a, b | Claude ⇒ gold: proved |
| `ArgFlags::Default::default` | new function: handwritten `Default` (derived before), so that its result is known: `Arg` contains one | Verus (see VERIFICATION.md, "Changes to the code") | support | verified by Verus |
| `ArgFlags::insert` | changed: the result is the union of the two sets | STEP2 said it per setting only | a, b | Claude ⇒ gold: proved |
| `ArgFlags::is_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `ArgFlags::set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `ArgFlags::unset` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |

### src/builder/command.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `Command::Default::default` | changed: `hidden` is described too: no extensions, nothing deferred, not built | STEP2 left the opaque part of the view open | a, b | Claude ⇒ gold: proved |
| `Command::Index<ref_Id>::index` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::about` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::after_help` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::after_long_help` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::alias` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::aliases` | changed: says exactly which items are added/stored (all the converted ones, in order) for an iterator that follows vstd's laws | STEP2 only said that the old ones stay, or nothing about the new value; not provable | a, b, c | Claude ⇒ gold: UNPROVED; note `claude_implies_gold__Command__aliases` |
| `Command::aliases_to` | new contract (outside Verus in STEP2) | a function that the human specifies uses it, or it belongs to the same block | support | verified by Verus |
| `Command::allow_external_subcommands` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::allow_hyphen_values` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::allow_missing_positional` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::allow_negative_numbers` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::arg` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::arg_internal` | changed: exact help heading: the argument's, or the current one | STEP2 only said that there is one (closure without a contract) | a, b | Claude ⇒ gold: proved |
| `Command::arg_required_else_help` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::args` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__Command__args`, `verus_fixed/repro/issues/tests/display_order.rs` |
| `Command::args_conflicts_with_subcommands` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::args_override_self` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::author` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::before_help` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::before_long_help` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::bin_name` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::color` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved (default only) |
| `Command::color_help` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::contains_short` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::disable_colored_help` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::disable_help_flag` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::disable_help_subcommand` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::disable_version_flag` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::display_name` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::display_order` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::dont_collapse_args_in_usage` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::dont_delimit_trailing_values` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::external_subcommand_value_parser` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::find` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::find_group` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::find_long_subcmd` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::find_short_subcmd` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::find_subcommand` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::find_subcommand_mut` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::flatten_help` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::get_about` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::get_after_help` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::get_after_long_help` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::get_all_aliases` | new contract (verified without one in STEP2) | its verified callers need it | support | verified by Verus |
| `Command::get_all_long_flag_aliases` | new contract (verified without one in STEP2) | its verified callers need it | support | verified by Verus |
| `Command::get_all_short_flag_aliases` | new contract (verified without one in STEP2) | its verified callers need it | support | verified by Verus |
| `Command::get_arguments` | new contract (verified without one in STEP2) | its verified callers need it | support | verified by Verus |
| `Command::get_author` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::get_before_help` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::get_before_long_help` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::get_bin_name` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::get_bin_name_fallback` | changed: exact result: the bin name, or the name | STEP2 only covered a set bin name | a, b | Claude ⇒ gold: proved |
| `Command::get_color` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::get_display_name` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::get_display_order` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::get_external_subcommand_value_parser` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::get_groups` | new contract (verified without one in STEP2) | its verified callers need it | support | verified by Verus |
| `Command::get_help_template` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved (default only) |
| `Command::get_keymap` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::get_long_about` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::get_long_flag` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::get_long_version` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::get_max_term_width` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved (default only) |
| `Command::get_name` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::get_name_and_visible_aliases` | changed: exact list: the name, then the visible aliases | STEP2 only described the first element | a, b | Claude ⇒ gold: proved |
| `Command::get_next_help_heading` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::get_opts` | new contract (outside Verus in STEP2) | a function that the human specifies uses it, or it belongs to the same block | support | verified by Verus |
| `Command::get_overridden_usage` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::get_override_help` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::get_positionals` | new contract (outside Verus in STEP2) | a function that the human specifies uses it, or it belongs to the same block | support | verified by Verus |
| `Command::get_short_flag` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::get_styles` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::get_subcommand_help_heading` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::get_subcommand_value_name` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::get_subcommands` | new contract (verified without one in STEP2) | its verified callers need it | support | verified by Verus |
| `Command::get_subcommands_mut` | new contract (verified without one in STEP2) | its verified callers need it | support | verified by Verus |
| `Command::get_term_width` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved (default only) |
| `Command::get_usage_name` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved (default only) |
| `Command::get_usage_name_fallback` | changed: exact result: the bin name, or the name | STEP2 only covered a set bin name | a, b | Claude ⇒ gold: proved |
| `Command::get_version` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::get_visible_aliases` | new contract (verified without one in STEP2) | its verified callers need it | support | verified by Verus |
| `Command::global_setting` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::group` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::groups` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::has_positionals` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::has_subcommands` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::has_visible_subcommands` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved (default only) |
| `Command::help_expected` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::help_template` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved (default only) |
| `Command::hide` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::hide_possible_values` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::ignore_errors` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::infer_long_args` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::infer_subcommands` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_allow_external_subcommands_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_allow_hyphen_values_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_allow_missing_positional_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_allow_negative_numbers_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_arg_required_else_help_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_args_conflicts_with_subcommands_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_args_override_self` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_disable_colored_help_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_disable_help_flag_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_disable_help_subcommand_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_disable_version_flag_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_dont_collapse_args_in_usage_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_dont_delimit_trailing_values_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_flatten_help_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_hide_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_ignore_errors_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_infer_long_args_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_infer_subcommands_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_multicall_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_next_line_help_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_no_binary_name_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_propagate_version_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_subcommand_negates_reqs_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_subcommand_precedence_over_arg_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_subcommand_required_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::is_trailing_var_arg_set` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::long_about` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::long_flag` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::long_flag_alias` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::long_flag_aliases` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::long_flag_aliases_to` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::long_help_exists` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::long_version` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::max_term_width` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::multicall` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::mut_arg` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__Command__mut_*`, `verus_fixed/repro/issues/tests/preconditions.rs` |
| `Command::mut_args` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__Command__mut_args`, `verus_fixed/repro/issues/tests/preconditions.rs` |
| `Command::mut_group` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__Command__mut_*`, `verus_fixed/repro/issues/tests/preconditions.rs` |
| `Command::mut_subcommand` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__Command__mut_*`, `verus_fixed/repro/issues/tests/preconditions.rs` |
| `Command::mut_subcommands` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__Command__mut_subcommands`, `verus_fixed/repro/issues/tests/preconditions.rs` |
| `Command::name` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::new` | changed: `hidden` is described too: no extensions, nothing deferred, not built | STEP2 left the opaque part of the view open | a, b | Claude ⇒ gold: proved |
| `Command::next_display_order` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::next_help_heading` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::next_line_help` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::no_binary_name` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::override_help` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::override_usage` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::propagate_version` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::set` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::set_bin_name` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::setting` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::short_flag` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::short_flag_alias` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::short_flag_aliases` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__Command__*short_flag_aliases` |
| `Command::short_flag_aliases_to` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::styles` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved (default only) |
| `Command::subcommand` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::subcommand_help_heading` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::subcommand_internal` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::subcommand_negates_reqs` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::subcommand_precedence_over_arg` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::subcommand_required` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::subcommand_value_name` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::subcommands` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__Command__subcommands`, `verus_fixed/repro/issues/tests/display_order.rs` |
| `Command::term_width` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::trailing_var_arg` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::unroll_args_in_group` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::unset_global_setting` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::unset_setting` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::version` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::visible_alias` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::visible_aliases` | changed: says exactly which items are added/stored (all the converted ones, in order) for an iterator that follows vstd's laws | STEP2 only said that the old ones stay, or nothing about the new value; not provable | a, b, c | Claude ⇒ gold: UNPROVED; note `claude_implies_gold__Command__visible_aliases` |
| `Command::visible_long_flag_alias` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::visible_long_flag_aliases` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `Command::visible_short_flag_alias` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `Command::visible_short_flag_aliases` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__Command__*short_flag_aliases` |

### src/builder/ext.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `Extensions::get` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Extensions::remove` | new contract (outside Verus in STEP2) | the human specifies it; human spec wrong | a, c | Claude ⇒ gold: UNPROVED; note `claude_implies_gold__Extensions__remove` |
| `Extensions::set` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |

### src/builder/os_str.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `Inner::Clone::clone` | new function: handwritten `Clone` (derived before) so that `OsStr`'s clone is exact | Verus (see VERIFICATION.md, "Changes to the code") | support | verified by Verus |
| `Inner::Default::default` | new contract (outside Verus in STEP2) | the human specifies it | a | verified by Verus |
| `Inner::as_os_str` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Inner::from_static_ref` | changed: restated: the platform string is wrapped by a named constructor function | the type is no longer opaque; same meaning | a | verified by Verus |
| `Inner::into_os_string` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `OsStr::Deref::deref` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `OsStr::PartialEq<String>::eq` | new contract, through `PartialEqSpecImpl` (outside Verus in STEP2) | see the note; same promise in other terms | c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__OsStr__PartialEq_String__eq` |
| `OsStr::as_os_str` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `OsStr::from_static_ref` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `OsStr::to_os_string` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `OsString::From<OsStr_ffi_OsString>::from` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `String::PartialEq<OsStr>::eq` | new contract, through `PartialEqSpecImpl` (outside Verus in STEP2) | see the note; same promise in other terms | c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__String__PartialEq_OsStr__eq` |

### src/builder/possible_value.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `PossibleValue::Default::default` | new function: handwritten `Default` (derived before), so that its result is proved instead of assumed | Verus (see VERIFICATION.md, "Changes to the code") | support | verified by Verus |
| `PossibleValue::aliases` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `PossibleValue::get_visible_quoted_name` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved (default only) |
| `PossibleValue::matches` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |

### src/builder/resettable.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `Option::IntoResettable<OsStr_ref_str>::into_resettable` | changed: restated: `spec_from_str` takes the `&'static str` instead of its characters | `OsStr` is no longer opaque; equal texts still give equal values (`OsStr::lemma_spec_from_str_text`) | a | Claude ⇒ gold: proved |

### src/builder/str.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `OsString::From<Str_ffi_OsString>::from` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Str::Default::default` | new function: handwritten `Default` (derived before), so that its result is proved instead of assumed | Verus (see VERIFICATION.md, "Changes to the code") | support | verified by Verus |
| `Str::into_inner` | changed: says that the inner value holds the string | needed by the verified conversions to `OsStr` | a | Claude ⇒ gold: proved |
| `Vec::From<Str_u8>::from` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |

### src/builder/styled_str.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `& StyledStr::Default<ref>::default` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `StyledStr::Default::default` | new function: handwritten `Default` (derived before), so that its result is proved instead of assumed | Verus (see VERIFICATION.md, "Changes to the code") | support | verified by Verus |
| `StyledStr::Write::write_char` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `StyledStr::Write::write_str` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `StyledStr::as_styled_str` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved (default only) |
| `StyledStr::indent` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved (default only) |
| `StyledStr::is_empty` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved (default only) |
| `StyledStr::push_styled` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `StyledStr::replace_newline_var` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved (default only) |
| `StyledStr::trim_end` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `StyledStr::trim_start_lines` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `StyledStr::wrap` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved (default only) |

### src/builder/styling.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `& Styles::Default<ref>::default` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Styles::Default::default` | new contract (outside Verus in STEP2) | the human specifies it; human spec wrong | a, c | Claude ⇒ gold: proved (std), UNPROVED (default); note `claude_implies_gold__Styles__Default__default` |
| `Styles::styled` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |

### src/builder/value_hint.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `ValueHint::Default::default` | new function: handwritten `Default` (derived before), so that its result is proved instead of assumed | Verus (see VERIFICATION.md, "Changes to the code") | support | verified by Verus |
| `ValueHint::FromStr::from_str` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |

### src/builder/value_parser.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `MapValueParser::new` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `OsString::ValueParserFactory<ffi_OsString>::value_parser` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `OsStringValueParser::TypedValueParser::parse` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `PathBuf::ValueParserFactory::value_parser` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `PathBufValueParser::TypedValueParser::parse` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `PossibleValuesParser::From<I>::from` | new contract (outside Verus in STEP2) | a function that the human specifies uses it, or it belongs to the same block | support | verified by Verus |
| `PossibleValuesParser::new` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `RangedI64ValueParser::Default<T>::default` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `RangedI64ValueParser::From<B_T>::from` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `RangedI64ValueParser::new` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `RangedI64ValueParser::range` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `RangedU64ValueParser::Default<T>::default` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `RangedU64ValueParser::From<B_T>::from` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `RangedU64ValueParser::new` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `RangedU64ValueParser::range` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `String::ValueParserFactory::value_parser` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `UnknownArgumentValueParser::and_suggest` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `UnknownArgumentValueParser::suggest` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `UnknownArgumentValueParser::suggest_arg` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `ValueParser::From<P>::from` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `ValueParser::From<P_C>::from` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `ValueParser::From<RangeFrom_i64>::from` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `ValueParser::From<RangeFull>::from` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `ValueParser::From<RangeInclusive_i64>::from` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `ValueParser::From<RangeToInclusive_i64>::from` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `ValueParser::From<RangeTo_i64>::from` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `ValueParser::From<Range_i64>::from` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `ValueParser::From<Vec_P>::from` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `ValueParser::bool` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `ValueParser::new` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `ValueParser::os_string` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `ValueParser::path_buf` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `ValueParser::string` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `ValueParser::type_id` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `bool::ValueParserFactory::value_parser` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `bound_cloned` | new function: new helper: `Bound::cloned` has no contract in vstd | Verus (see VERIFICATION.md, "Changes to the code") | support | verified by Verus |
| `bounds_contain_i64` | new function: new helper: `RangeBounds::contains` on a pair of bounds has no contract in vstd | Verus (see VERIFICATION.md, "Changes to the code") | support | verified by Verus |
| `bounds_contain_u64` | new function: new helper: `RangeBounds::contains` on a pair of bounds has no contract in vstd | Verus (see VERIFICATION.md, "Changes to the code") | support | verified by Verus |
| `i16::ValueParserFactory::value_parser` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `i32::ValueParserFactory::value_parser` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `i64::ValueParserFactory::value_parser` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `i8::ValueParserFactory::value_parser` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `u16::ValueParserFactory::value_parser` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `u32::ValueParserFactory::value_parser` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `u64::ValueParserFactory::value_parser` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `u8::ValueParserFactory::value_parser` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |

### src/derive.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `Args::augment_args` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Args::augment_args_for_update` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `FromArgMatches::from_arg_matches` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `FromArgMatches::update_from_arg_matches` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Infallible::FromArgMatches::from_arg_matches` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Infallible::FromArgMatches::update_from_arg_matches` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Infallible::Subcommand::augment_subcommands` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Infallible::Subcommand::augment_subcommands_for_update` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Infallible::Subcommand::has_subcommand` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Subcommand::augment_subcommands` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Subcommand::augment_subcommands_for_update` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Subcommand::has_subcommand` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |

### src/error/context.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `ContextKind::as_str` | changed: a text that is returned is not empty | the human spec promises it | a | Claude ⇒ gold: proved (default only) |

### src/error/format.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `get_help_flag` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `put_usage` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `singular_or_plural` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `start_error` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `try_help` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `write_dynamic_context` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, c | Claude ⇒ gold: needs a precondition (default only); note `claude_implies_gold__write_dynamic_context` |
| `write_values_list` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved (default only) |

### src/error/kind.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `ErrorKind::as_str` | changed: a text that is returned is not empty | the human spec promises it | a | Claude ⇒ gold: proved |

### src/error/mod.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `Backtrace::new` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::From<fmt_Error_F>::from` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::From<io_Error_F>::from` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::apply` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::argument_conflict` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::display_help` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::display_help_error` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::display_version` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::empty_value` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::exit_code` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::extend_context_unchecked` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition (default only); note `claude_implies_gold__Error__*` |
| `Error::for_app` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::get` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition (default only); note `claude_implies_gold__Error__*` |
| `Error::insert` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition (default only); note `claude_implies_gold__Error__*` |
| `Error::insert_context_unchecked` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition (default only); note `claude_implies_gold__Error__*` |
| `Error::invalid_subcommand` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::invalid_utf8` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::invalid_value` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::kind` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::missing_required_argument` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::missing_subcommand` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::new` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::no_equals` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::raw` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::remove` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition (default only); note `claude_implies_gold__Error__remove` |
| `Error::set_color` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::set_colored_help` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::set_help_flag` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::set_message` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::set_source` | new contract (outside Verus in STEP2) | a function that the human specifies uses it, or it belongs to the same block | support | verified by Verus |
| `Error::set_styles` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::stream` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::subcommand_conflict` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::too_few_values` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::too_many_values` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::unknown_argument` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::unnecessary_double_dash` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::unrecognized_subcommand` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::use_stderr` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::value_validation` | new contract (outside Verus in STEP2) | a function that the human specifies uses it, or it belongs to the same block | support | verified by Verus |
| `Error::with_cmd` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Error::wrong_number_of_values` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Message::format` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Message::formatted` | new contract (outside Verus in STEP2) | a function that the human specifies uses it, or it belongs to the same block | support | verified by Verus |

### src/mkeymap.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `MKeyMap::Index<ref_KeyType>::index` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `MKeyMap::_build` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `MKeyMap::args` | new contract (verified without one in STEP2) | its verified callers need it | support | verified by Verus |
| `MKeyMap::contains` | new contract (verified without one in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `MKeyMap::get` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `MKeyMap::mut_args` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__MKeyMap__mut_args`, `verus_fixed/repro/issues/tests/preconditions.rs` |
| `MKeyMap::push` | contract unchanged | same promise in other terms: bridging proof in `spec_proofs.rs` | b | Claude ⇒ gold: proved |
| `MKeyMap::remove_by_name` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `append_keys` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |

### src/output/fmt.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `Colorizer::new` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `Colorizer::with_content` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |

### src/output/help_template.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `HelpTemplate::get_spaces` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved (default only) |
| `option_sort_key` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved (default only) |
| `pluralize` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved (default only) |
| `positional_sort_key` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved (default only) |
| `should_show_arg` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved (default only) |
| `should_show_subcommand` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved (default only) |

### src/output/textwrap/core.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `ch_width` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved (default only) |

### src/parser/arg_matcher.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `ArgMatcher::add_index_to` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__ArgMatcher__*` |
| `ArgMatcher::add_val_to` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__ArgMatcher__*` |
| `ArgMatcher::check_explicit` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__ArgMatcher__*` |
| `ArgMatcher::contains` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `ArgMatcher::entry` | new contract (outside Verus in STEP2) | a function that the human specifies uses it, or it belongs to the same block | support | verified by Verus |
| `ArgMatcher::get` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__ArgMatcher__*` |
| `ArgMatcher::get_mut` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__ArgMatcher__*` |
| `ArgMatcher::into_inner` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `ArgMatcher::needs_more_vals` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `ArgMatcher::new` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `ArgMatcher::pending_arg_id` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `ArgMatcher::remove` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__ArgMatcher__*` |
| `ArgMatcher::start_custom_group` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__ArgMatcher__start_custom_group` |
| `ArgMatcher::start_trailing` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `ArgMatcher::subcommand` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `ArgMatcher::subcommand_name` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `ArgMatcher::take_pending` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |

### src/parser/error.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `MatchesError::unwrap` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |

### src/parser/features/suggestions.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `did_you_mean` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved (std only) |

### src/parser/matches/arg_matches.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `ArgMatches::args_present` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `ArgMatches::contains_id` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `ArgMatches::get_arg` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__ArgMatches__*` |
| `ArgMatches::get_count` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__ArgMatches__get_count` |
| `ArgMatches::get_flag` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__ArgMatches__get_flag` |
| `ArgMatches::get_one` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__ArgMatches__get_one` |
| `ArgMatches::get_subcommand` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `ArgMatches::index_of` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__ArgMatches__*` |
| `ArgMatches::is_valid_subcommand` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `ArgMatches::remove_one` | new contract (outside Verus in STEP2) | the human specifies it; human spec wrong | a, b, c | Claude ⇒ gold: UNPROVED; note `claude_implies_gold__ArgMatches__remove_one`, `verus_fixed/repro/issues/tests/shared_values.rs` |
| `ArgMatches::remove_subcommand` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `ArgMatches::subcommand` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `ArgMatches::subcommand_matches` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `ArgMatches::subcommand_name` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `ArgMatches::try_clear_id` | new contract (outside Verus in STEP2) | a function that the human specifies uses it, or it belongs to the same block | support | verified by Verus |
| `ArgMatches::try_contains_id` | new contract (outside Verus in STEP2) | a function that the human specifies uses it, or it belongs to the same block | support | verified by Verus |
| `ArgMatches::try_get_arg` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__ArgMatches__*` |
| `ArgMatches::try_get_arg_t` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__ArgMatches__*` |
| `ArgMatches::try_get_one` | new contract (outside Verus in STEP2) | a function that the human specifies uses it, or it belongs to the same block | support | verified by Verus |
| `ArgMatches::try_remove_arg_t` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__ArgMatches__*` |
| `ArgMatches::try_remove_one` | new contract (outside Verus in STEP2) | a function that the human specifies uses it, or it belongs to the same block | support | verified by Verus |
| `ArgMatches::value_source` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__ArgMatches__*` |
| `ArgMatches::verify_arg` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `ArgMatches::verify_arg_t` | new contract (outside Verus in STEP2) | a function that the human specifies uses it, or it belongs to the same block | support | verified by Verus |
| `unwrap_downcast_into` | new contract (outside Verus in STEP2) | the human specifies it; human spec wrong | a, c | Claude ⇒ gold: UNPROVED; note `claude_implies_gold__unwrap_downcast_into` |
| `unwrap_downcast_ref` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |

### src/parser/matches/matched_arg.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `MatchedArg::append_val` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `MatchedArg::check_explicit` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `MatchedArg::first` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `MatchedArg::get_index` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `MatchedArg::infer_type_id` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `MatchedArg::into_first` | new function: new helper: first value, in place of `into_vals_flatten().next()` | Verus (see VERIFICATION.md, "Changes to the code") | support | verified by Verus |
| `MatchedArg::into_vals` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `MatchedArg::new_arg` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `MatchedArg::new_external` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `MatchedArg::new_group` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `MatchedArg::new_val_group` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `MatchedArg::num_vals` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, b, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__MatchedArg__num_vals` |
| `MatchedArg::num_vals_last_group` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `MatchedArg::push_index` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `MatchedArg::set_source` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `MatchedArg::source` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `MatchedArg::type_id` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |

### src/util/any_value.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `AnyValue::downcast_into` | new contract (outside Verus in STEP2) | the human specifies it; human spec wrong | a, c | Claude ⇒ gold: UNPROVED; note `claude_implies_gold__AnyValue__downcast_into`, `verus_fixed/repro/issues/tests/shared_values.rs` |
| `AnyValue::downcast_ref` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `AnyValue::new` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `AnyValue::type_id` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `AnyValueId::of` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |

### src/util/color.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `ColorChoice::ValueEnum::to_possible_value` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `ColorChoice::ValueEnum::value_variants` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |

### src/util/escape.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `Escape::needs_escaping` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |

### src/util/flat_map.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `Entry::or_insert` | new contract (outside Verus in STEP2) | a function that the human specifies uses it, or it belongs to the same block | support | verified by Verus |
| `Entry::or_insert_with` | new contract (outside Verus in STEP2) | a function that the human specifies uses it, or it belongs to the same block | support | verified by Verus |
| `FlatMap::Default<K_V>::default` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `FlatMap::contains_key` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `FlatMap::entry` | new contract (outside Verus in STEP2) | a function that the human specifies uses it, or it belongs to the same block | support | verified by Verus |
| `FlatMap::extend_unchecked` | new contract (outside Verus in STEP2) | a function that the human specifies uses it, or it belongs to the same block | support | verified by Verus |
| `FlatMap::get` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `FlatMap::get_mut` | new contract (outside Verus in STEP2) | a function that the human specifies uses it, or it belongs to the same block | support | verified by Verus |
| `FlatMap::insert` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `FlatMap::insert_unchecked` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `FlatMap::is_empty` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `FlatMap::keys` | new contract (outside Verus in STEP2) | a function that the human specifies uses it, or it belongs to the same block | support | verified by Verus |
| `FlatMap::new` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `FlatMap::remove` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `FlatMap::remove_entry` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `FlatMap::values` | new contract (outside Verus in STEP2) | a function that the human specifies uses it, or it belongs to the same block | support | verified by Verus |

### src/util/flat_set.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `FlatSet::Default<T>::default` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `FlatSet::contains` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `FlatSet::insert` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `FlatSet::into_vec` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `FlatSet::is_empty` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `FlatSet::new` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `FlatSet::retain` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__FlatSet__retain` |
| `FlatSet::sort_by_key` | new contract (outside Verus in STEP2) | the human specifies it; human spec lacks a precondition | a, c | Claude ⇒ gold: needs a precondition; note `claude_implies_gold__FlatSet__sort_by_key` |

### src/util/graph.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `Child::new` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |
| `ChildGraph::contains` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `ChildGraph::insert` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `ChildGraph::insert_child` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |
| `ChildGraph::with_capacity` | new contract (outside Verus in STEP2) | the human specifies it | a, b | Claude ⇒ gold: proved |

### src/util/id.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `Id::Default::default` | new function: handwritten `Default` (derived before), so that its result is known: `Arg` and `ArgGroup` contain one | Verus (see VERIFICATION.md, "Changes to the code") | support | verified by Verus |

### src/util/mod.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `eq_ignore_case` | new contract (outside Verus in STEP2) | a function that the human specifies uses it, or it belongs to the same block | support | verified by Verus |

### src/util/str_to_bool.rs

| function | change vs STEP2 | why | category | evidence |
|---|---|---|---|---|
| `str_to_bool` | new contract (outside Verus in STEP2) | the human specifies it | a | Claude ⇒ gold: proved |

## Contracts given through vstd's `..SpecImpl` traits

vstd states the contracts of some trait methods (`From::from`, `==`, `|`, `AsRef::as_ref`, ...) through an extra trait impl instead of
`ensures`. The tables above do not count these; the comparison with the human spec does. None was removed or weakened.
"Promises nothing" means `obeys_.. == false`: the function states its result in its own `ensures`, or only that it returns.

| impl | for | file | change vs STEP2 | contract now |
|---|---|---|---|---|
| `BitOrSpecImpl` | `AppFlags` | src/builder/app_settings.rs | STEP2 promised nothing | `{self.spec_or(rhs)}` |
| `BitOrSpecImpl` | `ArgFlags` | src/builder/arg_settings.rs | STEP2 promised nothing | `{self.spec_or(rhs)}` |
| `IndexSpecImpl<&Id>` | `Command` | src/builder/command.rs | new | `{exists\|i:int\|0<=i<self@.args.len()&&(#[trigger]self@.args[i])@.id.spec_as_str()@==id.spec_as_str()@}` |
| `AsRefSpecImpl<std::ffi::OsStr>` | `OsStr` | src/builder/os_str.rs | new | `{self.spec_as_os_str()}` |
| `BorrowSpecImpl<std::ffi::OsStr>` | `OsStr` | src/builder/os_str.rs | new | `{self.spec_as_os_str()}` |
| `FromSpecImpl<&&std::ffi::OsStr>` | `OsStr` | src/builder/os_str.rs | new | `{OsStr::spec_from_static(*v)}` |
| `FromSpecImpl<&&str>` | `OsStr` | src/builder/os_str.rs | new | `{OsStr::spec_from_str(*v)}` |
| `FromSpecImpl<&OsStr>` | `OsStr` | src/builder/os_str.rs | new | `{*v}` |
| `FromSpecImpl<&Str>` | `OsStr` | src/builder/os_str.rs | new | `{OsStr::spec_from_str(v.spec_as_str())}` |
| `FromSpecImpl<&std::ffi::OsStr>` | `OsStr` | src/builder/os_str.rs | new | `{OsStr::spec_from_static(v)}` |
| `FromSpecImpl<&str>` | `OsStr` | src/builder/os_str.rs | new | `{OsStr::spec_from_str(v)}` |
| `FromSpecImpl<OsStr>` | `std::ffi::OsString` | src/builder/os_str.rs | new | promises nothing |
| `FromSpecImpl<Str>` | `OsStr` | src/builder/os_str.rs | new | `{OsStr::spec_from_str(v.spec_as_str())}` |
| `PartialEqSpecImpl` | `OsStr` | src/builder/os_str.rs | new | `{self.spec_as_os_str()==other.spec_as_os_str()}` |
| `PartialEqSpecImpl<&std::ffi::OsStr>` | `OsStr` | src/builder/os_str.rs | new | `{self.spec_as_os_str()==*other}` |
| `PartialEqSpecImpl<&str>` | `OsStr` | src/builder/os_str.rs | new | `{self.spec_as_os_str()==crate::trusted::spec_os_str_new(*other)}` |
| `PartialEqSpecImpl<OsStr>` | `&std::ffi::OsStr` | src/builder/os_str.rs | new | `{other.spec_as_os_str()==*self}` |
| `PartialEqSpecImpl<OsStr>` | `&str` | src/builder/os_str.rs | new | `{other.spec_as_os_str()==crate::trusted::spec_os_str_new(*self)}` |
| `PartialEqSpecImpl<OsStr>` | `String` | src/builder/os_str.rs | new | `{exists\|s:&str\|#[trigger]s@==self@&&other.spec_as_os_str()==crate::trusted::spec_os_str_new(s)}` |
| `PartialEqSpecImpl<OsStr>` | `std::ffi::OsString` | src/builder/os_str.rs | new | `{other.spec_as_os_str()==crate::trusted::spec_os_string_contents(self)}` |
| `PartialEqSpecImpl<OsStr>` | `str` | src/builder/os_str.rs | new | `{other.spec_as_os_str()==crate::trusted::spec_os_str_new(self)}` |
| `PartialEqSpecImpl<String>` | `OsStr` | src/builder/os_str.rs | new | `{exists\|s:&str\|#[trigger]s@==other@&&self.spec_as_os_str()==crate::trusted::spec_os_str_new(s)}` |
| `PartialEqSpecImpl<std::ffi::OsString>` | `OsStr` | src/builder/os_str.rs | new | `{self.spec_as_os_str()==crate::trusted::spec_os_string_contents(other)}` |
| `PartialEqSpecImpl<str>` | `OsStr` | src/builder/os_str.rs | new | `{self.spec_as_os_str()==crate::trusted::spec_os_str_new(other)}` |
| `AsRefSpecImpl<[u8]>` | `Str` | src/builder/str.rs | new | promises nothing |
| `AsRefSpecImpl<str>` | `Str` | src/builder/str.rs | new | `{self.spec_as_str()}` |
| `FromSpecImpl<&Str>` | `Str` | src/builder/str.rs | STEP2 promised nothing | `{*v}` |
| `FromSpecImpl<Str>` | `Vec<u8>` | src/builder/str.rs | new | promises nothing |
| `FromSpecImpl<Str>` | `std::ffi::OsString` | src/builder/str.rs | new | promises nothing |
| `PartialEqSpecImpl<&std::ffi::OsStr>` | `Str` | src/builder/str.rs | new | `{*other==crate::trusted::spec_os_str_new(self.spec_as_str())}` |
| `PartialEqSpecImpl<Str>` | `&std::ffi::OsStr` | src/builder/str.rs | new | `{*self==crate::trusted::spec_os_str_new(other.spec_as_str())}` |
| `PartialEqSpecImpl<Str>` | `std::ffi::OsStr` | src/builder/str.rs | new | `{self==crate::trusted::spec_os_str_new(other.spec_as_str())}` |
| `PartialEqSpecImpl<std::ffi::OsStr>` | `Str` | src/builder/str.rs | new | `{other==crate::trusted::spec_os_str_new(self.spec_as_str())}` |
| `FmtWriteSpecImpl` | `StyledStr` | src/builder/styled_str.rs | new | `{self@}` |
| `FromSpecImpl<String>` | `StyledStr` | src/builder/styled_str.rs | STEP2 promised nothing | `{StyledStr(v)}` |
| `FromSpecImpl<B>` | `RangedI64ValueParser<T>` | src/builder/value_parser.rs | new | `{RangedI64ValueParser{bounds:(spec_bound_cloned(range.spec_start_bound()),spec_bound_cloned(range.spec_end_bound())),target:std::…` |
| `FromSpecImpl<B>` | `RangedU64ValueParser<T>` | src/builder/value_parser.rs | new | `{RangedU64ValueParser{bounds:(spec_bound_cloned(range.spec_start_bound()),spec_bound_cloned(range.spec_end_bound())),target:std::…` |
| `FromSpecImpl<I>` | `PossibleValuesParser` | src/builder/value_parser.rs | new | promises nothing |
| `FromSpecImpl<P>` | `ValueParser` | src/builder/value_parser.rs | new | promises nothing |
| `FromSpecImpl<Vec<P>>` | `ValueParser` | src/builder/value_parser.rs | new | promises nothing |
| `FromSpecImpl<[P;C]>` | `ValueParser` | src/builder/value_parser.rs | new | promises nothing |
| `FromSpecImpl<_AnonymousValueParser>` | `ValueParser` | src/builder/value_parser.rs | new | `{value.spec_parser()}` |
| `FromSpecImpl<std::ops::Range<i64>>` | `ValueParser` | src/builder/value_parser.rs | new | promises nothing |
| `FromSpecImpl<std::ops::RangeFrom<i64>>` | `ValueParser` | src/builder/value_parser.rs | new | promises nothing |
| `FromSpecImpl<std::ops::RangeFull>` | `ValueParser` | src/builder/value_parser.rs | new | promises nothing |
| `FromSpecImpl<std::ops::RangeInclusive<i64>>` | `ValueParser` | src/builder/value_parser.rs | new | promises nothing |
| `FromSpecImpl<std::ops::RangeTo<i64>>` | `ValueParser` | src/builder/value_parser.rs | new | promises nothing |
| `FromSpecImpl<std::ops::RangeToInclusive<i64>>` | `ValueParser` | src/builder/value_parser.rs | new | promises nothing |
| `PartialEqSpecImpl` | `ContextKind` | src/error/context.rs | new (default only) | `{*self==*other}` |
| `FromSpecImpl<String>` | `Message` | src/error/mod.rs | new | `{Message::Raw(v)}` |
| `FromSpecImpl<StyledStr>` | `Message` | src/error/mod.rs | new | `{Message::Formatted(v)}` |
| `FromSpecImpl<fmt::Error>` | `Error<F>` | src/error/mod.rs | new | promises nothing |
| `FromSpecImpl<io::Error>` | `Error<F>` | src/error/mod.rs | new | promises nothing |
| `IndexSpecImpl<&KeyType>` | `MKeyMap` | src/mkeymap.rs | new | `{&&&self.spec_wf()&&&exists\|i:int\|0<=i<self.spec_keys().len()&&vstd::std_specs::cmp::PartialEqSpec::eq_spec(&(#[trigger]self.spec…` |
| `PartialEqSpecImpl` | `KeyType` | src/mkeymap.rs | new | `{match(self,other){(KeyType::Short(a),KeyType::Short(b))=>*a==*b,(KeyType::Long(a),KeyType::Long(b))=>a.spec_as_os_str()==b.spec_…` |
| `PartialEqSpecImpl<&str>` | `KeyType` | src/mkeymap.rs | new | `{matchself{KeyType::Long(l)=>l.spec_as_os_str()==crate::trusted::spec_os_str_new(*other),_=>false,}}` |
| `PartialEqSpecImpl<OsStr>` | `KeyType` | src/mkeymap.rs | new | `{matchself{KeyType::Long(l)=>l.spec_as_os_str()==other.spec_as_os_str(),_=>false,}}` |
| `PartialEqSpecImpl<str>` | `KeyType` | src/mkeymap.rs | new | `{matchself{KeyType::Long(l)=>l.spec_as_os_str()==crate::trusted::spec_os_str_new(other),_=>false,}}` |
| `PartialEqSpecImpl` | `Stream` | src/output/fmt.rs | new | `{*self==*other}` |
| `AsRefSpecImpl<T>` | `Box<T,A>` | src/trusted.rs | new | `{&**self}` |
| `AsRefSpecImpl<U>` | `&T` | src/trusted.rs | new | `{(**self).as_ref_spec()}` |
| `AsRefSpecImpl<std::ffi::OsStr>` | `std::ffi::OsStr` | src/trusted.rs | new | `{self}` |
| `AsRefSpecImpl<std::ffi::OsStr>` | `str` | src/trusted.rs | new | `{spec_os_str_new(self)}` |
| `AsRefSpecImpl<str>` | `str` | src/trusted.rs | new | `{self}` |
| `OrdSpecImpl` | `crate::parser::ValueSource` | src/trusted.rs | new | `{self.spec_cmp(*other)}` |
| `PartialEqSpecImpl` | `crate::util::AnyValueId` | src/trusted.rs | new | `{*self==*other}` |
| `PartialOrdSpecImpl` | `crate::parser::ValueSource` | src/trusted.rs | new | `{Some(self.spec_cmp(*other))}` |
| `AsRefSpecImpl<str>` | `Id` | src/util/id.rs | new | `{self.spec_as_str()}` |
| `FromSpecImpl<&Id>` | `Id` | src/util/id.rs | STEP2 promised nothing | `{*v}` |
| `FromSpecImpl<&Str>` | `Id` | src/util/id.rs | STEP2 promised nothing | `{Id::spec_new(*v)}` |

## Not checked

The contracts behind the features `env` and `unstable-ext` (`Arg::env`, `env_os`, `hide_env`, `hide_env_values`, `get_env`, `is_hide_env_set`,
`is_hide_env_values_set`, `Arg::add`) are in the source, but neither configuration enables these features. Verus rejects the crate with `env`,
`unstable-ext` or `string`, as it did for STEP2; normal builds compile.
