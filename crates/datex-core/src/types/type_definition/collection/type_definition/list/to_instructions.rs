use crate::core_compiler::to_instructions::{ToInstructions, yield_all};
use crate::core_compiler::value_visitor::ValueVisitor;
use crate::instruction::type_instruction::TypeInstruction;
use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::types::type_definition::collection::type_definition::ListCollectionTypeDefinition;
use core::ops::Deref;

impl ToInstructions for ListCollectionTypeDefinition {
    fn to_instructions<'a>(
        &'a self,
        visitor: &'a mut dyn ValueVisitor,
        cache: &'a mut SharedReferencesCache,
    ) -> Box<dyn Iterator<Item = crate::instruction::Instruction> + 'a> {
        Box::new(gen {
            yield TypeInstruction::ListCollection.into();
            yield_all!(self.0.deref().to_instructions(visitor, cache))
        })
    }
}
