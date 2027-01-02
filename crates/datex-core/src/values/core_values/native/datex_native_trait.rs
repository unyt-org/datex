use crate::core_compiler::to_instructions::ToInstructions;
use crate::dif::deserialize_with_serde_context::DeserializeWithSerdeContextDyn;
use crate::dif::serialize_with_serde_context::SerializeWithSerdeContextDyn;
use crate::runtime::Runtime;
use crate::shared_wrappers::shared::shared_owned::Shared;
use crate::traits::classification::Classification;
use crate::traits::convert_parts::{FromParts, IntoParts};
use crate::traits::convert_value_container::ConvertValueContainer;
use crate::traits::datex_hash::DatexHash;
use crate::traits::dyn_eq::DynEq;
use crate::traits::get_allowed_type::GetAllowedType;
use crate::traits::get_core_lib_type_id::GetCoreLibTypeId;
use crate::traits::get_datex_type::GetDatexType;
use crate::traits::iter_parts::IterParts;
use crate::traits::local_child_path_resolver::LocalChildPathResolver;
#[cfg(feature = "ast")]
use crate::traits::to_datex_expression_data::ToDatexExpressionData;
use crate::traits::try_clone::TryClone;
use crate::traits::value_access::ValueAccess;
use crate::value_updates::update_handler::UpdateHandlerImpl;
use crate::values::core_values::native::DatexNativeOps;
use core::any::Any;

#[cfg(feature = "ast")]
pub trait DatexNativeBase:
    ToDatexExpressionData
    + ConvertValueContainer
    + GetDatexType
    + IntoParts
    + FromParts
    + Classification
    + GetCoreLibTypeId
    + DatexHash
    + ToInstructions
    + SerializeWithSerdeContextDyn
    + DeserializeWithSerdeContextDyn
{
}

#[cfg(feature = "ast")]
impl<T> DatexNativeBase for T where
    T: ToDatexExpressionData
        + ConvertValueContainer
        + GetDatexType
        + IntoParts
        + FromParts
        + Classification
        + GetCoreLibTypeId
        + DatexHash
        + ToInstructions
        + SerializeWithSerdeContextDyn
        + DeserializeWithSerdeContextDyn
{
}

#[cfg(not(feature = "ast"))]
pub trait DatexNativeBase:
    ConvertValueContainer
    + GetDatexType
    + IntoParts
    + FromParts
    + Classification
    + GetCoreLibTypeId
    + DatexHash
    + ToInstructions
    + SerializeWithSerdeContextDyn
    + DeserializeWithSerdeContextDyn
{
}
#[cfg(not(feature = "ast"))]
impl<T> DatexNativeBase for T where
    T: ConvertValueContainer
        + GetDatexType
        + IntoParts
        + FromParts
        + Classification
        + GetCoreLibTypeId
        + DatexHash
        + ToInstructions
        + SerializeWithSerdeContextDyn
        + DeserializeWithSerdeContextDyn
{
}

// TODO: better solution than duplicate definition of trait for different
// feature flags?
#[cfg(feature = "ast")]
pub trait DatexNative:
    ToDatexExpressionData
    + Any
    + DynEq
    + DatexHash
    + FromParts
    + IntoParts
    + GetCoreLibTypeId
    + GetAllowedType
    + ValueAccess
    + TryClone
    + ConvertValueContainer
    + Classification
    + ToInstructions
    + DatexNativeOps
    + UpdateHandlerImpl
    + LocalChildPathResolver
    + SerializeWithSerdeContextDyn
    + DeserializeWithSerdeContextDyn
    + IterParts
{
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
    fn type_name(&self) -> &'static str {
        core::any::type_name::<Self>()
    }

    /// Called when the shared wrapper for this value is initialized.
    /// This allows the value to perform any necessary binding setup for the
    /// shared wrapper.
    fn init_shared(self: &Shared<Self>, _runtime: &Runtime)
    where
        Self: Sized,
    {
        // default implementation does nothing, but can be overridden if needed
    }
}

#[cfg(not(feature = "ast"))]
pub trait DatexNative:
    Any
    + DynEq
    + DatexHash
    + FromParts
    + IntoParts
    + GetCoreLibTypeId
    + GetAllowedType
    + ValueAccess
    + TryClone
    + ConvertValueContainer
    + Classification
    + ToInstructions
    + DatexNativeOps
    + UpdateHandlerImpl
    + LocalChildPathResolver
    + SerializeWithSerdeContextDyn
    + DeserializeWithSerdeContextDyn
    + IterParts
{
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;

    fn type_name(&self) -> &'static str {
        core::any::type_name::<Self>()
    }

    /// Called when the shared wrapper for this value is initialized.
    /// This allows the value to perform any necessary binding setup for the
    /// shared wrapper.
    fn init_shared(self: &Shared<Self>, runtime: &Runtime)
    where
        Self: Sized,
    {
        // default implementation does nothing, but can be overridden if needed
    }
}
