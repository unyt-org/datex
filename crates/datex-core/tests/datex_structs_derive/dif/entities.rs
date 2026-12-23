use crate::datex_structs_derive::dif::{
    deserialize_from_dif, deserialize_from_dif_default_ctx, serialize_to_json_value_default_ctx,
};
use core::cell::RefCell;
use datex_core::core_compiler::core_compilation_context::{CompileInput, DXBWithSharedValues};
use datex_core::core_compiler::value_compiler::compile_value_container;
use datex_core::dif::serde_context::SerdeContext;
use datex_core::libs::core::core_lib_id::CoreLibIdIndex;
use datex_core::libs::core::type_id::{CoreLibBaseTypeId, CoreLibVariantTypeId};
use datex_core::runtime::Runtime;
use datex_core::runtime::cache::shared_references_cache::SharedReferencesCache;
use datex_core::runtime::cache::shared_values_cache::SharedValuesCache;
use datex_core::runtime::execution::execution_input::ExecutionCallerMetadata;
use datex_core::runtime::execution::{ExecutionInput, ExecutionOptions, execute_dxb_sync};
use datex_core::shared_values::SharedContainer;
use datex_core::traits::convert_value_container::ConvertValueContainer;
use datex_core::traits::get_datex_type::GetDatexType;
use datex_core::types::r#type::Type;
use datex_core::values::core_value_with_classification::CoreValueWithClassification;
use datex_core::values::core_values::integer::typed_integer::IntegerTypeVariant;
use datex_core::values::value::Value;
use datex_core::values::value::value_classification::ValueTag;
use datex_core::values::value_container::ValueContainer;
use datex_macros_internal::Datex;

#[derive(Datex, Debug, Clone, PartialEq)]
struct NamedExampleEntityStruct {
    a: u8,
    b: String,
}

#[derive(Datex, Debug, Clone, PartialEq)]
struct NamedExampleEntityStructFake {
    a: u8,
    b: String,
}

#[test]
fn named_entity_struct_to_dif() {
    let cache = &mut SharedReferencesCache::default();

    let example = NamedExampleEntityStruct {
        a: 42,
        b: "Hello, Datex!".to_string(),
    };
    let example_vc = example.to_value_container();
    let serialized = serialize_to_json_value_default_ctx(example_vc);

    let ptr_address = match NamedExampleEntityStruct::datex_type(cache) {
        Type::Entity(entity_type) => entity_type.pointer_address().to_string(),
        _ => panic!("Expected NamedExampleEntityStruct to be an entity type"),
    };

    assert_eq!(
        serialized,
        serde_json::json!({
            "_": "c",
            "c": [ptr_address],
            "v": [
                 CoreLibIdIndex::from(CoreLibBaseTypeId::Map),
                {
                    "a": [CoreLibIdIndex::from(CoreLibVariantTypeId::Integer(IntegerTypeVariant::U8)), 42],
                    "b": "Hello, Datex!",
                }
            ]
        })
    );
}

#[test]
fn named_entity_struct_from_dif() {
    let runtime = Runtime::stub();

    let entity_type_ptr_address = match NamedExampleEntityStruct::datex_type(&mut runtime.shared_references_cache_mut())
    {
        Type::Entity(entity_type) => entity_type.pointer_address(),
        _ => panic!("Expected NamedExampleEntityStruct to be an entity type"),
    };

    // type must exist in the runtime cache
    let resolved_type_container = SharedContainer::Referenced(
        runtime
            .shared_references_cache()
            .get_owned_reference(&entity_type_ptr_address)
            .unwrap()
            .clone(),
    );

    // explicitly store the resolved type in the values cache to ensure it can
    // be deserialized correctly TODO: test this by first serializing the type?
    let mut values_cache = SharedValuesCache::default();
    values_cache.store_shared_container(resolved_type_container);
    let values_cache = RefCell::new(values_cache);
    let ctx = SerdeContext::new(&values_cache, runtime.shared_references_cache_refcell());

    let json_value = serde_json::json!({
        "_": "c",
        "c": [format!("'${}", entity_type_ptr_address.to_address_string())],
        "v": [
            CoreLibIdIndex::from(CoreLibBaseTypeId::Map),
            {
                "a": [CoreLibIdIndex::from(CoreLibVariantTypeId::Integer(IntegerTypeVariant::U8)), 42],
                "b": "Hello, Datex!",
            }
        ]
    });

    // TODO also allow deserialized: deserialize_from_dif(&ctx, &json_value)
    // directly by passing deserialize to inner val

    let deserialized_vc: ValueContainer = deserialize_from_dif(&ctx, &json_value);
    let deserialized: NamedExampleEntityStruct = deserialized_vc
        .try_into_value()
        .expect("Failed to convert ValueContainer to NamedExampleEntityStruct");

    assert_eq!(deserialized.a, 42);
    assert_eq!(deserialized.b, "Hello, Datex!");

    // cannot deserialize to a different struct with the same fields, as the
    // type pointer address will not match
    let deserialized_vc: ValueContainer = deserialize_from_dif(&ctx, &json_value);
    assert!(
        deserialized_vc
            .try_into_value::<NamedExampleEntityStructFake>()
            .is_err()
    );
}

#[derive(Datex, Debug, Clone, PartialEq)]
enum EntityEnum {
    Variant1,
    Variant2,
    Variant3(u8),
}

fn execute(runtime: &Runtime, dxb: DXBWithSharedValues) -> ValueContainer {
    execute_dxb_sync(ExecutionInput::new(
        dxb,
        ExecutionCallerMetadata::local_default(),
        ExecutionOptions::default(),
        runtime.clone(),
    ))
    .expect("execution failed")
    .expect("expected a value")
}

fn dxb_roundtrip(runtime: &Runtime, value: &ValueContainer) -> ValueContainer {
    let dxb = compile_value_container(
        value,
        CompileInput::new(&runtime.pointer_availability_lookup(), &[]),
        &mut runtime.shared_references_cache_mut(),
    );
    execute(runtime, dxb)
}

#[test]
fn entity_enum_to_dif_dxb_roundtrip() {
    let runtime = Runtime::stub();
    let u8_id = CoreLibIdIndex::from(CoreLibVariantTypeId::Integer(IntegerTypeVariant::U8));
    for (variant, tag, value) in [
        (
            EntityEnum::Variant1,
            serde_json::json!(["Variant1", true]),
            serde_json::json!(null),
        ),
        (
            EntityEnum::Variant2,
            serde_json::json!(["Variant2", true]),
            serde_json::json!(null),
        ),
        (
            EntityEnum::Variant3(3),
            serde_json::json!(["Variant3"]),
            serde_json::json!([u8_id, 3]),
        ),
    ] {
        let result = dxb_roundtrip(&runtime, &variant.to_value_container());
        let serialized = serialize_to_json_value_default_ctx(result);
        assert_eq!(serialized["_"], "c");
        assert_eq!(serialized["v"], serde_json::json!({ "_": "t", "t": tag, "v": value }));
    }
}

#[test]
fn tagged_with_dif() {
    let json_value = serde_json::json!({ "_": "t", "t": ["Variant1", true], "v": null });
    let value: CoreValueWithClassification = deserialize_from_dif_default_ctx(&json_value);
    assert_eq!(
        value.classification.tag,
        Some(ValueTag {
            name: "Variant1".to_string(),
            is_empty: true
        })
    );
}

#[test]
fn entity_enum_from_dif() {
    let sender = Runtime::stub();
    let receiver = Runtime::stub();
    let dxb = compile_value_container(
        &EntityEnum::Variant1.to_value_container(),
        CompileInput::new(&sender.pointer_availability_lookup(), &[]),
        &mut sender.shared_references_cache_mut(),
    );
    let value = execute(&receiver, dxb);
    let ValueContainer::Local(Value::Core(core)) = &value else {
        panic!("expected a core value");
    };
    let entity_type = core.classification.entity_type.clone().expect("expected entity type");

    let mut values_cache = SharedValuesCache::default();
    values_cache.store_shared_container(entity_type.shared_container().clone());
    let values_cache = RefCell::new(values_cache);
    let ctx = SerdeContext::new(&values_cache, receiver.shared_references_cache_refcell());

    let address = format!("'${}", entity_type.pointer_address().to_address_string());
    let json_value = serde_json::json!({
        "_": "c",
        "c": [address, []],
        "v": { "_": "t", "t": ["Variant1", true], "v": [CoreLibIdIndex::from(CoreLibBaseTypeId::Unit), null] }
    });
    let deserialized: ValueContainer = deserialize_from_dif(&ctx, &json_value);
    let serialized = serialize_to_json_value_default_ctx(&deserialized);
    assert_eq!(serialized["_"], "c");
    assert_eq!(
        serialized["v"],
        serde_json::json!({ "_": "t", "t": ["Variant1", true], "v": null })
    );
    #[cfg(feature = "decompiler")]
    assert!(
        datex_core::decompiler::ast_to_source_code::value_to_source_code_default(&deserialized).contains("#Variant1")
    );
}
