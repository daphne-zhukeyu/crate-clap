use crate::builder::IntoResettable;
use crate::builder::Str;
use crate::builder::StyledStr;
#[cfg(feature = "help")]
use crate::util::Escape;
use crate::util::eq_ignore_case;
#[cfg(verus_keep_ghost)]
use crate::builder::resettable::Resettable;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::convert::FromSpecImpl;
use vstd::prelude::*;

verus! {

/// A possible value of an argument.
///
/// This is used for specifying [possible values] of [Args].
///
/// See also [`PossibleValuesParser`][crate::builder::PossibleValuesParser]
///
/// <div class="warning">
///
/// **NOTE:** Most likely you can use strings, rather than `PossibleValue` as it is only required
/// to [hide] single values from help messages and shell completions or to attach [help] to
/// possible values.
///
/// </div>
///
/// # Examples
///
/// ```rust
/// # use clap_builder as clap;
/// # use clap::{Arg, builder::PossibleValue, ArgAction};
/// let cfg = Arg::new("config")
///     .action(ArgAction::Set)
///     .value_name("FILE")
///     .value_parser([
///         PossibleValue::new("fast"),
///         PossibleValue::new("slow").help("slower than fast"),
///         PossibleValue::new("secret speed").hide(true)
///     ]);
/// ```
///
/// [Args]: crate::Arg
/// [possible values]: crate::builder::ValueParser::possible_values
/// [hide]: PossibleValue::hide()
/// [help]: PossibleValue::help()
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PossibleValue {
    name: Str,
    help: Option<StyledStr>,
    aliases: Vec<Str>, // (name, visible)
    hide: bool,
}

/// A possible value as the builder methods describe it (ghost view of `PossibleValue`).
#[cfg(verus_keep_ghost)]
pub ghost struct PossibleValueView {
    /// The value's name, as matched against user input and shown in help.
    pub name: Str,
    /// Help text, if any.
    pub help: Option<StyledStr>,
    /// Hidden aliases, in the order they were added.
    pub aliases: Seq<Str>,
    /// Whether the value is hidden from help and completions.
    pub hide: bool,
}

#[cfg(verus_keep_ghost)]
impl PossibleValueView {
    /// Whether `value` is the name or one of the aliases (compared with `eq_ignore_case` when
    /// `ignore_case`, exactly otherwise).
    pub open spec fn spec_matches(self, value: Seq<char>, ignore_case: bool) -> bool {
        let names = seq![self.name@] + self.aliases.map_values(|a: Str| a@);
        exists|i: int| 0 <= i < names.len() && (if ignore_case {
            crate::verus_std_specs::spec_eq_ignore_case(#[trigger] names[i], value)
        } else {
            names[i] == value
        })
    }
}

#[cfg(verus_keep_ghost)]
impl View for PossibleValue {
    type V = PossibleValueView;

    closed spec fn view(&self) -> PossibleValueView {
        PossibleValueView {
            name: self.name,
            help: self.help,
            aliases: self.aliases@,
            hide: self.hide,
        }
    }
}

/// What `#[derive(Default)]` gives: no help, no aliases, not hidden (`name` is `Str::default()`).
///
/// Trusted: Verus treats a derived `Default` impl as external (no body checked, no spec), so this
/// states what the derive expands to, using each field's `Default` (`None`, an empty `Vec`, `false`).
#[cfg(verus_keep_ghost)]
pub assume_specification[ <PossibleValue as Default>::default ]() -> (r: PossibleValue)
    ensures
        r@.help is None,
        r@.aliases.len() == 0,
        !r@.hide,
;

impl PossibleValue {
    /// Create a [`PossibleValue`] with its name.
    ///
    /// The name will be used to decide whether this value was provided by the user to an argument.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** In case it is not [hidden] it will also be shown in help messages for arguments
    /// that use it as a [possible value] and have not hidden them through [`Arg::hide_possible_values(true)`].
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::builder::PossibleValue;
    /// PossibleValue::new("fast")
    /// # ;
    /// ```
    /// [hidden]: PossibleValue::hide
    /// [possible value]: crate::builder::PossibleValuesParser
    /// [`Arg::hide_possible_values(true)`]: crate::Arg::hide_possible_values()
    // The name is what `name.into()` returns; there is no help, no alias, and the value is shown.
    pub fn new(name: impl Into<Str>) -> (r: Self)
        ensures
            call_ensures(Into::<Str>::into, (name,), r@.name),
            r@.help is None,
            r@.aliases.len() == 0,
            !r@.hide,
    {
        assert(false);
        Self {
            name: name.into(),
            ..Default::default()
        }
    }

    /// Sets the help description of the value.
    ///
    /// This is typically displayed in completions (where supported) and should be a short, one-line
    /// description.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::builder::PossibleValue;
    /// PossibleValue::new("slow")
    ///     .help("not fast")
    /// # ;
    /// ```
    #[inline]
    #[must_use]
    // The help becomes what `help.into_resettable()` gives (`None` after a reset); nothing else changes.
    pub fn help(mut self, help: impl IntoResettable<StyledStr>) -> (r: Self)
        ensures
            call_ensures(
                IntoResettable::<StyledStr>::into_resettable,
                (help,),
                Resettable::spec_from_option(r@.help),
            ),
            r@ == (PossibleValueView { help: r@.help, ..self@ }),
    {
        assert(false);
        self.help = help.into_resettable().into_option();
        self
    }

    /// Hides this value from help and shell completions.
    ///
    /// This is an alternative to hiding through [`Arg::hide_possible_values(true)`], if you only
    /// want to hide some values.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::builder::PossibleValue;
    /// PossibleValue::new("secret")
    ///     .hide(true)
    /// # ;
    /// ```
    /// [`Arg::hide_possible_values(true)`]: crate::Arg::hide_possible_values()
    #[inline]
    #[must_use]
    pub fn hide(mut self, yes: bool) -> (r: Self)
        ensures
            r@ == (PossibleValueView { hide: yes, ..self@ }),
    {
        assert(false);
        self.hide = yes;
        self
    }

    /// Sets a *hidden* alias for this argument value.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::builder::PossibleValue;
    /// PossibleValue::new("slow")
    ///     .alias("not-fast")
    /// # ;
    /// ```
    #[must_use]
    // If `name.into_resettable()` gives `Value(n)`, `n` is appended to the aliases; if it gives
    // `Reset`, all aliases are removed. Nothing else changes.
    pub fn alias(mut self, name: impl IntoResettable<Str>) -> (r: Self)
        ensures
            r@.aliases.len() == 0 ==> call_ensures(
                IntoResettable::<Str>::into_resettable,
                (name,),
                Resettable::Reset,
            ),
            r@.aliases.len() > 0 ==> {
                &&& r@.aliases.drop_last() == self@.aliases
                &&& call_ensures(
                    IntoResettable::<Str>::into_resettable,
                    (name,),
                    Resettable::Value(r@.aliases.last()),
                )
            },
            r@ == (PossibleValueView { aliases: r@.aliases, ..self@ }),
    {
        assert(false);
        if let Some(name) = name.into_resettable().into_option() {
            self.aliases.push(name);
        } else {
            self.aliases.clear();
        }
        self
    }

    /// Sets multiple *hidden* aliases for this argument value.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::builder::PossibleValue;
    /// PossibleValue::new("slow")
    ///     .aliases(["not-fast", "snake-like"])
    /// # ;
    /// ```
    #[must_use]
    // Not verified (pass B; external_body + ensures, trusted): Tier 3, generic `IntoIterator` + `map`; appends, so the spec states the old aliases stay first and nothing else changes.
    #[verifier::external_body]
    pub fn aliases(mut self, names: impl IntoIterator<Item = impl Into<Str>>) -> (r: Self)
        ensures
            // the new aliases are added after the existing ones
            self@.aliases.is_prefix_of(r@.aliases),
            r@ == (PossibleValueView { aliases: r@.aliases, ..self@ }),
    {
        self.aliases.extend(names.into_iter().map(|a| a.into()));
        self
    }
}

/// Reflection
impl PossibleValue {
    /// Get the name of the argument value
    #[inline]
    pub fn get_name(&self) -> (r: &str)
        ensures
            r == self@.name.spec_as_str(),
            r@ == self@.name@,
    {
        assert(false);
        self.name.as_str()
    }

    /// Get the help specified for this argument, if any
    #[inline]
    pub fn get_help(&self) -> (r: Option<&StyledStr>)
        ensures
            r is Some <==> self@.help is Some,
            r matches Some(h) ==> *h == self@.help->Some_0,
    {
        assert(false);
        self.help.as_ref()
    }

    /// Report if [`PossibleValue::hide`] is set
    #[inline]
    pub fn is_hide_set(&self) -> (r: bool)
        ensures
            r == self@.hide,
    {
        assert(false);
        self.hide
    }

    /// Report if `PossibleValue` is not hidden and has a help message
    pub(crate) fn should_show_help(&self) -> (r: bool)
        ensures
            r == (!self@.hide && self@.help is Some),
    {
        assert(false);
        !self.hide && self.help.is_some()
    }

    /// Get the name if argument value is not hidden, `None` otherwise,
    /// but wrapped in quotes if it contains whitespace
    #[cfg(feature = "help")]
    // Trusted body: `Escape::to_cow` (quoting via `format!`). `Cow` contents are not modelled, so
    // the spec says only when a name is returned.
    #[verifier::external_body]
    pub(crate) fn get_visible_quoted_name(&self) -> (r: Option<std::borrow::Cow<'_, str>>)
        ensures
            r is Some <==> !self@.hide,
    {
        if !self.hide {
            Some(Escape(self.name.as_str()).to_cow())
        } else {
            None
        }
    }

    /// Returns all valid values of the argument value.
    ///
    /// Namely the name and all aliases.
    // Not verified (Tier 3): builds an iterator chain (`once`, `chain`, `map`). `external_body` so the
    // `verus!` closure rewrite does not reach the closure; no `ensures`, so nothing is assumed.
    #[verifier::external_body]
    pub fn get_name_and_aliases(&self) -> impl Iterator<Item = &str> + '_ {
        std::iter::once(self.get_name()).chain(self.aliases.iter().map(|s| s.as_str()))
    }

    /// Tests if the value is valid for this argument value
    ///
    /// The value is valid if it is either the name or one of the aliases.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::builder::PossibleValue;
    /// let arg_value = PossibleValue::new("fast").alias("not-slow");
    ///
    /// assert!(arg_value.matches("fast", false));
    /// assert!(arg_value.matches("not-slow", false));
    ///
    /// assert!(arg_value.matches("FAST", true));
    /// assert!(!arg_value.matches("FAST", false));
    /// ```
    // Not verified (pass B; external_body + ensures, trusted): iterator `any` with closures; see `get_name_and_aliases`.
    #[verifier::external_body]
    pub fn matches(&self, value: &str, ignore_case: bool) -> (r: bool)
        ensures
            r == self@.spec_matches(value@, ignore_case),
    {
        if ignore_case {
            self.get_name_and_aliases()
                .any(|name| eq_ignore_case(name, value))
        } else {
            self.get_name_and_aliases().any(|name| name == value)
        }
    }
}

/// `PossibleValue::from(s)` is `PossibleValue::new(s)` (stated on the impl below).
#[cfg(verus_keep_ghost)]
impl<S: Into<Str>> FromSpecImpl<S> for PossibleValue {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(s: S) -> Self {
        arbitrary()
    }
}

impl<S: Into<Str>> From<S> for PossibleValue {
    fn from(s: S) -> (r: Self)
        ensures
            call_ensures(Into::<Str>::into, (s,), r@.name),
            r@.help is None,
            r@.aliases.len() == 0,
            !r@.hide,
    {
        assert(false);
        Self::new(s)
    }
}

} // verus!

/// Spec sanity checks for `PossibleValue` clients (not part of the default verification run).
///
/// Run with `RUSTFLAGS="--cfg verus_client_tests" cargo verus focus --no-default-features --features std`.
/// Expected: `client_examples` verifies; `client_must_fail` reports exactly one failed assertion.
#[cfg(all(verus_keep_ghost, verus_client_tests))]
mod verus_client_tests {
    use super::*;

    verus! {

    fn client_examples() {
        broadcast use Str::lemma_spec_from_static;

        let fast: &'static str = "fast";
        let alias: Option<&'static str> = Some("not-slow");
        let help: Option<&'static str> = Some("faster than slow");
        let v = PossibleValue::new(fast);
        assert(v@.name == Str::spec_from_static(fast));
        assert(v@.aliases.len() == 0 && v@.help is None && !v@.hide);
        let v = v.alias(alias).help(help).hide(true);
        assert(v@.name == Str::spec_from_static(fast));
        assert(v@.aliases == seq![Str::spec_from_static("not-slow")]);
        assert(v@.help->Some_0@ == "faster than slow"@);
        let shown = v.should_show_help();
        assert(!shown);  // hidden values don't show help
        let n = v.get_name();
        assert(n@ == fast@);
        let none: Option<&'static str> = None;
        let v = v.alias(none);
        assert(v@.aliases.len() == 0);
    }

    fn client_must_fail() {
        let v = PossibleValue::new("fast").hide(true).hide(false);
        let h = v.is_hide_set();
        assert(h);  // must fail: the last `hide` call wins
    }

    } // verus!
}
