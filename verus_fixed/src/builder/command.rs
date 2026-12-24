#![cfg_attr(not(feature = "usage"), allow(unused_mut))]

// Std
use std::env;
use std::ffi::OsString;
use std::fmt;
use std::io;
use std::ops::Index;
use std::path::Path;

// Internal
use crate::builder::ArgAction;
use crate::builder::IntoResettable;
use crate::builder::PossibleValue;
use crate::builder::Str;
use crate::builder::StyledStr;
use crate::builder::Styles;
use crate::builder::app_settings::{AppFlags, AppSettings};
use crate::builder::arg_settings::ArgSettings;
use crate::builder::ext::Extension;
use crate::builder::ext::Extensions;
use crate::builder::{Arg, ArgGroup, ArgPredicate};
use crate::error::ErrorKind;
use crate::error::Result as ClapResult;
use crate::mkeymap::MKeyMap;
use crate::output::fmt::Stream;
use crate::output::{Usage, fmt::Colorizer, write_help};
use crate::parser::{ArgMatcher, ArgMatches, Parser};
use crate::util::ChildGraph;
use crate::util::{Id, color::ColorChoice};
use crate::{Error, INTERNAL_ERROR_MSG};
use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::iter::IteratorSpec;

#[cfg(debug_assertions)]
use crate::builder::debug_asserts::assert_app;

/// Build a command-line interface.
///
/// This includes defining arguments, subcommands, parser behavior, and help output.
/// Once all configuration is complete,
/// the [`Command::get_matches`] family of methods starts the runtime-parsing
/// process. These methods then return information about the user supplied
/// arguments (or lack thereof).
///
/// When deriving a [`Parser`][crate::Parser], you can use
/// [`CommandFactory::command`][crate::CommandFactory::command] to access the
/// `Command`.
///
/// - [Basic API][crate::Command#basic-api]
/// - [Application-wide Settings][crate::Command#application-wide-settings]
/// - [Command-specific Settings][crate::Command#command-specific-settings]
/// - [Subcommand-specific Settings][crate::Command#subcommand-specific-settings]
/// - [Reflection][crate::Command#reflection]
///
/// # Examples
///
/// ```no_run
/// # use clap_builder as clap;
/// # use clap::{Command, Arg};
/// let m = Command::new("My Program")
///     .author("Me, me@mail.com")
///     .version("1.0.2")
///     .about("Explains in brief what the program does")
///     .arg(
///         Arg::new("in_file")
///     )
///     .after_help("Longer explanation to appear after the options when \
///                  displaying the help information from --help or -h")
///     .get_matches();
///
/// // Your program logic starts here...
/// ```
/// [`Command::get_matches`]: Command::get_matches()
#[verus_verify(external_derive(Clone), external_derive(Debug))]
#[derive(Debug, Clone)]
pub struct Command {
    name: Str,
    long_flag: Option<Str>,
    short_flag: Option<char>,
    display_name: Option<String>,
    bin_name: Option<String>,
    author: Option<Str>,
    version: Option<Str>,
    long_version: Option<Str>,
    about: Option<StyledStr>,
    long_about: Option<StyledStr>,
    before_help: Option<StyledStr>,
    before_long_help: Option<StyledStr>,
    after_help: Option<StyledStr>,
    after_long_help: Option<StyledStr>,
    aliases: Vec<(Str, bool)>,             // (name, visible)
    short_flag_aliases: Vec<(char, bool)>, // (name, visible)
    long_flag_aliases: Vec<(Str, bool)>,   // (name, visible)
    usage_str: Option<StyledStr>,
    usage_name: Option<String>,
    help_str: Option<StyledStr>,
    disp_ord: Option<usize>,
    #[cfg(feature = "help")]
    template: Option<StyledStr>,
    settings: AppFlags,
    g_settings: AppFlags,
    args: MKeyMap,
    subcommands: Vec<Self>,
    groups: Vec<ArgGroup>,
    current_help_heading: Option<Str>,
    current_disp_ord: Option<usize>,
    subcommand_value_name: Option<Str>,
    subcommand_heading: Option<Str>,
    external_value_parser: Option<super::ValueParser>,
    long_help_exists: bool,
    deferred: Option<Deferred>,
    #[cfg(feature = "unstable-ext")]
    ext: Extensions,
    app_ext: Extensions,
}

/// The function given to [`Command::defer`].
///
/// Verus does not support function-pointer types, so `Command` holds the function in this newtype
/// (an executable change for Verus, see `VERIFICATION.md`). Its `Debug` forwards to the pointer's,
/// so `Command`'s derived `Debug` output is the same as with the bare `fn`.
#[derive(Clone, Copy)]
pub(crate) struct Deferred(fn(Command) -> Command);

impl fmt::Debug for Deferred {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&self.0, f)
    }
}

verus! {

/// Spec (Verus only): the settings of a [`Command`] that its builder methods turn on and off, one
/// `bool` per setting.
#[cfg(verus_keep_ghost)]
pub ghost struct CommandSettings {
    pub ignore_errors: bool,
    pub allow_hyphen_values: bool,
    pub allow_negative_numbers: bool,
    pub all_args_override_self: bool,
    pub allow_missing_positional: bool,
    pub trailing_var_arg: bool,
    pub dont_delimit_trailing_values: bool,
    pub infer_long_args: bool,
    pub infer_subcommands: bool,
    pub subcommand_required: bool,
    pub allow_external_subcommands: bool,
    pub multicall: bool,
    pub subcommands_negate_reqs: bool,
    pub args_negate_subcommands: bool,
    pub subcommand_precedence_over_arg: bool,
    pub flatten_help: bool,
    pub arg_required_else_help: bool,
    pub next_line_help: bool,
    pub disable_colored_help: bool,
    pub disable_help_flag: bool,
    pub disable_help_subcommand: bool,
    pub disable_version_flag: bool,
    pub propagate_version: bool,
    pub hidden: bool,
    pub hide_possible_values: bool,
    pub help_expected: bool,
    pub no_binary_name: bool,
    pub color_auto: bool,
    pub color_always: bool,
    pub color_never: bool,
    pub built: bool,
    pub bin_name_built: bool,
}

/// Spec (Verus only): the state of a [`Command`] as its builder methods set it and its getters
/// report it, one field per setting (`Vec` fields as sequences; `settings` are the command's own
/// settings, `g_settings` those that are also propagated to subcommands, and a setting is on if it
/// is in either). `hidden` is the part no method of the public API sets or reports directly (the
/// key cache built by `build`, the function given to `defer`, the extensions holding styles and
/// terminal widths); a specification that leaves it unchanged says these are unchanged.
#[cfg(verus_keep_ghost)]
pub ghost struct CommandView {
    pub name: Str,
    pub long_flag: Option<Str>,
    pub short_flag: Option<char>,
    pub display_name: Option<String>,
    pub bin_name: Option<String>,
    pub author: Option<Str>,
    pub version: Option<Str>,
    pub long_version: Option<Str>,
    pub about: Option<StyledStr>,
    pub long_about: Option<StyledStr>,
    pub before_help: Option<StyledStr>,
    pub before_long_help: Option<StyledStr>,
    pub after_help: Option<StyledStr>,
    pub after_long_help: Option<StyledStr>,
    pub aliases: Seq<(Str, bool)>,
    pub short_flag_aliases: Seq<(char, bool)>,
    pub long_flag_aliases: Seq<(Str, bool)>,
    pub usage_str: Option<StyledStr>,
    pub usage_name: Option<String>,
    pub help_str: Option<StyledStr>,
    pub disp_ord: Option<usize>,
    #[cfg(feature = "help")]
    pub template: Option<StyledStr>,
    pub settings: CommandSettings,
    pub g_settings: CommandSettings,
    pub args: Seq<Arg>,
    pub subcommands: Seq<Command>,
    pub groups: Seq<ArgGroup>,
    pub current_help_heading: Option<Str>,
    pub current_disp_ord: Option<usize>,
    pub subcommand_value_name: Option<Str>,
    pub subcommand_heading: Option<Str>,
    pub external_value_parser: Option<super::ValueParser>,
    pub long_help_exists: bool,
    pub hidden: CommandHidden,
}

/// Spec (Verus only): see [`CommandView::hidden`].
#[cfg(verus_keep_ghost)]
pub ghost struct CommandHidden {
    keys: Seq<crate::mkeymap::Key>,
    deferred: Option<Deferred>,
    #[cfg(feature = "unstable-ext")]
    ext: Extensions,
    app_ext: Extensions,
}

#[cfg(verus_keep_ghost)] // `verus!` would keep an empty impl of a ghost-only type
impl CommandHidden {
    /// Spec: the cached keys of the arguments (filled by `build`).
    pub(crate) closed spec fn spec_keys(self) -> Seq<crate::mkeymap::Key> {
        self.keys
    }

    /// Spec: the width set with [`Command::term_width`], if any.
    pub closed spec fn spec_term_width(self) -> Option<usize> {
        match crate::trusted::spec_ext_get::<TermWidth>(self.app_ext) {
            Some(w) => Some(w.0),
            None => None,
        }
    }

    /// Spec: the width set with [`Command::max_term_width`], if any.
    pub closed spec fn spec_max_term_width(self) -> Option<usize> {
        match crate::trusted::spec_ext_get::<MaxTermWidth>(self.app_ext) {
            Some(w) => Some(w.0),
            None => None,
        }
    }

    /// Spec: the styles set with [`Command::styles`], if any.
    pub closed spec fn spec_styles(self) -> Option<Styles> {
        crate::trusted::spec_ext_get::<Styles>(self.app_ext)
    }

    /// Spec: nothing but the extensions holding styles and terminal widths differs from `other`.
    pub closed spec fn spec_same_but_app_ext(self, other: CommandHidden) -> bool {
        self == (CommandHidden { app_ext: self.app_ext, ..other })
    }

    /// Spec: no cached keys, no function given to [`Command::defer`], empty extensions.
    pub closed spec fn spec_none() -> CommandHidden {
        CommandHidden {
            keys: Seq::empty(),
            deferred: None,
            #[cfg(feature = "unstable-ext")]
            ext: crate::trusted::spec_ext_empty(),
            app_ext: crate::trusted::spec_ext_empty(),
        }
    }

    /// Spec: whether a function given to [`Command::defer`] has not been run yet.
    pub closed spec fn spec_has_deferred(self) -> bool {
        self.deferred is Some
    }
}

#[cfg(verus_keep_ghost)] // `verus!` would keep an empty impl of a ghost-only type
impl CommandSettings {
    /// Spec: the settings stored in `flags`.
    pub(crate) closed spec fn spec_from_flags(flags: AppFlags) -> CommandSettings {
        CommandSettings {
            ignore_errors: flags.spec_is_set(AppSettings::IgnoreErrors),
            allow_hyphen_values: flags.spec_is_set(AppSettings::AllowHyphenValues),
            allow_negative_numbers: flags.spec_is_set(AppSettings::AllowNegativeNumbers),
            all_args_override_self: flags.spec_is_set(AppSettings::AllArgsOverrideSelf),
            allow_missing_positional: flags.spec_is_set(AppSettings::AllowMissingPositional),
            trailing_var_arg: flags.spec_is_set(AppSettings::TrailingVarArg),
            dont_delimit_trailing_values: flags.spec_is_set(AppSettings::DontDelimitTrailingValues),
            infer_long_args: flags.spec_is_set(AppSettings::InferLongArgs),
            infer_subcommands: flags.spec_is_set(AppSettings::InferSubcommands),
            subcommand_required: flags.spec_is_set(AppSettings::SubcommandRequired),
            allow_external_subcommands: flags.spec_is_set(AppSettings::AllowExternalSubcommands),
            multicall: flags.spec_is_set(AppSettings::Multicall),
            subcommands_negate_reqs: flags.spec_is_set(AppSettings::SubcommandsNegateReqs),
            args_negate_subcommands: flags.spec_is_set(AppSettings::ArgsNegateSubcommands),
            subcommand_precedence_over_arg: flags.spec_is_set(AppSettings::SubcommandPrecedenceOverArg),
            flatten_help: flags.spec_is_set(AppSettings::FlattenHelp),
            arg_required_else_help: flags.spec_is_set(AppSettings::ArgRequiredElseHelp),
            next_line_help: flags.spec_is_set(AppSettings::NextLineHelp),
            disable_colored_help: flags.spec_is_set(AppSettings::DisableColoredHelp),
            disable_help_flag: flags.spec_is_set(AppSettings::DisableHelpFlag),
            disable_help_subcommand: flags.spec_is_set(AppSettings::DisableHelpSubcommand),
            disable_version_flag: flags.spec_is_set(AppSettings::DisableVersionFlag),
            propagate_version: flags.spec_is_set(AppSettings::PropagateVersion),
            hidden: flags.spec_is_set(AppSettings::Hidden),
            hide_possible_values: flags.spec_is_set(AppSettings::HidePossibleValues),
            help_expected: flags.spec_is_set(AppSettings::HelpExpected),
            no_binary_name: flags.spec_is_set(AppSettings::NoBinaryName),
            color_auto: flags.spec_is_set(AppSettings::ColorAuto),
            color_always: flags.spec_is_set(AppSettings::ColorAlways),
            color_never: flags.spec_is_set(AppSettings::ColorNever),
            built: flags.spec_is_set(AppSettings::Built),
            bin_name_built: flags.spec_is_set(AppSettings::BinNameBuilt),
        }
    }

    /// Spec: no setting is on.
    pub open spec fn spec_none() -> CommandSettings {
        CommandSettings {
            ignore_errors: false,
            allow_hyphen_values: false,
            allow_negative_numbers: false,
            all_args_override_self: false,
            allow_missing_positional: false,
            trailing_var_arg: false,
            dont_delimit_trailing_values: false,
            infer_long_args: false,
            infer_subcommands: false,
            subcommand_required: false,
            allow_external_subcommands: false,
            multicall: false,
            subcommands_negate_reqs: false,
            args_negate_subcommands: false,
            subcommand_precedence_over_arg: false,
            flatten_help: false,
            arg_required_else_help: false,
            next_line_help: false,
            disable_colored_help: false,
            disable_help_flag: false,
            disable_help_subcommand: false,
            disable_version_flag: false,
            propagate_version: false,
            hidden: false,
            hide_possible_values: false,
            help_expected: false,
            no_binary_name: false,
            color_auto: false,
            color_always: false,
            color_never: false,
            built: false,
            bin_name_built: false,
        }
    }
}

impl Command {
    /// Spec: the command's own settings.
    pub(crate) closed spec fn spec_settings(&self) -> AppFlags {
        self.settings
    }

    /// Spec: the settings that are also propagated to subcommands.
    pub(crate) closed spec fn spec_g_settings(&self) -> AppFlags {
        self.g_settings
    }

    /// Spec: see [`CommandView::hidden`].
    pub closed spec fn spec_hidden(&self) -> CommandHidden {
        CommandHidden {
            keys: self.args.spec_keys(),
            deferred: self.deferred,
            #[cfg(feature = "unstable-ext")]
            ext: self.ext,
            app_ext: self.app_ext,
        }
    }

    /// Spec: the view of this `Command` (`cmd@`).
    pub closed spec fn spec_view(&self) -> CommandView {
        CommandView {
            name: self.name,
            long_flag: self.long_flag,
            short_flag: self.short_flag,
            display_name: self.display_name,
            bin_name: self.bin_name,
            author: self.author,
            version: self.version,
            long_version: self.long_version,
            about: self.about,
            long_about: self.long_about,
            before_help: self.before_help,
            before_long_help: self.before_long_help,
            after_help: self.after_help,
            after_long_help: self.after_long_help,
            aliases: self.aliases@,
            short_flag_aliases: self.short_flag_aliases@,
            long_flag_aliases: self.long_flag_aliases@,
            usage_str: self.usage_str,
            usage_name: self.usage_name,
            help_str: self.help_str,
            disp_ord: self.disp_ord,
            #[cfg(feature = "help")]
            template: self.template,
            settings: CommandSettings::spec_from_flags(self.spec_settings()),
            g_settings: CommandSettings::spec_from_flags(self.spec_g_settings()),
            args: self.args.spec_args(),
            subcommands: self.subcommands@,
            groups: self.groups@,
            current_help_heading: self.current_help_heading,
            current_disp_ord: self.current_disp_ord,
            subcommand_value_name: self.subcommand_value_name,
            subcommand_heading: self.subcommand_heading,
            external_value_parser: self.external_value_parser,
            long_help_exists: self.long_help_exists,
            hidden: self.spec_hidden(),
        }
    }

    /// Spec: whether the short flag, or an alias of it, is `flag`.
    pub open spec fn spec_short_flag_aliases_to(c: CommandView, flag: char) -> bool {
        c.short_flag == Some(flag)
            || exists|i: int| 0 <= i < c.short_flag_aliases.len() && (#[trigger] c.short_flag_aliases[i]).0 == flag
    }

    /// Spec: whether the long flag, or an alias of it, is `flag`.
    pub open spec fn spec_long_flag_aliases_to(c: CommandView, flag: Seq<char>) -> bool {
        (c.long_flag matches Some(l) && l.spec_as_str()@ == flag)
            || exists|i: int| 0 <= i < c.long_flag_aliases.len()
                && (#[trigger] c.long_flag_aliases[i]).0.spec_as_str()@ == flag
    }

    /// Spec: a subcommand that is not hidden and not the `help` one.
    pub open spec fn spec_is_visible(c: Command) -> bool {
        c@.name.spec_as_str()@ != "help"@ && !(c@.settings.hidden || c@.g_settings.hidden)
    }

    /// Spec: `c` has a group with this id.
    pub open spec fn spec_has_group(c: CommandView, id: Seq<char>) -> bool {
        exists|g: int| 0 <= g < c.groups.len() && (#[trigger] c.groups[g])@.id.spec_as_str()@ == id
    }

    /// Spec: `c` has an argument with this id.
    pub open spec fn spec_has_arg(c: CommandView, id: Seq<char>) -> bool {
        exists|j: int| 0 <= j < c.args.len() && (#[trigger] c.args[j])@.id.spec_as_str()@ == id
    }

    /// Spec: every member of a group is an argument or a group.
    pub open spec fn spec_groups_closed(c: CommandView) -> bool {
        forall|k: int, m: int| #![trigger c.groups[k]@.args[m]]
            0 <= k < c.groups.len() && 0 <= m < c.groups[k]@.args.len() ==>
                Command::spec_has_arg(c, c.groups[k]@.args[m].spec_as_str()@)
                || Command::spec_has_group(c, c.groups[k]@.args[m].spec_as_str()@)
    }

    /// Spec: different ids, each of an argument of `c`.
    pub open spec fn spec_arg_ids(c: CommandView, ids: Seq<Id>) -> bool {
        &&& forall|i: int| 0 <= i < ids.len() ==> Command::spec_has_arg(c, (#[trigger] ids[i]).spec_as_str()@)
        &&& forall|i: int, j: int| 0 <= i < j < ids.len() ==> (#[trigger] ids[i]).spec_as_str()@ != (#[trigger] ids[j]).spec_as_str()@
    }

    /// Spec: whether the name, or an alias of it, is the platform string `name`.
    pub open spec fn spec_aliases_to(c: CommandView, name: &std::ffi::OsStr) -> bool {
        name == crate::trusted::spec_os_str_new(c.name.spec_as_str())
            || exists|i: int| 0 <= i < c.aliases.len()
                && name == crate::trusted::spec_os_str_new((#[trigger] c.aliases[i]).0.spec_as_str())
    }

    /// Spec: the names in an alias list that are visible, in the order they were added.
    pub open spec fn spec_visible(aliases: Seq<(Str, bool)>) -> Seq<&'static str> {
        aliases.filter(|a: (Str, bool)| a.1).map_values(|a: (Str, bool)| a.0.spec_as_str())
    }

    /// Spec: the view of `Command::default()`: name `""`, nothing set, display
    /// order of the next argument or subcommand 0.
    pub open spec fn spec_default_view() -> CommandView {
        CommandView {
            name: Str::spec_from_static(""),
            long_flag: None,
            short_flag: None,
            display_name: None,
            bin_name: None,
            author: None,
            version: None,
            long_version: None,
            about: None,
            long_about: None,
            before_help: None,
            before_long_help: None,
            after_help: None,
            after_long_help: None,
            aliases: Seq::empty(),
            short_flag_aliases: Seq::empty(),
            long_flag_aliases: Seq::empty(),
            usage_str: None,
            usage_name: None,
            help_str: None,
            disp_ord: None,
            #[cfg(feature = "help")]
            template: None,
            settings: CommandSettings::spec_none(),
            g_settings: CommandSettings::spec_none(),
            args: Seq::empty(),
            subcommands: Seq::empty(),
            groups: Seq::empty(),
            current_help_heading: None,
            current_disp_ord: Some(0),
            subcommand_value_name: None,
            subcommand_heading: None,
            external_value_parser: None,
            long_help_exists: false,
            hidden: CommandHidden::spec_none(),
        }
    }

    /// Spec: whether adding argument `a` to a command in state `c` (with [`Command::arg`]) is free
    /// of overflow: when `c` numbers its arguments (`next_display_order`) and `a` is not
    /// positional, the next number must not be `usize::MAX`, since it is then incremented.
    pub open spec fn spec_arg_ok(c: CommandView, a: super::arg::ArgView) -> bool {
        (c.current_disp_ord is Some && !(a.long is None && a.short is None))
            ==> c.current_disp_ord->0 < usize::MAX
    }

    /// Spec: `new` is what [`Command::arg`] adds for `item`: the argument it converts to, up to the
    /// display order and the help heading that the command may give it.
    #[verifier::prophetic]
    pub open spec fn spec_arg_from<T: Into<Arg>>(item: T, new: super::arg::ArgView) -> bool {
        exists|x: Arg| #[trigger] call_ensures(<T as Into<Arg>>::into, (item,), x)
            && new == (super::arg::ArgView { disp_ord: new.disp_ord, help_heading: new.help_heading, ..x@ })
    }

    /// Spec: `new` is what [`Command::subcommand`] adds for `item`: the command it converts to, up to
    /// the display order that the parent may give it.
    #[verifier::prophetic]
    pub open spec fn spec_subcommand_from<T: Into<Command>>(item: T, new: CommandView) -> bool {
        exists|x: Command| #[trigger] call_ensures(<T as Into<Command>>::into, (item,), x)
            && new == (CommandView { disp_ord: new.disp_ord, ..x@ })
    }

    /// Spec: `a` is an option: a flag (`short` or `long`) that takes values, as an argument does
    /// unless its number of values says otherwise.
    pub open spec fn spec_is_opt(a: super::arg::ArgView) -> bool {
        &&& !(a.long is None && a.short is None)
        &&& (a.num_vals matches Some(r) ==> r.spec_max() > 0)
    }

    /// Spec: `new` is `old` after [`Command::arg`] added argument `a`: `a` is appended; if `old`
    /// numbers its arguments and `a` is not positional, `a` gets the next number unless it has a
    /// display order, and the number is incremented; `a` gets the current help heading if it had
    /// none; nothing else changes.
    pub open spec fn spec_arg_pushed(old: CommandView, a: super::arg::ArgView, new: CommandView) -> bool {
        let bump = old.current_disp_ord is Some && !(a.long is None && a.short is None);
        &&& new == (CommandView {
            args: new.args,
            current_disp_ord: if bump {
                Some((old.current_disp_ord->0 + 1) as usize)
            } else {
                old.current_disp_ord
            },
            ..old
        })
        &&& new.args.len() == old.args.len() + 1
        &&& new.args.drop_last() == old.args
        &&& new.args.last()@ == (super::arg::ArgView {
            disp_ord: if bump && a.disp_ord is None {
                old.current_disp_ord
            } else {
                a.disp_ord
            },
            help_heading: if a.help_heading is None {
                Some(old.current_help_heading)
            } else {
                a.help_heading
            },
            ..a
        })
    }

    /// Spec: `new` is `old` after [`Command::subcommand`] added subcommand `s`: `s` is appended;
    /// if `old` numbers its subcommands, `s` gets the next number unless it has a display order,
    /// and the number is incremented; nothing else changes.
    pub open spec fn spec_subcommand_pushed(old: CommandView, s: CommandView, new: CommandView) -> bool {
        &&& new == (CommandView {
            subcommands: new.subcommands,
            current_disp_ord: match old.current_disp_ord {
                Some(c) => Some((c + 1) as usize),
                None => None,
            },
            ..old
        })
        &&& new.subcommands.len() == old.subcommands.len() + 1
        &&& new.subcommands.drop_last() == old.subcommands
        &&& new.subcommands.last()@ == (CommandView {
            disp_ord: match (s.disp_ord, old.current_disp_ord) {
                (None, Some(c)) => Some(c),
                _ => s.disp_ord,
            },
            ..s
        })
    }
}

} // verus!

/// # Basic API
#[verus_verify]
impl Command {
    /// Creates a new instance of an `Command`.
    ///
    /// It is common, but not required, to use binary name as the `name`. This
    /// name will only be displayed to the user when they request to print
    /// version or help and usage information.
    ///
    /// See also [`command!`](crate::command!) and [`crate_name!`](crate::crate_name!).
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// Command::new("My Program")
    /// # ;
    /// ```
    #[verus_spec(ret =>
        ensures
            call_ensures(Into::<Str>::into, (name,), ret@.name),
            ret@ == (CommandView { name: ret@.name, ..Command::spec_default_view() }),
    )]
    pub fn new(name: impl Into<Str>) -> Self {
        /// The actual implementation of `new`, non-generic to save code size.
        ///
        /// If we don't do this rustc will unnecessarily generate multiple versions
        /// of this code.
        #[verus_spec(ret =>
            ensures
                ret@ == (CommandView { name: name, ..Command::spec_default_view() }),
        )]
        fn new_inner(name: Str) -> Command {
            Command {
                name,
                ..Default::default()
            }
        }

        new_inner(name.into())
    }

    /// Adds an [argument] to the list of valid possibilities.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, arg, Arg};
    /// Command::new("myprog")
    ///     // Adding a single "flag" argument with a short and help text, using Arg::new()
    ///     .arg(
    ///         Arg::new("debug")
    ///            .short('d')
    ///            .help("turns on debugging mode")
    ///     )
    ///     // Adding a single "option" argument with a short, a long, and help text using the less
    ///     // verbose Arg::from()
    ///     .arg(
    ///         arg!(-c --config <CONFIG> "Optionally sets a config file to use")
    ///     )
    /// # ;
    /// ```
    /// [argument]: Arg
    #[must_use]
    #[verus_spec(ret =>
        requires
            forall|x: Arg| #[trigger] call_ensures(Into::<Arg>::into, (a,), x) ==> Command::spec_arg_ok(self@, x@),
        ensures
            exists|x: Arg|
                #[trigger] call_ensures(Into::<Arg>::into, (a,), x) && Command::spec_arg_pushed(self@, x@, ret@),
    )]
    pub fn arg(mut self, a: impl Into<Arg>) -> Self {
        let arg = a.into();
        self.arg_internal(arg);
        self
    }

    #[verus_spec(
        requires
            Command::spec_arg_ok(old(self)@, arg@),
        ensures
            final(self)@ == (CommandView {
                args: final(self)@.args,
                current_disp_ord: if (old(self)@.current_disp_ord is Some && !(arg@.long is None && arg@.short is None)) {
                    Some((old(self)@.current_disp_ord->0 + 1) as usize)
                } else {
                    old(self)@.current_disp_ord
                },
                ..old(self)@
            }),
            final(self)@.args.len() == old(self)@.args.len() + 1,
            final(self)@.args.drop_last() == old(self)@.args,
            final(self)@.args.last()@.disp_ord == if (old(self)@.current_disp_ord is Some && !(arg@.long is None && arg@.short is None)) && arg@.disp_ord is None {
                old(self)@.current_disp_ord
            } else {
                arg@.disp_ord
            },
            final(self)@.args.last()@ == (super::arg::ArgView {
                disp_ord: final(self)@.args.last()@.disp_ord,
                help_heading: final(self)@.args.last()@.help_heading,
                ..arg@
            }),
            final(self)@.args.last()@.help_heading == if arg@.help_heading is None {
                Some(old(self)@.current_help_heading)
            } else {
                arg@.help_heading
            },
    )]
    fn arg_internal(&mut self, mut arg: Arg) {
        proof_decl! {
            let ghost arg0 = arg;
        }
        proof! {
            broadcast use Str::lemma_clone;
        }
        if let Some(current_disp_ord) = self.current_disp_ord.as_mut() {
            if !arg.is_positional() {
                let current = *current_disp_ord;
                arg.disp_ord.get_or_insert(current);
                *current_disp_ord = current + 1;
            }
        }

        arg.help_heading
            .get_or_insert_with(verus_exec_expr! { || -> (h: Option<Str>) ensures h == self.current_help_heading { self.current_help_heading.clone() } });
        proof! {
            Arg::lemma_view_disp_ord_help_heading(arg0, arg);
        }
        self.args.push(arg);
    }
}

#[verus_verify]
impl Command {
    /// Adds multiple [arguments] to the list of valid possibilities.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, arg, Arg};
    /// Command::new("myprog")
    ///     .args([
    ///         arg!(-d --debug "turns on debugging info"),
    ///         Arg::new("input").help("the input file to use")
    ///     ])
    /// # ;
    /// ```
    /// [arguments]: Arg
    #[must_use]
    // (whether the iterator ends is up to the caller)
    #[cfg_attr(verus_keep_ghost, verifier::exec_allows_no_decreases_clause)]
    #[verus_spec(ret =>
        requires
            // the numbers given to the new entries must fit; how many there are is known only for an
            // iterator that follows vstd's iterator laws
            self@.current_disp_ord is Some ==> forall|it: _| #[trigger] call_ensures(IntoIterator::into_iter, (args,), it) ==>
                it.obeys_prophetic_iter_laws() && self@.current_disp_ord->0 + it.remaining().len() <= usize::MAX,
        ensures
            // the new entries are added after the existing ones
            self@.args.is_prefix_of(ret@.args),
            ret@ == (CommandView { args: ret@.args, current_disp_ord: ret@.current_disp_ord, ..self@ }),
            // one for each item, for an iterator that follows vstd's iterator laws
            exists|it: _| #[trigger] call_ensures(IntoIterator::into_iter, (args,), it) && (it.obeys_prophetic_iter_laws() ==> {
                &&& ret@.args.len() == self@.args.len() + it.remaining().len()
                &&& forall|i: int| #![trigger ret@.args[i]] self@.args.len() <= i < ret@.args.len() ==>
                        Command::spec_arg_from(it.remaining()[i - self@.args.len()], ret@.args[i]@)
            }),
            // the counter goes up by one for each argument that is not positional
            self@.current_disp_ord is None ==> ret@.current_disp_ord is None,
            self@.current_disp_ord matches Some(c) ==> ret@.current_disp_ord is Some
                && c <= ret@.current_disp_ord->0 <= c + (ret@.args.len() - self@.args.len()),
    )]
    pub fn args(mut self, args: impl IntoIterator<Item = impl Into<Arg>>) -> Self {
        proof_decl! {
            let ghost before = self@;
        }
        // (the `for` loop, written out: Verus's `for` needs an iterator that follows vstd's laws)
        let mut items = args.into_iter();
        proof_decl! {
            let ghost all = items;
        }
        #[cfg_attr(verus_keep_ghost, verus_spec(
            invariant
                before.args.is_prefix_of(self@.args),
                self@ == (CommandView { args: self@.args, current_disp_ord: self@.current_disp_ord, ..before }),
                items.obeys_prophetic_iter_laws() == all.obeys_prophetic_iter_laws(),
                all.obeys_prophetic_iter_laws() ==> {
                    &&& self@.args.len() + items.remaining().len() == before.args.len() + all.remaining().len()
                    &&& forall|k: int| 0 <= k < items.remaining().len() ==>
                        #[trigger] items.remaining()[k] == all.remaining()[k + self@.args.len() - before.args.len()]
                    &&& forall|i: int| #![trigger self@.args[i]] before.args.len() <= i < self@.args.len() ==>
                        Command::spec_arg_from(all.remaining()[i - before.args.len()], self@.args[i]@)
                },
                self@.current_disp_ord is Some == before.current_disp_ord is Some,
                before.current_disp_ord is Some ==> before.current_disp_ord->0 <= self@.current_disp_ord->0 <= before.current_disp_ord->0 + (self@.args.len() - before.args.len()),
                self@.current_disp_ord is Some ==> all.obeys_prophetic_iter_laws()
                    && self@.current_disp_ord->0 + items.remaining().len() <= usize::MAX,
            ensures
                all.obeys_prophetic_iter_laws() ==> items.remaining().len() == 0,
        ))]
        while let Some(arg) = items.next() {
            proof_decl! {
                let ghost previous = self@;
                let ghost given = arg;
            }
            self = self.arg(arg);
            proof! {
                assert(previous.args == self@.args.take(previous.args.len() as int));
                assert(forall|i: int| 0 <= i < previous.args.len() ==> self@.args[i] == self@.args.drop_last()[i]);
                let x = choose|x: Arg| #[trigger] call_ensures(Into::<Arg>::into, (given,), x)
                    && Command::spec_arg_pushed(previous, x@, self@);
                assert(Command::spec_arg_from(given, self@.args.last()@));
            }
        }
        self
    }
}

#[verus_verify]
impl Command {
    /// Allows one to mutate an [`Arg`] after it's been added to a [`Command`].
    ///
    /// # Panics
    ///
    /// If the argument is undefined
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgAction};
    ///
    /// let mut cmd = Command::new("foo")
    ///     .arg(Arg::new("bar")
    ///         .short('b')
    ///         .action(ArgAction::SetTrue))
    ///     .mut_arg("bar", |a| a.short('B'));
    ///
    /// let res = cmd.try_get_matches_from_mut(vec!["foo", "-b"]);
    ///
    /// // Since we changed `bar`'s short to "B" this should err as there
    /// // is no `-b` anymore, only `-B`
    ///
    /// assert!(res.is_err());
    ///
    /// let res = cmd.try_get_matches_from_mut(vec!["foo", "-B"]);
    /// assert!(res.is_ok());
    /// ```
    #[must_use]
    #[cfg_attr(debug_assertions, track_caller)]
    #[verus_spec(ret =>
        requires
            // it panics if there is none of that name; `f` must accept the first one
            forall|s: &str| #[trigger] call_ensures(AsRef::<str>::as_ref, (&arg_id,), s) ==> exists|i: int| {
                &&& 0 <= i < self@.args.len()
                &&& (#[trigger] self@.args[i])@.id.spec_as_str()@ == s@
                &&& forall|j: int| 0 <= j < i ==> (#[trigger] self@.args[j])@.id.spec_as_str()@ != s@
                &&& f.requires((self@.args[i],))
            },
        ensures
            // the first one of that name is taken out, and what `f` makes of it is appended
            exists|s: &str, i: int| {
                &&& #[trigger] call_ensures(AsRef::<str>::as_ref, (&arg_id,), s)
                &&& 0 <= i < self@.args.len()
                &&& (#[trigger] self@.args[i])@.id.spec_as_str()@ == s@
                &&& forall|j: int| 0 <= j < i ==> (#[trigger] self@.args[j])@.id.spec_as_str()@ != s@
                &&& ret@.args.len() == self@.args.len()
                &&& f.ensures((self@.args[i],), ret@.args.last())
                &&& ret@ == (CommandView { args: self@.args.remove(i).push(ret@.args.last()), ..self@ })
            },
    )]
    pub fn mut_arg<F>(mut self, arg_id: impl AsRef<str>, f: F) -> Self
    where
        F: FnOnce(Arg) -> Arg,
    {
        let id = arg_id.as_ref();
        let a = self
            .args
            .remove_by_name(id)
            .unwrap_or_else(verus_exec_expr! { || -> (r: Arg) requires false { panic!("Argument `{id}` is undefined") } });

        self.args.push(f(a));
        self
    }
}

#[verus_verify]
impl Command {
    /// Allows one to mutate all [`Arg`]s after they've been added to a [`Command`].
    ///
    /// This does not affect the built-in `--help` or `--version` arguments.
    ///
    /// # Examples
    ///
    #[cfg_attr(feature = "string", doc = "```")]
    #[cfg_attr(not(feature = "string"), doc = "```ignore")]
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgAction};
    ///
    /// let mut cmd = Command::new("foo")
    ///     .arg(Arg::new("bar")
    ///         .long("bar")
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("baz")
    ///         .long("baz")
    ///         .action(ArgAction::SetTrue))
    ///     .mut_args(|a| {
    ///         if let Some(l) = a.get_long().map(|l| format!("prefix-{l}")) {
    ///             a.long(l)
    ///         } else {
    ///             a
    ///         }
    ///     });
    ///
    /// let res = cmd.try_get_matches_from_mut(vec!["foo", "--bar"]);
    ///
    /// // Since we changed `bar`'s long to "prefix-bar" this should err as there
    /// // is no `--bar` anymore, only `--prefix-bar`.
    ///
    /// assert!(res.is_err());
    ///
    /// let res = cmd.try_get_matches_from_mut(vec!["foo", "--prefix-bar"]);
    /// assert!(res.is_ok());
    /// ```
    #[must_use]
    #[cfg_attr(debug_assertions, track_caller)]
    #[verus_spec(ret =>
        requires
            forall|i: int| 0 <= i < self@.args.len() ==> f.requires((#[trigger] self@.args[i],)),
        ensures
            ret@ == (CommandView { args: ret@.args, ..self@ }),
            // each argument is replaced by what `f` makes of it
            ret@.args.len() == self@.args.len(),
            forall|i: int| #![trigger ret@.args[i]] 0 <= i < self@.args.len() ==> f.ensures((self@.args[i],), ret@.args[i]),
    )]
    pub fn mut_args<F>(mut self, f: F) -> Self
    where
        F: FnMut(Arg) -> Arg,
    {
        self.args.mut_args(f);
        self
    }
}

#[verus_verify]
impl Command {
    /// Allows one to mutate an [`ArgGroup`] after it's been added to a [`Command`].
    ///
    /// # Panics
    ///
    /// If the argument is undefined
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, arg, ArgGroup};
    ///
    /// Command::new("foo")
    ///     .arg(arg!(--"set-ver" <ver> "set the version manually").required(false))
    ///     .arg(arg!(--major "auto increase major"))
    ///     .arg(arg!(--minor "auto increase minor"))
    ///     .arg(arg!(--patch "auto increase patch"))
    ///     .group(ArgGroup::new("vers")
    ///          .args(["set-ver", "major", "minor","patch"])
    ///          .required(true))
    ///     .mut_group("vers", |a| a.required(false));
    /// ```
    #[must_use]
    #[cfg_attr(debug_assertions, track_caller)]
    #[verus_spec(ret =>
        requires
            // it panics if there is none of that name; `f` must accept the first one
            forall|s: &str| #[trigger] call_ensures(AsRef::<str>::as_ref, (&arg_id,), s) ==> exists|i: int| {
                &&& 0 <= i < self@.groups.len()
                &&& (#[trigger] self@.groups[i])@.id.spec_as_str()@ == s@
                &&& forall|j: int| 0 <= j < i ==> (#[trigger] self@.groups[j])@.id.spec_as_str()@ != s@
                &&& f.requires((self@.groups[i],))
            },
        ensures
            // the first one of that name is taken out, and what `f` makes of it is appended
            exists|s: &str, i: int| {
                &&& #[trigger] call_ensures(AsRef::<str>::as_ref, (&arg_id,), s)
                &&& 0 <= i < self@.groups.len()
                &&& (#[trigger] self@.groups[i])@.id.spec_as_str()@ == s@
                &&& forall|j: int| 0 <= j < i ==> (#[trigger] self@.groups[j])@.id.spec_as_str()@ != s@
                &&& ret@.groups.len() == self@.groups.len()
                &&& f.ensures((self@.groups[i],), ret@.groups.last())
                &&& ret@ == (CommandView { groups: self@.groups.remove(i).push(ret@.groups.last()), ..self@ })
            },
    )]
    pub fn mut_group<F>(mut self, arg_id: impl AsRef<str>, f: F) -> Self
    where
        F: FnOnce(ArgGroup) -> ArgGroup,
    {
        let id = arg_id.as_ref();
        let mut groups = self.groups.iter();
        proof_decl! {
            let ghost all = groups;
        }
        let pos = groups.position(verus_exec_expr! { |g: &ArgGroup| -> (r: bool) ensures r == (g@.id.spec_as_str()@ == id@) { *g.get_id() == id } });
        proof! {
            let n = if pos is Some { pos->0 as int } else { self@.groups.len() as int };
            assert forall|j: int| 0 <= j < n implies (#[trigger] self@.groups[j])@.id.spec_as_str()@ != id@ by {
                assert(*IteratorSpec::remaining(&all)[j] == self@.groups[j]);
            }
            if pos is Some {
                assert(*IteratorSpec::remaining(&all)[n] == self@.groups[n]);
            }
        }
        let index = pos.unwrap_or_else(verus_exec_expr! { || -> (r: usize) requires false { panic!("Group `{id}` is undefined") } });
        let a = self.groups.remove(index);

        self.groups.push(f(a));
        self
    }
}

#[verus_verify]
impl Command {
    /// Allows one to mutate a [`Command`] after it's been added as a subcommand.
    ///
    /// This can be useful for modifying auto-generated arguments of nested subcommands with
    /// [`Command::mut_arg`].
    ///
    /// # Panics
    ///
    /// If the subcommand is undefined
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    ///
    /// let mut cmd = Command::new("foo")
    ///         .subcommand(Command::new("bar"))
    ///         .mut_subcommand("bar", |subcmd| subcmd.disable_help_flag(true));
    ///
    /// let res = cmd.try_get_matches_from_mut(vec!["foo", "bar", "--help"]);
    ///
    /// // Since we disabled the help flag on the "bar" subcommand, this should err.
    ///
    /// assert!(res.is_err());
    ///
    /// let res = cmd.try_get_matches_from_mut(vec!["foo", "bar"]);
    /// assert!(res.is_ok());
    /// ```
    #[must_use]
    #[verus_spec(ret =>
        requires
            // it panics if there is none of that name; `f` must accept the first one
            forall|s: &str| #[trigger] call_ensures(AsRef::<str>::as_ref, (&name,), s) ==> exists|i: int| {
                &&& 0 <= i < self@.subcommands.len()
                &&& (#[trigger] self@.subcommands[i])@.name.spec_as_str()@ == s@
                &&& forall|j: int| 0 <= j < i ==> (#[trigger] self@.subcommands[j])@.name.spec_as_str()@ != s@
                &&& f.requires((self@.subcommands[i],))
            },
        ensures
            // the first one of that name is taken out, and what `f` makes of it is appended
            exists|s: &str, i: int| {
                &&& #[trigger] call_ensures(AsRef::<str>::as_ref, (&name,), s)
                &&& 0 <= i < self@.subcommands.len()
                &&& (#[trigger] self@.subcommands[i])@.name.spec_as_str()@ == s@
                &&& forall|j: int| 0 <= j < i ==> (#[trigger] self@.subcommands[j])@.name.spec_as_str()@ != s@
                &&& ret@.subcommands.len() == self@.subcommands.len()
                &&& f.ensures((self@.subcommands[i],), ret@.subcommands.last())
                &&& ret@ == (CommandView { subcommands: self@.subcommands.remove(i).push(ret@.subcommands.last()), ..self@ })
            },
    )]
    pub fn mut_subcommand<F>(mut self, name: impl AsRef<str>, f: F) -> Self
    where
        F: FnOnce(Self) -> Self,
    {
        let name = name.as_ref();
        let mut subcommands = self.subcommands.iter();
        proof_decl! {
            let ghost all = subcommands;
        }
        let pos = subcommands.position(verus_exec_expr! { |s: &Self| -> (r: bool) ensures r == (s@.name.spec_as_str()@ == name@) { s.name == name } });
        proof! {
            let n = if pos is Some { pos->0 as int } else { self@.subcommands.len() as int };
            assert forall|j: int| 0 <= j < n implies (#[trigger] self@.subcommands[j])@.name.spec_as_str()@ != name@ by {
                assert(*IteratorSpec::remaining(&all)[j] == self@.subcommands[j]);
            }
            if pos is Some {
                assert(*IteratorSpec::remaining(&all)[n] == self@.subcommands[n]);
            }
        }

        let subcmd = if let Some(idx) = pos {
            self.subcommands.remove(idx)
        } else {
            panic!("Command `{name}` is undefined")
        };

        self.subcommands.push(f(subcmd));
        self
    }
}

#[verus_verify]
impl Command {
    /// Allows one to mutate all [`Command`]s after they've been added as subcommands.
    ///
    /// This does not affect the built-in `--help` or `--version` arguments.
    ///
    /// # Examples
    ///
    #[cfg_attr(feature = "string", doc = "```")]
    #[cfg_attr(not(feature = "string"), doc = "```ignore")]
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgAction};
    ///
    /// let mut cmd = Command::new("foo")
    ///     .subcommands([
    ///         Command::new("fetch"),
    ///         Command::new("push"),
    ///     ])
    ///     // Allow title-case subcommands
    ///     .mut_subcommands(|sub| {
    ///         let name = sub.get_name();
    ///         let alias = name.chars().enumerate().map(|(i, c)| {
    ///             if i == 0 {
    ///                 c.to_ascii_uppercase()
    ///             } else {
    ///                 c
    ///             }
    ///         }).collect::<String>();
    ///         sub.alias(alias)
    ///     });
    ///
    /// let res = cmd.try_get_matches_from_mut(vec!["foo", "fetch"]);
    /// assert!(res.is_ok());
    ///
    /// let res = cmd.try_get_matches_from_mut(vec!["foo", "Fetch"]);
    /// assert!(res.is_ok());
    /// ```
    #[must_use]
    #[cfg_attr(debug_assertions, track_caller)]
    #[verus_spec(ret =>
        requires
            forall|i: int| 0 <= i < self@.subcommands.len() ==> f.requires((#[trigger] self@.subcommands[i],)),
        ensures
            ret@ == (CommandView { subcommands: ret@.subcommands, ..self@ }),
            // each subcommand is replaced by what `f` makes of it
            ret@.subcommands.len() == self@.subcommands.len(),
            forall|i: int| #![trigger ret@.subcommands[i]] 0 <= i < self@.subcommands.len() ==>
                f.ensures((self@.subcommands[i],), ret@.subcommands[i]),
    )]
    pub fn mut_subcommands<F>(mut self, f: F) -> Self
    where
        F: FnMut(Self) -> Self,
    {
        let it = self.subcommands.into_iter();
        let mapped = it.map(f);
        self.subcommands = mapped.collect();
        proof! {
            crate::iter_lemmas::lemma_map_collect(it, f, mapped, self.subcommands);
        }
        self
    }
}

#[verus_verify]
impl Command {
    /// Adds an [`ArgGroup`] to the application.
    ///
    /// [`ArgGroup`]s are a family of related arguments.
    /// By placing them in a logical group, you can build easier requirement and exclusion rules.
    ///
    /// Example use cases:
    /// - Make an entire [`ArgGroup`] required, meaning that one (and *only*
    ///   one) argument from that group must be present at runtime.
    /// - Name an [`ArgGroup`] as a conflict to another argument.
    ///   Meaning any of the arguments that belong to that group will cause a failure if present with
    ///   the conflicting argument.
    /// - Ensure exclusion between arguments.
    /// - Extract a value from a group instead of determining exactly which argument was used.
    ///
    /// # Examples
    ///
    /// The following example demonstrates using an [`ArgGroup`] to ensure that one, and only one,
    /// of the arguments from the specified group is present at runtime.
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, arg, ArgGroup};
    /// Command::new("cmd")
    ///     .arg(arg!(--"set-ver" <ver> "set the version manually").required(false))
    ///     .arg(arg!(--major "auto increase major"))
    ///     .arg(arg!(--minor "auto increase minor"))
    ///     .arg(arg!(--patch "auto increase patch"))
    ///     .group(ArgGroup::new("vers")
    ///          .args(["set-ver", "major", "minor","patch"])
    ///          .required(true))
    /// # ;
    /// ```
    #[inline]
    #[must_use]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView { groups: ret@.groups, ..self@ }),
            ret@.groups.len() == self@.groups.len() + 1,
            ret@.groups.drop_last() == self@.groups,
            call_ensures(Into::<ArgGroup>::into, (group,), ret@.groups.last()),
    )]
    pub fn group(mut self, group: impl Into<ArgGroup>) -> Self {
        self.groups.push(group.into());
        self
    }
}

#[verus_verify]
impl Command {
    /// Adds multiple [`ArgGroup`]s to the [`Command`] at once.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, arg, ArgGroup};
    /// Command::new("cmd")
    ///     .arg(arg!(--"set-ver" <ver> "set the version manually").required(false))
    ///     .arg(arg!(--major         "auto increase major"))
    ///     .arg(arg!(--minor         "auto increase minor"))
    ///     .arg(arg!(--patch         "auto increase patch"))
    ///     .arg(arg!(-c <FILE>       "a config file").required(false))
    ///     .arg(arg!(-i <IFACE>      "an interface").required(false))
    ///     .groups([
    ///         ArgGroup::new("vers")
    ///             .args(["set-ver", "major", "minor","patch"])
    ///             .required(true),
    ///         ArgGroup::new("input")
    ///             .args(["c", "i"])
    ///     ])
    /// # ;
    /// ```
    #[must_use]
    // (whether the iterator ends is up to the caller)
    #[cfg_attr(verus_keep_ghost, verifier::exec_allows_no_decreases_clause)]
    #[verus_spec(ret =>
        ensures
            // the new entries are added after the existing ones
            self@.groups.is_prefix_of(ret@.groups),
            ret@ == (CommandView { groups: ret@.groups, ..self@ }),
    )]
    pub fn groups(mut self, groups: impl IntoIterator<Item = impl Into<ArgGroup>>) -> Self {
        proof_decl! {
            let ghost before = self@;
        }
        // (the `for` loop, written out: Verus's `for` needs an iterator that follows vstd's laws)
        let mut items = groups.into_iter();
        #[cfg_attr(verus_keep_ghost, verus_spec(
            invariant
                before.groups.is_prefix_of(self@.groups),
                self@ == (CommandView { groups: self@.groups, ..before }),
        ))]
        while let Some(g) = items.next() {
            proof_decl! {
                let ghost previous = self@;
            }
            self = self.group(g.into());
            proof! {
                assert(previous.groups == self@.groups.take(previous.groups.len() as int));
            }
        }
        self
    }
}

#[verus_verify]
impl Command {
    /// Adds a subcommand to the list of valid possibilities.
    ///
    /// Subcommands are effectively sub-[`Command`]s, because they can contain their own arguments,
    /// subcommands, version, usage, etc. They also function just like [`Command`]s, in that they get
    /// their own auto generated help, version, and usage.
    ///
    /// A subcommand's [`Command::name`] will be used for:
    /// - The argument the user passes in
    /// - Programmatically looking up the subcommand
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, arg};
    /// Command::new("myprog")
    ///     .subcommand(Command::new("config")
    ///         .about("Controls configuration features")
    ///         .arg(arg!(<config> "Required configuration file to use")))
    /// # ;
    /// ```
    #[inline]
    #[must_use]
    #[verus_spec(ret =>
        requires
            self@.current_disp_ord is Some ==> self@.current_disp_ord->0 < usize::MAX,
        ensures
            exists|s: Command|
                #[trigger] call_ensures(Into::<Command>::into, (subcmd,), s)
                && Command::spec_subcommand_pushed(self@, s@, ret@),
    )]
    pub fn subcommand(self, subcmd: impl Into<Self>) -> Self {
        let subcmd = subcmd.into();
        self.subcommand_internal(subcmd)
    }

    #[verus_spec(ret =>
        requires
            self@.current_disp_ord is Some ==> self@.current_disp_ord->0 < usize::MAX,
        ensures
            ret@ == (CommandView {
                subcommands: ret@.subcommands,
                current_disp_ord: match self@.current_disp_ord {
                    Some(c) => Some((c + 1) as usize),
                    None => None,
                },
                ..self@
            }),
            ret@.subcommands.len() == self@.subcommands.len() + 1,
            ret@.subcommands.drop_last() == self@.subcommands,
            ret@.subcommands.last()@.disp_ord == match (subcmd@.disp_ord, self@.current_disp_ord) {
                (None, Some(c)) => Some(c),
                _ => subcmd@.disp_ord,
            },
            ret@.subcommands.last()@ == (CommandView { disp_ord: ret@.subcommands.last()@.disp_ord, ..subcmd@ }),
    )]
    fn subcommand_internal(mut self, mut subcmd: Self) -> Self {
        if let Some(current_disp_ord) = self.current_disp_ord.as_mut() {
            let current = *current_disp_ord;
            subcmd.disp_ord.get_or_insert(current);
            *current_disp_ord = current + 1;
        }
        self.subcommands.push(subcmd);
        self
    }
}

#[verus_verify]
impl Command {
    /// Adds multiple subcommands to the list of valid possibilities.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, };
    /// # Command::new("myprog")
    /// .subcommands( [
    ///        Command::new("config").about("Controls configuration functionality")
    ///                                 .arg(Arg::new("config_file")),
    ///        Command::new("debug").about("Controls debug functionality")])
    /// # ;
    /// ```
    /// [`IntoIterator`]: std::iter::IntoIterator
    #[must_use]
    // (whether the iterator ends is up to the caller)
    #[cfg_attr(verus_keep_ghost, verifier::exec_allows_no_decreases_clause)]
    #[verus_spec(ret =>
        requires
            // the numbers given to the new entries must fit; how many there are is known only for an
            // iterator that follows vstd's iterator laws
            self@.current_disp_ord is Some ==> forall|it: _| #[trigger] call_ensures(IntoIterator::into_iter, (subcmds,), it) ==>
                it.obeys_prophetic_iter_laws() && self@.current_disp_ord->0 + it.remaining().len() <= usize::MAX,
        ensures
            // the new entries are added after the existing ones
            self@.subcommands.is_prefix_of(ret@.subcommands),
            ret@ == (CommandView { subcommands: ret@.subcommands, current_disp_ord: ret@.current_disp_ord, ..self@ }),
            // one for each item, for an iterator that follows vstd's iterator laws
            exists|it: _| #[trigger] call_ensures(IntoIterator::into_iter, (subcmds,), it) && (it.obeys_prophetic_iter_laws() ==> {
                &&& ret@.subcommands.len() == self@.subcommands.len() + it.remaining().len()
                &&& forall|i: int| #![trigger ret@.subcommands[i]] self@.subcommands.len() <= i < ret@.subcommands.len() ==>
                        Command::spec_subcommand_from(it.remaining()[i - self@.subcommands.len()], ret@.subcommands[i]@)
            }),
            // the counter goes up by one for each
            self@.current_disp_ord is None ==> ret@.current_disp_ord is None,
            self@.current_disp_ord matches Some(c) ==> ret@.current_disp_ord is Some
                && ret@.current_disp_ord->0 == c + (ret@.subcommands.len() - self@.subcommands.len()),
    )]
    pub fn subcommands(mut self, subcmds: impl IntoIterator<Item = impl Into<Self>>) -> Self {
        proof_decl! {
            let ghost before = self@;
        }
        // (the `for` loop, written out: Verus's `for` needs an iterator that follows vstd's laws)
        let mut items = subcmds.into_iter();
        proof_decl! {
            let ghost all = items;
        }
        #[cfg_attr(verus_keep_ghost, verus_spec(
            invariant
                before.subcommands.is_prefix_of(self@.subcommands),
                self@ == (CommandView { subcommands: self@.subcommands, current_disp_ord: self@.current_disp_ord, ..before }),
                items.obeys_prophetic_iter_laws() == all.obeys_prophetic_iter_laws(),
                all.obeys_prophetic_iter_laws() ==> {
                    &&& self@.subcommands.len() + items.remaining().len() == before.subcommands.len() + all.remaining().len()
                    &&& forall|k: int| 0 <= k < items.remaining().len() ==>
                        #[trigger] items.remaining()[k] == all.remaining()[k + self@.subcommands.len() - before.subcommands.len()]
                    &&& forall|i: int| #![trigger self@.subcommands[i]] before.subcommands.len() <= i < self@.subcommands.len() ==>
                        Command::spec_subcommand_from(all.remaining()[i - before.subcommands.len()], self@.subcommands[i]@)
                },
                self@.current_disp_ord is Some == before.current_disp_ord is Some,
                before.current_disp_ord is Some ==> self@.current_disp_ord->0 == before.current_disp_ord->0 + (self@.subcommands.len() - before.subcommands.len()),
                self@.current_disp_ord is Some ==> all.obeys_prophetic_iter_laws()
                    && self@.current_disp_ord->0 + items.remaining().len() <= usize::MAX,
            ensures
                all.obeys_prophetic_iter_laws() ==> items.remaining().len() == 0,
        ))]
        while let Some(subcmd) = items.next() {
            proof_decl! {
                let ghost previous = self@;
                let ghost given = subcmd;
            }
            self = self.subcommand(subcmd);
            proof! {
                assert(previous.subcommands == self@.subcommands.take(previous.subcommands.len() as int));
                assert(forall|i: int| 0 <= i < previous.subcommands.len() ==> self@.subcommands[i] == self@.subcommands.drop_last()[i]);
                let x = choose|x: Command| #[trigger] call_ensures(Into::<Command>::into, (given,), x)
                    && Command::spec_subcommand_pushed(previous, x@, self@);
                assert(Command::spec_subcommand_from(given, self@.subcommands.last()@));
            }
        }
        self
    }
}

// Not verified (see VERIFICATION.md): `defer` takes a function pointer; the others build, parse,
// render or print.
impl Command {
    /// Delay initialization for parts of the `Command`
    ///
    /// This is useful for large applications to delay definitions of subcommands until they are
    /// being invoked.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, arg};
    /// Command::new("myprog")
    ///     .subcommand(Command::new("config")
    ///         .about("Controls configuration features")
    ///         .defer(|cmd| {
    ///             cmd.arg(arg!(<config> "Required configuration file to use"))
    ///         })
    ///     )
    /// # ;
    /// ```
    pub fn defer(mut self, deferred: fn(Self) -> Self) -> Self {
        self.deferred = Some(Deferred(deferred));
        self
    }

    /// Catch problems earlier in the development cycle.
    ///
    /// Most error states are handled as asserts under the assumption they are programming mistake
    /// and not something to handle at runtime.  Rather than relying on tests (manual or automated)
    /// that exhaustively test your CLI to ensure the asserts are evaluated, this will run those
    /// asserts in a way convenient for running as a test.
    ///
    /// **Note:** This will not help with asserts in [`ArgMatches`], those will need exhaustive
    /// testing of your CLI.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgAction};
    /// fn cmd() -> Command {
    ///     Command::new("foo")
    ///         .arg(
    ///             Arg::new("bar").short('b').action(ArgAction::SetTrue)
    ///         )
    /// }
    ///
    /// #[test]
    /// fn verify_app() {
    ///     cmd().debug_assert();
    /// }
    ///
    /// let m = cmd().get_matches_from(vec!["foo", "-b"]);
    /// println!("{}", m.get_flag("bar"));
    /// ```
    #[allow(clippy::test_attr_in_doctest)]
    pub fn debug_assert(mut self) {
        self.build();
    }

    /// Custom error message for post-parsing validation
    ///
    /// **Note:** this will ensure the `Command` has been sufficiently [built][Command::build] for any
    /// relevant context, including usage.
    ///
    /// # Panics
    ///
    /// If contradictory arguments or settings exist (debug builds).
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, error::ErrorKind};
    /// let mut cmd = Command::new("myprog");
    /// let err = cmd.error(ErrorKind::InvalidValue, "Some failure case");
    /// ```
    pub fn error(&mut self, kind: ErrorKind, message: impl fmt::Display) -> Error {
        Error::raw(kind, message).format(self)
    }

    /// Parse [`env::args_os`], [exiting][Error::exit] on failure.
    ///
    /// # Panics
    ///
    /// If contradictory arguments or settings exist (debug builds).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// let matches = Command::new("myprog")
    ///     // Args and options go here...
    ///     .get_matches();
    /// ```
    /// [`env::args_os`]: std::env::args_os()
    /// [`Command::try_get_matches_from_mut`]: Command::try_get_matches_from_mut()
    #[inline]
    pub fn get_matches(self) -> ArgMatches {
        self.get_matches_from(env::args_os())
    }

    /// Parse [`env::args_os`], [exiting][Error::exit] on failure.
    ///
    /// Like [`Command::get_matches`] but doesn't consume the `Command`.
    ///
    /// # Panics
    ///
    /// If contradictory arguments or settings exist (debug builds).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// let mut cmd = Command::new("myprog")
    ///     // Args and options go here...
    ///     ;
    /// let matches = cmd.get_matches_mut();
    /// ```
    /// [`env::args_os`]: std::env::args_os()
    /// [`Command::get_matches`]: Command::get_matches()
    pub fn get_matches_mut(&mut self) -> ArgMatches {
        self.try_get_matches_from_mut(env::args_os())
            .unwrap_or_else(|e| e.exit())
    }

    /// Parse [`env::args_os`], returning a [`clap::Result`] on failure.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This method WILL NOT exit when `--help` or `--version` (or short versions) are
    /// used. It will return a [`clap::Error`], where the [`kind`] is a
    /// [`ErrorKind::DisplayHelp`] or [`ErrorKind::DisplayVersion`] respectively. You must call
    /// [`Error::exit`] or perform a [`std::process::exit`].
    ///
    /// </div>
    ///
    /// # Panics
    ///
    /// If contradictory arguments or settings exist (debug builds).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// let matches = Command::new("myprog")
    ///     // Args and options go here...
    ///     .try_get_matches()
    ///     .unwrap_or_else(|e| e.exit());
    /// ```
    /// [`env::args_os`]: std::env::args_os()
    /// [`Error::exit`]: crate::Error::exit()
    /// [`std::process::exit`]: std::process::exit()
    /// [`clap::Result`]: Result
    /// [`clap::Error`]: crate::Error
    /// [`kind`]: crate::Error
    /// [`ErrorKind::DisplayHelp`]: crate::error::ErrorKind::DisplayHelp
    /// [`ErrorKind::DisplayVersion`]: crate::error::ErrorKind::DisplayVersion
    #[inline]
    pub fn try_get_matches(self) -> ClapResult<ArgMatches> {
        // Start the parsing
        self.try_get_matches_from(env::args_os())
    }

    /// Parse the specified arguments, [exiting][Error::exit] on failure.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** The first argument will be parsed as the binary name unless
    /// [`Command::no_binary_name`] is used.
    ///
    /// </div>
    ///
    /// # Panics
    ///
    /// If contradictory arguments or settings exist (debug builds).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// let arg_vec = vec!["my_prog", "some", "args", "to", "parse"];
    ///
    /// let matches = Command::new("myprog")
    ///     // Args and options go here...
    ///     .get_matches_from(arg_vec);
    /// ```
    /// [`Command::get_matches`]: Command::get_matches()
    /// [`clap::Result`]: Result
    /// [`Vec`]: std::vec::Vec
    pub fn get_matches_from<I, T>(mut self, itr: I) -> ArgMatches
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString> + Clone,
    {
        self.try_get_matches_from_mut(itr).unwrap_or_else(|e| {
            drop(self);
            e.exit()
        })
    }

    /// Parse the specified arguments, returning a [`clap::Result`] on failure.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This method WILL NOT exit when `--help` or `--version` (or short versions) are
    /// used. It will return a [`clap::Error`], where the [`kind`] is a [`ErrorKind::DisplayHelp`]
    /// or [`ErrorKind::DisplayVersion`] respectively. You must call [`Error::exit`] or
    /// perform a [`std::process::exit`] yourself.
    ///
    /// </div>
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** The first argument will be parsed as the binary name unless
    /// [`Command::no_binary_name`] is used.
    ///
    /// </div>
    ///
    /// # Panics
    ///
    /// If contradictory arguments or settings exist (debug builds).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// let arg_vec = vec!["my_prog", "some", "args", "to", "parse"];
    ///
    /// let matches = Command::new("myprog")
    ///     // Args and options go here...
    ///     .try_get_matches_from(arg_vec)
    ///     .unwrap_or_else(|e| e.exit());
    /// ```
    /// [`Command::get_matches_from`]: Command::get_matches_from()
    /// [`Command::try_get_matches`]: Command::try_get_matches()
    /// [`Error::exit`]: crate::Error::exit()
    /// [`std::process::exit`]: std::process::exit()
    /// [`clap::Error`]: crate::Error
    /// [`Error::exit`]: crate::Error::exit()
    /// [`kind`]: crate::Error
    /// [`ErrorKind::DisplayHelp`]: crate::error::ErrorKind::DisplayHelp
    /// [`ErrorKind::DisplayVersion`]: crate::error::ErrorKind::DisplayVersion
    /// [`clap::Result`]: Result
    pub fn try_get_matches_from<I, T>(mut self, itr: I) -> ClapResult<ArgMatches>
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString> + Clone,
    {
        self.try_get_matches_from_mut(itr)
    }

    /// Parse the specified arguments, returning a [`clap::Result`] on failure.
    ///
    /// Like [`Command::try_get_matches_from`] but doesn't consume the `Command`.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This method WILL NOT exit when `--help` or `--version` (or short versions) are
    /// used. It will return a [`clap::Error`], where the [`kind`] is a [`ErrorKind::DisplayHelp`]
    /// or [`ErrorKind::DisplayVersion`] respectively. You must call [`Error::exit`] or
    /// perform a [`std::process::exit`] yourself.
    ///
    /// </div>
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** The first argument will be parsed as the binary name unless
    /// [`Command::no_binary_name`] is used.
    ///
    /// </div>
    ///
    /// # Panics
    ///
    /// If contradictory arguments or settings exist (debug builds).
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// let arg_vec = vec!["my_prog", "some", "args", "to", "parse"];
    ///
    /// let mut cmd = Command::new("myprog");
    ///     // Args and options go here...
    /// let matches = cmd.try_get_matches_from_mut(arg_vec)
    ///     .unwrap_or_else(|e| e.exit());
    /// ```
    /// [`Command::try_get_matches_from`]: Command::try_get_matches_from()
    /// [`clap::Result`]: Result
    /// [`clap::Error`]: crate::Error
    /// [`kind`]: crate::Error
    pub fn try_get_matches_from_mut<I, T>(&mut self, itr: I) -> ClapResult<ArgMatches>
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString> + Clone,
    {
        let mut raw_args = clap_lex::RawArgs::new(itr);
        let mut cursor = raw_args.cursor();

        if self.settings.is_set(AppSettings::Multicall) {
            if let Some(argv0) = raw_args.next_os(&mut cursor) {
                let argv0 = Path::new(&argv0);
                if let Some(command) = argv0.file_stem().and_then(|f| f.to_str()) {
                    // Stop borrowing command so we can get another mut ref to it.
                    let command = command.to_owned();
                    debug!("Command::try_get_matches_from_mut: Parsed command {command} from argv");

                    debug!(
                        "Command::try_get_matches_from_mut: Reinserting command into arguments so subcommand parser matches it"
                    );
                    raw_args.insert(&cursor, [&command]);
                    debug!(
                        "Command::try_get_matches_from_mut: Clearing name and bin_name so that displayed command name starts with applet name"
                    );
                    self.name = "".into();
                    self.bin_name = None;
                    return self._do_parse(&mut raw_args, cursor);
                }
            }
        };

        // Get the name of the program (argument 1 of env::args()) and determine the
        // actual file
        // that was used to execute the program. This is because a program called
        // ./target/release/my_prog -a
        // will have two arguments, './target/release/my_prog', '-a' but we don't want
        // to display
        // the full path when displaying help messages and such
        if !self.settings.is_set(AppSettings::NoBinaryName) {
            if let Some(name) = raw_args.next_os(&mut cursor) {
                let p = Path::new(name);

                if let Some(f) = p.file_name() {
                    if let Some(s) = f.to_str() {
                        if self.bin_name.is_none() {
                            self.bin_name = Some(s.to_owned());
                        }
                    }
                }
            }
        }

        self._do_parse(&mut raw_args, cursor)
    }

    /// Prints the short help message (`-h`) to [`io::stdout()`].
    ///
    /// See also [`Command::print_long_help`].
    ///
    /// **Note:** this will ensure the `Command` has been sufficiently [built][Command::build].
    ///
    /// # Panics
    ///
    /// If contradictory arguments or settings exist (debug builds).
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// let mut cmd = Command::new("myprog");
    /// cmd.print_help();
    /// ```
    /// [`io::stdout()`]: std::io::stdout()
    pub fn print_help(&mut self) -> io::Result<()> {
        self._build_self(false);
        let color = self.color_help();

        let mut styled = StyledStr::new();
        let usage = Usage::new(self);
        write_help(&mut styled, self, &usage, false);

        let c = Colorizer::new(Stream::Stdout, color).with_content(styled);
        c.print()
    }

    /// Prints the long help message (`--help`) to [`io::stdout()`].
    ///
    /// See also [`Command::print_help`].
    ///
    /// **Note:** this will ensure the `Command` has been sufficiently [built][Command::build].
    ///
    /// # Panics
    ///
    /// If contradictory arguments or settings exist (debug builds).
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// let mut cmd = Command::new("myprog");
    /// cmd.print_long_help();
    /// ```
    /// [`io::stdout()`]: std::io::stdout()
    /// [`BufWriter`]: std::io::BufWriter
    /// [`-h` (short)]: Arg::help()
    /// [`--help` (long)]: Arg::long_help()
    pub fn print_long_help(&mut self) -> io::Result<()> {
        self._build_self(false);
        let color = self.color_help();

        let mut styled = StyledStr::new();
        let usage = Usage::new(self);
        write_help(&mut styled, self, &usage, true);

        let c = Colorizer::new(Stream::Stdout, color).with_content(styled);
        c.print()
    }

    /// Render the short help message (`-h`) to a [`StyledStr`]
    ///
    /// See also [`Command::render_long_help`].
    ///
    /// **Note:** this will ensure the `Command` has been sufficiently [built][Command::build].
    ///
    /// # Panics
    ///
    /// If contradictory arguments or settings exist (debug builds).
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// use std::io;
    /// let mut cmd = Command::new("myprog");
    /// let mut out = io::stdout();
    /// let help = cmd.render_help();
    /// println!("{help}");
    /// ```
    /// [`io::Write`]: std::io::Write
    /// [`-h` (short)]: Arg::help()
    /// [`--help` (long)]: Arg::long_help()
    pub fn render_help(&mut self) -> StyledStr {
        self._build_self(false);

        let mut styled = StyledStr::new();
        let usage = Usage::new(self);
        write_help(&mut styled, self, &usage, false);
        styled
    }

    /// Render the long help message (`--help`) to a [`StyledStr`].
    ///
    /// See also [`Command::render_help`].
    ///
    /// **Note:** this will ensure the `Command` has been sufficiently [built][Command::build].
    ///
    /// # Panics
    ///
    /// If contradictory arguments or settings exist (debug builds).
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// use std::io;
    /// let mut cmd = Command::new("myprog");
    /// let mut out = io::stdout();
    /// let help = cmd.render_long_help();
    /// println!("{help}");
    /// ```
    /// [`io::Write`]: std::io::Write
    /// [`-h` (short)]: Arg::help()
    /// [`--help` (long)]: Arg::long_help()
    pub fn render_long_help(&mut self) -> StyledStr {
        self._build_self(false);

        let mut styled = StyledStr::new();
        let usage = Usage::new(self);
        write_help(&mut styled, self, &usage, true);
        styled
    }

    #[doc(hidden)]
    #[cfg_attr(
        feature = "deprecated",
        deprecated(since = "4.0.0", note = "Replaced with `Command::render_help`")
    )]
    pub fn write_help<W: io::Write>(&mut self, w: &mut W) -> io::Result<()> {
        self._build_self(false);

        let mut styled = StyledStr::new();
        let usage = Usage::new(self);
        write_help(&mut styled, self, &usage, false);
        ok!(write!(w, "{styled}"));
        w.flush()
    }

    #[doc(hidden)]
    #[cfg_attr(
        feature = "deprecated",
        deprecated(since = "4.0.0", note = "Replaced with `Command::render_long_help`")
    )]
    pub fn write_long_help<W: io::Write>(&mut self, w: &mut W) -> io::Result<()> {
        self._build_self(false);

        let mut styled = StyledStr::new();
        let usage = Usage::new(self);
        write_help(&mut styled, self, &usage, true);
        ok!(write!(w, "{styled}"));
        w.flush()
    }

    /// Version message rendered as if the user ran `-V`.
    ///
    /// See also [`Command::render_long_version`].
    ///
    /// ### Coloring
    ///
    /// This function does not try to color the message nor it inserts any [ANSI escape codes].
    ///
    /// ### Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// use std::io;
    /// let cmd = Command::new("myprog");
    /// println!("{}", cmd.render_version());
    /// ```
    /// [`io::Write`]: std::io::Write
    /// [`-V` (short)]: Command::version()
    /// [`--version` (long)]: Command::long_version()
    /// [ANSI escape codes]: https://en.wikipedia.org/wiki/ANSI_escape_code
    pub fn render_version(&self) -> String {
        self._render_version(false)
    }

    /// Version message rendered as if the user ran `--version`.
    ///
    /// See also [`Command::render_version`].
    ///
    /// ### Coloring
    ///
    /// This function does not try to color the message nor it inserts any [ANSI escape codes].
    ///
    /// ### Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// use std::io;
    /// let cmd = Command::new("myprog");
    /// println!("{}", cmd.render_long_version());
    /// ```
    /// [`io::Write`]: std::io::Write
    /// [`-V` (short)]: Command::version()
    /// [`--version` (long)]: Command::long_version()
    /// [ANSI escape codes]: https://en.wikipedia.org/wiki/ANSI_escape_code
    pub fn render_long_version(&self) -> String {
        self._render_version(true)
    }

    /// Usage statement
    ///
    /// **Note:** this will ensure the `Command` has been sufficiently [built][Command::build].
    ///
    /// # Panics
    ///
    /// If contradictory arguments or settings exist (debug builds).
    ///
    /// ### Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// use std::io;
    /// let mut cmd = Command::new("myprog");
    /// println!("{}", cmd.render_usage());
    /// ```
    pub fn render_usage(&mut self) -> StyledStr {
        self.render_usage_().unwrap_or_default()
    }

    pub(crate) fn render_usage_(&mut self) -> Option<StyledStr> {
        // If there are global arguments, or settings we need to propagate them down to subcommands
        // before parsing in case we run into a subcommand
        self._build_self(false);

        Usage::new(self).create_usage_with_title(&[])
    }

    /// Extend [`Command`] with [`CommandExt`] data
    #[cfg(feature = "unstable-ext")]
    #[allow(clippy::should_implement_trait)]
    pub fn add<T: CommandExt + Extension>(mut self, tagged: T) -> Self {
        self.ext.set(tagged);
        self
    }
}

/// # Application-wide Settings
///
/// These settings will apply to the top-level command and all subcommands, by default.  Some
/// settings can be overridden in subcommands.
#[verus_verify]
impl Command {
    /// Specifies that the parser should not assume the first argument passed is the binary name.
    ///
    /// This is normally the case when using a "daemon" style mode.  For shells / REPLs, see
    /// [`Command::multicall`][Command::multicall].
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, arg};
    /// let m = Command::new("myprog")
    ///     .no_binary_name(true)
    ///     .arg(arg!(<cmd> ... "commands to run"))
    ///     .get_matches_from(vec!["command", "set"]);
    ///
    /// let cmds: Vec<_> = m.get_many::<String>("cmd").unwrap().collect();
    /// assert_eq!(cmds, ["command", "set"]);
    /// ```
    /// [`try_get_matches_from_mut`]: crate::Command::try_get_matches_from_mut()
    #[inline]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView {
                settings: CommandSettings { no_binary_name: yes, ..self@.settings },
                g_settings: CommandSettings { no_binary_name: yes, ..self@.g_settings },
                ..self@
            }),
    )]
    pub fn no_binary_name(self, yes: bool) -> Self {
        if yes {
            self.global_setting(AppSettings::NoBinaryName)
        } else {
            self.unset_global_setting(AppSettings::NoBinaryName)
        }
    }

    /// Try not to fail on parse errors, like missing option values.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This choice is propagated to all child subcommands.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, arg};
    /// let cmd = Command::new("cmd")
    ///   .ignore_errors(true)
    ///   .arg(arg!(-c --config <FILE> "Sets a custom config file"))
    ///   .arg(arg!(-x --stuff <FILE> "Sets a custom stuff file"))
    ///   .arg(arg!(f: -f "Flag"));
    ///
    /// let r = cmd.try_get_matches_from(vec!["cmd", "-c", "file", "-f", "-x"]);
    ///
    /// assert!(r.is_ok(), "unexpected error: {r:?}");
    /// let m = r.unwrap();
    /// assert_eq!(m.get_one::<String>("config").unwrap(), "file");
    /// assert!(m.get_flag("f"));
    /// assert_eq!(m.get_one::<String>("stuff"), None);
    /// ```
    #[inline]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView {
                settings: CommandSettings { ignore_errors: yes, ..self@.settings },
                g_settings: CommandSettings { ignore_errors: yes, ..self@.g_settings },
                ..self@
            }),
    )]
    pub fn ignore_errors(self, yes: bool) -> Self {
        if yes {
            self.global_setting(AppSettings::IgnoreErrors)
        } else {
            self.unset_global_setting(AppSettings::IgnoreErrors)
        }
    }

    /// Replace prior occurrences of arguments rather than error
    ///
    /// For any argument that would conflict with itself by default (e.g.
    /// [`ArgAction::Set`], it will now override itself.
    ///
    /// This is the equivalent to saying the `foo` arg using [`Arg::overrides_with("foo")`] for all
    /// defined arguments.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This choice is propagated to all child subcommands.
    ///
    /// </div>
    ///
    /// [`Arg::overrides_with("foo")`]: crate::Arg::overrides_with()
    #[inline]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView {
                settings: CommandSettings { all_args_override_self: yes, ..self@.settings },
                g_settings: CommandSettings { all_args_override_self: yes, ..self@.g_settings },
                ..self@
            }),
    )]
    pub fn args_override_self(self, yes: bool) -> Self {
        if yes {
            self.global_setting(AppSettings::AllArgsOverrideSelf)
        } else {
            self.unset_global_setting(AppSettings::AllArgsOverrideSelf)
        }
    }

    /// Disables the automatic [delimiting of values][Arg::value_delimiter] after `--` or when [`Arg::trailing_var_arg`]
    /// was used.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** The same thing can be done manually by setting the final positional argument to
    /// [`Arg::value_delimiter(None)`]. Using this setting is safer, because it's easier to locate
    /// when making changes.
    ///
    /// </div>
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This choice is propagated to all child subcommands.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// Command::new("myprog")
    ///     .dont_delimit_trailing_values(true)
    ///     .get_matches();
    /// ```
    ///
    /// [`Arg::value_delimiter(None)`]: crate::Arg::value_delimiter()
    #[inline]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView {
                settings: CommandSettings { dont_delimit_trailing_values: yes, ..self@.settings },
                g_settings: CommandSettings { dont_delimit_trailing_values: yes, ..self@.g_settings },
                ..self@
            }),
    )]
    pub fn dont_delimit_trailing_values(self, yes: bool) -> Self {
        if yes {
            self.global_setting(AppSettings::DontDelimitTrailingValues)
        } else {
            self.unset_global_setting(AppSettings::DontDelimitTrailingValues)
        }
    }

    /// Sets when to color output.
    ///
    /// To customize how the output is styled, see [`Command::styles`].
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This choice is propagated to all child subcommands.
    ///
    /// </div>
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** Default behaviour is [`ColorChoice::Auto`].
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use clap_builder as clap;
    /// # use clap::{Command, ColorChoice};
    /// Command::new("myprog")
    ///     .color(ColorChoice::Never)
    ///     .get_matches();
    /// ```
    /// [`ColorChoice::Auto`]: crate::ColorChoice::Auto
    #[cfg(feature = "color")]
    #[inline]
    #[must_use]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView {
                settings: CommandSettings {
                    color_auto: color == ColorChoice::Auto,
                    color_always: color == ColorChoice::Always,
                    color_never: color == ColorChoice::Never,
                    ..self@.settings
                },
                g_settings: CommandSettings {
                    color_auto: color == ColorChoice::Auto,
                    color_always: color == ColorChoice::Always,
                    color_never: color == ColorChoice::Never,
                    ..self@.g_settings
                },
                ..self@
            }),
    )]
    pub fn color(self, color: ColorChoice) -> Self {
        let cmd = self
            .unset_global_setting(AppSettings::ColorAuto)
            .unset_global_setting(AppSettings::ColorAlways)
            .unset_global_setting(AppSettings::ColorNever);
        match color {
            ColorChoice::Auto => cmd.global_setting(AppSettings::ColorAuto),
            ColorChoice::Always => cmd.global_setting(AppSettings::ColorAlways),
            ColorChoice::Never => cmd.global_setting(AppSettings::ColorNever),
        }
    }
}

#[verus_verify]
impl Command {
    /// Sets the [`Styles`] for terminal output
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This choice is propagated to all child subcommands.
    ///
    /// </div>
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** Default behaviour is [`Styles::default`].
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use clap_builder as clap;
    /// # use clap::{Command, ColorChoice, builder::styling};
    /// const STYLES: styling::Styles = styling::Styles::styled()
    ///     .header(styling::AnsiColor::Green.on_default().bold())
    ///     .usage(styling::AnsiColor::Green.on_default().bold())
    ///     .literal(styling::AnsiColor::Blue.on_default().bold())
    ///     .placeholder(styling::AnsiColor::Cyan.on_default());
    /// Command::new("myprog")
    ///     .styles(STYLES)
    ///     .get_matches();
    /// ```
    #[cfg(feature = "color")]
    #[inline]
    #[must_use]
    #[verus_spec(ret =>
        ensures
            ret@.hidden.spec_styles() == Some(styles),
            ret@ == (CommandView { hidden: ret@.hidden, ..self@ }),
            ret@.hidden.spec_same_but_app_ext(self@.hidden),
    )]
    pub fn styles(mut self, styles: Styles) -> Self {
        self.app_ext.set(styles);
        self
    }

    /// Sets the terminal width at which to wrap help messages.
    ///
    /// Using `0` will ignore terminal widths and use source formatting.
    ///
    /// Defaults to current terminal width when `wrap_help` feature flag is enabled.  If current
    /// width cannot be determined, the default is 100.
    ///
    /// **`unstable-v5` feature**: Defaults to unbound, being subject to
    /// [`Command::max_term_width`].
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This setting applies globally and *not* on a per-command basis.
    ///
    /// </div>
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This requires the `wrap_help` feature
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// Command::new("myprog")
    ///     .term_width(80)
    /// # ;
    /// ```
    #[inline]
    #[must_use]
    #[cfg(any(not(feature = "unstable-v5"), feature = "wrap_help"))]
    #[verus_spec(ret =>
        ensures
            ret@.hidden.spec_term_width() == Some(width),
            ret@ == (CommandView { hidden: ret@.hidden, ..self@ }),
            ret@.hidden.spec_same_but_app_ext(self@.hidden),
    )]
    pub fn term_width(mut self, width: usize) -> Self {
        self.app_ext.set(TermWidth(width));
        self
    }

    /// Limit the line length for wrapping help when using the current terminal's width.
    ///
    /// This only applies when [`term_width`][Command::term_width] is unset so that the current
    /// terminal's width will be used.  See [`Command::term_width`] for more details.
    ///
    /// Using `0` will ignore this, always respecting [`Command::term_width`] (default).
    ///
    /// **`unstable-v5` feature**: Defaults to 100.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This setting applies globally and *not* on a per-command basis.
    ///
    /// </div>
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This requires the `wrap_help` feature
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// Command::new("myprog")
    ///     .max_term_width(100)
    /// # ;
    /// ```
    #[inline]
    #[must_use]
    #[cfg(any(not(feature = "unstable-v5"), feature = "wrap_help"))]
    #[verus_spec(ret =>
        ensures
            ret@.hidden.spec_max_term_width() == Some(width),
            ret@ == (CommandView { hidden: ret@.hidden, ..self@ }),
            ret@.hidden.spec_same_but_app_ext(self@.hidden),
    )]
    pub fn max_term_width(mut self, width: usize) -> Self {
        self.app_ext.set(MaxTermWidth(width));
        self
    }
}

#[verus_verify]
impl Command {
    /// Disables `-V` and `--version` flag.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, error::ErrorKind};
    /// let res = Command::new("myprog")
    ///     .version("1.0.0")
    ///     .disable_version_flag(true)
    ///     .try_get_matches_from(vec![
    ///         "myprog", "--version"
    ///     ]);
    /// assert!(res.is_err());
    /// assert_eq!(res.unwrap_err().kind(), ErrorKind::UnknownArgument);
    /// ```
    ///
    /// You can create a custom version flag with [`ArgAction::Version`]
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgAction, error::ErrorKind};
    /// let mut cmd = Command::new("myprog")
    ///     .version("1.0.0")
    ///     // Remove the `-V` short flag
    ///     .disable_version_flag(true)
    ///     .arg(
    ///         Arg::new("version")
    ///             .long("version")
    ///             .action(ArgAction::Version)
    ///             .help("Print version")
    ///     );
    ///
    /// let res = cmd.try_get_matches_from_mut(vec![
    ///         "myprog", "-V"
    ///     ]);
    /// assert!(res.is_err());
    /// assert_eq!(res.unwrap_err().kind(), ErrorKind::UnknownArgument);
    ///
    /// let res = cmd.try_get_matches_from_mut(vec![
    ///         "myprog", "--version"
    ///     ]);
    /// assert!(res.is_err());
    /// assert_eq!(res.unwrap_err().kind(), ErrorKind::DisplayVersion);
    /// ```
    #[inline]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView {
                settings: CommandSettings { disable_version_flag: yes, ..self@.settings },
                g_settings: CommandSettings { disable_version_flag: yes, ..self@.g_settings },
                ..self@
            }),
    )]
    pub fn disable_version_flag(self, yes: bool) -> Self {
        if yes {
            self.global_setting(AppSettings::DisableVersionFlag)
        } else {
            self.unset_global_setting(AppSettings::DisableVersionFlag)
        }
    }

    /// Specifies to use the version of the current command for all [`subcommands`].
    ///
    /// Defaults to `false`; subcommands have independent version strings from their parents.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This choice is propagated to all child subcommands.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// Command::new("myprog")
    ///     .version("v1.1")
    ///     .propagate_version(true)
    ///     .subcommand(Command::new("test"))
    ///     .get_matches();
    /// // running `$ myprog test --version` will display
    /// // "myprog-test v1.1"
    /// ```
    ///
    /// [`subcommands`]: crate::Command::subcommand()
    #[inline]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView {
                settings: CommandSettings { propagate_version: yes, ..self@.settings },
                g_settings: CommandSettings { propagate_version: yes, ..self@.g_settings },
                ..self@
            }),
    )]
    pub fn propagate_version(self, yes: bool) -> Self {
        if yes {
            self.global_setting(AppSettings::PropagateVersion)
        } else {
            self.unset_global_setting(AppSettings::PropagateVersion)
        }
    }

    /// Places the help string for all arguments and subcommands on the line after them.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This choice is propagated to all child subcommands.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// Command::new("myprog")
    ///     .next_line_help(true)
    ///     .get_matches();
    /// ```
    #[inline]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView {
                settings: CommandSettings { next_line_help: yes, ..self@.settings },
                g_settings: CommandSettings { next_line_help: yes, ..self@.g_settings },
                ..self@
            }),
    )]
    pub fn next_line_help(self, yes: bool) -> Self {
        if yes {
            self.global_setting(AppSettings::NextLineHelp)
        } else {
            self.unset_global_setting(AppSettings::NextLineHelp)
        }
    }

    /// Disables `-h` and `--help` flag.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This choice is propagated to all child subcommands.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, error::ErrorKind};
    /// let res = Command::new("myprog")
    ///     .disable_help_flag(true)
    ///     .try_get_matches_from(vec![
    ///         "myprog", "-h"
    ///     ]);
    /// assert!(res.is_err());
    /// assert_eq!(res.unwrap_err().kind(), ErrorKind::UnknownArgument);
    /// ```
    ///
    /// You can create a custom help flag with [`ArgAction::Help`], [`ArgAction::HelpShort`], or
    /// [`ArgAction::HelpLong`]
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgAction, error::ErrorKind};
    /// let mut cmd = Command::new("myprog")
    ///     // Change help short flag to `?`
    ///     .disable_help_flag(true)
    ///     .arg(
    ///         Arg::new("help")
    ///             .short('?')
    ///             .long("help")
    ///             .action(ArgAction::Help)
    ///             .help("Print help")
    ///     );
    ///
    /// let res = cmd.try_get_matches_from_mut(vec![
    ///         "myprog", "-h"
    ///     ]);
    /// assert!(res.is_err());
    /// assert_eq!(res.unwrap_err().kind(), ErrorKind::UnknownArgument);
    ///
    /// let res = cmd.try_get_matches_from_mut(vec![
    ///         "myprog", "-?"
    ///     ]);
    /// assert!(res.is_err());
    /// assert_eq!(res.unwrap_err().kind(), ErrorKind::DisplayHelp);
    /// ```
    #[inline]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView {
                settings: CommandSettings { disable_help_flag: yes, ..self@.settings },
                g_settings: CommandSettings { disable_help_flag: yes, ..self@.g_settings },
                ..self@
            }),
    )]
    pub fn disable_help_flag(self, yes: bool) -> Self {
        if yes {
            self.global_setting(AppSettings::DisableHelpFlag)
        } else {
            self.unset_global_setting(AppSettings::DisableHelpFlag)
        }
    }

    /// Disables the `help` [`subcommand`].
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This choice is propagated to all child subcommands.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, error::ErrorKind};
    /// let res = Command::new("myprog")
    ///     .disable_help_subcommand(true)
    ///     // Normally, creating a subcommand causes a `help` subcommand to automatically
    ///     // be generated as well
    ///     .subcommand(Command::new("test"))
    ///     .try_get_matches_from(vec![
    ///         "myprog", "help"
    ///     ]);
    /// assert!(res.is_err());
    /// assert_eq!(res.unwrap_err().kind(), ErrorKind::InvalidSubcommand);
    /// ```
    ///
    /// [`subcommand`]: crate::Command::subcommand()
    #[inline]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView {
                settings: CommandSettings { disable_help_subcommand: yes, ..self@.settings },
                g_settings: CommandSettings { disable_help_subcommand: yes, ..self@.g_settings },
                ..self@
            }),
    )]
    pub fn disable_help_subcommand(self, yes: bool) -> Self {
        if yes {
            self.global_setting(AppSettings::DisableHelpSubcommand)
        } else {
            self.unset_global_setting(AppSettings::DisableHelpSubcommand)
        }
    }

    /// Disables colorized help messages.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This choice is propagated to all child subcommands.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// Command::new("myprog")
    ///     .disable_colored_help(true)
    ///     .get_matches();
    /// ```
    #[inline]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView {
                settings: CommandSettings { disable_colored_help: yes, ..self@.settings },
                g_settings: CommandSettings { disable_colored_help: yes, ..self@.g_settings },
                ..self@
            }),
    )]
    pub fn disable_colored_help(self, yes: bool) -> Self {
        if yes {
            self.global_setting(AppSettings::DisableColoredHelp)
        } else {
            self.unset_global_setting(AppSettings::DisableColoredHelp)
        }
    }

    /// Panic if help descriptions are omitted.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** When deriving [`Parser`][crate::Parser], you could instead check this at
    /// compile-time with `#![deny(missing_docs)]`
    ///
    /// </div>
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This choice is propagated to all child subcommands.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// Command::new("myprog")
    ///     .help_expected(true)
    ///     .arg(
    ///         Arg::new("foo").help("It does foo stuff")
    ///         // As required via `help_expected`, a help message was supplied
    ///      )
    /// #    .get_matches();
    /// ```
    ///
    /// # Panics
    ///
    /// On debug builds:
    /// ```rust,no_run
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// Command::new("myapp")
    ///     .help_expected(true)
    ///     .arg(
    ///         Arg::new("foo")
    ///         // Someone forgot to put .about("...") here
    ///         // Since the setting `help_expected` is activated, this will lead to
    ///         // a panic (if you are in debug mode)
    ///     )
    /// #   .get_matches();
    ///```
    #[inline]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView {
                settings: CommandSettings { help_expected: yes, ..self@.settings },
                g_settings: CommandSettings { help_expected: yes, ..self@.g_settings },
                ..self@
            }),
    )]
    pub fn help_expected(self, yes: bool) -> Self {
        if yes {
            self.global_setting(AppSettings::HelpExpected)
        } else {
            self.unset_global_setting(AppSettings::HelpExpected)
        }
    }

    #[doc(hidden)]
    #[cfg_attr(
        feature = "deprecated",
        deprecated(since = "4.0.0", note = "This is now the default")
    )]
    #[verus_spec(ret => ensures ret@ == self@)]
    pub fn dont_collapse_args_in_usage(self, _yes: bool) -> Self {
        self
    }

    /// Tells `clap` *not* to print possible values when displaying help information.
    ///
    /// This can be useful if there are many values, or they are explained elsewhere.
    ///
    /// To set this per argument, see
    /// [`Arg::hide_possible_values`][crate::Arg::hide_possible_values].
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This choice is propagated to all child subcommands.
    ///
    /// </div>
    #[inline]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView {
                settings: CommandSettings { hide_possible_values: yes, ..self@.settings },
                g_settings: CommandSettings { hide_possible_values: yes, ..self@.g_settings },
                ..self@
            }),
    )]
    pub fn hide_possible_values(self, yes: bool) -> Self {
        if yes {
            self.global_setting(AppSettings::HidePossibleValues)
        } else {
            self.unset_global_setting(AppSettings::HidePossibleValues)
        }
    }

    /// Allow partial matches of long arguments or their [aliases].
    ///
    /// For example, to match an argument named `--test`, one could use `--t`, `--te`, `--tes`, and
    /// `--test`.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** The match *must not* be ambiguous at all in order to succeed. i.e. to match
    /// `--te` to `--test` there could not also be another argument or alias `--temp` because both
    /// start with `--te`
    ///
    /// </div>
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This choice is propagated to all child subcommands.
    ///
    /// </div>
    ///
    /// [aliases]: crate::Command::aliases()
    #[inline]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView {
                settings: CommandSettings { infer_long_args: yes, ..self@.settings },
                g_settings: CommandSettings { infer_long_args: yes, ..self@.g_settings },
                ..self@
            }),
    )]
    pub fn infer_long_args(self, yes: bool) -> Self {
        if yes {
            self.global_setting(AppSettings::InferLongArgs)
        } else {
            self.unset_global_setting(AppSettings::InferLongArgs)
        }
    }

    /// Allow partial matches of [subcommand] names and their [aliases].
    ///
    /// For example, to match a subcommand named `test`, one could use `t`, `te`, `tes`, and
    /// `test`.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** The match *must not* be ambiguous at all in order to succeed. i.e. to match `te`
    /// to `test` there could not also be a subcommand or alias `temp` because both start with `te`
    ///
    /// </div>
    ///
    /// <div class="warning">
    ///
    /// **WARNING:** This setting can interfere with [positional/free arguments], take care when
    /// designing CLIs which allow inferred subcommands and have potential positional/free
    /// arguments whose values could start with the same characters as subcommands. If this is the
    /// case, it's recommended to use settings such as [`Command::args_conflicts_with_subcommands`] in
    /// conjunction with this setting.
    ///
    /// </div>
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This choice is propagated to all child subcommands.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// let m = Command::new("prog")
    ///     .infer_subcommands(true)
    ///     .subcommand(Command::new("test"))
    ///     .get_matches_from(vec![
    ///         "prog", "te"
    ///     ]);
    /// assert_eq!(m.subcommand_name(), Some("test"));
    /// ```
    ///
    /// [subcommand]: crate::Command::subcommand()
    /// [positional/free arguments]: crate::Arg::index()
    /// [aliases]: crate::Command::aliases()
    #[inline]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView {
                settings: CommandSettings { infer_subcommands: yes, ..self@.settings },
                g_settings: CommandSettings { infer_subcommands: yes, ..self@.g_settings },
                ..self@
            }),
    )]
    pub fn infer_subcommands(self, yes: bool) -> Self {
        if yes {
            self.global_setting(AppSettings::InferSubcommands)
        } else {
            self.unset_global_setting(AppSettings::InferSubcommands)
        }
    }
}

/// # Command-specific Settings
///
/// These apply only to the current command and are not inherited by subcommands.
#[verus_verify]
impl Command {
    /// (Re)Sets the program's name.
    ///
    /// See [`Command::new`] for more details.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// let cmd = clap::command!()
    ///     .name("foo");
    ///
    /// // continued logic goes here, such as `cmd.get_matches()` etc.
    /// ```
    #[must_use]
    #[verus_spec(ret =>
        ensures
            call_ensures(Into::<Str>::into, (name,), ret@.name),
            ret@ == (CommandView { name: ret@.name, ..self@ }),
    )]
    pub fn name(mut self, name: impl Into<Str>) -> Self {
        self.name = name.into();
        self
    }

    /// Overrides the runtime-determined name of the binary for help and error messages.
    ///
    /// This should only be used when absolutely necessary, such as when the binary name for your
    /// application is misleading, or perhaps *not* how the user should invoke your program.
    ///
    /// <div class="warning">
    ///
    /// **TIP:** When building things such as third party `cargo`
    /// subcommands, this setting **should** be used!
    ///
    /// </div>
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This *does not* change or set the name of the binary file on
    /// disk. It only changes what clap thinks the name is for the purposes of
    /// error or help messages.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// Command::new("My Program")
    ///      .bin_name("my_binary")
    /// # ;
    /// ```
    #[must_use]
    #[verus_spec(ret =>
        ensures
            call_ensures(
                IntoResettable::<String>::into_resettable,
                (name,),
                crate::builder::Resettable::spec_from_option(ret@.bin_name),
            ),
            ret@ == (CommandView { bin_name: ret@.bin_name, ..self@ }),
    )]
    pub fn bin_name(mut self, name: impl IntoResettable<String>) -> Self {
        self.bin_name = name.into_resettable().into_option();
        self
    }

    /// Overrides the runtime-determined display name of the program for help and error messages.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// Command::new("My Program")
    ///      .display_name("my_program")
    /// # ;
    /// ```
    #[must_use]
    #[verus_spec(ret =>
        ensures
            call_ensures(
                IntoResettable::<String>::into_resettable,
                (name,),
                crate::builder::Resettable::spec_from_option(ret@.display_name),
            ),
            ret@ == (CommandView { display_name: ret@.display_name, ..self@ }),
    )]
    pub fn display_name(mut self, name: impl IntoResettable<String>) -> Self {
        self.display_name = name.into_resettable().into_option();
        self
    }

    /// Sets the author(s) for the help message.
    ///
    /// <div class="warning">
    ///
    /// **TIP:** Use `clap`s convenience macro [`crate_authors!`] to
    /// automatically set your application's author(s) to the same thing as your
    /// crate at compile time.
    ///
    /// </div>
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** A custom [`help_template`][Command::help_template] is needed for author to show
    /// up.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// Command::new("myprog")
    ///      .author("Me, me@mymain.com")
    /// # ;
    /// ```
    #[must_use]
    #[verus_spec(ret =>
        ensures
            call_ensures(
                IntoResettable::<Str>::into_resettable,
                (author,),
                crate::builder::Resettable::spec_from_option(ret@.author),
            ),
            ret@ == (CommandView { author: ret@.author, ..self@ }),
    )]
    pub fn author(mut self, author: impl IntoResettable<Str>) -> Self {
        self.author = author.into_resettable().into_option();
        self
    }

    /// Sets the program's description for the short help (`-h`).
    ///
    /// If [`Command::long_about`] is not specified, this message will be displayed for `--help`.
    ///
    /// See also [`crate_description!`](crate::crate_description!).
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// Command::new("myprog")
    ///     .about("Does really amazing things for great people")
    /// # ;
    /// ```
    #[must_use]
    #[verus_spec(ret =>
        ensures
            call_ensures(
                IntoResettable::<StyledStr>::into_resettable,
                (about,),
                crate::builder::Resettable::spec_from_option(ret@.about),
            ),
            ret@ == (CommandView { about: ret@.about, ..self@ }),
    )]
    pub fn about(mut self, about: impl IntoResettable<StyledStr>) -> Self {
        self.about = about.into_resettable().into_option();
        self
    }

    /// Sets the program's description for the long help (`--help`).
    ///
    /// If not set, [`Command::about`] will be used for long help in addition to short help
    /// (`-h`).
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** Only [`Command::about`] (short format) is used in completion
    /// script generation in order to be concise.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// Command::new("myprog")
    ///     .long_about(
    /// "Does really amazing things to great people. Now let's talk a little
    ///  more in depth about how this subcommand really works. It may take about
    ///  a few lines of text, but that's ok!")
    /// # ;
    /// ```
    /// [`Command::about`]: Command::about()
    #[must_use]
    #[verus_spec(ret =>
        ensures
            call_ensures(
                IntoResettable::<StyledStr>::into_resettable,
                (long_about,),
                crate::builder::Resettable::spec_from_option(ret@.long_about),
            ),
            ret@ == (CommandView { long_about: ret@.long_about, ..self@ }),
    )]
    pub fn long_about(mut self, long_about: impl IntoResettable<StyledStr>) -> Self {
        self.long_about = long_about.into_resettable().into_option();
        self
    }

    /// Free-form help text for after auto-generated short help (`-h`).
    ///
    /// This is often used to describe how to use the arguments, caveats to be noted, or license
    /// and contact information.
    ///
    /// If [`Command::after_long_help`] is not specified, this message will be displayed for `--help`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// Command::new("myprog")
    ///     .after_help("Does really amazing things for great people... but be careful with -R!")
    /// # ;
    /// ```
    ///
    #[must_use]
    #[verus_spec(ret =>
        ensures
            call_ensures(
                IntoResettable::<StyledStr>::into_resettable,
                (help,),
                crate::builder::Resettable::spec_from_option(ret@.after_help),
            ),
            ret@ == (CommandView { after_help: ret@.after_help, ..self@ }),
    )]
    pub fn after_help(mut self, help: impl IntoResettable<StyledStr>) -> Self {
        self.after_help = help.into_resettable().into_option();
        self
    }

    /// Free-form help text for after auto-generated long help (`--help`).
    ///
    /// This is often used to describe how to use the arguments, caveats to be noted, or license
    /// and contact information.
    ///
    /// If not set, [`Command::after_help`] will be used for long help in addition to short help
    /// (`-h`).
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// Command::new("myprog")
    ///     .after_long_help("Does really amazing things to great people... but be careful with -R, \
    ///                      like, for real, be careful with this!")
    /// # ;
    /// ```
    #[must_use]
    #[verus_spec(ret =>
        ensures
            call_ensures(
                IntoResettable::<StyledStr>::into_resettable,
                (help,),
                crate::builder::Resettable::spec_from_option(ret@.after_long_help),
            ),
            ret@ == (CommandView { after_long_help: ret@.after_long_help, ..self@ }),
    )]
    pub fn after_long_help(mut self, help: impl IntoResettable<StyledStr>) -> Self {
        self.after_long_help = help.into_resettable().into_option();
        self
    }

    /// Free-form help text for before auto-generated short help (`-h`).
    ///
    /// This is often used for header, copyright, or license information.
    ///
    /// If [`Command::before_long_help`] is not specified, this message will be displayed for `--help`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// Command::new("myprog")
    ///     .before_help("Some info I'd like to appear before the help info")
    /// # ;
    /// ```
    #[must_use]
    #[verus_spec(ret =>
        ensures
            call_ensures(
                IntoResettable::<StyledStr>::into_resettable,
                (help,),
                crate::builder::Resettable::spec_from_option(ret@.before_help),
            ),
            ret@ == (CommandView { before_help: ret@.before_help, ..self@ }),
    )]
    pub fn before_help(mut self, help: impl IntoResettable<StyledStr>) -> Self {
        self.before_help = help.into_resettable().into_option();
        self
    }

    /// Free-form help text for before auto-generated long help (`--help`).
    ///
    /// This is often used for header, copyright, or license information.
    ///
    /// If not set, [`Command::before_help`] will be used for long help in addition to short help
    /// (`-h`).
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// Command::new("myprog")
    ///     .before_long_help("Some verbose and long info I'd like to appear before the help info")
    /// # ;
    /// ```
    #[must_use]
    #[verus_spec(ret =>
        ensures
            call_ensures(
                IntoResettable::<StyledStr>::into_resettable,
                (help,),
                crate::builder::Resettable::spec_from_option(ret@.before_long_help),
            ),
            ret@ == (CommandView { before_long_help: ret@.before_long_help, ..self@ }),
    )]
    pub fn before_long_help(mut self, help: impl IntoResettable<StyledStr>) -> Self {
        self.before_long_help = help.into_resettable().into_option();
        self
    }

    /// Sets the version for the short version (`-V`) and help messages.
    ///
    /// If [`Command::long_version`] is not specified, this message will be displayed for `--version`.
    ///
    /// <div class="warning">
    ///
    /// **TIP:** Use `clap`s convenience macro [`crate_version!`] to
    /// automatically set your application's version to the same thing as your
    /// crate at compile time.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// Command::new("myprog")
    ///     .version("v0.1.24")
    /// # ;
    /// ```
    #[must_use]
    #[verus_spec(ret =>
        ensures
            call_ensures(
                IntoResettable::<Str>::into_resettable,
                (ver,),
                crate::builder::Resettable::spec_from_option(ret@.version),
            ),
            ret@ == (CommandView { version: ret@.version, ..self@ }),
    )]
    pub fn version(mut self, ver: impl IntoResettable<Str>) -> Self {
        self.version = ver.into_resettable().into_option();
        self
    }

    /// Sets the version for the long version (`--version`) and help messages.
    ///
    /// If [`Command::version`] is not specified, this message will be displayed for `-V`.
    ///
    /// <div class="warning">
    ///
    /// **TIP:** Use `clap`s convenience macro [`crate_version!`] to
    /// automatically set your application's version to the same thing as your
    /// crate at compile time.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// Command::new("myprog")
    ///     .long_version(
    /// "v0.1.24
    ///  commit: abcdef89726d
    ///  revision: 123
    ///  release: 2
    ///  binary: myprog")
    /// # ;
    /// ```
    #[must_use]
    #[verus_spec(ret =>
        ensures
            call_ensures(
                IntoResettable::<Str>::into_resettable,
                (ver,),
                crate::builder::Resettable::spec_from_option(ret@.long_version),
            ),
            ret@ == (CommandView { long_version: ret@.long_version, ..self@ }),
    )]
    pub fn long_version(mut self, ver: impl IntoResettable<Str>) -> Self {
        self.long_version = ver.into_resettable().into_option();
        self
    }

    /// Overrides the `clap` generated usage string for help and error messages.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** Using this setting disables `clap`s "context-aware" usage
    /// strings. After this setting is set, this will be *the only* usage string
    /// displayed to the user!
    ///
    /// </div>
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** Multiple usage lines may be present in the usage argument, but
    /// some rules need to be followed to ensure the usage lines are formatted
    /// correctly by the default help formatter:
    ///
    /// - Do not indent the first usage line.
    /// - Indent all subsequent usage lines with seven spaces.
    /// - The last line must not end with a newline.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// Command::new("myprog")
    ///     .override_usage("myapp [-clDas] <some_file>")
    /// # ;
    /// ```
    ///
    /// Or for multiple usage lines:
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// Command::new("myprog")
    ///     .override_usage(
    ///         "myapp -X [-a] [-b] <file>\n       \
    ///          myapp -Y [-c] <file1> <file2>\n       \
    ///          myapp -Z [-d|-e]"
    ///     )
    /// # ;
    /// ```
    #[must_use]
    #[verus_spec(ret =>
        ensures
            call_ensures(
                IntoResettable::<StyledStr>::into_resettable,
                (usage,),
                crate::builder::Resettable::spec_from_option(ret@.usage_str),
            ),
            ret@ == (CommandView { usage_str: ret@.usage_str, ..self@ }),
    )]
    pub fn override_usage(mut self, usage: impl IntoResettable<StyledStr>) -> Self {
        self.usage_str = usage.into_resettable().into_option();
        self
    }

    /// Overrides the `clap` generated help message (both `-h` and `--help`).
    ///
    /// This should only be used when the auto-generated message does not suffice.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This **only** replaces the help message for the current
    /// command, meaning if you are using subcommands, those help messages will
    /// still be auto-generated unless you specify a [`Command::override_help`] for
    /// them as well.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// Command::new("myapp")
    ///     .override_help("myapp v1.0\n\
    ///            Does awesome things\n\
    ///            (C) me@mail.com\n\n\
    ///
    ///            Usage: myapp <opts> <command>\n\n\
    ///
    ///            Options:\n\
    ///            -h, --help       Display this message\n\
    ///            -V, --version    Display version info\n\
    ///            -s <stuff>       Do something with stuff\n\
    ///            -v               Be verbose\n\n\
    ///
    ///            Commands:\n\
    ///            help             Print this message\n\
    ///            work             Do some work")
    /// # ;
    /// ```
    #[must_use]
    #[verus_spec(ret =>
        ensures
            call_ensures(
                IntoResettable::<StyledStr>::into_resettable,
                (help,),
                crate::builder::Resettable::spec_from_option(ret@.help_str),
            ),
            ret@ == (CommandView { help_str: ret@.help_str, ..self@ }),
    )]
    pub fn override_help(mut self, help: impl IntoResettable<StyledStr>) -> Self {
        self.help_str = help.into_resettable().into_option();
        self
    }

    /// Sets the help template to be used, overriding the default format.
    ///
    /// Tags are given inside curly brackets.
    ///
    /// Valid tags are:
    ///
    ///   * `{name}`                - Display name for the (sub-)command.
    ///   * `{bin}`                 - Binary name.(deprecated)
    ///   * `{version}`             - Version number.
    ///   * `{author}`              - Author information.
    ///   * `{author-with-newline}` - Author followed by `\n`.
    ///   * `{author-section}`      - Author preceded and followed by `\n`.
    ///   * `{about}`               - General description (from [`Command::about`] or
    ///     [`Command::long_about`]).
    ///   * `{about-with-newline}`  - About followed by `\n`.
    ///   * `{about-section}`       - About preceded and followed by '\n'.
    ///   * `{usage-heading}`       - Automatically generated usage heading.
    ///   * `{usage}`               - Automatically generated or given usage string.
    ///   * `{all-args}`            - Help for all arguments (options, flags, positional
    ///     arguments, and subcommands) including titles.
    ///   * `{options}`             - Help for options.
    ///   * `{positionals}`         - Help for positional arguments.
    ///   * `{subcommands}`         - Help for subcommands.
    ///   * `{tab}`                 - Standard tab sized used within clap
    ///   * `{after-help}`          - Help from [`Command::after_help`] or [`Command::after_long_help`].
    ///   * `{before-help}`         - Help from [`Command::before_help`] or [`Command::before_long_help`].
    ///
    /// # Examples
    ///
    /// For a very brief help:
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// Command::new("myprog")
    ///     .version("1.0")
    ///     .help_template("{name} ({version}) - {usage}")
    /// # ;
    /// ```
    ///
    /// For showing more application context:
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// Command::new("myprog")
    ///     .version("1.0")
    ///     .help_template("\
    /// {before-help}{name} {version}
    /// {author-with-newline}{about-with-newline}
    /// {usage-heading} {usage}
    ///
    /// {all-args}{after-help}
    /// ")
    /// # ;
    /// ```
    /// [`Command::about`]: Command::about()
    /// [`Command::long_about`]: Command::long_about()
    /// [`Command::after_help`]: Command::after_help()
    /// [`Command::after_long_help`]: Command::after_long_help()
    /// [`Command::before_help`]: Command::before_help()
    /// [`Command::before_long_help`]: Command::before_long_help()
    #[must_use]
    #[cfg(feature = "help")]
    #[verus_spec(ret =>
        ensures
            call_ensures(
                IntoResettable::<StyledStr>::into_resettable,
                (s,),
                crate::builder::Resettable::spec_from_option(ret@.template),
            ),
            ret@ == (CommandView { template: ret@.template, ..self@ }),
    )]
    pub fn help_template(mut self, s: impl IntoResettable<StyledStr>) -> Self {
        self.template = s.into_resettable().into_option();
        self
    }

    #[inline]
    #[must_use]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView { settings: ret@.settings, ..self@ }),
            forall|t: AppSettings|
                #[trigger] ret.spec_settings().spec_is_set(t) == (t == setting || self.spec_settings().spec_is_set(t)),
    )]
    pub(crate) fn setting(mut self, setting: AppSettings) -> Self {
        self.settings.set(setting);
        self
    }

    #[inline]
    #[must_use]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView { settings: ret@.settings, ..self@ }),
            forall|t: AppSettings|
                #[trigger] ret.spec_settings().spec_is_set(t) == (t != setting && self.spec_settings().spec_is_set(t)),
    )]
    pub(crate) fn unset_setting(mut self, setting: AppSettings) -> Self {
        self.settings.unset(setting);
        self
    }

    #[inline]
    #[must_use]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView { settings: ret@.settings, g_settings: ret@.g_settings, ..self@ }),
            forall|t: AppSettings|
                #[trigger] ret.spec_settings().spec_is_set(t) == (t == setting || self.spec_settings().spec_is_set(t)),
            forall|t: AppSettings|
                #[trigger] ret.spec_g_settings().spec_is_set(t) == (t == setting || self.spec_g_settings().spec_is_set(t)),
    )]
    pub(crate) fn global_setting(mut self, setting: AppSettings) -> Self {
        self.settings.set(setting);
        self.g_settings.set(setting);
        self
    }

    #[inline]
    #[must_use]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView { settings: ret@.settings, g_settings: ret@.g_settings, ..self@ }),
            forall|t: AppSettings|
                #[trigger] ret.spec_settings().spec_is_set(t) == (t != setting && self.spec_settings().spec_is_set(t)),
            forall|t: AppSettings|
                #[trigger] ret.spec_g_settings().spec_is_set(t) == (t != setting && self.spec_g_settings().spec_is_set(t)),
    )]
    pub(crate) fn unset_global_setting(mut self, setting: AppSettings) -> Self {
        self.settings.unset(setting);
        self.g_settings.unset(setting);
        self
    }

    /// Flatten subcommand help into the current command's help
    ///
    /// This shows a summary of subcommands within the usage and help for the current command, similar to
    /// `git stash --help` showing information on `push`, `pop`, etc.
    /// To see more information, a user can still pass `--help` to the individual subcommands.
    #[inline]
    #[must_use]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView { settings: CommandSettings { flatten_help: yes, ..self@.settings }, ..self@ }),
    )]
    pub fn flatten_help(self, yes: bool) -> Self {
        if yes {
            self.setting(AppSettings::FlattenHelp)
        } else {
            self.unset_setting(AppSettings::FlattenHelp)
        }
    }

    /// Set the default section heading for future args.
    ///
    /// This will be used for any arg that hasn't had [`Arg::help_heading`] called.
    ///
    /// This is useful if the default `Options` or `Arguments` headings are
    /// not specific enough for one's use case.
    ///
    /// For subcommands, see [`Command::subcommand_help_heading`]
    ///
    /// [`Command::arg`]: Command::arg()
    /// [`Arg::help_heading`]: crate::Arg::help_heading()
    #[inline]
    #[must_use]
    #[verus_spec(ret =>
        ensures
            call_ensures(
                IntoResettable::<Str>::into_resettable,
                (heading,),
                crate::builder::Resettable::spec_from_option(ret@.current_help_heading),
            ),
            ret@ == (CommandView { current_help_heading: ret@.current_help_heading, ..self@ }),
    )]
    pub fn next_help_heading(mut self, heading: impl IntoResettable<Str>) -> Self {
        self.current_help_heading = heading.into_resettable().into_option();
        self
    }

    /// Change the starting value for assigning future display orders for args.
    ///
    /// This will be used for any arg that hasn't had [`Arg::display_order`] called.
    #[inline]
    #[must_use]
    #[verus_spec(ret =>
        ensures
            call_ensures(
                IntoResettable::<usize>::into_resettable,
                (disp_ord,),
                crate::builder::Resettable::spec_from_option(ret@.current_disp_ord),
            ),
            ret@ == (CommandView { current_disp_ord: ret@.current_disp_ord, ..self@ }),
    )]
    pub fn next_display_order(mut self, disp_ord: impl IntoResettable<usize>) -> Self {
        self.current_disp_ord = disp_ord.into_resettable().into_option();
        self
    }

    /// Exit gracefully if no arguments are present (e.g. `$ myprog`).
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** [`subcommands`] count as arguments
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command};
    /// Command::new("myprog")
    ///     .arg_required_else_help(true);
    /// ```
    ///
    /// [`subcommands`]: crate::Command::subcommand()
    /// [`Arg::default_value`]: crate::Arg::default_value()
    #[inline]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView { settings: CommandSettings { arg_required_else_help: yes, ..self@.settings }, ..self@ }),
    )]
    pub fn arg_required_else_help(self, yes: bool) -> Self {
        if yes {
            self.setting(AppSettings::ArgRequiredElseHelp)
        } else {
            self.unset_setting(AppSettings::ArgRequiredElseHelp)
        }
    }

    #[doc(hidden)]
    #[cfg_attr(
        feature = "deprecated",
        deprecated(since = "4.0.0", note = "Replaced with `Arg::allow_hyphen_values`")
    )]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView { settings: CommandSettings { allow_hyphen_values: yes, ..self@.settings }, ..self@ }),
    )]
    pub fn allow_hyphen_values(self, yes: bool) -> Self {
        if yes {
            self.setting(AppSettings::AllowHyphenValues)
        } else {
            self.unset_setting(AppSettings::AllowHyphenValues)
        }
    }

    #[doc(hidden)]
    #[cfg_attr(
        feature = "deprecated",
        deprecated(since = "4.0.0", note = "Replaced with `Arg::allow_negative_numbers`")
    )]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView { settings: CommandSettings { allow_negative_numbers: yes, ..self@.settings }, ..self@ }),
    )]
    pub fn allow_negative_numbers(self, yes: bool) -> Self {
        if yes {
            self.setting(AppSettings::AllowNegativeNumbers)
        } else {
            self.unset_setting(AppSettings::AllowNegativeNumbers)
        }
    }

    #[doc(hidden)]
    #[cfg_attr(
        feature = "deprecated",
        deprecated(since = "4.0.0", note = "Replaced with `Arg::trailing_var_arg`")
    )]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView { settings: CommandSettings { trailing_var_arg: yes, ..self@.settings }, ..self@ }),
    )]
    pub fn trailing_var_arg(self, yes: bool) -> Self {
        if yes {
            self.setting(AppSettings::TrailingVarArg)
        } else {
            self.unset_setting(AppSettings::TrailingVarArg)
        }
    }

    /// Allows one to implement two styles of CLIs where positionals can be used out of order.
    ///
    /// The first example is a CLI where the second to last positional argument is optional, but
    /// the final positional argument is required. Such as `$ prog [optional] <required>` where one
    /// of the two following usages is allowed:
    ///
    /// * `$ prog [optional] <required>`
    /// * `$ prog <required>`
    ///
    /// This would otherwise not be allowed. This is useful when `[optional]` has a default value.
    ///
    /// **Note:** when using this style of "missing positionals" the final positional *must* be
    /// [required] if `--` will not be used to skip to the final positional argument.
    ///
    /// **Note:** This style also only allows a single positional argument to be "skipped" without
    /// the use of `--`. To skip more than one, see the second example.
    ///
    /// The second example is when one wants to skip multiple optional positional arguments, and use
    /// of the `--` operator is OK (but not required if all arguments will be specified anyways).
    ///
    /// For example, imagine a CLI which has three positional arguments `[foo] [bar] [baz]...` where
    /// `baz` accepts multiple values (similar to man `ARGS...` style training arguments).
    ///
    /// With this setting the following invocations are possible:
    ///
    /// * `$ prog foo bar baz1 baz2 baz3`
    /// * `$ prog foo -- baz1 baz2 baz3`
    /// * `$ prog -- baz1 baz2 baz3`
    ///
    /// # Examples
    ///
    /// Style number one from above:
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// // Assume there is an external subcommand named "subcmd"
    /// let m = Command::new("myprog")
    ///     .allow_missing_positional(true)
    ///     .arg(Arg::new("arg1"))
    ///     .arg(Arg::new("arg2")
    ///         .required(true))
    ///     .get_matches_from(vec![
    ///         "prog", "other"
    ///     ]);
    ///
    /// assert_eq!(m.get_one::<String>("arg1"), None);
    /// assert_eq!(m.get_one::<String>("arg2").unwrap(), "other");
    /// ```
    ///
    /// Now the same example, but using a default value for the first optional positional argument
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// // Assume there is an external subcommand named "subcmd"
    /// let m = Command::new("myprog")
    ///     .allow_missing_positional(true)
    ///     .arg(Arg::new("arg1")
    ///         .default_value("something"))
    ///     .arg(Arg::new("arg2")
    ///         .required(true))
    ///     .get_matches_from(vec![
    ///         "prog", "other"
    ///     ]);
    ///
    /// assert_eq!(m.get_one::<String>("arg1").unwrap(), "something");
    /// assert_eq!(m.get_one::<String>("arg2").unwrap(), "other");
    /// ```
    ///
    /// Style number two from above:
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgAction};
    /// // Assume there is an external subcommand named "subcmd"
    /// let m = Command::new("myprog")
    ///     .allow_missing_positional(true)
    ///     .arg(Arg::new("foo"))
    ///     .arg(Arg::new("bar"))
    ///     .arg(Arg::new("baz").action(ArgAction::Set).num_args(1..))
    ///     .get_matches_from(vec![
    ///         "prog", "foo", "bar", "baz1", "baz2", "baz3"
    ///     ]);
    ///
    /// assert_eq!(m.get_one::<String>("foo").unwrap(), "foo");
    /// assert_eq!(m.get_one::<String>("bar").unwrap(), "bar");
    /// assert_eq!(m.get_many::<String>("baz").unwrap().collect::<Vec<_>>(), &["baz1", "baz2", "baz3"]);
    /// ```
    ///
    /// Now nofice if we don't specify `foo` or `baz` but use the `--` operator.
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgAction};
    /// // Assume there is an external subcommand named "subcmd"
    /// let m = Command::new("myprog")
    ///     .allow_missing_positional(true)
    ///     .arg(Arg::new("foo"))
    ///     .arg(Arg::new("bar"))
    ///     .arg(Arg::new("baz").action(ArgAction::Set).num_args(1..))
    ///     .get_matches_from(vec![
    ///         "prog", "--", "baz1", "baz2", "baz3"
    ///     ]);
    ///
    /// assert_eq!(m.get_one::<String>("foo"), None);
    /// assert_eq!(m.get_one::<String>("bar"), None);
    /// assert_eq!(m.get_many::<String>("baz").unwrap().collect::<Vec<_>>(), &["baz1", "baz2", "baz3"]);
    /// ```
    ///
    /// [required]: crate::Arg::required()
    #[inline]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView { settings: CommandSettings { allow_missing_positional: yes, ..self@.settings }, ..self@ }),
    )]
    pub fn allow_missing_positional(self, yes: bool) -> Self {
        if yes {
            self.setting(AppSettings::AllowMissingPositional)
        } else {
            self.unset_setting(AppSettings::AllowMissingPositional)
        }
    }
}

/// # Subcommand-specific Settings
#[verus_verify]
impl Command {
    /// Sets the short version of the subcommand flag without the preceding `-`.
    ///
    /// Allows the subcommand to be used as if it were an [`Arg::short`].
    ///
    /// # Examples
    ///
    /// ```
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgAction};
    /// let matches = Command::new("pacman")
    ///     .subcommand(
    ///         Command::new("sync").short_flag('S').arg(
    ///             Arg::new("search")
    ///                 .short('s')
    ///                 .long("search")
    ///                 .action(ArgAction::SetTrue)
    ///                 .help("search remote repositories for matching strings"),
    ///         ),
    ///     )
    ///     .get_matches_from(vec!["pacman", "-Ss"]);
    ///
    /// assert_eq!(matches.subcommand_name().unwrap(), "sync");
    /// let sync_matches = matches.subcommand_matches("sync").unwrap();
    /// assert!(sync_matches.get_flag("search"));
    /// ```
    /// [`Arg::short`]: Arg::short()
    #[must_use]
    #[verus_spec(ret =>
        ensures
            call_ensures(
                IntoResettable::<char>::into_resettable,
                (short,),
                crate::builder::Resettable::spec_from_option(ret@.short_flag),
            ),
            ret@ == (CommandView { short_flag: ret@.short_flag, ..self@ }),
    )]
    pub fn short_flag(mut self, short: impl IntoResettable<char>) -> Self {
        self.short_flag = short.into_resettable().into_option();
        self
    }

    /// Sets the long version of the subcommand flag without the preceding `--`.
    ///
    /// Allows the subcommand to be used as if it were an [`Arg::long`].
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** Any leading `-` characters will be stripped.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// To set `long_flag` use a word containing valid UTF-8 codepoints. If you supply a double leading
    /// `--` such as `--sync` they will be stripped. Hyphens in the middle of the word; however,
    /// will *not* be stripped (i.e. `sync-file` is allowed).
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgAction};
    /// let matches = Command::new("pacman")
    ///     .subcommand(
    ///         Command::new("sync").long_flag("sync").arg(
    ///             Arg::new("search")
    ///                 .short('s')
    ///                 .long("search")
    ///                 .action(ArgAction::SetTrue)
    ///                 .help("search remote repositories for matching strings"),
    ///         ),
    ///     )
    ///     .get_matches_from(vec!["pacman", "--sync", "--search"]);
    ///
    /// assert_eq!(matches.subcommand_name().unwrap(), "sync");
    /// let sync_matches = matches.subcommand_matches("sync").unwrap();
    /// assert!(sync_matches.get_flag("search"));
    /// ```
    ///
    /// [`Arg::long`]: Arg::long()
    #[must_use]
    #[verus_spec(ret =>
        ensures
            ret@.long_flag is Some,
            call_ensures(Into::<Str>::into, (long,), ret@.long_flag->0),
            ret@ == (CommandView { long_flag: ret@.long_flag, ..self@ }),
    )]
    pub fn long_flag(mut self, long: impl Into<Str>) -> Self {
        self.long_flag = Some(long.into());
        self
    }

    /// Sets a hidden alias to this subcommand.
    ///
    /// This allows the subcommand to be accessed via *either* the original name, or this given
    /// alias. This is more efficient and easier than creating multiple hidden subcommands as one
    /// only needs to check for the existence of this command, and not all aliased variants.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** Aliases defined with this method are *hidden* from the help
    /// message. If you're looking for aliases that will be displayed in the help
    /// message, see [`Command::visible_alias`].
    ///
    /// </div>
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** When using aliases and checking for the existence of a
    /// particular subcommand within an [`ArgMatches`] struct, one only needs to
    /// search for the original name and not all aliases.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, };
    /// let m = Command::new("myprog")
    ///     .subcommand(Command::new("test")
    ///         .alias("do-stuff"))
    ///     .get_matches_from(vec!["myprog", "do-stuff"]);
    /// assert_eq!(m.subcommand_name(), Some("test"));
    /// ```
    /// [`Command::visible_alias`]: Command::visible_alias()
    #[must_use]
    #[verus_spec(ret =>
        ensures
            exists|r: crate::builder::Resettable<Str>|
                #[trigger] call_ensures(IntoResettable::<Str>::into_resettable, (name,), r)
                && ret@ == (CommandView { aliases: match r {
                    crate::builder::Resettable::Value(v) => self@.aliases.push((v, false)),
                    crate::builder::Resettable::Reset => Seq::empty(),
                }, ..self@ }),
    )]
    pub fn alias(mut self, name: impl IntoResettable<Str>) -> Self {
        if let Some(name) = name.into_resettable().into_option() {
            self.aliases.push((name, false));
        } else {
            self.aliases.clear();
        }
        self
    }

    /// Add an alias, which functions as  "hidden" short flag subcommand
    ///
    /// This will automatically dispatch as if this subcommand was used. This is more efficient,
    /// and easier than creating multiple hidden subcommands as one only needs to check for the
    /// existence of this command, and not all variants.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, };
    /// let m = Command::new("myprog")
    ///             .subcommand(Command::new("test").short_flag('t')
    ///                 .short_flag_alias('d'))
    ///             .get_matches_from(vec!["myprog", "-d"]);
    /// assert_eq!(m.subcommand_name(), Some("test"));
    /// ```
    #[must_use]
    #[verus_spec(ret =>
        requires
            forall|r: crate::builder::Resettable<char>|
                #[trigger] call_ensures(IntoResettable::<char>::into_resettable, (name,), r)
                ==> r != crate::builder::Resettable::Value('-'),
        ensures
            exists|r: crate::builder::Resettable<char>|
                #[trigger] call_ensures(IntoResettable::<char>::into_resettable, (name,), r)
                && ret@ == (CommandView { short_flag_aliases: match r {
                    crate::builder::Resettable::Value(v) => self@.short_flag_aliases.push((v, false)),
                    crate::builder::Resettable::Reset => Seq::empty(),
                }, ..self@ }),
    )]
    pub fn short_flag_alias(mut self, name: impl IntoResettable<char>) -> Self {
        if let Some(name) = name.into_resettable().into_option() {
            debug_assert!(name != '-', "short alias name cannot be `-`");
            self.short_flag_aliases.push((name, false));
        } else {
            self.short_flag_aliases.clear();
        }
        self
    }

    /// Add an alias, which functions as a "hidden" long flag subcommand.
    ///
    /// This will automatically dispatch as if this subcommand was used. This is more efficient,
    /// and easier than creating multiple hidden subcommands as one only needs to check for the
    /// existence of this command, and not all variants.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, };
    /// let m = Command::new("myprog")
    ///             .subcommand(Command::new("test").long_flag("test")
    ///                 .long_flag_alias("testing"))
    ///             .get_matches_from(vec!["myprog", "--testing"]);
    /// assert_eq!(m.subcommand_name(), Some("test"));
    /// ```
    #[must_use]
    #[verus_spec(ret =>
        ensures
            exists|r: crate::builder::Resettable<Str>|
                #[trigger] call_ensures(IntoResettable::<Str>::into_resettable, (name,), r)
                && ret@ == (CommandView { long_flag_aliases: match r {
                    crate::builder::Resettable::Value(v) => self@.long_flag_aliases.push((v, false)),
                    crate::builder::Resettable::Reset => Seq::empty(),
                }, ..self@ }),
    )]
    pub fn long_flag_alias(mut self, name: impl IntoResettable<Str>) -> Self {
        if let Some(name) = name.into_resettable().into_option() {
            self.long_flag_aliases.push((name, false));
        } else {
            self.long_flag_aliases.clear();
        }
        self
    }

    /// Sets multiple hidden aliases to this subcommand.
    ///
    /// This allows the subcommand to be accessed via *either* the original name or any of the
    /// given aliases. This is more efficient, and easier than creating multiple hidden subcommands
    /// as one only needs to check for the existence of this command and not all aliased variants.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** Aliases defined with this method are *hidden* from the help
    /// message. If looking for aliases that will be displayed in the help
    /// message, see [`Command::visible_aliases`].
    ///
    /// </div>
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** When using aliases and checking for the existence of a
    /// particular subcommand within an [`ArgMatches`] struct, one only needs to
    /// search for the original name and not all aliases.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// let m = Command::new("myprog")
    ///     .subcommand(Command::new("test")
    ///         .aliases(["do-stuff", "do-tests", "tests"]))
    ///         .arg(Arg::new("input")
    ///             .help("the file to add")
    ///             .required(false))
    ///     .get_matches_from(vec!["myprog", "do-tests"]);
    /// assert_eq!(m.subcommand_name(), Some("test"));
    /// ```
    /// [`Command::visible_aliases`]: Command::visible_aliases()
    #[must_use]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView { aliases: ret@.aliases, ..self@ }),
            self@.aliases.len() <= ret@.aliases.len(),
            ret@.aliases.subrange(0, self@.aliases.len() as int) == self@.aliases,
            // Exactly the converted items, for an iterator that follows vstd's iterator laws.
            exists|it: _|
                #[trigger] call_ensures(IntoIterator::into_iter, (names,), it) && (it.obeys_prophetic_iter_laws() ==> {
                    &&& ret@.aliases.len() == self@.aliases.len() + it.remaining().len()
                    &&& forall|i: int| #![trigger ret@.aliases[i]]
                        self@.aliases.len() <= i < ret@.aliases.len() ==> ret@.aliases[i].1 == false
                            && call_ensures(Into::<Str>::into, (it.remaining()[i - self@.aliases.len()],), ret@.aliases[i].0)
                }),
    )]
    pub fn aliases(mut self, names: impl IntoIterator<Item = impl Into<Str>>) -> Self {
        let it = names.into_iter();
        let f = verus_exec_expr! { |n| -> (a: (Str, bool)) ensures a.1 == false && call_ensures(Into::<Str>::into, (n,), a.0) { (Into::<Str>::into(n), false) } };
        let mapped = it.map(f);
        proof_decl! {
            let ghost old = self.aliases@;
        }
        self.aliases.extend(mapped);
        proof! {
            crate::iter_lemmas::lemma_map_extend(it, f, mapped, old, self.aliases@);
        }
        self
    }
}

#[verus_verify]
impl Command {
    /// Add aliases, which function as "hidden" short flag subcommands.
    ///
    /// These will automatically dispatch as if this subcommand was used. This is more efficient,
    /// and easier than creating multiple hidden subcommands as one only needs to check for the
    /// existence of this command, and not all variants.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, };
    /// let m = Command::new("myprog")
    ///     .subcommand(Command::new("test").short_flag('t')
    ///         .short_flag_aliases(['a', 'b', 'c']))
    ///         .arg(Arg::new("input")
    ///             .help("the file to add")
    ///             .required(false))
    ///     .get_matches_from(vec!["myprog", "-a"]);
    /// assert_eq!(m.subcommand_name(), Some("test"));
    /// ```
    #[must_use]
    #[cfg_attr(verus_keep_ghost, verifier::exec_allows_no_decreases_clause)]
    #[verus_spec(ret =>
        requires
            // debug builds panic on a `-`
            crate::iter_lemmas::spec_yields_no_dash(names),
        ensures
            ret@ == (CommandView { short_flag_aliases: ret@.short_flag_aliases, ..self@ }),
            exists|it| #[trigger] call_ensures(<_ as IntoIterator>::into_iter, (names,), it)
                && ret@.short_flag_aliases == self@.short_flag_aliases + IteratorSpec::remaining(&it).map_values(|c: char| (c, false)),
    )]
    pub fn short_flag_aliases(mut self, names: impl IntoIterator<Item = char>) -> Self {
        proof_decl! {
            let ghost before = self@;
        }
        #[cfg_attr(verus_keep_ghost, verus_spec(it =>
            invariant
                call_ensures(<_ as IntoIterator>::into_iter, (names,), it.snapshot@),
                IteratorSpec::obeys_prophetic_iter_laws(&it.snapshot@),
                IteratorSpec::obeys_prophetic_iter_laws(&it.iter),
                forall|i: int| 0 <= i < IteratorSpec::remaining(&it.snapshot@).len() ==>
                    #[trigger] IteratorSpec::remaining(&it.snapshot@)[i] != '-',
                self@ == (CommandView { short_flag_aliases: self@.short_flag_aliases, ..before }),
                self@.short_flag_aliases =~= before.short_flag_aliases
                    + IteratorSpec::remaining(&it.snapshot@).take(it.index@).map_values(|c: char| (c, false)),
        ))]
        for s in names {
            debug_assert!(s != '-', "short alias name cannot be `-`");
            self.short_flag_aliases.push((s, false));
        }
        self
    }
}

#[verus_verify]
impl Command {
    /// Add aliases, which function as "hidden" long flag subcommands.
    ///
    /// These will automatically dispatch as if this subcommand was used. This is more efficient,
    /// and easier than creating multiple hidden subcommands as one only needs to check for the
    /// existence of this command, and not all variants.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, };
    /// let m = Command::new("myprog")
    ///             .subcommand(Command::new("test").long_flag("test")
    ///                 .long_flag_aliases(["testing", "testall", "test_all"]))
    ///                 .arg(Arg::new("input")
    ///                             .help("the file to add")
    ///                             .required(false))
    ///             .get_matches_from(vec!["myprog", "--testing"]);
    /// assert_eq!(m.subcommand_name(), Some("test"));
    /// ```
    #[must_use]
    // (whether the iterator ends is up to the caller)
    #[cfg_attr(verus_keep_ghost, verifier::exec_allows_no_decreases_clause)]
    #[verus_spec(ret =>
        ensures
            // the new entries are added after the existing ones
            self@.long_flag_aliases.is_prefix_of(ret@.long_flag_aliases),
            forall|i: int| self@.long_flag_aliases.len() <= i < ret@.long_flag_aliases.len() ==> (#[trigger] ret@.long_flag_aliases[i]).1 == false,
            ret@ == (CommandView { long_flag_aliases: ret@.long_flag_aliases, ..self@ }),
    )]
    pub fn long_flag_aliases(mut self, names: impl IntoIterator<Item = impl Into<Str>>) -> Self {
        proof_decl! {
            let ghost before = self@;
        }
        // (the `for` loop, written out: Verus's `for` needs an iterator that follows vstd's laws)
        let mut items = names.into_iter();
        #[cfg_attr(verus_keep_ghost, verus_spec(
            invariant
                before.long_flag_aliases.is_prefix_of(self@.long_flag_aliases),
                forall|i: int| before.long_flag_aliases.len() <= i < self@.long_flag_aliases.len() ==> (#[trigger] self@.long_flag_aliases[i]).1 == false,
                self@ == (CommandView { long_flag_aliases: self@.long_flag_aliases, ..before }),
        ))]
        while let Some(s) = items.next() {
            proof_decl! {
                let ghost previous = self@;
            }
            self = self.long_flag_alias(s);
            proof! {
                assert(previous.long_flag_aliases == self@.long_flag_aliases.take(previous.long_flag_aliases.len() as int));
            }
        }
        self
    }
}

#[verus_verify]
impl Command {
    /// Sets a visible alias to this subcommand.
    ///
    /// This allows the subcommand to be accessed via *either* the
    /// original name or the given alias. This is more efficient and easier
    /// than creating hidden subcommands as one only needs to check for
    /// the existence of this command and not all aliased variants.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** The alias defined with this method is *visible* from the help
    /// message and displayed as if it were just another regular subcommand. If
    /// looking for an alias that will not be displayed in the help message, see
    /// [`Command::alias`].
    ///
    /// </div>
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** When using aliases and checking for the existence of a
    /// particular subcommand within an [`ArgMatches`] struct, one only needs to
    /// search for the original name and not all aliases.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// let m = Command::new("myprog")
    ///     .subcommand(Command::new("test")
    ///         .visible_alias("do-stuff"))
    ///     .get_matches_from(vec!["myprog", "do-stuff"]);
    /// assert_eq!(m.subcommand_name(), Some("test"));
    /// ```
    /// [`Command::alias`]: Command::alias()
    #[must_use]
    #[verus_spec(ret =>
        ensures
            exists|r: crate::builder::Resettable<Str>|
                #[trigger] call_ensures(IntoResettable::<Str>::into_resettable, (name,), r)
                && ret@ == (CommandView { aliases: match r {
                    crate::builder::Resettable::Value(v) => self@.aliases.push((v, true)),
                    crate::builder::Resettable::Reset => Seq::empty(),
                }, ..self@ }),
    )]
    pub fn visible_alias(mut self, name: impl IntoResettable<Str>) -> Self {
        if let Some(name) = name.into_resettable().into_option() {
            self.aliases.push((name, true));
        } else {
            self.aliases.clear();
        }
        self
    }

    /// Add an alias, which functions as  "visible" short flag subcommand
    ///
    /// This will automatically dispatch as if this subcommand was used. This is more efficient,
    /// and easier than creating multiple hidden subcommands as one only needs to check for the
    /// existence of this command, and not all variants.
    ///
    /// See also [`Command::short_flag_alias`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, };
    /// let m = Command::new("myprog")
    ///             .subcommand(Command::new("test").short_flag('t')
    ///                 .visible_short_flag_alias('d'))
    ///             .get_matches_from(vec!["myprog", "-d"]);
    /// assert_eq!(m.subcommand_name(), Some("test"));
    /// ```
    /// [`Command::short_flag_alias`]: Command::short_flag_alias()
    #[must_use]
    #[verus_spec(ret =>
        requires
            forall|r: crate::builder::Resettable<char>|
                #[trigger] call_ensures(IntoResettable::<char>::into_resettable, (name,), r)
                ==> r != crate::builder::Resettable::Value('-'),
        ensures
            exists|r: crate::builder::Resettable<char>|
                #[trigger] call_ensures(IntoResettable::<char>::into_resettable, (name,), r)
                && ret@ == (CommandView { short_flag_aliases: match r {
                    crate::builder::Resettable::Value(v) => self@.short_flag_aliases.push((v, true)),
                    crate::builder::Resettable::Reset => Seq::empty(),
                }, ..self@ }),
    )]
    pub fn visible_short_flag_alias(mut self, name: impl IntoResettable<char>) -> Self {
        if let Some(name) = name.into_resettable().into_option() {
            debug_assert!(name != '-', "short alias name cannot be `-`");
            self.short_flag_aliases.push((name, true));
        } else {
            self.short_flag_aliases.clear();
        }
        self
    }

    /// Add an alias, which functions as a "visible" long flag subcommand.
    ///
    /// This will automatically dispatch as if this subcommand was used. This is more efficient,
    /// and easier than creating multiple hidden subcommands as one only needs to check for the
    /// existence of this command, and not all variants.
    ///
    /// See also [`Command::long_flag_alias`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, };
    /// let m = Command::new("myprog")
    ///             .subcommand(Command::new("test").long_flag("test")
    ///                 .visible_long_flag_alias("testing"))
    ///             .get_matches_from(vec!["myprog", "--testing"]);
    /// assert_eq!(m.subcommand_name(), Some("test"));
    /// ```
    /// [`Command::long_flag_alias`]: Command::long_flag_alias()
    #[must_use]
    #[verus_spec(ret =>
        ensures
            exists|r: crate::builder::Resettable<Str>|
                #[trigger] call_ensures(IntoResettable::<Str>::into_resettable, (name,), r)
                && ret@ == (CommandView { long_flag_aliases: match r {
                    crate::builder::Resettable::Value(v) => self@.long_flag_aliases.push((v, true)),
                    crate::builder::Resettable::Reset => Seq::empty(),
                }, ..self@ }),
    )]
    pub fn visible_long_flag_alias(mut self, name: impl IntoResettable<Str>) -> Self {
        if let Some(name) = name.into_resettable().into_option() {
            self.long_flag_aliases.push((name, true));
        } else {
            self.long_flag_aliases.clear();
        }
        self
    }

    /// Sets multiple visible aliases to this subcommand.
    ///
    /// This allows the subcommand to be accessed via *either* the
    /// original name or any of the given aliases. This is more efficient and easier
    /// than creating multiple hidden subcommands as one only needs to check for
    /// the existence of this command and not all aliased variants.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** The alias defined with this method is *visible* from the help
    /// message and displayed as if it were just another regular subcommand. If
    /// looking for an alias that will not be displayed in the help message, see
    /// [`Command::alias`].
    ///
    /// </div>
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** When using aliases, and checking for the existence of a
    /// particular subcommand within an [`ArgMatches`] struct, one only needs to
    /// search for the original name and not all aliases.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, };
    /// let m = Command::new("myprog")
    ///     .subcommand(Command::new("test")
    ///         .visible_aliases(["do-stuff", "tests"]))
    ///     .get_matches_from(vec!["myprog", "do-stuff"]);
    /// assert_eq!(m.subcommand_name(), Some("test"));
    /// ```
    /// [`Command::alias`]: Command::alias()
    #[must_use]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView { aliases: ret@.aliases, ..self@ }),
            self@.aliases.len() <= ret@.aliases.len(),
            ret@.aliases.subrange(0, self@.aliases.len() as int) == self@.aliases,
            // Exactly the converted items, for an iterator that follows vstd's iterator laws.
            exists|it: _|
                #[trigger] call_ensures(IntoIterator::into_iter, (names,), it) && (it.obeys_prophetic_iter_laws() ==> {
                    &&& ret@.aliases.len() == self@.aliases.len() + it.remaining().len()
                    &&& forall|i: int| #![trigger ret@.aliases[i]]
                        self@.aliases.len() <= i < ret@.aliases.len() ==> ret@.aliases[i].1 == true
                            && call_ensures(Into::<Str>::into, (it.remaining()[i - self@.aliases.len()],), ret@.aliases[i].0)
                }),
    )]
    pub fn visible_aliases(mut self, names: impl IntoIterator<Item = impl Into<Str>>) -> Self {
        let it = names.into_iter();
        let f = verus_exec_expr! { |n| -> (a: (Str, bool)) ensures a.1 == true && call_ensures(Into::<Str>::into, (n,), a.0) { (Into::<Str>::into(n), true) } };
        let mapped = it.map(f);
        proof_decl! {
            let ghost old = self.aliases@;
        }
        self.aliases.extend(mapped);
        proof! {
            crate::iter_lemmas::lemma_map_extend(it, f, mapped, old, self.aliases@);
        }
        self
    }
}

#[verus_verify]
impl Command {
    /// Add aliases, which function as *visible* short flag subcommands.
    ///
    /// See [`Command::short_flag_aliases`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, };
    /// let m = Command::new("myprog")
    ///             .subcommand(Command::new("test").short_flag('b')
    ///                 .visible_short_flag_aliases(['t']))
    ///             .get_matches_from(vec!["myprog", "-t"]);
    /// assert_eq!(m.subcommand_name(), Some("test"));
    /// ```
    /// [`Command::short_flag_aliases`]: Command::short_flag_aliases()
    #[must_use]
    #[cfg_attr(verus_keep_ghost, verifier::exec_allows_no_decreases_clause)]
    #[verus_spec(ret =>
        requires
            // debug builds panic on a `-`
            crate::iter_lemmas::spec_yields_no_dash(names),
        ensures
            ret@ == (CommandView { short_flag_aliases: ret@.short_flag_aliases, ..self@ }),
            exists|it| #[trigger] call_ensures(<_ as IntoIterator>::into_iter, (names,), it)
                && ret@.short_flag_aliases == self@.short_flag_aliases + IteratorSpec::remaining(&it).map_values(|c: char| (c, true)),
    )]
    pub fn visible_short_flag_aliases(mut self, names: impl IntoIterator<Item = char>) -> Self {
        proof_decl! {
            let ghost before = self@;
        }
        #[cfg_attr(verus_keep_ghost, verus_spec(it =>
            invariant
                call_ensures(<_ as IntoIterator>::into_iter, (names,), it.snapshot@),
                IteratorSpec::obeys_prophetic_iter_laws(&it.snapshot@),
                IteratorSpec::obeys_prophetic_iter_laws(&it.iter),
                forall|i: int| 0 <= i < IteratorSpec::remaining(&it.snapshot@).len() ==>
                    #[trigger] IteratorSpec::remaining(&it.snapshot@)[i] != '-',
                self@ == (CommandView { short_flag_aliases: self@.short_flag_aliases, ..before }),
                self@.short_flag_aliases =~= before.short_flag_aliases
                    + IteratorSpec::remaining(&it.snapshot@).take(it.index@).map_values(|c: char| (c, true)),
        ))]
        for s in names {
            debug_assert!(s != '-', "short alias name cannot be `-`");
            self.short_flag_aliases.push((s, true));
        }
        self
    }
}

#[verus_verify]
impl Command {
    /// Add aliases, which function as *visible* long flag subcommands.
    ///
    /// See [`Command::long_flag_aliases`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, };
    /// let m = Command::new("myprog")
    ///             .subcommand(Command::new("test").long_flag("test")
    ///                 .visible_long_flag_aliases(["testing", "testall", "test_all"]))
    ///             .get_matches_from(vec!["myprog", "--testing"]);
    /// assert_eq!(m.subcommand_name(), Some("test"));
    /// ```
    /// [`Command::long_flag_aliases`]: Command::long_flag_aliases()
    #[must_use]
    // (whether the iterator ends is up to the caller)
    #[cfg_attr(verus_keep_ghost, verifier::exec_allows_no_decreases_clause)]
    #[verus_spec(ret =>
        ensures
            // the new entries are added after the existing ones
            self@.long_flag_aliases.is_prefix_of(ret@.long_flag_aliases),
            forall|i: int| self@.long_flag_aliases.len() <= i < ret@.long_flag_aliases.len() ==> (#[trigger] ret@.long_flag_aliases[i]).1 == true,
            ret@ == (CommandView { long_flag_aliases: ret@.long_flag_aliases, ..self@ }),
    )]
    pub fn visible_long_flag_aliases(
        mut self,
        names: impl IntoIterator<Item = impl Into<Str>>,
    ) -> Self {
        proof_decl! {
            let ghost before = self@;
        }
        // (the `for` loop, written out: Verus's `for` needs an iterator that follows vstd's laws)
        let mut items = names.into_iter();
        #[cfg_attr(verus_keep_ghost, verus_spec(
            invariant
                before.long_flag_aliases.is_prefix_of(self@.long_flag_aliases),
                forall|i: int| before.long_flag_aliases.len() <= i < self@.long_flag_aliases.len() ==> (#[trigger] self@.long_flag_aliases[i]).1 == true,
                self@ == (CommandView { long_flag_aliases: self@.long_flag_aliases, ..before }),
        ))]
        while let Some(s) = items.next() {
            proof_decl! {
                let ghost previous = self@;
            }
            self = self.visible_long_flag_alias(s);
            proof! {
                assert(previous.long_flag_aliases == self@.long_flag_aliases.take(previous.long_flag_aliases.len() as int));
            }
        }
        self
    }
}

#[verus_verify]
impl Command {
    /// Set the placement of this subcommand within the help.
    ///
    /// Subcommands with a lower value will be displayed first in the help message.
    /// Those with the same display order will be sorted.
    ///
    /// `Command`s are automatically assigned a display order based on the order they are added to
    /// their parent [`Command`].
    /// Overriding this is helpful when the order commands are added in isn't the same as the
    /// display order, whether in one-off cases or to automatically sort commands.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # #[cfg(feature = "help")] {
    /// # use clap_builder as clap;
    /// # use clap::{Command, };
    /// let m = Command::new("cust-ord")
    ///     .subcommand(Command::new("beta")
    ///         .display_order(0)  // Sort
    ///         .about("Some help and text"))
    ///     .subcommand(Command::new("alpha")
    ///         .display_order(0)  // Sort
    ///         .about("I should be first!"))
    ///     .get_matches_from(vec![
    ///         "cust-ord", "--help"
    ///     ]);
    /// # }
    /// ```
    ///
    /// The above example displays the following help message
    ///
    /// ```text
    /// cust-ord
    ///
    /// Usage: cust-ord [OPTIONS]
    ///
    /// Commands:
    ///     alpha    I should be first!
    ///     beta     Some help and text
    ///     help     Print help for the subcommand(s)
    ///
    /// Options:
    ///     -h, --help       Print help
    ///     -V, --version    Print version
    /// ```
    #[inline]
    #[must_use]
    #[verus_spec(ret =>
        ensures
            call_ensures(
                IntoResettable::<usize>::into_resettable,
                (ord,),
                crate::builder::Resettable::spec_from_option(ret@.disp_ord),
            ),
            ret@ == (CommandView { disp_ord: ret@.disp_ord, ..self@ }),
    )]
    pub fn display_order(mut self, ord: impl IntoResettable<usize>) -> Self {
        self.disp_ord = ord.into_resettable().into_option();
        self
    }

    /// Specifies that this [`subcommand`] should be hidden from help messages
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// Command::new("myprog")
    ///     .subcommand(
    ///         Command::new("test").hide(true)
    ///     )
    /// # ;
    /// ```
    ///
    /// [`subcommand`]: crate::Command::subcommand()
    #[inline]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView { settings: CommandSettings { hidden: yes, ..self@.settings }, ..self@ }),
    )]
    pub fn hide(self, yes: bool) -> Self {
        if yes {
            self.setting(AppSettings::Hidden)
        } else {
            self.unset_setting(AppSettings::Hidden)
        }
    }

    /// If no [`subcommand`] is present at runtime, error and exit gracefully.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, error::ErrorKind};
    /// let err = Command::new("myprog")
    ///     .subcommand_required(true)
    ///     .subcommand(Command::new("test"))
    ///     .try_get_matches_from(vec![
    ///         "myprog",
    ///     ]);
    /// assert!(err.is_err());
    /// assert_eq!(err.unwrap_err().kind(), ErrorKind::MissingSubcommand);
    /// # ;
    /// ```
    ///
    /// [`subcommand`]: crate::Command::subcommand()
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView { settings: CommandSettings { subcommand_required: yes, ..self@.settings }, ..self@ }),
    )]
    pub fn subcommand_required(self, yes: bool) -> Self {
        if yes {
            self.setting(AppSettings::SubcommandRequired)
        } else {
            self.unset_setting(AppSettings::SubcommandRequired)
        }
    }

    /// Assume unexpected positional arguments are a [`subcommand`].
    ///
    /// Arguments will be stored in the `""` argument in the [`ArgMatches`]
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** Use this setting with caution,
    /// as a truly unexpected argument (i.e. one that is *NOT* an external subcommand)
    /// will **not** cause an error and instead be treated as a potential subcommand.
    /// One should check for such cases manually and inform the user appropriately.
    ///
    /// </div>
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** A built-in subcommand will be parsed as an external subcommand when escaped with
    /// `--`.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use std::ffi::OsString;
    /// # use clap::Command;
    /// // Assume there is an external subcommand named "subcmd"
    /// let m = Command::new("myprog")
    ///     .allow_external_subcommands(true)
    ///     .get_matches_from(vec![
    ///         "myprog", "subcmd", "--option", "value", "-fff", "--flag"
    ///     ]);
    ///
    /// // All trailing arguments will be stored under the subcommand's sub-matches using an empty
    /// // string argument name
    /// match m.subcommand() {
    ///     Some((external, ext_m)) => {
    ///          let ext_args: Vec<_> = ext_m.get_many::<OsString>("").unwrap().collect();
    ///          assert_eq!(external, "subcmd");
    ///          assert_eq!(ext_args, ["--option", "value", "-fff", "--flag"]);
    ///     },
    ///     _ => {},
    /// }
    /// ```
    ///
    /// [`subcommand`]: crate::Command::subcommand()
    /// [`ArgMatches`]: crate::ArgMatches
    /// [`ErrorKind::UnknownArgument`]: crate::error::ErrorKind::UnknownArgument
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView { settings: CommandSettings { allow_external_subcommands: yes, ..self@.settings }, ..self@ }),
    )]
    pub fn allow_external_subcommands(self, yes: bool) -> Self {
        if yes {
            self.setting(AppSettings::AllowExternalSubcommands)
        } else {
            self.unset_setting(AppSettings::AllowExternalSubcommands)
        }
    }

    /// Specifies how to parse external subcommand arguments.
    ///
    /// The default parser is for `OsString`.  This can be used to switch it to `String` or another
    /// type.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** Setting this requires [`Command::allow_external_subcommands`]
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # #[cfg(unix)] {
    /// # use clap_builder as clap;
    /// # use std::ffi::OsString;
    /// # use clap::Command;
    /// # use clap::value_parser;
    /// // Assume there is an external subcommand named "subcmd"
    /// let m = Command::new("myprog")
    ///     .allow_external_subcommands(true)
    ///     .get_matches_from(vec![
    ///         "myprog", "subcmd", "--option", "value", "-fff", "--flag"
    ///     ]);
    ///
    /// // All trailing arguments will be stored under the subcommand's sub-matches using an empty
    /// // string argument name
    /// match m.subcommand() {
    ///     Some((external, ext_m)) => {
    ///          let ext_args: Vec<_> = ext_m.get_many::<OsString>("").unwrap().collect();
    ///          assert_eq!(external, "subcmd");
    ///          assert_eq!(ext_args, ["--option", "value", "-fff", "--flag"]);
    ///     },
    ///     _ => {},
    /// }
    /// # }
    /// ```
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// # use clap::value_parser;
    /// // Assume there is an external subcommand named "subcmd"
    /// let m = Command::new("myprog")
    ///     .external_subcommand_value_parser(value_parser!(String))
    ///     .get_matches_from(vec![
    ///         "myprog", "subcmd", "--option", "value", "-fff", "--flag"
    ///     ]);
    ///
    /// // All trailing arguments will be stored under the subcommand's sub-matches using an empty
    /// // string argument name
    /// match m.subcommand() {
    ///     Some((external, ext_m)) => {
    ///          let ext_args: Vec<_> = ext_m.get_many::<String>("").unwrap().collect();
    ///          assert_eq!(external, "subcmd");
    ///          assert_eq!(ext_args, ["--option", "value", "-fff", "--flag"]);
    ///     },
    ///     _ => {},
    /// }
    /// ```
    ///
    /// [`subcommands`]: crate::Command::subcommand()
    #[verus_spec(ret =>
        ensures
            call_ensures(
                IntoResettable::<super::ValueParser>::into_resettable,
                (parser,),
                crate::builder::Resettable::spec_from_option(ret@.external_value_parser),
            ),
            ret@ == (CommandView { external_value_parser: ret@.external_value_parser, ..self@ }),
    )]
    pub fn external_subcommand_value_parser(
        mut self,
        parser: impl IntoResettable<super::ValueParser>,
    ) -> Self {
        self.external_value_parser = parser.into_resettable().into_option();
        self
    }

    /// Specifies that use of an argument prevents the use of [`subcommands`].
    ///
    /// By default `clap` allows arguments between subcommands such
    /// as `<cmd> [cmd_args] <subcmd> [subcmd_args] <subsubcmd> [subsubcmd_args]`.
    ///
    /// This setting disables that functionality and says that arguments can
    /// only follow the *final* subcommand. For instance using this setting
    /// makes only the following invocations possible:
    ///
    /// * `<cmd> <subcmd> <subsubcmd> [subsubcmd_args]`
    /// * `<cmd> <subcmd> [subcmd_args]`
    /// * `<cmd> [cmd_args]`
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// Command::new("myprog")
    ///     .args_conflicts_with_subcommands(true);
    /// ```
    ///
    /// [`subcommands`]: crate::Command::subcommand()
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView { settings: CommandSettings { args_negate_subcommands: yes, ..self@.settings }, ..self@ }),
    )]
    pub fn args_conflicts_with_subcommands(self, yes: bool) -> Self {
        if yes {
            self.setting(AppSettings::ArgsNegateSubcommands)
        } else {
            self.unset_setting(AppSettings::ArgsNegateSubcommands)
        }
    }

    /// Prevent subcommands from being consumed as an arguments value.
    ///
    /// By default, if an option taking multiple values is followed by a subcommand, the
    /// subcommand will be parsed as another value.
    ///
    /// ```text
    /// cmd --foo val1 val2 subcommand
    ///           --------- ----------
    ///             values   another value
    /// ```
    ///
    /// This setting instructs the parser to stop when encountering a subcommand instead of
    /// greedily consuming arguments.
    ///
    /// ```text
    /// cmd --foo val1 val2 subcommand
    ///           --------- ----------
    ///             values   subcommand
    /// ```
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgAction};
    /// let cmd = Command::new("cmd").subcommand(Command::new("sub")).arg(
    ///     Arg::new("arg")
    ///         .long("arg")
    ///         .num_args(1..)
    ///         .action(ArgAction::Set),
    /// );
    ///
    /// let matches = cmd
    ///     .clone()
    ///     .try_get_matches_from(&["cmd", "--arg", "1", "2", "3", "sub"])
    ///     .unwrap();
    /// assert_eq!(
    ///     matches.get_many::<String>("arg").unwrap().collect::<Vec<_>>(),
    ///     &["1", "2", "3", "sub"]
    /// );
    /// assert!(matches.subcommand_matches("sub").is_none());
    ///
    /// let matches = cmd
    ///     .subcommand_precedence_over_arg(true)
    ///     .try_get_matches_from(&["cmd", "--arg", "1", "2", "3", "sub"])
    ///     .unwrap();
    /// assert_eq!(
    ///     matches.get_many::<String>("arg").unwrap().collect::<Vec<_>>(),
    ///     &["1", "2", "3"]
    /// );
    /// assert!(matches.subcommand_matches("sub").is_some());
    /// ```
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView { settings: CommandSettings { subcommand_precedence_over_arg: yes, ..self@.settings }, ..self@ }),
    )]
    pub fn subcommand_precedence_over_arg(self, yes: bool) -> Self {
        if yes {
            self.setting(AppSettings::SubcommandPrecedenceOverArg)
        } else {
            self.unset_setting(AppSettings::SubcommandPrecedenceOverArg)
        }
    }

    /// Allows [`subcommands`] to override all requirements of the parent command.
    ///
    /// For example, if you had a subcommand or top level application with a required argument
    /// that is only required as long as there is no subcommand present,
    /// using this setting would allow you to set those arguments to [`Arg::required(true)`]
    /// and yet receive no error so long as the user uses a valid subcommand instead.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This defaults to false (using subcommand does *not* negate requirements)
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// This first example shows that it is an error to not use a required argument
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, error::ErrorKind};
    /// let err = Command::new("myprog")
    ///     .subcommand_negates_reqs(true)
    ///     .arg(Arg::new("opt").required(true))
    ///     .subcommand(Command::new("test"))
    ///     .try_get_matches_from(vec![
    ///         "myprog"
    ///     ]);
    /// assert!(err.is_err());
    /// assert_eq!(err.unwrap_err().kind(), ErrorKind::MissingRequiredArgument);
    /// # ;
    /// ```
    ///
    /// This next example shows that it is no longer error to not use a required argument if a
    /// valid subcommand is used.
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, error::ErrorKind};
    /// let noerr = Command::new("myprog")
    ///     .subcommand_negates_reqs(true)
    ///     .arg(Arg::new("opt").required(true))
    ///     .subcommand(Command::new("test"))
    ///     .try_get_matches_from(vec![
    ///         "myprog", "test"
    ///     ]);
    /// assert!(noerr.is_ok());
    /// # ;
    /// ```
    ///
    /// [`Arg::required(true)`]: crate::Arg::required()
    /// [`subcommands`]: crate::Command::subcommand()
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView { settings: CommandSettings { subcommands_negate_reqs: yes, ..self@.settings }, ..self@ }),
    )]
    pub fn subcommand_negates_reqs(self, yes: bool) -> Self {
        if yes {
            self.setting(AppSettings::SubcommandsNegateReqs)
        } else {
            self.unset_setting(AppSettings::SubcommandsNegateReqs)
        }
    }

    /// Multiple-personality program dispatched on the binary name (`argv[0]`)
    ///
    /// A "multicall" executable is a single executable
    /// that contains a variety of applets,
    /// and decides which applet to run based on the name of the file.
    /// The executable can be called from different names by creating hard links
    /// or symbolic links to it.
    ///
    /// This is desirable for:
    /// - Easy distribution, a single binary that can install hardlinks to access the different
    ///   personalities.
    /// - Minimal binary size by sharing common code (e.g. standard library, clap)
    /// - Custom shells or REPLs where there isn't a single top-level command
    ///
    /// Setting `multicall` will cause
    /// - `argv[0]` to be stripped to the base name and parsed as the first argument, as if
    ///   [`Command::no_binary_name`][Command::no_binary_name] was set.
    /// - Help and errors to report subcommands as if they were the top-level command
    ///
    /// When the subcommand is not present, there are several strategies you may employ, depending
    /// on your needs:
    /// - Let the error percolate up normally
    /// - Print a specialized error message using the
    ///   [`Error::context`][crate::Error::context]
    /// - Print the [help][Command::write_help] but this might be ambiguous
    /// - Disable `multicall` and re-parse it
    /// - Disable `multicall` and re-parse it with a specific subcommand
    ///
    /// When detecting the error condition, the [`ErrorKind`] isn't sufficient as a sub-subcommand
    /// might report the same error.  Enable
    /// [`allow_external_subcommands`][Command::allow_external_subcommands] if you want to specifically
    /// get the unrecognized binary name.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** Multicall can't be used with [`no_binary_name`] since they interpret
    /// the command name in incompatible ways.
    ///
    /// </div>
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** The multicall command cannot have arguments.
    ///
    /// </div>
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** Applets are slightly semantically different from subcommands,
    /// so it's recommended to use [`Command::subcommand_help_heading`] and
    /// [`Command::subcommand_value_name`] to change the descriptive text as above.
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// `hostname` is an example of a multicall executable.
    /// Both `hostname` and `dnsdomainname` are provided by the same executable
    /// and which behaviour to use is based on the executable file name.
    ///
    /// This is desirable when the executable has a primary purpose
    /// but there is related functionality that would be convenient to provide
    /// and implement it to be in the same executable.
    ///
    /// The name of the cmd is essentially unused
    /// and may be the same as the name of a subcommand.
    ///
    /// The names of the immediate subcommands of the Command
    /// are matched against the basename of the first argument,
    /// which is conventionally the path of the executable.
    ///
    /// This does not allow the subcommand to be passed as the first non-path argument.
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, error::ErrorKind};
    /// let mut cmd = Command::new("hostname")
    ///     .multicall(true)
    ///     .subcommand(Command::new("hostname"))
    ///     .subcommand(Command::new("dnsdomainname"));
    /// let m = cmd.try_get_matches_from_mut(&["/usr/bin/hostname", "dnsdomainname"]);
    /// assert!(m.is_err());
    /// assert_eq!(m.unwrap_err().kind(), ErrorKind::UnknownArgument);
    /// let m = cmd.get_matches_from(&["/usr/bin/dnsdomainname"]);
    /// assert_eq!(m.subcommand_name(), Some("dnsdomainname"));
    /// ```
    ///
    /// Busybox is another common example of a multicall executable
    /// with a subcommmand for each applet that can be run directly,
    /// e.g. with the `cat` applet being run by running `busybox cat`,
    /// or with `cat` as a link to the `busybox` binary.
    ///
    /// This is desirable when the launcher program has additional options
    /// or it is useful to run the applet without installing a symlink
    /// e.g. to test the applet without installing it
    /// or there may already be a command of that name installed.
    ///
    /// To make an applet usable as both a multicall link and a subcommand
    /// the subcommands must be defined both in the top-level Command
    /// and as subcommands of the "main" applet.
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// fn applet_commands() -> [Command; 2] {
    ///     [Command::new("true"), Command::new("false")]
    /// }
    /// let mut cmd = Command::new("busybox")
    ///     .multicall(true)
    ///     .subcommand(
    ///         Command::new("busybox")
    ///             .subcommand_value_name("APPLET")
    ///             .subcommand_help_heading("APPLETS")
    ///             .subcommands(applet_commands()),
    ///     )
    ///     .subcommands(applet_commands());
    /// // When called from the executable's canonical name
    /// // its applets can be matched as subcommands.
    /// let m = cmd.try_get_matches_from_mut(&["/usr/bin/busybox", "true"]).unwrap();
    /// assert_eq!(m.subcommand_name(), Some("busybox"));
    /// assert_eq!(m.subcommand().unwrap().1.subcommand_name(), Some("true"));
    /// // When called from a link named after an applet that applet is matched.
    /// let m = cmd.get_matches_from(&["/usr/bin/true"]);
    /// assert_eq!(m.subcommand_name(), Some("true"));
    /// ```
    ///
    /// [`no_binary_name`]: crate::Command::no_binary_name
    /// [`Command::subcommand_value_name`]: crate::Command::subcommand_value_name
    /// [`Command::subcommand_help_heading`]: crate::Command::subcommand_help_heading
    #[inline]
    #[verus_spec(ret =>
        ensures
            ret@ == (CommandView { settings: CommandSettings { multicall: yes, ..self@.settings }, ..self@ }),
    )]
    pub fn multicall(self, yes: bool) -> Self {
        if yes {
            self.setting(AppSettings::Multicall)
        } else {
            self.unset_setting(AppSettings::Multicall)
        }
    }

    /// Sets the value name used for subcommands when printing usage and help.
    ///
    /// By default, this is "COMMAND".
    ///
    /// See also [`Command::subcommand_help_heading`]
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// Command::new("myprog")
    ///     .subcommand(Command::new("sub1"))
    ///     .print_help()
    /// # ;
    /// ```
    ///
    /// will produce
    ///
    /// ```text
    /// myprog
    ///
    /// Usage: myprog [COMMAND]
    ///
    /// Commands:
    ///     help    Print this message or the help of the given subcommand(s)
    ///     sub1
    ///
    /// Options:
    ///     -h, --help       Print help
    ///     -V, --version    Print version
    /// ```
    ///
    /// but usage of `subcommand_value_name`
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// Command::new("myprog")
    ///     .subcommand(Command::new("sub1"))
    ///     .subcommand_value_name("THING")
    ///     .print_help()
    /// # ;
    /// ```
    ///
    /// will produce
    ///
    /// ```text
    /// myprog
    ///
    /// Usage: myprog [THING]
    ///
    /// Commands:
    ///     help    Print this message or the help of the given subcommand(s)
    ///     sub1
    ///
    /// Options:
    ///     -h, --help       Print help
    ///     -V, --version    Print version
    /// ```
    #[must_use]
    #[verus_spec(ret =>
        ensures
            call_ensures(
                IntoResettable::<Str>::into_resettable,
                (value_name,),
                crate::builder::Resettable::spec_from_option(ret@.subcommand_value_name),
            ),
            ret@ == (CommandView { subcommand_value_name: ret@.subcommand_value_name, ..self@ }),
    )]
    pub fn subcommand_value_name(mut self, value_name: impl IntoResettable<Str>) -> Self {
        self.subcommand_value_name = value_name.into_resettable().into_option();
        self
    }

    /// Sets the help heading used for subcommands when printing usage and help.
    ///
    /// By default, this is "Commands".
    ///
    /// See also [`Command::subcommand_value_name`]
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// Command::new("myprog")
    ///     .subcommand(Command::new("sub1"))
    ///     .print_help()
    /// # ;
    /// ```
    ///
    /// will produce
    ///
    /// ```text
    /// myprog
    ///
    /// Usage: myprog [COMMAND]
    ///
    /// Commands:
    ///     help    Print this message or the help of the given subcommand(s)
    ///     sub1
    ///
    /// Options:
    ///     -h, --help       Print help
    ///     -V, --version    Print version
    /// ```
    ///
    /// but usage of `subcommand_help_heading`
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// Command::new("myprog")
    ///     .subcommand(Command::new("sub1"))
    ///     .subcommand_help_heading("Things")
    ///     .print_help()
    /// # ;
    /// ```
    ///
    /// will produce
    ///
    /// ```text
    /// myprog
    ///
    /// Usage: myprog [COMMAND]
    ///
    /// Things:
    ///     help    Print this message or the help of the given subcommand(s)
    ///     sub1
    ///
    /// Options:
    ///     -h, --help       Print help
    ///     -V, --version    Print version
    /// ```
    #[must_use]
    #[verus_spec(ret =>
        ensures
            call_ensures(
                IntoResettable::<Str>::into_resettable,
                (heading,),
                crate::builder::Resettable::spec_from_option(ret@.subcommand_heading),
            ),
            ret@ == (CommandView { subcommand_heading: ret@.subcommand_heading, ..self@ }),
    )]
    pub fn subcommand_help_heading(mut self, heading: impl IntoResettable<Str>) -> Self {
        self.subcommand_heading = heading.into_resettable().into_option();
        self
    }
}

/// # Reflection
#[verus_verify]
impl Command {
    #[inline]
    #[cfg(feature = "usage")]
    #[verus_spec(ret =>
        ensures
            match (ret, self@.usage_name) {
                (Some(r), Some(s)) => r@ == s@,
                (None, None) => true,
                _ => false,
            },
    )]
    pub(crate) fn get_usage_name(&self) -> Option<&str> {
        self.usage_name.as_deref()
    }

    #[inline]
    #[cfg(feature = "usage")]
    #[verus_spec(ret =>
        ensures
            ret@ == match (self@.usage_name, self@.bin_name) {
                (Some(u), _) => u@,
                (None, Some(b)) => b@,
                (None, None) => self@.name.spec_as_str()@,
            },
    )]
    pub(crate) fn get_usage_name_fallback(&self) -> &str {
        self.get_usage_name()
            .unwrap_or_else(verus_exec_expr! { || -> (r: &str) ensures r@ == match self@.bin_name { Some(b) => b@, None => self@.name.spec_as_str()@ } { self.get_bin_name_fallback() } })
    }

    #[inline]
    #[cfg(not(feature = "usage"))]
    #[allow(dead_code)]
    #[verus_spec(ret =>
        ensures
            ret@ == match self@.bin_name {
                Some(b) => b@,
                None => self@.name.spec_as_str()@,
            },
    )]
    pub(crate) fn get_usage_name_fallback(&self) -> &str {
        self.get_bin_name_fallback()
    }

    /// Get the name of the binary.
    #[inline]
    #[verus_spec(ret =>
        ensures
            match (ret, self@.display_name) {
                (Some(r), Some(s)) => r@ == s@,
                (None, None) => true,
                _ => false,
            },
    )]
    pub fn get_display_name(&self) -> Option<&str> {
        self.display_name.as_deref()
    }

    /// Get the name of the binary.
    #[inline]
    #[verus_spec(ret =>
        ensures
            match (ret, self@.bin_name) {
                (Some(r), Some(s)) => r@ == s@,
                (None, None) => true,
                _ => false,
            },
    )]
    pub fn get_bin_name(&self) -> Option<&str> {
        self.bin_name.as_deref()
    }

    /// Get the name of the binary.
    #[inline]
    #[verus_spec(ret =>
        ensures
            ret@ == match self@.bin_name {
                Some(b) => b@,
                None => self@.name.spec_as_str()@,
            },
    )]
    pub(crate) fn get_bin_name_fallback(&self) -> &str {
        self.bin_name.as_deref().unwrap_or_else(verus_exec_expr! { || -> (r: &str) ensures r@ == self@.name.spec_as_str()@ { self.get_name() } })
    }

    /// Set binary name. Uses `&mut self` instead of `self`.
    #[verus_spec(
        ensures
            final(self)@.bin_name is Some,
            call_ensures(Into::<String>::into, (name,), final(self)@.bin_name->0),
            final(self)@ == (CommandView { bin_name: final(self)@.bin_name, ..old(self)@ }),
    )]
    pub fn set_bin_name(&mut self, name: impl Into<String>) {
        self.bin_name = Some(name.into());
    }

    /// Get the name of the cmd.
    #[inline]
    #[verus_spec(ret => ensures ret == self@.name.spec_as_str())]
    pub fn get_name(&self) -> &str {
        self.name.as_str()
    }

    #[inline]
    #[cfg(debug_assertions)]
    #[verus_spec(ret => ensures *ret == self@.name)]
    pub(crate) fn get_name_str(&self) -> &Str {
        &self.name
    }

    /// Get all known names of the cmd (i.e. primary name and visible aliases).
    #[verus_spec(ret =>
        ensures
            ret@ == seq![self@.name.spec_as_str()] + Command::spec_visible(self@.aliases),
    )]
    pub fn get_name_and_visible_aliases(&self) -> Vec<&str> {
        let mut names = vec![self.name.as_str()];
        let aliases = self.get_visible_aliases();
        proof_decl! { let ghost old = names@; }
        names.extend(aliases);
        proof! {
            assert(old =~= seq![self@.name.spec_as_str()]);
            crate::iter_lemmas::lemma_extend(aliases, old, names@);
        }
        names
    }

    /// Get the version of the cmd.
    #[inline]
    #[verus_spec(ret =>
        ensures
            match (ret, self@.version) {
                (Some(r), Some(s)) => r == s.spec_as_str(),
                (None, None) => true,
                _ => false,
            },
    )]
    pub fn get_version(&self) -> Option<&str> {
        self.version.as_deref()
    }

    /// Get the long version of the cmd.
    #[inline]
    #[verus_spec(ret =>
        ensures
            match (ret, self@.long_version) {
                (Some(r), Some(s)) => r == s.spec_as_str(),
                (None, None) => true,
                _ => false,
            },
    )]
    pub fn get_long_version(&self) -> Option<&str> {
        self.long_version.as_deref()
    }

    /// Get the placement within help
    #[inline]
    #[verus_spec(ret =>
        ensures
            ret == match self@.disp_ord {
                Some(o) => o,
                None => 999,
            },
    )]
    pub fn get_display_order(&self) -> usize {
        self.disp_ord.unwrap_or(999)
    }

    /// Get the authors of the cmd.
    #[inline]
    #[verus_spec(ret =>
        ensures
            match (ret, self@.author) {
                (Some(r), Some(s)) => r == s.spec_as_str(),
                (None, None) => true,
                _ => false,
            },
    )]
    pub fn get_author(&self) -> Option<&str> {
        self.author.as_deref()
    }

    /// Get the short flag of the subcommand.
    #[inline]
    #[verus_spec(ret => ensures ret == self@.short_flag)]
    pub fn get_short_flag(&self) -> Option<char> {
        self.short_flag
    }

    /// Get the long flag of the subcommand.
    #[inline]
    #[verus_spec(ret =>
        ensures
            match (ret, self@.long_flag) {
                (Some(r), Some(s)) => r == s.spec_as_str(),
                (None, None) => true,
                _ => false,
            },
    )]
    pub fn get_long_flag(&self) -> Option<&str> {
        self.long_flag.as_deref()
    }

    /// Get the help message specified via [`Command::about`].
    ///
    /// [`Command::about`]: Command::about()
    #[inline]
    #[verus_spec(ret =>
        ensures
            match (ret, self@.about) {
                (Some(r), Some(h)) => *r == h,
                (None, None) => true,
                _ => false,
            },
    )]
    pub fn get_about(&self) -> Option<&StyledStr> {
        self.about.as_ref()
    }

    /// Get the help message specified via [`Command::long_about`].
    ///
    /// [`Command::long_about`]: Command::long_about()
    #[inline]
    #[verus_spec(ret =>
        ensures
            match (ret, self@.long_about) {
                (Some(r), Some(h)) => *r == h,
                (None, None) => true,
                _ => false,
            },
    )]
    pub fn get_long_about(&self) -> Option<&StyledStr> {
        self.long_about.as_ref()
    }

    /// Get the usage message specified via [`Command::override_usage`].
    ///
    /// [`Command::override_usage`]: Command::override_usage()
    #[inline]
    #[verus_spec(ret =>
        ensures
            match (ret, self@.usage_str) {
                (Some(r), Some(h)) => *r == h,
                (None, None) => true,
                _ => false,
            },
    )]
    pub fn get_overridden_usage(&self) -> Option<&StyledStr> {
        self.usage_str.as_ref()
    }

    /// Get the custom section heading specified via [`Command::flatten_help`].
    #[inline]
    #[verus_spec(ret => ensures ret == (self@.settings.flatten_help || self@.g_settings.flatten_help))]
    pub fn is_flatten_help_set(&self) -> bool {
        self.is_set(AppSettings::FlattenHelp)
    }

    /// Get the custom section heading specified via [`Command::next_help_heading`].
    #[inline]
    #[verus_spec(ret =>
        ensures
            match (ret, self@.current_help_heading) {
                (Some(r), Some(s)) => r == s.spec_as_str(),
                (None, None) => true,
                _ => false,
            },
    )]
    pub fn get_next_help_heading(&self) -> Option<&str> {
        self.current_help_heading.as_deref()
    }

    /// Iterate through the *visible* aliases for this subcommand.
    #[inline]
    #[verus_spec(ret =>
        ensures
            IteratorSpec::obeys_prophetic_iter_laws(&ret),
            IteratorSpec::produces(&ret).len() == IteratorSpec::remaining(&ret).len(),
            crate::iter_lemmas::spec_all_produced(ret) ==> IteratorSpec::remaining(&ret)
                == Command::spec_visible(self@.aliases),
    )]
    pub fn get_visible_aliases(&self) -> impl Iterator<Item = &str> + '_ {
        let it = self.aliases.iter();
        let vis = verus_exec_expr! {
            |e: &&(Str, bool)| -> (b: bool)
                ensures b == e.1
            { let (_, vis) = e; *vis }
        };
        let kept = it.filter(vis);
        let ret = kept.map(verus_exec_expr! {
            |a| -> (n: &str)
                ensures n == a.0.spec_as_str()
            { a.0.as_str() }
        });
        proof! {
            let ghost p = |e: (Str, bool)| e.1;
            let ghost g = |e: (Str, bool)| e.0.spec_as_str();
            crate::iter_lemmas::lemma_filter(it, vis, kept, |e: &(Str, bool)| p(*e));
            crate::iter_lemmas::lemma_map(kept, vstd::std_specs::iter::map_fun(ret), ret);
            if crate::iter_lemmas::spec_all_produced(ret) {
                assert forall|k: int| 0 <= k < IteratorSpec::produces(&kept).len() implies
                    #[trigger] IteratorSpec::produces(&kept)[k] by {
                    assert(IteratorSpec::produces(&ret)[k]);
                }
                crate::iter_lemmas::lemma_filter_map_refs(self@.aliases, IteratorSpec::remaining(&it), p, g);
                assert(IteratorSpec::remaining(&ret) =~= IteratorSpec::remaining(&kept).map_values(|e: &(Str, bool)| g(*e)));
            }
        }
        ret
    }

    /// Iterate through the *visible* short aliases for this subcommand.
    #[inline]
    pub fn get_visible_short_flag_aliases(&self) -> impl Iterator<Item = char> + '_ {
        self.short_flag_aliases
            .iter()
            .filter(|(_, vis)| *vis)
            .map(|a| a.0)
    }

    /// Iterate through the *visible* long aliases for this subcommand.
    #[inline]
    pub fn get_visible_long_flag_aliases(&self) -> impl Iterator<Item = &str> + '_ {
        self.long_flag_aliases
            .iter()
            .filter(|(_, vis)| *vis)
            .map(|a| a.0.as_str())
    }
}

#[verus_verify]
impl Command {
    /// Iterate through the set of *all* the aliases for this subcommand, both visible and hidden.
    #[inline]
    #[verus_spec(ret =>
        ensures
            IteratorSpec::obeys_prophetic_iter_laws(&ret),
            IteratorSpec::remaining(&ret).len() == self@.aliases.len(),
            IteratorSpec::produces(&ret).len() == self@.aliases.len(),
            forall|i: int|
                #![trigger IteratorSpec::remaining(&ret)[i]]
                #![trigger IteratorSpec::produces(&ret)[i]]
                0 <= i < self@.aliases.len() && IteratorSpec::produces(&ret)[i]
                    ==> IteratorSpec::remaining(&ret)[i] == self@.aliases[i].0.spec_as_str(),
    )]
    pub fn get_all_aliases(&self) -> impl Iterator<Item = &str> + '_ {
        let it = self.aliases.iter();
        let ret = it.map(verus_exec_expr! { |a| -> (n: &str) ensures n == a.0.spec_as_str() { a.0.as_str() } });
        proof! {
            crate::iter_lemmas::lemma_map(it, vstd::std_specs::iter::map_fun(ret), ret);
        }
        ret
    }
}

#[verus_verify]
impl Command {
    /// Iterate through the set of *all* the short aliases for this subcommand, both visible and hidden.
    #[inline]
    #[verus_spec(ret =>
        ensures
            IteratorSpec::obeys_prophetic_iter_laws(&ret),
            IteratorSpec::remaining(&ret).len() == self@.short_flag_aliases.len(),
            IteratorSpec::produces(&ret).len() == self@.short_flag_aliases.len(),
            forall|i: int|
                #![trigger IteratorSpec::remaining(&ret)[i]]
                #![trigger IteratorSpec::produces(&ret)[i]]
                0 <= i < self@.short_flag_aliases.len() && IteratorSpec::produces(&ret)[i]
                    ==> IteratorSpec::remaining(&ret)[i] == self@.short_flag_aliases[i].0,
    )]
    pub fn get_all_short_flag_aliases(&self) -> impl Iterator<Item = char> + '_ {
        let it = self.short_flag_aliases.iter();
        let ret = it.map(verus_exec_expr! { |a| -> (n: char) ensures n == a.0 { a.0 } });
        proof! {
            crate::iter_lemmas::lemma_map(it, vstd::std_specs::iter::map_fun(ret), ret);
        }
        ret
    }

    /// Iterate through the set of *all* the long aliases for this subcommand, both visible and hidden.
    #[inline]
    #[verus_spec(ret =>
        ensures
            IteratorSpec::obeys_prophetic_iter_laws(&ret),
            IteratorSpec::remaining(&ret).len() == self@.long_flag_aliases.len(),
            IteratorSpec::produces(&ret).len() == self@.long_flag_aliases.len(),
            forall|i: int|
                #![trigger IteratorSpec::remaining(&ret)[i]]
                #![trigger IteratorSpec::produces(&ret)[i]]
                0 <= i < self@.long_flag_aliases.len() && IteratorSpec::produces(&ret)[i]
                    ==> IteratorSpec::remaining(&ret)[i] == self@.long_flag_aliases[i].0.spec_as_str(),
    )]
    pub fn get_all_long_flag_aliases(&self) -> impl Iterator<Item = &str> + '_ {
        let it = self.long_flag_aliases.iter();
        let ret = it.map(verus_exec_expr! { |a| -> (n: &str) ensures n == a.0.spec_as_str() { a.0.as_str() } });
        proof! {
            crate::iter_lemmas::lemma_map(it, vstd::std_specs::iter::map_fun(ret), ret);
        }
        ret
    }

    /// Iterate through the *hidden* aliases for this subcommand.
    #[inline]
    pub fn get_aliases(&self) -> impl Iterator<Item = &str> + '_ {
        self.aliases
            .iter()
            .filter(|(_, vis)| !*vis)
            .map(|a| a.0.as_str())
    }

    #[inline]
    #[verus_spec(ret =>
        ensures
            ret == (self.spec_settings().spec_is_set(s) || self.spec_g_settings().spec_is_set(s)),
    )]
    pub(crate) fn is_set(&self, s: AppSettings) -> bool {
        self.settings.is_set(s) || self.g_settings.is_set(s)
    }

    /// Should we color the output?
    #[verus_spec(ret =>
        ensures
            ret == if cfg!(feature = "color") {
                if self@.settings.color_never || self@.g_settings.color_never {
                    ColorChoice::Never
                } else if self@.settings.color_always || self@.g_settings.color_always {
                    ColorChoice::Always
                } else {
                    ColorChoice::Auto
                }
            } else {
                ColorChoice::Never
            },
    )]
    pub fn get_color(&self) -> ColorChoice {
        debug!("Command::color: Color setting...");

        if cfg!(feature = "color") {
            if self.is_set(AppSettings::ColorNever) {
                debug!("Never");
                ColorChoice::Never
            } else if self.is_set(AppSettings::ColorAlways) {
                debug!("Always");
                ColorChoice::Always
            } else {
                debug!("Auto");
                ColorChoice::Auto
            }
        } else {
            ColorChoice::Never
        }
    }
}

#[verus_verify]
impl Command {
    /// Return the current `Styles` for the `Command`
    #[inline]
    #[verus_spec(ret =>
        ensures
            self@.hidden.spec_styles() matches Some(s) ==> *ret == s,
            self@.hidden.spec_styles() is None ==> ret@ == Styles::spec_styled(),
    )]
    pub fn get_styles(&self) -> &Styles {
        self.app_ext.get().unwrap_or_default()
    }
}

#[verus_verify]
impl Command {
    /// Iterate through the set of subcommands, getting a reference to each.
    #[inline]
    #[verus_spec(ret =>
        ensures
            IteratorSpec::obeys_prophetic_iter_laws(&ret),
            IteratorSpec::produces(&ret).len() == IteratorSpec::remaining(&ret).len(),
            IteratorSpec::remaining(&ret) == self@.subcommands.as_ref(),
            IteratorSpec::decrease(&ret) is Some,
    )]
    pub fn get_subcommands(&self) -> impl Iterator<Item = &Self> {
        self.subcommands.iter()
    }

    /// Iterate through the set of subcommands, getting a mutable reference to each.
    #[inline]
    #[verus_spec(ret =>
        ensures
            IteratorSpec::obeys_prophetic_iter_laws(&ret),
            IteratorSpec::decrease(&ret) is Some,
            IteratorSpec::produces(&ret).len() == IteratorSpec::remaining(&ret).len(),
            IteratorSpec::remaining(&ret).len() == old(self)@.subcommands.len(),
            forall|i: int| 0 <= i < old(self)@.subcommands.len() ==>
                *(#[trigger] IteratorSpec::remaining(&ret)[i]) == old(self)@.subcommands[i],
    )]
    pub fn get_subcommands_mut(&mut self) -> impl Iterator<Item = &mut Self> {
        self.subcommands.iter_mut()
    }

    /// Returns `true` if this `Command` has subcommands.
    #[inline]
    #[verus_spec(ret => ensures ret == (self@.subcommands.len() > 0))]
    pub fn has_subcommands(&self) -> bool {
        !self.subcommands.is_empty()
    }

    /// Returns the help heading for listing subcommands.
    #[inline]
    #[verus_spec(ret =>
        ensures
            match (ret, self@.subcommand_heading) {
                (Some(r), Some(s)) => r == s.spec_as_str(),
                (None, None) => true,
                _ => false,
            },
    )]
    pub fn get_subcommand_help_heading(&self) -> Option<&str> {
        self.subcommand_heading.as_deref()
    }

    /// Returns the subcommand value name.
    #[inline]
    #[verus_spec(ret =>
        ensures
            match (ret, self@.subcommand_value_name) {
                (Some(r), Some(s)) => r == s.spec_as_str(),
                (None, None) => true,
                _ => false,
            },
    )]
    pub fn get_subcommand_value_name(&self) -> Option<&str> {
        self.subcommand_value_name.as_deref()
    }

    /// Returns the help heading for listing subcommands.
    #[inline]
    #[verus_spec(ret =>
        ensures
            match (ret, self@.before_help) {
                (Some(r), Some(h)) => *r == h,
                (None, None) => true,
                _ => false,
            },
    )]
    pub fn get_before_help(&self) -> Option<&StyledStr> {
        self.before_help.as_ref()
    }

    /// Returns the help heading for listing subcommands.
    #[inline]
    #[verus_spec(ret =>
        ensures
            match (ret, self@.before_long_help) {
                (Some(r), Some(h)) => *r == h,
                (None, None) => true,
                _ => false,
            },
    )]
    pub fn get_before_long_help(&self) -> Option<&StyledStr> {
        self.before_long_help.as_ref()
    }

    /// Returns the help heading for listing subcommands.
    #[inline]
    #[verus_spec(ret =>
        ensures
            match (ret, self@.after_help) {
                (Some(r), Some(h)) => *r == h,
                (None, None) => true,
                _ => false,
            },
    )]
    pub fn get_after_help(&self) -> Option<&StyledStr> {
        self.after_help.as_ref()
    }

    /// Returns the help heading for listing subcommands.
    #[inline]
    #[verus_spec(ret =>
        ensures
            match (ret, self@.after_long_help) {
                (Some(r), Some(h)) => *r == h,
                (None, None) => true,
                _ => false,
            },
    )]
    pub fn get_after_long_help(&self) -> Option<&StyledStr> {
        self.after_long_help.as_ref()
    }
}

#[verus_verify]
impl Command {
    /// Find subcommand such that its name or one of aliases equals `name`.
    ///
    /// This does not recurse through subcommands of subcommands.
    #[inline]
    #[verus_spec(ret =>
        ensures
            exists|n: &std::ffi::OsStr| #[trigger] call_ensures(AsRef::<std::ffi::OsStr>::as_ref, (&name,), n) && match ret {
                // the first subcommand with that name or alias
                Some(r) => exists|i: int| {
                    &&& 0 <= i < self@.subcommands.len()
                    &&& #[trigger] self@.subcommands[i] == *r
                    &&& Command::spec_aliases_to(r@, n)
                    &&& forall|j: int| 0 <= j < i ==> !Command::spec_aliases_to((#[trigger] self@.subcommands[j])@, n)
                },
                None => forall|j: int| 0 <= j < self@.subcommands.len() ==> !Command::spec_aliases_to((#[trigger] self@.subcommands[j])@, n),
            },
    )]
    pub fn find_subcommand(&self, name: impl AsRef<std::ffi::OsStr>) -> Option<&Self> {
        let name = name.as_ref();
        let mut it = self.get_subcommands();
        proof_decl! {
            let ghost all = it;
        }
        let ret = it.find(verus_exec_expr! { |s: &&Self| -> (r: bool) ensures r == Command::spec_aliases_to(s@, name) { s.aliases_to(name) } });
        proof! {
            if ret is Some {
                let i = IteratorSpec::remaining(&all).len() - IteratorSpec::remaining(&it).len() - 1;
                assert(*IteratorSpec::remaining(&all)[i] == self@.subcommands[i]);
                assert forall|j: int| 0 <= j < i implies !Command::spec_aliases_to((#[trigger] self@.subcommands[j])@, name) by {
                    assert(*IteratorSpec::remaining(&all)[j] == self@.subcommands[j]);
                }
            } else {
                assert forall|j: int| 0 <= j < self@.subcommands.len() implies !Command::spec_aliases_to((#[trigger] self@.subcommands[j])@, name) by {
                    assert(*IteratorSpec::remaining(&all)[j] == self@.subcommands[j]);
                }
            }
        }
        ret
    }
}

#[verus_verify]
impl Command {
    /// Find subcommand such that its name or one of aliases equals `name`, returning
    /// a mutable reference to the subcommand.
    ///
    /// This does not recurse through subcommands of subcommands.
    #[inline]
    #[verus_spec(ret =>
        ensures
            exists|n: &std::ffi::OsStr| #[trigger] call_ensures(AsRef::<std::ffi::OsStr>::as_ref, (&name,), n) && match ret {
                // the first subcommand with that name or alias
                Some(sc) => exists|i: int| 0 <= i < old(self)@.subcommands.len()
                    && *sc == #[trigger] old(self)@.subcommands[i]
                    && Command::spec_aliases_to(old(self)@.subcommands[i]@, n)
                    && forall|j: int| 0 <= j < i ==> !Command::spec_aliases_to((#[trigger] old(self)@.subcommands[j])@, n),
                None => forall|j: int| 0 <= j < old(self)@.subcommands.len() ==>
                    !Command::spec_aliases_to((#[trigger] old(self)@.subcommands[j])@, n),
            },
    )]
    pub fn find_subcommand_mut(&mut self, name: impl AsRef<std::ffi::OsStr>) -> Option<&mut Self> {
        let name = name.as_ref();
        proof_decl! {
            let ghost subcommands = self@.subcommands;
        }
        let mut it = self.get_subcommands_mut();
        proof_decl! {
            let ghost all = it;
        }
        let ret = it.find(verus_exec_expr! {
            |s: &&mut Self| -> (r: bool) ensures r == Command::spec_aliases_to((*old(*s))@, name) { s.aliases_to(name) }
        });
        proof! {
            let n = IteratorSpec::remaining(&all).len() - IteratorSpec::remaining(&it).len();
            let missed = if ret is Some { n - 1 } else { n };
            assert forall|j: int| 0 <= j < missed implies !Command::spec_aliases_to((#[trigger] subcommands[j])@, name) by {
                let r = &IteratorSpec::remaining(&all)[j];
                assert(**r == subcommands[j]);
            }
            if ret is Some {
                assert(*IteratorSpec::remaining(&all)[n - 1] == subcommands[n - 1]);
                assert(Command::spec_aliases_to(subcommands[n - 1]@, name));
            }
        }
        ret
    }
}

#[verus_verify]
impl Command {
    /// Iterate through the set of groups.
    #[inline]
    #[verus_spec(ret =>
        ensures
            IteratorSpec::obeys_prophetic_iter_laws(&ret),
            IteratorSpec::produces(&ret).len() == IteratorSpec::remaining(&ret).len(),
            IteratorSpec::remaining(&ret) == self@.groups.as_ref(),
            IteratorSpec::decrease(&ret) is Some,
    )]
    pub fn get_groups(&self) -> impl Iterator<Item = &ArgGroup> {
        self.groups.iter()
    }

    /// Iterate through the set of arguments.
    #[inline]
    #[verus_spec(ret =>
        ensures
            IteratorSpec::obeys_prophetic_iter_laws(&ret),
            IteratorSpec::produces(&ret).len() == IteratorSpec::remaining(&ret).len(),
            IteratorSpec::remaining(&ret) == self@.args.as_ref(),
            IteratorSpec::decrease(&ret) is Some,
    )]
    pub fn get_arguments(&self) -> impl Iterator<Item = &Arg> {
        self.args.args()
    }
}

#[verus_verify]
impl Command {
    /// Iterate through the *positionals* arguments.
    #[inline]
    #[verus_spec(ret =>
        ensures
            IteratorSpec::obeys_prophetic_iter_laws(&ret),
            IteratorSpec::produces(&ret).len() == IteratorSpec::remaining(&ret).len(),
            // each argument that is not a flag, in order
            crate::iter_lemmas::spec_all_produced(ret) ==>
                IteratorSpec::remaining(&ret) == self@.args.as_ref().filter(|a: &Arg| a@.long is None && a@.short is None),
            forall|i: int| 0 <= i < IteratorSpec::remaining(&ret).len() && IteratorSpec::produces(&ret)[i] ==>
                self@.args.contains(*#[trigger] IteratorSpec::remaining(&ret)[i])
                && IteratorSpec::remaining(&ret)[i]@.long is None && IteratorSpec::remaining(&ret)[i]@.short is None,
    )]
    pub fn get_positionals(&self) -> impl Iterator<Item = &Arg> {
        let it = self.get_arguments();
        let ret = it.filter(verus_exec_expr! { |a: &&Arg| -> (r: bool) ensures r == (a@.long is None && a@.short is None) { a.is_positional() } });
        proof! {
            crate::iter_lemmas::lemma_filter(it, vstd::std_specs::iter::filter_fun(ret), ret, |a: &Arg| a@.long is None && a@.short is None);
        }
        ret
    }
}

#[verus_verify]
impl Command {
    /// Iterate through the *options*.
    #[verus_spec(ret =>
        ensures
            IteratorSpec::obeys_prophetic_iter_laws(&ret),
            IteratorSpec::produces(&ret).len() == IteratorSpec::remaining(&ret).len(),
            // each flag that takes values, in order
            crate::iter_lemmas::spec_all_produced(ret) ==>
                IteratorSpec::remaining(&ret) == self@.args.as_ref().filter(|a: &Arg| Command::spec_is_opt(a@)),
            forall|i: int| 0 <= i < IteratorSpec::remaining(&ret).len() && IteratorSpec::produces(&ret)[i] ==>
                self@.args.contains(*#[trigger] IteratorSpec::remaining(&ret)[i])
                && Command::spec_is_opt(IteratorSpec::remaining(&ret)[i]@),
    )]
    pub fn get_opts(&self) -> impl Iterator<Item = &Arg> {
        let it = self.get_arguments();
        let ret = it.filter(verus_exec_expr! { |a: &&Arg| -> (r: bool) ensures r == Command::spec_is_opt(a@) { a.is_takes_value_set() && !a.is_positional() } });
        proof! {
            crate::iter_lemmas::lemma_filter(it, vstd::std_specs::iter::filter_fun(ret), ret, |a: &Arg| Command::spec_is_opt(a@));
        }
        ret
    }
}

impl Command {
    /// Get a list of all arguments the given argument conflicts with.
    ///
    /// If the provided argument is declared as global, the conflicts will be determined
    /// based on the propagation rules of global arguments.
    ///
    /// ### Panics
    ///
    /// If the given arg contains a conflict with an argument that is unknown to
    /// this `Command`.
    pub fn get_arg_conflicts_with(&self, arg: &Arg) -> Vec<&Arg> // FIXME: This could probably have been an iterator
    {
        if arg.is_global_set() {
            self.get_global_arg_conflicts_with(arg)
        } else {
            let mut result = Vec::new();
            for id in arg.conflicts.iter() {
                if let Some(arg) = self.find(id) {
                    result.push(arg);
                } else if let Some(group) = self.find_group(id) {
                    result.extend(
                        self.unroll_args_in_group(&group.id)
                            .iter()
                            .map(|id| self.find(id).expect(INTERNAL_ERROR_MSG)),
                    );
                } else {
                    panic!(
                        "Command::get_arg_conflicts_with: The passed arg conflicts with an arg unknown to the cmd"
                    );
                }
            }
            result
        }
    }

    /// Get a unique list of all arguments of all commands and continuous subcommands the given argument conflicts with.
    ///
    /// This behavior follows the propagation rules of global arguments.
    /// It is useful for finding conflicts for arguments declared as global.
    ///
    /// ### Panics
    ///
    /// If the given arg contains a conflict with an argument that is unknown to
    /// this `Command`.
    fn get_global_arg_conflicts_with(&self, arg: &Arg) -> Vec<&Arg> // FIXME: This could probably have been an iterator
    {
        arg.conflicts
            .iter()
            .map(|id| {
                self.args
                    .args()
                    .chain(
                        self.get_subcommands_containing(arg)
                            .iter()
                            .flat_map(|x| x.args.args()),
                    )
                    .find(|arg| arg.get_id() == id)
                    .expect(
                        "Command::get_arg_conflicts_with: \
                    The passed arg conflicts with an arg unknown to the cmd",
                    )
            })
            .collect()
    }

    /// Get a list of subcommands which contain the provided Argument
    ///
    /// This command will only include subcommands in its list for which the subcommands
    /// parent also contains the Argument.
    ///
    /// This search follows the propagation rules of global arguments.
    /// It is useful to finding subcommands, that have inherited a global argument.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** In this case only `Sucommand_1` will be included
    /// ```text
    ///   Subcommand_1 (contains Arg)
    ///     Subcommand_1.1 (doesn't contain Arg)
    ///       Subcommand_1.1.1 (contains Arg)
    /// ```
    ///
    /// </div>
    fn get_subcommands_containing(&self, arg: &Arg) -> Vec<&Self> {
        let mut vec = Vec::new();
        for sub in &self.subcommands {
            if sub.args.args().any(|ar| ar.get_id() == arg.get_id()) {
                vec.push(sub);
                vec.append(&mut sub.get_subcommands_containing(arg));
            }
        }
        vec
    }
}

#[verus_verify]
impl Command {
    /// Report whether [`Command::no_binary_name`] is set
    #[verus_spec(ret => ensures ret == (self@.settings.no_binary_name || self@.g_settings.no_binary_name))]
    pub fn is_no_binary_name_set(&self) -> bool {
        self.is_set(AppSettings::NoBinaryName)
    }

    /// Report whether [`Command::ignore_errors`] is set
    #[verus_spec(ret => ensures ret == (self@.settings.ignore_errors || self@.g_settings.ignore_errors))]
    pub(crate) fn is_ignore_errors_set(&self) -> bool {
        self.is_set(AppSettings::IgnoreErrors)
    }

    /// Report whether [`Command::dont_delimit_trailing_values`] is set
    #[verus_spec(ret => ensures ret == (self@.settings.dont_delimit_trailing_values || self@.g_settings.dont_delimit_trailing_values))]
    pub fn is_dont_delimit_trailing_values_set(&self) -> bool {
        self.is_set(AppSettings::DontDelimitTrailingValues)
    }

    /// Report whether [`Command::disable_version_flag`] is set
    #[verus_spec(ret =>
        ensures
            ret == (self@.settings.disable_version_flag || self@.g_settings.disable_version_flag
                || (self@.version is None && self@.long_version is None)),
    )]
    pub fn is_disable_version_flag_set(&self) -> bool {
        self.is_set(AppSettings::DisableVersionFlag)
            || (self.version.is_none() && self.long_version.is_none())
    }

    /// Report whether [`Command::propagate_version`] is set
    #[verus_spec(ret => ensures ret == (self@.settings.propagate_version || self@.g_settings.propagate_version))]
    pub fn is_propagate_version_set(&self) -> bool {
        self.is_set(AppSettings::PropagateVersion)
    }

    /// Report whether [`Command::next_line_help`] is set
    #[verus_spec(ret => ensures ret == (self@.settings.next_line_help || self@.g_settings.next_line_help))]
    pub fn is_next_line_help_set(&self) -> bool {
        self.is_set(AppSettings::NextLineHelp)
    }

    /// Report whether [`Command::disable_help_flag`] is set
    #[verus_spec(ret => ensures ret == (self@.settings.disable_help_flag || self@.g_settings.disable_help_flag))]
    pub fn is_disable_help_flag_set(&self) -> bool {
        self.is_set(AppSettings::DisableHelpFlag)
    }

    /// Report whether [`Command::disable_help_subcommand`] is set
    #[verus_spec(ret => ensures ret == (self@.settings.disable_help_subcommand || self@.g_settings.disable_help_subcommand))]
    pub fn is_disable_help_subcommand_set(&self) -> bool {
        self.is_set(AppSettings::DisableHelpSubcommand)
    }

    /// Report whether [`Command::disable_colored_help`] is set
    #[verus_spec(ret => ensures ret == (self@.settings.disable_colored_help || self@.g_settings.disable_colored_help))]
    pub fn is_disable_colored_help_set(&self) -> bool {
        self.is_set(AppSettings::DisableColoredHelp)
    }

    /// Report whether [`Command::help_expected`] is set
    #[cfg(debug_assertions)]
    #[verus_spec(ret => ensures ret == (self@.settings.help_expected || self@.g_settings.help_expected))]
    pub(crate) fn is_help_expected_set(&self) -> bool {
        self.is_set(AppSettings::HelpExpected)
    }

    #[doc(hidden)]
    #[cfg_attr(
        feature = "deprecated",
        deprecated(since = "4.0.0", note = "This is now the default")
    )]
    #[verus_spec(ret => ensures ret)]
    pub fn is_dont_collapse_args_in_usage_set(&self) -> bool {
        true
    }

    /// Report whether [`Command::infer_long_args`] is set
    #[verus_spec(ret => ensures ret == (self@.settings.infer_long_args || self@.g_settings.infer_long_args))]
    pub(crate) fn is_infer_long_args_set(&self) -> bool {
        self.is_set(AppSettings::InferLongArgs)
    }

    /// Report whether [`Command::infer_subcommands`] is set
    #[verus_spec(ret => ensures ret == (self@.settings.infer_subcommands || self@.g_settings.infer_subcommands))]
    pub(crate) fn is_infer_subcommands_set(&self) -> bool {
        self.is_set(AppSettings::InferSubcommands)
    }

    /// Report whether [`Command::arg_required_else_help`] is set
    #[verus_spec(ret => ensures ret == (self@.settings.arg_required_else_help || self@.g_settings.arg_required_else_help))]
    pub fn is_arg_required_else_help_set(&self) -> bool {
        self.is_set(AppSettings::ArgRequiredElseHelp)
    }

    #[doc(hidden)]
    #[cfg_attr(
        feature = "deprecated",
        deprecated(
            since = "4.0.0",
            note = "Replaced with `Arg::is_allow_hyphen_values_set`"
        )
    )]
    #[verus_spec(ret => ensures ret == (self@.settings.allow_hyphen_values || self@.g_settings.allow_hyphen_values))]
    pub(crate) fn is_allow_hyphen_values_set(&self) -> bool {
        self.is_set(AppSettings::AllowHyphenValues)
    }

    #[doc(hidden)]
    #[cfg_attr(
        feature = "deprecated",
        deprecated(
            since = "4.0.0",
            note = "Replaced with `Arg::is_allow_negative_numbers_set`"
        )
    )]
    #[verus_spec(ret => ensures ret == (self@.settings.allow_negative_numbers || self@.g_settings.allow_negative_numbers))]
    pub fn is_allow_negative_numbers_set(&self) -> bool {
        self.is_set(AppSettings::AllowNegativeNumbers)
    }

    #[doc(hidden)]
    #[cfg_attr(
        feature = "deprecated",
        deprecated(since = "4.0.0", note = "Replaced with `Arg::is_trailing_var_arg_set`")
    )]
    #[verus_spec(ret => ensures ret == (self@.settings.trailing_var_arg || self@.g_settings.trailing_var_arg))]
    pub fn is_trailing_var_arg_set(&self) -> bool {
        self.is_set(AppSettings::TrailingVarArg)
    }

    /// Report whether [`Command::allow_missing_positional`] is set
    #[verus_spec(ret => ensures ret == (self@.settings.allow_missing_positional || self@.g_settings.allow_missing_positional))]
    pub fn is_allow_missing_positional_set(&self) -> bool {
        self.is_set(AppSettings::AllowMissingPositional)
    }

    /// Report whether [`Command::hide`] is set
    #[verus_spec(ret => ensures ret == (self@.settings.hidden || self@.g_settings.hidden))]
    pub fn is_hide_set(&self) -> bool {
        self.is_set(AppSettings::Hidden)
    }

    /// Report whether [`Command::subcommand_required`] is set
    #[verus_spec(ret => ensures ret == (self@.settings.subcommand_required || self@.g_settings.subcommand_required))]
    pub fn is_subcommand_required_set(&self) -> bool {
        self.is_set(AppSettings::SubcommandRequired)
    }

    /// Report whether [`Command::allow_external_subcommands`] is set
    #[verus_spec(ret => ensures ret == (self@.settings.allow_external_subcommands || self@.g_settings.allow_external_subcommands))]
    pub fn is_allow_external_subcommands_set(&self) -> bool {
        self.is_set(AppSettings::AllowExternalSubcommands)
    }
}

#[verus_verify]
impl Command {
    /// Configured parser for values passed to an external subcommand
    ///
    /// # Example
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// let cmd = clap::Command::new("raw")
    ///     .external_subcommand_value_parser(clap::value_parser!(String));
    /// let value_parser = cmd.get_external_subcommand_value_parser();
    /// println!("{value_parser:?}");
    /// ```
    #[verus_spec(ret =>
        ensures
            ret is Some == (self@.settings.allow_external_subcommands || self@.g_settings.allow_external_subcommands),
            ret matches Some(r) ==> match self@.external_value_parser {
                Some(value_parser) => *r == value_parser,
                None => r.spec_kind() is OsString,
            },
    )]
    pub fn get_external_subcommand_value_parser(&self) -> Option<&super::ValueParser> {
        if !self.is_allow_external_subcommands_set() {
            None
        } else {
            #[verus_spec(ensures DEFAULT.spec_kind() is OsString)]
            static DEFAULT: super::ValueParser = super::ValueParser::os_string();
            Some(self.external_value_parser.as_ref().unwrap_or(&DEFAULT))
        }
    }
}

#[verus_verify]
impl Command {
    /// Report whether [`Command::args_conflicts_with_subcommands`] is set
    #[verus_spec(ret => ensures ret == (self@.settings.args_negate_subcommands || self@.g_settings.args_negate_subcommands))]
    pub fn is_args_conflicts_with_subcommands_set(&self) -> bool {
        self.is_set(AppSettings::ArgsNegateSubcommands)
    }

    #[doc(hidden)]
    #[verus_spec(ret => ensures ret == (self@.settings.all_args_override_self || self@.g_settings.all_args_override_self))]
    pub fn is_args_override_self(&self) -> bool {
        self.is_set(AppSettings::AllArgsOverrideSelf)
    }

    /// Report whether [`Command::subcommand_precedence_over_arg`] is set
    #[verus_spec(ret => ensures ret == (self@.settings.subcommand_precedence_over_arg || self@.g_settings.subcommand_precedence_over_arg))]
    pub fn is_subcommand_precedence_over_arg_set(&self) -> bool {
        self.is_set(AppSettings::SubcommandPrecedenceOverArg)
    }

    /// Report whether [`Command::subcommand_negates_reqs`] is set
    #[verus_spec(ret => ensures ret == (self@.settings.subcommands_negate_reqs || self@.g_settings.subcommands_negate_reqs))]
    pub fn is_subcommand_negates_reqs_set(&self) -> bool {
        self.is_set(AppSettings::SubcommandsNegateReqs)
    }

    /// Report whether [`Command::multicall`] is set
    #[verus_spec(ret => ensures ret == (self@.settings.multicall || self@.g_settings.multicall))]
    pub fn is_multicall_set(&self) -> bool {
        self.is_set(AppSettings::Multicall)
    }

    /// Access an [`CommandExt`]
    #[cfg(feature = "unstable-ext")]
    pub fn get<T: CommandExt + Extension>(&self) -> Option<&T> {
        self.ext.get::<T>()
    }

    /// Remove an [`CommandExt`]
    #[cfg(feature = "unstable-ext")]
    pub fn remove<T: CommandExt + Extension>(mut self) -> Option<T> {
        self.ext.remove::<T>()
    }
}

// Internally used only
#[verus_verify]
impl Command {
    #[verus_spec(ret => ensures ret == (match self@.help_str { Some(ref s) => Some(s), None => None }))]
    pub(crate) fn get_override_help(&self) -> Option<&StyledStr> {
        self.help_str.as_ref()
    }

    #[cfg(feature = "help")]
    #[verus_spec(ret => ensures ret == (match self@.template { Some(ref s) => Some(s), None => None }))]
    pub(crate) fn get_help_template(&self) -> Option<&StyledStr> {
        self.template.as_ref()
    }

    #[cfg(feature = "help")]
    #[verus_spec(ret => ensures ret == self@.hidden.spec_term_width())]
    pub(crate) fn get_term_width(&self) -> Option<usize> {
        self.app_ext.get::<TermWidth>().map(verus_exec_expr! { |e: &TermWidth| -> (w: usize) ensures w == e.0 { e.0 } })
    }

    #[cfg(feature = "help")]
    #[verus_spec(ret => ensures ret == self@.hidden.spec_max_term_width())]
    pub(crate) fn get_max_term_width(&self) -> Option<usize> {
        self.app_ext.get::<MaxTermWidth>().map(verus_exec_expr! { |e: &MaxTermWidth| -> (w: usize) ensures w == e.0 { e.0 } })
    }

    #[verus_spec(ret => ensures ret.spec_args() == self@.args, ret.spec_keys() == self@.hidden.spec_keys())]
    pub(crate) fn get_keymap(&self) -> &MKeyMap {
        &self.args
    }
}

// Internally used only
impl Command {
    fn get_used_global_args(&self, matches: &ArgMatches, global_arg_vec: &mut Vec<Id>) {
        global_arg_vec.extend(
            self.args
                .args()
                .filter(|a| a.is_global_set())
                .map(|ga| ga.id.clone()),
        );
        if let Some((id, matches)) = matches.subcommand() {
            if let Some(used_sub) = self.find_subcommand(id) {
                used_sub.get_used_global_args(matches, global_arg_vec);
            }
        }
    }

    fn _do_parse(
        &mut self,
        raw_args: &mut clap_lex::RawArgs,
        args_cursor: clap_lex::ArgCursor,
    ) -> ClapResult<ArgMatches> {
        debug!("Command::_do_parse");

        // If there are global arguments, or settings we need to propagate them down to subcommands
        // before parsing in case we run into a subcommand
        self._build_self(false);

        let mut matcher = ArgMatcher::new(self);

        // do the real parsing
        let mut parser = Parser::new(self);
        if let Err(error) = parser.get_matches_with(&mut matcher, raw_args, args_cursor) {
            if self.is_set(AppSettings::IgnoreErrors) && error.use_stderr() {
                debug!("Command::_do_parse: ignoring error: {error}");
            } else {
                return Err(error);
            }
        }

        let mut global_arg_vec = Default::default();
        self.get_used_global_args(&matcher, &mut global_arg_vec);

        matcher.propagate_globals(&global_arg_vec);

        Ok(matcher.into_inner())
    }

    /// Prepare for introspecting on all included [`Command`]s
    ///
    /// Call this on the top-level [`Command`] when done building and before reading state for
    /// cases like completions, custom help output, etc.
    pub fn build(&mut self) {
        self._build_recursive(true);
        self._build_bin_names_internal();
    }

    pub(crate) fn _build_recursive(&mut self, expand_help_tree: bool) {
        self._build_self(expand_help_tree);
        for subcmd in self.get_subcommands_mut() {
            subcmd._build_recursive(expand_help_tree);
        }
    }

    pub(crate) fn _build_self(&mut self, expand_help_tree: bool) {
        debug!("Command::_build: name={:?}", self.get_name());
        if !self.settings.is_set(AppSettings::Built) {
            if let Some(deferred) = self.deferred.take() {
                *self = (deferred.0)(std::mem::take(self));
            }

            // Make sure all the globally set flags apply to us as well
            self.settings = self.settings | self.g_settings;

            if self.is_multicall_set() {
                self.settings.set(AppSettings::SubcommandRequired);
                self.settings.set(AppSettings::DisableHelpFlag);
                self.settings.set(AppSettings::DisableVersionFlag);
            }
            if !cfg!(feature = "help") && self.get_override_help().is_none() {
                self.settings.set(AppSettings::DisableHelpFlag);
                self.settings.set(AppSettings::DisableHelpSubcommand);
            }
            if self.is_set(AppSettings::ArgsNegateSubcommands) {
                self.settings.set(AppSettings::SubcommandsNegateReqs);
            }
            if self.external_value_parser.is_some() {
                self.settings.set(AppSettings::AllowExternalSubcommands);
            }
            if !self.has_subcommands() {
                self.settings.set(AppSettings::DisableHelpSubcommand);
            }

            self._propagate();
            self._check_help_and_version(expand_help_tree);
            self._propagate_global_args();

            let mut pos_counter = 1;
            let hide_pv = self.is_set(AppSettings::HidePossibleValues);
            for a in self.args.args_mut() {
                // Fill in the groups
                for g in &a.groups {
                    if let Some(ag) = self.groups.iter_mut().find(|grp| grp.id == *g) {
                        ag.args.push(a.get_id().clone());
                    } else {
                        let mut ag = ArgGroup::new(g);
                        ag.args.push(a.get_id().clone());
                        self.groups.push(ag);
                    }
                }

                // Figure out implied settings
                a._build();
                if hide_pv && a.is_takes_value_set() {
                    a.settings.set(ArgSettings::HidePossibleValues);
                }
                if a.is_positional() && a.index.is_none() {
                    a.index = Some(pos_counter);
                    pos_counter += 1;
                }
            }

            self.args._build();

            #[allow(deprecated)]
            {
                let highest_idx = self
                    .get_keymap()
                    .keys()
                    .filter_map(|x| {
                        if let crate::mkeymap::KeyType::Position(n) = x {
                            Some(*n)
                        } else {
                            None
                        }
                    })
                    .max()
                    .unwrap_or(0);
                let is_trailing_var_arg_set = self.is_trailing_var_arg_set();
                let is_allow_hyphen_values_set = self.is_allow_hyphen_values_set();
                let is_allow_negative_numbers_set = self.is_allow_negative_numbers_set();
                for arg in self.args.args_mut() {
                    if is_allow_hyphen_values_set && arg.is_takes_value_set() {
                        arg.settings.set(ArgSettings::AllowHyphenValues);
                    }
                    if is_allow_negative_numbers_set && arg.is_takes_value_set() {
                        arg.settings.set(ArgSettings::AllowNegativeNumbers);
                    }
                    if is_trailing_var_arg_set && arg.get_index() == Some(highest_idx) {
                        arg.settings.set(ArgSettings::TrailingVarArg);
                    }
                }
            }

            #[cfg(debug_assertions)]
            assert_app(self);
            self.settings.set(AppSettings::Built);
        } else {
            debug!("Command::_build: already built");
        }
    }

    pub(crate) fn _build_subcommand(&mut self, name: &str) -> Option<&mut Self> {
        use std::fmt::Write;

        let mut mid_string = String::from(" ");
        #[cfg(feature = "usage")]
        if !self.is_subcommand_negates_reqs_set() && !self.is_args_conflicts_with_subcommands_set()
        {
            let reqs = Usage::new(self).get_required_usage_from(&[], None, true); // maybe Some(m)

            for s in &reqs {
                mid_string.push_str(&s.to_string());
                mid_string.push(' ');
            }
        }
        let is_multicall_set = self.is_multicall_set();

        let sc = some!(self.subcommands.iter_mut().find(|s| s.name == name));

        // Display subcommand name, short and long in usage
        let mut sc_names = String::new();
        sc_names.push_str(sc.name.as_str());
        let mut flag_subcmd = false;
        if let Some(l) = sc.get_long_flag() {
            write!(sc_names, "|--{l}").unwrap();
            flag_subcmd = true;
        }
        if let Some(s) = sc.get_short_flag() {
            write!(sc_names, "|-{s}").unwrap();
            flag_subcmd = true;
        }

        if flag_subcmd {
            sc_names = format!("{{{sc_names}}}");
        }

        let usage_name = self
            .bin_name
            .as_ref()
            .map(|bin_name| format!("{bin_name}{mid_string}{sc_names}"))
            .unwrap_or(sc_names);
        sc.usage_name = Some(usage_name);

        // bin_name should be parent's bin_name + [<reqs>] + the sc's name separated by
        // a space
        let bin_name = format!(
            "{}{}{}",
            self.bin_name.as_deref().unwrap_or_default(),
            if self.bin_name.is_some() { " " } else { "" },
            &*sc.name
        );
        debug!(
            "Command::_build_subcommand Setting bin_name of {} to {:?}",
            sc.name, bin_name
        );
        sc.bin_name = Some(bin_name);

        if sc.display_name.is_none() {
            let self_display_name = if is_multicall_set {
                self.display_name.as_deref().unwrap_or("")
            } else {
                self.display_name.as_deref().unwrap_or(&self.name)
            };
            let display_name = format!(
                "{}{}{}",
                self_display_name,
                if !self_display_name.is_empty() {
                    "-"
                } else {
                    ""
                },
                &*sc.name
            );
            debug!(
                "Command::_build_subcommand Setting display_name of {} to {:?}",
                sc.name, display_name
            );
            sc.display_name = Some(display_name);
        }

        // Ensure all args are built and ready to parse
        sc._build_self(false);

        Some(sc)
    }

    fn _build_bin_names_internal(&mut self) {
        debug!("Command::_build_bin_names");

        if !self.is_set(AppSettings::BinNameBuilt) {
            let mut mid_string = String::from(" ");
            #[cfg(feature = "usage")]
            if !self.is_subcommand_negates_reqs_set()
                && !self.is_args_conflicts_with_subcommands_set()
            {
                let reqs = Usage::new(self).get_required_usage_from(&[], None, true); // maybe Some(m)

                for s in &reqs {
                    mid_string.push_str(&s.to_string());
                    mid_string.push(' ');
                }
            }
            let is_multicall_set = self.is_multicall_set();

            let self_bin_name = if is_multicall_set {
                self.bin_name.as_deref().unwrap_or("")
            } else {
                self.bin_name.as_deref().unwrap_or(&self.name)
            }
            .to_owned();

            for sc in &mut self.subcommands {
                debug!("Command::_build_bin_names:iter: bin_name set...");

                if sc.usage_name.is_none() {
                    use std::fmt::Write;
                    // Display subcommand name, short and long in usage
                    let mut sc_names = String::new();
                    sc_names.push_str(sc.name.as_str());
                    let mut flag_subcmd = false;
                    if let Some(l) = sc.get_long_flag() {
                        write!(sc_names, "|--{l}").unwrap();
                        flag_subcmd = true;
                    }
                    if let Some(s) = sc.get_short_flag() {
                        write!(sc_names, "|-{s}").unwrap();
                        flag_subcmd = true;
                    }

                    if flag_subcmd {
                        sc_names = format!("{{{sc_names}}}");
                    }

                    let usage_name = format!("{self_bin_name}{mid_string}{sc_names}");
                    debug!(
                        "Command::_build_bin_names:iter: Setting usage_name of {} to {:?}",
                        sc.name, usage_name
                    );
                    sc.usage_name = Some(usage_name);
                } else {
                    debug!(
                        "Command::_build_bin_names::iter: Using existing usage_name of {} ({:?})",
                        sc.name, sc.usage_name
                    );
                }

                if sc.bin_name.is_none() {
                    let bin_name = format!(
                        "{}{}{}",
                        self_bin_name,
                        if !self_bin_name.is_empty() { " " } else { "" },
                        &*sc.name
                    );
                    debug!(
                        "Command::_build_bin_names:iter: Setting bin_name of {} to {:?}",
                        sc.name, bin_name
                    );
                    sc.bin_name = Some(bin_name);
                } else {
                    debug!(
                        "Command::_build_bin_names::iter: Using existing bin_name of {} ({:?})",
                        sc.name, sc.bin_name
                    );
                }

                if sc.display_name.is_none() {
                    let self_display_name = if is_multicall_set {
                        self.display_name.as_deref().unwrap_or("")
                    } else {
                        self.display_name.as_deref().unwrap_or(&self.name)
                    };
                    let display_name = format!(
                        "{}{}{}",
                        self_display_name,
                        if !self_display_name.is_empty() {
                            "-"
                        } else {
                            ""
                        },
                        &*sc.name
                    );
                    debug!(
                        "Command::_build_bin_names:iter: Setting display_name of {} to {:?}",
                        sc.name, display_name
                    );
                    sc.display_name = Some(display_name);
                } else {
                    debug!(
                        "Command::_build_bin_names::iter: Using existing display_name of {} ({:?})",
                        sc.name, sc.display_name
                    );
                }

                sc._build_bin_names_internal();
            }
            self.set(AppSettings::BinNameBuilt);
        } else {
            debug!("Command::_build_bin_names: already built");
        }
    }

    pub(crate) fn _panic_on_missing_help(&self, help_required_globally: bool) {
        if self.is_set(AppSettings::HelpExpected) || help_required_globally {
            let args_missing_help: Vec<Id> = self
                .args
                .args()
                .filter(|arg| arg.get_help().is_none() && arg.get_long_help().is_none())
                .map(|arg| arg.get_id().clone())
                .collect();

            debug_assert!(
                args_missing_help.is_empty(),
                "Command::help_expected is enabled for the Command {}, but at least one of its arguments does not have either `help` or `long_help` set. List of such arguments: {}",
                self.name,
                args_missing_help.join(", ")
            );
        }

        for sub_app in &self.subcommands {
            sub_app._panic_on_missing_help(help_required_globally);
        }
    }

    /// Returns the first two arguments that match the condition.
    ///
    /// If fewer than two arguments that match the condition, `None` is returned.
    #[cfg(debug_assertions)]
    pub(crate) fn two_args_of<F>(&self, condition: F) -> Option<(&Arg, &Arg)>
    where
        F: Fn(&Arg) -> bool,
    {
        two_elements_of(self.args.args().filter(|a: &&Arg| condition(a)))
    }

    /// Returns the first two groups that match the condition.
    ///
    /// If fewer than two groups that match the condition, `None` is returned.
    #[allow(unused)]
    fn two_groups_of<F>(&self, condition: F) -> Option<(&ArgGroup, &ArgGroup)>
    where
        F: Fn(&ArgGroup) -> bool,
    {
        two_elements_of(self.groups.iter().filter(|a| condition(a)))
    }

    /// Propagate global args
    pub(crate) fn _propagate_global_args(&mut self) {
        debug!("Command::_propagate_global_args:{}", self.name);

        let autogenerated_help_subcommand = !self.is_disable_help_subcommand_set();

        for sc in &mut self.subcommands {
            if sc.get_name() == "help" && autogenerated_help_subcommand {
                // Avoid propagating args to the autogenerated help subtrees used in completion.
                // This prevents args from showing up during help completions like
                // `myapp help subcmd <TAB>`, which should only suggest subcommands and not args,
                // while still allowing args to show up properly on the generated help message.
                continue;
            }

            for a in self.args.args().filter(|a| a.is_global_set()) {
                if sc.find(&a.id).is_some() {
                    debug!(
                        "Command::_propagate skipping {:?} to {}, already exists",
                        a.id,
                        sc.get_name(),
                    );
                    continue;
                }

                debug!(
                    "Command::_propagate pushing {:?} to {}",
                    a.id,
                    sc.get_name(),
                );
                sc.args.push(a.clone());
            }
        }
    }

    /// Propagate settings
    pub(crate) fn _propagate(&mut self) {
        debug!("Command::_propagate:{}", self.name);
        let mut subcommands = std::mem::take(&mut self.subcommands);
        for sc in &mut subcommands {
            self._propagate_subcommand(sc);
        }
        self.subcommands = subcommands;
    }

    fn _propagate_subcommand(&self, sc: &mut Self) {
        // We have to create a new scope in order to tell rustc the borrow of `sc` is
        // done and to recursively call this method
        {
            if self.settings.is_set(AppSettings::PropagateVersion) {
                if let Some(version) = self.version.as_ref() {
                    sc.version.get_or_insert_with(|| version.clone());
                }
                if let Some(long_version) = self.long_version.as_ref() {
                    sc.long_version.get_or_insert_with(|| long_version.clone());
                }
            }

            sc.settings = sc.settings | self.g_settings;
            sc.g_settings = sc.g_settings | self.g_settings;
            sc.app_ext.update(&self.app_ext);
        }
    }

    pub(crate) fn _check_help_and_version(&mut self, expand_help_tree: bool) {
        debug!(
            "Command::_check_help_and_version:{} expand_help_tree={}",
            self.name, expand_help_tree
        );

        self.long_help_exists = self.long_help_exists_();

        if !self.is_disable_help_flag_set() {
            debug!("Command::_check_help_and_version: Building default --help");
            let mut arg = Arg::new(Id::HELP)
                .short('h')
                .long("help")
                .action(ArgAction::Help);
            if self.long_help_exists {
                arg = arg
                    .help("Print help (see more with '--help')")
                    .long_help("Print help (see a summary with '-h')");
            } else {
                arg = arg.help("Print help");
            }
            // Avoiding `arg_internal` to not be sensitive to `next_help_heading` /
            // `next_display_order`
            self.args.push(arg);
        }
        if !self.is_disable_version_flag_set() {
            debug!("Command::_check_help_and_version: Building default --version");
            let arg = Arg::new(Id::VERSION)
                .short('V')
                .long("version")
                .action(ArgAction::Version)
                .help("Print version");
            // Avoiding `arg_internal` to not be sensitive to `next_help_heading` /
            // `next_display_order`
            self.args.push(arg);
        }

        if !self.is_set(AppSettings::DisableHelpSubcommand) {
            debug!("Command::_check_help_and_version: Building help subcommand");
            let help_about = "Print this message or the help of the given subcommand(s)";

            let mut help_subcmd = if expand_help_tree {
                // Slow code path to recursively clone all other subcommand subtrees under help
                let help_subcmd = Self::new("help")
                    .about(help_about)
                    .global_setting(AppSettings::DisableHelpSubcommand)
                    .subcommands(self.get_subcommands().map(Self::_copy_subtree_for_help));

                let mut help_help_subcmd = Self::new("help").about(help_about);
                help_help_subcmd.version = None;
                help_help_subcmd.long_version = None;
                help_help_subcmd = help_help_subcmd
                    .setting(AppSettings::DisableHelpFlag)
                    .setting(AppSettings::DisableVersionFlag);

                help_subcmd.subcommand(help_help_subcmd)
            } else {
                Self::new("help").about(help_about).arg(
                    Arg::new("subcommand")
                        .action(ArgAction::Append)
                        .num_args(..)
                        .value_name("COMMAND")
                        .help("Print help for the subcommand(s)"),
                )
            };
            self._propagate_subcommand(&mut help_subcmd);

            // The parser acts like this is set, so let's set it so we don't falsely
            // advertise it to the user
            help_subcmd.version = None;
            help_subcmd.long_version = None;
            help_subcmd = help_subcmd
                .setting(AppSettings::DisableHelpFlag)
                .setting(AppSettings::DisableVersionFlag)
                .unset_global_setting(AppSettings::PropagateVersion);

            self.subcommands.push(help_subcmd);
        }
    }

    fn _copy_subtree_for_help(&self) -> Self {
        let mut cmd = Self::new(self.name.clone())
            .hide(self.is_hide_set())
            .global_setting(AppSettings::DisableHelpFlag)
            .global_setting(AppSettings::DisableVersionFlag)
            .subcommands(self.get_subcommands().map(Self::_copy_subtree_for_help));
        if self.get_about().is_some() {
            cmd = cmd.about(self.get_about().unwrap().clone());
        }
        cmd
    }

    pub(crate) fn _render_version(&self, use_long: bool) -> String {
        debug!("Command::_render_version");

        let ver = if use_long {
            self.long_version
                .as_deref()
                .or(self.version.as_deref())
                .unwrap_or_default()
        } else {
            self.version
                .as_deref()
                .or(self.long_version.as_deref())
                .unwrap_or_default()
        };
        let display_name = self.get_display_name().unwrap_or_else(|| self.get_name());
        format!("{display_name} {ver}\n")
    }

    pub(crate) fn format_group(&self, g: &Id) -> StyledStr {
        use std::fmt::Write as _;

        let g_string = self
            .unroll_args_in_group(g)
            .iter()
            .filter_map(|x| self.find(x))
            .map(|x| {
                if x.is_positional() {
                    // Print val_name for positional arguments. e.g. <file_name>
                    x.name_no_brackets()
                } else {
                    // Print usage string for flags arguments, e.g. <--help>
                    x.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join("|");
        let placeholder = self.get_styles().get_placeholder();
        let mut styled = StyledStr::new();
        write!(&mut styled, "{placeholder}<{g_string}>{placeholder:#}").unwrap();
        styled
    }
}

/// A workaround:
/// <https://github.com/rust-lang/rust/issues/34511#issuecomment-373423999>
pub(crate) trait Captures<'a> {}
impl<T> Captures<'_> for T {}

// Internal Query Methods
impl Command {
    /// Iterate through the *flags* & *options* arguments.
    #[cfg(any(feature = "usage", feature = "help"))]
    pub(crate) fn get_non_positionals(&self) -> impl Iterator<Item = &Arg> {
        self.get_arguments().filter(|a| !a.is_positional())
    }
}

#[verus_verify]
impl Command {
    #[verus_spec(ret =>
        ensures
            match ret {
                Some(r) => exists|i: int| {
                    &&& 0 <= i < self@.args.len()
                    &&& #[trigger] self@.args[i] == *r
                    &&& r@.id.spec_as_str()@ == arg_id.spec_as_str()@
                    &&& forall|j: int| 0 <= j < i ==> !((#[trigger] self@.args[j])@.id.spec_as_str()@ == arg_id.spec_as_str()@)
                },
                None => forall|j: int| 0 <= j < self@.args.len() ==> !((#[trigger] self@.args[j])@.id.spec_as_str()@ == arg_id.spec_as_str()@),
            },
    )]
    pub(crate) fn find(&self, arg_id: &Id) -> Option<&Arg> {
        let mut it = self.args.args();
        proof_decl! {
            let ghost all = it;
        }
        let ret = it.find(verus_exec_expr! { |x: &&Arg| -> (r: bool) ensures r == (x@.id.spec_as_str()@ == arg_id.spec_as_str()@) { x.get_id() == arg_id } });
        proof! {
            if ret is Some {
                let i = IteratorSpec::remaining(&all).len() - IteratorSpec::remaining(&it).len() - 1;
                assert(*IteratorSpec::remaining(&all)[i] == self@.args[i]);
            } else {
                assert forall|j: int| 0 <= j < self@.args.len() implies !((#[trigger] self@.args[j])@.id.spec_as_str()@ == arg_id.spec_as_str()@) by {
                    assert(*IteratorSpec::remaining(&all)[j] == self@.args[j]);
                }
            }
        }
        ret
    }
}

#[verus_verify]
impl Command {
    #[inline]
    #[verus_spec(ret =>
        requires
            // debug builds check that the command was built
            self@.settings.built || self@.g_settings.built,
        ensures
            ret == exists|i: int| 0 <= i < self@.hidden.spec_keys().len()
                && (#[trigger] self@.hidden.spec_keys()[i]).spec_key() == crate::mkeymap::KeyType::Short(s),
    )]
    pub(crate) fn contains_short(&self, s: char) -> bool {
        debug_assert!(
            self.is_set(AppSettings::Built),
            "If Command::_build hasn't been called, manually search through Arg shorts"
        );

        proof! {
            crate::mkeymap::KeyType::lemma_eq_char(s);
        }
        self.args.contains(s)
    }
}

#[verus_verify]
impl Command {
    #[inline]
    #[verus_spec(
        ensures
            final(self)@ == (CommandView { settings: final(self)@.settings, ..old(self)@ }),
            forall|t: AppSettings|
                #[trigger] final(self).spec_settings().spec_is_set(t) == (t == s || old(self).spec_settings().spec_is_set(t)),
    )]
    pub(crate) fn set(&mut self, s: AppSettings) {
        self.settings.set(s);
    }
}

#[verus_verify]
impl Command {
    #[inline]
    #[verus_spec(ret => ensures ret == exists|i: int| 0 <= i < self@.args.len() && (#[trigger] self@.args[i])@.long is None && self@.args[i]@.short is None)]
    pub(crate) fn has_positionals(&self) -> bool {
        let mut it = self.get_positionals();
        proof_decl! {
            let ghost all = it;
        }
        let first = it.next();
        proof! {
            let p = |a: &Arg| a@.long is None && a@.short is None;
            if first is Some {
                assert(IteratorSpec::produces(&all)[0]);
                assert(self@.args.contains(*IteratorSpec::remaining(&all)[0]));
            } else {
                assert(IteratorSpec::remaining(&all).len() == 0);
                assert(crate::iter_lemmas::spec_all_produced(all));
                assert forall|i: int| 0 <= i < self@.args.len() implies !((#[trigger] self@.args[i])@.long is None && self@.args[i]@.short is None) by {
                    let s = self@.args.as_ref();
                    if p(s[i]) {
                        s.lemma_filter_contains(p, i);
                    }
                }
            }
        }
        first.is_some()
    }
}

#[verus_verify]
impl Command {
    #[cfg(any(feature = "usage", feature = "help"))]
    #[verus_spec(ret =>
        ensures
            ret == exists|i: int| 0 <= i < self@.subcommands.len() && Command::spec_is_visible(#[trigger] self@.subcommands[i]),
    )]
    pub(crate) fn has_visible_subcommands(&self) -> bool {
        let mut it = self.subcommands.iter();
        proof_decl! {
            let ghost all = it;
        }
        let ret = it.any(verus_exec_expr! {
            |sc: &Command| -> (r: bool) ensures r == Command::spec_is_visible(*sc) {
                sc.name != "help" && !sc.is_set(AppSettings::Hidden)
            }
        });
        proof! {
            let ghost n = IteratorSpec::remaining(&all).len() - IteratorSpec::remaining(&it).len();
            assert forall|i: int| 0 <= i < n implies #[trigger] IteratorSpec::produces(&all)[i] by {
                assert(IteratorSpec::produces(&all).take(n)[i]);
            }
            if ret {
                assert(IteratorSpec::produces(&all)[n - 1]);
                assert(Command::spec_is_visible(self@.subcommands[n - 1]));
            } else {
                assert forall|i: int| 0 <= i < self@.subcommands.len() implies !Command::spec_is_visible(#[trigger] self@.subcommands[i]) by {
                    assert(IteratorSpec::produces(&all)[i]);
                    assert(IteratorSpec::remaining(&all)[i] == self@.subcommands[i]);
                }
            }
        }
        ret
    }
}

#[verus_verify]
impl Command {
    /// Check if this subcommand can be referred to as `name`. In other words,
    /// check if `name` is the name of this subcommand or is one of its aliases.
    #[inline]
    #[verus_spec(ret => ensures exists|n: &std::ffi::OsStr| #[trigger] call_ensures(AsRef::<std::ffi::OsStr>::as_ref, (&name,), n) && ret == Command::spec_aliases_to(self@, n))]
    pub(crate) fn aliases_to(&self, name: impl AsRef<std::ffi::OsStr>) -> bool {
        let name = name.as_ref();
        proof! {
            crate::trusted::axiom_os_str_eq_str(name, self@.name.spec_as_str());
        }
        self.get_name() == name || {
            let mut it = self.get_all_aliases();
            proof_decl! {
                let ghost all = it;
            }
            let ret = it.any(verus_exec_expr! {
                |alias: &str| -> (r: bool)
                    ensures r == (name == crate::trusted::spec_os_str_new(alias))
                {
                    proof! {
                        crate::trusted::axiom_os_str_eq_str(name, alias);
                    }
                    alias == name
                }
            });
            proof! {
                let ghost n = IteratorSpec::remaining(&all).len() - IteratorSpec::remaining(&it).len();
                assert forall|i: int| 0 <= i < n implies #[trigger] IteratorSpec::produces(&all)[i] by {
                    assert(IteratorSpec::produces(&all).take(n)[i]);
                }
                if ret {
                    assert(IteratorSpec::produces(&all)[n - 1]);
                    assert(name == crate::trusted::spec_os_str_new(self@.aliases[n - 1].0.spec_as_str()));
                } else {
                    assert forall|i: int| 0 <= i < self@.aliases.len() implies name != crate::trusted::spec_os_str_new((#[trigger] self@.aliases[i]).0.spec_as_str()) by {
                        assert(IteratorSpec::produces(&all)[i]);
                        assert(IteratorSpec::remaining(&all)[i] == self@.aliases[i].0.spec_as_str());
                    }
                }
            }
            ret
        }
    }
}

#[verus_verify]
impl Command {
    /// Check if this subcommand can be referred to as `name`. In other words,
    /// check if `name` is the name of this short flag subcommand or is one of its short flag aliases.
    #[inline]
    #[verus_spec(ret => ensures ret == Command::spec_short_flag_aliases_to(self@, flag))]
    pub(crate) fn short_flag_aliases_to(&self, flag: char) -> bool {
        Some(flag) == self.short_flag
            || {
            let mut it = self.get_all_short_flag_aliases();
            proof_decl! {
                let ghost all = it;
            }
            let ret = it.any(verus_exec_expr! { |alias: char| -> (r: bool) ensures r == (alias == flag) { flag == alias } });
            proof! {
                let ghost n = IteratorSpec::remaining(&all).len() - IteratorSpec::remaining(&it).len();
                assert forall|i: int| 0 <= i < n implies #[trigger] IteratorSpec::produces(&all)[i] by {
                    assert(IteratorSpec::produces(&all).take(n)[i]);
                }
                if ret {
                    assert(IteratorSpec::produces(&all)[n - 1]);
                    assert(self@.short_flag_aliases[n - 1].0 == flag);
                } else {
                    assert forall|i: int| 0 <= i < self@.short_flag_aliases.len() implies !((#[trigger] self@.short_flag_aliases[i]).0 == flag) by {
                        assert(IteratorSpec::produces(&all)[i]);
                        assert(IteratorSpec::remaining(&all)[i] == self@.short_flag_aliases[i].0);
                    }
                }
            }
            ret
        }
    }
}

#[verus_verify]
impl Command {
    /// Check if this subcommand can be referred to as `name`. In other words,
    /// check if `name` is the name of this long flag subcommand or is one of its long flag aliases.
    #[inline]
    #[verus_spec(ret => ensures ret == Command::spec_long_flag_aliases_to(self@, flag@))]
    pub(crate) fn long_flag_aliases_to(&self, flag: &str) -> bool {
        match self.long_flag.as_ref() {
            Some(long_flag) => {
                long_flag == flag || {
                    let mut it = self.get_all_long_flag_aliases();
                    proof_decl! {
                        let ghost all = it;
                    }
                    let ret = it.any(verus_exec_expr! { |alias: &str| -> (r: bool) ensures r == (alias@ == flag@) { alias == flag } });
                    proof! {
                        let ghost n = IteratorSpec::remaining(&all).len() - IteratorSpec::remaining(&it).len();
                        assert forall|i: int| 0 <= i < n implies #[trigger] IteratorSpec::produces(&all)[i] by {
                            assert(IteratorSpec::produces(&all).take(n)[i]);
                        }
                        if ret {
                            assert(IteratorSpec::produces(&all)[n - 1]);
                            assert(self@.long_flag_aliases[n - 1].0.spec_as_str()@ == flag@);
                        } else {
                            assert forall|i: int| 0 <= i < self@.long_flag_aliases.len() implies !((#[trigger] self@.long_flag_aliases[i]).0.spec_as_str()@ == flag@) by {
                                assert(IteratorSpec::produces(&all)[i]);
                                assert(IteratorSpec::remaining(&all)[i] == self@.long_flag_aliases[i].0.spec_as_str());
                            }
                        }
                    }
                    ret
                }
            }
            None => {
            let mut it = self.get_all_long_flag_aliases();
            proof_decl! {
                let ghost all = it;
            }
            let ret = it.any(verus_exec_expr! { |alias: &str| -> (r: bool) ensures r == (alias@ == flag@) { alias == flag } });
            proof! {
                let ghost n = IteratorSpec::remaining(&all).len() - IteratorSpec::remaining(&it).len();
                assert forall|i: int| 0 <= i < n implies #[trigger] IteratorSpec::produces(&all)[i] by {
                    assert(IteratorSpec::produces(&all).take(n)[i]);
                }
                if ret {
                    assert(IteratorSpec::produces(&all)[n - 1]);
                    assert(self@.long_flag_aliases[n - 1].0.spec_as_str()@ == flag@);
                } else {
                    assert forall|i: int| 0 <= i < self@.long_flag_aliases.len() implies !((#[trigger] self@.long_flag_aliases[i]).0.spec_as_str()@ == flag@) by {
                        assert(IteratorSpec::produces(&all)[i]);
                        assert(IteratorSpec::remaining(&all)[i] == self@.long_flag_aliases[i].0.spec_as_str());
                    }
                }
            }
            ret
        },
        }
    }
}

// Internal Query Methods
impl Command {
    /// Checks if there is an argument or group with the given id.
    #[cfg(debug_assertions)]
    pub(crate) fn id_exists(&self, id: &Id) -> bool {
        self.args.args().any(|x| x.get_id() == id) || self.groups.iter().any(|x| x.id == *id)
    }

    /// Iterate through the groups this arg is member of.
    pub(crate) fn groups_for_arg<'a>(&'a self, arg: &Id) -> impl Iterator<Item = Id> + 'a {
        debug!("Command::groups_for_arg: id={arg:?}");
        let arg = arg.clone();
        self.groups
            .iter()
            .filter(move |grp| grp.args.iter().any(|a| a == &arg))
            .map(|grp| grp.id.clone())
    }
}

#[verus_verify]
impl Command {
    #[verus_spec(ret =>
        ensures
            match ret {
                Some(r) => exists|i: int| {
                    &&& 0 <= i < self@.groups.len()
                    &&& #[trigger] self@.groups[i] == *r
                    &&& r@.id.spec_as_str()@ == group_id.spec_as_str()@
                    &&& forall|j: int| 0 <= j < i ==> !((#[trigger] self@.groups[j])@.id.spec_as_str()@ == group_id.spec_as_str()@)
                },
                None => forall|j: int| 0 <= j < self@.groups.len() ==> !((#[trigger] self@.groups[j])@.id.spec_as_str()@ == group_id.spec_as_str()@),
            },
    )]
    pub(crate) fn find_group(&self, group_id: &Id) -> Option<&ArgGroup> {
        proof! {
            broadcast use ArgGroup::lemma_id;
        }
        let mut it = self.groups.iter();
        proof_decl! {
            let ghost all = it;
        }
        let ret = it.find(verus_exec_expr! { |x: &&ArgGroup| -> (r: bool) ensures r == (x@.id.spec_as_str()@ == group_id.spec_as_str()@) { x.id == *group_id } });
        proof! {
            if ret is Some {
                let i = IteratorSpec::remaining(&all).len() - IteratorSpec::remaining(&it).len() - 1;
                assert(*IteratorSpec::remaining(&all)[i] == self@.groups[i]);
            } else {
                assert forall|j: int| 0 <= j < self@.groups.len() implies !((#[trigger] self@.groups[j])@.id.spec_as_str()@ == group_id.spec_as_str()@) by {
                    assert(*IteratorSpec::remaining(&all)[j] == self@.groups[j]);
                }
            }
        }
        ret
    }
}

// Internal Query Methods
impl Command {
    /// Iterate through all the names of all subcommands (not recursively), including aliases.
    /// Used for suggestions.
    pub(crate) fn all_subcommand_names(&self) -> impl Iterator<Item = &str> + Captures<'_> {
        self.get_subcommands().flat_map(|sc| {
            let name = sc.get_name();
            let aliases = sc.get_all_aliases();
            std::iter::once(name).chain(aliases)
        })
    }

    pub(crate) fn required_graph(&self) -> ChildGraph<Id> {
        let mut reqs = ChildGraph::with_capacity(5);
        for a in self.args.args().filter(|a| a.is_required_set()) {
            reqs.insert(a.get_id().clone());
        }
        for group in &self.groups {
            if group.required {
                let idx = reqs.insert(group.id.clone());
                for a in &group.requires {
                    reqs.insert_child(idx, a.clone());
                }
            }
        }

        reqs
    }
}

#[verus_verify]
impl Command {
    // (it does not end if groups contain each other)
    #[cfg_attr(verus_keep_ghost, verifier::exec_allows_no_decreases_clause)]
    #[verus_spec(ret =>
        requires
            // (it panics on a member that is neither an argument nor a group)
            Command::spec_has_group(self@, group.spec_as_str()@),
            Command::spec_groups_closed(self@),
        ensures
            Command::spec_arg_ids(self@, ret@),
    )]
    pub(crate) fn unroll_args_in_group(&self, group: &Id) -> Vec<Id> {
        debug!("Command::unroll_args_in_group: group={group:?}");
        let mut g_vec = vec![group];
        let mut args = vec![];

        #[cfg_attr(verus_keep_ghost, verus_spec(
            invariant
                Command::spec_groups_closed(self@),
                Command::spec_arg_ids(self@, args@),
                forall|i: int| 0 <= i < g_vec@.len() ==> Command::spec_has_group(self@, (#[trigger] g_vec@[i]).spec_as_str()@),
        ))]
        while let Some(g) = g_vec.pop() {
            // (`find_group` is the search that was written out here)
            let found = self.find_group(g).expect(INTERNAL_ERROR_MSG);
            proof! {
                found.lemma_args();
            }
            #[cfg_attr(verus_keep_ghost, verus_spec(it =>
                invariant
                    Command::spec_groups_closed(self@),
                    self@.groups.contains(*found),
                    found@.args == found.args@,
                    IteratorSpec::remaining(&it.snapshot@).len() == found.args@.len(),
                    forall|j: int| 0 <= j < found.args@.len() ==>
                        *(#[trigger] IteratorSpec::remaining(&it.snapshot@)[j]) == found.args@[j],
                    Command::spec_arg_ids(self@, args@),
                    forall|i: int| 0 <= i < g_vec@.len() ==> Command::spec_has_group(self@, (#[trigger] g_vec@[i]).spec_as_str()@),
            ))]
            for n in found.args.iter() {
                debug!("Command::unroll_args_in_group:iter: entity={n:?}");
                proof! {
                    let k = choose|k: int| 0 <= k < self@.groups.len() && self@.groups[k] == *found;
                    let m = it.index@;
                    assert(self@.groups[k]@.args[m] == *n);
                }
                if !args.contains(n) {
                    if self.find(n).is_some() {
                        debug!("Command::unroll_args_in_group:iter: this is an arg");
                        proof_decl! {
                            let ghost before = args@;
                        }
                        args.push(n.clone());
                        proof! {
                            broadcast use Id::lemma_clone;
                            assert(args@ == before.push(args@.last()));
                            assert(args@.last().spec_as_str()@ == n.spec_as_str()@);
                            assert forall|i: int| 0 <= i < before.len() implies (#[trigger] before[i]).spec_as_str()@ != n.spec_as_str()@ by {
                                assert(!vstd::std_specs::cmp::PartialEqSpec::eq_spec(&before[i], n));
                            }
                        }
                    } else {
                        debug!("Command::unroll_args_in_group:iter: this is a group");
                        g_vec.push(n);
                    }
                }
            }
        }

        args
    }
}

impl Command {
    pub(crate) fn unroll_arg_requires<F>(&self, func: F, arg: &Id) -> Vec<Id>
    where
        F: Fn(&(ArgPredicate, Id)) -> Option<Id>,
    {
        let mut processed = vec![];
        let mut r_vec = vec![arg];
        let mut args = vec![];

        while let Some(a) = r_vec.pop() {
            if processed.contains(&a) {
                continue;
            }

            processed.push(a);

            if let Some(arg) = self.find(a) {
                for r in arg.requires.iter().filter_map(&func) {
                    if let Some(req) = self.find(&r) {
                        if !req.requires.is_empty() {
                            r_vec.push(req.get_id());
                        }
                    }
                    args.push(r);
                }
            }
        }

        args
    }
}

#[verus_verify]
impl Command {
    /// Find a flag subcommand name by short flag or an alias
    #[verus_spec(ret =>
        ensures
            match ret {
                Some(r) => exists|i: int| {
                    &&& 0 <= i < self@.subcommands.len()
                    &&& Command::spec_short_flag_aliases_to((#[trigger] self@.subcommands[i])@, c)
                    &&& r == self@.subcommands[i]@.name.spec_as_str()
                    &&& forall|j: int| 0 <= j < i ==> !(Command::spec_short_flag_aliases_to((#[trigger] self@.subcommands[j])@, c))
                },
                None => forall|j: int| 0 <= j < self@.subcommands.len() ==> !(Command::spec_short_flag_aliases_to((#[trigger] self@.subcommands[j])@, c)),
            },
    )]
    pub(crate) fn find_short_subcmd(&self, c: char) -> Option<&str> {
        let mut it = self.get_subcommands();
        proof_decl! {
            let ghost all = it;
        }
        let ret = it.find(verus_exec_expr! { |x: &&Self| -> (r: bool) ensures r == (Command::spec_short_flag_aliases_to(x@, c)) { x.short_flag_aliases_to(c) } });
        proof! {
            if ret is Some {
                let i = IteratorSpec::remaining(&all).len() - IteratorSpec::remaining(&it).len() - 1;
                assert(*IteratorSpec::remaining(&all)[i] == self@.subcommands[i]);
            } else {
                assert forall|j: int| 0 <= j < self@.subcommands.len() implies !(Command::spec_short_flag_aliases_to((#[trigger] self@.subcommands[j])@, c)) by {
                    assert(*IteratorSpec::remaining(&all)[j] == self@.subcommands[j]);
                }
            }
        }
        ret.map(verus_exec_expr! { |sc: &Self| -> (n: &str) ensures n == sc@.name.spec_as_str() { sc.get_name() } })
    }
}

#[verus_verify]
impl Command {
    /// Find a flag subcommand name by long flag or an alias
    #[verus_spec(ret =>
        ensures
            match ret {
                Some(r) => exists|i: int| {
                    &&& 0 <= i < self@.subcommands.len()
                    &&& Command::spec_long_flag_aliases_to((#[trigger] self@.subcommands[i])@, long@)
                    &&& r == self@.subcommands[i]@.name.spec_as_str()
                    &&& forall|j: int| 0 <= j < i ==> !(Command::spec_long_flag_aliases_to((#[trigger] self@.subcommands[j])@, long@))
                },
                None => forall|j: int| 0 <= j < self@.subcommands.len() ==> !(Command::spec_long_flag_aliases_to((#[trigger] self@.subcommands[j])@, long@)),
            },
    )]
    pub(crate) fn find_long_subcmd(&self, long: &str) -> Option<&str> {
        let mut it = self.get_subcommands();
        proof_decl! {
            let ghost all = it;
        }
        let ret = it.find(verus_exec_expr! { |x: &&Self| -> (r: bool) ensures r == (Command::spec_long_flag_aliases_to(x@, long@)) { x.long_flag_aliases_to(long) } });
        proof! {
            if ret is Some {
                let i = IteratorSpec::remaining(&all).len() - IteratorSpec::remaining(&it).len() - 1;
                assert(*IteratorSpec::remaining(&all)[i] == self@.subcommands[i]);
            } else {
                assert forall|j: int| 0 <= j < self@.subcommands.len() implies !(Command::spec_long_flag_aliases_to((#[trigger] self@.subcommands[j])@, long@)) by {
                    assert(*IteratorSpec::remaining(&all)[j] == self@.subcommands[j]);
                }
            }
        }
        ret.map(verus_exec_expr! { |sc: &Self| -> (n: &str) ensures n == sc@.name.spec_as_str() { sc.get_name() } })
    }
}

// Internal Query Methods
impl Command {
    pub(crate) fn write_help_err(&self, mut use_long: bool) -> StyledStr {
        debug!(
            "Command::write_help_err: {}, use_long={:?}",
            self.get_display_name().unwrap_or_else(|| self.get_name()),
            use_long && self.long_help_exists(),
        );

        use_long = use_long && self.long_help_exists();
        let usage = Usage::new(self);

        let mut styled = StyledStr::new();
        write_help(&mut styled, self, &usage, use_long);

        styled
    }

    pub(crate) fn write_version_err(&self, use_long: bool) -> StyledStr {
        let msg = self._render_version(use_long);
        StyledStr::from(msg)
    }
}

#[verus_verify]
impl Command {
    #[verus_spec(ret => ensures ret == self@.long_help_exists)]
    pub(crate) fn long_help_exists(&self) -> bool {
        debug!("Command::long_help_exists: {}", self.long_help_exists);
        self.long_help_exists
    }
}

// Not verified (see VERIFICATION.md): closures over the arguments and their possible values, help
// and usage rendering.
impl Command {
    fn long_help_exists_(&self) -> bool {
        debug!("Command::long_help_exists");
        // In this case, both must be checked. This allows the retention of
        // original formatting, but also ensures that the actual -h or --help
        // specified by the user is sent through. If hide_short_help is not included,
        // then items specified with hidden_short_help will also be hidden.
        let should_long = |v: &Arg| {
            !v.is_hide_set()
                && (v.get_long_help().is_some()
                    || v.is_hide_long_help_set()
                    || v.is_hide_short_help_set()
                    || (!v.is_hide_possible_values_set()
                        && v.get_possible_values()
                            .iter()
                            .any(PossibleValue::should_show_help)))
        };

        // Subcommands aren't checked because we prefer short help for them, deferring to
        // `cmd subcmd --help` for more.
        self.get_long_about().is_some()
            || self.get_before_long_help().is_some()
            || self.get_after_long_help().is_some()
            || self.get_arguments().any(should_long)
    }
}

#[verus_verify]
impl Command {
    // Should we color the help?
    #[verus_spec(ret =>
        ensures
            ret == if !cfg!(feature = "color") || self@.settings.disable_colored_help || self@.g_settings.disable_colored_help
                || self@.settings.color_never || self@.g_settings.color_never {
                ColorChoice::Never
            } else if self@.settings.color_always || self@.g_settings.color_always {
                ColorChoice::Always
            } else {
                ColorChoice::Auto
            },
    )]
    pub(crate) fn color_help(&self) -> ColorChoice {
        #[cfg(feature = "color")]
        if self.is_disable_colored_help_set() {
            return ColorChoice::Never;
        }

        self.get_color()
    }
}

#[verus_verify]
impl Default for Command {
    #[verus_spec(ret => ensures ret@ == Command::spec_default_view())]
    fn default() -> Self {
        Self {
            name: Default::default(),
            long_flag: Default::default(),
            short_flag: Default::default(),
            display_name: Default::default(),
            bin_name: Default::default(),
            author: Default::default(),
            version: Default::default(),
            long_version: Default::default(),
            about: Default::default(),
            long_about: Default::default(),
            before_help: Default::default(),
            before_long_help: Default::default(),
            after_help: Default::default(),
            after_long_help: Default::default(),
            aliases: Default::default(),
            short_flag_aliases: Default::default(),
            long_flag_aliases: Default::default(),
            usage_str: Default::default(),
            usage_name: Default::default(),
            help_str: Default::default(),
            disp_ord: Default::default(),
            #[cfg(feature = "help")]
            template: Default::default(),
            settings: Default::default(),
            g_settings: Default::default(),
            args: Default::default(),
            subcommands: Default::default(),
            groups: Default::default(),
            current_help_heading: Default::default(),
            current_disp_ord: Some(0),
            subcommand_value_name: Default::default(),
            subcommand_heading: Default::default(),
            external_value_parser: Default::default(),
            long_help_exists: false,
            deferred: None,
            #[cfg(feature = "unstable-ext")]
            ext: Default::default(),
            app_ext: Default::default(),
        }
    }
}

verus! {

#[cfg(verus_keep_ghost)]
impl<'a> vstd::std_specs::core::IndexSpecImpl<&'a Id> for Command {
    /// Indexing panics if there is no such argument.
    open spec fn index_req(&self, id: &&'a Id) -> bool {
        exists|i: int| 0 <= i < self@.args.len() && (#[trigger] self@.args[i])@.id.spec_as_str()@ == id.spec_as_str()@
    }
}

} // verus!

#[verus_verify]
impl Index<&'_ Id> for Command {
    type Output = Arg;

    #[verus_spec(ret =>
        ensures
            // the first argument with this id
            exists|i: int| {
                &&& 0 <= i < self@.args.len()
                &&& #[trigger] self@.args[i] == *ret
                &&& ret@.id.spec_as_str()@ == key.spec_as_str()@
                &&& forall|j: int| 0 <= j < i ==> !((#[trigger] self@.args[j])@.id.spec_as_str()@ == key.spec_as_str()@)
            },
    )]
    fn index(&self, key: &Id) -> &Self::Output {
        self.find(key).expect(INTERNAL_ERROR_MSG)
    }
}

impl From<&'_ Self> for Command {
    fn from(cmd: &'_ Self) -> Self {
        cmd.clone()
    }
}

impl fmt::Display for Command {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

/// User-provided data that can be attached to an [`Arg`]
#[cfg(feature = "unstable-ext")]
pub trait CommandExt: Extension {}

#[allow(dead_code)] // atm dependent on features enabled
pub(crate) trait AppExt: Extension {}

#[allow(dead_code)] // atm dependent on features enabled
#[derive(Default, Copy, Clone, Debug)]
#[verus_verify]
struct TermWidth(usize);

impl AppExt for TermWidth {}

#[allow(dead_code)] // atm dependent on features enabled
#[derive(Default, Copy, Clone, Debug)]
#[verus_verify]
struct MaxTermWidth(usize);

impl AppExt for MaxTermWidth {}

/// Returns the first two elements of an iterator as an `Option<(T, T)>`.
///
/// If the iterator has fewer than two elements, it returns `None`.
fn two_elements_of<I, T>(mut iter: I) -> Option<(T, T)>
where
    I: Iterator<Item = T>,
{
    let first = iter.next();
    let second = iter.next();

    match (first, second) {
        (Some(first), Some(second)) => Some((first, second)),
        _ => None,
    }
}

#[test]
fn check_auto_traits() {
    static_assertions::assert_impl_all!(Command: Send, Sync, Unpin);
}

// Specifications of traits implemented above: these impls exist only for Verus, so the module is
// excluded from normal builds.
#[cfg(verus_keep_ghost)]
mod spec_impls {
    use super::*;

    verus! {

    impl View for Command {
        type V = CommandView;

        open spec fn view(&self) -> CommandView {
            self.spec_view()
        }
    }

    } // verus!
}
