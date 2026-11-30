use crate::{
    ast::{
        expressions::{Map, NormalExpression, NormalExpressionData},
        spanned::Spanned,
    },
    parser::{Parser, SpannedParserError, lexer::Token},
};

use crate::prelude::*;
impl Parser {
    pub fn parse_map(
        &mut self,
    ) -> Result<NormalExpression, SpannedParserError> {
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
        Ok(NormalExpressionData::Map(Map { entries }).with_span(start..end))
    }
}

#[cfg(test)]
mod tests {

    use crate::{
        ast::{
            expressions::{
                BinaryOperation, Map, NormalExpressionData,
                expression::Expression,
            },
            spanned::Spanned,
        },
        global::operators::{BinaryOperator, binary::ArithmeticOperator},
        parser::tests::parse,
        prelude::*,
    };

    #[test]
    fn parse_empty_map() {
        let expr = parse("{}");
        assert_eq!(
            expr.data(),
            &NormalExpressionData::Map(Map { entries: vec![] })
        );
    }

    #[test]
    fn parse_simple_map() {
        let expr = parse(r#"{"key1": true, "key2": false}"#);
        assert_eq!(
            expr.data(),
            &NormalExpressionData::Map(Map {
                entries: vec![
                    (
                        NormalExpressionData::Text("key1".into())
                            .with_default_span(),
                        NormalExpressionData::Boolean(true.into())
                            .with_default_span()
                    ),
                    (
                        NormalExpressionData::Text("key2".into())
                            .with_default_span(),
                        NormalExpressionData::Boolean(false.into())
                            .with_default_span()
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
            &NormalExpressionData::Map(Map {
                entries: vec![
                    (
                        NormalExpressionData::Text("key1".into())
                            .with_default_span(),
                        NormalExpressionData::Boolean(true.into())
                            .with_default_span()
                    ),
                    (
                        NormalExpressionData::Text("key2".into())
                            .with_default_span(),
                        NormalExpressionData::Boolean(false.into())
                            .with_default_span()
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
            &NormalExpressionData::Map(Map {
                entries: vec![
                    (
                        NormalExpressionData::Text("if".into())
                            .with_default_span(),
                        NormalExpressionData::Boolean(true.into())
                            .with_default_span()
                    ),
                    (
                        NormalExpressionData::Text("type".into())
                            .with_default_span(),
                        NormalExpressionData::Boolean(false.into())
                            .with_default_span()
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
            &NormalExpressionData::Map(Map {
                entries: vec![
                    (
                        NormalExpressionData::Identifier("x".to_string())
                            .with_default_span(),
                        NormalExpressionData::Boolean(true.into())
                            .with_default_span()
                    ),
                    (
                        NormalExpressionData::BinaryOperation(
                            BinaryOperation {
                                left: (NormalExpressionData::Identifier(
                                    "y".to_string()
                                )
                                .with_default_span()),
                                operator: BinaryOperator::Arithmetic(
                                    ArithmeticOperator::Add
                                ),
                                right: (NormalExpressionData::Boolean(
                                    true.into()
                                )
                                .with_default_span()),
                                ty: None,
                            }
                        )
                        .with_default_span(),
                        NormalExpressionData::Boolean(false.into())
                            .with_default_span()
                    ),
                ]
            })
        );
    }
}
