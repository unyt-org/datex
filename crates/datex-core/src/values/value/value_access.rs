use crate::shared_values::errors::AccessError;
use crate::traits::value_access::ValueAccess;
use crate::values::value::Value;
use crate::values::value_container::ValueContainer;
use crate::values::value_container::borrowed_value_container::{BorrowedValueContainer, BorrowedValueContainerMut};

impl ValueAccess for Value {
    fn try_get_property(&self, key: &ValueContainer) -> Result<BorrowedValueContainer<'_>, AccessError> {
        match &self {
            Value::Core(core) => core.try_get_property(key),
            Value::Native(native) => native.try_get_property(key),
        }
    }

    fn try_get_property_mut(&mut self, key: &ValueContainer) -> Result<BorrowedValueContainerMut<'_>, AccessError> {
        match self {
            Value::Core(core) => core.try_get_property_mut(key),
            Value::Native(native) => native.try_get_property_mut(key),
        }
    }
}
