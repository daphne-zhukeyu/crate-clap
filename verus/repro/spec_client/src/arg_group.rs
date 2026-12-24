use clap_builder::builder::{Resettable, Str};
use clap_builder::{ArgGroup, Id};
use vstd::prelude::*;

verus! {

broadcast use {Str::lemma_spec_from_static, Id::lemma_spec_new};

fn arg_group_builder() {
    let g = ArgGroup::new("cfg");
    assert(g@.id == Id::spec_new(Str::spec_from_static("cfg")));
    assert(g@.args.len() == 0 && !g@.required && !g@.multiple);
    let g = g.arg("a").arg("b");
    assert(g@.args == seq![Id::spec_new(Str::spec_from_static("a")), Id::spec_new(Str::spec_from_static("b"))]);
    let g = g.required(true);
    let r = g.is_required_set();
    assert(r);
    let mut g = g.multiple(true);
    let m = g.is_multiple();
    assert(m);
    assert(g@.args.len() == 2);  // unchanged by `required`, `multiple`, `is_multiple`
    let g = g.requires("x").conflicts_with("y");
    assert(g@.requires == seq![Id::spec_new(Str::spec_from_static("x"))]);
    assert(g@.conflicts == seq![Id::spec_new(Str::spec_from_static("y"))]);
    let g = g.arg(Resettable::<Id>::Reset);
    assert(g@.args.len() == 0);
    let id = g.get_id();
    let s = id.as_str();
    assert(s@ == "cfg"@);
}

#[cfg(spec_client_negative)]
fn must_fail_group_required() {
    let g = ArgGroup::new("g").multiple(true);
    let r = g.is_required_set();
    assert(r);  // MUST FAIL: `multiple` does not set `required`
}

} // verus!
