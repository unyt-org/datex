use crate::pipeline::setup::{Defined, Undefined};
use core::marker::PhantomData;
#[cfg(feature = "ast")]
use datex_core::ast::expressions::NormalExpression;
use datex_core::{
    disassembler::InstructionTree, dxb_parser::body::InstructionWithSpan,
    traits::convert_value_container::ConvertValueContainer,
    values::value_container::ValueContainer,
};

#[cfg(feature = "compiler")]
use datex_core::compiler::precompiler::precompiled_ast::RichAst;
#[cfg(feature = "parser")]
use datex_core::parser::lexer::Token;

pub enum SameAsInputOrCustom<T> {
    SameAsInput,
    Custom(T),
}

impl<T> SameAsInputOrCustom<T> {
    /// Collapses the enum into a value, panicking if the value is `SameAsInput`.
    pub fn no_input(self) -> T {
        match self {
            SameAsInputOrCustom::SameAsInput => {
                panic!("Expected input to be defined, but it was not.")
            }
            SameAsInputOrCustom::Custom(value) => value,
        }
    }

    /// Collapses the enum into a value, returning either a custom value or the provided input value.
    pub fn with_input<'a>(&'a self, input: &'a T) -> &'a T {
        match &self {
            SameAsInputOrCustom::SameAsInput => input,
            SameAsInputOrCustom::Custom(value) => value,
        }
    }

    // pub fn into_value_container<I: ConvertValueContainer>(
    //     self,
    //     original_input: Option<&I>,
    // ) -> ValueContainer
    // where
    //     T: ConvertValueContainer,
    // {
    //     match self {
    //         SameAsInputOrCustom::SameAsInput => original_input
    //             .expect("Input must be defined")
    //             .to_value_container(),
    //         SameAsInputOrCustom::Custom(value) => value.to_value_container(),
    //     }
    // }

    pub fn with_option_input<'a>(&'a self, input: Option<&'a T>) -> &'a T {
        match self {
            SameAsInputOrCustom::SameAsInput => {
                input.expect("Input must be defined")
            }
            SameAsInputOrCustom::Custom(value) => value,
        }
    }
}

/// A builder for pipeline output assertion, allowing the user to specify
/// the expected states for all stage (parser, compiler, execution, ...)
pub struct PipelineOutput<
    'a,
    T,
    InputSourceCode,
    InputValue,
    Tokens,
    Ast,
    Instructions,
    SourceCode,
    Value,
> {
    #[cfg(feature = "parser")]
    pub(crate) tokens: Option<&'a [Token]>,
    #[cfg(feature = "ast")]
    pub(crate) ast: Option<NormalExpression>,
    #[cfg(feature = "ast")]
    pub(crate) rich_ast: Option<RichAst>,
    pub(crate) instructions: Option<InstructionTree<InstructionWithSpan>>,
    pub(crate) source_code: Option<SameAsInputOrCustom<String>>,
    pub(crate) expected_value: Option<SameAsInputOrCustom<&'a T>>,

    _lifetime: &'a (),

    _marker: PhantomData<(
        InputSourceCode,
        InputValue,
        Tokens,
        Ast,
        Instructions,
        SourceCode,
        Value,
    )>,
}

impl<'a, T, InputValue, Tokens, Ast, Instructions, Value>
    PipelineOutput<
        'a,
        T,
        Defined,
        InputValue,
        Tokens,
        Ast,
        Instructions,
        Undefined,
        Value,
    >
{
    /// Assert that the decompiled source code of the output is the exact same as the input source code.
    pub fn source_code_same_as_input(
        self,
    ) -> PipelineOutput<
        'a,
        T,
        Defined,
        InputValue,
        Tokens,
        Ast,
        Instructions,
        Defined,
        Value,
    > {
        PipelineOutput {
            #[cfg(feature = "parser")]
            tokens: self.tokens,
            #[cfg(feature = "ast")]
            ast: self.ast,
            #[cfg(feature = "ast")]
            rich_ast: self.rich_ast,
            instructions: self.instructions,
            source_code: Some(SameAsInputOrCustom::SameAsInput),
            expected_value: self.expected_value,
            _marker: PhantomData,
            _lifetime: &(),
        }
    }
}

impl<'a, T, InputSourceCode, Tokens, Ast, Instructions, SourceCode>
    PipelineOutput<
        'a,
        T,
        InputSourceCode,
        Defined,
        Tokens,
        Ast,
        Instructions,
        SourceCode,
        Undefined,
    >
{
    /// Assert that the result rust value of the output is the exact same as the input rust value.
    pub fn value_same_as_input(
        self,
    ) -> PipelineOutput<
        'a,
        T,
        InputSourceCode,
        Defined,
        Tokens,
        Ast,
        Instructions,
        SourceCode,
        Defined,
    > {
        PipelineOutput {
            #[cfg(feature = "parser")]
            tokens: self.tokens,
            #[cfg(feature = "ast")]
            ast: self.ast,
            #[cfg(feature = "ast")]
            rich_ast: self.rich_ast,
            instructions: self.instructions,
            source_code: self.source_code,
            expected_value: Some(SameAsInputOrCustom::SameAsInput),
            _marker: PhantomData,
            _lifetime: &(),
        }
    }
}

#[cfg(feature = "decompiler")]
impl<'a, T, InputSourceCode, InputValue, Tokens, Ast, Instructions, Value>
    PipelineOutput<
        'a,
        T,
        InputSourceCode,
        InputValue,
        Tokens,
        Ast,
        Instructions,
        Undefined,
        Value,
    >
{
    /// Define a decompiled source code that is expected as the output of the execution of
    /// the pipeline for the given inputs.
    pub fn source_code(
        self,
        source: impl Into<String>,
    ) -> PipelineOutput<
        'a,
        T,
        InputSourceCode,
        InputValue,
        Tokens,
        Ast,
        Instructions,
        Defined,
        Value,
    > {
        PipelineOutput {
            #[cfg(feature = "parser")]
            tokens: self.tokens,
            #[cfg(feature = "ast")]
            ast: self.ast,
            #[cfg(feature = "ast")]
            rich_ast: self.rich_ast,
            instructions: self.instructions,
            source_code: Some(SameAsInputOrCustom::Custom(source.into())),
            expected_value: self.expected_value,
            _marker: PhantomData,
            _lifetime: &(),
        }
    }
}

impl<'a, InputSourceCode, InputValue, Tokens, Ast, Instructions, SourceCode>
    PipelineOutput<
        'a,
        (),
        InputSourceCode,
        InputValue,
        Tokens,
        Ast,
        Instructions,
        SourceCode,
        Undefined,
    >
{
    /// Define a result rust value that is expected as the output of the execution of
    /// the pipeline for the given inputs.
    pub fn value<T>(
        self,
        value: Option<&'a T>,
    ) -> PipelineOutput<
        'a,
        T,
        InputSourceCode,
        InputValue,
        Tokens,
        Ast,
        Instructions,
        SourceCode,
        Defined,
    > {
        PipelineOutput {
            #[cfg(feature = "parser")]
            tokens: self.tokens,
            #[cfg(feature = "ast")]
            ast: self.ast,
            #[cfg(feature = "ast")]
            rich_ast: self.rich_ast,
            instructions: self.instructions,
            source_code: self.source_code,
            expected_value: value.map(SameAsInputOrCustom::Custom),
            _marker: PhantomData,
            _lifetime: &(),
        }
    }
}

#[cfg(feature = "parser")]
impl<'a, T, InputSourceCode, InputValue, Ast, Instructions, SourceCode, Value>
    PipelineOutput<
        'a,
        T,
        InputSourceCode,
        InputValue,
        Undefined,
        Ast,
        Instructions,
        SourceCode,
        Value,
    >
{
    /// Define the tokens generated by the lexer that are expected for the given inputs.
    pub fn tokens(
        self,
        tokens: &'a [Token],
    ) -> PipelineOutput<
        'a,
        T,
        InputSourceCode,
        InputValue,
        Defined,
        Ast,
        Instructions,
        SourceCode,
        Value,
    > {
        PipelineOutput {
            tokens: Some(tokens),
            #[cfg(feature = "ast")]
            ast: self.ast,
            #[cfg(feature = "ast")]
            rich_ast: self.rich_ast,
            instructions: self.instructions,
            source_code: self.source_code,
            expected_value: self.expected_value,
            _marker: PhantomData,
            _lifetime: &(),
        }
    }
}

#[cfg(feature = "ast")]
impl<
    'a,
    T,
    InputSourceCode,
    InputValue,
    Tokens,
    Instructions,
    SourceCode,
    Value,
>
    PipelineOutput<
        'a,
        T,
        InputSourceCode,
        InputValue,
        Tokens,
        Undefined,
        Instructions,
        SourceCode,
        Value,
    >
{
    /// Define the AST generated by the lexer that are expected for the given inputs.
    pub fn ast(
        self,
        ast: impl Into<NormalExpression>,
    ) -> PipelineOutput<
        'a,
        T,
        InputSourceCode,
        InputValue,
        Tokens,
        Defined,
        Instructions,
        SourceCode,
        Value,
    > {
        PipelineOutput {
            #[cfg(feature = "parser")]
            tokens: self.tokens,
            #[cfg(feature = "ast")]
            ast: Some(ast.into()),
            #[cfg(feature = "ast")]
            rich_ast: self.rich_ast,
            instructions: self.instructions,
            source_code: self.source_code,
            expected_value: self.expected_value,
            _marker: PhantomData,
            _lifetime: &(),
        }
    }
}

#[cfg(feature = "ast")]
impl<'a, T, InputSourceCode, InputValue, Tokens, Ast, SourceCode, Value>
    PipelineOutput<
        'a,
        T,
        InputSourceCode,
        InputValue,
        Tokens,
        Ast,
        Undefined,
        SourceCode,
        Value,
    >
{
    /// Define the instructions generated by the lexer that are expected for the given inputs.
    pub fn instructions(
        self,
        instructions: impl Into<InstructionTree<InstructionWithSpan>>,
    ) -> PipelineOutput<
        'a,
        T,
        InputSourceCode,
        InputValue,
        Tokens,
        Ast,
        Defined,
        SourceCode,
        Value,
    > {
        PipelineOutput {
            #[cfg(feature = "parser")]
            tokens: self.tokens,
            #[cfg(feature = "ast")]
            ast: self.ast,
            #[cfg(feature = "ast")]
            rich_ast: self.rich_ast,
            instructions: Some(instructions.into()),
            source_code: self.source_code,
            expected_value: self.expected_value,
            _marker: PhantomData,
            _lifetime: &(),
        }
    }
}

pub fn output<'a, InputSourceCode, InputValue>() -> PipelineOutput<
    'a,
    (),
    InputSourceCode,
    InputValue,
    Undefined,
    Undefined,
    Undefined,
    Undefined,
    Undefined,
> {
    PipelineOutput {
        #[cfg(feature = "parser")]
        tokens: None,
        #[cfg(feature = "ast")]
        ast: None,
        #[cfg(feature = "ast")]
        rich_ast: None,
        instructions: None,
        source_code: None,
        expected_value: None,
        _marker: PhantomData,
        _lifetime: &(),
    }
}
