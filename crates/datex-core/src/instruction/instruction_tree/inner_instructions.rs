use crate::dxb_parser::body::InstructionWithSpan;
use crate::instruction::instruction_tree::InstructionTree;
use crate::prelude::*;
use core::fmt::Debug;

#[derive(Default, Clone, Debug, PartialEq)]
pub enum InnerInstructions<'a> {
    #[default]
    None,
    Flat(&'a Vec<InstructionWithSpan>),
    Tree(&'a InstructionTree<InstructionWithSpan>),
}
