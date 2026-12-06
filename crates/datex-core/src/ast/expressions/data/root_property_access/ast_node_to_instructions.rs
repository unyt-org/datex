use crate::ast::expressions::RootPropertyAccess;
use crate::compiler::ast_node_to_instructions::AstNodeToInstructions;
use crate::compiler::context::CompilationContext;
use crate::compiler::error::CompilerError;
use crate::compiler::metadata::CompileContextMetadata;
use crate::compiler::precompiler::precompiled_ast::AstMetadata;
use crate::global::root_properties::RootProperty;
use crate::instruction::regular_instruction::RegularInstruction;
use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use core::str::FromStr;

impl AstNodeToInstructions for RootPropertyAccess {
    fn ast_node_to_instructions<'a>(
        &'a self,
        _compilation_context: &'a mut CompilationContext,
        _cache: &'a mut SharedReferencesCache,
        _ast_metadata: &'a mut AstMetadata,
        _ctx_metadata: CompileContextMetadata,
    ) -> Box<dyn Iterator<Item = Result<crate::instruction::BytecodeItem, CompilerError>> + 'a> {
        Box::new(gen move {
            let root_property = RootProperty::from_str(&self.property_name);

            if let Ok(root_property) = root_property {
                yield Ok(RegularInstruction::get_root_property(root_property).into());
            } else {
                yield Err(CompilerError::InvalidRootPropertyName(self.property_name.clone()))
            }
        })
    }
}
