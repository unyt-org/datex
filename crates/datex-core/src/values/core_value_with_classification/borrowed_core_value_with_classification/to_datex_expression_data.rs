use crate::ast::expressions::{EntityValueExpression, RegularExpressionData, Tagged};
use crate::ast::spanned::Spanned;
use crate::traits::to_datex_expression_data::ToDatexExpressionData;
use crate::values::core_value_with_classification::borrowed_core_value_with_classification::{
    BorrowedCoreValueWithClassification, BorrowedCoreValueWithClassificationMut,
};
use crate::values::value::value_classification::{ValueClassification, ValueTag};
use log::warn;

impl<'a> ToDatexExpressionData for BorrowedCoreValueWithClassification<'a> {
    fn to_datex_expression_data(&self) -> RegularExpressionData {
        let core_value_expression = self.inner.to_datex_expression_data();
        classification_expression(core_value_expression, &self.classification)
    }
}

impl<'a> ToDatexExpressionData for BorrowedCoreValueWithClassificationMut<'a> {
    fn to_datex_expression_data(&self) -> RegularExpressionData {
        let core_value_expression = self.inner.to_datex_expression_data();
        classification_expression(core_value_expression, &self.classification)
    }
}

fn classification_expression(
    mut expression: RegularExpressionData,
    classification: &ValueClassification,
) -> RegularExpressionData {
    if classification.is_unclassified() {
        return expression;
    }

    if !classification.impls.is_empty() {
        warn!("TODO: classification.impls is not empty, but this is not yet supported in to_datex_expression_data");
    }

    if let Some(ValueTag { name: tag, is_empty }) = &classification.tag {
        expression = RegularExpressionData::Tag(Tagged {
            tag: tag.clone(),
            expression: if !is_empty {
                Some(expression.with_default_span())
            } else {
                None
            },
        });
    }

    if let Some(entity_type) = &classification.entity_type {
        let name = entity_type.entity_definition().name.clone();
        expression = RegularExpressionData::EntityValue(EntityValueExpression {
            entity_name: name,
            entity_address: Some(entity_type.pointer_address()),
            value: expression.with_default_span(),
        })
    }

    expression
}
