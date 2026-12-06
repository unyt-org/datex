use crate::ast::expressions::IdentifierWithPointerAddress;
use crate::compiler::ast_node_to_instructions::AstNodeToInstructions;
use crate::compiler::context::CompilationContext;
use crate::compiler::error::CompilerError;
use crate::compiler::metadata::CompileContextMetadata;
use crate::compiler::precompiler::precompiled_ast::AstMetadata;
use crate::instruction::BytecodeItem;
use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;

impl AstNodeToInstructions for IdentifierWithPointerAddress {
    fn ast_node_to_instructions<'a>(
        &'a self,
        _compilation_context: &'a mut CompilationContext,
        _cache: &'a mut SharedReferencesCache,
        _ast_metadata: &'a mut AstMetadata,
        _ctx_metadata: CompileContextMetadata,
    ) -> Box<dyn Iterator<Item = Result<BytecodeItem, CompilerError>> + 'a> {
        Box::new(gen move { todo!() })
    }
}
