use crate::traits::structural_eq::StructuralEq;
use crate::values::core_values::stream_source::StreamSource;

impl<T> PartialEq for StreamSource<T> {
    fn eq(&self, _other: &Self) -> bool {
        false
    }
}

impl<T> Eq for StreamSource<T> {}

impl<T> StructuralEq for StreamSource<T> {
    fn structural_eq(&self, _other: &Self) -> bool {
        false
    }
}
