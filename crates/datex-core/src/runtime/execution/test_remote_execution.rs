//! Remote execution tests, this module requires the `compiler` feature to be
//! enabled, as it uses the `execute` function which relies on compilation.
use crate::prelude::*;
use crate::runtime::execution::context::{ExecutionContext, ExecutionMode};
use crate::runtime::execution::execution_input::ExecutionCallerMetadata;
use crate::runtime::test_utils::use_mock_setup_with_two_connected_runtimes;
use crate::shared_values::base_shared_value_container::observers::{ObserveOptions, Observer, TransceiverId};
use crate::shared_values::traits::SharedContainerCommon;
use crate::shared_values::{OwnedSharedContainer, PointerAddress, SharedContainer, SharedContainerMutability};
use crate::value_updates::update_data::{SetEntryUpdateData, Update, UpdateOperation};
use crate::value_updates::update_handler::UpdateHandler;
use crate::value_updates::update_source::UpdateSource;
use crate::values::core_values::endpoint::Endpoint;
use crate::values::core_values::instant::Instant;
use crate::values::core_values::integer::Integer;
use crate::values::core_values::list::List;
use crate::values::value_container::ValueContainer;

use crate::runtime::Runtime;
use crate::shared_wrappers::shared::to_shared::ToShared;
use crate::traits::convert_value_container::ConvertValueContainer;
use crate::values::core_value::CoreValue;
use crate::values::core_values::map::Map;
use crate::values::value::Value;
use core::assert_matches;
use core::cell::Cell;
use core::ops::DerefMut;
use datex_macros_internal::Datex;
use tokio::task::yield_now;

#[tokio::test]
pub async fn basic_remote_execution() {
    flexi_logger::init();
    let endpoint_a = Endpoint::new("@test_a");
    let endpoint_b = Endpoint::new("@test_b");

    use_mock_setup_with_two_connected_runtimes(endpoint_a.clone(), endpoint_b.clone(), async |runtime_a, runtime_b| {
        runtime_a.com_hub().print_metadata();
        runtime_b.com_hub().print_metadata();

        // create an execution context for @test_b
        let mut remote_execution_context = ExecutionContext::remote_unbounded(vec![endpoint_b], runtime_b);

        // execute script remotely on @test_b
        let result = runtime_a
            .execute("1 + 2", &[], Some(&mut remote_execution_context), false)
            .await;
        assert_eq!(result.unwrap().unwrap(), ValueContainer::from(Integer::from(3i8)));

        let result = runtime_a
            .execute("2 + 3", &[], Some(&mut remote_execution_context), false)
            .await;
        assert_eq!(result.unwrap().unwrap(), ValueContainer::from(Integer::from(5i8)));
    })
    .await;
}

#[tokio::test]
pub async fn remote_execution_persistent_context() {
    flexi_logger::init();
    let endpoint_a = Endpoint::new("@test_a");
    let endpoint_b = Endpoint::new("@test_b");

    use_mock_setup_with_two_connected_runtimes(endpoint_a.clone(), endpoint_b.clone(), async |runtime_a, runtime_b| {
        // create an execution context for @test_b
        let mut remote_execution_context = ExecutionContext::remote_unbounded(vec![endpoint_b], runtime_b);

        // execute script remotely on @test_b
        let result = runtime_a
            .execute(
                "const x = 10; clone x", // FIXME: auto copy for integer?
                &[],
                Some(&mut remote_execution_context),
                false,
            )
            .await;
        assert_eq!(result.unwrap().unwrap(), ValueContainer::from(Integer::from(10i8)));

        // execute another script that uses the previous context
        let result = runtime_a
            .execute("x + 5", &[], Some(remote_execution_context), false)
            .await;
        assert_eq!(result.unwrap().unwrap(), ValueContainer::from(Integer::from(15i8)));
    })
    .await;
}

#[tokio::test]
pub async fn remote_inline() {
    let endpoint_a = Endpoint::new("@test_a");
    let endpoint_b = Endpoint::new("@test_b");

    use_mock_setup_with_two_connected_runtimes(
        endpoint_a.clone(),
        endpoint_b.clone(),
        async |runtime_a, _runtime_b| {
            // create an execution context for @test_b
            let mut execution_context = ExecutionContext::local(
                ExecutionMode::unbounded(),
                runtime_a.clone(),
                ExecutionCallerMetadata::local_default(),
            );

            // execute script remotely on @test_b
            let result = runtime_a
                .execute("@test_b :: 1 + 2", &[], Some(&mut execution_context), false)
                .await;
            assert_eq!(result.unwrap().unwrap(), ValueContainer::from(Integer::from(3i8)));
        },
    )
    .await;
}

#[tokio::test]
pub async fn remote_inline_implicit_context() {
    let endpoint_a = Endpoint::new("@test_a");
    let endpoint_b = Endpoint::new("@test_b");

    use_mock_setup_with_two_connected_runtimes(
        endpoint_a.clone(),
        endpoint_b.clone(),
        async |runtime_a, _runtime_b| {
            // execute script remotely on @test_b
            let result = runtime_a
                .execute("@test_b :: 1 + 2", &[], None::<ExecutionContext>, false)
                .await;
            assert_eq!(result.unwrap().unwrap(), ValueContainer::from(Integer::from(3i8)));
        },
    )
    .await;
}

#[tokio::test]
pub async fn remote_shared_value_inject_move() {
    flexi_logger::init();
    let endpoint_a = Endpoint::new("@test_a");
    let endpoint_b = Endpoint::new("@test_b");

    use_mock_setup_with_two_connected_runtimes(
        endpoint_a.clone(),
        endpoint_b.clone(),
        async |runtime_a, _runtime_b| {
            // execute script remotely on @test_b
            let result = runtime_a
                .execute(
                    "var x = shared 42; @test_b :: x + 1",
                    &[],
                    None::<ExecutionContext>,
                    false,
                )
                .await;
            assert_eq!(result.unwrap().unwrap(), ValueContainer::from(Integer::from(43)));
        },
    )
    .await;
}

#[tokio::test]
pub async fn remote_shared_value_inject_ref() {
    flexi_logger::init();
    let endpoint_a = Endpoint::new("@test_a");
    let endpoint_b = Endpoint::new("@test_b");

    use_mock_setup_with_two_connected_runtimes(
        endpoint_a.clone(),
        endpoint_b.clone(),
        async |runtime_a, _runtime_b| {
            // execute script remotely on @test_b
            let result = runtime_a
                .execute(
                    "var x = shared 42; @test_b :: ['x + 1, 'x]",
                    &[],
                    None::<ExecutionContext>,
                    false,
                )
                .await
                .unwrap()
                .unwrap();

            let result_list = result.try_into_value::<List>().unwrap();
            let result_vec = result_list.as_vec();

            // 'x + 1
            assert_eq!(result_vec[0], ValueContainer::from(Integer::from(43)));

            // 'x
            if let ValueContainer::Shared(shared_container) = &result_vec[1] {
                assert_matches!(shared_container, SharedContainer::Referenced(..));
                assert_matches!(shared_container.pointer_address(), PointerAddress::SelfOwned(..));
                assert_eq!(
                    *shared_container.inner().base_shared_container().mutability(),
                    SharedContainerMutability::Immutable
                );
                assert_eq!(
                    *shared_container.value_container(),
                    ValueContainer::from(Integer::from(42))
                )
            } else {
                panic!("Expected SharedContainer");
            }
        },
    )
    .await;
}

#[test_case::test_case("shared", SharedContainerMutability::Immutable ; "immutable")]
#[test_case::test_case("shared mut", SharedContainerMutability::Mutable ; "mutable")]
#[tokio::test]
pub async fn remote_shared_value_return(shared_string: &'static str, mutable_value: SharedContainerMutability) {
    let endpoint_a = Endpoint::new("@test_a");
    let endpoint_b = Endpoint::new("@test_b");

    use_mock_setup_with_two_connected_runtimes(
        endpoint_a.clone(),
        endpoint_b.clone(),
        async |runtime_a, _runtime_b| {
            // execute script remotely on @test_b
            let result = runtime_a
                .execute(
                    &format!("@test_b :: ({shared_string} 42)"),
                    &[],
                    None::<ExecutionContext>,
                    false,
                )
                .await
                .unwrap()
                .unwrap();

            if let ValueContainer::Shared(shared_container) = result {
                shared_container
                    .try_get_owned()
                    .expect("shared container should be owned");
                assert_matches!(shared_container.pointer_address(), PointerAddress::SelfOwned(..));
                assert_eq!(
                    *shared_container.inner().base_shared_container().mutability(),
                    mutable_value
                );
                assert_eq!(
                    *shared_container.value_container(),
                    ValueContainer::from(Integer::from(42))
                )
            } else {
                panic!("Expected SharedContainer");
            }
        },
    )
    .await;
}

#[test_case::test_case("shared", SharedContainerMutability::Immutable ; "immutable")]
#[test_case::test_case("shared mut", SharedContainerMutability::Mutable; "mutable")]
#[tokio::test]
pub async fn remote_shared_roundtrip_move(shared_string: &'static str, mutable_value: SharedContainerMutability) {
    flexi_logger::init();
    let endpoint_a = Endpoint::new("@test_a");
    let endpoint_b = Endpoint::new("@test_b");

    use_mock_setup_with_two_connected_runtimes(
        endpoint_a.clone(),
        endpoint_b.clone(),
        async |runtime_a, _runtime_b| {
            // execute script remotely on @test_b
            let result = runtime_a
                .execute(
                    &format!("const x = {shared_string} 42; @test_b :: (write_line 'x; x)"),
                    &[],
                    None::<ExecutionContext>,
                    false,
                )
                .await
                .unwrap()
                .unwrap();
            if let ValueContainer::Shared(shared_container) = result {
                shared_container
                    .try_get_owned()
                    .expect("shared container should be owned");
                assert_matches!(shared_container.pointer_address(), PointerAddress::SelfOwned(..));
                assert_eq!(
                    *shared_container.inner().base_shared_container().mutability(),
                    mutable_value
                );
                assert_eq!(
                    *shared_container.value_container(),
                    ValueContainer::from(Integer::from(42))
                )
            } else {
                panic!("Expected SharedContainer");
            }
        },
    )
    .await;
}

#[tokio::test]
pub async fn test_remote_datetime_literal() {
    let endpoint_a = Endpoint::new("@test_a");
    let endpoint_b = Endpoint::new("@test_b");

    use_mock_setup_with_two_connected_runtimes(
        endpoint_a.clone(),
        endpoint_b.clone(),
        async |runtime_a, _runtime_b| {
            let mut execution_context = ExecutionContext::local(
                ExecutionMode::unbounded(),
                runtime_a.clone(),
                ExecutionCallerMetadata::local_default(),
            );

            let result = runtime_a
                .execute(
                    "@test_b :: 2026-04-13T18:28:09.415Z",
                    &[],
                    Some(&mut execution_context),
                    false,
                )
                .await
                .unwrap()
                .unwrap();

            let expected = Instant::instant_from_iso("2026-04-13T18:28:09.415Z");
            assert_eq!(result, ValueContainer::from(Integer::new(expected.0)));
        },
    )
    .await;
}

#[tokio::test]
pub async fn test_remote_datetime_arithmetic() {
    let endpoint_a = Endpoint::new("@test_a");
    let endpoint_b = Endpoint::new("@test_b");

    use_mock_setup_with_two_connected_runtimes(
        endpoint_a.clone(),
        endpoint_b.clone(),
        async |runtime_a, _runtime_b| {
            let mut execution_context = ExecutionContext::local(
                ExecutionMode::unbounded(),
                runtime_a.clone(),
                ExecutionCallerMetadata::local_default(),
            );

            let result = runtime_a
                .execute(
                    "@test_b :: 2026-04-13T18:28:09.415Z + 1000",
                    &[],
                    Some(&mut execution_context),
                    false,
                )
                .await
                .unwrap()
                .unwrap();

            let expected = Instant::instant_from_iso("2026-04-13T18:28:10.415Z");
            assert_eq!(result, ValueContainer::from(Integer::new(expected.0)));
        },
    )
    .await;
}

#[tokio::test]
pub async fn test_remote_endpoint_property() {
    let endpoint_a = Endpoint::new("@test_a");
    let endpoint_b = Endpoint::new("@test_b");

    flexi_logger::init();
    use_mock_setup_with_two_connected_runtimes(endpoint_a.clone(), endpoint_b.clone(), async |runtime_a, runtime_b| {
        let mut execution_context = ExecutionContext::local(
            ExecutionMode::unbounded(),
            runtime_a.clone(),
            ExecutionCallerMetadata::local_default(),
        );

        // set property
        runtime_a
            .execute("@test_b.example = 42", &[], Some(&mut execution_context), false)
            .await
            .unwrap();

        let example_on_b = runtime_b.get_endpoint_property_by_name("example").unwrap();
        assert_eq!(*example_on_b, ValueContainer::from(Integer::from(42)));
        drop(example_on_b);

        // get property
        let result = runtime_a
            .execute("@test_b.example", &[], Some(&mut execution_context), false)
            .await
            .unwrap()
            .unwrap();

        assert_eq!(result, ValueContainer::from(Integer::from(42)));
    })
    .await;
}

#[tokio::test]
pub async fn test_remote_sync() {
    let endpoint_a = Endpoint::new("@test_a");
    let endpoint_b = Endpoint::new("@test_b");

    flexi_logger::init();
    use_mock_setup_with_two_connected_runtimes(endpoint_a.clone(), endpoint_b.clone(), async |runtime_a, runtime_b| {
        use crate::value_updates::update_data::UpdateData;

        let mut execution_context = ExecutionContext::local(
            ExecutionMode::unbounded(),
            runtime_a.clone(),
            ExecutionCallerMetadata::local_default(),
        );

        let mut shared_value_on_a = SharedContainer::new_owned_with_inferred_allowed_type(
            42,
            SharedContainerMutability::Mutable,
            runtime_a.pointer_address_provider_mut().deref_mut(),
            runtime_a.shared_references_cache_mut().deref_mut(),
        );

        let reference = ValueContainer::Shared(SharedContainer::Referenced(
            shared_value_on_a.derive_reference_with_max_mutability(),
        ));

        let result = runtime_a
            .execute(
                "@test_b :: (@@local.a = 'mut ?; @@local.a)",
                core::slice::from_ref(&reference),
                Some(&mut execution_context),
                false,
            )
            .await
            .unwrap()
            .unwrap();

        assert_eq!(
            match result {
                ValueContainer::Shared(shared) => shared,
                _ => unreachable!(),
            },
            shared_value_on_a
        );

        // trigger update a -> b
        shared_value_on_a
            .try_handle_update(
                Update::new(
                    TransceiverId::Local,
                    UpdateData::new(UpdateOperation::replace(ValueContainer::from(100))),
                ),
                runtime_a.shared_references_cache_refcell(),
            )
            .unwrap();

        // wait for update sync
        yield_now().await;
        yield_now().await;

        {
            let mut shared_value_on_b = runtime_b.get_endpoint_property_by_name_mut("a").unwrap();
            let shared_value_on_b = shared_value_on_b.shared_unchecked_mut();
            // same pointer addresses
            assert_eq!(
                shared_value_on_b.pointer_address().normalize_for_local(&endpoint_a),
                shared_value_on_a.pointer_address()
            );
            // not the same RCs
            assert_ne!(shared_value_on_b, &shared_value_on_a);

            // same values after sync
            assert_eq!(*shared_value_on_a.value_container(), ValueContainer::from(100));
            assert_eq!(
                *shared_value_on_b.value_container(),
                *shared_value_on_a.value_container()
            );

            // trigger update b -> a
            shared_value_on_b
                .try_handle_update(
                    Update::new(
                        TransceiverId::Local,
                        UpdateData::new(UpdateOperation::replace(ValueContainer::from(200))),
                    ),
                    runtime_b.shared_references_cache_refcell(),
                )
                .unwrap();
        }

        // wait for update sync
        yield_now().await;
        yield_now().await;
        yield_now().await;

        assert_eq!(
            *runtime_b
                .get_endpoint_property_by_name("a")
                .unwrap()
                .maybe_shared()
                .unwrap()
                .value_container(),
            ValueContainer::from(200)
        );

        assert_eq!(*shared_value_on_a.value_container(), ValueContainer::from(200));
    })
    .await;
}

#[derive(Datex, Debug, PartialEq)]
#[datex(structural)]
struct RemoteUpdateExample {
    a: u8,
}

async fn assert_remote_property_update(create: impl FnOnce(&Runtime) -> OwnedSharedContainer, expected: Value) {
    use_mock_setup_with_two_connected_runtimes(
        Endpoint::new("@test_a"),
        Endpoint::new("@test_b"),
        async move |runtime_a, runtime_b| {
            let container = create(&runtime_a);
            let update_count = Rc::new(Cell::new(0));
            let count = update_count.clone();
            container
                .observe(Observer::new(move |_| count.set(count.get() + 1)))
                .unwrap();

            // store a mutable reference on @test_b
            let reference = ValueContainer::Shared(SharedContainer::Referenced(container.derive_with_max_mutability()));
            runtime_a
                .execute(
                    "@test_b :: (@@local.x = 'mut ?)",
                    &[reference],
                    None::<ExecutionContext>,
                    false,
                )
                .await
                .unwrap();
            assert_eq!(update_count.get(), 0);

            // set the property on @test_b
            runtime_b
                .get_endpoint_property_by_name_mut("x")
                .unwrap()
                .shared_unchecked_mut()
                .try_set_entry(
                    vec![],
                    TransceiverId::Local,
                    SetEntryUpdateData {
                        key: "a".into(),
                        value: 7u8.into(),
                    },
                    runtime_b.shared_references_cache_refcell(),
                )
                .unwrap();

            // wait for the update to arrive on @test_a
            yield_now().await;
            yield_now().await;
            yield_now().await;

            assert_eq!(update_count.get(), 1);
            assert_eq!(*container.value_container(), ValueContainer::Local(expected));
        },
    )
    .await;
}

fn map_with_a(a: u8) -> Map {
    [(ValueContainer::from("a"), ValueContainer::from(a))]
        .into_iter()
        .collect()
}

#[tokio::test]
async fn remote_property_update_on_map() {
    assert_remote_property_update(
        |runtime| {
            OwnedSharedContainer::new_with_inferred_allowed_type(
                CoreValue::Map(map_with_a(1)),
                SharedContainerMutability::Mutable,
                runtime.pointer_address_provider_mut().deref_mut(),
                runtime.shared_references_cache_mut().deref_mut(),
            )
        },
        CoreValue::Map(map_with_a(7)).into(),
    )
    .await;
}

#[tokio::test]
async fn remote_property_update_on_struct() {
    assert_remote_property_update(
        |runtime| RemoteUpdateExample { a: 1 }.shared(runtime).into_container(),
        Value::native(RemoteUpdateExample { a: 7 }),
    )
    .await;
}

#[derive(Datex, Debug, PartialEq)]
#[datex(structural)]
struct RemoteAccessExample {
    a: u8,
}

#[tokio::test]
async fn remote_property_access_on_struct() {
    use_mock_setup_with_two_connected_runtimes(
        Endpoint::new("@test_a"),
        Endpoint::new("@test_b"),
        async move |runtime_a, runtime_b| {
            let container = RemoteAccessExample { a: 67 }.shared(&runtime_a);

            // store a mutable reference on @test_b
            let reference = ValueContainer::Shared(SharedContainer::Referenced(
                container.container().derive_with_max_mutability(),
            ));
            runtime_a
                .execute(
                    "@test_b :: (@@local.x = 'mut ?)",
                    &[reference],
                    None::<ExecutionContext>,
                    false,
                )
                .await
                .unwrap();

            // access the property on @test_b
            let result = runtime_b
                .execute("@test_b.x.a", &[], None::<ExecutionContext>, false)
                .await
                .unwrap()
                .unwrap();

            assert_eq!(result, ValueContainer::from(67u8));
        },
    )
    .await;
}

/// Creates a value on @test_a which is mirrored on @test_b, and calls `check`
/// with (owner runtime, subscriber runtime, owned container, owner update
/// count)
async fn with_mirrored_value(check: impl AsyncFnOnce(Runtime, Runtime, &OwnedSharedContainer, Rc<Cell<u32>>)) {
    use_mock_setup_with_two_connected_runtimes(
        Endpoint::new("@test_a"),
        Endpoint::new("@test_b"),
        async move |runtime_a, runtime_b| {
            let container = {
                let mut cache = runtime_a.shared_references_cache_refcell().borrow_mut();
                let mut provider = runtime_a.pointer_address_provider_mut();
                OwnedSharedContainer::new_native(
                    RemoteUpdateExample { a: 1 },
                    SharedContainerMutability::Mutable,
                    &mut provider,
                    &mut cache,
                )
            };
            let update_count = Rc::new(Cell::new(0));
            let count = update_count.clone();
            container
                .observe(Observer::new(move |_| count.set(count.get() + 1)))
                .unwrap();

            let reference =
                || ValueContainer::Shared(SharedContainer::Referenced(container.derive_with_max_mutability()));
            runtime_a.register_endpoint_property("x", reference());
            runtime_a
                .execute(
                    "@test_b :: (@@local.x = 'mut ?)",
                    &[reference()],
                    None::<ExecutionContext>,
                    false,
                )
                .await
                .unwrap();
            check(runtime_a, runtime_b, &container, update_count).await;
        },
    )
    .await;
}

fn mirrored_property(runtime: &Runtime) -> u8 {
    let property = runtime.get_endpoint_property_by_name("x").unwrap();
    let container = property.maybe_shared().unwrap().value_container();
    let ValueContainer::Local(value) = &*container else {
        panic!("expected local value")
    };
    let map = Map::try_convert_from_value_container(ValueContainer::Local(value.clone())).unwrap();
    map.try_get(&ValueContainer::from("a"))
        .unwrap()
        .clone()
        .try_convert_into_value::<u8>()
        .unwrap()
}

/// The caller of a remote script must get changes to values that
/// it is subscribed to, because it did not apply them itself
#[tokio::test]
async fn remote_script_updates_mirror_of_caller() {
    with_mirrored_value(async |_runtime_a, runtime_b, container, update_count| {
        runtime_b
            .execute("@test_a :: (@@local.x.a = 9u8)", &[], None::<ExecutionContext>, false)
            .await
            .unwrap();
        for _ in 0..10 {
            yield_now().await;
        }

        assert_eq!(
            *container.value_container(),
            ValueContainer::Local(Value::native(RemoteUpdateExample { a: 9 }))
        );
        assert_eq!(update_count.get(), 1);
        assert_eq!(mirrored_property(&runtime_b), 9);
    })
    .await;
}

/// An update that was already applied to the mirror must not be sent back.
#[tokio::test]
async fn synced_update_no_echo() {
    with_mirrored_value(async |_runtime_a, runtime_b, container, update_count| {
        let mirror_updates = Rc::new(Cell::new(0));
        let count = mirror_updates.clone();
        {
            let mut property = runtime_b.get_endpoint_property_by_name_mut("x").unwrap();
            let mirror = property.shared_unchecked_mut();
            mirror
                .observe(Observer::new_with_options(
                    move |_| count.set(count.get() + 1),
                    ObserveOptions {
                        relay_own_updates: true,
                    },
                ))
                .unwrap();
            mirror
                .try_set_entry(
                    vec![],
                    TransceiverId::Dif(1),
                    SetEntryUpdateData {
                        key: "a".into(),
                        value: 5u8.into(),
                    },
                    runtime_b.shared_references_cache_refcell(),
                )
                .unwrap();
        }
        for _ in 0..10 {
            yield_now().await;
        }

        assert_eq!(
            *container.value_container(),
            ValueContainer::Local(Value::native(RemoteUpdateExample { a: 5 }))
        );
        assert_eq!(update_count.get(), 1);
        assert_eq!(mirror_updates.get(), 1);
        assert_eq!(mirrored_property(&runtime_b), 5);
    })
    .await;
}

#[derive(Datex, Debug, PartialEq)]
struct RemoteLights {
    color: u32,
}

#[tokio::test]
async fn numbers_are_cast_on_subscriber_and_owner() {
    use_mock_setup_with_two_connected_runtimes(
        Endpoint::new("@test_a"),
        Endpoint::new("@test_b"),
        async move |runtime_a, runtime_b| {
            let lights_a = RemoteLights { color: 1 }.shared(&runtime_a);
            let received = Rc::new(core::cell::RefCell::new(vec![]));
            let received_clone = received.clone();
            lights_a
                .container()
                .observe(Observer::new(move |update: &Update| {
                    received_clone.borrow_mut().push(update.operation().clone())
                }))
                .unwrap();

            let reference = ValueContainer::Shared(SharedContainer::Referenced(
                lights_a.container().derive_with_max_mutability(),
            ));
            runtime_a
                .execute(
                    "@test_b :: (@@local.x = 'mut ?)",
                    &[reference],
                    None::<ExecutionContext>,
                    false,
                )
                .await
                .unwrap();

            let previous = {
                let mut property = runtime_b.get_endpoint_property_by_name_mut("x").unwrap();
                let mirror = property.shared_unchecked_mut();
                let mut set_f64 = |color: f64| {
                    mirror
                        .try_set_entry(
                            vec![],
                            TransceiverId::Dif(0),
                            SetEntryUpdateData {
                                key: "color".into(),
                                value: color.into(),
                            },
                            runtime_b.shared_references_cache_refcell(),
                        )
                        .unwrap()
                };
                set_f64(5.0);
                set_f64(15641326.0) // returns previous
            };
            assert_eq!(previous, Some(ValueContainer::from(5u32)));

            runtime_a.register_endpoint_property(
                "lights",
                ValueContainer::Shared(SharedContainer::Referenced(
                    lights_a.container().derive_with_max_mutability(),
                )),
            );

            for _ in 0..10 {
                yield_now().await;
            }
            runtime_b
                .execute(
                    "@test_a :: (@@local.lights.color = 0x00ff00)",
                    &[],
                    None::<ExecutionContext>,
                    false,
                )
                .await
                .unwrap();
            assert_eq!(lights_a.borrow().color, 0x00ff00);
            assert_eq!(
                *received.borrow(),
                vec![
                    UpdateOperation::set_entry("color".into(), 5u32.into()),
                    UpdateOperation::set_entry("color".into(), 15641326u32.into()),
                    UpdateOperation::set_entry("color".into(), 0x00ff00u32.into()),
                ]
            );
        },
    )
    .await;
}

#[tokio::test]
async fn bundle_updates() {
    with_mirrored_value(async |_runtime_a, runtime_b, container, _| {
        let received = Rc::new(core::cell::RefCell::new(vec![]));
        let received_clone = received.clone();
        container
            .observe(Observer::new_for_property("a", move |value: &u8| {
                received_clone.borrow_mut().push(*value)
            }))
            .unwrap();
        // each update block has its own context
        let block_count = || *runtime_b.com_hub().block_handler.current_context_id.borrow();
        let initial_block_count = block_count();

        for value in 0..200u8 {
            runtime_b
                .get_endpoint_property_by_name_mut("x")
                .unwrap()
                .shared_unchecked_mut()
                .try_set_entry(
                    vec![],
                    TransceiverId::Dif(0),
                    SetEntryUpdateData {
                        key: "a".into(),
                        value: value.into(),
                    },
                    runtime_b.shared_references_cache_refcell(),
                )
                .unwrap();
            // send first update directly
            if value == 0 {
                for _ in 0..20 {
                    yield_now().await;
                }
                assert_eq!(*received.borrow(), vec![0]);
            }
        }
        crate::task::sleep(core::time::Duration::from_millis(200)).await;

        assert_eq!(*received.borrow(), (0..200).collect::<Vec<u8>>());
        assert_eq!(block_count() - initial_block_count, 2);
    })
    .await;
}
