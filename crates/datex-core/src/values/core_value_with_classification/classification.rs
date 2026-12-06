use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::shared_values::PointerAddress;
use crate::traits::classification::Classification;
use crate::types::entity_type::EntityType;
use crate::values::core_value_with_classification::CoreValueWithClassification;
use crate::values::value::value_classification::unresolved_value_classification::UnresolvedValueClassification;
use crate::values::value::value_classification::{ValueClassification, ValueTag};

impl Classification for CoreValueWithClassification {
    fn entity_type(&self, _cache: &mut SharedReferencesCache) -> Option<EntityType> {
        self.classification.entity_type.clone()
    }
    fn entity_type_address(&self) -> Option<PointerAddress> {
        self.classification
            .entity_type
            .as_ref()
            .map(|entity_type| entity_type.pointer_address())
    }

    fn tag(&self) -> Option<ValueTag> {
        self.classification.tag.clone()
    }

    fn impls(&self) -> Vec<PointerAddress> {
        self.classification.impls.clone()
    }

    fn classification(&self, _cache: &mut SharedReferencesCache) -> ValueClassification {
        self.classification.clone()
    }

    fn unresolved_classification(&self) -> UnresolvedValueClassification {
        self.classification.clone().into()
    }
}
