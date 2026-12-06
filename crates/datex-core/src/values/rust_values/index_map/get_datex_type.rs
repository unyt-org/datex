use crate::random::RandomState;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::traits::get_datex_type::GetDatexType;
use crate::types::r#type::Type;
use crate::types::type_definition::TypeDefinition;
use crate::types::type_definition::collection::CollectionTypeDefinition;
use crate::types::type_definition::collection::type_definition::MapCollectionTypeDefinition;
use core::hash::Hash;
use indexmap::IndexMap;

impl<K, V> GetDatexType for IndexMap<K, V, RandomState>
where
    K: GetDatexType + Eq + Hash,
    V: GetDatexType,
{
    fn datex_type(memory: &mut SharedReferencesCache) -> Type {
        Type::Definition(
            TypeDefinition::Collection(CollectionTypeDefinition::Map(MapCollectionTypeDefinition::new(
                K::datex_type(memory),
                V::datex_type(memory),
            )))
            .into(),
        )
    }
}
