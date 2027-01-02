//! This module defines the representation for list expressions in the AST.
use crate::ast::expressions::RegularExpression;
use crate::prelude::*;

#[cfg(feature = "compiler")]
mod ast_node_to_instructions;
/// Represents a list expression.
#[derive(Clone, Debug, PartialEq)]
pub struct List {
    /// The items in the list expression.
    pub items: Vec<RegularExpression>,
}

impl List {
    pub fn new(items: Vec<RegularExpression>) -> Self {
        List { items }
    }
}

impl FromIterator<RegularExpression> for List {
    fn from_iter<T: IntoIterator<Item = RegularExpression>>(iter: T) -> Self {
        let items = iter.into_iter().collect();
        List { items }
    }
}
