use core::cell::RefCell;

use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::value_updates::errors::UpdateError;
use crate::value_updates::update_data::UpdateOperation;
use crate::value_updates::update_handler::{
    InternalMutabilityUpdateHandler, UpdateCallbackData, UpdateCallbackDataAccess, UpdateHandlerImpl, UpdateResult,
};
use crate::value_updates::update_source::UpdateSource;
use crate::values::core_value::CoreValue;
use crate::values::core_value_with_classification::CoreValueWithClassification;

impl InternalMutabilityUpdateHandler for CoreValueWithClassification {
    fn set_update_callback_data(&mut self, observe_data: Option<UpdateCallbackData>) {
        match &mut self.inner {
            CoreValue::Map(map) => map.set_update_callback_data(observe_data),
            CoreValue::List(list) => list.set_update_callback_data(observe_data),
            _ => {}
        }
    }
}

impl UpdateCallbackDataAccess for CoreValueWithClassification {
    fn get_update_callback_data(&self) -> Option<&UpdateCallbackData> {
        match &self.inner {
            CoreValue::Map(map) => map.get_update_callback_data(),
            CoreValue::List(list) => list.get_update_callback_data(),
            _ => None,
        }
    }
}

impl UpdateHandlerImpl for CoreValueWithClassification {
    /// Tries to update the value with the given operation.
    /// If a path first needs to be resolved, use
    /// [Value::try_update_collapsed_local_inner]
    fn try_update(
        &mut self,
        operation: UpdateOperation,
        source: Option<UpdateSource>,
        cache: &RefCell<SharedReferencesCache>,
    ) -> UpdateResult {
        match &mut self.inner {
            // collections
            CoreValue::Map(map) => map.try_update(operation, source, cache),
            CoreValue::List(list) => list.try_update(operation, source, cache),
            CoreValue::Integer(integer) => integer.try_update(operation, source, cache),
            CoreValue::Decimal(decimal) => decimal.try_update(operation, source, cache),
            CoreValue::TypedInteger(integer) => integer.try_update(operation, source, cache),
            CoreValue::TypedDecimal(decimal) => decimal.try_update(operation, source, cache),
            CoreValue::StreamSource(receiver) => receiver.try_update(operation, source, cache),
            _ => Err(UpdateError::InvalidUpdate),
        }
    }
}
