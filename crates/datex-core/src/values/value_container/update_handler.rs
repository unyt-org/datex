use core::cell::RefCell;

use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::value_updates::update_data::Update;
use crate::value_updates::update_handler::{UpdateHandler, UpdateResult};
use crate::values::value_container::ValueContainer;

impl UpdateHandler for ValueContainer {
    fn try_handle_update(&mut self, update: Update, cache: &RefCell<SharedReferencesCache>) -> UpdateResult {
        match self {
            ValueContainer::Local(local) => {
                let (source_id, operation, path) = update.into_parts();

                local.try_update_collapsed_local_inner(operation, path, Some(source_id), cache)
            }
            ValueContainer::Shared(shared) => shared.try_handle_update(update, cache),
        }
    }
}
