use crate::ast::expressions::RegularExpressionData;
use crate::traits::to_datex_expression_data::ToDatexExpressionData;
use crate::values::core_values::decimal::typed_decimal::TypedDecimal;

impl ToDatexExpressionData for TypedDecimal {
    fn to_datex_expression_data(&self) -> RegularExpressionData {
        RegularExpressionData::TypedDecimal(self.clone())
    }
}
