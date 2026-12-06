use crate::libs::core::type_id::{CoreLibBaseTypeId, CoreLibTypeId};
use crate::random::RandomState;
use crate::traits::get_core_lib_type_id::GetCoreLibTypeId;
use core::hash::Hash;
use indexmap::IndexMap;

impl<K: Eq + Hash, V> GetCoreLibTypeId for IndexMap<K, V, RandomState> {
    fn core_lib_type_id(&self) -> CoreLibTypeId {
        CoreLibBaseTypeId::Map.into()
    }
}
