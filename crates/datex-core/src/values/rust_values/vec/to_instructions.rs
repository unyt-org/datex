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

/// Optimized implementations of `ToInstructions` for integer vectors, using a
/// compact list representation.
macro impl_compact_list_to_instructions {
    ($($ty:ty => $variant:ident),* $(,)?) => {
        $(
            impl ToInstructions for Vec<$ty> {
                fn to_instructions<'a>(
                    &'a self,
                    _visitor: &'a mut dyn ValueVisitor,
                    _cache: &'a mut SharedReferencesCache,
                ) -> Box<dyn Iterator<Item = crate::instruction::Instruction> + 'a> {
                    Box::new(gen move {
                        yield RegularInstruction::CompactList(CompactListData {
                            element_count: self.len() as u32,
                            core_lib_type: CoreLibIdIndex::from(CoreLibVariantTypeId::Integer(
                                IntegerTypeVariant::$variant,
                            )),
                            elements: self.iter().flat_map(|v| v.to_le_bytes()).collect(),
                        })
                        .into();
                    })
                }
            }
        )*
    }
}

impl_compact_list_to_instructions!(
    u8 => U8,
    u16 => U16,
    u32 => U32,
    u64 => U64,
    u128 => U128,
    i8 => I8,
    i16 => I16,
    i32 => I32,
    i64 => I64,
    i128 => I128,
);
