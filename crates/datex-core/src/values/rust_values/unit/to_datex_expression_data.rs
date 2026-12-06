use crate::{
    ast::expressions::NormalExpressionData,
    traits::to_datex_expression_data::ToDatexExpressionData,
};

impl ToDatexExpressionData for () {
    fn to_datex_expression_data(&self) -> NormalExpressionData {
        NormalExpressionData::Null
    }
}
