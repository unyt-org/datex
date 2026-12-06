use crate::libs::core::type_id::CoreLibBaseTypeId;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::shared_values::{
    ReferenceMutability, ReferencedSharedContainer, SharedContainerMutability, SharedContainerOwnership,
};
use crate::traits::get_datex_type::GetDatexType;
use crate::types::r#type::Type;
use crate::types::type_definition::TypeDefinition;
use crate::types::type_definition_with_metadata::{TypeDefinitionWithMetadata, TypeMetadata};

impl GetDatexType for ReferencedSharedContainer {
    fn datex_type(_context: &mut SharedReferencesCache) -> Type {
        // TODO get the mutability and ownership information, do we want to use
        // an union here or have a unspecified reference metadata here?

        Type::Definition(TypeDefinitionWithMetadata::new(
            TypeDefinition::CoreType(CoreLibBaseTypeId::Any.into()),
            TypeMetadata::Shared {
                mutability: SharedContainerMutability::Mutable,
                ownership: SharedContainerOwnership::Referenced(ReferenceMutability::Immutable),
            },
        ))
    }
}
