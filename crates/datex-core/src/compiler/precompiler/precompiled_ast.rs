use crate::ast::expressions::{NormalExpression, VariableKind};

use crate::{prelude::*, types::r#type::Type};
use core::{cell::RefCell, fmt::Display};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariableMetadata {
    pub original_realm_index: usize,
    pub is_cross_realm: bool,
    pub shape: VariableShape,
    pub var_type: Option<Type>,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum VariableShape {
    Type,
    Entity,
    Value(VariableKind),
}

impl From<VariableKind> for VariableShape {
    fn from(value: VariableKind) -> Self {
        VariableShape::Value(value)
    }
}

impl Display for VariableShape {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            VariableShape::Type => core::write!(f, "type"),
            VariableShape::Entity => core::write!(f, "entity"),
            VariableShape::Value(kind) => core::write!(f, "{kind}"),
        }
    }
}

#[derive(Default, Debug, PartialEq, Eq)]
pub struct AstMetadata {
    pub variables: Vec<VariableMetadata>,
    /// Indicates whether the AST is terminated (; at the end)
    /// A terminated script can never return a value
    pub is_terminated: bool,
}

impl AstMetadata {
    pub fn variable_metadata(&self, id: usize) -> Option<&VariableMetadata> {
        self.variables.get(id)
    }

    pub fn variable_metadata_mut(
        &mut self,
        id: usize,
    ) -> Option<&mut VariableMetadata> {
        self.variables.get_mut(id)
    }
}

#[derive(Debug, Clone, Default)]
pub struct RichAst {
    pub ast: NormalExpression,
    pub metadata: Rc<RefCell<AstMetadata>>,
}

impl Eq for RichAst {}

impl PartialEq for RichAst {
    fn eq(&self, other: &Self) -> bool {
        self.ast == other.ast
            && *self.metadata.borrow() == *other.metadata.borrow()
    }
}

impl RichAst {
    pub fn new(
        ast: NormalExpression,
        metadata: &Rc<RefCell<AstMetadata>>,
    ) -> Self {
        RichAst {
            ast,
            metadata: metadata.clone(),
        }
    }

    pub fn new_without_metadata(ast: NormalExpression) -> Self {
        RichAst {
            ast,
            metadata: Rc::new(RefCell::new(AstMetadata::default())),
        }
    }
}
