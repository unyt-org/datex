use crate::ast::expressions::NormalExpressionData;
use crate::traits::to_datex_expression_data::ToDatexExpressionData;
use crate::values::core_values::boolean::Boolean;

impl ToDatexExpressionData for Boolean {
    fn to_datex_expression_data(&self) -> NormalExpressionData {
        NormalExpressionData::Boolean(self.clone())
    }
}
