use clap_builder::ArgAction;
use vstd::prelude::*;

verus! {

fn takes_values_per_action() {
    let a = ArgAction::Set;
    let t = a.takes_values();
    assert(t);
    let a = ArgAction::Append;
    let t = a.takes_values();
    assert(t);
    let a = ArgAction::SetTrue;
    let t = a.takes_values();
    assert(!t);
    let a = ArgAction::Count;
    let t = a.takes_values();
    assert(!t);
    let a = ArgAction::Help;
    let t = a.takes_values();
    assert(!t);
}

#[cfg(spec_client_negative)]
fn must_fail_takes_values() {
    let a = ArgAction::SetFalse;
    let t = a.takes_values();
    assert(t);  // MUST FAIL: `SetFalse` takes no value
}

} // verus!
