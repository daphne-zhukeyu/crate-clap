use clap_builder::{Arg, Command};

/// ISSUES.md #3. `Command::next_display_order` documents "Change the starting value for assigning
/// future display orders for args", and takes any `usize`. With `usize::MAX`, adding a
/// non-positional argument computes `usize::MAX + 1` for the next order: a debug build panics
/// ("attempt to add with overflow"), a release build wraps around to 0.
#[test]
#[cfg_attr(not(debug_assertions), ignore = "overflow checks are off in release builds")]
#[should_panic(expected = "attempt to add with overflow")]
fn issue_3_next_display_order_max_then_arg_overflows() {
    let _ = Command::new("prog")
        .next_display_order(usize::MAX)
        .arg(Arg::new("flag").long("flag"));
}

/// The same for subcommands, which share the counter.
#[test]
#[cfg_attr(not(debug_assertions), ignore = "overflow checks are off in release builds")]
#[should_panic(expected = "attempt to add with overflow")]
fn issue_3_next_display_order_max_then_subcommand_overflows() {
    let _ = Command::new("prog")
        .next_display_order(usize::MAX)
        .subcommand(Command::new("sub"));
}

/// For contrast: a positional argument does not take a display order, so it does not overflow.
#[test]
fn positional_arg_after_max_display_order_is_fine() {
    let _ = Command::new("prog")
        .next_display_order(usize::MAX)
        .arg(Arg::new("input"));
}

/// In a release build the counter wraps: the next argument after `usize::MAX` gets display
/// order 0, ahead of the earlier ones (run with `cargo test --release`).
#[test]
fn release_build_wraps_display_order() {
    if cfg!(debug_assertions) {
        return;
    }
    let cmd = Command::new("prog")
        .next_display_order(usize::MAX)
        .arg(Arg::new("a").long("a"))
        .arg(Arg::new("b").long("b"));
    let orders: Vec<usize> = cmd.get_arguments().map(|a| a.get_display_order()).collect();
    assert_eq!(orders, vec![usize::MAX, 0]);
}

/// The same through `args` and `subcommands`, which add several entries at once: the second does not fit.
#[test]
#[cfg(debug_assertions)]
fn several_entries_overflow_too() {
    use std::panic::catch_unwind;
    let start = || Command::new("prog").next_display_order(usize::MAX - 1);
    assert!(catch_unwind(move || start().args([Arg::new("a").long("a")])).is_ok());
    assert!(catch_unwind(move || start().args([Arg::new("a").long("a"), Arg::new("b").long("b")])).is_err());
    assert!(catch_unwind(move || start().subcommands([Command::new("a"), Command::new("b")])).is_err());
}
