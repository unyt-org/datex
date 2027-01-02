//! This module contains the disassembler for DATEX, which converts DXB bytecode
//! into a human-readable assembly-like string representation e.g. from `24, 73,
//! 1, 73, 2`(1+2) to
//! ```asm
//! ADD
//!   UINT_8 1
//!   UINT_8 2
//! ```

#[cfg(feature = "disassembler")]
pub mod assertions;
#[cfg(feature = "disassembler")]
mod disassembler;
pub mod options;

use crate::disassembler::options::DisassemblerOptions;
use crate::prelude::*;
use cfg_if::cfg_if;
#[cfg(feature = "disassembler")]
pub use disassembler::*;
use log::debug;

/// Converts a DXB block to a human-readable assembly string representation and
/// prints it to stdout
pub fn print_disassembled(dxb: &[u8]) {
    print_disassembled_with_options(dxb, DisassemblerOptions::default());
}

/// Converts a DXB block to a human-readable assembly string representation and
/// prints it to stdout
pub fn print_disassembled_with_options(dxb: &[u8], options: DisassemblerOptions) {
    if log::log_enabled!(log::Level::Debug) {
        debug!(
            "\n\n=== Disassembled DXB Body ===\n{}==== END ===\n",
            get_disassembled_with_options(dxb, options)
        );
    }
}

/// Converts a DXB block to a human-readable assembly string representation
pub fn get_disassembled_with_options(
    #[allow(unused_variables)] dxb: &[u8],
    #[allow(unused_variables)] options: DisassemblerOptions,
) -> String {
    cfg_if! {
        if #[cfg(feature = "disassembler")] {
            disassemble_body_to_string(dxb, options)
        }
        else {
            "[feature 'disassembler' is not enabled]".to_string()
        }
    }
}
