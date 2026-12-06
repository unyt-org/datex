use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::traits::classification::Classification;
use crate::traits::get_datex_type::GetDatexType;
use crate::values::core_values::native::DatexNative;
use crate::values::value::value_classification::ValueClassification;

impl<T: DatexNative + GetDatexType> Classification for Box<T> {
    fn classification(&self, cache: &mut SharedReferencesCache) -> ValueClassification {
        (**self).classification(cache)
    }
}
