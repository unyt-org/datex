use crate::core_compiler::shared_value_tracking::SharedValueTracking;
use crate::core_compiler::value_visitor::ValueVisitor;
use crate::instruction::regular_instruction::RegularInstruction;
use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::shared_values::traits::SharedContainerCommon;
use crate::shared_values::{ReferenceMutability, SharedContainer, SharedContainerOwnership};

impl<'ctx> ValueVisitor for SharedValueTracking<'ctx> {
    /// Registers a visited shared value in the shared value tracking
    fn visit_shared_container<'a>(
        &'a mut self,
        shared_container: &'a SharedContainer,
        cache: &'a mut SharedReferencesCache,
    ) -> Box<dyn Iterator<Item = crate::instruction::Instruction> + 'a> {
        let ownership = shared_container.ownership();
        let index = self.register_shared_value(shared_container, cache);

        Box::new(gen move {
            yield match ownership {
                SharedContainerOwnership::Owned => RegularInstruction::take_stack_value(index),
                SharedContainerOwnership::Referenced(ReferenceMutability::Immutable) => {
                    RegularInstruction::get_stack_value_shared_ref(index)
                }
                SharedContainerOwnership::Referenced(ReferenceMutability::Mutable) => {
                    RegularInstruction::get_stack_value_shared_ref_mut(index)
                }
            }
            .into()
        })
    }
}
