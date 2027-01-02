use core::cell::RefCell;

use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::shared_values::SharedContainer;
use crate::shared_values::base_shared_value_container::observers::TransceiverId;
use crate::shared_values::traits::SharedContainerCommon;
use crate::value_updates::UpdateReturn;
use crate::value_updates::errors::UpdateError;
use crate::value_updates::update_data::{Update, UpdateOperation};
use crate::value_updates::update_handler::{UpdateHandler, UpdateResult};
use crate::values::value::Value;
use crate::values::value_container::ValueContainer;
use log::warn;

impl UpdateHandler for SharedContainer {
    fn try_handle_update(&mut self, mut update: Update, cache: &RefCell<SharedReferencesCache>) -> UpdateResult {
        let author = update.source().author();
        let is_owner_update = !author.is_local() && *author == self.pointer_address().endpoint();
        if let SharedContainer::Referenced(referenced) = self
            && !referenced.can_mutate()
            && !is_owner_update
        {
            return Err(UpdateError::ImmutableReference);
        }

        // ensure number types are converted to match required numbers (for auto
        // downcast and e.g. JS f64 conversion)
        self.cast_update_numbers(&mut update);

        let update_clone = update.clone();
        let (source, operation, path) = update.into_parts();

        let observers = self.get_current_observers(&source);

        let result = self
            .base_shared_container_mut()
            .try_handle_update(operation, path, cache);
        let result = match result {
            Ok(result) => result,
            // ignore invalid synced updates (block can contain more updates
            // that must be handled)
            Err(err) if matches!(source.applied_by(), Some(TransceiverId::Remote(_))) && !self.is_uninitialized() => {
                warn!("Ignoring invalid synced update: {err:?}");
                // FIXME: improve
                return Ok(match update_clone.data().operation() {
                    UpdateOperation::Clear => UpdateReturn::SingleValue(Value::null().into()),
                    UpdateOperation::ListSplice(_) => UpdateReturn::MultipleValues(vec![]),
                    _ => UpdateReturn::None,
                });
            }
            Err(err) => return Err(err),
        };

        // call observers
        for observer in observers {
            observer.call_if_applicable(&update_clone);
        }

        Ok(result)
    }
}

impl SharedContainer {
    /// Casts the numbers inside an update to match the required type definition
    /// types (recursively)
    fn cast_update_numbers(&self, update: &mut Update) {
        if let ValueContainer::Local(Value::Core(core)) = &*self.value_container()
            && let Some(entity_type) = &core.classification.entity_type
        {
            update.cast_numbers(&entity_type.entity_definition().definition);
        } else {
            update.cast_numbers(&self.allowed_type());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::prelude::*;
    use crate::runtime::pointer_address_provider::SelfOwnedPointerAddressProvider;
    use crate::shared_values::SharedContainerMutability;
    use crate::shared_values::base_shared_value_container::observers::{ObserveOptions, Observer, TransceiverId};
    use crate::value_updates::update_data::{UpdateData, UpdateOperation};
    use crate::values::core_values::list::List;
    use alloc::rc::Rc;
    use core::cell::RefCell;

    fn get_shared_container_with_observer(
        val: impl Into<ValueContainer>,
    ) -> (SharedContainer, Rc<RefCell<Vec<Update>>>) {
        let address_provider = &mut SelfOwnedPointerAddressProvider::default();
        let cache = &mut SharedReferencesCache::default();

        let shared = SharedContainer::new_owned_with_inferred_allowed_type(
            val,
            SharedContainerMutability::Mutable,
            address_provider,
            cache,
        );

        let updates = Rc::new(RefCell::new(Vec::new()));
        let updates_clone = updates.clone();
        shared
            .observe(Observer::new_with_options(
                move |update| {
                    updates_clone.borrow_mut().push(update.clone());
                },
                ObserveOptions {
                    relay_own_updates: true,
                },
            ))
            .unwrap();

        (shared, updates)
    }

    #[test]
    fn update_top_down_trigger_observer() {
        let cache = RefCell::new(SharedReferencesCache::default());
        let (mut shared, updates) = get_shared_container_with_observer(List::from(vec![ValueContainer::from(1)]));

        let update = Update::new(
            TransceiverId::Local,
            UpdateData::new(UpdateOperation::append_entry(ValueContainer::from(2))),
        );

        shared.try_handle_update(update.clone(), &cache).unwrap();

        {
            let updates = updates.borrow();
            assert_eq!(updates.len(), 1);
            assert_eq!(updates.first().unwrap(), &update);
        }
    }

    #[test]
    fn update_bottom_up_trigger_observer() {
        let (shared, updates) = get_shared_container_with_observer(List::from(vec![ValueContainer::from(1)]));

        {
            let mut list = shared.try_as_mut::<List>().unwrap();
            list.push(2);
        }

        {
            let updates = updates.borrow();
            assert_eq!(updates.len(), 1);
            assert_eq!(
                updates.first().unwrap(),
                &Update::new(
                    TransceiverId::Local,
                    UpdateData::new(UpdateOperation::append_entry(ValueContainer::from(2)))
                )
            )
        }
    }

    #[test]
    fn update_bottom_up_trigger_observer_nested_children() {
        let (shared, updates) =
            get_shared_container_with_observer(List::from(vec![ValueContainer::from(List::from(vec![
                ValueContainer::from(1),
            ]))]));

        {
            let mut list = shared.try_as_mut::<List>().unwrap();
            let inner_list = list.try_get_mut(0).unwrap().try_as_mut::<List>().unwrap();
            inner_list.push(2);
        }

        {
            let updates = updates.borrow();
            assert_eq!(updates.len(), 1);
            assert_eq!(
                updates.first().unwrap(),
                &Update::new(
                    TransceiverId::Local,
                    UpdateData::new_with_path(
                        UpdateOperation::append_entry(ValueContainer::from(2),),
                        vec![ValueContainer::local(0u32)]
                    )
                )
            )
        }
    }
}
