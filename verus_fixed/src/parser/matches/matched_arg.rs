// Std
use std::{
    ffi::{OsStr, OsString},
    iter::{Cloned, Flatten},
    slice::Iter,
};

use crate::INTERNAL_ERROR_MSG;
use crate::builder::ArgPredicate;
use crate::parser::ValueSource;
use crate::util::AnyValue;
use crate::util::AnyValueId;
use crate::util::eq_ignore_case;
use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::iter::IteratorSpec;

#[verus_verify(external_derive(Clone), external_derive(Debug))]
#[derive(Debug, Clone)]
pub(crate) struct MatchedArg {
    source: Option<ValueSource>,
    indices: Vec<usize>,
    type_id: Option<AnyValueId>,
    vals: Vec<Vec<AnyValue>>,
    raw_vals: Vec<Vec<OsString>>,
    ignore_case: bool,
}

verus! {

/// Spec (Verus only): the state of a [`MatchedArg`]: its fields, with the `Vec`s as sequences.
/// `vals` and `raw_vals` are grouped by occurrence.
#[cfg(verus_keep_ghost)]
#[allow(unreachable_pub, private_interfaces)]
pub ghost struct MatchedArgView {
    pub source: Option<ValueSource>,
    pub indices: Seq<usize>,
    pub type_id: Option<AnyValueId>,
    pub vals: Seq<Seq<AnyValue>>,
    pub raw_vals: Seq<Seq<OsString>>,
    pub ignore_case: bool,
}

impl MatchedArg {
    /// Spec: the view of this `MatchedArg`.
    pub closed spec fn spec_view(&self) -> MatchedArgView {
        MatchedArgView {
            source: self.source,
            indices: self.indices@,
            type_id: self.type_id,
            vals: self.vals@.map_values(|v: Vec<AnyValue>| v@),
            raw_vals: self.raw_vals@.map_values(|v: Vec<OsString>| v@),
            ignore_case: self.ignore_case,
        }
    }

    /// Spec: no values, indices or source, for an argument (`Some` type) or a group (`None`).
    pub open spec fn spec_empty(type_id: Option<AnyValueId>, ignore_case: bool) -> MatchedArgView {
        MatchedArgView {
            source: None,
            indices: Seq::empty(),
            type_id,
            vals: Seq::empty(),
            raw_vals: Seq::empty(),
            ignore_case,
        }
    }
}

impl MatchedArg {
    /// Spec: `value` is the first value: no earlier group has one.
    #[allow(private_interfaces)]
    pub open spec fn spec_is_first_value(m: MatchedArgView, value: AnyValue) -> bool {
        m.vals.flatten().len() > 0 && value == m.vals.flatten()[0]
    }

    /// Spec: typed access as `T` is accepted: the type recorded for the argument is `T`, or none is
    /// (a group) and all values are `T`s.
    #[allow(private_interfaces)]
    pub open spec fn spec_type_ok<T>(m: MatchedArgView) -> bool {
        match m.type_id {
            Some(t) => t == crate::trusted::spec_type_of::<T>(),
            None => MatchedArg::spec_vals_are(m, crate::trusted::spec_type_of::<T>()),
        }
    }

    /// Spec: given explicitly (or without a record of how), not only by a default value.
    #[allow(private_interfaces)]
    pub open spec fn spec_explicit(m: MatchedArgView) -> bool {
        !(m.source matches Some(s) && s is DefaultValue)
    }

    /// Spec: some value was given as `raw`.
    #[allow(private_interfaces)]
    pub open spec fn spec_has_raw(m: MatchedArgView, raw: &std::ffi::OsStr) -> bool {
        exists|i: int, j: int| 0 <= i < m.raw_vals.len() && 0 <= j < m.raw_vals[i].len()
            && crate::trusted::spec_os_string_contents(&#[trigger] m.raw_vals[i][j]) == raw
    }

    /// Spec: every value is of the type with this id.
    #[allow(private_interfaces)]
    pub open spec fn spec_vals_are(m: MatchedArgView, id: AnyValueId) -> bool {
        forall|k: int| 0 <= k < m.vals.flatten().len() ==>
            crate::trusted::spec_any_id(#[trigger] m.vals.flatten()[k]) == id
    }

    /// Spec: the values are of the type recorded for the argument, if one is.
    #[allow(private_interfaces)]
    pub open spec fn spec_consistent(m: MatchedArgView) -> bool {
        m.type_id matches Some(t) ==> MatchedArg::spec_vals_are(m, t)
    }

    /// If the groups before `i` are empty, the values are those from group `i` on.
    #[allow(private_interfaces)]
    proof fn lemma_skip_empty(vals: Seq<Seq<AnyValue>>, i: int)
        requires
            0 <= i <= vals.len(),
            forall|j: int| 0 <= j < i ==> (#[trigger] vals[j]).len() == 0,
        ensures
            vals.flatten() == vals.skip(i).flatten(),
        decreases i,
    {
        if i == 0 {
            assert(vals.skip(0) =~= vals);
        } else {
            assert(vals.first() == vals[0]);
            assert(vals.flatten() =~= vals.drop_first().flatten());
            assert forall|j: int| 0 <= j < i - 1 implies (#[trigger] vals.drop_first()[j]).len() == 0 by {
                assert(vals[j + 1].len() == 0);
            }
            Self::lemma_skip_empty(vals.drop_first(), i - 1);
            assert(vals.drop_first().skip(i - 1) =~= vals.skip(i));
        }
    }

    /// Every value of a group is one of all values.
    #[allow(private_interfaces)]
    proof fn lemma_in_group(vals: Seq<Seq<AnyValue>>, i: int, j: int)
        requires
            0 <= i < vals.len(),
            0 <= j < vals[i].len(),
        ensures
            vals.flatten().contains(vals[i][j]),
        decreases i,
    {
        let all = vals.flatten();
        assert(all == vals.first() + vals.drop_first().flatten());
        if i == 0 {
            assert(all[j] == vals[0][j]);
        } else {
            assert(vals.drop_first()[i - 1] == vals[i]);
            Self::lemma_in_group(vals.drop_first(), i - 1, j);
            let rest = vals.drop_first().flatten();
            let k = choose|k: int| 0 <= k < rest.len() && rest[k] == vals[i][j];
            assert(all[vals.first().len() + k] == vals[i][j]);
        }
    }

    /// Every one of all values is in a group.
    #[allow(private_interfaces)]
    proof fn lemma_from_group(vals: Seq<Seq<AnyValue>>, k: int)
        requires
            0 <= k < vals.flatten().len(),
        ensures
            exists|i: int, j: int| 0 <= i < vals.len() && 0 <= j < vals[i].len() && #[trigger] vals[i][j] == vals.flatten()[k],
        decreases vals.len(),
    {
        let all = vals.flatten();
        if vals.len() > 0 {
            assert(all == vals.first() + vals.drop_first().flatten());
            if k < vals.first().len() {
                assert(vals[0][k] == all[k]);
            } else {
                let rest = vals.drop_first();
                Self::lemma_from_group(rest, k - vals.first().len());
                let (i, j) = choose|i: int, j: int| 0 <= i < rest.len() && 0 <= j < rest[i].len()
                    && #[trigger] rest[i][j] == rest.flatten()[k - vals.first().len()];
                assert(vals[i + 1][j] == all[k]);
            }
        }
    }
}

} // verus!

#[verus_verify]
impl MatchedArg {
    #[verus_spec(ret =>
        ensures
            ret.spec_view().type_id is Some,
            ret.spec_view() == MatchedArg::spec_empty(ret.spec_view().type_id, arg@.ignore_case),
    )]
    pub(crate) fn new_arg(arg: &crate::Arg) -> Self {
        let ignore_case = arg.is_ignore_case_set();
        let ret = Self {
            source: None,
            indices: Vec::new(),
            type_id: Some(arg.get_value_parser().type_id()),
            vals: Vec::new(),
            raw_vals: Vec::new(),
            ignore_case,
        };
        proof! {
            assert(ret.spec_view().vals =~= Seq::<Seq<AnyValue>>::empty());
            assert(ret.spec_view().raw_vals =~= Seq::<Seq<OsString>>::empty());
            assert(ret.spec_view().indices =~= Seq::<usize>::empty());
        }
        ret
    }
}

#[verus_verify]
impl MatchedArg {
    #[verus_spec(ret => ensures ret.spec_view() == MatchedArg::spec_empty(None, false))]
    pub(crate) fn new_group() -> Self {
        let ignore_case = false;
        let ret = Self {
            source: None,
            indices: Vec::new(),
            type_id: None,
            vals: Vec::new(),
            raw_vals: Vec::new(),
            ignore_case,
        };
        proof! {
            assert(ret.spec_view().vals =~= Seq::<Seq<AnyValue>>::empty());
            assert(ret.spec_view().raw_vals =~= Seq::<Seq<OsString>>::empty());
            assert(ret.spec_view().indices =~= Seq::<usize>::empty());
        }
        ret
    }
}

#[verus_verify]
impl MatchedArg {
    #[verus_spec(ret =>
        requires
            // `expect`: there is a parser for external subcommands only if they are allowed
            cmd@.settings.allow_external_subcommands || cmd@.g_settings.allow_external_subcommands,
        ensures
            ret.spec_view().type_id is Some,
            ret.spec_view() == MatchedArg::spec_empty(ret.spec_view().type_id, false),
    )]
    pub(crate) fn new_external(cmd: &crate::Command) -> Self {
        let ignore_case = false;
        let ret = Self {
            source: None,
            indices: Vec::new(),
            type_id: Some(
                cmd.get_external_subcommand_value_parser()
                    .expect(INTERNAL_ERROR_MSG)
                    .type_id(),
            ),
            vals: Vec::new(),
            raw_vals: Vec::new(),
            ignore_case,
        };
        proof! {
            assert(ret.spec_view().vals =~= Seq::<Seq<AnyValue>>::empty());
            assert(ret.spec_view().raw_vals =~= Seq::<Seq<OsString>>::empty());
            assert(ret.spec_view().indices =~= Seq::<usize>::empty());
        }
        ret
    }
}

// Not verified (see VERIFICATION.md): `Cloned` has no contract in vstd.
impl MatchedArg {
    pub(crate) fn indices(&self) -> Cloned<Iter<'_, usize>> {
        self.indices.iter().cloned()
    }
}

#[verus_verify]
impl MatchedArg {
    #[verus_spec(ret =>
        ensures
            ret == if index < self.spec_view().indices.len() {
                Some(self.spec_view().indices[index as int])
            } else {
                None
            },
    )]
    pub(crate) fn get_index(&self, index: usize) -> Option<usize> {
        self.indices.get(index).cloned()
    }

    #[verus_spec(
        ensures
            final(self).spec_view() == (MatchedArgView {
                indices: old(self).spec_view().indices.push(index),
                ..old(self).spec_view()
            }),
    )]
    pub(crate) fn push_index(&mut self, index: usize) {
        self.indices.push(index);
    }

    pub(crate) fn vals(&self) -> Iter<'_, Vec<AnyValue>> {
        self.vals.iter()
    }

    #[verus_spec(ret => ensures ret@.map_values(|v: Vec<AnyValue>| v@) == self.spec_view().vals)]
    pub(crate) fn into_vals(self) -> Vec<Vec<AnyValue>> {
        self.vals
    }
}

// Not verified (see VERIFICATION.md): `Flatten` has no contract in vstd.
impl MatchedArg {
    pub(crate) fn vals_flatten(&self) -> Flatten<Iter<'_, Vec<AnyValue>>> {
        self.vals.iter().flatten()
    }

    pub(crate) fn into_vals_flatten(self) -> Flatten<std::vec::IntoIter<Vec<AnyValue>>> {
        self.vals.into_iter().flatten()
    }

    pub(crate) fn raw_vals(&self) -> Iter<'_, Vec<OsString>> {
        self.raw_vals.iter()
    }

    pub(crate) fn raw_vals_flatten(&self) -> Flatten<Iter<'_, Vec<OsString>>> {
        self.raw_vals.iter().flatten()
    }
}

#[verus_verify]
impl MatchedArg {
    #[verus_spec(ret =>
        ensures
            match ret {
                Some(v) => MatchedArg::spec_is_first_value(self.spec_view(), *v),
                None => self.spec_view().vals.flatten().len() == 0,
            },
    )]
    pub(crate) fn first(&self) -> Option<&AnyValue> {
        // (a loop instead of `self.vals_flatten().next()`: vstd does not specify `Flatten`)
        #[cfg_attr(verus_keep_ghost, verus_spec(it =>
            invariant
                IteratorSpec::remaining(&it.snapshot@).len() == self.vals@.len(),
                forall|j: int| 0 <= j < self.vals@.len() ==>
                    *(#[trigger] IteratorSpec::remaining(&it.snapshot@)[j]) == self.vals@[j],
                forall|j: int| 0 <= j < it.index@ ==> (#[trigger] self.spec_view().vals[j]).len() == 0,
        ))]
        for group in self.vals.iter() {
            if let Some(value) = group.first() {
                proof! {
                    let vals = self.spec_view().vals;
                    let i = it.index@;
                    MatchedArg::lemma_skip_empty(vals, i);
                    assert(vals.skip(i).first() == group@);
                    assert(vals.skip(i).flatten() == group@ + vals.skip(i).drop_first().flatten());
                }
                return Some(value);
            }
        }
        proof! {
            let vals = self.spec_view().vals;
            MatchedArg::lemma_skip_empty(vals, vals.len() as int);
            assert(vals.skip(vals.len() as int) =~= Seq::<Seq<AnyValue>>::empty());
        }
        None
    }

    /// The first value (`self.into_vals_flatten().next()`).
    #[verus_spec(ret =>
        ensures
            match ret {
                Some(v) => MatchedArg::spec_is_first_value(self.spec_view(), v),
                None => self.spec_view().vals.flatten().len() == 0,
            },
    )]
    pub(crate) fn into_first(self) -> Option<AnyValue> {
        proof_decl! {
            let ghost vals = self.spec_view().vals;
        }
        // (a loop: vstd does not specify `Flatten`)
        #[cfg_attr(verus_keep_ghost, verus_spec(it =>
            invariant
                vals == self.spec_view().vals,
                IteratorSpec::remaining(&it.snapshot@).len() == vals.len(),
                forall|j: int| 0 <= j < vals.len() ==> (#[trigger] IteratorSpec::remaining(&it.snapshot@)[j])@ == vals[j],
                forall|j: int| 0 <= j < it.index@ ==> (#[trigger] vals[j]).len() == 0,
            ensures
                forall|j: int| 0 <= j < vals.len() ==> (#[trigger] vals[j]).len() == 0,
        ))]
        for group in self.vals {
            if let Some(value) = group.into_iter().next() {
                proof! {
                    let i = it.index@;
                    MatchedArg::lemma_skip_empty(vals, i);
                    assert(vals.skip(i).first() == vals[i]);
                    assert(vals.skip(i).flatten() == vals[i] + vals.skip(i).drop_first().flatten());
                }
                return Some(value);
            }
        }
        proof! {
            MatchedArg::lemma_skip_empty(vals, vals.len() as int);
            assert(vals.skip(vals.len() as int) =~= Seq::<Seq<AnyValue>>::empty());
        }
        None
    }
}

impl MatchedArg {
    #[cfg(test)]
    pub(crate) fn first_raw(&self) -> Option<&OsString> {
        self.raw_vals_flatten().next()
    }
}

#[verus_verify]
impl MatchedArg {
    #[verus_spec(
        ensures
            final(self).spec_view() == (MatchedArgView {
                vals: old(self).spec_view().vals.push(Seq::empty()),
                raw_vals: old(self).spec_view().raw_vals.push(Seq::empty()),
                ..old(self).spec_view()
            }),
    )]
    pub(crate) fn new_val_group(&mut self) {
        self.vals.push(vec![]);
        self.raw_vals.push(vec![]);
        proof! {
            assert(self.spec_view().vals =~= old(self).spec_view().vals.push(Seq::empty()));
            assert(self.spec_view().raw_vals =~= old(self).spec_view().raw_vals.push(Seq::empty()));
        }
    }

    #[verus_spec(
        requires
            old(self).spec_view().vals.len() > 0,
            old(self).spec_view().raw_vals.len() > 0,
        ensures
            final(self).spec_view() == (MatchedArgView {
                vals: old(self).spec_view().vals.update(
                    old(self).spec_view().vals.len() - 1,
                    old(self).spec_view().vals.last().push(val),
                ),
                raw_vals: old(self).spec_view().raw_vals.update(
                    old(self).spec_view().raw_vals.len() - 1,
                    old(self).spec_view().raw_vals.last().push(raw_val),
                ),
                ..old(self).spec_view()
            }),
    )]
    pub(crate) fn append_val(&mut self, val: AnyValue, raw_val: OsString) {
        // We assume there is always a group created before.
        self.vals.last_mut().expect(INTERNAL_ERROR_MSG).push(val);
        self.raw_vals
            .last_mut()
            .expect(INTERNAL_ERROR_MSG)
            .push(raw_val);
        proof! {
            assert(self.spec_view().vals =~= old(self).spec_view().vals.update(
                old(self).spec_view().vals.len() - 1,
                old(self).spec_view().vals.last().push(val),
            ));
            assert(self.spec_view().raw_vals =~= old(self).spec_view().raw_vals.update(
                old(self).spec_view().raw_vals.len() - 1,
                old(self).spec_view().raw_vals.last().push(raw_val),
            ));
        }
    }
}

#[verus_verify]
impl MatchedArg {
    #[verus_spec(ret =>
        requires
            // the number of values over all groups fits (debug builds panic otherwise)
            self.spec_view().vals.flatten().len() <= usize::MAX,
        ensures
            ret == self.spec_view().vals.flatten().len(),
    )]
    pub(crate) fn num_vals(&self) -> usize {
        // (a loop instead of `iter().map(..).sum()`, see VERIFICATION.md)
        let mut num = 0;
        proof! {
            assert(self.spec_view().vals.skip(0) =~= self.spec_view().vals);
        }
        #[cfg_attr(verus_keep_ghost, verus_spec(it =>
            invariant
                IteratorSpec::remaining(&it.snapshot@).len() == self.vals@.len(),
                forall|j: int| 0 <= j < self.vals@.len() ==>
                    *(#[trigger] IteratorSpec::remaining(&it.snapshot@)[j]) == self.vals@[j],
                self.spec_view().vals.flatten().len() <= usize::MAX,
                num + self.spec_view().vals.skip(it.index@).flatten().len() == self.spec_view().vals.flatten().len(),
        ))]
        for v in self.vals.iter() {
            proof! {
                let rest = self.spec_view().vals.skip(it.index@);
                assert(rest.first() == v@);
                assert(rest.drop_first() =~= self.spec_view().vals.skip(it.index@ + 1));
            }
            num += v.len();
        }
        proof! {
            assert(self.spec_view().vals.skip(self.vals@.len() as int) =~= Seq::<Seq<AnyValue>>::empty());
        }
        num
    }
}

#[verus_verify]
impl MatchedArg {
    // Will be used later
    #[allow(dead_code)]
    #[verus_spec(ret =>
        ensures
            ret == if self.spec_view().vals.len() == 0 { 0 } else { self.spec_view().vals.last().len() },
    )]
    pub(crate) fn num_vals_last_group(&self) -> usize {
        self.vals
            .last()
            .map(verus_exec_expr! { |x: &Vec<AnyValue>| -> (n: usize) ensures n == x@.len() { x.len() } })
            .unwrap_or(0)
    }
}

#[verus_verify]
impl MatchedArg {
    #[verus_spec(ret =>
        ensures
            ret ==> MatchedArg::spec_explicit(self.spec_view()),
            MatchedArg::spec_explicit(self.spec_view()) ==> match predicate {
                ArgPredicate::IsPresent => ret,
                // (how text is compared when the case is ignored is not stated: `to_string_lossy`)
                ArgPredicate::Equals(val) => self.spec_view().ignore_case
                    || ret == MatchedArg::spec_has_raw(self.spec_view(), crate::trusted::spec_os_str_new::<crate::builder::OsStr>(val)),
            },
    )]
    pub(crate) fn check_explicit(&self, predicate: &ArgPredicate) -> bool {
        if self
            .source
            .map(verus_exec_expr! { |s: ValueSource| -> (r: bool) ensures r == s is DefaultValue { !s.is_explicit() } })
            .unwrap_or(false)
        {
            return false;
        }

        match predicate {
            ArgPredicate::Equals(val) => {
                // (loops instead of `self.raw_vals_flatten().any(..)`: vstd does not specify `Flatten`)
                proof_decl! {
                    let ghost want = crate::trusted::spec_os_str_new::<crate::builder::OsStr>(val);
                }
                #[cfg_attr(verus_keep_ghost, verus_spec(it =>
                    invariant
                        want == crate::trusted::spec_os_str_new::<crate::builder::OsStr>(val),
                        predicate matches ArgPredicate::Equals(o) && o == val,
                        MatchedArg::spec_explicit(self.spec_view()),
                        IteratorSpec::remaining(&it.snapshot@).len() == self.raw_vals@.len(),
                        forall|j: int| 0 <= j < self.raw_vals@.len() ==>
                            *(#[trigger] IteratorSpec::remaining(&it.snapshot@)[j]) == self.raw_vals@[j],
                        !self.ignore_case ==> forall|i: int, j: int| 0 <= i < it.index@ && 0 <= j < self.spec_view().raw_vals[i].len() ==>
                            crate::trusted::spec_os_string_contents(&#[trigger] self.spec_view().raw_vals[i][j]) != want,
                ))]
                for group in self.raw_vals.iter() {
                    proof_decl! {
                        let ghost i = it.index@;
                    }
                    #[cfg_attr(verus_keep_ghost, verus_spec(inner =>
                        invariant
                            want == crate::trusted::spec_os_str_new::<crate::builder::OsStr>(val),
                            predicate matches ArgPredicate::Equals(o) && o == val,
                            MatchedArg::spec_explicit(self.spec_view()),
                            0 <= i < self.raw_vals@.len(),
                            group@ == self.spec_view().raw_vals[i],
                            IteratorSpec::remaining(&inner.snapshot@).len() == group@.len(),
                            forall|j: int| 0 <= j < group@.len() ==>
                                *(#[trigger] IteratorSpec::remaining(&inner.snapshot@)[j]) == group@[j],
                            !self.ignore_case ==> forall|j: int| 0 <= j < inner.index@ ==>
                                crate::trusted::spec_os_string_contents(&#[trigger] self.spec_view().raw_vals[i][j]) != want,
                    ))]
                    for v in group.iter() {
                        let equal = if self.ignore_case {
                            // If `v` isn't utf8, it can't match `val`, so `OsStr::to_str` should be fine
                            eq_ignore_case(&v.to_string_lossy(), &val.to_string_lossy())
                        } else {
                            proof! {
                                crate::trusted::axiom_os_str_eq(crate::trusted::spec_os_string_contents(v), want);
                            }
                            OsString::as_os_str(v) == OsStr::new(val)
                        };
                        if equal {
                            proof! {
                                let raw = self.spec_view().raw_vals[i][inner.index@];
                                assert(raw == *v);
                                assert(!self.ignore_case ==> crate::trusted::spec_os_string_contents(&raw) == want);
                                assert(!self.ignore_case ==> MatchedArg::spec_has_raw(self.spec_view(), want));
                            }
                            return true;
                        }
                    }
                }
                false
            }
            ArgPredicate::IsPresent => true,
        }
    }
}

#[verus_verify]
impl MatchedArg {
    #[verus_spec(ret => ensures ret == self.spec_view().source)]
    pub(crate) fn source(&self) -> Option<ValueSource> {
        self.source
    }

    #[verus_spec(
        ensures
            final(self).spec_view() == (MatchedArgView {
                source: Some(match old(self).spec_view().source {
                    Some(s) if s.spec_rank() > source.spec_rank() => s,
                    _ => source,
                }),
                ..old(self).spec_view()
            }),
    )]
    pub(crate) fn set_source(&mut self, source: ValueSource) {
        if let Some(existing) = self.source {
            self.source = Some(existing.max(source));
        } else {
            self.source = Some(source);
        }
    }

    #[verus_spec(ret => ensures ret == self.spec_view().type_id)]
    pub(crate) fn type_id(&self) -> Option<AnyValueId> {
        self.type_id
    }
}

#[verus_verify]
impl MatchedArg {
    #[verus_spec(ret =>
        ensures
            match self.spec_view().type_id {
                Some(t) => ret == t,
                // the type of the first value that is not of the expected one, if any
                None => MatchedArg::spec_vals_are(self.spec_view(), expected) && ret == expected
                    || ret != expected
                    && exists|k: int| 0 <= k < self.spec_view().vals.flatten().len()
                        && crate::trusted::spec_any_id(#[trigger] self.spec_view().vals.flatten()[k]) == ret,
            },
    )]
    pub(crate) fn infer_type_id(&self, expected: AnyValueId) -> AnyValueId {
        // (loops instead of `flatten` and `find`, a `match` instead of `or_else`: vstd does not specify
        // `Flatten` and `or_else`)
        if let Some(type_id) = self.type_id() {
            return type_id;
        }
        #[cfg_attr(verus_keep_ghost, verus_spec(it =>
            invariant
                self.spec_view().type_id is None,
                IteratorSpec::remaining(&it.snapshot@).len() == self.vals@.len(),
                forall|j: int| 0 <= j < self.vals@.len() ==>
                    *(#[trigger] IteratorSpec::remaining(&it.snapshot@)[j]) == self.vals@[j],
                forall|i: int, j: int| 0 <= i < it.index@ && 0 <= j < self.spec_view().vals[i].len() ==>
                    crate::trusted::spec_any_id(#[trigger] self.spec_view().vals[i][j])
                        == expected,
        ))]
        for group in self.vals.iter() {
            proof_decl! {
                let ghost i = it.index@;
            }
            #[cfg_attr(verus_keep_ghost, verus_spec(inner =>
                invariant
                    0 <= i < self.vals@.len(),
                    self.spec_view().type_id is None,
                    group@ == self.spec_view().vals[i],
                    IteratorSpec::remaining(&inner.snapshot@).len() == group@.len(),
                    forall|j: int| 0 <= j < group@.len() ==>
                        *(#[trigger] IteratorSpec::remaining(&inner.snapshot@)[j]) == group@[j],
                    forall|j: int| 0 <= j < inner.index@ ==>
                        crate::trusted::spec_any_id(#[trigger] self.spec_view().vals[i][j])
                            == expected,
            ))]
            for value in group.iter() {
                let actual = value.type_id();
                if actual != expected {
                    proof! {
                        MatchedArg::lemma_in_group(self.spec_view().vals, i, inner.index@);
                    }
                    return actual;
                }
            }
        }
        proof! {
            assert forall|k: int| 0 <= k < self.spec_view().vals.flatten().len() implies
                crate::trusted::spec_any_id(#[trigger] self.spec_view().vals.flatten()[k])
                    == expected by {
                MatchedArg::lemma_from_group(self.spec_view().vals, k);
            }
        }
        expected
    }
}

impl PartialEq for MatchedArg {
    fn eq(&self, other: &Self) -> bool {
        let Self {
            source: self_source,
            indices: self_indices,
            type_id: self_type_id,
            vals: _,
            raw_vals: self_raw_vals,
            ignore_case: self_ignore_case,
        } = self;
        let Self {
            source: other_source,
            indices: other_indices,
            type_id: other_type_id,
            vals: _,
            raw_vals: other_raw_vals,
            ignore_case: other_ignore_case,
        } = other;
        self_source == other_source
            && self_indices == other_indices
            && self_type_id == other_type_id
            && self_raw_vals == other_raw_vals
            && self_ignore_case == other_ignore_case
    }
}

impl Eq for MatchedArg {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_grouped_vals_first() {
        let mut m = MatchedArg::new_group();
        m.new_val_group();
        m.new_val_group();
        m.append_val(AnyValue::new(String::from("bbb")), "bbb".into());
        m.append_val(AnyValue::new(String::from("ccc")), "ccc".into());
        assert_eq!(m.first_raw(), Some(&OsString::from("bbb")));
    }
}
