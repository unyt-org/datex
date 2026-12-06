use crate::traits::try_clone::TryClone;
use crate::values::core_value::CoreValue;
use crate::values::core_values::map::Map;
use crate::values::value::Value;

impl TryClone for Map {
    fn try_clone(&self) -> Result<Value, ()> {
        Ok(CoreValue::Map(self.clone()).into())
    }
}
