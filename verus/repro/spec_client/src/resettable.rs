use clap_builder::ArgAction;
use clap_builder::builder::{IntoResettable, Resettable, Str, StyledStr, ValueRange};
use vstd::prelude::*;

verus! {

broadcast use {Str::lemma_spec_from_static, ValueRange::lemma_spec_raw};

fn conversions() {
    let r = IntoResettable::<char>::into_resettable('c');
    assert(r == Resettable::Value('c'));
    let r = IntoResettable::<char>::into_resettable(None::<char>);
    assert(r == Resettable::<char>::Reset);
    let r = IntoResettable::<ArgAction>::into_resettable(Some(ArgAction::Count));
    assert(r == Resettable::Value(ArgAction::Count));
    // blanket `impl<I: Into<Str>> IntoResettable<Str> for I`, resolved through `From<&'static str>`
    let r = IntoResettable::<Str>::into_resettable("name");
    assert(r == Resettable::Value(Str::spec_from_static("name")));
    let r = IntoResettable::<Str>::into_resettable(None::<&'static str>);
    assert(r == Resettable::<Str>::Reset);
    let r = IntoResettable::<StyledStr>::into_resettable("help");
    match r {
        Resettable::Value(v) => assert(v@ == "help"@),
        Resettable::Reset => assert(false),
    }
    let r = IntoResettable::<ValueRange>::into_resettable(2usize..=3);
    match r {
        Resettable::Value(v) => assert(v.spec_min() == 2 && v.spec_max() == 3),
        Resettable::Reset => assert(false),
    }
    let r: Resettable<usize> = Resettable::from(Some(3usize));
    assert(r == Resettable::Value(3usize));
}

#[cfg(spec_client_negative)]
fn must_fail_reset() {
    let r = IntoResettable::<Str>::into_resettable("name");
    assert(r == Resettable::<Str>::Reset);  // MUST FAIL: a value is not a reset
}

} // verus!
