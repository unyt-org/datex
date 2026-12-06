use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::shared_values::errors::AccessError;
use crate::traits::local_child_path_resolver::LocalChildPathResolver;
use crate::value_updates::errors::UpdateError::{self};
use crate::value_updates::update_data::*;
use crate::value_updates::update_handler::{UpdateCallbackDataAccess, UpdateHandlerImpl};
use crate::values::core_values::native::{DatexNative, DatexNativeOps};
use crate::values::value_container::ValueContainer;
use core::any::Any;
use core::cell::RefCell;

impl DatexNative for () {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
impl DatexNativeOps for () {}
impl LocalChildPathResolver for () {}

impl UpdateCallbackDataAccess for () {}
impl UpdateHandlerImpl for () {
    fn try_set_entry(
        &mut self,
        _data: SetEntryUpdateData,
        _cache: &RefCell<SharedReferencesCache>,
    ) -> Result<Option<ValueContainer>, UpdateError> {
        Err(UpdateError::access_error(AccessError::InvalidOperation(
            "Cannot set entry on null value".to_string(),
        )))
    }
    fn try_delete_entry(
        &mut self,
        _data: DeleteEntryUpdateData,
        _cache: &RefCell<SharedReferencesCache>,
    ) -> Result<ValueContainer, UpdateError> {
        Err(UpdateError::access_error(AccessError::InvalidOperation(
            "Cannot delete entry from null value".to_string(),
        )))
    }
    fn try_append_entry(
        &mut self,
        _data: AppendEntryUpdateData,
        _cache: &RefCell<SharedReferencesCache>,
    ) -> Result<(), UpdateError> {
        Err(UpdateError::access_error(AccessError::InvalidOperation(
            "Cannot append entry to null value".to_string(),
        )))
    }
    fn try_clear(&mut self, _cache: &RefCell<SharedReferencesCache>) -> Result<ValueContainer, UpdateError> {
        Err(UpdateError::access_error(AccessError::InvalidOperation(
            "Cannot clear null value".to_string(),
        )))
    }
    fn try_list_splice(
        &mut self,
        _data: ListSpliceUpdateData,
        _cache: &RefCell<SharedReferencesCache>,
    ) -> Result<Vec<ValueContainer>, UpdateError> {
        Err(UpdateError::access_error(AccessError::InvalidOperation(
            "Cannot list splice null value".to_string(),
        )))
    }
    fn try_increment(
        &mut self,
        _data: IncrementUpdateData,
        _cache: &RefCell<SharedReferencesCache>,
    ) -> Result<(), UpdateError> {
        Err(UpdateError::access_error(AccessError::InvalidOperation(
            "Cannot increment null value".to_string(),
        )))
    }
    fn try_decrement(
        &mut self,
        _data: DecrementUpdateData,
        _cache: &RefCell<SharedReferencesCache>,
    ) -> Result<(), UpdateError> {
        Err(UpdateError::access_error(AccessError::InvalidOperation(
            "Cannot decrement null value".to_string(),
        )))
    }
}
