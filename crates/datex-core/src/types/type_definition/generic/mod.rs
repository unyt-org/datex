use strum::{AsRefStr, EnumString, VariantNames};
pub mod type_definition;
use crate::types::type_definition::generic::type_definition::{
    ListCollectionTypeDefinition, ListSliceCollectionTypeDefinition, MapCollectionTypeDefinition,
    StreamSinkTypeDefinition, StreamSourceTypeDefinition,
};
use crate::types::type_definition::range::RangeTypeDefinition;
use core::fmt::Display;
pub mod serde_dif;
mod to_instructions;
#[cfg(feature = "ast")]
pub mod to_type_expression_data;

#[derive(Debug, Clone, PartialEq, Hash, Eq, AsRefStr)]
#[strum(serialize_all = "snake_case")]
pub enum GenericTypeDefinition {
    // e.g. [integer]
    List(ListCollectionTypeDefinition),

    // e.g. [integer; 5]
    ListSlice(ListSliceCollectionTypeDefinition),

    // e.g. {string: integer}
    Map(MapCollectionTypeDefinition),
    Range(RangeTypeDefinition),

    // StreamSink<T>
    StreamSink(StreamSinkTypeDefinition),
    // StreamSource<T>
    StreamSource(StreamSourceTypeDefinition),
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, AsRefStr, EnumString, VariantNames)]
#[strum(serialize_all = "snake_case")]
pub enum CollectionTypeDefinitionKind {
    List,
    ListSlice,
    Map,
    Range,
    StreamSink,
    StreamSource,
}

impl Display for GenericTypeDefinition {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            GenericTypeDefinition::List(ty) => core::write!(f, "{}", ty),
            GenericTypeDefinition::ListSlice(ty) => {
                core::write!(f, "{}", ty)
            }
            GenericTypeDefinition::Map(map) => core::write!(f, "{}", map),
            GenericTypeDefinition::Range(range) => {
                core::write!(f, "{}", range)
            }
            GenericTypeDefinition::StreamSink(ty) => core::write!(f, "{}", ty),
            GenericTypeDefinition::StreamSource(ty) => core::write!(f, "{}", ty),
        }
    }
}
