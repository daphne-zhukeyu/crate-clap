use clap_builder::builder::ValueRange;
use vstd::prelude::*;

verus! {

broadcast use ValueRange::lemma_spec_raw;

fn values_per_conversion() {
    let r = ValueRange::new(5usize);
    assert(r.spec_min() == 5 && r.spec_max() == 5);
    let r = ValueRange::new(5usize..10);
    assert(r.spec_min() == 5 && r.spec_max() == 9);
    let r = ValueRange::new(5usize..=10);
    assert(r.spec_min() == 5 && r.spec_max() == 10);
    let r = ValueRange::new(5usize..);
    assert(r.spec_min() == 5 && r.spec_max() == usize::MAX);
    let r = ValueRange::new(..10usize);
    assert(r.spec_min() == 0 && r.spec_max() == 9);
    let r = ValueRange::new(..=10usize);
    assert(r.spec_min() == 0 && r.spec_max() == 10);
    let r = ValueRange::new(..);
    assert(r.spec_min() == 0 && r.spec_max() == usize::MAX);
    // documented as panicking ("empty ranges like 5..5"), but `0..0` and `..0` do not
    let r = ValueRange::new(0usize..0);
    assert(r.spec_min() == 0 && r.spec_max() == 0);
    let r = ValueRange::new(..0usize);
    assert(r.spec_min() == 0 && r.spec_max() == 0);
}

fn queries() {
    let r = ValueRange::new(5usize..10);
    let lo = r.min_values();
    let hi = r.max_values();
    assert(lo == 5 && hi == 9);
    let t = r.takes_values();
    assert(t);
    let r = ValueRange::new(0usize);
    let t = r.takes_values();
    assert(!t);
    let r = ValueRange::default();
    let single = ValueRange::SINGLE;
    assert(r == single);
    assert(r.spec_min() == 1 && r.spec_max() == 1);
    let empty = ValueRange::EMPTY;
    assert(empty.spec_max() == 0);
}

#[cfg(spec_client_negative)]
fn must_fail_exclusive_end() {
    let r = ValueRange::new(5usize..10);
    let hi = r.max_values();
    assert(hi == 10);  // MUST FAIL: `5..10` excludes 10
}

} // verus!
