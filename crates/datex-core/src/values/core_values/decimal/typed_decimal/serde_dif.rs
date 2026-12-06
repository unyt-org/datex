use crate::dif::deserialize_with_serde_context::DeserializeWithSerdeContext;
use crate::dif::serde_context::SerdeContext;
use crate::dif::serialize_with_serde_context::SerializeWithSerdeContext;
use crate::libs::core::type_id::CoreLibVariantTypeId;
use crate::values::core_value::CoreValue;
use crate::values::core_values::decimal::typed_decimal::TypedDecimal;
use serde::Serializer;
use serde::de::Error;
impl SerializeWithSerdeContext for TypedDecimal {
    fn serialize_with_ctx<S: Serializer>(&self, ctx: &SerdeContext<'_>, serializer: S) -> Result<S::Ok, S::Error> {
        ctx.serialize_core_value(
            self,
            CoreLibVariantTypeId::Decimal(self.variant()).into(),
            serializer,
            matches!(self, TypedDecimal::F64(_)),
        )
    }
}

impl<'de> DeserializeWithSerdeContext<'de> for TypedDecimal {
    fn deserialize_with_ctx<D: serde::de::Deserializer<'de>>(
        ctx: &SerdeContext<'_>,
        deserializer: D,
    ) -> Result<Self, D::Error> {
        match ctx.deserialize_core_value(deserializer)? {
            CoreValue::TypedDecimal(td) => Ok(td),
            _ => Err(D::Error::custom("Expected CoreValue::TypedDecimal ")),
        }
    }
}
