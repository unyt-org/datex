use crate::shared_values::OwnedSharedContainer;
use crate::shared_values::base_shared_value_container::observers::Observer;
use crate::values::core_values::native::DatexNative;
use crate::values::value_container::ValueContainer;

/// Trait that can be used with the `#[output]` attribute of a derived Datex
/// struct to define custom behavior for handling updates to shared values.
pub trait DatexOutput<T: DatexNative>: Default
where
    Self: 'static,
{
    /// Bind the shared value to the output. This method is automatically called
    /// when the output is initialized. The default implementation of this
    /// method will observe the shared container and call [Self::on_update] when
    /// the value is updated. Implementors can override this method to provide
    /// custom behavior for binding the shared value.
    fn bind_shared_value(self, container: &OwnedSharedContainer, property: ValueContainer) {
        container
            .observe(Observer::new_for_property(property, move |new_value: &T| {
                self.on_update(new_value);
            }))
            .expect("Failed to observe shared container");
    }

    /// Handle updates to the shared value. This method is automatically called
    /// via the default implementation of [Self::bind_shared_value] when the
    /// shared value is updated. Implementors should define how to handle the
    /// new value in this method.
    fn on_update(&self, new_value: &T);
}
