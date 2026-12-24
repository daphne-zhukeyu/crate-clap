use clap_builder::builder::ValueRange;

/// ISSUES.md #1. `ValueRange::new` documents: "In debug builds, if the range accepts no values.
/// For an exclusive range (`start..end`) that means `end` must be greater than `start`, so both
/// reversed ranges like `10..5` and empty ranges like `5..5` panic." The empty ranges `0..0` and
/// `..0` do not panic in a debug build; they silently become `EMPTY` (0 values, a flag).
#[test]
#[cfg_attr(not(debug_assertions), ignore = "the documented panic is a debug_assert!; run without --release")]
fn issue_1_empty_range_0_0_does_not_panic() {
    let r = ValueRange::new(0..0);
    assert_eq!((r.min_values(), r.max_values()), (0, 0));
    let r = ValueRange::new(..0);
    assert_eq!((r.min_values(), r.max_values()), (0, 0));
}

/// For contrast: `5..5` does panic, as documented.
#[test]
#[cfg_attr(not(debug_assertions), ignore = "the documented panic is a debug_assert!; run without --release")]
#[should_panic]
fn empty_range_5_5_panics() {
    let _ = ValueRange::new(5..5);
}
