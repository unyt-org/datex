use crate::traits::try_clone::TryClone;
use crate::values::core_value::CoreValue;
use crate::values::core_values::decimal::Decimal;
use crate::values::value::Value;

impl TryClone for Decimal {
    fn try_clone(&self) -> Result<Value, ()> {
        Ok(CoreValue::Decimal(self.clone()).into())
    }
}
