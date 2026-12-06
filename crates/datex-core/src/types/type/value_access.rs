use crate::prelude::*;
use crate::shared_values::errors::AccessError;
use crate::traits::value_access::ValueAccess;
use crate::types::r#type::Type;
use crate::values::value_container::ValueContainer;
use crate::values::value_container::borrowed_value_container::BorrowedValueContainer;

impl ValueAccess for Type {
    fn try_get_property(&self, key: &ValueContainer) -> Result<BorrowedValueContainer<'_>, AccessError> {
        match self {
            Type::Entity(entity) => entity.try_get_property(key),
            _ => Err(AccessError::InvalidOperation("Cannot get property".to_string())),
        }
    }
}
