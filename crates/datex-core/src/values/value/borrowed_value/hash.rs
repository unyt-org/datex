use crate::values::value::borrowed_value::BorrowedValue;
use crate::values::value::value_classification::unresolved_value_classification::UnresolvedValueClassification;
use core::hash::{Hash, Hasher};

impl Hash for BorrowedValue<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        match self {
            BorrowedValue::Core(core) => {
                core.inner.hash(state);
                UnresolvedValueClassification::from(core.classification.clone()).hash(state);
            }
            BorrowedValue::Native(native) => {
                native.datex_hash(state);
                native.unresolved_classification().hash(state);
            }
        }
    }
}
