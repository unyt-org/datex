//! Numbers in updates are cast to the number type of the updated property, e.g.
//! JS numbers (always f64) or integers without suffix.
use alloc::rc::Rc;
use core::cell::RefCell;
use datex_core::prelude::*;
use datex_core::runtime::Runtime;
use datex_core::shared_values::base_shared_value_container::observers::{Observer, TransceiverId};
use datex_core::shared_wrappers::shared::shared_owned::Shared;
use datex_core::shared_wrappers::shared::to_shared::ToShared;
use datex_core::value_updates::update_data::{Update, UpdateData, UpdateOperation};
use datex_core::value_updates::update_handler::UpdateHandler;
use datex_core::values::core_values::decimal::Decimal;
use datex_core::values::core_values::integer::Integer;
use datex_core::values::value_container::ValueContainer;
use datex_macros_internal::Datex;

#[derive(Datex, Debug, Clone, PartialEq)]
struct Lights {
    color: u32,
    signed: i8,
    big: u64,
    optional: Option<u8>,
    float: f32,
    double: f64,
    list: Vec<u8>,
}

fn lights(runtime: &Runtime) -> Shared<Lights> {
    Lights {
        color: 1,
        signed: 1,
        big: 1,
        optional: None,
        float: 1.0,
        double: 1.0,
        list: vec![1, 2],
    }
    .shared(runtime)
}

/// Returns true if the update was ok
fn update(
    lights: &mut Shared<Lights>,
    runtime: &Runtime,
    path: Vec<ValueContainer>,
    operation: UpdateOperation,
) -> bool {
    lights
        .try_handle_update(
            Update::new(TransceiverId::Dif(0), UpdateData::new_with_path(operation, path)),
            runtime.shared_references_cache_refcell(),
        )
        .is_ok()
}

fn set(key: &'static str, value: impl Into<ValueContainer>) -> UpdateOperation {
    UpdateOperation::set_entry(key.into(), value.into())
}

#[test]
fn f64_numbers_conversion() {
    let runtime = Runtime::stub();
    let mut lights = lights(&runtime);
    for (key, value) in [
        ("color", 16711680.0),
        ("signed", -5.0),
        ("big", 9007199254740991.0),
        ("optional", 3.0),
        ("float", 0.1),
        ("double", 2.0),
    ] {
        assert!(update(&mut lights, &runtime, vec![], set(key, value)), "{key}");
    }
    assert_eq!(
        *lights.borrow(),
        Lights {
            color: 0xff0000,
            signed: -5,
            big: 9007199254740991,
            optional: Some(3),
            float: 0.1,
            double: 2.0,
            list: vec![1, 2],
        }
    );
}

#[test]
fn observers_receive_converted_number() {
    let runtime = Runtime::stub();
    let mut lights = lights(&runtime);
    let received = Rc::new(RefCell::new(vec![]));
    let received_clone = received.clone();
    lights
        .container()
        .observe(Observer::new_for_property("color", move |color: &u32| {
            received_clone.borrow_mut().push(*color)
        }))
        .unwrap();

    assert!(update(&mut lights, &runtime, vec![], set("color", 16711680.0)));
    assert!(update(&mut lights, &runtime, vec![], set("color", Integer::from(2i64))));
    assert!(update(&mut lights, &runtime, vec![], set("color", 3u8)));
    assert!(update(
        &mut lights,
        &runtime,
        vec![],
        set("color", Decimal::from(4.0f64))
    ));
    assert_eq!(*received.borrow(), vec![0xff0000, 2, 3, 4]);
}

#[test]
fn numbers_too_large() {
    let runtime = Runtime::stub();
    let mut lights = lights(&runtime);
    for (key, value) in [
        ("color", 1.5),
        ("color", -1.0),
        ("color", 4294967296.0),
        ("offset", 128.0),
        ("color", f64::NAN),
    ] {
        assert!(
            !update(&mut lights, &runtime, vec![], set(key, value)),
            "{key} = {value}"
        );
    }
    assert!(!update(
        &mut lights,
        &runtime,
        vec![],
        set("color", Decimal::from(1.5f64))
    ));
    assert!(!update(
        &mut lights,
        &runtime,
        vec![],
        set("offset", Integer::from(300i64))
    ));
    assert_eq!(lights.borrow().color, 1);
    assert_eq!(lights.borrow().signed, 1);
}
