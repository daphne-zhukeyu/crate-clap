use clap_builder::builder::{Resettable, Str, ValueRange};
use clap_builder::{Arg, ArgAction, Id};
use vstd::prelude::*;

verus! {

broadcast use {Str::lemma_spec_from_static, Id::lemma_spec_new, ValueRange::lemma_spec_raw};

fn arg_builder() {
    let a = Arg::new("input");
    assert(a@.id == Id::spec_new(Str::spec_from_static("input")));
    assert(a@.short is None && a@.long is None && !a@.required && a@.aliases.len() == 0);
    let p = a.is_positional();
    assert(p);
    let a = a.short('i');
    assert(a@.short == Some('i'));
    let a = a.long("input");
    assert(a@.long == Some(Str::spec_from_static("input")));
    let p = a.is_positional();
    assert(!p);
    let a = a.required(true);
    let r = a.is_required_set();
    assert(r);
    let a = a.required(false);
    let r = a.is_required_set();
    assert(!r);
    assert(a@.short == Some('i'));  // unchanged by `required`
    let a = a.num_args(2usize..=3);
    let n = a.get_num_args();
    assert(n is Some && n->0.spec_min() == 2 && n->0.spec_max() == 3);
    let a = a.alias("in");
    assert(a@.aliases == seq![(Str::spec_from_static("in"), false)]);
    let a = a.visible_alias("i2");
    assert(a@.aliases.len() == 2 && a@.aliases[1].1);
    let a = a.help("Input file");
    match a.get_help() {
        Some(h) => assert(h@ == "Input file"@),
        None => assert(false),
    }
    let a = a.conflicts_with("output");
    assert(a@.conflicts == seq![Id::spec_new(Str::spec_from_static("output"))]);
    let a = a.conflicts_with(Resettable::<Id>::Reset);
    assert(a@.conflicts.len() == 0);
    let act = a.get_action();
    assert(*act == ArgAction::Set);  // default when unset
    let a = a.action(ArgAction::Count);
    let act = a.get_action();
    assert(*act == ArgAction::Count);
    let o = a.get_display_order();
    assert(o == 999);
    let a = a.display_order(3usize);
    let o = a.get_display_order();
    assert(o == 3);
    let a = a.hide(true).global(true);
    let h = a.is_hide_set();
    let g = a.is_global_set();
    let l = a.is_last_set();
    assert(h && g && !l);
    let id = a.get_id();
    let s = id.as_str();
    assert(s@ == "input"@);
}

#[cfg(spec_client_negative)]
fn must_fail_short_dash() {
    let a = Arg::new("x").short('-');  // MUST FAIL: precondition of `short` (its debug_assert)
}

#[cfg(spec_client_negative)]
fn must_fail_flag() {
    let a = Arg::new("x").hide(true);
    let r = a.is_required_set();
    assert(r);  // MUST FAIL: `hide` does not set `required`
}

} // verus!
