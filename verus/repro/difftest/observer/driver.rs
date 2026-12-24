//! The code that exercises one crate: it replays a generated command definition through the
//! builder API and records every observable result as a string. The same file is compiled into
//! both observers, once against the original and once against the annotated `clap_builder`.

/// Replaces the hex digits after every `0x` (function pointers, `TypeId`s), which differ between
/// two crates and between runs.
pub fn normalize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'0' && i + 1 < b.len() && b[i + 1] == b'x' {
            out.push_str("0x_");
            i += 2;
            while i < b.len() && b[i].is_ascii_hexdigit() {
                i += 1;
            }
        } else {
            let ch = s[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    out
}

/// Runs `f`, turning a panic into `Err(message)`.
pub fn guard<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|p| {
        if let Some(s) = p.downcast_ref::<&str>() {
            format!("panic: {s}")
        } else if let Some(s) = p.downcast_ref::<String>() {
            format!("panic: {s}")
        } else {
            "panic: <non-string payload>".to_string()
        }
    })
}

use crate::spec::{ArgOp, ArgSpec, CmdOp, CmdSpec};
use clap_builder::builder::PossibleValuesParser;
#[cfg(feature = "default-config")]
use clap_builder::builder::Styles;
use clap_builder::{Arg, ArgAction, ArgGroup, ArgMatches, Command};
use std::fmt::Write as _;

type Obs = Vec<(&'static str, String)>;

/// The crate is built without its `string` feature, so names and texts must be `&'static str`.
/// Each generated string is leaked once (a few megabytes for a whole run).
fn st(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

fn sv(v: Vec<String>) -> Vec<&'static str> {
    v.into_iter().map(st).collect()
}

fn deferred(c: Command) -> Command {
    c.about("deferred about")
        .arg(Arg::new("deferred_arg").long("deferred-arg").action(ArgAction::SetTrue))
}

fn action(i: u8) -> ArgAction {
    match i {
        0 => ArgAction::Set,
        1 => ArgAction::Append,
        2 => ArgAction::SetTrue,
        3 => ArgAction::SetFalse,
        4 => ArgAction::Count,
        5 => ArgAction::Help,
        6 => ArgAction::HelpShort,
        7 => ArgAction::HelpLong,
        _ => ArgAction::Version,
    }
}

fn value_parser(a: Arg, i: u8) -> Arg {
    match i {
        0 => a.value_parser(clap_builder::value_parser!(String)),
        1 => a.value_parser(clap_builder::value_parser!(u8)),
        2 => a.value_parser(PossibleValuesParser::new(["fast", "slow", "medium"])),
        3 => a.value_parser(clap_builder::value_parser!(i64).range(-5..10)),
        4 => a.value_parser(clap_builder::builder::BoolishValueParser::new()),
        5 => a.value_parser(clap_builder::builder::FalseyValueParser::new()),
        6 => a.value_parser(clap_builder::value_parser!(std::path::PathBuf)),
        7 => a.value_parser(clap_builder::builder::NonEmptyStringValueParser::new()),
        8 => a.value_parser(clap_builder::value_parser!(std::ffi::OsString)),
        _ => a.value_parser(clap_builder::value_parser!(bool)),
    }
}

#[allow(deprecated)]
fn apply_setting(c: Command, i: u8, yes: bool) -> Command {
    match i {
        0 => c.no_binary_name(yes),
        1 => c.ignore_errors(yes),
        2 => c.args_override_self(yes),
        3 => c.dont_delimit_trailing_values(yes),
        4 => c.disable_version_flag(yes),
        5 => c.propagate_version(yes),
        6 => c.next_line_help(yes),
        7 => c.disable_help_flag(yes),
        8 => c.disable_help_subcommand(yes),
        9 => c.disable_colored_help(yes),
        10 => c.help_expected(yes),
        11 => c.hide_possible_values(yes),
        12 => c.infer_long_args(yes),
        13 => c.infer_subcommands(yes),
        14 => c.flatten_help(yes),
        15 => c.arg_required_else_help(yes),
        16 => c.allow_missing_positional(yes),
        17 => c.hide(yes),
        18 => c.subcommand_required(yes),
        19 => c.allow_external_subcommands(yes),
        20 => c.args_conflicts_with_subcommands(yes),
        21 => c.subcommand_precedence_over_arg(yes),
        22 => c.subcommand_negates_reqs(yes),
        23 => c.multicall(yes),
        24 => c.allow_hyphen_values(yes),
        25 => c.allow_negative_numbers(yes),
        _ => c.trailing_var_arg(yes),
    }
}

fn build_arg(spec: &ArgSpec) -> Arg {
    let mut a = Arg::new(st(spec.id.clone()));
    for op in &spec.ops {
        a = match op.clone() {
            ArgOp::Short(c) => a.short(c),
            ArgOp::Long(l) => a.long(st(l)),
            ArgOp::Alias(l) => a.alias(st(l)),
            ArgOp::VisibleAlias(l) => a.visible_alias(st(l)),
            ArgOp::ShortAlias(c) => a.short_alias(c),
            ArgOp::VisibleShortAlias(c) => a.visible_short_alias(c),
            ArgOp::Aliases(v) => a.aliases(sv(v)),
            ArgOp::VisibleAliases(v) => a.visible_aliases(sv(v)),
            ArgOp::Action(i) => a.action(action(i)),
            ArgOp::NumArgs(lo, hi) => a.num_args(lo..=hi),
            ArgOp::NumArgsFrom(lo) => a.num_args(lo..),
            ArgOp::NumArgsExact(n) => a.num_args(n),
            ArgOp::ValueName(s) => a.value_name(st(s)),
            ArgOp::ValueNames(v) => a.value_names(sv(v)),
            ArgOp::Required(b) => a.required(b),
            ArgOp::Global(b) => a.global(b),
            ArgOp::Hide(b) => a.hide(b),
            ArgOp::Last(b) => a.last(b),
            ArgOp::Exclusive(b) => a.exclusive(b),
            ArgOp::Help(s) => a.help(st(s)),
            ArgOp::LongHelp(s) => a.long_help(st(s)),
            ArgOp::DefaultValue(s) => a.default_value(st(s)),
            ArgOp::DefaultValues(v) => a.default_values(sv(v)),
            ArgOp::DefaultMissingValue(s) => a.default_missing_value(st(s)),
            ArgOp::ValueDelimiter(c) => a.value_delimiter(c),
            ArgOp::ValueTerminator(s) => a.value_terminator(st(s)),
            ArgOp::RequireEquals(b) => a.require_equals(b),
            ArgOp::AllowHyphenValues(b) => a.allow_hyphen_values(b),
            ArgOp::AllowNegativeNumbers(b) => a.allow_negative_numbers(b),
            ArgOp::TrailingVarArg(b) => a.trailing_var_arg(b),
            ArgOp::Index(i) => a.index(i),
            ArgOp::IgnoreCase(b) => a.ignore_case(b),
            ArgOp::ConflictsWith(s) => a.conflicts_with(st(s)),
            ArgOp::ConflictsWithAll(v) => a.conflicts_with_all(sv(v)),
            ArgOp::Requires(s) => a.requires(st(s)),
            ArgOp::OverridesWith(s) => a.overrides_with(st(s)),
            ArgOp::RequiredUnlessPresent(s) => a.required_unless_present(st(s)),
            ArgOp::RequiredUnlessPresentAny(v) => a.required_unless_present_any(sv(v)),
            ArgOp::RequiredIfEq(s, v) => a.required_if_eq(st(s), st(v)),
            ArgOp::DefaultValueIf(s, v, d) => a.default_value_if(st(s), st(v), st(d)),
            ArgOp::Group(g) => a.group(st(g)),
            ArgOp::DisplayOrder(o) => a.display_order(o),
            ArgOp::HelpHeading(h) => a.help_heading(h.map(st)),
            ArgOp::NextLineHelp(b) => a.next_line_help(b),
            ArgOp::HidePossibleValues(b) => a.hide_possible_values(b),
            ArgOp::HideDefaultValue(b) => a.hide_default_value(b),
            ArgOp::HideShortHelp(b) => a.hide_short_help(b),
            ArgOp::HideLongHelp(b) => a.hide_long_help(b),
            ArgOp::ValueParser(i) => value_parser(a, i),
            ArgOp::Raw(b) => a.raw(b),
        };
    }
    a
}

fn build_cmd(spec: &CmdSpec) -> Command {
    let mut c = Command::new(st(spec.name.clone()));
    for op in &spec.ops {
        c = match op.clone() {
            CmdOp::Version(s) => c.version(st(s)),
            CmdOp::LongVersion(s) => c.long_version(st(s)),
            CmdOp::Author(s) => c.author(st(s)),
            CmdOp::About(Some(s)) => c.about(st(s)),
            CmdOp::About(None) => c.about(None::<&'static str>),
            CmdOp::LongAbout(s) => c.long_about(st(s)),
            CmdOp::BeforeHelp(s) => c.before_help(st(s)),
            CmdOp::AfterHelp(s) => c.after_help(st(s)),
            CmdOp::BeforeLongHelp(s) => c.before_long_help(st(s)),
            CmdOp::AfterLongHelp(s) => c.after_long_help(st(s)),
            CmdOp::BinName(s) => c.bin_name(st(s)),
            CmdOp::DisplayName(s) => c.display_name(st(s)),
            CmdOp::OverrideUsage(s) => c.override_usage(st(s)),
            CmdOp::Setting(i, b) => apply_setting(c, i, b),
            CmdOp::ShortFlag(ch) => c.short_flag(ch),
            CmdOp::LongFlag(s) => c.long_flag(st(s)),
            CmdOp::Alias(s) => c.alias(st(s)),
            CmdOp::VisibleAlias(s) => c.visible_alias(st(s)),
            CmdOp::ShortFlagAlias(ch) => c.short_flag_alias(ch),
            CmdOp::VisibleShortFlagAlias(ch) => c.visible_short_flag_alias(ch),
            CmdOp::LongFlagAlias(s) => c.long_flag_alias(st(s)),
            CmdOp::VisibleLongFlagAlias(s) => c.visible_long_flag_alias(st(s)),
            CmdOp::Aliases(v) => c.aliases(sv(v)),
            CmdOp::VisibleAliases(v) => c.visible_aliases(sv(v)),
            CmdOp::DisplayOrder(o) => c.display_order(o),
            CmdOp::NextDisplayOrder(o) => c.next_display_order(o),
            CmdOp::NextHelpHeading(Some(h)) => c.next_help_heading(st(h)),
            CmdOp::NextHelpHeading(None) => c.next_help_heading(None::<&'static str>),
            CmdOp::SubcommandValueName(s) => c.subcommand_value_name(st(s)),
            CmdOp::SubcommandHelpHeading(s) => c.subcommand_help_heading(st(s)),
            CmdOp::Arg(a) => c.arg(build_arg(&a)),
            CmdOp::Group(g) => {
                let mut grp = ArgGroup::new(st(g.id.clone())).args(sv(g.args.clone())).required(g.required).multiple(g.multiple);
                for r in &g.requires {
                    grp = grp.requires(st(r.clone()));
                }
                for x in &g.conflicts {
                    grp = grp.conflicts_with(st(x.clone()));
                }
                c.group(grp)
            }
            CmdOp::Subcommand(s) => c.subcommand(build_cmd(&s)),
            CmdOp::Defer => c.defer(deferred),
            #[cfg(feature = "default-config")]
            CmdOp::Styles(0) => c.styles(Styles::plain()),
            #[cfg(feature = "default-config")]
            CmdOp::Styles(_) => c.styles(Styles::styled().context_value(Styles::plain().get_header().clone())),
            #[cfg(not(feature = "default-config"))]
            CmdOp::Styles(_) => c,
            CmdOp::TermWidth(w) => c.term_width(w),
            CmdOp::MaxTermWidth(w) => c.max_term_width(w),
            #[cfg(feature = "default-config")]
            CmdOp::Color(i) => c.color(match i {
                0 => clap_builder::ColorChoice::Auto,
                1 => clap_builder::ColorChoice::Always,
                _ => clap_builder::ColorChoice::Never,
            }),
            #[cfg(not(feature = "default-config"))]
            CmdOp::Color(_) => c,
            #[cfg(feature = "default-config")]
            CmdOp::HelpTemplate(s) => c.help_template(st(s)),
            #[cfg(not(feature = "default-config"))]
            CmdOp::HelpTemplate(_) => c,
            CmdOp::Name(s) => c.name(st(s)),
        };
    }
    c
}

#[allow(deprecated)]
fn arg_getters(a: &Arg, o: &mut String) {
    let _ = write!(
        o,
        "arg {} short={:?} long={:?} help={:?} long_help={:?} ord={} heading={:?} names={:?} num={:?} delim={:?} term={:?} index={:?} defaults={:?} pos={} action={:?} hint={:?} parser={:?} pv={:?} vis_aliases={:?} all_aliases={:?} aliases={:?} vis_short={:?} all_short={:?} short_vis={:?} long_vis={:?}",
        a.get_id(),
        a.get_short(),
        a.get_long(),
        a.get_help().map(|s| s.to_string()),
        a.get_long_help().map(|s| s.to_string()),
        a.get_display_order(),
        a.get_help_heading(),
        a.get_value_names().map(|v| v.iter().map(|s| s.to_string()).collect::<Vec<_>>()),
        a.get_num_args(),
        a.get_value_delimiter(),
        a.get_value_terminator().map(|s| s.to_string()),
        a.get_index(),
        a.get_default_values().iter().map(|v| v.to_string_lossy().into_owned()).collect::<Vec<_>>(),
        a.is_positional(),
        a.get_action(),
        a.get_value_hint(),
        a.get_value_parser().type_id(),
        a.get_possible_values().iter().map(|p| p.get_name().to_string()).collect::<Vec<_>>(),
        a.get_visible_aliases(),
        a.get_all_aliases(),
        a.get_aliases(),
        a.get_visible_short_aliases(),
        a.get_all_short_aliases(),
        a.get_short_and_visible_aliases(),
        a.get_long_and_visible_aliases(),
    );
    let _ = write!(
        o,
        " flags={:?}",
        [
            a.is_required_set(),
            a.is_allow_hyphen_values_set(),
            a.is_allow_negative_numbers_set(),
            a.is_global_set(),
            a.is_next_line_help_set(),
            a.is_hide_set(),
            a.is_hide_default_value_set(),
            a.is_hide_possible_values_set(),
            a.is_hide_short_help_set(),
            a.is_hide_long_help_set(),
            a.is_require_equals_set(),
            a.is_exclusive_set(),
            a.is_trailing_var_arg_set(),
            a.is_last_set(),
            a.is_ignore_case_set(),
        ]
    );
    let _ = writeln!(o, " debug={}", normalize(&format!("{a:?}")));
}

#[allow(deprecated)]
fn cmd_getters(c: &Command, o: &mut String) {
    let _ = write!(
        o,
        "cmd {} display={:?} bin={:?} ver={:?} lver={:?} author={:?} short={:?} long={:?} about={:?} labout={:?} usage={:?} heading={:?} ord={} vis={:?} all={:?} vis_s={:?} all_s={:?} vis_l={:?} all_l={:?} aliases={:?} names={:?} sub_heading={:?} sub_name={:?} has_sub={} color={:?} before={:?} lbefore={:?} after={:?} lafter={:?} ext_parser={:?} styles={:?}",
        c.get_name(),
        c.get_display_name(),
        c.get_bin_name(),
        c.get_version(),
        c.get_long_version(),
        c.get_author(),
        c.get_short_flag(),
        c.get_long_flag(),
        c.get_about().map(|s| s.to_string()),
        c.get_long_about().map(|s| s.to_string()),
        c.get_overridden_usage().map(|s| s.to_string()),
        c.get_next_help_heading(),
        c.get_display_order(),
        c.get_visible_aliases().collect::<Vec<_>>(),
        c.get_all_aliases().collect::<Vec<_>>(),
        c.get_visible_short_flag_aliases().collect::<Vec<_>>(),
        c.get_all_short_flag_aliases().collect::<Vec<_>>(),
        c.get_visible_long_flag_aliases().collect::<Vec<_>>(),
        c.get_all_long_flag_aliases().collect::<Vec<_>>(),
        c.get_aliases().collect::<Vec<_>>(),
        c.get_name_and_visible_aliases(),
        c.get_subcommand_help_heading(),
        c.get_subcommand_value_name(),
        c.has_subcommands(),
        c.get_color(),
        c.get_before_help().map(|s| s.to_string()),
        c.get_before_long_help().map(|s| s.to_string()),
        c.get_after_help().map(|s| s.to_string()),
        c.get_after_long_help().map(|s| s.to_string()),
        c.get_external_subcommand_value_parser().map(|p| p.type_id()),
        c.get_styles(),
    );
    let _ = writeln!(
        o,
        " flags={:?}",
        [
            c.is_no_binary_name_set(),
            c.is_dont_delimit_trailing_values_set(),
            c.is_disable_version_flag_set(),
            c.is_propagate_version_set(),
            c.is_next_line_help_set(),
            c.is_disable_help_flag_set(),
            c.is_disable_help_subcommand_set(),
            c.is_disable_colored_help_set(),
            c.is_arg_required_else_help_set(),
            c.is_allow_negative_numbers_set(),
            c.is_trailing_var_arg_set(),
            c.is_allow_missing_positional_set(),
            c.is_hide_set(),
            c.is_subcommand_required_set(),
            c.is_allow_external_subcommands_set(),
            c.is_args_conflicts_with_subcommands_set(),
            c.is_args_override_self(),
            c.is_subcommand_precedence_over_arg_set(),
            c.is_subcommand_negates_reqs_set(),
            c.is_multicall_set(),
            c.is_flatten_help_set(),
            c.is_dont_collapse_args_in_usage_set(),
        ]
    );
    for a in c.get_arguments() {
        arg_getters(a, o);
    }
    let _ = writeln!(
        o,
        "positionals={:?} opts={:?}",
        c.get_positionals().map(|a| a.get_id().to_string()).collect::<Vec<_>>(),
        c.get_opts().map(|a| a.get_id().to_string()).collect::<Vec<_>>()
    );
    for g in c.get_groups() {
        let mut g2 = g.clone();
        let _ = writeln!(
            o,
            "group {} required={} multiple={} args={:?}",
            g.get_id(),
            g.is_required_set(),
            g2.is_multiple(),
            g.get_args().map(|i| i.to_string()).collect::<Vec<_>>()
        );
    }
    for s in c.get_subcommands() {
        cmd_getters(s, o);
    }
}

fn matches(m: &ArgMatches, o: &mut String) {
    let ids: Vec<String> = m.ids().map(|i| i.as_str().to_string()).collect();
    let _ = write!(o, "ids={ids:?}");
    for id in &ids {
        let _ = write!(
            o,
            " | {id}: src={:?} raw={:?} idx={:?} str={:?} bool={:?} u8={:?} i64={:?} os={:?}",
            m.value_source(id),
            m.try_get_raw(id).map(|v| v.map(|v| v.map(|s| s.to_string_lossy().into_owned()).collect::<Vec<_>>())),
            m.indices_of(id).map(|v| v.collect::<Vec<_>>()),
            m.try_get_one::<String>(id),
            m.try_get_one::<bool>(id),
            m.try_get_one::<u8>(id),
            m.try_get_one::<i64>(id),
            m.try_get_one::<std::ffi::OsString>(id),
        );
    }
    let _ = write!(o, " args_present={} debug={}", m.args_present(), normalize(&format!("{m:?}")));
    if let Some((name, sub)) = m.subcommand() {
        let _ = write!(o, " sub={name} [");
        matches(sub, o);
        let _ = write!(o, "]");
    }
}

/// Plain text, and with the `color` feature also the ANSI-styled text.
fn styled(t: &clap_builder::builder::StyledStr) -> String {
    #[cfg(feature = "default-config")]
    return format!("{t} | ansi: {}", t.ansi());
    #[cfg(not(feature = "default-config"))]
    return t.to_string();
}

fn error(e: &clap_builder::Error) -> String {
    format!(
        "kind={:?} exit={} stderr={} text={:?} ansi={:?}",
        e.kind(),
        e.exit_code(),
        e.use_stderr(),
        e.to_string(),
        styled(&e.render())
    )
}

/// All observations for one command definition and its argument vectors.
pub fn run(spec: &CmdSpec, argvs: &[Vec<String>]) -> Obs {
    let mut obs: Obs = Vec::new();
    let mut cmd = match guard(|| build_cmd(spec)) {
        Ok(c) => {
            obs.push(("construct", "ok".to_string()));
            c
        }
        Err(p) => {
            obs.push(("construct", p));
            return obs;
        }
    };
    // state before `build`: getters and the derived `Debug`
    let mut s = String::new();
    obs.push(("getters", guard(|| cmd_getters(&cmd, &mut s)).map(|_| s).unwrap_or_else(|p| p)));
    obs.push(("debug", normalize(&format!("{cmd:?}"))));
    // `build` (runs the debug assertions in a debug build)
    let mut built = cmd.clone();
    match guard(|| built.build()) {
        Ok(()) => {
            obs.push(("build", "ok".to_string()));
            let mut s = String::new();
            obs.push(("getters", guard(|| cmd_getters(&built, &mut s)).map(|_| s).unwrap_or_else(|p| p)));
            obs.push(("debug", normalize(&format!("{built:?}"))));
        }
        Err(p) => {
            obs.push(("build", p));
            return obs;
        }
    }
    // help, usage, version
    obs.push(("render", guard(|| styled(&cmd.clone().render_help())).unwrap_or_else(|p| p)));
    obs.push(("render", guard(|| styled(&cmd.clone().render_long_help())).unwrap_or_else(|p| p)));
    obs.push(("render", guard(|| styled(&cmd.clone().render_usage())).unwrap_or_else(|p| p)));
    obs.push(("render", guard(|| cmd.render_version()).unwrap_or_else(|p| p)));
    obs.push(("render", guard(|| cmd.render_long_version()).unwrap_or_else(|p| p)));
    // parsing (one command value for all argument vectors, as an application would)
    for argv in argvs {
        let r = guard(|| cmd.try_get_matches_from_mut(argv.clone()));
        let o = match r {
            Ok(Ok(m)) => {
                let mut s = String::from("ok ");
                match guard(|| matches(&m, &mut s)) {
                    Ok(()) => s,
                    Err(p) => format!("{s} {p}"),
                }
            }
            Ok(Err(e)) => format!("err {}", error(&e)),
            Err(p) => {
                obs.push(("parse", p));
                return obs;
            }
        };
        obs.push(("parse", format!("argv={argv:?} {o}")));
    }
    obs
}
