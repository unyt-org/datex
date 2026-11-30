pub mod rust_code_generator;

use datex_core::{
    ast::expressions::CallableDeclaration,
    types::type_definition::map::MapTypeDefinition,
    values::core_values::endpoint::Endpoint,
};

pub trait CodeGenerator {
    /// Folds a static map definition, a.k.a. "module"
    fn fold_static_map(_map: MapTypeDefinition) {}

    fn fold_callable(
        _callable: CallableDeclaration,
        _access_path: Vec<String>,
    ) {
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SourceFile {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CodeGenError {
    Other(String),
}

pub fn generate_glue_code_for_endpoint(
    _endpoint: Endpoint,
    _generator: &mut impl CodeGenerator,
) -> Result<Vec<SourceFile>, CodeGenError> {
    todo!("get type definition for endpoint and generate glue code")
}

pub fn generate_glue_code_for_module(
    _map: MapTypeDefinition,
    _generator: &mut impl CodeGenerator,
) -> Result<Vec<SourceFile>, CodeGenError> {
    todo!()
}
