use crate::traits::datex_hash::DatexHash;
use crate::values::core_values::stream_source::StreamSource;
use core::hash::{Hash, Hasher};
impl<T> Hash for StreamSource<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        // FIXME: senders / receivers should never be hashed to the same value
        state.write_u8(0xfe);
    }
}

impl<T> DatexHash for StreamSource<T>
where
    T: DatexHash,
{
    fn datex_hash(&self, state: &mut dyn Hasher) {
        // FIXME: senders / receivers should never be hashed to the same value
        state.write_u8(0xfe);
    }
}
