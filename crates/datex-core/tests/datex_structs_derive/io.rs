use core::cell::Cell;
use datex_core::io::output::DatexOutput;
use datex_core::runtime::Runtime;
use datex_core::shared_values::base_shared_value_container::observers::TransceiverId;
use datex_core::shared_values::{OwnedSharedContainer, SharedContainer};
use datex_core::shared_wrappers::shared::shared_owned::Shared;
use datex_core::shared_wrappers::shared::to_shared::DefaultShared;
use datex_core::value_updates::update_data::{SetEntryUpdateData, Update};
use datex_core::value_updates::update_handler::UpdateHandler;
use datex_core::values::core_values::endpoint::Endpoint;
use datex_core::values::value::Value;
use datex_macros_internal::Datex;

struct ExampleBooleanInput;

static mut EXAMPLE_BOOLEAN_INPUT: Cell<bool> = Cell::new(false);

struct ExampleBooleanOutput;
impl DatexOutput<bool> for ExampleBooleanOutput {
    fn bind_shared_value(container: &OwnedSharedContainer, property: Value) {
        println!("Binding shared value: {:?} with property: {:?}", container, property);
        container
            .observe(|update: &Update| {
                println!("Received update: {:?}", update);
            })
            .expect("Failed to observe shared container");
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
}
