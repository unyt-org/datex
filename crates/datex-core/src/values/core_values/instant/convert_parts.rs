use crate::prelude::*;
use crate::traits::convert_parts::{FromParts, HasPartsKind, IntoParts};
use crate::traits::convert_value_container::ConvertValueContainer;
use crate::values::core_values::instant::Instant;
use crate::values::value_container::ValueContainer;

impl IntoParts for Instant {
    fn try_into_single_value<'a>(self: Box<Self>) -> Result<ValueContainer, ()>
    where
        Self: 'a,
    {
        Ok(self.to_value_container())
    }
}
impl FromParts for Instant {
    fn try_from_single_value_with_tag(value: ValueContainer, _tag: Option<&str>) -> Result<Self, ()>
    where
        Self: Sized,
    {
        Self::try_from_value_container(value).map_err(|_| ())
    }
}
impl HasPartsKind for Instant {}
