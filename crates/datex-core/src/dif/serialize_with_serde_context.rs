use crate::dif::serde_context::SerdeContext;
#[cfg(feature = "dif_native_types")]
use crate::dif::value_with_serde_context::ValueWithSerdeContext;
use crate::prelude::*;
use serde::Serializer;

/// A trait for types that can be serialized with a `SerdeContext`.
pub trait SerializeWithSerdeContext {
    fn serialize_with_ctx<S: Serializer>(&self, ctx: &SerdeContext<'_>, serializer: S) -> Result<S::Ok, S::Error>;
}

impl<T: SerializeWithSerdeContext + ?Sized> SerializeWithSerdeContext for &T {
    fn serialize_with_ctx<S: Serializer>(&self, ctx: &SerdeContext<'_>, serializer: S) -> Result<S::Ok, S::Error> {
        (**self).serialize_with_ctx(ctx, serializer)
    }
}

impl<T: SerializeWithSerdeContext + ?Sized> SerializeWithSerdeContext for &mut T {
    fn serialize_with_ctx<S: Serializer>(&self, ctx: &SerdeContext<'_>, serializer: S) -> Result<S::Ok, S::Error> {
        (**self).serialize_with_ctx(ctx, serializer)
    }
}

/// Placeholder when `dif_native_types` feature is disabled
#[cfg(not(feature = "dif_native_types"))]
struct DifSerdeDisabled;

#[cfg(not(feature = "dif_native_types"))]
impl serde::Serialize for DifSerdeDisabled {
    fn serialize<S: Serializer>(&self, _serializer: S) -> Result<S::Ok, S::Error> {
        Err(serde::ser::Error::custom("the dif_native_types feature is disabled"))
    }
}

/// Object-safe version: returns something serde can serialize.
pub trait SerializeWithSerdeContextDyn {
    fn with_ctx<'a>(&'a self, ctx: &'a SerdeContext<'a>) -> Box<dyn erased_serde::Serialize + 'a>;
}

impl<T: SerializeWithSerdeContext> SerializeWithSerdeContextDyn for T {
    fn with_ctx<'a>(&'a self, ctx: &'a SerdeContext<'a>) -> Box<dyn erased_serde::Serialize + 'a> {
        cfg_select! {
            feature = "dif_native_types" => Box::new(ValueWithSerdeContext { value: self, ctx }),
            _ => {
                let _ = ctx;
                Box::new(DifSerdeDisabled)
            }
        }
    }
}
