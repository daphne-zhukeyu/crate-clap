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
#[cfg(verus_keep_ghost)]
use crate::builder::CommandSetting;
use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::cmp::PartialEqSpecImpl;

verus! {

#[derive(Debug, Clone)]
pub(crate) struct MatchedArg {
    source: Option<ValueSource>,
    indices: Vec<usize>,
    type_id: Option<AnyValueId>,
    vals: Vec<Vec<AnyValue>>,
    raw_vals: Vec<Vec<OsString>>,
    ignore_case: bool,
}

/// Ghost view of `MatchedArg`: where the values came from, the positions they were found at,
/// the value type, and the parsed and raw values, one inner sequence per occurrence (group).
#[cfg(verus_keep_ghost)]
#[allow(unreachable_pub)]
pub ghost struct MatchedArgView {
    pub source: Option<ValueSource>,
    pub indices: Seq<usize>,
    pub type_id: Option<AnyValueId>,
    pub vals: Seq<Seq<AnyValue>>,
    pub raw_vals: Seq<Seq<OsString>>,
    pub ignore_case: bool,
}

#[cfg(verus_keep_ghost)]
impl View for MatchedArg {
    type V = MatchedArgView;

    closed spec fn view(&self) -> MatchedArgView {
        MatchedArgView {
            source: self.source,
            indices: self.indices@,
            type_id: self.type_id,
            vals: self.vals@.map_values(|v: Vec<AnyValue>| v@),
            raw_vals: self.raw_vals@.map_values(|v: Vec<OsString>| v@),
            ignore_case: self.ignore_case,
        }
    }
}

impl MatchedArg {
    pub(crate) fn new_arg(arg: &crate::Arg) -> (r: Self)
        ensures
            r@.source is None, r@.indices.len() == 0, r@.vals.len() == 0, r@.raw_vals.len() == 0,
            r@.type_id is Some,
            r@.ignore_case == arg@.ignore_case,
    {
        assert(false);
        let ignore_case = arg.is_ignore_case_set();
        Self {
            source: None,
            indices: Vec::new(),
            type_id: Some(arg.get_value_parser().type_id()),
            vals: Vec::new(),
            raw_vals: Vec::new(),
            ignore_case,
        }
    }

    pub(crate) fn new_group() -> (r: Self)
        ensures
            r@.source is None, r@.indices.len() == 0, r@.vals.len() == 0, r@.raw_vals.len() == 0,
            r@.type_id is None,
            !r@.ignore_case,
    {
        assert(false);
        let ignore_case = false;
        Self {
            source: None,
            indices: Vec::new(),
            type_id: None,
            vals: Vec::new(),
            raw_vals: Vec::new(),
            ignore_case,
        }
    }

    pub(crate) fn new_external(cmd: &crate::Command) -> (r: Self)
        requires
            // `expect`: the command allows external subcommands, so it has a value parser for them
            cmd@.is_set(CommandSetting::AllowExternalSubcommands),
        ensures
            r@.source is None, r@.indices.len() == 0, r@.vals.len() == 0, r@.raw_vals.len() == 0,
            r@.type_id is Some,
            !r@.ignore_case,
    {
        assert(false);
        let ignore_case = false;
        Self {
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
        }
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): returns an iterator (D13).
    #[verifier::external_body]
    pub(crate) fn indices(&self) -> Cloned<Iter<'_, usize>> {
        self.indices.iter().cloned()
    }

    pub(crate) fn get_index(&self, index: usize) -> (r: Option<usize>)
        ensures
            r == (if index < self@.indices.len() { Some(self@.indices[index as int]) } else { None }),
    {
        assert(false);
        self.indices.get(index).cloned()
    }

    pub(crate) fn push_index(&mut self, index: usize)
        ensures
            final(self)@ == (MatchedArgView { indices: old(self)@.indices.push(index), ..old(self)@ }),
    {
        assert(false);
        self.indices.push(index);
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): returns an iterator (D13).
    #[verifier::external_body]
    pub(crate) fn vals(&self) -> Iter<'_, Vec<AnyValue>> {
        self.vals.iter()
    }

    pub(crate) fn into_vals(self) -> (r: Vec<Vec<AnyValue>>)
        ensures
            r@.map_values(|v: Vec<AnyValue>| v@) == self@.vals,
    {
        assert(false);
        self.vals
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): returns an iterator (D13).
    #[verifier::external_body]
    pub(crate) fn vals_flatten(&self) -> Flatten<Iter<'_, Vec<AnyValue>>> {
        self.vals.iter().flatten()
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): returns an iterator (D13).
    #[verifier::external_body]
    pub(crate) fn into_vals_flatten(self) -> Flatten<std::vec::IntoIter<Vec<AnyValue>>> {
        self.vals.into_iter().flatten()
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): returns an iterator (D13).
    #[verifier::external_body]
    pub(crate) fn raw_vals(&self) -> Iter<'_, Vec<OsString>> {
        self.raw_vals.iter()
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): returns an iterator (D13).
    #[verifier::external_body]
    pub(crate) fn raw_vals_flatten(&self) -> Flatten<Iter<'_, Vec<OsString>>> {
        self.raw_vals.iter().flatten()
    }

    // Not verified (pass B; external_body + ensures, trusted): `Flatten` iterator `next`.
    #[verifier::external_body]
    pub(crate) fn first(&self) -> (r: Option<&AnyValue>)
        ensures
            // the first value of the first non-empty group
            r is None <==> self@.vals.flatten().len() == 0,
            r matches Some(v) ==> *v == self@.vals.flatten()[0],
    {
        self.vals_flatten().next()
    }

    #[cfg(test)]
    pub(crate) fn first_raw(&self) -> Option<&OsString> {
        self.raw_vals_flatten().next()
    }

    pub(crate) fn new_val_group(&mut self)
        ensures
            // a new, empty group of values
            final(self)@ == (MatchedArgView {
                vals: old(self)@.vals.push(Seq::empty()),
                raw_vals: old(self)@.raw_vals.push(Seq::empty()),
                ..old(self)@
            }),
    {
        assert(false);
        self.vals.push(vec![]);
        self.raw_vals.push(vec![]);
    }

    // Not verified (pass B; external_body + ensures, trusted): `last_mut` + `expect` on nested vectors.
    #[verifier::external_body]
    pub(crate) fn append_val(&mut self, val: AnyValue, raw_val: OsString)
        requires
            // a group was started first (`new_val_group`), otherwise `expect` panics
            old(self)@.vals.len() > 0,
            old(self)@.raw_vals.len() > 0,
        ensures
            // the value is added to the last group, of both the parsed and the raw values
            final(self)@ == (MatchedArgView {
                vals: old(self)@.vals.update(old(self)@.vals.len() - 1, old(self)@.vals.last().push(val)),
                raw_vals: old(self)@.raw_vals.update(old(self)@.raw_vals.len() - 1, old(self)@.raw_vals.last().push(raw_val)),
                ..old(self)@
            }),
    {
        // We assume there is always a group created before.
        self.vals.last_mut().expect(INTERNAL_ERROR_MSG).push(val);
        self.raw_vals
            .last_mut()
            .expect(INTERNAL_ERROR_MSG)
            .push(raw_val);
    }

    // Not verified (pass B; external_body + ensures, trusted): iterator `map` + `sum`.
    #[verifier::external_body]
    pub(crate) fn num_vals(&self) -> (r: usize)
        ensures
            // the number of values over all groups
            r == self@.vals.flatten().len(),
    {
        self.vals.iter().map(|v| v.len()).sum()
    }

    // Will be used later
    #[allow(dead_code)]
    // Not verified (pass B; external_body + ensures, trusted): `Option::map` with a closure.
    #[verifier::external_body]
    pub(crate) fn num_vals_last_group(&self) -> (r: usize)
        ensures
            r == (if self@.vals.len() == 0 { 0 } else { self@.vals.last().len() }),
    {
        self.vals.last().map(|x| x.len()).unwrap_or(0)
    }

    // Not verified (pass B; external_body + ensures, trusted): iterator `any` with a closure, `to_string_lossy`.
    #[verifier::external_body]
    pub(crate) fn check_explicit(&self, predicate: &ArgPredicate) -> (r: bool)
        ensures
            // values from a default never count as explicit
            (self@.source matches Some(s) && s is DefaultValue) ==> !r,
            // presence: any explicit source (or none recorded) counts
            (*predicate is IsPresent && !(self@.source matches Some(s) && s is DefaultValue)) ==> r,
    {
        if self.source.map(|s| !s.is_explicit()).unwrap_or(false) {
            return false;
        }

        match predicate {
            ArgPredicate::Equals(val) => self.raw_vals_flatten().any(|v| {
                if self.ignore_case {
                    // If `v` isn't utf8, it can't match `val`, so `OsStr::to_str` should be fine
                    eq_ignore_case(&v.to_string_lossy(), &val.to_string_lossy())
                } else {
                    OsString::as_os_str(v) == OsStr::new(val)
                }
            }),
            ArgPredicate::IsPresent => true,
        }
    }

    pub(crate) fn source(&self) -> (r: Option<ValueSource>)
        ensures
            r == self@.source,
    {
        assert(false);
        self.source
    }

    // Not verified (pass B; external_body + ensures, trusted): `Ord::max` on `ValueSource`.
    #[verifier::external_body]
    pub(crate) fn set_source(&mut self, source: ValueSource)
        ensures
            // the stronger of the old and the new source: command line > env > default
            final(self)@.source matches Some(s) && (s == source || old(self)@.source == Some(s)),
            old(self)@.source is None ==> final(self)@.source == Some(source),
            final(self)@ == (MatchedArgView { source: final(self)@.source, ..old(self)@ }),
    {
        if let Some(existing) = self.source {
            self.source = Some(existing.max(source));
        } else {
            self.source = Some(source);
        }
    }

    pub(crate) fn type_id(&self) -> (r: Option<AnyValueId>)
        ensures
            r == self@.type_id,
    {
        assert(false);
        self.type_id
    }

    // Not verified (pass B; external_body + ensures, trusted): `Option::or_else` and iterator `find` with closures.
    #[verifier::external_body]
    pub(crate) fn infer_type_id(&self, expected: AnyValueId) -> (r: AnyValueId)
        ensures
            // a known type wins; otherwise a value of another type, or `expected`
            self@.type_id matches Some(t) ==> r == t,
            self@.vals.flatten().len() == 0 ==> (self@.type_id matches Some(t) ==> r == t) && (self@.type_id is None ==> r == expected),
    {
        self.type_id()
            .or_else(|| {
                self.vals_flatten()
                    .map(|v| v.type_id())
                    .find(|actual| *actual != expected)
            })
            .unwrap_or(expected)
    }
}

/// Equal when everything but the parsed values is equal (the parsed values are type-erased).
#[cfg(verus_keep_ghost)]
impl PartialEqSpecImpl for MatchedArg {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    closed spec fn eq_spec(&self, other: &MatchedArg) -> bool {
        self@.source == other@.source && self@.indices == other@.indices && self@.type_id == other@.type_id
            && self@.raw_vals == other@.raw_vals && self@.ignore_case == other@.ignore_case
    }
}

impl PartialEq for MatchedArg {
    // Not verified (pass B; external_body, ensures via `PartialEqSpecImpl` above, trusted): compares `Vec<Vec<OsString>>` (no `OsString` equality spec).
    #[verifier::external_body]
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

} // verus!

/// Spec sanity checks for `MatchedArg` clients (not part of the default verification run).
///
/// Run with `RUSTFLAGS="--cfg verus_client_tests" cargo verus focus --no-default-features --features std`.
/// Expected: `client_examples` verifies; `client_must_fail` reports exactly one failed assertion.
#[cfg(all(verus_keep_ghost, verus_client_tests))]
mod verus_client_tests {
    use super::*;

    verus! {

    fn client_examples(v: AnyValue, raw: OsString) {
        let mut m = MatchedArg::new_group();
        assert(m@.vals.len() == 0);
        m.new_val_group();
        m.append_val(v, raw);
        assert(m@.vals.len() == 1);
        assert(m@.vals[0] == seq![v]);
        assert(m@.raw_vals[0] == seq![raw]);
        m.push_index(3);
        let i = m.get_index(0);
        assert(i == Some(3usize));
        let j = m.get_index(1);
        assert(j is None);
        let s = m.source();
        assert(s is None);
    }

    fn client_must_fail() {
        let mut m = MatchedArg::new_group();
        m.push_index(3);
        let i = m.get_index(0);
        assert(i == Some(4usize));  // must fail: the index pushed was 3
    }

    } // verus!
}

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
