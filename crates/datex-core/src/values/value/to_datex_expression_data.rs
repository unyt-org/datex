use crate::ast::expressions::NormalExpressionData;
use crate::traits::to_datex_expression_data::ToDatexExpressionData;
use crate::values::value::Value;
use crate::values::value::borrowed_value::BorrowedValue;

impl ToDatexExpressionData for Value {
    fn to_datex_expression_data(&self) -> NormalExpressionData {
        BorrowedValue::from(self).to_datex_expression_data()
    }
}
