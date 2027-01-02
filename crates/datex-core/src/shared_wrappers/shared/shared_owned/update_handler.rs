use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::shared_values::SharedContainer;
use crate::shared_wrappers::shared::shared_owned::Shared;
use crate::value_updates::update_data::Update;
use crate::value_updates::update_handler::{UpdateHandler, UpdateResult};
use crate::values::core_values::native::DatexNative;
use core::cell::RefCell;

impl<T: DatexNative + ?Sized> UpdateHandler for Shared<T> {
    fn try_handle_update(&mut self, update: Update, cache: &RefCell<SharedReferencesCache>) -> UpdateResult {
        // TODO: improve, no shared container clone
        SharedContainer::Referenced(self.container.derive_with_max_mutability()).try_handle_update(update, cache)
    }
}
