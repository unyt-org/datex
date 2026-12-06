use crate::traits::classification::Classification;
use crate::traits::iter_parts::IterParts;
use crate::traits::local_child_path_resolver::LocalChildPathResolver;
use crate::types::r#type::Type;
use crate::values::core_values::native::{DatexNative, DatexNativeOps};

use core::any::Any;

impl DatexNative for Type {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

impl Classification for Type {}

impl DatexNativeOps for Type {}
impl LocalChildPathResolver for Type {}
impl IterParts for Type {}
