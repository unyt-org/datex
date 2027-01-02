use crate::dxb_parser::body::InstructionWithSpan;
use crate::instruction::instruction_tree::InstructionTree;
use crate::prelude::*;
use core::fmt::Debug;
/// An instruction tree containing an optional detailed instruction tree inside
/// each node
#[derive(Debug, Clone, PartialEq)]
pub struct DetailedInstructionTree(pub InstructionTree<(InstructionWithSpan, Option<Box<DetailedInstructionTree>>)>);

impl DetailedInstructionTree {
    pub fn tree(&self) -> &InstructionTree<(InstructionWithSpan, Option<Box<DetailedInstructionTree>>)> {
        &self.0
    }
    pub fn into_tree(self) -> InstructionTree<(InstructionWithSpan, Option<Box<DetailedInstructionTree>>)> {
        self.0
    }
}
