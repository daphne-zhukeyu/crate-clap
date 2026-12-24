# Issues found in `clap_builder` 4.6.10

Bugs, panics and documentation/code mismatches found while specifying and verifying the crate.
Each has a minimal reproducer in `verus_fixed/repro/issues/tests/`, run against the untouched original
(`cd verus_fixed/repro/issues && cargo test`); each test asserts what the original actually does.

## 1. `ValueRange::new(0..0)` and `ValueRange::new(..0)` do not panic, contrary to the docs

`ValueRange::new` documents: "In debug builds, if the range accepts no values. For an exclusive
range (`start..end`) that means `end` must be greater than `start`, so both reversed ranges like
`10..5` and empty ranges like `5..5` panic." The exclusive end becomes `end.saturating_sub(1)`,
which saturates at 0, so `0..0` and `..0` (empty ranges) become `0..=0` and pass the
`debug_assert!(start <= end)`: they silently produce `ValueRange::EMPTY` (no values, a flag)
instead of panicking. `5..5` does panic.

Found by: the specification of `From<Range<usize>>` (`end - 1` saturating) together with `raw`'s
precondition `start <= end`, which `0..0` satisfies.

```rust
use clap_builder::builder::ValueRange;
let r = ValueRange::new(0..0);              // no panic in a debug build
assert_eq!((r.min_values(), r.max_values()), (0, 0));
```

Reproducer: `verus_fixed/repro/issues/tests/value_range.rs`, `issue_1_empty_range_0_0_does_not_panic` (debug builds
only: the documented panic is a `debug_assert!`, so the test is ignored under `--release`).

## 2. `impl Debug for Arg` omits `required_if_eq_all` and `required_unless_present_all`

The hand-written `Debug` impl of `Arg` lists the fields one by one but leaves out `r_ifs_all`
(set by `required_if_eq_all`) and `r_unless_all` (set by `required_unless_present_all`); it does
print their `_any` counterparts `r_ifs` and `r_unless`. Two `Arg`s that differ only in these
requirements therefore print identically, which hides them when debugging a command definition
(e.g. in `{:#?}` dumps or test failure messages). Minor (diagnostic output only).

Found by: writing the specification view of `Arg` (`ArgView`), which has one entry per field,
and comparing it with the `Debug` output.

```rust
use clap_builder::Arg;
let plain = Arg::new("x");
let with_all = Arg::new("x").required_if_eq_all([("a", "1"), ("b", "2")]);
assert_eq!(format!("{plain:?}"), format!("{with_all:?}"));
```

Reproducer: `verus_fixed/repro/issues/tests/arg_debug.rs`.


## 3. `Command::next_display_order(usize::MAX)` makes the next argument or subcommand overflow

`Command::next_display_order` "Change[s] the starting value for assigning future display orders
for args" and accepts any `usize`. Each non-positional argument added with `Command::arg` (and
each subcommand added with `Command::subcommand`) takes the current value and stores
`current + 1` as the next one (`Command::args` and `Command::subcommands` do this for every item). With `usize::MAX` that addition overflows: a debug build panics
with "attempt to add with overflow" (an undocumented panic), and a release build wraps the
counter to 0, so the following argument is listed *first* in help instead of last. Passing
`usize::MAX` to put a set of arguments at the end of the help is a plausible use.

Found by: verifying `Command::arg` / `Command::subcommand` for absence of overflow, which needs
the precondition "the counter is not `usize::MAX` when a numbered item is added" (now part of
their specifications).

```rust
use clap_builder::{Arg, Command};
let _ = Command::new("prog")
    .next_display_order(usize::MAX)
    .arg(Arg::new("flag").long("flag"));   // debug build: panics; release: next order is 0
```

Reproducer: `verus_fixed/repro/issues/tests/display_order.rs` (`cargo test` for the panic,
`cargo test --release` for the wrap-around).

## Observation (not counted as an issue): groups that contain groups

`Command::unroll_args_in_group` follows groups inside groups and does not end if two groups contain each
other. A debug build rejects every group that contains a group ("Argument group 'a' contains non-existent
argument"), so clap does not support such definitions; a release build has no check, and
`try_get_matches_from` then loops forever on a cycle.

Found by: verifying `unroll_args_in_group`, whose termination cannot be proved.

Reproducer: `verus_fixed/repro/issues/tests/group_cycle.rs` (`cargo test` for the rejection, `cargo test --release`
for the endless loop).
