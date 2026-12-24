use crate::util::AnyValue;
use crate::util::AnyValueId;
use crate::util::FlatMap;

#[derive(Default, Clone, Debug)]
pub(crate) struct Extensions {
    extensions: FlatMap<AnyValueId, AnyValue>,
}

#[cfg(verus_keep_ghost)]
use verus_trusted::{spec_empty_extensions, spec_ext_get};
use vstd::prelude::*;

verus! {

// Model: `Extensions` is opaque; `spec_ext_get::<T>(e)` names the value of type `T` it holds, if
// any (values are keyed by their type). Nothing is said about the other types' values, because
// Verus can't quantify over types.
impl Extensions {
    // Trusted body: type-erased lookup (`AnyValueId::of`, `downcast_ref`). The `expect` can't fire:
    // values are stored under their own type id.
    #[allow(dead_code)]
    #[verifier::external_body]
    pub(crate) fn get<T: Extension>(&self) -> (r: Option<&T>)
        ensures
            r is Some <==> spec_ext_get::<T>(*self) is Some,
            r matches Some(v) ==> spec_ext_get::<T>(*self) == Some(*v),
    {
        let id = AnyValueId::of::<T>();
        self.extensions.get(&id).map(|e| {
            e.downcast_ref::<T>()
                .expect("`Extensions` tracks values by type")
        })
    }

    // Trusted body: type-erased insert. Returns whether a value of type `T` was replaced.
    #[allow(dead_code)]
    #[verifier::external_body]
    pub(crate) fn set<T: Extension>(&mut self, tagged: T) -> (r: bool)
        ensures
            r == spec_ext_get::<T>(*old(self)) is Some,
            spec_ext_get::<T>(*final(self)) == Some(tagged),
    {
        let value = AnyValue::new(tagged);
        let id = value.type_id();
        self.extensions.insert(id, value).is_some()
    }

    // Trusted body: type-erased removal; returns the value of type `T`, if any.
    #[allow(dead_code)]
    #[verifier::external_body]
    pub(crate) fn remove<T: Extension>(&mut self) -> (r: Option<T>)
        ensures
            r == spec_ext_get::<T>(*old(self)),
            spec_ext_get::<T>(*final(self)) is None,
    {
        let id = AnyValueId::of::<T>();
        self.extensions.remove(&id).map(|e| {
            e.downcast_into::<T>()
                .expect("`Extensions` tracks values by type")
        })
    }

    // Not verified (pass B; external_body + ensures, trusted): copies every value of `other` into
    // `self` (map iteration with `clone`). Only the empty case is stated: the per-type statement
    // would need quantifying over types.
    #[verifier::external_body]
    pub(crate) fn update(&mut self, other: &Self)
        ensures
            // nothing to copy: `self` is unchanged
            *other == spec_empty_extensions() ==> *final(self) == *old(self),
    {
        for (key, value) in other.extensions.iter() {
            self.extensions.insert(*key, value.clone());
        }
    }
}

} // verus!

#[allow(unreachable_pub)]
pub trait Extension: std::fmt::Debug + Clone + std::any::Any + Send + Sync + 'static {}

impl<T> Extension for T where T: std::fmt::Debug + Clone + std::any::Any + Send + Sync + 'static {}

// ---- Trusted (Verus only) ----------------------------------------------------------------------
// `Extensions` is declared here rather than in `verus_std_specs.rs` because `builder::ext` is a
// private module: `verus_std_specs` can't name the type.
#[cfg(verus_keep_ghost)]
pub(crate) mod verus_trusted {
    use super::Extensions;
    use vstd::prelude::*;

    verus! {

    // Opaque type. Trusted: `Extensions` is a type-erased map (`FlatMap<AnyValueId, AnyValue>`,
    // values are `Arc<dyn Any>`) that Verus can't model; specs only say which value a field holds.
    #[verifier::external_type_specification]
    #[verifier::external_body]
    pub(crate) struct ExExtensions(Extensions);

    // Declares the `Extension` trait (no methods) so `T: Extension` bounds can be used in verified code.
    #[verifier::external_trait_specification]
    pub trait ExExtension: std::fmt::Debug + Clone + std::any::Any + Send + Sync + 'static {
        type ExternalTraitSpecificationFor: super::Extension;
    }

    /// The value of type `T` that `e` holds, if any. Uninterpreted: what is known about it comes from
    /// the specs of `Extensions::get/set/remove` and `axiom_empty_extensions`.
    pub uninterp spec fn spec_ext_get<T>(e: Extensions) -> Option<T>;

    /// Trusted: the empty map holds no value of any type.
    #[verifier::external_body]
    pub broadcast axiom fn axiom_empty_extensions<T>()
        ensures
            #[trigger] spec_ext_get::<T>(spec_empty_extensions()) is None,
    ;

    /// The empty map that `Extensions::default()` gives. Uninterpreted: only a name, used to state
    /// `#[derive(Default)]` results of types that hold an `Extensions`.
    pub uninterp spec fn spec_empty_extensions() -> Extensions;

    /// Trusted: `#[derive(Default)]` on `Extensions` (outside `verus!`) gives the empty map.
    /// **Why:** `Command::default`.
    pub assume_specification[ <Extensions as Default>::default ]() -> (r: Extensions)
        ensures
            r == spec_empty_extensions(),
    ;

    } // verus!
}
