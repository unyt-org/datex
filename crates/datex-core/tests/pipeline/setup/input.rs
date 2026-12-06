use datex_core::traits::convert_value_container::ConvertValueContainer;

use crate::pipeline::setup::{Defined, Undefined, output::PipelineOutput};
use core::marker::PhantomData;

/// A builder for pipeline input,
/// allowing the user to specify the source code, the Datex value, and the Rust value.
pub struct PipelineInput<T: ConvertValueContainer, SourceCode, Value> {
    pub(super) source_code: Option<String>,
    pub(super) value: Option<T>,

    _marker: PhantomData<(SourceCode, Value)>,
}

#[cfg(feature = "compiler")]
impl<T: ConvertValueContainer, Value> PipelineInput<T, Undefined, Value> {
    /// Define a DATEX source code string input for which the pipeline will be tested.
    pub fn source_code(
        self,
        source: impl Into<String>,
    ) -> PipelineInput<T, Defined, Value> {
        PipelineInput {
            source_code: Some(source.into()),
            value: self.value,
            _marker: PhantomData,
        }
    }
}

impl<T: ConvertValueContainer, SourceCode>
    PipelineInput<T, SourceCode, Undefined>
{
    /// Define a Rust value input for which the pipeline will be tested.
    pub fn value<V: ConvertValueContainer>(
        self,
        value: V,
    ) -> PipelineInput<V, SourceCode, Defined> {
        PipelineInput {
            source_code: self.source_code,
            value: Some(value),
            _marker: PhantomData,
        }
    }
}

impl<T: ConvertValueContainer, SourceCode, Value>
    PipelineInput<T, SourceCode, Value>
{
    /// Assert that every given input produces all expected outputs, as defined by the given [PipelineOutput].
    pub fn expect<
        OutT,
        OutputTokens,
        OutputAst,
        OutputInstructions,
        OutputSourceCode,
        OutputValue,
    >(
        self,
        output: PipelineOutput<
            OutT,
            SourceCode,
            Value,
            OutputTokens,
            OutputAst,
            OutputInstructions,
            OutputSourceCode,
            OutputValue,
        >,
    ) {
        todo!()
    }
}

pub fn input() -> PipelineInput<(), Undefined, Undefined> {
    PipelineInput {
        source_code: None,
        value: None,
        _marker: PhantomData,
    }
}
