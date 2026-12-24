//! Lemmas about std iterator adapters (Verus only, proved from vstd's axioms; nothing is trusted
//! here).
//!
//! vstd describes `iter.map(f)` for iterators that satisfy its `IteratorSpec` trait, a bound that
//! generic code (`impl IntoIterator`) cannot name. Every `Iterator` satisfies it, so these lemmas
//! restate the facts with an `Iterator` bound only.

use vstd::prelude::*;
use crate::trusted::spec_appended;
use vstd::std_specs::iter::{
    filter_keep, filter_post, map_fun, map_iter, map_post, FromIteratorSpec, IteratorSpec,
};

verus! {

// The lemmas below are called with the closure `f` by name, and take what `collect`/`extend`
// ensure as a precondition, because in a generic function Verus has no typing facts for a closure
// value and does not normalize `<Map<_, _> as Iterator>::Item`: neither vstd's broadcast axiom for
// `map` nor the contracts of `collect` and `extend` can be used there directly.

/// After `let m = i.map(f); let v = m.collect::<Vec<_>>()`: if `i` follows vstd's iterator laws,
/// `v` holds the results of `f` on the items of `i`, in order.
pub(crate) proof fn lemma_map_collect<B, I: Iterator, F: FnMut(I::Item) -> B>(
    i: I,
    f: F,
    m: core::iter::Map<I, F>,
    v: Vec<B>,
)
    requires
        IteratorSpec::obeys_prophetic_iter_laws(&i) ==> map_post(i, f, m),
        call_ensures(<core::iter::Map<I, F> as Iterator>::collect::<Vec<B>>, (m,), v),
    ensures
        IteratorSpec::obeys_prophetic_iter_laws(&i) ==> {
            &&& v@.len() == IteratorSpec::remaining(&i).len()
            &&& forall|k: int|
                #![trigger v@[k]]
                0 <= k < v@.len() ==> call_ensures(
                    f,
                    (IteratorSpec::remaining(&i)[k],),
                    v@[k],
                )
        },
{
    if IteratorSpec::obeys_prophetic_iter_laws(&i) {
        lemma_map_spec(i, f, m);
        assert(FromIteratorSpec::from_iter_ensures(
            IteratorSpec::remaining(&m),
            IteratorSpec::produces(&m),
            v,
        ));
    }
}

/// After `let m = i.map(f); vec.extend(m)` (`old` and `new` are the contents of `vec` before and
/// after): if `i` follows vstd's iterator laws, the results of `f` on the items of `i` were
/// appended, in order.
pub(crate) proof fn lemma_map_extend<B, I: Iterator, F: FnMut(I::Item) -> B>(
    i: I,
    f: F,
    m: core::iter::Map<I, F>,
    old: Seq<B>,
    new: Seq<B>,
)
    requires
        IteratorSpec::obeys_prophetic_iter_laws(&i) ==> map_post(i, f, m),
        spec_appended(old, m, new),
    ensures
        IteratorSpec::obeys_prophetic_iter_laws(&i) ==> {
            &&& new.len() == old.len() + IteratorSpec::remaining(&i).len()
            &&& forall|k: int| 0 <= k < IteratorSpec::remaining(&i).len() ==> #[trigger] IteratorSpec::produces(&i)[k]
            &&& forall|k: int|
                #![trigger new[k]]
                old.len() <= k < new.len() ==> call_ensures(
                    f,
                    (IteratorSpec::remaining(&i)[k - old.len()],),
                    new[k],
                )
        },
{
    if IteratorSpec::obeys_prophetic_iter_laws(&i) {
        lemma_map_spec(i, f, m);
        assert(new == old + IteratorSpec::remaining(&m));
        assert forall|k: int| 0 <= k < IteratorSpec::remaining(&i).len() implies #[trigger] IteratorSpec::produces(&i)[k] by {
            assert(IteratorSpec::produces(&m)[k]);
        }
    }
}

/// After `let m = i.map(f)`: if `i` follows vstd's iterator laws, so does `m`, and the items of `m`
/// that `f` returned are its results on the items of `i`, in order.
pub(crate) proof fn lemma_map<I: Iterator, F: FnMut<(I::Item,)>>(
    i: I,
    f: F,
    m: core::iter::Map<I, F>,
)
    requires
        map_post(i, f, m),
        IteratorSpec::obeys_prophetic_iter_laws(&i),
    ensures
        IteratorSpec::obeys_prophetic_iter_laws(&m),
        IteratorSpec::remaining(&m).len() == IteratorSpec::remaining(&i).len(),
        forall|k: int|
            #![trigger IteratorSpec::remaining(&m)[k]]
            #![trigger IteratorSpec::produces(&m)[k]]
            0 <= k < IteratorSpec::remaining(&m).len() && IteratorSpec::produces(&m)[k]
                ==> IteratorSpec::produces(&i)[k] && call_ensures(
                f,
                (IteratorSpec::remaining(&i)[k],),
                IteratorSpec::remaining(&m)[k],
            ),
{
    lemma_map_spec(i, f, m);
}

proof fn lemma_map_spec<I: Iterator + IteratorSpec, F: FnMut<(I::Item,)>>(
    i: I,
    f: F,
    m: core::iter::Map<I, F>,
)
    requires
        map_post(i, f, m),
        IteratorSpec::obeys_prophetic_iter_laws(&i),
    ensures
        IteratorSpec::obeys_prophetic_iter_laws(&m),
        IteratorSpec::remaining(&m).len() == IteratorSpec::remaining(&i).len(),
        forall|k: int|
            #![trigger IteratorSpec::remaining(&m)[k]]
            #![trigger IteratorSpec::produces(&m)[k]]
            0 <= k < IteratorSpec::remaining(&m).len() && IteratorSpec::produces(&m)[k]
                ==> IteratorSpec::produces(&i)[k] && call_ensures(
                f,
                (IteratorSpec::remaining(&i)[k],),
                IteratorSpec::remaining(&m)[k],
            ),
{
    broadcast use vstd::std_specs::iter::map_postcondition;
    assert(map_iter(m) == i && map_fun(m) == f);
}

/// The iterator of `names` follows vstd's iterator laws and gives no `-` (which debug builds
/// reject as a short flag).
#[verifier::prophetic]
pub open spec fn spec_yields_no_dash<I: IntoIterator<Item = char>>(names: I) -> bool {
    forall|it: I::IntoIter| #[trigger] call_ensures(I::into_iter, (names,), it) ==> {
        &&& IteratorSpec::obeys_prophetic_iter_laws(&it)
        &&& forall|i: int| 0 <= i < IteratorSpec::remaining(&it).len() ==>
            #[trigger] IteratorSpec::remaining(&it)[i] != '-'
    }
}

/// Every item of the iterator is really produced (no `next` call gets stuck).
#[verifier::prophetic]
pub open spec fn spec_all_produced<I: Iterator>(i: I) -> bool {
    forall|k: int|
        0 <= k < IteratorSpec::produces(&i).len() ==> #[trigger] IteratorSpec::produces(&i)[k]
}

proof fn lemma_filter_index_prefix<T>(s: Seq<T>, keep: spec_fn(int) -> bool, j: int)
    requires
        0 <= j < s.len(),
        keep(j),
    ensures
        s.take(j).filter_index(keep).len() < s.filter_index(keep).len(),
    decreases s.len(),
{
    reveal(Seq::filter_index);
    if j == s.len() - 1 {
        assert(s.take(j) =~= s.drop_last());
    } else {
        lemma_filter_index_prefix(s.drop_last(), keep, j);
        assert(s.drop_last().take(j) =~= s.take(j));
    }
}

proof fn lemma_filter_index_is_filter<T>(s: Seq<T>, keep: spec_fn(int) -> bool, p: spec_fn(T) -> bool)
    requires
        forall|j: int| 0 <= j < s.len() ==> keep(j) == p(#[trigger] s[j]),
    ensures
        s.filter_index(keep) == s.filter(p),
    decreases s.len(),
{
    reveal(Seq::filter_index);
    reveal(Seq::filter);
    if s.len() != 0 {
        lemma_filter_index_is_filter(s.drop_last(), keep, p);
    }
}

/// After `let r = i.filter(f)`, where `f` computes `p`: if all items of `r` are produced, they are
/// the items of `i` that satisfy `p`, in order.
pub(crate) proof fn lemma_filter<I: Iterator, F: FnMut(&I::Item) -> bool>(
    i: I,
    f: F,
    r: core::iter::Filter<I, F>,
    p: spec_fn(I::Item) -> bool,
)
    requires
        filter_post(i, f, r),
        forall|x: I::Item, b: bool| #[trigger] call_ensures(f, (&x,), b) ==> b == p(x),
    ensures
        IteratorSpec::obeys_prophetic_iter_laws(&r) == IteratorSpec::obeys_prophetic_iter_laws(&i),
        IteratorSpec::produces(&r).len() == IteratorSpec::remaining(&r).len(),
        spec_all_produced(r) ==> IteratorSpec::remaining(&r) == IteratorSpec::remaining(&i).filter(p),
{
    broadcast use vstd::std_specs::iter::filter_postcondition;

    if spec_all_produced(r) {
        let s = IteratorSpec::remaining(&i);
        let keep = filter_keep(r);
        let kept = |j: int| keep[j];
        assert forall|j: int| 0 <= j < s.len() implies kept(j) == p(#[trigger] s[j]) by {
            if keep[j] {
                lemma_filter_index_prefix(s, kept, j);
                let k = s.take(j).filter_index(kept).len() as int;
                assert(IteratorSpec::produces(&r)[k]);
            }
        }
        lemma_filter_index_is_filter(s, kept, p);
    }
}

/// `filter` then `map` over the references that a slice iterator yields.
pub(crate) proof fn lemma_filter_map_refs<T, U>(s: Seq<T>, r: Seq<&T>, p: spec_fn(T) -> bool, g: spec_fn(T) -> U)
    requires
        r.len() == s.len(),
        forall|j: int| 0 <= j < s.len() ==> *(#[trigger] r[j]) == s[j],
    ensures
        r.filter(|x: &T| p(*x)).map_values(|x: &T| g(*x)) == s.filter(p).map_values(g),
    decreases s.len(),
{
    reveal(Seq::filter);
    if s.len() != 0 {
        lemma_filter_map_refs(s.drop_last(), r.drop_last(), p, g);
        let q = |x: &T| p(*x);
        let h = |x: &T| g(*x);
        assert(r.filter(q).map_values(h) =~= s.filter(p).map_values(g)) by {
            let a = r.drop_last().filter(q);
            let b = s.drop_last().filter(p);
            assert(a.push(r.last()).map_values(h) =~= a.map_values(h).push(h(r.last())));
            assert(b.push(s.last()).map_values(g) =~= b.map_values(g).push(g(s.last())));
        }
    }
}

/// After `vec.extend(i)` for an iterator `i` that follows vstd's laws: its items were appended and
/// all of them were produced.
pub(crate) proof fn lemma_extend<I: Iterator>(i: I, old: Seq<I::Item>, new: Seq<I::Item>)
    requires
        spec_appended(old, i, new),
        IteratorSpec::obeys_prophetic_iter_laws(&i),
    ensures
        spec_all_produced(i),
        new == old + IteratorSpec::remaining(&i),
{
}

} // verus!
