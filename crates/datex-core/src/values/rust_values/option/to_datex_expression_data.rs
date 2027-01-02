use crate::ast::expressions::RegularExpressionData;
use crate::traits::to_datex_expression_data::ToDatexExpressionData;

impl<T> ToDatexExpressionData for Option<T>
where
    T: ToDatexExpressionData,
{
    fn to_datex_expression_data(&self) -> RegularExpressionData {
        match self {
            Some(value) => value.to_datex_expression_data(),
            None => RegularExpressionData::Null,
        }
    }
}
