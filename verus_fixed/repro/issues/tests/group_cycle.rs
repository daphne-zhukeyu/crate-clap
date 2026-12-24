//! Groups that contain groups. A debug build rejects every such definition ("Argument group ..
//! contains non-existent argument"), so clap does not support them; a release build has no such
//! check, and `Command::unroll_args_in_group` then never ends if the groups contain each other.
//! That is why the verified crate does not prove its termination (`exec_allows_no_decreases_clause`).
use clap_builder::{Arg, ArgGroup, Command};

/// Group `a` (required) contains group `b`, which contains `x` and, with `cycle`, `a`.
fn parse(cycle: bool) -> bool {
    let b = ArgGroup::new("b").arg("x");
    let b = if cycle { b.arg("a") } else { b };
    Command::new("prog")
        .arg(Arg::new("x").long("x"))
        .group(ArgGroup::new("a").arg("b").required(true))
        .group(b)
        .try_get_matches_from(["prog"])
        .is_ok()
}

#[test]
#[cfg(debug_assertions)]
#[should_panic = "contains non-existent argument"]
fn debug_build_rejects_nested_groups() {
    parse(false);
}

#[test]
#[cfg(not(debug_assertions))]
fn release_build_loops_forever_on_a_cycle() {
    use std::time::Duration;
    let ends = |cycle| {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || tx.send(parse(cycle)));
        // (the thread that does not end is stopped with the test process)
        rx.recv_timeout(Duration::from_secs(5)).is_ok()
    };
    assert!(ends(false));
    assert!(!ends(true));
}
