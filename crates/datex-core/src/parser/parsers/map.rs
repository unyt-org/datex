use crate::ast::expressions::{Map, RegularExpression, RegularExpressionData};
use crate::ast::spanned::Spanned;
use crate::parser::lexer::Token;
use crate::parser::{Parser, SpannedParserError};

use crate::prelude::*;
impl Parser {
    pub fn parse_map(&mut self) -> Result<RegularExpression, SpannedParserError> {
        let start = self.expect(Token::LeftCurly)?.span.start;
        let mut entries = Vec::new();

        while self.peek()?.token != Token::RightCurly {
            let key = self.parse_key()?;
            self.expect(Token::Colon)?;
            let value = self.parse_expression(0)?;
            entries.push((key, value));

            if self.peek()?.token == Token::Comma {
                self.advance()?;
            }
        }
        let end = self.expect(Token::RightCurly)?.span.end;
        Ok(RegularExpressionData::Map(Map { entries }).with_span(start..end))
    }
}

#[cfg(test)]
mod tests {

    use crate::ast::expressions::expression::Expression;
    use crate::ast::expressions::{BinaryOperation, Map, RegularExpressionData};
    use crate::ast::spanned::Spanned;
    use crate::global::operators::BinaryOperator;
    use crate::global::operators::binary::ArithmeticOperator;
    use crate::parser::tests::parse;
    use crate::prelude::*;

    #[test]
    fn parse_empty_map() {
        let expr = parse("{}");
        assert_eq!(expr.data(), &RegularExpressionData::Map(Map { entries: vec![] }));
    }

    #[test]
    fn parse_simple_map() {
        let expr = parse(r#"{"key1": true, "key2": false}"#);
        assert_eq!(
            expr.data(),
            &RegularExpressionData::Map(Map {
                entries: vec![
                    (
                        RegularExpressionData::Text("key1".into()).with_default_span(),
                        RegularExpressionData::Boolean(true.into()).with_default_span()
                    ),
                    (
                        RegularExpressionData::Text("key2".into()).with_default_span(),
                        RegularExpressionData::Boolean(false.into()).with_default_span()
                    ),
                ]
            })
        );
    }

    #[test]
    fn parse_map_with_plain_identifier_keys() {
        let expr = parse("{key1: true, key2: false}");
        assert_eq!(
            expr.data(),
            &RegularExpressionData::Map(Map {
                entries: vec![
                    (
                        RegularExpressionData::Text("key1".into()).with_default_span(),
                        RegularExpressionData::Boolean(true.into()).with_default_span()
                    ),
                    (
                        RegularExpressionData::Text("key2".into()).with_default_span(),
                        RegularExpressionData::Boolean(false.into()).with_default_span()
                    ),
                ]
            })
        );
    }

    #[test]
    fn parse_map_with_reserved_keyword_keys() {
        let expr = parse("{if: true, type: false}");
        assert_eq!(
            expr.data(),
            &RegularExpressionData::Map(Map {
                entries: vec![
                    (
                        RegularExpressionData::Text("if".into()).with_default_span(),
                        RegularExpressionData::Boolean(true.into()).with_default_span()
                    ),
                    (
                        RegularExpressionData::Text("type".into()).with_default_span(),
                        RegularExpressionData::Boolean(false.into()).with_default_span()
                    ),
                ]
            })
        );
    }

    #[test]
    fn parse_map_with_dynamic_expression_keys() {
        let expr = parse("{(x): true, (y + true): false}");
        assert_eq!(
            expr.data(),
            &RegularExpressionData::Map(Map {
                entries: vec![
                    (
                        RegularExpressionData::Identifier("x".to_string()).with_default_span(),
                        RegularExpressionData::Boolean(true.into()).with_default_span()
                    ),
                    (
                        RegularExpressionData::BinaryOperation(BinaryOperation {
                            left: (RegularExpressionData::Identifier("y".to_string()).with_default_span()),
                            operator: BinaryOperator::Arithmetic(ArithmeticOperator::Add),
                            right: (RegularExpressionData::Boolean(true.into()).with_default_span()),
                            ty: None,
                        })
                        .with_default_span(),
                        RegularExpressionData::Boolean(false.into()).with_default_span()
                    ),
                ]
            })
        );
    }
}
