use core::cell::Cell;
use datex_core::io::output::DatexOutput;
use datex_core::runtime::Runtime;
use datex_core::shared_values::base_shared_value_container::observers::{Observer, TransceiverId};
use datex_core::shared_values::{OwnedSharedContainer, SharedContainer};
use datex_core::shared_wrappers::shared::shared_owned::Shared;
use datex_core::shared_wrappers::shared::to_shared::DefaultShared;
use datex_core::value_updates::update_data::{SetEntryUpdateData, Update};
use datex_core::value_updates::update_handler::UpdateHandler;
use datex_core::values::core_values::endpoint::Endpoint;
use datex_core::values::value::Value;
use datex_core::values::value_container::ValueContainer;
use datex_macros_internal::Datex;
use lazy_static::lazy_static;

struct ExampleBooleanInput;

thread_local! {
    static EXAMPLE_BOOLEAN_OUTPUT: Cell<bool> = const { Cell::new(false) };
}

#[derive(Default)]
struct ExampleBooleanOutput;

impl DatexOutput<bool> for ExampleBooleanOutput {
    fn on_update(&self, new_value: &bool) {
        println!("Received update: {:?}", new_value);
        EXAMPLE_BOOLEAN_OUTPUT.with(|cell| {
            cell.set(*new_value);
        });
    }
}

#[derive(Datex, Debug, Clone, PartialEq, Default)]
struct IoExample {
    #[output(ExampleBooleanOutput)]
    bool_output: bool,
    bool_input: bool,
}

#[test]
fn output_is_received() {
    let runtime = Runtime::stub();
    let mut example = IoExample::default_shared(&runtime);

    example
        .try_set_entry(
            vec![],
            TransceiverId::Remote(Endpoint::new("@test")),
            SetEntryUpdateData {
                key: "bool_output".into(),
                value: true.into(),
            },
            runtime.shared_references_cache_refcell(),
        )
        .expect("Failed to set entry");

    assert_eq!(example.borrow().bool_output, true);
    assert_eq!(EXAMPLE_BOOLEAN_OUTPUT.get(), true);
}
