//! Registry for top-level Rust functions annotated with `#[datex]`.
//! Each registered function is exposed as an endpoint property with its name.
use crate::datex_registry::registry_collect;
use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::values::value_container::ValueContainer;

#[derive(Debug)]
pub struct DatexFunctionRegistration {
    /// Name of the endpoint property: the function name, or `#[datex(name =
    /// "...")]`.
    pub name: &'static str,
    /// Creates the callable value for this function.
    pub create_function: fn(memory: &mut SharedReferencesCache) -> ValueContainer,
}

registry_collect!(
    DatexFunctionRegistration,
    DATEX_FUNCTION_REGISTRATIONS,
    all_datex_function_registrations
);

/// Returns all registered top-level functions as (name, callable value).
pub fn get_all_functions(memory: &mut SharedReferencesCache) -> Vec<(String, ValueContainer)> {
    all_datex_function_registrations()
        .map(|registration| (registration.name.to_string(), (registration.create_function)(memory)))
        .collect()
}
