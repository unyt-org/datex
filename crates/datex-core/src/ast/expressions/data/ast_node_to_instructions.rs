use crate::ast::expressions::RegularExpressionData;
use crate::compiler::ast_node_to_instructions::AstNodeToInstructions;
use crate::compiler::context::CompilationContext;
use crate::compiler::error::CompilerError;
use crate::compiler::metadata::CompileContextMetadata;
use crate::compiler::precompiler::precompiled_ast::AstMetadata;
use crate::core_compiler::to_instructions::{ToInstructions, yield_all, yield_all_ok};
use crate::instruction::BytecodeItem;
use crate::instruction::regular_instruction::RegularInstruction;
use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;

impl AstNodeToInstructions for RegularExpressionData {
    fn ast_node_to_instructions<'a>(
        &'a self,
        compilation_context: &'a mut CompilationContext,
        cache: &'a mut SharedReferencesCache,
        ast_metadata: &'a mut AstMetadata,
        ctx_metadata: CompileContextMetadata,
    ) -> Box<dyn Iterator<Item = Result<crate::instruction::BytecodeItem, CompilerError>> + 'a> {
        Box::new(gen move {
            match self {
                RegularExpressionData::Integer(integer) => {
                    yield Ok(BytecodeItem::from(RegularInstruction::Integer(integer.clone())))
                }
                RegularExpressionData::TypedInteger(typed_integer) => {
                    yield_all_ok!(typed_integer.to_instructions(compilation_context, cache));
                }

                RegularExpressionData::Instant(instant) => {
                    yield_all_ok!(instant.to_instructions(compilation_context, cache));
                }

                RegularExpressionData::Decimal(decimal) => {
                    yield_all_ok!(decimal.to_instructions(compilation_context, cache));
                }

                RegularExpressionData::TypedDecimal(typed_decimal) => {
                    yield_all_ok!(typed_decimal.to_instructions(compilation_context, cache));
                }

                RegularExpressionData::Text(text) => {
                    yield_all_ok!(text.to_instructions(compilation_context, cache));
                }

                RegularExpressionData::Boolean(boolean) => {
                    yield_all_ok!(boolean.to_instructions(compilation_context, cache));
                }

                RegularExpressionData::Endpoint(endpoint) => {
                    yield_all_ok!(endpoint.to_instructions(compilation_context, cache));
                }

                RegularExpressionData::Null => {
                    yield Ok(BytecodeItem::from(RegularInstruction::null()));
                }

                RegularExpressionData::List(list) => {
                    yield_all!(list.ast_node_to_instructions(compilation_context, cache, ast_metadata, ctx_metadata));
                }

                RegularExpressionData::Map(map) => {
                    yield_all!(map.ast_node_to_instructions(compilation_context, cache, ast_metadata, ctx_metadata));
                }

                // unary operations
                RegularExpressionData::UnaryOperation(unary_operation) => {
                    yield_all!(unary_operation.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }

                // binary operations
                RegularExpressionData::BinaryOperation(binary_operation) => {
                    yield_all!(binary_operation.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }

                // comparisons
                RegularExpressionData::ComparisonOperation(comparison_operation) => {
                    yield_all!(comparison_operation.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }

                // apply
                RegularExpressionData::Apply(apply) => {
                    yield_all!(apply.ast_node_to_instructions(compilation_context, cache, ast_metadata, ctx_metadata));
                }

                // interface methods
                RegularExpressionData::InterfaceMethodCall(interface_method_call) => {
                    yield_all!(interface_method_call.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }

                // property access
                RegularExpressionData::PropertyAccess(property_access) => {
                    yield_all!(property_access.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }

                RegularExpressionData::GenericInstantiation(generic_instantiation) => {
                    yield_all!(generic_instantiation.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }

                RegularExpressionData::PropertyAssignment(property_assignment) => {
                    yield_all!(property_assignment.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }

                RegularExpressionData::RequestSharedRef(request_shared_ref) => {
                    yield_all!(request_shared_ref.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }

                RegularExpressionData::UnboxAssignment(unbox_assignment) => {
                    yield_all!(unbox_assignment.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }

                // root property
                RegularExpressionData::RootPropertyAccess(root_property_access) => {
                    yield_all!(root_property_access.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }

                // refs
                RegularExpressionData::DeriveRef(derive_ref) => {
                    yield_all!(derive_ref.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }

                // shared refs
                RegularExpressionData::DeriveSharedRef(derive_shared_ref) => {
                    yield_all!(derive_shared_ref.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }

                // shared values
                RegularExpressionData::CreateShared(create_shared) => {
                    yield_all!(create_shared.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }

                RegularExpressionData::TypeExpression(type_expression) => {
                    yield Ok(RegularInstruction::TypeExpression.into());
                    yield_all!(type_expression.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }

                RegularExpressionData::Range(range_dec) => {
                    yield_all!(range_dec.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }

                RegularExpressionData::Unbox(unbox) => {
                    yield_all!(unbox.ast_node_to_instructions(compilation_context, cache, ast_metadata, ctx_metadata));
                }

                RegularExpressionData::Tag(tag_expression) => {
                    yield_all!(tag_expression.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }

                RegularExpressionData::ResolveCoreLibId(core_lib_id) => {
                    yield Ok(RegularInstruction::get_core_lib_value((*core_lib_id).into()).into());
                }

                RegularExpressionData::CallableDeclaration(callable_declaration) => {
                    yield_all!(callable_declaration.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }

                RegularExpressionData::Conditional(conditional) => {
                    yield_all!(conditional.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }
                RegularExpressionData::RemoteExecution(remote_execution) => {
                    yield_all!(remote_execution.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }

                RegularExpressionData::VariableDeclaration(_variable_declaration) => {
                    yield_all!(_variable_declaration.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }
                RegularExpressionData::Statements(statements) => {
                    yield_all!(statements.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }

                RegularExpressionData::VariableAssignment(variable_assignment) => {
                    yield_all!(variable_assignment.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }

                RegularExpressionData::VariableAccess(variable_access) => {
                    yield_all!(variable_access.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }

                RegularExpressionData::Placeholder(value_access_type) => {
                    yield_all!(value_access_type.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }
                RegularExpressionData::Noop => todo!(),
                RegularExpressionData::NativeImplementationIndicator => todo!(),
                RegularExpressionData::OmitRecursive => todo!(),
                RegularExpressionData::Identifier(_) => todo!(),
                RegularExpressionData::StreamSink => todo!(),
                RegularExpressionData::StreamSource => todo!(),
                RegularExpressionData::MoveSharedValue(_self_owned_pointer_address) => todo!(),
                RegularExpressionData::Compile(compile_expression) => {
                    yield_all!(compile_expression.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }
                RegularExpressionData::TypeDeclaration(type_declaration_expression) => {
                    yield_all!(type_declaration_expression.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }
                RegularExpressionData::EntityDeclaration(entity_declaration_expression) => {
                    yield_all!(entity_declaration_expression.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }
                RegularExpressionData::CreateMut(create_mut) => {
                    yield_all!(create_mut.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }
                RegularExpressionData::Clone(clone_expression) => {
                    yield_all!(clone_expression.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }
                RegularExpressionData::StackIndex(_stack_index) => todo!(),
                RegularExpressionData::StackAssignment(_stack_assignment) => {
                    todo!()
                }
                RegularExpressionData::StackListAssignment(stack_list_assignment) => {
                    yield_all!(stack_list_assignment.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }
                RegularExpressionData::UnboxSlotAssignment(unbox_slot_assignment) => {
                    yield_all!(unbox_slot_assignment.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }
                RegularExpressionData::VariantAccess(variant_access) => {
                    yield_all!(variant_access.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }
                RegularExpressionData::EntityValue(entity_value_expression) => {
                    yield_all!(entity_value_expression.ast_node_to_instructions(
                        compilation_context,
                        cache,
                        ast_metadata,
                        ctx_metadata
                    ));
                }

                RegularExpressionData::Recover => unreachable!(),
            }
        })
    }
}
