pub mod classification;
mod convert_parts;
mod convert_value;
mod datex_hash;
pub mod datex_native;
mod datex_native_structural;
mod get_core_lib_type_id;
pub mod get_datex_type;
mod iter_parts;
pub mod serde_dif;
#[cfg(feature = "ast")]
mod to_datex_expression_data;
mod to_instructions;
mod update_handler;
mod value_access;

#[cfg(test)]
mod tests {
    use crate::prelude::*;
    use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
    use crate::types::r#type::Type;
    use crate::types::type_definition::collection::CollectionTypeDefinition;
    use crate::types::type_definition::collection::type_definition::ListCollectionTypeDefinition;
    use crate::values::value::Value;

    use crate::libs::core::type_id::CoreLibBaseTypeId;
    use crate::traits::get_datex_type::GetDatexType;
    use crate::types::type_definition::TypeDefinition;
    use crate::values::core_values::integer::Integer;

    #[test]
    fn to_value() {
        let vec = vec![Integer::new(1), Integer::new(2), Integer::new(3)];
        let vec_clone = vec.clone();
        let value: Value = Value::new(vec);
        assert_eq!(value.try_into_value::<Vec<Integer>>(), Ok(vec_clone));
    }

    #[test]
    fn datex_type() {
        let vec_type = Vec::<Integer>::datex_type(&mut SharedReferencesCache::default());
        vec_type.with_collapsed_type_definition(|td| {
            assert!(matches!(
                td,
                TypeDefinition::Collection(CollectionTypeDefinition::List(
                    ListCollectionTypeDefinition(inner_type)
                )) if **inner_type == Type::Definition(TypeDefinition::CoreType(CoreLibBaseTypeId::Integer.into()).into())
            ));
        });
    }
}
