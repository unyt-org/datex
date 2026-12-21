use crate::ast::expressions::{CompileExpression, RegularExpression, RegularExpressionData};
use crate::ast::spanned::Spanned;
use crate::parser::lexer::Token;
use crate::parser::{Parser, SpannedParserError};
impl Parser {
    pub(crate) fn parse_compile_expression(&mut self) -> Result<RegularExpression, SpannedParserError> {
        let start = self.expect(Token::Compile)?.span.start;

        let compile_expression = self.parse_expression(0)?;

        Ok(RegularExpressionData::Compile(CompileExpression {
            expression: compile_expression,
        })
        .with_span(start..self.get_current_source_position()))
    }
}

#[cfg(test)]
mod tests {

    use crate::ast::expressions::expression::Expression;
    use crate::ast::expressions::{BinaryOperation, CompileExpression, RegularExpressionData, Statements};
    use crate::ast::spanned::Spanned;
    use crate::global::operators::BinaryOperator;
    use crate::global::operators::binary::ArithmeticOperator;
    use crate::parser::tests::parse;
    use crate::prelude::*;
    use crate::values::core_values::integer::Integer;

    #[test]
    fn parse_empty_compile() {
        let expr = parse("compile ()");
        assert_eq!(
            expr.data(),
            &RegularExpressionData::Compile(CompileExpression {
                expression: RegularExpressionData::Statements(Statements {
                    statements: vec![],
                    is_terminated: false,
                    unbounded: None,
                })
                .with_default_span()
            })
        );
    }

    #[test]
    fn parse_compile_with_expression() {
        let expr = parse("compile (1 + 2)");
        assert_eq!(
            expr.data(),
            &RegularExpressionData::Compile(CompileExpression {
                expression: (RegularExpressionData::BinaryOperation(BinaryOperation {
                    left: (RegularExpressionData::Integer(Integer::from(1)).with_default_span()),
                    operator: BinaryOperator::Arithmetic(ArithmeticOperator::Add),
                    right: (RegularExpressionData::Integer(Integer::from(2)).with_default_span()),
                    ty: None,
                })
                .with_default_span())
            })
        );
    }

    #[test]
    fn parse_compile_with_single_literal() {
        let expr = parse("compile 42");
        assert_eq!(
            expr.data(),
            &RegularExpressionData::Compile(CompileExpression {
                expression: (RegularExpressionData::Integer(Integer::from(42)).with_default_span())
            })
        );
    }
}
