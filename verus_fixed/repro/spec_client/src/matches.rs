use clap_builder::error::{Error, ErrorKind};
use clap_builder::{ArgMatches, Command, Arg, ValueHint};
use vstd::prelude::*;

verus! {

fn reads(m: &ArgMatches)
    requires
        m.spec_wf(),
        m.spec_known("a"@),
{
    let c1 = m.contains_id("a");
    let c2 = m.contains_id("a");
    assert(c1 == c2);
    assert(c1 == m.spec_present("a"@));
    let s = m.value_source("a");
    assert(s == m.spec_source("a"@));
}

fn typed_reads(m: &ArgMatches)
    requires
        m.spec_wf(),
        m.spec_known("a"@),
        m.spec_consistent("a"@),
        m.spec_type_ok::<bool>("a"@),
        m.spec_num_values("a"@) > 0,
{
    let f = m.get_flag("a");
    match m.get_one::<bool>("a") {
        Some(b) => assert(*b == f && m.spec_first_value::<bool>("a"@) == Some(f)),
        None => assert(false),
    }
}

fn subcommand_is_taken(mut m: ArgMatches) {
    let had = m.subcommand_name().is_some();
    let r = m.remove_subcommand();
    assert(had == r.is_some());
    let again = m.subcommand_name();
    assert(again is None);
}

fn errors() {
    let e = Error::<clap_builder::error::KindFormatter>::new(ErrorKind::DisplayHelp);
    let k = e.kind();
    assert(k == ErrorKind::DisplayHelp);
    let c = e.exit_code();
    assert(c == 0);
    let e = Error::<clap_builder::error::KindFormatter>::new(ErrorKind::UnknownArgument);
    let c = e.exit_code();
    assert(c == 2);
}

fn hint() {
    let a = Arg::new("x").value_hint(ValueHint::Url);
    let h = a.get_value_hint();
    assert(h == ValueHint::Url);
}

#[cfg(spec_client_negative)]
fn must_fail_unknown_id(m: &ArgMatches)
    requires
        m.spec_wf(),
{
    let c = m.contains_id("a");  // MUST FAIL: precondition (debug builds panic for an unknown id)
}

#[cfg(spec_client_negative)]
fn must_fail_get_flag_without_value(m: &ArgMatches)
    requires
        m.spec_wf(),
        m.spec_known("a"@),
        m.spec_consistent("a"@),
        m.spec_type_ok::<bool>("a"@),
{
    let f = m.get_flag("a");  // MUST FAIL: precondition (it panics without a value)
}

#[cfg(spec_client_negative)]
fn must_fail_exit_code() {
    let c = Error::<clap_builder::error::KindFormatter>::new(ErrorKind::InvalidValue).exit_code();
    assert(c == 0);  // MUST FAIL: usage errors exit with 2
}

} // verus!
