use clap_builder::builder::Str;
use vstd::prelude::*;

verus! {

broadcast use {Str::lemma_spec_from_static, clap_builder::builder::OsStr::lemma_spec_from_static, clap_builder::builder::OsStr::lemma_spec_from_str_text};

fn conversions() {
    let s = Str::from("abc");
    let t = s.as_str();
    assert(t@ == "abc"@);
    let r: &str = &s;  // `Deref`
    assert(r@ == "abc"@);
    let b: &str = std::borrow::Borrow::borrow(&s);
    assert(b@ == "abc"@);
    let owned: String = String::from(s);
    assert(owned@ == "abc"@);
}

fn equalities() {
    let s = Str::from("abc");
    let eq = s == "abc";
    assert(eq);
    let ne = s == "abd";
    assert(!ne);
    let eq = "abc" == s;
    assert(eq);
    let t = Str::from("abc");
    let eq = s == t;
    assert(eq);
    let owned = "abc".to_owned();
    let eq = s == owned;
    assert(eq);
    let o = clap_builder::builder::OsStr::from("abc");
    let eq = o == owned;
    assert(eq);
}

#[cfg(spec_client_negative)]
fn must_fail_eq() {
    let s = Str::from("abc");
    let eq = s == "ab";
    assert(eq);  // MUST FAIL: "abc" != "ab"
}

} // verus!
