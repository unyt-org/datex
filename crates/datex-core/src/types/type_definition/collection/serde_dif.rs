use core::str::FromStr;

use crate::dif::deserialize_serde_context::DeserializeSerdeContext;
use crate::dif::deserialize_with_serde_context::DeserializeWithSerdeContext;
use crate::dif::serde_context::SerdeContext;
use crate::dif::serialize_with_serde_context::SerializeWithSerdeContext;
use crate::dif::value_with_serde_context::ValueWithSerdeContext;
use crate::prelude::*;
use crate::types::type_definition::collection::type_definition::{
    ListCollectionTypeDefinition, ListSliceCollectionTypeDefinition, MapCollectionTypeDefinition,
    StreamSinkTypeDefinition, StreamSourceTypeDefinition,
};
use crate::types::type_definition::collection::{CollectionTypeDefinition, CollectionTypeDefinitionKind};
use crate::types::type_definition::range::RangeTypeDefinition;
use serde::de::{self, Visitor};
use serde::ser::SerializeMap;
use serde::{Deserializer, Serializer};
use strum::VariantNames;

impl SerializeWithSerdeContext for CollectionTypeDefinition {
    fn serialize_with_ctx<S: Serializer>(&self, ctx: &SerdeContext<'_>, serializer: S) -> Result<S::Ok, S::Error> {
        let mut obj = serializer.serialize_map(Some(1))?;
        obj.serialize_key(self.as_ref())?;
        match self {
            CollectionTypeDefinition::List(item) => obj.serialize_value(&ValueWithSerdeContext::new(item, ctx))?,
            CollectionTypeDefinition::ListSlice(item) => obj.serialize_value(&ValueWithSerdeContext::new(item, ctx))?,
            CollectionTypeDefinition::Map(map) => obj.serialize_value(&ValueWithSerdeContext::new(map, ctx))?,
            CollectionTypeDefinition::Range(range) => obj.serialize_value(&ValueWithSerdeContext::new(range, ctx))?,
            CollectionTypeDefinition::StreamSink(ty) => obj.serialize_value(&ValueWithSerdeContext::new(ty, ctx))?,
            CollectionTypeDefinition::StreamSource(ty) => obj.serialize_value(&ValueWithSerdeContext::new(ty, ctx))?,
        }
        obj.end()
    }
}

/// Deserialization implementations for [CollectionTypeDefinition].
impl<'de> DeserializeWithSerdeContext<'de> for CollectionTypeDefinition {
    fn deserialize_with_ctx<D>(ctx: &SerdeContext<'_>, deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_map(DeserializeSerdeContext::<CollectionTypeDefinition>::new(ctx))
    }
}

impl<'de, 'a, 'ctx> Visitor<'de> for DeserializeSerdeContext<'a, 'ctx, CollectionTypeDefinition> {
    type Value = CollectionTypeDefinition;

    fn expecting(&self, formatter: &mut core::fmt::Formatter) -> core::fmt::Result {
        formatter.write_str("a map with a single key representing the collection type")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: serde::de::MapAccess<'de>,
    {
        let kind = map
            .next_key::<String>()?
            .ok_or_else(|| de::Error::custom("expected a single key for collection type definition"))?;
        match CollectionTypeDefinitionKind::from_str(kind.as_str())
            .map_err(|_| de::Error::unknown_variant(kind.as_str(), CollectionTypeDefinitionKind::VARIANTS))?
        {
            CollectionTypeDefinitionKind::List => Ok(CollectionTypeDefinition::List(
                map.next_value_seed(self.cast::<ListCollectionTypeDefinition>())?,
            )),
            CollectionTypeDefinitionKind::ListSlice => Ok(CollectionTypeDefinition::ListSlice(
                map.next_value_seed(self.cast::<ListSliceCollectionTypeDefinition>())?,
            )),
            CollectionTypeDefinitionKind::Map => Ok(CollectionTypeDefinition::Map(
                map.next_value_seed(self.cast::<MapCollectionTypeDefinition>())?,
            )),
            CollectionTypeDefinitionKind::Range => Ok(CollectionTypeDefinition::Range(
                map.next_value_seed(self.cast::<RangeTypeDefinition>())?,
            )),
            CollectionTypeDefinitionKind::StreamSink => Ok(CollectionTypeDefinition::StreamSink(
                map.next_value_seed(self.cast::<StreamSinkTypeDefinition>())?,
            )),
            CollectionTypeDefinitionKind::StreamSource => Ok(CollectionTypeDefinition::StreamSource(
                map.next_value_seed(self.cast::<StreamSourceTypeDefinition>())?,
            )),
        }
    }
}
