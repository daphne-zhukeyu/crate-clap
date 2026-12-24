//! Error reporting

#![cfg_attr(not(feature = "error-context"), allow(dead_code))]
#![cfg_attr(not(feature = "error-context"), allow(unused_imports))]
#![cfg_attr(not(feature = "error-context"), allow(unused_variables))]
#![cfg_attr(not(feature = "error-context"), allow(unused_mut))]
#![cfg_attr(not(feature = "error-context"), allow(clippy::let_and_return))]

// Std
use std::{
    borrow::Cow,
    convert::From,
    error,
    fmt::{self, Debug, Display, Formatter},
    io,
    result::Result as StdResult,
};

// Internal
use crate::Command;
use crate::builder::StyledStr;
use crate::builder::Styles;
use crate::output::fmt::Colorizer;
use crate::output::fmt::Stream;
use crate::parser::features::suggestions;
use crate::util::FlatMap;
use crate::util::{SUCCESS_CODE, USAGE_CODE, color::ColorChoice};
use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use crate::verus_std_specs::spec_error_kind;
#[cfg(all(verus_keep_ghost, feature = "error-context"))]
use crate::verus_std_specs::spec_error_context;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::convert::FromSpecImpl;

#[cfg(feature = "error-context")]
mod context;
mod format;
mod kind;

pub use format::ErrorFormatter;
pub use format::KindFormatter;
pub use kind::ErrorKind;

#[cfg(feature = "error-context")]
pub use context::ContextKind;
#[cfg(feature = "error-context")]
pub use context::ContextValue;
#[cfg(feature = "error-context")]
pub use format::RichFormatter;

#[cfg(not(feature = "error-context"))]
pub use KindFormatter as DefaultFormatter;
#[cfg(feature = "error-context")]
pub use RichFormatter as DefaultFormatter;

/// Short hand for [`Result`] type
///
/// [`Result`]: std::result::Result
pub type Result<T, E = Error> = StdResult<T, E>;

/// Command Line Argument Parser Error
///
/// See [`Command::error`] to create an error.
///
/// [`Command::error`]: crate::Command::error
pub struct Error<F: ErrorFormatter = DefaultFormatter> {
    inner: Box<ErrorInner>,
    phantom: std::marker::PhantomData<F>,
}

#[derive(Debug)]
struct ErrorInner {
    kind: ErrorKind,
    #[cfg(feature = "error-context")]
    context: FlatMap<ContextKind, ContextValue>,
    message: Option<Message>,
    source: Option<Box<dyn error::Error + Send + Sync>>,
    help_flag: Option<Cow<'static, str>>,
    styles: Styles,
    color_when: ColorChoice,
    color_help_when: ColorChoice,
    backtrace: Option<Backtrace>,
}

verus! {

impl<F: ErrorFormatter> Error<F> {
    /// Create an unformatted error
    ///
    /// This is for you need to pass the error up to
    /// a place that has access to the `Command` at which point you can call [`Error::format`].
    ///
    /// Prefer [`Command::error`] for generating errors.
    ///
    /// [`Command::error`]: crate::Command::error
    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub fn raw(kind: ErrorKind, message: impl Display) -> (r: Self)
        ensures
            spec_error_kind(&r) == kind,
    {
        Self::new(kind).set_message(message.to_string())
    }

    /// Format the existing message with the Command's context
    #[must_use]
    // Not verified (pass B; external_body + ensures, trusted): builds `cmd` and renders usage into the message.
    #[verifier::external_body]
    pub fn format(mut self, cmd: &mut Command) -> (r: Self)
        ensures
            // the kind is unchanged
            spec_error_kind(&r) == spec_error_kind(&self),
    {
        cmd._build_self(false);
        let usage = cmd.render_usage_();
        if let Some(message) = self.inner.message.as_mut() {
            message.format(cmd, usage);
        }
        self.with_cmd(cmd)
    }

    /// Create an error with a pre-defined message
    ///
    /// See also
    /// - [`Error::insert`]
    /// - [`Error::with_cmd`]
    ///
    /// # Example
    ///
    /// ```rust
    /// # #[cfg(feature = "error-context")] {
    /// # use clap_builder as clap;
    /// # use clap::error::ErrorKind;
    /// # use clap::error::ContextKind;
    /// # use clap::error::ContextValue;
    ///
    /// let cmd = clap::Command::new("prog");
    ///
    /// let mut err = clap::Error::new(ErrorKind::ValueValidation)
    ///     .with_cmd(&cmd);
    /// err.insert(ContextKind::InvalidArg, ContextValue::String("--foo".to_owned()));
    /// err.insert(ContextKind::InvalidValue, ContextValue::String("bar".to_owned()));
    ///
    /// err.print();
    /// # }
    /// ```
    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub fn new(kind: ErrorKind) -> (r: Self)
        ensures
            spec_error_kind(&r) == kind,
    {
        Self {
            inner: Box::new(ErrorInner {
                kind,
                #[cfg(feature = "error-context")]
                context: FlatMap::new(),
                message: None,
                source: None,
                help_flag: None,
                styles: Styles::plain(),
                color_when: ColorChoice::Never,
                color_help_when: ColorChoice::Never,
                backtrace: Backtrace::new(),
            }),
            phantom: Default::default(),
        }
    }

    /// Apply [`Command`]'s formatting to the error
    ///
    /// Generally, this is used with [`Error::new`]
    // Not verified (pass B; external_body + ensures, trusted): copies the command's styles and color settings into the opaque `Error`.
    #[verifier::external_body]
    pub fn with_cmd(self, cmd: &Command) -> (r: Self)
        ensures
            // the kind is unchanged
            spec_error_kind(&r) == spec_error_kind(&self),
    {
        self.set_styles(cmd.get_styles().clone())
            .set_color(cmd.get_color())
            .set_colored_help(cmd.color_help())
            .set_help_flag(format::get_help_flag(cmd))
    }

    /// Apply an alternative formatter to the error
    ///
    /// # Example
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// # use clap::Arg;
    /// # use clap::error::KindFormatter;
    /// let cmd = Command::new("foo")
    ///     .arg(Arg::new("input").required(true));
    /// let matches = cmd
    ///     .try_get_matches_from(["foo", "input.txt"])
    ///     .map_err(|e| e.apply::<KindFormatter>())
    ///     .unwrap_or_else(|e| e.exit());
    /// ```
    // Not verified (pass B; external_body + ensures, trusted): changes only the formatter type parameter.
    #[verifier::external_body]
    pub fn apply<EF: ErrorFormatter>(self) -> (r: Error<EF>)
        ensures
            spec_error_kind(&r) == spec_error_kind(&self),
    {
        Error {
            inner: self.inner,
            phantom: Default::default(),
        }
    }

    /// Type of error for programmatic processing
    // Not verified (pass B; external_body + ensures, trusted): reads the opaque `Error`.
    #[verifier::external_body]
    pub fn kind(&self) -> (r: ErrorKind)
        ensures
            r == spec_error_kind(self),
    {
        self.inner.kind
    }

    /// Additional information to further qualify the error
    #[cfg(feature = "error-context")]
    // Not verified (pass B; external_body, no ensures: claims nothing): returns an iterator (D13).
    #[verifier::external_body]
    pub fn context(&self) -> impl Iterator<Item = (ContextKind, &ContextValue)> {
        self.inner.context.iter().map(|(k, v)| (*k, v))
    }

    /// Lookup a piece of context
    #[inline(never)]
    #[cfg(feature = "error-context")]
    // Not verified (pass B; external_body + ensures, trusted): looks up the opaque context map.
    #[verifier::external_body]
    pub fn get(&self, kind: ContextKind) -> (r: Option<&ContextValue>)
        ensures
            r is Some <==> spec_error_context(self).contains_key(kind),
            r matches Some(v) ==> *v == spec_error_context(self)[kind],
    {
        self.inner.context.get(&kind)
    }

    /// Insert a piece of context
    ///
    /// If this `ContextKind` is already present, its value is replaced and the old value is returned.
    #[inline(never)]
    #[cfg(feature = "error-context")]
    // Not verified (pass B; external_body + ensures, trusted): updates the opaque context map.
    #[verifier::external_body]
    pub fn insert(&mut self, kind: ContextKind, value: ContextValue) -> (r: Option<ContextValue>)
        ensures
            spec_error_context(final(self)) == spec_error_context(old(self)).insert(kind, value),
            spec_error_kind(final(self)) == spec_error_kind(old(self)),
            // the previous value, if any
            r is Some <==> spec_error_context(old(self)).contains_key(kind),
            r matches Some(v) ==> v == spec_error_context(old(self))[kind],
    {
        self.inner.context.insert(kind, value)
    }

    /// Remove a piece of context, return the old value if any
    ///
    /// The context is currently implemented in a vector, so `remove` takes
    /// linear time.
    #[inline(never)]
    #[cfg(feature = "error-context")]
    // Not verified (pass B; external_body + ensures, trusted): updates the opaque context map.
    #[verifier::external_body]
    pub fn remove(&mut self, kind: ContextKind) -> (r: Option<ContextValue>)
        ensures
            spec_error_context(final(self)) == spec_error_context(old(self)).remove(kind),
            spec_error_kind(final(self)) == spec_error_kind(old(self)),
            r is Some <==> spec_error_context(old(self)).contains_key(kind),
            r matches Some(v) ==> v == spec_error_context(old(self))[kind],
    {
        self.inner.context.remove(&kind)
    }

    /// Should the message be written to `stdout` or not?
    #[inline]
    // Not verified (pass B; external_body + ensures, trusted): reads the opaque `Error`.
    #[verifier::external_body]
    pub fn use_stderr(&self) -> (r: bool)
        ensures
            // help and version output go to stdout; everything else is an error on stderr
            r <==> !(spec_error_kind(self) is DisplayHelp || spec_error_kind(self) is DisplayVersion),
    {
        self.stream() == Stream::Stderr
    }

    // Not verified (pass B; external_body + ensures, trusted): reads the opaque `Error`.
    #[verifier::external_body]
    pub(crate) fn stream(&self) -> (r: Stream)
        ensures
            r == (if spec_error_kind(self) is DisplayHelp || spec_error_kind(self) is DisplayVersion { Stream::Stdout } else { Stream::Stderr }),
    {
        match self.kind() {
            ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => Stream::Stdout,
            _ => Stream::Stderr,
        }
    }

    /// Returns the exit code that `.exit` will exit the process with.
    ///
    /// When the error's kind would print to `stderr` this returns `2`,
    /// else it returns `0`.
    // Not verified (pass B; external_body + ensures, trusted): reads the opaque `Error`.
    #[verifier::external_body]
    pub fn exit_code(&self) -> (r: i32)
        ensures
            // `USAGE_CODE` (2) for errors, `SUCCESS_CODE` (0) for help and version output
            r == (if spec_error_kind(self) is DisplayHelp || spec_error_kind(self) is DisplayVersion { 0i32 } else { 2i32 }),
    {
        if self.use_stderr() {
            USAGE_CODE
        } else {
            SUCCESS_CODE
        }
    }

    /// Prints the error and exits.
    ///
    /// Depending on the error kind, this either prints to `stderr` and exits with a status of `2`
    /// or prints to `stdout` and exits with a status of `0`.
    // Not verified (pass B; external_body, no ensures: claims nothing): prints and calls `std::process::exit` (does not return).
    #[verifier::external_body]
    pub fn exit(&self) ->! {
        // Swallow broken pipe errors
        let _ = self.print();
        std::process::exit(self.exit_code());
    }

    /// Prints formatted and colored error to `stdout` or `stderr` according to its error kind
    ///
    /// # Example
    /// ```no_run
    /// # use clap_builder as clap;
    /// use clap::Command;
    ///
    /// match Command::new("Command").try_get_matches() {
    ///     Ok(matches) => {
    ///         // do_something
    ///     },
    ///     Err(err) => {
    ///         err.print().expect("Error writing Error");
    ///         // do_something
    ///     },
    /// };
    /// ```
    // Not verified (pass B; external_body, no ensures: claims nothing): writes to the terminal (`io::Result`).
    #[verifier::external_body]
    pub fn print(&self) -> io::Result<()> {
        let style = self.formatted();
        let color_when = if matches!(
            self.kind(),
            ErrorKind::DisplayHelp | ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand,
        ) {
            self.inner.color_help_when
        } else {
            self.inner.color_when
        };
        let c = Colorizer::new(self.stream(), color_when).with_content(style.into_owned());
        c.print()
    }

    /// Render the error message to a [`StyledStr`].
    ///
    /// # Example
    /// ```no_run
    /// # use clap_builder as clap;
    /// use clap::Command;
    ///
    /// match Command::new("Command").try_get_matches() {
    ///     Ok(matches) => {
    ///         // do_something
    ///     },
    ///     Err(err) => {
    ///         let err = err.render();
    ///         println!("{err}");
    ///         // do_something
    ///     },
    /// };
    /// ```
    // Not verified (pass B; external_body, no ensures: claims nothing): renders the message (formatted output is not modelled).
    #[verifier::external_body]
    pub fn render(&self) -> StyledStr {
        self.formatted().into_owned()
    }

    #[inline(never)]
    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    fn for_app(kind: ErrorKind, cmd: &Command, styled: StyledStr) -> (r: Self)
        ensures
            spec_error_kind(&r) == kind,
    {
        Self::new(kind).set_message(styled).with_cmd(cmd)
    }

    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub(crate) fn set_message(mut self, message: impl Into<Message>) -> (r: Self)
        ensures
            // the kind is unchanged
            spec_error_kind(&r) == spec_error_kind(&self),
    {
        self.inner.message = Some(message.into());
        self
    }

    // Not verified (external): takes `Box<dyn error::Error + Send + Sync>` (Verus rejects a `dyn` with more than one trait).
    #[verifier::external]
    pub(crate) fn set_source(mut self, source: Box<dyn error::Error + Send + Sync>) -> Self {
        self.inner.source = Some(source);
        self
    }

    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub(crate) fn set_styles(mut self, styles: Styles) -> (r: Self)
        ensures
            // the kind is unchanged
            spec_error_kind(&r) == spec_error_kind(&self),
    {
        self.inner.styles = styles;
        self
    }

    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub(crate) fn set_color(mut self, color_when: ColorChoice) -> (r: Self)
        ensures
            // the kind is unchanged
            spec_error_kind(&r) == spec_error_kind(&self),
    {
        self.inner.color_when = color_when;
        self
    }

    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub(crate) fn set_colored_help(mut self, color_help_when: ColorChoice) -> (r: Self)
        ensures
            // the kind is unchanged
            spec_error_kind(&r) == spec_error_kind(&self),
    {
        self.inner.color_help_when = color_help_when;
        self
    }

    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub(crate) fn set_help_flag(mut self, help_flag: Option<Cow<'static, str>>) -> (r: Self)
        ensures
            // the kind is unchanged
            spec_error_kind(&r) == spec_error_kind(&self),
    {
        self.inner.help_flag = help_flag;
        self
    }

    /// Does not verify if `ContextKind` is already present
    #[inline(never)]
    #[cfg(feature = "error-context")]
    // Not verified (pass B; external_body + ensures, trusted): pushes onto the opaque context map without checking for the key.
    #[verifier::external_body]
    pub(crate) fn insert_context_unchecked(
        mut self,
        kind: ContextKind,
        value: ContextValue,
    ) -> (r: Self)
        ensures
            // the kind is unchanged
            spec_error_kind(&r) == spec_error_kind(&self),
            // context already there is kept
            forall|k: ContextKind| #[trigger] spec_error_context(&self).contains_key(k) ==>
                spec_error_context(&r).contains_key(k) && spec_error_context(&r)[k] == spec_error_context(&self)[k],
            // a new kind gets the value
            !spec_error_context(&self).contains_key(kind) ==> spec_error_context(&r) == spec_error_context(&self).insert(kind, value),
    {
        self.inner.context.insert_unchecked(kind, value);
        self
    }

    /// Does not verify if `ContextKind` is already present
    #[inline(never)]
    #[cfg(feature = "error-context")]
    // Not verified (pass B; external_body + ensures, trusted): pushes onto the opaque context map without checking for the keys.
    #[verifier::external_body]
    pub(crate) fn extend_context_unchecked<const N: usize>(
        mut self,
        context: [(ContextKind, ContextValue); N],
    ) -> (r: Self)
        ensures
            // the kind is unchanged
            spec_error_kind(&r) == spec_error_kind(&self),
            // context already there is kept
            forall|k: ContextKind| #[trigger] spec_error_context(&self).contains_key(k) ==>
                spec_error_context(&r).contains_key(k) && spec_error_context(&r)[k] == spec_error_context(&self)[k],
    {
        self.inner.context.extend_unchecked(context);
        self
    }

    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub(crate) fn display_help(cmd: &Command, styled: StyledStr) -> (r: Self)
        ensures
            spec_error_kind(&r) == ErrorKind::DisplayHelp,
    {
        Self::for_app(ErrorKind::DisplayHelp, cmd, styled)
    }

    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub(crate) fn display_help_error(cmd: &Command, styled: StyledStr) -> (r: Self)
        ensures
            spec_error_kind(&r) == ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand,
    {
        Self::for_app(
            ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand,
            cmd,
            styled,
        )
    }

    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub(crate) fn display_version(cmd: &Command, styled: StyledStr) -> (r: Self)
        ensures
            spec_error_kind(&r) == ErrorKind::DisplayVersion,
    {
        Self::for_app(ErrorKind::DisplayVersion, cmd, styled)
    }

    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub(crate) fn argument_conflict(
        cmd: &Command,
        arg: String,
        mut others: Vec<String>,
        usage: Option<StyledStr>,
    ) -> (r: Self)
        ensures
            spec_error_kind(&r) == ErrorKind::ArgumentConflict,
    {
        let mut err = Self::new(ErrorKind::ArgumentConflict).with_cmd(cmd);

        #[cfg(feature = "error-context")]
        {
            let others = match others.len() {
                0 => ContextValue::None,
                1 => ContextValue::String(others.pop().unwrap()),
                _ => ContextValue::Strings(others),
            };
            err = err.extend_context_unchecked([
                (ContextKind::InvalidArg, ContextValue::String(arg)),
                (ContextKind::PriorArg, others),
            ]);
            if let Some(usage) = usage {
                err = err
                    .insert_context_unchecked(ContextKind::Usage, ContextValue::StyledStr(usage));
            }
        }

        err
    }

    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub(crate) fn subcommand_conflict(
        cmd: &Command,
        sub: String,
        mut others: Vec<String>,
        usage: Option<StyledStr>,
    ) -> (r: Self)
        ensures
            // the code uses `ArgumentConflict` for subcommands too
            spec_error_kind(&r) == ErrorKind::ArgumentConflict,
    {
        let mut err = Self::new(ErrorKind::ArgumentConflict).with_cmd(cmd);

        #[cfg(feature = "error-context")]
        {
            let others = match others.len() {
                0 => ContextValue::None,
                1 => ContextValue::String(others.pop().unwrap()),
                _ => ContextValue::Strings(others),
            };
            err = err.extend_context_unchecked([
                (ContextKind::InvalidSubcommand, ContextValue::String(sub)),
                (ContextKind::PriorArg, others),
            ]);
            if let Some(usage) = usage {
                err = err
                    .insert_context_unchecked(ContextKind::Usage, ContextValue::StyledStr(usage));
            }
        }

        err
    }

    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub(crate) fn empty_value(cmd: &Command, good_vals: &[String], arg: String) -> (r: Self)
        ensures
            // reported as an invalid (empty) value
            spec_error_kind(&r) == ErrorKind::InvalidValue,
    {
        Self::invalid_value(cmd, "".to_owned(), good_vals, arg)
    }

    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub(crate) fn no_equals(cmd: &Command, arg: String, usage: Option<StyledStr>) -> (r: Self)
        ensures
            spec_error_kind(&r) == ErrorKind::NoEquals,
    {
        let mut err = Self::new(ErrorKind::NoEquals).with_cmd(cmd);

        #[cfg(feature = "error-context")]
        {
            err = err
                .extend_context_unchecked([(ContextKind::InvalidArg, ContextValue::String(arg))]);
            if let Some(usage) = usage {
                err = err
                    .insert_context_unchecked(ContextKind::Usage, ContextValue::StyledStr(usage));
            }
        }

        err
    }

    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub(crate) fn invalid_value(
        cmd: &Command,
        bad_val: String,
        good_vals: &[String],
        arg: String,
    ) -> (r: Self)
        ensures
            spec_error_kind(&r) == ErrorKind::InvalidValue,
    {
        let suggestion = suggestions::did_you_mean(&bad_val, good_vals.iter()).pop();
        let mut err = Self::new(ErrorKind::InvalidValue).with_cmd(cmd);

        #[cfg(feature = "error-context")]
        {
            err = err.extend_context_unchecked([
                (ContextKind::InvalidArg, ContextValue::String(arg)),
                (ContextKind::InvalidValue, ContextValue::String(bad_val)),
                (
                    ContextKind::ValidValue,
                    ContextValue::Strings(good_vals.iter().map(|s| (*s).clone()).collect()),
                ),
            ]);
            if let Some(suggestion) = suggestion {
                err = err.insert_context_unchecked(
                    ContextKind::SuggestedValue,
                    ContextValue::String(suggestion),
                );
            }
        }

        err
    }

    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub(crate) fn invalid_subcommand(
        cmd: &Command,
        subcmd: String,
        did_you_mean: Vec<String>,
        name: String,
        suggested_trailing_arg: bool,
        usage: Option<StyledStr>,
    ) -> (r: Self)
        ensures
            spec_error_kind(&r) == ErrorKind::InvalidSubcommand,
    {
        use std::fmt::Write as _;
        let styles = cmd.get_styles();
        let invalid = &styles.get_invalid();
        let valid = &styles.get_valid();
        let mut err = Self::new(ErrorKind::InvalidSubcommand).with_cmd(cmd);

        #[cfg(feature = "error-context")]
        {
            let mut suggestions = vec![];
            if suggested_trailing_arg {
                let mut styled_suggestion = StyledStr::new();
                let _ = write!(
                    styled_suggestion,
                    "to pass '{invalid}{subcmd}{invalid:#}' as a value, use '{valid}{name} -- {subcmd}{valid:#}'",
                );
                suggestions.push(styled_suggestion);
            }

            err = err.extend_context_unchecked([
                (ContextKind::InvalidSubcommand, ContextValue::String(subcmd)),
                (
                    ContextKind::SuggestedSubcommand,
                    ContextValue::Strings(did_you_mean),
                ),
                (
                    ContextKind::Suggested,
                    ContextValue::StyledStrs(suggestions),
                ),
            ]);
            if let Some(usage) = usage {
                err = err
                    .insert_context_unchecked(ContextKind::Usage, ContextValue::StyledStr(usage));
            }
        }

        err
    }

    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub(crate) fn unrecognized_subcommand(
        cmd: &Command,
        subcmd: String,
        usage: Option<StyledStr>,
    ) -> (r: Self)
        ensures
            spec_error_kind(&r) == ErrorKind::InvalidSubcommand,
    {
        let mut err = Self::new(ErrorKind::InvalidSubcommand).with_cmd(cmd);

        #[cfg(feature = "error-context")]
        {
            err = err.extend_context_unchecked([(
                ContextKind::InvalidSubcommand,
                ContextValue::String(subcmd),
            )]);
            if let Some(usage) = usage {
                err = err
                    .insert_context_unchecked(ContextKind::Usage, ContextValue::StyledStr(usage));
            }
        }

        err
    }

    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub(crate) fn missing_required_argument(
        cmd: &Command,
        required: Vec<String>,
        usage: Option<StyledStr>,
    ) -> (r: Self)
        ensures
            spec_error_kind(&r) == ErrorKind::MissingRequiredArgument,
    {
        let mut err = Self::new(ErrorKind::MissingRequiredArgument).with_cmd(cmd);

        #[cfg(feature = "error-context")]
        {
            err = err.extend_context_unchecked([(
                ContextKind::InvalidArg,
                ContextValue::Strings(required),
            )]);
            if let Some(usage) = usage {
                err = err
                    .insert_context_unchecked(ContextKind::Usage, ContextValue::StyledStr(usage));
            }
        }

        err
    }

    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub(crate) fn missing_subcommand(
        cmd: &Command,
        parent: String,
        available: Vec<String>,
        usage: Option<StyledStr>,
    ) -> (r: Self)
        ensures
            spec_error_kind(&r) == ErrorKind::MissingSubcommand,
    {
        let mut err = Self::new(ErrorKind::MissingSubcommand).with_cmd(cmd);

        #[cfg(feature = "error-context")]
        {
            err = err.extend_context_unchecked([
                (ContextKind::InvalidSubcommand, ContextValue::String(parent)),
                (
                    ContextKind::ValidSubcommand,
                    ContextValue::Strings(available),
                ),
            ]);
            if let Some(usage) = usage {
                err = err
                    .insert_context_unchecked(ContextKind::Usage, ContextValue::StyledStr(usage));
            }
        }

        err
    }

    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub(crate) fn invalid_utf8(cmd: &Command, usage: Option<StyledStr>) -> (r: Self)
        ensures
            spec_error_kind(&r) == ErrorKind::InvalidUtf8,
    {
        let mut err = Self::new(ErrorKind::InvalidUtf8).with_cmd(cmd);

        #[cfg(feature = "error-context")]
        {
            if let Some(usage) = usage {
                err = err
                    .insert_context_unchecked(ContextKind::Usage, ContextValue::StyledStr(usage));
            }
        }

        err
    }

    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub(crate) fn too_many_values(
        cmd: &Command,
        val: String,
        arg: String,
        usage: Option<StyledStr>,
    ) -> (r: Self)
        ensures
            spec_error_kind(&r) == ErrorKind::TooManyValues,
    {
        let mut err = Self::new(ErrorKind::TooManyValues).with_cmd(cmd);

        #[cfg(feature = "error-context")]
        {
            err = err.extend_context_unchecked([
                (ContextKind::InvalidArg, ContextValue::String(arg)),
                (ContextKind::InvalidValue, ContextValue::String(val)),
            ]);
            if let Some(usage) = usage {
                err = err
                    .insert_context_unchecked(ContextKind::Usage, ContextValue::StyledStr(usage));
            }
        }

        err
    }

    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub(crate) fn too_few_values(
        cmd: &Command,
        arg: String,
        min_vals: usize,
        curr_vals: usize,
        usage: Option<StyledStr>,
    ) -> (r: Self)
        ensures
            spec_error_kind(&r) == ErrorKind::TooFewValues,
    {
        let mut err = Self::new(ErrorKind::TooFewValues).with_cmd(cmd);

        #[cfg(feature = "error-context")]
        {
            err = err.extend_context_unchecked([
                (ContextKind::InvalidArg, ContextValue::String(arg)),
                (
                    ContextKind::MinValues,
                    ContextValue::Number(min_vals as isize),
                ),
                (
                    ContextKind::ActualNumValues,
                    ContextValue::Number(curr_vals as isize),
                ),
            ]);
            if let Some(usage) = usage {
                err = err
                    .insert_context_unchecked(ContextKind::Usage, ContextValue::StyledStr(usage));
            }
        }

        err
    }

    // Not verified (external): takes `Box<dyn error::Error + Send + Sync>` (Verus rejects a `dyn` with more than one trait).
    #[verifier::external]
    pub(crate) fn value_validation(
        arg: String,
        val: String,
        err: Box<dyn error::Error + Send + Sync>,
    ) -> Self {
        let mut err = Self::new(ErrorKind::ValueValidation).set_source(err);

        #[cfg(feature = "error-context")]
        {
            err = err.extend_context_unchecked([
                (ContextKind::InvalidArg, ContextValue::String(arg)),
                (ContextKind::InvalidValue, ContextValue::String(val)),
            ]);
        }

        err
    }

    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub(crate) fn wrong_number_of_values(
        cmd: &Command,
        arg: String,
        num_vals: usize,
        curr_vals: usize,
        usage: Option<StyledStr>,
    ) -> (r: Self)
        ensures
            spec_error_kind(&r) == ErrorKind::WrongNumberOfValues,
    {
        let mut err = Self::new(ErrorKind::WrongNumberOfValues).with_cmd(cmd);

        #[cfg(feature = "error-context")]
        {
            err = err.extend_context_unchecked([
                (ContextKind::InvalidArg, ContextValue::String(arg)),
                (
                    ContextKind::ExpectedNumValues,
                    ContextValue::Number(num_vals as isize),
                ),
                (
                    ContextKind::ActualNumValues,
                    ContextValue::Number(curr_vals as isize),
                ),
            ]);
            if let Some(usage) = usage {
                err = err
                    .insert_context_unchecked(ContextKind::Usage, ContextValue::StyledStr(usage));
            }
        }

        err
    }

    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub(crate) fn unknown_argument(
        cmd: &Command,
        arg: String,
        did_you_mean: Option<(String, Option<String>)>,
        suggested_trailing_arg: bool,
        usage: Option<StyledStr>,
    ) -> (r: Self)
        ensures
            spec_error_kind(&r) == ErrorKind::UnknownArgument,
    {
        use std::fmt::Write as _;
        let styles = cmd.get_styles();
        let invalid = &styles.get_invalid();
        let valid = &styles.get_valid();
        let mut err = Self::new(ErrorKind::UnknownArgument).with_cmd(cmd);

        #[cfg(feature = "error-context")]
        {
            let mut suggestions = vec![];
            if suggested_trailing_arg {
                let mut styled_suggestion = StyledStr::new();
                let _ = write!(
                    styled_suggestion,
                    "to pass '{invalid}{arg}{invalid:#}' as a value, use '{valid}-- {arg}{valid:#}'",
                );
                suggestions.push(styled_suggestion);
            }

            err = err
                .extend_context_unchecked([(ContextKind::InvalidArg, ContextValue::String(arg))]);
            if let Some(usage) = usage {
                err = err
                    .insert_context_unchecked(ContextKind::Usage, ContextValue::StyledStr(usage));
            }
            match did_you_mean {
                Some((flag, Some(sub))) => {
                    let mut styled_suggestion = StyledStr::new();
                    let _ = write!(styled_suggestion, "'{valid}{sub} {flag}{valid:#}' exists",);
                    suggestions.push(styled_suggestion);
                }
                Some((flag, None)) => {
                    err = err.insert_context_unchecked(
                        ContextKind::SuggestedArg,
                        ContextValue::String(flag),
                    );
                }
                None => {}
            }
            if !suggestions.is_empty() {
                err = err.insert_context_unchecked(
                    ContextKind::Suggested,
                    ContextValue::StyledStrs(suggestions),
                );
            }
        }

        err
    }

    // Not verified (pass B; external_body + ensures, trusted): builds a `Box<ErrorInner>` (the `Error` type is opaque to Verus: its inner struct holds a `dyn Error + Send + Sync`).
    #[verifier::external_body]
    pub(crate) fn unnecessary_double_dash(
        cmd: &Command,
        arg: String,
        usage: Option<StyledStr>,
    ) -> (r: Self)
        ensures
            // reported as an unknown argument
            spec_error_kind(&r) == ErrorKind::UnknownArgument,
    {
        use std::fmt::Write as _;
        let styles = cmd.get_styles();
        let invalid = &styles.get_invalid();
        let valid = &styles.get_valid();
        let mut err = Self::new(ErrorKind::UnknownArgument).with_cmd(cmd);

        #[cfg(feature = "error-context")]
        {
            let mut styled_suggestion = StyledStr::new();
            let _ = write!(
                styled_suggestion,
                "subcommand '{valid}{arg}{valid:#}' exists; to use it, remove the '{invalid}--{invalid:#}' before it",
            );

            err = err.extend_context_unchecked([
                (ContextKind::InvalidArg, ContextValue::String(arg)),
                (
                    ContextKind::Suggested,
                    ContextValue::StyledStrs(vec![styled_suggestion]),
                ),
            ]);
            if let Some(usage) = usage {
                err = err
                    .insert_context_unchecked(ContextKind::Usage, ContextValue::StyledStr(usage));
            }
        }

        err
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): returns a `Cow` of the rendered message (formatted output is not modelled).
    #[verifier::external_body]
    fn formatted(&self) -> Cow<'_, StyledStr> {
        if let Some(message) = self.inner.message.as_ref() {
            message.formatted(&self.inner.styles)
        } else {
            let styled = F::format_error(self);
            Cow::Owned(styled)
        }
    }
}

} // verus!

verus! {

#[cfg(verus_keep_ghost)]
impl<F: ErrorFormatter> FromSpecImpl<io::Error> for Error<F> {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(e: io::Error) -> Self {
        arbitrary()
    }
}

impl<F: ErrorFormatter> From<io::Error> for Error<F> {
    fn from(e: io::Error) -> (r: Self)
        ensures
            spec_error_kind(&r) == ErrorKind::Io,
    {
        assert(false);
        Self::raw(ErrorKind::Io, e)
    }
}

} // verus!

verus! {

#[cfg(verus_keep_ghost)]
impl<F: ErrorFormatter> FromSpecImpl<fmt::Error> for Error<F> {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(e: fmt::Error) -> Self {
        arbitrary()
    }
}

impl<F: ErrorFormatter> From<fmt::Error> for Error<F> {
    fn from(e: fmt::Error) -> (r: Self)
        ensures
            spec_error_kind(&r) == ErrorKind::Format,
    {
        assert(false);
        Self::raw(ErrorKind::Format, e)
    }
}

} // verus!

verus! {

impl<F: ErrorFormatter> Debug for Error<F> {
    // Not verified (pass B; external_body, no ensures: claims nothing): trait impl: formatting / `source` through the opaque `Error` (formatted output and the `dyn` source are not modelled).
    #[verifier::external_body]
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), fmt::Error> {
        self.inner.fmt(f)
    }
}

// Not verified (external): `std::error::Error::source` can't be declared to Verus (its `dyn Error` return type makes
// the declaration cyclic), and a trait impl can only be external as a whole.
#[verifier::external]
impl<F: ErrorFormatter> error::Error for Error<F> {
    #[allow(trivial_casts)]
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        self.inner.source.as_ref().map(|e| e.as_ref() as _)
    }
}

impl<F: ErrorFormatter> Display for Error<F> {
    // Not verified (pass B; external_body, no ensures: claims nothing): trait impl: formatting / `source` through the opaque `Error` (formatted output and the `dyn` source are not modelled).
    #[verifier::external_body]
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // Assuming `self.message` already has a trailing newline, from `try_help` or similar
        ok!(write!(f, "{}", self.formatted()));
        if let Some(backtrace) = self.inner.backtrace.as_ref() {
            ok!(writeln!(f));
            ok!(writeln!(f, "Backtrace:"));
            ok!(writeln!(f, "{backtrace}"));
        }
        Ok(())
    }
}

} // verus!

verus! {

#[derive(Clone, Debug)]
pub(crate) enum Message {
    Raw(String),
    Formatted(StyledStr),
}

impl Message {
    // Not verified (pass B; external_body + ensures, trusted): `mem::swap` and rendering of the message.
    #[verifier::external_body]
    fn format(&mut self, cmd: &Command, usage: Option<StyledStr>)
        ensures
            // a raw message is rendered; an already formatted one is left alone
            *final(self) is Formatted,
            *old(self) is Formatted ==> *final(self) == *old(self),
    {
        match self {
            Self::Raw(s) => {
                let mut message = String::new();
                std::mem::swap(s, &mut message);

                let styled = format::format_error_message(
                    &message,
                    cmd.get_styles(),
                    Some(cmd),
                    usage.as_ref(),
                );

                *self = Self::Formatted(styled);
            }
            Self::Formatted(_) => {}
        }
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): returns a `Cow` of the rendered message (formatted output is not modelled).
    #[verifier::external_body]
    fn formatted(&self, styles: &Styles) -> Cow<'_, StyledStr> {
        match self {
            Self::Raw(s) => {
                let styled = format::format_error_message(s, styles, None, None);

                Cow::Owned(styled)
            }
            Self::Formatted(s) => Cow::Borrowed(s),
        }
    }
}

#[cfg(verus_keep_ghost)]
impl FromSpecImpl<String> for Message {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    closed spec fn from_spec(inner: String) -> Self {
        Message::Raw(inner)
    }
}

impl From<String> for Message {
    fn from(inner: String) -> Self {
        assert(false);
        Self::Raw(inner)
    }
}

#[cfg(verus_keep_ghost)]
impl FromSpecImpl<StyledStr> for Message {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    closed spec fn from_spec(inner: StyledStr) -> Self {
        Message::Formatted(inner)
    }
}

impl From<StyledStr> for Message {
    fn from(inner: StyledStr) -> Self {
        assert(false);
        Self::Formatted(inner)
    }
}

} // verus!

// `debug` feature (out of scope: not in the checked configs, PROGRESS D1): left outside `verus!`.
#[cfg(feature = "debug")]
#[derive(Debug)]
struct Backtrace(backtrace::Backtrace);

#[cfg(feature = "debug")]
impl Backtrace {
    fn new() -> Option<Self> {
        Some(Self(backtrace::Backtrace::new()))
    }
}

#[cfg(feature = "debug")]
impl Display for Backtrace {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        // `backtrace::Backtrace` uses `Debug` instead of `Display`
        write!(f, "{:?}", self.0)
    }
}

verus! {

#[cfg(not(feature = "debug"))]
#[derive(Debug)]
struct Backtrace;

#[cfg(not(feature = "debug"))]
impl Backtrace {
    fn new() -> (r: Option<Self>)
        ensures
            // no backtrace without the `debug` feature
            r is None,
    {
        assert(false);
        None
    }
}

#[cfg(not(feature = "debug"))]
impl Display for Backtrace {
    // Not verified (pass B; external_body, no ensures: claims nothing): trait impl: formats through `fmt::Formatter` (writes nothing).
    #[verifier::external_body]
    fn fmt(&self, _: &mut Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}

} // verus!

/// Spec sanity checks for `Error` clients (not part of the default verification run).
///
/// Run with `RUSTFLAGS="--cfg verus_client_tests" cargo verus focus --no-default-features --features std`.
/// Expected: `client_examples` verifies; `client_must_fail` reports exactly one failed assertion.
#[cfg(all(verus_keep_ghost, verus_client_tests))]
mod verus_client_tests {
    use super::*;

    verus! {

    fn client_examples() {
        let e = Error::<KindFormatter>::new(ErrorKind::InvalidValue);
        let k = e.kind();
        assert(k == ErrorKind::InvalidValue);
        let u = e.use_stderr();
        assert(u);
        let c = e.exit_code();
        assert(c == 2);
        let e2 = e.apply::<KindFormatter>();
        assert(spec_error_kind(&e2) == ErrorKind::InvalidValue);
        let h = Error::<KindFormatter>::new(ErrorKind::DisplayHelp);
        let c2 = h.exit_code();
        assert(c2 == 0);
    }

    fn client_must_fail() {
        let h = Error::<KindFormatter>::new(ErrorKind::DisplayVersion);
        let u = h.use_stderr();
        assert(u);  // must fail: version output goes to stdout
    }

    } // verus!
}

#[test]
fn check_auto_traits() {
    static_assertions::assert_impl_all!(Error: Send, Sync, Unpin);
}
