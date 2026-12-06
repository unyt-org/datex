use crate::ast::expressions::TypeExpression;
use crate::ast::expressions::expression::Expression;
use crate::compiler::ast_node_to_instructions::AstNodeToInstructions;
use crate::compiler::context::CompilationContext;
use crate::compiler::error::CompilerError;
use crate::compiler::metadata::CompileContextMetadata;
use crate::compiler::precompiler::precompiled_ast::AstMetadata;
use crate::instruction::BytecodeItem;
use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
impl AstNodeToInstructions for TypeExpression {
    fn ast_node_to_instructions<'a>(
        &'a self,
        compilation_context: &'a mut CompilationContext,
        cache: &'a mut SharedReferencesCache,
        ast_metadata: &'a mut AstMetadata,
        ctx_metadata: CompileContextMetadata,
    ) -> Box<dyn Iterator<Item = Result<BytecodeItem, CompilerError>> + 'a> {
        self.data()
            .ast_node_to_instructions(compilation_context, cache, ast_metadata, ctx_metadata)
    }
}
