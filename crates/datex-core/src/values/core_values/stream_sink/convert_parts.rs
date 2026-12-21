use crate::traits::convert_parts::{FromParts, HasPartsKind, IntoParts, PartsKind};
use crate::traits::convert_value_container::ConvertValueContainer;
use crate::values::core_values::stream_sink::StreamSink;

impl<T> HasPartsKind for StreamSink<T> {
    fn parts_kind(&self) -> PartsKind {
        PartsKind::None
    }
}
impl<T: ConvertValueContainer> IntoParts for StreamSink<T> {}

impl<T: ConvertValueContainer + FromParts> FromParts for StreamSink<T> {}
