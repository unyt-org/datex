use core::ops::DerefMut;
use datex_core::datex_registry::all_datex_function_registrations;
use datex_core::random::RandomState;
use datex_core::runtime::Runtime;
use datex_core::traits::apply::{Apply, ApplyArgument};
use datex_core::values::core_values::integer::typed_integer::TypedInteger;
use datex_core::values::core_values::map::Map;
use datex_core::values::value::Value;
use datex_core::values::value_container::ValueContainer;
use datex_macros_internal::datex;
use indexmap::IndexMap;

#[datex]
pub fn native_arg_sum_map(map: IndexMap<u32, u8, RandomState>) -> u32 {
    map.values().map(|v| *v as u32).sum()
}

fn get_callable(runtime: &Runtime, name: &str) -> ValueContainer {
    let registration = all_datex_function_registrations()
        .find(|r| r.name == name)
        .unwrap_or_else(|| panic!("{name} not registered"));
    let cache = runtime.shared_references_cache_refcell();
    (registration.create_function)(cache.borrow_mut().deref_mut())
}

fn datex_map(entries: &[(u32, u8)]) -> ValueContainer {
    let map = Map::from(
        entries
            .iter()
            .map(|(k, v)| {
                (
                    ValueContainer::from(Value::from(TypedInteger::U32(*k))),
                    ValueContainer::from(Value::from(TypedInteger::U8(*v))),
                )
            })
            .collect::<Vec<_>>(),
    );
    ValueContainer::from(Value::from(map))
}

#[test]
fn datex_map_is_converted_to_index_map() {
    let runtime = Runtime::stub();
    let callable = get_callable(&runtime, "native_arg_sum_map");

    let (res, _) = callable
        .try_apply_sync_checked(&runtime, vec![ApplyArgument::from(datex_map(&[(1, 2), (3, 4)]))])
        .unwrap();
    assert_eq!(res.unwrap().try_as::<u32>().unwrap(), &6u32);
}

#[test]
fn empty_datex_map_is_converted_to_empty_index_map() {
    let runtime = Runtime::stub();
    let callable = get_callable(&runtime, "native_arg_sum_map");

    let (res, _) = callable
        .try_apply_sync_checked(&runtime, vec![ApplyArgument::from(datex_map(&[]))])
        .unwrap();
    assert_eq!(res.unwrap().try_as::<u32>().unwrap(), &0u32);
}

#[test]
fn wrong_argument_type_returns_error_instead_of_panicking() {
    let runtime = Runtime::stub();
    let callable = get_callable(&runtime, "native_arg_sum_map");

    let result = callable.try_apply_sync_checked(&runtime, vec![ApplyArgument::from(TypedInteger::U8(1))]);
    assert!(
        matches!(result, Err(ref e) if format!("{e:?}").contains("InvalidArgument")),
        "{result:?}"
    );
}

#[derive(datex_macros_internal::Datex, Debug, Clone)]
#[datex(structural)]
pub struct NativeArgReading {
    pub value: u8,
}

#[datex]
pub fn native_arg_sum_readings(map: IndexMap<u32, NativeArgReading, RandomState>) -> u32 {
    map.values().map(|r| r.value as u32).sum()
}

#[test]
fn datex_map_of_structs_is_converted() {
    let runtime = Runtime::stub();
    let callable = get_callable(&runtime, "native_arg_sum_readings");

    let reading = |v: u8| {
        ValueContainer::from(Value::from(Map::from(vec![(
            "value",
            ValueContainer::from(Value::from(TypedInteger::U8(v))),
        )])))
    };
    let map = Map::from(vec![
        (ValueContainer::from(Value::from(TypedInteger::U32(1))), reading(5)),
        (ValueContainer::from(Value::from(TypedInteger::U32(2))), reading(7)),
    ]);

    let (res, _) = callable
        .try_apply_sync_checked(
            &runtime,
            vec![ApplyArgument::from(ValueContainer::from(Value::from(map)))],
        )
        .unwrap();
    assert_eq!(res.unwrap().try_as::<u32>().unwrap(), &12u32);
}
