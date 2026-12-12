use datex_core::datex_registry::all_datex_function_registrations;
use datex_core::runtime::RuntimeInternal;
use datex_macros_internal::datex;

/// Adds two numbers (exposed as endpoint property `top_level_add`).
#[datex]
pub fn top_level_add(a: u8, b: u8) -> u8 {
    a + b
}

/// Exposed under a custom name.
#[datex(name = "renamed_top_level_fn")]
fn top_level_renamed() -> u8 {
    42
}

#[datex]
mod module_with_nested_datex_fn {
    use super::*;

    /// Has a nested #[datex], but must only be exposed through the module,
    /// not as a separate top-level endpoint property.
    #[datex]
    pub fn nested_fn() -> u8 {
        1
    }
}

fn registered_function_names() -> Vec<&'static str> {
    all_datex_function_registrations().map(|r| r.name).collect()
}

#[test]
fn top_level_fns_are_registered() {
    let names = registered_function_names();
    assert!(names.contains(&"top_level_add"), "{names:?}");
    assert!(names.contains(&"renamed_top_level_fn"), "{names:?}");
    assert!(!names.contains(&"top_level_renamed"), "{names:?}");
}

#[test]
fn nested_module_fns_are_not_registered_as_top_level() {
    assert!(!registered_function_names().contains(&"nested_fn"));
}

#[test]
fn top_level_fns_are_endpoint_properties() {
    let runtime = RuntimeInternal::stub();
    assert!(runtime.get_endpoint_property_by_name("top_level_add").is_some());
    assert!(runtime.get_endpoint_property_by_name("renamed_top_level_fn").is_some());
    // the module is still exposed as before
    assert!(
        runtime
            .get_endpoint_property_by_name("module_with_nested_datex_fn")
            .is_some()
    );

    // still callable as a normal rust function
    assert_eq!(top_level_add(1, 2), 3);
    assert_eq!(top_level_renamed(), 42);
}
