use crate::core_compiler::to_instructions::{ToInstructions, yield_all};
use crate::core_compiler::value_visitor::ValueVisitor;
use crate::instruction::regular_instruction::RegularInstruction;
use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::values::value::Value;

impl ToInstructions for Value {
    fn to_instructions<'a>(
        &'a self,
        visitor: &'a mut dyn ValueVisitor,
        cache: &'a mut SharedReferencesCache,
    ) -> Box<dyn Iterator<Item = crate::instruction::Instruction> + 'a> {
        Box::new(gen move {
            // append inner instructions
            match self {
                Value::Native(native) => {
                    if !native.classification.is_unclassified() {
                        yield RegularInstruction::classified_value(&native.classification).into();
                    }
                    yield_all!(native.to_instructions(visitor, cache));
                }
                Value::Core(core) => {
                    yield_all!(core.to_instructions(visitor, cache));
                }
            }
        })
    }
}
