use crate::pipeline::setup::{input, output, validate_pipeline};
use datex_core::instruction::instruction_data::UInt8Data;
use datex_core::instruction::regular_instruction::RegularInstruction;
use datex_core::values::core_values::integer::typed_integer::TypedInteger;
use datex_core::values::value_container::ValueContainer;
use datex_core::{self};

use datex_core::ast::expressions::RegularExpressionData;
use datex_core::parser::lexer::Token;

#[test]
fn integer_u8() {
    // source code input "42u8" produces corresponding DATEX value after
    // execution
    validate_pipeline(
        input().source_code("42u8"),
        output().value(Some(&ValueContainer::from(TypedInteger::U8(42)))),
    );

    // For any of the given input variants, all the expected outputs must be
    // produced
    validate_pipeline(
        input().source_code("42u8").value(TypedInteger::U8(42)),
        output()
            .tokens(&[Token::IntegerLiteral("42u8".to_string())])
            .ast(RegularExpressionData::TypedInteger(TypedInteger::U8(42)))
            .instructions(RegularInstruction::UInt8(UInt8Data(42)))
            .source_code_same_as_input()
            .value_same_as_input(),
    );

    // source code input "42u8" produces same decompiled output after execution
    validate_pipeline(input().source_code("42u8"), output().source_code_same_as_input());

    // Rust value 42u8 produces corresponding DATEX value after execution
    validate_pipeline(
        input().value(42u8),
        output().value(Some(&ValueContainer::from(TypedInteger::U8(42)))),
    );
}
