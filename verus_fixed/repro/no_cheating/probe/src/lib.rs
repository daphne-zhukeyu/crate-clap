//! Probe for `verus --no-cheating` (see VERIFICATION.md, "Results"): which of the
//! trust constructs used in clap_builder/src/trusted.rs the flag rejects. `cargo verus focus`
//! verifies this crate (2 verified); with `-- --no-cheating` it rejects A (`uninterp spec fn`)
//! and B (`assume_specification`) and accepts C (`external_derive`). The fifth construct used in
//! trusted.rs, `external_type_specification` + `external_body`, is rejected directly in the
//! clap_builder logs next to this crate.
#![allow(unused)]
use vstd::prelude::*;

verus! {

// A: uninterp spec fn
pub uninterp spec fn u() -> int;

// B: assume_specification
pub assume_specification<T>[ bool::then_some ](b: bool, t: T) -> (ret: Option<T>)
    ensures ret == (if b { Some(t) } else { None });

pub fn uses(b: bool) -> (r: Option<u8>) ensures b ==> r == Some(3u8) { b.then_some(3u8) }

} // verus!

// C: external_derive on a recursive struct
#[verus_verify(external_derive(Clone), external_derive(Debug))]
#[derive(Clone, Debug)]
pub struct Rec { pub kids: Vec<Rec>, pub n: u8 }

#[verus_verify]
impl Rec {
    #[verus_spec(r => ensures r.n == 0)]
    pub fn new() -> Rec { Rec { kids: Vec::new(), n: 0 } }
}
