use crate::prelude::*;
use crate::traits::try_clone::TryClone;
use crate::values::core_value::CoreValue;
use crate::values::value::Value;

impl TryClone for String {
    fn try_clone(&self) -> Result<Value, ()> {
        Ok(CoreValue::Text(self.clone().into()).into())
    }
}
