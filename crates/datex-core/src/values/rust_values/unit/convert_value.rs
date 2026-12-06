use crate::{
    traits::convert_value::ConvertValue,
    values::{
        core_value::CoreValue,
        core_value_with_classification::CoreValueWithClassification,
        core_values::native::NativeCoreValue, value::Value,
    },
};

impl ConvertValue for () {
    fn to_value(self) -> Value {
        CoreValue::Null.into()
    }
    fn try_from_value(value: Value) -> Result<Self, Value> {
        match value {
            // null value, convert to None
            Value::Core(CoreValueWithClassification {
                inner: CoreValue::Null,
                ..
            }) => Ok(()),
            // native "None" value
            Value::Native(NativeCoreValue { value })
                if value.as_any().is::<()>() =>
            {
                Ok(())
            }
            _ => Err(value),
        }
    }

    fn try_borrow_from_value(_value: &Value) -> Result<&Self, ()> {
        Err(())
    }

    fn try_borrow_mut_from_value(_value: &mut Value) -> Result<&mut Self, ()> {
        Err(())
    }
}

impl<'a> TryFrom<&'a Value> for () {
    type Error = ();
    fn try_from(value: &'a Value) -> Result<Self, Self::Error> {
        match value {
            Value::Core(CoreValueWithClassification {
                inner: CoreValue::Null,
                ..
            }) => Ok(()),
            _ => value.try_as::<()>().ok_or(()).map(|e| e.clone()),
        }
    }
}

impl<'a> TryFrom<&'a mut Value> for () {
    type Error = ();
    fn try_from(value: &'a mut Value) -> Result<Self, Self::Error> {
        match value {
            Value::Core(CoreValueWithClassification {
                inner: CoreValue::Null,
                ..
            }) => Ok(()),
            _ => value.try_as::<()>().ok_or(()).copied(),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{
        traits::convert_value::ConvertValue,
        values::{
            core_value::CoreValue,
            core_value_with_classification::CoreValueWithClassification,
            core_values::integer::typed_integer::TypedInteger, value::Value,
        },
    };

    #[test]
    fn to_value_returns_null() {
        let value = ().to_value();

        assert!(matches!(
            value,
            Value::Core(CoreValueWithClassification {
                inner: CoreValue::Null,
                ..
            })
        ));
    }

    #[test]
    fn try_from_null_value() {
        let value = ().to_value();

        assert_eq!(<()>::try_from_value(value), Ok(()));
    }

    #[test]
    fn try_from_native_unit_value() {
        let value = ().to_value();

        // Explicitly construct a native unit value if your
        // Value API supports it.
        let native: Value = ().into();

        assert_eq!(<()>::try_from_value(native), Ok(()));
    }

    #[test]
    fn try_from_non_null_value_fails() {
        let value = TypedInteger::from(42).into();

        assert!(<()>::try_from_value(value).is_err());
    }

    #[test]
    fn try_from_ref_null_value() {
        let value = ().to_value();

        assert!(<()>::try_from(&value).is_ok());
    }

    #[test]
    fn try_from_ref_non_null_value_fails() {
        let value = TypedInteger::from(42).into();

        assert!(<()>::try_from(&value).is_err());
    }

    #[test]
    fn try_from_mut_ref_null_value() {
        let mut value = ().to_value();

        assert!(<()>::try_from(&mut value).is_ok());
    }

    #[test]
    fn try_from_mut_ref_non_null_value_fails() {
        let mut value = TypedInteger::from(42).into();

        assert!(<()>::try_from(&mut value).is_err());
    }

    #[test]
    fn try_borrow_from_value_fails() {
        let value = ().to_value();

        assert!(<()>::try_borrow_from_value(&value).is_err());
    }

    #[test]
    fn try_borrow_mut_from_value_fails() {
        let mut value = ().to_value();

        assert!(<()>::try_borrow_mut_from_value(&mut value).is_err());
    }
}
