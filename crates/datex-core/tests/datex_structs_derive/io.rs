use core::cell::{Cell, RefCell};
use datex_core::channel::mpsc::{UnboundedReceiver, UnboundedSender, create_unbounded_channel};
use datex_core::io::input::{DatexInput, DatexInstanceInput};
use datex_core::io::output::{DatexInstanceOutput, DatexOutput};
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
use tokio::task::{LocalSet, spawn_local, yield_now};

thread_local! {
    static EXAMPLE_BOOLEAN_OUTPUT: Cell<bool> = const { Cell::new(false) };
}
thread_local! {
    static INPUT_RECEIVER: RefCell<Option<UnboundedReceiver<bool>>> = const { RefCell::new(None) };
}

struct ExampleBooleanInput;
impl DatexInput<bool> for ExampleBooleanInput {
    fn init(runtime: &Runtime, callback: impl Fn(bool) -> bool + 'static) {
        let Some(mut rx) = INPUT_RECEIVER.take() else { return };
        spawn_local(async move {
            while let Some(new_value) = rx.next().await {
                callback(new_value);
            }
        });
    }
}

struct ExampleBooleanOutput;

impl DatexOutput<bool> for ExampleBooleanOutput {
    fn init(initial_value: &bool, _runtime: &Runtime) -> impl Fn(&bool) + 'static {
        EXAMPLE_BOOLEAN_OUTPUT.set(*initial_value);
        |new_value| EXAMPLE_BOOLEAN_OUTPUT.set(*new_value)
    }
}

#[derive(Datex, Debug, Clone, PartialEq, Default)]
struct IoExample {
    #[output(ExampleBooleanOutput)]
    bool_output: bool,
    #[input(ExampleBooleanInput)]
    bool_input: bool,
}

#[test]
fn output_is_received() {
    let runtime = Runtime::stub();
    let mut example = IoExample::default_shared(&runtime);

    EXAMPLE_BOOLEAN_OUTPUT.set(false);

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

#[tokio::test]
async fn input_is_updated() {
    LocalSet::new()
        .run_until(async {
            let (mut tx, rx) = create_unbounded_channel();
            INPUT_RECEIVER.set(Some(rx));

            let runtime = Runtime::stub();
            let example = IoExample::default_shared(&runtime);

            tx.start_send(true).expect("Failed to send");
            yield_now().await;

            assert_eq!(example.borrow().bool_input, true);
        })
        .await;
}

struct ExampleBooleanInstanceIo {
    metadata: String,
}

impl DatexInstanceOutput<bool> for ExampleBooleanInstanceIo {
    fn init(&self, initial_value: &bool, _runtime: &Runtime) -> impl Fn(&bool) + 'static {
        EXAMPLE_BOOLEAN_OUTPUT.set(*initial_value);
        |new_value| EXAMPLE_BOOLEAN_OUTPUT.set(*new_value)
    }
}

impl DatexInstanceInput<bool> for ExampleBooleanInstanceIo {
    fn init(self, runtime: &Runtime, callback: impl Fn(bool) -> bool + 'static) {
        let Some(mut rx) = INPUT_RECEIVER.take() else { return };
        spawn_local(async move {
            while let Some(new_value) = rx.next().await {
                callback(new_value);
            }
        });
    }
}

#[derive(Datex, Debug, Clone, PartialEq, Default)]
struct IoInstanceExample {
    #[output(ExampleBooleanInstanceIo { metadata: "example".to_string() })]
    bool_output: bool,
    #[input(ExampleBooleanInstanceIo { metadata: "example".to_string() })]
    bool_input: bool,
}

#[test]
fn instance_output_is_received() {
    let runtime = Runtime::stub();
    let mut example = IoInstanceExample::default_shared(&runtime);

    EXAMPLE_BOOLEAN_OUTPUT.set(false);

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

#[tokio::test]
async fn instance_input_is_updated() {
    LocalSet::new()
        .run_until(async {
            let (mut tx, rx) = create_unbounded_channel();
            INPUT_RECEIVER.set(Some(rx));

            let runtime = Runtime::stub();
            let example = IoInstanceExample::default_shared(&runtime);

            tx.start_send(true).expect("Failed to send");
            yield_now().await;

            assert_eq!(example.borrow().bool_input, true);
        })
        .await;
}
