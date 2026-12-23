use crate::ast::expressions::TypeExpression;

#[derive(Clone, Debug, PartialEq)]
pub struct TaggedTypeExpression {
    pub tag: String,
    pub ty: Option<TypeExpression>,
}
