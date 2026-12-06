use core::hash::Hasher;

use crate::traits::datex_hash::DatexHash;
use crate::values::core_value::CoreValue;

impl DatexHash for () {
    fn datex_hash(&self, mut state: &mut dyn Hasher) {
        CoreValue::Null.datex_hash(&mut state)
    }
}
