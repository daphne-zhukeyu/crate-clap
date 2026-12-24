//! Inputs on which the original panics or behaves differently from the human spec, which has no
//! precondition for them. Evidence for the notes with a missing precondition in
//! `claude_human_spec_comparison/spec_proofs.rs`.
use clap_builder::{Arg, ArgGroup, Command};
use std::panic::{AssertUnwindSafe, catch_unwind};

fn panics<R>(f: impl FnOnce() -> R) -> bool {
    catch_unwind(AssertUnwindSafe(|| drop(f()))).is_err()
}

/// `-` as a short alias: a `debug_assert!`.
#[test]
#[cfg(debug_assertions)]
fn dash_as_short_alias_panics() {
    assert!(panics(|| Arg::new("x").short_aliases(['a', '-'])));
    assert!(panics(|| Arg::new("x").visible_short_aliases(['a', '-'])));
    assert!(panics(|| Command::new("x").short_flag_aliases(['a', '-'])));
    assert!(panics(|| Command::new("x").visible_short_flag_aliases(['a', '-'])));
}

/// With two elements of the same name the *first* is given to the closure, so a closure that
/// accepts only the second one is not enough.
#[test]
fn mut_functions_use_the_first_match() {
    let only_second = |help: Option<String>| assert_eq!(help.as_deref(), Some("2"));
    assert!(panics(|| {
        Command::new("prog")
            .arg(Arg::new("x").help("1"))
            .arg(Arg::new("x").help("2"))
            .mut_arg("x", |a| {
                only_second(a.get_help().map(ToString::to_string));
                a
            })
    }));
    assert!(panics(|| {
        Command::new("prog")
            .subcommand(Command::new("x").about("1"))
            .subcommand(Command::new("x").about("2"))
            .mut_subcommand("x", |c| {
                only_second(c.get_about().map(ToString::to_string));
                c
            })
    }));
    assert!(panics(|| {
        Command::new("prog")
            .group(ArgGroup::new("x"))
            .group(ArgGroup::new("x").required(true))
            .mut_group("x", |g| {
                assert!(g.is_required_set());
                g
            })
    }));
}

/// The typed getters panic when asked for another type than the parser's.
#[test]
fn wrong_type_panics() {
    let m = Command::new("prog")
        .arg(Arg::new("x"))
        .get_matches_from(["prog", "value"]);
    assert!(panics(|| m.get_one::<u32>("x").copied()));
    assert!(panics(|| m.get_flag("x")));
    assert!(panics(|| m.get_count("x")));
}

/// `mut_args` and `mut_subcommands` call the closure on every element, so its panics are theirs.
#[test]
fn mut_all_functions_call_the_closure_on_every_element() {
    assert!(panics(|| Command::new("p").args([Arg::new("a"), Arg::new("b")]).mut_args(|a| { assert!(a.get_id() != "b"); a })));
    assert!(panics(|| Command::new("p").subcommands([Command::new("a"), Command::new("b")]).mut_subcommands(|s| { assert!(s.get_name() != "b"); s })));
}
