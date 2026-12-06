use crate::traits::datex_native_structural::DatexNativeStructural;
use crate::types::r#type::Type;
use crate::value_updates::update_handler::{UpdateCallbackDataAccess, UpdateHandlerImpl};
impl DatexNativeStructural for Type {}
impl UpdateCallbackDataAccess for Type {}
impl UpdateHandlerImpl for Type {}
