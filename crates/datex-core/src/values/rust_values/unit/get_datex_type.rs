use crate::{
    runtime::cache::shared_references_cache::SharedReferencesCache,
    traits::get_datex_type::GetDatexType,
    types::{
        r#type::Type, type_definition_with_metadata::TypeDefinitionWithMetadata,
    },
};

impl GetDatexType for () {
    fn datex_type(_memory: &mut SharedReferencesCache) -> Type {
        Type::Definition(TypeDefinitionWithMetadata::unit())
    }
}
