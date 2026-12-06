use crate::core_compiler::to_instructions::ToInstructions;
use crate::core_compiler::value_visitor::ValueVisitor;
use crate::instruction::instruction_data::TaggedTypeData;
use crate::instruction::type_instruction::TypeInstruction;
use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::types::type_definition::tagged_type::TaggedTypeDefinition;
use core::ops::Deref;

impl ToInstructions for TaggedTypeDefinition {
    fn to_instructions<'a>(
        &'a self,
        visitor: &'a mut dyn ValueVisitor,
        cache: &'a mut SharedReferencesCache,
    ) -> Box<dyn Iterator<Item = crate::instruction::Instruction> + 'a> {
        Box::new(gen move {
            yield TypeInstruction::TaggedType(TaggedTypeData::new(self.tag.clone(), self.ty.is_some())).into();
            if let Some(ty) = &self.ty {
                for instruction in ty.deref().to_instructions(visitor, cache).collect::<Vec<_>>() {
                    yield instruction;
                }
            }
        })
    }
}
