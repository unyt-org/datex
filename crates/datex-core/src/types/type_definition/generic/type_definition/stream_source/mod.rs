use crate::dif::serde_context::SerdeContext;
use crate::dif::serialize_with_serde_context::SerializeWithSerdeContext;
use core::fmt::Display;
use serde::de::DeserializeSeed;
use serde::{Deserializer, Serializer};
mod to_instructions;
use crate::dif::deserialize_serde_context::DeserializeSerdeContext;
use crate::dif::deserialize_with_serde_context::DeserializeWithSerdeContext;
use crate::prelude::*;
use crate::types::r#type::Type;

#[derive(Debug, Clone, PartialEq, Hash, Eq)]
pub struct StreamSourceTypeDefinition(pub Box<Type>);
impl Display for StreamSourceTypeDefinition {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        core::write!(f, "StreamSource<{}>", self.0)
    }
}
impl StreamSourceTypeDefinition {
    pub fn new(item: Type) -> Self {
        Self(Box::new(item))
    }
}
impl SerializeWithSerdeContext for StreamSourceTypeDefinition {
    fn serialize_with_ctx<S: Serializer>(&self, ctx: &SerdeContext<'_>, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.serialize_with_ctx(ctx, serializer)
    }
}

/// Deserialization implementations for [StreamSourceTypeDefinition].
impl<'de> DeserializeWithSerdeContext<'de> for StreamSourceTypeDefinition {
    fn deserialize_with_ctx<D>(ctx: &SerdeContext<'_>, deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let item_type = DeserializeSerdeContext::<Type>::new(ctx).deserialize(deserializer)?;
        Ok(StreamSourceTypeDefinition(Box::new(item_type)))
    }
}
