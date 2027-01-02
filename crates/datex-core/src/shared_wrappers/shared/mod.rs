pub mod shared_owned;
pub mod shared_ref;
pub mod to_shared;

use crate::values::core_values::native::DatexNative;
use crate::values::value::Value;
use crate::values::value_container::ValueContainer;

/// Ensures that the local value in the [ValueContainer] can be borrowed as `T`.
///
/// If not, the value is converted into `T` in place (e.g. a
/// [StreamSource<ValueContainer>] is replaced with a native [StreamSource<T>]).
/// No DATEX updates are triggered.
///
/// Returns false if the value cannot be converted, leaving it unchanged.
///
/// TODO: remove once e.g. StreamSources are generically typed as runtime
/// values, then this is no longer needed
pub(crate) fn ensure_native<T: DatexNative + 'static>(value_container: &mut ValueContainer) -> bool {
    if T::try_borrow_from_value_container(value_container).is_ok() {
        return true;
    }
    let ValueContainer::Local(value) = value_container else {
        return false;
    };
    let classification = match value {
        Value::Core(core) => core.classification.clone(),
        Value::Native(native) => native.classification.clone(),
    };
    let original = ValueContainer::Local(core::mem::replace(value, Value::null()));
    match T::try_from_value_container(original) {
        Ok(converted) => {
            let mut converted = Value::native(converted);
            if let Value::Native(native) = &mut converted {
                native.classification = classification;
            }
            *value_container = ValueContainer::Local(converted);
            true
        }
        Err(original) => {
            *value_container = original;
            false
        }
    }
}
