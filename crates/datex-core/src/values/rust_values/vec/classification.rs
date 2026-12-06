use crate::prelude::*;
use crate::traits::classification::Classification;
use crate::values::core_values::native::DatexNativeBase;

impl<T> Classification for Vec<T> where T: DatexNativeBase + 'static {}
