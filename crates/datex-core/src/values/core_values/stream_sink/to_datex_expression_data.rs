use crate::ast::expressions::RegularExpressionData;
use crate::traits::to_datex_expression_data::ToDatexExpressionData;
use crate::values::core_values::stream_sink::StreamSink;

impl<T> ToDatexExpressionData for StreamSink<T>
where
    T: ToDatexExpressionData,
{
    fn to_datex_expression_data(&self) -> RegularExpressionData {
        RegularExpressionData::StreamSink
    }
}
