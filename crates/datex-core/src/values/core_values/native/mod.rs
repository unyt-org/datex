use crate::prelude::*;
use crate::utils::goat_mut::GoatMut;
use crate::values::value::Value;
use crate::values::value::borrowed_value::BorrowedValueMut;
use crate::values::value::value_classification::ValueClassification;
use crate::values::value_container::ValueContainer;
use core::any::{Any, TypeId};
use core::fmt::{Debug, Formatter};
use core::ops::{Deref, DerefMut};

mod datex_native_ops;
pub use datex_native_ops::*;
pub mod classification;
mod datex_native_trait;
pub mod display;
pub mod equality;
mod get_datex_type;
pub mod goat_helpers;
mod ops;
pub mod serde_dif;

use crate::libs::core::type_id::CoreLibTypeId;
use crate::traits::classification::Classification;
use crate::traits::convert_parts::FromParts;
use crate::traits::convert_value::ConvertValue;
use crate::traits::convert_value_container::ConvertValueContainer;
use crate::traits::try_clone::TryClone;
use crate::utils::goat::Goat;
use crate::values::core_value::CoreValue;
use crate::values::core_values::integer::typed_integer::TypedInteger;
use crate::values::value::borrowed_value::BorrowedValue;
use crate::values::value_container::borrowed_value_container::{BorrowedValueContainer, BorrowedValueContainerMut};
pub use datex_native_trait::*;
pub use ops::*;

impl<T: DatexNative + ConvertValue + Classification> ConvertValueContainer for T {
    fn to_value_container(self) -> ValueContainer {
        ValueContainer::Local(T::to_value(self))
    }

    fn as_borrowed_value_container(&self) -> BorrowedValueContainer<'_> {
        BorrowedValueContainer::Local(BorrowedValue::Native(Goat::Borrowed(self)))
    }
    fn as_borrowed_value_container_mut(&mut self) -> BorrowedValueContainerMut<'_> {
        BorrowedValueContainerMut::Local(BorrowedValueMut::Native(GoatMut::Borrowed(self)))
    }

    fn try_from_value_container(value_container: ValueContainer) -> Result<Self, ValueContainer>
    where
        Self: Sized,
    {
        match value_container {
            ValueContainer::Local(value) => Self::try_from_value(value).map_err(ValueContainer::Local),
            _ => Err(value_container),
        }
    }

    fn try_convert_from_value_container(value_container: ValueContainer) -> Result<Self, ()>
    where
        Self: FromParts + Sized,
    {
        match value_container {
            ValueContainer::Local(value) => Self::try_convert_from_value(value),
            _ => Err(()),
        }
    }

    fn try_borrow_from_value_container(value_container: &ValueContainer) -> Result<&Self, ()>
    where
        Self: Sized,
    {
        match value_container {
            ValueContainer::Local(value) => Self::try_borrow_from_value(value),
            _ => Err(()),
        }
    }

    fn try_borrow_mut_from_value_container(value_container: &mut ValueContainer) -> Result<&mut Self, ()>
    where
        Self: Sized,
    {
        match value_container {
            ValueContainer::Local(value) => Self::try_borrow_mut_from_value(value),
            _ => Err(()),
        }
    }
}

pub struct NativeCoreValue {
    pub value: Box<dyn DatexNative + 'static>,
    /// per-instance classification (impls, tag), merged with the static
    /// classification of the native type
    pub classification: ValueClassification,
}

impl Deref for NativeCoreValue {
    type Target = dyn DatexNative + 'static;

    fn deref(&self) -> &Self::Target {
        &*self.value
    }
}

impl DerefMut for NativeCoreValue {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut *self.value
    }
}

impl TryClone for NativeCoreValue {
    fn try_clone(&self) -> Result<Value, ()> {
        self.value.deref().try_clone()
    }
}

impl NativeCoreValue {
    pub fn new<T>(value: T) -> Self
    where
        T: DatexNative + 'static,
    {
        Self::from_boxed(Box::new(value))
    }

    pub fn from_boxed(value: Box<dyn DatexNative + 'static>) -> Self {
        NativeCoreValue {
            value,
            classification: ValueClassification::default(),
        }
    }

    pub fn as_any(&self) -> &dyn Any {
        self.value.as_ref().as_any()
    }
    pub fn as_any_mut(&mut self) -> &mut dyn Any {
        self.value.as_mut().as_any_mut()
    }
    pub fn into_any(self) -> Box<dyn Any> {
        self.value
    }

    pub fn core_lib_type_id(&self) -> CoreLibTypeId {
        self.value.core_lib_type_id()
    }

    /// Attempt to downcast the native value to a specific type.
    /// Returns `Some(&T)` if the downcast is successful, or `None` if it fails.
    pub fn try_as<T: 'static>(&self) -> Option<&T> {
        let any = self.value.as_any();
        if let Some(val) = any.downcast_ref::<T>() {
            Some(val)
        } else if let Some(val) = any.downcast_ref::<Box<T>>() {
            Some(&**val)
        } else if let Some(val) = any.downcast_ref::<Option<T>>() {
            val.as_ref()
        } else {
            None
        }
    }

    /// Attempt to downcast the native value to a specific type.
    /// Returns `Some(&mut T)` if the downcast is successful, or `None` if it
    /// fails.
    pub fn try_as_mut<T: 'static>(&mut self) -> Option<&mut T> {
        let any_mut = self.value.as_any_mut();
        let type_id = (*any_mut).type_id();

        if type_id == TypeId::of::<T>() {
            return any_mut.downcast_mut::<T>();
        }

        if type_id == TypeId::of::<Box<T>>() {
            return any_mut.downcast_mut::<Box<T>>().map(|val| val.as_mut());
        }

        if type_id == TypeId::of::<Option<T>>() {
            return any_mut.downcast_mut::<Option<T>>().and_then(|val| val.as_mut());
        }

        None
    }

    /// Attempt to downcast the native value to a specific type.
    /// Returns `Ok(T)` if the downcast is successful, or `Err(Self)` if it
    /// fails.
    pub fn try_into_value<T: 'static>(self) -> Result<T, Self> {
        let any = self.as_any();
        if any.is::<T>() {
            // SAFETY: we just verified the type
            Ok(*self.into_any().downcast::<T>().unwrap())
        } else if any.is::<Box<T>>() {
            // SAFETY: we just verified the type
            Ok(**self.into_any().downcast::<Box<T>>().unwrap())
        } else if any.is::<Option<T>>() {
            // SAFETY: we just verified the type
            if self.as_any().downcast_ref::<Option<T>>().unwrap().is_some() {
                Ok(self.into_any().downcast::<Option<T>>().unwrap().unwrap())
            } else {
                Err(self)
            }
        } else {
            Err(self)
        }
    }
}

// FIXME: remove Clone for NativeCoreValue and other values, use try_clone
// everywhere
impl Clone for NativeCoreValue {
    fn clone(&self) -> Self {
        match self.try_clone().unwrap() {
            Value::Native(mut n) => {
                n.classification = self.classification.clone();
                n
            }
            Value::Core(v) => {
                // FIXME: only temporary workaround, add cases if needed, but
                // this must be removed and handled via try_clone for all values
                let mut native = match v.inner {
                    CoreValue::Text(text) => NativeCoreValue::new(text.into_string()),
                    CoreValue::Boolean(bool) => NativeCoreValue::new(bool.0),
                    CoreValue::TypedInteger(int) => match int {
                        TypedInteger::U8(v) => NativeCoreValue::new(v),
                        TypedInteger::U16(v) => NativeCoreValue::new(v),
                        TypedInteger::IBig(v) => NativeCoreValue::new(v),
                        TypedInteger::I8(v) => NativeCoreValue::new(v),
                        TypedInteger::I16(v) => NativeCoreValue::new(v),
                        TypedInteger::I32(v) => NativeCoreValue::new(v),
                        TypedInteger::I64(v) => NativeCoreValue::new(v),
                        TypedInteger::I128(v) => NativeCoreValue::new(v),
                        TypedInteger::U32(v) => NativeCoreValue::new(v),
                        TypedInteger::U64(v) => NativeCoreValue::new(v),
                        TypedInteger::U128(v) => NativeCoreValue::new(v),
                    },
                    _ => unimplemented!(
                        "mapping from CoreValue to NativeCoreValue not implemented for {:?}",
                        v.inner
                    ),
                };
                native.classification = v.classification;
                native
            }
        }
    }
}

impl Debug for NativeCoreValue {
    fn fmt(&self, f: &mut Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self)
    }
}

#[cfg(test)]
mod tests {
    use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
    use crate::values::core_values::native::NativeCoreValue;

    use crate::prelude::*;
    use crate::values::value::Value;
    use crate::values::value::value_classification::ValueClassification;

    #[test]
    fn serde() {
        let cache = &mut SharedReferencesCache::default();
        let val = NativeCoreValue::new("xx".to_string());
        let ser = Value::Native(val);
        assert_eq!(ser.classification(cache), ValueClassification::new_unclassified(),);
        assert_eq!(ser, Value::Native(NativeCoreValue::new("xx".to_string())));
    }
}
