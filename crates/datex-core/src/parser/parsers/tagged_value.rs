use crate::ast::expressions::{RegularExpression, RegularExpressionData, Tagged};
use crate::ast::spanned::Spanned;
use crate::parser::errors::ParserError;
use crate::parser::lexer::{SpannedToken, Token};
use crate::parser::parsers::expression::UNARY_BP;
use crate::parser::{Parser, SpannedParserError};
use crate::prelude::*;
impl Parser {
    pub(crate) fn parse_tagged_value(&mut self) -> Result<RegularExpression, SpannedParserError> {
        // expect next token to be a tag
        let tag = self.expect_tag()?;

        // if followed by no tokens, return empty tag
        if !self.has_more_tokens() {
            Ok(RegularExpressionData::Tag(Tagged { tag, expression: None }).with_default_span())
        } else {
            Ok(match self.peek()?.token.clone() {
                // if followed by bracket, handle inner expression
                Token::LeftCurly | Token::LeftBracket | Token::LeftParen => {
                    let maybe_expression = self.parse_expression(UNARY_BP);
                    let expression = self.recover_on_error(
                        maybe_expression,
                        &[], // TODO: recover?
                    )?;
                    RegularExpressionData::Tag(Tagged {
                        tag,
                        expression: Some(expression),
                    })
                    .with_default_span()
                }
                // else, return empty tag
                _ => RegularExpressionData::Tag(Tagged { tag, expression: None }).with_default_span(),
            })
        }
    }

    /// Consumes the next token and expects it to be a tag, returning the tag
    /// string if successful.
    fn expect_tag(&mut self) -> Result<String, SpannedParserError> {
        match self.advance()? {
            SpannedToken {
                token: Token::Tag(tag),
                span: _,
            } => Ok(tag[1..].to_string()), // remove leading '#' from tag
            token => Err(SpannedParserError {
                error: ParserError::UnexpectedToken {
                    expected: vec![Token::Tag("tag".to_string())],
                    found: token.token.clone(),
                },
                span: token.span.clone(),
            }),
        }
    }
}

#[cfg(test)]
mod tests {

    use crate::ast::expressions::expression::Expression;
    use crate::ast::expressions::{ComparisonOperation, List, Map, RegularExpressionData, Tagged};
    use crate::ast::spanned::Spanned;
    use crate::global::operators::ComparisonOperator;
    use crate::parser::tests::parse;
    use crate::prelude::*;
    use crate::values::core_values::integer::typed_integer::TypedInteger;

    #[test]
    fn parse_empty_tag() {
        let expr = parse("#MyTag");
        assert_eq!(
            expr.data(),
            &RegularExpressionData::Tag(Tagged {
                tag: "MyTag".to_string(),
                expression: None
            })
        );
    }

    #[test]
    fn parse_tagged_map() {
        let expr = parse("#MyTag { a: 42u8 }");
        assert_eq!(
            expr.data(),
            &RegularExpressionData::Tag(Tagged {
                tag: "MyTag".to_string(),
                expression: Some(
                    RegularExpressionData::Map(Map {
                        entries: vec![(
                            RegularExpressionData::Text("a".into()).with_default_span(),
                            RegularExpressionData::TypedInteger(TypedInteger::U8(42)).with_default_span(),
                        )]
                    })
                    .with_default_span()
                )
            })
        );
    }

    #[test]
    fn parse_tagged_array() {
        let expr = parse("#MyTag [true, false]");
        assert_eq!(
            expr.data(),
            &RegularExpressionData::Tag(Tagged {
                tag: "MyTag".to_string(),
                expression: Some(
                    RegularExpressionData::List(List {
                        items: vec![
                            RegularExpressionData::Boolean(true.into()).with_default_span(),
                            RegularExpressionData::Boolean(false.into()).with_default_span(),
                        ]
                    })
                    .with_default_span()
                )
            })
        );
    }

    #[test]
    fn parse_tagged_single_value() {
        let expr = parse("#MyTag (42u8)");
        assert_eq!(
            expr.data(),
            &RegularExpressionData::Tag(Tagged {
                tag: "MyTag".to_string(),
                expression: Some(RegularExpressionData::TypedInteger(TypedInteger::U8(42)).with_default_span())
            })
        );
    }

    #[test]
    fn parse_list_of_tagged_values() {
        let expr = parse("[#Tag1 { a: 1u8 }, #Tag2, #Tag3 (42u8)]");

        assert_eq!(
            expr.data(),
            &RegularExpressionData::List(List {
                items: vec![
                    RegularExpressionData::Tag(Tagged {
                        tag: "Tag1".to_string(),
                        expression: Some(
                            RegularExpressionData::Map(Map {
                                entries: vec![(
                                    RegularExpressionData::Text("a".into()).with_default_span(),
                                    RegularExpressionData::TypedInteger(TypedInteger::U8(1)).with_default_span(),
                                )]
                            })
                            .with_default_span()
                        )
                    })
                    .with_default_span(),
                    RegularExpressionData::Tag(Tagged {
                        tag: "Tag2".to_string(),
                        expression: None
                    })
                    .with_default_span(),
                    RegularExpressionData::Tag(Tagged {
                        tag: "Tag3".to_string(),
                        expression: Some(RegularExpressionData::TypedInteger(TypedInteger::U8(42)).with_default_span())
                    })
                    .with_default_span(),
                ]
            })
        );
    }

    #[test]
    fn parse_precedence() {
        let expr = parse("#Test (4u8) == 4u8");
        assert_eq!(
            expr.data(),
            &RegularExpressionData::ComparisonOperation(ComparisonOperation {
                operator: ComparisonOperator::StructuralEqual,
                left: RegularExpressionData::Tag(Tagged {
                    tag: "Test".to_string(),
                    expression: Some(RegularExpressionData::TypedInteger(TypedInteger::U8(4)).with_default_span())
                })
                .with_default_span(),
                right: RegularExpressionData::TypedInteger(TypedInteger::U8(4)).with_default_span(),
            })
        );
    }
}
