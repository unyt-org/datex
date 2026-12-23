use crate::ast::expressions::RegularExpressionData;
use crate::ast::spanned::Spanned;
use crate::traits::to_datex_expression_data::ToDatexExpressionData;
use crate::values::core_values::map::Map;

impl ToDatexExpressionData for Map {
    fn to_datex_expression_data(&self) -> RegularExpressionData {
        RegularExpressionData::Map(crate::ast::expressions::Map::new(
            self.iter()
                .map(|(key, value)| {
                    (
                        key.to_datex_expression_data().with_default_span(),
                        value.to_datex_expression_data().with_default_span(),
                    )
                })
                .collect(),
        ))
    }
}
