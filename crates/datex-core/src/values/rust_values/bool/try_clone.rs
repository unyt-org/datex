use crate::traits::try_clone::TryClone;
use crate::values::core_value::CoreValue;
use crate::values::core_values::boolean::Boolean;
use crate::values::value::Value;

impl TryClone for bool {
    fn try_clone(&self) -> Result<Value, ()> {
        Ok(CoreValue::Boolean(Boolean(*self)).into())
    }
}
