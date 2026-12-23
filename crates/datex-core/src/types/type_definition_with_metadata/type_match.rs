use crate::types::traits::type_match::{TypeSatisfiesValueContainer, TypeSuperset};
use crate::types::r#type::Type;
use crate::types::type_definition::TypeDefinition;
use crate::types::type_definition_with_metadata::{TypeDefinitionWithMetadata, TypeMetadata};
use crate::values::value_container::ValueContainer;

impl TypeSuperset<Type> for TypeDefinitionWithMetadata {
    fn is_superset_of(&self, other: &Type) -> bool {
        match other {
            Type::Definition(other_definition) => self.is_superset_of(other_definition),
            Type::Entity(_) => {
                // direct nominal type, has implicit default metadata
                if TypeMetadata::default().is_superset_of(&self.metadata) {
                    self.definition.is_superset_of(other)
                } else {
                    false
                }
            }
        }
    }
}

impl TypeSuperset<TypeDefinitionWithMetadata> for TypeDefinitionWithMetadata {
    fn is_superset_of(&self, other: &TypeDefinitionWithMetadata) -> bool {
        if !self.metadata.is_superset_of(&other.metadata) {
            return false;
        }
        self.definition.is_superset_of(&other.definition)
    }
}

impl TypeSuperset<TypeDefinition> for TypeDefinitionWithMetadata {
    fn is_superset_of(&self, other: &TypeDefinition) -> bool {
        // has implicit default metadata
        if !TypeMetadata::default().is_superset_of(&self.metadata) {
            return false;
        }
        self.definition.is_superset_of(other)
    }
}

impl TypeSatisfiesValueContainer for TypeDefinitionWithMetadata {
    fn satisfies_value_container(&self, value: &ValueContainer) -> bool {
        self.metadata.satisfies_value_container(value) && self.definition.satisfies_value_container(value)
    }
}
