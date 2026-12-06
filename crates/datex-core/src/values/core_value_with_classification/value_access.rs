use crate::prelude::*;
use crate::shared_values::errors::{AccessError, KeyNotFoundError};
use crate::traits::value_access::ValueAccess;
use crate::types::r#type::Type;
use crate::utils::goat::Goat;
use crate::values::core_value::CoreValue;
use crate::values::core_value::borrowed_core_value::BorrowedCoreValue;
use crate::values::core_value_with_classification::CoreValueWithClassification;
use crate::values::core_value_with_classification::borrowed_core_value_with_classification::BorrowedCoreValueWithClassification;
use crate::values::value::borrowed_value::BorrowedValue;
use crate::values::value::value_classification::ValueClassification;
use crate::values::value_container::ValueContainer;
use crate::values::value_container::borrowed_value_container::{BorrowedValueContainer, BorrowedValueContainerMut};
use core::cell::Ref;

impl ValueAccess for CoreValueWithClassification {
    fn try_get_property(&self, key: &ValueContainer) -> Result<BorrowedValueContainer<'_>, AccessError> {
        match &self.inner {
            CoreValue::Map(map) => map.try_get_property(key),
            CoreValue::List(list) => list.try_get_property(key),
            CoreValue::Type(Type::Entity(container)) => {
                if let Some(key) = key.try_as::<String>() {
                    let reference = Ref::filter_map(container.entity_definition(), |entity_definition| {
                        entity_definition.try_get_property(key)
                    })
                    .map_err(|_| AccessError::KeyNotFound(KeyNotFoundError::new(key.to_string().into())))?;
                    Ok(BorrowedValueContainer::Local(BorrowedValue::Core(
                        BorrowedCoreValueWithClassification {
                            inner: BorrowedCoreValue::Callable(Goat::Ref(reference)),
                            classification: ValueClassification::new_unclassified(),
                        },
                    )))
                } else {
                    Err(AccessError::InvalidIndexKey)
                }
            }
            _ => {
                // If the value is not a map, we cannot get a property
                Err(AccessError::InvalidOperation("Cannot get property".to_string()))
            }
        }
    }

    fn try_get_property_mut(&mut self, key: &ValueContainer) -> Result<BorrowedValueContainerMut<'_>, AccessError> {
        match &mut self.inner {
            CoreValue::Map(map) => map.try_get_property_mut(key),
            CoreValue::List(list) => list.try_get_property_mut(key),
            _ => {
                // If the value is not a map, we cannot get a property
                Err(AccessError::InvalidOperation("Cannot get property".to_string()))
            }
        }
    }
}
