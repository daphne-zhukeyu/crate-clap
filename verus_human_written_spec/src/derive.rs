//! This module contains traits that are usable with the `#[derive(...)]`
//! macros in `clap_derive`.

use crate::builder::PossibleValue;
use crate::{ArgMatches, Command, Error};
use std::convert::Infallible;

use std::ffi::OsString;
use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use crate::verus_std_specs::spec_error_kind;

verus! {

/// Parse command-line arguments into `Self`.
///
/// The primary one-stop-shop trait used to create an instance of a `clap`
/// [`Command`], conduct the parsing, and turn the resulting [`ArgMatches`] back
/// into concrete instance of the user struct.
///
/// This trait is primarily a convenience on top of [`FromArgMatches`] +
/// [`CommandFactory`] which uses those two underlying traits to build the two
/// fundamental functions `parse` which uses the `std::env::args_os` iterator,
/// and `parse_from` which allows the consumer to supply the iterator (along
/// with fallible options for each).
///
/// See also [`Subcommand`] and [`Args`].
///
/// <div class="warning">
///
/// **NOTE:** Deriving requires the `derive` feature flag
///
/// </div>
pub trait Parser: FromArgMatches + CommandFactory + Sized {
    /// Parse from `std::env::args_os()`, [exit][Error::exit] on error.
    // Not verified (pass B; external_body, no ensures: claims nothing): builds the command, runs the full parser and converts through the implementor's `FromArgMatches` (no spec, D22); the docs promise only the parse outcome (D20).
    #[verifier::external_body]
    fn parse() -> Self {
        let mut matches = <Self as CommandFactory>::command().get_matches();
        let res = <Self as FromArgMatches>::from_arg_matches_mut(&mut matches)
            .map_err(format_error::<Self>);
        match res {
            Ok(s) => s,
            Err(e) => {
                // Since this is more of a development-time error, we aren't doing as fancy of a quit
                // as `get_matches`
                e.exit()
            }
        }
    }

    /// Parse from `std::env::args_os()`, return Err on error.
    // Not verified (pass B; external_body, no ensures: claims nothing): builds the command, runs the full parser and converts through the implementor's `FromArgMatches` (no spec, D22); the docs promise only the parse outcome (D20).
    #[verifier::external_body]
    fn try_parse() -> Result<Self, Error> {
        let mut matches = ok!(<Self as CommandFactory>::command().try_get_matches());
        <Self as FromArgMatches>::from_arg_matches_mut(&mut matches).map_err(format_error::<Self>)
    }

    /// Parse from iterator, [exit][Error::exit] on error.
    // Not verified (pass B; external_body, no ensures: claims nothing): builds the command, runs the full parser and converts through the implementor's `FromArgMatches` (no spec, D22); the docs promise only the parse outcome (D20).
    #[verifier::external_body]
    fn parse_from<I, T>(itr: I) -> Self
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString> + Clone,
    {
        let mut matches = <Self as CommandFactory>::command().get_matches_from(itr);
        let res = <Self as FromArgMatches>::from_arg_matches_mut(&mut matches)
            .map_err(format_error::<Self>);
        match res {
            Ok(s) => s,
            Err(e) => {
                // Since this is more of a development-time error, we aren't doing as fancy of a quit
                // as `get_matches_from`
                e.exit()
            }
        }
    }

    /// Parse from iterator, return Err on error.
    // Not verified (pass B; external_body, no ensures: claims nothing): builds the command, runs the full parser and converts through the implementor's `FromArgMatches` (no spec, D22); the docs promise only the parse outcome (D20).
    #[verifier::external_body]
    fn try_parse_from<I, T>(itr: I) -> Result<Self, Error>
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString> + Clone,
    {
        let mut matches = ok!(<Self as CommandFactory>::command().try_get_matches_from(itr));
        <Self as FromArgMatches>::from_arg_matches_mut(&mut matches).map_err(format_error::<Self>)
    }

    /// Update from iterator, [exit][Error::exit] on error.
    ///
    /// Unlike [`Parser::parse`], this works with an existing instance of `self`.
    /// The assumption is that all required fields are already provided and any [`Args`] or
    /// [`Subcommand`]s provided by the user will modify only what is specified.
    // Not verified (pass B; external_body, no ensures: claims nothing): builds the command, runs the full parser and converts through the implementor's `FromArgMatches` (no spec, D22); the docs promise only the parse outcome (D20).
    #[verifier::external_body]
    fn update_from<I, T>(&mut self, itr: I)
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString> + Clone,
    {
        let mut matches = <Self as CommandFactory>::command_for_update().get_matches_from(itr);
        let res = <Self as FromArgMatches>::update_from_arg_matches_mut(self, &mut matches)
            .map_err(format_error::<Self>);
        if let Err(e) = res {
            // Since this is more of a development-time error, we aren't doing as fancy of a quit
            // as `get_matches_from`
            e.exit()
        }
    }

    /// Update from iterator, return Err on error.
    // Not verified (pass B; external_body, no ensures: claims nothing): builds the command, runs the full parser and converts through the implementor's `FromArgMatches` (no spec, D22); the docs promise only the parse outcome (D20).
    #[verifier::external_body]
    fn try_update_from<I, T>(&mut self, itr: I) -> Result<(), Error>
    where
        I: IntoIterator<Item = T>,
        T: Into<OsString> + Clone,
    {
        let mut matches =
            ok!(<Self as CommandFactory>::command_for_update().try_get_matches_from(itr));
        <Self as FromArgMatches>::update_from_arg_matches_mut(self, &mut matches)
            .map_err(format_error::<Self>)
    }
}

/// Create a [`Command`] relevant for a user-defined container.
///
/// Derived as part of [`Parser`].
pub trait CommandFactory: Sized {
    /// Build a [`Command`] that can instantiate `Self`.
    ///
    /// See [`FromArgMatches::from_arg_matches_mut`] for instantiating `Self`.
    fn command() -> Command;
    /// Build a [`Command`] that can update `self`.
    ///
    /// See [`FromArgMatches::update_from_arg_matches_mut`] for updating `self`.
    fn command_for_update() -> Command;
}

} // verus!

verus! {

/// Converts an instance of [`ArgMatches`] to a user-defined container.
///
/// Derived as part of [`Parser`], [`Args`], and [`Subcommand`].
pub trait FromArgMatches: Sized {
    /// Instantiate `Self` from [`ArgMatches`], parsing the arguments as needed.
    ///
    /// Motivation: If our application had two CLI options, `--name
    /// <STRING>` and the flag `--debug`, we may create a struct as follows:
    ///
    /// ```rust
    /// # #[cfg(feature = "derive")] {
    /// struct Context {
    ///     name: String,
    ///     debug: bool
    /// }
    /// # }
    /// ```
    ///
    /// We then need to convert the `ArgMatches` that `clap` generated into our struct.
    /// `from_arg_matches` serves as the equivalent of:
    ///
    /// ```rust
    /// # #[cfg(feature = "derive")] {
    /// # use clap::ArgMatches;
    /// # struct Context {
    /// #   name: String,
    /// #   debug: bool
    /// # }
    /// impl From<ArgMatches> for Context {
    ///    fn from(m: ArgMatches) -> Self {
    ///        Context {
    ///            name: m.get_one::<String>("name").unwrap().clone(),
    ///            debug: m.get_flag("debug"),
    ///        }
    ///    }
    /// }
    /// # }
    /// ```
    fn from_arg_matches(matches: &ArgMatches) -> Result<Self, Error>;

    /// Instantiate `Self` from [`ArgMatches`], parsing the arguments as needed.
    ///
    /// Motivation: If our application had two CLI options, `--name
    /// <STRING>` and the flag `--debug`, we may create a struct as follows:
    ///
    /// ```rust
    /// # #[cfg(feature = "derive")] {
    /// struct Context {
    ///     name: String,
    ///     debug: bool
    /// }
    /// # }
    /// ```
    ///
    /// We then need to convert the `ArgMatches` that `clap` generated into our struct.
    /// `from_arg_matches_mut` serves as the equivalent of:
    ///
    /// ```rust
    /// # #[cfg(feature = "derive")] {
    /// # use clap::ArgMatches;
    /// # struct Context {
    /// #   name: String,
    /// #   debug: bool
    /// # }
    /// impl From<ArgMatches> for Context {
    ///    fn from(m: ArgMatches) -> Self {
    ///        Context {
    ///            name: m.get_one::<String>("name").unwrap().to_string(),
    ///            debug: m.get_flag("debug"),
    ///        }
    ///    }
    /// }
    /// # }
    /// ```
    // Not verified (pass B; external_body, no ensures: claims nothing): provided method forwarding to `from_arg_matches`, a required method with no spec (D22).
    #[verifier::external_body]
    fn from_arg_matches_mut(matches: &mut ArgMatches) -> Result<Self, Error> {
        Self::from_arg_matches(matches)
    }

    /// Assign values from `ArgMatches` to `self`.
    fn update_from_arg_matches(&mut self, matches: &ArgMatches) -> Result<(), Error>;

    /// Assign values from `ArgMatches` to `self`.
    // Not verified (pass B; external_body, no ensures: claims nothing): provided method forwarding to `update_from_arg_matches`, a required method with no spec (D22).
    #[verifier::external_body]
    fn update_from_arg_matches_mut(&mut self, matches: &mut ArgMatches) -> Result<(), Error> {
        self.update_from_arg_matches(matches)
    }
}

/// Parse a set of arguments into a user-defined container.
///
/// Implementing this trait lets a parent container delegate argument parsing behavior to `Self`.
/// with:
/// - `#[command(flatten)] args: ChildArgs`: Attribute can only be used with struct fields that impl
///   `Args`.
/// - `Variant(ChildArgs)`: No attribute is used with enum variants that impl `Args`.
///
/// <div class="warning">
///
/// **NOTE:** Deriving requires the `derive` feature flag
///
/// </div>
pub trait Args: FromArgMatches + Sized {
    /// Report the [`ArgGroup::id`][crate::ArgGroup::id] for this set of arguments
    fn group_id() -> (r: Option<crate::Id>)
        default_ensures
            // the provided default: no group
            r is None,
    {
        assert(false);
        None
    }
    /// Append to [`Command`] so it can instantiate `Self` via
    /// [`FromArgMatches::from_arg_matches_mut`]
    ///
    /// This is used to implement `#[command(flatten)]`
    ///
    /// See also [`CommandFactory::command`].
    fn augment_args(cmd: Command) -> Command;
    /// Append to [`Command`] so it can instantiate `self` via
    /// [`FromArgMatches::update_from_arg_matches_mut`]
    ///
    /// This is used to implement `#[command(flatten)]`
    ///
    /// See also [`CommandFactory::command_for_update`].
    fn augment_args_for_update(cmd: Command) -> Command;
}

/// Parse a sub-command into a user-defined enum.
///
/// Implementing this trait lets a parent container delegate subcommand behavior to `Self`.
/// with:
/// - `#[command(subcommand)] field: SubCmd`: Attribute can be used with either struct fields or enum
///   variants that impl `Subcommand`.
/// - `#[command(flatten)] Variant(SubCmd)`: Attribute can only be used with enum variants that impl
///   `Subcommand`.
///
/// <div class="warning">
///
/// **NOTE:** Deriving requires the `derive` feature flag
///
/// </div>
pub trait Subcommand: FromArgMatches + Sized {
    /// Append to [`Command`] so it can instantiate `Self` via
    /// [`FromArgMatches::from_arg_matches_mut`]
    ///
    /// This is used to implement `#[command(flatten)]`
    ///
    /// See also [`CommandFactory::command`].
    fn augment_subcommands(cmd: Command) -> Command;
    /// Append to [`Command`] so it can instantiate `self` via
    /// [`FromArgMatches::update_from_arg_matches_mut`]
    ///
    /// This is used to implement `#[command(flatten)]`
    ///
    /// See also [`CommandFactory::command_for_update`].
    fn augment_subcommands_for_update(cmd: Command) -> Command;
    /// Test whether `Self` can parse a specific subcommand
    fn has_subcommand(name: &str) -> bool;
}

/// Parse arguments into enums.
///
/// When deriving [`Parser`], a field whose type implements `ValueEnum` can have the attribute
/// `#[arg(value_enum)]` which will
/// - Call [`EnumValueParser`][crate::builder::EnumValueParser]
/// - Allowing using the `#[arg(default_value_t)]` attribute without implementing `Display`.
///
/// <div class="warning">
///
/// **NOTE:** Deriving requires the `derive` feature flag
///
/// </div>
pub trait ValueEnum: Sized + Clone {
    /// All possible argument values, in display order.
    fn value_variants<'a>() -> &'a [Self];

    /// Parse an argument into `Self`.
    // Trusted: provided method that can panic (`expect` when a listed variant has no
    // `to_possible_value`), so it can't carry a `requires` for implementors; Tier 3 (iterator `find`
    // with closures, `format!`). No `ensures`, so nothing is assumed about the result.
    #[verifier::external_body]
    fn from_str(input: &str, ignore_case: bool) -> Result<Self, String> {
        Self::value_variants()
            .iter()
            .find(|v| {
                v.to_possible_value()
                    .expect("ValueEnum::value_variants contains only values with a corresponding ValueEnum::to_possible_value")
                    .matches(input, ignore_case)
            })
            .cloned()
            .ok_or_else(|| format!("invalid variant: {input}"))
    }

    /// The canonical argument value.
    ///
    /// The value is `None` for skipped variants.
    fn to_possible_value(&self) -> Option<PossibleValue>;
}

} // verus!

verus! {

impl<T: Parser> Parser for Box<T> {
    // Not verified (pass B; external_body, no ensures: claims nothing): forwards to `T`'s impl, which has no spec (D22).
    #[verifier::external_body]
    fn parse() -> Self {
        Self::new(<T as Parser>::parse())
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): forwards to `T`'s impl, which has no spec (D22).
    #[verifier::external_body]
    fn try_parse() -> Result<Self, Error> {
        <T as Parser>::try_parse().map(Self::new)
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): forwards to `T`'s impl, which has no spec (D22).
    #[verifier::external_body]
    fn parse_from<I, It>(itr: I) -> Self
    where
        I: IntoIterator<Item = It>,
        It: Into<OsString> + Clone,
    {
        Self::new(<T as Parser>::parse_from(itr))
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): forwards to `T`'s impl, which has no spec (D22).
    #[verifier::external_body]
    fn try_parse_from<I, It>(itr: I) -> Result<Self, Error>
    where
        I: IntoIterator<Item = It>,
        It: Into<OsString> + Clone,
    {
        <T as Parser>::try_parse_from(itr).map(Self::new)
    }
}

impl<T: CommandFactory> CommandFactory for Box<T> {
    // Not verified (pass B; external_body, no ensures: claims nothing): forwards to `T`'s impl, which has no spec (D22).
    #[verifier::external_body]
    fn command() -> Command {
        <T as CommandFactory>::command()
    }
    // Not verified (pass B; external_body, no ensures: claims nothing): forwards to `T`'s impl, which has no spec (D22).
    #[verifier::external_body]
    fn command_for_update() -> Command {
        <T as CommandFactory>::command_for_update()
    }
}

impl<T: FromArgMatches> FromArgMatches for Box<T> {
    // Not verified (pass B; external_body, no ensures: claims nothing): forwards to `T`'s impl, which has no spec (D22).
    #[verifier::external_body]
    fn from_arg_matches(matches: &ArgMatches) -> Result<Self, Error> {
        <T as FromArgMatches>::from_arg_matches(matches).map(Self::new)
    }
    // Not verified (pass B; external_body, no ensures: claims nothing): forwards to `T`'s impl, which has no spec (D22).
    #[verifier::external_body]
    fn from_arg_matches_mut(matches: &mut ArgMatches) -> Result<Self, Error> {
        <T as FromArgMatches>::from_arg_matches_mut(matches).map(Self::new)
    }
    // Not verified (pass B; external_body, no ensures: claims nothing): forwards to `T`'s impl, which has no spec (D22).
    #[verifier::external_body]
    fn update_from_arg_matches(&mut self, matches: &ArgMatches) -> Result<(), Error> {
        <T as FromArgMatches>::update_from_arg_matches(self, matches)
    }
    // Not verified (pass B; external_body, no ensures: claims nothing): forwards to `T`'s impl, which has no spec (D22).
    #[verifier::external_body]
    fn update_from_arg_matches_mut(&mut self, matches: &mut ArgMatches) -> Result<(), Error> {
        <T as FromArgMatches>::update_from_arg_matches_mut(self, matches)
    }
}

impl<T: Args> Args for Box<T> {
    // Not verified (pass B; external_body, no ensures: claims nothing): forwards to `T`'s impl, which has no spec (D22).
    #[verifier::external_body]
    fn augment_args(cmd: Command) -> Command {
        <T as Args>::augment_args(cmd)
    }
    // Not verified (pass B; external_body, no ensures: claims nothing): forwards to `T`'s impl, which has no spec (D22).
    #[verifier::external_body]
    fn augment_args_for_update(cmd: Command) -> Command {
        <T as Args>::augment_args_for_update(cmd)
    }
}

impl<T: Subcommand> Subcommand for Box<T> {
    // Not verified (pass B; external_body, no ensures: claims nothing): forwards to `T`'s impl, which has no spec (D22).
    #[verifier::external_body]
    fn augment_subcommands(cmd: Command) -> Command {
        <T as Subcommand>::augment_subcommands(cmd)
    }
    // Not verified (pass B; external_body, no ensures: claims nothing): forwards to `T`'s impl, which has no spec (D22).
    #[verifier::external_body]
    fn augment_subcommands_for_update(cmd: Command) -> Command {
        <T as Subcommand>::augment_subcommands_for_update(cmd)
    }
    // Not verified (pass B; external_body, no ensures: claims nothing): forwards to `T`'s impl, which has no spec (D22).
    #[verifier::external_body]
    fn has_subcommand(name: &str) -> bool {
        <T as Subcommand>::has_subcommand(name)
    }
}

// Not verified (pass B; external_body, no ensures: claims nothing): builds `I::command()` (implementor code, no spec, D22) and formats the error with it.
#[verifier::external_body]
fn format_error<I: CommandFactory>(err: Error) -> Error {
    let mut cmd = I::command();
    err.format(&mut cmd)
}

impl FromArgMatches for () {
    fn from_arg_matches(_matches: &ArgMatches) -> (r: Result<Self, Error>)
        ensures
            r is Ok,
    {
        assert(false);
        Ok(())
    }

    fn update_from_arg_matches(&mut self, _matches: &ArgMatches) -> (r: Result<(), Error>)
        ensures
            r is Ok,
    {
        assert(false);
        Ok(())
    }
}

impl Args for () {
    fn augment_args(cmd: Command) -> (r: Command)
        ensures
            r == cmd,
    {
        assert(false);
        cmd
    }

    fn augment_args_for_update(cmd: Command) -> (r: Command)
        ensures
            r == cmd,
    {
        assert(false);
        cmd
    }
}

impl Subcommand for () {
    fn augment_subcommands(cmd: Command) -> (r: Command)
        ensures
            r == cmd,
    {
        assert(false);
        cmd
    }

    fn augment_subcommands_for_update(cmd: Command) -> (r: Command)
        ensures
            r == cmd,
    {
        assert(false);
        cmd
    }

    fn has_subcommand(_name: &str) -> (r: bool)
        ensures
            !r,
    {
        assert(false);
        false
    }
}

impl FromArgMatches for Infallible {
    // Not verified (pass B; external_body + ensures, trusted): `Error::raw` with a message (trait impl; `Infallible` has no value to return).
    #[verifier::external_body]
    fn from_arg_matches(_matches: &ArgMatches) -> (r: Result<Self, Error>)
        ensures
            // always an error: a subcommand is required but none was given
            r matches Err(e) && spec_error_kind(&e) == crate::error::ErrorKind::MissingSubcommand,
    {
        Err(Error::raw(
            crate::error::ErrorKind::MissingSubcommand,
            "a subcommand is required but one was not provided",
        ))
    }

    fn update_from_arg_matches(&mut self, _matches: &ArgMatches) -> (r: Result<(), Error>)
        ensures
            // never returns: no `Infallible` value exists, so this can't be called
            false,
    {
        assert(false);
        unreachable!(
            "there will never be an instance of Infallible and thus &mut self can never be called"
        );
    }
}

impl Subcommand for Infallible {
    fn augment_subcommands(cmd: Command) -> (r: Command)
        ensures
            r == cmd,
    {
        assert(false);
        cmd
    }

    fn augment_subcommands_for_update(cmd: Command) -> (r: Command)
        ensures
            r == cmd,
    {
        assert(false);
        cmd
    }

    fn has_subcommand(_name: &str) -> (r: bool)
        ensures
            !r,
    {
        assert(false);
        false
    }
}

} // verus!

/// Spec sanity checks for the `()`/`Infallible` impls (not part of the default verification run).
///
/// Run with `RUSTFLAGS="--cfg verus_client_tests" cargo verus focus --no-default-features --features std`.
/// Expected: `client_examples` verifies; `client_must_fail` reports exactly one failed assertion.
#[cfg(all(verus_keep_ghost, verus_client_tests))]
mod verus_client_tests {
    use super::*;

    verus! {

    fn client_examples(cmd: Command, m: &ArgMatches) {
        let ghost before = cmd;
        let cmd = <() as Args>::augment_args(cmd);
        assert(cmd == before);
        let cmd = <Infallible as Subcommand>::augment_subcommands_for_update(cmd);
        assert(cmd == before);
        let h = <() as Subcommand>::has_subcommand("x");
        assert(!h);
        let r = <() as FromArgMatches>::from_arg_matches(m);
        assert(r is Ok);
    }

    fn client_must_fail() {
        let h = <Infallible as Subcommand>::has_subcommand("x");
        assert(h);  // must fail: `Infallible` has no subcommands
    }

    } // verus!
}
