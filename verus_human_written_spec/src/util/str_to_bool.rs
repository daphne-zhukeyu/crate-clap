use vstd::prelude::*;

verus! {

/// True values are `y`, `yes`, `t`, `true`, `on`, and `1`.
pub(crate) const TRUE_LITERALS: [&str; 6] = ["y", "yes", "t", "true", "on", "1"];

/// False values are `n`, `no`, `f`, `false`, `off`, and `0`.
pub(crate) const FALSE_LITERALS: [&str; 6] = ["n", "no", "f", "false", "off", "0"];

/// Converts a string literal representation of truth to true or false.
///
/// `false` values are `n`, `no`, `f`, `false`, `off`, and `0` (case insensitive).
///
/// Any other value will be considered as `true`.
// Not verified (pass B; external_body + ensures, trusted): `str::to_lowercase` and `<[&str]>::contains` have no specs.
#[verifier::external_body]
pub(crate) fn str_to_bool(val: impl AsRef<str>) -> (r: Option<bool>)
    ensures
        // the lowercased value: a true literal gives `Some(true)`, a false literal `Some(false)`,
        // anything else `None` (the doc's "considered as true" is left to callers, ISSUES #7)
        exists|s: &str| #![trigger call_ensures(AsRef::<str>::as_ref, (&val,), s)]
            call_ensures(AsRef::<str>::as_ref, (&val,), s) && r == spec_str_to_bool(
                crate::verus_std_specs::spec_to_lowercase(s@),
            ),
{
    let pat: &str = &val.as_ref().to_lowercase();
    if TRUE_LITERALS.contains(&pat) {
        Some(true)
    } else if FALSE_LITERALS.contains(&pat) {
        Some(false)
    } else {
        None
    }
}

/// `TRUE_LITERALS` / `FALSE_LITERALS` as character sequences.
#[cfg(verus_keep_ghost)]
pub(crate) open spec fn spec_true_literals() -> Seq<Seq<char>> {
    seq!["y"@, "yes"@, "t"@, "true"@, "on"@, "1"@]
}

#[cfg(verus_keep_ghost)]
pub(crate) open spec fn spec_false_literals() -> Seq<Seq<char>> {
    seq!["n"@, "no"@, "f"@, "false"@, "off"@, "0"@]
}

/// What `str_to_bool` returns for an already-lowercased value `l`.
#[cfg(verus_keep_ghost)]
pub(crate) open spec fn spec_str_to_bool(l: Seq<char>) -> Option<bool> {
    if spec_true_literals().contains(l) {
        Some(true)
    } else if spec_false_literals().contains(l) {
        Some(false)
    } else {
        None
    }
}

} // verus!
