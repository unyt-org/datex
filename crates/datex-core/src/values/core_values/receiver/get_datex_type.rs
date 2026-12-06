use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::traits::get_datex_type::GetDatexType;
use crate::types::r#type::Type;
use crate::types::type_definition::TypeDefinition;
use crate::types::type_definition::collection::CollectionTypeDefinition;
use crate::types::type_definition::collection::type_definition::ReceiverTypeDefinition;
use crate::values::core_values::receiver::Receiver;

impl<T> GetDatexType for Receiver<T>
where
    T: GetDatexType,
{
    fn datex_type(memory: &mut SharedReferencesCache) -> Type {
        Type::Definition(
            TypeDefinition::Collection(CollectionTypeDefinition::Receiver(ReceiverTypeDefinition(Box::new(
                T::datex_type(memory),
            ))))
            .into(),
        )
    }
}
