use crate::core_compiler::to_instructions::{ToInstructions, yield_all};
use crate::core_compiler::value_visitor::ValueVisitor;
use crate::instruction::instruction_data::MapData;
use crate::instruction::type_instruction::TypeInstruction;
use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::types::type_definition::map::MapTypeDefinition;

impl ToInstructions for MapTypeDefinition {
    fn to_instructions<'a>(
        &'a self,
        visitor: &'a mut dyn ValueVisitor,
        cache: &'a mut SharedReferencesCache,
    ) -> Box<dyn Iterator<Item = crate::instruction::Instruction> + 'a> {
        Box::new(gen move {
            yield TypeInstruction::Map(MapData {
                element_count: self.len() as u32,
                allow_only_text_keys: false,
            })
            .into();
            for (key_ty, value_ty) in self.iter() {
                yield_all!(key_ty.to_instructions(visitor, cache));
                yield_all!(value_ty.to_instructions(visitor, cache));
            }
        })
    }
}
