use crate::value_updates::update_handler::{UpdateCallbackDataAccess, UpdateHandlerImpl};
use crate::values::core_values::native::DatexNativeBase;
use crate::values::core_values::stream_sink::StreamSink;

impl<T: DatexNativeBase + 'static> UpdateCallbackDataAccess for StreamSink<T> {}
impl<T: DatexNativeBase + 'static> UpdateHandlerImpl for StreamSink<T> {}
