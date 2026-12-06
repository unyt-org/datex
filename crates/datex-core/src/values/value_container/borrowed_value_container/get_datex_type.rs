use crate::libs::core::type_id::CoreLibBaseTypeId;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::traits::get_datex_type::GetDatexType;
use crate::types::r#type::Type;
use crate::types::type_definition::TypeDefinition;
use crate::values::value_container::borrowed_value_container::BorrowedValueContainer;

impl<'a> GetDatexType for BorrowedValueContainer<'a> {
    fn datex_type(_context: &mut SharedReferencesCache) -> Type {
        Type::Definition(TypeDefinition::CoreType(CoreLibBaseTypeId::Any.into()).into())
    }
}
