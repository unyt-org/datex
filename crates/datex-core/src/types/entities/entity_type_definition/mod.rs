#[cfg(feature = "ast")]
mod to_datex_expression_data;
mod value_access;

use super::entity_impls::{EntityImpl, EntityImplMethod};
use crate::prelude::*;
use crate::types::type_definition::TypeDefinition;
use crate::values::core_values::callable::Callable;
pub mod dyn_deserialize;
pub mod serde_dif;
mod to_instructions;

use crate::shared_values::SharedContainer;
use crate::types::entities::entity_type_definition::dyn_deserialize::DeFn;
use core::fmt::Display;

mod equality;
/// Represents a definition of an "entity" type,
/// which describes a nominal type identified by a unique pointer id.
#[derive(Debug, Eq, Clone)]
pub struct EntityTypeDefinition {
    pub(crate) name: String,
    pub(crate) definition: TypeDefinition,
    pub(crate) allowed_variants: Vec<String>,
    pub(crate) impls: Vec<EntityImpl>,
    // TODO: dif feature flag?
    pub(crate) deserialize_from_dif: Option<DeFn>,
}

impl Display for EntityTypeDefinition {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.name)
    }
}

impl EntityTypeDefinition {
    pub fn new(definition: TypeDefinition, name: String) -> EntityTypeDefinition {
        EntityTypeDefinition {
            definition,
            name,
            allowed_variants: Vec::new(),
            impls: Vec::new(),
            deserialize_from_dif: None,
        }
    }

    pub fn new_with_impls(definition: TypeDefinition, name: String, impls: Vec<EntityImpl>) -> EntityTypeDefinition {
        EntityTypeDefinition {
            definition,
            name,
            allowed_variants: Vec::new(),
            impls,
            deserialize_from_dif: None,
        }
    }

    pub fn new_with_impls_and_deserialize(
        definition: TypeDefinition,
        name: String,
        impls: Vec<EntityImpl>,
        deserialize_from_dif: Option<DeFn>,
    ) -> EntityTypeDefinition {
        EntityTypeDefinition {
            definition,
            name,
            allowed_variants: Vec::new(),
            impls,
            deserialize_from_dif,
        }
    }

    /// Get all shared containers referenced from impl signatures (e.g. as
    /// return types).
    pub(crate) fn referenced_shared_containers(&self) -> Vec<SharedContainer> {
        let mut out = Vec::new();
        for entity_impl in &self.impls {
            for method in &entity_impl.methods {
                method.callable.signature.collect_referenced_shared_containers(&mut out);
            }
            for static_method in &entity_impl.static_methods {
                static_method.signature.collect_referenced_shared_containers(&mut out);
            }
        }
        out
    }

    pub fn impls(&self) -> &[EntityImpl] {
        &self.impls
    }

    pub fn deserialize_from_dif(&self) -> Option<&DeFn> {
        self.deserialize_from_dif.as_ref()
    }

    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn allowed_variants(&self) -> &[String] {
        &self.allowed_variants
    }

    /// Returns a reference to the method for the given method name, if it
    /// exists in this implementation.
    pub fn try_get_method(&self, method_name: &str) -> Option<&EntityImplMethod> {
        self.impls
            .iter()
            .filter_map(|impl_ty| impl_ty.try_get_method(method_name))
            .next()
    }

    /// Returns a reference to the (static) method for the given property name,
    /// if it exists in this implementation.
    pub fn try_get_property(&self, property_name: &str) -> Option<&Callable> {
        self.impls
            .iter()
            .filter_map(|impl_ty| impl_ty.try_get_property(property_name))
            .next()
    }
}

impl EntityTypeDefinition {
    /// Get the inner [TypeDefinition]
    pub fn definition(&self) -> &TypeDefinition {
        &self.definition
    }

    /// Replace the inner [TypeDefinition] with a new one and return the old one
    pub fn replace_definition(&mut self, new_definition: TypeDefinition) {
        self.definition = new_definition;
    }
}
