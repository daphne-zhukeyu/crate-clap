//! `impl Debug for Arg` omits the `r_ifs_all` and `r_unless_all` fields: two `Arg`s that differ
//! only in `required_if_eq_all` / `required_unless_present_all` print identically.
use clap_builder::Arg;

#[test]
fn issue_2_debug_omits_required_if_eq_all() {
    let plain = Arg::new("x");
    let with_all = Arg::new("x").required_if_eq_all([("a", "1"), ("b", "2")]);
    assert_eq!(format!("{plain:?}"), format!("{with_all:?}"));
    assert!(!format!("{with_all:?}").contains("r_ifs_all"));
}

#[test]
fn issue_2_debug_omits_required_unless_present_all() {
    let plain = Arg::new("x");
    let with_all = Arg::new("x").required_unless_present_all(["a", "b"]);
    assert_eq!(format!("{plain:?}"), format!("{with_all:?}"));
}

#[test]
fn debug_includes_required_if_eq() {
    // contrast: the `_any` variant (`r_ifs`) is printed
    let plain = Arg::new("x");
    let with_any = Arg::new("x").required_if_eq("a", "1");
    assert_ne!(format!("{plain:?}"), format!("{with_any:?}"));
}
