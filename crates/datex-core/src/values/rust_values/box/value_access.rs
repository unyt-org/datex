use crate::prelude::*;
use crate::shared_values::errors::AccessError;
use crate::traits::value_access::ValueAccess;
use crate::values::value_container::ValueContainer;
use crate::values::value_container::borrowed_value_container::{BorrowedValueContainer, BorrowedValueContainerMut};

impl<T: ValueAccess> ValueAccess for Box<T> {
    fn try_get_property(&self, key: &ValueContainer) -> Result<BorrowedValueContainer<'_>, AccessError> {
        (**self).try_get_property(key)
    }
    fn try_get_property_mut(&mut self, key: &ValueContainer) -> Result<BorrowedValueContainerMut<'_>, AccessError> {
        (**self).try_get_property_mut(key)
    }
}
