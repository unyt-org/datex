use crate::traits::structural_eq::StructuralEq;
use crate::values::core_values::stream_sink::StreamSink;

impl<T> PartialEq for StreamSink<T> {
    fn eq(&self, _other: &Self) -> bool {
        false
    }
}

impl<T> Eq for StreamSink<T> {}

impl<T> StructuralEq for StreamSink<T> {
    fn structural_eq(&self, _other: &Self) -> bool {
        false
    }
}
