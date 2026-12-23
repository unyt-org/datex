use crate::traits::convert_value_container::ConvertValueContainer;
use crate::traits::iter_parts::IterParts;
use crate::values::core_values::stream_source::StreamSource;

impl<T: ConvertValueContainer> IterParts for StreamSource<T> {}
