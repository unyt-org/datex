use crate::dif::deserialize_with_serde_context::DeserializeWithSerdeContext;
use crate::dif::serde_context::SerdeContext;
use crate::dif::serialize_with_serde_context::SerializeWithSerdeContext;
use crate::libs::core::type_id::CoreLibBaseTypeId;
use crate::prelude::*;
use crate::values::core_value::CoreValue;
use crate::values::core_values::endpoint::Endpoint;
use alloc::string::String;
use serde::de::Error;
use serde::{Deserialize, Serialize, Serializer};

impl Serialize for Endpoint {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer
            .serialize_str(&self.to_string())
            .map_err(serde::ser::Error::custom)
    }
}

impl<'de> Deserialize<'de> for Endpoint {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        Endpoint::from_string(&s).map_err(serde::de::Error::custom)
    }
}

impl SerializeWithSerdeContext for Endpoint {
    fn serialize_with_ctx<S: Serializer>(&self, ctx: &SerdeContext<'_>, serializer: S) -> Result<S::Ok, S::Error> {
        ctx.serialize_core_value(self, CoreLibBaseTypeId::Endpoint.into(), serializer, false)
    }
}

impl<'de> DeserializeWithSerdeContext<'de> for Endpoint {
    fn deserialize_with_ctx<D>(ctx: &SerdeContext<'_>, deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        match ctx.deserialize_core_value(deserializer)? {
            CoreValue::Endpoint(endpoint) => Ok(endpoint),
            _ => Err(D::Error::custom("Expected CoreValue::Endpoint")),
        }
    }
}
