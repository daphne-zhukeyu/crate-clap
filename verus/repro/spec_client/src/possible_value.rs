use clap_builder::builder::{PossibleValue, Str};
use vstd::prelude::*;

verus! {

broadcast use Str::lemma_spec_from_static;

fn builder() {
    let pv = PossibleValue::new("fast");
    let name = pv.get_name();
    assert(name@ == "fast"@);
    let hidden = pv.is_hide_set();
    assert(!hidden);
    let pv = pv.help("faster");
    let pv = pv.hide(true);
    let hidden = pv.is_hide_set();
    assert(hidden);
    let name = pv.get_name();
    assert(name@ == "fast"@);
    match pv.get_help() {
        Some(h) => assert(h@ == "faster"@),
        None => assert(false),
    }
    let pv = pv.alias("quick");
    assert(pv.spec_aliases() == seq![Str::spec_from_static("quick")]);
    let pv = pv.alias(None::<&'static str>);
    assert(pv.spec_aliases().len() == 0);
    let pv = pv.help(None::<&'static str>);
    let h = pv.get_help();
    assert(h is None);
}

#[cfg(spec_client_negative)]
fn must_fail_hide() {
    let pv = PossibleValue::new("fast").hide(false);
    let hidden = pv.is_hide_set();
    assert(hidden);  // MUST FAIL: hide(false)
}

} // verus!
