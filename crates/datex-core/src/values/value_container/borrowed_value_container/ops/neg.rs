use crate::values::value_container::ValueContainer;
use crate::values::value_container::error::ValueError;
use core::ops::Neg;
use core::result::Result;

impl Neg for ValueContainer {
    type Output = Result<ValueContainer, ValueError>;

    fn neg(self) -> Self::Output {
        match self {
            ValueContainer::Local(value) => (-value).map(ValueContainer::Local),
            ValueContainer::Shared(reference) => {
                let val = reference.collapsed_value().borrow().clone();
                (-val).map(ValueContainer::Local)
            }
        }
    }
}
