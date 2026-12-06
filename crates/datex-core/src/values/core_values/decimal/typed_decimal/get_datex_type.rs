use crate::libs::core::type_id::CoreLibBaseTypeId;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::traits::get_datex_type::GetDatexType;
use crate::types::r#type::Type;
use crate::values::core_values::decimal::typed_decimal::TypedDecimal;

impl GetDatexType for TypedDecimal {
    fn datex_type(_context: &mut SharedReferencesCache) -> Type {
        Type::core(CoreLibBaseTypeId::Decimal)
    }
}
