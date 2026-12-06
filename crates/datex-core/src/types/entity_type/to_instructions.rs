use crate::core_compiler::to_instructions::{ToInstructions, yield_all};
use crate::core_compiler::value_visitor::ValueVisitor;
use crate::instruction::Instruction;
use crate::instruction::type_instruction::TypeInstruction;
use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::types::entity_type::EntityType;

impl ToInstructions for EntityType {
    fn to_instructions<'a>(
        &'a self,
        visitor: &'a mut dyn ValueVisitor,
        cache: &'a mut SharedReferencesCache,
    ) -> Box<dyn Iterator<Item = Instruction> + 'a> {
        Box::new(gen move {
            yield TypeInstruction::EntityType.into();
            yield_all!(self.0.to_instructions(visitor, cache));
        })
    }
}
