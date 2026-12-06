mod type_match;

use crate::prelude::*;
use crate::types::r#type::Type;
use core::ops::Deref;
pub mod equality;
pub mod serde_dif;
mod to_instructions;
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct IntersectionTypeDefinition(pub Vec<Type>);

impl IntersectionTypeDefinition {
    pub fn new(types: Vec<Type>) -> Self {
        Self(types)
    }
}

impl Deref for IntersectionTypeDefinition {
    type Target = [Type];
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl FromIterator<Type> for IntersectionTypeDefinition {
    fn from_iter<I: IntoIterator<Item = Type>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}
