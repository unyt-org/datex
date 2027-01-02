use crate::core_compiler::to_instructions::{ToInstructions, yield_all};
use crate::core_compiler::value_visitor::ValueVisitor;
use crate::instruction::Instruction;
use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::types::entities::entity_impls::EntityImpl;

/// Note this [ToInstructions] cannot be used standalone, it must always be
/// preceded by an [EntityTypeDefinition] instruction.
impl ToInstructions for EntityImpl {
    fn to_instructions<'a>(
        &'a self,
        visitor: &'a mut dyn ValueVisitor,
        cache: &'a mut SharedReferencesCache,
    ) -> Box<dyn Iterator<Item = Instruction> + 'a> {
        Box::new(gen move {
            for method in &self.methods {
                yield_all!(method.callable.to_instructions(visitor, cache));
            }

            for static_method in &self.static_methods {
                yield_all!(static_method.to_instructions(visitor, cache));
            }
        })
    }
}
