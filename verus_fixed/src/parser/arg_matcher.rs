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
#[cfg(verus_keep_ghost)]
use crate::parser::matches::MatchedArgView;
#[cfg(verus_keep_ghost)]
use crate::util::flat_map::{spec_borrows_eq_to, spec_eq_to, spec_is_first};
use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::iter::IteratorSpec;

verus! {

broadcast use {ArgMatches::lemma_wf, ArgMatches::lemma_subcommand};

} // verus!

#[verus_verify(external_derive)]
#[derive(Debug, Default)]
pub(crate) struct ArgMatcher {
    matches: ArgMatches,
    pending: Option<PendingArg>,
}

verus! {

impl ArgMatcher {
    /// Spec: the matches collected so far.
    pub closed spec fn spec_matches(&self) -> ArgMatches {
        self.matches
    }

    /// Spec: the argument whose values are being collected.
    pub closed spec fn spec_pending(&self) -> Option<PendingArg> {
        self.pending
    }

    /// Spec: `after` is `before` with `m` recorded for `id`.
    pub open spec fn spec_recorded(before: ArgMatches, after: ArgMatches, id: Seq<char>, m: MatchedArgView) -> bool {
        &&& after.spec_wf()
        &&& after.spec_match(id) == Some(m)
        &&& forall|other: Seq<char>| other != id ==> #[trigger] after.spec_match(other) == before.spec_match(other)
        &&& after.spec_subcommand() == before.spec_subcommand()
    }

    /// Replacing the value of `id` in `args` records it. (Stated for every later state: the one
    /// a borrow ends with cannot be named while it lasts.)
    pub(crate) proof fn lemma_recorded(before: ArgMatches, id: Seq<char>, p: spec_fn(Id) -> bool, i: int)
        requires
            forall|k: Id| #[trigger] p(k) == (k.spec_as_str()@ == id),
            spec_is_first(before.args.spec_keys(), p, i),
            before.args.spec_wf(),
        ensures
            forall|after: ArgMatches, v: MatchedArg|
                after.args.spec_keys() == before.args.spec_keys()
                && after.args.spec_values() == before.args.spec_values().update(i, v)
                && after.spec_subcommand() == before.spec_subcommand()
                ==> #[trigger] ArgMatcher::spec_recorded(before, after, id, v.spec_view()),
    {
        assert forall|after: ArgMatches, v: MatchedArg|
            after.args.spec_keys() == before.args.spec_keys()
            && after.args.spec_values() == before.args.spec_values().update(i, v)
            && after.spec_subcommand() == before.spec_subcommand()
            implies #[trigger] ArgMatcher::spec_recorded(before, after, id, v.spec_view()) by {
            ArgMatches::lemma_updated(before, after, id, p, i, v);
        }
    }

    /// Spec: a new occurrence, from `source`, of what `before` recorded.
    pub open spec fn spec_new_occurrence(before: MatchedArgView, source: ValueSource) -> MatchedArgView {
        MatchedArgView {
            source: Some(match before.source {
                Some(s) if s.spec_rank() > source.spec_rank() => s,
                _ => source,
            }),
            vals: before.vals.push(Seq::empty()),
            raw_vals: before.raw_vals.push(Seq::empty()),
            ..before
        }
    }
}

} // verus!

#[verus_verify]
impl ArgMatcher {
    #[verus_spec(ret =>
        ensures
            // nothing matched yet, nothing pending, no subcommand
            ret.spec_pending() is None,
            ret.spec_matches().spec_wf(),
            ret.spec_matches().spec_subcommand() is None,
            forall|id: Seq<char>| #[trigger] ret.spec_matches().spec_match(id) is None,
            // the arguments, groups and subcommands of the command may be asked for
            forall|i: int| 0 <= i < _cmd@.args.len() ==>
                ret.spec_matches().spec_known((#[trigger] _cmd@.args[i])@.id.spec_as_str()@),
            forall|i: int| 0 <= i < _cmd@.groups.len() ==>
                ret.spec_matches().spec_known((#[trigger] _cmd@.groups[i])@.id.spec_as_str()@),
            forall|i: int| 0 <= i < _cmd@.subcommands.len() ==>
                ret.spec_matches().spec_known_subcommand((#[trigger] _cmd@.subcommands[i])@.name.spec_as_str()@),
    )]
    pub(crate) fn new(_cmd: &Command) -> Self {
        #[cfg(debug_assertions)]
        let valid_args = {
            // (loops that push instead of `args.chain(groups).collect()`: vstd does not specify `Chain`)
            let mut valid_args = Vec::new();
            #[cfg_attr(verus_keep_ghost, verus_spec(it =>
                invariant
                    IteratorSpec::obeys_prophetic_iter_laws(&it.iter),
                    IteratorSpec::obeys_prophetic_iter_laws(&it.snapshot@),
                    IteratorSpec::produces(&it.snapshot@).len() == IteratorSpec::remaining(&it.snapshot@).len(),
                    IteratorSpec::remaining(&it.snapshot@) == _cmd@.args.as_ref(),
                    valid_args@.len() == it.index@,
                    forall|j: int| 0 <= j < it.index@ ==> #[trigger] valid_args@[j] == _cmd@.args[j]@.id,
            ))]
            for a in _cmd.get_arguments() {
                proof! {
                    broadcast use Id::lemma_clone;
                    assert(*a == _cmd@.args[it.index@]);
                }
                valid_args.push(a.get_id().clone());
            }
            #[cfg_attr(verus_keep_ghost, verus_spec(it =>
                invariant
                    IteratorSpec::obeys_prophetic_iter_laws(&it.iter),
                    IteratorSpec::obeys_prophetic_iter_laws(&it.snapshot@),
                    IteratorSpec::produces(&it.snapshot@).len() == IteratorSpec::remaining(&it.snapshot@).len(),
                    IteratorSpec::remaining(&it.snapshot@) == _cmd@.groups.as_ref(),
                    valid_args@.len() == _cmd@.args.len() + it.index@,
                    forall|j: int| 0 <= j < _cmd@.args.len() ==> #[trigger] valid_args@[j] == _cmd@.args[j]@.id,
                    forall|j: int| 0 <= j < it.index@ ==> #[trigger] valid_args@[_cmd@.args.len() + j] == _cmd@.groups[j]@.id,
            ))]
            for g in _cmd.get_groups() {
                proof! {
                    broadcast use Id::lemma_clone;
                    assert(*g == _cmd@.groups[it.index@]);
                }
                valid_args.push(g.get_id().clone());
            }
            valid_args
        };
        #[cfg(debug_assertions)]
        let valid_subcommands = {
            let mut valid_subcommands = Vec::new();
            #[cfg_attr(verus_keep_ghost, verus_spec(it =>
                invariant
                    IteratorSpec::obeys_prophetic_iter_laws(&it.iter),
                    IteratorSpec::obeys_prophetic_iter_laws(&it.snapshot@),
                    IteratorSpec::produces(&it.snapshot@).len() == IteratorSpec::remaining(&it.snapshot@).len(),
                    IteratorSpec::remaining(&it.snapshot@) == _cmd@.subcommands.as_ref(),
                    valid_subcommands@.len() == it.index@,
                    forall|j: int| 0 <= j < it.index@ ==> #[trigger] valid_subcommands@[j] == _cmd@.subcommands[j]@.name,
            ))]
            for sc in _cmd.get_subcommands() {
                proof! {
                    broadcast use crate::builder::Str::lemma_clone;
                    assert(*sc == _cmd@.subcommands[it.index@]);
                }
                valid_subcommands.push(sc.get_name_str().clone());
            }
            valid_subcommands
        };
        let ret = Self {
            matches: ArgMatches {
                #[cfg(debug_assertions)]
                valid_args,
                #[cfg(debug_assertions)]
                valid_subcommands,
                args: Default::default(),
                subcommand: None,
            },
            pending: None,
        };
        proof! {
            ArgMatches::lemma_new(ret.matches);
            #[cfg(debug_assertions)]
            {
                ArgMatches::lemma_known(ret.matches);
                assert forall|i: int| 0 <= i < _cmd@.args.len() implies
                    ret.spec_matches().spec_known((#[trigger] _cmd@.args[i])@.id.spec_as_str()@) by {
                    assert(ret.matches.valid_args@[i] == _cmd@.args[i]@.id);
                }
                assert forall|i: int| 0 <= i < _cmd@.groups.len() implies
                    ret.spec_matches().spec_known((#[trigger] _cmd@.groups[i])@.id.spec_as_str()@) by {
                    assert(ret.matches.valid_args@[_cmd@.args.len() + i] == _cmd@.groups[i]@.id);
                }
                assert forall|i: int| 0 <= i < _cmd@.subcommands.len() implies
                    ret.spec_matches().spec_known_subcommand((#[trigger] _cmd@.subcommands[i])@.name.spec_as_str()@) by {
                    assert(ret.matches.valid_subcommands@[i] == _cmd@.subcommands[i]@.name);
                }
            }
        }
        ret
    }
}

#[verus_verify]
impl ArgMatcher {
    #[verus_spec(ret => ensures ret == self.spec_matches())]
    pub(crate) fn into_inner(self) -> ArgMatches {
        self.matches
    }
}

// Not verified: a recursion over the subcommands, whose loop goes over `FlatMap`'s own mutable
// iterator (vstd describes, and Verus proves terminating, only iterators that follow its laws).
impl ArgMatcher {
    pub(crate) fn propagate_globals(&mut self, global_arg_vec: &[Id]) {
        debug!("ArgMatcher::get_global_values: global_arg_vec={global_arg_vec:?}");
        let mut vals_map = FlatMap::new();
        self.fill_in_global_values(global_arg_vec, &mut vals_map);
    }

    fn fill_in_global_values(
        &mut self,
        global_arg_vec: &[Id],
        vals_map: &mut FlatMap<Id, MatchedArg>,
    ) {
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
}

#[verus_verify]
impl ArgMatcher {
    #[verus_spec(ret =>
        requires
            self.spec_matches().spec_wf(),
        ensures
            match ret {
                Some(m) => self.spec_matches().spec_match(arg.spec_as_str()@) == Some(m.spec_view()),
                None => self.spec_matches().spec_match(arg.spec_as_str()@) is None,
            },
    )]
    pub(crate) fn get(&self, arg: &Id) -> Option<&MatchedArg> {
        let ret = self.matches.args.get(arg);
        proof! {
            let p = spec_borrows_eq_to::<Id, Id>(arg);
            if ret is Some {
                let i = choose|i: int| #[trigger] spec_is_first(self.matches.args.spec_keys(), p, i)
                    && *ret.unwrap() == self.matches.args.spec_values()[i];
                self.matches.lemma_found(arg.spec_as_str()@, p, i);
            } else {
                self.matches.lemma_not_found(arg.spec_as_str()@, p);
            }
        }
        ret
    }

    #[verus_spec(ret =>
        requires
            old(self).spec_matches().spec_wf(),
        ensures
            final(self).spec_pending() == old(self).spec_pending(),
            match ret {
                Some(m) => {
                    &&& old(self).spec_matches().spec_match(arg.spec_as_str()@) == Some((*m).spec_view())
                    &&& ArgMatcher::spec_recorded(
                        old(self).spec_matches(),
                        final(self).spec_matches(),
                        arg.spec_as_str()@,
                        (*final(m)).spec_view(),
                    )
                },
                None => {
                    &&& old(self).spec_matches().spec_match(arg.spec_as_str()@) is None
                    &&& *final(self) == *old(self)
                },
            },
    )]
    pub(crate) fn get_mut(&mut self, arg: &Id) -> Option<&mut MatchedArg> {
        let ret = self.matches.args.get_mut(arg);
        proof! {
            let p = spec_borrows_eq_to::<Id, Id>(arg);
            let before = old(self).matches;
            if ret is Some {
                let i = choose|i: int| #[trigger] spec_is_first(before.args.spec_keys(), p, i)
                    && *ret.unwrap() == before.args.spec_values()[i];
                before.lemma_found(arg.spec_as_str()@, p, i);
                ArgMatcher::lemma_recorded(before, arg.spec_as_str()@, p, i);
            } else {
                before.lemma_not_found(arg.spec_as_str()@, p);
            }
        }
        ret
    }

    #[verus_spec(ret =>
        requires
            old(self).spec_matches().spec_wf(),
        ensures
            ret == old(self).spec_matches().spec_present(arg.spec_as_str()@),
            final(self).spec_matches().spec_wf(),
            final(self).spec_matches().spec_subcommand() == old(self).spec_matches().spec_subcommand(),
            final(self).spec_pending() == old(self).spec_pending(),
    )]
    pub(crate) fn remove(&mut self, arg: &Id) -> bool {
        let removed = self.matches.args.remove(arg);
        proof! {
            let p = spec_borrows_eq_to::<Id, Id>(arg);
            if removed is Some {
                let i = choose|i: int| #[trigger] spec_is_first(old(self).matches.args.spec_keys(), p, i);
                old(self).matches.lemma_found(arg.spec_as_str()@, p, i);
            } else {
                old(self).matches.lemma_not_found(arg.spec_as_str()@, p);
            }
        }
        removed.is_some()
    }

    #[verus_spec(ret => ensures ret == self.spec_matches().spec_present(arg.spec_as_str()@))]
    pub(crate) fn contains(&self, arg: &Id) -> bool {
        let ret = self.matches.args.contains_key(arg);
        proof! {
            self.matches.lemma_contains(arg.spec_as_str()@, spec_borrows_eq_to::<Id, Id>(arg));
        }
        ret
    }
}

// Not verified: they return iterators (`FlatMap`'s own has no contract).
impl ArgMatcher {
    pub(crate) fn arg_ids(&self) -> std::slice::Iter<'_, Id> {
        self.matches.args.keys()
    }

    pub(crate) fn args(&self) -> crate::util::flat_map::Iter<'_, Id, MatchedArg> {
        self.matches.args.iter()
    }
}

#[verus_verify]
impl ArgMatcher {
    #[verus_spec(ret =>
        requires
            old(self).spec_matches().spec_wf(),
        ensures
            final(self).spec_pending() == old(self).spec_pending(),
            final(self).spec_matches() == (ArgMatches { args: ret.spec_final(), ..old(self).spec_matches() }),
            ret.spec_map() == old(self).spec_matches().args,
            ret.spec_for(arg),
    )]
    pub(crate) fn entry(&mut self, arg: Id) -> crate::util::Entry<'_, Id, MatchedArg> {
        self.matches.args.entry(arg)
    }
}

#[verus_verify]
impl ArgMatcher {
    #[verus_spec(
        ensures
            final(self).spec_pending() == old(self).spec_pending(),
            final(self).spec_matches().spec_subcommand() == Some((sc.name@, sc.matches)),
            final(self).spec_matches().spec_wf() == old(self).spec_matches().spec_wf(),
            forall|id: Seq<char>| #[trigger] final(self).spec_matches().spec_match(id)
                == old(self).spec_matches().spec_match(id),
    )]
    pub(crate) fn subcommand(&mut self, sc: SubCommand) {
        self.matches.subcommand = Some(Box::new(sc));
        proof! {
            ArgMatches::lemma_same_args(self.matches, old(self).matches);
        }
    }

    #[verus_spec(ret =>
        ensures
            match ret {
                Some(name) => self.spec_matches().spec_subcommand() matches Some((n, _)) && name@ == n,
                None => self.spec_matches().spec_subcommand() is None,
            },
    )]
    pub(crate) fn subcommand_name(&self) -> Option<&str> {
        self.matches.subcommand_name()
    }
}

#[verus_verify]
impl ArgMatcher {
    #[verus_spec(ret =>
        requires
            self.spec_matches().spec_wf(),
        ensures
            match self.spec_matches().spec_match(arg.spec_as_str()@) {
                None => !ret,
                Some(m) => {
                    &&& ret ==> MatchedArg::spec_explicit(m)
                    &&& MatchedArg::spec_explicit(m) ==> match predicate {
                        ArgPredicate::IsPresent => ret,
                        ArgPredicate::Equals(val) => m.ignore_case
                            || ret == MatchedArg::spec_has_raw(m, crate::trusted::spec_os_str_new::<crate::builder::OsStr>(val)),
                    }
                },
            },
    )]
    pub(crate) fn check_explicit(&self, arg: &Id, predicate: &ArgPredicate) -> bool {
        self.get(arg)
            .map(verus_exec_expr! {
                |a: &MatchedArg| -> (r: bool)
                    ensures
                        r ==> MatchedArg::spec_explicit(a.spec_view()),
                        MatchedArg::spec_explicit(a.spec_view()) ==> match predicate {
                            ArgPredicate::IsPresent => r,
                            ArgPredicate::Equals(val) => a.spec_view().ignore_case
                                || r == MatchedArg::spec_has_raw(a.spec_view(), crate::trusted::spec_os_str_new::<crate::builder::OsStr>(val)),
                        }
                { a.check_explicit(predicate) }
            })
            .unwrap_or_default()
    }
}

// Not verified (see VERIFICATION.md): debug builds compare the `ValueParser::type_id()`s of two
// calls, which come from a trait object and have no contract.
impl ArgMatcher {
    pub(crate) fn start_custom_arg(&mut self, arg: &Arg, source: ValueSource) {
        let id = arg.get_id().clone();
        debug!("ArgMatcher::start_custom_arg: id={id:?}, source={source:?}");
        let ma = self.entry(id).or_insert(MatchedArg::new_arg(arg));
        debug_assert_eq!(ma.type_id(), Some(arg.get_value_parser().type_id()));
        ma.set_source(source);
        ma.new_val_group();
    }
}

#[verus_verify]
impl ArgMatcher {
    #[verus_spec(
        requires
            old(self).spec_matches().spec_wf(),
            // debug builds check that `id` was not started as an argument
            old(self).spec_matches().spec_match(id.spec_as_str()@) matches Some(m) ==> m.type_id is None,
        ensures
            final(self).spec_pending() == old(self).spec_pending(),
            ArgMatcher::spec_recorded(
                old(self).spec_matches(),
                final(self).spec_matches(),
                id.spec_as_str()@,
                ArgMatcher::spec_new_occurrence(
                    match old(self).spec_matches().spec_match(id.spec_as_str()@) {
                        Some(m) => m,
                        None => MatchedArg::spec_empty(None, false),
                    },
                    source,
                ),
            ),
    )]
    pub(crate) fn start_custom_group(&mut self, id: Id, source: ValueSource) {
        debug!("ArgMatcher::start_custom_arg: id={id:?}, source={source:?}");
        proof_decl! {
            let ghost before = self.matches;
            let ghost key = id;
        }
        let entry = self.entry(id);
        proof! {
            before.lemma_entry(key, entry);
        }
        proof_decl! {
            let ghost e = entry;
        }
        let ma = entry.or_insert(MatchedArg::new_group());
        debug_assert_eq!(ma.type_id(), None);
        ma.set_source(source);
        ma.new_val_group();
        proof! {
            match e {
                crate::util::Entry::Occupied(o) => {
                    let i = o.spec_index();
                    ArgMatches::lemma_updated(
                        before, self.matches, key.spec_as_str()@, spec_eq_to(key), i, self.matches.args.spec_values()[i],
                    );
                },
                crate::util::Entry::Vacant(v) => {
                    ArgMatches::lemma_pushed(before, self.matches, key, self.matches.args.spec_values().last());
                },
            }
        }
    }
}

// Not verified: as `start_custom_arg`.
impl ArgMatcher {
    pub(crate) fn start_occurrence_of_external(&mut self, cmd: &Command) {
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
}

#[verus_verify]
impl ArgMatcher {
    #[verus_spec(
        requires
            old(self).spec_matches().spec_wf(),
            // `expect`: the argument was started, so it has a group for the value
            old(self).spec_matches().spec_match(arg.spec_as_str()@) matches Some(m)
                && m.vals.len() > 0 && m.raw_vals.len() > 0,
        ensures
            final(self).spec_pending() == old(self).spec_pending(),
            ({
                let m = old(self).spec_matches().spec_match(arg.spec_as_str()@).unwrap();
                ArgMatcher::spec_recorded(
                    old(self).spec_matches(),
                    final(self).spec_matches(),
                    arg.spec_as_str()@,
                    MatchedArgView {
                        vals: m.vals.update(m.vals.len() - 1, m.vals.last().push(val)),
                        raw_vals: m.raw_vals.update(m.raw_vals.len() - 1, m.raw_vals.last().push(raw_val)),
                        ..m
                    },
                )
            }),
    )]
    pub(crate) fn add_val_to(&mut self, arg: &Id, val: AnyValue, raw_val: OsString) {
        let ma = self.get_mut(arg).expect(INTERNAL_ERROR_MSG);
        ma.append_val(val, raw_val);
    }

    #[verus_spec(
        requires
            old(self).spec_matches().spec_wf(),
            // `expect`: the argument was started
            old(self).spec_matches().spec_match(arg.spec_as_str()@) is Some,
        ensures
            final(self).spec_pending() == old(self).spec_pending(),
            ({
                let m = old(self).spec_matches().spec_match(arg.spec_as_str()@).unwrap();
                ArgMatcher::spec_recorded(
                    old(self).spec_matches(),
                    final(self).spec_matches(),
                    arg.spec_as_str()@,
                    MatchedArgView { indices: m.indices.push(idx), ..m },
                )
            }),
    )]
    pub(crate) fn add_index_to(&mut self, arg: &Id, idx: usize) {
        let ma = self.get_mut(arg).expect(INTERNAL_ERROR_MSG);
        ma.push_index(idx);
    }

    #[verus_spec(ret =>
        requires
            // `expect`: the number of values is set when the argument is built
            o@.num_vals is Some,
        ensures
            ret == ((match self.spec_pending() {
                Some(p) if p.id.spec_as_str()@ == o@.id.spec_as_str()@ => p.raw_vals@.len(),
                _ => 0,
            }) < o@.num_vals.unwrap().spec_max()),
    )]
    pub(crate) fn needs_more_vals(&self, o: &Arg) -> bool {
        let num_pending = self
            .pending
            .as_ref()
            .and_then(verus_exec_expr! {
                |p: &PendingArg| -> (r: Option<usize>)
                    ensures r == if p.id.spec_as_str()@ == o@.id.spec_as_str()@ { Some(p.raw_vals.len()) } else { None }
                { (p.id == *o.get_id()).then_some(p.raw_vals.len()) }
            })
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

    #[verus_spec(ret =>
        ensures
            match ret {
                Some(id) => self.spec_pending() matches Some(p) && *id == p.id,
                None => self.spec_pending() is None,
            },
    )]
    pub(crate) fn pending_arg_id(&self) -> Option<&Id> {
        self.pending.as_ref().map(verus_exec_expr! { |p: &PendingArg| -> (r: &Id) ensures *r == p.id { &p.id } })
    }
}

// Not verified: `Option::get_or_insert_with` has no contract for the borrow it returns.
impl ArgMatcher {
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
}

#[verus_verify]
impl ArgMatcher {
    #[verus_spec(
        ensures
            final(self).spec_matches() == old(self).spec_matches(),
            final(self).spec_pending() == match old(self).spec_pending() {
                Some(p) if p.trailing_idx is None => Some(PendingArg {
                    trailing_idx: Some(p.raw_vals@.len() as usize),
                    ..p
                }),
                p => p,
            },
    )]
    pub(crate) fn start_trailing(&mut self) {
        if let Some(pending) = &mut self.pending {
            // Allow asserting its started on subsequent calls
            pending.trailing_idx.get_or_insert(pending.raw_vals.len());
        }
    }

    #[verus_spec(ret =>
        ensures
            ret == old(self).spec_pending(),
            final(self).spec_pending() is None,
            final(self).spec_matches() == old(self).spec_matches(),
    )]
    pub(crate) fn take_pending(&mut self) -> Option<PendingArg> {
        self.pending.take()
    }
}

impl Deref for ArgMatcher {
    type Target = ArgMatches;

    fn deref(&self) -> &Self::Target {
        &self.matches
    }
}
