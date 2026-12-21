use crate::core_compiler::to_instructions::ToInstructions;
use crate::core_compiler::value_visitor::ValueVisitor;
use crate::prelude::*;
use crate::runtime::cache::shared_references_cache::SharedReferencesCache;
use crate::types::type_definition::collection::CollectionTypeDefinition;

impl ToInstructions for CollectionTypeDefinition {
    fn to_instructions<'a>(
        &'a self,
        visitor: &'a mut dyn ValueVisitor,
        cache: &'a mut SharedReferencesCache,
    ) -> Box<dyn Iterator<Item = crate::instruction::Instruction> + 'a> {
        match self {
            CollectionTypeDefinition::List(list) => list.to_instructions(visitor, cache),
            CollectionTypeDefinition::Map(map) => map.to_instructions(visitor, cache),
            CollectionTypeDefinition::ListSlice(list) => list.to_instructions(visitor, cache),
            CollectionTypeDefinition::Range(range) => range.to_instructions(visitor, cache),
            CollectionTypeDefinition::StreamSink(sender) => sender.to_instructions(visitor, cache),
            CollectionTypeDefinition::StreamSource(receiver) => receiver.to_instructions(visitor, cache),
        }
    }
}
