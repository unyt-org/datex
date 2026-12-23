use crate::traits::datex_hash::DatexHash;
use crate::values::core_values::stream_sink::StreamSink;
use core::hash::{Hash, Hasher};

impl<T> Hash for StreamSink<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        // FIXME: senders / receivers should never be hashed to the same value
        state.write_u8(0xff);
    }
}

impl<T> DatexHash for StreamSink<T>
where
    T: DatexHash,
{
    fn datex_hash(&self, state: &mut dyn Hasher) {
        // FIXME: senders / receivers should never be hashed to the same value
        state.write_u8(0xff);
    }
}
