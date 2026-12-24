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
#[cfg(verus_keep_ghost)]
use crate::util::flat_map::{spec_borrows_eq_to, spec_eq_to, spec_is_first, spec_none_is};
use crate::util::{SUCCESS_CODE, USAGE_CODE, color::ColorChoice};
#[allow(unused_imports)]
use vstd::prelude::*;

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
#[verus_verify]
pub struct Error<F: ErrorFormatter = DefaultFormatter> {
    inner: Box<ErrorInner>,
    phantom: std::marker::PhantomData<F>,
}

#[verus_verify(external_derive)]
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

// Specification of `Error`: its kind, and (with `error-context`) its context, a list of entries in
// which a lookup finds the first entry of a kind. The message, the styles and the source are only
// used for printing, which is not modelled.
impl<F: ErrorFormatter> Error<F> {
    /// Spec: the kind of the error.
    pub closed spec fn spec_kind(&self) -> ErrorKind {
        self.inner.kind
    }

    /// Spec: the parts of the error that its setters leave alone: kind and context.
    pub closed spec fn spec_same_content<G: ErrorFormatter>(&self, other: &Error<G>) -> bool {
        self.inner.spec_same_content(&*other.inner)
    }
}

#[cfg(not(feature = "error-context"))]
impl<F: ErrorFormatter> Error<F> {
    /// Spec: the internal invariant (nothing to say without a context).
    pub open spec fn spec_wf(&self) -> bool {
        true
    }
}

#[cfg(not(feature = "error-context"))]
impl ErrorInner {
    pub closed spec fn spec_same_content(&self, other: &ErrorInner) -> bool {
        self.kind == other.kind
    }
}

#[cfg(feature = "error-context")]
impl ErrorInner {
    pub closed spec fn spec_same_content(&self, other: &ErrorInner) -> bool {
        &&& self.kind == other.kind
        &&& self.context.spec_keys() == other.context.spec_keys()
        &&& self.context.spec_values() == other.context.spec_values()
    }
}

#[cfg(feature = "error-context")]
impl<F: ErrorFormatter> Error<F> {
    /// Spec: the internal invariant: every context kind has a value.
    pub closed spec fn spec_wf(&self) -> bool {
        self.inner.context.spec_wf()
    }

    /// Spec: the context entries, in the order they were added.
    pub closed spec fn spec_context(&self) -> Seq<(ContextKind, ContextValue)> {
        Seq::new(
            self.inner.context.spec_keys().len(),
            |i: int| (self.inner.context.spec_keys()[i], self.inner.context.spec_values()[i]),
        )
    }

    /// Spec: the entry that lookups of `kind` find: the first one of that kind.
    pub open spec fn spec_is_entry(&self, kind: ContextKind, i: int) -> bool {
        &&& 0 <= i < self.spec_context().len()
        &&& self.spec_context()[i].0 == kind
        &&& forall|j: int| 0 <= j < i ==> (#[trigger] self.spec_context()[j]).0 != kind
    }

    /// Spec: there is no entry of this kind.
    pub open spec fn spec_lacks(&self, kind: ContextKind) -> bool {
        forall|j: int| 0 <= j < self.spec_context().len() ==> (#[trigger] self.spec_context()[j]).0 != kind
    }

    /// Lookups in the context map (by a key or a borrowed key) are lookups of `kind`.
    proof fn lemma_lookup(&self, kind: ContextKind)
        ensures
            forall|p: spec_fn(ContextKind) -> bool, i: int|
                (p == spec_eq_to(kind) || p == spec_borrows_eq_to::<ContextKind, ContextKind>(&kind)) ==>
                    #[trigger] spec_is_first(self.inner.context.spec_keys(), p, i) == self.spec_is_entry(kind, i),
            forall|p: spec_fn(ContextKind) -> bool|
                (p == spec_eq_to(kind) || p == spec_borrows_eq_to::<ContextKind, ContextKind>(&kind)) ==>
                    #[trigger] spec_none_is(self.inner.context.spec_keys(), p) == self.spec_lacks(kind),
    {
        let keys = self.inner.context.spec_keys();
        assert(forall|j: int| 0 <= j < keys.len() ==> (#[trigger] self.spec_context()[j]).0 == keys[j]);
        assert forall|p: spec_fn(ContextKind) -> bool, i: int|
            (p == spec_eq_to(kind) || p == spec_borrows_eq_to::<ContextKind, ContextKind>(&kind)) implies
                #[trigger] spec_is_first(keys, p, i) == self.spec_is_entry(kind, i) by {
            if self.spec_is_entry(kind, i) {
                assert forall|j: int| 0 <= j < i implies !p(#[trigger] keys[j]) by {
                    assert(self.spec_context()[j].0 != kind);
                }
            }
            if spec_is_first(keys, p, i) {
                assert(p(keys[i]));
            }
        }
        assert forall|p: spec_fn(ContextKind) -> bool|
            (p == spec_eq_to(kind) || p == spec_borrows_eq_to::<ContextKind, ContextKind>(&kind)) implies
                #[trigger] spec_none_is(keys, p) == self.spec_lacks(kind) by {
            if self.spec_lacks(kind) {
                assert forall|j: int| 0 <= j < keys.len() implies !p(#[trigger] keys[j]) by {
                    assert(self.spec_context()[j].0 != kind);
                }
            }
        }
    }
}

} // verus!

#[verus_verify]
impl<F: ErrorFormatter> Error<F> {
    /// Create an unformatted error
    ///
    /// This is for you need to pass the error up to
    /// a place that has access to the `Command` at which point you can call [`Error::format`].
    ///
    /// Prefer [`Command::error`] for generating errors.
    ///
    /// [`Command::error`]: crate::Command::error
    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == kind,
            ret.spec_wf(),
    )]
    pub fn raw(kind: ErrorKind, message: impl Display) -> Self {
        Self::new(kind).set_message(message.to_string())
    }
}

// Not verified: builds the command and renders its usage (`Command::_build_self`, `render_usage_`).
impl<F: ErrorFormatter> Error<F> {
    /// Format the existing message with the Command's context
    #[must_use]
    pub fn format(mut self, cmd: &mut Command) -> Self {
        cmd._build_self(false);
        let usage = cmd.render_usage_();
        if let Some(message) = self.inner.message.as_mut() {
            message.format(cmd, usage);
        }
        self.with_cmd(cmd)
    }
}

#[verus_verify]
impl<F: ErrorFormatter> Error<F> {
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
    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == kind,
            ret.spec_wf(),
    )]
    pub fn new(kind: ErrorKind) -> Self {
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
    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == self.spec_kind(),
            self.spec_wf() ==> ret.spec_wf(),
            ret.spec_same_content(&self),
    )]
    pub fn with_cmd(self, cmd: &Command) -> Self {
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
    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == self.spec_kind(),
            self.spec_wf() ==> ret.spec_wf(),
            ret.spec_same_content(&self),
    )]
    pub fn apply<EF: ErrorFormatter>(self) -> Error<EF> {
        Error {
            inner: self.inner,
            phantom: Default::default(),
        }
    }

    /// Type of error for programmatic processing
    #[verus_spec(ret =>
        ensures
            ret == self.spec_kind(),
    )]
    pub fn kind(&self) -> ErrorKind {
        self.inner.kind
    }
}

// Not verified: an iterator over `FlatMap::iter`, whose type implements `Iterator` in this crate.
impl<F: ErrorFormatter> Error<F> {
    /// Additional information to further qualify the error
    #[cfg(feature = "error-context")]
    pub fn context(&self) -> impl Iterator<Item = (ContextKind, &ContextValue)> {
        self.inner.context.iter().map(|(k, v)| (*k, v))
    }
}

#[verus_verify]
impl<F: ErrorFormatter> Error<F> {
    /// Lookup a piece of context
    #[inline(never)]
    #[cfg(feature = "error-context")]
    #[verus_spec(ret =>
        requires
            self.spec_wf(),
        ensures
            match ret {
                Some(v) => exists|i: int| #[trigger] self.spec_is_entry(kind, i) && *v == self.spec_context()[i].1,
                None => self.spec_lacks(kind),
            },
    )]
    pub fn get(&self, kind: ContextKind) -> Option<&ContextValue> {
        proof! {
            self.lemma_lookup(kind);
        }
        self.inner.context.get(&kind)
    }

    /// Insert a piece of context
    ///
    /// If this `ContextKind` is already present, its value is replaced and the old value is returned.
    #[inline(never)]
    #[cfg(feature = "error-context")]
    #[verus_spec(ret =>
        requires
            old(self).spec_wf(),
        ensures
            final(self).spec_kind() == old(self).spec_kind(),
            final(self).spec_wf(),
            match ret {
                Some(v) => exists|i: int| {
                    &&& #[trigger] old(self).spec_is_entry(kind, i)
                    &&& v == old(self).spec_context()[i].1
                    &&& final(self).spec_context() == old(self).spec_context().update(i, (kind, value))
                },
                None => {
                    &&& old(self).spec_lacks(kind)
                    &&& final(self).spec_context() == old(self).spec_context().push((kind, value))
                },
            },
    )]
    pub fn insert(&mut self, kind: ContextKind, value: ContextValue) -> Option<ContextValue> {
        proof! {
            self.lemma_lookup(kind);
        }
        let previous = self.inner.context.insert(kind, value);
        proof! {
            if previous is Some {
                let i = choose|i: int| #[trigger] spec_is_first(old(self).inner.context.spec_keys(), spec_eq_to(kind), i)
                    && previous->0 == old(self).inner.context.spec_values()[i]
                    && self.inner.context.spec_keys() == old(self).inner.context.spec_keys()
                    && self.inner.context.spec_values() == old(self).inner.context.spec_values().update(i, value);
                assert(old(self).spec_is_entry(kind, i));
                assert(self.spec_context() =~= old(self).spec_context().update(i, (kind, value)));
            } else {
                assert(self.spec_context() =~= old(self).spec_context().push((kind, value)));
            }
        }
        previous
    }

    /// Remove a piece of context, return the old value if any
    ///
    /// The context is currently implemented in a vector, so `remove` takes
    /// linear time.
    #[inline(never)]
    #[cfg(feature = "error-context")]
    #[verus_spec(ret =>
        requires
            old(self).spec_wf(),
        ensures
            final(self).spec_kind() == old(self).spec_kind(),
            final(self).spec_wf(),
            match ret {
                Some(v) => exists|i: int| {
                    &&& #[trigger] old(self).spec_is_entry(kind, i)
                    &&& v == old(self).spec_context()[i].1
                    &&& final(self).spec_context() == old(self).spec_context().remove(i)
                },
                None => {
                    &&& old(self).spec_lacks(kind)
                    &&& final(self).spec_context() == old(self).spec_context()
                },
            },
    )]
    pub fn remove(&mut self, kind: ContextKind) -> Option<ContextValue> {
        proof! {
            self.lemma_lookup(kind);
        }
        let previous = self.inner.context.remove(&kind);
        proof! {
            if previous is Some {
                let i = choose|i: int| #[trigger] spec_is_first(old(self).inner.context.spec_keys(), spec_borrows_eq_to::<ContextKind, ContextKind>(&kind), i)
                    && previous->0 == old(self).inner.context.spec_values()[i]
                    && self.inner.context.spec_keys() == old(self).inner.context.spec_keys().remove(i)
                    && self.inner.context.spec_values() == old(self).inner.context.spec_values().remove(i);
                assert(old(self).spec_is_entry(kind, i));
                assert(self.spec_context() =~= old(self).spec_context().remove(i));
            }
        }
        previous
    }

    /// Should the message be written to `stdout` or not?
    #[inline]
    #[verus_spec(ret =>
        ensures
            ret == !(self.spec_kind() is DisplayHelp || self.spec_kind() is DisplayVersion),
    )]
    pub fn use_stderr(&self) -> bool {
        self.stream() == Stream::Stderr
    }

    #[verus_spec(ret =>
        ensures
            ret == if self.spec_kind() is DisplayHelp || self.spec_kind() is DisplayVersion { Stream::Stdout } else { Stream::Stderr },
    )]
    pub(crate) fn stream(&self) -> Stream {
        match self.kind() {
            ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => Stream::Stdout,
            _ => Stream::Stderr,
        }
    }

    /// Returns the exit code that `.exit` will exit the process with.
    ///
    /// When the error's kind would print to `stderr` this returns `2`,
    /// else it returns `0`.
    #[verus_spec(ret =>
        ensures
            ret == if self.spec_kind() is DisplayHelp || self.spec_kind() is DisplayVersion { 0i32 } else { 2i32 },
    )]
    pub fn exit_code(&self) -> i32 {
        if self.use_stderr() {
            USAGE_CODE
        } else {
            SUCCESS_CODE
        }
    }
}

// Not verified: printing (`exit` does not return).
impl<F: ErrorFormatter> Error<F> {
    /// Prints the error and exits.
    ///
    /// Depending on the error kind, this either prints to `stderr` and exits with a status of `2`
    /// or prints to `stdout` and exits with a status of `0`.
    pub fn exit(&self) -> ! {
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
    pub fn render(&self) -> StyledStr {
        self.formatted().into_owned()
    }
}

#[verus_verify]
impl<F: ErrorFormatter> Error<F> {
    #[inline(never)]
    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == kind,
            ret.spec_wf(),
    )]
    fn for_app(kind: ErrorKind, cmd: &Command, styled: StyledStr) -> Self {
        Self::new(kind).set_message(styled).with_cmd(cmd)
    }

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == self.spec_kind(),
            self.spec_wf() ==> ret.spec_wf(),
            ret.spec_same_content(&self),
    )]
    pub(crate) fn set_message(mut self, message: impl Into<Message>) -> Self {
        self.inner.message = Some(message.into());
        self
    }

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == self.spec_kind(),
            self.spec_wf() ==> ret.spec_wf(),
            ret.spec_same_content(&self),
    )]
    pub(crate) fn set_source(mut self, source: Box<dyn error::Error + Send + Sync>) -> Self {
        self.inner.source = Some(source);
        self
    }

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == self.spec_kind(),
            self.spec_wf() ==> ret.spec_wf(),
            ret.spec_same_content(&self),
    )]
    pub(crate) fn set_styles(mut self, styles: Styles) -> Self {
        self.inner.styles = styles;
        self
    }

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == self.spec_kind(),
            self.spec_wf() ==> ret.spec_wf(),
            ret.spec_same_content(&self),
    )]
    pub(crate) fn set_color(mut self, color_when: ColorChoice) -> Self {
        self.inner.color_when = color_when;
        self
    }

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == self.spec_kind(),
            self.spec_wf() ==> ret.spec_wf(),
            ret.spec_same_content(&self),
    )]
    pub(crate) fn set_colored_help(mut self, color_help_when: ColorChoice) -> Self {
        self.inner.color_help_when = color_help_when;
        self
    }

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == self.spec_kind(),
            self.spec_wf() ==> ret.spec_wf(),
            ret.spec_same_content(&self),
    )]
    pub(crate) fn set_help_flag(mut self, help_flag: Option<Cow<'static, str>>) -> Self {
        self.inner.help_flag = help_flag;
        self
    }

    /// Does not verify if `ContextKind` is already present
    #[inline(never)]
    #[cfg(feature = "error-context")]
    #[verus_spec(ret =>
        requires
            self.spec_wf(),
        ensures
            ret.spec_kind() == self.spec_kind(),
            ret.spec_wf(),
            ret.spec_context() == self.spec_context().push((kind, value)),
    )]
    pub(crate) fn insert_context_unchecked(
        mut self,
        kind: ContextKind,
        value: ContextValue,
    ) -> Self {
        self.inner.context.insert_unchecked(kind, value);
        self
    }

    /// Does not verify if `ContextKind` is already present
    #[inline(never)]
    #[cfg(feature = "error-context")]
    #[verus_spec(ret =>
        requires
            self.spec_wf(),
        ensures
            ret.spec_kind() == self.spec_kind(),
            ret.spec_wf(),
            ret.spec_context() == self.spec_context() + context@,
    )]
    pub(crate) fn extend_context_unchecked<const N: usize>(
        mut self,
        context: [(ContextKind, ContextValue); N],
    ) -> Self {
        self.inner.context.extend_unchecked(context);
        self
    }

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == ErrorKind::DisplayHelp,
            ret.spec_wf(),
    )]
    pub(crate) fn display_help(cmd: &Command, styled: StyledStr) -> Self {
        Self::for_app(ErrorKind::DisplayHelp, cmd, styled)
    }

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand,
            ret.spec_wf(),
    )]
    pub(crate) fn display_help_error(cmd: &Command, styled: StyledStr) -> Self {
        Self::for_app(
            ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand,
            cmd,
            styled,
        )
    }

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == ErrorKind::DisplayVersion,
            ret.spec_wf(),
    )]
    pub(crate) fn display_version(cmd: &Command, styled: StyledStr) -> Self {
        Self::for_app(ErrorKind::DisplayVersion, cmd, styled)
    }

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == ErrorKind::ArgumentConflict,
            ret.spec_wf(),
    )]
    pub(crate) fn argument_conflict(
        cmd: &Command,
        arg: String,
        mut others: Vec<String>,
        usage: Option<StyledStr>,
    ) -> Self {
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

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == ErrorKind::ArgumentConflict,
            ret.spec_wf(),
    )]
    pub(crate) fn subcommand_conflict(
        cmd: &Command,
        sub: String,
        mut others: Vec<String>,
        usage: Option<StyledStr>,
    ) -> Self {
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

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == ErrorKind::InvalidValue,
            ret.spec_wf(),
    )]
    pub(crate) fn empty_value(cmd: &Command, good_vals: &[String], arg: String) -> Self {
        Self::invalid_value(cmd, "".to_owned(), good_vals, arg)
    }

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == ErrorKind::NoEquals,
            ret.spec_wf(),
    )]
    pub(crate) fn no_equals(cmd: &Command, arg: String, usage: Option<StyledStr>) -> Self {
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

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == ErrorKind::InvalidValue,
            ret.spec_wf(),
    )]
    pub(crate) fn invalid_value(
        cmd: &Command,
        bad_val: String,
        good_vals: &[String],
        arg: String,
    ) -> Self {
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

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == ErrorKind::InvalidSubcommand,
            ret.spec_wf(),
    )]
    pub(crate) fn invalid_subcommand(
        cmd: &Command,
        subcmd: String,
        did_you_mean: Vec<String>,
        name: String,
        suggested_trailing_arg: bool,
        usage: Option<StyledStr>,
    ) -> Self {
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

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == ErrorKind::InvalidSubcommand,
            ret.spec_wf(),
    )]
    pub(crate) fn unrecognized_subcommand(
        cmd: &Command,
        subcmd: String,
        usage: Option<StyledStr>,
    ) -> Self {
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

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == ErrorKind::MissingRequiredArgument,
            ret.spec_wf(),
    )]
    pub(crate) fn missing_required_argument(
        cmd: &Command,
        required: Vec<String>,
        usage: Option<StyledStr>,
    ) -> Self {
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

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == ErrorKind::MissingSubcommand,
            ret.spec_wf(),
    )]
    pub(crate) fn missing_subcommand(
        cmd: &Command,
        parent: String,
        available: Vec<String>,
        usage: Option<StyledStr>,
    ) -> Self {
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

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == ErrorKind::InvalidUtf8,
            ret.spec_wf(),
    )]
    pub(crate) fn invalid_utf8(cmd: &Command, usage: Option<StyledStr>) -> Self {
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

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == ErrorKind::TooManyValues,
            ret.spec_wf(),
    )]
    pub(crate) fn too_many_values(
        cmd: &Command,
        val: String,
        arg: String,
        usage: Option<StyledStr>,
    ) -> Self {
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

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == ErrorKind::TooFewValues,
            ret.spec_wf(),
    )]
    pub(crate) fn too_few_values(
        cmd: &Command,
        arg: String,
        min_vals: usize,
        curr_vals: usize,
        usage: Option<StyledStr>,
    ) -> Self {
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

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == ErrorKind::ValueValidation,
            ret.spec_wf(),
    )]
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

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == ErrorKind::WrongNumberOfValues,
            ret.spec_wf(),
    )]
    pub(crate) fn wrong_number_of_values(
        cmd: &Command,
        arg: String,
        num_vals: usize,
        curr_vals: usize,
        usage: Option<StyledStr>,
    ) -> Self {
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

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == ErrorKind::UnknownArgument,
            ret.spec_wf(),
    )]
    pub(crate) fn unknown_argument(
        cmd: &Command,
        arg: String,
        did_you_mean: Option<(String, Option<String>)>,
        suggested_trailing_arg: bool,
        usage: Option<StyledStr>,
    ) -> Self {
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

    #[verus_spec(ret =>
        ensures
            ret.spec_kind() == ErrorKind::UnknownArgument,
            ret.spec_wf(),
    )]
    pub(crate) fn unnecessary_double_dash(
        cmd: &Command,
        arg: String,
        usage: Option<StyledStr>,
    ) -> Self {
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
}

// Not verified: calls the formatter, whose trait method takes an `Error<Self>` (Verus rejects the cycle).
impl<F: ErrorFormatter> Error<F> {
    fn formatted(&self) -> Cow<'_, StyledStr> {
        if let Some(message) = self.inner.message.as_ref() {
            message.formatted(&self.inner.styles)
        } else {
            let styled = F::format_error(self);
            Cow::Owned(styled)
        }
    }
}

#[verus_verify]
impl<F: ErrorFormatter> From<io::Error> for Error<F> {
    #[verus_spec(ret => ensures ret.spec_kind() == ErrorKind::Io, ret.spec_wf())]
    fn from(e: io::Error) -> Self {
        Self::raw(ErrorKind::Io, e)
    }
}

#[verus_verify]
impl<F: ErrorFormatter> From<fmt::Error> for Error<F> {
    #[verus_spec(ret => ensures ret.spec_kind() == ErrorKind::Format, ret.spec_wf())]
    fn from(e: fmt::Error) -> Self {
        Self::raw(ErrorKind::Format, e)
    }
}

impl<F: ErrorFormatter> Debug for Error<F> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), fmt::Error> {
        self.inner.fmt(f)
    }
}

impl<F: ErrorFormatter> error::Error for Error<F> {
    #[allow(trivial_casts)]
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        self.inner.source.as_ref().map(|e| e.as_ref() as _)
    }
}

impl<F: ErrorFormatter> Display for Error<F> {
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

#[verus_verify(external_derive)]
#[derive(Clone, Debug)]
pub(crate) enum Message {
    Raw(String),
    Formatted(StyledStr),
}

#[verus_verify]
impl Message {
    #[verus_spec(
        ensures
            // a raw message is rendered, a formatted one is left alone
            *final(self) is Formatted,
            *old(self) is Formatted ==> *final(self) == *old(self),
    )]
    fn format(&mut self, cmd: &Command, usage: Option<StyledStr>) {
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

    #[verus_spec(ret => ensures *self matches Self::Formatted(s) ==> ret == Cow::<StyledStr>::Borrowed(&s))]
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

verus! {

// (not in `spec_impls` below: `Message` is private to the crate, so the bodies are `closed`, and
// closed bodies are visible only in this module)
#[cfg(verus_keep_ghost)]
impl vstd::std_specs::convert::FromSpecImpl<String> for Message {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    closed spec fn from_spec(v: String) -> Message {
        Message::Raw(v)
    }
}

#[cfg(verus_keep_ghost)]
impl vstd::std_specs::convert::FromSpecImpl<StyledStr> for Message {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    closed spec fn from_spec(v: StyledStr) -> Message {
        Message::Formatted(v)
    }
}

} // verus!

#[verus_verify]
impl From<String> for Message {
    fn from(inner: String) -> Self {
        Self::Raw(inner)
    }
}

#[verus_verify]
impl From<StyledStr> for Message {
    fn from(inner: StyledStr) -> Self {
        Self::Formatted(inner)
    }
}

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

#[cfg(not(feature = "debug"))]
#[verus_verify]
#[derive(Debug)]
struct Backtrace;

#[cfg(not(feature = "debug"))]
#[verus_verify]
impl Backtrace {
    #[verus_spec(ret => ensures ret is None)]
    fn new() -> Option<Self> {
        None
    }
}

#[cfg(not(feature = "debug"))]
impl Display for Backtrace {
    fn fmt(&self, _: &mut Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}

// Specifications of traits implemented above, for Verus only.
#[cfg(verus_keep_ghost)]
mod spec_impls {
    use super::*;
    use vstd::std_specs::convert::FromSpecImpl;

    verus! {

    // (these impls state their result in their own `ensures`)
    impl<F: ErrorFormatter> FromSpecImpl<io::Error> for Error<F> {
        open spec fn obeys_from_spec() -> bool {
            false
        }

        open spec fn from_spec(v: io::Error) -> Error<F> {
            arbitrary()
        }
    }

    impl<F: ErrorFormatter> FromSpecImpl<fmt::Error> for Error<F> {
        open spec fn obeys_from_spec() -> bool {
            false
        }

        open spec fn from_spec(v: fmt::Error) -> Error<F> {
            arbitrary()
        }
    }

    } // verus!
}

#[test]
fn check_auto_traits() {
    static_assertions::assert_impl_all!(Error: Send, Sync, Unpin);
}
