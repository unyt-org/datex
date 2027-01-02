use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::value_updates::errors::UpdateError;
use crate::value_updates::update_data::AppendEntryUpdateData;
use crate::value_updates::update_handler::{UpdateCallbackDataAccess, UpdateHandlerImpl};
use crate::values::core_values::native::DatexNativeBase;
use crate::values::core_values::stream_source::StreamSource;
use core::cell::RefCell;

impl<T: DatexNativeBase + 'static> UpdateCallbackDataAccess for StreamSource<T> {}
impl<T: DatexNativeBase + 'static> UpdateHandlerImpl for StreamSource<T> {
    fn try_append_entry(
        &mut self,
        data: AppendEntryUpdateData,
        _cache: &RefCell<SharedReferencesCache>,
    ) -> Result<(), UpdateError> {
        if let StreamSource::FromDatexUpdates { sender, .. } = self {
            sender
                .start_send(T::try_convert_from_value_container(data.value).map_err(|_| UpdateError::InvalidUpdate)?)
                .map_err(|_| UpdateError::InvalidUpdate)
        } else {
            Err(UpdateError::InvalidUpdate)
        }
    }
}
