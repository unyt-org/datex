use crate::traits::convert_value::ConvertValue;
use crate::utils::goat::Goat;
use crate::utils::goat_mut::GoatMut;
use crate::values::core_value::CoreValue;
use crate::values::core_value_with_classification::CoreValueWithClassification;
use crate::values::core_values::native::DatexNativeBase;
use crate::values::core_values::stream_source::{StreamSource, ValueContainerStreamSource};
use crate::values::value::Value;
use crate::values::value::borrowed_value::{BorrowedValue, BorrowedValueMut};
impl<T: DatexNativeBase + 'static> ConvertValue for StreamSource<T> {
    fn to_value(self) -> Value {
        Value::native(self)
    }
    fn try_from_value(value: Value) -> Result<Self, Value> {
        match value {
            // Replace an existing StreamSource<ValueContainer> with a new
            // StreamSource<T>. When the streamed values are not T, this is
            // noticed as soon as the first value is received
            Value::Native(native) => match native.try_into_value() {
                Ok(value) => Ok(value),
                Err(native) if native.as_any().is::<ValueContainerStreamSource>() => Ok(Self::new_with_datex_updates()),
                Err(native) => Err(Value::Native(native)),
            },
            Value::Core(CoreValueWithClassification {
                inner: CoreValue::StreamSource(_),
                ..
            }) => Ok(Self::new_with_datex_updates()),
            _ => Err(value),
        }
    }

    fn try_borrow_from_value(value: &Value) -> Result<&Self, ()> {
        match value {
            Value::Native(native) => native.try_as().ok_or(()),
            _ => Err(()),
        }
    }

    fn try_borrow_mut_from_value(value: &mut Value) -> Result<&mut Self, ()> {
        match value {
            Value::Native(native) => native.try_as_mut().ok_or(()),
            _ => Err(()),
        }
    }
}

impl<'a, T: DatexNativeBase + 'static> TryFrom<BorrowedValue<'a>> for Goat<'a, StreamSource<T>> {
    type Error = ();
    fn try_from(value: BorrowedValue<'a>) -> Result<Self, Self::Error> {
        match value {
            BorrowedValue::Native(native) => native
                .filter_map(|v| v.as_any().downcast_ref::<StreamSource<T>>())
                .ok_or(()),
            _ => Err(()),
        }
    }
}

impl<'a, T: DatexNativeBase + 'static> TryFrom<BorrowedValueMut<'a>> for GoatMut<'a, StreamSource<T>> {
    type Error = ();
    fn try_from(value: BorrowedValueMut<'a>) -> Result<Self, Self::Error> {
        match value {
            BorrowedValueMut::Native(native) => native
                .filter_map(|v| v.as_any_mut().downcast_mut::<StreamSource<T>>())
                .ok_or(()),
            _ => Err(()),
        }
    }
}
