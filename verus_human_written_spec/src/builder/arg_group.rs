// Internal
use crate::builder::IntoResettable;
use crate::util::Id;
#[cfg(verus_keep_ghost)]
use crate::builder::resettable::Resettable;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::convert::FromSpecImpl;
use vstd::prelude::*;

verus! {

/// Specifies a logical group of [arguments]
///
/// You can use this for
/// - applying validation to an entire group, like [`ArgGroup::multiple`]
/// - validate relationships between an argument and a group, like [conflicts] or [requirements]
/// - check which argument in a group was specified on the command-line
///
/// For visually grouping arguments in help, see instead
/// [`Arg::help_heading`][crate::Arg::help_heading].
///
/// # Examples
///
/// The following example demonstrates using an `ArgGroup` to ensure that one, and only one, of
/// the arguments from the specified group is present at runtime.
///
/// ```rust
/// # use clap_builder as clap;
/// # use clap::{Command, arg, ArgGroup, error::ErrorKind};
/// let result = Command::new("cmd")
///     .arg(arg!(--"set-ver" <ver> "set the version manually"))
///     .arg(arg!(--major           "auto increase major"))
///     .arg(arg!(--minor           "auto increase minor"))
///     .arg(arg!(--patch           "auto increase patch"))
///     .group(ArgGroup::new("vers")
///          .args(["set-ver", "major", "minor", "patch"])
///          .required(true))
///     .try_get_matches_from(vec!["cmd", "--major", "--patch"]);
/// // Because we used two args in the group it's an error
/// assert!(result.is_err());
/// let err = result.unwrap_err();
/// assert_eq!(err.kind(), ErrorKind::ArgumentConflict);
/// ```
///
/// This next example shows a passing parse of the same scenario
/// ```rust
/// # use clap_builder as clap;
/// # use clap::{Command, arg, ArgGroup, Id};
/// let result = Command::new("cmd")
///     .arg(arg!(--"set-ver" <ver> "set the version manually"))
///     .arg(arg!(--major           "auto increase major"))
///     .arg(arg!(--minor           "auto increase minor"))
///     .arg(arg!(--patch           "auto increase patch"))
///     .group(ArgGroup::new("vers")
///          .args(["set-ver", "major", "minor","patch"])
///          .required(true))
///     .try_get_matches_from(vec!["cmd", "--major"]);
/// assert!(result.is_ok());
/// let matches = result.unwrap();
/// // We may not know which of the args was used, so we can test for the group...
/// assert!(matches.contains_id("vers"));
/// // We can also ask the group which arg was used
/// assert_eq!(matches
///     .get_one::<Id>("vers")
///     .expect("`vers` is required")
///     .as_str(),
///     "major"
/// );
/// // we could also alternatively check each arg individually (not shown here)
/// ```
/// [arguments]: crate::Arg
/// [conflicts]: crate::Arg::conflicts_with()
/// [requirements]: crate::Arg::requires()
#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub struct ArgGroup {
    pub(crate) id: Id,
    pub(crate) args: Vec<Id>,
    pub(crate) required: bool,
    pub(crate) requires: Vec<Id>,
    pub(crate) conflicts: Vec<Id>,
    pub(crate) multiple: bool,
}

/// A group as the builder methods describe it (ghost view of `ArgGroup`).
#[cfg(verus_keep_ghost)]
pub ghost struct ArgGroupView {
    pub id: Id,
    /// Member arguments, in the order added.
    pub args: Seq<Id>,
    pub required: bool,
    /// Arguments or groups this group requires, in the order added.
    pub requires: Seq<Id>,
    /// Arguments or groups this group conflicts with, in the order added.
    pub conflicts: Seq<Id>,
    pub multiple: bool,
}

#[cfg(verus_keep_ghost)]
impl View for ArgGroup {
    type V = ArgGroupView;

    closed spec fn view(&self) -> ArgGroupView {
        ArgGroupView {
            id: self.id,
            args: self.args@,
            required: self.required,
            requires: self.requires@,
            conflicts: self.conflicts@,
            multiple: self.multiple,
        }
    }
}

/// What `#[derive(Default)]` gives: no members, not required, no requirements or conflicts,
/// not `multiple` (`id` is `Id::default()`).
///
/// Trusted: Verus treats a derived `Default` impl as external (see `PossibleValue`'s), so this
/// states what the derive expands to (empty `Vec`s, `false`).
#[cfg(verus_keep_ghost)]
pub assume_specification[ <ArgGroup as Default>::default ]() -> (r: ArgGroup)
    ensures
        r@.args.len() == 0,
        !r@.required,
        r@.requires.len() == 0,
        r@.conflicts.len() == 0,
        !r@.multiple,
;

/// # Builder
impl ArgGroup {
    /// Create a `ArgGroup` using a unique name.
    ///
    /// The name will be used to get values from the group or refer to the group inside of conflict
    /// and requirement rules.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, ArgGroup};
    /// ArgGroup::new("config")
    /// # ;
    /// ```
    // The id is what `id.into()` returns; everything else is empty or `false`.
    pub fn new(id: impl Into<Id>) -> (r: Self)
        ensures
            call_ensures(Into::<Id>::into, (id,), r@.id),
            r@.args.len() == 0,
            !r@.required,
            r@.requires.len() == 0,
            r@.conflicts.len() == 0,
            !r@.multiple,
    {
        assert(false);
        Self::default().id(id)
    }

    /// Sets the group name.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, ArgGroup};
    /// ArgGroup::default().id("config")
    /// # ;
    /// ```
    #[must_use]
    pub fn id(mut self, id: impl Into<Id>) -> (r: Self)
        ensures
            call_ensures(Into::<Id>::into, (id,), r@.id),
            r@ == (ArgGroupView { id: r@.id, ..self@ }),
    {
        assert(false);
        self.id = id.into();
        self
    }

    /// Adds an [argument] to this group by name
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgGroup, ArgAction};
    /// let m = Command::new("myprog")
    ///     .arg(Arg::new("flag")
    ///         .short('f')
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("color")
    ///         .short('c')
    ///         .action(ArgAction::SetTrue))
    ///     .group(ArgGroup::new("req_flags")
    ///         .arg("flag")
    ///         .arg("color"))
    ///     .get_matches_from(vec!["myprog", "-f"]);
    /// // maybe we don't know which of the two flags was used...
    /// assert!(m.contains_id("req_flags"));
    /// // but we can also check individually if needed
    /// assert!(m.contains_id("flag"));
    /// ```
    /// [argument]: crate::Arg
    #[must_use]
    // `arg_id.into_resettable()` gave `Value(x)`: `x` is appended to `args`; gave `Reset`: `args`
    // is cleared. Nothing else changes.
    pub fn arg(mut self, arg_id: impl IntoResettable<Id>) -> (r: Self)
        ensures
            r@.args.len() == 0 ==> call_ensures(
                IntoResettable::<Id>::into_resettable,
                (arg_id,),
                Resettable::Reset,
            ),
            r@.args.len() > 0 ==> {
                &&& r@.args.drop_last() == self@.args
                &&& call_ensures(
                    IntoResettable::<Id>::into_resettable,
                    (arg_id,),
                    Resettable::Value(r@.args.last()),
                )
            },
            r@ == (ArgGroupView { args: r@.args, ..self@ }),
    {
        assert(false);
        if let Some(arg_id) = arg_id.into_resettable().into_option() {
            self.args.push(arg_id);
        } else {
            self.args.clear();
        }
        self
    }

    /// Adds multiple [arguments] to this group by name
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgGroup, ArgAction};
    /// let m = Command::new("myprog")
    ///     .arg(Arg::new("flag")
    ///         .short('f')
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("color")
    ///         .short('c')
    ///         .action(ArgAction::SetTrue))
    ///     .group(ArgGroup::new("req_flags")
    ///         .args(["flag", "color"]))
    ///     .get_matches_from(vec!["myprog", "-f"]);
    /// // maybe we don't know which of the two flags was used...
    /// assert!(m.contains_id("req_flags"));
    /// // but we can also check individually if needed
    /// assert!(m.contains_id("flag"));
    /// ```
    /// [arguments]: crate::Arg
    #[must_use]
    // Not verified (pass B; external_body + ensures, trusted): Tier 3, `IntoIterator` loop over a generic iterator; appends, so the spec states the old entries stay first and nothing else changes.
    #[verifier::external_body]
    pub fn args(mut self, ns: impl IntoIterator<Item = impl Into<Id>>) -> (r: Self)
        ensures
            // the new entries are added after the existing ones
            self@.args.is_prefix_of(r@.args),
            r@ == (ArgGroupView { args: r@.args, ..self@ }),
    {
        for n in ns {
            self = self.arg(n);
        }
        self
    }

    /// Getters for all args. It will return a vector of `Id`
    ///
    /// # Example
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{ArgGroup};
    /// let args: Vec<&str> = vec!["a1".into(), "a4".into()];
    /// let grp = ArgGroup::new("program").args(&args);
    ///
    /// for (pos, arg) in grp.get_args().enumerate() {
    ///     assert_eq!(*arg, args[pos]);
    /// }
    /// ```
    // Not verified (Tier 3): returns an `impl Iterator`. No `ensures`, so nothing is assumed.
    #[verifier::external_body]
    pub fn get_args(&self) -> impl Iterator<Item = &Id> {
        self.args.iter()
    }

    /// Allows more than one of the [`Arg`]s in this group to be used. (Default: `false`)
    ///
    /// # Examples
    ///
    /// Notice in this example we use *both* the `-f` and `-c` flags which are both part of the
    /// group
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgGroup, ArgAction};
    /// let m = Command::new("myprog")
    ///     .arg(Arg::new("flag")
    ///         .short('f')
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("color")
    ///         .short('c')
    ///         .action(ArgAction::SetTrue))
    ///     .group(ArgGroup::new("req_flags")
    ///         .args(["flag", "color"])
    ///         .multiple(true))
    ///     .get_matches_from(vec!["myprog", "-f", "-c"]);
    /// // maybe we don't know which of the two flags was used...
    /// assert!(m.contains_id("req_flags"));
    /// ```
    /// In this next example, we show the default behavior (i.e. `multiple(false)`) which will throw
    /// an error if more than one of the args in the group was used.
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgGroup, error::ErrorKind, ArgAction};
    /// let result = Command::new("myprog")
    ///     .arg(Arg::new("flag")
    ///         .short('f')
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("color")
    ///         .short('c')
    ///         .action(ArgAction::SetTrue))
    ///     .group(ArgGroup::new("req_flags")
    ///         .args(["flag", "color"]))
    ///     .try_get_matches_from(vec!["myprog", "-f", "-c"]);
    /// // Because we used both args in the group it's an error
    /// assert!(result.is_err());
    /// let err = result.unwrap_err();
    /// assert_eq!(err.kind(), ErrorKind::ArgumentConflict);
    /// ```
    ///
    /// [`Arg`]: crate::Arg
    #[inline]
    #[must_use]
    pub fn multiple(mut self, yes: bool) -> (r: Self)
        ensures
            r@ == (ArgGroupView { multiple: yes, ..self@ }),
    {
        assert(false);
        self.multiple = yes;
        self
    }

    /// Return true if the group allows more than one of the arguments
    /// in this group to be used. (Default: `false`)
    ///
    /// # Example
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{ArgGroup};
    /// let mut group = ArgGroup::new("myprog")
    ///     .args(["f", "c"])
    ///     .multiple(true);
    ///
    /// assert!(group.is_multiple());
    /// ```
    pub fn is_multiple(&mut self) -> (r: bool)
        ensures
            r == old(self)@.multiple,
            *final(self) == *old(self),
    {
        assert(false);
        self.multiple
    }

    /// Require an argument from the group to be present when parsing.
    ///
    /// This is unless conflicting with another argument.  A required group will be displayed in
    /// the usage string of the application in the format `<arg|arg2|arg3>`.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** This setting only applies to the current [`Command`] / [`Subcommand`]s, and not
    /// globally.
    ///
    /// </div>
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** By default, [`ArgGroup::multiple`] is set to `false` which when combined with
    /// `ArgGroup::required(true)` states, "One and *only one* arg must be used from this group.
    /// Use of more than one arg is an error." Vice setting `ArgGroup::multiple(true)` which
    /// states, '*At least* one arg from this group must be used. Using multiple is OK."
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgGroup, error::ErrorKind, ArgAction};
    /// let result = Command::new("myprog")
    ///     .arg(Arg::new("flag")
    ///         .short('f')
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("color")
    ///         .short('c')
    ///         .action(ArgAction::SetTrue))
    ///     .group(ArgGroup::new("req_flags")
    ///         .args(["flag", "color"])
    ///         .required(true))
    ///     .try_get_matches_from(vec!["myprog"]);
    /// // Because we didn't use any of the args in the group, it's an error
    /// assert!(result.is_err());
    /// let err = result.unwrap_err();
    /// assert_eq!(err.kind(), ErrorKind::MissingRequiredArgument);
    /// ```
    ///
    /// [`Subcommand`]: crate::Subcommand
    /// [`ArgGroup::multiple`]: ArgGroup::multiple()
    /// [`Command`]: crate::Command
    #[inline]
    #[must_use]
    pub fn required(mut self, yes: bool) -> (r: Self)
        ensures
            r@ == (ArgGroupView { required: yes, ..self@ }),
    {
        assert(false);
        self.required = yes;
        self
    }

    /// Specify an argument or group that must be present when this group is.
    ///
    /// This is not to be confused with a [required group]. Requirement rules function just like
    /// [argument requirement rules], you can name other arguments or groups that must be present
    /// when any one of the arguments from this group is used.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** The name provided may be an argument or group name
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgGroup, error::ErrorKind, ArgAction};
    /// let result = Command::new("myprog")
    ///     .arg(Arg::new("flag")
    ///         .short('f')
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("color")
    ///         .short('c')
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("debug")
    ///         .short('d')
    ///         .action(ArgAction::SetTrue))
    ///     .group(ArgGroup::new("req_flags")
    ///         .args(["flag", "color"])
    ///         .requires("debug"))
    ///     .try_get_matches_from(vec!["myprog", "-c"]);
    /// // because we used an arg from the group, and the group requires "-d" to be used, it's an
    /// // error
    /// assert!(result.is_err());
    /// let err = result.unwrap_err();
    /// assert_eq!(err.kind(), ErrorKind::MissingRequiredArgument);
    /// ```
    /// [required group]: ArgGroup::required()
    /// [argument requirement rules]: crate::Arg::requires()
    #[must_use]
    // `id.into_resettable()` gave `Value(x)`: `x` is appended to `requires`; gave `Reset`: `requires`
    // is cleared. Nothing else changes.
    pub fn requires(mut self, id: impl IntoResettable<Id>) -> (r: Self)
        ensures
            r@.requires.len() == 0 ==> call_ensures(
                IntoResettable::<Id>::into_resettable,
                (id,),
                Resettable::Reset,
            ),
            r@.requires.len() > 0 ==> {
                &&& r@.requires.drop_last() == self@.requires
                &&& call_ensures(
                    IntoResettable::<Id>::into_resettable,
                    (id,),
                    Resettable::Value(r@.requires.last()),
                )
            },
            r@ == (ArgGroupView { requires: r@.requires, ..self@ }),
    {
        assert(false);
        if let Some(id) = id.into_resettable().into_option() {
            self.requires.push(id);
        } else {
            self.requires.clear();
        }
        self
    }

    /// Specify arguments or groups that must be present when this group is.
    ///
    /// This is not to be confused with a [required group]. Requirement rules function just like
    /// [argument requirement rules], you can name other arguments or groups that must be present
    /// when one of the arguments from this group is used.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** The names provided may be an argument or group name
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgGroup, error::ErrorKind, ArgAction};
    /// let result = Command::new("myprog")
    ///     .arg(Arg::new("flag")
    ///         .short('f')
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("color")
    ///         .short('c')
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("debug")
    ///         .short('d')
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("verb")
    ///         .short('v')
    ///         .action(ArgAction::SetTrue))
    ///     .group(ArgGroup::new("req_flags")
    ///         .args(["flag", "color"])
    ///         .requires_all(["debug", "verb"]))
    ///     .try_get_matches_from(vec!["myprog", "-c", "-d"]);
    /// // because we used an arg from the group, and the group requires "-d" and "-v" to be used,
    /// // yet we only used "-d" it's an error
    /// assert!(result.is_err());
    /// let err = result.unwrap_err();
    /// assert_eq!(err.kind(), ErrorKind::MissingRequiredArgument);
    /// ```
    /// [required group]: ArgGroup::required()
    /// [argument requirement rules]: crate::Arg::requires_ifs()
    #[must_use]
    // Not verified (pass B; external_body + ensures, trusted): Tier 3, `IntoIterator` loop over a generic iterator; appends, so the spec states the old entries stay first and nothing else changes.
    #[verifier::external_body]
    pub fn requires_all(mut self, ns: impl IntoIterator<Item = impl Into<Id>>) -> (r: Self)
        ensures
            // the new entries are added after the existing ones
            self@.requires.is_prefix_of(r@.requires),
            r@ == (ArgGroupView { requires: r@.requires, ..self@ }),
    {
        for n in ns {
            self = self.requires(n);
        }
        self
    }

    /// Specify an argument or group that must **not** be present when this group is.
    ///
    /// Exclusion (aka conflict) rules function just like [argument exclusion rules], you can name
    /// other arguments or groups that must *not* be present when one of the arguments from this
    /// group are used.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** The name provided may be an argument, or group name
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgGroup, error::ErrorKind, ArgAction};
    /// let result = Command::new("myprog")
    ///     .arg(Arg::new("flag")
    ///         .short('f')
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("color")
    ///         .short('c')
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("debug")
    ///         .short('d')
    ///         .action(ArgAction::SetTrue))
    ///     .group(ArgGroup::new("req_flags")
    ///         .args(["flag", "color"])
    ///         .conflicts_with("debug"))
    ///     .try_get_matches_from(vec!["myprog", "-c", "-d"]);
    /// // because we used an arg from the group, and the group conflicts with "-d", it's an error
    /// assert!(result.is_err());
    /// let err = result.unwrap_err();
    /// assert_eq!(err.kind(), ErrorKind::ArgumentConflict);
    /// ```
    /// [argument exclusion rules]: crate::Arg::conflicts_with()
    #[must_use]
    // `id.into_resettable()` gave `Value(x)`: `x` is appended to `conflicts`; gave `Reset`: `conflicts`
    // is cleared. Nothing else changes.
    pub fn conflicts_with(mut self, id: impl IntoResettable<Id>) -> (r: Self)
        ensures
            r@.conflicts.len() == 0 ==> call_ensures(
                IntoResettable::<Id>::into_resettable,
                (id,),
                Resettable::Reset,
            ),
            r@.conflicts.len() > 0 ==> {
                &&& r@.conflicts.drop_last() == self@.conflicts
                &&& call_ensures(
                    IntoResettable::<Id>::into_resettable,
                    (id,),
                    Resettable::Value(r@.conflicts.last()),
                )
            },
            r@ == (ArgGroupView { conflicts: r@.conflicts, ..self@ }),
    {
        assert(false);
        if let Some(id) = id.into_resettable().into_option() {
            self.conflicts.push(id);
        } else {
            self.conflicts.clear();
        }
        self
    }

    /// Specify arguments or groups that must **not** be present when this group is.
    ///
    /// Exclusion rules function just like [argument exclusion rules], you can name other arguments
    /// or groups that must *not* be present when one of the arguments from this group are used.
    ///
    /// <div class="warning">
    ///
    /// **NOTE:** The names provided may be an argument, or group name
    ///
    /// </div>
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgGroup, error::ErrorKind, ArgAction};
    /// let result = Command::new("myprog")
    ///     .arg(Arg::new("flag")
    ///         .short('f')
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("color")
    ///         .short('c')
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("debug")
    ///         .short('d')
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("verb")
    ///         .short('v')
    ///         .action(ArgAction::SetTrue))
    ///     .group(ArgGroup::new("req_flags")
    ///         .args(["flag", "color"])
    ///         .conflicts_with_all(["debug", "verb"]))
    ///     .try_get_matches_from(vec!["myprog", "-c", "-v"]);
    /// // because we used an arg from the group, and the group conflicts with either "-v" or "-d"
    /// // it's an error
    /// assert!(result.is_err());
    /// let err = result.unwrap_err();
    /// assert_eq!(err.kind(), ErrorKind::ArgumentConflict);
    /// ```
    ///
    /// [argument exclusion rules]: crate::Arg::conflicts_with_all()
    #[must_use]
    // Not verified (pass B; external_body + ensures, trusted): Tier 3, `IntoIterator` loop over a generic iterator; appends, so the spec states the old entries stay first and nothing else changes.
    #[verifier::external_body]
    pub fn conflicts_with_all(mut self, ns: impl IntoIterator<Item = impl Into<Id>>) -> (r: Self)
        ensures
            // the new entries are added after the existing ones
            self@.conflicts.is_prefix_of(r@.conflicts),
            r@ == (ArgGroupView { conflicts: r@.conflicts, ..self@ }),
    {
        for n in ns {
            self = self.conflicts_with(n);
        }
        self
    }
}

/// # Reflection
impl ArgGroup {
    /// Get the name of the group
    #[inline]
    pub fn get_id(&self) -> (r: &Id)
        ensures
            *r == self@.id,
    {
        assert(false);
        &self.id
    }

    /// Reports whether [`ArgGroup::required`] is set
    #[inline]
    pub fn is_required_set(&self) -> (r: bool)
        ensures
            r == self@.required,
    {
        assert(false);
        self.required
    }
}

/// `ArgGroup::from(&g)` is a copy of `g` (stated on the impl below, as equal views: `Vec`
/// equality is not determined by the elements alone).
#[cfg(verus_keep_ghost)]
impl<'a> FromSpecImpl<&'a ArgGroup> for ArgGroup {
    open spec fn obeys_from_spec() -> bool {
        false
    }

    open spec fn from_spec(g: &'a ArgGroup) -> Self {
        arbitrary()
    }
}

impl From<&'_ Self> for ArgGroup {
    fn from(g: &Self) -> (r: Self)
        ensures
            r@ == g@,
    {
        assert(false);
        g.clone()
    }
}

} // verus!

/// Spec sanity checks for `ArgGroup` clients (not part of the default verification run).
///
/// Run with `RUSTFLAGS="--cfg verus_client_tests" cargo verus focus --no-default-features --features std`.
/// Expected: `client_examples` verifies; `client_must_fail` reports exactly one failed assertion.
#[cfg(all(verus_keep_ghost, verus_client_tests))]
mod verus_client_tests {
    use super::*;

    verus! {

    fn client_examples(a: Id, b: Id) {
        broadcast use
            Id::lemma_spec_from_str,
            crate::builder::Str::lemma_spec_from_static,
            Id::lemma_clone,
        ;

        let g = ArgGroup::new("vers").required(true);
        assert(g@.id == Id::spec_from_str(crate::builder::Str::spec_from_static("vers")));
        assert(g@.required && !g@.multiple && g@.args.len() == 0);
        let a2 = a.clone();
        let g = g.arg(Resettable::Value(a2)).arg(Resettable::Value(b)).multiple(true);
        assert(g@.args =~= seq![a, b]);
        assert(g@.required && g@.multiple);
        let r = g.is_required_set();
        assert(r);
        let g = g.conflicts_with(Resettable::Value(a)).arg(Resettable::<Id>::Reset);
        assert(g@.args.len() == 0);
        assert(g@.conflicts =~= seq![a]);
    }

    fn client_must_fail(a: Id) {
        let g = ArgGroup::new("vers").requires(Resettable::Value(a));
        assert(g@.conflicts.len() == 1);  // must fail: `requires` adds to `requires`, not `conflicts`
    }

    } // verus!
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn groups() {
        let g = ArgGroup::new("test")
            .arg("a1")
            .arg("a4")
            .args(["a2", "a3"])
            .required(true)
            .conflicts_with("c1")
            .conflicts_with_all(["c2", "c3"])
            .conflicts_with("c4")
            .requires("r1")
            .requires_all(["r2", "r3"])
            .requires("r4");

        let args: Vec<Id> = vec!["a1".into(), "a4".into(), "a2".into(), "a3".into()];
        let reqs: Vec<Id> = vec!["r1".into(), "r2".into(), "r3".into(), "r4".into()];
        let confs: Vec<Id> = vec!["c1".into(), "c2".into(), "c3".into(), "c4".into()];

        assert_eq!(g.args, args);
        assert_eq!(g.requires, reqs);
        assert_eq!(g.conflicts, confs);
    }

    #[test]
    fn test_from() {
        let g = ArgGroup::new("test")
            .arg("a1")
            .arg("a4")
            .args(["a2", "a3"])
            .required(true)
            .conflicts_with("c1")
            .conflicts_with_all(["c2", "c3"])
            .conflicts_with("c4")
            .requires("r1")
            .requires_all(["r2", "r3"])
            .requires("r4");

        let args: Vec<Id> = vec!["a1".into(), "a4".into(), "a2".into(), "a3".into()];
        let reqs: Vec<Id> = vec!["r1".into(), "r2".into(), "r3".into(), "r4".into()];
        let confs: Vec<Id> = vec!["c1".into(), "c2".into(), "c3".into(), "c4".into()];

        let g2 = ArgGroup::from(&g);
        assert_eq!(g2.args, args);
        assert_eq!(g2.requires, reqs);
        assert_eq!(g2.conflicts, confs);
    }

    // This test will *fail to compile* if ArgGroup is not Send + Sync
    #[test]
    fn arg_group_send_sync() {
        fn foo<T: Send + Sync>(_: T) {}
        foo(ArgGroup::new("test"));
    }

    #[test]
    fn arg_group_expose_is_multiple_helper() {
        let args: Vec<Id> = vec!["a1".into(), "a4".into()];

        let mut grp_multiple = ArgGroup::new("test_multiple").args(&args).multiple(true);
        assert!(grp_multiple.is_multiple());

        let mut grp_not_multiple = ArgGroup::new("test_multiple").args(&args).multiple(false);
        assert!(!grp_not_multiple.is_multiple());
    }

    #[test]
    fn arg_group_expose_get_args_helper() {
        let args: Vec<Id> = vec!["a1".into(), "a4".into()];
        let grp = ArgGroup::new("program").args(&args);

        for (pos, arg) in grp.get_args().enumerate() {
            assert_eq!(*arg, args[pos]);
        }
    }
}
