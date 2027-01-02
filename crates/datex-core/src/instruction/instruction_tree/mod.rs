use crate::dxb_parser::body::InstructionWithSpan;
use crate::instruction::regular_instruction::RegularInstruction;
use crate::instruction::type_instruction::TypeInstruction;
use crate::instruction::{CountOrUnbounded, Instruction};
use crate::prelude::*;
use alloc::vec::IntoIter;
use core::fmt::Debug;

mod detailed_instruction_tree;
mod inner_instructions;
pub use detailed_instruction_tree::*;
pub use inner_instructions::*;

/// A generic tree structure for instructions with child instructions.
#[cfg_attr(feature = "disassembler", derive(serde::Serialize))]
#[derive(Debug, Clone, PartialEq)]
pub struct InstructionTree<T>
where
    T: Debug + Clone + PartialEq,
{
    instruction: Box<T>,

    #[cfg_attr(feature = "disassembler", serde(skip_serializing_if = "Vec::is_empty"))]
    children: Vec<InstructionTree<T>>,
}

impl Default for InstructionTree<Instruction> {
    fn default() -> Self {
        InstructionTree::new(Instruction::Regular(RegularInstruction::UnboundedStatements))
    }
}

impl From<InstructionTree<InstructionWithSpan>> for InstructionTree<Instruction> {
    fn from(value: InstructionTree<InstructionWithSpan>) -> Self {
        value.map(|i| i.instruction)
    }
}

impl From<InstructionTree<Instruction>> for InstructionTree<InstructionWithSpan> {
    fn from(value: InstructionTree<Instruction>) -> Self {
        value.map(InstructionWithSpan::from)
    }
}

impl<T> From<T> for InstructionTree<T>
where
    T: Debug + Clone + PartialEq,
{
    fn from(instruction: T) -> Self {
        InstructionTree::new(instruction)
    }
}

impl From<RegularInstruction> for InstructionTree<Instruction> {
    fn from(instruction: RegularInstruction) -> Self {
        InstructionTree::new(Instruction::Regular(instruction))
    }
}

impl From<TypeInstruction> for InstructionTree<Instruction> {
    fn from(instruction: TypeInstruction) -> Self {
        InstructionTree::new(Instruction::Type(instruction))
    }
}

impl From<RegularInstruction> for InstructionTree<InstructionWithSpan> {
    fn from(instruction: RegularInstruction) -> Self {
        InstructionTree::new(InstructionWithSpan::from(Instruction::Regular(instruction)))
    }
}

impl From<TypeInstruction> for InstructionTree<InstructionWithSpan> {
    fn from(instruction: TypeInstruction) -> Self {
        InstructionTree::new(InstructionWithSpan::from(Instruction::Type(instruction)))
    }
}

impl From<Instruction> for InstructionTree<InstructionWithSpan> {
    fn from(instruction: Instruction) -> Self {
        InstructionTree::new(InstructionWithSpan::from(instruction))
    }
}

impl From<Vec<InstructionTree<Instruction>>> for InstructionTree<Instruction> {
    fn from(mut instruction_trees: Vec<InstructionTree<Instruction>>) -> Self {
        if instruction_trees.len() == 1 {
            instruction_trees.remove(0)
        } else {
            fn visit_next_child(
                parent: &mut InstructionTree<Instruction>,
                iterator: &mut IntoIter<InstructionTree<Instruction>>,
            ) -> bool {
                let mut current = match iterator.next() {
                    Some(next) => next,
                    None => return false,
                };

                // if instruction with next expected instructions, skip the next
                // n instructions
                if current.children().is_empty()
                    && let Some(child_count) = current.instruction().get_next_expected_instructions().total_count()
                    && let CountOrUnbounded::Count(child_count) = child_count
                {
                    for _ in 0..child_count {
                        if !visit_next_child(&mut current, iterator) {
                            panic!(
                                "Expected {} children for instruction {:?}, but got fewer",
                                child_count,
                                current.instruction()
                            );
                        }
                    }
                }

                parent.children.push(current);

                true
            }

            let mut iterator = instruction_trees.into_iter();

            let mut root: InstructionTree<Instruction> = iterator.next().unwrap();
            if !root.children().is_empty() {
                panic!("Multiple root nodes found in instruction tree.");
            }

            while visit_next_child(&mut root, &mut iterator) {}

            root
        }
    }
}

#[cfg(feature = "disassembler")]
impl InstructionTree<InstructionWithSpan> {
    /// Flattens the tree into a list of instructions,
    /// also recursively flattens instructions like
    /// [RegularInstruction::_RemoteExecutionDebugTree]
    /// into [RegularInstruction::_RemoteExecutionDebugFlat]
    pub fn flatten_instructions(self) -> Vec<InstructionWithSpan> {
        let mut result = if let Instruction::Regular(instruction) = &self.instruction.instruction
            && let Some(flattened) = instruction.clone().flatten_instruction()
        {
            vec![InstructionWithSpan {
                instruction: Instruction::Regular(flattened),
                span: self.instruction.span,
            }]
        } else {
            vec![*self.instruction]
        };

        for child in self.children {
            result.extend(child.flatten_instructions());
        }
        result
    }
}

#[cfg(feature = "disassembler")]
impl InstructionTree<Instruction> {
    /// Flattens the tree into a list of instructions,
    pub fn flatten_instructions(self) -> Vec<Instruction> {
        InstructionTree::<InstructionWithSpan>::from(self)
            .flatten_instructions()
            .into_iter()
            .map(Instruction::from)
            .collect()
    }
}

impl<T> InstructionTree<T>
where
    T: Debug + Clone + PartialEq,
{
    /// Create a new tree with a root instruction
    pub fn new(instruction: T) -> Self {
        Self {
            instruction: Box::new(instruction),
            children: Vec::new(),
        }
    }

    /// Create a new tree with a root instruction and children
    pub fn new_with_children(instruction: T, children: Vec<InstructionTree<T>>) -> Self {
        Self {
            instruction: Box::new(instruction),
            children,
        }
    }

    /// Flattens the tree into a list of instructions
    pub fn flatten(&self) -> Vec<T> {
        let mut result = vec![*self.instruction.clone()];
        for child in &self.children {
            result.extend(child.flatten());
        }
        result
    }

    /// Maps a tree to an instruction tree with a different generic type with a
    /// mapping function, preserving the structure
    pub fn map<N: Debug + Clone + PartialEq>(self, f: impl Fn(T) -> N + Clone) -> InstructionTree<N> {
        InstructionTree {
            instruction: Box::new(f(*self.instruction)),
            children: self.children.into_iter().map(|child| child.map(f.clone())).collect(),
        }
    }

    pub fn children(&self) -> &Vec<InstructionTree<T>> {
        &self.children
    }
    pub fn into_children(self) -> Vec<InstructionTree<T>> {
        self.children
    }
    pub fn into_instructions(self) -> Box<T> {
        self.instruction
    }

    pub fn instruction(&self) -> &T {
        &self.instruction
    }
    pub fn add_child(&mut self, child: InstructionTree<T>) {
        self.children.push(child);
    }
    pub fn child_count(&self) -> usize {
        self.children.len()
    }
    pub fn into_parts(self) -> (Box<T>, Vec<InstructionTree<T>>) {
        (self.instruction, self.children)
    }
}
