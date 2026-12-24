use clap_builder::builder::{Resettable, Str};
use clap_builder::{Arg, ArgGroup, Command, Id};
use vstd::prelude::*;

verus! {

broadcast use {Str::lemma_spec_from_static, Id::lemma_spec_new};

fn command_builder() {
    let c = Command::new("prog");
    assert(c@.name == Str::spec_from_static("prog"));
    let n = c.get_name();
    assert(n@ == "prog"@);
    let d = c.is_disable_version_flag_set();
    assert(d);  // no version set
    let c = c.version("1.0").author("me").about("does things");
    match c.get_version() {
        Some(v) => assert(v@ == "1.0"@),
        None => assert(false),
    }
    let d = c.is_disable_version_flag_set();
    assert(!d);
    let c = c.disable_version_flag(true);
    let d = c.is_disable_version_flag_set();
    assert(d);
    let c = c.subcommand_required(true).arg_required_else_help(true);
    let r = c.is_subcommand_required_set();
    let h = c.is_hide_set();
    assert(r && !h);
    let c = c.next_line_help(true);  // a global setting: also propagated
    assert(c@.settings.next_line_help && c@.g_settings.next_line_help);
    let c = c.alias("p").visible_alias("q");
    assert(c@.aliases.len() == 2 && !c@.aliases[0].1 && c@.aliases[1].1);
    let c = c.short_flag('p').long_flag("prog");
    let s = c.get_short_flag();
    assert(s == Some('p'));
    let o = c.get_display_order();
    assert(o == 999);
    // non-positional arguments and subcommands are numbered in the order they are added
    let c = c.arg(Arg::new("a").long("aa")).arg(Arg::new("b").long("bb"));
    assert(c@.args.len() == 2);
    assert(c@.args[0]@.disp_ord == Some(0usize) && c@.args[1]@.disp_ord == Some(1usize));
    let c = c.arg(Arg::new("pos"));
    assert(c@.args[2]@.disp_ord is None);  // positional: not numbered
    let c = c.group(ArgGroup::new("g"));
    assert(c@.groups.len() == 1);
    let c = c.subcommand(Command::new("sub"));
    assert(c@.subcommands.len() == 1 && c@.subcommands[0]@.disp_ord == Some(2usize));
    let has = c.has_subcommands();
    assert(has);
    let c = c.about(Resettable::<clap_builder::builder::StyledStr>::Reset);
    let a = c.get_about();
    assert(a is None);
    assert(c@.name == Str::spec_from_static("prog"));  // unchanged throughout
}

fn change_an_argument() {
    let c = Command::new("prog").arg(Arg::new("a").long("aa"));
    assert(c@.args[0]@.id.spec_as_str()@ == "a"@);
    let c = c.mut_arg("a", |a: Arg| -> (r: Arg) ensures r@.required, r@.id == a@.id { a.required(true) });
    assert(c@.args.len() == 1 && c@.args[0]@.required);
}

fn several_at_once() {
    let c = Command::new("prog").arg(Arg::new("a").long("aa"));
    let two = [Arg::new("b").long("bb"), Arg::new("c")];
    let c = c.args(two);  // the counter (1) has room for two more
    assert(c@.args.len() == 3);
    assert(Command::spec_arg_from(two@[0], c@.args[1]@));
    assert(c@.args[1]@.long == Some(Str::spec_from_static("bb")));
    let c = c.next_display_order(None::<usize>).args(vec![Arg::new("d")]);
    assert(c@.args.len() == 4 && c@.current_disp_ord is None);
    let c = c.mut_args(|a: Arg| -> (r: Arg) ensures r@.required { a.required(true) });
    assert(c@.args.len() == 4 && c@.args[0]@.required && c@.args[3]@.required);
    assert(c@.name == Str::spec_from_static("prog"));
    let c = c.subcommands([Command::new("s"), Command::new("t")]);
    let c = c.mut_subcommands(|s: Command| -> (r: Command) ensures r@.name == s@.name { s.hide(true) });
    assert(c@.subcommands.len() == 2);
}

#[cfg(spec_client_negative)]
fn must_fail_args_overflow() {
    let c = Command::new("x").next_display_order(usize::MAX);
    let c = c.args([Arg::new("a").long("a")]);  // MUST FAIL: precondition (`usize::MAX + 1` overflows)
}

#[cfg(spec_client_negative)]
fn must_fail_mut_args_closure() {
    let c = Command::new("x").arg(Arg::new("a"));
    let c = c.mut_args(|a: Arg| -> (r: Arg) requires a@.required { a });  // MUST FAIL: precondition
}

#[cfg(spec_client_negative)]
fn must_fail_change_unknown_argument() {
    let c = Command::new("prog");
    let c = c.mut_arg("a", |a: Arg| -> (r: Arg) { a });  // MUST FAIL: precondition (it panics)
}

#[cfg(spec_client_negative)]
fn must_fail_local_setting() {
    let c = Command::new("x").hide(true);
    assert(c@.g_settings.hidden);  // MUST FAIL: `hide` is not propagated to subcommands
}

#[cfg(spec_client_negative)]
fn must_fail_short_flag_alias_dash() {
    let c = Command::new("x").short_flag_alias('-');  // MUST FAIL: precondition (its debug_assert)
}

#[cfg(spec_client_negative)]
fn must_fail_display_order_overflow() {
    let c = Command::new("x").next_display_order(usize::MAX);
    let c = c.arg(Arg::new("a").long("a"));  // MUST FAIL: precondition (`usize::MAX + 1` overflows)
}

} // verus!
