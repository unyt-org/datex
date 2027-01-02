use crate::ast::expressions::{GenericAccess, TypeExpressionData};
use crate::ast::spanned::Spanned;
use crate::libs::core::type_id::CoreLibBaseTypeId;
use crate::prelude::*;
use crate::traits::to_type_expression_data::ToTypeExpressionData;
use crate::types::type_definition::generic::GenericTypeDefinition;

impl ToTypeExpressionData for GenericTypeDefinition {
    fn to_type_expression_data(&self) -> TypeExpressionData {
        match self {
            GenericTypeDefinition::StreamSource(ty) => TypeExpressionData::GenericAccess(GenericAccess::new(
                "StreamSource".into(),
                vec![ty.0.to_type_expression_data().with_default_span()],
            )),
            GenericTypeDefinition::StreamSink(ty) => TypeExpressionData::GenericAccess(GenericAccess::new(
                "StreamSink".into(),
                vec![ty.0.to_type_expression_data().with_default_span()],
            )),
            GenericTypeDefinition::List(ty) => TypeExpressionData::GenericAccess(GenericAccess::new(
                "List".into(),
                vec![ty.0.to_type_expression_data().with_default_span()],
            )),
            GenericTypeDefinition::Map(map_type) => TypeExpressionData::GenericAccess(GenericAccess::new(
                "Map".into(),
                vec![
                    map_type.key_type.to_type_expression_data().with_default_span(),
                    map_type.value_type.to_type_expression_data().with_default_span(),
                ],
            )),
            GenericTypeDefinition::Range(range_type) => TypeExpressionData::GenericAccess(GenericAccess::new(
                "Range".into(),
                vec![
                    range_type.start.to_type_expression_data().with_default_span(),
                    range_type.end.to_type_expression_data().with_default_span(),
                ],
            )),
            _ => TypeExpressionData::GetCoreLibType(CoreLibBaseTypeId::Any.into()),
        }
    }
}
