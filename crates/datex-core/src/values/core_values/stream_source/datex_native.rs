use crate::traits::local_child_path_resolver::LocalChildPathResolver;
use crate::values::core_values::native::{DatexNative, DatexNativeBase, DatexNativeOps};
use crate::values::core_values::stream_source::StreamSource;
use core::any::Any;

impl<T: DatexNativeBase + 'static> DatexNative for StreamSource<T> {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
impl<T: DatexNativeBase + 'static> DatexNativeOps for StreamSource<T> {}

impl<T: DatexNativeBase + 'static> LocalChildPathResolver for StreamSource<T> {}
