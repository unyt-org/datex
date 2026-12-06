use crate::ast::expressions::CreateShared;
use crate::compiler::ast_node_to_instructions::AstNodeToInstructions;
use crate::compiler::context::CompilationContext;
use crate::compiler::error::CompilerError;
use crate::compiler::metadata::CompileContextMetadata;
use crate::compiler::precompiler::precompiled_ast::AstMetadata;
use crate::core_compiler::to_instructions::yield_all;
use crate::instruction::regular_instruction::RegularInstruction;
use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::shared_values::SharedContainerMutability;

impl AstNodeToInstructions for CreateShared {
    fn ast_node_to_instructions<'a>(
        &'a self,
        compilation_context: &'a mut CompilationContext,
        cache: &'a mut SharedReferencesCache,
        ast_metadata: &'a mut AstMetadata,
        ctx_metadata: CompileContextMetadata,
    ) -> Box<dyn Iterator<Item = Result<crate::instruction::BytecodeItem, CompilerError>> + 'a> {
        Box::new(gen move {
            compilation_context.mark_has_non_static_value();

            match self.mutability {
                SharedContainerMutability::Immutable => {
                    yield Ok(RegularInstruction::create_shared().into());
                }
                SharedContainerMutability::Mutable => {
                    yield Ok(RegularInstruction::create_shared_mut().into());
                }
            }

            yield_all!(self.expression.ast_node_to_instructions(
                compilation_context,
                cache,
                ast_metadata,
                ctx_metadata.inner()
            ));
        })
    }
}
