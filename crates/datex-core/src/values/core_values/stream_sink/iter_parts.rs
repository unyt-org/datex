use crate::traits::convert_value_container::ConvertValueContainer;
use crate::traits::iter_parts::IterParts;
use crate::values::core_values::stream_sink::StreamSink;

impl<T: ConvertValueContainer> IterParts for StreamSink<T> {}
