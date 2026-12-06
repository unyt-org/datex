use crate::random::RandomState;
use crate::traits::local_child_path_resolver::LocalChildPathResolver;
use crate::value_updates::errors::UpdateError;
use crate::values::core_values::native::{DatexNative, DatexNativeBase, DatexNativeOps};
use crate::values::value::Value;
use crate::values::value_container::ValueContainer;
use core::any::Any;
use core::hash::Hash;
use indexmap::IndexMap;

impl<K, V> DatexNative for IndexMap<K, V, RandomState>
where
    K: DatexNativeBase + Eq + Hash + 'static,
    V: DatexNativeBase + 'static,
{
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
impl<K, V> DatexNativeOps for IndexMap<K, V, RandomState>
where
    K: DatexNativeBase + Eq + Hash + 'static,
    V: DatexNativeBase + 'static,
{
}

impl<K, V> LocalChildPathResolver for IndexMap<K, V, RandomState>
where
    K: DatexNativeBase + Eq + Hash + 'static,
    V: DatexNativeBase + 'static,
{
    fn resolve_value_for_path(
        &mut self,
        _first: &ValueContainer,
        _remaining_path: &[ValueContainer],
    ) -> Result<&mut Value, UpdateError> {
        todo!()
    }
}
