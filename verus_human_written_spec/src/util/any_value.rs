use vstd::prelude::*;

#[derive(Clone)]
pub(crate) struct AnyValue {
    inner: std::sync::Arc<dyn std::any::Any + Send + Sync + 'static>,
    // While we can extract `TypeId` from `inner`, the debug repr is of a number, so let's track
    // the type_name in debug builds.
    id: AnyValueId,
}

verus! {

impl AnyValue {
    // Not verified (pass B; external_body + ensures, trusted): `AnyValue` is opaque (`Arc<dyn Any>`).
    #[verifier::external_body]
    pub(crate) fn new<V: std::any::Any + Clone + Send + Sync + 'static>(inner: V) -> (r: Self)
        ensures
            crate::verus_std_specs::spec_any_value_id(&r) == crate::verus_std_specs::spec_type_id_of::<V>(),
            crate::verus_std_specs::spec_any_value_get::<V>(&r) == Some(inner),
    {
        let id = AnyValueId::of::<V>();
        let inner = std::sync::Arc::new(inner);
        Self { inner, id }
    }

    // Not verified (pass B; external_body + ensures, trusted): `Any::downcast_ref`.
    #[verifier::external_body]
    pub(crate) fn downcast_ref<T: std::any::Any + Clone + Send + Sync + 'static>(
        &self,
    ) -> (r: Option<&T>)
        ensures
            r is Some <==> crate::verus_std_specs::spec_any_value_get::<T>(self) is Some,
            r matches Some(v) ==> crate::verus_std_specs::spec_any_value_get::<T>(self) == Some(*v),
    {
        self.inner.downcast_ref::<T>()
    }

    // Not verified (pass B; external_body + ensures, trusted): `Arc::downcast`, `Arc::try_unwrap`, closures.
    #[verifier::external_body]
    pub(crate) fn downcast_into<T: std::any::Any + Clone + Send + Sync>(self) -> (r: Result<T, Self>)
        ensures
            // the held value (or a clone of it, D7) when it is a `T`; otherwise `self` back
            r is Ok <==> crate::verus_std_specs::spec_any_value_get::<T>(&self) is Some,
            r matches Ok(v) ==> crate::verus_std_specs::spec_any_value_get::<T>(&self) == Some(v),
            r matches Err(e) ==> e == self,
    {
        let id = self.id;
        let value =
            ok!(std::sync::Arc::downcast::<T>(self.inner).map_err(|inner| Self { inner, id }));
        let value = std::sync::Arc::try_unwrap(value).unwrap_or_else(|arc| (*arc).clone());
        Ok(value)
    }

    // Not verified (pass B; external_body + ensures, trusted): `AnyValue` is opaque.
    #[verifier::external_body]
    pub(crate) fn type_id(&self) -> (r: AnyValueId)
        ensures
            r == crate::verus_std_specs::spec_any_value_id(self),
    {
        self.id
    }
}

} // verus!

verus! {

impl std::fmt::Debug for AnyValue {
    // Not verified (pass B; external_body, no ensures: claims nothing): debug formatting.
    #[verifier::external_body]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        f.debug_struct("AnyValue").field("inner", &self.id).finish()
    }
}

} // verus!

#[derive(Copy, Clone)]
pub struct AnyValueId {
    type_id: std::any::TypeId,
    #[cfg(debug_assertions)]
    type_name: &'static str,
}

verus! {

impl AnyValueId {
    // Not verified (pass B; external_body + ensures, trusted): `TypeId::of`, `type_name`.
    #[verifier::external_body]
    pub(crate) fn of<A: ?Sized + 'static>() -> (r: Self)
        ensures
            r == crate::verus_std_specs::spec_type_id_of::<A>(),
    {
        Self {
            type_id: std::any::TypeId::of::<A>(),
            #[cfg(debug_assertions)]
            type_name: std::any::type_name::<A>(),
        }
    }
}

/// Equal ids are the ids of the same type (`TypeId` equality).
#[cfg(verus_keep_ghost)]
impl vstd::std_specs::cmp::PartialEqSpecImpl for AnyValueId {
    open spec fn obeys_eq_spec() -> bool {
        true
    }

    open spec fn eq_spec(&self, other: &AnyValueId) -> bool {
        *self == *other
    }
}

impl PartialEq for AnyValueId {
    // Not verified (pass B; external_body + ensures via PartialEqSpecImpl, trusted): `TypeId` equality has no spec.
    #[verifier::external_body]
    fn eq(&self, other: &Self) -> bool {
        self.type_id == other.type_id
    }
}

} // verus!

verus! {

impl Eq for AnyValueId {}

impl PartialOrd for AnyValueId {
    // Not verified (pass B; external_body, no ensures: claims nothing): `TypeId` comparison, hashing and formatting have no specs.
    #[verifier::external_body]
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq<std::any::TypeId> for AnyValueId {
    // Not verified (pass B; external_body, no ensures: claims nothing): `TypeId` comparison, hashing and formatting have no specs.
    #[verifier::external_body]
    fn eq(&self, other: &std::any::TypeId) -> bool {
        self.type_id == *other
    }
}

impl Ord for AnyValueId {
    // Not verified (pass B; external_body, no ensures: claims nothing): `TypeId` comparison, hashing and formatting have no specs.
    #[verifier::external_body]
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.type_id.cmp(&other.type_id)
    }
}

impl std::hash::Hash for AnyValueId {
    // Not verified (pass B; external_body, no ensures: claims nothing): `TypeId` comparison, hashing and formatting have no specs.
    #[verifier::external_body]
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.type_id.hash(state);
    }
}

impl std::fmt::Debug for AnyValueId {
    // Not verified (pass B; external_body, no ensures: claims nothing): `TypeId` comparison, hashing and formatting have no specs.
    #[verifier::external_body]
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> Result<(), std::fmt::Error> {
        #[cfg(not(debug_assertions))]
        {
            self.type_id.fmt(f)
        }
        #[cfg(debug_assertions)]
        {
            f.debug_struct(self.type_name).finish()
        }
    }
}

} // verus!

verus! {

/// `AnyValueId::from(&a)` is the id of `a`'s type.
#[cfg(verus_keep_ghost)]
impl<'a, A: ?Sized + 'static> vstd::std_specs::convert::FromSpecImpl<&'a A> for AnyValueId {
    open spec fn obeys_from_spec() -> bool {
        true
    }

    open spec fn from_spec(a: &'a A) -> Self {
        crate::verus_std_specs::spec_type_id_of::<A>()
    }
}

impl<'a, A: ?Sized + 'static> From<&'a A> for AnyValueId {
    fn from(_: &'a A) -> Self {
        assert(false);
        Self::of::<A>()
    }
}

} // verus!

#[cfg(test)]
mod test {
    #[test]
    #[cfg(debug_assertions)]
    fn debug_impl() {
        use super::*;

        assert_eq!(format!("{:?}", AnyValue::new(5)), "AnyValue { inner: i32 }");
    }

    #[test]
    fn eq_to_type_id() {
        use super::*;

        let any_value_id = AnyValueId::of::<i32>();
        let type_id = std::any::TypeId::of::<i32>();
        assert_eq!(any_value_id, type_id);
    }
}
