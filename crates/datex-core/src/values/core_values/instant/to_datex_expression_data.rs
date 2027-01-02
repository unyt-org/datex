use crate::ast::expressions::RegularExpressionData;
use crate::traits::to_datex_expression_data::ToDatexExpressionData;
use crate::values::core_values::instant::Instant;

impl ToDatexExpressionData for Instant {
    fn to_datex_expression_data(&self) -> RegularExpressionData {
        RegularExpressionData::Instant(*self)
    }
}
