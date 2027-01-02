use crate::ast::expressions::RegularExpressionData;
use crate::traits::to_datex_expression_data::ToDatexExpressionData;
use crate::values::value::borrowed_value::{BorrowedValue, BorrowedValueMut};

impl ToDatexExpressionData for BorrowedValue<'_> {
    fn to_datex_expression_data(&self) -> RegularExpressionData {
        match self {
            BorrowedValue::Core(core_value) => core_value.to_datex_expression_data(),
            BorrowedValue::Native(native_value) => native_value.to_datex_expression_data(),
        }
    }
}

impl ToDatexExpressionData for BorrowedValueMut<'_> {
    fn to_datex_expression_data(&self) -> RegularExpressionData {
        match self {
            BorrowedValueMut::Core(core_value) => core_value.to_datex_expression_data(),
            BorrowedValueMut::Native(native_value) => native_value.to_datex_expression_data(),
        }
    }
}
