use crate::{
    ast::{
        expressions::{
            Apply, BinaryOperation, InterfaceMethodCall, List, Map,
            NormalExpression, NormalExpressionData, PropertyAssignment,
            Statements, TypeExpression, TypeExpressionData, UnaryOperation,
            UnboundedStatement, VariableAssignment, expression::Expression,
        },
        spanned::Spanned,
    },
    dxb_parser::{
        body::{DXBParserError, iterate_instructions},
        instruction_collector::{
            CollectedResults, CollectionResultsPopper, FullOrPartialResult,
            InstructionCollector, StatementResultCollectionStrategy,
        },
    },
    global::operators::{BinaryOperator, UnaryOperator},
    instruction::{
        Instruction,
        instruction_data::{ShortStatementsData, StatementsData},
    },
    types::literal_type_definition::LiteralTypeDefinition,
    values::core_values::{
        decimal::{Decimal, typed_decimal::TypedDecimal},
        instant::Instant,
        integer::{Integer, typed_integer::TypedInteger},
    },
};

use crate::{
    ast::expressions::{
        CallableDeclaration, CallableSignature, CloneExpression,
        ComparisonOperation, CreateShared, DeriveSharedRef,
        EntityValueExpression, RemoteExecution, RequestSharedRef,
        RootPropertyAccess, StackAssignment, StackListAssignment, Tagged,
        UnboxAssignment,
    },
    global::{
        operators::{ComparisonOperator, ModificationOperator},
        stack_index::StackIndex,
    },
    instruction::{
        NestedInstructionResolutionStrategy,
        instruction_data::{
            CallableSignatureData, ClassifiedValueData, UnboundedStatementsData,
        },
        regular_instruction::RegularInstruction,
        type_instruction::TypeInstruction,
    },
    libs::core::{
        core_lib_id::CoreLibIdIndex,
        type_id::{CoreLibBaseTypeId, CoreLibVariantTypeId},
    },
    prelude::*,
    shared_values::{
        PointerAddress, ReferenceMutability, SharedContainerMutability,
    },
    values::core_values::integer::typed_integer::IntegerTypeVariant,
};
use alloc::format;
use core::cell::RefCell;
use crate::runtime::execution::ExecutionError;
use crate::shared_values::SharedContainerOwnership;
use crate::types::entity_type::EntityType;
use crate::types::r#type::Type;
use crate::types::type_definition_with_metadata::{TypeDefinitionWithMetadata, TypeMetadata};
use crate::values::value_container::ValueContainer;

#[derive(Debug)]
enum CollectedAstResult {
    Expression(NormalExpression),
    TypeExpression(TypeExpression),
    KeyValuePair((NormalExpression, NormalExpression)),
}
impl From<NormalExpression> for CollectedAstResult {
    fn from(value: NormalExpression) -> Self {
        CollectedAstResult::Expression(value)
    }
}

impl From<TypeExpression> for CollectedAstResult {
    fn from(value: TypeExpression) -> Self {
        CollectedAstResult::TypeExpression(value)
    }
}

impl
    CollectionResultsPopper<
        CollectedAstResult,
        NormalExpression,
        NormalExpression,
        NormalExpression,
        TypeExpression,
        TypeExpression,
    > for CollectedResults<CollectedAstResult>
{
    fn try_extract_type_definition(
        result: CollectedAstResult,
    ) -> Option<TypeExpression> {
        match result {
            CollectedAstResult::TypeExpression(expr) => Some(expr),
            _ => None,
        }
    }

    /// Pops a NormalExpression from the collected results.
    fn try_extract_value(
        result: CollectedAstResult,
    ) -> Option<NormalExpression> {
        match result {
            CollectedAstResult::Expression(expr) => Some(expr),
            _ => None,
        }
    }

    /// Pops a TypeExpression from the collected results.
    fn try_extract_type(result: CollectedAstResult) -> Option<TypeExpression> {
        match result {
            CollectedAstResult::TypeExpression(expr) => Some(expr),
            _ => None,
        }
    }

    /// Pops a key-value pair from the collected results.
    fn try_extract_key_value_pair(
        result: CollectedAstResult,
    ) -> Option<(NormalExpression, NormalExpression)> {
        match result {
            CollectedAstResult::KeyValuePair((key, value)) => {
                Some((key, value))
            }
            _ => None,
        }
    }
}

// TODO: don't convert to AST directly, first generate disassembler tree, then convert to AST?
pub fn ast_from_bytecode(
    dxb: &[u8],
) -> Result<NormalExpression, DXBParserError> {
    let mut collector = InstructionCollector::<CollectedAstResult>::default();

    let mut next_stack_index = StackIndex(0);

    for instruction in iterate_instructions(
        Rc::new(RefCell::new(dxb.to_vec())),
        NestedInstructionResolutionStrategy::default(),
    ) {
        let instruction = instruction?;

        let result = match instruction.instruction {
            // handle regular instructions
            Instruction::Regular(regular_instruction) => {
                let regular_instruction = collector
                    .default_instruction_collection(
                        Instruction::Regular(regular_instruction),
                        StatementResultCollectionStrategy::Full,
                        next_stack_index,
                    )
                    .map(|instruction| match instruction {
                        Instruction::Regular(regular) => regular,
                        _ => unreachable!(),
                    });

                let expr = regular_instruction.map(|regular_instruction|
                    Result::<NormalExpression, DXBParserError>::Ok(match regular_instruction {
                        // Handle different regular instructions here
                        RegularInstruction::Int8(integer_data) => {
                            NormalExpressionData::TypedInteger(
                                TypedInteger::from(integer_data.0),
                            )
                        }
                        RegularInstruction::Int16(integer_data) => {
                            NormalExpressionData::TypedInteger(
                                TypedInteger::from(integer_data.0),
                            )
                        }
                        RegularInstruction::Int32(integer_data) => {
                            NormalExpressionData::TypedInteger(
                                TypedInteger::from(integer_data.0),
                            )
                        }
                        RegularInstruction::Instant(instant_data) => {
                            NormalExpressionData::Instant(
                                Instant(
                                    instant_data.0,
                                ),
                            )
                        }
                        RegularInstruction::Int64(integer_data) => {
                            NormalExpressionData::TypedInteger(
                                TypedInteger::from(integer_data.0),
                            )
                        }
                        RegularInstruction::Int128(integer_data) => {
                            NormalExpressionData::TypedInteger(
                                TypedInteger::from(integer_data.0),
                            )
                        }
                        RegularInstruction::UInt8(integer_data) => {
                            NormalExpressionData::TypedInteger(
                                TypedInteger::from(integer_data.0),
                            )
                        }
                        RegularInstruction::UInt16(integer_data) => {
                            NormalExpressionData::TypedInteger(
                                TypedInteger::from(integer_data.0),
                            )
                        }
                        RegularInstruction::UInt32(integer_data) => {
                            NormalExpressionData::TypedInteger(
                                TypedInteger::from(integer_data.0),
                            )
                        }
                        RegularInstruction::UInt64(integer_data) => {
                            NormalExpressionData::TypedInteger(
                                TypedInteger::from(integer_data.0),
                            )
                        }
                        RegularInstruction::UInt128(integer_data) => {
                            NormalExpressionData::TypedInteger(
                                TypedInteger::from(integer_data.0),
                            )
                        }
                        RegularInstruction::BigInteger(integer_data) => {
                            NormalExpressionData::TypedInteger(
                                TypedInteger::IBig(integer_data),
                            )
                        }
                        RegularInstruction::Integer(integer_data) => {
                            NormalExpressionData::Integer(integer_data)
                        }

                        // compact lists
                        RegularInstruction::CompactList(list_data) => {
                            // u8 list can just be mapped directly
                            if list_data.core_lib_type == CoreLibIdIndex::from(CoreLibVariantTypeId::Integer(IntegerTypeVariant::U8)) {
                               NormalExpressionData::List(List::new(list_data.elements.iter().map(|b| NormalExpressionData::TypedInteger(TypedInteger::from(*b)).with_default_span()).collect()))
                            }
                            else {
                                todo!()
                            }
                        }

                        RegularInstruction::Range => {
                            unreachable!("decompiler ast from bytcode ranges not implemented");
                        }
                        RegularInstruction::Sender => {
                            NormalExpressionData::Sender
                        }
                        RegularInstruction::Receiver => {
                            NormalExpressionData::Receiver
                        }
                        RegularInstruction::Endpoint(endpoint) => {
                            NormalExpressionData::Endpoint(endpoint)
                        }
                        RegularInstruction::DecimalF32(f32_data) => {
                            NormalExpressionData::TypedDecimal(
                                TypedDecimal::from(f32_data.0),
                            )
                        }
                        RegularInstruction::DecimalF64(f64_data) => {
                            NormalExpressionData::TypedDecimal(
                                TypedDecimal::from(f64_data.0),
                            )
                        }
                        RegularInstruction::DecimalAsInt16(
                            decimal_i16_data,
                        ) => NormalExpressionData::Decimal(Decimal::from(
                            decimal_i16_data.0 as f64,
                        )),
                        RegularInstruction::DecimalAsInt32(
                            decimal_i32_data,
                        ) => NormalExpressionData::Decimal(Decimal::from(
                            decimal_i32_data.0 as f64,
                        )),
                        RegularInstruction::BigDecimal(decimal_data) => {
                            NormalExpressionData::TypedDecimal(
                                TypedDecimal::Decimal(decimal_data),
                            )
                        }
                        RegularInstruction::Decimal(decimal_data) => {
                            NormalExpressionData::Decimal(decimal_data)
                        }
                        RegularInstruction::ShortText(short_text_data) => {
                            NormalExpressionData::Text(short_text_data.0.into())
                        }
                        RegularInstruction::Text(text_data) => {
                            NormalExpressionData::Text(text_data.0.into())
                        }
                        RegularInstruction::True => {
                            NormalExpressionData::Boolean(true.into())
                        }
                        RegularInstruction::False => {
                            NormalExpressionData::Boolean(false.into())
                        }
                        RegularInstruction::Null => {
                            NormalExpressionData::Null
                        }
                        RegularInstruction::Uninitialized => {
                            NormalExpressionData::NativeImplementationIndicator // TODO: how to display?
                        }
                        RegularInstruction::RequestRemoteSharedRef(raw_address) => {
                            NormalExpressionData::RequestSharedRef(RequestSharedRef {
                                address: PointerAddress::from(raw_address),
                                mutability: ReferenceMutability::Immutable,
                            })
                        }
                        RegularInstruction::RequestRemoteSharedRefMut(raw_address) => {
                            NormalExpressionData::RequestSharedRef(RequestSharedRef {
                                address: PointerAddress::from(raw_address),
                                mutability: ReferenceMutability::Mutable,
                            })
                        }
                        RegularInstruction::GetLocalSharedRef(raw_address) => {
                            NormalExpressionData::RequestSharedRef(RequestSharedRef {
                                address: PointerAddress::from(raw_address),
                                mutability: ReferenceMutability::Immutable,
                            })
                        }

                        RegularInstruction::GetCoreLibValue(id) => {
                            NormalExpressionData::ResolveCoreLibId(
                                id.try_into().map_err(|_| DXBParserError::InvalidCoreLibId(id))?,
                            )
                        }

                        RegularInstruction::SharedRef(shared_ref) => {
                            NormalExpressionData::RequestSharedRef(RequestSharedRef {
                                address: shared_ref.address,
                                mutability: shared_ref.ref_mutability,
                            })
                        }

                        RegularInstruction::CloneStackValue(stack_index) => {
                            NormalExpressionData::Clone(CloneExpression {
                                expression: (NormalExpressionData::StackIndex(stack_index).with_default_span())
                            })
                        }

                        RegularInstruction::BorrowStackValue(stack_index) => {
                            NormalExpressionData::StackIndex(stack_index)
                        }

                        RegularInstruction::GetStackValueSharedRef(stack_index) => {
                            NormalExpressionData::DeriveSharedRef(DeriveSharedRef {
                                mutability: ReferenceMutability::Immutable,
                                expression: (NormalExpressionData::StackIndex(stack_index).with_default_span()),
                            })
                        }

                        RegularInstruction::GetStackValueSharedRefMut(stack_index) => {
                            NormalExpressionData::DeriveSharedRef(DeriveSharedRef {
                                mutability: ReferenceMutability::Mutable,
                                expression: (NormalExpressionData::StackIndex(stack_index).with_default_span()),
                            })
                        }

                        RegularInstruction::TakeStackValue(stack_index) => {
                            NormalExpressionData::StackIndex(stack_index)
                        }

                        RegularInstruction::GetRootProperty(
                            root_property,
                        ) => {
                            NormalExpressionData::RootPropertyAccess(RootPropertyAccess {
                                property_name: root_property.to_string(),
                            })
                        }

                        RegularInstruction::ClassifiedValue(ClassifiedValueData {
                            has_tag: true,
                            tag_value_is_empty: true,
                            tag,
                            is_entity: false,
                            impl_count: _,
                            impls: _,
                        }) => {
                            NormalExpressionData::Tag(Tagged {
                                tag: tag
                                    .expect("has_tag is true, so tag must be Some")
                                    .0,
                                expression: None,
                            })
                        }

                        // NOTE: make sure that get_next_expected_instructions does not return None for these instructions!
                        RegularInstruction::Statements(_)
                        | RegularInstruction::ShortStatements(_)
                        | RegularInstruction::UnboundedStatements
                        | RegularInstruction::UnboundedStatementsEnd(
                            _,
                        )
                        | RegularInstruction::List(_)
                        | RegularInstruction::ShortList(_)
                        | RegularInstruction::Map(_)
                        | RegularInstruction::ShortMap(_)
                        | RegularInstruction::KeyValueDynamic
                        | RegularInstruction::KeyValueShortText(_)
                        | RegularInstruction::Add
                        | RegularInstruction::Subtract
                        | RegularInstruction::Multiply
                        | RegularInstruction::Divide
                        | RegularInstruction::UnaryMinus
                        | RegularInstruction::UnaryPlus
                        | RegularInstruction::BitwiseNot
                        | RegularInstruction::BoxedValue
                        | RegularInstruction::Apply(_)
                        | RegularInstruction::CallMethod(_)
                        | RegularInstruction::GetEntryText(_)
                        | RegularInstruction::GetEntryIndex(_)
                        | RegularInstruction::GetEntryDynamic
                        | RegularInstruction::TakeEntryText(_)
                        | RegularInstruction::TakeEntryIndex(_)
                        | RegularInstruction::TakeEntryDynamic
                        | RegularInstruction::SetEntryText(_)
                        | RegularInstruction::SetEntryIndex(_)
                        | RegularInstruction::SetEntryDynamic
                        | RegularInstruction::Is
                        | RegularInstruction::Matches
                        | RegularInstruction::StructuralEqual
                        | RegularInstruction::Equal
                        | RegularInstruction::NotStructuralEqual
                        | RegularInstruction::NotEqual
                        | RegularInstruction::Jump(_)
                        | RegularInstruction::JumpIfFalse(_)
                        | RegularInstruction::JumpWithValue(_)
                        | RegularInstruction::DeriveSharedReference
                        | RegularInstruction::DeriveSharedReferenceMut
                        | RegularInstruction::CreateShared
                        | RegularInstruction::CreateSharedMut
                        | RegularInstruction::PushToStack
                        | RegularInstruction::PushListToStack
                        | RegularInstruction::SetStackValue(_)
                        | RegularInstruction::Splice(_)
                        | RegularInstruction::SpliceDynamic
                        | RegularInstruction::AppendEntry
                        | RegularInstruction::Clear
                        | RegularInstruction::SetSharedContainerValue
                        | RegularInstruction::Unbox
                        | RegularInstruction::SharedRefWithValue(_)
                        | RegularInstruction::Increment
                        | RegularInstruction::Decrement
                        | RegularInstruction::MoveWithValue(_)
                        | RegularInstruction::RemoteExecution(_)
                        | RegularInstruction::Callable(_)
                        | RegularInstruction::ClassifiedValue(_)
                        | RegularInstruction::EntityTypeDefinition(_)
                        | RegularInstruction::CallableDeclaration(_)
                        | RegularInstruction::TypeExpression => {
                            unreachable!()
                        }
                        #[cfg(feature = "disassembler")]
                        RegularInstruction::_RemoteExecutionDebugFlat(_) |
                        RegularInstruction::_RemoteExecutionDebugTree(_)  |
                        RegularInstruction::_CallableDeclarationDebugFlat(_) |
                        RegularInstruction::_CallableDeclarationDebugTree(_) |
                        RegularInstruction::_CallableDebugFlat(_) |
                        RegularInstruction::_CallableDebugTree(_) => {
                            todo!("also map to ast")
                        }
                    }
                        .with_default_span()))
                    .transpose()?;
                expr.map(CollectedAstResult::from)
            }
            Instruction::Type(type_instruction) => {
                let type_instruction = collector
                    .default_instruction_collection(
                        Instruction::Type(type_instruction),
                        StatementResultCollectionStrategy::Full,
                        next_stack_index,
                    )
                    .map(|instruction| match instruction {
                        Instruction::Type(ty) => ty,
                        _ => unreachable!(),
                    });

                let type_expression: Option<TypeExpression> = type_instruction
                    .map(|type_instruction| {
                        match type_instruction {
                            TypeInstruction::CoreType(core_lib_id) => {
                                TypeExpressionData::Identifier(
                                    core_lib_id.to_string(),
                                )
                            }
                            TypeInstruction::Literal(literal) => {
                                match literal {
                                    LiteralTypeDefinition::Integer(integer) => {
                                        TypeExpressionData::Integer(integer)
                                    }
                                    LiteralTypeDefinition::Decimal(decimal) => {
                                        TypeExpressionData::Decimal(decimal)
                                    }
                                    LiteralTypeDefinition::Text(text) => {
                                        TypeExpressionData::Text(text)
                                    }
                                    LiteralTypeDefinition::Boolean(boolean) => {
                                        TypeExpressionData::Boolean(boolean)
                                    }
                                    LiteralTypeDefinition::Endpoint(
                                        endpoint,
                                    ) => TypeExpressionData::Endpoint(endpoint),
                                    LiteralTypeDefinition::TypedDecimal(
                                        decimal,
                                    ) => TypeExpressionData::TypedDecimal(
                                        decimal,
                                    ),
                                    LiteralTypeDefinition::TypedInteger(
                                        integer,
                                    ) => TypeExpressionData::TypedInteger(
                                        integer,
                                    ),
                                }
                            }
                            TypeInstruction::SharedTypeReference(reference) => {
                                // TODO #769: handle metadata
                                TypeExpressionData::GetReference(
                                    reference.address,
                                )
                            }
                            // NOTE: make sure that get_next_expected_instructions does not return None for these instructions!
                            TypeInstruction::List(_)
                            | TypeInstruction::Boxed
                            | TypeInstruction::Union(_)
                            | TypeInstruction::Intersection(_)
                            | TypeInstruction::ListSliceCollection(_)
                            | TypeInstruction::ListCollection
                            | TypeInstruction::MapCollection
                            | TypeInstruction::Sender
                            | TypeInstruction::Receiver
                            | TypeInstruction::EntityType
                            | TypeInstruction::Range
                            | TypeInstruction::ImplMarkers(_)
                            | TypeInstruction::Callable(_)
                            | TypeInstruction::TaggedType(_)
                            | TypeInstruction::Map(_)
                            | TypeInstruction::DefinitionWithMetadata(_) => {
                                unreachable!()
                            }
                        }
                        .with_default_span()
                    });

                type_expression.map(CollectedAstResult::from)
            }
        };

        if let Some(result) = result {
            collector.push_result(result);
        }

        // handle collecting nested expressions
        while let Some(result) = collector.try_pop_collected() {
            match result {
                FullOrPartialResult::Full {
                    instruction,
                    results: mut collected_results,
                } => {
                    let expr: CollectedAstResult = match instruction {
                        Instruction::Regular(
                            regular_instruction,
                        ) => match regular_instruction {
                            RegularInstruction::List(_)
                            | RegularInstruction::ShortList(_) => {
                                let elements =
                                    collected_results.collect_value_results();
                                NormalExpressionData::List(List::new(elements))
                                    .with_default_span()
                                    .into()
                            }
                            RegularInstruction::Map(_)
                            | RegularInstruction::ShortMap(_) => {
                                let entries = collected_results
                                    .collect_key_value_pair_results();
                                NormalExpressionData::Map(Map::new(entries))
                                    .with_default_span()
                                    .into()
                            }
                            RegularInstruction::Statements(StatementsData { terminated, .. })
                            | RegularInstruction::ShortStatements(
                                ShortStatementsData { terminated, .. },
                            ) => {
                                let statements =
                                    collected_results.collect_value_results();
                                NormalExpressionData::Statements(Statements {
                                    statements,
                                    is_terminated: terminated,
                                    unbounded: None,
                                })
                                    .with_default_span()
                                    .into()
                            }

                            RegularInstruction::KeyValueDynamic => {
                                let value =
                                    collected_results.pop_value();
                                let key = collected_results.pop_value();
                                CollectedAstResult::KeyValuePair((key, value))
                            }

                            RegularInstruction::KeyValueShortText(
                                short_text_data,
                            ) => {
                                let value =
                                    collected_results.pop_value();
                                let key = NormalExpressionData::Text(
                                    short_text_data.0.into(),
                                )
                                    .with_default_span();
                                CollectedAstResult::KeyValuePair((key, value))
                            }

                            RegularInstruction::Add
                            | RegularInstruction::Subtract
                            | RegularInstruction::Multiply
                            | RegularInstruction::Divide
                            | RegularInstruction::Matches => {
                                let right =
                                    collected_results.pop_value();
                                let left = collected_results.pop_value();
                                NormalExpressionData::BinaryOperation(
                                    BinaryOperation {
                                        operator: BinaryOperator::from(
                                            unsafe {
                                                // Safety: We have already validated that the instruction is a valid binary operator, so this unwrap is safe.
                                                regular_instruction.code().unwrap_unchecked()
                                            },
                                        ),
                                        left: (left),
                                        right: (right),
                                        ty: None,
                                    },
                                )
                                    .with_default_span()
                                    .into()
                            }

                            RegularInstruction::Is
                            | RegularInstruction::StructuralEqual
                            | RegularInstruction::Equal
                            | RegularInstruction::NotStructuralEqual
                            | RegularInstruction::NotEqual => {
                                let right =
                                    collected_results.pop_value();
                                let left = collected_results.pop_value();

                                NormalExpressionData::ComparisonOperation(
                                    ComparisonOperation {
                                        operator: ComparisonOperator::from(
                                            regular_instruction,
                                        ),
                                        left,
                                        right,
                                    },
                                )
                                    .with_default_span()
                                    .into()
                            }

                            instruction @ (
                            RegularInstruction::CreateShared | RegularInstruction::CreateSharedMut
                            ) => {
                                let expr = collected_results.pop_value();
                                NormalExpressionData::CreateShared(
                                    CreateShared {
                                        mutability: match instruction {
                                            RegularInstruction::CreateShared => {
                                                SharedContainerMutability::Immutable
                                            }
                                            RegularInstruction::CreateSharedMut => {
                                                SharedContainerMutability::Mutable
                                            }
                                            _ => unreachable!(),
                                        },
                                        expression: (expr),
                                    },
                                )
                                    .with_default_span()
                                    .into()
                            }

                            RegularInstruction::SharedRefWithValue(shared_ref) => {
                                NormalExpressionData::RequestSharedRef(RequestSharedRef {
                                    address: PointerAddress::from(shared_ref.address),
                                    mutability: shared_ref.ref_mutability,
                                })
                                    .with_default_span()
                                    .into()
                            }

                            RegularInstruction::DeriveSharedReference => {
                                let expr = collected_results.pop_value();
                                NormalExpressionData::DeriveSharedRef(
                                    DeriveSharedRef {
                                        mutability: ReferenceMutability::Immutable,
                                        expression: (expr),
                                    },
                                )
                                    .with_default_span()
                                    .into()
                            }
                            RegularInstruction::DeriveSharedReferenceMut => {
                                let expr = collected_results.pop_value();
                                NormalExpressionData::DeriveSharedRef(
                                    DeriveSharedRef {
                                        mutability: ReferenceMutability::Mutable,
                                        expression: (expr),
                                    },
                                )
                                    .with_default_span()
                                    .into()
                            }
                            RegularInstruction::SetSharedContainerValue => {
                                NormalExpressionData::UnboxAssignment(UnboxAssignment {
                                    assigned_expression: (collected_results.pop_value()),
                                    operator: None,
                                    unbox_expression: (collected_results.pop_value()),
                                })
                                    .with_default_span()
                                    .into()
                            }

                            RegularInstruction::UnaryMinus
                            | RegularInstruction::UnaryPlus
                            | RegularInstruction::BitwiseNot
                            | RegularInstruction::Unbox => {
                                let expr = collected_results.pop_value();
                                NormalExpressionData::UnaryOperation(
                                    UnaryOperation {
                                        operator: UnaryOperator::from(
                                            regular_instruction,
                                        ),
                                        expression: (expr),
                                    },
                                )
                                    .with_default_span()
                                    .into()
                            }

                            RegularInstruction::Callable(callable) => {
                                let injected_values = collected_results.pop_values(callable.body.injected_value_count);

                                let types = collected_results.pop_types(callable.signature.total_type_count());
                                let signature = resolve_signature(types, callable.signature);

                                let body = if callable.body.body.is_empty() {
                                    NormalExpressionData::NativeImplementationIndicator.with_default_span()
                                } else {
                                    NormalExpressionData::Statements(Statements {
                                        statements: vec![ast_from_bytecode(&callable.body.body)?],
                                        is_terminated: false,
                                        unbounded: None,
                                    }).with_default_span()
                                };

                                NormalExpressionData::callable_declaration(CallableDeclaration {
                                    signature,
                                    body,
                                    injected_variable_count: Some(injected_values.len() as u32),
                                })
                                    .with_default_span()
                                    .into()
                            }

                            RegularInstruction::EntityTypeDefinition(_data) => {
                                todo!()
                            }

                            RegularInstruction::CallableDeclaration(callable_declaration) => {
                                let types = collected_results.pop_types(callable_declaration.signature.total_type_count());
                                let signature = resolve_signature(types, callable_declaration.signature);

                                let body = NormalExpressionData::Statements(Statements {
                                    statements: vec![ast_from_bytecode(&callable_declaration.body.body)?],
                                    is_terminated: false,
                                    unbounded: None,
                                }).with_default_span();

                                NormalExpressionData::callable_declaration(CallableDeclaration {
                                    signature,
                                    body,
                                    injected_variable_count: None,
                                })
                                    .with_default_span()
                                    .into()
                            }

                            RegularInstruction::ClassifiedValue(ClassifiedValueData {
                                tag,
                                impls: _,
                                is_entity,
                                ..
                            }) => {
                                // TODO: handle impls
                                let value_expression = collected_results.pop_value();
                                let inner_expression = if let Some(tag) = tag {
                                    NormalExpressionData::Tag(Tagged {
                                        tag: tag.0,
                                        expression: Some(value_expression),
                                    })
                                        .with_default_span()
                                } else {
                                    value_expression
                                };

                                if is_entity {
                                    let _shared_container = collected_results.pop_value();

                                    NormalExpressionData::EntityValue(EntityValueExpression {
                                        entity_name: "TODO".to_string(), // TODO: resolve name
                                        entity_address: None,
                                        value: inner_expression,
                                    }).with_default_span().into()
                                } else {
                                    inner_expression.into()
                                }
                            }

                            RegularInstruction::UnboundedStatementsEnd(
                                UnboundedStatementsData { terminated },
                            ) => {
                                let result = collector.try_pop_unbounded().ok_or(DXBParserError::NotInUnboundedRegularScopeError)?;
                                if let FullOrPartialResult::Full { results, .. } =
                                    result
                                {
                                    NormalExpressionData::Statements(
                                        Statements {
                                            statements: results
                                                .collect_value_results(),
                                            is_terminated: terminated,
                                            unbounded: Some(
                                                UnboundedStatement {
                                                    is_first: true,
                                                    is_last: true,
                                                },
                                            ),
                                        },
                                    )
                                        .with_default_span()
                                        .into()
                                } else {
                                    unreachable!()
                                }
                            }

                            RegularInstruction::MoveWithValue(move_with_value) => {
                                NormalExpressionData::MoveSharedValue(move_with_value.previous_address)
                                    .with_default_span()
                                    .into()
                            }

                            RegularInstruction::PushToStack => {
                                let expr = collected_results.pop_value();

                                let res = NormalExpressionData::StackAssignment(
                                    StackAssignment {
                                        index: next_stack_index,
                                        expression: (expr),
                                    }
                                )
                                    .with_default_span()
                                    .into();
                                next_stack_index += 1;

                                res
                            }

                            RegularInstruction::PushListToStack => {
                                let expression = collected_results.pop_value();
                                NormalExpressionData::StackListAssignment(StackListAssignment {
                                    expression,
                                })
                                    .with_default_span()
                                    .into()
                            }

                            RegularInstruction::SetStackValue(slot_address) => {
                                let expr = collected_results.pop_value();
                                NormalExpressionData::VariableAssignment(
                                    VariableAssignment {
                                        id: None,
                                        name: format!(
                                            "_slot_{}",
                                            slot_address.0
                                        ),
                                        operator: None,
                                        expression: (expr),
                                    },
                                )
                                    .with_default_span()
                                    .into()
                            }

                            RegularInstruction::BoxedValue => {
                                let expression = collected_results.pop_value();
                                expression.data.with_span(expression.span).into()
                            }

                            RegularInstruction::Apply(_) => {
                                let mut arguments =
                                    collected_results.collect_value_results();
                                // base is the last collected argument
                                let base =
                                    arguments.remove(arguments.len() - 1);
                                NormalExpressionData::Apply(Apply {
                                    base,
                                    arguments,
                                })
                                    .with_default_span()
                                    .into()
                            }

                            RegularInstruction::CallMethod(method_data) => {
                                let mut arguments =
                                    collected_results.collect_value_results();
                                // base is the last collected argument
                                let base =
                                    arguments.remove(arguments.len() - 1);
                                NormalExpressionData::InterfaceMethodCall(InterfaceMethodCall::new(
                                    base,
                                    method_data.method_name.0,
                                    arguments,
                                ))
                                    .with_default_span()
                                    .into()
                            }

                            RegularInstruction::TakeEntryIndex(
                                index_data,
                            ) | RegularInstruction::GetEntryIndex(
                                index_data,
                            ) => {
                                let base = collected_results.pop_value();
                                NormalExpressionData::PropertyAccess(
                                    crate::ast::expressions::PropertyAccess {
                                        base: (base),
                                        property: (
                                            NormalExpressionData::Integer(
                                                Integer::from(index_data.0),
                                            )
                                                .with_default_span()
                                        ),
                                    },
                                )
                                    .with_default_span()
                                    .into()
                            }

                            RegularInstruction::TakeEntryText(text_data) | RegularInstruction::GetEntryText(text_data) => {
                                let base = collected_results.pop_value();
                                NormalExpressionData::PropertyAccess(
                                    crate::ast::expressions::PropertyAccess {
                                        base: (base),
                                        property: (
                                            NormalExpressionData::Text(
                                                text_data.0.into(),
                                            )
                                                .with_default_span()
                                        ),
                                    },
                                )
                                    .with_default_span()
                                    .into()
                            }

                            RegularInstruction::TakeEntryDynamic | RegularInstruction::GetEntryDynamic => {
                                let base = collected_results.pop_value();
                                let property =
                                    collected_results.pop_value();
                                NormalExpressionData::PropertyAccess(
                                    crate::ast::expressions::PropertyAccess {
                                        base: (base),
                                        property: (property),
                                    },
                                )
                                    .with_default_span()
                                    .into()
                            }

                            RegularInstruction::SetEntryIndex(
                                index_data,
                            ) => {
                                let base = collected_results.pop_value();
                                let value =
                                    collected_results.pop_value();
                                NormalExpressionData::PropertyAssignment(
                                    PropertyAssignment {
                                        base: (base),
                                        property: (
                                            NormalExpressionData::Integer(
                                                Integer::from(index_data.0),
                                            )
                                                .with_default_span()
                                        ),
                                        operator: None,
                                        assigned_expression: (value),
                                    },
                                )
                                    .with_default_span()
                                    .into()
                            }

                            RegularInstruction::Splice(splice_data) => {
                                let target = collected_results.pop_value();
                                let values = collected_results.pop_values(
                                    splice_data.insert_count
                                );
                                let splice_args = vec![
                                    NormalExpressionData::Integer(splice_data.start_index.into()).with_default_span(),
                                    NormalExpressionData::Integer(splice_data.delete_count.into()).with_default_span(),
                                    NormalExpressionData::List(List { items: values }).with_default_span()
                                ];
                                NormalExpressionData::InterfaceMethodCall(InterfaceMethodCall::new(
                                    target,
                                    "splice".to_string(),
                                    splice_args,
                                )).with_default_span().into()
                            }
                            RegularInstruction::SpliceDynamic => {
                                let target = collected_results.pop_value();
                                let values = collected_results.pop_value();

                                let delete_count = collected_results.pop_value();
                                let start_index = collected_results.pop_value();

                                NormalExpressionData::InterfaceMethodCall(InterfaceMethodCall::new(
                                    target,
                                    "splice".to_string(),
                                    vec![
                                        start_index,
                                        delete_count,
                                        values,
                                    ],
                                )).with_default_span().into()
                            }
                            RegularInstruction::AppendEntry => {
                                let target = collected_results.pop_value();
                                let value = collected_results.pop_value();

                                NormalExpressionData::InterfaceMethodCall(InterfaceMethodCall::new(
                                    target,
                                    "append".to_string(),
                                    vec![value],
                                )).with_default_span().into()
                            }
                            RegularInstruction::Clear => {
                                let target = collected_results.pop_value();
                                NormalExpressionData::InterfaceMethodCall(InterfaceMethodCall::new(
                                    target,
                                    "clear".to_string(),
                                    vec![],
                                )).with_default_span().into()
                            }
                            RegularInstruction::Increment => {
                                let base = collected_results.pop_value();
                                let value =
                                    collected_results.pop_value();
                                NormalExpressionData::UnboxAssignment(UnboxAssignment {
                                    operator: Some(ModificationOperator::AddAssign),
                                    unbox_expression: base,
                                    assigned_expression: value,
                                })
                                    .with_default_span()
                                    .into()
                            }
                            RegularInstruction::Decrement => {
                                let base = collected_results.pop_value();
                                let value =
                                    collected_results.pop_value();
                                NormalExpressionData::UnboxAssignment(UnboxAssignment {
                                    operator: Some(ModificationOperator::SubtractAssign),
                                    unbox_expression: base,
                                    assigned_expression: value,
                                })
                                    .with_default_span()
                                    .into()
                            }

                            RegularInstruction::SetEntryText(text_data) => {
                                let base = collected_results.pop_value();
                                let value =
                                    collected_results.pop_value();
                                NormalExpressionData::PropertyAssignment(
                                    PropertyAssignment {
                                        base: (base),
                                        property: (
                                            NormalExpressionData::Text(
                                                text_data.0.into(),
                                            )
                                                .with_default_span()
                                        ),
                                        operator: None,
                                        assigned_expression: (value),
                                    },
                                )
                                    .with_default_span()
                                    .into()
                            }

                            RegularInstruction::SetEntryDynamic => {
                                let base = collected_results.pop_value();
                                let value =
                                    collected_results.pop_value();
                                let property =
                                    collected_results.pop_value();
                                NormalExpressionData::PropertyAssignment(
                                    PropertyAssignment {
                                        base: (base),
                                        property: (property),
                                        operator: None,
                                        assigned_expression: (value),
                                    },
                                )
                                    .with_default_span()
                                    .into()
                            }
                            RegularInstruction::RemoteExecution(remote_execution_data) => {
                                let receivers = collected_results.pop_value();

                                let body = NormalExpressionData::Statements(Statements {
                                    statements: vec![ast_from_bytecode(&remote_execution_data.body)?],
                                    is_terminated: false,
                                    unbounded: None,
                                }).with_default_span();

                                NormalExpressionData::RemoteExecution(RemoteExecution {
                                    left: (receivers),
                                    right: (body),
                                    injected_variable_count: None,
                                })
                                    .with_default_span()
                                    .into()
                            }
                            RegularInstruction::TypeExpression => {
                                let ty = collected_results.pop_type();
                                NormalExpressionData::TypeExpression(ty).with_default_span().into()
                            }

                            e => {
                                todo!(
                                    "Unhandled collected regular instruction: {:?}",
                                    e
                                );
                            }
                        },

                        Instruction::Type(type_instruction) => {
                            let type_expr = match type_instruction {
                                TypeInstruction::EntityType => {
                                    let _shared_container = collected_results.pop_value();
                                    // TODO: resolve entity name and address
                                    TypeExpressionData::Identifier("__UnresolvedEntity__".to_string())
                                },
                                TypeInstruction::DefinitionWithMetadata(metadata) => {
                                    let definition = collected_results.pop_type_definition();
                                    match metadata {
                                        TypeMetadata::Shared {
                                            mutability,
                                            ownership,
                                        } => {
                                            // TODO: mut prefix etc
                                            TypeExpressionData::Shared(Box::new(definition))
                                        }
                                        _ => *definition.data, // TODO: mutability
                                    }
                                }
                                TypeInstruction::Boxed => {
                                    let inner_type = collected_results.pop_type();
                                    *inner_type.data // TODO: wrap in Boxed type expression
                                }
                                TypeInstruction::CoreType(id) => {
                                    TypeExpressionData::GetCoreLibType(id)
                                }
                                _ => todo!(
                                    "Unhandled collected type instruction: {:?}",
                                    type_instruction
                                ),
                            };

                            TypeExpression::new(type_expr, Default::default()).into()
                        }
                    };
                    collector.push_result(expr);
                }
                _ => unreachable!(),
            }
        }
    }

    if let Some(result) = collector.take_root_result() {
        match result {
            CollectedAstResult::Expression(expr) => Ok(expr),
            _ => unreachable!("Expected root result"),
        }
    } else {
        panic!("Execution finished without root result");
    }
}

fn resolve_signature(
    mut types: Vec<TypeExpression>,
    signature_data: CallableSignatureData,
) -> CallableSignature {
    let yeet_type = if signature_data.has_yeet_type {
        Some(types.pop().expect("Expected yeet type"))
    } else {
        None
    };
    let return_type = if signature_data.has_return_type {
        Some(types.pop().expect("Expected return type"))
    } else {
        None
    };

    let rest_parameter = if signature_data.has_rest_parameter {
        Some((
            signature_data.rest_parameter_name.unwrap().0,
            types.pop().expect("Expected rest parameter type"),
        ))
    } else {
        None
    };

    let parameters = signature_data
        .parameter_names
        .into_iter()
        .zip(types)
        .map(|(name, param_type)| (name.0, param_type))
        .collect::<Vec<_>>();

    CallableSignature {
        name: if signature_data.name.0.is_empty() {
            None
        } else {
            Some(signature_data.name.0)
        },
        kind: signature_data.kind,
        requires_async: false, // TODO
        parameters,
        rest_parameter,
        return_type,
        yeet_type,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        ast::{expressions::NormalExpressionData, spanned::Spanned},
        global::operators::binary::ArithmeticOperator,
        instruction::instruction_codes::InstructionCode,
        values::core_values::integer::typed_integer::TypedInteger,
    };

    #[test]
    fn ast_from_bytecode_simple_integer() {
        let bytecode: Vec<u8> = vec![InstructionCode::UINT_8 as u8, 0x2A];
        let ast = ast_from_bytecode(&bytecode).unwrap();
        assert_eq!(
            ast,
            NormalExpressionData::TypedInteger(TypedInteger::from(42u8))
                .with_default_span()
        );
    }

    #[test]
    fn ast_from_bytecode_null() {
        let bytecode: Vec<u8> = vec![InstructionCode::NULL as u8];
        let ast = ast_from_bytecode(&bytecode).unwrap();
        assert_eq!(ast, NormalExpressionData::Null.with_default_span());
    }

    #[test]
    fn ast_from_bytecode_simple_boolean() {
        let bytecode: Vec<u8> = vec![InstructionCode::TRUE as u8];
        let ast = ast_from_bytecode(&bytecode).unwrap();
        assert_eq!(
            ast,
            NormalExpressionData::Boolean(true.into()).with_default_span()
        );
    }

    #[test]
    fn ast_from_bytecode_simple_text() {
        let bytecode: Vec<u8> = vec![
            InstructionCode::SHORT_TEXT as u8,
            0x05, // length 5
            b'H',
            b'e',
            b'l',
            b'l',
            b'o',
        ];
        let ast = ast_from_bytecode(&bytecode).unwrap();
        assert_eq!(
            ast,
            NormalExpressionData::Text("Hello".into()).with_default_span()
        );
    }

    #[test]
    fn ast_from_bytecode_simple_list() {
        let bytecode: Vec<u8> = vec![
            InstructionCode::SHORT_LIST as u8,
            0x02, // 2 elements
            InstructionCode::UINT_8 as u8,
            0x2A, // 42
            InstructionCode::UINT_8 as u8,
            0x15, // 21
        ];
        let ast = ast_from_bytecode(&bytecode).unwrap();
        assert_eq!(
            ast,
            NormalExpressionData::List(List::new(vec![
                NormalExpressionData::TypedInteger(TypedInteger::from(42u8))
                    .with_default_span(),
                NormalExpressionData::TypedInteger(TypedInteger::from(21u8))
                    .with_default_span(),
            ]))
            .with_default_span()
        );
    }

    #[test]
    fn ast_from_bytecode_nested_list() {
        let bytecode: Vec<u8> = vec![
            InstructionCode::SHORT_LIST as u8,
            0x02, // 2 elements
            InstructionCode::SHORT_LIST as u8,
            0x02, // 2 elements
            InstructionCode::UINT_8 as u8,
            0x01, // 1
            InstructionCode::UINT_8 as u8,
            0x02, // 2
            InstructionCode::UINT_8 as u8,
            0x03, // 3
        ];
        let ast = ast_from_bytecode(&bytecode).unwrap();
        assert_eq!(
            ast,
            NormalExpressionData::List(List::new(vec![
                NormalExpressionData::List(List::new(vec![
                    NormalExpressionData::TypedInteger(TypedInteger::from(1u8))
                        .with_default_span(),
                    NormalExpressionData::TypedInteger(TypedInteger::from(2u8))
                        .with_default_span(),
                ]))
                .with_default_span(),
                NormalExpressionData::TypedInteger(TypedInteger::from(3u8))
                    .with_default_span(),
            ]))
            .with_default_span()
        );
    }

    #[test]
    fn ast_from_bytecode_statements() {
        let bytecode: Vec<u8> = vec![
            InstructionCode::SHORT_STATEMENTS as u8,
            0x02, // 2 statements
            0x01, // terminated
            InstructionCode::UINT_8 as u8,
            42,
            InstructionCode::UINT_8 as u8,
            21,
        ];
        let ast = ast_from_bytecode(&bytecode).unwrap();
        assert_eq!(
            ast,
            NormalExpressionData::Statements(Statements {
                statements: vec![
                    NormalExpressionData::TypedInteger(TypedInteger::from(
                        42u8
                    ))
                    .with_default_span(),
                    NormalExpressionData::TypedInteger(TypedInteger::from(
                        21u8
                    ))
                    .with_default_span(),
                ],
                is_terminated: true,
                unbounded: None,
            })
            .with_default_span()
        );
    }

    #[test]
    fn ast_from_nested_expressions() {
        let bytecode: Vec<u8> = vec![
            InstructionCode::SHORT_LIST as u8,
            0x03, // 3 elements
            InstructionCode::UINT_8 as u8,
            0x01, // 1
            InstructionCode::UINT_8 as u8,
            0x02, // 2
            InstructionCode::ADD as u8,
            InstructionCode::UINT_8 as u8,
            0x03, // 3
            InstructionCode::UINT_8 as u8,
            0x04, // 4
        ];
        let ast = ast_from_bytecode(&bytecode).unwrap();
        assert_eq!(
            ast,
            NormalExpressionData::List(List::new(vec![
                NormalExpressionData::TypedInteger(TypedInteger::from(1u8))
                    .with_default_span(),
                NormalExpressionData::TypedInteger(TypedInteger::from(2u8))
                    .with_default_span(),
                NormalExpressionData::BinaryOperation(BinaryOperation {
                    operator: BinaryOperator::Arithmetic(
                        ArithmeticOperator::Add
                    ),
                    left: (NormalExpressionData::TypedInteger(
                        TypedInteger::from(3u8)
                    )
                    .with_default_span()),
                    right: (NormalExpressionData::TypedInteger(
                        TypedInteger::from(4u8)
                    )
                    .with_default_span()),
                    ty: None
                })
                .with_default_span(),
            ]))
            .with_default_span()
        );
    }

    // FIXME @Vasyl-Trefilov: reenable and migrate to latest macro matching

    // #[test]
    // fn typed_value() {
    //     let bytecode: Vec<u8> = vec![
    //         InstructionCode::TYPED_VALUE as u8,
    //         TypeInstructionCode::TYPE_LITERAL_SHORT_TEXT as u8,
    //         2,
    //         b'O',
    //         b'K',
    //         InstructionCode::UINT_8 as u8,
    //         43,
    //     ];
    //     let ast = ast_from_bytecode(&bytecode).unwrap();
    //     assert_eq!(
    //         ast,
    //         NormalExpressionData::Apply(Apply {
    //             base: (
    //                 NormalExpressionData::TypeExpression(
    //                     TypeExpressionData::Text("OK".to_string())
    //                         .with_default_span()
    //                 )
    //                 .with_default_span()
    //             ),
    //             arguments: vec![
    //                 NormalExpressionData::TypedInteger(TypedInteger::from(43u8))
    //                     .with_default_span()
    //             ],
    //         })
    //         .with_default_span()
    //     );
    // }

    // #[test]
    // fn unbounded_statements() {
    //     let bytecode: Vec<u8> = vec![
    //         InstructionCode::UNBOUNDED_STATEMENTS as u8,
    //         InstructionCode::UINT_8 as u8,
    //         10,
    //         InstructionCode::UINT_8 as u8,
    //         20,
    //         InstructionCode::UNBOUNDED_STATEMENTS_END as u8,
    //         1, // terminated
    //     ];
    //     let ast = ast_from_bytecode(&bytecode).unwrap();
    //     assert_eq!(
    //         ast,
    //         NormalExpressionData::Statements(Statements {
    //             statements: vec![
    //                 NormalExpressionData::TypedInteger(TypedInteger::from(10u8))
    //                     .with_default_span(),
    //                 NormalExpressionData::TypedInteger(TypedInteger::from(20u8))
    //                     .with_default_span(),
    //             ],
    //             is_terminated: true,
    //             unbounded: Some(UnboundedStatement {
    //                 is_first: true,
    //                 is_last: true
    //             }),
    //         })
    //         .with_default_span()
    //     );
    // }

    // #[test]
    // fn apply_zero_arguments() {
    //     let bytecode: Vec<u8> = vec![
    //         InstructionCode::APPLY_ZERO as u8,
    //         InstructionCode::SHORT_TEXT as u8,
    //         4, // length 4
    //         b't',
    //         b'e',
    //         b's',
    //         b't',
    //     ];
    //     let ast = ast_from_bytecode(&bytecode).unwrap();
    //     assert_eq!(
    //         ast,
    //         NormalExpressionData::Apply(Apply {
    //             base: (
    //                 NormalExpressionData::Text("test".to_string())
    //                     .with_default_span()
    //             ),
    //             arguments: vec![],
    //         })
    //         .with_default_span()
    //     );
    // }

    // #[test]
    // fn apply_single_argument() {
    //     let bytecode: Vec<u8> = vec![
    //         InstructionCode::APPLY_SINGLE as u8,
    //         InstructionCode::UINT_8 as u8,
    //         0, // argument 0
    //         InstructionCode::SHORT_TEXT as u8,
    //         3, // length 3
    //         b's',
    //         b'i',
    //         b'n',
    //     ];
    //     let ast = ast_from_bytecode(&bytecode).unwrap();
    //     assert_eq!(
    //         ast,
    //         NormalExpressionData::Apply(Apply {
    //             base: (
    //                 NormalExpressionData::Text("sin".to_string())
    //                     .with_default_span()
    //             ),
    //             arguments: vec![
    //                 NormalExpressionData::TypedInteger(TypedInteger::from(0u8))
    //                     .with_default_span()
    //             ],
    //         })
    //         .with_default_span()
    //     );
    // }

    // #[test]
    // fn apply_multiple_arguments() {
    //     let bytecode: Vec<u8> = vec![
    //         InstructionCode::APPLY as u8,
    //         2, // 2 arguments
    //         0,
    //         InstructionCode::UINT_8 as u8,
    //         1, // argument 1
    //         InstructionCode::UINT_8 as u8,
    //         2, // argument 2
    //         InstructionCode::SHORT_TEXT as u8,
    //         3, // length 3
    //         b'a',
    //         b'd',
    //         b'd',
    //     ];
    //     let ast = ast_from_bytecode(&bytecode).unwrap();
    //     assert_eq!(
    //         ast,
    //         NormalExpressionData::Apply(Apply {
    //             base: (
    //                 NormalExpressionData::Text("add".to_string())
    //                     .with_default_span()
    //             ),
    //             arguments: vec![
    //                 NormalExpressionData::TypedInteger(TypedInteger::from(1u8))
    //                     .with_default_span(),
    //                 NormalExpressionData::TypedInteger(TypedInteger::from(2u8))
    //                     .with_default_span(),
    //             ],
    //         })
    //         .with_default_span()
    //     );
    // }

    // #[test]
    // fn get_text_property() {
    //     let bytecode: Vec<u8> = vec![
    //         InstructionCode::GET_PROPERTY_TEXT as u8,
    //         3, // length 3
    //         b'a',
    //         b'b',
    //         b'c',
    //         // value
    //         InstructionCode::UINT_8 as u8,
    //         42,
    //     ];
    //     let ast = ast_from_bytecode(&bytecode).unwrap();
    //     assert_eq!(
    //         ast.data,
    //         NormalExpressionData::PropertyAccess(PropertyAccess {
    //             base: (
    //                 NormalExpressionData::TypedInteger(TypedInteger::from(42u8))
    //                     .with_default_span()
    //             ),
    //             property: (
    //                 NormalExpressionData::Text("abc".to_string())
    //                     .with_default_span()
    //             ),
    //         })
    //     );
    // }

    // #[test]
    // fn set_text_property() {
    //     let bytecode: Vec<u8> = vec![
    //         InstructionCode::SET_PROPERTY_TEXT as u8,
    //         3, // length 3
    //         b'x',
    //         b'y',
    //         b'z',
    //         // value
    //         InstructionCode::UINT_8 as u8,
    //         100,
    //         // base
    //         InstructionCode::UINT_8 as u8,
    //         200,
    //     ];
    //     let ast = ast_from_bytecode(&bytecode).unwrap();
    //     assert_eq!(
    //         ast.data,
    //         NormalExpressionData::PropertyAssignment(PropertyAssignment {
    //             base: (
    //                 NormalExpressionData::TypedInteger(TypedInteger::from(
    //                     200u8
    //                 ))
    //                 .with_default_span()
    //             ),
    //             property: (
    //                 NormalExpressionData::Text("xyz".to_string())
    //                     .with_default_span()
    //             ),
    //             operator: None,
    //             assigned_expression: (
    //                 NormalExpressionData::TypedInteger(TypedInteger::from(
    //                     100u8
    //                 ))
    //                 .with_default_span(),
    //             ),
    //         })
    //     );
    // }

    // #[test]
    // fn get_index_property() {
    //     let bytecode: Vec<u8> = vec![
    //         InstructionCode::GET_PROPERTY_INDEX as u8,
    //         5, // index 5
    //         0,
    //         0,
    //         0,
    //         // value
    //         InstructionCode::UINT_8 as u8,
    //         42,
    //     ];
    //     let ast = ast_from_bytecode(&bytecode).unwrap();
    //     assert_eq!(
    //         ast.data,
    //         NormalExpressionData::PropertyAccess(PropertyAccess {
    //             base: (
    //                 NormalExpressionData::TypedInteger(TypedInteger::from(42u8))
    //                     .with_default_span()
    //             ),
    //             property: (
    //                 NormalExpressionData::Integer(Integer::from(5u8))
    //                     .with_default_span()
    //             ),
    //         })
    //     );
    // }

    // #[test]
    // fn set_index_property() {
    //     let bytecode: Vec<u8> = vec![
    //         InstructionCode::SET_PROPERTY_INDEX as u8,
    //         10, // index 10
    //         0,
    //         0,
    //         0,
    //         // value
    //         InstructionCode::UINT_8 as u8,
    //         150,
    //         // base
    //         InstructionCode::UINT_8 as u8,
    //         250,
    //     ];
    //     let ast = ast_from_bytecode(&bytecode).unwrap();
    //     assert_eq!(
    //         ast.data,
    //         NormalExpressionData::PropertyAssignment(PropertyAssignment {
    //             base: (
    //                 NormalExpressionData::TypedInteger(TypedInteger::from(
    //                     250u8
    //                 ))
    //                 .with_default_span()
    //             ),
    //             property: (
    //                 NormalExpressionData::Integer(Integer::from(10u8))
    //                     .with_default_span()
    //             ),
    //             operator: None,
    //             assigned_expression: (
    //                 NormalExpressionData::TypedInteger(TypedInteger::from(
    //                     150u8
    //                 ))
    //                 .with_default_span(),
    //             ),
    //         })
    //     );
    // }

    // #[test]
    // fn get_dynamic_property() {
    //     let bytecode: Vec<u8> = vec![
    //         InstructionCode::GET_PROPERTY_DYNAMIC as u8,
    //         // property
    //         InstructionCode::SHORT_TEXT as u8,
    //         4, // length 4
    //         b'n',
    //         b'a',
    //         b'm',
    //         b'e',
    //         // value
    //         InstructionCode::UINT_8 as u8,
    //         42,
    //     ];
    //     let ast = ast_from_bytecode(&bytecode).unwrap();
    //     assert_eq!(
    //         ast.data,
    //         NormalExpressionData::PropertyAccess(PropertyAccess {
    //             base: (
    //                 NormalExpressionData::TypedInteger(TypedInteger::from(42u8))
    //                     .with_default_span()
    //             ),
    //             property: (
    //                 NormalExpressionData::Text("name".to_string())
    //                     .with_default_span()
    //             ),
    //         })
    //     );
    // }

    // #[test]
    // fn set_dynamic_property() {
    //     let bytecode: Vec<u8> = vec![
    //         InstructionCode::SET_PROPERTY_DYNAMIC as u8,
    //         // property
    //         InstructionCode::SHORT_TEXT as u8,
    //         3, // length 3
    //         b'a',
    //         b'g',
    //         b'e',
    //         // value
    //         InstructionCode::UINT_8 as u8,
    //         30,
    //         // base
    //         InstructionCode::UINT_8 as u8,
    //         100,
    //     ];
    //     let ast = ast_from_bytecode(&bytecode).unwrap();
    //     assert_eq!(
    //         ast.data,
    //         NormalExpressionData::PropertyAssignment(PropertyAssignment {
    //             base: (
    //                 NormalExpressionData::TypedInteger(TypedInteger::from(
    //                     100u8
    //                 ))
    //                 .with_default_span()
    //             ),
    //             property: (
    //                 NormalExpressionData::Text("age".to_string())
    //                     .with_default_span()
    //             ),
    //             operator: None,
    //             assigned_expression: (
    //                 NormalExpressionData::TypedInteger(TypedInteger::from(30u8))
    //                     .with_default_span(),
    //             ),
    //         })
    //     );
    // }
}
