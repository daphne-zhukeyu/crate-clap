//! Prints what functions do that the verified crate restructured and that neither clap's tests nor
//! `repro/difftest` cover. `run.sh` builds it against the original and the annotated crate and
//! compares the two outputs.
use clap_builder::builder::{OsStr, PossibleValue, PossibleValuesParser, Str, StyledStr, RangedI64ValueParser, RangedU64ValueParser, ValueParser};
use clap_builder::{Arg, ArgAction, ArgGroup, Command, Id, ValueHint};
use std::ops::Bound;
use std::str::FromStr;

fn caught<R>(f: impl FnOnce() -> R + std::panic::UnwindSafe) -> Result<R, String> {
    std::panic::catch_unwind(f).map_err(|e| {
        e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()
    })
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    // ValueHint::from_str
    for s in [
        "unknown", "other", "anypath", "filepath", "dirpath", "executablepath", "commandname", "commandstring",
        "commandwitharguments", "username", "hostname", "url", "emailaddress", "", " url", "urls", "ur", "AnyPath", "URL",
        "EmailAddress", "FILEPATH", "ｕｒｌ", "any path", "İ", "K",
    ] {
        println!("hint {s:?} {:?}", ValueHint::from_str(s));
    }
    // RangedI64ValueParser / RangedU64ValueParser: `From<range>`, two `range` calls, then parsing
    fn bounds<T: Copy>(v: &[T]) -> Vec<Bound<T>> {
        let mut o = vec![Bound::Unbounded];
        for x in v { o.push(Bound::Included(*x)); o.push(Bound::Excluded(*x)); }
        o
    }
    let vi = bounds(&[i64::MIN, -1, 0, 2, i64::MAX]);
    let vu = bounds(&[0u64, 1, 3, u64::MAX]);
    macro_rules! ranged { ($name:literal, $P:ty, $v:expr, $probe:expr) => {
        for a in &$v { for b in &$v { for c in &$v { for d in &$v {
            let r = caught(|| {
                let p = <$P>::new().range((*a, *b)).range((*c, *d));
                let cmd = Command::new("p").arg(Arg::new("x").action(ArgAction::Set).allow_hyphen_values(true).value_parser(p));
                let ok: Vec<bool> = $probe.iter().map(|x| cmd.clone().try_get_matches_from(["p".to_string(), x.to_string()]).is_ok()).collect();
                (format!("{p:?}"), ok)
            });
            println!("{} {a:?} {b:?} {c:?} {d:?} {r:?}", $name);
        }}}}
    }}
    ranged!("i64", RangedI64ValueParser<i64>, vi, [i64::MIN, -1, 0, 1, 2, 3, i64::MAX]);
    ranged!("u64", RangedU64ValueParser<u64>, vu, [0u64, 1, 2, 3, 4, u64::MAX]);
    for p in [ValueParser::from(1..5), ValueParser::from(1..=5), ValueParser::from(3..), ValueParser::from(..3), ValueParser::from(..=3), ValueParser::from(..)] {
        println!("from {p:?}");
    }
    // PossibleValue::matches
    let pv = PossibleValue::new("Fast").alias("quick").alias("FAST2");
    for s in ["Fast", "fast", "quick", "QUICK", "fast2", "FAST2", "", "slow"] {
        println!("matches {s:?} {} {}", pv.matches(s, false), pv.matches(s, true));
    }
    // PathBufValueParser::parse: the error for an empty value, with and without a named argument
    let cmd = Command::new("p").arg(Arg::new("x").long("x").value_parser(ValueParser::path_buf()));
    for v in ["", "a"] {
        println!("path {v:?} {:?}", cmd.clone().try_get_matches_from(["p", "--x", v]).map(|m| m.get_one::<std::path::PathBuf>("x").cloned()).map_err(|e| e.to_string()));
    }
    // StyledStr::trim_start_lines, through a help template
    for t in ["", "\n", "\n\n x", "  \n  x\ny", "x\n\ny", " \t\n\r\n  é\n", "   "] {
        println!("template {t:?} {:?}", Command::new("p").help_template(t).render_help().to_string());
    }
    // Escape::needs_escaping, through default and possible values in help
    for v in ["", "a", "a b", "a\u{2003}b", "\t", "é", "a\u{200b}b"] {
        let v: &'static str = v;
        let c = Command::new("p").arg(Arg::new("x").long("x").default_value(v).value_parser([PossibleValue::new(v)]));
        println!("escape {v:?} {:?}", c.clone().render_help().to_string());
        println!("escape {v:?} {:?}", c.clone().try_get_matches_from(["p", "--x", "zz"]).map_err(|e| e.to_string()).err());
    }
    // Handwritten `Default`s (derived in the original)
    println!("default {:?} {:?}", Arg::default(), Arg::default() == Arg::new(""));
    println!("default {:?} {:?} {:?}", ArgGroup::default(), PossibleValue::default(), ValueHint::default());
    println!("default {:?} {:?} {:?}", Str::default(), StyledStr::default(), Id::default());
    {
        // every getter of a default argument, through a built command that uses it
        let a = Arg::default();
        println!("default {:?}", (a.get_id(), a.get_short(), a.get_long(), a.get_help().is_none(), a.get_long_help().is_none(), a.get_value_names(), a.get_num_args(), a.get_index(), a.get_value_delimiter(), a.get_value_terminator(), a.get_help_heading()));
        println!("default {:?}", (a.get_default_values(), a.get_value_hint(), a.is_required_set(), a.is_global_set(), a.is_hide_set(), a.is_last_set(), a.is_positional(), a.is_next_line_help_set(), a.is_exclusive_set(), a.is_ignore_case_set(), a.is_require_equals_set()));
        println!("default {}", Command::new("p").arg(Arg::default().long("d")).render_long_help());
    }
    // `Str`/`OsStr` against std's strings, both ways, equal, different and not UTF-8
    {
        use std::os::unix::ffi::OsStrExt;
        let texts: [&'static str; 6] = ["", "a", "ab", "A", "é", "a\0"];
        for x in texts {
            let (s, o) = (Str::from(x), OsStr::from(x));
            for y in texts {
                let (ys, yo) = (y.to_string(), std::ffi::OsStr::new(y));
                println!("eq {x:?} {y:?} {:?}", (s == *yo, *yo == s, s == yo, yo == s, o == ys, ys == o));
            }
            let bad = std::ffi::OsStr::from_bytes(b"a\xff");
            println!("eq {x:?} bad {:?}", (s == *bad, *bad == s, s == bad, bad == s));
        }
    }
    // PossibleValuesParser::from
    println!("values {:?}", PossibleValuesParser::from(["a", "b", "a"]));
    println!("values {:?}", PossibleValuesParser::from(Vec::<&'static str>::new()));
    println!("values {:?}", PossibleValuesParser::new([PossibleValue::new("x").alias("y").help("h"), PossibleValue::new("z").hide(true)]));
    println!("values {:?}", PossibleValuesParser::from((0..4).filter(|i| i % 2 == 0).map(|i| ["p", "q", "r"][i])));
    // Command::{args, subcommands, mut_args, mut_subcommands, get_opts}
    let arg_sets: Vec<Vec<Arg>> = vec![
        vec![],
        vec![Arg::new("pos")],
        vec![Arg::new("f").short('f').action(ArgAction::SetTrue).num_args(0), Arg::new("pos"), Arg::new("o").long("opt"), Arg::new("n").long("num").num_args(0..3).display_order(7), Arg::new("z").short('z').num_args(0)],
    ];
    for start in [None, Some(0usize), Some(5), Some(usize::MAX - 2), Some(usize::MAX - 1), Some(usize::MAX)] {
        for (n, set) in arg_sets.iter().enumerate() {
            let set = set.clone();
            let r = caught(std::panic::AssertUnwindSafe(move || {
                let c = Command::new("p").arg(Arg::new("first").long("first")).next_display_order(start).next_help_heading("H").args(set).arg(Arg::new("last"));
                let opts: Vec<String> = c.get_opts().map(|a| a.get_id().to_string()).collect();
                let mut calls = 0;
                let c = c.mut_args(|a| { calls += 1; let k = calls; if k % 2 == 0 { a.help(["", "", "two", "", "four", "", "six"][k]) } else { a.hide(true) } });
                (opts, calls, format!("{c:?}"))
            }));
            println!("args {start:?} {n} {r:?}");
        }
        for k in 0..4usize {
            let r = caught(move || {
                let subs = [Command::new("a").about("A"), Command::new("b").display_order(9), Command::new("c")];
                let c = Command::new("p").subcommand(Command::new("zero")).next_display_order(start).subcommands(subs.into_iter().take(k));
                let mut names = Vec::new();
                let c = c.mut_subcommands(|s| { names.push(s.get_name().to_string()); s.alias("al").version("1") });
                (names, format!("{c:?}"))
            });
            println!("subcommands {start:?} {k} {r:?}");
        }
    }
    // a panic in the closure, and the order of calls of a lazy iterator
    println!("panic {:?}", caught(|| Command::new("p").args([Arg::new("a"), Arg::new("b")]).mut_args(|a| if a.get_id() == "b" { panic!("at b") } else { a }).get_name().to_string()));
    println!("panic {:?}", caught(|| Command::new("p").subcommands([Command::new("a"), Command::new("b")]).mut_subcommands(|s| if s.get_name() == "b" { panic!("sub b") } else { s }).get_name().to_string()));
    {
        let log = std::cell::RefCell::new(Vec::new());
        struct Loud<'a>(usize, &'a std::cell::RefCell<Vec<String>>);
        impl Iterator for Loud<'_> {
            type Item = Arg;
            fn next(&mut self) -> Option<Arg> {
                self.1.borrow_mut().push(format!("next {}", self.0));
                self.0 += 1;
                [Some(Arg::new("a")), Some(Arg::new("b")), None, Some(Arg::new("after the end"))][self.0 - 1].clone()
            }
        }
        impl Drop for Loud<'_> { fn drop(&mut self) { self.1.borrow_mut().push("drop".into()); } }
        let c = Command::new("p").args(Loud(0, &log));
        println!("order {:?} {:?}", log.borrow(), c.get_arguments().map(|a| a.get_id().to_string()).collect::<Vec<_>>());
    }
}
