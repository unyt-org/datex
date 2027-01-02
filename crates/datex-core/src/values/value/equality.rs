use core::hash::{Hash, Hasher};

use crate::traits::structural_eq::StructuralEq;
use crate::traits::value_eq::ValueEq;
use crate::values::core_value::CoreValue;
use crate::values::core_value_with_classification::CoreValueWithClassification;
use crate::values::core_values::native::DatexNative;
use crate::values::value::Value;
use crate::values::value::borrowed_value::BorrowedValue;
use crate::values::value::value_classification::unresolved_value_classification::UnresolvedValueClassification;
use crate::values::value_container::ValueContainer;
use crate::values::value_container::borrowed_value_container::BorrowedValueContainer;

/// Two values are structurally equal, if their inner values are structurally
/// equal, regardless of the actual_type of the values
impl StructuralEq for Value {
    fn structural_eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Value::Core(core_self), Value::Core(core_other)) => core_self.structural_eq(core_other),
            (Value::Native(native_self), Value::Native(native_other)) => {
                native_self.unresolved_classification() == native_other.unresolved_classification()
                    && native_structural_eq(&**native_self, &**native_other)
            }
            (Value::Core(core), Value::Native(native)) | (Value::Native(native), Value::Core(core)) => {
                core_eq_native(core, native.unresolved_classification(), &**native, true)
            }
        }
    }
}

/// Value equality corresponds to partial equality:
/// Both type and inner value are the same
impl ValueEq for Value {
    fn value_eq(&self, other: &Self) -> bool {
        match (self, other) {
            // core vs core equality
            (Value::Core(core_self), Value::Core(core_other)) => core_self.value_eq(core_other),

            // native vs native equality
            (Value::Native(native_self), Value::Native(native_other)) => native_self.value_eq(native_other),

            // core vs native equality
            (Value::Core(core), Value::Native(native)) | (Value::Native(native), Value::Core(core)) => {
                core_eq_native(core, native.unresolved_classification(), &**native, false)
            }
        }
    }
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            // core vs core equality
            (Value::Core(core_self), Value::Core(core_other)) => core_self.eq(core_other),

            // native vs native equality
            (Value::Native(native_self), Value::Native(native_other)) => native_self.eq(native_other),

            // core vs native equality
            (Value::Core(core), Value::Native(native)) | (Value::Native(native), Value::Core(core)) => {
                core_eq_native(core, native.unresolved_classification(), &**native, false)
            }
        }
    }
}

// TODO: improve native comparisons, reduce redundancy with core values
/// Compares a core value with a native value.
/// Maps and lists are compared by parts, other values by converting the native
/// value to a core value
fn core_eq_native(
    core: &CoreValueWithClassification,
    native_classification: UnresolvedValueClassification,
    native: &dyn DatexNative,
    structural_eq: bool,
) -> bool {
    if native_classification != core.classification.clone().into() {
        return false;
    }

    match &core.inner {
        CoreValue::Map(map) => native.iter_map_parts().is_some_and(|parts| {
            let mut count = 0;
            for (key, value) in parts {
                count += 1;
                let Ok(key) = key.try_clone_to_value_container() else {
                    return false;
                };
                if !map
                    .try_get(&key)
                    .is_ok_and(|v| container_eq_borrowed(v, value, structural_eq))
                {
                    return false;
                }
            }
            count == map.size()
        }),
        CoreValue::List(list) => native.iter_list_parts().is_some_and(|mut parts| {
            list.iter().all(|item| {
                parts
                    .next()
                    .is_some_and(|part| container_eq_borrowed(item, part, structural_eq))
            }) && parts.next().is_none()
        }),
        inner => match native_to_core(native) {
            Some(other) if structural_eq => inner.structural_eq(&other),
            Some(other) => *inner == other,
            None => false,
        },
    }
}

/// Converts a single native value to a core value,
/// e.g. String -> Text, u8 -> TypedInteger, Option<u8> -> TypedInteger or Null.
fn native_to_core(native: &dyn DatexNative) -> Option<CoreValue> {
    match native.try_clone().ok()? {
        Value::Core(core) => Some(core.inner),
        // unwrap e.g. Option<T>
        Value::Native(native) => match native.value.try_into_single_value() {
            Ok(ValueContainer::Local(Value::Core(core))) => Some(core.inner),
            _ => None,
        },
    }
}

/// Compares single values by their core value (e.g. u8 and i32), everything
/// else with dyn_eq
fn native_structural_eq(a: &dyn DatexNative, b: &dyn DatexNative) -> bool {
    match (native_to_core(a), native_to_core(b)) {
        (Some(a), Some(b)) => a.structural_eq(&b),
        _ => a.dyn_eq(b.as_any()),
    }
}

fn container_eq_borrowed(value: &ValueContainer, other: BorrowedValueContainer, structural: bool) -> bool {
    match (value, other) {
        (ValueContainer::Local(Value::Core(core)), BorrowedValueContainer::Local(BorrowedValue::Native(native))) => {
            core_eq_native(core, native.unresolved_classification(), &*native, structural)
        }
        (ValueContainer::Local(Value::Native(a)), BorrowedValueContainer::Local(BorrowedValue::Native(b))) => {
            if structural {
                native_structural_eq(&*a.value, &*b)
            } else {
                a.dyn_eq(b.as_any())
            }
        }
        (value, other) => other.try_clone_to_value_container().is_ok_and(|other| {
            if structural {
                value.structural_eq(&other)
            } else {
                *value == other
            }
        }),
    }
}

impl Eq for Value {}
impl Hash for Value {
    fn hash<H: Hasher>(&self, state: &mut H) {
        match self {
            Value::Core(core) => {
                core.inner.hash(state);
                UnresolvedValueClassification::from(core.classification.clone()).hash(state);
            }
            Value::Native(native) => {
                native.value.datex_hash(state);
                native.unresolved_classification().hash(state);
            }
        }
    }
}
