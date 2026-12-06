use crate::core_compiler::to_instructions::ToInstructions;
use crate::core_compiler::value_visitor::ValueVisitor;
use crate::instruction::instruction_data::CompactListData;
use crate::instruction::regular_instruction::RegularInstruction;
use crate::libs::core::core_lib_id::CoreLibIdIndex;
use crate::libs::core::type_id::CoreLibVariantTypeId;
use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::values::core_values::integer::typed_integer::IntegerTypeVariant;
use crate::values::core_values::native::DatexNativeBase;

impl<K> ToInstructions for Vec<K>
where
    K: DatexNativeBase,
{
    default fn to_instructions<'a>(
        &'a self,
        visitor: &'a mut dyn ValueVisitor,
        cache: &'a mut SharedReferencesCache,
    ) -> Box<dyn Iterator<Item = crate::instruction::Instruction> + 'a> {
        Box::new(gen move {
            yield RegularInstruction::list(self.len() as u32).into();
            for item in self.iter() {
                for instruction in item.to_instructions(visitor, cache) {
                    yield instruction;
                }
            }
        })
    }
}

/// Optimized implementation of `ToInstructions` for `Vec<u8>`, which uses a
/// compact list representation.
impl ToInstructions for Vec<u8> {
    fn to_instructions<'a>(
        &'a self,
        _visitor: &'a mut dyn ValueVisitor,
        _cache: &'a mut SharedReferencesCache,
    ) -> Box<dyn Iterator<Item = crate::instruction::Instruction> + 'a> {
        Box::new(gen move {
            yield RegularInstruction::CompactList(CompactListData {
                element_count: self.len() as u32,
                core_lib_type: CoreLibIdIndex::from(CoreLibVariantTypeId::Integer(IntegerTypeVariant::U8)),
                elements: self.clone(),
            })
            .into();
        })
    }
}
