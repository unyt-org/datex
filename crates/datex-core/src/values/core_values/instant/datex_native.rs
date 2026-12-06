use crate::traits::iter_parts::IterParts;
use crate::traits::local_child_path_resolver::LocalChildPathResolver;
use crate::value_updates::update_handler::{UpdateCallbackDataAccess, UpdateHandlerImpl};
use crate::values::core_values::instant::Instant;
use crate::values::core_values::native::{DatexNative, DatexNativeOps};

use core::any::Any;

impl DatexNative for Instant {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}
impl DatexNativeOps for Instant {}
impl LocalChildPathResolver for Instant {}

impl UpdateHandlerImpl for Instant {}
impl UpdateCallbackDataAccess for Instant {}

impl IterParts for Instant {}
