mod convert_value_container;
mod get_datex_type;
mod update_handler;

use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::runtime::pointer_address_provider::SelfOwnedPointerAddressProvider;
use crate::shared_values::traits::SharedContainerCommon;
use crate::shared_values::{OwnedSharedContainer, ReferencedSharedContainer, SharedContainerMutability};
use crate::shared_wrappers::shared::ensure_native;
use crate::values::core_values::native::DatexNative;
use crate::values::value::Value;
use crate::values::value_container::ValueContainer;
use core::cell::{Ref, RefMut};
use core::ops::Receiver;

#[derive(Debug, PartialEq, Eq)]
pub struct SharedRef<T: DatexNative + ?Sized> {
    container: ReferencedSharedContainer,
    _phantom_t: core::marker::PhantomData<T>,
}

impl<T: DatexNative + ?Sized> Receiver for SharedRef<T> {
    type Target = T;
}

impl<T: DatexNative> SharedRef<T> {
    pub fn into_container(self) -> ReferencedSharedContainer {
        self.container
    }

    pub fn container(&self) -> &ReferencedSharedContainer {
        &self.container
    }

    pub fn borrow(&self) -> Ref<'_, T> {
        Ref::map(self.container.value_container(), |value_container| {
            // assumes T can always be borrowed from the value container,
            // otherwise it will panic
            T::try_borrow_from_value_container(value_container).unwrap()
        })
    }

    pub fn borrow_mut(&mut self) -> RefMut<'_, T> {
        RefMut::map(self.container.value_container_mut(), |value_container| {
            // assumes T can always be borrowed from the value container,
            // otherwise it will panic
            T::try_borrow_mut_from_value_container(value_container).unwrap()
        })
    }

    pub fn mark_debug(&self, is_debug: bool) {
        self.container.mark_debug(is_debug);
    }
}

impl<T: DatexNative + 'static> SharedRef<T> {
    pub fn new(
        value: T,
        address_provider: &mut SelfOwnedPointerAddressProvider,
        cache: &mut SharedReferencesCache,
    ) -> Self {
        let value_container = ValueContainer::from(Value::native(value));
        Self {
            container: OwnedSharedContainer::new_with_inferred_allowed_type(
                value_container,
                SharedContainerMutability::Mutable,
                address_provider,
                cache,
            )
            .derive_with_max_mutability(),
            _phantom_t: core::marker::PhantomData,
        }
    }
}

impl<T: DatexNative + 'static> TryFrom<ReferencedSharedContainer> for SharedRef<T> {
    type Error = ReferencedSharedContainer;
    fn try_from(container: ReferencedSharedContainer) -> Result<Self, Self::Error> {
        // TODO: also check if the type only allows values that are of type T.
        // check if the container contains a local value of type T, convert
        // it in place if possible
        if !ensure_native::<T>(&mut container.value_container_mut()) {
            return Err(container);
        }

        Ok(Self {
            container,
            _phantom_t: core::marker::PhantomData,
        })
    }
}

impl<T: DatexNative + 'static> TryFrom<OwnedSharedContainer> for SharedRef<T> {
    type Error = OwnedSharedContainer;
    fn try_from(container: OwnedSharedContainer) -> Result<Self, Self::Error> {
        // TODO: also check if the type only allows values that are of type T.
        // check if the container contains a local value of type T
        if !ensure_native::<T>(&mut container.value_container_mut()) {
            return Err(container);
        }

        Ok(Self {
            container: container.derive_with_max_mutability(),
            _phantom_t: core::marker::PhantomData,
        })
    }
}

#[cfg(test)]
mod test {
    use crate::runtime::pointer_address_provider::SelfOwnedPointerAddressProvider;
    use crate::shared_values::SharedContainerMutability;

    use crate::prelude::*;
    use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
    use crate::shared_values::OwnedSharedContainer;
    use crate::shared_wrappers::shared::shared_ref::SharedRef;
    use crate::values::value::Value;

    #[test]
    fn string_shared() {
        let address_provider = &mut SelfOwnedPointerAddressProvider::default();
        let cache = &mut SharedReferencesCache::default();

        let shared_container = OwnedSharedContainer::new_with_inferred_allowed_type(
            Value::from("Hello DATEX".to_string()),
            SharedContainerMutability::Mutable,
            address_provider,
            cache,
        );

        let mut shared_string: SharedRef<String> = SharedRef::try_from(shared_container).unwrap();
        assert_eq!(shared_string.borrow().as_str(), "Hello DATEX");

        *shared_string.borrow_mut() = "Hello DATEX!".to_string();
        assert_eq!(shared_string.borrow().as_str(), "Hello DATEX!");
    }

    #[test]
    fn stream_source_in_place_conversion() {
        use crate::values::core_values::stream_source::{StreamSource, ValueContainerStreamSource};
        use crate::values::value_container::ValueContainer;
        let address_provider = &mut SelfOwnedPointerAddressProvider::default();
        let cache = &mut SharedReferencesCache::default();
        let owned = OwnedSharedContainer::new_with_inferred_allowed_type(
            ValueContainer::from(ValueContainerStreamSource::new_with_datex_updates()),
            SharedContainerMutability::Mutable,
            address_provider,
            cache,
        );
        let referenced = owned.derive_with_max_mutability();
        let mut r: SharedRef<StreamSource<Vec<i16>>> = SharedRef::try_from(referenced).expect("conversion failed");
        let _ = r.borrow_mut().receiver();
        assert!(SharedRef::<String>::try_from(r.into_container()).is_err());
    }
}
