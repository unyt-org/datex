use crate::ast::expressions::NormalExpressionData;
use crate::traits::to_datex_expression_data::ToDatexExpressionData;
use crate::values::core_values::text::Text;

impl ToDatexExpressionData for Text {
    fn to_datex_expression_data(&self) -> NormalExpressionData {
        NormalExpressionData::Text(self.clone())
    }
}
