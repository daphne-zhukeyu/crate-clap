use crate::util::AnyValue;
use crate::util::AnyValueId;
use crate::util::FlatMap;
#[cfg(verus_keep_ghost)]
use crate::trusted::spec_ext_get;
use vstd::prelude::*;

#[derive(Default, Clone, Debug)]
pub(crate) struct Extensions {
    extensions: FlatMap<AnyValueId, AnyValue>,
}

// Trusted (`external_body`): these look a value up and store it under its type's `TypeId`, as
// `Arc<dyn Any>`; the `expect`s cannot fail because values are stored under their own type. Verus
// supports neither `dyn Any` nor `TypeId`. Nothing is said about the values of other types, which a
// specification cannot quantify over.
#[verus_verify]
impl Extensions {
    #[allow(dead_code)]
    #[verus_verify(external_body)]
    #[verus_spec(ret =>
        ensures
            ret is Some <==> spec_ext_get::<T>(*self) is Some,
            ret matches Some(v) ==> spec_ext_get::<T>(*self) == Some(*v),
    )]
    pub(crate) fn get<T: Extension>(&self) -> Option<&T> {
        let id = AnyValueId::of::<T>();
        self.extensions.get(&id).map(|e| {
            e.downcast_ref::<T>()
                .expect("`Extensions` tracks values by type")
        })
    }

    #[allow(dead_code)]
    #[verus_verify(external_body)]
    #[verus_spec(ret =>
        ensures
            ret == spec_ext_get::<T>(*old(self)) is Some,
            spec_ext_get::<T>(*final(self)) == Some(tagged),
    )]
    pub(crate) fn set<T: Extension>(&mut self, tagged: T) -> bool {
        let value = AnyValue::new(tagged);
        let id = value.type_id();
        self.extensions.insert(id, value).is_some()
    }

    #[allow(dead_code)]
    #[verus_verify(external_body)]
    #[verus_spec(ret =>
        ensures
            ret is Some <==> spec_ext_get::<T>(*old(self)) is Some,
            // the value, or a clone of it if it is shared with a clone of the map
            ret matches Some(v) ==> spec_ext_get::<T>(*old(self)) == Some(v)
                || cloned(spec_ext_get::<T>(*old(self))->0, v),
            spec_ext_get::<T>(*final(self)) is None,
    )]
    pub(crate) fn remove<T: Extension>(&mut self) -> Option<T> {
        let id = AnyValueId::of::<T>();
        self.extensions.remove(&id).map(|e| {
            e.downcast_into::<T>()
                .expect("`Extensions` tracks values by type")
        })
    }
}

// Not verified (see VERIFICATION.md): it copies the values of every type, which a specification
// cannot quantify over.
impl Extensions {
    pub(crate) fn update(&mut self, other: &Self) {
        for (key, value) in other.extensions.iter() {
            self.extensions.insert(*key, value.clone());
        }
    }
}

#[allow(unreachable_pub)]
pub trait Extension: std::fmt::Debug + Clone + std::any::Any + Send + Sync + 'static {}

impl<T> Extension for T where T: std::fmt::Debug + Clone + std::any::Any + Send + Sync + 'static {}
