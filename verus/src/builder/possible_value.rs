use crate::builder::IntoResettable;
use crate::builder::Str;
use crate::builder::StyledStr;
#[cfg(feature = "help")]
use crate::util::Escape;
use crate::util::eq_ignore_case;
use vstd::prelude::*;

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
#[verus_verify]
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct PossibleValue {
    name: Str,
    help: Option<StyledStr>,
    aliases: Vec<Str>, // (name, visible)
    hide: bool,
}

verus! {

// Specification of `PossibleValue`: one `closed` accessor per (private) field.
impl PossibleValue {
    /// Spec: the name.
    pub closed spec fn spec_name(&self) -> Str {
        self.name
    }

    /// Spec: the help text.
    pub closed spec fn spec_help(&self) -> Option<StyledStr> {
        self.help
    }

    /// Spec: the (hidden) aliases, in the order added.
    pub closed spec fn spec_aliases(&self) -> Seq<Str> {
        self.aliases@
    }

    /// Spec: whether the value is hidden.
    pub closed spec fn spec_hide(&self) -> bool {
        self.hide
    }
}

} // verus!

#[verus_verify]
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
    #[verus_spec(ret =>
        ensures
            call_ensures(Into::<Str>::into, (name,), ret.spec_name()),
            ret.spec_help() is None,
            ret.spec_aliases() == Seq::<Str>::empty(),
            !ret.spec_hide(),
    )]
    pub fn new(name: impl Into<Str>) -> Self {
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
    #[verus_spec(ret =>
        ensures
            call_ensures(
                IntoResettable::<StyledStr>::into_resettable,
                (help,),
                crate::builder::Resettable::spec_from_option(ret.spec_help()),
            ),
            ret.spec_name() == self.spec_name(),
            ret.spec_aliases() == self.spec_aliases(),
            ret.spec_hide() == self.spec_hide(),
    )]
    pub fn help(mut self, help: impl IntoResettable<StyledStr>) -> Self {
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
    #[verus_spec(ret =>
        ensures
            ret.spec_hide() == yes,
            ret.spec_name() == self.spec_name(),
            ret.spec_help() == self.spec_help(),
            ret.spec_aliases() == self.spec_aliases(),
    )]
    pub fn hide(mut self, yes: bool) -> Self {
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
    #[verus_spec(ret =>
        ensures
            exists|r: crate::builder::Resettable<Str>|
                #[trigger] call_ensures(IntoResettable::<Str>::into_resettable, (name,), r)
                && ret.spec_aliases() == match r {
                    crate::builder::Resettable::Value(n) => self.spec_aliases().push(n),
                    crate::builder::Resettable::Reset => Seq::<Str>::empty(),
                },
            ret.spec_name() == self.spec_name(),
            ret.spec_help() == self.spec_help(),
            ret.spec_hide() == self.spec_hide(),
    )]
    pub fn alias(mut self, name: impl IntoResettable<Str>) -> Self {
        if let Some(name) = name.into_resettable().into_option() {
            self.aliases.push(name);
        } else {
            self.aliases.clear();
        }
        self
    }

}

// Not verified (see VERIFICATION.md): `aliases` extends a `Vec` from a generic iterator through a
// closure, which Verus does not support.
impl PossibleValue {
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
    pub fn aliases(mut self, names: impl IntoIterator<Item = impl Into<Str>>) -> Self {
        self.aliases.extend(names.into_iter().map(|a| a.into()));
        self
    }
}

/// Reflection
#[verus_verify]
impl PossibleValue {
    /// Get the name of the argument value
    #[inline]
    #[verus_spec(ret => ensures ret == self.spec_name().spec_as_str())]
    pub fn get_name(&self) -> &str {
        self.name.as_str()
    }

    /// Get the help specified for this argument, if any
    #[inline]
    #[verus_spec(ret =>
        ensures
            match (ret, self.spec_help()) {
                (Some(r), Some(h)) => *r == h,
                (None, None) => true,
                _ => false,
            },
    )]
    pub fn get_help(&self) -> Option<&StyledStr> {
        self.help.as_ref()
    }

    /// Report if [`PossibleValue::hide`] is set
    #[inline]
    #[verus_spec(ret => ensures ret == self.spec_hide())]
    pub fn is_hide_set(&self) -> bool {
        self.hide
    }

    /// Report if `PossibleValue` is not hidden and has a help message
    #[verus_spec(ret => ensures ret == (!self.spec_hide() && self.spec_help() is Some))]
    pub(crate) fn should_show_help(&self) -> bool {
        !self.hide && self.help.is_some()
    }
}

// Not verified (see VERIFICATION.md): these build iterators from closures (`get_name_and_aliases`,
// `matches`) or a `Cow` (`get_visible_quoted_name`), which Verus does not support.
impl PossibleValue {
    /// Get the name if argument value is not hidden, `None` otherwise,
    /// but wrapped in quotes if it contains whitespace
    #[cfg(feature = "help")]
    pub(crate) fn get_visible_quoted_name(&self) -> Option<std::borrow::Cow<'_, str>> {
        if !self.hide {
            Some(Escape(self.name.as_str()).to_cow())
        } else {
            None
        }
    }

    /// Returns all valid values of the argument value.
    ///
    /// Namely the name and all aliases.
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
    pub fn matches(&self, value: &str, ignore_case: bool) -> bool {
        if ignore_case {
            self.get_name_and_aliases()
                .any(|name| eq_ignore_case(name, value))
        } else {
            self.get_name_and_aliases().any(|name| name == value)
        }
    }
}

#[verus_verify]
impl<S: Into<Str>> From<S> for PossibleValue {
    #[verus_spec(ret =>
        ensures
            call_ensures(Into::<Str>::into, (s,), ret.spec_name()),
            ret.spec_help() is None,
            ret.spec_aliases() == Seq::<Str>::empty(),
            !ret.spec_hide(),
    )]
    fn from(s: S) -> Self {
        Self::new(s)
    }
}

// Specifications of std traits implemented above: these impls exist only for Verus, so the module
// is excluded from normal builds.
#[cfg(verus_keep_ghost)]
mod spec_impls {
    use super::*;
    use vstd::std_specs::convert::FromSpecImpl;

    verus! {

    // A `PossibleValue` is not determined by a spec value (its `Vec` and `StyledStr` are not), so
    // the `From` impl states its result in its own `ensures`.
    impl<S: Into<Str>> FromSpecImpl<S> for PossibleValue {
        open spec fn obeys_from_spec() -> bool {
            false
        }

        open spec fn from_spec(v: S) -> PossibleValue {
            arbitrary()
        }
    }

    } // verus!
}
