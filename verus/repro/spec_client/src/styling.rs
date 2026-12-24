use clap_builder::builder::styling::{Style, Styles};
use clap_builder::error::ErrorKind;
use vstd::prelude::*;

verus! {

fn styles_builder(s: Style, t: Style) {
    let st = Styles::plain();
    assert(st@.header == st@.error);  // all plain
    let st = st.header(s).context(t);
    let h = st.get_header();
    assert(*h == s);
    let c = st.get_context_value();
    assert(*c == t);  // no separate context-value style: the context style
    let st = st.context_value(s);
    let c = st.get_context_value();
    assert(*c == s);
    let u = st.get_usage();
    assert(*u == Styles::spec_style_new());  // unchanged since `plain`
}

fn error_kind_descriptions() {
    let d = ErrorKind::DisplayHelp.as_str();
    assert(d is None);
    let d = ErrorKind::UnknownArgument.as_str();
    assert(d is Some);
}

#[cfg(spec_client_negative)]
fn must_fail_styles(s: Style) {
    let st = Styles::plain().header(s);
    let e = st.get_error();
    assert(*e == s);  // MUST FAIL: `header` does not set the error style
}

} // verus!
