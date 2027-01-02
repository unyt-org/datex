use crate::ast::expressions::RegularExpressionData;
use crate::traits::to_datex_expression_data::ToDatexExpressionData;
use crate::values::core_values::boolean::Boolean;

impl ToDatexExpressionData for Boolean {
    fn to_datex_expression_data(&self) -> RegularExpressionData {
        RegularExpressionData::Boolean(self.clone())
    }
}
