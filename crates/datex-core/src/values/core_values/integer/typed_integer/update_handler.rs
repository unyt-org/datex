use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::value_updates::update_data::IncrementUpdateData;
use crate::values::core_values::integer::typed_integer::TypedInteger;

use crate::value_updates::errors::UpdateError;
use crate::value_updates::update_data::DecrementUpdateData;
use crate::value_updates::update_handler::{UpdateCallbackData, UpdateCallbackDataAccess, UpdateHandlerImpl};
use core::cell::RefCell;
use core::ops::{AddAssign, SubAssign};
use core::result::Result;

impl UpdateCallbackDataAccess for TypedInteger {
    fn get_update_callback_data(&self) -> Option<&UpdateCallbackData> {
        None
    }
}

impl UpdateHandlerImpl for TypedInteger {
    fn try_increment(
        &mut self,
        data: IncrementUpdateData,
        _cache: &RefCell<SharedReferencesCache>,
    ) -> Result<(), UpdateError> {
        let value = data.value.try_as::<TypedInteger>().ok_or(UpdateError::InvalidUpdate)?;

        self.add_assign(value.clone());

        Ok(())
    }
    fn try_decrement(
        &mut self,
        data: DecrementUpdateData,
        _cache: &RefCell<SharedReferencesCache>,
    ) -> Result<(), UpdateError> {
        let value = data.value.try_as::<TypedInteger>().ok_or(UpdateError::InvalidUpdate)?;
        self.sub_assign(value.clone());
        Ok(())
    }
}
