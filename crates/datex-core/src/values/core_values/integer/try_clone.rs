use crate::traits::try_clone::TryClone;
use crate::values::core_value::CoreValue;
use crate::values::core_values::integer::Integer;
use crate::values::value::Value;

impl TryClone for Integer {
    fn try_clone(&self) -> Result<Value, ()> {
        Ok(CoreValue::Integer(self.clone()).into())
    }
}
