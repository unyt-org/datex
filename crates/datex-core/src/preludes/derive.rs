#[macro_export]
macro_rules! derive_prelude {
    () => {
        #[allow(unused_imports)]
        use $crate::{
            core_compiler::{to_instructions::ToInstructions, value_visitor::ValueVisitor},
            datex_registry::get_impls_for,
            datex_registry::*,
            dif::{
                deserialize_serde_context::DeserializeSerdeContext,
                deserialize_with_serde_context::DeserializeWithSerdeContext, serde_context::SerdeContext,
                serialize_with_serde_context::SerializeWithSerdeContext,
                value_with_serde_context::ValueWithSerdeContext,
            },
            instruction::{BytecodeItem, Instruction, regular_instruction::RegularInstruction},
            io::input::{DatexInput, DatexInstanceInput},
            io::output::{DatexInstanceOutput, DatexOutput},
            libs::core::type_id::{CoreLibBaseTypeId, CoreLibTypeId},
            libs::core::{
                core_lib_id::{CoreLibId, CoreLibIdIndex},
                value_id::CoreLibValueId,
            },
            prelude::*,
            runtime::Runtime,
            runtime::cache::shared_references_cache::{SharedReferencesCache, SharedTypeReservation},
            serde,
            serde_compat::{serde_to_value_container, try_serde_from_value_container},
            shared_values::{
                OwnedSharedContainer, PointerAddress, RemotePointerAddress, SelfOwnedPointerAddress,
                SelfOwnedSharedContainer, SharedContainerMutability,
                base_shared_value_container::BaseSharedValueContainer,
                errors::{AccessError, KeyNotFoundError},
            },
            shared_wrappers::shared::shared_owned::Shared,
            shared_wrappers::shared::shared_ref::SharedRef,
            traits::{
                classification::Classification,
                convert_parts::{FromParts, HasPartsKind, IntoParts, PartsKind},
                convert_value::ConvertValue,
                convert_value_container::ConvertValueContainer,
                datex_hash::DatexHash,
                datex_native_only_structural::DatexNativeOnlyStructural,
                datex_native_structural::DatexNativeStructural,
                get_core_lib_type_id::GetCoreLibTypeId,
                get_datex_type::GetDatexType,
                iter_parts::IterParts,
                local_child_path_resolver::LocalChildPathResolver,
                value_access::ValueAccess,
            },
            types::entities::entity_type_definition::dyn_deserialize::{DeFn, de_as},
            types::{
                entities::{
                    entity_impls::{EntityImpl, EntityImplMethod},
                    entity_type_definition::EntityTypeDefinition,
                },
                entity_type::EntityType,
                literal_type_definition::LiteralTypeDefinition,
                r#type::Type,
                type_definition::{
                    TypeDefinition,
                    callable::{CallableKind, CallableTypeDefinition},
                    list::ListTypeDefinition,
                    map::MapTypeDefinition,
                    tagged_type::TaggedTypeDefinition,
                    union::UnionTypeDefinition,
                },
            },
            utils::{goat::Goat, goat_mut::GoatMut},
            value_updates::errors::UpdateError,
            value_updates::update_data::SetEntryUpdateData,
            value_updates::update_handler::{UpdateCallbackDataAccess, UpdateHandlerImpl},
            values::{
                core_value::CoreValue,
                core_value::borrowed_core_value::{BorrowedCoreValue, BorrowedCoreValueMut},
                core_values::{
                    callable::{
                        Callable, CallableBody,
                        arg_conversion::{ArgConverter, ConvertArgDowncast, ConvertArgWithParts},
                        error::CallableError,
                    },
                    list::List,
                    map::Map,
                    native::{DatexNative, DatexNativeOps},
                    text::Text,
                },
                value::{
                    Value,
                    value_classification::{ValueClassification, ValueTag},
                },
                value_container::ValueContainer,
                value_container::borrowed_value_container::{BorrowedValueContainer, BorrowedValueContainerMut},
            },
        };
    };
}

#[macro_export]
macro_rules! derive_prelude_ast {
    () => {
        #[allow(unused_imports)]
        use $crate::{
            ast,
            ast::{
                expressions::EntityValueExpression, expressions::RegularExpressionData, expressions::Statements,
                expressions::Tagged, spanned::Spanned,
            },
            traits::to_datex_expression_data::ToDatexExpressionData,
        };
    };
}

pub(crate) use derive_prelude;
#[allow(unused_imports)]
pub(crate) use derive_prelude_ast;
