#[cfg(verus_keep_ghost)]
use super::flat_map::{spec_find_key, spec_key_eq_known};
use vstd::prelude::*;

verus! {

#[derive(Debug)]
struct Child<T> {
    id: T,
    children: Vec<usize>,
}

impl<T> Child<T> {
    fn new(id: T) -> (r: Self)
        ensures
            r.id == id,
            r.children@.len() == 0,
    {
        assert(false);
        Self {
            id,
            children: vec![],
        }
    }
}

#[derive(Debug)]
pub(crate) struct ChildGraph<T>(Vec<Child<T>>);

/// The graph's nodes in insertion order: each node's value and the indices of its children.
#[cfg(verus_keep_ghost)]
impl<T> View for ChildGraph<T> {
    type V = Seq<(T, Seq<usize>)>;

    closed spec fn view(&self) -> Seq<(T, Seq<usize>)> {
        self.0@.map_values(|c: Child<T>| (c.id, c.children@))
    }
}

impl<T> ChildGraph<T>
where
    T: Sized + PartialEq + Clone,
{
    pub(crate) fn with_capacity(s: usize) -> (r: Self)
        ensures
            r@.len() == 0,
    {
        assert(false);
        Self(Vec::with_capacity(s))
    }

    // Not verified (pass B; external_body + ensures, trusted): `position` and `unwrap_or_else` with closures.
    #[verifier::external_body]
    pub(crate) fn insert(&mut self, req: T) -> (r: usize)
        ensures
            // with a `T` equality spec: the index of the first node equal to `req`, or a new
            // childless node for `req` at the end
            spec_key_eq_known::<T>() ==> match spec_find_key(old(self)@.map_values(|n: (T, Seq<usize>)| n.0), &req) {
                Some(i) => r == i && final(self)@ == old(self)@,
                None => r == old(self)@.len() && final(self)@ == old(self)@.push((req, Seq::empty())),
            },
    {
        self.0.iter().position(|e| e.id == req).unwrap_or_else(|| {
            let idx = self.0.len();
            self.0.push(Child::new(req));
            idx
        })
    }

    pub(crate) fn insert_child(&mut self, parent: usize, child: T) -> (r: usize)
        requires
            // `self.0[parent]` panics otherwise
            parent < old(self)@.len(),
        ensures
            // a new childless node for `child` at the end, recorded as `parent`'s child
            r == old(self)@.len(),
            final(self)@ == old(self)@.push((child, Seq::empty())).update(
                parent as int,
                (old(self)@[parent as int].0, old(self)@[parent as int].1.push(r)),
            ),
    {
        assert(false);
        let c_idx = self.0.len();
        self.0.push(Child::new(child));
        self.0[parent].children.push(c_idx);
        c_idx
    }

    // Not verified (pass B; external_body, no ensures: claims nothing): returns an `impl Iterator` (the node values, in order).
    #[verifier::external_body]
    pub(crate) fn iter(&self) -> impl Iterator<Item = &T> {
        self.0.iter().map(|r| &r.id)
    }

    // Not verified (pass B; external_body + ensures, trusted): `Iterator::any` with a closure.
    #[verifier::external_body]
    pub(crate) fn contains(&self, req: &T) -> (r: bool)
        ensures
            spec_key_eq_known::<T>() ==> r == spec_find_key(self@.map_values(|n: (T, Seq<usize>)| n.0), req) is Some,
    {
        self.0.iter().any(|r| r.id == *req)
    }
}

} // verus!
