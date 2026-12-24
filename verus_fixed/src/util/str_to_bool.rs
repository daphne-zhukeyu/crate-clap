#[cfg(verus_keep_ghost)]
use crate::trusted::spec_to_lowercase;
use vstd::prelude::*;

verus! {

/// Spec: `TRUE_LITERALS`.
pub(crate) open spec fn spec_true_literals() -> Seq<Seq<char>> {
    seq!["y"@, "yes"@, "t"@, "true"@, "on"@, "1"@]
}

/// Spec: `FALSE_LITERALS`.
pub(crate) open spec fn spec_false_literals() -> Seq<Seq<char>> {
    seq!["n"@, "no"@, "f"@, "false"@, "off"@, "0"@]
}

/// Spec: the truth value of a lowercase string.
pub(crate) open spec fn spec_truth(lower: Seq<char>) -> Option<bool> {
    if spec_true_literals().contains(lower) {
        Some(true)
    } else if spec_false_literals().contains(lower) {
        Some(false)
    } else {
        None
    }
}

} // verus!

/// True values are `y`, `yes`, `t`, `true`, `on`, and `1`.
#[verus_spec(ensures TRUE_LITERALS@.map_values(|s: &'static str| s@) =~= spec_true_literals())]
pub(crate) const TRUE_LITERALS: [&str; 6] = ["y", "yes", "t", "true", "on", "1"];

/// False values are `n`, `no`, `f`, `false`, `off`, and `0`.
#[verus_spec(ensures FALSE_LITERALS@.map_values(|s: &'static str| s@) =~= spec_false_literals())]
pub(crate) const FALSE_LITERALS: [&str; 6] = ["n", "no", "f", "false", "off", "0"];

/// Converts a string literal representation of truth to true or false.
///
/// `false` values are `n`, `no`, `f`, `false`, `off`, and `0` (case insensitive).
///
/// Any other value will be considered as `true`.
#[verus_verify]
#[verus_spec(ret =>
    ensures
        exists|s: &str| #[trigger] call_ensures(AsRef::<str>::as_ref, (&val,), s)
            && ret == spec_truth(spec_to_lowercase(s@)),
)]
pub(crate) fn str_to_bool(val: impl AsRef<str>) -> Option<bool> {
    let pat: &str = &val.as_ref().to_lowercase();
    if TRUE_LITERALS.contains(&pat) {
        Some(true)
    } else if FALSE_LITERALS.contains(&pat) {
        Some(false)
    } else {
        None
    }
}
