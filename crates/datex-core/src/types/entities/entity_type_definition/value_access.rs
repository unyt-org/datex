use crate::shared_values::errors::AccessError;
use crate::traits::value_access::ValueAccess;
use crate::types::entities::entity_type_definition::EntityTypeDefinition;
use crate::values::value_container::ValueContainer;
use crate::values::value_container::borrowed_value_container::BorrowedValueContainer;

impl ValueAccess for EntityTypeDefinition {
    fn try_get_property(&self, _key: &ValueContainer) -> Result<BorrowedValueContainer<'_>, AccessError> {
        todo!()
    }
}
