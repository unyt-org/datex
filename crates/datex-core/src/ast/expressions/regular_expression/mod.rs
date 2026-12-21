//! This module defines the representation for data expressions in the AST.
use crate::ast::expressions::traits::expression::Expression;
use crate::ast::expressions::{RegularExpressionData, Statements};
use crate::prelude::*;
use crate::types::r#type::Type;
use core::ops::{self};

#[cfg(feature = "compiler")]
mod ast_node_to_instructions;

#[derive(Clone, Debug)]
/// Represents a regular (non-type) expression in the AST
pub struct RegularExpression {
    /// The data contained in the expression.
    pub data: Box<RegularExpressionData>,
    /// The span of the expression in the source code.
    pub span: ops::Range<usize>,
    /// The type of the expression (assigned by type inference).
    pub ty: Option<Type>,
}

impl Default for RegularExpression {
    fn default() -> Self {
        RegularExpression {
            data: Box::new(RegularExpressionData::Statements(Statements {
                statements: Vec::new(),
                is_terminated: false,
                unbounded: None,
            })),
            span: 0..0,
            ty: None,
        }
    }
}

impl Expression<RegularExpressionData> for RegularExpression {
    fn new(data: RegularExpressionData, span: ops::Range<usize>) -> Self {
        RegularExpression {
            data: Box::new(data),
            span,
            ty: None,
        }
    }

    fn data(&self) -> &RegularExpressionData {
        &self.data
    }

    fn data_mut(&mut self) -> &mut RegularExpressionData {
        &mut self.data
    }

    fn span(&self) -> &ops::Range<usize> {
        &self.span
    }

    fn ty(&self) -> Option<&Type> {
        self.ty.as_ref()
    }
}

impl PartialEq for RegularExpression {
    fn eq(&self, other: &Self) -> bool {
        self.data == other.data
    }
}
impl Eq for RegularExpression {}
