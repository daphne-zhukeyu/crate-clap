#[cfg(verus_keep_ghost)]
use super::flat_map::{spec_eq_to, spec_is_first, spec_none_is};
#[allow(unused_imports)]
use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::cmp::PartialEqSpec;
#[cfg(verus_keep_ghost)]
use vstd::std_specs::iter::IteratorSpec;

#[verus_verify]
#[derive(Debug)]
struct Child<T> {
    id: T,
    children: Vec<usize>,
}

#[verus_verify]
impl<T> Child<T> {
    #[verus_spec(ret => ensures ret.id == id, ret.children@ == Seq::<usize>::empty())]
    fn new(id: T) -> Self {
        Self {
            id,
            children: vec![],
        }
    }
}

#[verus_verify]
#[derive(Debug)]
pub(crate) struct ChildGraph<T>(Vec<Child<T>>);

verus! {

impl<T> ChildGraph<T> {
    /// Spec: the values of the nodes, in insertion order.
    pub closed spec fn spec_ids(&self) -> Seq<T> {
        self.0@.map_values(|c: Child<T>| c.id)
    }

    /// Spec: for each node, the indices of its children, in the order they were added.
    pub closed spec fn spec_children(&self) -> Seq<Seq<usize>> {
        self.0@.map_values(|c: Child<T>| c.children@)
    }
}

} // verus!

#[verus_verify]
impl<T> ChildGraph<T>
where
    T: Sized + PartialEq + Clone,
{
    #[verus_spec(ret => ensures ret.spec_ids() == Seq::<T>::empty(), ret.spec_children() == Seq::<Seq<usize>>::empty())]
    pub(crate) fn with_capacity(s: usize) -> Self {
        let ret = Self(Vec::with_capacity(s));
        proof! {
            assert(ret.spec_ids() =~= Seq::<T>::empty());
            assert(ret.spec_children() =~= Seq::<Seq<usize>>::empty());
        }
        ret
    }

    #[verus_spec(ret =>
        ensures
            T::obeys_eq_spec() ==> if spec_none_is(old(self).spec_ids(), spec_eq_to(req)) {
                &&& ret == old(self).spec_ids().len()
                &&& final(self).spec_ids() == old(self).spec_ids().push(req)
                &&& final(self).spec_children() == old(self).spec_children().push(Seq::empty())
            } else {
                &&& spec_is_first(old(self).spec_ids(), spec_eq_to(req), ret as int)
                &&& final(self).spec_ids() == old(self).spec_ids()
                &&& final(self).spec_children() == old(self).spec_children()
            },
    )]
    pub(crate) fn insert(&mut self, req: T) -> usize {
        proof_decl! {
            let ghost p = spec_eq_to(req);
        }
        // A `match` instead of `unwrap_or_else`: Verus has no closures that capture `&mut self`.
        let mut it = self.0.iter();
        proof_decl! {
            let ghost all = IteratorSpec::remaining(&it);
        }
        let f = verus_exec_expr! {
            |e: &Child<T>| -> (b: bool)
                ensures T::obeys_eq_spec() ==> b == p(e.id)
            { e.id == req }
        };
        let found = it.position(f);
        proof! {
            assert forall|j: int| 0 <= j < all.len() implies #[trigger] old(self).spec_ids()[j] == all[j].id by {}
            if T::obeys_eq_spec() {
                if let Some(idx) = found {
                    assert(p(all[idx as int].id));
                    assert forall|j: int| 0 <= j < idx implies !p(#[trigger] old(self).spec_ids()[j]) by {
                        assert(call_ensures(f, (all[j],), false));
                    }
                    assert(spec_is_first(old(self).spec_ids(), p, idx as int));
                    assert(p(old(self).spec_ids()[idx as int]));
                } else {
                    assert forall|j: int| 0 <= j < all.len() implies !p(#[trigger] old(self).spec_ids()[j]) by {
                        assert(call_ensures(f, (all[j],), false));
                    }
                }
            }
        }
        match found {
            Some(idx) => idx,
            None => {
                let idx = self.0.len();
                self.0.push(Child::new(req));
                proof! {
                    assert(self.spec_ids() =~= old(self).spec_ids().push(req));
                    assert(self.spec_children() =~= old(self).spec_children().push(Seq::empty()));
                }
                idx
            }
        }
    }

    #[verus_spec(ret =>
        requires
            parent < old(self).spec_ids().len(),
        ensures
            ret == old(self).spec_ids().len(),
            final(self).spec_ids() == old(self).spec_ids().push(child),
            final(self).spec_children() == old(self).spec_children().push(Seq::empty()).update(
                parent as int,
                old(self).spec_children()[parent as int].push(ret),
            ),
    )]
    pub(crate) fn insert_child(&mut self, parent: usize, child: T) -> usize {
        let c_idx = self.0.len();
        self.0.push(Child::new(child));
        self.0[parent].children.push(c_idx);
        proof! {
            assert(self.spec_ids() =~= old(self).spec_ids().push(child));
            assert(self.spec_children() =~= old(self).spec_children().push(Seq::empty()).update(
                parent as int,
                old(self).spec_children()[parent as int].push(c_idx),
            ));
        }
        c_idx
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = &T> {
        self.0.iter().map(|r| &r.id)
    }

    #[verus_spec(ret =>
        ensures
            T::obeys_eq_spec() ==> ret == !spec_none_is(self.spec_ids(), spec_eq_to(*req)),
    )]
    pub(crate) fn contains(&self, req: &T) -> bool {
        let mut it = self.0.iter();
        proof_decl! {
            let ghost all = IteratorSpec::remaining(&it);
        }
        let ret = it.any(verus_exec_expr! {
            |r: &Child<T>| -> (b: bool)
                ensures T::obeys_eq_spec() ==> b == spec_eq_to(*req)(r.id)
            { r.id == *req }
        });
        proof! {
            assert forall|j: int| 0 <= j < all.len() implies #[trigger] self.spec_ids()[j] == all[j].id by {}
            if T::obeys_eq_spec() && ret {
                let idx = all.len() - IteratorSpec::remaining(&it).len() - 1;
                assert(spec_eq_to(*req)(self.spec_ids()[idx]));
            }
        }
        ret
    }
}
