use crate::ast::expressions::NormalExpressionData;
use crate::traits::to_datex_expression_data::ToDatexExpressionData;
use crate::values::core_values::decimal::Decimal;

impl ToDatexExpressionData for Decimal {
    fn to_datex_expression_data(&self) -> NormalExpressionData {
        NormalExpressionData::Decimal(self.clone())
    }
}
