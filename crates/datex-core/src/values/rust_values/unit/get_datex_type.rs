use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::traits::get_datex_type::GetDatexType;
use crate::types::r#type::Type;
use crate::types::type_definition_with_metadata::TypeDefinitionWithMetadata;

impl GetDatexType for () {
    fn datex_type(_memory: &mut SharedReferencesCache) -> Type {
        Type::Definition(TypeDefinitionWithMetadata::unit())
    }
}
