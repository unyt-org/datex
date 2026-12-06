use crate::ast::expressions::NormalExpressionData;
use crate::ast::spanned::Spanned;
use crate::prelude::*;
use crate::traits::to_datex_expression_data::ToDatexExpressionData;

impl<T> ToDatexExpressionData for Vec<T>
where
    T: ToDatexExpressionData,
{
    fn to_datex_expression_data(&self) -> NormalExpressionData {
        NormalExpressionData::List(
            self.iter()
                .map(|v| v.to_datex_expression_data().with_default_span())
                .collect(),
        )
    }
}
