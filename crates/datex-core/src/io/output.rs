use crate::shared_values::OwnedSharedContainer;
use crate::values::core_values::native::DatexNative;
use crate::values::value::Value;

pub trait DatexOutput<T: DatexNative> {
    fn bind_shared_value(container: &OwnedSharedContainer, property: Value);
}
