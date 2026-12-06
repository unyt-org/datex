mod type_match;

use crate::prelude::*;
use crate::types::r#type::Type;
use core::ops::Deref;
pub mod serde_dif;
mod to_instructions;

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct UnionTypeDefinition(pub Vec<Type>);

impl UnionTypeDefinition {
    pub fn new(vec: Vec<Type>) -> Self {
        Self(vec)
    }
}

impl Deref for UnionTypeDefinition {
    type Target = [Type];
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl FromIterator<Type> for UnionTypeDefinition {
    fn from_iter<I: IntoIterator<Item = Type>>(iter: I) -> Self {
        Self(iter.into_iter().collect())
    }
}
