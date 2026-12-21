//! This module defines the representation for generic instantiation expressions
//! in the AST.
use crate::ast::expressions::{RegularExpression, TypeExpression};
use crate::prelude::*;

#[cfg(feature = "compiler")]
mod ast_node_to_instructions;

/// Represents a generic instantiation expression.
#[derive(Clone, Debug, PartialEq)]
pub struct GenericInstantiation {
    /// The base expression being instantiated.
    pub base: RegularExpression,
    /// The generic arguments for the instantiation.
    pub generic_arguments: Vec<TypeExpression>,
}
