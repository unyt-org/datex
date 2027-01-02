pub mod convert_value;

use crate::dif::deserialize_serde_context::impl_serde_with_context;
use crate::traits::datex_hash::impl_datex_hash;
use crate::traits::value_access::ValueAccess;
mod to_instructions;
mod try_clone;

impl ValueAccess for bool {}

#[cfg(feature = "ast")]
mod to_datex_expression_data {
    use crate::ast::expressions::RegularExpressionData;
    use crate::traits::to_datex_expression_data::ToDatexExpressionData;
    use crate::values::core_values::boolean::Boolean;

    impl ToDatexExpressionData for bool {
        fn to_datex_expression_data(&self) -> RegularExpressionData {
            RegularExpressionData::Boolean(Boolean(*self))
        }
    }
}
impl_datex_hash!(bool);
impl_serde_with_context!(bool);
