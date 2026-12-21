use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::traits::get_datex_type::GetDatexType;
use crate::types::r#type::Type;
use crate::types::type_definition::TypeDefinition;
use crate::types::type_definition::collection::CollectionTypeDefinition;
use crate::types::type_definition::collection::type_definition::StreamSourceTypeDefinition;
use crate::values::core_values::stream_source::StreamSource;

impl<T> GetDatexType for StreamSource<T>
where
    T: GetDatexType,
{
    fn datex_type(memory: &mut SharedReferencesCache) -> Type {
        Type::Definition(
            TypeDefinition::Collection(CollectionTypeDefinition::StreamSource(StreamSourceTypeDefinition(
                Box::new(T::datex_type(memory)),
            )))
            .into(),
        )
    }
}
