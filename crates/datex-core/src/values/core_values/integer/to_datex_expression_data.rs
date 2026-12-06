use crate::ast::expressions::NormalExpressionData;
use crate::traits::to_datex_expression_data::ToDatexExpressionData;
use crate::values::core_values::integer::Integer;

impl ToDatexExpressionData for Integer {
    fn to_datex_expression_data(&self) -> NormalExpressionData {
        NormalExpressionData::Integer(self.clone())
    }
}
