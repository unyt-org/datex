use crate::core_compiler::to_instructions::ToInstructions;
use crate::core_compiler::value_visitor::ValueVisitor;
use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::shared_values::{OwnedSharedContainer, SharedContainer};

impl ToInstructions for OwnedSharedContainer {
    fn to_instructions<'a>(
        &'a self,
        visitor: &'a mut dyn ValueVisitor,
        cache: &mut SharedReferencesCache,
    ) -> Box<dyn Iterator<Item = crate::instruction::Instruction> + 'a> {
        let reference = SharedContainer::Referenced(self.clone_with_move_indicator());
        let instructions: Vec<_> = reference.to_instructions(visitor, cache).collect(); // FIXME: no collect
        Box::new(instructions.into_iter())
    }
}
