use core::fmt;

use serde::de::{self, SeqAccess, Visitor};
use serde::ser::SerializeSeq;
use serde::{Deserializer, Serializer};

use crate::dif::serde_context::SerdeContext;
use crate::dif::serialize_with_serde_context::SerializeWithSerdeContext;
use crate::types::type_definition::tagged_type::TaggedTypeDefinition;

impl SerializeWithSerdeContext for TaggedTypeDefinition {
    fn serialize_with_ctx<S: Serializer>(&self, ctx: &SerdeContext<'_>, serializer: S) -> Result<S::Ok, S::Error> {
        let mut seq = serializer.serialize_seq(Some(2))?;
        seq.serialize_element(&self.tag)?;
        match &self.ty {
            Some(ty) => {
                seq.serialize_element(&ValueWithSerdeContext::new(&**ty, ctx))?;
            }
            None => seq.serialize_element(&ValueWithSerdeContext::new(
                &TypeDefinition::CoreType(CoreLibTypeId::Base(CoreLibBaseTypeId::Unit)),
                ctx,
            ))?,
        }
        seq.end()
    }
}

impl<'de> DeserializeWithSerdeContext<'de> for TaggedTypeDefinition {
    fn deserialize_with_ctx<D>(ctx: &SerdeContext<'_>, deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_tuple(2, DeserializeSerdeContext::<TaggedTypeDefinition>::new(ctx))
    }
}

impl<'de, 'a, 'ctx> Visitor<'de> for DeserializeSerdeContext<'a, 'ctx, TaggedTypeDefinition> {
    type Value = TaggedTypeDefinition;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a tuple [tag, ty]")
    }

    fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let tag = seq.next_element()?.ok_or_else(|| de::Error::custom("expected tag"))?;

        let ty = seq
            .next_element_seed(self.cast::<Option<Box<Type>>>())?
            .ok_or_else(|| de::Error::custom("expected ty"))?;

        if seq.next_element::<de::IgnoredAny>()?.is_some() {
            return Err(de::Error::custom("expected exactly 2 elements"));
        }

        Ok(TaggedTypeDefinition { tag, ty })
    }
}

use crate::dif::deserialize_serde_context::DeserializeSerdeContext;
use crate::dif::deserialize_with_serde_context::DeserializeWithSerdeContext;
use crate::dif::value_with_serde_context::ValueWithSerdeContext;
use crate::libs::core::type_id::{CoreLibBaseTypeId, CoreLibTypeId};
use crate::prelude::*;
use crate::types::r#type::Type;
use crate::types::type_definition::TypeDefinition;
