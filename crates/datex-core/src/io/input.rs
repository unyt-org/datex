use crate::prelude::*;
use crate::runtime::Runtime;
use crate::shared_values::traits::SharedContainerCommon;
use crate::shared_values::{OwnedSharedContainer, SharedContainer};
use crate::value_updates::update_data::SetEntryUpdateData;
use crate::value_updates::update_handler::UpdateHandler;
use crate::value_updates::update_source::UpdateSource;
use crate::values::core_values::endpoint::Endpoint;
use crate::values::core_values::native::DatexNative;
use crate::values::value_container::ValueContainer;
use log::warn;

/// Trait that can be used with the `#[input]` attribute of a derived Datex
/// struct to define custom behavior for handling updates to shared values.
pub trait DatexInput<T: DatexNative>
where
    Self: 'static,
{
    /// Bind the shared value to the input. This method is automatically called
    /// when the input is initialized.
    /// The default implementation sets up the update callback and calls
    /// [Self::init]. Implementors can override this method to
    /// customize the binding behavior.
    fn bind_shared_value(container: &OwnedSharedContainer, property: ValueContainer, runtime: &Runtime) {
        let reference = container.derive_with_max_mutability();
        if !reference.can_mutate() {
            panic!(
                "Cannot bind an input to the property {} because the shared container is immutable",
                property
            );
        }
        let weak = reference.downgrade();
        let runtime_clone = runtime.clone();

        let update_callback = move |new_value: T| {
            let Some(container) = weak.upgrade() else {
                return false;
            };
            let mut container = SharedContainer::Referenced(container);
            if let Err(e) = container.try_set_entry(
                vec![],
                UpdateSource::not_applied(Endpoint::LOCAL),
                SetEntryUpdateData::new(property.clone(), new_value.to_value_container()),
                runtime_clone.shared_references_cache_refcell(),
            ) {
                warn!("Failed to update bound property {}: {:?}", property, e);
            }
            true
        };
        Self::init(runtime, update_callback);
    }

    /// Binds the update callback to the input. This method is automatically
    /// called by [Self::bind_shared_value] when the input is initialized.
    /// Calling the callback with the new value will update the bound shared
    /// value.
    /// The callback returns `false` once the shared value no longer exists.
    fn init(runtime: &Runtime, callback: impl Fn(T) -> bool + 'static);
}

/// Trait that can be used with the `#[input]` attribute of a derived Datex
/// struct to define custom behavior for handling updates to shared values.
pub trait DatexInstanceInput<T: DatexNative>
where
    Self: Sized + 'static,
{
    /// Bind the shared value to the input. This method is automatically called
    /// when the input is initialized.
    /// The default implementation sets up the update callback and calls
    /// [Self::init]. Implementors can override this method to
    /// customize the binding behavior.
    fn bind_shared_value(self, container: &OwnedSharedContainer, property: ValueContainer, runtime: &Runtime) {
        let reference = container.derive_with_max_mutability();
        if !reference.can_mutate() {
            panic!(
                "Cannot bind an input to the property {} because the shared container is immutable",
                property
            );
        }
        let weak = reference.downgrade();
        let runtime_clone = runtime.clone();

        let update_callback = move |new_value: T| {
            let Some(container) = weak.upgrade() else {
                return false;
            };
            let mut container = SharedContainer::Referenced(container);
            if let Err(e) = container.try_set_entry(
                vec![],
                UpdateSource::not_applied(Endpoint::LOCAL),
                SetEntryUpdateData::new(property.clone(), new_value.to_value_container()),
                runtime_clone.shared_references_cache_refcell(),
            ) {
                warn!("Failed to update bound property {}: {:?}", property, e);
            }
            true
        };
        self.init(runtime, update_callback);
    }

    /// Binds the update callback to the input. This method is automatically
    /// called by [Self::bind_shared_value] when the input is initialized.
    /// Calling the callback with the new value will update the bound shared
    /// value.
    /// The callback returns `false` once the shared value no longer exists.
    fn init(self, runtime: &Runtime, callback: impl Fn(T) -> bool + 'static);
}
