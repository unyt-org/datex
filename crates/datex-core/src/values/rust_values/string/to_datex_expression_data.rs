use crate::ast::expressions::RegularExpressionData;
use crate::prelude::*;
use crate::traits::to_datex_expression_data::ToDatexExpressionData;
use crate::values::core_values::text::Text;

impl ToDatexExpressionData for &str {
    fn to_datex_expression_data(&self) -> RegularExpressionData {
        RegularExpressionData::Text(Text::String(self.to_string()))
    }
}

impl ToDatexExpressionData for String {
    fn to_datex_expression_data(&self) -> RegularExpressionData {
        RegularExpressionData::Text(Text::String(self.clone()))
    }
}
