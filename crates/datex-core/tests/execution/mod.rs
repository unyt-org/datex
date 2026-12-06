use datex_core::compiler::compilation_result::CompilationResult;
use datex_core::compiler::scope::CompilationScope;
use datex_core::compiler::{CompileOptions, compile_template};
use datex_core::disassembler::options::DisassemblerOptions;
use datex_core::disassembler::print_disassembled_with_options;
use datex_core::runtime::Runtime;
use datex_core::runtime::execution::execution_input::ExecutionCallerMetadata;
use datex_core::runtime::execution::{ExecutionInput, ExecutionOptions, execute_dxb_sync};
use datex_core::shared_values::{ReferenceMutability, SharedContainer};
use datex_core::values::core_values::endpoint::Endpoint;
use datex_core::values::core_values::list::List;
use datex_core::values::value_container::ValueContainer;

pub mod local_values;
pub mod shared_values;

pub mod types;
/// Compiles and executes a script that takes a single value input.
/// Compiles local values and owned shared values as "?", and shared references
/// as "'?" or "'mut ?" depending on their mutability.
pub fn compile_and_execute(input: ValueContainer) -> ValueContainer {
    compile_and_execute_multiple(vec![input]).remove(0)
}

/// Compiles and executes a script that takes multiple value inputs as a list.
/// Compiles local values and owned shared values as "?", and shared references
/// as "'?" or "'mut ?" depending on their mutability.
fn compile_and_execute_multiple(input: Vec<ValueContainer>) -> Vec<ValueContainer> {
    let runtime = Runtime::stub();
    let script = format!(
        "[{}]",
        input
            .iter()
            .map(|value| {
                match value {
                    ValueContainer::Shared(SharedContainer::Referenced(reference))
                        if reference.reference_mutability() == ReferenceMutability::Immutable =>
                    {
                        "'?"
                    }
                    ValueContainer::Shared(SharedContainer::Referenced(reference))
                        if reference.reference_mutability() == ReferenceMutability::Mutable =>
                    {
                        "'mut ?"
                    }
                    _ => "?",
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    );
    // FIXME can we make this cleaner, by using one of the other 10000 helper
    // functions doing the same shit

    let CompilationResult {
        dxb_with_shared_values, ..
    } = compile_template(
        &script,
        input.into_iter().map(Some).collect::<Vec<_>>(),
        CompileOptions::new(CompilationScope::default(), vec![Endpoint::LOCAL]),
        &runtime,
    )
    .unwrap();

    print_disassembled_with_options(&dxb_with_shared_values.dxb, DisassemblerOptions::default());

    let result = execute_dxb_sync(ExecutionInput::new(
        dxb_with_shared_values,
        ExecutionCallerMetadata::local_default(),
        ExecutionOptions { verbose: true },
        runtime,
    ))
    .unwrap()
    .unwrap();

    let list: List = result.try_into_value().expect("Failed to convert result to List");
    list.into()
}
