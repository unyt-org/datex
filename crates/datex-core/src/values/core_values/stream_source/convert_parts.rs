use crate::traits::convert_parts::{FromParts, HasPartsKind, IntoParts, PartsKind};
use crate::traits::convert_value_container::ConvertValueContainer;
use crate::values::core_values::stream_source::StreamSource;

impl<T> HasPartsKind for StreamSource<T> {
    fn parts_kind(&self) -> PartsKind {
        PartsKind::None
    }
}
impl<T: ConvertValueContainer> IntoParts for StreamSource<T> {}

impl<T: ConvertValueContainer + FromParts> FromParts for StreamSource<T> {}
