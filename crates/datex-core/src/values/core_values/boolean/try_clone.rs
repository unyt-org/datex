use crate::traits::try_clone::TryClone;
use crate::values::core_value::CoreValue;
use crate::values::core_values::boolean::Boolean;
use crate::values::value::Value;

impl TryClone for Boolean {
    fn try_clone(&self) -> Result<Value, ()> {
        Ok(CoreValue::Boolean(self.clone()).into())
    }
}
