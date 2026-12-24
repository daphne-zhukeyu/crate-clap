// Std
use std::ffi::OsString;
use std::mem;
use std::ops::Deref;

// Internal
use crate::INTERNAL_ERROR_MSG;
use crate::builder::{Arg, ArgPredicate, Command};
use crate::parser::Identifier;
use crate::parser::PendingArg;
use crate::parser::{ArgMatches, MatchedArg, SubCommand, ValueSource};
use crate::util::AnyValue;
use crate::util::FlatMap;
use crate::util::Id;
use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use crate::builder::CommandSetting;

verus! {

#[derive(Debug, Default)]
pub(crate) struct ArgMatcher {
    matches: ArgMatches,
    pending: Option<PendingArg>,
}

/// Ghost view of `ArgMatcher`: the matches built so far and the argument whose values are pending.
#[cfg(verus_keep_ghost)]
pub(crate) ghost struct ArgMatcherView {
    pub(crate) matches: ArgMatches,
    pub(crate) pending: Option<PendingArg>,
}

#[cfg(verus_keep_ghost)]
impl View for ArgMatcher {
    type V = ArgMatcherView;

    closed spec fn view(&self) -> ArgMatcherView {
        ArgMatcherView { matches: self.matches, pending: self.pending }
    }
}

} // verus!

verus! {

impl ArgMatcher {
    // Not verified (pass B; external_body + ensures, trusted): builds the known ids from the command with iterator chains (debug builds).
    #[verifier::external_body]
    pub(crate) fn new(_cmd: &Command) -> (r: Self)
        ensures
            // no arguments matched yet, nothing pending, no subcommand
            r@.pending is None,
            r@.matches.spec_subcommand() is None,
            forall|id: Seq<char>| !#[trigger] r@.matches.spec_present(id),
    {
        Self {
            matches: ArgMatches {
                #[cfg(debug_assertions)]
                valid_args: {
                    let args = _cmd.get_arguments().map(|a| a.get_id().clone());
                    let groups = _cmd.get_groups().map(|g| g.get_id().clone());
                    args.chain(groups).collect()
                },
                #[cfg(debug_assertions)]
                valid_subcommands: _cmd
                    .get_subcommands()
                    .map(|sc| sc.get_name_str().clone())
                    .collect(),
                ..Default::default()
            },
            pending: None,
        }
    }

    pub(crate) fn into_inner(self) -> (r: ArgMatches)
        ensures
            r == self@.matches,
    {
        assert(false);
        self.matches
    }

    // Not verified (pass B; external_body + ensures, trusted): copies global arguments down the subcommand chain (`FlatMap`, `mem::take`/`swap`).
    #[verifier::external_body]
    pub(crate) fn propagate_globals(&mut self, global_arg_vec: &[Id])
        ensures
            final(self)@.pending == old(self)@.pending,
    {
        debug!("ArgMatcher::get_global_values: global_arg_vec={global_arg_vec:?}");
        let mut vals_map = FlatMap::new();
        self.fill_in_global_values(global_arg_vec, &mut vals_map);
    }

    // Not verified (pass B; external_body + ensures, trusted): recursion over the subcommand chain with `mem::take`/`swap`.
    #[verifier::external_body]
    fn fill_in_global_values(
        &mut self,
        global_arg_vec: &[Id],
        vals_map: &mut FlatMap<Id, MatchedArg>,
    )
        ensures
            final(self)@.pending == old(self)@.pending,
    {
        for global_arg in global_arg_vec {
            if let Some(ma) = self.get(global_arg) {
                // We have to check if the parent's global arg wasn't used but still exists
                // such as from a default value.
                //
                // For example, `myprog subcommand --global-arg=value` where `--global-arg` defines
                // a default value of `other` myprog would have an existing MatchedArg for
                // `--global-arg` where the value is `other`
                let to_update = if let Some(parent_ma) = vals_map.get(global_arg) {
                    if parent_ma.source() > ma.source() {
                        parent_ma
                    } else {
                        ma
                    }
                } else {
                    ma
                }
                .clone();
                vals_map.insert(global_arg.clone(), to_update);
            }
        }
        if let Some(ref mut sc) = self.matches.subcommand {
            let mut am = Self {
                matches: mem::take(&mut sc.matches),
                pending: None,
            };
            am.fill_in_global_values(global_arg_vec, vals_map);
            mem::swap(&mut am.matches, &mut sc.matches);
        }

        for (name, matched_arg) in vals_map.iter_mut() {
            self.matches.args.insert(name.clone(), matched_arg.clone());
        }
    }

    // Not verified (pass B; external_body + ensures, trusted): closures, `Entry`, `mem::take`/`swap` and `debug!` logging.
    #[verifier::external_body]
    pub(crate) fn get(&self, arg: &Id) -> (r: Option<&MatchedArg>)
        ensures
            r is Some <==> self@.matches.spec_present(arg@),
    {
        self.matches.args.get(arg)
    }

    // Not verified (pass B; external_body + ensures, trusted): closures, `Entry`, `mem::take`/`swap` and `debug!` logging.
    #[verifier::external_body]
    pub(crate) fn get_mut(&mut self, arg: &Id) -> (r: Option<&mut MatchedArg>)
        ensures
            r is Some <==> old(self)@.matches.spec_present(arg@),
    {
        self.matches.args.get_mut(arg)
    }

    // Not verified (pass B; external_body + ensures, trusted): closures, `Entry`, `mem::take`/`swap` and `debug!` logging.
    #[verifier::external_body]
    pub(crate) fn remove(&mut self, arg: &Id) -> (r: bool)
        ensures
            r == old(self)@.matches.spec_present(arg@),
            final(self)@.pending == old(self)@.pending,
    {
        self.matches.args.remove(arg).is_some()
    }

    // Not verified (pass B; external_body + ensures, trusted): closures, `Entry`, `mem::take`/`swap` and `debug!` logging.
    #[verifier::external_body]
    pub(crate) fn contains(&self, arg: &Id) -> (r: bool)
        ensures
            r == self@.matches.spec_present(arg@),
    {
        self.matches.args.contains_key(arg)
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): returns an iterator (D13).
    #[verifier::external_body]
    pub(crate) fn arg_ids(&self) -> std::slice::Iter<'_, Id> {
        self.matches.args.keys()
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): returns an iterator (D13).
    #[verifier::external_body]
    pub(crate) fn args(&self) -> crate::util::flat_map::Iter<'_, Id, MatchedArg> {
        self.matches.args.iter()
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): returns a `FlatMap` entry (mutable borrow into the map).
    #[verifier::external_body]
    pub(crate) fn entry(&mut self, arg: Id) -> crate::util::Entry<'_, Id, MatchedArg> {
        self.matches.args.entry(arg)
    }

    // Not verified (pass B; external_body + ensures, trusted): closures, `Entry`, `mem::take`/`swap` and `debug!` logging.
    #[verifier::external_body]
    pub(crate) fn subcommand(&mut self, sc: SubCommand)
        ensures
            final(self)@.pending == old(self)@.pending,
            final(self)@.matches.spec_subcommand() == Some((sc.name@, sc.matches)),
    {
        self.matches.subcommand = Some(Box::new(sc));
    }

    // Not verified (pass B; external_body + ensures, trusted): closures, `Entry`, `mem::take`/`swap` and `debug!` logging.
    #[verifier::external_body]
    pub(crate) fn subcommand_name(&self) -> (r: Option<&str>)
        ensures
            r is Some <==> self@.matches.spec_subcommand() is Some,
    {
        self.matches.subcommand_name()
    }

    // Not verified (pass B; external_body + ensures, trusted): closures, `Entry`, `mem::take`/`swap` and `debug!` logging.
    #[verifier::external_body]
    pub(crate) fn check_explicit(&self, arg: &Id, predicate: &ArgPredicate) -> (r: bool)
        ensures
            // an argument that was not matched is not explicit
            !self@.matches.spec_present(arg@) ==> !r,
    {
        self.get(arg)
            .map(|a| a.check_explicit(predicate))
            .unwrap_or_default()
    }

    // Not verified (pass B; external_body + ensures, trusted): `Entry::or_insert` and `debug_assert_eq!` on the value type.
    #[verifier::external_body]
    pub(crate) fn start_custom_arg(&mut self, arg: &Arg, source: ValueSource)
        ensures
            final(self)@.pending == old(self)@.pending,
            // the argument is now matched
            final(self)@.matches.spec_present(arg@.id@),
    {
        let id = arg.get_id().clone();
        debug!("ArgMatcher::start_custom_arg: id={id:?}, source={source:?}");
        let ma = self.entry(id).or_insert(MatchedArg::new_arg(arg));
        debug_assert_eq!(ma.type_id(), Some(arg.get_value_parser().type_id()));
        ma.set_source(source);
        ma.new_val_group();
    }

    // Not verified (pass B; external_body + ensures, trusted): `Entry::or_insert` and `debug_assert_eq!` on the value type.
    #[verifier::external_body]
    pub(crate) fn start_custom_group(&mut self, id: Id, source: ValueSource)
        ensures
            final(self)@.pending == old(self)@.pending,
            final(self)@.matches.spec_present(id@),
    {
        debug!("ArgMatcher::start_custom_arg: id={id:?}, source={source:?}");
        let ma = self.entry(id).or_insert(MatchedArg::new_group());
        debug_assert_eq!(ma.type_id(), None);
        ma.set_source(source);
        ma.new_val_group();
    }

    // Not verified (pass B; external_body + ensures, trusted): `Entry::or_insert` and `debug_assert_eq!` on the value type.
    #[verifier::external_body]
    pub(crate) fn start_occurrence_of_external(&mut self, cmd: &Command)
        requires
            // `expect`: the command allows external subcommands
            cmd@.is_set(CommandSetting::AllowExternalSubcommands),
        ensures
            final(self)@.pending == old(self)@.pending,
            final(self)@.matches.spec_present(""@),
    {
        let id = Id::from_static_ref(Id::EXTERNAL);
        debug!("ArgMatcher::start_occurrence_of_external: id={id:?}");
        let ma = self.entry(id).or_insert(MatchedArg::new_external(cmd));
        debug_assert_eq!(
            ma.type_id(),
            Some(
                cmd.get_external_subcommand_value_parser()
                    .expect(INTERNAL_ERROR_MSG)
                    .type_id()
            )
        );
        ma.set_source(ValueSource::CommandLine);
        ma.new_val_group();
    }

    // Not verified (pass B; external_body + ensures, trusted): `get_mut` + `expect`, then `MatchedArg::append_val`.
    #[verifier::external_body]
    pub(crate) fn add_val_to(&mut self, arg: &Id, val: AnyValue, raw_val: OsString)
        requires
            // `expect`: the argument was started (`start_custom_arg`), so it has a group of values
            old(self)@.matches.spec_present(arg@),
            old(self)@.matches.spec_values(arg@).len() > 0,
            old(self)@.matches.spec_raw_values(arg@).len() > 0,
        ensures
            final(self)@.pending == old(self)@.pending,
            final(self)@.matches.spec_present(arg@),
    {
        let ma = self.get_mut(arg).expect(INTERNAL_ERROR_MSG);
        ma.append_val(val, raw_val);
    }

    // Not verified (pass B; external_body + ensures, trusted): `get_mut` + `expect`, then `MatchedArg::push_index`.
    #[verifier::external_body]
    pub(crate) fn add_index_to(&mut self, arg: &Id, idx: usize)
        requires
            old(self)@.matches.spec_present(arg@),
        ensures
            final(self)@.pending == old(self)@.pending,
            final(self)@.matches.spec_indices(arg@) == old(self)@.matches.spec_indices(arg@).push(idx),
    {
        let ma = self.get_mut(arg).expect(INTERNAL_ERROR_MSG);
        ma.push_index(idx);
    }

    // Not verified (pass B; external_body + ensures, trusted): closures, `Entry`, `mem::take`/`swap` and `debug!` logging.
    #[verifier::external_body]
    pub(crate) fn needs_more_vals(&self, o: &Arg) -> (r: bool)
        requires
            // `expect`: the number of values is set by `Arg::_build`
            o@.num_vals is Some,
        ensures
            // one more value fits in the argument's number of values, given the values pending for it
            r <==> (match self@.pending { Some(p) => if p.id@ == o@.id@ { p.raw_vals@.len() } else { 0 }, None => 0 }) + 1 <= o@.num_vals.unwrap()@.end,
    {
        let num_pending = self
            .pending
            .as_ref()
            .and_then(|p| (p.id == *o.get_id()).then_some(p.raw_vals.len()))
            .unwrap_or(0);
        debug!(
            "ArgMatcher::needs_more_vals: o={}, pending={}",
            o.get_id(),
            num_pending
        );
        let expected = o.get_num_args().expect(INTERNAL_ERROR_MSG);
        debug!("ArgMatcher::needs_more_vals: expected={expected}, actual={num_pending}");
        expected.accepts_more(num_pending)
    }

    // Not verified (pass B; external_body + ensures, trusted): closures, `Entry`, `mem::take`/`swap` and `debug!` logging.
    #[verifier::external_body]
    pub(crate) fn pending_arg_id(&self) -> (r: Option<&Id>)
        ensures
            r is Some <==> self@.pending is Some,
            r matches Some(i) ==> self@.pending matches Some(p) && *i == p.id,
    {
        self.pending.as_ref().map(|p| &p.id)
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): returns `&mut` into the pending argument (`get_or_insert_with` with a closure).
    #[verifier::external_body]
    pub(crate) fn pending_values_mut(
        &mut self,
        id: &Id,
        ident: Option<Identifier>,
        trailing_values: bool,
    ) -> &mut Vec<OsString> {
        let pending = self.pending.get_or_insert_with(|| PendingArg {
            id: id.clone(),
            ident,
            raw_vals: Default::default(),
            trailing_idx: None,
        });
        debug_assert_eq!(pending.id, *id, "{INTERNAL_ERROR_MSG}");
        if ident.is_some() {
            debug_assert_eq!(pending.ident, ident, "{INTERNAL_ERROR_MSG}");
        }
        if trailing_values {
            pending.trailing_idx.get_or_insert(pending.raw_vals.len());
        }
        &mut pending.raw_vals
    }

    // Not verified (pass B; external_body + ensures, trusted): `Option::get_or_insert` through `&mut` pattern binding.
    #[verifier::external_body]
    pub(crate) fn start_trailing(&mut self)
        ensures
            final(self)@.matches == old(self)@.matches,
            final(self)@.pending is Some <==> old(self)@.pending is Some,
    {
        if let Some(pending) = &mut self.pending {
            // Allow asserting its started on subsequent calls
            pending.trailing_idx.get_or_insert(pending.raw_vals.len());
        }
    }

    // Not verified (pass B; external_body + ensures, trusted): closures, `Entry`, `mem::take`/`swap` and `debug!` logging.
    #[verifier::external_body]
    pub(crate) fn take_pending(&mut self) -> (r: Option<PendingArg>)
        ensures
            r == old(self)@.pending,
            final(self)@.pending is None,
            final(self)@.matches == old(self)@.matches,
    {
        self.pending.take()
    }
}

} // verus!

verus! {

impl Deref for ArgMatcher {
    type Target = ArgMatches;

    // Not verified (pass B; external_body, no ensures: claims nothing): trait impl: `Deref` to the inner matches (vstd gives `deref` no spec hook here).
    #[verifier::external_body]
    fn deref(&self) -> &Self::Target {
        &self.matches
    }
}

} // verus!

/// Client checks for the `ArgMatcher` specs.
/// Run with `RUSTFLAGS="--cfg verus_client_tests" cargo verus focus --no-default-features --features std`.
/// Expected: `client_examples` verifies; `client_must_fail` reports exactly one failed assertion.
#[cfg(all(verus_keep_ghost, verus_client_tests))]
mod verus_client_tests {
    use super::*;

    verus! {

    fn client_examples(cmd: &Command, arg: &Arg) {
        let mut m = ArgMatcher::new(cmd);
        assert(m@.pending is None);
        let p = m.take_pending();
        assert(p is None);
        let c = m.contains(arg.get_id());
        assert(!c);
        m.start_custom_arg(arg, ValueSource::DefaultValue);
        let c2 = m.contains(arg.get_id());
        assert(c2);
        assert(m@.pending is None);
    }

    fn client_must_fail(cmd: &Command) {
        let mut m = ArgMatcher::new(cmd);
        let p = m.take_pending();
        assert(p is Some);  // must fail: a new matcher has nothing pending
    }

    } // verus!
}
