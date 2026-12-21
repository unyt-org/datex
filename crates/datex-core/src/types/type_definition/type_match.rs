use crate::libs::core::type_id::{CoreLibBaseTypeId, CoreLibTypeId};
use crate::traits::convert_parts::{HasPartsKind, PartsKind};
use crate::traits::get_core_lib_type_id::GetCoreLibTypeId;
use crate::types::traits::type_match::{TypeSatisfiesValueContainer, TypeSuperset};
use crate::types::r#type::Type;
use crate::types::type_definition::TypeDefinition;
use crate::types::type_definition::collection::CollectionTypeDefinition;
use crate::values::value_container::ValueContainer;
use log::debug;

impl TypeSuperset<Type> for TypeDefinition {
    fn is_superset_of(&self, other: &Type) -> bool {
        match self {
            TypeDefinition::Union(union) => union.is_superset_of(other),
            TypeDefinition::Box(nested) => nested.is_superset_of(other),
            // TODO
            // TypeDefinition::Intersection(intersection) =>
            // intersection.is_superset_of(other),
            _ => false,
        }
    }
}

impl TypeSuperset<TypeDefinition> for TypeDefinition {
    fn is_superset_of(&self, other: &TypeDefinition) -> bool {
        match (self, other) {
            // literal supersets, e.g. 10 >= 10
            (TypeDefinition::Literal(self_literal), TypeDefinition::Literal(other_literal)) => {
                self_literal.is_superset_of(other_literal)
            }

            // union supersets, e.g. 1|2|3 >= 1|2
            (TypeDefinition::Union(self_union), TypeDefinition::Union(other_union)) => {
                self_union.is_superset_of(other_union)
            }

            // core supersets, e.g. integer >= integer/u8
            (TypeDefinition::CoreType(self_core), TypeDefinition::CoreType(other_core)) => {
                self_core.is_superset_of(other_core)
            }

            // union supersets, e.g. 1|2|3 >= 1|2
            (TypeDefinition::ImplMarkers(self_impl), TypeDefinition::ImplMarkers(other_impl)) => {
                self_impl.is_superset_of(other_impl)
            }

            // union superset with any TypeDefinition, e.g. 1|2 >= 1
            (TypeDefinition::Union(self_union), other) => self_union.is_superset_of(other),

            // core superset with any TypeDefinition, e.g. integer >= 1
            (TypeDefinition::CoreType(self_core), other) => self_core.is_superset_of(other),

            // core is not a superset of literal, e.g. integer >= 10 --> false
            (TypeDefinition::Literal(_), TypeDefinition::CoreType(_)) => false,

            (self_, TypeDefinition::Union(other_union)) => other_union
                .iter()
                .all(|other_member| self_.is_superset_of(other_member)),

            // other cross-variant matching - todo
            (x, y) => unimplemented!("is_superset_of not implemented for {x:?} >= {y:?}"),
        }
    }
}

impl TypeSatisfiesValueContainer for TypeDefinition {
    fn satisfies_value_container(&self, value: &ValueContainer) -> bool {
        match self {
            TypeDefinition::Literal(definition) => definition.satisfies_value_container(value),
            TypeDefinition::Union(definitions) => definitions
                .iter()
                .any(|definition| definition.satisfies_value_container(value)),
            TypeDefinition::CoreType(definition) => definition.satisfies_value_container(value),
            // shared/boxed types (e.g. SharedRef<T>): check the inner type
            TypeDefinition::Box(nested) => nested.satisfies_value_container(value),
            // collection types: only the shape is checked here, the element
            // types are validated when converted later
            TypeDefinition::Collection(CollectionTypeDefinition::Map(_)) => value.parts_kind() == PartsKind::Map,
            TypeDefinition::Collection(CollectionTypeDefinition::List(_))
            | TypeDefinition::Collection(CollectionTypeDefinition::ListSlice(_)) => {
                value.parts_kind() == PartsKind::List
            }
            TypeDefinition::Collection(CollectionTypeDefinition::StreamSource(_)) => {
                has_core_lib_type(value, CoreLibBaseTypeId::StreamSource)
            }
            TypeDefinition::Collection(CollectionTypeDefinition::StreamSink(_)) => {
                has_core_lib_type(value, CoreLibBaseTypeId::StreamSink)
            }
            // FIXME: not checked yet
            _ => {
                debug!("satisfies_value_container not implemented for {self:?} >= {value:?}, accepting");
                true
            }
        }
    }
}

/// Checks the core lib type of the (collapsed) inner value of a local or
/// shared container
fn has_core_lib_type(value: &ValueContainer, base: CoreLibBaseTypeId) -> bool {
    matches!(
        &*value.value_container(),
        ValueContainer::Local(local) if local.core_lib_type_id() == CoreLibTypeId::Base(base)
    )
}
