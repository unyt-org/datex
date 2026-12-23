use crate::traits::local_child_path_resolver::LocalChildPathResolver;
use crate::values::core_values::native::{DatexNative, DatexNativeBase, DatexNativeOps};
use crate::values::core_values::stream_sink::StreamSink;
use core::any::Any;

impl<T: DatexNativeBase + 'static> DatexNative for StreamSink<T> {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
impl<T: DatexNativeBase + 'static> DatexNativeOps for StreamSink<T> {}

impl<T: DatexNativeBase + 'static> LocalChildPathResolver for StreamSink<T> {}
