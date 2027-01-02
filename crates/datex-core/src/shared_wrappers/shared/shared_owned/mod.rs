mod convert_value_container;
mod get_datex_type;
pub mod update_handler;

use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::runtime::pointer_address_provider::SelfOwnedPointerAddressProvider;
use crate::shared_values::shared_mut_access::SharedMutAccess;
use crate::shared_values::traits::SharedContainerCommon;
use crate::shared_values::{OwnedSharedContainer, SharedContainerMutability};
use crate::shared_wrappers::shared::ensure_native;
use crate::values::core_values::native::DatexNative;
use crate::values::value::Value;
use crate::values::value_container::ValueContainer;
use core::cell::{Ref, RefMut};
use core::ops::Receiver;

#[derive(Debug, PartialEq, Eq)]
pub struct Shared<T: DatexNative + ?Sized> {
    container: OwnedSharedContainer,
    _phantom_t: core::marker::PhantomData<T>,
}

impl<T: DatexNative + ?Sized> Receiver for Shared<T> {
    type Target = T;
}

impl<T: DatexNative> Shared<T> {
    pub fn into_container(self) -> OwnedSharedContainer {
        self.container
    }

    pub fn container(&self) -> &OwnedSharedContainer {
        &self.container
    }

    pub fn borrow(&self) -> Ref<'_, T> {
        Ref::map(self.container.value_container(), |value_container| {
            // assumes T can always be borrowed from the value container,
            // otherwise it will panic
            T::try_borrow_from_value_container(value_container).unwrap()
        })
    }

    pub fn borrow_mut(&mut self) -> SharedMutAccess<'_, T> {
        SharedMutAccess::new(
            RefMut::map(self.container.value_container_mut(), |value_container| {
                // assumes T can always be borrowed from the value container,
                // otherwise it will panic
                T::try_borrow_mut_from_value_container(value_container).unwrap()
            }),
            self.container(),
        )
    }
}

impl<T: DatexNative + 'static> Shared<T> {
    pub fn try_new(
        value: Box<T>,
        address_provider: &mut SelfOwnedPointerAddressProvider,
        cache: &mut SharedReferencesCache,
    ) -> Result<Self, ()> {
        let value_container = ValueContainer::from(Value::native(*value));
        Ok(Self {
            container: OwnedSharedContainer::new_with_inferred_allowed_type(
                value_container,
                SharedContainerMutability::Mutable,
                address_provider,
                cache,
            ),
            _phantom_t: core::marker::PhantomData,
        })
    }
}

impl<T: DatexNative + 'static> Shared<T> {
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
            ),
            _phantom_t: core::marker::PhantomData,
        }
    }
}

impl<T: DatexNative + 'static> TryFrom<OwnedSharedContainer> for Shared<T> {
    type Error = OwnedSharedContainer;
    fn try_from(container: OwnedSharedContainer) -> Result<Self, Self::Error> {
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

#[cfg(test)]
mod test {
    use crate::runtime::pointer_address_provider::SelfOwnedPointerAddressProvider;
    use crate::shared_values::SharedContainerMutability;

    use crate::prelude::*;
    use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
    use crate::shared_values::OwnedSharedContainer;
    use crate::shared_wrappers::shared::shared_owned::Shared;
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

        let mut shared_string: Shared<String> = Shared::try_from(shared_container).unwrap();
        assert_eq!(shared_string.borrow().as_str(), "Hello DATEX");

        *shared_string.borrow_mut() = "Hello DATEX!".to_string();
        assert_eq!(shared_string.borrow().as_str(), "Hello DATEX!");
    }
}
