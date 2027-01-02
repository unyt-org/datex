//! Conversion of incoming [ValueContainer] arguments into the Rust parameter
//! types of `#[datex]` functions
use crate::traits::convert_parts::FromParts;
use crate::traits::convert_value_container::ConvertValueContainer;
use crate::values::value_container::ValueContainer;
use core::marker::PhantomData;

pub struct ArgConverter<T>(PhantomData<T>);

impl<T> ArgConverter<T> {
    #[allow(clippy::new_without_default)]
    pub const fn new() -> Self {
        Self(PhantomData)
    }
}

/// For types `T: FromParts`: downcast, then structural conversion.
pub trait ConvertArgWithParts<T> {
    fn convert_arg(&self, value: ValueContainer) -> Result<T, ()>;
}

impl<T: ConvertValueContainer + FromParts> ConvertArgWithParts<T> for ArgConverter<T> {
    fn convert_arg(&self, value: ValueContainer) -> Result<T, ()> {
        T::try_convert_from_value_container(value)
    }
}

/// For types without [FromParts]: direct downcast only.
pub trait ConvertArgDowncast<T> {
    fn convert_arg(&self, value: ValueContainer) -> Result<T, ()>;
}

impl<T: ConvertValueContainer> ConvertArgDowncast<T> for &ArgConverter<T> {
    fn convert_arg(&self, value: ValueContainer) -> Result<T, ()> {
        T::try_from_value_container(value).map_err(|_| ())
    }
}
