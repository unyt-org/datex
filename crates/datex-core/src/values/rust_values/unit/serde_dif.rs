use crate::dif::{
    deserialize_serde_context::DeserializeSerdeContext,
    deserialize_with_serde_context::DeserializeWithSerdeContext,
    serde_context::SerdeContext,
    serialize_with_serde_context::SerializeWithSerdeContext,
};
use core::fmt::Formatter;
use serde::{
    Serializer,
    de::{Error, Visitor},
};

impl SerializeWithSerdeContext for () {
    fn serialize_with_ctx<S: Serializer>(
        &self,
        _ctx: &SerdeContext<'_>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        serializer.serialize_none()
    }
}

impl<'de> DeserializeWithSerdeContext<'de> for () {
    fn deserialize_with_ctx<D: serde::de::Deserializer<'de>>(
        ctx: &SerdeContext<'_>,
        deserializer: D,
    ) -> Result<Self, D::Error> {
        deserializer.deserialize_any(DeserializeSerdeContext::<()>::new(ctx))
    }
}

impl<'de, 'a, 'ctx> Visitor<'de> for DeserializeSerdeContext<'a, 'ctx, ()> {
    type Value = ();

    fn expecting(&self, formatter: &mut Formatter) -> core::fmt::Result {
        formatter.write_str("an unit value")
    }

    fn visit_none<E>(self) -> Result<Self::Value, E>
    where
        E: Error,
    {
        Ok(())
    }
    fn visit_unit<E>(self) -> Result<Self::Value, E>
    where
        E: Error,
    {
        Ok(())
    }
}
