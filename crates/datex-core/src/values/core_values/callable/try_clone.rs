use crate::traits::try_clone::TryClone;
use crate::values::core_value::CoreValue;
use crate::values::core_values::callable::Callable;
use crate::values::value::Value;

impl TryClone for Callable {
    fn try_clone(&self) -> Result<Value, ()> {
        Ok(CoreValue::Callable(self.clone()).into())
    }
}
