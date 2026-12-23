use crate::ast::expressions::RegularExpressionData;
use crate::traits::to_datex_expression_data::ToDatexExpressionData;

impl ToDatexExpressionData for () {
    fn to_datex_expression_data(&self) -> RegularExpressionData {
        RegularExpressionData::Null
    }
}
