use crate::traits::try_clone::TryClone;
use crate::values::core_value::CoreValue;
use crate::values::core_values::list::List;
use crate::values::value::Value;

impl TryClone for List {
    fn try_clone(&self) -> Result<Value, ()> {
        Ok(CoreValue::List(self.clone()).into())
    }
}
