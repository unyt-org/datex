use crate::core_compiler::to_instructions::ToInstructions;
use crate::core_compiler::value_visitor::ValueVisitor;
use crate::global::stack_index::StackIndex;
use crate::instruction::Instruction;
use crate::instruction::regular_instruction::RegularInstruction;
use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::value_updates::update_data::UpdateOperation;

/// Appends a single update operation on a shared container
impl ToInstructions for UpdateOperation {
    fn to_instructions<'a>(
        &'a self,
        visitor: &'a mut dyn ValueVisitor,
        cache: &'a mut SharedReferencesCache,
    ) -> Box<dyn Iterator<Item = Instruction> + 'a> {
        match self {
            UpdateOperation::SetEntry(data) => (**data).to_instructions(visitor, cache),
            UpdateOperation::AppendEntry(data) => (**data).to_instructions(visitor, cache),
            UpdateOperation::Replace(data) => (**data).to_instructions(visitor, cache),
            UpdateOperation::Clear => Box::new(gen move {
                yield RegularInstruction::clear().into();
                // target
                yield RegularInstruction::borrow_stack_value(StackIndex(0)).into();
            }),
            UpdateOperation::DeleteEntry(data) => (**data).to_instructions(visitor, cache),
            UpdateOperation::ListSplice(data) => (**data).to_instructions(visitor, cache),
            UpdateOperation::Increment(data) => (**data).to_instructions(visitor, cache),
            UpdateOperation::Decrement(data) => (**data).to_instructions(visitor, cache),
        }
    }
}
