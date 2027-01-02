use crate::traits::classification::Classification;
use crate::values::core_values::native::DatexNativeBase;
use crate::values::core_values::stream_sink::StreamSink;

impl<T> Classification for StreamSink<T> where T: DatexNativeBase + 'static {}
