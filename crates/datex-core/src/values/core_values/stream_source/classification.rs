use crate::traits::classification::Classification;
use crate::values::core_values::native::DatexNativeBase;
use crate::values::core_values::stream_source::StreamSource;

impl<T> Classification for StreamSource<T> where T: DatexNativeBase + 'static {}
