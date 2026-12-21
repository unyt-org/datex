//! This module defines the representation for map expressions in the AST.
use crate::ast::expressions::RegularExpression;
use crate::prelude::*;

#[cfg(feature = "compiler")]
mod ast_node_to_instructions;
/// Represents a map expression.
#[derive(Clone, Debug, PartialEq)]
pub struct Map {
    /// The entries in the map expression (key-value pairs).
    pub entries: Vec<(RegularExpression, RegularExpression)>,
}

impl FromIterator<(RegularExpression, RegularExpression)> for Map {
    fn from_iter<T: IntoIterator<Item = (RegularExpression, RegularExpression)>>(iter: T) -> Self {
        let entries = iter.into_iter().collect();
        Map { entries }
    }
}

impl Map {
    pub fn new(entries: Vec<(RegularExpression, RegularExpression)>) -> Self {
        Map { entries }
    }
}
