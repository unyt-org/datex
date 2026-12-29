use crate::runtime::Runtime;
use crate::shared_values::OwnedSharedContainer;
use crate::shared_values::base_shared_value_container::observers::{ObserveOptions, Observer};
use crate::values::core_values::native::DatexNative;
use crate::values::value_container::ValueContainer;

/// Trait that can be used with the `#[output]` attribute of a derived Datex
/// struct to define custom behavior for handling updates to shared values.
pub trait DatexOutput<T: DatexNative>
where
    Self: 'static,
{
    /// Sets up the output with the current value and returns the callback that
    /// is called with each new value.
    fn init(initial_value: &T, runtime: &Runtime) -> impl Fn(&T) + 'static;

    /// Calls the callback when the property changes.
    fn bind_shared_value(
        container: &OwnedSharedContainer,
        property: ValueContainer,
        on_update: impl Fn(&T) + 'static,
        _runtime: &Runtime,
    ) {
        container
            .observe(Observer::new_for_property_with_options(
                property,
                on_update,
                ObserveOptions {
                    relay_own_updates: true,
                },
            ))
            .expect("Failed to observe shared container");
    }
}

/// Trait that can be used with the `#[output]` attribute of a derived Datex
/// struct to define custom behavior for handling updates to shared values.
/// In contrast to [DatexOutput], this trait is used with an instance of a
/// struct, allowing it to be initialized with instance-specific data.
pub trait DatexInstanceOutput<T: DatexNative>
where
    Self: Sized + 'static,
{
    /// Sets up the output with the current value and returns the callback that
    /// is called with each new value.
    fn init(&self, initial_value: &T, runtime: &Runtime) -> impl Fn(&T) + 'static;

    /// Calls the callback when the property changes.
    fn bind_shared_value(
        self,
        container: &OwnedSharedContainer,
        property: ValueContainer,
        on_update: impl Fn(&T) + 'static,
        _runtime: &Runtime,
    ) {
        container
            .observe(Observer::new_for_property_with_options(
                property,
                on_update,
                ObserveOptions {
                    relay_own_updates: true,
                },
            ))
            .expect("Failed to observe shared container");
    }
}
