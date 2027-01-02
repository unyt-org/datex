use crate::ast::expressions::TypeExpression;
use crate::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct TaggedTypeExpression {
    pub tag: String,
    pub ty: Option<TypeExpression>,
}
