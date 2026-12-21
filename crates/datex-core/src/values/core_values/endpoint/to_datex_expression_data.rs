use crate::ast::expressions::RegularExpressionData;
use crate::traits::to_datex_expression_data::ToDatexExpressionData;
use crate::values::core_values::endpoint::Endpoint;

impl ToDatexExpressionData for Endpoint {
    fn to_datex_expression_data(&self) -> RegularExpressionData {
        RegularExpressionData::Endpoint(self.clone())
    }
}
