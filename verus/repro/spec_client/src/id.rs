use clap_builder::Id;
use clap_builder::builder::Str;
use vstd::prelude::*;

verus! {

broadcast use {Str::lemma_spec_from_static, Id::lemma_spec_new};

fn conversions() {
    let id = Id::from("name");
    let s = id.as_str();
    assert(s@ == "name"@);
    let r: &str = id.as_ref();
    assert(r@ == "name"@);
    let st = Str::from("x");
    let id2 = Id::from(st);
    assert(id2.spec_str() == Str::spec_from_static("x"));
    let back: Str = Str::from(id2);
    assert(back.spec_as_str() == "x");
    let owned: String = String::from(id);
    assert(owned@ == "name"@);
}

fn equalities() {
    let id = Id::from("name");
    let eq = id == "name";
    assert(eq);
    let other = Id::from("other");
    let eq = id == other;
    assert(!eq);
    let same = Id::from("name");
    let eq = id == same;
    assert(eq);
    let st = Str::from("name");
    let eq = st == id;
    assert(eq);
}

#[cfg(spec_client_negative)]
fn must_fail_id_eq() {
    let id = Id::from("name");
    let eq = id == "nam";
    assert(eq);  // MUST FAIL: "name" != "nam"
}

} // verus!
