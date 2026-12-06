use crate::core_compiler::to_instructions::ToInstructions;
use crate::core_compiler::value_visitor::ValueVisitor;
use crate::instruction::regular_instruction::RegularInstruction;
use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::types::entities::entity_type_definition::EntityTypeDefinition;

impl ToInstructions for EntityTypeDefinition {
    fn to_instructions<'a>(
        &'a self,
        visitor: &'a mut dyn ValueVisitor,
        cache: &'a mut SharedReferencesCache,
    ) -> Box<dyn Iterator<Item = crate::instruction::Instruction> + 'a> {
        Box::new(gen move {
            yield RegularInstruction::entity_type_definition(self.name.to_string()).into();

            // TODO: compile local impls etc...

            for item in self.definition.to_instructions(visitor, cache) {
                yield item;
            }
        })
    }
}
