use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::traits::classification::Classification;
use crate::values::core_values::native::DatexNative;
use crate::values::value::value_classification::ValueClassification;

impl<T> Classification for Option<T>
where
    T: DatexNative + 'static,
{
    fn classification(&self, cache: &mut SharedReferencesCache) -> ValueClassification {
        match self {
            Some(value) => value.classification(cache),
            None => ValueClassification::new_unclassified(),
        }
    }
}
