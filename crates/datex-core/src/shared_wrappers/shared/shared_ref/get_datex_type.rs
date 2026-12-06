use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::shared_values::{ReferenceMutability, SharedContainerMutability, SharedContainerOwnership};
use crate::shared_wrappers::shared::shared_ref::SharedRef;
use crate::traits::get_datex_type::GetDatexType;
use crate::types::r#type::Type;
use crate::types::type_definition::TypeDefinition;
use crate::types::type_definition_with_metadata::{TypeDefinitionWithMetadata, TypeMetadata};
use crate::values::core_values::native::DatexNative;

impl<T> GetDatexType for SharedRef<T>
where
    T: DatexNative + GetDatexType,
{
    fn datex_type(context: &mut SharedReferencesCache) -> Type {
        Type::Definition(TypeDefinitionWithMetadata::new(
            TypeDefinition::Box(Box::new(T::datex_type(context))),
            TypeMetadata::Shared {
                mutability: SharedContainerMutability::Mutable,
                ownership: SharedContainerOwnership::Referenced(ReferenceMutability::Mutable), /* TODO: distinguish between mutable and immutable references */
            },
        ))
    }
}
