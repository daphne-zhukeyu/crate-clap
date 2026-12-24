// Std
use std::any::Any;
use std::ffi::{OsStr, OsString};
use std::fmt::Debug;
use std::iter::{Cloned, Flatten, Map};
use std::slice::Iter;

// Internal
use crate::INTERNAL_ERROR_MSG;
#[cfg(debug_assertions)]
use crate::builder::Str;
use crate::parser::MatchedArg;
use crate::parser::MatchesError;
use crate::parser::ValueSource;
use crate::util::AnyValue;
use crate::util::AnyValueId;
use crate::util::FlatMap;
use crate::util::Id;
#[cfg(verus_keep_ghost)]
use crate::parser::matches::matched_arg::MatchedArgView;
#[cfg(verus_keep_ghost)]
use crate::util::flat_map::{spec_is_first, spec_none_is};
use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::iter::IteratorSpec;

/// Container for parse results.
///
/// Used to get information about the arguments that were supplied to the program at runtime by
/// the user. New instances of this struct are obtained by using the [`Command::get_matches`] family of
/// methods.
///
/// # Examples
///
/// ```no_run
/// # use clap_builder as clap;
/// # use clap::{Command, Arg, ArgAction};
/// # use clap::parser::ValueSource;
/// let matches = Command::new("MyApp")
///     .arg(Arg::new("out")
///         .long("output")
///         .required(true)
///         .action(ArgAction::Set)
///         .default_value("-"))
///     .arg(Arg::new("cfg")
///         .short('c')
///         .action(ArgAction::Set))
///     .get_matches(); // builds the instance of ArgMatches
///
/// // to get information about the "cfg" argument we created, such as the value supplied we use
/// // various ArgMatches methods, such as [ArgMatches::get_one]
/// if let Some(c) = matches.get_one::<String>("cfg") {
///     println!("Value for -c: {c}");
/// }
///
/// // The ArgMatches::get_one method returns an Option because the user may not have supplied
/// // that argument at runtime. But if we specified that the argument was "required" as we did
/// // with the "out" argument, we can safely unwrap because `clap` verifies that was actually
/// // used at runtime.
/// println!("Value for --output: {}", matches.get_one::<String>("out").unwrap());
///
/// // You can check the presence of an argument's values
/// if matches.contains_id("out") {
///     // However, if you want to know where the value came from
///     if matches.value_source("out").expect("checked contains_id") == ValueSource::CommandLine {
///         println!("`out` set by user");
///     } else {
///         println!("`out` is defaulted");
///     }
/// }
/// ```
/// [`Command::get_matches`]: crate::Command::get_matches()
#[verus_verify(external_derive)]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArgMatches {
    #[cfg(debug_assertions)]
    pub(crate) valid_args: Vec<Id>,
    #[cfg(debug_assertions)]
    pub(crate) valid_subcommands: Vec<Str>,
    pub(crate) args: FlatMap<Id, MatchedArg>,
    pub(crate) subcommand: Option<Box<SubCommand>>,
}

verus! {

/// Spec: whether an `Id` has the characters `id`.
#[cfg(verus_keep_ghost)]
#[allow(unreachable_pub)]
pub open spec fn spec_id_is(id: Seq<char>) -> spec_fn(Id) -> bool {
    |k: Id| k.spec_as_str()@ == id
}

/// Predicates that agree have the same first element.
#[cfg(verus_keep_ghost)]
pub(crate) proof fn lemma_same_first<T>(s: Seq<T>, p: spec_fn(T) -> bool, q: spec_fn(T) -> bool)
    requires
        forall|x: T| #[trigger] p(x) == q(x),
    ensures
        forall|i: int| #[trigger] spec_is_first(s, p, i) == spec_is_first(s, q, i),
        spec_none_is(s, p) == spec_none_is(s, q),
{
    assert forall|i: int| #[trigger] spec_is_first(s, p, i) == spec_is_first(s, q, i) by {
        if spec_is_first(s, p, i) {
            assert(p(s[i]));
            assert forall|j: int| 0 <= j < i implies !q(#[trigger] s[j]) by { assert(!p(s[j])); }
        }
        if spec_is_first(s, q, i) {
            assert(p(s[i]) == q(s[i]));
            assert forall|j: int| 0 <= j < i implies !p(#[trigger] s[j]) by { assert(!q(s[j])); }
        }
    }
    if spec_none_is(s, p) {
        assert forall|j: int| 0 <= j < s.len() implies !q(#[trigger] s[j]) by { assert(!p(s[j])); }
    }
    if spec_none_is(s, q) {
        assert forall|j: int| 0 <= j < s.len() implies !p(#[trigger] s[j]) by { assert(!q(s[j])); }
    }
}

// Specification of `ArgMatches`: `spec_match(id)` is what was recorded for the argument or group
// `id`; the other functions read one part of it.
impl ArgMatches {
    /// Spec: the map from ids to matches is well formed (every key has a value). True of every
    /// `ArgMatches` this crate builds; its fields are private.
    pub closed spec fn spec_wf(&self) -> bool {
        self.args.spec_wf()
    }

    /// Spec: whether something was recorded for `id`.
    pub closed spec fn spec_present(&self, id: Seq<char>) -> bool {
        exists|i: int| #[trigger] spec_is_first(self.args.spec_keys(), spec_id_is(id), i)
    }

    /// Spec: what was recorded for `id`.
    #[allow(private_interfaces)]
    pub closed spec fn spec_match(&self, id: Seq<char>) -> Option<MatchedArgView> {
        if self.spec_present(id) {
            let i = choose|i: int| #[trigger] spec_is_first(self.args.spec_keys(), spec_id_is(id), i);
            Some(self.args.spec_values()[i].spec_view())
        } else {
            None
        }
    }

    /// Spec: where the values of `id` came from.
    pub open(crate) spec fn spec_source(&self, id: Seq<char>) -> Option<ValueSource> {
        match self.spec_match(id) {
            Some(m) => m.source,
            None => None,
        }
    }

    /// Spec: typed access to the values of `id` as `T` is accepted.
    pub open(crate) spec fn spec_type_ok<T>(&self, id: Seq<char>) -> bool {
        match self.spec_match(id) {
            Some(m) => MatchedArg::spec_type_ok::<T>(m),
            None => true,
        }
    }

    /// Spec: the values of `id` are of the type recorded for it (which the parser sees to).
    pub open(crate) spec fn spec_consistent(&self, id: Seq<char>) -> bool {
        match self.spec_match(id) {
            Some(m) => MatchedArg::spec_consistent(m),
            None => true,
        }
    }

    /// Spec: all values of `id`, over all occurrences.
    #[allow(private_interfaces)]
    pub open(crate) spec fn spec_values(&self, id: Seq<char>) -> Seq<AnyValue> {
        match self.spec_match(id) {
            Some(m) => m.vals.flatten(),
            None => Seq::empty(),
        }
    }

    // The contracts of the public functions use only functions whose signature and visible body name
    // no type private to this crate: Verus could not load them in another crate otherwise. Hence
    // `open(crate)`, and the following two functions next to `spec_values`.
    /// Spec: how many values `id` has.
    pub open(crate) spec fn spec_num_values(&self, id: Seq<char>) -> nat {
        self.spec_values(id).len()
    }

    /// Spec: the first value of `id`, as a `T`.
    pub open(crate) spec fn spec_first_value<T>(&self, id: Seq<char>) -> Option<T> {
        if self.spec_values(id).len() > 0 {
            crate::trusted::spec_any_get::<T>(self.spec_values(id)[0])
        } else {
            None
        }
    }

    /// Spec: the same is recorded for every argument and group as in `other`.
    pub open(crate) spec fn spec_same_matches(&self, other: ArgMatches) -> bool {
        forall|id: Seq<char>| #[trigger] self.spec_match(id) == other.spec_match(id)
    }

    /// Spec: the positions at which `id` was found.
    pub open(crate) spec fn spec_indices(&self, id: Seq<char>) -> Seq<usize> {
        match self.spec_match(id) {
            Some(m) => m.indices,
            None => Seq::empty(),
        }
    }

    /// Spec: whether `id` may be asked for: debug builds check that it names an argument or group.
    #[cfg(debug_assertions)]
    pub closed spec fn spec_known(&self, id: Seq<char>) -> bool {
        id == ""@ || exists|i: int| 0 <= i < self.valid_args@.len() && spec_id_is(id)(#[trigger] self.valid_args@[i])
    }

    #[cfg(not(debug_assertions))]
    pub closed spec fn spec_known(&self, id: Seq<char>) -> bool {
        true
    }

    /// Spec: whether `name` may be asked for: debug builds check that it names a subcommand.
    #[cfg(debug_assertions)]
    pub closed spec fn spec_known_subcommand(&self, name: Seq<char>) -> bool {
        name.len() == 0 || exists|i: int|
            0 <= i < self.valid_subcommands@.len() && (#[trigger] self.valid_subcommands@[i]).spec_as_str()@ == name
    }

    #[cfg(not(debug_assertions))]
    pub closed spec fn spec_known_subcommand(&self, name: Seq<char>) -> bool {
        true
    }

    /// Spec: the name and matches of the subcommand that was used.
    pub closed spec fn spec_subcommand(&self) -> Option<(Seq<char>, ArgMatches)> {
        match self.subcommand {
            Some(sc) => Some((sc.name@, sc.matches)),
            None => None,
        }
    }

    /// Spec: whether some argument was given explicitly (not only by a default value).
    pub closed spec fn spec_args_present(&self) -> bool {
        exists|i: int| 0 <= i < self.args.spec_values().len()
            && ((#[trigger] self.args.spec_values()[i]).spec_view().source matches Some(s) && !(s is DefaultValue))
    }

    /// What looking up `arg` in the map tells.
    pub(crate) proof fn lemma_lookup_str(&self, arg: &str)
        ensures
            forall|i: int| #[trigger] spec_is_first(self.args.spec_keys(), crate::util::flat_map::spec_borrows_eq_to::<Id, str>(arg), i)
                ==> self.spec_match(arg@) == Some(self.args.spec_values()[i].spec_view()),
            spec_none_is(self.args.spec_keys(), crate::util::flat_map::spec_borrows_eq_to::<Id, str>(arg))
                ==> self.spec_match(arg@) is None,
    {
        let p = crate::util::flat_map::spec_borrows_eq_to::<Id, str>(arg);
        assert forall|i: int| #[trigger] spec_is_first(self.args.spec_keys(), p, i)
            implies self.spec_match(arg@) == Some(self.args.spec_values()[i].spec_view()) by {
            self.lemma_found(arg@, p, i);
        }
        if spec_none_is(self.args.spec_keys(), p) {
            self.lemma_not_found(arg@, p);
        }
    }

    /// What `spec_wf` and `spec_subcommand` stand for (for the rest of the crate).
    pub(crate) broadcast proof fn lemma_wf(&self)
        ensures
            #[trigger] self.spec_wf() == self.args.spec_wf(),
    {
    }

    pub(crate) broadcast proof fn lemma_subcommand(&self)
        ensures
            #[trigger] self.spec_subcommand() == match self.subcommand {
                Some(sc) => Some((sc.name@, sc.matches)),
                None => None,
            },
    {
    }

    /// Fresh matches: nothing matched, and the ids and names listed are known.
    pub(crate) proof fn lemma_new(m: Self)
        requires
            m.args.spec_wf(),
            m.args.spec_keys() == Seq::<Id>::empty(),
            m.subcommand is None,
        ensures
            m.spec_wf(),
            m.spec_subcommand() is None,
            forall|id: Seq<char>| #[trigger] m.spec_match(id) is None,
    {
        assert forall|id: Seq<char>| #[trigger] m.spec_match(id) is None by {
            assert(spec_none_is(m.args.spec_keys(), spec_id_is(id)));
            m.lemma_not_found(id, spec_id_is(id));
        }
    }

    /// The ids in `valid_args` are known.
    #[cfg(debug_assertions)]
    pub(crate) proof fn lemma_known(m: Self)
        ensures
            forall|i: int| 0 <= i < m.valid_args@.len() ==> m.spec_known((#[trigger] m.valid_args@[i]).spec_as_str()@),
            forall|i: int| 0 <= i < m.valid_subcommands@.len() ==>
                m.spec_known_subcommand((#[trigger] m.valid_subcommands@[i]).spec_as_str()@),
    {
    }

    /// `spec_match` reads `args` only.
    pub(crate) proof fn lemma_same_args(a: Self, b: Self)
        requires
            a.args == b.args,
        ensures
            forall|id: Seq<char>| #[trigger] a.spec_match(id) == b.spec_match(id),
    {
    }

    /// What a lookup in `args` says about `spec_match`.
    pub(crate) proof fn lemma_found(&self, id: Seq<char>, p: spec_fn(Id) -> bool, i: int)
        requires
            forall|k: Id| #[trigger] p(k) == (k.spec_as_str()@ == id),
            spec_is_first(self.args.spec_keys(), p, i),
        ensures
            self.spec_present(id),
            self.spec_match(id) == Some(self.args.spec_values()[i].spec_view()),
    {
        let q = spec_id_is(id);
        lemma_same_first(self.args.spec_keys(), p, q);
        assert(spec_is_first(self.args.spec_keys(), q, i));
        let k = choose|k: int| #[trigger] spec_is_first(self.args.spec_keys(), q, k);
        assert(k == i);
    }

    pub(crate) proof fn lemma_contains(&self, id: Seq<char>, p: spec_fn(Id) -> bool)
        requires
            forall|k: Id| #[trigger] p(k) == (k.spec_as_str()@ == id),
        ensures
            self.spec_present(id) == !spec_none_is(self.args.spec_keys(), p),
    {
        if spec_none_is(self.args.spec_keys(), p) {
            self.lemma_not_found(id, p);
        } else {
            crate::util::flat_map::lemma_first_exists(self.args.spec_keys(), p);
            let i = choose|i: int| #[trigger] spec_is_first(self.args.spec_keys(), p, i);
            self.lemma_found(id, p, i);
        }
    }

    /// Replacing the value of `id` changes what is recorded for `id` only.
    pub(crate) proof fn lemma_updated(before: Self, after: Self, id: Seq<char>, p: spec_fn(Id) -> bool, i: int, v: MatchedArg)
        requires
            forall|k: Id| #[trigger] p(k) == (k.spec_as_str()@ == id),
            spec_is_first(before.args.spec_keys(), p, i),
            before.args.spec_wf(),
            after.args.spec_keys() == before.args.spec_keys(),
            after.args.spec_values() == before.args.spec_values().update(i, v),
        ensures
            after.spec_match(id) == Some(v.spec_view()),
            forall|other: Seq<char>| other != id ==> #[trigger] after.spec_match(other) == before.spec_match(other),
    {
        after.lemma_found(id, p, i);
        assert forall|other: Seq<char>| other != id implies #[trigger] after.spec_match(other) == before.spec_match(other) by {
            if before.spec_present(other) {
                let k = choose|k: int| #[trigger] spec_is_first(before.args.spec_keys(), spec_id_is(other), k);
                assert(k != i);
            }
        }
    }

    /// Recording a new `key` changes what is recorded for it only.
    pub(crate) proof fn lemma_pushed(before: Self, after: Self, key: Id, v: MatchedArg)
        requires
            before.spec_match(key.spec_as_str()@) is None,
            before.args.spec_wf(),
            after.args.spec_keys() == before.args.spec_keys().push(key),
            after.args.spec_values() == before.args.spec_values().push(v),
        ensures
            after.spec_match(key.spec_as_str()@) == Some(v.spec_view()),
            forall|other: Seq<char>| other != key.spec_as_str()@ ==>
                #[trigger] after.spec_match(other) == before.spec_match(other),
    {
        let id = key.spec_as_str()@;
        let q = spec_id_is(id);
        let n = before.args.spec_keys().len() as int;
        if !spec_none_is(before.args.spec_keys(), q) {
            crate::util::flat_map::lemma_first_exists(before.args.spec_keys(), q);
        }
        assert forall|j: int| 0 <= j < n implies !q(#[trigger] after.args.spec_keys()[j]) by {
            assert(!q(before.args.spec_keys()[j]));
        }
        assert(spec_is_first(after.args.spec_keys(), q, n));
        after.lemma_found(id, q, n);
        assert forall|other: Seq<char>| other != id implies #[trigger] after.spec_match(other) == before.spec_match(other) by {
            let r = spec_id_is(other);
            if before.spec_present(other) {
                let k = choose|k: int| #[trigger] spec_is_first(before.args.spec_keys(), r, k);
                assert forall|j: int| 0 <= j < k implies !r(#[trigger] after.args.spec_keys()[j]) by {
                    assert(!r(before.args.spec_keys()[j]));
                }
                assert(spec_is_first(after.args.spec_keys(), r, k));
                after.lemma_found(other, r, k);
                before.lemma_found(other, r, k);
            } else if after.spec_present(other) {
                let k = choose|k: int| #[trigger] spec_is_first(after.args.spec_keys(), r, k);
                assert(k < n);
                assert forall|j: int| 0 <= j < k implies !r(#[trigger] before.args.spec_keys()[j]) by {
                    assert(!r(after.args.spec_keys()[j]));
                }
                assert(spec_is_first(before.args.spec_keys(), r, k));
            }
        }
    }

    /// What the entry of `key` in `args` says about `spec_match`.
    pub(crate) proof fn lemma_entry<'a>(&self, key: Id, entry: crate::util::Entry<'a, Id, MatchedArg>)
        requires
            entry.spec_map() == self.args,
            entry.spec_for(key),
        ensures
            match entry {
                crate::util::Entry::Occupied(e) =>
                    self.spec_match(key.spec_as_str()@) == Some(self.args.spec_values()[e.spec_index()].spec_view()),
                crate::util::Entry::Vacant(e) => self.spec_match(key.spec_as_str()@) is None,
            },
    {
        let p = crate::util::flat_map::spec_eq_to(key);
        match entry {
            crate::util::Entry::Occupied(e) => self.lemma_found(key.spec_as_str()@, p, e.spec_index()),
            crate::util::Entry::Vacant(e) => self.lemma_not_found(key.spec_as_str()@, p),
        }
    }

    pub(crate) proof fn lemma_not_found(&self, id: Seq<char>, p: spec_fn(Id) -> bool)
        requires
            forall|k: Id| #[trigger] p(k) == (k.spec_as_str()@ == id),
            spec_none_is(self.args.spec_keys(), p),
        ensures
            !self.spec_present(id),
            self.spec_match(id) is None,
    {
        let q = spec_id_is(id);
        lemma_same_first(self.args.spec_keys(), p, q);
    }
}

} // verus!

/// # Arguments
#[verus_verify]
impl ArgMatches {
    /// Gets the value of a specific option or positional argument.
    ///
    /// i.e. an argument that [takes an additional value][crate::Arg::num_args] at runtime.
    ///
    /// Returns an error if the wrong type was used.
    ///
    /// Returns `None` if the option wasn't present.
    ///
    /// <div class="warning">
    ///
    /// *NOTE:* This will always return `Some(value)` if [`default_value`] has been set.
    /// [`ArgMatches::value_source`] can be used to check if a value is present at runtime.
    ///
    /// </div>
    ///
    /// # Panic
    ///
    /// If the argument definition and access mismatch.  To handle this case programmatically, see
    /// [`ArgMatches::try_get_one`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, value_parser, ArgAction};
    /// let m = Command::new("myapp")
    ///     .arg(Arg::new("port")
    ///         .value_parser(value_parser!(usize))
    ///         .action(ArgAction::Set)
    ///         .required(true))
    ///     .get_matches_from(vec!["myapp", "2020"]);
    ///
    /// let port: usize = *m
    ///     .get_one("port")
    ///     .expect("`port`is required");
    /// assert_eq!(port, 2020);
    /// ```
    /// [positional]: crate::Arg::index()
    /// [`default_value`]: crate::Arg::default_value()
    #[cfg_attr(debug_assertions, track_caller)]
    #[verus_spec(ret =>
        requires
            self.spec_wf(),
            self.spec_consistent(id@),
            // it panics for an unknown id (in debug builds) and for another type than the values have
            self.spec_known(id@),
            self.spec_type_ok::<T>(id@),
        ensures
            match ret {
                Some(v) => self.spec_num_values(id@) > 0
                    && self.spec_first_value::<T>(id@) == Some(*v),
                None => self.spec_num_values(id@) == 0,
            },
    )]
    pub fn get_one<T: Any + Clone + Send + Sync + 'static>(&self, id: &str) -> Option<&T> {
        MatchesError::unwrap(id, self.try_get_one(id))
    }
}

#[verus_verify]
impl ArgMatches {
    /// Gets the value of a specific [`ArgAction::Count`][crate::ArgAction::Count] flag
    ///
    /// # Panic
    ///
    /// If the argument's action is not [`ArgAction::Count`][crate::ArgAction::Count]
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// # use clap::Arg;
    /// let cmd = Command::new("mycmd")
    ///     .arg(
    ///         Arg::new("flag")
    ///             .long("flag")
    ///             .action(clap::ArgAction::Count)
    ///     );
    ///
    /// let matches = cmd.clone().try_get_matches_from(["mycmd", "--flag", "--flag"]).unwrap();
    /// assert_eq!(
    ///     matches.get_count("flag"),
    ///     2
    /// );
    /// ```
    #[cfg_attr(debug_assertions, track_caller)]
    #[verus_spec(ret =>
        requires
            self.spec_wf(),
            self.spec_consistent(id@),
            // it panics for an unknown id (in debug builds) and for another type than the values have
            self.spec_known(id@),
            self.spec_type_ok::<u8>(id@),
            // it panics without a value (the action provides a default)
            self.spec_num_values(id@) > 0,
        ensures
            self.spec_first_value::<u8>(id@) == Some(ret),
    )]
    pub fn get_count(&self, id: &str) -> u8 {
        *self.get_one::<u8>(id).unwrap_or_else(verus_exec_expr! { || -> (r: &u8) requires false {
            panic!("arg `{id}`'s `ArgAction` should be `Count` which should provide a default")
        } })
    }
}

#[verus_verify]
impl ArgMatches {
    /// Gets the value of a specific [`ArgAction::SetTrue`][crate::ArgAction::SetTrue] or [`ArgAction::SetFalse`][crate::ArgAction::SetFalse] flag
    ///
    /// # Panic
    ///
    /// If the argument's action is not [`ArgAction::SetTrue`][crate::ArgAction::SetTrue] or [`ArgAction::SetFalse`][crate::ArgAction::SetFalse]
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::Command;
    /// # use clap::Arg;
    /// let cmd = Command::new("mycmd")
    ///     .arg(
    ///         Arg::new("flag")
    ///             .long("flag")
    ///             .action(clap::ArgAction::SetTrue)
    ///     );
    ///
    /// let matches = cmd.clone().try_get_matches_from(["mycmd", "--flag"]).unwrap();
    /// assert!(matches.contains_id("flag"));
    /// assert_eq!(
    ///     matches.get_flag("flag"),
    ///     true
    /// );
    /// ```
    #[cfg_attr(debug_assertions, track_caller)]
    #[verus_spec(ret =>
        requires
            self.spec_wf(),
            self.spec_consistent(id@),
            // it panics for an unknown id (in debug builds) and for another type than the values have
            self.spec_known(id@),
            self.spec_type_ok::<bool>(id@),
            // it panics without a value (the action provides a default)
            self.spec_num_values(id@) > 0,
        ensures
            self.spec_first_value::<bool>(id@) == Some(ret),
    )]
    pub fn get_flag(&self, id: &str) -> bool {
        *self
            .get_one::<bool>(id)
            .unwrap_or_else(verus_exec_expr! { || -> (r: &bool) requires false {
                panic!(
                    "arg `{id}`'s `ArgAction` should be one of `SetTrue`, `SetFalse` which should provide a default"
                )
            } })
    }
}

impl ArgMatches {
    /// Iterate over values of a specific option or positional argument.
    ///
    /// i.e. an argument that takes multiple values at runtime.
    ///
    /// Returns an error if the wrong type was used.
    ///
    /// Returns `None` if the option wasn't present.
    ///
    /// # Panic
    ///
    /// If the argument definition and access mismatch.  To handle this case programmatically, see
    /// [`ArgMatches::try_get_many`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, value_parser, ArgAction};
    /// let m = Command::new("myprog")
    ///     .arg(Arg::new("ports")
    ///         .action(ArgAction::Append)
    ///         .value_parser(value_parser!(usize))
    ///         .short('p')
    ///         .required(true))
    ///     .get_matches_from(vec![
    ///         "myprog", "-p", "22", "-p", "80", "-p", "2020"
    ///     ]);
    /// let vals: Vec<usize> = m.get_many("ports")
    ///     .expect("`port`is required")
    ///     .copied()
    ///     .collect();
    /// assert_eq!(vals, [22, 80, 2020]);
    /// ```
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn get_many<T: Any + Clone + Send + Sync + 'static>(
        &self,
        id: &str,
    ) -> Option<ValuesRef<'_, T>> {
        MatchesError::unwrap(id, self.try_get_many(id))
    }

    /// Iterate over the values passed to each occurrence of an option.
    ///
    /// Each item is itself an iterator containing the arguments passed to a single occurrence
    /// of the option.
    ///
    /// If the option doesn't support multiple occurrences, or there was only a single occurrence,
    /// the iterator will only contain a single item.
    ///
    /// Returns `None` if the option wasn't present.
    ///
    /// # Panics
    ///
    /// If the argument definition and access mismatch (debug builds). To handle this case programmatically, see
    /// [`ArgMatches::try_get_occurrences`].
    ///
    /// # Examples
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command,Arg, ArgAction, value_parser};
    /// let m = Command::new("myprog")
    ///     .arg(Arg::new("x")
    ///         .short('x')
    ///         .num_args(2)
    ///         .action(ArgAction::Append)
    ///         .value_parser(value_parser!(String)))
    ///     .get_matches_from(vec![
    ///         "myprog", "-x", "a", "b", "-x", "c", "d"]);
    /// let vals: Vec<Vec<&String>> = m.get_occurrences("x").unwrap().map(Iterator::collect).collect();
    /// assert_eq!(vals, [["a", "b"], ["c", "d"]]);
    /// ```
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn get_occurrences<T: Any + Clone + Send + Sync + 'static>(
        &self,
        id: &str,
    ) -> Option<OccurrencesRef<'_, T>> {
        MatchesError::unwrap(id, self.try_get_occurrences(id))
    }

    /// Iterate over the original argument values.
    ///
    /// An `OsStr` on Unix-like systems is any series of bytes, regardless of whether or not they
    /// contain valid UTF-8. Since [`String`]s in Rust are guaranteed to be valid UTF-8, a valid
    /// filename on a Unix system as an argument value may contain invalid UTF-8.
    ///
    /// Returns `None` if the option wasn't present.
    ///
    /// # Panic
    ///
    /// If the argument definition and access mismatch.  To handle this case programmatically, see
    /// [`ArgMatches::try_get_raw`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// # #[cfg(unix)] {
    /// # use clap_builder as clap;
    /// # use clap::{Command, arg, value_parser};
    /// # use std::ffi::{OsStr,OsString};
    /// # use std::os::unix::ffi::{OsStrExt,OsStringExt};
    /// use std::path::PathBuf;
    ///
    /// let m = Command::new("utf8")
    ///     .arg(arg!(<arg> ... "some arg").value_parser(value_parser!(PathBuf)))
    ///     .get_matches_from(vec![OsString::from("myprog"),
    ///                                 // "Hi"
    ///                                 OsString::from_vec(vec![b'H', b'i']),
    ///                                 // "{0xe9}!"
    ///                                 OsString::from_vec(vec![0xe9, b'!'])]);
    ///
    /// let mut itr = m.get_raw("arg")
    ///     .expect("`port`is required")
    ///     .into_iter();
    /// assert_eq!(itr.next(), Some(OsStr::new("Hi")));
    /// assert_eq!(itr.next(), Some(OsStr::from_bytes(&[0xe9, b'!'])));
    /// assert_eq!(itr.next(), None);
    /// # }
    /// ```
    /// [`Iterator`]: std::iter::Iterator
    /// [`OsSt`]: std::ffi::OsStr
    /// [`String`]: std::string::String
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn get_raw(&self, id: &str) -> Option<RawValues<'_>> {
        MatchesError::unwrap(id, self.try_get_raw(id))
    }

    /// Iterate over the original values for each occurrence of an option.
    ///
    /// Similar to [`ArgMatches::get_occurrences`] but returns raw values.
    ///
    /// An `OsStr` on Unix-like systems is any series of bytes, regardless of whether or not they
    /// contain valid UTF-8. Since [`String`]s in Rust are guaranteed to be valid UTF-8, a valid
    /// filename on a Unix system as an argument value may contain invalid UTF-8.
    ///
    /// Returns `None` if the option wasn't present.
    ///
    /// # Panic
    ///
    /// If the argument definition and access mismatch.  To handle this case programmatically, see
    /// [`ArgMatches::try_get_raw_occurrences`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// # #[cfg(unix)] {
    /// # use clap_builder as clap;
    /// # use clap::{Command, arg, value_parser, ArgAction, Arg};
    /// # use std::ffi::{OsStr,OsString};
    /// # use std::os::unix::ffi::{OsStrExt,OsStringExt};
    /// use std::path::PathBuf;
    ///
    /// let m = Command::new("myprog")
    ///     .arg(Arg::new("x")
    ///         .short('x')
    ///         .num_args(2)
    ///         .action(ArgAction::Append)
    ///         .value_parser(value_parser!(PathBuf)))
    ///     .get_matches_from(vec![OsString::from("myprog"),
    ///                             OsString::from("-x"),
    ///                             OsString::from("a"), OsString::from("b"),
    ///                             OsString::from("-x"),
    ///                             OsString::from("c"),
    ///                             // "{0xe9}!"
    ///                             OsString::from_vec(vec![0xe9, b'!'])]);
    /// let mut itr = m.get_raw_occurrences("x")
    ///     .expect("`-x`is required")
    ///     .map(Iterator::collect::<Vec<_>>);
    /// assert_eq!(itr.next(), Some(vec![OsStr::new("a"), OsStr::new("b")]));
    /// assert_eq!(itr.next(), Some(vec![OsStr::new("c"), OsStr::from_bytes(&[0xe9, b'!'])]));
    /// assert_eq!(itr.next(), None);
    /// # }
    /// ```
    /// [`Iterator`]: std::iter::Iterator
    /// [`OsStr`]: std::ffi::OsStr
    /// [`String`]: std::string::String
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn get_raw_occurrences(&self, id: &str) -> Option<RawOccurrences<'_>> {
        MatchesError::unwrap(id, self.try_get_raw_occurrences(id))
    }
}

#[verus_verify]
impl ArgMatches {
    /// Returns the value of a specific option or positional argument.
    ///
    /// i.e. an argument that [takes an additional value][crate::Arg::num_args] at runtime.
    ///
    /// Returns an error if the wrong type was used.  No item will have been removed.
    ///
    /// Returns `None` if the option wasn't present.
    ///
    /// <div class="warning">
    ///
    /// *NOTE:* This will always return `Some(value)` if [`default_value`] has been set.
    /// [`ArgMatches::value_source`] can be used to check if a value is present at runtime.
    ///
    /// </div>
    ///
    /// # Panic
    ///
    /// If the argument definition and access mismatch.  To handle this case programmatically, see
    /// [`ArgMatches::try_remove_one`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, value_parser, ArgAction};
    /// let mut m = Command::new("myprog")
    ///     .arg(Arg::new("file")
    ///         .required(true)
    ///         .action(ArgAction::Set))
    ///     .get_matches_from(vec![
    ///         "myprog", "file.txt",
    ///     ]);
    /// let vals: String = m.remove_one("file")
    ///     .expect("`file`is required");
    /// assert_eq!(vals, "file.txt");
    /// ```
    /// [positional]: crate::Arg::index()
    /// [`default_value`]: crate::Arg::default_value()
    #[cfg_attr(debug_assertions, track_caller)]
    #[verus_spec(ret =>
        requires
            old(self).spec_wf(),
            old(self).spec_consistent(id@),
            // it panics for an unknown id (in debug builds) and for another type than the values have
            old(self).spec_known(id@),
            old(self).spec_type_ok::<T>(id@),
        ensures
            final(self).spec_wf(),
            match ret {
                // the first value (or a clone of it, if it is shared)
                Some(v) => old(self).spec_num_values(id@) > 0
                    && (old(self).spec_first_value::<T>(id@) == Some(v) || vstd::pervasive::cloned(old(self).spec_first_value::<T>(id@)->0, v)),
                None => old(self).spec_num_values(id@) == 0,
            },
    )]
    pub fn remove_one<T: Any + Clone + Send + Sync + 'static>(&mut self, id: &str) -> Option<T> {
        MatchesError::unwrap(id, self.try_remove_one(id))
    }
}

impl ArgMatches {
    /// Return values of a specific option or positional argument.
    ///
    /// i.e. an argument that takes multiple values at runtime.
    ///
    /// Returns an error if the wrong type was used.  No item will have been removed.
    ///
    /// Returns `None` if the option wasn't present.
    ///
    /// # Panic
    ///
    /// If the argument definition and access mismatch.  To handle this case programmatically, see
    /// [`ArgMatches::try_remove_many`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, value_parser, ArgAction};
    /// let mut m = Command::new("myprog")
    ///     .arg(Arg::new("file")
    ///         .action(ArgAction::Append)
    ///         .num_args(1..)
    ///         .required(true))
    ///     .get_matches_from(vec![
    ///         "myprog", "file1.txt", "file2.txt", "file3.txt", "file4.txt",
    ///     ]);
    /// let vals: Vec<String> = m.remove_many("file")
    ///     .expect("`file`is required")
    ///     .collect();
    /// assert_eq!(vals, ["file1.txt", "file2.txt", "file3.txt", "file4.txt"]);
    /// ```
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn remove_many<T: Any + Clone + Send + Sync + 'static>(
        &mut self,
        id: &str,
    ) -> Option<Values<T>> {
        MatchesError::unwrap(id, self.try_remove_many(id))
    }

    /// Return values for each occurrence of an option.
    ///
    /// Each item is itself an iterator containing the arguments passed to a single occurrence of
    /// the option.
    ///
    /// If the option doesn't support multiple occurrences, or there was only a single occurrence,
    /// the iterator will only contain a single item.
    ///
    /// Returns `None` if the option wasn't present.
    ///
    /// # Panic
    ///
    /// If the argument definition and access mismatch.  To handle this case programmatically, see
    /// [`ArgMatches::try_remove_occurrences`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, value_parser, ArgAction};
    /// let mut m = Command::new("myprog")
    ///     .arg(Arg::new("x")
    ///         .short('x')
    ///         .num_args(2)
    ///         .action(ArgAction::Append)
    ///         .value_parser(value_parser!(String)))
    ///     .get_matches_from(vec![
    ///         "myprog", "-x", "a", "b", "-x", "c", "d"]);
    /// let vals: Vec<Vec<String>> = m.remove_occurrences("x").unwrap().map(Iterator::collect).collect();
    /// assert_eq!(vals, [["a", "b"], ["c", "d"]]);
    /// ```
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn remove_occurrences<T: Any + Clone + Send + Sync + 'static>(
        &mut self,
        id: &str,
    ) -> Option<Occurrences<T>> {
        MatchesError::unwrap(id, self.try_remove_occurrences(id))
    }
}

#[verus_verify]
impl ArgMatches {
    /// Check if values are present for the argument or group id
    ///
    /// <div class="warning">
    ///
    /// *NOTE:* This will always return `true` if [`default_value`] has been set.
    /// [`ArgMatches::value_source`] can be used to check if a value is present at runtime.
    ///
    /// </div>
    ///
    /// # Panics
    ///
    /// If `id` is not a valid argument or group name (debug builds).  To handle this case programmatically, see
    /// [`ArgMatches::try_contains_id`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgAction};
    /// let m = Command::new("myprog")
    ///     .arg(Arg::new("debug")
    ///         .short('d')
    ///         .action(ArgAction::SetTrue))
    ///     .get_matches_from(vec![
    ///         "myprog", "-d"
    ///     ]);
    ///
    /// assert!(m.contains_id("debug"));
    /// ```
    ///
    /// [`default_value`]: crate::Arg::default_value()
    #[verus_spec(ret =>
        requires
            // debug builds panic for an unknown id
            self.spec_known(id@),
        ensures
            ret == self.spec_present(id@),
    )]
    pub fn contains_id(&self, id: &str) -> bool {
        MatchesError::unwrap(id, self.try_contains_id(id))
    }
}

// Not verified: returns an iterator type that has no contract in vstd.
impl ArgMatches {
    /// Iterate over [`Arg`][crate::Arg] and [`ArgGroup`][crate::ArgGroup] [`Id`]s via [`ArgMatches::ids`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, arg, value_parser};
    ///
    /// let m = Command::new("myprog")
    ///     .arg(arg!(--color <when>)
    ///         .value_parser(["auto", "always", "never"]))
    ///     .arg(arg!(--config <path>)
    ///         .value_parser(value_parser!(std::path::PathBuf)))
    ///     .get_matches_from(["myprog", "--config=config.toml", "--color=auto"]);
    /// assert_eq!(m.ids().len(), 2);
    /// assert_eq!(
    ///     m.ids()
    ///         .map(|id| id.as_str())
    ///         .collect::<Vec<_>>(),
    ///     ["config", "color"]
    /// );
    /// ```
    pub fn ids(&self) -> IdsRef<'_> {
        IdsRef {
            iter: self.args.keys(),
        }
    }
}

#[verus_verify]
impl ArgMatches {
    /// Check if any [`Arg`][crate::Arg]s were present on the command line
    ///
    /// See [`ArgMatches::subcommand_name()`] or [`ArgMatches::subcommand()`] to check if a
    /// subcommand was present on the command line.
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgAction};
    /// let mut cmd = Command::new("myapp")
    ///     .arg(Arg::new("output")
    ///         .action(ArgAction::Set));
    ///
    /// let m = cmd
    ///     .try_get_matches_from_mut(vec!["myapp", "something"])
    ///     .unwrap();
    /// assert!(m.args_present());
    ///
    /// let m = cmd
    ///     .try_get_matches_from_mut(vec!["myapp"])
    ///     .unwrap();
    /// assert!(! m.args_present());
    #[verus_spec(ret => ensures ret == self.spec_args_present())]
    pub fn args_present(&self) -> bool {
        let mut it = self.args.values();
        proof_decl! {
            let ghost all = IteratorSpec::remaining(&it);
        }
        let ret = it.any(verus_exec_expr! {
                |v: &MatchedArg| -> (r: bool)
                    ensures r == (v.spec_view().source matches Some(s) && !(s is DefaultValue))
                {
                    v.source().map(verus_exec_expr! {
                        |s: ValueSource| -> (r: bool) ensures r == !(s is DefaultValue) { s.is_explicit() }
                    }).unwrap_or(false)
                }
            });
        proof! {
            if ret {
                let idx = all.len() - IteratorSpec::remaining(&it).len() - 1;
                assert(*all[idx] == self.args.spec_values()[idx]);
            } else {
                assert forall|i: int| 0 <= i < self.args.spec_values().len() implies
                    !((#[trigger] self.args.spec_values()[i]).spec_view().source matches Some(s) && !(s is DefaultValue)) by {
                    assert(*all[i] == self.args.spec_values()[i]);
                }
            }
        }
        ret
    }
}

#[verus_verify]
impl ArgMatches {
    /// Report where argument value came from
    ///
    /// # Panics
    ///
    /// If `id` is not a valid argument or group id (debug builds).
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgAction};
    /// # use clap::parser::ValueSource;
    /// let m = Command::new("myprog")
    ///     .arg(Arg::new("debug")
    ///         .short('d')
    ///         .action(ArgAction::SetTrue))
    ///     .get_matches_from(vec![
    ///         "myprog", "-d"
    ///     ]);
    ///
    /// assert_eq!(m.value_source("debug"), Some(ValueSource::CommandLine));
    /// ```
    ///
    /// [`default_value`]: crate::Arg::default_value()
    #[cfg_attr(debug_assertions, track_caller)]
    #[verus_spec(ret =>
        requires
            self.spec_wf(),
            // debug builds panic for an unknown id
            self.spec_known(id@),
        ensures
            ret == self.spec_source(id@),
    )]
    pub fn value_source(&self, id: &str) -> Option<ValueSource> {
        let value = self.get_arg(id);

        value.and_then(MatchedArg::source)
    }
}

#[verus_verify]
impl ArgMatches {
    /// The first index of that an argument showed up.
    ///
    /// Indices are similar to argv indices, but are not exactly 1:1.
    ///
    /// For flags (i.e. those arguments which don't have an associated value), indices refer
    /// to occurrence of the switch, such as `-f`, or `--flag`. However, for options the indices
    /// refer to the *values* `-o val` would therefore not represent two distinct indices, only the
    /// index for `val` would be recorded. This is by design.
    ///
    /// Besides the flag/option discrepancy, the primary difference between an argv index and clap
    /// index, is that clap continues counting once all arguments have properly separated, whereas
    /// an argv index does not.
    ///
    /// The examples should clear this up.
    ///
    /// <div class="warning">
    ///
    /// *NOTE:* If an argument is allowed multiple times, this method will only give the *first*
    /// index.  See [`ArgMatches::indices_of`].
    ///
    /// </div>
    ///
    /// # Panics
    ///
    /// If `id` is not a valid argument or group id (debug builds).
    ///
    /// # Examples
    ///
    /// The argv indices are listed in the comments below. See how they correspond to the clap
    /// indices. Note that if it's not listed in a clap index, this is because it's not saved in
    /// in an `ArgMatches` struct for querying.
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgAction};
    /// let m = Command::new("myapp")
    ///     .arg(Arg::new("flag")
    ///         .short('f')
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("option")
    ///         .short('o')
    ///         .action(ArgAction::Set))
    ///     .get_matches_from(vec!["myapp", "-f", "-o", "val"]);
    ///            // ARGV indices: ^0       ^1    ^2    ^3
    ///            // clap indices:          ^1          ^3
    ///
    /// assert_eq!(m.index_of("flag"), Some(1));
    /// assert_eq!(m.index_of("option"), Some(3));
    /// ```
    ///
    /// Now notice, if we use one of the other styles of options:
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgAction};
    /// let m = Command::new("myapp")
    ///     .arg(Arg::new("flag")
    ///         .short('f')
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("option")
    ///         .short('o')
    ///         .action(ArgAction::Set))
    ///     .get_matches_from(vec!["myapp", "-f", "-o=val"]);
    ///            // ARGV indices: ^0       ^1    ^2
    ///            // clap indices:          ^1       ^3
    ///
    /// assert_eq!(m.index_of("flag"), Some(1));
    /// assert_eq!(m.index_of("option"), Some(3));
    /// ```
    ///
    /// Things become much more complicated, or clear if we look at a more complex combination of
    /// flags. Let's also throw in the final option style for good measure.
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgAction};
    /// let m = Command::new("myapp")
    ///     .arg(Arg::new("flag")
    ///         .short('f')
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("flag2")
    ///         .short('F')
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("flag3")
    ///         .short('z')
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("option")
    ///         .short('o')
    ///         .action(ArgAction::Set))
    ///     .get_matches_from(vec!["myapp", "-fzF", "-oval"]);
    ///            // ARGV indices: ^0      ^1       ^2
    ///            // clap indices:         ^1,2,3    ^5
    ///            //
    ///            // clap sees the above as 'myapp -f -z -F -o val'
    ///            //                         ^0    ^1 ^2 ^3 ^4 ^5
    /// assert_eq!(m.index_of("flag"), Some(1));
    /// assert_eq!(m.index_of("flag2"), Some(3));
    /// assert_eq!(m.index_of("flag3"), Some(2));
    /// assert_eq!(m.index_of("option"), Some(5));
    /// ```
    ///
    /// One final combination of flags/options to see how they combine:
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgAction};
    /// let m = Command::new("myapp")
    ///     .arg(Arg::new("flag")
    ///         .short('f')
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("flag2")
    ///         .short('F')
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("flag3")
    ///         .short('z')
    ///         .action(ArgAction::SetTrue))
    ///     .arg(Arg::new("option")
    ///         .short('o')
    ///         .action(ArgAction::Set))
    ///     .get_matches_from(vec!["myapp", "-fzFoval"]);
    ///            // ARGV indices: ^0       ^1
    ///            // clap indices:          ^1,2,3^5
    ///            //
    ///            // clap sees the above as 'myapp -f -z -F -o val'
    ///            //                         ^0    ^1 ^2 ^3 ^4 ^5
    /// assert_eq!(m.index_of("flag"), Some(1));
    /// assert_eq!(m.index_of("flag2"), Some(3));
    /// assert_eq!(m.index_of("flag3"), Some(2));
    /// assert_eq!(m.index_of("option"), Some(5));
    /// ```
    ///
    /// The last part to mention is when values are sent in multiple groups with a [delimiter].
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// let m = Command::new("myapp")
    ///     .arg(Arg::new("option")
    ///         .short('o')
    ///         .value_delimiter(',')
    ///         .num_args(1..))
    ///     .get_matches_from(vec!["myapp", "-o=val1,val2,val3"]);
    ///            // ARGV indices: ^0       ^1
    ///            // clap indices:             ^2   ^3   ^4
    ///            //
    ///            // clap sees the above as 'myapp -o val1 val2 val3'
    ///            //                         ^0    ^1 ^2   ^3   ^4
    /// assert_eq!(m.index_of("option"), Some(2));
    /// assert_eq!(m.indices_of("option").unwrap().collect::<Vec<_>>(), &[2, 3, 4]);
    /// ```
    /// [delimiter]: crate::Arg::value_delimiter()
    #[cfg_attr(debug_assertions, track_caller)]
    #[verus_spec(ret =>
        requires
            self.spec_wf(),
            // debug builds panic for an unknown id
            self.spec_known(id@),
        ensures
            ret == if self.spec_indices(id@).len() > 0 { Some(self.spec_indices(id@)[0]) } else { None },
    )]
    pub fn index_of(&self, id: &str) -> Option<usize> {
        let arg = some!(self.get_arg(id));
        let i = some!(arg.get_index(0));
        Some(i)
    }
}

// Not verified: returns an iterator type (`Cloned`) that has no contract in vstd.
impl ArgMatches {
    /// All indices an argument appeared at when parsing.
    ///
    /// Indices are similar to argv indices, but are not exactly 1:1.
    ///
    /// For flags (i.e. those arguments which don't have an associated value), indices refer
    /// to occurrence of the switch, such as `-f`, or `--flag`. However, for options the indices
    /// refer to the *values* `-o val` would therefore not represent two distinct indices, only the
    /// index for `val` would be recorded. This is by design.
    ///
    /// <div class="warning">
    ///
    /// *NOTE:* For more information about how clap indices compared to argv indices, see
    /// [`ArgMatches::index_of`]
    ///
    /// </div>
    ///
    /// # Panics
    ///
    /// If `id` is not a valid argument or group id (debug builds).
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg};
    /// let m = Command::new("myapp")
    ///     .arg(Arg::new("option")
    ///         .short('o')
    ///         .value_delimiter(','))
    ///     .get_matches_from(vec!["myapp", "-o=val1,val2,val3"]);
    ///            // ARGV indices: ^0       ^1
    ///            // clap indices:             ^2   ^3   ^4
    ///            //
    ///            // clap sees the above as 'myapp -o val1 val2 val3'
    ///            //                         ^0    ^1 ^2   ^3   ^4
    /// assert_eq!(m.indices_of("option").unwrap().collect::<Vec<_>>(), &[2, 3, 4]);
    /// ```
    ///
    /// Another quick example is when flags and options are used together
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgAction};
    /// let m = Command::new("myapp")
    ///     .arg(Arg::new("option")
    ///         .short('o')
    ///         .action(ArgAction::Set)
    ///         .action(ArgAction::Append))
    ///     .arg(Arg::new("flag")
    ///         .short('f')
    ///         .action(ArgAction::Count))
    ///     .get_matches_from(vec!["myapp", "-o", "val1", "-f", "-o", "val2", "-f"]);
    ///            // ARGV indices: ^0       ^1    ^2      ^3    ^4    ^5      ^6
    ///            // clap indices:                ^2      ^3          ^5      ^6
    ///
    /// assert_eq!(m.indices_of("option").unwrap().collect::<Vec<_>>(), &[2, 5]);
    /// assert_eq!(m.indices_of("flag").unwrap().collect::<Vec<_>>(), &[6]);
    /// ```
    ///
    /// One final example, which is an odd case; if we *don't* use  value delimiter as we did with
    /// the first example above instead of `val1`, `val2` and `val3` all being distinc values, they
    /// would all be a single value of `val1,val2,val3`, in which case they'd only receive a single
    /// index.
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgAction};
    /// let m = Command::new("myapp")
    ///     .arg(Arg::new("option")
    ///         .short('o')
    ///         .action(ArgAction::Set)
    ///         .num_args(1..))
    ///     .get_matches_from(vec!["myapp", "-o=val1,val2,val3"]);
    ///            // ARGV indices: ^0       ^1
    ///            // clap indices:             ^2
    ///            //
    ///            // clap sees the above as 'myapp -o "val1,val2,val3"'
    ///            //                         ^0    ^1  ^2
    /// assert_eq!(m.indices_of("option").unwrap().collect::<Vec<_>>(), &[2]);
    /// ```
    /// [`ArgMatches::index_of`]: ArgMatches::index_of()
    #[cfg_attr(debug_assertions, track_caller)]
    pub fn indices_of(&self, id: &str) -> Option<Indices<'_>> {
        let arg = some!(self.get_arg(id));
        let i = Indices {
            iter: arg.indices(),
            len: arg.num_vals(),
        };
        Some(i)
    }
}

/// # Subcommands
#[verus_verify]
impl ArgMatches {
    /// The name and `ArgMatches` of the current [subcommand].
    ///
    /// Subcommand values are put in a child [`ArgMatches`]
    ///
    /// Returns `None` if the subcommand wasn't present at runtime,
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, };
    ///  let app_m = Command::new("git")
    ///      .subcommand(Command::new("clone"))
    ///      .subcommand(Command::new("push"))
    ///      .subcommand(Command::new("commit"))
    ///      .get_matches();
    ///
    /// match app_m.subcommand() {
    ///     Some(("clone",  sub_m)) => {}, // clone was used
    ///     Some(("push",   sub_m)) => {}, // push was used
    ///     Some(("commit", sub_m)) => {}, // commit was used
    ///     _                       => {}, // Either no subcommand or one not tested for...
    /// }
    /// ```
    ///
    /// Another useful scenario is when you want to support third party, or external, subcommands.
    /// In these cases you can't know the subcommand name ahead of time, so use a variable instead
    /// with pattern matching!
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use std::ffi::OsString;
    /// # use std::ffi::OsStr;
    /// # use clap::Command;
    /// // Assume there is an external subcommand named "subcmd"
    /// let app_m = Command::new("myprog")
    ///     .allow_external_subcommands(true)
    ///     .get_matches_from(vec![
    ///         "myprog", "subcmd", "--option", "value", "-fff", "--flag"
    ///     ]);
    ///
    /// // All trailing arguments will be stored under the subcommand's sub-matches using an empty
    /// // string argument name
    /// match app_m.subcommand() {
    ///     Some((external, sub_m)) => {
    ///          let ext_args: Vec<&OsStr> = sub_m.get_many::<OsString>("")
    ///             .unwrap().map(|s| s.as_os_str()).collect();
    ///          assert_eq!(external, "subcmd");
    ///          assert_eq!(ext_args, ["--option", "value", "-fff", "--flag"]);
    ///     },
    ///     _ => {},
    /// }
    /// ```
    /// [subcommand]: crate::Command::subcommand
    #[inline]
    #[verus_spec(ret =>
        ensures
            match ret {
                Some((name, matches)) => self.spec_subcommand() == Some((name@, *matches)),
                None => self.spec_subcommand() is None,
            },
    )]
    pub fn subcommand(&self) -> Option<(&str, &Self)> {
        self.subcommand.as_ref().map(verus_exec_expr! {
            |sc: &Box<SubCommand>| -> (r: (&str, &Self)) ensures r.0@ == sc.name@, *r.1 == sc.matches { (&*sc.name, &sc.matches) }
        })
    }

    /// Return the name and `ArgMatches` of the current [subcommand].
    ///
    /// Subcommand values are put in a child [`ArgMatches`]
    ///
    /// Returns `None` if the subcommand wasn't present at runtime,
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, };
    ///  let mut app_m = Command::new("git")
    ///      .subcommand(Command::new("clone"))
    ///      .subcommand(Command::new("push"))
    ///      .subcommand(Command::new("commit"))
    ///      .subcommand_required(true)
    ///      .get_matches();
    ///
    /// let (name, sub_m) = app_m.remove_subcommand().expect("required");
    /// match (name.as_str(), sub_m) {
    ///     ("clone",  sub_m) => {}, // clone was used
    ///     ("push",   sub_m) => {}, // push was used
    ///     ("commit", sub_m) => {}, // commit was used
    ///     (name, _)         => unimplemented!("{name}"),
    /// }
    /// ```
    ///
    /// Another useful scenario is when you want to support third party, or external, subcommands.
    /// In these cases you can't know the subcommand name ahead of time, so use a variable instead
    /// with pattern matching!
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use std::ffi::OsString;
    /// # use clap::Command;
    /// // Assume there is an external subcommand named "subcmd"
    /// let mut app_m = Command::new("myprog")
    ///     .allow_external_subcommands(true)
    ///     .get_matches_from(vec![
    ///         "myprog", "subcmd", "--option", "value", "-fff", "--flag"
    ///     ]);
    ///
    /// // All trailing arguments will be stored under the subcommand's sub-matches using an empty
    /// // string argument name
    /// match app_m.remove_subcommand() {
    ///     Some((external, mut sub_m)) => {
    ///          let ext_args: Vec<OsString> = sub_m.remove_many("")
    ///             .expect("`file`is required")
    ///             .collect();
    ///          assert_eq!(external, "subcmd");
    ///          assert_eq!(ext_args, ["--option", "value", "-fff", "--flag"]);
    ///     },
    ///     _ => {},
    /// }
    /// ```
    /// [subcommand]: crate::Command::subcommand
    #[verus_spec(ret =>
        ensures
            match ret {
                Some((name, matches)) => old(self).spec_subcommand() == Some((name@, matches)),
                None => old(self).spec_subcommand() is None,
            },
            final(self).spec_subcommand() is None,
            // what was recorded for the arguments stays
            final(self).spec_same_matches(*old(self)),
    )]
    pub fn remove_subcommand(&mut self) -> Option<(String, Self)> {
        self.subcommand.take().map(verus_exec_expr! {
            |sc: Box<SubCommand>| -> (r: (String, Self)) ensures r.0 == sc.name, r.1 == sc.matches { (sc.name, sc.matches) }
        })
    }

    /// The `ArgMatches` for the current [subcommand].
    ///
    /// Subcommand values are put in a child [`ArgMatches`]
    ///
    /// Returns `None` if the subcommand wasn't present at runtime,
    ///
    /// # Panics
    ///
    /// If `id` is not a valid subcommand (debug builds).
    ///
    /// # Examples
    ///
    /// ```rust
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, ArgAction};
    /// let app_m = Command::new("myprog")
    ///     .arg(Arg::new("debug")
    ///         .short('d')
    ///         .action(ArgAction::SetTrue)
    ///     )
    ///     .subcommand(Command::new("test")
    ///         .arg(Arg::new("opt")
    ///             .long("option")
    ///             .action(ArgAction::Set)))
    ///     .get_matches_from(vec![
    ///         "myprog", "-d", "test", "--option", "val"
    ///     ]);
    ///
    /// // Both parent commands, and child subcommands can have arguments present at the same times
    /// assert!(app_m.get_flag("debug"));
    ///
    /// // Get the subcommand's ArgMatches instance
    /// if let Some(sub_m) = app_m.subcommand_matches("test") {
    ///     // Use the struct like normal
    ///     assert_eq!(sub_m.get_one::<String>("opt").map(|s| s.as_str()), Some("val"));
    /// }
    /// ```
    ///
    /// [subcommand]: crate::Command::subcommand
    /// [`Command`]: crate::Command
    #[verus_spec(ret =>
        requires
            // debug builds panic for an unknown name
            self.spec_known_subcommand(name@),
        ensures
            match ret {
                Some(matches) => self.spec_subcommand() == Some((name@, *matches)),
                None => self.spec_subcommand() is None || self.spec_subcommand().unwrap().0 != name@,
            },
    )]
    pub fn subcommand_matches(&self, name: &str) -> Option<&Self> {
        self.get_subcommand(name).map(verus_exec_expr! {
            |sc: &SubCommand| -> (r: &Self) ensures *r == sc.matches { &sc.matches }
        })
    }

    /// The name of the current [subcommand].
    ///
    /// Returns `None` if the subcommand wasn't present at runtime,
    ///
    /// # Examples
    ///
    /// ```no_run
    /// # use clap_builder as clap;
    /// # use clap::{Command, Arg, };
    ///  let app_m = Command::new("git")
    ///      .subcommand(Command::new("clone"))
    ///      .subcommand(Command::new("push"))
    ///      .subcommand(Command::new("commit"))
    ///      .get_matches();
    ///
    /// match app_m.subcommand_name() {
    ///     Some("clone")  => {}, // clone was used
    ///     Some("push")   => {}, // push was used
    ///     Some("commit") => {}, // commit was used
    ///     _              => {}, // Either no subcommand or one not tested for...
    /// }
    /// ```
    /// [subcommand]: crate::Command::subcommand
    /// [`Command`]: crate::Command
    #[inline]
    #[verus_spec(ret =>
        ensures
            match ret {
                Some(name) => self.spec_subcommand() matches Some((n, _)) && name@ == n,
                None => self.spec_subcommand() is None,
            },
    )]
    pub fn subcommand_name(&self) -> Option<&str> {
        self.subcommand.as_ref().map(verus_exec_expr! {
            |sc: &Box<SubCommand>| -> (r: &str) ensures r@ == sc.name@ { &*sc.name }
        })
    }

    /// Check if a subcommand can be queried
    ///
    /// By default, `ArgMatches` functions assert on undefined `Id`s to help catch programmer
    /// mistakes.  In some context, this doesn't work, so users can use this function to check
    /// before they do a query on `ArgMatches`.
    #[inline]
    #[doc(hidden)]
    #[verus_spec(ret => ensures ret == self.spec_known_subcommand(_name@))]
    pub fn is_valid_subcommand(&self, _name: &str) -> bool {
        #[cfg(debug_assertions)]
        {
            _name.is_empty() || self.valid_subcommands.iter().any(verus_exec_expr! { |s: &Str| -> (r: bool) ensures r == (s.spec_as_str()@ == _name@) { *s == _name } })
        }
        #[cfg(not(debug_assertions))]
        {
            true
        }
    }
}

/// # Advanced
#[verus_verify]
impl ArgMatches {
    /// Non-panicking version of [`ArgMatches::get_one`]
    #[verus_spec(ret =>
        requires
            self.spec_wf(),
            self.spec_consistent(id@),
        ensures
            ret is Ok == (self.spec_known(id@) && self.spec_type_ok::<T>(id@)),
            match ret {
                Ok(Some(v)) => self.spec_num_values(id@) > 0
                    && self.spec_first_value::<T>(id@) == Some(*v),
                Ok(None) => self.spec_num_values(id@) == 0,
                Err(_) => true,
            },
    )]
    pub fn try_get_one<T: Any + Clone + Send + Sync + 'static>(
        &self,
        id: &str,
    ) -> Result<Option<&T>, MatchesError> {
        let arg = ok!(self.try_get_arg_t::<T>(id));
        proof! {
            broadcast use crate::trusted::axiom_any_get;
        }
        let first = arg.and_then(verus_exec_expr! {
            |a: &MatchedArg| -> (r: Option<&AnyValue>)
                ensures match r {
                    Some(v) => MatchedArg::spec_is_first_value(a.spec_view(), *v),
                    None => a.spec_view().vals.flatten().len() == 0,
                }
            { a.first() }
        });
        let value = match first {
            Some(value) => value,
            None => {
                return Ok(None);
            }
        };
        // (`Some(..expect())` instead of `.map(Some).expect()`: Verus does not support `Some` as a function)
        Ok(Some(
            value.downcast_ref::<T>().expect(INTERNAL_ERROR_MSG), // enforced by `try_get_arg_t`
        ))
    }
}

impl ArgMatches {
    /// Non-panicking version of [`ArgMatches::get_many`]
    pub fn try_get_many<T: Any + Clone + Send + Sync + 'static>(
        &self,
        id: &str,
    ) -> Result<Option<ValuesRef<'_, T>>, MatchesError> {
        let arg = match ok!(self.try_get_arg_t::<T>(id)) {
            Some(arg) => arg,
            None => return Ok(None),
        };
        let len = arg.num_vals();
        let values = arg.vals_flatten();
        let values = ValuesRef {
            // enforced by `try_get_arg_t`
            iter: values.map(unwrap_downcast_ref),
            len,
        };
        Ok(Some(values))
    }

    /// Non-panicking version of [`ArgMatches::get_occurrences`]
    pub fn try_get_occurrences<T: Any + Clone + Send + Sync + 'static>(
        &self,
        id: &str,
    ) -> Result<Option<OccurrencesRef<'_, T>>, MatchesError> {
        let arg = match ok!(self.try_get_arg_t::<T>(id)) {
            Some(arg) => arg,
            None => return Ok(None),
        };
        let values = arg.vals();
        Ok(Some(OccurrencesRef {
            iter: values.map(|g| OccurrenceValuesRef {
                iter: g.iter().map(unwrap_downcast_ref),
            }),
        }))
    }

    /// Non-panicking version of [`ArgMatches::get_raw`]
    pub fn try_get_raw(&self, id: &str) -> Result<Option<RawValues<'_>>, MatchesError> {
        let arg = match ok!(self.try_get_arg(id)) {
            Some(arg) => arg,
            None => return Ok(None),
        };
        let len = arg.num_vals();
        let values = arg.raw_vals_flatten();
        let values = RawValues {
            iter: values.map(OsString::as_os_str),
            len,
        };
        Ok(Some(values))
    }

    /// Non-panicking version of [`ArgMatches::get_raw_occurrences`]
    pub fn try_get_raw_occurrences(
        &self,
        id: &str,
    ) -> Result<Option<RawOccurrences<'_>>, MatchesError> {
        let arg = match ok!(self.try_get_arg(id)) {
            Some(arg) => arg,
            None => return Ok(None),
        };
        let values = arg.raw_vals();
        let occurrences = RawOccurrences {
            iter: values.map(|g| RawOccurrenceValues {
                iter: g.iter().map(OsString::as_os_str),
            }),
        };
        Ok(Some(occurrences))
    }
}

#[verus_verify]
impl ArgMatches {
    /// Non-panicking version of [`ArgMatches::remove_one`]
    #[verus_spec(ret =>
        requires
            old(self).spec_wf(),
            old(self).spec_consistent(id@),
        ensures
            final(self).spec_wf(),
            ret is Ok == (old(self).spec_known(id@) && old(self).spec_type_ok::<T>(id@)),
            match ret {
                // the first value (or a clone of it, if it is shared)
                Ok(Some(v)) => old(self).spec_num_values(id@) > 0
                    && (old(self).spec_first_value::<T>(id@) == Some(v) || vstd::pervasive::cloned(old(self).spec_first_value::<T>(id@)->0, v)),
                Ok(None) => old(self).spec_num_values(id@) == 0,
                Err(_) => true,
            },
    )]
    pub fn try_remove_one<T: Any + Clone + Send + Sync + 'static>(
        &mut self,
        id: &str,
    ) -> Result<Option<T>, MatchesError> {
        match ok!(self.try_remove_arg_t::<T>(id)) {
            Some(values) => {
                proof! {
                    broadcast use crate::trusted::axiom_any_get;
                }
                // (`into_first` is `into_vals_flatten().next()`)
                match values.into_first() {
                    // enforced by `try_get_arg_t`
                    Some(value) => Ok(Some(unwrap_downcast_into(value))),
                    None => Ok(None),
                }
            }
            None => Ok(None),
        }
    }
}

impl ArgMatches {
    /// Non-panicking version of [`ArgMatches::remove_many`]
    pub fn try_remove_many<T: Any + Clone + Send + Sync + 'static>(
        &mut self,
        id: &str,
    ) -> Result<Option<Values<T>>, MatchesError> {
        let arg = match ok!(self.try_remove_arg_t::<T>(id)) {
            Some(arg) => arg,
            None => return Ok(None),
        };
        let len = arg.num_vals();
        let values = arg.into_vals_flatten();
        let values = Values {
            // enforced by `try_get_arg_t`
            iter: values.map(unwrap_downcast_into),
            len,
        };
        Ok(Some(values))
    }

    /// Non-panicking version of [`ArgMatches::remove_occurrences`]
    pub fn try_remove_occurrences<T: Any + Clone + Send + Sync + 'static>(
        &mut self,
        id: &str,
    ) -> Result<Option<Occurrences<T>>, MatchesError> {
        let arg = match ok!(self.try_remove_arg_t::<T>(id)) {
            Some(arg) => arg,
            None => return Ok(None),
        };
        let values = arg.into_vals();
        let occurrences = Occurrences {
            iter: values.into_iter().map(|g| OccurrenceValues {
                iter: g.into_iter().map(unwrap_downcast_into),
            }),
        };
        Ok(Some(occurrences))
    }
}

#[verus_verify]
impl ArgMatches {
    /// Non-panicking version of [`ArgMatches::contains_id`]
    #[verus_spec(ret =>
        ensures
            match ret {
                Ok(present) => self.spec_known(id@) && present == self.spec_present(id@),
                Err(_) => !self.spec_known(id@),
            },
    )]
    pub fn try_contains_id(&self, id: &str) -> Result<bool, MatchesError> {
        ok!(self.verify_arg(id));

        let presence = self.args.contains_key(id);
        proof! {
            lemma_same_first(self.args.spec_keys(), crate::util::flat_map::spec_borrows_eq_to::<Id, str>(id), spec_id_is(id@));
            if self.spec_present(id@) {
                let i = choose|i: int| #[trigger] spec_is_first(self.args.spec_keys(), spec_id_is(id@), i);
                assert(spec_id_is(id@)(self.args.spec_keys()[i]));
            }
            if !spec_none_is(self.args.spec_keys(), spec_id_is(id@)) {
                crate::util::flat_map::lemma_first_exists(self.args.spec_keys(), spec_id_is(id@));
            }
        }
        Ok(presence)
    }

    /// Clears the values for the given `id`
    ///
    /// Alternative to [`try_remove_*`][ArgMatches::try_remove_one] when the type is not known.
    ///
    /// Returns `Err([``MatchesError``])` if the given `id` isn't valid for current `ArgMatches` instance.
    ///
    /// Returns `Ok(true)` if there were any matches with the given `id`, `Ok(false)` otherwise.
    #[verus_spec(ret =>
        requires
            old(self).spec_wf(),
        ensures
            final(self).spec_wf(),
            match ret {
                Ok(present) => old(self).spec_known(id@) && present == old(self).spec_present(id@),
                Err(_) => !old(self).spec_known(id@) && *final(self) == *old(self),
            },
            final(self).spec_subcommand() == old(self).spec_subcommand(),
    )]
    pub fn try_clear_id(&mut self, id: &str) -> Result<bool, MatchesError> {
        ok!(self.verify_arg(id));
        let removed = self.args.remove_entry(id);
        proof! {
            let p = crate::util::flat_map::spec_borrows_eq_to::<Id, str>(id);
            if removed is Some {
                let i = choose|i: int| #[trigger] spec_is_first(old(self).args.spec_keys(), p, i);
                old(self).lemma_found(id@, p, i);
            } else {
                old(self).lemma_not_found(id@, p);
            }
        }
        Ok(removed.is_some())
    }
}

// Private methods
#[verus_verify]
impl ArgMatches {
    #[inline]
    #[verus_spec(ret =>
        requires
            self.spec_wf(),
        ensures
            match ret {
                Ok(Some(m)) => self.spec_known(arg@) && self.spec_match(arg@) == Some(m.spec_view()),
                Ok(None) => self.spec_known(arg@) && self.spec_match(arg@) is None,
                Err(_) => !self.spec_known(arg@),
            },
    )]
    fn try_get_arg(&self, arg: &str) -> Result<Option<&MatchedArg>, MatchesError> {
        ok!(self.verify_arg(arg));
        let ret = self.args.get(arg);
        proof! {
            let p = crate::util::flat_map::spec_borrows_eq_to::<Id, str>(arg);
            if ret is Some {
                let i = choose|i: int| #[trigger] spec_is_first(self.args.spec_keys(), p, i)
                    && *ret.unwrap() == self.args.spec_values()[i];
                self.lemma_found(arg@, p, i);
            } else {
                self.lemma_not_found(arg@, p);
            }
        }
        Ok(ret)
    }
}

#[verus_verify]
impl ArgMatches {
    #[inline]
    #[verus_spec(ret =>
        requires
            self.spec_wf(),
        ensures
            match ret {
                Ok(Some(m)) => self.spec_known(arg@) && self.spec_match(arg@) == Some(m.spec_view()) && MatchedArg::spec_type_ok::<T>(m.spec_view()),
                Ok(None) => self.spec_known(arg@) && self.spec_match(arg@) is None,
                Err(_) => !self.spec_known(arg@) || !self.spec_type_ok::<T>(arg@),
            },
    )]
    fn try_get_arg_t<T: Any + Send + Sync + 'static>(
        &self,
        arg: &str,
    ) -> Result<Option<&MatchedArg>, MatchesError> {
        let arg = match ok!(self.try_get_arg(arg)) {
            Some(arg) => arg,
            None => {
                return Ok(None);
            }
        };
        ok!(self.verify_arg_t::<T>(arg));
        Ok(Some(arg))
    }
}

#[verus_verify]
impl ArgMatches {
    #[inline]
    #[verus_spec(ret =>
        requires
            old(self).spec_wf(),
        ensures
            final(self).spec_wf(),
            match ret {
                Ok(Some(m)) => old(self).spec_known(arg@) && old(self).spec_match(arg@) == Some(m.spec_view()) && MatchedArg::spec_type_ok::<T>(m.spec_view()),
                Ok(None) => old(self).spec_known(arg@) && old(self).spec_match(arg@) is None,
                Err(_) => !old(self).spec_known(arg@) || !old(self).spec_type_ok::<T>(arg@),
            },
    )]
    fn try_remove_arg_t<T: Any + Send + Sync + 'static>(
        &mut self,
        arg: &str,
    ) -> Result<Option<MatchedArg>, MatchesError> {
        ok!(self.verify_arg(arg));
        let removed = self.args.remove_entry(arg);
        proof! {
            old(self).lemma_lookup_str(arg);
        }
        let (id, matched) = match removed {
            Some((id, matched)) => (id, matched),
            None => {
                return Ok(None);
            }
        };

        let expected = AnyValueId::of::<T>();
        let actual = matched.infer_type_id(expected);
        if actual == expected {
            Ok(Some(matched))
        } else {
            self.args.insert(id, matched);
            Err(MatchesError::Downcast { actual, expected })
        }
    }
}

#[verus_verify]
impl ArgMatches {
    #[verus_spec(ret => ensures ret is Ok == MatchedArg::spec_type_ok::<T>(arg.spec_view()))]
    fn verify_arg_t<T: Any + Send + Sync + 'static>(
        &self,
        arg: &MatchedArg,
    ) -> Result<(), MatchesError> {
        let expected = AnyValueId::of::<T>();
        let actual = arg.infer_type_id(expected);
        if expected == actual {
            Ok(())
        } else {
            Err(MatchesError::Downcast { actual, expected })
        }
    }
}

#[verus_verify]
impl ArgMatches {
    #[inline]
    #[verus_spec(ret => ensures ret is Ok == self.spec_known(_arg@))]
    fn verify_arg(&self, _arg: &str) -> Result<(), MatchesError> {
        #[cfg(debug_assertions)]
        {
            if _arg == Id::EXTERNAL || self.valid_args.iter().any(verus_exec_expr! { |s: &Id| -> (r: bool) ensures r == spec_id_is(_arg@)(*s) { *s == _arg } }) {
            } else {
                debug!(
                    "`{:?}` is not an id of an argument or a group.\n\
                     Make sure you're using the name of the argument itself \
                     and not the name of short or long flags.",
                    _arg
                );
                return Err(MatchesError::UnknownArgument {});
            }
        }
        Ok(())
    }

    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    #[verus_spec(ret =>
        requires
            self.spec_wf(),
            // debug builds panic for an unknown id
            self.spec_known(arg@),
        ensures
            match ret {
                Some(m) => self.spec_match(arg@) == Some(m.spec_view()),
                None => self.spec_match(arg@) is None,
            },
    )]
    fn get_arg<'s>(&'s self, arg: &str) -> Option<&'s MatchedArg> {
        #[cfg(debug_assertions)]
        {
            if arg == Id::EXTERNAL || self.valid_args.iter().any(verus_exec_expr! { |s: &Id| -> (r: bool) ensures r == spec_id_is(arg@)(*s) { *s == arg } }) {
            } else {
                panic!(
                    "`{arg:?}` is not an id of an argument or a group.\n\
                     Make sure you're using the name of the argument itself \
                     and not the name of short or long flags."
                );
            }
        }

        let ret = self.args.get(arg);
        proof! {
            let p = crate::util::flat_map::spec_borrows_eq_to::<Id, str>(arg);
            if ret is Some {
                let i = choose|i: int| #[trigger] spec_is_first(self.args.spec_keys(), p, i)
                    && *ret.unwrap() == self.args.spec_values()[i];
                self.lemma_found(arg@, p, i);
            } else {
                self.lemma_not_found(arg@, p);
            }
        }
        ret
    }

    #[inline]
    #[cfg_attr(debug_assertions, track_caller)]
    #[verus_spec(ret =>
        requires
            // debug builds panic for an unknown name
            self.spec_known_subcommand(name@),
        ensures
            match ret {
                Some(sc) => self.spec_subcommand() == Some((name@, sc.matches)),
                None => self.spec_subcommand() is None || self.spec_subcommand().unwrap().0 != name@,
            },
    )]
    fn get_subcommand(&self, name: &str) -> Option<&SubCommand> {
        #[cfg(debug_assertions)]
        {
            if name.is_empty() || self.valid_subcommands.iter().any(verus_exec_expr! { |s: &Str| -> (r: bool) ensures r == (s.spec_as_str()@ == name@) { *s == name } }) {
            } else {
                panic!("`{name}` is not a name of a subcommand.");
            }
        }

        if let Some(ref sc) = self.subcommand {
            if sc.name.as_str() == name {
                return Some(sc);
            }
        }

        None
    }
}

#[verus_verify(external_derive)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SubCommand {
    pub(crate) name: String,
    pub(crate) matches: ArgMatches,
}

/// Iterate over [`Arg`][crate::Arg] and [`ArgGroup`][crate::ArgGroup] [`Id`]s via [`ArgMatches::ids`].
///
/// # Examples
///
/// ```rust
/// # use clap_builder as clap;
/// # use clap::{Command, arg, value_parser};
///
/// let m = Command::new("myprog")
///     .arg(arg!(--color <when>)
///         .value_parser(["auto", "always", "never"]))
///     .arg(arg!(--config <path>)
///         .value_parser(value_parser!(std::path::PathBuf)))
///     .get_matches_from(["myprog", "--config=config.toml", "--color=auto"]);
/// assert_eq!(
///     m.ids()
///         .map(|id| id.as_str())
///         .collect::<Vec<_>>(),
///     ["config", "color"]
/// );
/// ```
#[derive(Clone, Debug)]
pub struct IdsRef<'a> {
    iter: Iter<'a, Id>,
}

impl<'a> Iterator for IdsRef<'a> {
    type Item = &'a Id;

    fn next(&mut self) -> Option<&'a Id> {
        self.iter.next()
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.iter.size_hint()
    }
}

impl<'a> DoubleEndedIterator for IdsRef<'a> {
    fn next_back(&mut self) -> Option<&'a Id> {
        self.iter.next_back()
    }
}

impl ExactSizeIterator for IdsRef<'_> {}

/// Iterate over multiple values for an argument via [`ArgMatches::remove_many`].
///
/// # Examples
///
/// ```rust
/// # use clap_builder as clap;
/// # use clap::{Command, Arg, ArgAction};
/// let mut m = Command::new("myapp")
///     .arg(Arg::new("output")
///         .short('o')
///         .action(ArgAction::Append))
///     .get_matches_from(vec!["myapp", "-o", "val1", "-o", "val2"]);
///
/// let mut values = m.remove_many::<String>("output")
///     .unwrap();
///
/// assert_eq!(values.next(), Some(String::from("val1")));
/// assert_eq!(values.next(), Some(String::from("val2")));
/// assert_eq!(values.next(), None);
/// ```
#[derive(Clone, Debug)]
pub struct Values<T> {
    #[allow(clippy::type_complexity)]
    iter: Map<Flatten<std::vec::IntoIter<Vec<AnyValue>>>, fn(AnyValue) -> T>,
    len: usize,
}

impl<T> Iterator for Values<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(next) = self.iter.next() {
            self.len -= 1;
            Some(next)
        } else {
            None
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len, Some(self.len))
    }
}

impl<T> DoubleEndedIterator for Values<T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if let Some(next) = self.iter.next_back() {
            self.len -= 1;
            Some(next)
        } else {
            None
        }
    }
}

impl<T> ExactSizeIterator for Values<T> {}

/// Creates an empty iterator.
impl<T> Default for Values<T> {
    fn default() -> Self {
        let empty: Vec<Vec<AnyValue>> = Default::default();
        Self {
            iter: empty.into_iter().flatten().map(|_| unreachable!()),
            len: 0,
        }
    }
}

/// Iterate over multiple values for an argument via [`ArgMatches::get_many`].
///
/// # Examples
///
/// ```rust
/// # use clap_builder as clap;
/// # use clap::{Command, Arg, ArgAction};
/// let m = Command::new("myapp")
///     .arg(Arg::new("output")
///         .short('o')
///         .action(ArgAction::Append))
///     .get_matches_from(vec!["myapp", "-o", "val1", "-o", "val2"]);
///
/// let mut values = m.get_many::<String>("output")
///     .unwrap()
///     .map(|s| s.as_str());
///
/// assert_eq!(values.next(), Some("val1"));
/// assert_eq!(values.next(), Some("val2"));
/// assert_eq!(values.next(), None);
/// ```
#[derive(Clone, Debug)]
pub struct ValuesRef<'a, T> {
    #[allow(clippy::type_complexity)]
    iter: Map<Flatten<Iter<'a, Vec<AnyValue>>>, fn(&AnyValue) -> &T>,
    len: usize,
}

impl<'a, T: 'a> Iterator for ValuesRef<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        if let Some(next) = self.iter.next() {
            self.len -= 1;
            Some(next)
        } else {
            None
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len, Some(self.len))
    }
}

impl<'a, T: 'a> DoubleEndedIterator for ValuesRef<'a, T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        if let Some(next) = self.iter.next_back() {
            self.len -= 1;
            Some(next)
        } else {
            None
        }
    }
}

impl<'a, T: 'a> ExactSizeIterator for ValuesRef<'a, T> {}

/// Creates an empty iterator.
impl<'a, T: 'a> Default for ValuesRef<'a, T> {
    fn default() -> Self {
        static EMPTY: [Vec<AnyValue>; 0] = [];
        ValuesRef {
            iter: EMPTY[..].iter().flatten().map(|_| unreachable!()),
            len: 0,
        }
    }
}

/// Iterate over raw argument values via [`ArgMatches::get_raw`].
///
/// # Examples
///
/// ```rust
/// # #[cfg(unix)] {
/// # use clap_builder as clap;
/// # use clap::{Command, arg, value_parser};
/// use std::ffi::OsString;
/// use std::os::unix::ffi::{OsStrExt,OsStringExt};
///
/// let m = Command::new("utf8")
///     .arg(arg!(<arg> "some arg")
///         .value_parser(value_parser!(OsString)))
///     .get_matches_from(vec![OsString::from("myprog"),
///                             // "Hi {0xe9}!"
///                             OsString::from_vec(vec![b'H', b'i', b' ', 0xe9, b'!'])]);
/// assert_eq!(
///     &*m.get_raw("arg")
///         .unwrap()
///         .next().unwrap()
///         .as_bytes(),
///     [b'H', b'i', b' ', 0xe9, b'!']
/// );
/// # }
/// ```
#[derive(Clone, Debug)]
pub struct RawValues<'a> {
    #[allow(clippy::type_complexity)]
    iter: Map<Flatten<Iter<'a, Vec<OsString>>>, fn(&OsString) -> &OsStr>,
    len: usize,
}

impl<'a> Iterator for RawValues<'a> {
    type Item = &'a OsStr;

    fn next(&mut self) -> Option<&'a OsStr> {
        if let Some(next) = self.iter.next() {
            self.len -= 1;
            Some(next)
        } else {
            None
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len, Some(self.len))
    }
}

impl<'a> DoubleEndedIterator for RawValues<'a> {
    fn next_back(&mut self) -> Option<&'a OsStr> {
        if let Some(next) = self.iter.next_back() {
            self.len -= 1;
            Some(next)
        } else {
            None
        }
    }
}

impl ExactSizeIterator for RawValues<'_> {}

/// Creates an empty iterator.
impl Default for RawValues<'_> {
    fn default() -> Self {
        static EMPTY: [Vec<OsString>; 0] = [];
        RawValues {
            iter: EMPTY[..].iter().flatten().map(|_| unreachable!()),
            len: 0,
        }
    }
}

// The following were taken and adapted from vec_map source
// repo: https://github.com/contain-rs/vec-map
// commit: be5e1fa3c26e351761b33010ddbdaf5f05dbcc33
// license: MIT - Copyright (c) 2015 The Rust Project Developers

#[derive(Clone, Debug)]
pub struct Occurrences<T> {
    #[allow(clippy::type_complexity)]
    iter: Map<std::vec::IntoIter<Vec<AnyValue>>, fn(Vec<AnyValue>) -> OccurrenceValues<T>>,
}

impl<T> Iterator for Occurrences<T> {
    type Item = OccurrenceValues<T>;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.iter.size_hint()
    }
}

impl<T> DoubleEndedIterator for Occurrences<T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.iter.next_back()
    }
}

impl<T> ExactSizeIterator for Occurrences<T> {}

impl<T> Default for Occurrences<T> {
    fn default() -> Self {
        let empty: Vec<Vec<AnyValue>> = Default::default();
        Self {
            iter: empty.into_iter().map(|_| unreachable!()),
        }
    }
}

#[derive(Clone, Debug)]
pub struct OccurrenceValues<T> {
    #[allow(clippy::type_complexity)]
    iter: Map<std::vec::IntoIter<AnyValue>, fn(AnyValue) -> T>,
}

impl<T> Iterator for OccurrenceValues<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.iter.size_hint()
    }
}

impl<T> DoubleEndedIterator for OccurrenceValues<T> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.iter.next_back()
    }
}

impl<T> ExactSizeIterator for OccurrenceValues<T> {}

#[derive(Clone, Debug)]
pub struct OccurrencesRef<'a, T> {
    #[allow(clippy::type_complexity)]
    iter: Map<Iter<'a, Vec<AnyValue>>, fn(&Vec<AnyValue>) -> OccurrenceValuesRef<'_, T>>,
}

impl<'a, T> Iterator for OccurrencesRef<'a, T>
where
    Self: 'a,
{
    type Item = OccurrenceValuesRef<'a, T>;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.iter.size_hint()
    }
}

impl<'a, T> DoubleEndedIterator for OccurrencesRef<'a, T>
where
    Self: 'a,
{
    fn next_back(&mut self) -> Option<Self::Item> {
        self.iter.next_back()
    }
}

impl<'a, T> ExactSizeIterator for OccurrencesRef<'a, T> where Self: 'a {}
impl<T> Default for OccurrencesRef<'_, T> {
    fn default() -> Self {
        static EMPTY: [Vec<AnyValue>; 0] = [];
        OccurrencesRef {
            iter: EMPTY[..].iter().map(|_| unreachable!()),
        }
    }
}

#[derive(Clone, Debug)]
pub struct OccurrenceValuesRef<'a, T> {
    #[allow(clippy::type_complexity)]
    iter: Map<Iter<'a, AnyValue>, fn(&AnyValue) -> &T>,
}

impl<'a, T> Iterator for OccurrenceValuesRef<'a, T>
where
    Self: 'a,
{
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.iter.size_hint()
    }
}

impl<'a, T> DoubleEndedIterator for OccurrenceValuesRef<'a, T>
where
    Self: 'a,
{
    fn next_back(&mut self) -> Option<Self::Item> {
        self.iter.next_back()
    }
}

impl<'a, T> ExactSizeIterator for OccurrenceValuesRef<'a, T> where Self: 'a {}

#[derive(Clone, Debug)]
pub struct RawOccurrences<'a> {
    #[allow(clippy::type_complexity)]
    iter: Map<Iter<'a, Vec<OsString>>, fn(&Vec<OsString>) -> RawOccurrenceValues<'_>>,
}

impl<'a> Iterator for RawOccurrences<'a> {
    type Item = RawOccurrenceValues<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.iter.size_hint()
    }
}

impl DoubleEndedIterator for RawOccurrences<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        self.iter.next_back()
    }
}

impl ExactSizeIterator for RawOccurrences<'_> {}

impl Default for RawOccurrences<'_> {
    fn default() -> Self {
        static EMPTY: [Vec<OsString>; 0] = [];
        RawOccurrences {
            iter: EMPTY[..].iter().map(|_| unreachable!()),
        }
    }
}

#[derive(Clone, Debug)]
pub struct RawOccurrenceValues<'a> {
    #[allow(clippy::type_complexity)]
    iter: Map<Iter<'a, OsString>, fn(&OsString) -> &OsStr>,
}

impl<'a> Iterator for RawOccurrenceValues<'a>
where
    Self: 'a,
{
    type Item = &'a OsStr;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        self.iter.size_hint()
    }
}

impl<'a> DoubleEndedIterator for RawOccurrenceValues<'a>
where
    Self: 'a,
{
    fn next_back(&mut self) -> Option<Self::Item> {
        self.iter.next_back()
    }
}

impl ExactSizeIterator for RawOccurrenceValues<'_> {}

/// Iterate over indices for where an argument appeared when parsing, via [`ArgMatches::indices_of`]
///
/// # Examples
///
/// ```rust
/// # use clap_builder as clap;
/// # use clap::{Command, Arg, ArgAction};
/// let m = Command::new("myapp")
///     .arg(Arg::new("output")
///         .short('o')
///         .num_args(1..)
///         .action(ArgAction::Set))
///     .get_matches_from(vec!["myapp", "-o", "val1", "val2"]);
///
/// let mut indices = m.indices_of("output").unwrap();
///
/// assert_eq!(indices.next(), Some(2));
/// assert_eq!(indices.next(), Some(3));
/// assert_eq!(indices.next(), None);
/// ```
/// [`ArgMatches::indices_of`]: ArgMatches::indices_of()
#[derive(Clone, Debug)]
pub struct Indices<'a> {
    iter: Cloned<Iter<'a, usize>>,
    len: usize,
}

impl Iterator for Indices<'_> {
    type Item = usize;

    fn next(&mut self) -> Option<usize> {
        if let Some(next) = self.iter.next() {
            self.len -= 1;
            Some(next)
        } else {
            None
        }
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len, Some(self.len))
    }
}

impl DoubleEndedIterator for Indices<'_> {
    fn next_back(&mut self) -> Option<usize> {
        if let Some(next) = self.iter.next_back() {
            self.len -= 1;
            Some(next)
        } else {
            None
        }
    }
}

impl ExactSizeIterator for Indices<'_> {}

/// Creates an empty iterator.
impl Default for Indices<'_> {
    fn default() -> Self {
        static EMPTY: [usize; 0] = [];
        // This is never called because the iterator is empty:
        Indices {
            iter: EMPTY[..].iter().cloned(),
            len: 0,
        }
    }
}

#[track_caller]
#[verus_verify]
#[verus_spec(ret =>
    requires
        // enforced by `try_get_arg_t`, otherwise it panics
        crate::trusted::spec_any_get::<T>(*value) is Some,
    ensures
        crate::trusted::spec_any_get::<T>(*value) == Some(*ret),
)]
fn unwrap_downcast_ref<T: Any + Clone + Send + Sync + 'static>(value: &AnyValue) -> &T {
    value.downcast_ref().expect(INTERNAL_ERROR_MSG)
}

#[track_caller]
#[verus_verify]
#[verus_spec(ret =>
    requires
        // enforced by `try_get_arg_t`, otherwise it panics
        crate::trusted::spec_any_get::<T>(value) is Some,
    ensures
        // the value, or a clone of it if it is shared
        crate::trusted::spec_any_get::<T>(value) == Some(ret) || vstd::pervasive::cloned(crate::trusted::spec_any_get::<T>(value)->0, ret),
)]
fn unwrap_downcast_into<T: Any + Clone + Send + Sync + 'static>(value: AnyValue) -> T {
    value.downcast_into().expect(INTERNAL_ERROR_MSG)
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::ArgAction;

    #[test]
    fn check_auto_traits() {
        static_assertions::assert_impl_all!(ArgMatches: Send, Sync, Unpin);
    }

    #[test]
    fn test_default_raw_values() {
        let mut values: RawValues<'_> = Default::default();
        assert_eq!(values.next(), None);
    }

    #[test]
    fn test_default_indices() {
        let mut indices: Indices<'_> = Indices::default();
        assert_eq!(indices.next(), None);
    }

    #[test]
    fn test_default_indices_with_shorter_lifetime() {
        let matches = ArgMatches::default();
        let mut indices = matches.indices_of("").unwrap_or_default();
        assert_eq!(indices.next(), None);
    }

    #[test]
    fn values_exact_size() {
        let l = crate::Command::new("test")
            .arg(
                crate::Arg::new("POTATO")
                    .action(ArgAction::Set)
                    .num_args(1..)
                    .required(true),
            )
            .try_get_matches_from(["test", "one"])
            .unwrap()
            .get_many::<String>("POTATO")
            .expect("present")
            .count();
        assert_eq!(l, 1);
    }

    #[test]
    fn os_values_exact_size() {
        let l = crate::Command::new("test")
            .arg(
                crate::Arg::new("POTATO")
                    .action(ArgAction::Set)
                    .num_args(1..)
                    .value_parser(crate::builder::ValueParser::os_string())
                    .required(true),
            )
            .try_get_matches_from(["test", "one"])
            .unwrap()
            .get_many::<OsString>("POTATO")
            .expect("present")
            .count();
        assert_eq!(l, 1);
    }

    #[test]
    fn indices_exact_size() {
        let l = crate::Command::new("test")
            .arg(
                crate::Arg::new("POTATO")
                    .action(ArgAction::Set)
                    .num_args(1..)
                    .required(true),
            )
            .try_get_matches_from(["test", "one"])
            .unwrap()
            .indices_of("POTATO")
            .expect("present")
            .len();
        assert_eq!(l, 1);
    }

    #[test]
    fn rev_iter() {
        let mut matches = crate::Command::new("myprog")
            .arg(crate::Arg::new("a").short('a').action(ArgAction::Append))
            .arg(crate::Arg::new("b").short('b').action(ArgAction::Append))
            .try_get_matches_from(vec!["myprog", "-a1", "-b1", "-b3"])
            .unwrap();

        let a_index = matches
            .indices_of("a")
            .expect("missing aopt indices")
            .collect::<Vec<_>>();
        dbg!(&a_index);
        let a_value = matches
            .remove_many::<String>("a")
            .expect("missing aopt values");
        dbg!(&a_value);
        let a = a_index.into_iter().zip(a_value).rev().collect::<Vec<_>>();
        dbg!(a);

        let b_index = matches
            .indices_of("b")
            .expect("missing aopt indices")
            .collect::<Vec<_>>();
        dbg!(&b_index);
        let b_value = matches
            .remove_many::<String>("b")
            .expect("missing aopt values");
        dbg!(&b_value);
        let b = b_index.into_iter().zip(b_value).rev().collect::<Vec<_>>();
        dbg!(b);
    }

    #[test]
    fn delete_id_without_returning() {
        let mut matches = crate::Command::new("myprog")
            .arg(crate::Arg::new("a").short('a').action(ArgAction::Append))
            .arg(crate::Arg::new("b").short('b').action(ArgAction::Append))
            .arg(crate::Arg::new("c").short('c').action(ArgAction::Append))
            .try_get_matches_from(vec!["myprog", "-b1", "-a1", "-b2"])
            .unwrap();
        let matches_ids_count = matches.ids().count();
        assert_eq!(matches_ids_count, 2);

        let _ = matches
            .try_clear_id("d")
            .expect_err("should fail due to there is no arg 'd'");

        let c_was_presented = matches
            .try_clear_id("c")
            .expect("doesn't fail because there is no matches for 'c' argument");
        assert!(!c_was_presented);
        let matches_ids_count = matches.ids().count();
        assert_eq!(matches_ids_count, 2);

        let b_was_presented = matches.try_clear_id("b").unwrap();
        assert!(b_was_presented);
        let matches_ids_count = matches.ids().count();
        assert_eq!(matches_ids_count, 1);

        let a_was_presented = matches.try_clear_id("a").unwrap();
        assert!(a_was_presented);
        let matches_ids_count = matches.ids().count();
        assert_eq!(matches_ids_count, 0);
    }
}
