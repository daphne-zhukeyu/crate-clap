// Proofs, notes and modeling choices for `compare_specs.py` (clap_builder 4.6.10).
// Markers are described in the script's header. No trusted constructs here.

// ---- Uninterpreted gold functions -----------------------------------------------------------
// Each names the result of one std/anstyle/clap function that neither spec models. The verified
// crate has an uninterpreted function for the same result (src/trusted.rs), pinned by a trusted
// specification of the same function, so reading one as the other does not add or lose meaning.

// `std::ffi::OsStr::new(s)`: both sides assume only `ret == spec_os_str_new(s)`.
// @interpret spec_os_str_new
spec fn spec_os_str_new<S: ?Sized>(s: &S) -> &std::ffi::OsStr {
    crate::trusted::spec_os_str_new(s)
}

// The platform string an `OsString` owns.
// @interpret spec_os_string_contents
spec fn spec_os_string_contents(o: &std::ffi::OsString) -> &std::ffi::OsStr {
    crate::trusted::spec_os_string_contents(o)
}

// `anstyle::Style::new()`, `bold()`, `underline()`, `fg_color(c)`: both sides assume only
// `ret == <the named function>(arguments)`.
// @interpret spec_style_new
spec fn spec_style_new() -> anstyle::Style {
    crate::builder::Styles::spec_style_new()
}

// @interpret spec_style_bold
spec fn spec_style_bold(s: anstyle::Style) -> anstyle::Style {
    crate::builder::Styles::spec_style_bold(s)
}

// @interpret spec_style_underline
spec fn spec_style_underline(s: anstyle::Style) -> anstyle::Style {
    crate::builder::Styles::spec_style_underline(s)
}

// @interpret spec_style_fg_color
spec fn spec_style_fg_color(s: anstyle::Style, c: Option<anstyle::Color>) -> anstyle::Style {
    crate::builder::Styles::spec_style_fg_color(s, c)
}

// The context of an error, by kind. The verified crate keeps the list of entries (`spec_context()`,
// in the order they were added), as the code does; gold wants "what `Error::get` looks up", which is
// the first entry of a kind.
// @interpret spec_error_context
#[cfg(feature = "error-context")]
spec fn spec_error_context<F: crate::error::ErrorFormatter>(e: &crate::error::Error<F>) -> vstd::map::Map<crate::error::ContextKind, crate::error::ContextValue> {
    crate::gold_check::first_entries(e.spec_context())
}

// The value of type `T` in an extension map, and the empty map (`Extensions::default()`).
// @interpret spec_ext_get
spec fn spec_ext_get<T>(e: crate::builder::Extensions) -> Option<T> {
    crate::trusted::spec_ext_get::<T>(e)
}

// @interpret spec_empty_extensions
spec fn spec_empty_extensions() -> crate::builder::Extensions {
    crate::trusted::spec_ext_empty()
}

// ---- Settings: one `bool` per setting (verified crate) or a set of settings (gold) ----------
// Both models read the same bits. The lemmas prove once that the two agree and that updating one
// setting means the same in both; the obligations on `Command` use the lemmas instead of the
// definitions (hidden there: with 32 settings and two flag sets per command, unfolding them in
// every obligation exhausts the solver).

spec fn setting_of(s: crate::builder::command::CommandSettings, c: gold_defs::CommandSetting) -> bool {
    match c {
        gold_defs::CommandSetting::IgnoreErrors => s.ignore_errors,
        gold_defs::CommandSetting::AllowHyphenValues => s.allow_hyphen_values,
        gold_defs::CommandSetting::AllowNegativeNumbers => s.allow_negative_numbers,
        gold_defs::CommandSetting::AllArgsOverrideSelf => s.all_args_override_self,
        gold_defs::CommandSetting::AllowMissingPositional => s.allow_missing_positional,
        gold_defs::CommandSetting::TrailingVarArg => s.trailing_var_arg,
        gold_defs::CommandSetting::DontDelimitTrailingValues => s.dont_delimit_trailing_values,
        gold_defs::CommandSetting::InferLongArgs => s.infer_long_args,
        gold_defs::CommandSetting::InferSubcommands => s.infer_subcommands,
        gold_defs::CommandSetting::SubcommandRequired => s.subcommand_required,
        gold_defs::CommandSetting::AllowExternalSubcommands => s.allow_external_subcommands,
        gold_defs::CommandSetting::Multicall => s.multicall,
        gold_defs::CommandSetting::SubcommandsNegateReqs => s.subcommands_negate_reqs,
        gold_defs::CommandSetting::ArgsNegateSubcommands => s.args_negate_subcommands,
        gold_defs::CommandSetting::SubcommandPrecedenceOverArg => s.subcommand_precedence_over_arg,
        gold_defs::CommandSetting::FlattenHelp => s.flatten_help,
        gold_defs::CommandSetting::ArgRequiredElseHelp => s.arg_required_else_help,
        gold_defs::CommandSetting::NextLineHelp => s.next_line_help,
        gold_defs::CommandSetting::DisableColoredHelp => s.disable_colored_help,
        gold_defs::CommandSetting::DisableHelpFlag => s.disable_help_flag,
        gold_defs::CommandSetting::DisableHelpSubcommand => s.disable_help_subcommand,
        gold_defs::CommandSetting::DisableVersionFlag => s.disable_version_flag,
        gold_defs::CommandSetting::PropagateVersion => s.propagate_version,
        gold_defs::CommandSetting::Hidden => s.hidden,
        gold_defs::CommandSetting::HidePossibleValues => s.hide_possible_values,
        gold_defs::CommandSetting::HelpExpected => s.help_expected,
        gold_defs::CommandSetting::NoBinaryName => s.no_binary_name,
        gold_defs::CommandSetting::ColorAuto => s.color_auto,
        gold_defs::CommandSetting::ColorAlways => s.color_always,
        gold_defs::CommandSetting::ColorNever => s.color_never,
        gold_defs::CommandSetting::Built => s.built,
        gold_defs::CommandSetting::BinNameBuilt => s.bin_name_built,
    }
}

spec fn with_bool(s: crate::builder::command::CommandSettings, c: gold_defs::CommandSetting, yes: bool) -> crate::builder::command::CommandSettings {
    match c {
        gold_defs::CommandSetting::IgnoreErrors => crate::builder::command::CommandSettings { ignore_errors: yes, ..s },
        gold_defs::CommandSetting::AllowHyphenValues => crate::builder::command::CommandSettings { allow_hyphen_values: yes, ..s },
        gold_defs::CommandSetting::AllowNegativeNumbers => crate::builder::command::CommandSettings { allow_negative_numbers: yes, ..s },
        gold_defs::CommandSetting::AllArgsOverrideSelf => crate::builder::command::CommandSettings { all_args_override_self: yes, ..s },
        gold_defs::CommandSetting::AllowMissingPositional => crate::builder::command::CommandSettings { allow_missing_positional: yes, ..s },
        gold_defs::CommandSetting::TrailingVarArg => crate::builder::command::CommandSettings { trailing_var_arg: yes, ..s },
        gold_defs::CommandSetting::DontDelimitTrailingValues => crate::builder::command::CommandSettings { dont_delimit_trailing_values: yes, ..s },
        gold_defs::CommandSetting::InferLongArgs => crate::builder::command::CommandSettings { infer_long_args: yes, ..s },
        gold_defs::CommandSetting::InferSubcommands => crate::builder::command::CommandSettings { infer_subcommands: yes, ..s },
        gold_defs::CommandSetting::SubcommandRequired => crate::builder::command::CommandSettings { subcommand_required: yes, ..s },
        gold_defs::CommandSetting::AllowExternalSubcommands => crate::builder::command::CommandSettings { allow_external_subcommands: yes, ..s },
        gold_defs::CommandSetting::Multicall => crate::builder::command::CommandSettings { multicall: yes, ..s },
        gold_defs::CommandSetting::SubcommandsNegateReqs => crate::builder::command::CommandSettings { subcommands_negate_reqs: yes, ..s },
        gold_defs::CommandSetting::ArgsNegateSubcommands => crate::builder::command::CommandSettings { args_negate_subcommands: yes, ..s },
        gold_defs::CommandSetting::SubcommandPrecedenceOverArg => crate::builder::command::CommandSettings { subcommand_precedence_over_arg: yes, ..s },
        gold_defs::CommandSetting::FlattenHelp => crate::builder::command::CommandSettings { flatten_help: yes, ..s },
        gold_defs::CommandSetting::ArgRequiredElseHelp => crate::builder::command::CommandSettings { arg_required_else_help: yes, ..s },
        gold_defs::CommandSetting::NextLineHelp => crate::builder::command::CommandSettings { next_line_help: yes, ..s },
        gold_defs::CommandSetting::DisableColoredHelp => crate::builder::command::CommandSettings { disable_colored_help: yes, ..s },
        gold_defs::CommandSetting::DisableHelpFlag => crate::builder::command::CommandSettings { disable_help_flag: yes, ..s },
        gold_defs::CommandSetting::DisableHelpSubcommand => crate::builder::command::CommandSettings { disable_help_subcommand: yes, ..s },
        gold_defs::CommandSetting::DisableVersionFlag => crate::builder::command::CommandSettings { disable_version_flag: yes, ..s },
        gold_defs::CommandSetting::PropagateVersion => crate::builder::command::CommandSettings { propagate_version: yes, ..s },
        gold_defs::CommandSetting::Hidden => crate::builder::command::CommandSettings { hidden: yes, ..s },
        gold_defs::CommandSetting::HidePossibleValues => crate::builder::command::CommandSettings { hide_possible_values: yes, ..s },
        gold_defs::CommandSetting::HelpExpected => crate::builder::command::CommandSettings { help_expected: yes, ..s },
        gold_defs::CommandSetting::NoBinaryName => crate::builder::command::CommandSettings { no_binary_name: yes, ..s },
        gold_defs::CommandSetting::ColorAuto => crate::builder::command::CommandSettings { color_auto: yes, ..s },
        gold_defs::CommandSetting::ColorAlways => crate::builder::command::CommandSettings { color_always: yes, ..s },
        gold_defs::CommandSetting::ColorNever => crate::builder::command::CommandSettings { color_never: yes, ..s },
        gold_defs::CommandSetting::Built => crate::builder::command::CommandSettings { built: yes, ..s },
        gold_defs::CommandSetting::BinNameBuilt => crate::builder::command::CommandSettings { bin_name_built: yes, ..s },
    }
}

#[verifier::spinoff_prover]
proof fn lemma_app_flags(f: crate::builder::app_settings::AppFlags, c: gold_defs::CommandSetting)
    ensures
        f.gv().contains(c.spec_app()) == setting_of(crate::builder::command::CommandSettings::spec_from_flags(f), c),
{
}

// One lemma per setting: 32 x 32 cases are too many for one query.
#[verifier::spinoff_prover]
proof fn lemma_with_ignore_errors(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::IgnoreErrors, yes), d) == if d == gold_defs::CommandSetting::IgnoreErrors { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_allow_hyphen_values(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::AllowHyphenValues, yes), d) == if d == gold_defs::CommandSetting::AllowHyphenValues { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_allow_negative_numbers(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::AllowNegativeNumbers, yes), d) == if d == gold_defs::CommandSetting::AllowNegativeNumbers { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_all_args_override_self(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::AllArgsOverrideSelf, yes), d) == if d == gold_defs::CommandSetting::AllArgsOverrideSelf { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_allow_missing_positional(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::AllowMissingPositional, yes), d) == if d == gold_defs::CommandSetting::AllowMissingPositional { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_trailing_var_arg(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::TrailingVarArg, yes), d) == if d == gold_defs::CommandSetting::TrailingVarArg { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_dont_delimit_trailing_values(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::DontDelimitTrailingValues, yes), d) == if d == gold_defs::CommandSetting::DontDelimitTrailingValues { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_infer_long_args(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::InferLongArgs, yes), d) == if d == gold_defs::CommandSetting::InferLongArgs { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_infer_subcommands(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::InferSubcommands, yes), d) == if d == gold_defs::CommandSetting::InferSubcommands { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_subcommand_required(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::SubcommandRequired, yes), d) == if d == gold_defs::CommandSetting::SubcommandRequired { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_allow_external_subcommands(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::AllowExternalSubcommands, yes), d) == if d == gold_defs::CommandSetting::AllowExternalSubcommands { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_multicall(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::Multicall, yes), d) == if d == gold_defs::CommandSetting::Multicall { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_subcommands_negate_reqs(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::SubcommandsNegateReqs, yes), d) == if d == gold_defs::CommandSetting::SubcommandsNegateReqs { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_args_negate_subcommands(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::ArgsNegateSubcommands, yes), d) == if d == gold_defs::CommandSetting::ArgsNegateSubcommands { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_subcommand_precedence_over_arg(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::SubcommandPrecedenceOverArg, yes), d) == if d == gold_defs::CommandSetting::SubcommandPrecedenceOverArg { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_flatten_help(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::FlattenHelp, yes), d) == if d == gold_defs::CommandSetting::FlattenHelp { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_arg_required_else_help(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::ArgRequiredElseHelp, yes), d) == if d == gold_defs::CommandSetting::ArgRequiredElseHelp { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_next_line_help(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::NextLineHelp, yes), d) == if d == gold_defs::CommandSetting::NextLineHelp { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_disable_colored_help(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::DisableColoredHelp, yes), d) == if d == gold_defs::CommandSetting::DisableColoredHelp { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_disable_help_flag(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::DisableHelpFlag, yes), d) == if d == gold_defs::CommandSetting::DisableHelpFlag { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_disable_help_subcommand(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::DisableHelpSubcommand, yes), d) == if d == gold_defs::CommandSetting::DisableHelpSubcommand { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_disable_version_flag(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::DisableVersionFlag, yes), d) == if d == gold_defs::CommandSetting::DisableVersionFlag { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_propagate_version(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::PropagateVersion, yes), d) == if d == gold_defs::CommandSetting::PropagateVersion { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_hidden(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::Hidden, yes), d) == if d == gold_defs::CommandSetting::Hidden { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_hide_possible_values(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::HidePossibleValues, yes), d) == if d == gold_defs::CommandSetting::HidePossibleValues { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_help_expected(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::HelpExpected, yes), d) == if d == gold_defs::CommandSetting::HelpExpected { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_no_binary_name(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::NoBinaryName, yes), d) == if d == gold_defs::CommandSetting::NoBinaryName { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_color_auto(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::ColorAuto, yes), d) == if d == gold_defs::CommandSetting::ColorAuto { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_color_always(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::ColorAlways, yes), d) == if d == gold_defs::CommandSetting::ColorAlways { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_color_never(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::ColorNever, yes), d) == if d == gold_defs::CommandSetting::ColorNever { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_built(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::Built, yes), d) == if d == gold_defs::CommandSetting::Built { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_bin_name_built(s: crate::builder::command::CommandSettings, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, gold_defs::CommandSetting::BinNameBuilt, yes), d) == if d == gold_defs::CommandSetting::BinNameBuilt { yes } else { setting_of(s, d) },
{
}

#[verifier::spinoff_prover]
proof fn lemma_with_bool(s: crate::builder::command::CommandSettings, c: gold_defs::CommandSetting, yes: bool, d: gold_defs::CommandSetting)
    ensures
        setting_of(with_bool(s, c, yes), d) == if d == c { yes } else { setting_of(s, d) },
{
    hide(setting_of);
    hide(with_bool);
    match c {
        gold_defs::CommandSetting::IgnoreErrors => lemma_with_ignore_errors(s, yes, d),
        gold_defs::CommandSetting::AllowHyphenValues => lemma_with_allow_hyphen_values(s, yes, d),
        gold_defs::CommandSetting::AllowNegativeNumbers => lemma_with_allow_negative_numbers(s, yes, d),
        gold_defs::CommandSetting::AllArgsOverrideSelf => lemma_with_all_args_override_self(s, yes, d),
        gold_defs::CommandSetting::AllowMissingPositional => lemma_with_allow_missing_positional(s, yes, d),
        gold_defs::CommandSetting::TrailingVarArg => lemma_with_trailing_var_arg(s, yes, d),
        gold_defs::CommandSetting::DontDelimitTrailingValues => lemma_with_dont_delimit_trailing_values(s, yes, d),
        gold_defs::CommandSetting::InferLongArgs => lemma_with_infer_long_args(s, yes, d),
        gold_defs::CommandSetting::InferSubcommands => lemma_with_infer_subcommands(s, yes, d),
        gold_defs::CommandSetting::SubcommandRequired => lemma_with_subcommand_required(s, yes, d),
        gold_defs::CommandSetting::AllowExternalSubcommands => lemma_with_allow_external_subcommands(s, yes, d),
        gold_defs::CommandSetting::Multicall => lemma_with_multicall(s, yes, d),
        gold_defs::CommandSetting::SubcommandsNegateReqs => lemma_with_subcommands_negate_reqs(s, yes, d),
        gold_defs::CommandSetting::ArgsNegateSubcommands => lemma_with_args_negate_subcommands(s, yes, d),
        gold_defs::CommandSetting::SubcommandPrecedenceOverArg => lemma_with_subcommand_precedence_over_arg(s, yes, d),
        gold_defs::CommandSetting::FlattenHelp => lemma_with_flatten_help(s, yes, d),
        gold_defs::CommandSetting::ArgRequiredElseHelp => lemma_with_arg_required_else_help(s, yes, d),
        gold_defs::CommandSetting::NextLineHelp => lemma_with_next_line_help(s, yes, d),
        gold_defs::CommandSetting::DisableColoredHelp => lemma_with_disable_colored_help(s, yes, d),
        gold_defs::CommandSetting::DisableHelpFlag => lemma_with_disable_help_flag(s, yes, d),
        gold_defs::CommandSetting::DisableHelpSubcommand => lemma_with_disable_help_subcommand(s, yes, d),
        gold_defs::CommandSetting::DisableVersionFlag => lemma_with_disable_version_flag(s, yes, d),
        gold_defs::CommandSetting::PropagateVersion => lemma_with_propagate_version(s, yes, d),
        gold_defs::CommandSetting::Hidden => lemma_with_hidden(s, yes, d),
        gold_defs::CommandSetting::HidePossibleValues => lemma_with_hide_possible_values(s, yes, d),
        gold_defs::CommandSetting::HelpExpected => lemma_with_help_expected(s, yes, d),
        gold_defs::CommandSetting::NoBinaryName => lemma_with_no_binary_name(s, yes, d),
        gold_defs::CommandSetting::ColorAuto => lemma_with_color_auto(s, yes, d),
        gold_defs::CommandSetting::ColorAlways => lemma_with_color_always(s, yes, d),
        gold_defs::CommandSetting::ColorNever => lemma_with_color_never(s, yes, d),
        gold_defs::CommandSetting::Built => lemma_with_built(s, yes, d),
        gold_defs::CommandSetting::BinNameBuilt => lemma_with_bin_name_built(s, yes, d),
    }
}

proof fn lemma_gold_settings(a: crate::builder::command::Command, d: gold_defs::CommandSetting)
    ensures
        a.gv().settings.contains(d) == setting_of(a@.settings, d),
        a.gv().g_settings.contains(d) == setting_of(a@.g_settings, d),
{
    lemma_app_flags(a.settings, d);
    lemma_app_flags(a.g_settings, d);
}

// Equal in the verified model: equal in the gold model.
broadcast proof fn lemma_same_settings(a: crate::builder::command::Command, b: crate::builder::command::Command)
    requires
        a@.settings == b@.settings,
    ensures
        #[trigger] a.gv().settings == #[trigger] b.gv().settings,
{
    assert forall|d: gold_defs::CommandSetting| a.gv().settings.contains(d) == b.gv().settings.contains(d) by {
        lemma_gold_settings(a, d);
        lemma_gold_settings(b, d);
    }
    assert(a.gv().settings =~= b.gv().settings);
}

broadcast proof fn lemma_same_g_settings(a: crate::builder::command::Command, b: crate::builder::command::Command)
    requires
        a@.g_settings == b@.g_settings,
    ensures
        #[trigger] a.gv().g_settings == #[trigger] b.gv().g_settings,
{
    assert forall|d: gold_defs::CommandSetting| a.gv().g_settings.contains(d) == b.gv().g_settings.contains(d) by {
        lemma_gold_settings(a, d);
        lemma_gold_settings(b, d);
    }
    assert(a.gv().g_settings =~= b.gv().g_settings);
}

// `r` is `a` with setting `c` switched, in both models.
#[verifier::spinoff_prover]
proof fn lemma_with_setting(a: crate::builder::command::Command, r: crate::builder::command::Command, c: gold_defs::CommandSetting, yes: bool)
    requires
        r@.settings == with_bool(a@.settings, c, yes),
    ensures
        r.gv().settings == a.gv().with_setting(c, yes).settings,
{
    assert forall|d: gold_defs::CommandSetting| r.gv().settings.contains(d) == a.gv().with_setting(c, yes).settings.contains(d) by {
        lemma_gold_settings(a, d);
        lemma_gold_settings(r, d);
        lemma_with_bool(a@.settings, c, yes, d);
    }
    assert(r.gv().settings =~= a.gv().with_setting(c, yes).settings);
}

#[verifier::spinoff_prover]
proof fn lemma_with_global_setting(a: crate::builder::command::Command, r: crate::builder::command::Command, c: gold_defs::CommandSetting, yes: bool)
    requires
        r@.settings == with_bool(a@.settings, c, yes),
        r@.g_settings == with_bool(a@.g_settings, c, yes),
    ensures
        r.gv().settings == a.gv().with_global_setting(c, yes).settings,
        r.gv().g_settings == a.gv().with_global_setting(c, yes).g_settings,
{
    lemma_with_setting(a, r, c, yes);
    assert forall|d: gold_defs::CommandSetting| r.gv().g_settings.contains(d) == a.gv().with_global_setting(c, yes).g_settings.contains(d) by {
        lemma_gold_settings(a, d);
        lemma_gold_settings(r, d);
        lemma_with_bool(a@.g_settings, c, yes, d);
    }
    assert(r.gv().g_settings =~= a.gv().with_global_setting(c, yes).g_settings);
}

// The crate-internal methods take an `AppSettings`, which the verified contracts name directly.
#[verifier::spinoff_prover]
proof fn lemma_with_app(a: crate::builder::app_settings::AppFlags, r: crate::builder::app_settings::AppFlags, s: crate::builder::app_settings::AppSettings, yes: bool, sa: ISet<gold_defs::CommandSetting>, sr: ISet<gold_defs::CommandSetting>)
    requires
        forall|t: crate::builder::app_settings::AppSettings| #[trigger] r.spec_is_set(t) == if t == s { yes } else { a.spec_is_set(t) },
        forall|d: gold_defs::CommandSetting| #[trigger] sa.contains(d) == a.gv().contains(d.spec_app()),
        forall|d: gold_defs::CommandSetting| #[trigger] sr.contains(d) == r.gv().contains(d.spec_app()),
    ensures
        sr == if yes { sa.insert(s.gold_spec_view()) } else { sa.remove(s.gold_spec_view()) },
{
    assert forall|d: gold_defs::CommandSetting| #[trigger] sr.contains(d) == (if d == s.gold_spec_view() { yes } else { sa.contains(d) }) by {
        let t = d.spec_app();
        assert(a.gv().contains(t) == a.spec_is_set(t));
        assert(r.gv().contains(t) == r.spec_is_set(t));
        assert(t == s <==> d == s.gold_spec_view());
    }
    assert(sr =~= if yes { sa.insert(s.gold_spec_view()) } else { sa.remove(s.gold_spec_view()) });
}

proof fn lemma_is_set(a: crate::builder::command::Command, s: crate::builder::app_settings::AppSettings)
    ensures
        a.gv().settings.contains(s.gold_spec_view()) == a.settings.spec_is_set(s),
        a.gv().g_settings.contains(s.gold_spec_view()) == a.g_settings.spec_is_set(s),
{
    assert(s.gold_spec_view().spec_app() == s);
}

broadcast proof fn lemma_app_flag_set(f: crate::builder::app_settings::AppFlags, s: crate::builder::app_settings::AppSettings)
    ensures
        #[trigger] f.gv().contains(s) == f.spec_is_set(s),
{
}

broadcast proof fn lemma_arg_flag_set(f: crate::builder::arg_settings::ArgFlags, s: crate::builder::arg_settings::ArgSettings)
    ensures
        #[trigger] f.gv().contains(s) == f.spec_is_set(s),
{
}

// @hint *__AppFlags__* before
proof {
    broadcast use lemma_app_flag_set;
}

// @hint *__ArgFlags__* before
proof {
    broadcast use lemma_arg_flag_set;
}

// @hint *__Arg__*setting before
proof {
    broadcast use lemma_arg_flag_set;
}

// @hide *__Command__* crate::builder::command::CommandSettings::spec_from_flags
// @hide *__Command__* gold_defs::CommandSetting::spec_app
// @hide *__Command__* <crate::builder::app_settings::AppFlags as GoldView>::gv

// @hint *__Command__* before
proof {
    broadcast use {lemma_same_settings, lemma_same_g_settings};
}

// One setting, for the getters (`is_hide_set`, ...).
broadcast proof fn lemma_gold_settings_contains(a: crate::builder::command::Command, d: gold_defs::CommandSetting)
    ensures
        #[trigger] a.gv().settings.contains(d) == setting_of(a@.settings, d),
{
    lemma_gold_settings(a, d);
}

broadcast proof fn lemma_gold_g_settings_contains(a: crate::builder::command::Command, d: gold_defs::CommandSetting)
    ensures
        #[trigger] a.gv().g_settings.contains(d) == setting_of(a@.g_settings, d),
{
    lemma_gold_settings(a, d);
}

// @hint *__Command__is_* before
proof {
    broadcast use {lemma_gold_settings_contains, lemma_gold_g_settings_contains};
}

// @hint *__Command__get_color before
proof {
    broadcast use {lemma_gold_settings_contains, lemma_gold_g_settings_contains};
}

// No setting on.
proof fn lemma_no_settings(a: crate::builder::command::Command)
    requires
        a@.settings == crate::builder::command::CommandSettings::spec_none(),
        a@.g_settings == crate::builder::command::CommandSettings::spec_none(),
    ensures
        a.gv().settings == ISet::<gold_defs::CommandSetting>::empty(),
        a.gv().g_settings == ISet::<gold_defs::CommandSetting>::empty(),
{
    assert forall|d: gold_defs::CommandSetting| !a.gv().settings.contains(d) && !a.gv().g_settings.contains(d) by {
        lemma_gold_settings(a, d);
    }
    assert(a.gv().settings =~= ISet::<gold_defs::CommandSetting>::empty());
    assert(a.gv().g_settings =~= ISet::<gold_defs::CommandSetting>::empty());
}

// @hint claude_implies_gold__Command__new after
proof {
    lemma_no_settings(ret);
}

// @hint claude_implies_gold__Command__Default__default after
proof {
    lemma_no_settings(ret);
}

// The stored subcommand differs from the given one only in its display order.
proof fn lemma_subcommand_added(c: crate::builder::command::Command, given: crate::builder::command::Command, r: crate::builder::command::Command)
    requires
        crate::builder::command::Command::spec_subcommand_pushed(c@, given@, r@),
    ensures
        r.gv().subcommands.last().gv() == c.gv().subcommand_as_added(given.gv()),
{
    let last = r@.subcommands.last();
    lemma_same_settings(last, given);
    lemma_same_g_settings(last, given);
}

// @hint claude_implies_gold__Command__subcommand after
proof {
    let given = choose|x: crate::builder::command::Command| #[trigger] call_ensures(Into::<crate::builder::command::Command>::into, (subcmd,), x) && crate::builder::command::Command::spec_subcommand_pushed(slf@, x@, ret@);
    lemma_subcommand_added(slf, given, ret);
}

// @hint claude_implies_gold__Command__subcommand_internal after
proof {
    lemma_subcommand_added(slf, subcmd, ret);
}

// The stored argument differs from the given one only in display order and help heading.
proof fn lemma_arg_added(c: crate::builder::command::Command, given: crate::builder::arg::Arg, r: crate::builder::command::Command)
    requires
        crate::builder::command::Command::spec_arg_pushed(c@, given@, r@),
    ensures
        r.gv().args.last().gv() == c.gv().arg_as_added(given.gv()),
{
    broadcast use lemma_arg_flag_set;
}

// @hint claude_implies_gold__Command__arg after
proof {
    let given = choose|x: crate::builder::arg::Arg| #[trigger] call_ensures(Into::<crate::builder::arg::Arg>::into, (a,), x) && crate::builder::command::Command::spec_arg_pushed(slf@, x@, ret@);
    lemma_arg_added(slf, given, ret);
}

// @hint claude_implies_gold__Command__arg_internal after
proof {
    assert(crate::builder::command::Command::spec_arg_pushed(pre@, arg@, slf@));
    lemma_arg_added(pre, arg, *slf);
}

// @hide claude_implies_gold__Command__arg* <crate::builder::arg_settings::ArgFlags as GoldView>::gv

// @hint claude_implies_gold__Command__is_set after
proof {
    lemma_is_set(*slf, s);
}

// @hint claude_implies_gold__Command__setting after
proof {
    lemma_with_app(slf.settings, ret.settings, setting, true, slf.gv().settings, ret.gv().settings);
}

// @hint claude_implies_gold__Command__unset_setting after
proof {
    lemma_with_app(slf.settings, ret.settings, setting, false, slf.gv().settings, ret.gv().settings);
}

// @hint claude_implies_gold__Command__global_setting after
proof {
    lemma_with_app(slf.settings, ret.settings, setting, true, slf.gv().settings, ret.gv().settings);
    lemma_with_app(slf.g_settings, ret.g_settings, setting, true, slf.gv().g_settings, ret.gv().g_settings);
}

// @hint claude_implies_gold__Command__unset_global_setting after
proof {
    lemma_with_app(slf.settings, ret.settings, setting, false, slf.gv().settings, ret.gv().settings);
    lemma_with_app(slf.g_settings, ret.g_settings, setting, false, slf.gv().g_settings, ret.gv().g_settings);
}

// @hint claude_implies_gold__Command__no_binary_name after
proof {
    lemma_with_global_setting(slf, ret, gold_defs::CommandSetting::NoBinaryName, yes);
}

// @hint claude_implies_gold__Command__ignore_errors after
proof {
    lemma_with_global_setting(slf, ret, gold_defs::CommandSetting::IgnoreErrors, yes);
}

// @hint claude_implies_gold__Command__args_override_self after
proof {
    lemma_with_global_setting(slf, ret, gold_defs::CommandSetting::AllArgsOverrideSelf, yes);
}

// @hint claude_implies_gold__Command__dont_delimit_trailing_values after
proof {
    lemma_with_global_setting(slf, ret, gold_defs::CommandSetting::DontDelimitTrailingValues, yes);
}

// @hint claude_implies_gold__Command__disable_version_flag after
proof {
    lemma_with_global_setting(slf, ret, gold_defs::CommandSetting::DisableVersionFlag, yes);
}

// @hint claude_implies_gold__Command__propagate_version after
proof {
    lemma_with_global_setting(slf, ret, gold_defs::CommandSetting::PropagateVersion, yes);
}

// @hint claude_implies_gold__Command__next_line_help after
proof {
    lemma_with_global_setting(slf, ret, gold_defs::CommandSetting::NextLineHelp, yes);
}

// @hint claude_implies_gold__Command__disable_help_flag after
proof {
    lemma_with_global_setting(slf, ret, gold_defs::CommandSetting::DisableHelpFlag, yes);
}

// @hint claude_implies_gold__Command__disable_help_subcommand after
proof {
    lemma_with_global_setting(slf, ret, gold_defs::CommandSetting::DisableHelpSubcommand, yes);
}

// @hint claude_implies_gold__Command__disable_colored_help after
proof {
    lemma_with_global_setting(slf, ret, gold_defs::CommandSetting::DisableColoredHelp, yes);
}

// @hint claude_implies_gold__Command__help_expected after
proof {
    lemma_with_global_setting(slf, ret, gold_defs::CommandSetting::HelpExpected, yes);
}

// @hint claude_implies_gold__Command__hide_possible_values after
proof {
    lemma_with_global_setting(slf, ret, gold_defs::CommandSetting::HidePossibleValues, yes);
}

// @hint claude_implies_gold__Command__infer_long_args after
proof {
    lemma_with_global_setting(slf, ret, gold_defs::CommandSetting::InferLongArgs, yes);
}

// @hint claude_implies_gold__Command__infer_subcommands after
proof {
    lemma_with_global_setting(slf, ret, gold_defs::CommandSetting::InferSubcommands, yes);
}

// @hint claude_implies_gold__Command__flatten_help after
proof {
    lemma_with_setting(slf, ret, gold_defs::CommandSetting::FlattenHelp, yes);
}

// @hint claude_implies_gold__Command__arg_required_else_help after
proof {
    lemma_with_setting(slf, ret, gold_defs::CommandSetting::ArgRequiredElseHelp, yes);
}

// @hint claude_implies_gold__Command__allow_hyphen_values after
proof {
    lemma_with_setting(slf, ret, gold_defs::CommandSetting::AllowHyphenValues, yes);
}

// @hint claude_implies_gold__Command__allow_negative_numbers after
proof {
    lemma_with_setting(slf, ret, gold_defs::CommandSetting::AllowNegativeNumbers, yes);
}

// @hint claude_implies_gold__Command__trailing_var_arg after
proof {
    lemma_with_setting(slf, ret, gold_defs::CommandSetting::TrailingVarArg, yes);
}

// @hint claude_implies_gold__Command__allow_missing_positional after
proof {
    lemma_with_setting(slf, ret, gold_defs::CommandSetting::AllowMissingPositional, yes);
}

// @hint claude_implies_gold__Command__hide after
proof {
    lemma_with_setting(slf, ret, gold_defs::CommandSetting::Hidden, yes);
}

// @hint claude_implies_gold__Command__subcommand_required after
proof {
    lemma_with_setting(slf, ret, gold_defs::CommandSetting::SubcommandRequired, yes);
}

// @hint claude_implies_gold__Command__allow_external_subcommands after
proof {
    lemma_with_setting(slf, ret, gold_defs::CommandSetting::AllowExternalSubcommands, yes);
}

// @hint claude_implies_gold__Command__args_conflicts_with_subcommands after
proof {
    lemma_with_setting(slf, ret, gold_defs::CommandSetting::ArgsNegateSubcommands, yes);
}

// @hint claude_implies_gold__Command__subcommand_precedence_over_arg after
proof {
    lemma_with_setting(slf, ret, gold_defs::CommandSetting::SubcommandPrecedenceOverArg, yes);
}

// @hint claude_implies_gold__Command__subcommand_negates_reqs after
proof {
    lemma_with_setting(slf, ret, gold_defs::CommandSetting::SubcommandsNegateReqs, yes);
}

// @hint claude_implies_gold__Command__multicall after
proof {
    lemma_with_setting(slf, ret, gold_defs::CommandSetting::Multicall, yes);
}

// ---- MKeyMap -------------------------------------------------------------------------------
// `push` changes neither the cached keys nor the arguments already there.
// @hint claude_implies_gold__MKeyMap__push after
proof {
    assert(slf.gv().keys == pre.gv().keys);
    assert forall|i: int| pre.gold_keys_in_bounds() && 0 <= i < slf.gv().keys.len() implies #[trigger] slf.gv().keys[i].spec_index() < slf.gv().args.len() by {
        assert(pre.gv().keys[i].spec_index() < pre.gv().args.len());
    }
}

// `Arg::setting`/`unset_setting`, one lemma per setting (one query for all of them is too large).
proof fn lemma_arg_with_required(a: crate::builder::arg::Arg, r: crate::builder::arg::Arg, yes: bool)
    requires
        r == (crate::builder::arg::Arg { settings: r.settings, ..a }),
        forall|t: crate::builder::arg_settings::ArgSettings| #[trigger] r.settings.spec_is_set(t) == if t == crate::builder::arg_settings::ArgSettings::Required { yes } else { a.settings.spec_is_set(t) },
    ensures
        r.gv() == a.gv().with_setting(crate::builder::arg_settings::ArgSettings::Required, yes),
{
    broadcast use lemma_arg_flag_set;
}

proof fn lemma_arg_with_global(a: crate::builder::arg::Arg, r: crate::builder::arg::Arg, yes: bool)
    requires
        r == (crate::builder::arg::Arg { settings: r.settings, ..a }),
        forall|t: crate::builder::arg_settings::ArgSettings| #[trigger] r.settings.spec_is_set(t) == if t == crate::builder::arg_settings::ArgSettings::Global { yes } else { a.settings.spec_is_set(t) },
    ensures
        r.gv() == a.gv().with_setting(crate::builder::arg_settings::ArgSettings::Global, yes),
{
    broadcast use lemma_arg_flag_set;
}

proof fn lemma_arg_with_hidden(a: crate::builder::arg::Arg, r: crate::builder::arg::Arg, yes: bool)
    requires
        r == (crate::builder::arg::Arg { settings: r.settings, ..a }),
        forall|t: crate::builder::arg_settings::ArgSettings| #[trigger] r.settings.spec_is_set(t) == if t == crate::builder::arg_settings::ArgSettings::Hidden { yes } else { a.settings.spec_is_set(t) },
    ensures
        r.gv() == a.gv().with_setting(crate::builder::arg_settings::ArgSettings::Hidden, yes),
{
    broadcast use lemma_arg_flag_set;
}

proof fn lemma_arg_with_next_line_help(a: crate::builder::arg::Arg, r: crate::builder::arg::Arg, yes: bool)
    requires
        r == (crate::builder::arg::Arg { settings: r.settings, ..a }),
        forall|t: crate::builder::arg_settings::ArgSettings| #[trigger] r.settings.spec_is_set(t) == if t == crate::builder::arg_settings::ArgSettings::NextLineHelp { yes } else { a.settings.spec_is_set(t) },
    ensures
        r.gv() == a.gv().with_setting(crate::builder::arg_settings::ArgSettings::NextLineHelp, yes),
{
    broadcast use lemma_arg_flag_set;
}

proof fn lemma_arg_with_hide_possible_values(a: crate::builder::arg::Arg, r: crate::builder::arg::Arg, yes: bool)
    requires
        r == (crate::builder::arg::Arg { settings: r.settings, ..a }),
        forall|t: crate::builder::arg_settings::ArgSettings| #[trigger] r.settings.spec_is_set(t) == if t == crate::builder::arg_settings::ArgSettings::HidePossibleValues { yes } else { a.settings.spec_is_set(t) },
    ensures
        r.gv() == a.gv().with_setting(crate::builder::arg_settings::ArgSettings::HidePossibleValues, yes),
{
    broadcast use lemma_arg_flag_set;
}

proof fn lemma_arg_with_allow_hyphen_values(a: crate::builder::arg::Arg, r: crate::builder::arg::Arg, yes: bool)
    requires
        r == (crate::builder::arg::Arg { settings: r.settings, ..a }),
        forall|t: crate::builder::arg_settings::ArgSettings| #[trigger] r.settings.spec_is_set(t) == if t == crate::builder::arg_settings::ArgSettings::AllowHyphenValues { yes } else { a.settings.spec_is_set(t) },
    ensures
        r.gv() == a.gv().with_setting(crate::builder::arg_settings::ArgSettings::AllowHyphenValues, yes),
{
    broadcast use lemma_arg_flag_set;
}

proof fn lemma_arg_with_allow_negative_numbers(a: crate::builder::arg::Arg, r: crate::builder::arg::Arg, yes: bool)
    requires
        r == (crate::builder::arg::Arg { settings: r.settings, ..a }),
        forall|t: crate::builder::arg_settings::ArgSettings| #[trigger] r.settings.spec_is_set(t) == if t == crate::builder::arg_settings::ArgSettings::AllowNegativeNumbers { yes } else { a.settings.spec_is_set(t) },
    ensures
        r.gv() == a.gv().with_setting(crate::builder::arg_settings::ArgSettings::AllowNegativeNumbers, yes),
{
    broadcast use lemma_arg_flag_set;
}

proof fn lemma_arg_with_require_equals(a: crate::builder::arg::Arg, r: crate::builder::arg::Arg, yes: bool)
    requires
        r == (crate::builder::arg::Arg { settings: r.settings, ..a }),
        forall|t: crate::builder::arg_settings::ArgSettings| #[trigger] r.settings.spec_is_set(t) == if t == crate::builder::arg_settings::ArgSettings::RequireEquals { yes } else { a.settings.spec_is_set(t) },
    ensures
        r.gv() == a.gv().with_setting(crate::builder::arg_settings::ArgSettings::RequireEquals, yes),
{
    broadcast use lemma_arg_flag_set;
}

proof fn lemma_arg_with_last(a: crate::builder::arg::Arg, r: crate::builder::arg::Arg, yes: bool)
    requires
        r == (crate::builder::arg::Arg { settings: r.settings, ..a }),
        forall|t: crate::builder::arg_settings::ArgSettings| #[trigger] r.settings.spec_is_set(t) == if t == crate::builder::arg_settings::ArgSettings::Last { yes } else { a.settings.spec_is_set(t) },
    ensures
        r.gv() == a.gv().with_setting(crate::builder::arg_settings::ArgSettings::Last, yes),
{
    broadcast use lemma_arg_flag_set;
}

proof fn lemma_arg_with_trailing_var_arg(a: crate::builder::arg::Arg, r: crate::builder::arg::Arg, yes: bool)
    requires
        r == (crate::builder::arg::Arg { settings: r.settings, ..a }),
        forall|t: crate::builder::arg_settings::ArgSettings| #[trigger] r.settings.spec_is_set(t) == if t == crate::builder::arg_settings::ArgSettings::TrailingVarArg { yes } else { a.settings.spec_is_set(t) },
    ensures
        r.gv() == a.gv().with_setting(crate::builder::arg_settings::ArgSettings::TrailingVarArg, yes),
{
    broadcast use lemma_arg_flag_set;
}

proof fn lemma_arg_with_hide_default_value(a: crate::builder::arg::Arg, r: crate::builder::arg::Arg, yes: bool)
    requires
        r == (crate::builder::arg::Arg { settings: r.settings, ..a }),
        forall|t: crate::builder::arg_settings::ArgSettings| #[trigger] r.settings.spec_is_set(t) == if t == crate::builder::arg_settings::ArgSettings::HideDefaultValue { yes } else { a.settings.spec_is_set(t) },
    ensures
        r.gv() == a.gv().with_setting(crate::builder::arg_settings::ArgSettings::HideDefaultValue, yes),
{
    broadcast use lemma_arg_flag_set;
}

proof fn lemma_arg_with_ignore_case(a: crate::builder::arg::Arg, r: crate::builder::arg::Arg, yes: bool)
    requires
        r == (crate::builder::arg::Arg { settings: r.settings, ..a }),
        forall|t: crate::builder::arg_settings::ArgSettings| #[trigger] r.settings.spec_is_set(t) == if t == crate::builder::arg_settings::ArgSettings::IgnoreCase { yes } else { a.settings.spec_is_set(t) },
    ensures
        r.gv() == a.gv().with_setting(crate::builder::arg_settings::ArgSettings::IgnoreCase, yes),
{
    broadcast use lemma_arg_flag_set;
}

#[cfg(feature = "env")]
proof fn lemma_arg_with_hide_env(a: crate::builder::arg::Arg, r: crate::builder::arg::Arg, yes: bool)
    requires
        r == (crate::builder::arg::Arg { settings: r.settings, ..a }),
        forall|t: crate::builder::arg_settings::ArgSettings| #[trigger] r.settings.spec_is_set(t) == if t == crate::builder::arg_settings::ArgSettings::HideEnv { yes } else { a.settings.spec_is_set(t) },
    ensures
        r.gv() == a.gv().with_setting(crate::builder::arg_settings::ArgSettings::HideEnv, yes),
{
    broadcast use lemma_arg_flag_set;
}

#[cfg(feature = "env")]
proof fn lemma_arg_with_hide_env_values(a: crate::builder::arg::Arg, r: crate::builder::arg::Arg, yes: bool)
    requires
        r == (crate::builder::arg::Arg { settings: r.settings, ..a }),
        forall|t: crate::builder::arg_settings::ArgSettings| #[trigger] r.settings.spec_is_set(t) == if t == crate::builder::arg_settings::ArgSettings::HideEnvValues { yes } else { a.settings.spec_is_set(t) },
    ensures
        r.gv() == a.gv().with_setting(crate::builder::arg_settings::ArgSettings::HideEnvValues, yes),
{
    broadcast use lemma_arg_flag_set;
}

proof fn lemma_arg_with_hidden_short_help(a: crate::builder::arg::Arg, r: crate::builder::arg::Arg, yes: bool)
    requires
        r == (crate::builder::arg::Arg { settings: r.settings, ..a }),
        forall|t: crate::builder::arg_settings::ArgSettings| #[trigger] r.settings.spec_is_set(t) == if t == crate::builder::arg_settings::ArgSettings::HiddenShortHelp { yes } else { a.settings.spec_is_set(t) },
    ensures
        r.gv() == a.gv().with_setting(crate::builder::arg_settings::ArgSettings::HiddenShortHelp, yes),
{
    broadcast use lemma_arg_flag_set;
}

proof fn lemma_arg_with_hidden_long_help(a: crate::builder::arg::Arg, r: crate::builder::arg::Arg, yes: bool)
    requires
        r == (crate::builder::arg::Arg { settings: r.settings, ..a }),
        forall|t: crate::builder::arg_settings::ArgSettings| #[trigger] r.settings.spec_is_set(t) == if t == crate::builder::arg_settings::ArgSettings::HiddenLongHelp { yes } else { a.settings.spec_is_set(t) },
    ensures
        r.gv() == a.gv().with_setting(crate::builder::arg_settings::ArgSettings::HiddenLongHelp, yes),
{
    broadcast use lemma_arg_flag_set;
}

proof fn lemma_arg_with_exclusive(a: crate::builder::arg::Arg, r: crate::builder::arg::Arg, yes: bool)
    requires
        r == (crate::builder::arg::Arg { settings: r.settings, ..a }),
        forall|t: crate::builder::arg_settings::ArgSettings| #[trigger] r.settings.spec_is_set(t) == if t == crate::builder::arg_settings::ArgSettings::Exclusive { yes } else { a.settings.spec_is_set(t) },
    ensures
        r.gv() == a.gv().with_setting(crate::builder::arg_settings::ArgSettings::Exclusive, yes),
{
    broadcast use lemma_arg_flag_set;
}

proof fn lemma_arg_with(a: crate::builder::arg::Arg, r: crate::builder::arg::Arg, s: crate::builder::arg_settings::ArgSettings, yes: bool)
    requires
        r == (crate::builder::arg::Arg { settings: r.settings, ..a }),
        forall|t: crate::builder::arg_settings::ArgSettings| #[trigger] r.settings.spec_is_set(t) == if t == s { yes } else { a.settings.spec_is_set(t) },
    ensures
        r.gv() == a.gv().with_setting(s, yes),
{
    hide(gold_defs::ArgView::with_setting);
    hide(<crate::builder::arg::Arg as GoldView>::gv);
    match s {
        crate::builder::arg_settings::ArgSettings::Required => lemma_arg_with_required(a, r, yes),
        crate::builder::arg_settings::ArgSettings::Global => lemma_arg_with_global(a, r, yes),
        crate::builder::arg_settings::ArgSettings::Hidden => lemma_arg_with_hidden(a, r, yes),
        crate::builder::arg_settings::ArgSettings::NextLineHelp => lemma_arg_with_next_line_help(a, r, yes),
        crate::builder::arg_settings::ArgSettings::HidePossibleValues => lemma_arg_with_hide_possible_values(a, r, yes),
        crate::builder::arg_settings::ArgSettings::AllowHyphenValues => lemma_arg_with_allow_hyphen_values(a, r, yes),
        crate::builder::arg_settings::ArgSettings::AllowNegativeNumbers => lemma_arg_with_allow_negative_numbers(a, r, yes),
        crate::builder::arg_settings::ArgSettings::RequireEquals => lemma_arg_with_require_equals(a, r, yes),
        crate::builder::arg_settings::ArgSettings::Last => lemma_arg_with_last(a, r, yes),
        crate::builder::arg_settings::ArgSettings::TrailingVarArg => lemma_arg_with_trailing_var_arg(a, r, yes),
        crate::builder::arg_settings::ArgSettings::HideDefaultValue => lemma_arg_with_hide_default_value(a, r, yes),
        crate::builder::arg_settings::ArgSettings::IgnoreCase => lemma_arg_with_ignore_case(a, r, yes),
        #[cfg(feature = "env")]
        crate::builder::arg_settings::ArgSettings::HideEnv => lemma_arg_with_hide_env(a, r, yes),
        #[cfg(feature = "env")]
        crate::builder::arg_settings::ArgSettings::HideEnvValues => lemma_arg_with_hide_env_values(a, r, yes),
        crate::builder::arg_settings::ArgSettings::HiddenShortHelp => lemma_arg_with_hidden_short_help(a, r, yes),
        crate::builder::arg_settings::ArgSettings::HiddenLongHelp => lemma_arg_with_hidden_long_help(a, r, yes),
        crate::builder::arg_settings::ArgSettings::Exclusive => lemma_arg_with_exclusive(a, r, yes),
    }
}

// @hint claude_implies_gold__Arg__setting after
proof {
    lemma_arg_with(slf, ret, setting, true);
}

// @hint claude_implies_gold__Arg__unset_setting after
proof {
    lemma_arg_with(slf, ret, setting, false);
}

// @hide claude_implies_gold__Arg__*setting gold_defs::ArgView::with_setting
// @hide claude_implies_gold__Arg__*setting <crate::builder::arg::Arg as GoldView>::gv

// `Command::color`: the three color settings are cleared and one is set.
#[cfg(feature = "color")]
proof fn lemma_only_color_auto(s: crate::builder::command::CommandSettings, d: gold_defs::CommandSetting)
    ensures
        setting_of(crate::builder::command::CommandSettings { color_auto: true, color_always: false, color_never: false, ..s }, d) == (d is ColorAuto || !(d is ColorAuto || d is ColorAlways || d is ColorNever) && setting_of(s, d)),
{
}

#[cfg(feature = "color")]
proof fn lemma_only_color_always(s: crate::builder::command::CommandSettings, d: gold_defs::CommandSetting)
    ensures
        setting_of(crate::builder::command::CommandSettings { color_auto: false, color_always: true, color_never: false, ..s }, d) == (d is ColorAlways || !(d is ColorAuto || d is ColorAlways || d is ColorNever) && setting_of(s, d)),
{
}

#[cfg(feature = "color")]
proof fn lemma_only_color_never(s: crate::builder::command::CommandSettings, d: gold_defs::CommandSetting)
    ensures
        setting_of(crate::builder::command::CommandSettings { color_auto: false, color_always: false, color_never: true, ..s }, d) == (d is ColorNever || !(d is ColorAuto || d is ColorAlways || d is ColorNever) && setting_of(s, d)),
{
}

#[cfg(feature = "color")]
proof fn lemma_color_settings(s: crate::builder::command::CommandSettings, c: gold_defs::CommandSetting, d: gold_defs::CommandSetting)
    requires
        c is ColorAuto || c is ColorAlways || c is ColorNever,
    ensures
        setting_of(crate::builder::command::CommandSettings { color_auto: c is ColorAuto, color_always: c is ColorAlways, color_never: c is ColorNever, ..s }, d)
            == (d == c || !(d is ColorAuto || d is ColorAlways || d is ColorNever) && setting_of(s, d)),
{
    hide(setting_of);
    match c {
        gold_defs::CommandSetting::ColorAuto => lemma_only_color_auto(s, d),
        gold_defs::CommandSetting::ColorAlways => lemma_only_color_always(s, d),
        _ => lemma_only_color_never(s, d),
    }
}

#[cfg(feature = "color")]
proof fn lemma_color(a: crate::builder::command::Command, r: crate::builder::command::Command, c: gold_defs::CommandSetting)
    requires
        c is ColorAuto || c is ColorAlways || c is ColorNever,
        r@.settings == (crate::builder::command::CommandSettings { color_auto: c is ColorAuto, color_always: c is ColorAlways, color_never: c is ColorNever, ..a@.settings }),
        r@.g_settings == (crate::builder::command::CommandSettings { color_auto: c is ColorAuto, color_always: c is ColorAlways, color_never: c is ColorNever, ..a@.g_settings }),
    ensures
        r.gv().settings == a.gv().settings.remove(gold_defs::CommandSetting::ColorAuto).remove(gold_defs::CommandSetting::ColorAlways).remove(gold_defs::CommandSetting::ColorNever).insert(c),
        r.gv().g_settings == a.gv().g_settings.remove(gold_defs::CommandSetting::ColorAuto).remove(gold_defs::CommandSetting::ColorAlways).remove(gold_defs::CommandSetting::ColorNever).insert(c),
{
    hide(setting_of);
    hide(crate::builder::command::CommandSettings::spec_from_flags);
    hide(gold_defs::CommandSetting::spec_app);
    let x = a.gv().settings.remove(gold_defs::CommandSetting::ColorAuto).remove(gold_defs::CommandSetting::ColorAlways).remove(gold_defs::CommandSetting::ColorNever).insert(c);
    let y = a.gv().g_settings.remove(gold_defs::CommandSetting::ColorAuto).remove(gold_defs::CommandSetting::ColorAlways).remove(gold_defs::CommandSetting::ColorNever).insert(c);
    assert forall|d: gold_defs::CommandSetting| r.gv().settings.contains(d) == x.contains(d) && r.gv().g_settings.contains(d) == y.contains(d) by {
        lemma_gold_settings(a, d);
        lemma_gold_settings(r, d);
        lemma_color_settings(a@.settings, c, d);
        lemma_color_settings(a@.g_settings, c, d);
    }
    assert(r.gv().settings =~= x);
    assert(r.gv().g_settings =~= y);
}

// @hint claude_implies_gold__Command__color after
proof {
    lemma_color(slf, ret, match color {
        crate::util::color::ColorChoice::Auto => gold_defs::CommandSetting::ColorAuto,
        crate::util::color::ColorChoice::Always => gold_defs::CommandSetting::ColorAlways,
        crate::util::color::ColorChoice::Never => gold_defs::CommandSetting::ColorNever,
    });
}

// ---- Obligations that stay open (category c), with the evidence ----

// @note claude_implies_gold__Arg__From_ref__from
// Gold promises "every field the same" (`r@ == a@`); its body is `external_body`. That is false for
// `value_parser`: `ValueParser::clone` calls `clone_any` on a custom parser (builder/value_parser.rs),
// which runs the user's `Clone`. Counterexample, run against the original 4.6.10:
// verus_fixed/repro/issues/tests/arg_clone.rs (`Arg::from(&arg)` parses "value" to a different result than `arg`).
// For the lists of pairs (`aliases`, `requires`, `r_ifs`, `r_ifs_all`, `short_aliases`,
// `default_vals_ifs`) the claim is true but cannot be proved: Verus has no contract for the `Clone`
// of a tuple and rejects an assumed one ("does not support this builtin impl"). The verified
// contract states that every other field is the same, and the lengths of these lists.

// @note claude_implies_gold__Arg__aliases
// Not provable. Gold (trusted there: `external_body`) says for every `IntoIterator` that the added
// entries carry the flag the closure sets. The body is `self.aliases.extend(iter.map(closure))`,
// and vstd ties the items of `Map` to the closure only if the inner iterator follows vstd's iterator
// laws (`map_postcondition`; `obeys_prophetic_iter_laws`), which nothing says of a caller's iterator.
// The verified contract has gold's other two clauses unconditionally, and for lawful iterators (all
// of std's that vstd describes) it is stronger than gold: exactly the converted items, in order.

// @note claude_implies_gold__Arg__visible_aliases
// Not provable, for the reason given for `Arg::aliases`.

// @note claude_implies_gold__Command__aliases
// Not provable, for the reason given for `Arg::aliases`.

// @note claude_implies_gold__Command__visible_aliases
// Not provable, for the reason given for `Arg::aliases`.

// @note claude_implies_gold__Arg__requires_all
// Not provable, for the reason given for `Arg::aliases` (here the closure pairs each id with
// `ArgPredicate::IsPresent`, and `requires_ifs` consumes the `Map`).

// @note claude_implies_gold__Styles__Default__default
// Gold is wrong with the `color` feature. Its comment says "Spec for the verified configuration (no
// `color` feature)": it claims `plain()`, but `Styles::default()` is `Self::styled()`, whose `color`
// branch (builder/styling.rs, `styled`) makes headers bold and underlined, errors bold red, and so
// on; gold's own contract of `styled` says the same (`StylesView::spec_styled()`). The verified
// contract is `ret@ == Styles::spec_styled()` in both configurations, and without `color` (where
// that is `plain()`) this obligation is proved.

// ---- Uninterpreted gold functions, continued ------------------------------------------------

// Which parser a `ValueParser` holds: the same five cases; the verified crate reads them off the
// value instead of leaving them uninterpreted.
// @interpret spec_value_parser_kind
spec fn spec_value_parser_kind(vp: &crate::builder::ValueParser) -> ValueParserKind {
    match vp.spec_kind() {
        crate::builder::value_parser::ValueParserKind::Bool => ValueParserKind::Bool,
        crate::builder::value_parser::ValueParserKind::String => ValueParserKind::String,
        crate::builder::value_parser::ValueParserKind::OsString => ValueParserKind::OsString,
        crate::builder::value_parser::ValueParserKind::PathBuf => ValueParserKind::PathBuf,
        crate::builder::value_parser::ValueParserKind::Other => ValueParserKind::Other,
    }
}

// The kind of an error (`Error::kind`): the verified crate reads the field.
// @interpret spec_error_kind
spec fn spec_error_kind<F: crate::error::ErrorFormatter>(e: &crate::error::Error<F>) -> crate::error::ErrorKind {
    e.spec_kind()
}

// The id of a type (`AnyValueId::of`), the id an `AnyValue` records and the value it holds: both
// specs leave the three uninterpreted and assume the same of `AnyValue`'s functions.
// @interpret spec_type_id_of
spec fn spec_type_id_of<A: ?Sized>() -> crate::util::AnyValueId {
    crate::trusted::spec_type_of::<A>()
}

// @interpret spec_any_value_id
spec fn spec_any_value_id(v: &crate::util::AnyValue) -> crate::util::AnyValueId {
    crate::trusted::spec_any_id(*v)
}

// @interpret spec_any_value_get
spec fn spec_any_value_get<T>(v: &crate::util::AnyValue) -> Option<T> {
    crate::trusted::spec_any_get::<T>(*v)
}

// `OsStr::is_empty`: uninterpreted on both sides, the result of the std function.
// @interpret spec_os_str_is_empty
spec fn spec_os_str_is_empty(o: &std::ffi::OsStr) -> bool {
    crate::trusted::spec_os_str_is_empty(o)
}

// `str::to_lowercase`: uninterpreted on both sides, the result of the std function.
// @interpret spec_to_lowercase
spec fn spec_to_lowercase(s: Seq<char>) -> Seq<char> {
    crate::trusted::spec_to_lowercase(s)
}

// `str::to_ascii_lowercase`: the verified crate states what it is (letter by letter).
// @interpret spec_to_ascii_lowercase
spec fn spec_to_ascii_lowercase(s: Seq<char>) -> Seq<char> {
    crate::trusted::spec_to_ascii_lowercase(s)
}

// `eq_ignore_case` (without the `unicode` feature, `str::eq_ignore_ascii_case`): std documents it as
// equality of the ASCII-lowercase texts, which is what the verified crate states.
// @interpret spec_eq_ignore_case
spec fn spec_eq_ignore_case(l: Seq<char>, r: Seq<char>) -> bool {
    crate::trusted::spec_to_ascii_lowercase(l) == crate::trusted::spec_to_ascii_lowercase(r)
}

// ---- Matches ---------------------------------------------------------------------------------
// The gold spec finds an id by `Option<index>` and reads the entry at that index; the verified
// crate says which entry is the first one with the id (`spec_match`). The same entry.

proof fn matched_arg_model()
    ensures
        forall|a: crate::parser::matches::matched_arg::MatchedArg| #[trigger] a.gv() == a.spec_view(),
{
    assert forall|a: crate::parser::matches::matched_arg::MatchedArg| #[trigger] a.gv() == a.spec_view() by {
        assert(a.gv().vals =~= a.spec_view().vals);
        assert(a.gv().raw_vals =~= a.spec_view().raw_vals);
    }
}

proof fn matches_model()
    ensures
        forall|a: crate::parser::matches::matched_arg::MatchedArg| #[trigger] a.gv() == a.spec_view(),
        forall|m: crate::parser::matches::arg_matches::ArgMatches, id: Seq<char>| #![trigger m.gold_spec_find(id)] #![trigger m.spec_match(id)] #![trigger m.spec_present(id)]
            match m.gold_spec_find(id) {
                Some(i) => {
                    &&& m.spec_present(id)
                    &&& 0 <= i < m.args.spec_keys().len()
                    &&& m.spec_match(id) == Some(m.args.spec_values()[i].spec_view())
                },
                None => !m.spec_present(id) && m.spec_match(id) is None,
            },
{
    matched_arg_model();
    assert forall|m: crate::parser::matches::arg_matches::ArgMatches, id: Seq<char>| #![trigger m.gold_spec_find(id)] #![trigger m.spec_match(id)] #![trigger m.spec_present(id)]
        match m.gold_spec_find(id) {
            Some(i) => {
                &&& m.spec_present(id)
                &&& 0 <= i < m.args.spec_keys().len()
                &&& m.spec_match(id) == Some(m.args.spec_values()[i].spec_view())
            },
            None => !m.spec_present(id) && m.spec_match(id) is None,
        } by {
        let keys = m.args.spec_keys();
        let g = |k: crate::util::Id| k.gv() == id;
        let p = crate::parser::matches::arg_matches::spec_id_is(id);
        assert(forall|k: crate::util::Id| #[trigger] g(k) == p(k));
        if exists|i: int| 0 <= i < keys.len() && #[trigger] g(keys[i]) {
            let i0 = choose|i: int| 0 <= i < keys.len() && #[trigger] g(keys[i]);
            first_exists(keys, g, i0);
            assert(m.gold_spec_find(id) == gold_defs::spec_first_index(keys, g));
            let i = m.gold_spec_find(id)->0;
            assert(p(keys[i]));
            assert forall|j: int| 0 <= j < i implies !p(#[trigger] keys[j]) by {
                assert(!g(keys[j]));
            }
            assert(crate::util::flat_map::spec_is_first(keys, p, i));
            m.lemma_found(id, p, i);
        } else {
            assert(crate::util::flat_map::spec_none_is(keys, p)) by {
                assert(forall|j: int| 0 <= j < keys.len() ==> !g(#[trigger] keys[j]));
            }
            m.lemma_not_found(id, p);
        }
    }
}

/// A sequence with an element that satisfies `p` has a first one.
proof fn first_exists<T>(s: Seq<T>, p: spec_fn(T) -> bool, i: int)
    requires
        0 <= i < s.len(),
        p(s[i]),
    ensures
        exists|k: int| 0 <= k < s.len() && #[trigger] p(s[k]) && forall|j: int| 0 <= j < k ==> !#[trigger] p(s[j]),
    decreases i,
{
    if exists|j: int| 0 <= j < i && #[trigger] p(s[j]) {
        let j = choose|j: int| 0 <= j < i && #[trigger] p(s[j]);
        first_exists(s, p, j);
    }
}

// @hint *__ArgMatcher__* before
proof {
    matches_model();
}
// @hint *__MatchedArg__* before
proof {
    matched_arg_model();
}

// The gold contracts say nothing of the invariant of `FlatMap` (as many values as keys); without it
// a lookup would index `values` out of bounds. `@given` checks that nothing else is missing.
// @given claude_implies_gold__ArgMatcher__get slf.spec_matches().spec_wf()
// @given claude_implies_gold__ArgMatcher__check_explicit slf.spec_matches().spec_wf()
// @given claude_implies_gold__ArgMatcher__a* old(slf).spec_matches().spec_wf()
// @given claude_implies_gold__ArgMatcher__remove old(slf).spec_matches().spec_wf()
// @given claude_implies_gold__ArgMatcher__start* old(slf).spec_matches().spec_wf()
// @given claude_implies_gold__ArgMatcher__start_custom_group old(slf).spec_matches().spec_match(id.spec_as_str()@) matches Some(m) ==> m.type_id is None
// @given claude_implies_gold__ArgMatcher__get_mut old(slf).spec_matches().spec_wf()
// @given claude_implies_gold__ArgMatches__[giv]* slf.spec_wf()
// @given claude_implies_gold__ArgMatches__try_get* slf.spec_wf()
// @given claude_implies_gold__ArgMatches__try_contains* slf.spec_wf()
// @given claude_implies_gold__ArgMatches__try_clear* old(slf).spec_wf()
// @given claude_implies_gold__ArgMatches__try_remove* old(slf).spec_wf()
// @given claude_implies_gold__ArgMatches__remove* old(slf).spec_wf()
// (typed access: that the values are of the type recorded for the argument, or `downcast_ref` fails)
// @given claude_implies_gold__ArgMatches__get_one slf.spec_consistent(id@)
// @given claude_implies_gold__ArgMatches__get_flag slf.spec_consistent(id@)
// @given claude_implies_gold__ArgMatches__get_count slf.spec_consistent(id@)
// @given claude_implies_gold__ArgMatches__try_get_one slf.spec_consistent(id@)
// @given claude_implies_gold__ArgMatches__*remove_one old(slf).spec_consistent(id@)

proof fn known_model()
    ensures
        forall|m: crate::parser::matches::arg_matches::ArgMatches, id: Seq<char>| #[trigger] m.gold_spec_known(id) == m.spec_known(id),
        forall|m: crate::parser::matches::arg_matches::ArgMatches, name: Seq<char>| #[trigger] m.gold_spec_known_subcommand(name) == m.spec_known_subcommand(name),
{
    assert forall|m: crate::parser::matches::arg_matches::ArgMatches, id: Seq<char>| #[trigger] m.gold_spec_known(id) == m.spec_known(id) by {
        #[cfg(debug_assertions)]
        {
            let p = crate::parser::matches::arg_matches::spec_id_is(id);
            assert(forall|i: int| 0 <= i < m.valid_args@.len() ==> p(#[trigger] m.valid_args@[i]) == (m.valid_args@[i].gv() == id));
            assert(forall|i: int| 0 <= i < m.valid_args@.len() ==> (#[trigger] m.valid_args@[i].gv() == id) == p(m.valid_args@[i]));
        }
    }
    assert forall|m: crate::parser::matches::arg_matches::ArgMatches, name: Seq<char>| #[trigger] m.gold_spec_known_subcommand(name) == m.spec_known_subcommand(name) by {
        #[cfg(debug_assertions)]
        {
            assert(forall|i: int| 0 <= i < m.valid_subcommands@.len() ==> (#[trigger] m.valid_subcommands@[i]).spec_as_str()@ == m.valid_subcommands@[i].gv());
        }
    }
}

// @hint *__ArgMatches__* before
proof {
    matches_model();
    known_model();
}

// ---- Graph -----------------------------------------------------------------------------------
// The gold model of a `ChildGraph` is one sequence of (value, children) pairs, the verified one two
// sequences.

proof fn graph_model<T>(g: crate::util::graph::ChildGraph<T>)
    ensures
        g.gv().len() == g.spec_ids().len() == g.spec_children().len(),
        forall|i: int| 0 <= i < g.gv().len() ==> #[trigger] g.gv()[i] == (g.spec_ids()[i], g.spec_children()[i]),
        forall|f: spec_fn((T, Seq<usize>)) -> T| (forall|n: (T, Seq<usize>)| #[trigger] f(n) == n.0) ==>
            #[trigger] g.gv().map_values(f) == g.spec_ids(),
{
    assert forall|f: spec_fn((T, Seq<usize>)) -> T| (forall|n: (T, Seq<usize>)| #[trigger] f(n) == n.0) implies
        #[trigger] g.gv().map_values(f) == g.spec_ids() by {
        assert(g.gv().map_values(f) =~= g.spec_ids());
    }
}

/// `spec_find_key` finds the first key that equals `key`.
proof fn find_key_model<K: PartialEq>(keys: Seq<K>, key: K)
    ensures
        match gold_defs::spec_find_key(keys, &key) {
            Some(i) => crate::util::flat_map::spec_is_first(keys, crate::util::flat_map::spec_eq_to(key), i),
            None => crate::util::flat_map::spec_none_is(keys, crate::util::flat_map::spec_eq_to(key)),
        },
{
    let g = |k: K| vstd::std_specs::cmp::PartialEqSpec::eq_spec(&k, &key);
    let p = crate::util::flat_map::spec_eq_to(key);
    assert(forall|k: K| #[trigger] g(k) == p(k));
    assert(gold_defs::spec_find_key(keys, &key) == gold_defs::spec_first_index(keys, g));
    if exists|i: int| 0 <= i < keys.len() && #[trigger] g(keys[i]) {
        let i0 = choose|i: int| 0 <= i < keys.len() && #[trigger] g(keys[i]);
        first_exists(keys, g, i0);
    } else {
        assert(forall|j: int| 0 <= j < keys.len() ==> !g(#[trigger] keys[j]));
    }
}

/// Two first elements for the same predicate are the same.
proof fn first_unique<T>(s: Seq<T>, p: spec_fn(T) -> bool)
    ensures
        forall|i: int, j: int| #[trigger] crate::util::flat_map::spec_is_first(s, p, i) && #[trigger] crate::util::flat_map::spec_is_first(s, p, j) ==> i == j,
        forall|i: int| #[trigger] crate::util::flat_map::spec_is_first(s, p, i) ==> !crate::util::flat_map::spec_none_is(s, p),
{
}

// @hint claude_implies_gold__ChildGraph__with_capacity after
proof {
    graph_model(ret);
}
// @hint claude_implies_gold__ChildGraph__contains before
proof {
    graph_model(*slf);
    find_key_model(slf.spec_ids(), *req);
    first_unique(slf.spec_ids(), crate::util::flat_map::spec_eq_to(*req));
}
// @hint claude_implies_gold__ChildGraph__insert after
proof {
    graph_model(pre);
    graph_model(*slf);
    find_key_model(pre.spec_ids(), req);
    first_unique(pre.spec_ids(), crate::util::flat_map::spec_eq_to(req));
    if crate::util::flat_map::spec_none_is(pre.spec_ids(), crate::util::flat_map::spec_eq_to(req)) {
        assert(T::obeys_eq_spec() ==> slf.gv() =~= pre.gv().push((req, Seq::empty())));
    } else {
        assert(T::obeys_eq_spec() ==> slf.gv() =~= pre.gv());
    }
}
// @hint claude_implies_gold__ChildGraph__insert_child after
proof {
    graph_model(pre);
    graph_model(*slf);
    let parent = parent as int;
    assert(slf.gv() =~= pre.gv().push((child, Seq::empty())).update(parent, (pre.gv()[parent].0, pre.gv()[parent].1.push(ret))));
}

// ---- Command, by argument, group and subcommand ----------------------------------------------

proof fn command_model(c: crate::builder::command::Command)
    ensures
        c.gv().args == c@.args,
        c.gv().groups == c@.groups,
        c.gv().subcommands == c@.subcommands,
        c.gv().aliases == c@.aliases,
        c.gv().name == c@.name,
        c.gv().external_value_parser == c@.external_value_parser,
        forall|f: char| #[trigger] c.gv().spec_short_flag_aliases_to(f) == crate::builder::command::Command::spec_short_flag_aliases_to(c@, f),
        forall|f: Seq<char>| #[trigger] c.gv().spec_long_flag_aliases_to(f) == crate::builder::command::Command::spec_long_flag_aliases_to(c@, f),
{
    assert forall|f: char| #[trigger] c.gv().spec_short_flag_aliases_to(f) == crate::builder::command::Command::spec_short_flag_aliases_to(c@, f) by {
        assert(forall|i: int| 0 <= i < c@.short_flag_aliases.len() ==> (#[trigger] c@.short_flag_aliases[i]) == c.gv().short_flag_aliases[i]);
    }
    assert forall|f: Seq<char>| #[trigger] c.gv().spec_long_flag_aliases_to(f) == crate::builder::command::Command::spec_long_flag_aliases_to(c@, f) by {
        assert(forall|i: int| 0 <= i < c@.long_flag_aliases.len() ==> (#[trigger] c@.long_flag_aliases[i]).0.spec_as_str()@ == c.gv().long_flag_aliases[i].0.gv());
    }
}

// @hint claude_implies_gold__Command__find* before
proof {
    broadcast use {lemma_same_settings, lemma_same_g_settings};
    command_model(*slf);
}
// @hint claude_implies_gold__Command__*_flag_aliases_to before
proof {
    broadcast use {lemma_same_settings, lemma_same_g_settings};
    command_model(*slf);
}
// @hint claude_implies_gold__Command__find_group after
proof {
    if let Some(g) = ret {
        let i = choose|i: int| 0 <= i < slf@.groups.len() && #[trigger] slf@.groups[i] == *g;
        assert(slf.gv().groups[i] == *g);
    }
}
// @hint claude_implies_gold__Command__find after
proof {
    if let Some(a) = ret {
        let i = choose|i: int| 0 <= i < slf@.args.len() && #[trigger] slf@.args[i] == *a;
        assert(slf.gv().args[i] == *a);
    }
}
// @hint claude_implies_gold__Command__find_subcommand after
proof {
    if let Some(sc) = ret {
        let i = choose|i: int| 0 <= i < slf@.subcommands.len() && #[trigger] slf@.subcommands[i] == *sc;
        assert(slf.gv().subcommands[i] == *sc);
    }
}
// @hint claude_implies_gold__Command__find_long_subcmd after
proof {
    assert forall|i: int| 0 <= i < slf@.subcommands.len() implies
        (#[trigger] slf.gv().subcommands[i].gv()).spec_long_flag_aliases_to(long@) == crate::builder::command::Command::spec_long_flag_aliases_to(slf@.subcommands[i]@, long@) by {
        command_model(slf@.subcommands[i]);
    }
    if let Some(n) = ret {
        let i = choose|i: int| 0 <= i < slf@.subcommands.len() && crate::builder::command::Command::spec_long_flag_aliases_to((#[trigger] slf@.subcommands[i])@, long@) && n == slf@.subcommands[i]@.name.spec_as_str();
        command_model(slf@.subcommands[i]);
        assert(slf.gv().subcommands[i].gv().spec_long_flag_aliases_to(long@));
    }
}
// @hint claude_implies_gold__Command__find_short_subcmd after
proof {
    assert forall|i: int| 0 <= i < slf@.subcommands.len() implies
        (#[trigger] slf.gv().subcommands[i].gv()).spec_short_flag_aliases_to(c) == crate::builder::command::Command::spec_short_flag_aliases_to(slf@.subcommands[i]@, c) by {
        command_model(slf@.subcommands[i]);
    }
    if let Some(n) = ret {
        let i = choose|i: int| 0 <= i < slf@.subcommands.len() && crate::builder::command::Command::spec_short_flag_aliases_to((#[trigger] slf@.subcommands[i])@, c) && n == slf@.subcommands[i]@.name.spec_as_str();
        command_model(slf@.subcommands[i]);
        assert(slf.gv().subcommands[i].gv().spec_short_flag_aliases_to(c));
    }
}
// @hint claude_implies_gold__Command__get_external_subcommand_value_parser before
proof {
    broadcast use {lemma_same_settings, lemma_same_g_settings};
    command_model(*slf);
    lemma_gold_settings(*slf, gold_defs::CommandSetting::AllowExternalSubcommands);
}

// ---- Smaller models --------------------------------------------------------------------------

// `PossibleValue::matches`: the gold spec puts the name in front of the aliases.
// @hint claude_implies_gold__PossibleValue__matches before
proof {
    let names = seq![slf.gv().name.gv()] + slf.gv().aliases.map_values(|a: crate::builder::Str| a.gv());
    assert(names[0] == slf.spec_name().spec_as_str()@);
    assert forall|i: int| 0 <= i < slf.spec_aliases().len() implies (#[trigger] slf.spec_aliases()[i]).spec_as_str()@ == names[i + 1] by {
    }
    assert forall|i: int| 1 <= i < names.len() implies #[trigger] names[i] == slf.spec_aliases()[i - 1].spec_as_str()@ by {
    }
}

proof fn trim_end_model(s: Seq<char>)
    ensures
        gold_defs::seq_trim_end(s) == crate::trusted::spec_trim_end(s),
    decreases s.len(),
{
    if s.len() > 0 {
        trim_end_model(s.drop_last());
    }
}
// @hint claude_implies_gold__StyledStr__trim_end before
proof {
    trim_end_model(slf.gv());
}

// @hint claude_implies_gold__ValueHint__FromStr__from_str after
proof {
    if exists|h: crate::builder::value_hint::ValueHint| gold_defs::spec_value_hint_name(h) == gold_defs::spec_to_ascii_lowercase(s@) {
        let h = choose|h: crate::builder::value_hint::ValueHint| gold_defs::spec_value_hint_name(h) == gold_defs::spec_to_ascii_lowercase(s@);
        assert(h.spec_name() == crate::trusted::spec_to_ascii_lowercase(s@));
    }
    if let Ok(h) = ret {
        assert(gold_defs::spec_value_hint_name(h) == gold_defs::spec_to_ascii_lowercase(s@));
    }
}

// @hint claude_implies_gold__Command__set after
proof {
    lemma_with_app(pre.settings, slf.settings, s, true, pre.gv().settings, slf.gv().settings);
}

// ---- Keys of an argument map -----------------------------------------------------------------

proof fn key_map_model(m: crate::mkeymap::MKeyMap)
    ensures
        m.gv().keys == m.spec_keys(),
        m.gv().args == m.spec_args(),
        m.gold_keys_in_bounds() == m.spec_wf(),
{
    assert(m.gv().keys =~= m.spec_keys());
    assert(m.gv().args =~= m.spec_args());
    assert(forall|i: int| 0 <= i < m.spec_keys().len() ==> (#[trigger] m.gv().keys[i]).spec_index() == m.spec_keys()[i].spec_index());
    if m.gold_keys_in_bounds() {
        assert forall|i: int| 0 <= i < m.spec_keys().len() implies (#[trigger] m.spec_keys()[i]).spec_index() < m.spec_args().len() by {
            assert(m.gv().keys[i].spec_index() < m.gv().args.len());
        }
    }
}

// @hint claude_implies_gold__MKeyMap__get before
proof {
    key_map_model(*slf);
}
// @hint claude_implies_gold__MKeyMap__get after
proof {
    if let Some(a) = ret {
        let i = choose|i: int| 0 <= i < slf.spec_keys().len() && *a == slf.spec_args()[(#[trigger] slf.spec_keys()[i]).spec_index() as int];
        assert(slf.gv().args[slf.spec_keys()[i].spec_index() as int] == *a);
    }
}
// @hint claude_implies_gold__MKeyMap__Index_ref_KeyType__index before
proof {
    key_map_model(*slf);
    let i = choose|i: int| 0 <= i < slf.gv().keys.len() && #[trigger] slf.gv().keys[i].spec_key() == *key;
    assert(slf.spec_keys()[i].spec_key() == *key);
    assert(vstd::std_specs::cmp::PartialEqSpec::eq_spec(&slf.spec_keys()[i].spec_key(), key));
}
// @hint claude_implies_gold__MKeyMap__Index_ref_KeyType__index after
proof {
    let i = choose|i: int| 0 <= i < slf.spec_args().len() && #[trigger] slf.spec_args()[i] == *ret;
    assert(slf.gv().args[i] == *ret);
}

// @hint claude_implies_gold__Command__contains_short before
proof {
    broadcast use {lemma_same_settings, lemma_same_g_settings};
    command_model(*slf);
    lemma_gold_settings(*slf, gold_defs::CommandSetting::Built);
}
// @hint claude_implies_gold__Command__unroll_args_in_group before
proof {
    broadcast use {lemma_same_settings, lemma_same_g_settings};
    command_model(*slf);
    let k = choose|k: int| 0 <= k < slf.gv().groups.len() && #[trigger] slf.gv().groups[k].gv().id.gv() == group.gv();
    assert(slf@.groups[k]@.id.spec_as_str()@ == group.spec_as_str()@);
    assert forall|k: int, m: int| #![trigger slf@.groups[k]@.args[m]]
        0 <= k < slf@.groups.len() && 0 <= m < slf@.groups[k]@.args.len() implies
            crate::builder::command::Command::spec_has_arg(slf@, slf@.groups[k]@.args[m].spec_as_str()@)
            || crate::builder::command::Command::spec_has_group(slf@, slf@.groups[k]@.args[m].spec_as_str()@) by {
        let id = slf.gv().groups[k].gv().args[m].gv();
        assert(id == slf@.groups[k]@.args[m].spec_as_str()@);
        if exists|j: int| 0 <= j < slf.gv().args.len() && #[trigger] slf.gv().args[j].gv().id.gv() == id {
            let j = choose|j: int| 0 <= j < slf.gv().args.len() && #[trigger] slf.gv().args[j].gv().id.gv() == id;
            assert(slf@.args[j]@.id.spec_as_str()@ == id);
        } else {
            let g = choose|g: int| 0 <= g < slf.gv().groups.len() && #[trigger] slf.gv().groups[g].gv().id.gv() == id;
            assert(slf@.groups[g]@.id.spec_as_str()@ == id);
        }
    }
}
// @hint claude_implies_gold__Command__unroll_args_in_group after
proof {
    assert forall|i: int| 0 <= i < ret@.len() implies exists|j: int| 0 <= j < slf.gv().args.len() && slf.gv().args[j].gv().id.gv() == (#[trigger] ret@[i]).gv() by {
        assert(crate::builder::command::Command::spec_has_arg(slf@, ret@[i].spec_as_str()@));
        let j = choose|j: int| 0 <= j < slf@.args.len() && (#[trigger] slf@.args[j])@.id.spec_as_str()@ == ret@[i].spec_as_str()@;
        command_model(*slf);
        assert(slf.gv().args[j] == slf@.args[j]);
        assert(0 <= j < slf.gv().args.len() && slf.gv().args[j].gv().id.gv() == ret@[i].gv());
    }
    // (a term that makes the solver look at the inner `exists` of the clause)
    command_model(*slf);
    if slf@.args.len() > 0 {
        assert(slf.gv().args[0] == slf@.args[0]);
    }
}

// ---- Default features: error context, styled text, help ------------------------------------------

// A map from the keys of a list of entries to their first values.
pub(crate) open spec fn first_entries<K, V>(s: Seq<(K, V)>) -> vstd::map::Map<K, V>
    decreases s.len(),
{
    if s.len() == 0 {
        vstd::map::Map::empty()
    } else {
        first_entries(s.drop_first()).insert(s[0].0, s[0].1)
    }
}

spec fn first_entry<K, V>(s: Seq<(K, V)>, k: K, i: int) -> bool {
    0 <= i < s.len() && s[i].0 == k && forall|j: int| 0 <= j < i ==> (#[trigger] s[j]).0 != k
}

proof fn first_entries_get<K, V>(s: Seq<(K, V)>, k: K)
    ensures
        first_entries(s).contains_key(k) <==> exists|i: int| 0 <= i < s.len() && (#[trigger] s[i]).0 == k,
        forall|i: int| #[trigger] first_entry(s, k, i) ==> first_entries(s).contains_key(k) && first_entries(s)[k] == s[i].1,
        first_entries(s).contains_key(k) ==> exists|i: int| #[trigger] first_entry(s, k, i),
    decreases s.len(),
{
    if s.len() > 0 {
        let t = s.drop_first();
        first_entries_get(t, k);
        assert(forall|i: int| 0 <= i < t.len() ==> #[trigger] t[i] == s[i + 1]);
        if s[0].0 == k {
            assert(first_entry(s, k, 0));
        } else {
            assert forall|i: int| #[trigger] first_entry(s, k, i) implies first_entry(t, k, i - 1) by {
                assert(t[i - 1] == s[i]);
            }
            if first_entries(t).contains_key(k) {
                let i = choose|i: int| #[trigger] first_entry(t, k, i);
                assert(s[i + 1] == t[i]);
                assert forall|j: int| 0 <= j < i + 1 implies (#[trigger] s[j]).0 != k by {
                    if j > 0 {
                        assert(t[j - 1] == s[j]);
                    }
                }
                assert(first_entry(s, k, i + 1));
            }
            if exists|i: int| 0 <= i < s.len() && (#[trigger] s[i]).0 == k {
                let i = choose|i: int| 0 <= i < s.len() && (#[trigger] s[i]).0 == k;
                assert(t[i - 1] == s[i]);
            }
        }
    }
}

// Entries added at the end do not change what is found for the kinds already there.
proof fn first_entries_append<K, V>(s: Seq<(K, V)>, t: Seq<(K, V)>)
    ensures
        forall|k: K| #[trigger] first_entries(s).contains_key(k) ==> first_entries(s + t).contains_key(k) && first_entries(s + t)[k] == first_entries(s)[k],
{
    assert forall|k: K| #[trigger] first_entries(s).contains_key(k) implies first_entries(s + t).contains_key(k) && first_entries(s + t)[k] == first_entries(s)[k] by {
        first_entries_get(s, k);
        first_entries_get(s + t, k);
        let i = choose|i: int| #[trigger] first_entry(s, k, i);
        assert(forall|j: int| 0 <= j < s.len() ==> (s + t)[j] == #[trigger] s[j]);
        assert(first_entry(s + t, k, i));
    }
}

proof fn first_entries_push<K, V>(s: Seq<(K, V)>, k: K, v: V)
    requires
        !first_entries(s).contains_key(k),
    ensures
        first_entries(s.push((k, v))) == first_entries(s).insert(k, v),
{
    let r = s.push((k, v));
    assert(r =~= s + seq![(k, v)]);
    first_entries_append(s, seq![(k, v)]);
    first_entries_get(s, k);
    assert forall|j: int| 0 <= j < s.len() implies (#[trigger] r[j]).0 != k by {
        assert(r[j] == s[j]);
    }
    assert(first_entry(r, k, s.len() as int));
    assert forall|q: K| first_entries(r).contains_key(q) <==> #[trigger] first_entries(s).insert(k, v).contains_key(q) by {
        first_entries_get(s, q);
        first_entries_get(r, q);
        if exists|i: int| 0 <= i < r.len() && (#[trigger] r[i]).0 == q {
            let i = choose|i: int| 0 <= i < r.len() && (#[trigger] r[i]).0 == q;
            if i < s.len() {
                assert(s[i] == r[i]);
            }
        }
    }
    first_entries_get(r, k);
    assert(first_entries(r) =~= first_entries(s).insert(k, v));
}

proof fn first_entries_update<K, V>(s: Seq<(K, V)>, k: K, v: V, i: int)
    requires
        first_entry(s, k, i),
    ensures
        first_entries(s.update(i, (k, v))) == first_entries(s).insert(k, v),
{
    let r = s.update(i, (k, v));
    assert(forall|j: int| 0 <= j < s.len() ==> (#[trigger] r[j]).0 == s[j].0);
    assert(forall|j: int| 0 <= j < s.len() && j != i ==> #[trigger] r[j] == s[j]);
    assert(first_entry(r, k, i));
    assert forall|q: K| first_entries(r).contains_key(q) <==> #[trigger] first_entries(s).insert(k, v).contains_key(q) by {
        first_entries_get(s, q);
        first_entries_get(r, q);
        if exists|j: int| 0 <= j < s.len() && (#[trigger] s[j]).0 == q {
            let j = choose|j: int| 0 <= j < s.len() && (#[trigger] s[j]).0 == q;
            assert(r[j].0 == q);
        }
    }
    assert forall|q: K| #[trigger] first_entries(r).contains_key(q) implies first_entries(r)[q] == first_entries(s).insert(k, v)[q] by {
        first_entries_get(s, q);
        first_entries_get(r, q);
        if q != k {
            let j = choose|j: int| #[trigger] first_entry(s, q, j);
            assert(first_entry(r, q, j));
        }
    }
    assert(first_entries(r) =~= first_entries(s).insert(k, v));
}

// Removing the only entry of a kind.
proof fn first_entries_remove<K, V>(s: Seq<(K, V)>, k: K, i: int)
    requires
        first_entry(s, k, i),
        forall|j: int| 0 <= j < s.len() && j != i ==> (#[trigger] s[j]).0 != k,
    ensures
        first_entries(s.remove(i)) == first_entries(s).remove(k),
{
    let r = s.remove(i);
    let old_at = |j: int| if j < i { j } else { j + 1 };
    assert(forall|j: int| 0 <= j < r.len() ==> #[trigger] r[j] == s[old_at(j)]);
    assert forall|q: K| first_entries(r).contains_key(q) <==> #[trigger] first_entries(s).remove(k).contains_key(q) by {
        first_entries_get(s, q);
        first_entries_get(r, q);
        if q != k && exists|j: int| 0 <= j < s.len() && (#[trigger] s[j]).0 == q {
            let j = choose|j: int| 0 <= j < s.len() && (#[trigger] s[j]).0 == q;
            assert(r[if j < i { j } else { j - 1 }] == s[j]);
        }
    }
    assert forall|q: K| #[trigger] first_entries(r).contains_key(q) implies first_entries(r)[q] == first_entries(s).remove(k)[q] by {
        first_entries_get(s, q);
        first_entries_get(r, q);
        let j = choose|j: int| #[trigger] first_entry(s, q, j);
        let n = if j < i { j } else { j - 1 };
        assert(r[n] == s[j]);
        assert(first_entry(r, q, n));
    }
    assert(first_entries(r) =~= first_entries(s).remove(k));
}

#[cfg(feature = "error-context")]
proof fn error_context_model<F: crate::error::ErrorFormatter>(e: &crate::error::Error<F>, kind: crate::error::ContextKind)
    ensures
        gold_defs::spec_error_context(e).contains_key(kind) <==> !e.spec_lacks(kind),
        forall|i: int| #[trigger] e.spec_is_entry(kind, i) ==> first_entry(e.spec_context(), kind, i),
{
    first_entries_get(e.spec_context(), kind);
}

// @hint claude_implies_gold__Error__get before
proof {
    error_context_model(slf, kind);
    first_entries_get(slf.spec_context(), kind);
}
// @hint claude_implies_gold__Error__insert after
proof {
    error_context_model(&pre, kind);
    first_entries_get(pre.spec_context(), kind);
    if ret is Some {
        let i = choose|i: int| #[trigger] pre.spec_is_entry(kind, i) && ret->0 == pre.spec_context()[i].1 && slf.spec_context() == pre.spec_context().update(i, (kind, value));
        first_entries_update(pre.spec_context(), kind, value, i);
    } else {
        first_entries_push(pre.spec_context(), kind, value);
    }
}
// @hint claude_implies_gold__Error__remove after
proof {
    error_context_model(&pre, kind);
    first_entries_get(pre.spec_context(), kind);
    if ret is Some {
        let i = choose|i: int| #[trigger] pre.spec_is_entry(kind, i) && ret->0 == pre.spec_context()[i].1 && slf.spec_context() == pre.spec_context().remove(i);
        if forall|j: int| 0 <= j < pre.spec_context().len() && j != i ==> (#[trigger] pre.spec_context()[j]).0 != kind {
            first_entries_remove(pre.spec_context(), kind, i);
        }
    } else {
        assert(first_entries(pre.spec_context()).remove(kind) =~= first_entries(pre.spec_context()));
    }
}
// @hint claude_implies_gold__Error__insert_context_unchecked after
proof {
    first_entries_append(slf.spec_context(), seq![(kind, value)]);
    assert(ret.spec_context() =~= slf.spec_context() + seq![(kind, value)]);
    if !gold_defs::spec_error_context(&slf).contains_key(kind) {
        first_entries_push(slf.spec_context(), kind, value);
    }
}
// @hint claude_implies_gold__Error__extend_context_unchecked after
proof {
    first_entries_append(slf.spec_context(), context@);
}

// Gold's replacement function is the verified crate's, written once more.
proof fn replace_model(s: Seq<char>, from: Seq<char>, to: Seq<char>)
    ensures
        gold_defs::seq_replace(s, from, to) == crate::trusted::spec_replace(s, from, to),
    decreases s.len(),
{
    if from.len() == 0 || s.len() < from.len() {
    } else if s.subrange(0, from.len() as int) == from {
        replace_model(s.subrange(from.len() as int, s.len() as int), from, to);
    } else {
        replace_model(s.subrange(1, s.len() as int), from, to);
    }
}

// @hint claude_implies_gold__StyledStr__replace_newline_var after
proof {
    replace_model(pre@, "{n}"@, "\n"@);
}
// @hint claude_implies_gold__StyledStr__indent after
proof {
    replace_model(initial@ + pre@, "\n"@, "\n"@ + trailing@);
}
// @hint claude_implies_gold__StyledStr__trim_start_lines after
proof {
    let s = pre@;
    s.index_of_first_ensures('\n');
    if s.contains('\n') {
        let n = s.index_of_first('\n')->0;
        let p = choose|p: int| 0 <= p < s.len() && s[p] == '\n' && forall|q: int| 0 <= q < p ==> s[q] != '\n';
        assert(0 <= n < s.len() && s[n] == '\n' && forall|q: int| 0 <= q < n ==> s[q] != '\n');
        assert(p == n);
        let line = s.take(n + 1);
        assert(forall|i: int| 0 <= i < line.len() ==> #[trigger] line[i] == s[i]);
        assert forall|q: int| 0 <= q <= p && (forall|i: int| 0 <= i < line.len() ==> vstd::std_specs::char::is_white_space(#[trigger] line[i])) implies vstd::std_specs::char::is_white_space(#[trigger] s[q]) by {
            assert(line[q] == s[q]);
        }
        assert(s.skip(n + 1) =~= s.subrange(p + 1, s.len() as int));
    }
}

// @hint claude_implies_gold__Command__color_help before
proof {
    broadcast use {lemma_gold_settings_contains, lemma_gold_g_settings_contains};
}
// @hint claude_implies_gold__should_show_subcommand before
proof {
    broadcast use {lemma_gold_settings_contains, lemma_gold_g_settings_contains};
}
// @hint claude_implies_gold__should_show_arg before
proof {
    broadcast use lemma_arg_flag_set;
}
// @hint claude_implies_gold__Command__has_visible_subcommands before
proof {
    broadcast use {lemma_gold_settings_contains, lemma_gold_g_settings_contains};
    command_model(*slf);
    assert forall|i: int| 0 <= i < slf@.subcommands.len() implies (#[trigger] slf@.subcommands[i]).gv().name.gv() == slf@.subcommands[i]@.name.spec_as_str()@ by {
        command_model(slf@.subcommands[i]);
    }
}

// (large models: more resources)
// @rlimit claude_implies_gold__ArgMatcher__start_custom_group* 60
// @rlimit claude_implies_gold__Command__arg_internal 60
// @rlimit claude_implies_gold__Command__subcommand_internal 60
// @rlimit claude_implies_gold__Command__mut_* 60
// (last, for all others: room above the default of 10, so that no result depends on solver noise)
// @rlimit claude_implies_gold__* 40

// ---- Preconditions that the gold spec lacks --------------------------------------------------
// `@given` checks that with them everything else is proved; why they are needed: the notes below.

// @given claude_implies_gold__Arg__short_aliases crate::iter_lemmas::spec_yields_no_dash(names)
// @given claude_implies_gold__Arg__visible_short_aliases crate::iter_lemmas::spec_yields_no_dash(names)
// @given claude_implies_gold__Command__short_flag_aliases crate::iter_lemmas::spec_yields_no_dash(names)
// @given claude_implies_gold__Command__visible_short_flag_aliases crate::iter_lemmas::spec_yields_no_dash(names)
// @given claude_implies_gold__Command__mut_arg forall|s: &str| #[trigger] call_ensures(AsRef::<str>::as_ref, (&arg_id,), s) ==> exists|i: int| 0 <= i < slf@.args.len() && (#[trigger] slf@.args[i])@.id.spec_as_str()@ == s@ && (forall|j: int| 0 <= j < i ==> (#[trigger] slf@.args[j])@.id.spec_as_str()@ != s@) && f.requires((slf@.args[i],))
// @given claude_implies_gold__Command__mut_group forall|s: &str| #[trigger] call_ensures(AsRef::<str>::as_ref, (&arg_id,), s) ==> exists|i: int| 0 <= i < slf@.groups.len() && (#[trigger] slf@.groups[i])@.id.spec_as_str()@ == s@ && (forall|j: int| 0 <= j < i ==> (#[trigger] slf@.groups[j])@.id.spec_as_str()@ != s@) && f.requires((slf@.groups[i],))
// @given claude_implies_gold__Command__mut_subcommand forall|s: &str| #[trigger] call_ensures(AsRef::<str>::as_ref, (&name,), s) ==> exists|i: int| 0 <= i < slf@.subcommands.len() && (#[trigger] slf@.subcommands[i])@.name.spec_as_str()@ == s@ && (forall|j: int| 0 <= j < i ==> (#[trigger] slf@.subcommands[j])@.name.spec_as_str()@ != s@) && f.requires((slf@.subcommands[i],))
// @given claude_implies_gold__FlatSet__retain forall|x: &T| #[trigger] call_requires(f, (x,))
// @given claude_implies_gold__FlatSet__sort_by_key forall|i: int| 0 <= i < old(slf).spec_elems().len() ==> call_requires(f, (#[trigger] &old(slf).spec_elems()[i],))
// @given claude_implies_gold__FlatSet__sort_by_key vstd::laws_cmp::obeys_cmp::<K>()
// @given claude_implies_gold__FlatSet__sort_by_key vstd::std_specs::slice::key_fn_deterministic_on(f, old(slf).spec_elems())
// @given claude_implies_gold__Error__get slf.spec_wf()
// @given claude_implies_gold__write_dynamic_context error.spec_wf()
// @given claude_implies_gold__Error__insert old(slf).spec_wf()
// @given claude_implies_gold__Error__*_context_unchecked slf.spec_wf()
// @given claude_implies_gold__Error__remove old(slf).spec_wf()
// @given claude_implies_gold__Error__remove forall|i: int, j: int| 0 <= i < j < old(slf).spec_context().len() ==> (#[trigger] old(slf).spec_context()[i]).0 != (#[trigger] old(slf).spec_context()[j]).0
// @given claude_implies_gold__MatchedArg__num_vals slf.spec_view().vals.flatten().len() <= usize::MAX

// @hint claude_implies_gold__ArgMatches__try_get_arg_t before
proof {
    type_ok_model::<T>(*slf, arg@);
}
// @hint claude_implies_gold__ArgMatches__try_remove_arg_t before
proof {
    type_ok_model::<T>(*slf, arg@);
}
proof fn type_ok_model<T>(m: crate::parser::matches::arg_matches::ArgMatches, id: Seq<char>)
    ensures
        m.gold_spec_type_ok::<T>(id) == m.spec_type_ok::<T>(id),
{
    matches_model();
    if let Some(i) = m.gold_spec_find(id) {
        let vals = m.args.spec_values()[i].spec_view().vals.flatten();
        assert(m.gold_spec_values(id).flatten() == vals);
        assert(m.spec_match(id)->0.vals.flatten() == vals);
        if m.gold_spec_type_ok::<T>(id) && m.spec_match(id)->0.type_id is None {
            assert forall|k: int| 0 <= k < vals.len() implies crate::trusted::spec_any_id(#[trigger] vals[k]) == crate::trusted::spec_type_of::<T>() by {
                assert(gold_defs::spec_any_value_id(&m.gold_spec_values(id).flatten()[k]) == gold_defs::spec_type_id_of::<T>());
            }
        }
        if m.spec_type_ok::<T>(id) && m.spec_match(id)->0.type_id is None {
            assert forall|k: int| 0 <= k < vals.len() implies gold_defs::spec_any_value_id(&#[trigger] m.gold_spec_values(id).flatten()[k]) == gold_defs::spec_type_id_of::<T>() by {
                assert(crate::trusted::spec_any_id(vals[k]) == crate::trusted::spec_type_of::<T>());
            }
        }
    }
}

// @note claude_implies_gold__AnyValue__downcast_into
// Gold is wrong when the value is shared (gold's body is `external_body`). It promises the value that
// the `AnyValue` holds. The code is `Arc::try_unwrap(value).unwrap_or_else(|arc| (*arc).clone())`
// (util/any_value.rs, `downcast_into`): if another `Arc` to the value exists, the result is what the
// user's `Clone` returns. Counterexample, run against the original 4.6.10:
// verus_fixed/repro/issues/tests/shared_values.rs. The verified contract: the value, or a clone of it.

// @note claude_implies_gold__unwrap_downcast_into
// Gold is wrong when the value is shared, for the reason given for `AnyValue::downcast_into`, which
// this function calls.

// @note claude_implies_gold__ArgMatches__remove_one
// Two differences. (1) Gold is wrong when the matches were cloned: `ArgMatches::clone` shares the
// parsed values, so `remove_one` gives a clone of the first value, not the value. Counterexample, run
// against the original 4.6.10: verus_fixed/repro/issues/tests/shared_values.rs. The verified contract: the first
// value, or a clone of it. (2) Gold lacks the preconditions `spec_wf()` and `spec_consistent(id)`,
// for the reasons given for `ArgMatches::get_one`.

// @note claude_implies_gold__Extensions__remove
// Gold is wrong when the value is shared, for the reason given for `AnyValue::downcast_into`: cloning
// an `Extensions` (as cloning an `Arg` or `Command` does) shares its values.

// @note claude_implies_gold__ArgMatches__get_one
// Gold lacks two preconditions; with them (`@given`) everything is proved. (1) `spec_wf()`: the ids
// and the matches are two lists of one length (`FlatMap`). The lists are private fields and every
// verified function keeps them in step, so no caller can break this; but it is an invariant, not a
// fact about the type, and on a map with more ids than values `FlatMap::get` indexes out of bounds
// (util/flat_map.rs, `get`: `&self.values[index]`). (2) `spec_consistent(id)`: a recorded type is
// the type of each of the values. Gold's `spec_type_ok` compares only the recorded type, but the
// code then downcasts the value with `expect` (`unwrap_downcast_ref`), which panics if they differ.

// @note claude_implies_gold__ArgMatches__get_flag
// Gold lacks the preconditions `spec_wf()` and `spec_consistent(id)`; with them everything is proved.
// Why they are needed: the note on `ArgMatches::get_one`.

// @note claude_implies_gold__ArgMatches__get_count
// Gold lacks the preconditions `spec_wf()` and `spec_consistent(id)`; with them everything is proved.
// Why they are needed: the note on `ArgMatches::get_one`.

// @note claude_implies_gold__ArgMatches__*
// Gold lacks the precondition `spec_wf()` (the ids and the matches are lists of one length); with it
// everything is proved. No caller can break it (private fields, kept by every verified function), but
// on an ill-formed map `FlatMap::get` / `get_mut` / `remove` would index out of bounds
// (util/flat_map.rs), so a proof needs it.

// @note claude_implies_gold__ArgMatcher__start_custom_group
// Gold lacks two preconditions; with them everything is proved. (1) `spec_wf()`, see `ArgMatches`.
// (2) `id` was not recorded as an argument (with a value type) before. The code has
// `debug_assert_eq!(None, ma.type_id())` (parser/arg_matcher.rs, `start_custom_group`), which panics
// otherwise in a debug build. Gold's body is `external_body`, so nothing asked for either.

// @note claude_implies_gold__ArgMatcher__*
// Gold lacks the precondition `spec_wf()` of the `ArgMatches` inside, for the reason given for
// `ArgMatches`; with it everything is proved.

// @note claude_implies_gold__Error__remove
// Gold lacks two preconditions; with them everything is proved. (1) `spec_wf()`: the kinds and the
// values are lists of one length (see `ArgMatches`). (2) No kind occurs twice. Gold says that the kind is
// gone afterwards. `insert_context_unchecked` and `extend_context_unchecked` push without a check
// (their doc: "Does not verify if `ContextKind` is already present"), and `FlatMap::remove` removes the first
// entry only (util/flat_map.rs), so a second one would then be found. Both functions are crate-private
// and no caller in clap_builder adds a kind twice; outside the crate `Error::remove` always meets (2).

// @note claude_implies_gold__Error__*
// Gold lacks the precondition `spec_wf()`: the kinds and the values are lists of one length (see
// `ArgMatches`). With it everything is proved.

// @note claude_implies_gold__Arg__*short_aliases
// Gold lacks the precondition that the iterator does not yield `-`; with it everything is proved. The
// code has `debug_assert!(s != '-', "short alias name cannot be `-`")`, which panics in a debug build.
// Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/preconditions.rs.

// @note claude_implies_gold__Command__*short_flag_aliases
// Gold lacks the precondition that the iterator does not yield `-`, for the reason given for
// `Arg::short_aliases` (same `debug_assert!`, same reproducer).

// @given claude_implies_gold__Command__args slf@.current_disp_ord is Some ==> forall|it: _| #[trigger] call_ensures(IntoIterator::into_iter, (args,), it) ==> it.obeys_prophetic_iter_laws() && slf@.current_disp_ord->0 + it.remaining().len() <= usize::MAX
// @note claude_implies_gold__Command__args
// Gold lacks the precondition that the numbers given to the new entries fit in `usize`; with it
// everything is proved. Gold's comment says so ("Panics on display-order overflow are not stated: they
// would have to quantify over the iterator"). Without it a debug build panics and a release build wraps
// around. Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/display_order.rs. How many
// items there are is known only for an iterator that follows vstd's laws, so the condition asks for those
// too, and a stronger one than needed: positional arguments take no number.

// @given claude_implies_gold__Command__subcommands slf@.current_disp_ord is Some ==> forall|it: _| #[trigger] call_ensures(IntoIterator::into_iter, (subcmds,), it) ==> it.obeys_prophetic_iter_laws() && slf@.current_disp_ord->0 + it.remaining().len() <= usize::MAX
// @note claude_implies_gold__Command__subcommands
// Gold lacks the precondition that the numbers given to the new entries fit in `usize`; with it
// everything is proved. Gold's comment says so ("Panics on display-order overflow are not stated: they
// would have to quantify over the iterator"). Without it a debug build panics and a release build wraps
// around. Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/display_order.rs. How many
// items there are is known only for an iterator that follows vstd's laws, so the condition asks for those
// too.

// @given claude_implies_gold__Command__mut_args forall|i: int| 0 <= i < slf@.args.len() ==> f.requires((#[trigger] slf@.args[i],))
// @note claude_implies_gold__Command__mut_args
// Gold lacks the precondition that `f` can be called on every argument (gold's body is `external_body`, so
// nothing asked for it); with it everything is proved. Without it `f` may panic. Counterexample, run
// against the original 4.6.10: verus_fixed/repro/issues/tests/preconditions.rs.

// @given claude_implies_gold__Command__mut_subcommands forall|i: int| 0 <= i < slf@.subcommands.len() ==> f.requires((#[trigger] slf@.subcommands[i],))
// @note claude_implies_gold__Command__mut_subcommands
// Gold lacks the precondition that `f` can be called on every subcommand (gold's body is `external_body`, so
// nothing asked for it); with it everything is proved. Without it `f` may panic. Counterexample, run
// against the original 4.6.10: verus_fixed/repro/issues/tests/preconditions.rs.

// @given claude_implies_gold__MKeyMap__mut_args forall|i: int| 0 <= i < old(slf).spec_args().len() ==> f.requires((#[trigger] old(slf).spec_args()[i],))
// @note claude_implies_gold__MKeyMap__mut_args
// Gold lacks the precondition that `f` can be called on every argument (gold's body is `external_body`, so
// nothing asked for it); with it everything is proved. Without it `f` may panic. Counterexample, run
// against the original 4.6.10: verus_fixed/repro/issues/tests/preconditions.rs.

// @given claude_implies_gold__OsStr__PartialEq_String__eq (exists|s: &str| #[trigger] s@ == other@) && (forall|s: &str| #[trigger] s@ == other@ ==> gold_defs::spec_os_str_new(other) == gold_defs::spec_os_str_new(s))
// @note claude_implies_gold__OsStr__PartialEq_String__eq
// The same promise in other words, not a missing one. Gold: the platform string is `spec_os_str_new` of the
// `String`. The verified contract: it is that of a `str` with the `String`'s text, which is what the code
// compares. The two agree if `OsStr::new` gives a `String` and a `str` of one text the same result, which
// std does (both are `s.as_ref()`), but neither spec assumes it for `String`. With that fact, and that some
// `str` has the `String`'s text (`as_str` gives one), everything is proved.

// @given claude_implies_gold__String__PartialEq_OsStr__eq (exists|s: &str| #[trigger] s@ == slf@) && (forall|s: &str| #[trigger] s@ == slf@ ==> gold_defs::spec_os_str_new(slf) == gold_defs::spec_os_str_new(s))
// @note claude_implies_gold__String__PartialEq_OsStr__eq
// The same promise in other words, not a missing one. Gold: the platform string is `spec_os_str_new` of the
// `String`. The verified contract: it is that of a `str` with the `String`'s text, which is what the code
// compares. The two agree if `OsStr::new` gives a `String` and a `str` of one text the same result, which
// std does (both are `s.as_ref()`), but neither spec assumes it for `String`. With that fact, and that some
// `str` has the `String`'s text (`as_str` gives one), everything is proved.

// @note claude_implies_gold__Command__mut_*
// Gold's precondition is too weak; with the right one everything is proved. Gold asks that `f` accepts
// some element with the given name; the code passes the first one to `f`. With two elements of one
// name (possible until the command is built), `f` may accept the second and panic on the
// first. Counterexample, run against the original 4.6.10: verus_fixed/repro/issues/tests/preconditions.rs. (Gold's own
// `ensures` says "the first argument with that id".)

// @note claude_implies_gold__FlatSet__retain
// Gold lacks the precondition that `f` can be called on every element (gold's body is
// `external_body`, so nothing asked for it); with it everything is proved. Without it `f` may panic.

// @note claude_implies_gold__FlatSet__sort_by_key
// Gold lacks the preconditions of `slice::sort_by_key` (gold's body is `external_body`); with them
// everything is proved. `f` must be callable on every element, and vstd's contract, on which the
// verified one rests, asks for a lawful `Ord` and a key function that gives equal keys for equal
// elements. std: "May panic if the implementation of `Ord` for `K` does not implement a total order".

// @note claude_implies_gold__MatchedArg__num_vals
// Not provable without a precondition: the number of values must fit in `usize` (the sum overflows
// otherwise, which panics in a debug build). With it everything is proved. It always holds in
// practice, since a value takes more than one byte of memory, but Verus has no such fact about `Vec<Vec<T>>`.

// @note claude_implies_gold__write_dynamic_context
// Gold lacks the precondition `error.spec_wf()`, for the reason given for `Error` (it calls
// `Error::get`); with it everything is proved.
