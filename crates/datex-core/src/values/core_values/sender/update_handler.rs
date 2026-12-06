use crate::value_updates::update_handler::{UpdateCallbackDataAccess, UpdateHandlerImpl};
use crate::values::core_values::native::DatexNativeBase;
use crate::values::core_values::sender::Sender;

impl<T: DatexNativeBase + 'static> UpdateCallbackDataAccess for Sender<T> {}
impl<T: DatexNativeBase + 'static> UpdateHandlerImpl for Sender<T> {}
