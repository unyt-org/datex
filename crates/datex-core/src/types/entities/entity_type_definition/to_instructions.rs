use crate::core_compiler::to_instructions::{ToInstructions, yield_all};
use crate::core_compiler::value_visitor::ValueVisitor;
use crate::instruction::instruction_data::EntityImplData;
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
            let impls = &self.impls;
            let impls_data: Vec<_> = impls.iter().map(EntityImplData::from).collect();

            yield RegularInstruction::entity_type_definition(self.name.to_string(), impls_data).into();

            for item in self.definition.to_instructions(visitor, cache) {
                yield item;
            }

            for entity_impl in &self.impls {
                yield_all!(entity_impl.to_instructions(visitor, cache));
            }
        })
    }
}
