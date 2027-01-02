use crate::ast::expressions::RegularExpressionData;
use crate::prelude::*;
use crate::traits::to_datex_expression_data::ToDatexExpressionData;

impl<T> ToDatexExpressionData for Box<T>
where
    T: ?Sized + ToDatexExpressionData,
{
    fn to_datex_expression_data(&self) -> RegularExpressionData {
        (**self).to_datex_expression_data()
    }
}
