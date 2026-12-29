use datex_core::prelude::*;
use datex_core::runtime::Runtime;
use datex_core::shared_values::base_shared_value_container::observers::TransceiverId;
use datex_core::shared_wrappers::shared::to_shared::ToShared;
use datex_core::traits::structural_eq::StructuralEq;
use datex_core::traits::value_eq::ValueEq;
use datex_core::value_updates::update_data::SetEntryUpdateData;
use datex_core::value_updates::update_handler::UpdateHandler;
use datex_core::values::core_value::CoreValue;
use datex_core::values::core_values::integer::Integer;
use datex_core::values::core_values::map::Map;
use datex_core::values::value::Value;
use datex_core::values::value_container::ValueContainer;
use datex_macros_internal::Datex;

#[derive(Datex, Debug, PartialEq)]
#[datex(structural)]
struct Example {
    a: u8,
    b: i32,
    c: Option<u8>,
}

fn base_integer(value: i64) -> ValueContainer {
    ValueContainer::Local(CoreValue::Integer(Integer::from(value)).into())
}

/// {a: _, b: _, c: _} with base integers (no typed integers)
fn example_map(a: i64, b: i64, c: i64) -> Value {
    let entries = [("a", a), ("b", b), ("c", c)];
    CoreValue::Map(
        entries
            .into_iter()
            .map(|(key, value)| (ValueContainer::from(key), base_integer(value)))
            .collect::<Map>(),
    )
    .into()
}

#[test]
fn integer_map_to_struct() {
    let example: Example = example_map(1, -2, 3).try_convert_into_value().unwrap();
    assert_eq!(
        example,
        Example {
            a: 1,
            b: -2,
            c: Some(3)
        }
    );

    // 300 and -1 dont fit in u8
    assert!(example_map(300, 2, 3).try_convert_into_value::<Example>().is_err());
    assert!(example_map(1, 2, -1).try_convert_into_value::<Example>().is_err());
}

#[test]
fn integer_assignment_to_struct_field() {
    let runtime = Runtime::stub();
    let mut example = Example { a: 1, b: 2, c: None }.shared(&runtime);
    let mut set = |key: &'static str, value| {
        example.try_set_entry(
            vec![],
            TransceiverId::Local,
            SetEntryUpdateData {
                key: key.into(),
                value: base_integer(value),
            },
            runtime.shared_references_cache_refcell(),
        )
    };
    assert!(set("a", 7).is_ok());
    assert!(set("b", -5).is_ok());
    assert!(set("c", 9).is_ok());
    assert!(set("a", 300).is_err());

    assert_eq!(
        *example.borrow(),
        Example {
            a: 7,
            b: -5,
            c: Some(9)
        }
    );
}

#[test]
fn integer_type_equality() {
    let native = Value::native(Example { a: 1, b: 2, c: Some(3) });
    // structural_eq ignores integer types, is true
    assert!(example_map(1, 2, 3).structural_eq(&native));
    // value_eq is false
    assert!(!example_map(1, 2, 3).value_eq(&native));
    assert!(!example_map(1, 2, 4).structural_eq(&native));

    // test for standalone integers
    assert!(Value::native(1u8).structural_eq(&Value::native(1i32)));
    assert!(!Value::native(1u8).value_eq(&Value::native(1i32)));
}
