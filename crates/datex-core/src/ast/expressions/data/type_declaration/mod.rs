//! This module defines the representation for type and entity declaration
//! expressions in the AST.
use crate::ast::expressions::{TypeExpression, VariableId};
use crate::prelude::*;

#[cfg(feature = "compiler")]
mod ast_node_to_instructions;
/// Represents a type declaration expression in the AST.
#[derive(Clone, Debug, PartialEq)]
pub struct TypeDeclarationExpression {
    /// The unique identifier for this type declaration, if any (set by
    /// precompiler)
    pub id: Option<VariableId>,
    /// The name of the type being declared.
    pub name: String, // TODO #614: separate variant from name
    /// The type definition associated with this declaration.
    pub definition: TypeExpression,
    /// Indicates if this type declaration is hoisted.
    pub hoisted: bool, // (set by precompiler)
}
